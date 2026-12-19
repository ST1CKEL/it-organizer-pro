//! Private runtime for the Windows x64 desktop. Nothing is installed
//! system-wide and no third-party runtime is included in our download.
use super::kico_start::Progress;
use sha2::{Digest, Sha256, Sha512};
use std::{
    collections::BTreeMap,
    ffi::{OsString, c_void},
    fs::{self, File, OpenOptions},
    io::{self, Read},
    os::windows::{
        ffi::OsStringExt,
        fs::{MetadataExt, OpenOptionsExt},
        process::CommandExt,
    },
    path::{Component, Path, PathBuf, Prefix},
    process::{Command, Stdio},
    ptr::{null, null_mut},
    sync::{Arc, atomic::Ordering::Relaxed, mpsc},
    thread,
    time::{Duration, Instant},
};
use windows::core::w;

const RUNTIME: &str = "10.0.16-x64";
const FILES: &str = include_str!("../../bootstrap/runtime-10.0.16.json");
// dotnet-runtime-10.0.16-win-x64.zip in scripts/license-evidence.json.
pub(super) const ZIP_LENGTH: usize = 36_983_775;
const ZIP_SHA512: &str = "49d59abed15d08c1369a9b8b4441dc472ef95a915d38c0c1090d0b2d6b5fa9e430cf4e6a410629afeab54dac4b3b0d102ebcdc07ae3930f5954dcf8fe0c30858";
const RECOVERY_ERROR: &str = "Die bisherige Version konnte nicht gesichert werden.";
const REPARSE: u32 = 0x400;
const OPEN_REPARSE_POINT: u32 = 0x00200000;
const SHARE_READ: u32 = 1;
const INVALID: &str = "Die lokale .NET-Laufzeit ist unvollständig oder verändert.";
const TIMEOUT: &str = "Zeitlimit für die Einrichtung der .NET-Laufzeit erreicht.";
const NETWORK: &str = "Die .NET-Laufzeit konnte nicht sicher von Microsoft geladen werden.";
const STORAGE: &str =
    "Die .NET-Laufzeit konnte nicht im lokalen Benutzerordner eingerichtet werden.";

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetSystemDirectoryW(path: *mut u16, length: u32) -> u32;
}

#[link(name = "shell32")]
unsafe extern "system" {
    fn SHGetFolderPathW(hwnd: isize, id: i32, token: isize, flags: u32, path: *mut u16) -> i32;
}

#[link(name = "advapi32")]
unsafe extern "system" {
    fn RegGetValueW(
        key: isize,
        subkey: *const u16,
        value: *const u16,
        flags: u32,
        kind: *mut u32,
        data: *mut c_void,
        length: *mut u32,
    ) -> i32;
}

fn system_runtime() -> Option<PathBuf> {
    // Neither PATH nor inherited DOTNET_ROOT variables establish a system install.
    let mut buffer = [0u16; 260];
    let mut bytes = size_of_val(&buffer) as u32;
    let registered = unsafe {
        RegGetValueW(
            0x80000002u32 as i32 as isize, // HKEY_LOCAL_MACHINE
            w!(r"SOFTWARE\dotnet\Setup\InstalledVersions\x64").as_ptr(),
            w!("InstallLocation").as_ptr(),
            2, // RRF_RT_REG_SZ
            null_mut(),
            buffer.as_mut_ptr().cast(),
            &mut bytes,
        )
    };
    let mut roots = vec![];
    let from_buffer = |buf: &[u16]| {
        let length = buf.iter().position(|v| *v == 0).unwrap_or(buf.len());
        PathBuf::from(OsString::from_wide(&buf[..length]))
    };
    if registered == 0 {
        roots.push(from_buffer(&buffer));
    }
    // On x64 CSIDL_PROGRAM_FILES denotes the native Program Files directory.
    if unsafe { SHGetFolderPathW(0, 0x26, 0, 0, buffer.as_mut_ptr()) } == 0 {
        roots.push(from_buffer(&buffer).join("dotnet"));
    }
    roots.into_iter().find(|root| {
        if !root.is_absolute() || !root.join("dotnet.exe").is_file() {
            return false;
        }
        let Ok(versions) = fs::read_dir(root.join("shared/Microsoft.NETCore.App")) else {
            return false;
        };
        versions.flatten().any(|entry| {
            let name = entry.file_name();
            let patch = name
                .to_str()
                .and_then(|v| v.strip_prefix("10.0."))
                .and_then(|v| v.parse::<u32>().ok());
            patch.is_some_and(|p| p >= 16)
                && entry.path().join("coreclr.dll").is_file()
                && entry.path().join("hostpolicy.dll").is_file()
                && root
                    .join("host/fxr")
                    .join(name)
                    .join("hostfxr.dll")
                    .is_file()
        })
    })
}

type Internet = *mut c_void;

#[link(name = "winhttp")]
unsafe extern "system" {
    fn WinHttpOpen(
        agent: *const u16,
        access: u32,
        proxy: *const u16,
        bypass: *const u16,
        flags: u32,
    ) -> Internet;
    fn WinHttpSetTimeouts(h: Internet, resolve: i32, connect: i32, send: i32, receive: i32) -> i32;
    fn WinHttpConnect(h: Internet, server: *const u16, port: u16, reserved: u32) -> Internet;
    fn WinHttpOpenRequest(
        h: Internet,
        method: *const u16,
        path: *const u16,
        version: *const u16,
        referer: *const u16,
        accept: *const *const u16,
        flags: u32,
    ) -> Internet;
    fn WinHttpSetOption(h: Internet, option: u32, buffer: *const c_void, length: u32) -> i32;
    fn WinHttpSendRequest(
        h: Internet,
        headers: *const u16,
        count: u32,
        body: *const c_void,
        size: u32,
        total: u32,
        context: usize,
    ) -> i32;
    fn WinHttpReceiveResponse(h: Internet, reserved: *mut c_void) -> i32;
    fn WinHttpQueryHeaders(
        h: Internet,
        info: u32,
        name: *const u16,
        buffer: *mut c_void,
        length: *mut u32,
        index: *mut u32,
    ) -> i32;
    fn WinHttpReadData(h: Internet, buffer: *mut c_void, length: u32, read: *mut u32) -> i32;
    fn WinHttpCloseHandle(h: Internet) -> i32;
}

struct Handle(Internet);
impl Handle {
    fn open(h: Internet) -> Result<Self, &'static str> {
        if h.is_null() {
            Err(NETWORK)
        } else {
            Ok(Self(h))
        }
    }
}
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe { WinHttpCloseHandle(self.0) };
    }
}

fn download(progress: &Progress) -> Result<Vec<u8>, &'static str> {
    let agent: Vec<u16> = concat!("IT-Organizer Pro/", env!("CARGO_PKG_VERSION"), "\0")
        .encode_utf16()
        .collect();
    // Synchronous WinHTTP. Keep the system's normal TLS policy and disable
    // cookies, redirects and automatic authentication on this public request.
    unsafe {
        let session = Handle::open(WinHttpOpen(agent.as_ptr(), 4, null(), null(), 0))?;
        if WinHttpSetTimeouts(session.0, 15000, 30000, 30000, 90000) == 0 {
            return Err(NETWORK);
        }
        let host = Handle::open(WinHttpConnect(
            session.0,
            w!("builds.dotnet.microsoft.com").as_ptr(),
            443,
            0,
        ))?;
        let request = Handle::open(WinHttpOpenRequest(
            host.0,
            w!("GET").as_ptr(),
            w!("/dotnet/Runtime/10.0.16/dotnet-runtime-10.0.16-win-x64.zip").as_ptr(),
            null(),
            null(),
            null(),
            0x00800000, // WINHTTP_FLAG_SECURE
        ))?;
        let disabled = 1u32 | 2 | 4;
        if WinHttpSetOption(request.0, 63, (&raw const disabled).cast(), 4) == 0
            || WinHttpSendRequest(request.0, null(), 0, null(), 0, 0, 0) == 0
            || WinHttpReceiveResponse(request.0, null_mut()) == 0
        {
            return Err(NETWORK);
        }
        let mut status = 0u32;
        let mut length = 4;
        if WinHttpQueryHeaders(
            request.0,
            19 | 0x20000000,
            null(),
            (&raw mut status).cast(),
            &mut length,
            null_mut(),
        ) == 0
            || status != 200
        {
            return Err(NETWORK);
        }
        let mut data = Vec::with_capacity(ZIP_LENGTH);
        let mut block = [0u8; 65536];
        loop {
            if progress.cancelled.load(Relaxed) {
                return Err("Download abgebrochen.");
            }
            let mut n = 0;
            if WinHttpReadData(
                request.0,
                block.as_mut_ptr().cast(),
                block.len() as u32,
                &mut n,
            ) == 0
            {
                return Err(NETWORK);
            }
            if n == 0 {
                break;
            }
            if data.len() + n as usize > ZIP_LENGTH {
                return Err(INVALID);
            }
            data.extend_from_slice(&block[..n as usize]);
            progress.downloaded.store(data.len(), Relaxed);
        }
        if data.len() != ZIP_LENGTH || format!("{:x}", Sha512::digest(&data)) != ZIP_SHA512 {
            return Err(INVALID);
        }
        Ok(data)
    }
}

fn checked_dir(dir: &Path) -> bool {
    fs::symlink_metadata(dir).is_ok_and(|m| m.is_dir() && m.file_attributes() & REPARSE == 0)
}

pub(super) fn cache_parent() -> Result<PathBuf, &'static str> {
    let mut root = directories::BaseDirs::new()
        .ok_or(STORAGE)?
        .data_local_dir()
        .to_owned();
    if !root.is_absolute()
        || !matches!(root.components().next(), Some(Component::Prefix(p)) if matches!(p.kind(), Prefix::Disk(_)))
        || !root.ancestors().all(checked_dir)
    {
        return Err(STORAGE);
    }
    for folder in ["StickelbroeckLabs", "ITOrganizerProRuntime"] {
        root.push(folder);
        match fs::create_dir(&root) {
            Err(e) if e.kind() != io::ErrorKind::AlreadyExists => return Err(STORAGE),
            _ => {}
        }
        if !checked_dir(&root) {
            return Err(STORAGE);
        }
    }
    Ok(root)
}

fn read_only(path: &Path) -> io::Result<File> {
    OpenOptions::new()
        .read(true)
        .share_mode(SHARE_READ)
        .custom_flags(OPEN_REPARSE_POINT)
        .open(path)
}

fn verify(
    root: &Path,
    deadline: Instant,
    on_wait: &mut dyn FnMut() -> Result<(), String>,
) -> Result<(), &'static str> {
    // Never use the archive's names as a trust list. Reject added files (in
    // particular extra DLLs, newer-looking runtimes and hostfxr versions).
    let mut expected: BTreeMap<String, String> =
        serde_json::from_str(FILES).map_err(|_| INVALID)?;
    if !expected.contains_key("host/fxr/10.0.16/hostfxr.dll")
        || !expected.contains_key("shared/Microsoft.NETCore.App/10.0.16/coreclr.dll")
    {
        return Err(INVALID);
    }
    let mut pending = vec![(root.to_owned(), String::new())];
    let mut remaining = 128u64 * 1024 * 1024;
    while let Some((dir, prefix)) = pending.pop() {
        if !checked_dir(&dir) {
            return Err(INVALID);
        }
        for item in fs::read_dir(dir).map_err(|_| INVALID)? {
            on_wait().map_err(|_| RECOVERY_ERROR)?;
            if Instant::now() >= deadline {
                return Err(TIMEOUT);
            }
            let entry = item.map_err(|_| INVALID)?;
            let name = prefix.clone() + entry.file_name().to_str().ok_or(INVALID)?;
            let meta = entry.metadata().map_err(|_| INVALID)?;
            if meta.file_attributes() & REPARSE != 0 {
                return Err(INVALID);
            }
            if meta.is_dir() {
                let sub = name + "/";
                if !expected.keys().any(|key| key.starts_with(&sub)) {
                    return Err(INVALID);
                }
                pending.push((entry.path(), sub));
            } else {
                let hash = expected.remove(&name).ok_or(INVALID)?;
                let input = read_only(&entry.path()).map_err(|_| INVALID)?;
                let meta = input.metadata().map_err(|_| INVALID)?;
                if !meta.is_file()
                    || meta.file_attributes() & REPARSE != 0
                    || meta.len() > remaining
                {
                    return Err(INVALID);
                }
                remaining -= meta.len();
                let mut digest = Sha256::new();
                io::copy(&mut input.take(meta.len()), &mut digest).map_err(|_| INVALID)?;
                if format!("{:x}", digest.finalize()) != hash {
                    return Err(INVALID);
                }
            }
        }
    }
    if !expected.is_empty() {
        return Err(INVALID);
    }
    Ok(())
}

struct Staging(PathBuf);
impl Drop for Staging {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn unpack(
    root: &Path,
    bytes: Vec<u8>,
    deadline: Instant,
    on_wait: &mut dyn FnMut() -> Result<(), String>,
) -> Result<(), &'static str> {
    let stage = root.with_file_name(format!(".new-{}-{}", RUNTIME, std::process::id()));
    fs::create_dir(&stage).map_err(|_| STORAGE)?;
    let stage = Staging(stage);
    if !checked_dir(&stage.0) {
        return Err(STORAGE);
    }
    let zip = stage.0.join("runtime.zip");
    let mut output = File::create_new(&zip).map_err(|_| STORAGE)?;
    io::Write::write_all(&mut output, &bytes).map_err(|_| STORAGE)?;
    drop(output);
    // Pin the verified archive against writes and renames while bsdtar reads it.
    let mut pin = read_only(&zip).map_err(|_| INVALID)?;
    let mut digest = Sha512::new();
    if io::copy(&mut (&mut pin).take(ZIP_LENGTH as u64 + 1), &mut digest).map_err(|_| INVALID)?
        != ZIP_LENGTH as u64
        || format!("{:x}", digest.finalize()) != ZIP_SHA512
    {
        return Err(INVALID);
    }
    drop(bytes);
    let dest = stage.0.join("dotnet");
    fs::create_dir(&dest).map_err(|_| STORAGE)?;
    if !checked_dir(&dest) {
        return Err(STORAGE);
    }
    let mut system = [0u16; 260];
    let n = unsafe { GetSystemDirectoryW(system.as_mut_ptr(), system.len() as u32) } as usize;
    if n == 0 || n >= system.len() {
        return Err(STORAGE);
    }
    let system = PathBuf::from(OsString::from_wide(&system[..n]));
    let mut child = Command::new(system.join("tar.exe"))
        .current_dir(system)
        .arg("-xf")
        .arg(&zip)
        .arg("-C")
        .arg(&dest)
        .env_remove("TAR_OPTIONS")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(0x08000000)
        .spawn()
        .map_err(|_| STORAGE)?;
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => break,
            Ok(Some(_)) => return Err(STORAGE),
            Ok(None) if Instant::now() < deadline => {
                if on_wait().is_err() {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(RECOVERY_ERROR);
                }
                thread::sleep(Duration::from_millis(100));
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(TIMEOUT);
            }
        }
    }
    drop(pin);
    verify(&dest, deadline, on_wait)?;
    if fs::rename(&dest, root).is_err() {
        // A concurrent launch may already have populated the cache.
        verify(root, deadline, on_wait)?;
    }
    Ok(())
}

// A stalled server must not keep the app waiting forever. Reset this clock
// with every received block. The old updater's startup check is independent.
fn receive_archive(
    progress: &Arc<Progress>,
    mut on_wait: impl FnMut() -> Result<(), String>,
) -> Result<Vec<u8>, String> {
    let (send, recv) = mpsc::sync_channel(1);
    progress.downloading.store(true, Relaxed);
    let state = progress.clone();
    thread::spawn(move || {
        let _ = send.send(download(&state));
    });
    let mut last_size = 0;
    let mut last_change = Instant::now();
    loop {
        if progress.cancelled.load(Relaxed) {
            return Err("Download abgebrochen.".into());
        }
        match recv.recv_timeout(Duration::from_millis(150)) {
            Ok(result) => return result.map_err(String::from),
            Err(mpsc::RecvTimeoutError::Disconnected) => return Err(NETWORK.into()),
            Err(mpsc::RecvTimeoutError::Timeout) => (),
        }
        let size = progress.downloaded.load(Relaxed);
        if size != last_size {
            last_size = size;
            last_change = Instant::now();
        } else if last_change.elapsed() >= Duration::from_secs(90) {
            return Err("Microsoft hat seit 90 Sekunden keine Daten mehr übertragen.".into());
        }
        on_wait()?;
    }
}

pub(super) fn configure(
    cmd: &mut Command,
    progress: &Arc<Progress>,
    mut on_wait: impl FnMut() -> Result<(), String>,
) -> Result<(), String> {
    if let Some(path) = system_runtime() {
        cmd.env("DOTNET_ROOT_X64", path);
        return Ok(());
    }
    let root = cache_parent()?.join(RUNTIME);
    // Disk verification gets its own fresh budget, independent of download speed.
    let disk_deadline = || Instant::now() + Duration::from_secs(90);
    match fs::symlink_metadata(&root) {
        Ok(_) => verify(&root, disk_deadline(), &mut on_wait)?,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            let result = receive_archive(progress, &mut on_wait);
            progress.downloading.store(false, Relaxed);
            if result.is_err() {
                progress.cancelled.store(true, Relaxed);
            }
            let data = result?;
            on_wait()?;
            unpack(&root, data, disk_deadline(), &mut on_wait)?;
        }
        Err(_) => return Err(STORAGE.into()),
    }
    cmd.env("DOTNET_ROOT_X64", root);
    Ok(())
}

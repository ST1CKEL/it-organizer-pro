//! One-time, signed bridge for the immutable 1.1.3 Windows updater. Its
//! five-minute request fetches this small package, never the main archive.
#![windows_subsystem = "windows"]
mod kico_recovery;
mod transfer;

use sha2::{Digest, Sha256};
use std::{
    env,
    ffi::{OsStr, OsString},
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    os::windows::{
        ffi::{OsStrExt, OsStringExt},
        fs::{MetadataExt, OpenOptionsExt},
        process::CommandExt,
    },
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

const SIZE: usize = 27_925_516;
const SHA256: &str = "4533939186ef1ff29840c3bc7ad53832274c325a14d89514a4a890f105c1d3ae";
const FRONTEND: &str = "IT-Organizer-Pro.exe";
const INVALID: &str = "Eine Update-Datei wurde verändert oder fehlt.";
const REPARSE: u32 = 0x400;
const READ: u32 = 1;
const DELETE: u32 = 4;
const MAX_FILE: u64 = 64 * 1024 * 1024;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn MoveFileW(existing: *const u16, new: *const u16) -> i32;
    fn GetSystemDirectoryW(path: *mut u16, length: u32) -> u32;
}
#[link(name = "user32")]
unsafe extern "system" {
    fn MessageBoxW(hwnd: isize, text: *const u16, title: *const u16, flags: u32) -> i32;
}

fn alert(text: &str) {
    let wide = |s: &str| OsStr::new(s).encode_wide().chain([0]).collect::<Vec<_>>();
    unsafe {
        MessageBoxW(
            0,
            wide(text).as_ptr(),
            wide("IT-Organizer Pro – Update").as_ptr(),
            0x30 | 0x10000 | 0x40000, // Warning, foreground, topmost.
        );
    }
}

fn directory(path: &Path) -> Result<()> {
    for parent in path.ancestors() {
        let info = fs::symlink_metadata(parent)?;
        if !info.is_dir() || info.file_attributes() & REPARSE != 0 {
            return Err(INVALID.into());
        }
    }
    Ok(())
}

// Open the object itself, never follow a junction, and deny writes while
// verifying and starting the image. Only the rename step needs SHARE_DELETE.
fn inspect(path: &Path, share: u32) -> Result<(File, String)> {
    directory(path.parent().ok_or(INVALID)?)?;
    let mut file = OpenOptions::new()
        .read(true)
        .share_mode(share)
        .custom_flags(0x00200000)
        .open(path)?;
    let meta = file.metadata()?;
    if !meta.is_file() || meta.file_attributes() & REPARSE != 0 || meta.len() > MAX_FILE {
        return Err(INVALID.into());
    }
    let mut digest = Sha256::new();
    if io::copy(&mut (&mut file).take(MAX_FILE + 1), &mut digest)? != meta.len() {
        return Err(INVALID.into());
    }
    Ok((file, format!("{:x}", digest.finalize())))
}

fn pinned(path: &Path, expected: &str, share: u32) -> Result<File> {
    let (file, hash) = inspect(path, share)?;
    if hash != expected {
        return Err(INVALID.into());
    }
    Ok(file)
}

fn worker_path(hash: &str) -> Result<PathBuf> {
    let mut path = directories::BaseDirs::new()
        .ok_or(INVALID)?
        .data_local_dir()
        .to_owned();
    directory(&path)?;
    for folder in ["StickelbroeckLabs", "ITOrganizerProBootstrap"] {
        path.push(folder);
        match fs::create_dir(&path) {
            Err(e) if e.kind() != io::ErrorKind::AlreadyExists => return Err(e.into()),
            _ => directory(&path)?,
        }
    }
    Ok(path.join(format!("{hash}.exe")))
}

fn launch(image: &Path, program: &Path) -> Command {
    let mut cmd = Command::new(image);
    cmd.current_dir(program)
        .env_remove("ITOP_BACKEND")
        .env_remove("ITOP_UPDATE_STARTUP")
        .env_remove("ITOP_FRONTEND_PID");
    cmd
}

fn start(program: &Path, image: &Path) -> Result<()> {
    // A user can select Update again inside the fallback 1.1.3. Never
    // replace that recovery copy or start a nested chain of backups.
    if program
        .parent()
        .and_then(Path::parent)
        .and_then(Path::file_name)
        .is_some_and(|s| s.eq_ignore_ascii_case("ITOrganizerProRecovery"))
    {
        return Err(
            "Bitte die gesicherte Version schließen und die App am bisherigen Ort öffnen.".into(),
        );
    }
    let (_image, hash) = inspect(image, READ)?;
    // Windows forbids replacing a running executable. Start an exact copy
    // from a private, content-addressed cache. Never trust a cached image.
    let worker = worker_path(&hash)?;
    if !worker.try_exists()? {
        // Never publish a partial executable, even if the disk fills up.
        let temp = worker.with_extension(format!("{}.tmp", std::process::id()));
        let mut output = File::create_new(&temp)?;
        let result = (|| -> Result<()> {
            io::copy(&mut File::open(image)?, &mut output)?;
            output.sync_all()?;
            drop(output);
            let _pin = pinned(&temp, &hash, READ | DELETE)?;
            let wide = |p: &Path| p.as_os_str().encode_wide().chain([0]).collect::<Vec<_>>();
            // MoveFileW cannot overwrite another concurrent launch's copy.
            if unsafe { MoveFileW(wide(&temp).as_ptr(), wide(&worker).as_ptr()) } == 0 {
                let error = io::Error::last_os_error();
                if error.kind() != io::ErrorKind::AlreadyExists {
                    return Err(error.into());
                }
            }
            Ok(())
        })();
        let _ = fs::remove_file(temp);
        result?;
    }
    let _worker = pinned(&worker, &hash, READ)?;
    let backup = if env::var_os("ITOP_UPDATE_STARTUP").is_some() {
        let old = kico_recovery::stage(program)?;
        if let Err(e) = old.confirm() {
            old.commit();
            return Err(e.into());
        }
        old
    } else {
        kico_recovery::pending(program)?
            .ok_or("Bitte das Update aus IT-Organizer Pro 1.1.3 starten.")?
    };
    if let Err(e) = launch(&worker, program).arg("--kico-114").spawn() {
        backup.fallback()?;
        return Err(e.into());
    }
    Ok(())
}

struct Stage(PathBuf);
impl Drop for Stage {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn unpack(program: &Path, bytes: Vec<u8>) -> Result<Stage> {
    let path = program.join(format!(".itop-bootstrap-{}", std::process::id()));
    fs::create_dir(&path)?;
    directory(&path)?;
    let stage = Stage(path);
    let zip = stage.0.join("payload.zip");
    let mut file = File::create_new(&zip)?;
    file.write_all(&bytes)?;
    drop(file);
    drop(bytes);
    let _zip = pinned(&zip, SHA256, READ)?;
    let mut buf = [0u16; 260];
    let len = unsafe { GetSystemDirectoryW(buf.as_mut_ptr(), buf.len() as u32) } as usize;
    if len == 0 || len >= buf.len() {
        return Err(INVALID.into());
    }
    let system = PathBuf::from(OsString::from_wide(&buf[..len]));
    let mut tar = Command::new(system.join("tar.exe"))
        .current_dir(system)
        .arg("-xf")
        .arg(&zip)
        .arg("-C")
        .arg(&stage.0)
        .env_remove("TAR_OPTIONS")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(0x08000000)
        .spawn()?;
    let started = Instant::now();
    loop {
        if let Some(exit) = tar.try_wait()? {
            if !exit.success() {
                return Err("Das geprüfte Update konnte nicht entpackt werden.".into());
            }
            return Ok(stage);
        }
        if started.elapsed() > Duration::from_secs(90) {
            let _ = tar.kill();
            let _ = tar.wait();
            return Err("Das Entpacken des Updates hat zu lange gedauert.".into());
        }
        thread::sleep(Duration::from_millis(100));
    }
}

fn install(program: &Path, self_hash: &str, bytes: Vec<u8>) -> Result<()> {
    let stage = unpack(program, bytes)?;
    let source = stage.0.join("windows-x64");
    // All relative paths and both sets of hashes come from the signed
    // executable, never from downloaded metadata or command-line arguments.
    let members: [(&str, u64, &str, &str); 23] =
        serde_json::from_str(include_str!("bootstrap.json"))?;
    let status = "build-status.json";
    let status_hash = members.iter().find(|m| m.0 == status).ok_or(INVALID)?.2;
    let docs = match program.parent() {
        Some(dir)
            if program
                .file_name()
                .is_some_and(|s| s.eq_ignore_ascii_case("IT-Organizer-Pro"))
                && pinned(&dir.join(status), status_hash, READ).is_ok() =>
        {
            dir.to_owned()
        }
        _ => program.join(".itop-release-info"),
    };
    let mut changes = vec![];
    let mut pins = vec![];
    for (name, size, hash, initial) in members {
        let target = match name.strip_prefix("IT-Organizer-Pro/") {
            Some(file) => program.join(file),
            None => docs.join(name),
        };
        let from = source.join(name);
        let input = pinned(&from, hash, READ | DELETE)?;
        if input.metadata()?.len() != size {
            return Err(INVALID.into());
        }
        let (current, actual) = inspect(&target, READ)?;
        if actual == hash {
            pins.push(current);
        } else if actual
            == if initial.is_empty() {
                self_hash
            } else {
                initial
            }
        {
            changes.push((from, target, hash, input, current));
        } else {
            return Err(INVALID.into());
        }
    }
    // Complete preflight before modifying anything. Same-volume atomic
    // replacements, GUI last. A retry accepts only these two exact states.
    let image = program.join(FRONTEND);
    if changes.last().is_none_or(|m| m.1 != image) {
        return Err(INVALID.into());
    }
    for (from, target, hash, input, current) in changes {
        drop(current);
        fs::rename(from, &target)?;
        drop(input);
        pins.push(pinned(&target, hash, READ)?);
    }
    launch(&image, program).spawn()?;
    Ok(())
}

fn run() -> Result<()> {
    let image = env::current_exe()?;
    if image
        .file_name()
        .is_some_and(|s| s.eq_ignore_ascii_case(FRONTEND))
    {
        return start(image.parent().ok_or(INVALID)?, &image);
    }
    let (_worker, hash) = inspect(&image, READ)?;
    if image != worker_path(&hash)?
        || env::args_os().nth(1).as_deref() != Some(OsStr::new("--kico-114"))
    {
        return Err(INVALID.into());
    }
    let program = env::current_dir()?;
    let old = kico_recovery::pending(&program)?.ok_or(INVALID)?;
    // The 1.1.3 updater releases this lock after the real workspace RPC.
    // File creation is exclusive, including on simultaneous launches.
    let start = Instant::now();
    let _lock = loop {
        match OpenOptions::new()
            .create_new(true)
            .write(true)
            .share_mode(0)
            .custom_flags(0x04000000)
            .open(program.join(".itop-update.lock"))
        {
            Ok(lock) => break lock,
            Err(e)
                if matches!(e.raw_os_error(), Some(5 | 32 | 80 | 183))
                    && start.elapsed() < Duration::from_secs(10) =>
            {
                thread::sleep(Duration::from_millis(100))
            }
            Err(_) => {
                return Err(
                    "Ein Update läuft bereits oder der Programmordner ist gesperrt.".into(),
                );
            }
        }
    };
    let gui = pinned(&program.join(FRONTEND), &hash, READ)?;
    let result = transfer::receive().map_err(Into::into).and_then(|bytes| {
        drop(gui);
        install(&program, &hash, bytes)
    });
    if let Err(e) = result {
        // A newly launched recovery window can obscure even a topmost
        // warning. Acknowledge actual failures before launching it. An
        // explicit cancellation still returns to the old app immediately.
        if e.to_string() != "Download abgebrochen." {
            alert(&format!(
                "{e}\n\nMit OK öffnest du die gesicherte Version 1.1.3. Für einen neuen Versuch schließe sie und starte die App am bisherigen Ort."
            ));
        }
        old.fallback()?;
    }
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        if env::var_os("ITOP_UPDATE_STARTUP").is_none() {
            alert(&error.to_string());
        }
        std::process::exit(1);
    }
}

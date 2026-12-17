// The released 1.1.2 worker accepts exactly fourteen files, pins all of them
// across startup, and rolls them back unless the real backend opens the vault.
use super::{
    kico_recovery::{self, Recovery},
    kico_start::Progress,
};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, OpenOptions},
    io::{self, Write},
    os::windows::fs::{MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf},
    process::Command,
    sync::{Arc, atomic::Ordering::Relaxed},
    time::{Duration, Instant},
};

type Member = (&'static str, &'static [u8]);
macro_rules! resources {
    ($($name:literal),+) => {
        &[$(($name, include_bytes!(concat!(env!("ITOP_COMPAT_RESOURCES"), "/", $name)))),+]
    };
}
// Publish the executable last. The data source is the original authenticated
// Windows package. No executable paths are accepted from the network or JSON.
const EXTRA: &[Member] = resources!(
    "RDP-BUILD.json",
    "RDP-NOTICES.txt",
    "libcrypto-3-x64.dll",
    "libssl-3-x64.dll",
    "libwinpthread-1.dll",
    "libwinpr3.dll",
    "libfreerdp3.dll",
    "libfreerdp-client3.dll",
    "itop-rdp.exe"
);
const REPARSE: u32 = 0x400;

fn directory(path: &Path) -> io::Result<()> {
    for current in path.ancestors() {
        let info = fs::symlink_metadata(current)?;
        if !info.is_dir() || info.file_attributes() & REPARSE != 0 {
            return Err(io::Error::other("Umgeleiteter Programmordner"));
        }
    }
    Ok(())
}

fn matches(path: &Path, bytes: &[u8]) -> bool {
    fs::symlink_metadata(path).is_ok_and(|info| {
        info.is_file()
            && info.file_attributes() & REPARSE == 0
            && info.len() == bytes.len() as u64
            && fs::read(path).is_ok_and(|data| data == bytes)
    })
}

pub(super) struct Upgrade {
    created: Vec<(PathBuf, &'static [u8])>,
    waiting: bool,
    recovery: Option<Recovery>,
    lock: Option<fs::File>,
}
impl Upgrade {
    fn install(&mut self, program: &Path) -> io::Result<()> {
        directory(program)?;
        let packaged = program
            .file_name()
            .is_some_and(|s| s.eq_ignore_ascii_case("IT-Organizer-Pro"));
        // Follow the old updater's choice of the metadata directory, including
        // standalone copies. Never create an arbitrary missing parent folder.
        let docs = match program.parent() {
            Some(parent)
                if packaged
                    && matches(
                        &parent.join("build-status.json"),
                        include_bytes!(concat!(
                            env!("ITOP_COMPAT_RESOURCES"),
                            "/build-status.json"
                        )),
                    ) =>
            {
                parent.to_owned()
            }
            _ => program.join(".itop-release-info"),
        };
        let mut missing = Vec::new();
        for &(name, data) in EXTRA {
            let path = if name == "RDP-BUILD.json" {
                docs.join(name)
            } else {
                program.join(name)
            };
            // A portable copy of just the populated program directory needs
            // neither a new folder nor write access to its parent.
            if name == "RDP-BUILD.json" && !docs.try_exists()? && !self.waiting {
                continue;
            }
            if name == "RDP-BUILD.json" {
                directory(&docs)?;
            }
            match fs::symlink_metadata(&path) {
                Ok(_) if matches(&path, data) => (),
                Err(e) if e.kind() == io::ErrorKind::NotFound => missing.push((path, data)),
                Err(e) => return Err(e),
                _ => {
                    return Err(io::Error::other(format!(
                        "Datei bereits anderweitig belegt: {name}"
                    )));
                }
            }
        }
        for (index, (path, data)) in missing.into_iter().enumerate() {
            let tmp = path.with_file_name(format!(".itop-rdp-{}-{index}.tmp", std::process::id()));
            let mut file = OpenOptions::new()
                .create_new(true)
                .write(true)
                .share_mode(0)
                .open(&tmp)?;
            let write = file.write_all(data).and_then(|_| file.sync_all());
            drop(file);
            // Use Windows MoveFileW without replacement on every filesystem.
            let result = write.and_then(|_| install_new(&tmp, &path));
            if result.is_err() {
                let _ = fs::remove_file(&tmp);
            }
            result?;
            self.created.push((path.clone(), data));
            if !matches(&path, data) {
                return Err(io::Error::other(
                    "RDP-Datei wurde beim Installieren verändert",
                ));
            }
        }
        Ok(())
    }

    pub(super) fn commit(&mut self) {
        self.created.clear();
        self.waiting = false;
        if let Some(recovery) = self.recovery.take() {
            recovery.commit();
        }
        self.lock.take();
    }

    pub(super) fn backend_stopped(&mut self) {
        if self.waiting {
            self.clean();
            // The original worker handles early errors and restarts 1.1.2.
            std::process::exit(1);
        }
        if let Some(recovery) = self.recovery.take() {
            self.clean();
            if recovery.fallback().is_ok() {
                std::process::exit(1);
            }
        }
    }

    // Only the verified 1.1.2 backend may acknowledge the old worker during
    // a slow download. Keep a working copy until the new backend itself answers.
    fn keep_previous(&mut self, program: &Path, progress: &Progress) -> Result<(), String> {
        if !self.waiting {
            return Ok(());
        }
        let backup = kico_recovery::stage(program)?;
        if let Err(error) = backup.confirm() {
            backup.commit();
            return Err(error);
        }
        self.recovery = Some(backup);
        self.waiting = false;
        progress.recovery_ready.store(true, Relaxed);
        Ok(())
    }

    fn clean(&mut self) {
        for (path, bytes) in self.created.drain(..).rev() {
            if matches(&path, bytes) {
                let _ = fs::remove_file(path);
            }
        }
    }
}

impl Drop for Upgrade {
    fn drop(&mut self) {
        self.clean();
    }
}

fn install_new(from: &Path, to: &Path) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn MoveFileW(from: *const u16, to: *const u16) -> i32;
    }
    let wide = |s: &Path| s.as_os_str().encode_wide().chain([0]).collect::<Vec<_>>();
    // SAFETY: Both NUL-terminated buffers live for this synchronous call.
    if unsafe { MoveFileW(wide(from).as_ptr(), wide(to).as_ptr()) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

// A crash closes the delete-on-close handle. A second simultaneous launch
// cannot alter the first one's rollback state, even in a different session.
fn lock(program: &Path) -> Result<fs::File, String> {
    let dir = super::kico_runtime::cache_parent()?;
    let id = Sha256::digest(program.as_os_str().as_encoded_bytes().to_ascii_lowercase());
    OpenOptions::new()
        .create_new(true)
        .write(true)
        .share_mode(0)
        .custom_flags(0x04000000) // FILE_FLAG_DELETE_ON_CLOSE
        .open(dir.join(format!("startup-{id:x}.lock")))
        .map_err(|e| {
            format!("Der Programmstart läuft bereits oder konnte nicht gesperrt werden. {e}")
        })
}

pub(super) fn prepare(
    frontend: &Path,
    cmd: &mut Command,
    progress: &Arc<Progress>,
) -> Result<Upgrade, String> {
    let mut upgrade = Upgrade {
        created: Vec::new(),
        waiting: std::env::var("ITOP_UPDATE_STARTUP")
            .is_ok_and(|s| s.len() == 32 && s.bytes().all(|b| b.is_ascii_hexdigit())),
        recovery: None,
        lock: None,
    };
    let program = frontend
        .parent()
        .ok_or("Ungültiger Windows-Installationspfad")?;
    let started = Instant::now();
    let mut setup = || -> Result<(), String> {
        upgrade.lock = Some(lock(program)?);
        if !upgrade.waiting {
            upgrade.recovery = kico_recovery::pending(program)?;
            progress
                .recovery_ready
                .store(upgrade.recovery.is_some(), Relaxed);
        }
        super::kico_runtime::configure(cmd, progress, || {
            if started.elapsed() >= Duration::from_secs(12) {
                upgrade.keep_previous(program, progress)?;
            }
            Ok(())
        })?;
        if !upgrade.waiting {
            cmd.env_remove("ITOP_UPDATE_STARTUP");
        }
        upgrade
            .install(program)
            .map_err(|e| format!("RDP-Modul konnte nicht vorbereitet werden: {e}"))
    };
    if let Err(message) = setup() {
        upgrade.backend_stopped();
        return Err(message);
    }
    Ok(upgrade)
}

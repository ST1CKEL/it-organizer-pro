// The complete Windows package already includes the RDP module. A backup
// taken by the 1.1.3 starter survives until this backend opens the workspace.
use super::{
    kico_recovery::{self, Recovery},
    kico_start::Progress,
};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, OpenOptions},
    os::windows::fs::OpenOptionsExt,
    path::Path,
    process::Command,
    sync::{Arc, atomic::Ordering::Relaxed},
};

pub(super) struct Upgrade {
    waiting: bool,
    recovery: Option<Recovery>,
    lock: Option<fs::File>,
}
impl Upgrade {
    pub(super) fn commit(&mut self) {
        self.waiting = false;
        if let Some(recovery) = self.recovery.take() {
            recovery.commit();
        }
        self.lock.take();
    }

    pub(super) fn backend_stopped(&mut self) {
        if self.waiting {
            // The original worker handles early errors and restarts the previous version.
            std::process::exit(1);
        }
        if let Some(recovery) = self.recovery.take() {
            if recovery.fallback().is_ok() {
                std::process::exit(1);
            }
        }
    }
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
        waiting: std::env::var("ITOP_UPDATE_STARTUP")
            .is_ok_and(|s| s.len() == 32 && s.bytes().all(|b| b.is_ascii_hexdigit())),
        recovery: None,
        lock: None,
    };
    let program = frontend
        .parent()
        .ok_or("Ungültiger Windows-Installationspfad")?;
    let mut setup = || -> Result<(), String> {
        upgrade.lock = Some(lock(program)?);
        if !upgrade.waiting {
            upgrade.recovery = kico_recovery::pending(program)?;
            progress
                .recovery_ready
                .store(upgrade.recovery.is_some(), Relaxed);
        }
        super::kico_runtime::configure(cmd, progress, || Ok(()))?;
        if !upgrade.waiting {
            cmd.env_remove("ITOP_UPDATE_STARTUP");
        }
        Ok(())
    };
    if let Err(message) = setup() {
        upgrade.backend_stopped();
        return Err(message);
    }
    Ok(upgrade)
}

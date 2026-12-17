//! A verified, temporary copy of the user's own Windows 1.1.3 files.
//! The old updater discards old-N after the first successful workspace status.
use sha2::{Digest, Sha256};
use std::{
    env,
    fs::{self, File, OpenOptions},
    io::{self, BufRead, BufReader, Read, Write},
    os::windows::{
        fs::{MetadataExt, OpenOptionsExt},
        process::CommandExt,
    },
    path::{Component, Path, PathBuf, Prefix},
    process::{Command, Stdio},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

// Index is the old-N number in WindowsUpdatePackage, not ZIP order.
// Windows x64 1.1.3 release, relative to windows-x64/. KICO installs the
// very same nine RDP files from its signed frontend resources.
// GitHub ZIP b188fdbe899f673c0be3da058f61bea7932fe6a5adc861e878ec8a7ecfa1785a.
#[rustfmt::skip]
const MEMBERS: &[(&str, u64, &str)] = &[
    ("LICENSE", 1077, "a7fa3da168f72dda54df79ba3d71eb2afc79d6407bc8110341d493ea36067b59"),
    ("LIESMICH.md", 56401, "dc568a136c20e18d531c79e7fb5b7f24e6f0b5242e4b8069c67c21bd7052d275"),
    ("licenses/LICENSE", 4455, "247e53fb5d6b68dc17378023ec238f32c98f2bf4c1c3690b7a2f7d3906f2ff73"),
    ("licenses/NotoEmoji-OFL.txt", 4386, "40238fdffed4d41ea30722dd6581ad078d62a71e49f70a0c29e09983fe63159d"),
    ("licenses/SourceCodePro-LICENSE.md", 4566, "7c940e28a5388e9bba866cf0e408edda45fe0899ba98665b8f6ab31dc5e4b8ff"),
    ("licenses/THIRD-PARTY-NOTICES.txt", 4777380, "7e53a6cef54e223fcee4e058a7b4eec47d0ceac9b0f095aebd15eaaa5fe04eb6"),
    ("licenses/UnicodeFallback-OFL.txt", 4451, "2fdaf163269bdb8aacaf41c1441044747abce06fba74281da00a25cb71e26507"),
    ("BUILD-INFO.json", 307, "020c0f0ea1a95266c259b9fea3610ea264f9f3ff97a4c68e5413ae6b0c4f86ee"),
    ("build-status.json", 342, "787abdc74b604dba0fd7c9dbbb2e6c22470fada80466e28ddc22e5e44da06da6"),
    ("IT-Organizer-Pro/itop-key-export.exe", 3038024, "c4ffe7decdb4717c6f35d51613653bbfa7e8838a8e78227a21ba5ac0165c3a79"),
    ("IT-Organizer-Pro/itop-legacy-import.exe", 2350920, "de17ddb27507f249a6a3cfa8283d6f8cfd47eb1d7d0a741f65c934b394184e1d"),
    ("IT-Organizer-Pro/itop-team-crypto.exe", 2430792, "caa0552d6965f1a0b37bd637bf7325f396b28188d0689bad7870b340886d7b1f"),
    ("IT-Organizer-Pro/Organizer.Backend.exe", 6835552, "c48b8adfdb2947c27070580892ea33b8d95c339085c7e15c57c837cfc196b4c8"),
    ("IT-Organizer-Pro/IT-Organizer-Pro.exe", 28221256, "5c11a6ed698c9eb5e79e1941a840399fd8c2004452f5c434c225a268d9751565"),
    ("RDP-BUILD.json", 3008, "46c6b17869f708c08c7d29a84900b0518dce7fa816aaf96316a985ebf40b3e85"),
    ("IT-Organizer-Pro/RDP-NOTICES.txt", 68319, "af5f1d946323215064a38e17ee6769d917ed1ec9d66067ca01fd748714ad3951"),
    ("IT-Organizer-Pro/itop-rdp.exe", 42640, "ecce92ee98810999b082d88187243ffdaddd9298729a785fccec0317ac0e9a62"),
    ("IT-Organizer-Pro/libfreerdp3.dll", 2923456, "c9be7cd3962c07a659cce7d4c558a81f0508e06bcde6c3f702df08ed3a69d134"),
    ("IT-Organizer-Pro/libfreerdp-client3.dll", 345736, "b2bbf6c208974f31f50248625c090b48274db47098c9a35a7c6d525ea39358ea"),
    ("IT-Organizer-Pro/libwinpr3.dll", 991400, "949d6c3bafa552724f7aeb4c225f3e0a1a7f25f8f4d9a200cefb75260235f1b8"),
    ("IT-Organizer-Pro/libcrypto-3-x64.dll", 5415032, "384c57f0e2478ae51c9df95725f7da05e009ece37dffa7b68c36e19b97e93294"),
    ("IT-Organizer-Pro/libssl-3-x64.dll", 970488, "871a0ded8c65cdd8657bede1e9d8d048402d521587573280742e93fe43a62c09"),
    ("IT-Organizer-Pro/libwinpthread-1.dll", 85672, "87398e6b9b5d80d960ebf0211dcb6765cd01c8d55a7a976d0577813c9921ad2f"),
];
const FRONTEND: usize = 13;

// Authenticate a coherent release, not a combination of interchangeable
// files. Only the frontend and three documents changed between packages.
#[derive(Clone, Copy)]
enum Edition {
    GitHub,
    Kico,        // 4c946513ae93f1e4bbdcb3af095a6906cff2b8aba20ceaa7968b9f538808f602
    KicoInitial, // 4eff975ca6c7b1f83f87517de457c3c579a54d00e7d8601f83f5657ca7d4fa3d
}

impl Edition {
    #[rustfmt::skip]
    fn pin(self, index: usize) -> (u64, &'static str) {
        use Edition::*;
        match (self, index) {
            (Kico, 1) => (57693, "f91592d86b0d23ea233a9c15f553b837188d3f2a5e99e58c526606bcc7d495c1"),
            (Kico | KicoInitial, 5) => (4845701, "81377e53e24ccc08ee2723999c5f4c484739b4288fbc98915524394b545e1e26"),
            (Kico, 7) => (2239, "57c7bcfd74237ef399dbd123359040d875bb929683521a0c0538b4aeae087ce9"),
            (Kico, FRONTEND) => (39268168, "e92d50f564389a56e497d5cd28187b233c87a18b6ec7db24121d9f20f705c1b5"),
            (KicoInitial, 1) => (57233, "dc348bea6c89793c4d9a779c4dbdf71566e455826a0514f28574a98692c5230a"),
            (KicoInitial, 7) => (1963, "fd13966dc77ddb9b5c1c6bd7771a2aa3a49b21c320e17c7b5cff46ea8431543b"),
            (KicoInitial, FRONTEND) => (39271240, "5479cad1a4c18fff9de7e803c81c608ae421c76f8ba5cb788757775bb237c70e"),
            _ => (MEMBERS[index].1, MEMBERS[index].2),
        }
    }

    fn from_image(path: &Path) -> io::Result<Self> {
        // Length selects the candidate only. verified() authenticates every
        // file, including the frontend, before any use.
        let info = fs::symlink_metadata(path)?;
        if !info.is_file() || info.file_attributes() & REPARSE != 0 {
            return Err(io::Error::other(INVALID));
        }
        [Self::GitHub, Self::Kico, Self::KicoInitial]
            .into_iter()
            .find(|candidate| candidate.pin(FRONTEND).0 == info.len())
            .ok_or_else(|| io::Error::other(INVALID))
    }
}

const PROGRAM: &str = "IT-Organizer-Pro";
const REPARSE: u32 = 0x400;
const INVALID: &str = "Die Sicherung von IT-Organizer Pro 1.1.3 fehlt oder wurde verändert.";

pub(super) struct Recovery {
    root: PathBuf,
    edition: Edition,
}

fn directory(path: &Path) -> io::Result<()> {
    for parent in path.ancestors() {
        let info = fs::symlink_metadata(parent)?;
        if !info.is_dir() || info.file_attributes() & REPARSE != 0 {
            return Err(io::Error::other(INVALID));
        }
    }
    Ok(())
}

fn location(program: &Path) -> io::Result<PathBuf> {
    directory(program)?;
    let dirs = directories::BaseDirs::new().ok_or_else(|| io::Error::other(INVALID))?;
    let mut path = dirs.data_local_dir().to_owned();
    if !path.is_absolute()
        || !matches!(path.components().next(), Some(Component::Prefix(p)) if matches!(p.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_)))
    {
        return Err(io::Error::other(INVALID));
    }
    directory(&path)?;
    for folder in ["StickelbroeckLabs", "ITOrganizerProRecovery"] {
        path.push(folder);
        match fs::create_dir(&path) {
            Err(e) if e.kind() != io::ErrorKind::AlreadyExists => return Err(e),
            _ => directory(&path)?,
        }
    }
    let id = Sha256::digest(program.as_os_str().as_encoded_bytes().to_ascii_lowercase());
    Ok(path.join(format!("{id:x}-1.1.3")))
}

// No writes or replacement while the contents are copied or an image is started.
fn verified(path: &Path, index: usize, edition: Edition) -> io::Result<(File, Vec<u8>)> {
    let (size, hash) = edition.pin(index);
    let mut file = OpenOptions::new()
        .read(true)
        .share_mode(1)
        .custom_flags(0x00200000) // FILE_FLAG_OPEN_REPARSE_POINT
        .open(path)?;
    let info = file.metadata()?;
    if !info.is_file() || info.file_attributes() & REPARSE != 0 || info.len() != size {
        return Err(io::Error::other(INVALID));
    }
    let mut bytes = vec![0; size as usize];
    file.read_exact(&mut bytes)?;
    if format!("{:x}", Sha256::digest(&bytes)) != hash {
        return Err(io::Error::other(INVALID));
    }
    Ok((file, bytes))
}

fn token(s: &str) -> bool {
    s.len() == 32 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

fn active_update() -> bool {
    env::var("ITOP_UPDATE_STARTUP").is_ok_and(|s| token(&s))
        && env::var_os("ITOP_DATA_DIR").is_some_and(|p| Path::new(&p).is_absolute())
}

fn source(program: &Path) -> io::Result<PathBuf> {
    let mut found = None;
    for entry in fs::read_dir(program)? {
        let entry = entry?;
        if entry
            .file_name()
            .to_str()
            .and_then(|s| s.strip_prefix(".itop-update-"))
            .is_some_and(token)
        {
            directory(&entry.path())?;
            if found.replace(entry.path()).is_some() {
                return Err(io::Error::other(INVALID));
            }
        }
    }
    found.ok_or_else(|| io::Error::other(INVALID))
}

fn message(err: io::Error) -> String {
    format!("Wiederherstellung von 1.1.3: {err}")
}

pub(super) fn stage(program: &Path) -> Result<Recovery, String> {
    if !active_update() {
        return Err(INVALID.into());
    }
    let root = location(program).map_err(message)?;
    let old = source(program).map_err(message)?;
    let edition = Edition::from_image(&old.join(format!("old-{FRONTEND}"))).map_err(message)?;
    let temp = Recovery {
        edition,
        root: root.with_extension(format!("tmp-{}", std::process::id())),
    };
    fs::create_dir(&temp.root).map_err(message)?;
    let copy = || -> io::Result<()> {
        directory(&temp.root)?;
        for dir in [PROGRAM, "licenses"] {
            fs::create_dir(temp.root.join(dir))?;
            directory(&temp.root.join(dir))?;
        }
        let mut copied = 0;
        for (index, &(name, _, _)) in MEMBERS.iter().enumerate() {
            let from = old.join(format!("old-{index}"));
            // Standalone installations need not have the original documentation.
            let (_, bytes) = match verified(&from, index, edition) {
                Err(e)
                    if e.kind() == io::ErrorKind::NotFound
                        && !name.starts_with("IT-Organizer-Pro/") =>
                {
                    continue;
                }
                other => other?,
            };
            let mut out = OpenOptions::new()
                .create_new(true)
                .write(true)
                .share_mode(0)
                .open(temp.root.join(name))?;
            out.write_all(&bytes)?;
            out.sync_all()?;
            copied += 1;
        }
        // Reject incomplete packaged metadata before publishing a backup.
        if !matches!(copied, 13 | 23) {
            return Err(io::Error::other(INVALID));
        }
        // On Windows a directory rename cannot replace an existing directory.
        fs::rename(&temp.root, &root)
    };
    if let Err(e) = copy() {
        temp.clean();
        return Err(message(e));
    }
    Ok(Recovery { root, edition })
}

pub(super) fn pending(program: &Path) -> Result<Option<Recovery>, String> {
    let root = location(program).map_err(message)?;
    match fs::symlink_metadata(&root) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(message(e)),
        Ok(_) => {
            directory(&root.join(PROGRAM)).map_err(message)?;
            let edition = Edition::from_image(&root.join(MEMBERS[FRONTEND].0)).map_err(message)?;
            let recovery = Recovery { root, edition };
            recovery.pin().map_err(message)?;
            Ok(Some(recovery))
        }
    }
}

impl Recovery {
    fn pin(&self) -> io::Result<Vec<File>> {
        let mut files = vec![];
        let mut program_files = 0;
        for folder in ["", "licenses", PROGRAM] {
            let dir = self.root.join(folder);
            directory(&dir)?;
            for item in fs::read_dir(&dir)? {
                let item = item?;
                if folder.is_empty()
                    && (item.file_name() == PROGRAM || item.file_name() == "licenses")
                {
                    continue;
                }
                let relative = Path::new(folder).join(item.file_name());
                let index = MEMBERS
                    .iter()
                    .position(|&(name, _, _)| Path::new(name) == relative)
                    .ok_or_else(|| io::Error::other(INVALID))?;
                files.push(verified(&item.path(), index, self.edition)?.0);
                if folder == PROGRAM {
                    program_files += 1;
                }
            }
        }
        // Six EXEs, six DLLs and the RDP notices must be present even for
        // standalone installations that shipped without the metadata folder.
        if program_files != 13 || !matches!(files.len(), 13 | 23) {
            return Err(io::Error::other(INVALID));
        }
        Ok(files)
    }

    pub(super) fn confirm(&self) -> Result<(), String> {
        if !active_update() {
            return Err(INVALID.into());
        }
        let _pins = self.pin().map_err(message)?;
        let dir = self.root.join(PROGRAM);
        // The 1.1.3 worker inherits DOTNET_ROOT_X64 from the running backend
        // (verified private KICO runtime or the system installation). Preserve
        // that environment for this probe. Never persist an executable path.
        let mut child = Command::new(dir.join("Organizer.Backend.exe"))
            .current_dir(dir)
            .arg("--data-dir")
            .arg(env::var_os("ITOP_DATA_DIR").ok_or(INVALID)?)
            .env("ITOP_FRONTEND_PID", std::process::id().to_string())
            .env_remove("ITOP_BACKEND")
            .creation_flags(0x08000000)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(message)?;
        let (tx, rx) = mpsc::channel();
        let output = child.stdout.take().unwrap();
        thread::spawn(move || {
            // The old backend sends its own health event only after a real
            // status RPC. Ignore any workspace notifications preceding it.
            for line in BufReader::new(output.take(1_048_576))
                .lines()
                .map_while(Result::ok)
            {
                if let Ok(value) = serde_json::from_str::<serde_json::Value>(&line)
                    && value["id"] == 1
                {
                    let _ = tx.send(
                        value["ok"] == true && value["result"]["workspace"]["version"] == "1.1.3",
                    );
                    break;
                }
            }
        });
        let mut input = child.stdin.take().unwrap();
        let ok = input
            .write_all(b"{\"id\":1,\"method\":\"status\",\"args\":{}}\n")
            .is_ok()
            && rx.recv_timeout(Duration::from_secs(10)) == Ok(true);
        drop(input);
        // The old backend signals its worker just after writing the status.
        // Once it replied successfully, even a shutdown failure must not
        // cause us to discard the only remaining recovery copy.
        let stopping = Instant::now();
        while ok && stopping.elapsed() < Duration::from_secs(3) {
            match child.try_wait() {
                Ok(Some(_)) => return Ok(()),
                Ok(None) => thread::sleep(Duration::from_millis(40)),
                _ => break,
            }
        }
        let _ = child.kill();
        let _ = child.wait();
        if ok {
            Ok(())
        } else {
            Err("Der Arbeitsbereich konnte mit 1.1.3 nicht bestätigt werden.".into())
        }
    }

    pub(super) fn fallback(&self) -> Result<(), String> {
        let _pins = self.pin().map_err(message)?;
        let dir = self.root.join(PROGRAM);
        Command::new(dir.join("IT-Organizer-Pro.exe"))
            .current_dir(dir)
            .env_remove("ITOP_BACKEND")
            .env_remove("ITOP_UPDATE_STARTUP")
            .env_remove("ITOP_FRONTEND_PID")
            .spawn()
            .map_err(message)?;
        Ok(())
    }

    pub(super) fn commit(&self) {
        // A crash or a scanner blocking deletion must not leave a partial
        // backup at the name used by pending(). Only retire a verified copy.
        if self.pin().is_err() {
            return;
        }
        let retired = Recovery {
            edition: self.edition,
            root: self
                .root
                .with_extension(format!("done-{}", std::process::id())),
        };
        if fs::rename(&self.root, &retired.root).is_ok() {
            retired.clean();
        }
    }

    fn clean(&self) {
        // Never recurse into an unexpected directory or delete unrecognised data.
        if directory(&self.root).is_err() {
            return;
        }
        for (index, &(name, _, _)) in MEMBERS.iter().enumerate() {
            let path = self.root.join(name);
            if directory(path.parent().unwrap()).is_ok()
                && verified(&path, index, self.edition).is_ok()
            {
                let _ = fs::remove_file(path);
            }
        }
        for dir in ["licenses", PROGRAM] {
            let path = self.root.join(dir);
            if directory(&path).is_ok() {
                let _ = fs::remove_dir(path);
            }
        }
        let _ = fs::remove_dir(&self.root);
    }
}

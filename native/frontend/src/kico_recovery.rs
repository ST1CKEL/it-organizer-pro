//! A verified, temporary copy of the user's own Windows 1.1.2 files.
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
// Signed IT-Organizer-Pro-1.1.2-windows-x86_64.zip, relative to windows-x64/.
#[rustfmt::skip]
const MEMBERS: &[(&str, u64, &str)] = &[
    ("LICENSE", 1077, "a7fa3da168f72dda54df79ba3d71eb2afc79d6407bc8110341d493ea36067b59"),
    ("LIESMICH.md", 6545, "6efaeaa5ac11612016614a6857e598074b4fcad5b02f38ee6e1f902d20d66925"),
    ("licenses/LICENSE", 4364, "67414d7bd2dee0381d21f9dea43c2653972967a64402e7579f9a0f6c3a47c938"),
    ("licenses/NotoEmoji-OFL.txt", 4329, "4d5ca8a68ce8fca191f0170b96122f668f4814f6ec1cf0993e1f82c9660a6789"),
    ("licenses/SourceCodePro-LICENSE.md", 4566, "7c940e28a5388e9bba866cf0e408edda45fe0899ba98665b8f6ab31dc5e4b8ff"),
    ("licenses/THIRD-PARTY-NOTICES.txt", 3200858, "47d3156ed1dbf9b8b57da72ac846d6245ba7cf37024bab4f4bf15ec9f0edfd8b"),
    ("licenses/UnicodeFallback-OFL.txt", 4451, "2fdaf163269bdb8aacaf41c1441044747abce06fba74281da00a25cb71e26507"),
    ("BUILD-INFO.json", 186, "fd26a586733bcdebae42af1b0d3c43df021858da28990d5bcb223e1b00ac8fd4"),
    ("build-status.json", 342, "5a8714a9286c3ef0953a3ab3e3455e8a14f0c809379ad9e5a6fcaac05679916a"),
    ("IT-Organizer-Pro/itop-key-export.exe", 673096, "17b78c05ed465d2c7a48f4dfa29b2155cf62a265f901401f1cf46c2859084718"),
    ("IT-Organizer-Pro/itop-legacy-import.exe", 809800, "ef9d5e901f8e1929b57faeaf2ad61304aec611f35afb5bd876112802c1d3882e"),
    ("IT-Organizer-Pro/itop-team-crypto.exe", 958792, "f1b928b73aee1ea5cd8a1930146cd13c055620865ed3c0a188513072857a32f7"),
    ("IT-Organizer-Pro/Organizer.Backend.exe", 40707112, "ca55a53b4e5ce1c48889047a8089e3fc8da35546d94c19db94b5266b4c89f50f"),
    ("IT-Organizer-Pro/IT-Organizer-Pro.exe", 26616648, "051f62e76f3b410c51d58663ba16571265d1a6b34ac2aec781e19a657eb08d03"),
];

const PROGRAM: &str = "IT-Organizer-Pro";
const REPARSE: u32 = 0x400;
const INVALID: &str = "Die Sicherung von IT-Organizer Pro 1.1.2 fehlt oder wurde verändert.";

pub(super) struct Recovery {
    root: PathBuf,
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
    Ok(path.join(format!("{id:x}-1.1.2")))
}

// No writes or replacement while the contents are copied or an image is started.
fn verified(path: &Path, index: usize) -> io::Result<(File, Vec<u8>)> {
    let (_, size, hash) = MEMBERS[index];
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
    format!("Wiederherstellung von 1.1.2: {err}")
}

pub(super) fn stage(program: &Path) -> Result<Recovery, String> {
    if !active_update() {
        return Err(INVALID.into());
    }
    let root = location(program).map_err(message)?;
    let old = source(program).map_err(message)?;
    let temp = Recovery {
        root: root.with_extension(format!("tmp-{}", std::process::id())),
    };
    fs::create_dir(&temp.root).map_err(message)?;
    let copy = || -> io::Result<()> {
        directory(&temp.root)?;
        for dir in [PROGRAM, "licenses"] {
            fs::create_dir(temp.root.join(dir))?;
            directory(&temp.root.join(dir))?;
        }
        for (index, &(name, _, _)) in MEMBERS.iter().enumerate() {
            let from = old.join(format!("old-{index}"));
            // Standalone installations need not have the original documentation.
            let (_, bytes) = match verified(&from, index) {
                Err(_) if !name.ends_with(".exe") => continue,
                other => other?,
            };
            let mut out = OpenOptions::new()
                .create_new(true)
                .write(true)
                .share_mode(0)
                .open(temp.root.join(name))?;
            out.write_all(&bytes)?;
            out.sync_all()?;
        }
        // On Windows a directory rename cannot replace an existing directory.
        fs::rename(&temp.root, &root)
    };
    if let Err(e) = copy() {
        temp.clean();
        return Err(message(e));
    }
    Ok(Recovery { root })
}

pub(super) fn pending(program: &Path) -> Result<Option<Recovery>, String> {
    let root = location(program).map_err(message)?;
    match fs::symlink_metadata(&root) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(message(e)),
        Ok(_) => {
            let recovery = Recovery { root };
            recovery.pin().map_err(message)?;
            Ok(Some(recovery))
        }
    }
}

impl Recovery {
    fn pin(&self) -> io::Result<Vec<File>> {
        let mut files = vec![];
        let mut executables = 0;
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
                files.push(verified(&item.path(), index)?.0);
                if folder == PROGRAM {
                    executables += 1;
                }
            }
        }
        if executables != 5 {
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
                    let _ = tx.send(value["ok"] == true);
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
            Err("Der Arbeitsbereich konnte mit 1.1.2 nicht bestätigt werden.".into())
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
            if directory(path.parent().unwrap()).is_ok() && verified(&path, index).is_ok() {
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

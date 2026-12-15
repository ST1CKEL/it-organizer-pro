//! Local prefill for new servers. Never pass the file or its contents to a client or the backend.
use super::{Form, design, egui, json};
use std::fs::{self, OpenOptions};
use std::io::Read;
use std::net::Ipv6Addr;
use std::path::{Component, Path};
use zeroize::Zeroizing;

const LIMIT: usize = 256 * 1024;
const LOCAL: &str = "Bitte eine lokale .rdp-Datei ohne Verknüpfungen auswählen.";
const LARGE: &str = "Die .rdp-Datei darf höchstens 256 KiB groß sein.";
const FORMAT: &str = "Die .rdp-Datei ist ungültig oder enthält widersprüchliche Angaben.";
const GATEWAY: &str = "Diese Datei enthält Gateway- oder Vermittlungsvorgaben. Bitte Server und RD-Gateway manuell einrichten und im RDP-Profil zuordnen.";
const ENCODING: &str = "Bitte eine .rdp-Datei in UTF-8 oder UTF-16 wählen.";
type Result<T> = std::result::Result<T, &'static str>;

pub(super) fn button(form: &mut Form, ui: &mut egui::Ui) {
    let pick = ui
        .button((
            design::Icon::Folder.atom(16.),
            "Aus .rdp-Datei übernehmen …",
        ))
        .on_hover_text(
            "Ersetzt Name, Adresse, Protokoll, Port und Benutzer. Die Sammlung bleibt erhalten.",
        );
    if pick.clicked()
        && let Some(path) = rfd::FileDialog::new()
            .set_title("Lokale .rdp-Datei auswählen")
            .add_filter("Remotedesktop", &["rdp", "RDP"])
            .pick_file()
    {
        match read(&path) {
            Ok(draft) => draft.apply(form),
            Err(error) => {
                form.confirmed = false;
                form.notice = None;
                form.report_error(format!("Nichts übernommen. {error}"));
            }
        }
    }
}

struct Draft {
    name: String,
    host: String,
    port: u16,
    user: String,
}

impl Draft {
    fn apply(self, form: &mut Form) {
        for field in &mut form.fields {
            field.value = match field.name.as_str() {
                "name" => self.name.clone(),
                "host" => self.host.clone(),
                "port" => self.port.to_string(),
                "protocol" => "RDP".into(),
                "user" => {
                    field.advanced = false;
                    self.user.clone()
                }
                "keyId" => String::new(),
                _ => continue,
            };
        }
        form.error.clear();
        form.notice = Some("Nur Name, Ziel, Port und Benutzer wurden übernommen. Passwörter, Befehle und Freigaben bleiben unberücksichtigt.".into());
        form.confirmation =
            Some("Ich habe Ziel und Benutzer für die Direktverbindung geprüft.".into());
        form.confirmed = false;
    }
}

#[cfg(target_os = "linux")]
fn local_volume(path: &Path) -> bool {
    // Check the mount table before probing the path, including network and automount parents.
    let Ok(table) = fs::read_to_string("/proc/self/mountinfo") else {
        return false;
    };
    let mut found = false;
    for line in table.lines() {
        let Some((info, fs)) = line.split_once(" - ") else {
            return false;
        };
        let Some(mount) = info.split_ascii_whitespace().nth(4) else {
            return false;
        };
        let mount = mount
            .replace("\\040", " ")
            .replace("\\011", "\t")
            .replace("\\012", "\n")
            .replace("\\134", "\\");
        if path.starts_with(mount) {
            found = true;
            if !matches!(
                fs.split_ascii_whitespace().next(),
                Some(
                    "ext2"
                        | "ext3"
                        | "ext4"
                        | "btrfs"
                        | "xfs"
                        | "tmpfs"
                        | "overlay"
                        | "zfs"
                        | "f2fs"
                        | "exfat"
                        | "vfat"
                        | "ntfs3"
                        | "squashfs"
                )
            ) {
                return false;
            }
        }
    }
    found
}

#[cfg(target_os = "windows")]
fn local_volume(path: &Path) -> bool {
    use std::path::Prefix;
    let Some(Component::Prefix(prefix)) = path.components().next() else {
        return false;
    };
    let Prefix::Disk(letter) = prefix.kind() else {
        return false;
    };
    // Exclude UNC and device paths, alternate streams and network drives.
    if path
        .components()
        .any(|c| matches!(c, Component::Normal(name) if name.as_encoded_bytes().contains(&b':')))
    {
        return false;
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetDriveTypeW(root: *const u16) -> u32;
    }
    let root = [letter as u16, b':' as u16, b'\\' as u16, 0];
    // SAFETY: root is a NUL-terminated drive root, alive for this synchronous call.
    matches!(unsafe { GetDriveTypeW(root.as_ptr()) }, 2 | 3 | 5 | 6)
}

#[cfg(target_os = "macos")]
fn local_volume(path: &Path) -> bool {
    // Only the startup volume and its APFS data volume. Avoid probing network mounts.
    !["/Volumes", "/Network", "/net", "/home"]
        .iter()
        .any(|p| path.starts_with(p))
}

fn allowed_entry(metadata: &fs::Metadata) -> bool {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::fs::MetadataExt;
        // Reparse points, offline files and cloud placeholders can redirect or fetch data.
        if metadata.file_attributes() & (0x400 | 0x1000 | 0x40000 | 0x400000) != 0 {
            return false;
        }
    }
    #[cfg(target_os = "macos")]
    {
        use std::os::{macos::fs::MetadataExt as _, unix::fs::MetadataExt};
        // SF_DATALESS marks cloud placeholders whose contents require fetching.
        if metadata.st_flags() & 0x40000000 != 0
            || !["/", "/System/Volumes/Data"]
                .iter()
                .any(|p| fs::metadata(p).is_ok_and(|volume| metadata.dev() == volume.dev()))
        {
            return false;
        }
    }
    !metadata.is_symlink()
}

fn read(path: &Path) -> Result<Draft> {
    if !path.is_absolute()
        || !path
            .extension()
            .is_some_and(|s| s.eq_ignore_ascii_case("rdp"))
        || path.as_os_str().as_encoded_bytes().starts_with(b"//")
        || path.components().any(|c| c == Component::ParentDir)
        || !local_volume(path)
    {
        return Err(LOCAL);
    }
    let mut current = std::path::PathBuf::new();
    for component in path.components() {
        current.push(component);
        if matches!(component, Component::Normal(_))
            && !allowed_entry(&fs::symlink_metadata(&current).map_err(|_| LOCAL)?)
        {
            return Err(LOCAL);
        }
    }
    let before = fs::symlink_metadata(path).map_err(|_| LOCAL)?;
    if !before.is_file() || !allowed_entry(&before) {
        return Err(LOCAL);
    }
    if before.len() > LIMIT as u64 {
        return Err(LARGE);
    }
    let mut options = OpenOptions::new();
    options.read(true);
    // Do not follow a link or block on a FIFO swapped in after the metadata check.
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        #[cfg(target_os = "linux")]
        options.custom_flags(
            0x800
                | if cfg!(any(target_arch = "aarch64", target_arch = "arm")) {
                    0x8000
                } else {
                    0x20000
                },
        );
        #[cfg(target_os = "macos")]
        options.custom_flags(0x4 | 0x20000000);
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.custom_flags(0x00200000); // FILE_FLAG_OPEN_REPARSE_POINT
    }
    let file = options.open(path).map_err(|_| LOCAL)?;
    let after = file.metadata().map_err(|_| LOCAL)?;
    if !after.is_file() || !allowed_entry(&after) {
        return Err(LOCAL);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if (after.dev(), after.ino()) != (before.dev(), before.ino()) {
            return Err(LOCAL);
        }
    }
    // A profile may contain credentials, even when it fails validation.
    let mut bytes = Zeroizing::new(Vec::with_capacity(LIMIT + 1));
    file.take((LIMIT + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|_| LOCAL)?;
    if bytes.len() > LIMIT {
        return Err(LARGE);
    }
    let name = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or_default();
    parse(name, &decode(&bytes)?)
}

fn decode(bytes: &[u8]) -> Result<Zeroizing<String>> {
    let (bytes, little) = match bytes {
        [0xff, 0xfe, rest @ ..] => (rest, true),
        [0xfe, 0xff, rest @ ..] => (rest, false),
        [_, 0, _, 0, ..] => (bytes, true),
        [0, _, 0, _, ..] => (bytes, false),
        _ => {
            let text = std::str::from_utf8(bytes).map_err(|_| ENCODING)?;
            return Ok(Zeroizing::new(
                text.strip_prefix('\u{feff}').unwrap_or(text).to_owned(),
            ));
        }
    };
    if !bytes.len().is_multiple_of(2) {
        return Err(ENCODING);
    }
    let words = bytes.chunks_exact(2).map(|p| {
        if little {
            u16::from_le_bytes([p[0], p[1]])
        } else {
            u16::from_be_bytes([p[0], p[1]])
        }
    });
    let mut text = Zeroizing::new(String::with_capacity(bytes.len() * 2));
    for c in char::decode_utf16(words) {
        text.push(c.map_err(|_| ENCODING)?);
    }
    Ok(text)
}

fn port(s: &str) -> Result<u16> {
    let invalid = "Bitte einen RDP-Port zwischen 1 und 65535 verwenden.";
    if !s.bytes().all(|c| c.is_ascii_digit()) {
        return Err(invalid);
    }
    s.parse().ok().filter(|n| *n != 0).ok_or(invalid)
}

fn endpoint(address: &str, separate: Option<&str>) -> Result<(String, u16)> {
    let (host, suffix) = if let Some(ip) = address.strip_prefix('[') {
        let (ip, rest) = ip.split_once(']').ok_or(FORMAT)?;
        ip.parse::<Ipv6Addr>().map_err(|_| FORMAT)?;
        (
            ip,
            if rest.is_empty() {
                None
            } else {
                Some(rest.strip_prefix(':').ok_or(FORMAT)?)
            },
        )
    } else if address.parse::<Ipv6Addr>().is_ok() {
        (address, None)
    } else if address.matches(':').count() > 1 {
        return Err(FORMAT);
    } else {
        address
            .rsplit_once(':')
            .map_or((address, None), |(h, p)| (h, Some(p)))
    };
    let suffix = suffix.map(port).transpose()?;
    let separate = separate.map(port).transpose()?;
    if suffix.is_some() && separate.is_some() && suffix != separate {
        return Err(FORMAT);
    }
    let port = suffix.or(separate).unwrap_or(3389);
    crate::rdp::target(&json!({"protocol":"RDP","host":host,"port":port}))?;
    Ok((host.into(), port))
}

fn login(user: &str, domain: &str) -> Result<String> {
    let invalid = "Bitte Windows-Benutzer und Domäne in der .rdp-Datei prüfen.";
    let safe = |s: &str| {
        s.chars()
            .all(|c| c.is_alphanumeric() || " ._-$+'".contains(c))
    };
    if user.is_empty() {
        return Ok(String::new());
    }
    let account = if let Some((prefix, name)) = user
        .split_once('\\')
        .or_else(|| user.split_once('@').map(|(name, d)| (d, name)))
    {
        if prefix.is_empty()
            || name.is_empty()
            || !safe(prefix)
            || !safe(name)
            || (!domain.is_empty() && !prefix.eq_ignore_ascii_case(domain))
        {
            return Err(invalid);
        }
        user.to_owned()
    } else if !safe(user) || !safe(domain) {
        return Err(invalid);
    } else if domain.is_empty() {
        user.to_owned()
    } else {
        format!("{domain}\\{user}")
    };
    if account.encode_utf16().count() > 100 {
        return Err(invalid);
    }
    Ok(account)
}

fn parse(name: &str, text: &str) -> Result<Draft> {
    if text.contains('\0') {
        return Err(ENCODING);
    }
    let (mut address, mut port, mut user, mut domain) = (None, None, None, None);
    for line in text
        .split(['\r', '\n'])
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let mut parts = line.splitn(3, ':').map(str::trim);
        let key = parts.next().unwrap();
        let kind = parts.next().ok_or(FORMAT)?;
        let value = parts.next().ok_or(FORMAT)?;
        if !key.is_ascii() || key.bytes().any(|b| b.is_ascii_control() && b != b'\t') {
            return Err(FORMAT);
        }
        let key = key.to_ascii_lowercase().replace([' ', '\t'], "");
        let (field, expected) = match key.as_str() {
            "fulladdress" => (&mut address, "s"),
            "serverport" => (&mut port, "i"),
            "username" => (&mut user, "s"),
            "domain" => (&mut domain, "s"),
            // Windows saves disabled gateway modes 0 and 4 even for direct connections.
            "gatewayusagemethod"
                if kind.eq_ignore_ascii_case("i") && matches!(value, "0" | "4") =>
            {
                continue;
            }
            "gatewayhostname" if kind.eq_ignore_ascii_case("s") && value.is_empty() => continue,
            "gatewaycredentialssource" | "gatewayprofileusagemethod" | "gatewaybrokeringtype"
                if kind.eq_ignore_ascii_case("i") && value == "0" =>
            {
                continue;
            }
            "gatewaycredentialssource" if kind.eq_ignore_ascii_case("i") && value == "4" => {
                continue;
            }
            "loadbalanceinfo" | "alternatefulladdress" | "kdcproxyname" | "workspaceid"
                if !value.is_empty() =>
            {
                return Err(GATEWAY);
            }
            "rdgiskdcproxy" | "useredirectionservername" if value != "0" => return Err(GATEWAY),
            k if k.contains("gateway") => return Err(GATEWAY),
            _ => continue,
        };
        if !kind.eq_ignore_ascii_case(expected) || field.replace(value).is_some() {
            return Err(FORMAT);
        }
    }
    let (host, port) = endpoint(
        address.ok_or("Die .rdp-Datei enthält keine Zieladresse.")?,
        port,
    )?;
    let user = login(user.unwrap_or_default(), domain.unwrap_or_default())?;
    let name = name.trim();
    let name = if name.is_empty()
        || name.encode_utf16().count() > 100
        || !name
            .chars()
            .all(|c| c.is_alphanumeric() || " ._-()".contains(c))
    {
        host.chars().take(100).collect()
    } else {
        name.into()
    };
    Ok(Draft {
        name,
        host,
        port,
        user,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::forms::server;
    use serde_json::Value;

    #[test]
    fn editing_the_reviewed_host_requires_new_confirmation() {
        use egui::accesskit::{Action, ActionRequest, TreeId};
        let ctx = egui::Context::default();
        ctx.set_fonts(crate::fonts::definitions());
        ctx.enable_accesskit();
        let mut form = server(Value::Null, &Value::Null);
        parse("Test", "full address:s:pc").unwrap().apply(&mut form);
        form.confirmed = true;
        let render = |form: &mut Form, events| {
            let input = egui::RawInput {
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| form.ui(ui, &Value::Null));
            output.textures_delta.clear();
            output.platform_output.accesskit_update.unwrap().nodes
        };
        let nodes = render(&mut form, vec![]);
        assert!(
            nodes
                .iter()
                .any(|(_, n)| n.label() == Some("Aus .rdp-Datei übernehmen …"))
        );
        let (target_node, _) = nodes
            .into_iter()
            .find(|(_, n)| n.role() == egui::Role::TextInput && n.label() == Some("Adresse"))
            .unwrap();
        render(
            &mut form,
            vec![egui::Event::AccessKitActionRequest(ActionRequest {
                action: Action::Focus,
                target_node,
                target_tree: TreeId::ROOT,
                data: None,
            })],
        );
        assert!(form.confirmed);
        render(&mut form, vec![egui::Event::Text("x".into())]);
        assert!(!form.confirmed);
        for data in [json!({"id":"saved"}), json!({"role":"RD-Gateway"})] {
            let mut other = server(data, &Value::Null);
            assert!(
                !render(&mut other, vec![])
                    .iter()
                    .any(|(_, n)| n.label() == Some("Aus .rdp-Datei übernehmen …"))
            );
        }
    }

    #[test]
    fn only_reviewed_fields_reach_the_regular_save_request() {
        let mut form = server(
            json!({"project":"Labor","protocol":"SSH","port":22,"keyId":"previous"}),
            &Value::Null,
        );
        let source = "FULL ADDRESS:s:desk.example:3391\r\nserver port:i:3391\r\nusername:s:Jörg\r\ndomain:s:LAB\r\n\
                      password 51:b:00CAFE\npassword:s:secret\nalternate shell:s:ignored\n\
                      remoteapplicationcmdline:s:ignored\ndrivestoredirect:s:*\n\
                      redirectclipboard:i:1\nproject:s:ignored\nfingerprint:s:ignored\n\
                      gatewayhostname:s:\ngatewayusagemethod:i:4\ngatewaycredentialssource:i:4\n\
                      gatewayprofileusagemethod:i:0\ngatewaybrokeringtype:i:0\n";
        let draft = parse("Mein Arbeitsplatz", source).unwrap();
        draft.apply(&mut form);
        assert!(form.confirmation.is_some() && !form.confirmed);
        assert!(form.payload().is_err());
        assert_eq!(form.method, "save-server");
        assert!(form.fields.iter().any(|f| f.name == "user" && !f.advanced));
        form.confirmed = true;
        let mut expected = server(
            json!({"project":"Labor","protocol":"RDP","name":"Mein Arbeitsplatz",
            "host":"desk.example","user":"LAB\\Jörg","port":3391}),
            &Value::Null,
        );
        assert_eq!(form.payload().unwrap(), expected.payload().unwrap());
        form.fields
            .iter_mut()
            .find(|f| f.name == "port")
            .unwrap()
            .value = "0".into();
        assert!(form.payload().is_err());
        parse("Neues Ziel", "full address:s:another")
            .unwrap()
            .apply(&mut form);
        assert!(!form.confirmed);
        assert!(
            form.fields
                .iter()
                .any(|f| f.name == "user" && f.value.is_empty())
        );
    }

    #[test]
    fn gateway_and_broker_routes_never_become_direct_logins() {
        for setting in [
            "GatewayHostName:s:gw.example",
            "Gateway Usage Method:i:1",
            "gatewayusagemethod:i:2",
            "gatewayusagemethod:i:3",
            "gatewayusagemethod:i:5",
            "gatewayusagemethod:s:0",
            "gatewayprofileusagemethod:i:1",
            "gatewayaccesstoken:s:private",
            "gatewayusagemethod:i:0\ngatewayhostname:s:gw",
            "alternate full address:s:other",
            "loadbalanceinfo:s:token",
            "rdgiskdcproxy:i:1",
            "usegateway:i:1",
            "use redirection server name:i:1",
        ] {
            assert_eq!(
                parse("Desk", &format!("full address:s:desk\n{setting}")).err(),
                Some(GATEWAY)
            );
        }
    }

    #[test]
    fn handles_ipv6_and_qualified_windows_accounts() {
        assert_eq!(
            endpoint("[2001:db8::44]:3390", None),
            Ok(("2001:db8::44".into(), 3390))
        );
        assert_eq!(
            endpoint("2001:db8::44", Some("3392")),
            Ok(("2001:db8::44".into(), 3392))
        );
        let direct = parse(
            "\u{202e}unsafe",
            "full address:s:192.0.2.3\ngatewayusagemethod:i:0",
        )
        .unwrap();
        assert_eq!(direct.name, "192.0.2.3");
        assert_eq!(direct.port, 3389);
        assert_eq!(login("LAB\\Jörg", "lab").unwrap(), "LAB\\Jörg");
        assert_eq!(login("user@example.org", "").unwrap(), "user@example.org");
        assert_eq!(login("admin", ".").unwrap(), ".\\admin");
        assert!(login("LAB\\user", "other").is_err());
    }

    #[test]
    fn rejects_ambiguous_malformed_or_unsafe_fields_without_echoing_them() {
        for text in [
            "username:s:test",
            "full address:s:foo\nfull address:s:foo",
            "full address:s:foo:3000\nserver port:i:3390",
            "full address:s:foo:65536",
            "full address:s:foo:0",
            "full address:s:2001:db8::44:65535",
            "full address:s:host\n\u{feff}gatewayhostname:s:other",
            "full address:s:foo:+80",
            "full address:s:[::1]junk",
            "full address:i:1234",
            "full address:s:user:private@example.org",
            "full address:s:file://test",
            "full address:s:\\\\host\\path",
            "full address:s:host\0x",
            "full address:s:host\nusername:s:real\u{202e}private",
            "full address:s:host\nusername:s:me:private",
            "full address:s:host\nusername:s:one\nusername:s:two",
            "full address:s:host & ignored",
        ] {
            assert!(!parse("private", text).err().unwrap().contains("private"));
        }
    }

    #[test]
    fn decodes_utf8_and_both_utf16_endiannesses_strictly() {
        let text = "full address:s:pc\r\nusername:s:Jörg";
        for input in [text.to_owned(), format!("\u{feff}{text}")] {
            for bytes in [
                input.as_bytes().to_vec(),
                input.encode_utf16().flat_map(u16::to_le_bytes).collect(),
                input.encode_utf16().flat_map(u16::to_be_bytes).collect(),
            ] {
                assert_eq!(parse("", &decode(&bytes).unwrap()).unwrap().user, "Jörg");
            }
        }
        assert!(decode(&[0xff]).is_err());
        assert!(decode(&[0xff, 0xfe, 65]).is_err());
        assert!(decode(&[0xff, 0xfe, 0, 0xd8]).is_err());
    }

    #[test]
    fn reads_only_bounded_local_regular_profiles() {
        let tmp = std::env::temp_dir();
        #[cfg(unix)]
        let tmp = tmp.canonicalize().unwrap();
        let dir = tmp.join(format!(
            "itop-rdp-{}-{}.rdp",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("Profil.RDP");
        fs::write(&path, "full address:s:example.org").unwrap();
        assert_eq!(read(&path).unwrap().name, "Profil");
        assert_eq!(read(&dir).err(), Some(LOCAL));
        assert_eq!(read(Path::new("//host/share/name.rdp")).err(), Some(LOCAL));
        assert_eq!(read(Path::new(r"\\host\share\name.rdp")).err(), Some(LOCAL));
        assert_eq!(read(Path::new("relative.rdp")).err(), Some(LOCAL));
        let txt = dir.join("file.txt");
        fs::copy(&path, &txt).unwrap();
        assert_eq!(read(&txt).err(), Some(LOCAL));
        #[cfg(unix)]
        {
            let link = dir.join("link.rdp");
            std::os::unix::fs::symlink(&path, &link).unwrap();
            assert_eq!(read(&link).err(), Some(LOCAL));
            let folder = dir.join("link");
            std::os::unix::fs::symlink(&dir, &folder).unwrap();
            assert_eq!(read(&folder.join("Profil.RDP")).err(), Some(LOCAL));
        }
        fs::write(&path, vec![b'x'; LIMIT + 1]).unwrap();
        assert_eq!(read(&path).err(), Some(LARGE));
        fs::remove_dir_all(dir).unwrap();
    }
}

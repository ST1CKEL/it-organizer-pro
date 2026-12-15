//! Tab-local terminal, framebuffer and input state. Every reply is routed by
//! session, even when focus has changed while a request was in flight.
use super::*;
#[path = "session_manager.rs"]
mod manager;

/// Only display text and stable routing information leave the session manager.
pub(super) struct SessionLink {
    pub server: String,
    pub title: String,
    pub section: Section,
    pub session: String,
}

#[cfg(test)]
impl SessionLink {
    pub(super) fn fixture(server: &str, title: &str, section: Section, session: &str) -> Self {
        Self { server: server.into(), title: title.into(), section, session: session.into() }
    }
}

#[derive(Default)]
pub(super) struct Sessions {
    ssh: Vec<Shell>,
    vnc: Vec<Viewer>,
    pub files: Option<Value>,
    layout: manager::Layout,
    manager: Option<manager::Manager>,
    active_tab: Option<(Section, String, Option<u64>)>,
    closing: std::collections::VecDeque<(&'static str, String)>,
    tick: usize,
}

#[derive(Default)]
struct Shell {
    server: String,
    session: String,
    connected: bool,
    terminal: terminal::Terminal,
    pending: Vec<u8>,
    files: Option<Value>,
}
impl Drop for Shell {
    fn drop(&mut self) {
        self.pending.zeroize();
    }
}
#[derive(Default)]
struct Viewer {
    server: String,
    session: String,
    connected: bool,
    texture: Option<egui::TextureHandle>,
    size: [usize; 2],
    pending: Option<egui::ColorImage>,
    input: vnc_pointer::VncInput,
}

impl Sessions {
    pub fn any(&self) -> bool {
        !self.ssh.is_empty() || !self.vnc.is_empty()
    }
    pub fn tabs(&self) -> Vec<(Section, &'static str, String, String, bool)> {
        self.ssh
            .iter()
            .map(|t| {
                (
                    Section::Ssh,
                    "SSH",
                    t.server.clone(),
                    t.session.clone(),
                    t.connected,
                )
            })
            .chain(self.vnc.iter().map(|t| {
                (
                    Section::Vnc,
                    "VNC",
                    t.server.clone(),
                    t.session.clone(),
                    t.connected,
                )
            }))
            .collect()
    }
}

impl App {
    fn swap_shell(&mut self, tab: &mut Shell) {
        use std::mem::swap;
        swap(&mut self.ssh_server, &mut tab.server);
        swap(&mut self.ssh_session, &mut tab.session);
        swap(&mut self.ssh_connected, &mut tab.connected);
        swap(&mut self.ssh_pending, &mut tab.pending);
        swap(&mut self.terminal, &mut tab.terminal);
        swap(&mut self.sessions.files, &mut tab.files);
    }
    fn swap_viewer(&mut self, tab: &mut Viewer) {
        use std::mem::swap;
        swap(&mut self.vnc_server, &mut tab.server);
        swap(&mut self.vnc_session, &mut tab.session);
        swap(&mut self.vnc_connected, &mut tab.connected);
        swap(&mut self.vnc_size, &mut tab.size);
        swap(&mut self.vnc_texture, &mut tab.texture);
        swap(&mut self.vnc_pending, &mut tab.pending);
        swap(&mut self.vnc_input, &mut tab.input);
    }
    pub(super) fn park_ssh(&mut self) {
        let mut old = Shell::default();
        self.swap_shell(&mut old);
        if old.connected {
            self.sessions.ssh.push(old);
        }
    }
    pub(super) fn park_vnc(&mut self) {
        self.vnc_input.release();
        let mut old = Viewer::default();
        self.swap_viewer(&mut old);
        if old.connected {
            self.sessions.vnc.push(old);
        }
    }
    pub(super) fn activate_remote(&mut self, section: Section, id: &str) {
        match section {
            Section::Ssh => {
                if let Some(i) = self.sessions.ssh.iter().position(|t| t.session == id) {
                    let mut tab = self.sessions.ssh.remove(i);
                    self.swap_shell(&mut tab);
                    if !tab.session.is_empty() {
                        self.sessions.ssh.insert(i, tab);
                    }
                }
            }
            Section::Vnc => {
                if let Some(i) = self.sessions.vnc.iter().position(|t| t.session == id) {
                    self.vnc_input.release();
                    let mut tab = self.sessions.vnc.remove(i);
                    self.swap_viewer(&mut tab);
                    if tab.connected {
                        self.sessions.vnc.insert(i, tab);
                    }
                }
            }
            _ => {}
        }
    }
    pub(super) fn resume_for_server(&mut self, section: Section, server: &Value) {
        let session = match section {
            Section::Ssh if !self.ssh_connected || self.ssh_server != server["id"] => self
                .sessions
                .ssh
                .iter()
                .find(|t| t.connected && t.server == server["id"])
                .map(|t| t.session.clone()),
            Section::Vnc if !self.vnc_connected || self.vnc_server != server["id"] => self
                .sessions
                .vnc
                .iter()
                .find(|t| t.connected && t.server == server["id"])
                .map(|t| t.session.clone()),
            _ => None,
        };
        if let Some(id) = session {
            self.activate_remote(section, &id);
        }
    }

    pub(super) fn background_reply(
        &mut self,
        method: &str,
        session: &str,
        result: &Result<Value, String>,
    ) -> bool {
        if method == "remote-close" {
            // receive() cleared the per-method busy flag. Even an error must
            // not swallow the remaining, individually confirmed close calls.
            self.next_remote_close();
            return false;
        }
        if session.is_empty() {
            return false;
        }
        if matches!(method, "ssh-io" | "ssh-resize" | "sftp") && session != self.ssh_session {
            if let Some(i) = self.sessions.ssh.iter().position(|t| t.session == session) {
                let mut tab = self.sessions.ssh.remove(i);
                self.swap_shell(&mut tab);
                match (method, result) {
                    ("ssh-io", Ok(v)) => self.ssh_bytes(v),
                    ("sftp", Ok(v)) => self.sftp_reply(v.clone()),
                    (_, Err(e)) => {
                        if method == "ssh-io" {
                            self.ssh_connected = false;
                        }
                        self.error = e.clone();
                    }
                    _ => {}
                }
                self.swap_shell(&mut tab);
                self.sessions.ssh.insert(i, tab);
            }
            return true;
        }
        if method == "vnc-io" && session != self.vnc_session {
            if let Some(i) = self.sessions.vnc.iter().position(|t| t.session == session) {
                let mut tab = self.sessions.vnc.remove(i);
                self.swap_viewer(&mut tab);
                match result {
                    Ok(v) => self.vnc_frame(v),
                    Err(e) => {
                        self.vnc_connected = false;
                        self.error = e.clone();
                    }
                }
                self.swap_viewer(&mut tab);
                if tab.connected {
                    self.sessions.vnc.insert(i, tab);
                }
            }
            return true;
        }
        false
    }

    pub(super) fn poll_terminals(&mut self) {
        self.sessions.tick = self.sessions.tick.wrapping_add(1);
        let tick = self.sessions.tick;
        if !self.busy.contains("ssh-io") {
            let other = if !self.ssh_connected || tick.is_multiple_of(3) {
                let n = self
                    .sessions
                    .ssh
                    .iter()
                    .filter(|t| t.connected)
                    .count()
                    .max(1);
                self.sessions
                    .ssh
                    .iter_mut()
                    .filter(|t| t.connected)
                    .nth((tick / 3) % n)
            } else {
                None
            };
            let (id, pending) = if let Some(tab) = other {
                (&tab.session, &mut tab.pending)
            } else {
                (&self.ssh_session, &mut self.ssh_pending)
            };
            if !id.is_empty() && (self.ssh_connected || id != &self.ssh_session) {
                let mut bytes = pending
                    .drain(..pending.len().min(65536))
                    .collect::<Vec<_>>();
                let args = json!({"sessionId":id, "inputBase64":base64::engine::general_purpose::STANDARD.encode(&bytes)});
                bytes.zeroize();
                self.call("ssh-io", args);
            }
        }
        if !self.busy.contains("vnc-io") {
            let n = self.sessions.vnc.len();
            let pending = self.sessions.vnc.iter().position(|t| t.input.has_events());
            if let Some(idx) =
                pending.or_else(|| (n > 0 && tick.is_multiple_of(10)).then(|| tick / 10 % n))
            {
                let tab = &mut self.sessions.vnc[idx];
                let args = json!({"sessionId":tab.session, "inputEvents":tab.input.batch()});
                self.call("vnc-io", args);
            } else if self.vnc_connected {
                let events = self.vnc_input.batch();
                self.call(
                    "vnc-io",
                    json!({"sessionId":self.vnc_session, "inputEvents":events}),
                );
            }
        }
    }

    pub(super) fn sftp_reply(&mut self, value: Value) {
        if let Some(size) = value["size"].as_u64() {
            self.message = format!("SFTP abgeschlossen · {size} Bytes");
            if self.sessions.files.is_some() && value["operation"] == "upload" {
                self.sftp_list(s(&value, "directory"));
            }
        } else if self.sessions.files.is_some() {
            self.sessions.files = Some(value);
        }
    }

    pub(super) fn sftp_list(&mut self, directory: String) {
        self.call(
            "sftp",
            json!({"operation":"list","sessionId":self.ssh_session,"directory":directory}),
        );
    }

    pub(super) fn sftp_panel(&mut self, ui: &mut egui::Ui) {
        let files = self.sessions.files.as_ref().unwrap();
        let dir = s(files, "directory");
        let mut entries: Vec<_> = files["entries"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|e| {
                (
                    e["directory"] == true,
                    s(e, "name"),
                    e["file"] == true,
                    e["size"].as_u64().unwrap_or(0),
                )
            })
            .collect();
        entries.sort_by(|a, b| {
            b.0.cmp(&a.0)
                .then_with(|| navigation::natural_cmp(&a.1, &b.1))
        });
        let truncated = files["truncated"] == true;
        let busy = self.busy.contains("sftp");
        ui.add_enabled_ui(!busy, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.strong("SFTP");
                if ui.add_enabled(!dir.is_empty() && dir != "/", egui::Button::new("Übergeordnet")).clicked() {
                    self.sftp_list(format!("{}/..", dir.trim_end_matches('/')));
                }
                if ui.button("Aktualisieren").clicked() { self.sftp_list(dir.clone()); }
                if ui.add_enabled(!dir.is_empty(), egui::Button::new("Hochladen …")).clicked()
                    && let Some(path) = rfd::FileDialog::new().set_title("Datei zum Hochladen wählen").pick_file()
                {
                    self.call("sftp", json!({"operation":"upload","sessionId": self.ssh_session,"directory":dir,"path":path}));
                }
                if busy { ui.spinner(); }
                ui.weak("Bis 1 GiB pro Datei · Kein Überschreiben");
            });
            ui.add_space(6.);
            let palette = design::Palette::new(ui.visuals().dark_mode);
            egui::Frame::new().fill(palette.navigation).corner_radius(5).inner_margin(9).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    design::icon(ui, design::Icon::Folder, 16., palette.accent);
                    ui.add(egui::Label::new(RichText::new(&dir).monospace()).truncate()).on_hover_text(&dir);
                });
            });
            if truncated { ui.label("Anzeige auf 2.000 Einträge begrenzt."); }
            if entries.is_empty() && !busy && !dir.is_empty() { ui.weak("Verzeichnis ist leer."); }
            egui::ScrollArea::vertical().id_salt(("files", &self.ssh_session, &dir)).show_rows(ui, 36., entries.len(), |ui, range| {
                for (folder, name, regular, size) in &entries[range] {
                    ui.horizontal(|ui| {
                        ui.set_height(35.);
                        let icon = if *folder { design::Icon::Folder } else { design::Icon::File };
                        design::icon(ui, icon, 16., palette.accent);
                        let space = ui.available_width();
                        let show_size = space > 400.;
                        let title = egui::Button::new(name.as_str()).truncate().frame_when_inactive(false)
                            .min_size(egui::vec2((space - if show_size {230.} else {115.}).max(40.),32.));
                        let clicked = ui.add_sized([(space - if show_size {230.} else {115.}).max(40.),32.], title)
                            .on_hover_text(name).clicked();
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if *folder {
                                if ui.button("Öffnen").clicked() || clicked {
                                    self.sftp_list(format!("{}/{name}",dir.trim_end_matches('/')));
                                }
                            } else if *regular {
                                if (ui.button("Speichern …").clicked() || clicked)
                                    && let Some(path) = rfd::FileDialog::new().set_file_name(name).save_file()
                                {
                                    self.call("sftp", json!({"operation":"download","sessionId":self.ssh_session,"directory":dir,"path":path,"name":name}));
                                }
                                if show_size { ui.weak(format!("{size} B")); }
                            } else { ui.weak("Verweis"); }
                        });
                    });
                    ui.painter().hline(ui.available_rect_before_wrap().x_range(),ui.cursor().min.y, (1.,palette.border));
                }
            });
        });
    }
}
impl App {
    pub(super) fn ssh_bytes(&mut self, v: &Value) {
        if self.ssh_session == s(v, "sessionId") {
            self.ssh_connected = v["connected"] == true;
            if let Ok(bytes) =
                base64::engine::general_purpose::STANDARD.decode(s(v, "outputBase64"))
            {
                self.ssh_pending.extend(self.terminal.feed(&bytes));
            }
        }
    }
}
impl App {
    pub(super) fn vnc_frame(&mut self, v: &Value) {
        if self.vnc_session != s(v, "sessionId") {
            return;
        }
        self.vnc_connected = v["connected"] == true;
        if !s(v, "error").is_empty() {
            self.error = s(v, "error");
        }
        if let Some(frame) = v["frame"].as_str() {
            let width = v["width"].as_u64().unwrap_or(0) as usize;
            let height = v["height"].as_u64().unwrap_or(0) as usize;
            if width > 0
                && height > 0
                && width.saturating_mul(height) <= 4_000_000
                && frame.len() == width * height * 8
            {
                let bytes: Option<Vec<u8>> = frame
                    .as_bytes()
                    .chunks_exact(2)
                    .map(|b| Some((hex_digit(b[0])? << 4) | hex_digit(b[1])?))
                    .collect();
                if let Some(bytes) = bytes {
                    let image = egui::ColorImage::from_rgba_unmultiplied([width, height], &bytes);
                    if let Some(texture) = &mut self.vnc_texture {
                        texture.set(image.clone(), egui::TextureOptions::LINEAR);
                    }
                    self.vnc_size = [width, height];
                    if self.vnc_texture.is_none() {
                        self.vnc_pending = Some(image);
                    }
                }
            }
        }
    }
}

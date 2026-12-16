//! A live key follows a connection. A saved name follows the server, protocol
//! and first free parallel slot within the current encrypted workspace.
use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Key {
    Remote(Section, String),
    Desktop(String, u64),
}

#[derive(Clone, Default, PartialEq, Eq)]
pub(super) struct Labels {
    pub alias: String,
    pub group: String,
    pub pinned: bool,
}

impl Drop for Labels {
    fn drop(&mut self) {
        self.alias.zeroize();
        self.group.zeroize();
    }
}

fn clean(text: &str, limit: usize) -> String {
    text.chars()
        .filter(|c| {
            !c.is_control() && !matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(limit)
        .collect::<String>()
        .trim()
        .to_owned()
}

#[derive(PartialEq, Eq, Hash)]
struct Target {
    id: String,
    protocol: String,
    slot: usize,
}

struct Position {
    key: Key,
    target: Option<Target>,
    labels: Labels,
}

#[derive(Default)]
pub(in crate::remote_tabs) struct Layout {
    open: Vec<Position>,
    revision: u64,
    saved: std::collections::HashMap<Target, Labels>,
}

impl Layout {
    pub(super) fn labels(&mut self, key: &Key) -> Option<&mut Labels> {
        self.open
            .iter_mut()
            .find(|row| row.key == *key)
            .map(|row| &mut row.labels)
    }

    fn next_target(&self, tab: &Tab) -> Option<Target> {
        if tab.temporary || tab.server.is_empty() {
            return None;
        }
        let mut target = Target {
            id: tab.server.clone(),
            protocol: tab.protocol().into(),
            slot: 1,
        };
        // Reuse a gap without moving the remaining terminals. Display numbers,
        // group sorting and the current focus are independent of these slots.
        while self
            .open
            .iter()
            .any(|row| row.target.as_ref() == Some(&target))
        {
            target.slot += 1;
        }
        Some(target)
    }

    pub(super) fn sync(&mut self, tabs: &mut [Tab]) {
        self.open
            .retain(|row| tabs.iter().any(|t| row.key.matches(t)));
        for tab in tabs.iter_mut() {
            let key = tab.key();
            if let Some(labels) = self.labels(&key) {
                tab.labels = labels.clone();
            } else {
                let target = self.next_target(tab);
                tab.labels = target
                    .as_ref()
                    .and_then(|t| self.saved.get(t))
                    .cloned()
                    .unwrap_or_default();
                self.open.push(Position {
                    key,
                    target,
                    labels: tab.labels.clone(),
                });
            }
        }
        // Keep duplicate numbers tied to opening order, even after pinning.
        tabs.sort_by_cached_key(|t| {
            let key = t.key();
            self.open.iter().position(|row| row.key == key)
        });
        let mut numbers = std::collections::HashMap::new();
        for tab in tabs.iter_mut() {
            let count = numbers
                .entry((tab.protocol(), tab.visible_name().to_owned()))
                .or_insert(0);
            *count += 1;
            tab.number = *count;
        }
        tabs.sort_by(|a, b| {
            b.labels
                .pinned
                .cmp(&a.labels.pinned)
                .then_with(|| a.labels.group.is_empty().cmp(&b.labels.group.is_empty()))
                .then_with(|| navigation::natural_cmp(&a.labels.group, &b.labels.group))
                .then_with(|| a.labels.group.cmp(&b.labels.group))
        });
    }
}

impl Sessions {
    pub(crate) fn read_tab_labels(&mut self, value: &mut Value) {
        let layout = &mut self.layout;
        // A slow team snapshot may arrive after a newer write acknowledgement.
        let Some(Value::Array(rows)) = value.get_mut("tabLabels").map(Value::take) else {
            return;
        };
        if let Some(revision) = value["tabLabelsRevision"].as_u64() {
            if revision < layout.revision {
                return;
            }
            layout.revision = revision;
        }
        layout.saved.clear();
        // Keep the text in the zeroizing label collection only.
        for mut row in rows {
            let Some(slot @ 1..=256) = row["slot"].as_u64() else {
                continue;
            };
            let target = Target {
                id: s(&row, "id"),
                protocol: s(&row, "protocol"),
                slot: slot as usize,
            };
            let mut field = |key: &str| match row.get_mut(key).map(Value::take) {
                Some(Value::String(text)) => text,
                _ => String::new(),
            };
            layout.saved.insert(
                target,
                Labels {
                    alias: field("alias"),
                    group: field("group"),
                    pinned: false,
                },
            );
        }
        for row in &mut layout.open {
            if let Some(target) = &row.target {
                let pinned = row.labels.pinned;
                row.labels = layout.saved.get(target).cloned().unwrap_or_default();
                row.labels.pinned = pinned;
            }
        }
    }

    pub(crate) fn rdp_alias(&self, server: &str) -> Option<&str> {
        self.layout.open.iter().find_map(|row| {
            (matches!(&row.key, Key::Desktop(id,_) if id == server) && !row.labels.alias.is_empty())
                .then_some(row.labels.alias.as_str())
        })
    }
}

fn alias_id() -> egui::Id {
    egui::Id::unique("session-alias")
}
fn group_id() -> egui::Id {
    egui::Id::unique("session-group")
}

pub(super) struct Editor {
    context: egui::Context,
    key: Key,
    labels: Labels,
    focus: bool,
    pub(super) saving: bool,
    pub(super) error: String,
}

impl Drop for Editor {
    fn drop(&mut self) {
        self.context.data_mut(|d| {
            for id in [alias_id(), group_id()] {
                d.remove::<egui::text_edit::TextEditState>(id);
            }
        });
    }
}

impl Editor {
    pub(super) fn new(ctx: &egui::Context, tab: &Tab) -> Self {
        Self {
            context: ctx.clone(),
            key: tab.key(),
            labels: tab.labels.clone(),
            focus: true,
            saving: false,
            error: String::new(),
        }
    }
    pub(super) fn save(&mut self, layout: &mut Layout, context: &Value) -> Option<Value> {
        let row = layout.open.iter_mut().find(|row| row.key == self.key)?;
        let alias = clean(&self.labels.alias, 48);
        let group = clean(&self.labels.group, 32);
        if let Some(target) = &row.target {
            self.saving = true;
            self.error.clear();
            let id = context["id"]
                .as_str()
                .filter(|id| !id.is_empty())
                .unwrap_or("local");
            return Some(json!({
                "contextId":id, "id":target.id, "protocol":target.protocol, "slot":target.slot,
                "alias":alias, "group":group
            }));
        }
        row.labels.alias = alias;
        row.labels.group = group;
        None
    }

    pub(super) fn groups<'a>(
        tabs: &'a [Tab],
        layout: &'a Layout,
    ) -> std::collections::BTreeSet<&'a str> {
        tabs.iter()
            .map(|t| &t.labels)
            .chain(layout.saved.values())
            .map(|labels| labels.group.as_str())
            .filter(|g| !g.is_empty())
            .collect()
    }

    pub(super) fn show(&mut self, ui: &mut egui::Ui, tabs: &[Tab], layout: &Layout) -> Action {
        design::dialog_header(ui, "Tab benennen und gruppieren");
        if self.saving {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label("Tabname und Gruppe werden gespeichert …");
            });
            return Action::None;
        }
        let Some(tab) = tabs.iter().find(|t| t.key() == self.key) else {
            ui.label("Die Sitzung wurde inzwischen geschlossen.");
            return if ui.button("Zurück").clicked() {
                Action::Back
            } else {
                Action::None
            };
        };
        ui.add(egui::Label::new(tab.original()).truncate())
            .on_hover_text(tab.original());
        ui.add_space(6.);
        ui.strong("Tabname");
        let alias = ui
            .add(
                egui::TextEdit::singleline(&mut self.labels.alias)
                    .id(alias_id())
                    .hint_text(&tab.name)
                    .char_limit(48)
                    .desired_width(f32::INFINITY),
            )
            .accessible_name("Tabname");
        if self.focus {
            self.focus = false;
            alias.request_focus();
        }
        ui.strong("Gruppe");
        let groups = Self::groups(tabs, layout);
        let group = ui
            .horizontal(|ui| {
                let width = if groups.is_empty() {
                    ui.available_width()
                } else {
                    (ui.available_width() - 140.).max(60.)
                };
                let field = ui
                    .add(
                        egui::TextEdit::singleline(&mut self.labels.group)
                            .id(group_id())
                            .char_limit(32)
                            .hint_text("Ohne Gruppe")
                            .desired_width(width),
                    )
                    .accessible_name("Gruppe");
                if !groups.is_empty() {
                    ui.menu_button("Auswählen …", |ui| {
                        ui.set_max_width(260.);
                        egui::ScrollArea::vertical()
                            .max_height(160.)
                            .show(ui, |ui| {
                                if ui.button("Ohne Gruppe").clicked() {
                                    self.labels.group.clear();
                                    ui.close();
                                }
                                for name in groups {
                                    if ui
                                        .add(
                                            egui::Button::selectable(
                                                self.labels.group == name,
                                                name,
                                            )
                                            .truncate(),
                                        )
                                        .on_hover_text(name)
                                        .clicked()
                                    {
                                        self.labels.group = name.into();
                                        ui.close();
                                    }
                                }
                            });
                    });
                }
                field
            })
            .inner;
        if tab.temporary {
            ui.weak("Für diese Schnellverbindung gelten Name und Gruppe nur bis zum Schließen.");
        } else {
            ui.weak("Bleibt auf diesem Gerät für die nächste Verbindung gespeichert. Leere Felder setzen die Anzeige zurück.");
        }
        if !self.error.is_empty() {
            ui.colored_label(ui.visuals().error_fg_color, &self.error);
        }
        let enter = (alias.lost_focus() || group.lost_focus())
            && ui.input(|i| i.key_pressed(egui::Key::Enter))
            && !egui::Popup::is_any_open(ui.ctx());
        design::dialog_footer(ui, |ui| {
            if design::primary(
                ui,
                if tab.temporary {
                    "Übernehmen"
                } else {
                    "Speichern"
                },
            )
            .clicked()
                || enter
            {
                Action::Save
            } else if ui.button("Abbrechen").clicked() {
                Action::Back
            } else {
                Action::None
            }
        })
    }
}

impl Key {
    pub(super) fn matches(&self, tab: &Tab) -> bool {
        match self {
            Self::Remote(kind, session) => tab.section == *kind && tab.session == *session,
            Self::Desktop(server, id) => {
                tab.section == Section::Rdp && tab.server == *server && tab.tab_id == *id
            }
        }
    }
    pub(super) fn widget_id(&self) -> egui::Id {
        match self {
            Self::Remote(kind, id) => egui::Id::unique(("session", kind.as_str(), id)),
            Self::Desktop(_, id) => egui::Id::unique(("rdp-tab", id)),
        }
    }
}

// Two real application launches against the same disposable vault, using a
// disconnected terminal fixture so no external SSH connection is needed.
#[cfg(feature = "ui-test")]
impl App {
    pub(crate) fn test_tab_labels(&mut self, ctx: &egui::Context, reopen: bool) {
        if !self.unlocked {
            return;
        }
        assert!(self.error.is_empty(), "{}", self.error);
        let stage_id = egui::Id::unique("test-tab-stage");
        let stage = ctx.data(|d| d.get_temp::<u8>(stage_id)).unwrap_or_default();
        let advance = |next: u8| ctx.data_mut(|d| d.insert_temp(stage_id, next));
        match stage {
            0 if !reopen => {
                self.call(
                    "save-server",
                    json!({"server":{"name":"Büro München", "host":"192.0.2.45"}}),
                );
                advance(1);
            }
            0 | 1 if self.snapshot["servers"][0]["id"].is_string() => {
                self.ssh_server = s(&self.snapshot["servers"][0], "id");
                self.ssh_session = if reopen { "second" } else { "first" }.into();
                let tab = self.session_list().remove(0);
                let mut manager = Manager::new(ctx);
                if reopen {
                    advance(4);
                } else {
                    assert!(tab.labels.alias.is_empty() && tab.labels.group.is_empty());
                    manager.editor = Some(Editor::new(ctx, &tab));
                    advance(2);
                }
                self.sessions.manager = Some(manager);
            }
            2 if ctx.memory(|m| m.has_focus(alias_id())) => {
                ctx.input_mut(|i| i.events.push(egui::Event::Text("Überwachung".into())));
                advance(3);
            }
            3 => {
                ctx.memory_mut(|m| m.request_focus(group_id()));
                ctx.input_mut(|i| {
                    i.events.push(egui::Event::Text("Außenstelle".into()));
                    i.events.push(egui::Event::Key {
                        key: egui::Key::Enter,
                        physical_key: None,
                        pressed: true,
                        repeat: false,
                        modifiers: egui::Modifiers::NONE,
                    });
                });
                advance(4);
            }
            4 if self
                .sessions
                .manager
                .as_ref()
                .is_some_and(|m| m.editor.is_none()) =>
            {
                let tab = self.session_list().remove(0);
                assert_eq!(tab.labels.alias, "Überwachung");
                assert_eq!(tab.labels.group, "Außenstelle");
                assert_eq!(tab.name, "Büro München");
                ctx.data_mut(|d| d.insert_temp(egui::Id::unique("test-tabs-verified"), true));
                advance(5);
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_tab_labels_cannot_reorder_or_wrap_the_server_name() {
        assert_eq!(
            clean("  Zwei   Wörter\u{202e}!\u{2069}\u{0000}  ", 48),
            "Zwei Wörter!"
        );
        assert_eq!(clean(" \t\r\n ", 32), "");
        assert_eq!(clean(&"ö".repeat(90), 32), "ö".repeat(32));
    }
}

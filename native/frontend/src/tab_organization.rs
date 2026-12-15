//! Per-tab labels live only as long as the unlocked workspace. A new
//! connection to the same server never inherits an earlier tab's labels.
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

#[derive(Default)]
pub(in crate::remote_tabs) struct Layout(Vec<(Key, Labels)>);

impl Layout {
    pub(super) fn labels(&mut self, key: &Key) -> Option<&mut Labels> {
        self.0.iter_mut().find(|(k, _)| k == key).map(|(_, l)| l)
    }

    pub(super) fn sync(&mut self, tabs: &mut [Tab]) {
        self.0
            .retain(|(key, _)| tabs.iter().any(|t| key.matches(t)));
        for tab in tabs.iter_mut() {
            let key = tab.key();
            if let Some(labels) = self.labels(&key) {
                tab.labels = labels.clone();
            } else {
                self.0.push((key, Labels::default()));
            }
        }
        // Keep duplicate numbers tied to opening order, even after pinning.
        tabs.sort_by_cached_key(|t| {
            let key = t.key();
            self.0.iter().position(|(k, _)| *k == key)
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
    pub(crate) fn rdp_alias(&self, server: &str) -> Option<&str> {
        self.layout.0.iter().find_map(|(k, l)| {
            (matches!(k, Key::Desktop(id,_) if id == server) && !l.alias.is_empty())
                .then_some(l.alias.as_str())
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
        }
    }
    pub(super) fn save(&self, layout: &mut Layout) {
        if let Some(dest) = layout.labels(&self.key) {
            dest.alias = clean(&self.labels.alias, 48);
            dest.group = clean(&self.labels.group, 32);
        }
    }

    pub(super) fn show(&mut self, ui: &mut egui::Ui, tabs: &[Tab]) -> Action {
        design::dialog_header(ui, "Tab benennen und gruppieren");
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
        let groups: std::collections::BTreeSet<_> = tabs
            .iter()
            .map(|t| t.labels.group.as_str())
            .filter(|g| !g.is_empty())
            .collect();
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
        ui.weak("Gilt nur für diesen Tab. Leere Felder stellen die Standardanzeige wieder her.");
        let enter = (alias.lost_focus() || group.lost_focus())
            && ui.input(|i| i.key_pressed(egui::Key::Enter))
            && !egui::Popup::is_any_open(ui.ctx());
        design::dialog_footer(ui, |ui| {
            if design::primary(ui, "Übernehmen").clicked() || enter {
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

use super::{App, Form, Kind, Section, design, egui, json, search::Query};
use design::Icon;
use egui::RichText;
use serde_json::Value;

#[derive(Default, Debug, PartialEq, Eq, Clone, Copy)]
enum Status {
    #[default]
    All,
    Open,
    Due,
    Done,
}

impl Status {
    fn label(self) -> &'static str {
        match self {
            Self::All => "Alle Termine",
            Self::Open => "Offene Termine",
            Self::Due => "Bis heute fällig",
            Self::Done => "Erledigte Termine",
        }
    }
}

#[derive(Default)]
pub(super) struct AgendaFilter {
    query: String,
    status: Status,
}

impl AgendaFilter {
    fn active(&self) -> bool {
        !self.query.is_empty() || self.status != Status::All
    }

    fn controls(&mut self, ui: &mut egui::Ui) {
        let width = ui.available_width();
        let statuses = [
            (Status::All, "Alle"),
            (Status::Open, "Offen"),
            (Status::Due, "Bis heute fällig"),
            (Status::Done, "Erledigt"),
        ];
        ui.horizontal_wrapped(|ui| {
            let search_width = if width >= 740.0 { width - 380.0 } else { width };
            let hint = if search_width >= 390.0 {
                "Aufgabe, Server oder Verantwortliche suchen …"
            } else {
                "Termine durchsuchen …"
            };
            design::search_field(
                ui,
                egui::TextEdit::singleline(&mut self.query)
                    .hint_text(hint)
                    .desired_width(search_width),
                "Termine durchsuchen",
            );
            if width < 380.0 {
                egui::ComboBox::from_id_salt("maintenance-status")
                    .selected_text(self.status.label())
                    .show_ui(ui, |ui| {
                        for (status, _) in statuses {
                            ui.selectable_value(&mut self.status, status, status.label());
                        }
                    })
                    .response
                    .accessible_name(format!("Terminstatus, {}", self.status.label()));
            } else {
                for (status, label) in statuses {
                    if design::tab(ui, self.status == status, label)
                        .accessible_name(status.label())
                        .clicked()
                    {
                        self.status = status;
                    }
                }
            }
        });
    }
}

pub(super) fn reminder_order(a: &Value, b: &Value) -> std::cmp::Ordering {
    (a["done"] == true, a["due"].as_str(), a["title"].as_str()).cmp(&(
        b["done"] == true,
        b["due"].as_str(),
        b["title"].as_str(),
    ))
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap_or_default()
}

fn kind(reminder: &Value) -> &'static str {
    match reminder["kind"].as_str() {
        Some("access") => "Zugänge prüfen",
        Some("rotation") => "Schlüsselrotation",
        Some("certificate") => "Zertifikatsablauf",
        _ => "Wartung",
    }
}

pub(super) fn display_date(date: &str) -> String {
    if let Some((year, rest)) = date.split_once('-')
        && let Some((month, day)) = rest.split_once('-')
    {
        format!("{day}.{month}.{year}")
    } else {
        date.to_owned()
    }
}

#[derive(PartialEq, Eq, Clone, Copy)]
pub(super) enum DueGroup {
    Open,
    Overdue,
    Today,
    Upcoming,
    Done,
}

impl DueGroup {
    pub(super) fn of(reminder: &Value, today: &str) -> Self {
        let due = text(reminder, "due");
        if reminder["done"] == true {
            return Self::Done;
        }
        if today.is_empty() || due.is_empty() {
            return Self::Open;
        }
        match due.cmp(today) {
            std::cmp::Ordering::Less => Self::Overdue,
            std::cmp::Ordering::Equal => Self::Today,
            std::cmp::Ordering::Greater => Self::Upcoming,
        }
    }

    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Open => "Offen",
            Self::Overdue => "Überfällig",
            Self::Today => "Heute",
            Self::Upcoming => "Demnächst",
            Self::Done => "Erledigt",
        }
    }

    fn matches(self, status: Status) -> bool {
        match status {
            Status::All => true,
            Status::Open => self != Self::Done,
            Status::Due => matches!(self, Self::Overdue | Self::Today),
            Status::Done => self == Self::Done,
        }
    }
}

struct Entry<'a> {
    server: &'a Value,
    reminder: &'a Value,
    group: DueGroup,
}

fn collect_entries<'a>(
    servers: &'a [Value],
    global: bool,
    filter: &AgendaFilter,
    today: &str,
) -> Vec<Entry<'a>> {
    let mut entries = Vec::new();
    let query = Query::new(&filter.query);
    for server in servers.iter().filter(|s| !global || s["archived"] != true) {
        for reminder in server["reminders"].as_array().into_iter().flatten() {
            let group = DueGroup::of(reminder, today);
            if !group.matches(filter.status) {
                continue;
            }
            if !filter.query.is_empty() {
                let due = text(reminder, "due");
                let haystack = [
                    text(server, "name"),
                    text(reminder, "title"),
                    text(reminder, "owner"),
                    kind(reminder),
                    due,
                    &display_date(due),
                ]
                .join(" ");
                if !query.matches(&haystack) {
                    continue;
                }
            }
            entries.push(Entry {
                server,
                reminder,
                group,
            });
        }
    }
    entries.sort_by(|a, b| {
        reminder_order(a.reminder, b.reminder)
            .then_with(|| text(a.server, "name").cmp(text(b.server, "name")))
    });
    entries
}

enum Action {
    OpenServer(String),
    Complete(Value),
    Edit(Value, String),
    Delete(Value, String),
}

impl Entry<'_> {
    fn deadline(&self, ui: &mut egui::Ui, inline: bool) {
        let p = design::Palette::new(ui.visuals().dark_mode);
        let color = match self.group {
            DueGroup::Overdue => p.warning,
            DueGroup::Today => p.accent,
            _ => p.secondary,
        };
        let date = display_date(text(self.reminder, "due"));
        let date = if date.is_empty() { "Ohne Datum" } else { &date };
        let label = RichText::new(self.group.label())
            .font(design::bold(14.0))
            .color(color);
        let date = RichText::new(date).small().color(p.secondary);
        if inline {
            ui.horizontal_wrapped(|ui| {
                ui.label(label);
                ui.label(date);
            });
        } else {
            ui.label(label);
            ui.label(date);
        }
    }

    fn details(&self, ui: &mut egui::Ui) {
        let r = self.reminder;
        let title = RichText::new(text(r, "title")).font(design::bold(16.0));
        ui.label(if self.group == DueGroup::Done { title.weak() } else { title });
        let info = match r["repeatDays"].as_u64().unwrap_or_default() {
            0 => kind(r).to_owned(),
            1 => format!("{} · Täglich", kind(r)),
            days => format!("{} · Alle {days} Tage", kind(r)),
        };
        ui.label(RichText::new(info).small().weak());
    }

    fn assignment(&self, ui: &mut egui::Ui, global: bool, action: &mut Option<Action>) {
        if global && ui.link(text(self.server, "name")).clicked() {
            *action = Some(Action::OpenServer(text(self.server, "id").to_owned()));
        }
        let owner = text(self.reminder, "owner");
        if !owner.is_empty() {
            ui.label(RichText::new(format!("Verantwortlich: {owner}")).small().weak());
        }
    }

    fn actions(&self, ui: &mut egui::Ui, editable: bool, action: &mut Option<Action>) {
        let r = self.reminder;
        let server_id = text(self.server, "id");
        let args = || json!({"serverId":server_id,"id":r["id"]});
        ui.add_enabled_ui(editable, |ui| {
            ui.menu_button("Mehr", |ui| {
                if ui.button((Icon::Edit.atom(16.0), "Bearbeiten")).clicked() {
                    *action = Some(Action::Edit(r.clone(), server_id.to_owned()));
                    ui.close();
                }
                let delete = RichText::new("Löschen").color(ui.visuals().error_fg_color);
                if ui.button(delete).clicked() {
                    *action = Some(Action::Delete(args(), text(r, "title").to_owned()));
                    ui.close();
                }
            })
            .response
            .accessible_name("Weitere Aktionen")
            .on_hover_text("Weitere Aktionen");
            if self.group != DueGroup::Done && ui.button("Erledigen").clicked() {
                *action = Some(Action::Complete(args()));
            }
        });
    }

    fn show(&self, ui: &mut egui::Ui, global: bool, editable: bool) -> Option<Action> {
        let mut action = None;
        let id = (text(self.server, "id"), text(self.reminder, "id"));
        ui.push_id(id, |ui| {
            let width = ui.available_width();
            let compact = ui.spacing().interact_size.y <= 28.0;
            ui.spacing_mut().item_spacing.y = 3.0;
            ui.add_space(if compact { 6.0 } else { 12.0 });
            if width < 550.0 {
                self.deadline(ui, true);
                self.details(ui);
                self.assignment(ui, global, &mut action);
                ui.add_space(2.0);
                ui.allocate_ui_with_layout(
                    egui::vec2(width, ui.spacing().interact_size.y),
                    egui::Layout::right_to_left(egui::Align::Center).with_main_wrap(true),
                    |ui| self.actions(ui, editable, &mut action),
                );
            } else {
                let split = global && width >= 760.0;
                let available = width - 120.0 - 175.0 - 2.0 * ui.spacing().item_spacing.x;
                let details = if split { (available * 0.53).round() } else { available };
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width(120.0);
                        self.deadline(ui, false);
                    });
                    ui.vertical(|ui| {
                        ui.set_width(details);
                        self.details(ui);
                        if !split {
                            self.assignment(ui, global, &mut action);
                        }
                    });
                    if split {
                        ui.vertical(|ui| {
                            ui.set_width(available - details - ui.spacing().item_spacing.x);
                            self.assignment(ui, global, &mut action);
                        });
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        self.actions(ui, editable, &mut action);
                    });
                });
            }
            ui.add_space(if compact { 3.0 } else { 9.0 });
        });
        action
    }
}

impl App {
    fn reminder_form(&mut self, r: Value, id: String) {
        let f = Form::from_entity("Termin speichern", "save-reminder", "reminder", r)
            .input("title", "Aufgabe", Kind::Text)
            .input(
                "kind",
                "Art",
                Kind::Choice(
                    [
                        ("maintenance", "Wartung"),
                        ("access", "Zugänge prüfen"),
                        ("rotation", "Schlüsselrotation"),
                        ("certificate", "Zertifikatsablauf"),
                    ]
                    .map(|(a, b)| (a.into(), b.into()))
                    .into(),
                ),
            )
            .input("due", "Fällig am (JJJJ-MM-TT)", Kind::Text)
            .input("owner", "Verantwortlich", Kind::Text)
            .input(
                "repeatDays",
                "Wiederholung in Tagen, 0 = einmalig",
                Kind::Number,
            );
        self.form = Some(f.args(json!({"serverId":id})));
    }

    pub(super) fn reminders(&mut self, ui: &mut egui::Ui, server: Value) {
        let global = server.is_null();
        let editable = self.can_edit();
        ui.set_max_width(ui.available_width().min(1200.0));
        ui.horizontal_wrapped(|ui| {
            if global {
                design::title_icon(ui, Icon::Calendar, 44.0);
                ui.heading("Alle Termine");
                if self.maintenance_filter.active() && ui.link("Filter zurücksetzen").clicked() {
                    self.maintenance_filter = AgendaFilter::default();
                }
            } else {
                design::section_title(ui, "Wartung und Prüfungen");
                if ui
                    .add_enabled_ui(editable, |ui| {
                        design::primary_icon(ui, Icon::Plus, "Termin hinzufügen")
                    })
                    .inner
                    .clicked()
                {
                    self.reminder_form(
                        json!({"kind":"maintenance","repeatDays":0}),
                        text(&server, "id").to_owned(),
                    );
                }
                if ui.link("Alle Termine").clicked() {
                    self.section = Section::AllMaintenance;
                }
            }
        });
        ui.add_space(4.0);
        let local_filter = AgendaFilter::default();
        let (servers, filter) = if global {
            self.maintenance_filter.controls(ui);
            (
                self.snapshot["servers"]
                    .as_array()
                    .map(Vec::as_slice)
                    .unwrap_or_default(),
                &self.maintenance_filter,
            )
        } else {
            (std::slice::from_ref(&server), &local_filter)
        };
        let entries = collect_entries(servers, global, filter, text(&self.status, "today"));
        let mut action = None;
        ui.add_space(8.0);
        design::surface(ui)
            .inner_margin(egui::Margin::symmetric(18, 4))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 0.0;
                if entries.is_empty() {
                    ui.add_space(30.0);
                    ui.vertical_centered(|ui| {
                        let p = design::Palette::new(ui.visuals().dark_mode);
                        design::icon(ui, Icon::Calendar, 28.0, p.secondary);
                        ui.add_space(10.0);
                        ui.weak(if filter.active() {
                            "Keine Termine für diese Auswahl."
                        } else if global {
                            "Für die aktiven Server sind keine Termine eingetragen."
                        } else {
                            "Für diesen Server sind keine Termine eingetragen."
                        });
                    });
                    ui.add_space(30.0);
                }
                for (i, entry) in entries.iter().enumerate() {
                    if i != 0 {
                        ui.separator();
                    }
                    if let Some(selected) = entry.show(ui, global, editable) {
                        action = Some(selected);
                    }
                }
            });
        match action {
            Some(Action::OpenServer(id)) => {
                self.selected = id;
                self.section = Section::Maintenance;
            }
            Some(Action::Complete(args)) => self.call("complete-reminder", args),
            Some(Action::Edit(r, id)) => self.reminder_form(r, id),
            Some(Action::Delete(args, title)) => {
                self.form = Some(
                    Form::new("Termin löschen", "delete-reminder")
                        .confirm(&format!("Termin „{title}“ löschen."))
                        .args(args),
                );
            }
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn due_filter_changes_at_local_midnight_and_never_includes_completed_or_archived_work() {
        let servers = [
            json!({"name":"Aktiv","reminders":[
                {"title":"Später","due":"2027-01-01"},
                {"title":"Heute","due":"2026-12-31"},
                {"title":"Vergessen","due":"2026-12-30"},
                {"title":"Fertig","due":"2026-12-28","done":true}
            ]}),
            json!({"archived":true,"reminders":[{"title":"Archiv","due":"2026-12-01"}]}),
        ];
        let filter = AgendaFilter {
            status: Status::Due,
            ..Default::default()
        };
        let titles = |day| {
            collect_entries(&servers, true, &filter, day)
                .into_iter()
                .map(|e| text(e.reminder, "title"))
                .collect::<Vec<_>>()
        };
        assert_eq!(titles("2026-12-31"), ["Vergessen", "Heute"]);
        assert_eq!(titles("2027-01-01"), ["Vergessen", "Heute", "Später"]);
        assert!(titles("").is_empty());
        assert_eq!(
            collect_entries(&servers[1..], false, &filter, "2026-12-31").len(),
            1
        );
    }

    #[test]
    fn agenda_search_combines_server_owner_kind_and_displayed_date_with_status() {
        let servers = [json!({"name":"Datenbank","reminders":[
            {"title":"Rollentausch","owner":"Jörg","kind":"rotation","due":"2026-12-01","done":true},
            {"title":"Konten","owner":"Jörg","kind":"access","due":"2026-12-01"}
        ]})];
        let mut filter = AgendaFilter {
            status: Status::Done,
            query: "bank joerg SCHLUESSEL 01.12.2026".into(),
        };
        let matches = collect_entries(&servers, true, &filter, "2026-12-01");
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].reminder["title"], "Rollentausch");
        filter.status = Status::Open;
        assert!(collect_entries(&servers, true, &filter, "2026-12-01").is_empty());
    }
}

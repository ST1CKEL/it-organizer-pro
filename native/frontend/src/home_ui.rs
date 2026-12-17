use super::{App, RichText, Section, Value, design, egui, maintenance, navigation};
use design::Icon;
use maintenance::DueGroup;

const QUICK_SERVERS: usize = 5;
const UPCOMING: usize = 3;

/// Positions refer to the current snapshot. Rebuild only when the snapshot changes.
pub(super) struct HomeIndex {
    active: usize,
    open: usize,
    servers: Vec<usize>,
    reminders: Vec<(usize, usize)>,
    pending: Option<SingleClick>,
}

impl HomeIndex {
    fn new(servers: &[Value]) -> Self {
        let mut quick = Vec::new();
        let mut reminders = Vec::new();
        for (i, server) in servers
            .iter()
            .enumerate()
            .filter(|(_, s)| s["archived"] != true)
        {
            quick.push(i);
            if let Some(items) = server["reminders"].as_array() {
                reminders.extend(
                    items
                        .iter()
                        .enumerate()
                        .filter(|(_, r)| r["done"] != true)
                        .map(|(j, _)| (i, j)),
                );
            }
        }
        let active = quick.len();
        quick.sort_by(|&a, &b| {
            let (a, b) = (&servers[a], &servers[b]);
            (b["favorite"] == true)
                .cmp(&(a["favorite"] == true))
                .then_with(|| navigation::natural_cmp(text(a, "name"), text(b, "name")))
                .then_with(|| text(a, "host").cmp(text(b, "host")))
        });
        reminders.sort_by(|&(a, i), &(b, j)| {
            let first = &servers[a]["reminders"][i];
            let second = &servers[b]["reminders"][j];
            text(first, "due")
                .is_empty()
                .cmp(&text(second, "due").is_empty())
                .then_with(|| maintenance::reminder_order(first, second))
                .then_with(|| text(&servers[a], "name").cmp(text(&servers[b], "name")))
        });
        quick.truncate(QUICK_SERVERS);
        let open = reminders.len();
        reminders.truncate(UPCOMING);
        Self {
            active,
            open,
            servers: quick,
            reminders,
            pending: None,
        }
    }
}

fn text<'a>(item: &'a Value, field: &str) -> &'a str {
    item[field].as_str().unwrap_or_default()
}

enum Action {
    Search,
    Add,
    QuickRdp,
    Server(usize, Section),
    Connect(usize),
    Focus(Section, String),
    Agenda,
    Open(Section),
    Package,
    SshConfig,
}

impl App {
    pub(super) fn show_home(&mut self) {
        if let Some(index) = &mut self.home_index {
            index.pending = None;
        }
        self.section = Section::Home;
        self.selected.clear();
    }

    pub(super) fn empty_server_view(&mut self, ui: &mut egui::Ui) {
        let Some(servers) = self.snapshot["servers"].as_array() else {
            ui.spinner();
            ui.label("Server werden geladen …");
            return;
        };
        let empty = servers.is_empty();
        let archived = !empty && servers.iter().all(|s| s["archived"] == true);
        let editable = self.can_edit();
        let templates = self.snapshot["templates"].as_array().is_some_and(|t| !t.is_empty());
        let mut action = None;
        ui.set_max_width(ui.available_width().min(1200.0));
        let art = self.branding.workspace_art(ui);
        crate::branding::workspace_summary(ui, art, self.preferences.show_server_cat, |ui| {
            let (title, help, icon, button, target) = if archived {
                ("Alle Server sind archiviert", "Im Archiv kannst du die bisherigen Einträge ansehen.",
                 Icon::Folder, "Archiv öffnen", Action::Search)
            } else if !empty {
                ("Server auswählen", "Öffne einen Server aus deinem Verzeichnis.",
                 Icon::Search, "Serverliste öffnen", Action::Search)
            } else if editable {
                ("Dein erster Server", "Name und Adresse genügen für den Start.",
                 Icon::Plus, "Server hinzufügen", Action::Add)
            } else {
                ("Keine Server vorhanden", "Zum Hinzufügen und Importieren brauchst du Schreibrechte.",
                 Icon::Users, "Arbeitsbereiche öffnen", Action::Open(Section::Workspaces))
            };
            ui.spacing_mut().item_spacing.y = 6.0;
            headline(ui, title);
            ui.weak(help);
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                if design::primary_icon(ui, icon, button).clicked() {
                    action = Some(target);
                }
                quick_rdp_button(ui, &mut action);
                if empty && editable && templates && ui.link("Vorlage verwenden").clicked() {
                    action = Some(Action::Open(Section::Templates));
                }
            });
        });
        if empty && editable {
            shortcuts(ui, true, &mut action);
        } else if !empty {
            self.recent_panel(ui);
            shortcuts(ui, false, &mut action);
        }
        self.home_action(action, archived);
    }

    pub(super) fn home(&mut self, ui: &mut egui::Ui) {
        self.expiry_reminders(ui);
        let sessions = self.server_sessions();
        let servers = self.snapshot["servers"]
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or_default();
        let editable = self.can_edit();
        let interactive = !self.has_dialog() && !self.commands.open;
        let index = self
            .home_index
            .get_or_insert_with(|| HomeIndex::new(servers));
        let mut action = None;
        if !interactive {
            index.pending = None;
        }
        if index.active == 0 {
            self.empty_server_view(ui);
            return;
        }
        let width = ui.available_width().min(1200.0);
        ui.set_max_width(width);
        let today = text(&self.status, "today");
        let art = self.branding.workspace_art(ui);
        crate::branding::workspace_summary(ui, art, self.preferences.show_server_cat, |ui| {
            home_header(ui, index, editable, &mut action);
        });
        ui.add_space(12.0);
        let frame = design::surface(ui).inner_margin(10);
        if width >= 760.0 {
            design::paired_surfaces(ui, frame, 0.55, |left, right| {
                quick_servers(left, index, servers, &sessions, &mut action);
                agenda(right, index, servers, today, &mut action);
            });
        } else {
            frame.show(ui, |ui| quick_servers(ui, index, servers, &sessions, &mut action));
            ui.add_space(12.0);
            frame.show(ui, |ui| agenda(ui, index, servers, today, &mut action));
        }
        self.recent_panel(ui);
        shortcuts(ui, false, &mut action);
        self.home_action(action, false);
    }

    fn home_action(&mut self, action: Option<Action>, archived: bool) {
        match action {
            Some(Action::Search) => {
                self.reset_server_filters();
                self.archived = archived;
                self.sidebar_open = true;
                self.search.focus_requested = true;
            }
            Some(Action::Add) => self.add_server(),
            Some(Action::QuickRdp) => self.quick_rdp(),
            Some(Action::Server(i, section)) => {
                let id = text(&self.snapshot["servers"][i], "id").to_owned();
                self.open_directory_server(id, false, section);
            }
            Some(Action::Connect(i)) => {
                let id = text(&self.snapshot["servers"][i], "id").to_owned();
                self.connect_entry(&id, "");
            }
            Some(Action::Focus(section, session)) => {
                self.focus_session(section, &session);
            }
            Some(Action::Open(section)) => self.section = section,
            Some(Action::Package) => self.file_form(
                "Serverpaket importieren", "preview-import", false, "itserver", serde_json::json!({}),
            ),
            Some(Action::SshConfig) => self.import_ssh_config(),
            Some(Action::Agenda) => {
                self.maintenance_filter = Default::default();
                self.section = Section::AllMaintenance;
            }
            None => {}
        }
    }
}

fn headline(ui: &mut egui::Ui, label: &str) {
    let size = if ui.available_width() < 370.0 { 26.0 } else { 32.0 };
    ui.heading(RichText::new(label).font(design::bold(size)).color(egui::Color32::WHITE));
}

fn home_header(ui: &mut egui::Ui, index: &HomeIndex, editable: bool, action: &mut Option<Action>) {
    let count = if index.active == 1 {
        "1 aktiver Server".to_owned()
    } else {
        format!("{} aktive Server", index.active)
    };
    let tasks = match index.open {
        0 => "Keine offenen Termine".to_owned(),
        1 => "1 offener Termin".to_owned(),
        n => format!("{n} offene Termine"),
    };
    ui.spacing_mut().item_spacing.y = 6.0;
    headline(ui, "Startseite");
    if ui.available_width() < 350.0 {
        ui.label(format!("{count}  ·  {tasks}"));
    } else {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().interact_size.y = 22.0;
            ui.spacing_mut().item_spacing.x = 16.0;
            for (symbol, text) in [(Icon::Server, count), (Icon::Calendar, tasks)] {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    design::icon(ui, symbol, 17.0, design::Palette::new(true).accent);
                    ui.label(text);
                });
            }
        });
    }
    ui.add_space(8.0);
    ui.horizontal_wrapped(|ui| {
        if editable && design::primary_icon(ui, Icon::Plus, "Server hinzufügen").clicked() {
            *action = Some(Action::Add);
        }
        quick_rdp_button(ui, action);
    });
}

fn quick_rdp_button(ui: &mut egui::Ui, action: &mut Option<Action>) {
    if ui.add(egui::Button::new((Icon::Monitor.atom(16.0), "RDP-Schnellverbindung")))
        .on_hover_text("Einmalig verbinden, ohne den Server zu speichern")
        .clicked()
    {
        *action = Some(Action::QuickRdp);
    }
}

fn shortcuts(ui: &mut egui::Ui, first_run: bool, action: &mut Option<Action>) {
    let ssh_caption;
    let items = if first_run {
        ssh_caption = format!("Hosts aus {} übernehmen", navigation::SSH_CONFIG_PATH);
        [
            (Icon::Import, "Serverpaket importieren", "Eine .itserver-Datei öffnen", Action::Package),
            (Icon::Terminal, "SSH-Konfiguration", ssh_caption.as_str(), Action::SshConfig),
            (Icon::Users, "Arbeitsbereich öffnen", "Mit einem Team verbinden", Action::Open(Section::Workspaces)),
        ]
    } else {
        [
            (Icon::Key, "SSH-Schlüssel", "Schlüssel und Zuordnungen", Action::Open(Section::AllKeys)),
            (Icon::File, "Servervorlagen", "Einstellungen übernehmen", Action::Open(Section::Templates)),
            (Icon::Users, "Arbeitsbereiche", "Teams und Berechtigungen", Action::Open(Section::Workspaces)),
        ]
    };
    ui.add_space(16.0);
    design::section_title(ui, if first_run { "Import und Teamzugang" } else { "Werkzeuge" });
    ui.add_space(4.0);
    let wide = ui.available_width() >= 810.0;
    let tall = wide && first_run;
    let mut draw = |ui: &mut egui::Ui, (symbol, title, caption, target): (Icon, &str, &str, Action)| {
        let p = design::Palette::new(ui.visuals().dark_mode);
        let height = if tall { 148.0 } else if wide { 88.0 } else { 72.0 };
        let response = ui.add_sized([ui.available_width(), height], egui::Button::new("").frame(false))
            .accessible_name(format!("{title} · {caption}"))
            .on_hover_text(caption);
        let rect = response.rect;
        let active = response.hovered() || response.has_focus();
        let mut frame = design::surface(ui).inner_margin(0);
        if active {
            frame = frame.fill(p.hover).stroke((1.5, p.accent));
        }
        ui.painter().add(frame.paint(rect.shrink(frame.stroke.width)));
        let inset = if tall { 22.0 } else { 16.0 };
        let size = if tall { 44.0 } else { 38.0 };
        let top = if tall { rect.top() + inset } else { rect.center().y - size / 2.0 };
        let tile = egui::Rect::from_min_size(
            egui::pos2(rect.left() + inset, top), egui::Vec2::splat(size),
        );
        design::icon_tile(ui, tile, symbol);
        let arrow = egui::pos2(rect.right() - inset - 6.0, tile.center().y);
        Icon::ChevronRight.paint(
            ui.painter(), egui::Rect::from_center_size(arrow, egui::Vec2::splat(17.0)),
            if active { p.accent } else { p.secondary },
        );
        let text_rect = if tall {
            rect.shrink(inset).with_min_y(tile.bottom() + 13.0)
        } else {
            rect.with_min_x(tile.right() + 12.0).with_max_x(arrow.x - 12.0)
                .shrink2(egui::vec2(0.0, (height - 44.0) / 2.0))
        };
        row_text(ui, text_rect, title, caption);
        if response.clicked() {
            *action = Some(target);
        }
    };
    if wide {
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.x = 16.0;
            ui.columns(3, |columns| {
                for (column, item) in columns.iter_mut().zip(items) {
                    draw(column, item);
                }
            });
        });
    } else {
        for item in items {
            draw(ui, item);
        }
    }
}

fn section_header(ui: &mut egui::Ui, title: &str, icon: Icon, label: &str) -> bool {
    let p = design::Palette::new(ui.visuals().dark_mode);
    egui::Frame::new()
        .inner_margin(egui::Margin::symmetric(10, 7))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                design::section_title(ui, title);
                let narrow = ui.available_width() < 146.0;
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let button = if narrow {
                        egui::Button::new(icon.atom(17.0))
                    } else {
                        egui::Button::new((icon.atom(16.0), RichText::new(label).color(p.accent)))
                    };
                    ui.spacing_mut().button_padding.x = 6.0;
                    ui.add(button.frame_when_inactive(false))
                        .accessible_name(label)
                        .on_hover_text(label)
                        .clicked()
                })
                .inner
            })
            .inner
        })
        .inner
}

fn item_row(ui: &mut egui::Ui, height: f32, description: String) -> egui::Response {
    let p = design::Palette::new(ui.visuals().dark_mode);
    let response = ui
        .add_sized(
            [ui.available_width(), height],
            egui::Button::new("").frame(false),
        )
        .accessible_name(&description)
        .on_hover_text(description);
    let rect = response.rect.shrink2(egui::vec2(0.0, 2.0));
    if response.hovered() || response.has_focus() {
        ui.painter().rect_filled(rect, 8, p.hover);
    }
    if response.has_focus() {
        ui.painter().rect_stroke(rect, 8, (1.5, p.accent), egui::StrokeKind::Inside);
    }
    Icon::ChevronRight.paint(
        ui.painter(),
        egui::Rect::from_center_size(
            rect.right_center() - egui::vec2(16.0, 0.0),
            egui::Vec2::splat(15.0),
        ),
        if response.hovered() { p.accent } else { p.secondary },
    );
    response
}

fn row_text(ui: &egui::Ui, rect: egui::Rect, title: &str, detail: &str) {
    let p = design::Palette::new(ui.visuals().dark_mode);
    if detail.is_empty() {
        navigation::tree_label(ui, title, egui::TextStyle::Button, p.text, rect);
        return;
    }
    let middle = rect.center().y + 1.0;
    navigation::tree_label(
        ui, title, egui::TextStyle::Button, p.text, rect.with_max_y(middle),
    );
    navigation::tree_label(
        ui, detail, egui::TextStyle::Small, p.secondary, rect.with_min_y(middle),
    );
}

// A plain click changes the entire view. Wait for the second click only on
// pointer-driven rows with a shortcut, so it cannot land on a different screen.
struct SingleClick {
    index: usize,
    session: Option<String>,
    deadline: f64,
    frame: u64,
}

use super::remote_tabs::SessionLink as Session;

struct Shortcut<'a> {
    protocol: &'a str,
    tab: Option<&'a Session>,
}

impl<'a> Shortcut<'a> {
    fn for_server(server: &'a Value, sessions: &'a [Session]) -> Option<Self> {
        let protocol = text(server, "protocol");
        let id = text(server, "id");
        let tab = sessions
            .iter()
            .filter(|t| t.server == id && !t.session.is_empty())
            .min_by_key(|t| tab_protocol(t.section) != protocol);
        let protocol = tab.map_or(protocol, |t| tab_protocol(t.section));
        matches!(protocol, "SSH" | "RDP" | "VNC").then_some(Self { protocol, tab })
    }

    fn action(&self, index: usize) -> Action {
        match self.tab {
            Some(tab) => Action::Focus(tab.section, tab.session.clone()),
            None => Action::Connect(index),
        }
    }

    fn label(&self) -> String {
        if self.tab.is_some() {
            format!("Zum {}-Tab", self.protocol)
        } else {
            format!("{} verbinden", self.protocol)
        }
    }

    fn button(&self, ui: &mut egui::Ui, width: f32, server: &Value) -> egui::Response {
        let icon = if self.protocol == "SSH" { Icon::Terminal } else { Icon::Monitor };
        let label = self.label();
        let name = text(server, "name");
        let project = text(server, "project");
        let mut tooltip = match self.tab {
            Some(tab) => format!("Zur offenen Sitzung wechseln · {}", tab.title),
            None => format!("{label} · {name}"),
        };
        tooltip.push_str(&format!("\n{}", text(server, "host")));
        if !project.is_empty() {
            tooltip.push_str(&format!(" · {project}"));
        }
        let caption = if width >= 140.0 {
            label.as_str()
        } else if self.tab.is_some() {
            "Zum Tab"
        } else {
            self.protocol
        };
        let p = design::Palette::new(ui.visuals().dark_mode);
        let button = if width >= 140.0 {
            egui::Button::new((icon.atom(16.0), caption))
        } else if width >= 80.0 {
            egui::Button::new(caption)
        } else {
            egui::Button::new(icon.atom(16.0))
        };
        let button = if self.tab.is_some() { button.fill(p.selected) } else { button };
        ui.spacing_mut().button_padding.x = 6.0;
        ui.add_sized([width, ui.spacing().interact_size.y], button)
            .accessible_name(format!("{label} · {name}"))
            .on_hover_text(tooltip)
    }
}

fn tab_protocol(section: Section) -> &'static str {
    match section {
        Section::Ssh => "SSH",
        Section::Rdp => "RDP",
        Section::Vnc => "VNC",
        _ => "",
    }
}

fn shortcut_click(
    row: &egui::Response,
    index: usize,
    target: &Shortcut<'_>,
    pending: &mut Option<SingleClick>,
) -> Option<Action> {
    let details = Action::Server(index, Section::Overview);
    let frame = row.ctx.cumulative_frame_nr();
    let now = row.ctx.input(|i| i.time);
    let session = target.tab.map(|t| t.session.as_str());
    if row.clicked_by(egui::PointerButton::Primary) {
        if row.double_clicked() && pending.as_ref().is_some_and(|p| {
            p.index == index && p.session.as_deref() == session && frame <= p.frame + 1
        }) {
            *pending = None;
            return Some(target.action(index));
        }
        let delay = row.ctx.options(|o| o.input_options.max_double_click_delay);
        *pending = Some(SingleClick {
            index,
            session: session.map(str::to_owned),
            deadline: now + delay,
            frame,
        });
        row.ctx.request_repaint_after_secs(delay as f32);
    } else if row.clicked() {
        *pending = None;
        return Some(details);
    } else if let Some(p) = pending && p.index == index {
        if !row.enabled() || frame > p.frame + 1 || row.clicked_elsewhere() || row.ctx.input(|i| {
            !i.focused || !i.keys_down.is_empty() || i.smooth_scroll_delta() != egui::Vec2::ZERO
                || (i.pointer.any_pressed() && !row.contains_pointer())
        }) {
            *pending = None;
        } else if now >= p.deadline && !row.is_pointer_button_down_on() {
            *pending = None;
            return Some(details);
        } else {
            p.frame = frame;
            if p.deadline > now {
                row.ctx.request_repaint_after_secs((p.deadline - now) as f32);
            }
        }
    }
    None
}

fn quick_servers(
    ui: &mut egui::Ui,
    index: &mut HomeIndex,
    servers: &[Value],
    sessions: &[Session],
    action: &mut Option<Action>,
) {
    ui.set_width(ui.available_width());
    ui.spacing_mut().item_spacing.y = 0.0;
    if section_header(ui, "Schnellzugriff", Icon::Search, "Server suchen") {
        *action = Some(Action::Search);
    }
    for &i in &index.servers {
        let server = &servers[i];
        ui.separator();
        ui.push_id(text(server, "id"), |ui| {
            let height = if ui.spacing().interact_size.y <= 28.0 { 52.0 } else { 64.0 };
            let Some(target) = Shortcut::for_server(server, sessions) else {
                if quick_details(ui, server, height).clicked() {
                    *action = Some(Action::Server(i, Section::Overview));
                }
                return;
            };
            let width = ui.available_width();
            let button_width = if width >= 350.0 { 146.0 } else if width >= 238.0 { 84.0 } else { 38.0 };
            ui.horizontal(|ui| {
                let size = egui::vec2(width - button_width - ui.spacing().item_spacing.x, height);
                let layout = egui::Layout::top_down(egui::Align::Min);
                let row = ui.allocate_ui_with_layout(size, layout, |ui| {
                    quick_details(ui, server, height)
                }).inner.on_hover_text(format!("Doppelklick · {}", target.label()));
                if let Some(next) = shortcut_click(&row, i, &target, &mut index.pending) {
                    *action = Some(next);
                }
                let session = target.tab.map(|t| t.session.as_str());
                let button = ui.push_id(("open", session), |ui| {
                    target.button(ui, button_width, server)
                }).inner;
                if button.clicked() {
                    index.pending = None;
                    *action = Some(target.action(i));
                }
            });
        });
    }
}

fn quick_details(ui: &mut egui::Ui, server: &Value, height: f32) -> egui::Response {
    let p = design::Palette::new(ui.visuals().dark_mode);
    let name = text(server, "name");
    let host = text(server, "host");
    let project = text(server, "project");
    let favorite = server["favorite"] == true;
    if ui.available_width() < 245.0 {
        return navigation::server_row(
            ui, name, host, favorite, height, navigation::RowLayout::Shortcut,
        );
    }
    let mut description = format!("Server öffnen · {name}\n{host}");
    if !project.is_empty() {
        description.push_str(&format!("\nSammlung · {project}"));
    }
    if favorite {
        description.push_str("\nFavorit");
    }
    let row = item_row(ui, height, description);
    let rect = row.rect;
    let tile = egui::Rect::from_center_size(
        rect.left_center() + egui::vec2(30.0, 0.0),
        egui::Vec2::splat(36.0),
    );
    design::icon_tile(ui, tile, Icon::Server);
    let mut body = rect.with_min_x(tile.right() + 12.0).with_max_x(rect.right() - 34.0);
    if favorite {
        let star = egui::Rect::from_center_size(
            body.right_center() - egui::vec2(8.0, 0.0),
            egui::Vec2::splat(16.0),
        );
        Icon::Star.paint(ui.painter(), star, p.warning);
    }
    // Reserve the same column so collection names align with and without a favorite.
    body.max.x -= 24.0;
    if !project.is_empty() && body.width() > 205.0 {
        let project_width = (body.width() * 0.38).min(168.0);
        let project_column = body.with_min_x(body.right() - project_width);
        navigation::tree_label(ui, project, egui::TextStyle::Small, p.secondary, project_column);
        body.max.x = project_column.left() - 8.0;
    }
    row_text(ui, body.shrink2(egui::vec2(0.0, (height - 40.0) / 2.0)), name, host);
    row
}

fn date_tile(ui: &egui::Ui, rect: egui::Rect, due: &str, color: egui::Color32) {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mär", "Apr", "Mai", "Jun", "Jul", "Aug", "Sep", "Okt", "Nov", "Dez",
    ];
    let painter = ui.painter();
    painter.rect_filled(rect, 9.0, color.gamma_multiply(0.1));
    if let Some((_, rest)) = due.split_once('-')
        && let Some((month, day)) = rest.split_once('-')
        && let Ok(n @ 1..=12) = month.parse::<usize>()
        && day.len() == 2
        && day.bytes().all(|c| c.is_ascii_digit())
    {
        painter.text(
            rect.center() - egui::vec2(0.0, 7.0),
            egui::Align2::CENTER_CENTER,
            day,
            design::bold(17.0),
            color,
        );
        painter.text(
            rect.center() + egui::vec2(0.0, 10.0),
            egui::Align2::CENTER_CENTER,
            MONTHS[n - 1],
            design::bold(11.5),
            color,
        );
    } else {
        Icon::Calendar.paint(painter, rect.shrink(12.0), color);
    }
}

fn agenda(
    ui: &mut egui::Ui,
    index: &HomeIndex,
    servers: &[Value],
    today: &str,
    action: &mut Option<Action>,
) {
    let p = design::Palette::new(ui.visuals().dark_mode);
    ui.set_width(ui.available_width());
    ui.spacing_mut().item_spacing.y = 0.0;
    if section_header(ui, "Nächste Termine", Icon::Calendar, "Alle Termine") {
        *action = Some(Action::Agenda);
    }
    if index.reminders.is_empty() {
        ui.separator();
        ui.add_space(26.0);
        ui.vertical_centered(|ui| {
            design::icon(ui, Icon::Calendar, 28.0, p.secondary);
            ui.add_space(10.0);
            ui.weak("Keine offenen Termine");
        });
        ui.add_space(26.0);
    }
    for &(i, j) in &index.reminders {
        let server = &servers[i];
        let reminder = &server["reminders"][j];
        let due = text(reminder, "due");
        let group = DueGroup::of(reminder, today);
        let date = maintenance::display_date(due);
        let caption = match group {
            DueGroup::Overdue => format!("Überfällig seit {date}"),
            DueGroup::Today => format!("Heute, {date}"),
            _ if date.is_empty() => "Ohne Datum".to_owned(),
            _ => date,
        };
        let color = match group {
            DueGroup::Overdue => p.warning,
            DueGroup::Today => p.accent,
            _ => p.secondary,
        };
        let title = text(reminder, "title");
        let target = text(server, "name");
        ui.separator();
        ui.push_id((text(server, "id"), text(reminder, "id")), |ui| {
            let height = if ui.spacing().interact_size.y <= 28.0 { 72.0 } else { 84.0 };
            let description = format!("{title} · {caption}\nWartung für {target} öffnen");
            let row = item_row(ui, height, description);
            let tile = egui::Rect::from_center_size(
                row.rect.left_center() + egui::vec2(34.0, 0.0), egui::Vec2::splat(44.0),
            );
            date_tile(ui, tile, due, color);
            let body = row.rect
                .with_min_x(tile.right() + 12.0)
                .with_max_x(row.rect.right() - 32.0);
            let middle = body.center().y;
            let item = body.with_min_y(middle - 30.0).with_max_y(middle + 10.0);
            row_text(ui, item, title, target);
            navigation::tree_label(
                ui, &caption, egui::TextStyle::Small, color,
                body.with_min_y(middle + 10.0).with_max_y(middle + 30.0),
            );
            if row.clicked() {
                *action = Some(Action::Server(i, Section::Maintenance));
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn shortcut_cards_open_their_own_action_in_both_layouts() {
        for (width, first_run) in [(940.0, true), (940.0, false), (500.0, true), (500.0, false)] {
            let ctx = egui::Context::default();
            ctx.set_fonts(crate::fonts::definitions());
            let mut action = None;
            let mut target = egui::Pos2::ZERO;
            for pressed in [None, Some(true), Some(false)] {
                let mut input = egui::RawInput::default();
                if let Some(pressed) = pressed {
                    input.events.push(egui::Event::PointerMoved(target));
                    input.events.push(egui::Event::PointerButton {
                        pos: target,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    });
                }
                let mut output = ctx.run_ui(input, |ui| {
                    ui.set_width(width);
                    shortcuts(ui, first_run, &mut action);
                    // Middle tile in the wide row, last tile in the narrow stack.
                    target = ui.min_rect().center_bottom() - egui::vec2(0.0, 34.0);
                });
                output.textures_delta.clear();
            }
            if width < 810.0 {
                assert!(matches!(action, Some(Action::Open(Section::Workspaces))));
            } else if first_run {
                assert!(matches!(action, Some(Action::SshConfig)));
            } else {
                assert!(matches!(action, Some(Action::Open(Section::Templates))));
            }
        }
    }

    #[test]
    fn shortcut_prefers_the_open_default_protocol_and_never_uses_an_empty_tab() {
        let server = json!({"id":"db","protocol":"RDP"});
        let sessions = [
            Session::fixture("other", "Other", Section::Rdp, "unrelated"),
            Session::fixture("db", "Opening", Section::Rdp, ""),
            Session::fixture("db", "Viewer", Section::Vnc, "viewer"),
            Session::fixture("db", "Desktop", Section::Rdp, "desktop"),
        ];
        let target = |n| Shortcut::for_server(&server, &sessions[..n]).unwrap().action(0);
        assert!(matches!(target(2), Action::Connect(0)));
        assert!(matches!(target(3), Action::Focus(Section::Vnc, id) if id == "viewer"));
        assert!(matches!(target(4), Action::Focus(Section::Rdp, id) if id == "desktop"));
        assert!(Shortcut::for_server(&json!({"protocol":"HTTPS"}), &[]).is_none());
    }

    #[test]
    fn home_shortcuts_keep_details_and_connections_separate() {
        let servers = [json!({"id":"db","protocol":"SSH","name":"Database","host":"db.example","favorite":true})];
        let sessions = [Session::fixture("db", "Console", Section::Ssh, "shell")];
        for width in [220.0, 320.0, 430.0, 620.0] {
            let ctx = egui::Context::default();
            ctx.set_fonts(crate::fonts::definitions());
            let mut index = HomeIndex::new(&servers);
            let mut target = egui::Pos2::ZERO;
            let mut frame = |time: f64, pressed: Option<bool>, button: bool, tabs: &[Session]| {
                let mut input = egui::RawInput { time: Some(time), ..Default::default() };
                if let Some(pressed) = pressed {
                    input.events.push(egui::Event::PointerMoved(target));
                    input.events.push(egui::Event::PointerButton {
                        pos: target, button: egui::PointerButton::Primary, pressed,
                        modifiers: egui::Modifiers::NONE,
                    });
                }
                let mut action = None;
                let mut output = ctx.run_ui(input, |ui| {
                    ui.set_width(width);
                    quick_servers(ui, &mut index, &servers, tabs, &mut action);
                    let rect = ui.min_rect();
                    assert!(rect.width() <= width + 1.0, "row width {} exceeds {width}", rect.width());
                    target = egui::pos2(
                        if button { rect.right() - 18.0 } else { rect.left() + 55.0 },
                        rect.bottom() - 29.0,
                    );
                });
                output.textures_delta.clear();
                action
            };
            // One ordinary click may open details, never a connection.
            assert!(frame(0., None, false, &[]).is_none());
            assert!(frame(0.1, Some(true), false, &[]).is_none());
            assert!(frame(0.2, Some(false), false, &[]).is_none());
            assert!(matches!(frame(0.6, None, false, &[]), Some(Action::Server(0, Section::Overview))));
            // Double click starts exactly one connection, with no pending navigation afterwards.
            for (time, down) in [(1., true), (1.05, false), (1.10, true)] {
                assert!(frame(time, Some(down), false, &[]).is_none());
            }
            assert!(matches!(frame(1.15, Some(false), false, &[]), Some(Action::Connect(0))));
            assert!(frame(1.6, None, true, &[]).is_none());
            assert!(frame(2., Some(true), true, &[]).is_none());
            assert!(matches!(frame(2.05, Some(false), true, &[]), Some(Action::Connect(0))));
            assert!(frame(2.6, None, true, &sessions).is_none());
            assert!(frame(3., Some(true), true, &sessions).is_none());
            assert!(matches!(frame(3.05, Some(false), true, &sessions),
                Some(Action::Focus(Section::Ssh, id)) if id == "shell"));
            // If that session disappears mid-gesture, the user did not request a new connection.
            assert!(frame(4., Some(true), true, &sessions).is_none());
            assert!(frame(4.05, Some(false), true, &[]).is_none());
            // A second row click after a disconnection must also stay local.
            assert!(frame(4.6, None, false, &sessions).is_none());
            assert!(frame(5., Some(true), false, &sessions).is_none());
            assert!(frame(5.05, Some(false), false, &sessions).is_none());
            assert!(frame(5.10, Some(true), false, &[]).is_none());
            assert!(frame(5.15, Some(false), false, &[]).is_none());
            assert!(matches!(frame(5.6, None, false, &[]), Some(Action::Server(0, Section::Overview))));
        }
    }

    #[test]
    fn open_count_includes_reminders_beyond_the_shortlist() {
        let servers = [json!({"reminders": [{}, {}, {}, {}]})];
        let index = HomeIndex::new(&servers);
        assert_eq!(index.open, 4);
        assert_eq!(index.reminders.len(), UPCOMING);
    }

    #[test]
    fn shortcuts_prefer_active_favorites_and_agenda_excludes_archived_and_done() {
        let servers = [
            json!({"name":"A", "reminders":[{"title":"ohne Datum"}, {"due":"2000-01-01","done":true}]}),
            json!({"name":"DB 10", "favorite":true, "reminders":[{"due":"2026-10-10"}]}),
            json!({"name":"DB 2", "favorite":true, "reminders":[{"due":"2026-10-02"}]}),
            json!({"name":"Alt", "archived":true, "favorite":true, "reminders":[{"due":"2000-01-01"}]}),
            json!({"name":"B"}),
            json!({"name":"C"}),
            json!({"name":"D"}),
        ];
        let index = HomeIndex::new(&servers);
        assert_eq!(index.active, 6);
        assert_eq!(index.open, 3);
        assert_eq!(index.servers, [2, 1, 0, 4, 5]);
        assert_eq!(index.reminders, [(2, 0), (1, 0), (0, 0)]);
    }
}

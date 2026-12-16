//! The strip and manager share one ordered list. A confirmation binds to the
//! exact sessions the user saw, including the request of a connecting RDP tab.
use super::*;
#[path = "tab_organization.rs"]
mod organization;
pub(super) use organization::Layout;
use organization::{Editor, Key, Labels};

const SESSION_KEYS: &str = if cfg!(target_os = "macos") {
    "Cmd + Umschalt + O"
} else {
    "Strg + Umschalt + O"
};

#[derive(Clone, PartialEq, Eq)]
struct Tab {
    section: Section,
    server: String,
    session: String,
    request: Option<u64>,
    connected: bool,
    name: String,
    tab_id: u64,
    temporary: bool,
    labels: Labels,
    number: usize,
}

impl Tab {
    fn protocol(&self) -> &'static str {
        match self.section {
            Section::Ssh => "SSH",
            Section::Vnc => "VNC",
            Section::Rdp => "RDP",
            _ => unreachable!(),
        }
    }

    fn key(&self) -> Key {
        match self.section {
            Section::Rdp => Key::Desktop(self.server.clone(), self.tab_id),
            kind => Key::Remote(kind, self.session.clone()),
        }
    }
    fn live(&self) -> bool {
        self.connected && !self.session.is_empty() && !self.name.is_empty()
    }
    fn pin_label(&self) -> &'static str {
        if self.labels.pinned {
            "Loslösen"
        } else {
            "Anheften"
        }
    }
    fn close_label(&self) -> &'static str {
        if self.connected {
            "Trennen …"
        } else if self.section == Section::Rdp {
            "Abbrechen …"
        } else {
            "Schließen …"
        }
    }
    fn visible_name(&self) -> &str {
        if self.labels.alias.is_empty() {
            &self.name
        } else {
            &self.labels.alias
        }
    }
    fn compact(&self) -> String {
        self.caption(self.visible_name())
    }
    fn original(&self) -> String {
        self.caption(&self.name)
    }
    fn title(&self) -> String {
        let mut title = self.compact();
        if !self.labels.alias.is_empty() {
            title.push_str(&format!(" ({})", self.name));
        }
        if !self.labels.group.is_empty() {
            title.push_str(&format!(" · {}", self.labels.group));
        }
        title
    }
    fn caption(&self, name: &str) -> String {
        let mut label = self.protocol().to_owned();
        if self.number > 1 {
            label.push_str(&format!(" {}", self.number));
        }
        if !name.is_empty() {
            label.push_str(" · ");
            label.push_str(name);
        }
        if !self.connected {
            label.push_str(if self.section == Section::Rdp {
                " (Verbindungsaufbau)"
            } else {
                " (beendet)"
            });
        }
        label
    }

    fn row(
        &self,
        ui: &mut egui::Ui,
        i: usize,
        selected: bool,
        can_close: bool,
        can_close_others: Option<bool>,
        reveal: bool,
    ) -> Action {
        use design::Icon;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.;
            ui.spacing_mut().button_padding.x = 6.;
            let controls = if can_close_others.is_some() {
                342.
            } else {
                194.
            };
            let width = (ui.available_width() - controls).max(56.);
            let icon = if self.section == Section::Ssh {
                Icon::Terminal
            } else {
                Icon::Monitor
            };
            let title = self.title();
            let label = if self.labels.pinned {
                title.clone()
            } else if self.labels.alias.is_empty() {
                self.original()
            } else {
                format!("{} · {}", self.compact(), self.name)
            };
            let button =
                egui::Button::selectable(selected, (icon.atom(16.), label, egui::Atom::grow()))
                    .truncate();
            let row = ui.add_sized([width, 32.], button).on_hover_text(&title);
            if reveal {
                row.scroll_to_me(None);
            }
            let mut action = if row.clicked() {
                Action::Switch(i)
            } else {
                Action::None
            };
            let pin = egui::Button::selectable(self.labels.pinned, Icon::Pin.atom(17.));
            if ui
                .add_sized([32., 32.], pin)
                .accessible_name(format!("{title} · {}", self.pin_label()))
                .on_hover_text(if self.labels.pinned {
                    "Loslösen"
                } else {
                    "Beim gemeinsamen Trennen offen halten"
                })
                .clicked()
            {
                action = Action::Pin(i);
            }
            if ui
                .add_sized([32., 32.], egui::Button::new(Icon::Edit.atom(16.)))
                .accessible_name(format!("Tabname und Gruppe für {title}"))
                .on_hover_text("Tabname und Gruppe bearbeiten")
                .clicked()
            {
                action = Action::Edit(i);
            }
            let label = self.close_label();
            if ui
                .add_enabled(
                    can_close,
                    egui::Button::new(label).min_size(egui::vec2(105., 32.)),
                )
                .accessible_name(format!("{title} · {label}"))
                .clicked()
            {
                action = Action::Review(Scope::One(i));
            }
            if let Some(enabled) = can_close_others {
                let button = egui::Button::new("Andere trennen …").min_size(egui::vec2(139., 32.));
                if ui
                    .add_enabled(enabled, button)
                    .accessible_name(format!("{title} behalten und andere trennen"))
                    .on_hover_text(
                        "Diesen und angeheftete Tabs behalten. Filter gelten hier nicht.",
                    )
                    .clicked()
                {
                    action = Action::Review(Scope::Others(i));
                }
            }
            action
        })
        .inner
    }

    fn selected(&self, app: &App) -> bool {
        self.section == app.section
            && app.selected == self.server
            && match self.section {
                Section::Ssh => app.ssh_session == self.session,
                Section::Vnc => app.vnc_session == self.session,
                _ => true,
            }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Scope {
    All,
    Group(usize),
    Others(usize),
    One(usize),
}

impl Scope {
    fn includes(self, tabs: &[Tab], row: usize) -> bool {
        let tab = &tabs[row];
        match self {
            Self::One(index) => index == row,
            Self::All => !tab.labels.pinned,
            Self::Others(index) => !tab.labels.pinned && index != row,
            Self::Group(index) => {
                !tab.labels.pinned
                    && !tab.labels.group.is_empty()
                    && tabs
                        .get(index)
                        .is_some_and(|t| t.labels.group == tab.labels.group)
            }
        }
    }
    fn available(self, tabs: &[Tab]) -> bool {
        (0..tabs.len()).any(|row| self.includes(tabs, row))
    }
}

struct Plan {
    tabs: Vec<Tab>,
    scope: Scope,
}

impl Plan {
    fn targets(&self) -> impl Iterator<Item = &Tab> {
        self.tabs
            .iter()
            .enumerate()
            .filter_map(|(i, tab)| self.scope.includes(&self.tabs, i).then_some(tab))
    }
    fn reason(&self, current: &[Tab], busy: &HashSet<String>) -> Option<&'static str> {
        if self.valid(current) {
            blocked(busy, self.targets().any(|t| t.section == Section::Ssh))
        } else {
            Some("Die Sitzungen haben sich geändert. Bitte die Auswahl erneut prüfen.")
        }
    }

    fn valid(&self, current: &[Tab]) -> bool {
        self.tabs == current
            && self.targets().next().is_some()
            && match self.scope {
                Scope::All => true,
                Scope::Group(i) | Scope::Others(i) | Scope::One(i) => i < current.len(),
            }
    }
}

fn blocked(busy: &HashSet<String>, ssh: bool) -> Option<&'static str> {
    if busy.contains("remote-close") {
        Some("Sitzungen werden getrennt. Bitte kurz warten.")
    } else if busy.contains("ssh-open") || busy.contains("vnc-open") {
        Some(
            "SSH oder VNC wird verbunden. Vor dem Trennen den Aufbau abwarten oder im Verbindungsfenster abbrechen.",
        )
    } else if ssh && busy.contains("sftp") {
        Some("SFTP läuft. SSH-Sitzungen lassen sich nach Abschluss trennen.")
    } else {
        None
    }
}

fn session_key(event: &egui::Event) -> bool {
    matches!(event,egui::Event::Key { key:egui::Key::O,pressed:true,repeat:false,modifiers,.. }
        if modifiers.command && modifiers.shift && !modifiers.alt)
}

fn search_id() -> egui::Id {
    egui::Id::unique("session-search")
}

pub(super) struct Manager {
    context: egui::Context,
    query: String,
    plan: Option<Plan>,
    editor: Option<Editor>,
    direct: bool,
    focus: bool,
    cursor: Option<Key>,
}

impl Drop for Manager {
    fn drop(&mut self) {
        self.query.zeroize();
        self.context
            .data_mut(|d| d.remove::<egui::text_edit::TextEditState>(search_id()));
    }
}

impl Sessions {
    pub(crate) fn manager_open(&self) -> bool {
        self.manager.is_some()
    }
}

impl App {
    fn session_list(&mut self) -> Vec<Tab> {
        let mut open = self.sessions.tabs();
        if self.ssh_connected || !self.ssh_session.is_empty() {
            open.push((
                Section::Ssh,
                "SSH",
                self.ssh_server.clone(),
                self.ssh_session.clone(),
                self.ssh_connected,
            ));
        }
        if self.vnc_connected {
            open.push((
                Section::Vnc,
                "VNC",
                self.vnc_server.clone(),
                self.vnc_session.clone(),
                true,
            ));
        }
        let mut tabs = open
            .into_iter()
            .map(|(section, _, server, session, connected)| Tab {
                section,
                server,
                session,
                connected,
                request: None,
                tab_id: 0,
                temporary: false,
                labels: Labels::default(),
                name: String::new(),
                number: 0,
            })
            .chain(self.rdp.tabs.iter().map(|desktop| Tab {
                section: Section::Rdp,
                server: desktop.server.clone(),
                session: desktop.session.clone(),
                request: Some(desktop.request),
                tab_id: desktop.tab_id,
                temporary: self.rdp.quick_server(&desktop.server).is_some(),
                labels: Labels::default(),
                connected: !desktop.session.is_empty(),
                name: String::new(),
                number: 0,
            }))
            .collect::<Vec<_>>();
        for tab in &mut tabs {
            // Use only visible names. Never copy a profile, login or terminal contents into a dialog.
            if let Some(list) = &self.search.server_list
                && let Some(entry) = list.find(&tab.server)
            {
                tab.name.clone_from(&entry.name);
            } else if let Some(server) = self.snapshot["servers"]
                .as_array()
                .into_iter()
                .flatten()
                .find(|server| server["id"] == tab.server)
                .or_else(|| self.rdp.quick_server(&tab.server))
            {
                tab.name = s(server, "name");
            }
        }
        self.sessions.layout.sync(&mut tabs);
        tabs
    }

    fn switch_tab(&mut self, tab: &Tab) {
        self.enter_remote(tab.section);
        self.activate_remote(tab.section, &tab.session);
        self.selected.clone_from(&tab.server);
    }

    pub(crate) fn server_sessions(&mut self) -> Vec<SessionLink> {
        self.session_list()
            .into_iter()
            .filter(Tab::live)
            .map(|t| SessionLink {
                title: t.title(),
                server: t.server,
                section: t.section,
                session: t.session,
            })
            .collect()
    }

    pub(crate) fn focus_session(&mut self, section: Section, session_id: &str) {
        if self.unlocked
            && !self.has_dialog()
            && !self.commands.open
            && let Some(tab) = self
                .session_list()
                .iter()
                .find(|t| t.live() && t.section == section && t.session == session_id)
        {
            self.switch_tab(tab);
        }
    }

    fn session_actions_enabled(&self) -> bool {
        self.unlocked
            && !self.has_dialog()
            && !self.busy.contains("save-tab-label")
            && !self.commands.open
            && !self.rdp.tabs.iter().any(|t| t.is_recording())
    }

    pub(crate) fn session_shortcut(&mut self, ctx: &egui::Context) {
        if !self.session_actions_enabled() || egui::Popup::is_any_open(ctx) {
            return;
        }
        let pressed = ctx.input_mut(|input| {
            let before = input.events.len();
            input.events.retain(|event| !session_key(event));
            before != input.events.len()
        });
        if pressed {
            self.open_sessions(ctx);
        }
    }

    pub(crate) fn open_sessions(&mut self, ctx: &egui::Context) {
        if !self.session_actions_enabled() {
            if self.rdp.tabs.iter().any(|t| t.is_recording()) {
                self.message =
                    "Zum Verwalten der Sitzungen bitte zuerst die Aufnahme stoppen.".into();
            }
            return;
        }
        if self.session_list().is_empty() {
            self.message = "Keine offenen Sitzungen. Verbinde einen Server im Verzeichnis.".into();
            return;
        }
        self.vnc_input.release();
        // The terminal and VNC widgets run before the modal on this frame.
        ctx.memory_mut(|m| m.request_focus(search_id()));
        self.sessions.manager = Some(Manager::new(ctx));
    }

    fn flip_pin(&mut self, tab: &Tab) {
        if let Some(labels) = self.sessions.layout.labels(&tab.key()) {
            labels.pinned = !labels.pinned;
            self.sessions.active_tab = None;
        }
    }

    pub(crate) fn remote_tab_strip(&mut self, ui: &mut egui::Ui) {
        let tabs = self.session_list();
        let enabled = self.session_actions_enabled();
        let manager = egui::Button::new((
            design::Icon::Monitor.atom(16.),
            format!("Sitzungen · {}", tabs.len()),
        ));
        if ui
            .add_enabled(enabled, manager)
            .on_hover_text(format!(
                "Sitzungen suchen und organisieren · {SESSION_KEYS}"
            ))
            .on_disabled_hover_text("Vor dem Verwalten der Sitzungen die RDP-Aufnahme stoppen.")
            .clicked()
        {
            self.open_sessions(ui.ctx());
        }
        let remaining = ui.available_rect_before_wrap().width();
        if remaining < 80. {
            return;
        }
        let current = tabs
            .iter()
            .find(|t| t.selected(self))
            .map(|t| (t.section, t.session.clone(), t.request));
        let reveal = self.sessions.active_tab != current;
        self.sessions.active_tab = current;
        let width = ((remaining - 2.) / tabs.len().max(1) as f32 - ui.spacing().item_spacing.x)
            .clamp(124., 240.);
        let mut action = Action::None;
        egui::ScrollArea::horizontal()
            .id_salt("remote-session-tabs")
            .max_width(remaining)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    for (i, tab) in tabs.iter().enumerate() {
                        ui.push_id(tab.key().widget_id(), |ui| {
                            let selected = tab.selected(self);
                            let response = ui
                                .add_enabled_ui(!tab.name.is_empty(), |ui| {
                                    if tab.labels.pinned {
                                        design::icon(
                                            ui,
                                            design::Icon::Pin,
                                            15.,
                                            design::Palette::new(ui.visuals().dark_mode).accent,
                                        );
                                    }
                                    let limit = width - if tab.labels.pinned { 23. } else { 0. };
                                    design::tab_with_width(
                                        ui,
                                        selected,
                                        &tab.compact(),
                                        Some(limit),
                                    )
                                })
                                .inner
                                .on_hover_text(format!(
                                    "{}\nRechtsklick für Tabaktionen",
                                    tab.title()
                                ));
                            if reveal && selected {
                                response.scroll_to_me(Some(egui::Align::Center));
                            }
                            if enabled {
                                response.context_menu(|ui| {
                                    ui.set_max_width(320.);
                                    ui.add(
                                        egui::Label::new(RichText::new(tab.title()).strong())
                                            .truncate(),
                                    )
                                    .on_hover_text(tab.title());
                                    ui.separator();
                                    if ui
                                        .button((design::Icon::Pin.atom(16.), tab.pin_label()))
                                        .clicked()
                                    {
                                        action = Action::Pin(i);
                                    }
                                    if ui
                                        .button((
                                            design::Icon::Edit.atom(16.),
                                            "Tabname und Gruppe …",
                                        ))
                                        .clicked()
                                    {
                                        action = Action::Edit(i);
                                    }
                                    ui.separator();
                                    if ui.button(tab.close_label()).clicked() {
                                        action = Action::Review(Scope::One(i));
                                    }
                                    if !tab.labels.group.is_empty()
                                        && ui
                                            .add_enabled(
                                                Scope::Group(i).available(&tabs),
                                                egui::Button::new("Gruppe trennen …"),
                                            )
                                            .clicked()
                                    {
                                        action = Action::Review(Scope::Group(i));
                                    }
                                    if tabs.len() > 1
                                        && ui
                                            .add_enabled(
                                                Scope::Others(i).available(&tabs),
                                                egui::Button::new("Andere trennen …"),
                                            )
                                            .clicked()
                                    {
                                        action = Action::Review(Scope::Others(i));
                                    }
                                    if action != Action::None {
                                        ui.close();
                                    }
                                });
                            }
                            if response.clicked() {
                                action = Action::Switch(i);
                            } else if enabled && response.middle_clicked() {
                                action = Action::Review(Scope::One(i));
                            }
                        });
                    }
                });
            });
        match action {
            Action::Switch(i) => self.switch_tab(&tabs[i]),
            Action::Pin(i) => self.flip_pin(&tabs[i]),
            Action::Edit(_) | Action::Review(_) => {
                self.vnc_input.release();
                let mut manager = Manager::new(ui.ctx());
                manager.direct = true;
                match action {
                    Action::Edit(i) => manager.editor = Some(Editor::new(ui.ctx(), &tabs[i])),
                    Action::Review(scope) => manager.plan = Some(Plan { tabs, scope }),
                    _ => unreachable!(),
                }
                self.sessions.manager = Some(manager);
            }
            _ => {}
        }
    }

    pub(crate) fn disconnect_remote(&mut self, section: Section) -> bool {
        let (kind, session) = match section {
            Section::Ssh => ("ssh", &self.ssh_session),
            Section::Vnc => ("vnc", &self.vnc_session),
            _ => return false,
        };
        if self.busy.contains("remote-close") || self.bridge.is_none() {
            return false;
        }
        if self.busy.contains(&format!("{kind}-open")) && !self.session_workspace() {
            // This request has no tab yet. It must not close any established session.
            self.call("remote-close", json!({"kind":kind,"pendingOnly":true}));
            return true;
        }
        if let Some(reason) = blocked(&self.busy, section == Section::Ssh) {
            self.error = reason.into();
            return false;
        }
        if session.is_empty() {
            return false;
        }
        self.queue_remote_close(section, session.clone());
        true
    }

    fn queue_remote_close(&mut self, section: Section, session: String) {
        let kind = match section {
            Section::Ssh => {
                if session == self.ssh_session {
                    self.ssh_connected = false;
                    self.park_ssh();
                } else {
                    self.sessions.ssh.retain(|tab| tab.session != session);
                }
                "ssh"
            }
            Section::Vnc => {
                if session == self.vnc_session {
                    self.vnc_connected = false;
                    self.park_vnc();
                } else {
                    self.sessions.vnc.retain(|tab| tab.session != session);
                }
                "vnc"
            }
            _ => unreachable!(),
        };
        self.sessions.closing.push_back((kind, session));
        self.next_remote_close();
    }

    pub(super) fn next_remote_close(&mut self) {
        // App::call accepts one request per method. Advance only after its reply.
        if !self.busy.contains("remote-close")
            && let Some((kind, session)) = self.sessions.closing.pop_front()
        {
            self.call("remote-close", json!({"kind":kind,"sessionId":session}));
        }
    }

    fn close_tab(&mut self, tab: &Tab) {
        if tab.section == Section::Rdp {
            self.close_rdp(&tab.server);
        } else if !tab.session.is_empty() && self.bridge.is_some() {
            let active = tab.selected(self);
            self.queue_remote_close(tab.section, tab.session.clone());
            if active {
                self.return_from_session();
            }
        }
    }

    fn finish_tab_edit(&mut self, mut manager: Manager) {
        self.sessions.active_tab = None;
        if !manager.direct {
            manager.editor = None;
            manager.cursor = None;
            manager.focus = true;
            self.sessions.manager = Some(manager);
        }
    }

    pub(crate) fn tab_labels_saved(&mut self, mut value: Value) {
        self.sessions.read_tab_labels(&mut value);
        if self
            .sessions
            .manager
            .as_ref()
            .and_then(|m| m.editor.as_ref())
            .is_some_and(|e| e.saving)
            && let Some(manager) = self.sessions.manager.take()
        {
            self.finish_tab_edit(manager);
        }
    }

    pub(crate) fn tab_save_failed(&mut self, message: &str) -> bool {
        if let Some(editor) = self
            .sessions
            .manager
            .as_mut()
            .and_then(|m| m.editor.as_mut())
            && editor.saving
        {
            editor.saving = false;
            editor.error = format!("Speichern fehlgeschlagen. {message}");
            return true;
        }
        false
    }

    pub(crate) fn manage_sessions(&mut self, ctx: &egui::Context) {
        let Some(mut manager) = self.sessions.manager.take() else {
            return;
        };
        if !self.unlocked || self.has_dialog() {
            return;
        }
        let tabs = self.session_list();
        if tabs.is_empty() {
            return;
        }
        let current = tabs.iter().position(|t| t.selected(self));
        let action = manager.show(ctx, &tabs, current, &self.busy, &self.sessions.layout);
        match action {
            Action::Switch(index) => self.switch_tab(&tabs[index]),
            Action::Confirm => {
                if let Some(plan) = manager.plan.as_ref()
                    && plan.reason(&tabs, &self.busy).is_none()
                {
                    if let Scope::Others(index) = plan.scope {
                        self.switch_tab(&tabs[index]);
                    }
                    for tab in plan.targets() {
                        self.close_tab(tab);
                    }
                }
            }
            Action::Dismiss => {}
            Action::Edit(i) => {
                manager.editor = Some(Editor::new(ctx, &tabs[i]));
                self.sessions.manager = Some(manager);
            }
            Action::Pin(i) => {
                self.flip_pin(&tabs[i]);
                manager.cursor = None;
                self.sessions.manager = Some(manager);
            }
            Action::Save => {
                if let Some(editor) = manager.editor.as_mut()
                    && let Some(args) =
                        editor.save(&mut self.sessions.layout, &self.snapshot["context"])
                {
                    self.sessions.manager = Some(manager);
                    self.call("save-tab-label", args);
                } else {
                    self.finish_tab_edit(manager);
                }
            }
            Action::Review(scope) => {
                manager.plan = Some(Plan { tabs, scope });
                self.sessions.manager = Some(manager);
            }
            Action::Back => {
                if manager.direct {
                    return;
                }
                manager.editor = None;
                manager.focus = true;
                manager.plan = None;
                self.sessions.manager = Some(manager);
            }
            Action::None => self.sessions.manager = Some(manager),
        }
    }
}

#[derive(PartialEq, Eq)]
enum Action {
    None,
    Dismiss,
    Switch(usize),
    Edit(usize),
    Pin(usize),
    Save,
    Review(Scope),
    Back,
    Confirm,
}

fn summary(tabs: &[Tab]) -> String {
    let count = |section| tabs.iter().filter(|t| t.section == section).count();
    let n = tabs.len();
    format!(
        "{n} {} · {} SSH · {} VNC · {} RDP",
        if n == 1 { "Tab" } else { "Tabs" },
        count(Section::Ssh),
        count(Section::Vnc),
        count(Section::Rdp)
    )
}

impl Manager {
    fn new(ctx: &egui::Context) -> Self {
        Self {
            context: ctx.clone(),
            query: String::new(),
            plan: None,
            editor: None,
            direct: false,
            focus: true,
            cursor: None,
        }
    }

    fn show(
        &mut self,
        ctx: &egui::Context,
        tabs: &[Tab],
        current: Option<usize>,
        busy: &HashSet<String>,
        layout: &Layout,
    ) -> Action {
        let response = design::modal(ctx, "sessions").show(ctx, |ui| {
            ui.set_width(design::dialog_width(
                ctx,
                if self.editor.is_some() { 462. } else { 700. },
            ));
            ui.spacing_mut().interact_size.y = 31.;
            let height = (ctx.content_rect().height() - 315.).clamp(70., 390.);
            if let Some(edit) = self.editor.as_mut() {
                edit.show(ui, tabs, layout)
            } else if let Some(plan) = &self.plan {
                plan.confirm_ui(ui, height, tabs, busy)
            } else {
                self.list_ui(ui, height, tabs, current, busy)
            }
        });
        if self.editor.as_ref().is_some_and(|e| e.saving) {
            Action::None
        } else if response.should_close() {
            if self.plan.is_some() || self.editor.is_some() {
                Action::Back
            } else {
                Action::Dismiss
            }
        } else {
            response.inner
        }
    }

    // A background disconnect can remove or reorder hits between a key press
    // and a frame. Never apply Enter to the next occupant of the old row.
    fn choose_hit(
        &mut self,
        hits: &[(usize, &Tab)],
        current: Option<usize>,
        changed: bool,
        up: bool,
        down: bool,
    ) -> Option<usize> {
        if hits.is_empty() {
            self.cursor = None;
            return None;
        }
        let mut pos = if changed {
            0
        } else if let Some(key) = &self.cursor {
            match hits.iter().position(|(_, tab)| key.matches(tab)) {
                Some(index) => index,
                None => {
                    self.cursor = None;
                    self.focus = true;
                    return None;
                }
            }
        } else {
            hits.iter()
                .position(|(i, _)| Some(*i) == current)
                .unwrap_or(0)
        };
        if up {
            pos = pos.saturating_sub(1);
        }
        if down {
            pos = (pos + 1).min(hits.len() - 1);
        }
        self.cursor = Some(hits[pos].1.key());
        Some(pos)
    }

    fn list_ui(
        &mut self,
        ui: &mut egui::Ui,
        height: f32,
        tabs: &[Tab],
        current: Option<usize>,
        busy: &HashSet<String>,
    ) -> Action {
        use design::Icon;
        let mut action = Action::None;
        let has_pins = tabs.iter().any(|t| t.labels.pinned);
        ui.horizontal_wrapped(|ui| {
            design::dialog_header(ui, "Offene Sitzungen");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.weak(summary(tabs));
            });
        });
        let (up, down) = if ui.memory(|m| m.has_focus(search_id())) {
            ui.input_mut(|input| {
                (
                    input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp),
                    input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown),
                )
            })
        } else {
            (false, false)
        };
        let field = design::search_field(
            ui,
            egui::TextEdit::singleline(&mut self.query)
                .id(search_id())
                .hint_text("Name, Server, Gruppe oder Protokoll")
                .desired_width(f32::INFINITY),
            "Sitzungen nach Name, Server, Gruppe oder Protokoll suchen",
        );
        if self.focus {
            field.request_focus();
            self.focus = false;
        }
        let query = search::Query::new(&self.query);
        let matches: Vec<_> = tabs
            .iter()
            .enumerate()
            .filter(|(_, t)| query.matches(&t.title()))
            .collect();
        let cursor = self.choose_hit(&matches, current, field.changed(), up, down);
        let block = |scope: Scope| {
            let ssh = tabs
                .iter()
                .enumerate()
                .any(|(i, t)| scope.includes(tabs, i) && t.section == Section::Ssh);
            blocked(busy, ssh)
        };
        if let Some(reason) = block(Scope::All) {
            ui.small(reason);
        }
        let mut list = egui::ScrollArea::vertical()
            .id_salt("session-choice")
            .max_height(height);
        if field.changed() {
            list = list.vertical_scroll_offset(0.);
        }
        list.show(ui, |ui| {
            if matches.is_empty() {
                ui.weak("Keine passende Sitzung.");
            }
            let mut last_group = None;
            for (position, &(i, tab)) in matches.iter().enumerate() {
                // Pinned tabs form one section, even when other members of their
                // groups appear further down the list. Show their group inline.
                let group = (!tab.labels.pinned).then_some(tab.labels.group.as_str());
                if last_group != Some(group) {
                    if last_group.is_some() {
                        ui.separator();
                    }
                    match group {
                        None => {
                            ui.horizontal(|ui| {
                                let color = design::Palette::new(ui.visuals().dark_mode).accent;
                                design::icon(ui, Icon::Pin, 16., color);
                                ui.strong("Angeheftet");
                            });
                        }
                        Some("") => {}
                        Some(name) => {
                            let scope = Scope::Group(i);
                            ui.horizontal(|ui| {
                                design::icon(ui, Icon::Folder, 16., ui.visuals().weak_text_color());
                                let width = (ui.available_width() - 175.).max(40.);
                                ui.allocate_ui_with_layout(
                                    egui::vec2(width, 26.),
                                    egui::Layout::left_to_right(egui::Align::Center),
                                    |ui| {
                                        ui.add(egui::Label::new(RichText::new(name).strong()).truncate())
                                            .on_hover_text(name);
                                    },
                                );
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui
                                        .add_enabled(
                                            block(scope).is_none(),
                                            egui::Button::new("Gruppe trennen …").small(),
                                        )
                                        .on_hover_text("Alle nicht angehefteten Tabs dieser Gruppe prüfen und trennen.")
                                        .clicked()
                                    {
                                        action = Action::Review(scope);
                                    }
                                });
                            });
                        }
                    }
                    last_group = Some(group);
                }
                let selected = Some(position) == cursor;
                let can_close = block(Scope::One(i)).is_none();
                let others = Scope::Others(i);
                let can_close_others = (tabs.len() > 1).then(|| others.available(tabs) && block(others).is_none());
                let result = ui
                    .push_id(tab.key().widget_id(), |ui| {
                        tab.row(ui, i, selected, can_close, can_close_others, (up || down) && selected)
                    })
                    .inner;
                if result != Action::None {
                    action = result;
                }
            }
        });
        if field.lost_focus()
            && ui.input(|input| input.key_pressed(egui::Key::Enter))
            && let Some(&(i, _)) = cursor.and_then(|index| matches.get(index))
        {
            action = Action::Switch(i);
        }
        if !self.query.trim().is_empty() {
            ui.small("Beim gemeinsamen Trennen zählen auch ausgeblendete Tabs.");
        }
        if has_pins {
            ui.small("Angeheftete Tabs bleiben beim gemeinsamen Trennen geöffnet.");
        }
        design::dialog_footer(ui, |ui| {
            if ui.button("Schließen").clicked() {
                action = Action::Dismiss;
            }
            let label = if has_pins {
                "Nicht angeheftete trennen …"
            } else {
                "Alle trennen …"
            };
            if ui
                .add_enabled(
                    Scope::All.available(tabs) && block(Scope::All).is_none(),
                    egui::Button::new(label),
                )
                .clicked()
            {
                action = Action::Review(Scope::All);
            }
        });
        action
    }
}

impl Plan {
    fn confirm_ui(
        &self,
        ui: &mut egui::Ui,
        height: f32,
        tabs: &[Tab],
        busy: &HashSet<String>,
    ) -> Action {
        let danger = design::Palette::new(ui.visuals().dark_mode).danger;
        let count = self.targets().count();
        let label = if count == 1 {
            "1 Tab schließen".into()
        } else {
            format!("{count} Tabs schließen")
        };
        design::dialog_header(
            ui,
            if count == 1 {
                "Tab schließen?"
            } else {
                "Sitzungen trennen?"
            },
        );
        if let Scope::Group(i) = self.scope {
            ui.label(format!("Gruppe „{}“", self.tabs[i].labels.group));
        }
        if let Scope::One(i) = self.scope {
            if self.tabs[i].labels.pinned {
                ui.strong("Dieser Tab ist angeheftet.");
            }
        } else if self.tabs.iter().any(|t| t.labels.pinned) {
            ui.label("Angeheftete Tabs bleiben geöffnet.");
        }
        if let Scope::Others(index) = self.scope {
            ui.add(
                egui::Label::new(format!("Bleibt geöffnet · {}", self.tabs[index].title()))
                    .truncate(),
            )
            .on_hover_text(self.tabs[index].title());
        }
        ui.label(if count == 1 {
            "Dieser Tab wird geschlossen."
        } else {
            "Diese Tabs werden geschlossen."
        });
        if self
            .targets()
            .any(|t| t.section == Section::Rdp && !t.connected)
        {
            ui.label("Der laufende RDP-Verbindungsaufbau wird abgebrochen.");
        }
        egui::ScrollArea::vertical()
            .id_salt("session-close-list")
            .max_height(height)
            .show(ui, |ui| {
                for tab in self.targets() {
                    ui.strong(tab.title());
                }
            });
        let reason = self.reason(tabs, busy);
        if let Some(reason) = reason {
            ui.colored_label(danger, reason);
        }
        design::dialog_footer(ui, |ui| {
            if ui
                .add_enabled(
                    reason.is_none(),
                    egui::Button::new(RichText::new(label).color(danger)),
                )
                .clicked()
            {
                Action::Confirm
            } else if ui.button("Abbrechen").clicked() {
                Action::Back
            } else {
                Action::None
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tab(section: Section, session: &str) -> Tab {
        Tab {
            section,
            session: session.into(),
            request: (section == Section::Rdp).then_some(10),
            server: "internal-id".into(),
            name: "Büro München".into(),
            tab_id: 10,
            temporary: false,
            labels: Labels::default(),
            number: 1,
            connected: !session.is_empty(),
        }
    }

    #[test]
    fn stable_duplicates_and_titles_never_show_session_or_request_ids() {
        let mut order = Layout::default();
        order.sync(&mut [
            tab(Section::Ssh, "old"),
            tab(Section::Ssh, "hidden-1"),
            tab(Section::Ssh, "hidden-2"),
        ]);
        let mut tabs = [
            tab(Section::Ssh, "hidden-2"),
            tab(Section::Vnc, "hidden-3"),
            tab(Section::Ssh, "hidden-1"),
            tab(Section::Rdp, ""),
        ];
        order.sync(&mut tabs);
        assert_eq!(
            tabs.each_ref().map(|t| t.session.as_str()),
            ["hidden-1", "hidden-2", "hidden-3", ""]
        );
        assert_eq!(tabs[0].title(), "SSH · Büro München");
        assert_eq!(tabs[1].title(), "SSH 2 · Büro München");
        assert_eq!(tabs[2].title(), "VNC · Büro München");
        assert_eq!(tabs[3].title(), "RDP · Büro München (Verbindungsaufbau)");
        assert_eq!(summary(&tabs), "4 Tabs · 2 SSH · 1 VNC · 1 RDP");
        assert!(search::Query::new("muenchen ssh 2").matches(&tabs[1].title()));
        assert!(!search::Query::new("hidden").matches(&tabs[0].title()));
    }

    #[test]
    fn review_uses_exact_session_ids_and_rejects_replaced_or_changed_tabs() {
        let tabs = vec![
            tab(Section::Ssh, "a"),
            tab(Section::Ssh, "b"),
            tab(Section::Vnc, "c"),
            tab(Section::Rdp, ""),
        ];
        let mut plan = Plan {
            tabs: tabs.clone(),
            scope: Scope::Others(1),
        };
        assert!(plan.valid(&tabs));
        assert_eq!(
            plan.targets()
                .map(|t| t.session.as_str())
                .collect::<Vec<_>>(),
            ["a", "c", ""]
        );
        let mut changed = tabs.clone();
        changed[3].request = Some(11);
        assert!(!plan.valid(&changed));
        changed[3] = tab(Section::Rdp, "d");
        assert!(!plan.valid(&changed));
        assert!(!plan.valid(&tabs[..3]));
        assert!(!plan.valid(&[tabs.clone(), vec![tab(Section::Ssh, "new")]].concat()));
        plan.scope = Scope::One(0);
        assert_eq!(plan.targets().count(), 1);
        plan.scope = Scope::All;
        assert_eq!(plan.targets().count(), tabs.len());
        plan.scope = Scope::Others(9);
        assert!(!plan.valid(&tabs));
    }

    #[test]
    fn transfers_protect_ssh_and_open_requests_block_bulk_actions() {
        let mut tabs = vec![tab(Section::Ssh, "a"), tab(Section::Vnc, "b")];
        let mut plan = Plan {
            tabs: tabs.clone(),
            scope: Scope::All,
        };
        let busy = HashSet::from(["sftp".into()]);
        assert!(plan.reason(&tabs, &busy).is_some());
        plan.scope = Scope::Others(0);
        assert!(plan.reason(&tabs, &busy).is_none());
        for method in ["ssh-open", "vnc-open", "remote-close"] {
            assert!(
                plan.reason(&tabs, &HashSet::from([method.into()]))
                    .is_some()
            );
        }
        tabs[1].connected = false;
        assert!(plan.reason(&tabs, &HashSet::new()).is_some());
    }

    #[test]
    fn parallel_slots_survive_reordering_and_reuse_only_the_free_slot() {
        let ctx = egui::Context::default();
        let mut sessions = Sessions::default();
        let mut saved = json!({"tabLabels":[
            {"id":"internal-id","protocol":"SSH","slot":1,"alias":"Logs","group":"West"},
            {"id":"internal-id","protocol":"SSH","slot":2,"alias":"Shell","group":"Ost"},
            {"id":"internal-id","protocol":"VNC","slot":1,"alias":"Konsole","group":"Nord"}
        ]});
        sessions.read_tab_labels(&mut saved);
        let mut tabs = [tab(Section::Ssh, "first"), tab(Section::Ssh, "second")];
        sessions.layout.sync(&mut tabs);
        assert_eq!(tabs[0].session, "second"); // Ost sorts ahead of West.
        assert_eq!(tabs[0].visible_name(), "Shell");
        assert_eq!(tabs[1].visible_name(), "Logs");
        let ctx_info = json!({"id":"team-id"});
        let args = Editor::new(&ctx, &tabs[0])
            .save(&mut sessions.layout, &ctx_info)
            .unwrap();
        assert_eq!(
            args,
            json!({"contextId":"team-id", "id":"internal-id",
            "protocol":"SSH", "slot":2, "alias":"Shell","group":"Ost"})
        );
        sessions.layout.sync(&mut tabs[..1]);
        assert_eq!(tabs[0].visible_name(), "Shell");
        assert_eq!(
            Editor::groups(&tabs[..1], &sessions.layout)
                .into_iter()
                .collect::<Vec<_>>(),
            ["Nord", "Ost", "West"]
        );
        tabs[1] = tab(Section::Ssh, "replacement");
        sessions.layout.sync(&mut tabs);
        assert_eq!(tabs[1].session, "replacement");
        assert_eq!(tabs[1].visible_name(), "Logs");
        assert_eq!(tabs[0].visible_name(), "Shell");
        let mut other = tab(Section::Ssh, "other");
        other.server = "other-id".into();
        let mut fresh = [tab(Section::Vnc, "vnc"), tab(Section::Ssh, "new"), other];
        sessions.layout.sync(&mut fresh);
        assert_eq!(fresh[0].visible_name(), "Konsole");
        assert_eq!(fresh[1].visible_name(), "Logs");
        assert_eq!(fresh[2].visible_name(), "Büro München");
    }

    #[test]
    fn only_confirmed_labels_apply_and_older_snapshots_do_not_undo_them() {
        let ctx = egui::Context::default();
        let mut sessions = Sessions::default();
        let mut tabs = [tab(Section::Rdp, "worker")];
        sessions.layout.sync(&mut tabs);
        sessions.layout.labels(&tabs[0].key()).unwrap().pinned = true;
        let mut draft = tabs[0].clone();
        draft.labels.alias = "  Mein   Desktop ".into();
        let args = Editor::new(&ctx, &draft)
            .save(&mut sessions.layout, &Value::Null)
            .unwrap();
        assert_eq!(args["contextId"], "local");
        assert_eq!(args["alias"], "Mein Desktop");
        assert!(sessions.rdp_alias("internal-id").is_none());
        sessions.read_tab_labels(&mut json!({"tabLabelsRevision":3, "tabLabels":[args]}));
        sessions.read_tab_labels(&mut json!({"tabLabelsRevision":2, "tabLabels":[]}));
        assert_eq!(sessions.rdp_alias("internal-id"), Some("Mein Desktop"));
        sessions.layout.sync(&mut tabs);
        assert!(tabs[0].labels.pinned);
        sessions.layout.sync(&mut []);
        tabs[0].tab_id += 1;
        sessions.layout.sync(&mut tabs);
        assert!(!tabs[0].labels.pinned);
        assert_eq!(tabs[0].visible_name(), "Mein Desktop");
        sessions.read_tab_labels(&mut json!({"tabLabelsRevision":4, "tabLabels":[]}));
        assert!(sessions.rdp_alias("internal-id").is_none());
    }

    #[test]
    fn quick_desktops_never_read_or_write_saved_labels() {
        let ctx = egui::Context::default();
        let mut sessions = Sessions::default();
        let mut tabs = [tab(Section::Rdp, "quick")];
        tabs[0].temporary = true;
        let mut saved = json!({"tabLabels":[
            {"id":"internal-id","protocol":"RDP","slot":1,"alias":"Desktop","group":"West"}
        ]});
        sessions.read_tab_labels(&mut saved);
        sessions.layout.sync(&mut tabs);
        assert!(tabs[0].labels.alias.is_empty());
        tabs[0].labels.alias = "Einmal".into();
        assert!(
            Editor::new(&ctx, &tabs[0])
                .save(&mut sessions.layout, &Value::Null)
                .is_none()
        );
        sessions.read_tab_labels(&mut json!({"tabLabels":[]}));
        assert_eq!(sessions.rdp_alias("internal-id"), Some("Einmal"));
        tabs[0].tab_id += 1;
        sessions.layout.sync(&mut tabs);
        assert!(tabs[0].labels.alias.is_empty());
    }

    #[test]
    fn pinning_preserves_duplicate_numbers_and_clears_after_close() {
        let mut layout = Layout::default();
        let mut tabs = [tab(Section::Ssh, "first"), tab(Section::Ssh, "second")];
        layout.sync(&mut tabs);
        let key = tabs[1].key();
        let labels = layout.labels(&key).unwrap();
        labels.pinned = true;
        labels.alias = "Fehlerprotokoll".into();
        labels.group = "Nord".into();
        layout.sync(&mut tabs);
        assert_eq!(tabs[0].compact(), "SSH · Fehlerprotokoll");
        assert_eq!(tabs[1].compact(), "SSH · Büro München");
        assert!(search::Query::new("fehlerprotokoll nord muenchen").matches(&tabs[0].title()));
        layout.sync(&mut []);
        assert!(layout.labels(&key).is_none());
        let mut reopened = [tab(Section::Ssh, "third")];
        layout.sync(&mut reopened);
        assert!(!reopened[0].labels.pinned);
        assert!(reopened[0].labels.alias.is_empty());
    }

    #[test]
    fn split_view_alias_follows_the_desktop_and_never_its_replacement() {
        let mut sessions = Sessions::default();
        let mut tabs = [tab(Section::Rdp, "")];
        sessions.layout.sync(&mut tabs);
        sessions.layout.labels(&tabs[0].key()).unwrap().alias = "Wartung".into();
        tabs[0].session = "new-worker".into();
        tabs[0].connected = true;
        tabs[0].request = Some(11);
        sessions.layout.sync(&mut tabs);
        assert_eq!(sessions.rdp_alias("internal-id"), Some("Wartung"));
        let mut replacement = [tab(Section::Rdp, "new-session")];
        replacement[0].tab_id = 12;
        sessions.layout.sync(&mut replacement);
        assert_eq!(sessions.rdp_alias("internal-id"), None);
    }

    #[test]
    fn pins_are_excluded_from_all_others_and_group_closure() {
        let mut tabs = vec![
            tab(Section::Ssh, "a"),
            tab(Section::Vnc, "b"),
            tab(Section::Rdp, "c"),
        ];
        tabs[0].labels.pinned = true;
        tabs[0].labels.group = "Filiale".into();
        tabs[1].labels.group = "Filiale".into();
        let mut plan = Plan {
            tabs: tabs.clone(),
            scope: Scope::Group(1),
        };
        let busy = HashSet::from(["sftp".into()]);
        assert!(plan.reason(&tabs, &busy).is_none());
        assert_eq!(
            plan.targets()
                .map(|t| t.session.as_str())
                .collect::<Vec<_>>(),
            ["b"]
        );
        plan.scope = Scope::Others(1);
        assert_eq!(
            plan.targets()
                .map(|t| t.session.as_str())
                .collect::<Vec<_>>(),
            ["c"]
        );
        plan.scope = Scope::All;
        assert_eq!(plan.targets().count(), 2);
        plan.scope = Scope::One(0);
        assert!(plan.reason(&tabs, &busy).is_some());
        assert_eq!(plan.targets().count(), 1);
        plan.scope = Scope::Group(2);
        assert!(!plan.valid(&tabs));
        plan.scope = Scope::Group(1);
        tabs[1].labels.pinned = true;
        assert!(!plan.valid(&tabs));
        assert!(!Scope::Group(0).available(&tabs));
        assert!(!Scope::Others(2).available(&tabs));
    }

    #[test]
    fn active_links_exclude_connecting_and_finished_sessions() {
        let mut t = tab(Section::Rdp, "");
        assert!(!t.live());
        t.connected = true;
        assert!(!t.live());
        t.session = "actual".into();
        assert!(t.live());
        t.connected = false;
        assert!(!t.live());
        t.connected = true;
        t.name.clear();
        assert!(!t.live());
    }

    #[test]
    fn a_stale_editor_cannot_apply_its_draft_to_a_new_tab() {
        let ctx = egui::Context::default();
        let mut layout = Layout::default();
        let mut tabs = [tab(Section::Rdp, "a")];
        layout.sync(&mut tabs);
        let mut editor = Editor::new(&ctx, &tabs[0]);
        tabs[0].tab_id += 1;
        layout.sync(&mut tabs);
        let key = tabs[0].key();
        layout.labels(&key).unwrap().alias = "Neue Sitzung".into();
        assert!(editor.save(&mut layout, &Value::Null).is_none());
        assert_eq!(layout.labels(&key).unwrap().alias, "Neue Sitzung");
    }

    #[test]
    fn group_order_is_natural_and_session_ids_are_protocol_scoped() {
        let mut layout = Layout::default();
        let mut tabs = [
            tab(Section::Ssh, "same"),
            tab(Section::Vnc, "same"),
            tab(Section::Ssh, "ungrouped"),
        ];
        layout.sync(&mut tabs);
        layout.labels(&tabs[0].key()).unwrap().group = "Werk 10".into();
        layout.labels(&tabs[1].key()).unwrap().group = "Werk 2".into();
        layout.sync(&mut tabs);
        assert_eq!(
            tabs.each_ref().map(|t| t.labels.group.as_str()),
            ["Werk 2", "Werk 10", ""]
        );
        assert_eq!(tabs[0].section, Section::Vnc);
        assert_eq!(tabs[1].section, Section::Ssh);
    }

    #[test]
    fn shortcut_ignores_alt_and_key_repeats() {
        let shortcut = |modifiers, repeat| {
            session_key(&egui::Event::Key {
                key: egui::Key::O,
                physical_key: None,
                pressed: true,
                modifiers,
                repeat,
            })
        };
        let keys = egui::Modifiers::COMMAND | egui::Modifiers::SHIFT;
        assert!(shortcut(keys, false));
        assert!(!shortcut(keys, true));
        assert!(!shortcut(keys | egui::Modifiers::ALT, false));
        assert!(!shortcut(egui::Modifiers::COMMAND, false));
    }

    #[test]
    fn identical_aliases_and_original_names_get_unique_compact_titles() {
        let mut layout = Layout::default();
        let mut tabs = [
            tab(Section::Ssh, "a"),
            tab(Section::Ssh, "b"),
            tab(Section::Ssh, "c"),
        ];
        tabs[0].name = "Wartung".into();
        tabs[1].name = "Server B".into();
        layout.sync(&mut tabs);
        for t in &tabs[1..] {
            layout.labels(&t.key()).unwrap().alias = "Wartung".into();
        }
        layout.sync(&mut tabs);
        assert_eq!(
            tabs.each_ref().map(Tab::compact),
            ["SSH · Wartung", "SSH 2 · Wartung", "SSH 3 · Wartung"]
        );
        layout.labels(&tabs[1].key()).unwrap().pinned = true;
        layout.sync(&mut tabs);
        assert_eq!(tabs[0].compact(), "SSH 2 · Wartung");
        assert!(tabs[0].title().contains("Server B"));
    }

    #[test]
    fn search_keeps_the_highlight_on_the_same_tab_after_a_disconnect() {
        let tabs = [
            tab(Section::Ssh, "a"),
            tab(Section::Ssh, "b"),
            tab(Section::Ssh, "c"),
        ];
        let hits: Vec<_> = tabs.iter().enumerate().collect();
        let mut manager = Manager::new(&egui::Context::default());
        assert_eq!(
            manager.choose_hit(&hits, Some(0), false, false, true),
            Some(1)
        );
        assert_eq!(
            manager.choose_hit(&hits[1..], None, false, false, false),
            Some(0)
        );
        assert_eq!(
            manager.choose_hit(&hits[2..], None, false, false, false),
            None
        );
        assert_eq!(
            manager.choose_hit(&hits[2..], None, true, false, false),
            Some(0)
        );
        assert_eq!(manager.choose_hit(&[], None, false, false, false), None);
    }

    #[test]
    fn compact_dialog_does_not_confirm_by_opening_or_searching() {
        let ctx = egui::Context::default();
        let tabs = vec![
            tab(Section::Ssh, "a"),
            tab(Section::Vnc, "b"),
            tab(Section::Rdp, ""),
        ];
        let mut manager = Manager::new(&ctx);
        manager.query = "ssh".into();
        for stage in 0..2 {
            if stage == 1 {
                manager.plan = Some(Plan {
                    tabs: tabs.clone(),
                    scope: Scope::Others(0),
                });
            }
            for _ in 0..3 {
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(820., 620.),
                    )),
                    ..Default::default()
                };
                let mut output = ctx.run_ui(input, |_| {
                    assert!(
                        manager.show(&ctx, &tabs, Some(0), &HashSet::new(), &Layout::default())
                            == Action::None
                    );
                });
                output.textures_delta.clear();
            }
        }
        drop(manager);
        assert!(ctx.data_mut(|d| {
            d.get_temp::<egui::text_edit::TextEditState>(search_id())
                .is_none()
        }));
    }
}

//! The strip and manager share one ordered list. A confirmation binds to the
//! exact sessions the user saw, including the request of a connecting RDP tab.
use super::*;

#[derive(Clone, PartialEq, Eq)]
struct Tab {
    section: Section,
    server: String,
    session: String,
    request: Option<u64>,
    connected: bool,
    name: String,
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

    fn title(&self) -> String {
        let mut label = self.protocol().to_owned();
        if self.number > 1 {
            label.push_str(&format!(" {}", self.number));
        }
        if !self.name.is_empty() {
            label.push_str(" · ");
            label.push_str(&self.name);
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

fn order_tabs(order: &mut Vec<String>, tabs: &mut [Tab]) {
    order.retain(|id| {
        tabs.iter()
            .any(|t| t.section != Section::Rdp && t.session == *id)
    });
    for tab in tabs.iter().filter(|t| t.section != Section::Rdp) {
        if !order.contains(&tab.session) {
            order.push(tab.session.clone());
        }
    }
    tabs.sort_by_key(|t| {
        order
            .iter()
            .position(|id| id == &t.session)
            .unwrap_or(usize::MAX)
    });
    let mut numbers = std::collections::HashMap::new();
    for tab in tabs {
        let count = numbers.entry((tab.protocol(), &tab.name)).or_insert(0);
        *count += 1;
        tab.number = *count;
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Scope {
    All,
    Others(usize),
    One(usize),
}

impl Scope {
    fn includes(self, row: usize) -> bool {
        match self {
            Self::All => true,
            Self::Others(index) => index != row,
            Self::One(index) => index == row,
        }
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
            .filter_map(|(i, tab)| self.scope.includes(i).then_some(tab))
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
                Scope::Others(i) | Scope::One(i) => i < current.len(),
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

fn search_id() -> egui::Id {
    egui::Id::unique("session-search")
}

pub(super) struct Manager {
    context: egui::Context,
    query: String,
    plan: Option<Plan>,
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
                name: String::new(),
                number: 0,
            })
            .chain(self.rdp.tabs.iter().map(|desktop| Tab {
                section: Section::Rdp,
                server: desktop.server.clone(),
                session: desktop.session.clone(),
                request: Some(desktop.request),
                connected: !desktop.session.is_empty(),
                name: String::new(),
                number: 0,
            }))
            .collect::<Vec<_>>();
        for tab in &mut tabs {
            // Use only visible names. Never copy a profile, login or terminal contents into a dialog.
            if let Some(server) = self.snapshot["servers"]
                .as_array()
                .into_iter()
                .flatten()
                .find(|server| server["id"] == tab.server)
                .or_else(|| self.rdp.quick_server(&tab.server))
            {
                tab.name = s(server, "name");
            }
        }
        order_tabs(&mut self.sessions.order, &mut tabs);
        tabs
    }

    fn switch_tab(&mut self, tab: &Tab) {
        self.enter_remote(tab.section);
        self.activate_remote(tab.section, &tab.session);
        self.selected.clone_from(&tab.server);
    }

    pub(crate) fn remote_tab_strip(&mut self, ui: &mut egui::Ui) {
        let tabs = self.session_list();
        // poll_rdp stops a recording whenever a dialog hides the desktop.
        let recording = self.rdp.tabs.iter().any(|t| t.is_recording());
        let manager = egui::Button::new((
            design::Icon::Monitor.atom(16.),
            format!("Sitzungen · {}", tabs.len()),
        ));
        if ui
            .add_enabled(!recording, manager)
            .on_hover_text("Sitzungen suchen, wechseln oder zusammen trennen")
            .on_disabled_hover_text("Vor dem Verwalten der Sitzungen die RDP-Aufnahme stoppen.")
            .clicked()
            && !self.has_dialog()
            && !self.commands.open
        {
            self.vnc_input.release();
            ui.memory_mut(|m| m.request_focus(search_id()));
            self.sessions.manager = Some(Manager {
                context: ui.ctx().clone(),
                query: String::new(),
                plan: None,
            });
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
            .clamp(112., 240.);
        egui::ScrollArea::horizontal()
            .id_salt("remote-session-tabs")
            .max_width(remaining)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    for tab in &tabs {
                        let title = tab.title();
                        let response = ui
                            .add_enabled_ui(!tab.name.is_empty(), |ui| {
                                design::tab_with_width(ui, tab.selected(self), &title, Some(width))
                            })
                            .inner
                            .on_hover_text(&title);
                        if reveal && tab.selected(self) {
                            response.scroll_to_me(Some(egui::Align::Center));
                        }
                        if response.clicked() {
                            self.switch_tab(tab);
                        } else if response.middle_clicked() && tab.section != Section::Rdp {
                            if let Some(reason) = blocked(&self.busy, tab.section == Section::Ssh) {
                                self.error = reason.into();
                            } else {
                                self.close_tab(tab);
                            }
                        }
                    }
                });
            });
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
        let action = manager.show(ctx, &tabs, current, &self.busy);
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
            Action::Review(scope) => {
                manager.plan = Some(Plan { tabs, scope });
                self.sessions.manager = Some(manager);
            }
            Action::Back => {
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
    fn show(
        &mut self,
        ctx: &egui::Context,
        tabs: &[Tab],
        current: Option<usize>,
        busy: &HashSet<String>,
    ) -> Action {
        let response = design::modal(ctx, "sessions").show(ctx, |ui| {
            ui.set_width(design::dialog_width(ctx, 640.));
            ui.spacing_mut().interact_size.y = 31.;
            let height = (ctx.content_rect().height() - 315.).clamp(70., 390.);
            if let Some(plan) = &self.plan {
                plan.confirm_ui(ui, height, tabs, busy)
            } else {
                self.list_ui(ui, height, tabs, current, busy)
            }
        });
        if response.should_close() {
            if self.plan.is_some() {
                Action::Back
            } else {
                Action::Dismiss
            }
        } else {
            response.inner
        }
    }

    fn list_ui(
        &mut self,
        ui: &mut egui::Ui,
        height: f32,
        tabs: &[Tab],
        current: Option<usize>,
        busy: &HashSet<String>,
    ) -> Action {
        let mut action = Action::None;
        design::dialog_header(ui, "Offene Sitzungen");
        ui.weak(summary(tabs));
        let field = design::search_field(
            ui,
            egui::TextEdit::singleline(&mut self.query)
                .id(search_id())
                .hint_text("Name oder Protokoll")
                .desired_width(f32::INFINITY),
            "Sitzungen nach Name oder Protokoll suchen",
        );
        let query = search::Query::new(&self.query);
        let mut first = None;
        let block = |scope: Scope| {
            let ssh = tabs
                .iter()
                .enumerate()
                .any(|(i, t)| scope.includes(i) && t.section == Section::Ssh);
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
            for (i, tab) in tabs.iter().enumerate() {
                let title = tab.title();
                if !query.matches(&title) {
                    continue;
                }
                first.get_or_insert(i);
                ui.push_id(i, |ui| {
                    ui.horizontal(|ui| {
                        let controls = if tabs.len() > 1 { 270. } else { 118. };
                        let width = (ui.available_width() - controls).max(56.);
                        let icon=if tab.section==Section::Ssh { design::Icon::Terminal } else { design::Icon::Monitor };
                        let button = egui::Button::selectable(current == Some(i), (icon.atom(16.),title.as_str(),egui::Atom::grow())).truncate();
                        if ui.add_sized([width, 32.], button).on_hover_text(format!("{title} öffnen")).clicked() {
                            action = Action::Switch(i);
                        }
                        let one = Scope::One(i);
                        let label = if tab.connected {
                            "Trennen …"
                        } else if tab.section == Section::Rdp {
                            "Abbrechen …"
                        } else {
                            "Schließen …"
                        };
                        if ui.add_enabled(block(one).is_none(), egui::Button::new(label).min_size(egui::vec2(110.,32.)))
                            .accessible_name(format!("{title} · {label}")).clicked() {
                            action = Action::Review(one);
                        }
                        let others = Scope::Others(i);
                        if tabs.len() > 1 && ui.add_enabled(block(others).is_none(), egui::Button::new("Andere trennen …"))
                            .accessible_name(format!("{title} behalten und alle anderen trennen"))
                            .on_hover_text("Diesen Tab behalten und alle anderen trennen, auch ausgeblendete Treffer.")
                            .clicked() {
                            action = Action::Review(others);
                        }
                    });
                });
            }
            if first.is_none() {
                ui.weak("Keine passende Sitzung.");
            }
        });
        if field.lost_focus()
            && ui.input(|input| input.key_pressed(egui::Key::Enter))
            && let Some(i) = first
        {
            action = Action::Switch(i);
        }
        if !self.query.trim().is_empty() {
            ui.small("„Alle“ und „Andere“ beziehen sich auch auf ausgeblendete Tabs.");
        }
        design::dialog_footer(ui, |ui| {
            if ui.button("Schließen").clicked() {
                action = Action::Dismiss;
            }
            if ui
                .add_enabled(
                    block(Scope::All).is_none(),
                    egui::Button::new("Alle trennen …"),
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
            number: 1,
            connected: !session.is_empty(),
        }
    }

    #[test]
    fn stable_duplicates_and_titles_never_show_session_or_request_ids() {
        let mut order = vec!["old".into(), "hidden-1".into(), "hidden-2".into()];
        let mut tabs = [
            tab(Section::Ssh, "hidden-2"),
            tab(Section::Vnc, "hidden-3"),
            tab(Section::Ssh, "hidden-1"),
            tab(Section::Rdp, ""),
        ];
        order_tabs(&mut order, &mut tabs);
        assert_eq!(order, ["hidden-1", "hidden-2", "hidden-3"]);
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
    fn compact_dialog_does_not_confirm_by_opening_or_searching() {
        let ctx = egui::Context::default();
        let tabs = vec![
            tab(Section::Ssh, "a"),
            tab(Section::Vnc, "b"),
            tab(Section::Rdp, ""),
        ];
        let mut manager = Manager {
            context: ctx.clone(),
            query: "ssh".into(),
            plan: None,
        };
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
                    assert!(manager.show(&ctx, &tabs, Some(0), &HashSet::new()) == Action::None);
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

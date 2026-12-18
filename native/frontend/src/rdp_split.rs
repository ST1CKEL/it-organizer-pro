//! Two live RDP views with a single input owner. The order of the panes is
//! independent of the selected tab, so focusing a pane never moves the target.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Split {
    sides: [u64; 2],
    stacked: bool,
}

impl Split {
    pub(super) fn contains(self, tab: u64) -> bool {
        self.sides.contains(&tab)
    }

    pub(super) fn other(self, tab: u64) -> Option<u64> {
        self.contains(tab)
            .then(|| self.sides[usize::from(self.sides[0] == tab)])
    }

    fn rectangles(self, area: egui::Rect, gap: egui::Vec2) -> [egui::Rect; 2] {
        let center = area.center();
        if self.stacked {
            [
                area.with_max_y(center.y - gap.y * 0.5),
                area.with_min_y(center.y + gap.y * 0.5),
            ]
        } else {
            [
                area.with_max_x(center.x - gap.x * 0.5),
                area.with_min_x(center.x + gap.x * 0.5),
            ]
        }
    }
}

pub(super) struct Target {
    pub tab: u64,
    pub name: String,
    pub endpoint: String,
}

impl Desktop {
    pub(super) fn can_tile(&self) -> bool {
        !self.session.is_empty() && self.recording.is_none() && self.snapshot.is_none()
    }

    pub(super) fn render(&mut self, ui: &mut egui::Ui, interactive: bool, tiled: bool) {
        ui.push_id(&self.session, |ui| {
            if let Some(texture) = &self.texture {
                self.display
                    .observe(ui.available_size() * ui.ctx().pixels_per_point());
                // Keep resize requests tied to the full pane even while a fixed
                // resolution desktop needs space above and below its image.
                if tiled {
                    let [w, h] = texture.size();
                    let visible_width = if self.monitor == 0 { w } else { w / 2 };
                    let image_height =
                        ui.available_width() * h as f32 / visible_width.max(1) as f32;
                    let top = (ui.available_height() - image_height) * 0.5;
                    if top > 0.0 {
                        ui.add_space(top);
                    }
                }
                self.input.desktop_region(
                    ui,
                    texture,
                    false,
                    self.monitor,
                    true,
                    self.view_only || !interactive,
                );
            } else if !self.session.is_empty() {
                ui.spinner();
                ui.label("Desktop wird geladen …");
            }
        });
    }
}

impl Tabs {
    pub(super) fn valid_split(&self, active: u64) -> Option<Split> {
        self.split.filter(|pair| {
            pair.contains(active)
                && pair
                    .sides
                    .iter()
                    .all(|id| self.tabs.iter().any(|t| t.tab_id == *id && t.can_tile()))
        })
    }

    pub(super) fn change_split(&mut self, pair: Option<Split>) {
        for t in &mut self.tabs {
            if self.split.is_some_and(|p| p.contains(t.tab_id))
                || pair.is_some_and(|p| p.contains(t.tab_id))
            {
                t.encoder.stop_input(&mut t.input);
            }
        }
        self.split = pair;
    }
}

pub(super) fn toolbar(
    ui: &mut egui::Ui,
    active: &Desktop,
    choices: &[&Target],
    split: &mut Option<Split>,
) {
    if choices.is_empty() {
        return;
    }
    if let Some(pair) = split {
        ui.menu_button("Anordnung", |ui| {
            for (stacked, label) in [(false, "Nebeneinander"), (true, "Untereinander")] {
                if ui
                    .selectable_value(&mut pair.stacked, stacked, label)
                    .clicked()
                {
                    ui.close();
                }
            }
            if ui.button("Seiten tauschen").clicked() {
                pair.sides.swap(0, 1);
                ui.close();
            }
            if choices.len() > 1 {
                ui.separator();
                ui.weak("Zweite Sitzung");
                for target in choices {
                    if ui
                        .selectable_label(pair.contains(target.tab), &target.name)
                        .on_hover_text(&target.endpoint)
                        .clicked()
                    {
                        let other = usize::from(pair.sides[0] == active.tab_id);
                        pair.sides[other] = target.tab;
                        ui.close();
                    }
                }
            }
        });
        return;
    }
    if !active.can_tile() {
        ui.add_enabled(false, egui::Button::new("Teilen"))
            .on_disabled_hover_text(
                "Vor dem Teilen die Aufnahme beenden oder das Bildschirmfoto abwarten.",
            );
        return;
    }
    let mut tile = |other| {
        *split = Some(Split {
            sides: [active.tab_id, other],
            stacked: false,
        })
    };
    if let [other] = choices {
        if ui
            .button("Teilen")
            .on_hover_text(format!("Neben {} anzeigen", other.name))
            .clicked()
        {
            tile(other.tab);
        }
    } else {
        ui.menu_button("Teilen …", |ui| {
            ui.weak("Zweite Sitzung");
            for target in choices {
                if ui
                    .button(&target.name)
                    .on_hover_text(&target.endpoint)
                    .clicked()
                {
                    tile(target.tab);
                    ui.close();
                }
            }
        });
    }
}

// Apply focus changes only after both panes have consumed this frame. The first
// click on a passive pane selects it locally and cannot reach either server.
pub(super) fn panes(
    ui: &mut egui::Ui,
    tabs: &mut [Desktop],
    targets: &[Target],
    active: u64,
    pair: Split,
    interactive: bool,
) -> (u64, Option<Split>) {
    let area = ui.available_rect_before_wrap();
    let mut next = (active, Some(pair));
    let palette = design::Palette::new(ui.visuals().dark_mode);
    for (id, rect) in pair
        .sides
        .into_iter()
        .zip(pair.rectangles(area, ui.spacing().item_spacing))
    {
        let Some(t) = tabs.iter_mut().find(|t| t.tab_id == id) else {
            continue;
        };
        let Some(target) = targets.iter().find(|target| target.tab == id) else {
            continue;
        };
        let selected = active == id;
        if rect.width() < 1. || rect.height() < 1. {
            continue;
        }
        let mut pane = ui.new_child(
            egui::UiBuilder::new()
                .id_salt(("rdp-pane", id))
                .max_rect(rect.shrink(3.)),
        );
        pane.shrink_clip_rect(rect);
        pane.spacing_mut().item_spacing = egui::vec2(4., 4.);
        pane.spacing_mut().button_padding = egui::vec2(6., 3.);
        pane.spacing_mut().interact_size.y = 26.;
        let (stroke, fill) = if selected {
            ((2., palette.accent), palette.selected)
        } else {
            ((1., palette.border), palette.surface)
        };
        pane.painter()
            .rect(rect, 7., fill, stroke, egui::StrokeKind::Inside);
        pane.horizontal(|ui| {
            let name = if selected {
                format!("Aktiv · {}", target.name)
            } else {
                target.name.clone()
            };
            let mut label = egui::RichText::new(name);
            if selected {
                label = label.strong().color(palette.accent);
            }
            let title = if t.view_only {
                egui::Button::new((design::Icon::Lock.atom(15.), label))
            } else {
                egui::Button::new(label)
            };
            let w = (ui.available_width() - 72.).max(1.);
            let mode = if t.view_only { " · Nur ansehen" } else { "" };
            if ui
                .add_sized([w, 26.], title.frame_when_inactive(false).truncate())
                .on_hover_text(format!("{}\n{}{mode}", target.name, target.endpoint))
                .clicked()
            {
                next.0 = id;
            }
            if ui
                .button("Einzeln")
                .on_hover_text("Nur diese Sitzung anzeigen. Beide bleiben verbunden.")
                .clicked()
            {
                next = (id, None);
            }
        });
        let content = pane.available_rect_before_wrap();
        if content.width() > 0. && content.height() > 0. {
            pane.painter().rect_filled(content, 3., palette.canvas);
            if !selected
                && interactive
                && pane
                    .interact(
                        content,
                        pane.scope_id().with("activate"),
                        egui::Sense::click(),
                    )
                    .on_hover_text("Klicken zum Aktivieren. Dieser Klick bleibt lokal.")
                    .clicked()
            {
                next.0 = id;
            }
            pane.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
                t.render(ui, selected && interactive, true);
            });
        }
    }
    ui.advance_cursor_after_rect(area);
    next
}

#[cfg(test)]
mod tests {
    use super::*;
    fn desktop(id: u64) -> Desktop {
        Desktop {
            server: format!("s{id}"),
            quick: None,
            display: Display::new("auto"),
            monitor: 0,
            retry: None,
            retry_at: None,
            reconnect: false,
            recording: None,
            snapshot: None,
            view_only: false,
            target: Value::Null,
            tab_id: id,
            request: id,
            session: format!("live-{id}"),
            texture: None,
            input: Default::default(),
            encoder: Default::default(),
            opening_since: Instant::now(),
            poll: Instant::now(),
        }
    }

    #[test]
    fn only_a_live_pair_can_remain_tiled() {
        let pair = Split {
            sides: [1, 2],
            stacked: true,
        };
        let mut rdp = Tabs {
            tabs: vec![desktop(1), desktop(2), desktop(3)],
            split: Some(pair),
            ..Default::default()
        };
        assert_eq!(pair.other(2), Some(1));
        assert_eq!(pair.other(1), Some(2));
        assert_eq!(pair.other(3), None);
        assert_eq!(rdp.valid_split(1), Some(pair));
        assert_eq!(rdp.valid_split(2), Some(pair));
        assert_eq!(rdp.valid_split(3), None);
        rdp.tabs[0].snapshot = Some(Snapshot::new("unused.png".into(), [640, 480]));
        assert_eq!(rdp.valid_split(2), None);
        rdp.tabs[0].snapshot = None;
        rdp.tabs[1].session.clear();
        assert_eq!(rdp.valid_split(1), None);
        rdp.tabs[1] = desktop(4);
        assert_eq!(rdp.valid_split(1), None);
    }

    #[test]
    fn changing_the_layout_releases_buttons_and_cancels_pending_text() {
        let mut rdp = Tabs {
            tabs: vec![desktop(1), desktop(2), desktop(3)],
            split: Some(Split {
                sides: [1, 2],
                stacked: false,
            }),
            ..Default::default()
        };
        for t in &mut rdp.tabs {
            t.input.buttons_at([10, 11], 1);
            t.input.key(0xffe3, true);
            assert_eq!(t.encoder.batch(&mut t.input).len(), 3);
            t.input.key(0x01000078, true);
        }
        rdp.change_split(Some(Split {
            sides: [2, 3],
            stacked: true,
        }));
        for t in &mut rdp.tabs {
            assert_eq!(
                t.encoder.batch(&mut t.input),
                vec![[2, 0x8000, 29, 0], [1, 0x1000, 10, 11]]
            );
            assert!(t.encoder.batch(&mut t.input).is_empty());
        }
    }

    #[test]
    fn first_click_on_either_layout_activates_without_remote_input() {
        for stacked in [false, true] {
            let ctx = egui::Context::default();
            let pair = Split {
                sides: [1, 2],
                stacked,
            };
            let mut tabs = [desktop(1), desktop(2)];
            for t in &mut tabs {
                t.texture = Some(ctx.load_texture(
                    &t.session,
                    egui::ColorImage::filled([160, 90], egui::Color32::BLACK),
                    egui::TextureOptions::LINEAR,
                ));
            }
            let targets = [1, 2].map(|tab| Target {
                tab,
                name: "Ein sehr langer Servername ".repeat(5),
                endpoint: "127.0.0.1".into(),
            });
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(500., 380.));
            let pos = if stacked {
                egui::pos2(90., 280.)
            } else {
                egui::pos2(340., 110.)
            };
            let mut click = |active, pos| {
                let mut selected = (active, Some(pair));
                for pressed in [None, Some(true), Some(false)] {
                    let mut events = vec![egui::Event::PointerMoved(pos)];
                    if let Some(pressed) = pressed {
                        events.push(egui::Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: Default::default(),
                        });
                    }
                    let mut out = ctx.run_ui(
                        egui::RawInput {
                            screen_rect: Some(screen),
                            events,
                            ..Default::default()
                        },
                        |ui| {
                            selected = panes(ui, &mut tabs, &targets, active, pair, true);
                            assert!(screen.contains_rect(ui.min_rect()));
                        },
                    );
                    out.textures_delta.clear();
                }
                selected
            };
            assert_eq!(click(1, pos), (2, Some(pair)));
            let single_button = egui::pos2(460., if stacked { 210. } else { 15. });
            assert_eq!(click(2, single_button), (2, None));
            assert!(tabs.iter().all(|t| !t.input.has_events()));
        }
    }
}

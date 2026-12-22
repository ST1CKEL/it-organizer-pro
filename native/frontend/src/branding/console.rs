//! Decorative login terminal. The fixed transcript is drawn without any input widget or shell.
use super::{
    LockCat,
    ping::{self, CORAL, LIME, MINT},
};
use eframe::egui::{self, Align2, Color32, FontId, Painter, Pos2, Rect, Vec2, pos2, vec2};

const SCREEN: Color32 = Color32::from_rgb(4, 24, 23);
const TITLE: Color32 = Color32::from_rgb(17, 66, 54);
const RIM: Color32 = Color32::from_rgb(88, 189, 145);

// Each loop starts with ssh and ends with exit. Times are in 100 ms ticks.
const PERIOD: usize = 45;
const PING: &[(&str, &str)] = &[
    ("ssh ping@futterbox", "Pfotenabdruck passt."),
    ("uptime", "Seit 4 Uhr hungrig."),
    ("df -h /napf", "99 % voll. Fast leer!"),
    ("scp nas:lachs /napf/", "1 Lachs/s"),
    ("exit", "Satt. Bis gleich!"),
];
const SHELL: &[(&str, &str)] = &[
    ("ssh demo@server01", "Willkommen!"),
    ("uptime", "42 Tage, 1 Nutzer"),
    ("exit", "Sitzung beendet."),
];

pub(crate) fn lock_background(ui: &egui::Ui, area: Rect, show_cat: bool) -> LockCat {
    let painter = ui.painter().with_clip_rect(area);
    let width = (area.width() * 0.79)
        .min(area.height() * 0.82)
        .min(456.)
        .round();
    let pixel = (width / 68.).round();
    let font = (width / 20.).clamp(13., 21.).round();
    let size = vec2(width, font * 12.);
    let headroom = if show_cat { 18. * pixel } else { 0. };
    let mid = area.center() + vec2(0., headroom / 2. + area.height() * 0.03);
    let window = Rect::from_center_size(mid.round(), size).round();
    let center = window.center_top().round();

    backdrop(&painter, area, window.top());
    if show_cat {
        sparkles(&painter, window);
    }
    // The native login already ticks every 100 ms. No continuous repaint loop.
    let tick = (ui.style().animation_time > 0.).then(|| (ui.input(|i| i.time) * 10.) as usize);
    let salmon = terminal(&painter, window, font, show_cat, tick);
    LockCat::Terminal {
        center,
        pixel,
        salmon,
    }
}

fn backdrop(p: &Painter, area: Rect, horizon: f32) {
    let mut mesh = egui::Mesh::default();
    for (y, color) in [
        (area.top(), Color32::from_rgb(4, 32, 27)),
        (horizon, Color32::from_rgb(10, 64, 49)),
        (area.bottom(), Color32::from_rgb(3, 32, 28)),
    ] {
        mesh.colored_vertex(pos2(area.left(), y), color);
        mesh.colored_vertex(pos2(area.right(), y), color);
    }
    mesh.indices.extend([0, 1, 2, 2, 1, 3, 2, 3, 4, 4, 3, 5]);
    let dot = Color32::from_rgba_unmultiplied(121, 232, 183, 27);
    for x in (12..area.width() as usize).step_by(24) {
        for y in (12..area.height() as usize).step_by(24) {
            mesh.add_colored_rect(
                Rect::from_min_size(area.min + vec2(x as f32, y as f32), Vec2::splat(1.5)),
                dot,
            );
        }
    }
    p.add(mesh);
}

fn sparkles(p: &Painter, window: Rect) {
    // Stepped pinpricks of light beside the ears, clear of the paws and sleep bubbles.
    let unit = window.width() / 100.;
    for (x, y, scale, color) in [
        (-33., -21., 0.84, MINT),
        (-41., -10., 0.44, LIME),
        (31., -13., 0.95, LIME),
        (40., -24., 0.5, MINT),
    ] {
        let c = (window.center_top() + vec2(x, y) * unit).round();
        let d = (unit * scale).round();
        for size in [vec2(1., 5.), vec2(5., 1.), Vec2::splat(2.)] {
            p.rect_filled(Rect::from_center_size(c, size * d), 0, color);
        }
    }
}

// Use the same stepped corners for the shadow, rim and glass.
fn panel(p: &Painter, rect: Rect, step: f32, color: Color32) {
    for (inset, height) in [(0., 2.), (1., 1.), (2., 0.)] {
        p.rect_filled(rect.shrink2(vec2(inset, height) * step), 0, color);
    }
}

fn frame(p: &Painter, rect: Rect, font: f32, title: &str) {
    let step = (font / 4.).round();
    panel(
        p,
        rect.translate(Vec2::splat(step * 2.)),
        step,
        Color32::from_rgb(2, 28, 23),
    );
    panel(p, rect, step, RIM);
    let inside = rect.shrink(2.);
    panel(p, inside, step, SCREEN);
    let bar = inside.with_max_y(rect.top() + font * 2.35);
    panel(&p.with_clip_rect(bar), inside, step, TITLE);
    p.hline(
        bar.x_range(),
        bar.bottom(),
        (1., Color32::from_rgb(41, 106, 83)),
    );
    for (i, color) in [CORAL, LIME, MINT].into_iter().enumerate() {
        let dot = bar.left_center() + vec2(font * (1.2 + i as f32 * 0.96), 0.);
        p.rect_filled(
            Rect::from_center_size(dot, Vec2::splat(step * 2.)).round(),
            1,
            color,
        );
    }
    p.text(
        bar.center(),
        Align2::CENTER_CENTER,
        title,
        FontId::monospace(font * 0.83),
        Color32::from_rgb(192, 230, 215),
    );
}

// Return the fish's launch point only while the new transfer shows 100%.
fn terminal(
    p: &Painter,
    rect: Rect,
    font: f32,
    show_cat: bool,
    tick: Option<usize>,
) -> Option<Pos2> {
    // Keep the previous exchange visible while typing the next command.
    let lines = if show_cat { PING } else { SHELL };
    let index = (tick.unwrap_or_default() / PERIOD) % lines.len();
    let phase = tick.map_or(PERIOD, |t| t % PERIOD);
    let previous = lines[index];
    let next = lines[(index + 1) % lines.len()];
    let reply_at = next.0.len() + 6;
    let last = if phase < reply_at { previous } else { next };
    let title = if last.0 == "exit" {
        "localhost"
    } else {
        lines[0].0.trim_start_matches("ssh ")
    };
    frame(p, rect, font, title);
    let start = rect.min + vec2(1.35, 4.05) * font;
    let face = FontId::monospace(font);
    let text = |at, s: &str, color| p.text(at, Align2::LEFT_CENTER, s, face.clone(), color);
    let prompt = |at| {
        text(at, "$", LIME);
        at + vec2(1.22 * font, 0.)
    };
    let cursor = |at| {
        if tick.is_none_or(|t| t % 10 < 6) {
            p.rect_filled(
                Rect::from_center_size(at + vec2(font * 0.34, 0.), vec2(0.52, 1.) * font).round(),
                0,
                MINT,
            );
        }
    };
    let mut salmon = None;
    for (row, (cmd, reply)) in [previous, next].into_iter().enumerate() {
        let at = prompt(start + vec2(0., row as f32 * 3.2 * font));
        let n = if row == 0 {
            cmd.len()
        } else {
            phase.saturating_sub(3).min(cmd.len())
        };
        let typed = &cmd[..cmd.floor_char_boundary(n)];
        let (name, args) = typed.split_at(typed.find(' ').unwrap_or(typed.len()));
        let mut end = at;
        for (part, color) in [(name, MINT), (args, Color32::from_rgb(231, 248, 239))] {
            if !part.is_empty() {
                end = text(end, part, color).right_center();
            }
        }
        if row == 1 && phase < reply_at {
            cursor(end);
            return None;
        }
        let output_at = at + vec2(0., font * 1.4);
        if name == "scp" {
            let progress = if row == 0 {
                10
            } else {
                (phase - reply_at).min(10)
            };
            for i in 0..10 {
                let center = output_at + vec2((i as f32 + 0.5) * 0.48 * font, 0.);
                let fill = if i < progress { MINT } else { TITLE };
                p.rect_filled(
                    Rect::from_center_size(center, vec2(0.38, 0.78) * font).round(),
                    0,
                    fill,
                );
            }
            let rate = text(
                output_at + vec2(5.3 * font, 0.),
                &format!("{:3}% {reply}", progress * 10),
                MINT,
            );
            if progress < 10 {
                return None;
            }
            if row == 1 {
                salmon = Some(rate.right_center() - vec2(font * 2., 0.));
            }
            continue;
        }
        let output = text(output_at, reply, Color32::from_rgb(183, 210, 204));
        if show_cat && cmd == "exit" {
            let heart = output.right_center() + vec2(0.55, -0.36) * font;
            ping::pixels(p, heart, (font / 8.).round(), ping::HEART_SPRITE);
        }
    }
    cursor(prompt(start + vec2(0., 6.4 * font)));
    salmon
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, RawInput, Shape};

    #[test]
    fn terminal_types_only_its_script_and_respects_reduced_motion() {
        for reduced in [false, true] {
            let ctx = egui::Context::default();
            ctx.set_fonts(crate::fonts::definitions());
            crate::design::apply(&ctx, true, Default::default(), reduced);
            let frame = |time, events, cat| {
                let input = RawInput {
                    time: Some(time),
                    events,
                    ..Default::default()
                };
                let mut output = ctx.run_ui(input, |ui| {
                    lock_background(
                        ui,
                        Rect::from_min_size(egui::Pos2::ZERO, vec2(351., 450.)),
                        cat,
                    );
                });
                output.textures_delta.clear();
                assert!(ctx.memory(|m| m.focused().is_none()));
                output.shapes
            };
            let start = frame(0., vec![], true);
            let typed = frame(0.7, vec![], true);
            assert_eq!(typed == start, reduced);
            let events = vec![Event::Text("sample".into()), Event::Paste("sample".into())];
            assert!(frame(0.7, events, true) == typed);
            assert_eq!(frame(5., vec![], true) == start, reduced);
            for shape in frame(2., vec![], false) {
                if let Shape::Text(line) = shape.shape {
                    assert!(!line.galley.text().contains("ping"));
                }
            }
        }
    }

    #[test]
    fn ssh_title_and_prompt_follow_the_simulated_transfer_and_logout() {
        let ctx = egui::Context::default();
        let frame = |tick| {
            let mut output = ctx.run_ui(RawInput::default(), |ui| {
                let area = Rect::from_min_size(pos2(0., 0.), vec2(370., 228.));
                terminal(ui.painter(), area, 19., true, Some(tick));
            });
            output.textures_delta.clear();
            output
                .shapes
                .into_iter()
                .filter_map(|s| match s.shape {
                    Shape::Text(line) => Some(line.galley.text().trim().to_owned()),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        let copying = frame(2 * PERIOD + 31);
        assert_eq!(copying[0], "ping@futterbox");
        assert_eq!(copying.last().unwrap(), "50% 1 Lachs/s");
        let done = frame(3 * PERIOD - 1);
        assert!(done.iter().any(|s| s == "100% 1 Lachs/s"));
        assert_eq!(done.last().unwrap(), "$");
        assert_eq!(frame(4 * PERIOD - 1)[0], "localhost");
        assert_eq!(frame(4 * PERIOD + 5)[0], "localhost");
        assert_eq!(frame(5 * PERIOD - 1)[0], "ping@futterbox");
    }

    #[test]
    fn salmon_leaves_the_completed_transfer_and_disappears_in_three_bites() {
        let ctx = egui::Context::default();
        crate::design::apply(&ctx, true, Default::default(), false);
        let frame = |time, cover| {
            let input = RawInput {
                time: Some(time),
                ..Default::default()
            };
            let mut rim = 0.;
            let mut output = ctx.run_ui(input, |ui| {
                let area = Rect::from_min_size(Pos2::ZERO, vec2(468., 690.));
                let cat = lock_background(ui, area, true);
                let LockCat::Terminal { center, .. } = cat else {
                    unreachable!()
                };
                rim = center.y;
                cat.paint(ui, cover);
            });
            output.textures_delta.clear();
            let mut fish = Rect::NOTHING;
            for shape in output.shapes {
                if let Shape::Mesh(mesh) = shape.shape
                    && mesh.vertices.iter().any(|v| v.color == ping::SALMON)
                {
                    let visible = mesh.calc_bounds().intersect(shape.clip_rect);
                    if visible.is_positive() {
                        fish = fish.union(visible);
                    }
                }
            }
            fish.translate(vec2(0., -rim))
        };
        assert!(!frame(12.5, false).is_positive()); // 90%
        frame(12.61, false); // 100%
        assert!(frame(12.75, false).top() > 0.);
        let held = frame(13.78, false); // The scp line has scrolled up.
        assert!(held.bottom() < 0.);
        let first = frame(14.03, false).width();
        let second = frame(14.31, false).width();
        assert!(held.width() > first && first > second && second > 0.);
        assert!(!frame(14.63, false).is_positive());

        // Typing interrupts the next catch, even if the field is cleared at 100%.
        frame(35.11, false);
        assert!(frame(35.25, false).is_positive());
        assert!(!frame(35.33, true).is_positive());
        assert!(!frame(35.48, false).is_positive());
        assert!(!frame(35.95, false).is_positive());
    }

    #[test]
    fn paws_rest_on_the_top_edge_and_transcript_fits_portrait_and_landscape() {
        // Exercise logical points at standard, fractional and Retina scale factors.
        for scale in [1.0, 1.25, 1.5, 2.0] {
            check_scene_bounds(scale);
        }
    }

    fn check_scene_bounds(scale: f32) {
        let ctx = egui::Context::default();
        ctx.set_fonts(crate::fonts::definitions());
        ctx.set_pixels_per_point(scale);
        for size in [vec2(680., 280.), vec2(351., 450.), vec2(576., 860.)] {
            let area = Rect::from_min_size(pos2(0., 0.), size);
            for step in 1..=PING.len() {
                let input = RawInput {
                    time: Some((step * PERIOD - 1) as f64 / 10.),
                    ..Default::default()
                };
                let mut output = ctx.run_ui(input, |ui| {
                    let cat = lock_background(ui, area, true);
                    cat.paint(ui, false);
                });
                output.textures_delta.clear();
                assert_eq!(ctx.pixels_per_point(), scale);
                let mut window = Rect::NOTHING;
                let mut paws = Rect::NOTHING;
                for shape in output.shapes {
                    match shape.shape {
                        Shape::Rect(r) if r.fill == RIM => {
                            window = window.union(r.rect);
                        }
                        Shape::Text(line) => {
                            let bounds = line.visual_bounding_rect();
                            assert!(
                                window.contains_rect(bounds),
                                "{:?} at {bounds:?} outside {window:?}",
                                line.galley.text()
                            );
                        }
                        Shape::Mesh(mesh) if window.is_positive() => {
                            let bounds = mesh.calc_bounds();
                            // Exclude the pixel heart inside the terminal.
                            if bounds.top() < window.top() {
                                paws = paws.union(bounds);
                            }
                        }
                        _ => {}
                    }
                }
                assert!(area.contains_rect(window));
                assert!(area.contains_rect(paws));
                assert_eq!(paws.bottom(), window.top());
            }
        }
    }
}

//! Ping on the lock screen and home page. The terminal replies are purely decorative.
mod salmon;

use eframe::egui::{self, Color32, Painter, Pos2, Rect, Vec2, pos2, vec2};

const REPLIES: &[(&str, &str)] = &[
    ("$ ping katze", "Miau! ttl=9"),
    ("$ git blame", "Der Hund."),
    ("$ sudo miau", "MIAU!"),
    ("$ whoami", "root. Klar."),
];
pub(super) const MINT: Color32 = Color32::from_rgb(143, 236, 188);
const JADE: Color32 = Color32::from_rgb(28, 131, 98);
pub(super) const SALMON: Color32 = Color32::from_rgb(255, 119, 68);
pub(super) const LIME: Color32 = Color32::from_rgb(234, 255, 102);
const INK: Color32 = Color32::from_rgb(2, 28, 23);
pub(super) const CORAL: Color32 = Color32::from_rgb(255, 146, 132);
const CATCH: f32 = 0.64;
const HALF_JUMP: f32 = 0.30;
const LAND: f32 = CATCH + HALF_JUMP;
const HEART: f32 = 0.78;
pub(super) const HEART_SPRITE: &[&str] = &[
    " pp pp ", "ppppppp", "ppppppp", " ppppp ", "  ppp  ", "   p   ",
];
const PAW: &[&str] = &[
    "  ggg  ", " gwpwg ", "gpwwwpg", "gwwpwwg", "gwpppwg", "gawwwag", " gawag ", " gawag ",
    " gaaag ", "  ggg  ",
];
const WELCOME_APEX: f32 = 0.56;
const WELCOME_END: f32 = 1.5;
const WAVE_END: f32 = 1.65;
const NAP_AFTER: f64 = 60.;
const WAKE_DURATION: f64 = 2.65;
const END: f32 = 2.95;
const FADE: f32 = 0.18;

/// Both layouts paint a decoration only. No click target or tab stop on the lock screen.
pub(crate) enum LockCat {
    Terminal {
        center: Pos2,
        pixel: f32,
        salmon: Option<Pos2>,
    },
    BesideTitle(Rect),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum LockGesture {
    Peek,
    Wave,
}

impl LockGesture {
    fn id() -> egui::Id {
        egui::Id::unique("ping-lock-gesture")
    }

    // Each event replaces the last gesture. Neither the form nor its error label replays it.
    pub(crate) fn start(self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        ctx.data_mut(|d| {
            d.remove::<Play>(play_id());
            d.insert_temp(Self::id(), (self, now));
        });
    }

    pub(crate) fn started(self, ctx: &egui::Context) -> Option<f64> {
        let (gesture, start) = ctx.data(|d| d.get_temp::<(Self, f64)>(Self::id()))?;
        (gesture == self).then_some(start)
    }

    fn elapsed(self, ui: &egui::Ui, cover: bool, duration: f32) -> Option<f32> {
        let start = self.started(ui.ctx())?;
        let t = (ui.input(|i| i.time) - start) as f32;
        if cover || t >= duration {
            ui.data_mut(|d| d.remove::<(Self, f64)>(Self::id()));
            return None;
        }
        Some(t)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Rest {
    Awake,
    Sleeping(f64),
    Waking(f64),
}

#[derive(Clone, Copy)]
struct Swat {
    target: Vec2,
    t: f32,
}

impl Swat {
    const LIFT: f32 = 0.08;
    const END: f32 = 0.56;

    // Distances are in sprite pixels relative to the midpoint between the eyes.
    fn update(ui: &egui::Ui, gaze: Option<Vec2>) -> Option<Self> {
        let (now, moved) = ui.input(|i| {
            let moved = i
                .raw
                .events
                .iter()
                .any(|e| matches!(e, egui::Event::PointerMoved(_)));
            (i.time, moved)
        });
        let swat = ui.data_mut(|d| {
            let swing =
                d.get_temp_mut_or_default::<Option<(f64, Vec2)>>(egui::Id::unique("ping-swat"));
            let Some(delta) = gaze else {
                *swing = None;
                return None;
            };
            let distance = delta.length();
            let close = distance <= 13.;
            if moved && close {
                swing.get_or_insert((now, delta));
            }
            let (start, target) = swing.as_mut()?;
            let t = (now - *start) as f32;
            if t >= Self::END {
                // Require a retreat before the next swat, even if the pointer jitters.
                if distance >= 16. {
                    *swing = None;
                }
                return None;
            }
            // Track the mouse until just before contact, without switching paws mid-swing.
            if t < 0.20 && close && delta.x.signum() == target.x.signum() {
                *target = delta;
            }
            Some(Self { target: *target, t })
        });
        if swat.is_some() {
            ui.ctx().request_repaint();
        }
        swat
    }

    fn paint(self, painter: &Painter, eyes: Pos2, pixel: f32) {
        let side = self.target.x.signum();
        let compact = pixel == 2.;
        let mut target = self.target;
        if compact {
            target.x = target.x.clamp(-12., 9.);
        }
        // Let the toes pass just over the cursor tip so the pads stay visible.
        target.y = (target.y - 1.5).clamp(-3.5, 6.);

        // A quick upward arc, a beat with the pads out, then a slower return.
        let ease = |a, b| {
            egui::emath::easing::quadratic_in_out(egui::remap_clamp(self.t, a..=b, 0.0..=1.0))
        };
        let reach = ease(Self::LIFT, 0.24) * (1. - ease(0.30, Self::END));
        let mut paw = egui::lerp(vec2(5. * side, 11.)..=target, reach);
        paw.y -= 2. * (reach * std::f32::consts::PI).sin();

        // Pivot the foreleg back towards the shoulder as the paw reaches out.
        let arm = ["gawag"; 13];
        let rows = ((9. - paw.y).round() as usize).min(arm.len());
        if rows > 1 {
            let bend = if paw.x.abs() < 7. { side } else { 0. };
            pixel_rows(
                painter,
                eyes + (paw - vec2(2.5, 0.)) * pixel,
                pixel,
                &arm[..rows],
                |y| {
                    let u = y / (rows - 1) as f32;
                    (5. * side - paw.x) * u + bend * 4. * u * (1. - u)
                },
            );
        }
        let origin = eyes + (paw - vec2(3.5, 3.)) * pixel;
        let toes = (14. - paw.y).round().min(7.) as usize;
        pixels(painter, origin, pixel, &PAW[..toes]);
        if !compact && (0.21..0.36).contains(&self.t) {
            let flash = if side < 0. {
                ["   y ", " y  y", "  y  ", "yy   "]
            } else {
                [" y   ", "y  y ", "  y  ", "   yy"]
            };
            pixels(
                painter,
                origin + vec2(1. + 4. * side, -4.) * pixel,
                pixel,
                &flash,
            );
        }
    }
}

impl LockCat {
    fn rest(ui: &egui::Ui, busy: bool) -> Rest {
        // The text field may already have consumed the key. Only inspect event kinds.
        let (now, active) = ui.input(|i| {
            use egui::Event;
            let active = i.raw.events.iter().any(|event| match event {
                Event::MouseMoved(delta) => *delta != egui::Vec2::ZERO,
                Event::PointerMoved(_)
                | Event::PointerButton { .. }
                | Event::MouseWheel { .. }
                | Event::Key { .. }
                | Event::Text(_)
                | Event::Paste(_)
                | Event::Touch { .. } => true,
                _ => false,
            });
            (i.time, active)
        });
        let frame = ui.ctx().cumulative_frame_nr();
        let motion = ui.style().animation_time > 0.;
        ui.data_mut(|d| {
            let (seen, last, rest) = d
                .get_temp_mut_or_insert_with(egui::Id::unique("ping-idle"), || {
                    (frame, now, Rest::Awake)
                });
            // Time in the unlocked workspace does not count towards a nap.
            if busy || frame.saturating_sub(*seen) > 1 {
                *rest = Rest::Awake;
                *last = now;
            } else if active {
                // Only wake from a displayed nap. Continued motion must not restart the yawn.
                if matches!(rest, Rest::Sleeping(_)) {
                    *rest = if motion {
                        Rest::Waking(now)
                    } else {
                        Rest::Awake
                    };
                }
                *last = now;
            } else if now - *last >= NAP_AFTER {
                *rest = Rest::Sleeping(*last + NAP_AFTER);
            }
            if let Rest::Waking(start) = *rest
                && (!motion || now - start >= WAKE_DURATION)
            {
                *rest = Rest::Awake;
            }
            *seen = frame;
            *rest
        })
    }

    // The workspace opens immediately. Hand the celebration over to the home artwork.
    pub(crate) fn welcome(ctx: &egui::Context) {
        let start = ctx.input(|i| i.time);
        ctx.data_mut(|d| d.insert_temp(play_id(), Play::Welcome(start)));
    }

    #[cfg(feature = "ui-test")]
    pub(crate) fn welcoming(ctx: &egui::Context) -> bool {
        ctx.data(|d| matches!(d.get_temp(play_id()), Some(Play::Welcome(_))))
    }

    fn peek_amount(ui: &egui::Ui, cover: bool) -> Option<f32> {
        const DURATION: f32 = 1.7;
        let t = LockGesture::Peek.elapsed(ui, cover, DURATION)?;
        if ui.style().animation_time == 0. {
            ui.ctx().request_repaint_after_secs(DURATION - t);
            return Some(1.);
        }
        let amount = egui::remap_clamp(t, 0.18..=0.56, 0.0..=1.0)
            * egui::remap_clamp(t, 1.30..=1.55, 1.0..=0.0);
        // Hold the pose without continuously redrawing the login form.
        let next = match t {
            ..0.18 => 0.18,
            0.56..1.30 => 1.30,
            1.55.. => DURATION,
            _ => t,
        };
        ui.ctx().request_repaint_after_secs(next - t);
        Some(amount)
    }

    pub(crate) fn paint(self, ui: &egui::Ui, cover: bool) {
        let painter = ui.painter();
        let peek = Self::peek_amount(ui, cover);
        let wave = LockGesture::Wave.elapsed(ui, cover, WAVE_END);
        let (center, pixel, fish) = match self {
            Self::Terminal {
                center,
                pixel,
                salmon,
            } => {
                if peek.is_some_and(|p| p > 0.75) {
                    pixels(
                        painter,
                        center + vec2(10., -21.) * pixel,
                        pixel,
                        &[
                            " yyy ", "y   y", "    y", "  yy ", "  y  ", "     ", "  y  ",
                        ],
                    );
                }
                (
                    center,
                    pixel,
                    salmon.map(|source| (source - center) / pixel),
                )
            }
            Self::BesideTitle(space) => {
                let center = space.right_center() - vec2(30., 0.);
                painter.rect_filled(Rect::from_center_size(center, vec2(60., 44.)), 9, INK);
                (center + vec2(4., 18.), 2., None)
            }
        };
        // A previous unlock may have left both paws up in the animation cache.
        let lift = ui.ctx().animate_bool_with_time(
            ui.make_persistent_id("ping-cover-eyes"),
            cover || peek.is_some(),
            if wave.is_some() {
                0.
            } else {
                ui.style().animation_time * 2.5
            },
        );
        let feet = center - vec2(3. * pixel, 0.);
        let busy = cover || peek.is_some() || wave.is_some();
        let rest = Self::rest(ui, busy);
        let playful = !busy && rest == Rest::Awake && lift == 0. && ui.style().animation_time > 0.;
        let meal = salmon::update(ui, fish, playful && matches!(self, Self::Terminal { .. }));
        let gaze = if playful && meal.is_none() {
            let eyes = center - vec2(0., 11. * pixel);
            ui.input(|i| i.pointer.hover_pos().map(|pos| (pos - eyes) / pixel))
        } else {
            None
        };
        let swat = Swat::update(ui, gaze);
        if let Some((source, t)) = meal {
            salmon::paint(painter, center, pixel, source, t);
            ui.ctx().request_repaint();
            return;
        }
        match rest {
            Rest::Sleeping(start) => {
                nap(ui, feet, pixel, (ui.input(|i| i.time) - start) as f32);
                return;
            }
            Rest::Waking(start) => {
                wake(painter, feet, pixel, (ui.input(|i| i.time) - start) as f32);
                ui.ctx().request_repaint();
                return;
            }
            Rest::Awake => {}
        }
        let pose = if let Some(t) = wave {
            if ui.style().animation_time == 0. {
                ui.ctx().request_repaint_after_secs(WAVE_END - t);
                Pose::Wave {
                    lift: 1.,
                    swing: 0.,
                }
            } else {
                ui.ctx().request_repaint();
                const RAISE: f32 = 0.28;
                let lift = (t.min(WAVE_END - t) / RAISE).clamp(0., 1.);
                let phase = egui::remap_clamp(t, RAISE..=WAVE_END - RAISE, 0.0..=2.0);
                Pose::Wave {
                    lift: egui::emath::easing::quadratic_in_out(lift),
                    swing: (phase * std::f32::consts::TAU).sin(),
                }
            }
        } else if let Some(delta) = gaze {
            Pose::Look { delta, swat }
        } else {
            Pose::Guard {
                lift,
                peek: peek.unwrap_or_default(),
            }
        };
        draw_cat(painter, feet, pose, pixel);
    }
}

fn nap(ui: &egui::Ui, feet: Pos2, pixel: f32, t: f32) {
    let motion = ui.style().animation_time > 0.;
    let height = if motion {
        let settle = egui::emath::easing::quadratic_in_out((t / 0.6).min(1.));
        18. - 4. * settle + 0.4 * (t * 1.8).sin()
    } else {
        14.
    };
    draw_cat(ui.painter(), feet, Pose::Nap(height), pixel);
    // Three pixel Zs rise from the ear. The title plate only has ten points of headroom.
    for (i, glyph) in [
        ["aaaaa", "   a ", "  a  ", " a   ", "aaaaa"],
        ["wwwww", "   w ", "  w  ", " w   ", "wwwww"],
        ["yyyyy", "   y ", "  y  ", " y   ", "yyyyy"],
    ]
    .iter()
    .enumerate()
    {
        let i = i as f32;
        let age = t - 0.55 - 0.5 * i;
        if motion && age < 0. {
            break;
        }
        let (offset, size) = if pixel == 2. {
            (vec2(2.5 + 3.5 * i, -17. - 0.5 * i), 1.)
        } else {
            let drift = if motion { 0.6 * (age * 1.8).sin() } else { 0. };
            (
                vec2(4. + 4. * i, -17.5 - 2.9 * i - drift),
                (pixel * (0.4 + i * 0.2)).round(),
            )
        };
        pixels(ui.painter(), feet + offset * pixel, size, glyph);
    }
}

fn wake(painter: &Painter, feet: Pos2, pixel: f32, t: f32) {
    let ease = |from, to| {
        egui::emath::easing::quadratic_in_out(egui::remap_clamp(t, from..=to, 0.0..=1.0))
    };
    let pose = if t < 1.18 {
        // Blink awake, lift the chin and open the mouth before bowing forward.
        let gape = ease(0.16, 0.56) * (1. - ease(0.87, 1.16));
        let height = 14. + 4. * ease(0., 0.48) + 1.5 * gape;
        Pose::Yawn { height, gape }
    } else {
        let reach = ease(1.18, 1.79) * (1. - ease(2.12, WAKE_DURATION as f32));
        Pose::Stretch(reach)
    };
    draw_cat(painter, feet, pose, pixel);
}

#[derive(Clone, Copy)]
enum Play {
    Welcome(f64),
    Chase { start: f64, reply: usize },
}

fn play_id() -> egui::Id {
    egui::Id::unique("ping-play")
}

pub(super) fn show(ui: &egui::Ui, area: Rect, node: Pos2, trace: [Pos2; 4]) {
    let now = ui.input(|i| i.time);
    let motion = ui.style().animation_time > 0.;
    let mut play = ui.data(|d| d.get_temp::<Play>(play_id()));
    let feet = pos2(node.x.max(area.left() + 32.0), node.y).round();
    // Leave room for the ears and rising heart even in a compact header.
    let height = (feet.y - area.top() - 62.).clamp(0., 44.);
    let mut target = Rect::from_center_size(feet - vec2(0., 16.), vec2(60., 44.));
    if motion
        && let Some(Play::Welcome(start)) = play
        && now - start < f64::from(WELCOME_APEX + HALF_JUMP)
    {
        // A click can start the game both in midair and at the landing spot.
        target.min.y -= height;
    }
    let id = ui.make_persistent_id("server-cat");
    let response = ui
        .interact(target, id, egui::Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    if response.clicked() {
        let reply = match play {
            Some(Play::Chase { reply, .. }) => (reply + 1) % REPLIES.len(),
            _ => 0,
        };
        let next = Play::Chase { start: now, reply };
        ui.data_mut(|d| d.insert_temp(play_id(), next));
        play = Some(next);
    }
    let active = play.filter(|p| match *p {
        Play::Welcome(start) => now - start < f64::from(WELCOME_END),
        Play::Chase { start, .. } => now - start < f64::from(END),
    });
    response.widget_info(|| {
        let label = if let Some(Play::Chase { reply, .. }) = active {
            let (command, answer) = REPLIES[reply];
            format!("Mit Serverkatze Ping spielen, {command}, {answer}")
        } else {
            "Mit Serverkatze Ping spielen".into()
        };
        egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), label)
    });
    if !ui.is_rect_visible(area) {
        return;
    }
    let mut painter = ui.painter().with_clip_rect(area);
    if response.has_focus() {
        painter.rect_stroke(target, 7, (1.5, MINT), egui::StrokeKind::Inside);
    }
    let (t, reply) = match active {
        Some(Play::Welcome(start)) => {
            let t = (now - start) as f32;
            if motion {
                jump(&painter, feet, height, t);
                ui.ctx().request_repaint();
            } else {
                cat(&painter, feet, Pose::Happy);
                pixels(&painter, feet + vec2(-1., -50.), 2., HEART_SPRITE);
                ui.ctx().request_repaint_after_secs(WELCOME_END - t);
            }
            return;
        }
        Some(Play::Chase { start, reply }) => ((now - start) as f32, reply),
        None => {
            let awake = response.hovered() || response.has_focus();
            cat(
                &painter,
                feet,
                if awake { Pose::Alert } else { Pose::Nap(14.) },
            );
            return;
        }
    };
    if motion && t < CATCH + HEART {
        chase(&painter, feet, trace, t);
    } else {
        cat(&painter, feet, Pose::Happy);
    }
    if !motion || t >= LAND {
        if motion {
            painter.multiply_opacity(((t - LAND) / 0.12).min((END - t) / FADE).min(1.));
        }
        speech(&painter, area, feet, REPLIES[reply]);
    }
    // A held reply and reduced motion only need a wake-up to clear the bubble.
    if !motion {
        ui.ctx().request_repaint_after_secs(END - t);
    } else if (CATCH + HEART..END - FADE).contains(&t) {
        ui.ctx().request_repaint_after_secs(END - FADE - t);
    } else {
        ui.ctx().request_repaint();
    }
}

fn jump(painter: &Painter, feet: Pos2, height: f32, t: f32) {
    let phase = (t - WELCOME_APEX) / HALF_JUMP;
    if t < 0.18 {
        let lift = egui::remap_clamp(t, 0.02..=0.18, 1.0..=0.0);
        cat(painter, feet, Pose::Guard { lift, peek: 0. });
    } else if (-1.0..1.0).contains(&phase) {
        let rise = height * (1. - phase * phase);
        cat(painter, feet - vec2(0., rise), Pose::Cheer);
    } else if t < WELCOME_APEX + HALF_JUMP + 0.08 {
        // Compress briefly before pushing off and again as the paws touch down.
        cat(painter, feet, Pose::Crouch);
    } else {
        cat(painter, feet, Pose::Happy);
    }
    let pop = WELCOME_APEX - 0.08;
    if t >= pop {
        let rise = egui::remap_clamp(t, pop..=WELCOME_END, 0.0..=10.0);
        let mut heart = painter.clone();
        heart.multiply_opacity(((WELCOME_END - t) / FADE).min(1.));
        pixels(
            &heart,
            feet - vec2(1., height + 52. + rise),
            2.,
            HEART_SPRITE,
        );
    }
}

fn chase(painter: &Painter, feet: Pos2, trace: [Pos2; 4], t: f32) {
    let [_, elbow, turn, end] = trace;
    let wire_y = |x| egui::remap_clamp(x, elbow.x..=turn.x, elbow.y..=turn.y);
    // At the apex the raised paw is 26 points to the right and 19 above the feet.
    let reach = feet.x + 40.;
    let height = feet.y - wire_y(reach) - 19.;
    if t < CATCH {
        packet(painter, end.x, reach, wire_y, t / CATCH);
    } else {
        let rise = (t - CATCH) / HEART;
        let heart = pos2(reach, wire_y(reach) - 12. - 25. * rise);
        pixels(painter, heart, 2., HEART_SPRITE);
    }
    if t < CATCH - HALF_JUMP {
        cat(painter, feet, Pose::Alert);
    } else if t < LAND {
        let jump = 1. - ((t - CATCH) / HALF_JUMP).powi(2);
        cat(painter, feet + vec2(14., -height) * jump, Pose::Leap);
    } else {
        cat(painter, feet, Pose::Happy);
    }
}

fn packet(painter: &Painter, end: f32, reach: f32, wire_y: impl Fn(f32) -> f32, progress: f32) {
    // In a narrow header there is no extended trace. Start just inside the server instead.
    let source = end.max(reach + 38.);
    for i in (0..7).rev() {
        let x = egui::lerp(source..=reach, progress) + i as f32 * 6.;
        if x > source {
            continue;
        }
        let point = pos2(x, wire_y(x));
        let strength = 1. - i as f32 / 7.;
        painter.circle_filled(point, 11. * strength, LIME.gamma_multiply(0.13 * strength));
        let size = egui::Vec2::splat(8. * strength);
        painter.rect_filled(
            Rect::from_center_size(point, size),
            1,
            LIME.gamma_multiply(strength),
        );
    }
}

fn speech(painter: &Painter, area: Rect, feet: Pos2, (command, answer): (&str, &str)) {
    let width = (area.width() - 8.).min(124.);
    let left = (feet.x + 39.).min(area.right() - 4. - width);
    let beside = left > feet.x + 31.;
    let top = if beside { feet.y - 47. } else { feet.y - 93. };
    let bubble = Rect::from_min_size(pos2(left, top), vec2(width, 48.));
    painter.rect_filled(bubble, 8, INK);
    painter.rect_stroke(bubble, 8, (1., MINT), egui::StrokeKind::Inside);
    if beside {
        let tip = bubble.left_center();
        let tail = vec![
            tip + vec2(0.5, -5.),
            tip - vec2(6., 0.),
            tip + vec2(0.5, 5.),
        ];
        painter.add(egui::Shape::convex_polygon(
            tail.clone(),
            INK,
            egui::Stroke::NONE,
        ));
        painter.add(egui::Shape::line(tail, (1., MINT)));
    }
    for (line, y, color) in [(command, 14., MINT), (answer, 33., Color32::WHITE)] {
        painter.text(
            bubble.min + vec2(10., y),
            egui::Align2::LEFT_CENTER,
            line,
            egui::FontId::monospace(if width < 122. { 12.5 } else { 14. }),
            color,
        );
    }
}

enum Pose {
    Nap(f32),
    Look { delta: Vec2, swat: Option<Swat> },
    Fish { dip: f32, chewing: bool },
    Yawn { height: f32, gape: f32 },
    Stretch(f32),
    Alert,
    Leap,
    Crouch,
    Cheer,
    Happy,
    Wave { lift: f32, swing: f32 },
    Guard { lift: f32, peek: f32 },
}

fn cat(painter: &Painter, feet: Pos2, pose: Pose) {
    draw_cat(painter, feet, pose, 2.);
}

fn draw_cat(painter: &Painter, feet: Pos2, pose: Pose, pixel: f32) {
    let open = "www##wwwwwww##www";
    let closed = "ww####wwwww####ww";
    let fur = "wwwwwwwwwwwwwwwww";
    let smile = "ww#ww#wwwww#ww#ww";
    let (brow, eyes, height) = match pose {
        Pose::Nap(height) => (fur, closed, height),
        Pose::Fish { dip, chewing } => {
            if chewing {
                (open, smile, 18. - dip)
            } else {
                (fur, fur, 18. - dip)
            }
        }
        Pose::Look { swat, .. } => {
            let dip = swat.map_or(0., |s| (1. - (s.t - 0.09).abs() / 0.09).max(0.));
            (fur, fur, 18. - dip)
        }
        Pose::Yawn { height, gape } if gape > 0.12 => (fur, closed, height),
        Pose::Yawn { height, .. } => (open, open, height),
        Pose::Stretch(reach) => (
            open,
            if reach > 0.08 { smile } else { open },
            18. - 5. * reach,
        ),
        Pose::Crouch => (fur, closed, 14.),
        Pose::Alert => (open, open, 16.),
        Pose::Leap => (open, open, 17.),
        Pose::Cheer | Pose::Wave { .. } => (open, smile, 18.),
        Pose::Happy => (open, smile, 16.),
        // One eye appears in the gap as the right paw slips aside.
        Pose::Guard { lift, peek } if peek > 0.35 => {
            ("wwwwwwwwww##wwwww", "ww####wwww##wwwww", 18. - lift + peek)
        }
        Pose::Guard { lift, peek } if lift > 0. => (fur, closed, 18. - lift + peek),
        Pose::Guard { .. } => (open, open, 18.),
    };
    let raised = match pose {
        Pose::Look { swat: Some(s), .. } if s.t >= Swat::LIFT => Some(s),
        _ => None,
    };
    let reach = if let Pose::Stretch(reach) = pose {
        reach
    } else {
        0.
    };
    let forward = match pose {
        Pose::Fish {
            dip,
            chewing: false,
        } => dip * 0.8,
        _ => reach * if pixel == 2. { 2. } else { 5.5 },
    };
    let head = feet + vec2(forward - 5.5, -height) * pixel;
    if reach > 0.08 {
        stretch_body(painter, feet, pixel, reach, forward);
    } else {
        let tail = if matches!(pose, Pose::Nap(_))
            || matches!(pose, Pose::Yawn { height, .. } if height < 16.)
        {
            &["  aaa  ", " aawwa ", " aa  a ", "  aaaaa", "   aaaa"][..]
        } else {
            &[
                " ww    ", "waa    ", "aa     ", "aa     ", "aaa    ", " aaa   ", "  aaaaa",
                "   aaaa",
            ]
        };
        pixels(
            painter,
            feet - vec2(12.5, tail.len() as f32 + 1.) * pixel,
            pixel,
            tail,
        );
        let paws = match raised {
            Some(s) if s.target.x < 0. => ["  aaaaawwwawwwwaa", "    aaa    wwwww "],
            None if !matches!(pose, Pose::Fish { .. }) => {
                ["aawwwwawwwawwwwaa", " wwwww     wwwww "]
            }
            _ => ["aawwwwawwwaaaaa  ", " wwwww    aaa    "],
        };
        pixels(
            painter,
            feet - vec2(5.5, 8.) * pixel,
            pixel,
            &[
                "  aaaaaaaaaaaaa  ",
                " aaaaaaaaaaaaaaa ",
                " aaaaaaaayaaaaaa ",
                " aaaaaaayyyaaaaa ",
                " aaaaaaaayaaaaaa ",
                " aaaaawwwwwaaaaa ",
                paws[0],
                paws[1],
            ],
        );
    }
    pixels(
        painter,
        head,
        pixel,
        &[
            " ww           ww ",
            " www         www ",
            " wpww       wwpw ",
            " wppwwaaaaawwppw ",
            " wwwwwawawawwwww ",
            "wwwwwwwwawwwwwwww",
            brow,
            eyes,
            "wppwwwaw#wawwwppw",
            "wwwwwww#w#wwwwwww",
            " wwwwwwwwwwwwwww ",
            "  aaaaaaaaaaaaa  ",
        ],
    );
    if matches!(pose, Pose::Fish { chewing: false, .. }) {
        pixels(
            painter,
            head + vec2(4., 7.) * pixel,
            pixel,
            &["##       ##", "##       ##"],
        );
    }
    if let Pose::Look { delta, .. } = pose {
        // Move both eyes together. Ease towards neutral near the nose to avoid a sudden flip.
        let direction = delta / delta.length().max(12.);
        let offset = direction * vec2(1.25, 1.) * pixel;
        pixels(
            painter,
            head.round() + vec2(3., 6.) * pixel + offset,
            pixel,
            &["##       ##", "##       ##"],
        );
        if let Some(s) = raised {
            s.paint(painter, feet + vec2(3., -11.) * pixel, pixel);
        }
    }
    if let Pose::Yawn { gape, .. } = pose {
        let mouth: &[&str] = match gape {
            ..0.12 => &[],
            ..0.36 => &["  w#w  ", "  www  "],
            ..0.66 => &[" w###w ", " w#p#w ", " wwwww ", "  aaa  "],
            ..0.86 => &[
                "ww###ww", "w#####w", "w#ppp#w", "ww###ww", " wwwww ", "  aaa  ",
            ],
            _ => &[
                "ww###ww", "w#####w", "w#####w", "w#####w", "w#ppp#w", "wwpppww", " wwwww ",
                "  aaa  ",
            ],
        };
        if !mouth.is_empty() {
            pixels(painter, head + vec2(5., 9.) * pixel, pixel, mouth);
        }
    }
    if matches!(pose, Pose::Leap) {
        pixels(
            painter,
            head + vec2(16., 6.) * pixel,
            pixel,
            &["  ww", " www", "awww", "aaa "],
        );
    }
    if matches!(pose, Pose::Cheer) {
        for x in [-4., 15.] {
            pixels(
                painter,
                head + vec2(x, 4.) * pixel,
                pixel,
                &[
                    "  ww  ", " wppw ", "wpwwpw", "wwppww", "wwppww", " awwa ", " aaaa ",
                ],
            );
        }
    }
    if let Pose::Wave { lift, swing } = pose
        && lift > 0.
    {
        // Pivot the paw around the shoulder, keeping its pink pads facing out.
        let length = PAW.len() as f32 * lift;
        let top = 15. - length - 2. * lift + 1.5 * swing.max(0.);
        let origin = head + vec2(10. + lift, top) * pixel;
        let reach = if pixel == 2. {
            // Inside the narrow plate next to the title.
            1.6 * lift + 1.2 * swing
        } else {
            4. * lift + 2.6 * swing
        };
        let rows = &PAW[..length.ceil() as usize];
        pixel_rows(painter, origin, pixel, rows, |y| {
            reach * ((length - y) / (length - 3.).max(1.)).min(1.)
        });
        if pixel > 2. && swing > 0.45 {
            pixels(
                painter,
                head + vec2(23., 0.) * pixel,
                pixel,
                &["  y  ", " y   ", "     ", "   yy"],
            );
        }
    }
    if let Pose::Guard { lift, peek } = pose
        && lift > 0.
    {
        // Lift the paws from the chest and bring them together over the closed eyes.
        let spread = 1.5 * (std::f32::consts::PI * lift).sin();
        let top = 10. - 6. * lift;
        let rows = (height - top).round() as usize;
        for offset in [
            vec2(-spread, top),
            vec2(10. + spread + 3. * peek, top + 2. * peek),
        ] {
            pixels(
                painter,
                head + offset * pixel,
                pixel,
                &PAW[..rows.min(PAW.len())],
            );
        }
    }
}

fn stretch_body(painter: &Painter, feet: Pos2, pixel: f32, reach: f32, forward: f32) {
    // Keep the rear paws on the ground as the hips and tail rise.
    let tail = [
        "  ww     ",
        " wwwa    ",
        " ww aa   ",
        "    aa   ",
        "    aa   ",
        "    aaa  ",
        "     aa  ",
        "     aa  ",
        "     aaa ",
        "      aaa",
    ];
    let tail_lift = if pixel == 2. { 8. } else { 9. };
    pixels(
        painter,
        feet - vec2(13., 10. + tail_lift * reach) * pixel,
        pixel,
        &tail,
    );
    let back = [
        "   aaaaaa        ",
        "  aaaaaaaa       ",
        " aaaawaaaaa      ",
        " aaaaawaaaaaa    ",
        "aaaaaawaaaaaaa   ",
        "aaaaaaaaaaaaaaa  ",
        "aaaaaaaaaaaaaaaa ",
        "aaaaaaaaaaaaaaaa ",
        "aaaaaaaaaaaaaaaaa",
        "aaaaaaaaaaaaaaaaa",
        "aaaaaaaaaaaaaaaaa",
        "aaaaaaaaaaaaaaaaa",
        " aaaaaaaawwwwwaa ",
        "  awwwwww        ",
        "  wwwwww         ",
    ];
    let rows = (8. + 7. * reach).round() as usize;
    pixels(
        painter,
        feet - vec2(5.5 + 3. * reach, rows as f32) * pixel,
        pixel,
        &back[back.len() - rows..],
    );
    let paw = [
        " aaaa  ", " aaaaa ", " aaaaa ", " aaaaa ", " awwww ", "wwwwwww", "wwawaww",
    ];
    // Foreshorten the front legs inside the rounded title plate.
    let stride = reach * if pixel == 2. { 0.5 } else { 4. };
    for x in [-4.5, 4.5] {
        let origin = feet + vec2(x, -7. + stride) * pixel;
        pixel_rows(painter, origin, pixel, &paw, |row| {
            (forward + stride - 0.5 * reach) * (row / 4.).min(1.)
        });
    }
}

// One mesh per sprite layer keeps adjoining pixels crisp without antialiased seams.
pub(super) fn pixels(painter: &Painter, origin: Pos2, size: f32, rows: &[&str]) {
    pixel_rows(painter, origin, size, rows, |_| 0.);
}

fn pixel_rows(
    painter: &Painter,
    origin: Pos2,
    size: f32,
    rows: &[&str],
    shift: impl Fn(f32) -> f32,
) {
    let mut mesh = egui::Mesh::default();
    let origin = origin.round();
    for (y, row) in rows.iter().enumerate() {
        let left = origin + vec2((shift(y as f32) * size).round(), y as f32 * size);
        for (x, pixel) in row.bytes().enumerate() {
            let color = match pixel {
                b'w' => Color32::from_rgb(225, 255, 241),
                b'a' => MINT,
                b'g' => JADE,
                b'p' => CORAL,
                b'o' => SALMON,
                b'r' => Color32::from_rgb(181, 62, 54),
                b'c' => Color32::from_rgb(255, 213, 147),
                b'#' => INK,
                b'y' => LIME,
                _ => continue,
            };
            let pos = left + vec2(x as f32 * size, 0.);
            mesh.add_colored_rect(Rect::from_min_size(pos, egui::Vec2::splat(size)), color);
        }
    }
    painter.add(mesh);
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Key, Modifiers, PointerButton, RawInput, Shape};

    #[test]
    fn lock_cat_covers_once_holds_and_reopens_without_taking_focus() {
        for reduced in [false, true] {
            let ctx = egui::Context::default();
            crate::design::apply(&ctx, true, Default::default(), reduced);
            let mut tick = 0;
            let mut frame = |cover| {
                tick += 1;
                let input = RawInput {
                    time: Some(tick as f64 / 60.),
                    ..Default::default()
                };
                let mut output = ctx.run_ui(input, |ui| {
                    LockCat::Terminal {
                        center: pos2(288., 302.),
                        pixel: 5.,
                        salmon: None,
                    }
                    .paint(ui, cover);
                });
                output.textures_delta.clear();
                assert!(ctx.memory(|m| m.focused().is_none()));
                output.shapes
            };
            let open = frame(false);
            let first = frame(true);
            for _ in 0..24 {
                frame(true);
            }
            let covered = frame(true);
            assert_ne!(open, covered);
            assert_eq!(covered, frame(true));
            assert_eq!(first == covered, reduced);
            assert_eq!(frame(false) == open, reduced);
            for _ in 0..24 {
                frame(false);
            }
            assert_eq!(frame(false), open);
        }
    }

    #[test]
    fn nap_waits_for_inactivity_and_wakes_on_the_first_pointer_event() {
        for reduced in [false, true] {
            let ctx = egui::Context::default();
            crate::design::apply(&ctx, true, Default::default(), reduced);
            let plate = Rect::from_min_size(pos2(40., 20.), vec2(60., 44.));
            let frame = |time, events| {
                let input = RawInput {
                    time: Some(time),
                    events,
                    ..Default::default()
                };
                let mut output = ctx.run_ui(input, |ui| {
                    LockCat::BesideTitle(plate).paint(ui, false);
                });
                output.textures_delta.clear();
                assert!(ctx.memory(|m| m.focused().is_none()));
                for shape in &output.shapes {
                    if let Shape::Mesh(mesh) = &shape.shape {
                        assert!(plate.shrink(1.).contains_rect(mesh.calc_bounds()));
                    }
                }
                output.shapes
            };
            let awake = frame(0., vec![]);
            assert_eq!(frame(59.9, vec![]), awake);
            let asleep = frame(62., vec![]);
            assert_eq!(asleep.len(), awake.len() + 3);
            assert_eq!(frame(63., vec![]) == asleep, reduced);
            let moved = || vec![Event::PointerMoved(pos2(300., 200.))];
            let waking = frame(64., moved());
            assert_eq!(waking.len(), awake.len()); // Zs vanish immediately.
            let yawn = frame(64.7, moved());
            let stretch = frame(65.9, moved());
            assert_eq!(waking == yawn, reduced);
            assert_eq!(yawn == stretch, reduced);
            let looking = frame(66.7, moved());
            assert_eq!(looking == awake, reduced);
            assert_eq!(frame(123., vec![]), looking);
            assert_ne!(frame(126.9, vec![]), awake);
            assert_eq!(
                frame(
                    127.,
                    vec![Event::Key {
                        key: Key::Tab,
                        physical_key: None,
                        pressed: true,
                        repeat: false,
                        modifiers: Modifiers::NONE,
                    }]
                ),
                waking
            );
        }
    }

    #[test]
    fn awake_eyes_track_the_pointer_on_both_layouts_and_stop_when_covered() {
        for compact in [false, true] {
            let ctx = egui::Context::default();
            crate::design::apply(&ctx, true, Default::default(), false);
            let mut tick = 0;
            let mut frame = |event, cover| {
                tick += 1;
                let input = RawInput {
                    time: Some(tick as f64 / 60.),
                    events: vec![event],
                    ..Default::default()
                };
                let mut output = ctx.run_ui(input, |ui| {
                    let cat = if compact {
                        LockCat::BesideTitle(Rect::from_min_size(pos2(200., 120.), vec2(60., 44.)))
                    } else {
                        LockCat::Terminal {
                            center: pos2(224., 235.),
                            pixel: 4.,
                            salmon: None,
                        }
                    };
                    cat.paint(ui, cover);
                });
                output.textures_delta.clear();
                assert!(ctx.memory(|m| m.focused().is_none()));
                output.shapes
            };
            let neutral = frame(Event::PointerGone, false);
            let pointer = |x, y| Event::PointerMoved(pos2(x, y));
            let left = frame(pointer(0., 160.), false);
            let right = frame(pointer(500., 160.), false);
            let up = frame(pointer(228., 0.), false);
            let down = frame(pointer(228., 500.), false);
            // Only the pupils move. The face, body and shadow stay in place.
            let eyes = |shapes: &[egui::epaint::ClippedShape]| {
                let (pupils, rest) = shapes.split_last().unwrap();
                assert_eq!(rest, &left[..left.len() - 1]);
                let Shape::Mesh(mesh) = &pupils.shape else {
                    panic!("missing pupils")
                };
                mesh.calc_bounds()
            };
            assert!(eyes(&left).center().x < eyes(&right).center().x);
            assert!(eyes(&up).center().y < eyes(&down).center().y);
            assert_eq!(eyes(&left).size(), eyes(&down).size());
            assert_eq!(frame(Event::PointerGone, false), neutral);
            for _ in 0..24 {
                frame(pointer(0., 160.), true);
            }
            assert_eq!(
                frame(pointer(0., 160.), true),
                frame(pointer(500., 160.), true)
            );
        }
    }

    #[test]
    fn swat_uses_the_nearer_paw_once_per_approach_and_fits_the_title_plate() {
        let plate = Rect::from_min_size(pos2(40., 20.), vec2(60., 44.));
        let eyes = plate.center() + vec2(4., -4.);
        let ctx = egui::Context::default();
        crate::design::apply(&ctx, true, Default::default(), false);
        let frame = |time, offset: Option<Vec2>| {
            let input = RawInput {
                time: Some(time),
                events: offset
                    .into_iter()
                    .map(|v| Event::PointerMoved(eyes + v * 2.))
                    .collect(),
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| LockCat::BesideTitle(plate).paint(ui, false));
            output.textures_delta.clear();
            assert!(ctx.memory(|m| m.focused().is_none()));
            let mut meshes = vec![];
            for shape in output.shapes {
                if let Shape::Mesh(mesh) = shape.shape {
                    let bounds = mesh.calc_bounds();
                    assert!(plate.contains_rect(bounds), "t={time}, sprite={bounds:?}");
                    meshes.push(bounds);
                }
            }
            meshes
        };
        let idle = frame(0., Some(vec2(-20., 0.))).len();
        for (i, target) in [vec2(-12., 1.), vec2(12., 1.), vec2(0., -12.), vec2(0., 12.)]
            .into_iter()
            .enumerate()
        {
            let t = 2. * i as f64 + 0.1;
            frame(t, Some(target));
            for tick in 1..=36 {
                let meshes = frame(t + tick as f64 / 60., None);
                if tick == 16 {
                    assert!(meshes.len() > idle);
                    let paw = meshes.last().unwrap().center() - eyes;
                    assert!(paw.dot(target) > 0.);
                }
            }
            // Holding still and hovering around the boundary must not start another swipe.
            assert_eq!(frame(t + 0.7, None).len(), idle);
            frame(t + 0.8, Some(target * 1.2));
            frame(t + 0.9, Some(target));
            assert_eq!(frame(t + 1.2, None).len(), idle);
            frame(t + 1.3, Some(target * 2.));
        }
    }

    #[test]
    fn swat_yields_to_password_entry_pointer_exit_and_reduced_motion() {
        for reduced in [false, true] {
            let ctx = egui::Context::default();
            crate::design::apply(&ctx, true, Default::default(), reduced);
            let frame = |time, events, cover| {
                let input = RawInput {
                    time: Some(time),
                    events,
                    ..Default::default()
                };
                let mut output = ctx.run_ui(input, |ui| {
                    LockCat::Terminal {
                        center: pos2(224., 235.),
                        pixel: 4.,
                        salmon: None,
                    }
                    .paint(ui, cover);
                });
                output.textures_delta.clear();
                output.shapes
            };
            let close = || vec![Event::PointerMoved(pos2(264., 195.))];
            let neutral = frame(0., vec![], false);
            let approach = frame(0.1, close(), false);
            assert_eq!(frame(0.36, vec![], false) == approach, reduced);
            assert_eq!(frame(0.37, vec![Event::PointerGone], false), neutral);
            frame(1., close(), false);
            let reaching = frame(1.25, vec![], false);
            assert_ne!(frame(1.26, close(), true), reaching);
            for tick in 1..=24 {
                frame(1.26 + tick as f64 / 60., vec![], false);
            }
            assert_eq!(frame(1.68, vec![], false), approach);
        }
    }

    #[test]
    fn password_entry_and_time_away_from_the_lock_screen_do_not_count_as_idle() {
        let ctx = egui::Context::default();
        let frame = |time, locked, busy| {
            let mut rest = Rest::Awake;
            let input = RawInput {
                time: Some(time),
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                if locked {
                    rest = LockCat::rest(ui, busy);
                }
            });
            output.textures_delta.clear();
            rest
        };
        assert_eq!(frame(1., true, false), Rest::Awake);
        assert_eq!(frame(61., true, false), Rest::Sleeping(61.));
        assert_eq!(frame(62., true, true), Rest::Awake);
        assert_eq!(frame(130., true, true), Rest::Awake);
        assert_eq!(frame(131., true, false), Rest::Awake);
        frame(132., false, false);
        assert_eq!(frame(300., true, false), Rest::Awake);
        assert_eq!(frame(365., true, false), Rest::Sleeping(360.));
    }

    #[test]
    fn waking_requires_a_visible_nap_and_password_entry_cancels_it() {
        let ctx = egui::Context::default();
        crate::design::apply(&ctx, true, Default::default(), false);
        let frame = |time, moved, cover| {
            let mut input = RawInput {
                time: Some(time),
                ..Default::default()
            };
            if moved {
                input.events.push(Event::MouseMoved(vec2(1., 0.)));
            }
            let mut rest = Rest::Awake;
            let mut output = ctx.run_ui(input, |ui| rest = LockCat::rest(ui, cover));
            output.textures_delta.clear();
            rest
        };
        assert_eq!(frame(0., false, false), Rest::Awake);
        assert_eq!(frame(65., true, false), Rest::Awake);
        assert_eq!(frame(126., false, false), Rest::Sleeping(125.));
        assert_eq!(frame(127., true, false), Rest::Waking(127.));
        assert_eq!(frame(127.4, true, false), Rest::Waking(127.));
        assert_eq!(frame(127.5, false, true), Rest::Awake);
        assert_eq!(frame(128., false, false), Rest::Awake);
        assert_eq!(frame(190., false, false), Rest::Sleeping(187.5));
        assert_eq!(frame(191., true, true), Rest::Awake);
    }

    #[test]
    fn wave_stays_inside_the_title_plate_and_yields_to_password_entry() {
        for reduced in [false, true] {
            let ctx = egui::Context::default();
            crate::design::apply(&ctx, true, Default::default(), reduced);
            let plate = Rect::from_min_size(pos2(40., 20.), vec2(60., 44.));
            let frame = |time, locked, cover| {
                let input = RawInput {
                    time: Some(time),
                    ..Default::default()
                };
                let mut output = ctx.run_ui(input, |ui| {
                    if locked {
                        LockGesture::Wave.start(ui.ctx());
                    }
                    LockCat::BesideTitle(plate).paint(ui, cover);
                });
                output.textures_delta.clear();
                assert!(ctx.memory(|m| m.focused().is_none()));
                for shape in &output.shapes {
                    if let Shape::Mesh(mesh) = &shape.shape {
                        let bounds = mesh.calc_bounds();
                        assert!(plate.contains_rect(bounds), "t={time}, sprite={bounds:?}");
                    }
                }
                output.shapes
            };
            let idle = frame(0., false, false);
            frame(1., true, false);
            let out = frame(1.42, false, false);
            let back = frame(1.69, false, false);
            assert_ne!(out, idle);
            assert_eq!(out == back, reduced);
            assert_eq!(frame(2.7, false, false), idle);
            assert!(LockGesture::Wave.started(&ctx).is_none());
            frame(3., true, false);
            frame(3.4, false, true);
            assert!(LockGesture::Wave.started(&ctx).is_none());
            for tick in 1..=24 {
                frame(3.4 + tick as f64 / 60., false, false);
            }
            assert_eq!(frame(3.9, false, false), idle);
        }
    }

    #[test]
    fn welcome_jumps_once_or_holds_a_static_smile_without_taking_focus() {
        for reduced in [false, true] {
            let ctx = egui::Context::default();
            crate::design::apply(&ctx, true, Default::default(), reduced);
            let area = Rect::from_min_size(Pos2::ZERO, vec2(120., 140.));
            let feet = pos2(32., 118.);
            let frame = |time, unlock| {
                let input = RawInput {
                    time: Some(time),
                    ..Default::default()
                };
                let mut output = ctx.run_ui(input, |ui| {
                    if unlock {
                        LockCat::welcome(ui.ctx());
                    }
                    show(ui, area, feet, [feet; 4]);
                });
                output.textures_delta.clear();
                assert!(ctx.memory(|m| m.focused().is_none()));
                output.shapes
            };
            let asleep = frame(0., false);
            let start = frame(1., true);
            let apex = frame(1.56, false);
            let landed = frame(2., false);
            assert_ne!(asleep, start);
            assert_eq!(start == apex, reduced);
            assert_eq!(apex == landed, reduced);
            for shape in &apex {
                if let Shape::Mesh(mesh) = &shape.shape {
                    assert!(area.contains_rect(mesh.calc_bounds()));
                }
            }
            assert_eq!(frame(2.6, false), asleep);
        }
    }

    #[test]
    fn click_chases_packet_and_keyboard_replays_with_the_next_reply() {
        for (width, reduced) in [(500., false), (120., false), (120., true)] {
            let ctx = egui::Context::default();
            ctx.set_fonts(crate::fonts::definitions());
            crate::design::apply(&ctx, true, Default::default(), reduced);
            let area = Rect::from_min_size(Pos2::ZERO, vec2(width, 160.));
            let feet = pos2(32., 134.);
            let trace = [
                pos2(5., 74.),
                pos2(50., 74.),
                pos2(70., 85.),
                pos2(width - 20., 85.),
            ];
            let frame = |time, events| {
                let input = RawInput {
                    time: Some(time),
                    events,
                    ..Default::default()
                };
                let mut output = ctx.run_ui(input, |ui| show(ui, area, feet, trace));
                output.textures_delta.clear();
                let mut lines = vec![];
                for shape in output.shapes {
                    if let Shape::Text(line) = shape.shape {
                        assert!(area.contains_rect(line.visual_bounding_rect()));
                        lines.push(line.galley.text().to_owned());
                    }
                }
                lines
            };
            let midair = width == 500.;
            let pos = feet - vec2(0., if midair { 60. } else { 12. });
            let click = |pressed| Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            };
            assert!(frame(0., vec![]).is_empty());
            if midair {
                LockCat::welcome(&ctx);
                frame(0.45, vec![]);
            }
            assert!(frame(0.5, vec![Event::PointerMoved(pos), click(true)]).is_empty());
            let first = frame(0.56, vec![click(false)]);
            assert_eq!(!first.is_empty(), reduced);
            assert_eq!(!frame(0.8, vec![]).is_empty(), reduced);
            assert_eq!(frame(1.6, vec![]), [REPLIES[0].0, REPLIES[0].1]);
            let key = |key| Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            };
            assert!(frame(3.6, vec![]).is_empty());
            frame(3.7, vec![key(Key::Tab)]);
            frame(3.8, vec![key(Key::Space)]);
            assert_eq!(frame(5., vec![]), [REPLIES[1].0, REPLIES[1].1]);
        }
    }

    #[test]
    fn peek_is_brief_and_a_retry_cancels_it_even_if_the_field_is_cleared_again() {
        for reduced in [false, true] {
            let ctx = egui::Context::default();
            crate::design::apply(&ctx, true, Default::default(), reduced);
            let frame = |time, rejected, cover| {
                let mut peek = None;
                let input = RawInput {
                    time: Some(time),
                    ..Default::default()
                };
                let mut output = ctx.run_ui(input, |ui| {
                    if rejected {
                        LockGesture::Peek.start(ui.ctx());
                    }
                    peek = LockCat::peek_amount(ui, cover);
                });
                output.textures_delta.clear();
                peek
            };
            assert_eq!(frame(0., false, false), None);
            assert_eq!(frame(1., true, false), Some(if reduced { 1. } else { 0. }));
            assert_eq!(frame(1.7, false, false), Some(1.));
            assert_eq!(frame(2.8, false, false), None);
            frame(3., true, false);
            assert_eq!(frame(3.6, false, true), None);
            assert_eq!(frame(3.7, false, false), None);
        }
    }
}

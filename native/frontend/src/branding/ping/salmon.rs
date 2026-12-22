//! A single catch per completed transfer, even as the transcript scrolls.
use super::{HEART_SPRITE, JADE, MINT, Pose, draw_cat, pixels};
use eframe::egui::{self, Painter, Pos2, Rect, Vec2, vec2};
use std::f32::consts::PI;

const HOOK: f32 = 0.54;
const MOUTH: f32 = 1.14;
const BITE: f32 = 0.28;
const SWALLOW: f32 = MOUTH + 3. * BITE;
const SETTLE: f32 = SWALLOW + 0.2;
const END: f32 = 2.65;

#[derive(Clone, Default)]
struct Fishing {
    frame: u64,
    full: bool,
    catch: Option<(Vec2, f64)>,
}

pub(super) fn update(ui: &egui::Ui, source: Option<Vec2>, allowed: bool) -> Option<(Vec2, f32)> {
    let frame = ui.ctx().cumulative_frame_nr();
    let now = ui.input(|i| i.time);
    ui.data_mut(|d| {
        let state = d.get_temp_mut_or_default::<Fishing>(egui::Id::unique("ping-salmon"));
        // Never resume an interrupted snack or start halfway through one on relock.
        if !allowed || frame.saturating_sub(state.frame) > 1 {
            state.catch = None;
        } else if !state.full
            && let Some(origin) = source
        {
            state.catch = Some((origin, now));
        }
        state.frame = frame;
        state.full = source.is_some();
        let (origin, start) = state.catch?;
        let t = (now - start) as f32;
        if t >= END {
            state.catch = None;
            return None;
        }
        Some((origin, t))
    })
}

// Coordinates are in sprite pixels, relative to the ledge between Ping's feet.
pub(super) fn paint(p: &Painter, center: Pos2, pixel: f32, source: Vec2, t: f32) {
    let at = |v: Vec2| center + v * pixel;
    let ease = |a, b| egui::emath::easing::quadratic_in_out(egui::remap_clamp(t, a..=b, 0.0..=1.0));
    let reach = ease(0., HOOK) * (1. - ease(HOOK + 0.07, 0.97));
    let lift = ease(HOOK + 0.07, MOUTH);
    let bites = ((t - MOUTH) / BITE).clamp(0., 3.);
    let chomp = (bites.fract() * PI).sin();
    let dip = 3. * reach + 1.15 * chomp + ease(SWALLOW - 0.08, SETTLE) * 2.;
    let chewing = t >= MOUTH - 0.08;
    let feet = at(vec2(-3., 0.));

    // The salmon leaps from the speed readout into the curled paw below the rim.
    let leap = egui::remap_clamp(t, 0.06..=HOOK, 0.0..=1.0);
    let catch = vec2(9., 4.5);
    let mut fish = egui::lerp(source - vec2(6., 0.)..=catch, leap);
    fish += vec2(4., -5.) * (PI * leap).sin();
    if t >= HOOK {
        fish = egui::lerp(catch..=vec2(0., -7. + dip), lift);
        fish += vec2(4., -3.) * (PI * lift).sin();
    }
    let home = vec2(5., -4.);
    let paw = if t < HOOK {
        egui::lerp(home..=catch + vec2(4., 2.), reach) + vec2(1.5, 0.) * (PI * reach).sin()
    } else {
        egui::lerp(fish + vec2(4., 2.)..=home, ease(SWALLOW - 0.15, SETTLE))
    };
    if t < SETTLE {
        // The shoulder stays behind the cheek. Only the curled paw overlaps the fish.
        foreleg(p, at(home), at(paw), pixel);
        draw_cat(p, feet, Pose::Fish { dip, chewing }, pixel);
    } else {
        draw_cat(p, feet, Pose::Happy, pixel);
        if t < SETTLE + 0.18 {
            pixels(p, at(vec2(-1.5, -6.)), pixel, &["ppp", " pp"]);
        }
    }
    if chewing && t < SWALLOW {
        let mouth: &[&str] = if chomp < 0.62 {
            &["w###w", "#####", "#ppp#", "w###w"]
        } else {
            &["ww#ww", "w#p#w", "wwwww"]
        };
        pixels(p, at(vec2(-2.5, -9. + dip)), pixel, mouth);
    }
    if (0.06..SWALLOW).contains(&t) {
        let size = (pixel * (0.4 + 0.6 * leap)).round();
        draw_salmon(p, at(fish), size, bites, t);
    }
    if t < SETTLE {
        pixels(
            p,
            at(paw - vec2(3., 1.)),
            pixel,
            &["  ww  ", " wwwww", "gwwaww", " gawag", "  ggg "],
        );
    }
    if (HOOK..HOOK + 0.2).contains(&t) {
        pixels(
            p,
            at(vec2(19., -3.)),
            pixel,
            &[" y   ", "y  y ", "  y  ", "   yy"],
        );
    }
    if t >= SWALLOW {
        let rise = ease(SWALLOW, END);
        let mut heart = p.clone();
        heart.multiply_opacity(1. - ease(END - 0.2, END));
        pixels(&heart, at(vec2(10., -17. - 5. * rise)), pixel, HEART_SPRITE);
    }
}

fn draw_salmon(p: &Painter, lip: Pos2, size: f32, bites: f32, t: f32) {
    // Feed the fish head first through the mouth, one bite at a time.
    let eaten = bites.floor() + egui::remap_clamp(bites.fract(), 0.25..=0.68, 0.0..=1.0);
    let clipped = p.with_clip_rect(p.clip_rect().with_min_x(lip.x.round()));
    let nose = lip - vec2(eaten * 5., 3.5) * size;
    pixels(
        &clipped,
        nose,
        size,
        &[
            "     rr     ",
            "   roooorr  ",
            "  ococoooorr",
            " o#ocooocooo",
            "roooooooccoo",
            " owwwwwwcrr ",
            "   rrrrr    ",
        ],
    );
    let wag = (t * 27.).sin().round();
    pixels(
        &clipped,
        nose + vec2(11., 1. + wag) * size,
        size,
        &["  oo", " roo", "ooor", " roo", "  oo"],
    );
}

fn foreleg(p: &Painter, shoulder: Pos2, paw: Pos2, pixel: f32) {
    let steps = ((paw - shoulder).abs().max_elem() / pixel).ceil().max(1.) as usize;
    for (width, color) in [(5., JADE), (3., MINT)] {
        for i in 0..=steps {
            let u = i as f32 / steps as f32;
            let bend = vec2(1., -0.5) * (4. * u * (1. - u));
            let point = shoulder + ((paw - shoulder) * u / pixel + bend).round() * pixel;
            p.rect_filled(
                Rect::from_center_size(point, Vec2::splat(pixel * width)).round(),
                0,
                color,
            );
        }
    }
}

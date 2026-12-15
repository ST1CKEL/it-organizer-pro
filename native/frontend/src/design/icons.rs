//! Scalable line icons on a shared 24-point grid. Labels remain native egui widgets.
use eframe::egui::{self, Color32, Painter, Rect, Stroke};

#[derive(Clone, Copy)]
pub(crate) enum Icon {
    Home,
    Server,
    Calendar,
    Plus,
    ChevronRight,
    Search,
    Star,
    Pin,
    Folder,
    Lock,
    Key,
    File,
    Terminal,
    Import,
    Shield,
    Settings,
    Tools,
    Edit,
    Monitor,
    Filter,
    Sun,
    Moon,
    Sidebar,
    Copy,
    Git,
    Keyboard,
    Users,
}

pub(crate) fn icon(ui: &mut egui::Ui, icon: Icon, size: f32, color: Color32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::Vec2::splat(size), egui::Sense::hover());
    icon.paint(ui.painter(), rect, color);
    response
}

impl Icon {
    pub(crate) fn atom(self, size: f32) -> egui::Atom<'static> {
        egui::Atom::paint(egui::Vec2::splat(size), move |ui, args| {
            self.paint(ui.painter(), args.rect, args.fallback_text_color);
        })
    }

    pub(crate) fn paint(self, painter: &Painter, rect: Rect, color: Color32) {
        let scale = rect.width().min(rect.height()) / 24.0;
        let at = |x: f32, y: f32| rect.center() + egui::vec2(x - 12., y - 12.) * scale;
        let stroke = Stroke::new((1.85 * scale).max(1.15), color);
        let line = |points: &[(f32, f32)]| {
            painter.add(egui::Shape::line(
                points.iter().map(|&(x, y)| at(x, y)).collect(),
                stroke,
            ));
        };
        let outline = |x, y, w, h| {
            let bounds = Rect::from_min_size(at(x, y), egui::vec2(w, h) * scale);
            painter.rect_stroke(bounds, scale * 2.5, stroke, egui::StrokeKind::Middle);
        };
        let circle = |x, y, r: f32| { painter.circle_stroke(at(x, y), r * scale, stroke); };
        match self {
            Self::Home => super::home_glyph(painter, rect.shrink(scale), color),
            Self::Server => super::server_glyph(painter, rect.shrink(2. * scale), color),
            Self::Pin => {
                line(&[(12., 3.), (21., 12.), (18., 12.), (14., 16.), (14., 20.), (4., 10.), (8., 10.), (12., 6.), (12., 3.)]);
                line(&[(9., 15.), (3., 21.)]);
            }
            Self::Star => {
                let points = (0..10).map(|i| {
                    let angle = std::f32::consts::PI * (i as f32 / 5.0 - 0.5);
                    let radius = if i % 2 == 0 { 10. } else { 5.1 };
                    rect.center() + egui::Vec2::angled(angle) * radius * scale
                }).collect();
                painter.add(egui::Shape::closed_line(points, stroke));
            }
            Self::Calendar => {
                outline(3., 5., 18., 16.);
                line(&[(3., 10.), (21., 10.)]);
                for x in [8., 16.] { line(&[(x, 2.), (x, 7.)]); }
                for (x, y) in [(8., 14.), (12., 14.), (16., 14.), (8., 17.5), (12., 17.5)] {
                    painter.circle_filled(at(x, y), scale, color);
                }
            }
            Self::Plus => {
                line(&[(4., 12.), (20., 12.)]);
                line(&[(12., 4.), (12., 20.)]);
            }
            Self::ChevronRight => line(&[(9., 5.), (16., 12.), (9., 19.)]),
            Self::Search => {
                circle(10.3, 10.3, 7.3);
                line(&[(15.7, 15.7), (21.5, 21.5)]);
            }
            Self::Folder => {
                line(&[(3., 8.), (3., 5.), (4., 4.), (9., 4.), (12., 7.), (20., 7.),
                    (21., 8.), (21., 19.), (20., 20.), (4., 20.), (3., 19.), (3., 8.)]);
            }
            Self::Lock => {
                outline(4., 10., 16., 11.);
                line(&[(7.5, 10.), (7.5, 7.), (8., 5.), (10., 3.), (12., 2.5),
                    (14., 3.), (16., 5.), (16.5, 7.), (16.5, 10.)]);
                line(&[(12., 14.), (12., 17.)]);
            }
            Self::Key => {
                circle(15.7, 8.3, 5.9);
                line(&[(11.5, 12.5), (3., 21.), (7.5, 21.), (7.5, 18.), (10., 18.)]);
                painter.circle_filled(at(17., 7.), 1.15 * scale, color);
            }
            Self::File => {
                line(&[(5., 3.), (14., 3.), (19., 8.), (19., 21.), (5., 21.), (5., 3.)]);
                line(&[(14., 3.), (14., 8.), (19., 8.)]);
                for y in [12., 16.] { line(&[(8., y), (16., y)]); }
            }
            Self::Terminal => {
                line(&[(3., 5.), (10., 12.), (3., 19.)]);
                line(&[(12., 19.), (21., 19.)]);
            }
            Self::Import => {
                line(&[(12., 2.), (12., 15.)]);
                line(&[(7., 10.), (12., 15.), (17., 10.)]);
                line(&[(3., 15.), (3., 20.), (21., 20.), (21., 15.)]);
            }
            Self::Shield => {
                line(&[(12., 2.), (20., 5.), (20., 12.), (19., 15.5), (16., 19.),
                    (12., 21.5), (8., 19.), (5., 15.5), (4., 12.), (4., 5.), (12., 2.)]);
                line(&[(8.5, 11.5), (11., 14.), (16., 9.)]);
            }
            Self::Settings => {
                for (x, y) in [(8., 5.), (16., 12.), (8., 19.)] {
                    line(&[(2., y), (x - 2.5, y)]);
                    circle(x, y, 2.5);
                    line(&[(x + 2.5, y), (22., y)]);
                }
            }
            Self::Tools => {
                for x in [3., 14.] {
                    for y in [3., 14.] { outline(x, y, 7., 7.); }
                }
            }
            Self::Edit => {
                line(&[(3., 21.), (4., 16.), (17., 3.), (21., 7.), (8., 20.), (3., 21.)]);
                line(&[(14., 6.), (18., 10.)]);
            }
            Self::Monitor => {
                outline(2., 4., 20., 13.);
                line(&[(12., 17.), (12., 21.)]);
                line(&[(7., 21.), (17., 21.)]);
            }
            Self::Filter => {
                for (y, end) in [(5., 22.), (12., 19.), (19., 15.)] {
                    line(&[(24. - end, y), (end, y)]);
                }
            }
            Self::Sun => {
                circle(12., 12., 4.5);
                for i in 0..8 {
                    let ray = egui::Vec2::angled(i as f32 * std::f32::consts::FRAC_PI_4) * scale;
                    painter.line_segment([rect.center() + ray * 7.5, rect.center() + ray * 10.5], stroke);
                }
            }
            Self::Moon => {
                line(&[(9., 3.), (6., 4.5), (3., 8.), (2.5, 12.), (3.5, 16.), (6., 19.),
                    (10., 21.), (14., 21.), (18., 19.), (21., 15.), (17., 15.5),
                    (13., 14.), (10., 11.), (8.5, 7.), (9., 3.)]);
            }
            Self::Sidebar => {
                outline(2., 4., 20., 16.);
                line(&[(9., 4.), (9., 20.)]);
            }
            Self::Copy => {
                outline(8., 8., 13., 13.);
                line(&[(5., 16.), (3., 16.), (3., 3.), (16., 3.), (16., 5.)]);
            }
            Self::Git => {
                circle(6., 5., 2.5);
                circle(6., 19., 2.5);
                circle(18., 5., 2.5);
                line(&[(6., 7.5), (6., 16.5)]);
                line(&[(6., 16.5), (7., 14.), (10., 12.), (15., 12.), (17., 11.), (18., 9.), (18., 7.5)]);
            }
            Self::Keyboard => {
                outline(1.5, 5., 21., 14.);
                for y in [9., 12.] {
                    for x in [5., 8.5, 12., 15.5, 19.] {
                        painter.circle_filled(at(x, y), scale, color);
                    }
                }
                line(&[(7., 15.5), (17., 15.5)]);
            }
            Self::Users => {
                circle(9., 7.5, 3.8);
                line(&[(2., 20.), (2., 18.), (3., 16.), (5., 14.5), (13., 14.5),
                    (15., 16.), (16., 18.), (16., 20.)]);
                line(&[(16., 4.), (18., 5.), (19., 7.5), (18., 10.), (16., 11.)]);
                line(&[(18., 14.5), (20., 15.5), (21.5, 18.), (21.5, 20.)]);
            }
        }
    }
}

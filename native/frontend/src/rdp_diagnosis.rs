//! Short-lived diagnostic for a failed desktop connection. The clipboard
//! summary is constructed only from the wire code, route and a monotonic timer.
use eframe::egui;
use std::time::Duration;

// Linux patch releases can advance independently of the Windows Cargo package.
pub(super) fn app_version() -> &'static str {
    #[cfg(target_os = "linux")]
    {
        include_str!("../../linux-version.txt").trim()
    }
    #[cfg(not(target_os = "linux"))]
    {
        env!("CARGO_PKG_VERSION")
    }
}

#[derive(Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Details {
    code: u8,
    via_gateway: bool,
}

pub(super) struct Notice {
    pub server: Option<String>,
    pub copied: bool,
    message: String,
    details: Details,
    elapsed: Duration,
}

pub(super) enum Action {
    Copy,
    Review,
}

impl Details {
    // Keep this list aligned with the failure codes in itop-rdp.c. In
    // particular, 19 isn't a provider verdict and 20 isn't a push timeout.
    fn phase(self) -> Option<&'static str> {
        match self.code {
            1 => Some("Start des RDP-Moduls"),
            2 => Some("Verbindungsaufbau"),
            3 => Some("Sitzungsstart"),
            4 | 18 => Some("Bildschirmanzeige"),
            5 | 11 | 13 | 15 | 17 if self.via_gateway => Some("Gateway-Zertifikat"),
            6 | 9 | 10 | 12 | 14 | 16 => Some("Serverzertifikat"),
            7 => Some("Serverumleitung"),
            19 if self.via_gateway => Some("Zugriffsprüfung"),
            20 if self.via_gateway => Some("Warten auf Antwort"),
            21 if self.via_gateway => Some("Verbindung zum Ziel"),
            _ => None,
        }
    }

    fn advice(self) -> Option<&'static str> {
        match self.code {
            2 if self.via_gateway => Some(
                "Prüfe zuerst, ob du das Gateway im aktuellen Netz erreichst. Überprüfe dann das Konto für den Zielserver.",
            ),
            2 => Some(
                "Ist der Server nur im Firmennetz erreichbar? Prüfe, ob du VPN oder ein RD-Gateway benötigst.",
            ),
            19 => Some(
                "Eine abgelehnte oder unbeantwortete MFA-Anfrage und ein unerreichbarer MFA-Dienst können dieselbe Meldung auslösen. Lass bei Bedarf das Gateway-Protokoll prüfen.",
            ),
            20 => Some(
                "Der Status der MFA-Anfrage ist unbekannt. Bestätige keine alte Anfrage. Hast du schon bestätigt, findest du Hilfe unter „Gateways“.",
            ),
            21 => Some(
                "Falls keine MFA-Anfrage ankam, lass die Verbindung vom Gateway zum MFA-Dienst prüfen. Bestätige bei einem neuen Versuch nur die neue Anfrage.",
            ),
            _ => None,
        }
    }
}

impl Notice {
    pub fn new(
        details: Details,
        elapsed: Duration,
        message: &str,
        server: Option<String>,
    ) -> Option<Self> {
        details.phase()?;
        Some(Self {
            details,
            elapsed,
            message: message.to_owned(),
            server,
            copied: false,
        })
    }

    pub fn matches(&self, message: &str) -> bool {
        !message.is_empty() && self.message == message
    }

    fn status(&self) -> String {
        let route = if self.details.via_gateway {
            "RD-Gateway"
        } else {
            "Direkt"
        };
        let seconds = if self.elapsed < Duration::from_millis(100) {
            "< 0,1".to_owned()
        } else {
            format!("{:.1}", self.elapsed.as_secs_f64()).replace('.', ",")
        };
        format!(
            "{route} · {} · Dauer {seconds} s",
            self.details.phase().unwrap_or("Verbindungsaufbau")
        )
    }

    pub fn summary(&self) -> String {
        format!(
            "IT Organizer Pro {} · RDP-{:02} · {}",
            app_version(),
            self.details.code,
            self.status()
        )
    }

    pub fn show(&self, ui: &mut egui::Ui, review: bool) -> Option<Action> {
        let mut action = None;
        ui.horizontal_wrapped(|ui| {
            ui.strong(self.status());
            if review && ui.small_button("Anmeldung prüfen …").clicked() {
                action = Some(Action::Review);
            }
            if ui
                .small_button("Diagnose kopieren")
                .on_hover_text(self.summary())
                .clicked()
            {
                action = Some(Action::Copy);
            }
            if self.copied {
                ui.weak("Kopiert");
            }
        });
        if let Some(advice) = self.details.advice() {
            ui.label(advice);
        }
        action
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compact_gateway_notice_has_explicit_copy_and_review_actions() {
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(360., 210.));
        for code in [19, 20, 21] {
            let ctx = egui::Context::default();
            let notice = Notice::new(
                Details {
                    code,
                    via_gateway: true,
                },
                Duration::from_secs(125),
                "error",
                Some("record".into()),
            )
            .unwrap();
            let frame = |review, events| {
                let mut action = None;
                let mut output = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(screen),
                        events,
                        ..Default::default()
                    },
                    |ui| {
                        action = notice.show(ui, review);
                        assert!(screen.contains_rect(ui.min_rect()));
                    },
                );
                output.textures_delta.clear();
                let mut labels = std::collections::HashMap::new();
                for shape in output.shapes {
                    if let egui::Shape::Text(line) = shape.shape {
                        labels.insert(
                            line.galley.text().to_owned(),
                            line.pos + line.galley.size() * 0.5,
                        );
                    }
                }
                (action, labels)
            };
            let (action, labels) = frame(false, vec![]);
            assert!(action.is_none());
            assert!(!labels.contains_key("Anmeldung prüfen …"));
            let (action, labels) = frame(true, vec![]);
            assert!(action.is_none());
            assert!(labels.contains_key(notice.details.advice().unwrap()));
            let click = |pos| {
                let pointer = |pressed| egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                };
                frame(
                    true,
                    vec![
                        egui::Event::PointerMoved(pos),
                        pointer(true),
                        pointer(false),
                    ],
                )
                .0
            };
            assert!(matches!(
                click(labels["Diagnose kopieren"]),
                Some(Action::Copy)
            ));
            assert!(matches!(
                click(labels["Anmeldung prüfen …"]),
                Some(Action::Review)
            ));
        }
    }

    #[test]
    fn reports_total_time_without_record_or_error_text() {
        let details: Details = serde_json::from_str(r#"{"code":19,"viaGateway":true}"#).unwrap();
        let notice = Notice::new(
            details,
            Duration::from_millis(55028),
            "private.example / account",
            Some("sensitive-id".into()),
        )
        .unwrap();
        assert!(notice.matches("private.example / account"));
        assert!(!notice.matches(""));
        assert!(!notice.matches("different error"));
        assert_eq!(
            notice.summary(),
            format!(
                "IT Organizer Pro {} · RDP-19 · RD-Gateway · Zugriffsprüfung · Dauer 55,0 s",
                app_version()
            )
        );
        assert!(details.advice().unwrap().contains("dieselbe Meldung"));
    }

    #[test]
    fn only_known_open_failures_get_a_phase() {
        for code in [0, 8, 22, 255] {
            assert!(
                Details {
                    code,
                    via_gateway: true
                }
                .phase()
                .is_none()
            );
        }
        for code in [5, 11, 13, 15, 17, 19, 20, 21] {
            assert!(
                Details {
                    code,
                    via_gateway: false
                }
                .phase()
                .is_none()
            );
            assert!(
                Details {
                    code,
                    via_gateway: true
                }
                .phase()
                .is_some()
            );
        }
        assert!(
            serde_json::from_str::<Details>(r#"{"code":20,"viaGateway":true,"host":"private"}"#)
                .is_err()
        );
        let direct = Notice::new(
            Details {
                code: 2,
                via_gateway: false,
            },
            Duration::from_millis(30),
            "error",
            None,
        )
        .unwrap();
        assert_eq!(
            direct.status(),
            "Direkt · Verbindungsaufbau · Dauer < 0,1 s"
        );
        assert!(!direct.summary().contains("MFA"));
        assert!(direct.server.is_none());
    }
}

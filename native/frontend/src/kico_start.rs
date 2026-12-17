//! Show the one-time Windows runtime setup in the normal app window.
//! Only the UI thread touches egui. Network and disk work stay off that thread.
use super::{Bridge, kico_runtime};
use eframe::egui;
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed},
        mpsc::{self, Receiver, TryRecvError},
    },
    thread,
    time::Duration,
};

#[derive(Default)]
pub(super) struct Progress {
    pub downloaded: AtomicUsize,
    pub downloading: AtomicBool,
    pub cancelled: AtomicBool,
    pub recovery_ready: AtomicBool,
}

pub(crate) struct Startup {
    result: Receiver<Result<Bridge, String>>,
    progress: Arc<Progress>,
    error: Option<String>,
}

impl Startup {
    pub(crate) fn new(ctx: egui::Context) -> Self {
        let progress = Arc::<Progress>::default();
        let state = progress.clone();
        let (sender, result) = mpsc::channel();
        thread::spawn(move || {
            let _ = sender.send(Bridge::launch(ctx.clone(), &state));
            ctx.request_repaint();
        });
        Self {
            result,
            progress,
            error: None,
        }
    }
}

impl crate::App {
    pub(crate) fn starting(&mut self, ui: &mut egui::Ui) -> bool {
        let Some(startup) = &mut self.startup else {
            return false;
        };
        if startup.error.is_none() {
            match startup.result.try_recv() {
                Ok(Ok(bridge)) => {
                    self.startup = None;
                    self.bridge = Some(bridge);
                    self.call("status", serde_json::json!({}));
                    return false;
                }
                Ok(Err(message)) => startup.error = Some(message),
                Err(TryRecvError::Disconnected) => {
                    startup.error = Some("Der Start wurde unterbrochen.".to_owned());
                }
                Err(TryRecvError::Empty) => (),
            }
        }

        let state = &startup.progress;
        let downloading = state.downloading.load(Relaxed);
        let received = state.downloaded.load(Relaxed);
        let total = kico_runtime::ZIP_LENGTH;
        if startup.error.is_none() {
            ui.ctx().request_repaint_after(Duration::from_millis(150));
            if ui.ctx().input(|i| i.viewport().close_requested()) {
                // Let the worker finish any atomic file writes and select the safe fallback.
                ui.ctx()
                    .send_viewport_cmd(egui::ViewportCommand::CancelClose);
                state.cancelled.store(true, Relaxed);
            }
        }
        let mut retry = false;
        egui::CentralPanel::default().show(ui, |ui| {
            let width = 460.0_f32.min(ui.available_width());
            ui.add_space(((ui.available_height() - 230.0) / 2.0).max(0.0));
            ui.horizontal(|ui| {
                ui.add_space(((ui.available_width() - width) / 2.0).max(0.0));
                ui.vertical(|ui| {
                    ui.set_width(width);
                    self.branding.product(ui);
                    ui.add_space(18.0);
                    if let Some(error) = &startup.error {
                        ui.heading("Start angehalten");
                        ui.label(error);
                        ui.add_space(10.0);
                        retry = crate::design::primary(ui, "Erneut versuchen").clicked();
                    } else if downloading {
                        ui.heading("Einrichtung von IT-Organizer Pro");
                        ui.label("Die App lädt die .NET-Laufzeit direkt von Microsoft.");
                        ui.add_space(10.0);
                        ui.add(egui::ProgressBar::new(received as f32 / total as f32)
                            .text(format!("{:.1} von {:.1} MB", received as f64 / 1e6, total as f64 / 1e6).replace('.', ",")));
                        ui.add_space(8.0);
                        if state.recovery_ready.load(Relaxed) {
                            ui.label("Bei Abbruch öffnet sich die gesicherte Version 1.1.3. Beim nächsten Start von 1.1.4 kannst du es erneut versuchen.");
                        } else {
                            ui.label("Nach dem Download prüft die App alle Dateien und startet automatisch.");
                        }
                        ui.add_space(10.0);
                        if state.cancelled.load(Relaxed) {
                            ui.label("Download wird beendet …");
                        } else if ui.button("Abbrechen").clicked() {
                            state.cancelled.store(true, Relaxed);
                        }
                    } else {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(if received == total {
                                "Laufzeit wird geprüft und eingerichtet …"
                            } else {
                                "Arbeitsbereich wird vorbereitet …"
                            });
                        });
                    }
                });
            });
        });
        if retry {
            self.startup = Some(Startup::new(ui.ctx().clone()));
        }
        true
    }
}

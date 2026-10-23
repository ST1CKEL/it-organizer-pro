//! Opt-in visual harness; excluded from distributed builds.
use super::*;
pub fn drive(app: &mut App, ctx: &egui::Context) {
    if std::env::var_os("ITOP_UI_SHOT").is_none() {
        return;
    }
    assert!(
        std::env::var("ITOP_DATA_DIR")
            .unwrap()
            .starts_with("/tmp/itop-ui-")
    );
    app.test_frames += 1;
    if !app.test_started && app.status.get("workspace").is_some() {
        app.test_started = true;
        app.dark = std::env::var("ITOP_UI_THEME").unwrap_or_default() != "light";
        app.style(ctx);
        if std::env::var("ITOP_UI_VIEW").unwrap_or_default() != "locked" {
            app.call("unlock", json!({"password":"ui-test-passphrase-only", "create":app.status["workspace"]["exists"] != true}));
        }
    }
    if app.unlocked {
        match std::env::var("ITOP_UI_VIEW").unwrap_or_default().as_str() {
            "form" if app.form.is_none() => app.add_server(),
            "settings" => app.section = "Einstellungen".into(),
            _ => {}
        }
    }
}
pub fn capture(app: &mut App, ctx: &egui::Context) {
    if let Ok(path) = std::env::var("ITOP_UI_SHOT") {
        if app.test_frames > 20
            && app.last_activity.elapsed() > Duration::from_secs(3)
            && !app.test_captured
            && app.busy.is_empty()
        {
            app.test_captured = true;
            let ctx = ctx.clone();
            ctx.clone()
                .send_viewport_cmd(egui::ViewportCommand::Screenshot(
                    egui::ScreenshotCallback::new(move |shot| {
                        let rgba: Vec<u8> = shot.pixels.iter().flat_map(|p| p.to_array()).collect();
                        image::save_buffer(
                            &path,
                            &rgba,
                            shot.size[0] as u32,
                            shot.size[1] as u32,
                            image::ColorType::Rgba8,
                        )
                        .unwrap();
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }),
                ));
        }
    }
}

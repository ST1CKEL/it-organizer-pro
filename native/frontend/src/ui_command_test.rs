//! Opt-in desktop acceptance of real command UI routing and keyboard events.
use super::*;
static STAGE: std::sync::Mutex<u8> = std::sync::Mutex::new(0);
fn key(ctx: &egui::Context, key: egui::Key) {
    ctx.input_mut(|input| {
        input.events.push(egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        })
    });
}
pub(super) fn drive(app: &mut App, ctx: &egui::Context) {
    if std::env::var_os("ITOP_UI_COMMAND_TEST").is_none() || !app.unlocked {
        return;
    }
    let mut stage = STAGE.lock().unwrap();
    match *stage {
        0 => {
            app.open_commands(ctx);
            app.commands.query = "192.0.2.".into();
        }
        1 => {
            assert!(app.commands.open);
            key(ctx, egui::Key::ArrowDown);
        }
        2 => key(ctx, egui::Key::Enter),
        3 => {
            assert!(!app.commands.open, "Enter closes the command dialog");
            assert_eq!(
                app.selected, "visual-3",
                "ArrowDown and Enter select the second filtered server"
            );
            app.open_commands(ctx);
            app.commands.query = "no-command-or-server-matches-this".into();
        }
        4 => key(ctx, egui::Key::Enter),
        5 => {
            assert!(
                app.commands.open,
                "Enter with no results performs no action"
            );
            key(ctx, egui::Key::Escape);
        }
        6 => {
            assert!(!app.commands.open, "Escape closes the dialog");
            app.open_commands(ctx);
            app.commands.query = "artificial workspace search".into();
            app.search.credentials = "artificial account search".into();
            app.clear();
            app.call("lock", json!({}));
            assert!(!app.commands.open && app.commands.query.is_empty());
            assert!(
                app.search.credentials.is_empty()
                    && app.selected.is_empty()
                    && app.snapshot == json!({})
            );
            std::fs::write(std::env::var("ITOP_UI_REPORT").unwrap(),json!({"filteredKeyboardNavigation":true,"enterWithoutResults":true,"escapeCloses":true,"lockClearsSearchAndCommands":true}).to_string()).unwrap();
            println!(
                "PASS native command dialog: filtered keyboard navigation, empty Enter, Escape and lock cleanup"
            );
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        _ => {}
    }
    *stage += 1;
}

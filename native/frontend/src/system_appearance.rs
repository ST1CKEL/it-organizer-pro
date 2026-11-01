//! Linux uses the standard settings portal; other platforms use winit's theme.
use eframe::egui;

#[derive(Default)]
pub(super) struct SystemAppearance {
    #[cfg(target_os = "linux")]
    value: std::sync::Arc<std::sync::atomic::AtomicU8>,
    #[cfg(target_os = "linux")]
    stop: Option<async_channel::Sender<()>>,
    #[cfg(target_os = "linux")]
    thread: Option<std::thread::JoinHandle<()>>,
}
impl SystemAppearance {
    pub fn start(ctx: egui::Context) -> Self {
        #[cfg(target_os = "linux")]
        {
            let value = std::sync::Arc::default();
            let (stop, stopped) = async_channel::bounded::<()>(1);
            let observed = std::sync::Arc::clone(&value);
            let thread = std::thread::Builder::new()
                .name("system-appearance".into())
                .spawn(move || {
                    async_io::block_on(futures_lite::future::race(
                        linux::follow(observed, ctx),
                        async {
                            let _ = stopped.recv().await;
                        },
                    ));
                })
                .ok();
            Self {
                value,
                stop: Some(stop),
                thread,
            }
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = ctx;
            Self::default()
        }
    }
    pub fn current(&self) -> Option<egui::Theme> {
        #[cfg(target_os = "linux")]
        {
            return decode(self.value.load(std::sync::atomic::Ordering::Acquire));
        }
        #[cfg(not(target_os = "linux"))]
        {
            None
        }
    }
}
#[cfg(any(target_os = "linux", test))]
fn decode(value: u8) -> Option<egui::Theme> {
    match value {
        1 => Some(egui::Theme::Dark),
        2 => Some(egui::Theme::Light),
        _ => None,
    }
}
impl Drop for SystemAppearance {
    fn drop(&mut self) {
        #[cfg(target_os = "linux")]
        {
            if let Some(stop) = self.stop.take() {
                let _ = stop.try_send(());
            }
            if let Some(thread) = self.thread.take() {
                let _ = thread.join();
            }
        }
    }
}
#[cfg(target_os = "linux")]
mod linux {
    use super::*;
    use ashpd::desktop::settings::{ColorScheme, Settings};
    use futures_lite::{StreamExt, future};
    use std::{
        future::Future,
        sync::{
            Arc,
            atomic::{AtomicU8, Ordering},
        },
        time::Duration,
    };
    async fn bounded<T>(operation: impl Future<Output = Result<T, ashpd::Error>>) -> Result<T, ()> {
        future::race(async { operation.await.map_err(|_| ()) }, async {
            async_io::Timer::after(Duration::from_secs(2)).await;
            Err(())
        })
        .await
    }
    fn publish(value: &AtomicU8, ctx: &egui::Context, scheme: ColorScheme) {
        let next = match scheme {
            ColorScheme::PreferDark => 1,
            ColorScheme::PreferLight => 2,
            _ => 0,
        };
        if value.swap(next, Ordering::AcqRel) != next {
            ctx.request_repaint();
        }
    }
    async fn watch(value: &AtomicU8, ctx: &egui::Context) -> Result<(), ()> {
        let settings = bounded(Settings::new()).await?;
        // Subscribe before reading, so a change during startup is not lost.
        let mut changes = bounded(settings.receive_color_scheme_changed()).await?;
        publish(value, ctx, bounded(settings.color_scheme()).await?);
        enum Update {
            Change(Option<ColorScheme>),
            Refresh,
        }
        loop {
            // Periodic reads also recover after a portal service replacement or
            // a missed signal. Neither portal setup nor reads block the UI.
            match future::race(async { Update::Change(changes.next().await) }, async {
                async_io::Timer::after(Duration::from_secs(10)).await;
                Update::Refresh
            })
            .await
            {
                Update::Change(Some(scheme)) => publish(value, ctx, scheme),
                Update::Change(None) => return Err(()),
                Update::Refresh => publish(value, ctx, bounded(settings.color_scheme()).await?),
            }
        }
    }
    pub async fn follow(value: Arc<AtomicU8>, ctx: egui::Context) {
        loop {
            let _ = watch(&value, &ctx).await;
            publish(&value, &ctx, ColorScheme::NoPreference);
            async_io::Timer::after(Duration::from_secs(5)).await;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn standard_color_scheme_values_keep_unknown_as_no_preference() {
        assert_eq!(decode(1), Some(egui::Theme::Dark));
        assert_eq!(decode(2), Some(egui::Theme::Light));
        for value in [0, 3, 255] {
            assert_eq!(decode(value), None);
        }
    }
}

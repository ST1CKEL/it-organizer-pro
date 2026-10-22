//! Native OS lock monitoring. No decrypted data is sent over D-Bus.
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Mutex, OnceLock,
};

#[derive(Default, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Monitoring {
    supported: bool,
    screen_lock: bool,
    session_lock: bool,
    suspend: bool,
    suspend_delay: bool,
    last_error: Option<String>,
}
static MONITORING: OnceLock<Mutex<Monitoring>> = OnceLock::new();
static STARTED: AtomicBool = AtomicBool::new(false);

pub fn status() -> serde_json::Value {
    MONITORING
        .get_or_init(|| Mutex::new(Monitoring::default()))
        .lock()
        .ok()
        .and_then(|s| serde_json::to_value(&*s).ok())
        .unwrap_or_else(
            || serde_json::json!({"supported":false,"lastError":"Status nicht verfügbar"}),
        )
}
fn update(f: impl FnOnce(&mut Monitoring)) {
    if let Ok(mut status) = MONITORING
        .get_or_init(|| Mutex::new(Monitoring::default()))
        .lock()
    {
        f(&mut status);
    }
}

#[cfg(not(target_os = "linux"))]
pub fn start(_: tauri::AppHandle) {
    update(|s| {
        s.last_error = Some(
            "Betriebssystem-Sperrereignisse sind auf dieser Plattform noch nicht verfügbar.".into(),
        )
    });
}

#[cfg(target_os = "linux")]
mod linux {
    use super::*;
    use gio::prelude::*;
    use glib::variant::ToVariant;
    use std::{
        cell::RefCell,
        rc::Rc,
        sync::Arc,
        time::{Duration, Instant},
    };

    const LOGIN: &str = "org.freedesktop.login1";
    const MANAGER_PATH: &str = "/org/freedesktop/login1";
    const MANAGER: &str = "org.freedesktop.login1.Manager";
    const SCREENSAVERS: [(&str, &str); 2] = [
        ("org.freedesktop.ScreenSaver", "/ScreenSaver"),
        ("org.gnome.ScreenSaver", "/org/gnome/ScreenSaver"),
    ];
    #[derive(Debug, PartialEq)]
    enum Event {
        Lock(&'static str),
        Resume,
    }
    fn event(interface: &str, member: &str, parameters: &glib::Variant) -> Option<Event> {
        match (interface, member) {
            ("org.freedesktop.ScreenSaver" | "org.gnome.ScreenSaver", "ActiveChanged") => {
                (parameters.get::<(bool,)>() == Some((true,))).then_some(Event::Lock("screen-lock"))
            }
            (MANAGER, "PrepareForSleep") => parameters.get::<(bool,)>().map(|(sleep,)| {
                if sleep {
                    Event::Lock("suspend")
                } else {
                    Event::Resume
                }
            }),
            ("org.freedesktop.login1.Session", "Lock") if parameters.get::<()>().is_some() => {
                Some(Event::Lock("session-lock"))
            }
            _ => None,
        }
    }
    fn call(
        connection: &gio::DBusConnection,
        destination: &str,
        path: &str,
        interface: &str,
        method: &str,
        arguments: Option<&glib::Variant>,
    ) -> Result<glib::Variant, String> {
        connection
            .call_sync(
                Some(destination),
                path,
                interface,
                method,
                arguments,
                None,
                gio::DBusCallFlags::NONE,
                2000,
                gio::Cancellable::NONE,
            )
            .map_err(|e| e.to_string())
    }
    fn owner(connection: &gio::DBusConnection, name: &str) -> bool {
        call(
            connection,
            "org.freedesktop.DBus",
            "/org/freedesktop/DBus",
            "org.freedesktop.DBus",
            "NameHasOwner",
            Some(&(name,).to_variant()),
        )
        .ok()
        .and_then(|v| v.get::<(bool,)>())
        .is_some_and(|(owned,)| owned)
    }
    fn inhibitor(connection: &gio::DBusConnection) -> Result<gio::UnixFDList, String> {
        let arguments = (
            "sleep",
            "IT-Organizer Pro",
            "Tresor vor Standby sperren",
            "delay",
        )
            .to_variant();
        let (reply, fds) = connection
            .call_with_unix_fd_list_sync(
                Some(LOGIN),
                MANAGER_PATH,
                MANAGER,
                "Inhibit",
                Some(&arguments),
                None,
                gio::DBusCallFlags::NONE,
                2000,
                None::<&gio::UnixFDList>,
                gio::Cancellable::NONE,
            )
            .map_err(|e| format!("Standby-Verzögerung nicht verfügbar: {e}"))?;
        let index = reply
            .get::<(glib::variant::Handle,)>()
            .map(|(handle,)| handle.0)
            .ok_or("Ungültige Standby-Antwort")?;
        if index < 0 || index as usize >= fds.peek_fds().len() {
            return Err("Standby-Deskriptor fehlt".into());
        }
        // UnixFDList owns the descriptors. Dropping it releases the delay inhibitor.
        Ok(fds)
    }
    struct Watch {
        connection: gio::DBusConnection,
        subscriptions: Vec<gio::SignalSubscriptionId>,
        closed_handler: Option<glib::SignalHandlerId>,
    }
    impl Drop for Watch {
        fn drop(&mut self) {
            if let Some(handler) = self.closed_handler.take() {
                self.connection.disconnect(handler);
            }
            for id in self.subscriptions.drain(..) {
                self.connection.signal_unsubscribe(id);
            }
        }
    }
    fn closed(
        connection: &gio::DBusConnection,
        app: &tauri::AppHandle,
        reconnect: &Arc<AtomicBool>,
        session: bool,
    ) -> glib::SignalHandlerId {
        let app = app.clone();
        let reconnect = reconnect.clone();
        connection.connect_closed(move |_, _, _| {
            update(|s| {
                if session { s.screen_lock = false; } else { s.session_lock = false; s.suspend = false; s.suspend_delay = false; }
                s.last_error = Some("Betriebssystem-Verbindung unterbrochen. Die App wurde gesperrt; Überwachung wird neu verbunden.".into());
            });
            crate::lock_all(&app, "os-monitor-disconnected");
            reconnect.store(true, Ordering::SeqCst);
        })
    }
    fn session_watch(app: &tauri::AppHandle, reconnect: &Arc<AtomicBool>) -> Result<Watch, String> {
        let connection = gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE)
            .map_err(|e| format!("Sitzungsbus nicht erreichbar: {e}"))?;
        connection.set_exit_on_close(false);
        let closed_handler = Some(closed(&connection, app, reconnect, true));
        let mut subscriptions = Vec::new();
        for (name, path) in SCREENSAVERS {
            let is_owned = owner(&connection, name);
            if is_owned {
                update(|s| s.screen_lock = true);
            }
            let app_for_signal = app.clone();
            subscriptions.push(connection.signal_subscribe(
                Some(name),
                Some(name),
                Some("ActiveChanged"),
                None,
                None,
                gio::DBusSignalFlags::NONE,
                move |_, _, _, interface, member, parameters| {
                    if let Some(Event::Lock(reason)) = event(interface, member, parameters) {
                        crate::lock_all(&app_for_signal, reason);
                    }
                },
            ));
            // Also catch an application opened while the desktop is already locked.
            if is_owned
                && call(&connection, name, path, name, "GetActive", None)
                    .ok()
                    .and_then(|v| v.get::<(bool,)>())
                    == Some((true,))
            {
                crate::lock_all(app, "screen-lock");
            }
        }
        let reconnect_for_owner = reconnect.clone();
        let app_for_owner = app.clone();
        subscriptions.push(connection.signal_subscribe(
            Some("org.freedesktop.DBus"),
            Some("org.freedesktop.DBus"),
            Some("NameOwnerChanged"),
            Some("/org/freedesktop/DBus"),
            None,
            gio::DBusSignalFlags::NONE,
            move |_, _, _, _, _, values| {
                if let Some((name, previous, current)) = values.get::<(String, String, String)>() {
                    if SCREENSAVERS.iter().any(|(candidate, _)| *candidate == name) {
                        if !previous.is_empty() && current.is_empty() {
                            crate::lock_all(&app_for_owner, "screen-monitor-disconnected");
                        }
                        reconnect_for_owner.store(true, Ordering::SeqCst);
                    }
                }
            },
        ));
        Ok(Watch {
            connection,
            subscriptions,
            closed_handler,
        })
    }
    fn system_watch(app: &tauri::AppHandle, reconnect: &Arc<AtomicBool>) -> Result<Watch, String> {
        let connection = gio::bus_get_sync(gio::BusType::System, gio::Cancellable::NONE)
            .map_err(|e| format!("Systembus nicht erreichbar: {e}"))?;
        connection.set_exit_on_close(false);
        if !owner(&connection, LOGIN) {
            return Err("login1 ist nicht verfügbar; Standby-Erkennung ist eingeschränkt.".into());
        }
        let closed_handler = Some(closed(&connection, app, reconnect, false));
        let delay = Rc::new(RefCell::new(match inhibitor(&connection) {
            Ok(fds) => {
                update(|s| s.suspend_delay = true);
                Some(fds)
            }
            Err(error) => {
                update(|s| s.last_error = Some(error));
                None
            }
        }));
        let mut subscriptions = Vec::new();
        let app_for_sleep = app.clone();
        subscriptions.push(connection.signal_subscribe(
            Some(LOGIN),
            Some(MANAGER),
            Some("PrepareForSleep"),
            Some(MANAGER_PATH),
            None,
            gio::DBusSignalFlags::NONE,
            move |connection, _, _, interface, member, parameters| {
                match event(interface, member, parameters) {
                    Some(Event::Lock(reason)) => {
                        crate::lock_all(&app_for_sleep, reason);
                        delay.borrow_mut().take();
                        update(|s| s.suspend_delay = false);
                    }
                    Some(Event::Resume) => {
                        // Stay locked on resume, including after an incomplete suspend sequence.
                        crate::lock_all(&app_for_sleep, "resume");
                        match inhibitor(connection) {
                            Ok(fds) => {
                                *delay.borrow_mut() = Some(fds);
                                update(|s| s.suspend_delay = true);
                            }
                            Err(error) => update(|s| {
                                s.suspend_delay = false;
                                s.last_error = Some(error);
                            }),
                        }
                    }
                    None => {}
                }
            },
        ));
        update(|s| s.suspend = true);
        let session = call(
            &connection,
            LOGIN,
            MANAGER_PATH,
            MANAGER,
            "GetSessionByPID",
            Some(&(std::process::id(),).to_variant()),
        )
        .ok()
        .or_else(|| {
            // Desktop launchers can run in a user service outside login1's PID scope.
            // XDG_SESSION_ID still identifies the graphical login in that case.
            let id = std::env::var("XDG_SESSION_ID").ok()?;
            if id.is_empty()
                || id.len() > 128
                || !id
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-')
            {
                return None;
            }
            call(
                &connection,
                LOGIN,
                MANAGER_PATH,
                MANAGER,
                "GetSession",
                Some(&(id.as_str(),).to_variant()),
            )
            .ok()
        })
        .and_then(|v| v.get::<(glib::variant::ObjectPath,)>())
        .map(|(path,)| path.to_string());
        if let Some(path) = session {
            let app_for_lock = app.clone();
            subscriptions.push(connection.signal_subscribe(
                Some(LOGIN),
                Some("org.freedesktop.login1.Session"),
                Some("Lock"),
                Some(&path),
                None,
                gio::DBusSignalFlags::NONE,
                move |_, _, _, interface, member, parameters| {
                    if let Some(Event::Lock(reason)) = event(interface, member, parameters) {
                        crate::lock_all(&app_for_lock, reason);
                    }
                },
            ));
            update(|s| s.session_lock = true);
        } else {
            update(|s| {
                s.last_error = Some("login1 konnte keine Benutzersitzung zuordnen; direkte Bildschirmsperre wird separat überwacht.".into())
            });
        }
        Ok(Watch {
            connection,
            subscriptions,
            closed_handler,
        })
    }
    pub fn run(app: tauri::AppHandle) {
        loop {
            update(|s| {
                *s = Monitoring {
                    supported: true,
                    ..Default::default()
                }
            });
            let context = glib::MainContext::new();
            let reconnect = Arc::new(AtomicBool::new(false));
            let result = context.with_thread_default(|| {
                let session = session_watch(&app, &reconnect)
                    .map_err(|error| update(|s| s.last_error = Some(error)))
                    .ok();
                let system = system_watch(&app, &reconnect)
                    .map_err(|error| update(|s| s.last_error = Some(error)))
                    .ok();
                if session.is_none() && system.is_none() {
                    return;
                }
                let started = Instant::now();
                while !reconnect.load(Ordering::SeqCst) {
                    while context.pending() {
                        context.iteration(false);
                    }
                    // Retry missing services without depending on frontend polling.
                    if (session.is_none() || system.is_none())
                        && started.elapsed() > Duration::from_secs(30)
                    {
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(50));
                }
            });
            if result.is_err() {
                update(|s| {
                    s.last_error =
                        Some("Betriebssystem-Überwachung konnte nicht gestartet werden.".into())
                });
            }
            std::thread::sleep(Duration::from_secs(1));
        }
    }
    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn only_authenticated_signal_shapes_trigger_lock() {
            assert_eq!(
                event(
                    "org.freedesktop.ScreenSaver",
                    "ActiveChanged",
                    &(true,).to_variant()
                ),
                Some(Event::Lock("screen-lock"))
            );
            assert_eq!(
                event(
                    "org.gnome.ScreenSaver",
                    "ActiveChanged",
                    &(false,).to_variant()
                ),
                None
            );
            assert_eq!(
                event(MANAGER, "PrepareForSleep", &(true,).to_variant()),
                Some(Event::Lock("suspend"))
            );
            assert_eq!(
                event(MANAGER, "PrepareForSleep", &(false,).to_variant()),
                Some(Event::Resume)
            );
            assert_eq!(
                event("org.freedesktop.login1.Session", "Lock", &().to_variant()),
                Some(Event::Lock("session-lock"))
            );
            assert_eq!(
                event(MANAGER, "PrepareForSleep", &("true",).to_variant()),
                None
            );
            assert_eq!(
                event(
                    "untrusted.interface",
                    "ActiveChanged",
                    &(true,).to_variant()
                ),
                None
            );
            assert_eq!(
                event(
                    "org.freedesktop.login1.Session",
                    "Lock",
                    &(true,).to_variant()
                ),
                None
            );
        }
    }
}
#[cfg(target_os = "linux")]
pub fn start(app: tauri::AppHandle) {
    if STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    if std::thread::Builder::new()
        .name("os-lock-monitor".into())
        .spawn(move || linux::run(app))
        .is_err()
    {
        update(|s| {
            s.last_error = Some("Betriebssystem-Überwachung konnte nicht gestartet werden.".into())
        });
    }
}

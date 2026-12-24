//! Receives notifications when no other program does. Does not draw them: the theme watches them via `nakar watcher notices`.
use super::*;
use std::{
    collections::HashMap,
    sync::atomic::{AtomicU32, Ordering},
};
use zbus::{fdo::RequestNameFlags, zvariant::Value};
#[derive(Default)]
struct Notifications(AtomicU32);
#[zbus::interface(name = "org.freedesktop.Notifications")]
impl Notifications {
    #[allow(clippy::too_many_arguments)]
    fn notify(
        &self,
        _app: &str,
        replaces: u32,
        _icon: &str,
        _summary: &str,
        _body: &str,
        _actions: Vec<&str>,
        _hints: HashMap<&str, Value<'_>>,
        _timeout: i32,
    ) -> u32 {
        if replaces > 0 {
            replaces
        } else {
            self.0
                .fetch_add(1, Ordering::Relaxed)
                .wrapping_add(1)
                .max(1)
        }
    }
    fn close_notification(&self, _id: u32) {}
    fn get_capabilities(&self) -> Vec<&str> {
        vec!["body", "body-markup", "icon-static"]
    }
    fn get_server_information(&self) -> (&str, &str, &str, &str) {
        ("NakarOS", "NakarOS", env!("CARGO_PKG_VERSION"), "1.2")
    }
}
pub(super) fn start(bus: Option<&Connection>) {
    let Some(bus) = bus else { return };
    let ready = bus
        .object_server()
        .at("/org/freedesktop/Notifications", Notifications::default());
    // If another one already receives them (Plasma, for example) or arrives later, let it take over.
    if ready.is_ok() {
        let _ = bus.request_name_with_flags(
            "org.freedesktop.Notifications",
            RequestNameFlags::DoNotQueue | RequestNameFlags::AllowReplacement,
        );
    }
}

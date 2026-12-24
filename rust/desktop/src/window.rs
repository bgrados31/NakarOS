//! Brings a process's window to the front, using the same protocol as Plasma's taskbar.
use anyhow::{Context, Result};
use wayland_client::{
    Connection, Dispatch, QueueHandle,
    globals::{GlobalListContents, registry_queue_init},
    protocol::wl_registry,
};
use wayland_protocols_plasma::plasma_window_management::client::{
    org_kde_plasma_window::{self as window, OrgKdePlasmaWindow as Window},
    org_kde_plasma_window_management::{self as manager, OrgKdePlasmaWindowManagement as Manager},
};

#[derive(Default)]
struct Searches {
    pid: u32,
    found: Option<Window>,
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Searches {
    fn event(
        _: &mut Self,
        _: &wl_registry::WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}
impl Dispatch<Manager, ()> for Searches {
    fn event(
        _: &mut Self,
        manager: &Manager,
        event: manager::Event,
        _: &(),
        _: &Connection,
        q: &QueueHandle<Self>,
    ) {
        if let manager::Event::WindowWithUuid { uuid, .. } = event {
            manager.get_window_by_uuid(uuid, q, ());
        }
    }
}
impl Dispatch<Window, ()> for Searches {
    fn event(
        searches: &mut Self,
        window: &Window,
        event: window::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if matches!(event, window::Event::PidChanged { pid } if pid == searches.pid) {
            searches.found = Some(window.clone());
        }
    }
}

pub fn activate(pid: u32) -> Result<()> {
    let connection =
        Connection::connect_to_env().context(nakar_language::t("Couldn't connect to Wayland"))?;
    let (globals, mut queue) = registry_queue_init::<Searches>(&connection)?;
    let _manager: Manager = globals
        .bind(&queue.handle(), 13..=18, ())
        .context(nakar_language::t("KWin didn't provide the window list"))?;
    let mut searches = Searches { pid, found: None };
    // One pass for the list and another for each window's details.
    queue.roundtrip(&mut searches)?;
    queue.roundtrip(&mut searches)?;
    let found = searches
        .found
        .take()
        .context(nakar_language::t("That window is no longer open"))?;
    let active = manager::State::Active as u32;
    let hidden = manager::State::Minimized as u32;
    found.set_state(hidden, 0);
    found.set_state(active, active);
    queue.roundtrip(&mut searches)?;
    Ok(())
}

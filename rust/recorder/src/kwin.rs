use super::Event;
use anyhow::{Context, Result, bail, ensure};
use std::sync::mpsc::Sender;
use wayland_client::{
    Connection, Dispatch, QueueHandle, delegate_noop,
    globals::{GlobalListContents, registry_queue_init},
    protocol::{wl_output::WlOutput, wl_registry::WlRegistry},
};
use wayland_protocols::xdg::xdg_output::zv1::client::{
    zxdg_output_manager_v1::ZxdgOutputManagerV1, zxdg_output_v1 as xdg,
};

// Plasma 1.23.0. Version 6 identifies the stream by its PipeWire serial.
mod protocols {
    use wayland_client::{self, protocol::*};
    pub mod __interfaces {
        use wayland_client::protocol::__interfaces::*;
        wayland_scanner::generate_interfaces!("zkde-screencast-unstable-v1.xml");
    }
    use self::__interfaces::*;
    wayland_scanner::generate_client_code!("zkde-screencast-unstable-v1.xml");
}
use protocols::{
    zkde_screencast_stream_unstable_v1 as flow,
    zkde_screencast_unstable_v1::ZkdeScreencastUnstableV1 as Capture,
};

#[derive(Default)]
struct Screen {
    name: String,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
}

#[derive(Debug, PartialEq)]
struct Region(i32, i32, u32, u32);

fn region(s: &str) -> Option<Region> {
    let (pos, size) = s.split_once(' ')?;
    let (x, y) = pos.split_once(',')?;
    let (w, h) = size.split_once('x')?;
    let r = Region(
        x.parse().ok()?,
        y.parse().ok()?,
        w.parse().ok()?,
        h.parse().ok()?,
    );
    (r.2 >= 2 && r.3 >= 2).then_some(r)
}

struct State {
    screens: Vec<Screen>,
    events: Sender<Event>,
    window: bool,
    end: Option<String>,
}

delegate_noop!(State: ignore WlOutput);
delegate_noop!(State: ignore ZxdgOutputManagerV1);
delegate_noop!(State: ignore Capture);
impl Dispatch<WlRegistry, GlobalListContents> for State {
    fn event(
        _: &mut Self,
        _: &WlRegistry,
        _: wayland_client::protocol::wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<xdg::ZxdgOutputV1, usize> for State {
    fn event(
        state: &mut Self,
        _: &xdg::ZxdgOutputV1,
        e: xdg::Event,
        i: &usize,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let p = &mut state.screens[*i];
        match e {
            xdg::Event::Name { name } => p.name = name,
            xdg::Event::LogicalPosition { x, y } => (p.x, p.y) = (x, y),
            xdg::Event::LogicalSize { width, height } => (p.width, p.height) = (width, height),
            _ => (),
        }
    }
}

impl Dispatch<flow::ZkdeScreencastStreamUnstableV1, ()> for State {
    fn event(
        state: &mut Self,
        _: &flow::ZkdeScreencastStreamUnstableV1,
        e: flow::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match e {
            flow::Event::Serial {
                object_serial_hi,
                object_serial_low,
            } => {
                let serial = (u64::from(object_serial_hi) << 32) | u64::from(object_serial_low);
                let _ = state.events.send(Event::Serial(serial));
            }
            flow::Event::Failed { error } => state.end = Some(error),
            // The window was closed: what there is so far is the video
            flow::Event::Closed if state.window => {
                let _ = state.events.send(Event::Stop);
            }
            flow::Event::Closed => {
                state.end = Some(nakar_language::t("KWin closed the capture").into())
            }
            _ => (),
        }
    }
}

pub fn connect(name: &str, geometry: &str, events: Sender<Event>) -> Result<()> {
    let connection = Connection::connect_to_env()?;
    let (globals, mut queue) = registry_queue_init::<State>(&connection)?;
    let q = queue.handle();
    let capture: Capture = globals.bind(&q, 6..=6, ())?;
    let manager: ZxdgOutputManagerV1 = globals.bind(&q, 3..=3, ())?;
    let window = geometry.strip_prefix("window=");
    let mut state = State {
        window: window.is_some(),
        screens: vec![],
        events,
        end: None,
    };
    let mut outputs = vec![];
    for g in globals
        .contents()
        .clone_list()
        .iter()
        .filter(|g| g.interface == "wl_output")
    {
        let output = globals
            .registry()
            .bind::<WlOutput, _, _>(g.name, g.version.min(4), &q, ());
        manager.get_xdg_output(&output, &q, outputs.len());
        outputs.push(output);
        state.screens.push(Screen::default());
    }
    queue.roundtrip(&mut state)?;
    let cursor = 2; // Embedded in the video.
    let i = || {
        state
            .screens
            .iter()
            .position(|p| p.name == name && !name.is_empty())
            .context(nakar_language::t("Display not found"))
    };
    let _flow = if let Some(id) = window {
        ensure!(!id.is_empty(), nakar_language::t("Invalid geometry"));
        capture.stream_window(id.into(), cursor, &q, ())
    } else if geometry.is_empty() {
        capture.stream_output(&outputs[i()?], cursor, &q, ())
    } else {
        let Region(x, y, w, h) = region(geometry).context(nakar_language::t("Invalid geometry"))?;
        let p = &state.screens[i()?];
        ensure!(
            x >= p.x
                && y >= p.y
                && x.checked_add_unsigned(w)
                    .is_some_and(|r| r <= p.x + p.width)
                && y.checked_add_unsigned(h)
                    .is_some_and(|b| b <= p.y + p.height),
            nakar_language::t("Area is outside the screen")
        );
        // Logical global coordinates. KWin chooses the physical scale with 0.
        capture.stream_region(x, y, w, h, 0.0, cursor, &q, ())
    };
    while state.end.is_none() {
        queue.blocking_dispatch(&mut state)?;
    }
    bail!("{}", state.end.unwrap())
}

#[test]
fn coordinates() {
    assert_eq!(region("-210,4 120x40"), Some(Region(-210, 4, 120, 40)));
    for s in ["", "0,2 0x1", "3,5 10x10px", "1,2 -3x4", "3,5 4294967296x3"] {
        assert!(region(s).is_none());
    }
}

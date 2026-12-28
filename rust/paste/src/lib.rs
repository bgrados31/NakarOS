//! Pastes into the application that regains focus when the panel closes.
use anyhow::{Context, Result, ensure};
use nakar_language::t;
use rustix::event::{PollFd, PollFlags, poll};
use std::{
    io::{ErrorKind, Write},
    process::{Command, Stdio},
    time::{Duration, Instant},
};
use wayland_client::{
    Connection, Dispatch, QueueHandle,
    backend::WaylandError,
    delegate_noop,
    globals::{GlobalListContents, registry_queue_init},
    protocol::wl_registry,
};
use wayland_protocols_plasma::{
    fake_input::client::org_kde_kwin_fake_input::OrgKdeKwinFakeInput as Keyboard,
    plasma_window_management::client::{
        org_kde_plasma_window as window, org_kde_plasma_window_management as manager,
    },
};

type Manager = manager::OrgKdePlasmaWindowManagement;
type Window = window::OrgKdePlasmaWindow;

#[derive(Default)]
struct Focus {
    apps: Vec<String>,
    active: Option<usize>,
}

delegate_noop!(Focus: ignore Keyboard);
impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Focus {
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

impl Dispatch<Manager, ()> for Focus {
    fn event(
        focus: &mut Self,
        manager: &Manager,
        event: manager::Event,
        _: &(),
        _: &Connection,
        q: &QueueHandle<Self>,
    ) {
        if let manager::Event::WindowWithUuid { uuid, .. } = event {
            manager.get_window_by_uuid(uuid, q, focus.apps.len());
            focus.apps.push(String::new());
        }
    }
}

impl Dispatch<Window, usize> for Focus {
    fn event(
        focus: &mut Self,
        _: &Window,
        event: window::Event,
        i: &usize,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            window::Event::AppIdChanged { app_id } => focus.apps[*i] = app_id,
            window::Event::StateChanged { flags } if flags & manager::State::Active as u32 != 0 => {
                focus.active = Some(*i)
            }
            window::Event::StateChanged { .. } | window::Event::Unmapped
                if focus.active == Some(*i) =>
            {
                focus.active = None
            }
            _ => (),
        }
    }
}

fn terminal(app: &str) -> bool {
    matches!(
        app.trim_end_matches(".desktop")
            .to_ascii_lowercase()
            .as_str(),
        "kitty"
            | "foot"
            | "footclient"
            | "alacritty"
            | "org.wezfurlong.wezterm"
            | "com.mitchellh.ghostty"
            | "org.gnome.console"
            | "org.kde.konsole"
            | "org.nakar.terminal"
            | "xterm"
            | "konsole"
            | "org.kde.yakuake"
            | "org.gnome.terminal"
            | "gnome-terminal-server"
            | "org.gnome.ptyxis"
            | "xfce4-terminal"
            | "tilix"
            | "com.gexperts.tilix"
    )
}

fn copy(text: &str) -> Result<()> {
    // wl-copy keeps the Wayland selection until another application replaces it.
    let mut child = Command::new("wl-copy")
        .args(["--type", "text/plain"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    let written = child.stdin.take().unwrap().write_all(text.as_bytes());
    ensure!(child.wait()?.success(), "wl-copy");
    Ok(written?)
}

fn paste(args: &[String]) -> Result<()> {
    ensure!(args.len() <= 1, "{}", "Usage: nakar paste [TEXT]");
    // Copy first: if there is nowhere to paste, the text is at least in the clipboard.
    if let Some(text) = args.first() {
        copy(text).context(t("Could not copy text to clipboard"))?;
    }
    let connection = Connection::connect_to_env().context(t("Couldn't connect to Wayland"))?;
    let (globals, mut queue) =
        registry_queue_init::<Focus>(&connection).context(t("Could not query KWin"))?;
    let q = queue.handle();
    let _manager: Manager = globals
        .bind(&q, 13..=18, ())
        .context(t("Could not query active window"))?;
    let keyboard: Keyboard = globals
        .bind(&q, 5..=5, ())
        .context(t("KWin does not allow sending keystrokes"))?;
    keyboard.authenticate("NakarOS".into(), t("Paste into active window").into());
    // Panel layers do not appear as windows. Wait only if they still have focus.
    let mut focus = Focus::default();
    let limit = Instant::now() + Duration::from_millis(1500);
    let mut expect = false;
    loop {
        queue
            .dispatch_pending(&mut focus)
            .context(t("Lost connection to KWin"))?;
        if focus.active.is_some() {
            break;
        }
        expect |= focus.apps.iter().any(|a| !a.is_empty());
        queue.flush().context(t("Lost connection to KWin"))?;
        let remaining = limit.saturating_duration_since(Instant::now());
        ensure!(!remaining.is_zero(), "{}", t("No active window"));
        // Read non-blocking: what arrives may not be for this queue.
        let Some(reading) = queue.prepare_read() else {
            continue;
        };
        let remaining = remaining
            .try_into()
            .context(t("Could not wait for window"))?;
        if poll(
            &mut [PollFd::new(&connection, PollFlags::IN)],
            Some(&remaining),
        )
        .context(t("Could not wait for KWin"))?
            != 0
        {
            match reading.read() {
                Err(WaylandError::Io(e)) if e.kind() == ErrorKind::WouldBlock => (),
                read => {
                    read.context(t("Lost connection to KWin"))?;
                }
            }
        }
    }
    let destination = focus.active.context(t("No active window"))?;
    // KWin announces the active window before giving it keyboard focus and does not notify when it finishes. If the panel
    // just closed, without this pause the key is sometimes lost.
    if expect {
        std::thread::sleep(Duration::from_millis(60));
    }
    queue
        .roundtrip(&mut focus)
        .context(t("Could not confirm active window"))?;
    ensure!(
        focus.active == Some(destination),
        "{}",
        t("Active window changed")
    );
    let app = &focus.apps[destination];
    // Left Ctrl, Left Shift, and V evdev codes in latam, es, and us.
    let keys: &[u32] = if terminal(app) {
        &[29, 42, 47]
    } else {
        &[29, 47]
    };
    for &key in keys {
        keyboard.keyboard_key(key, 1);
    }
    for &key in keys.iter().rev() {
        keyboard.keyboard_key(key, 0);
    }
    keyboard.destroy();
    queue
        .roundtrip(&mut focus)
        .context(t("Could not confirm keystrokes were sent"))?;
    Ok(())
}

pub fn main(args: &[String]) -> i32 {
    match paste(args) {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("{error}");
            1
        }
    }
}

#[test]
fn families() {
    for app in [
        "XTerm",
        "Alacritty",
        "org.kde.konsole.desktop",
        "org.nakar.terminal",
        "org.gnome.Console",
        "footclient",
    ] {
        assert!(terminal(app));
    }
    assert!(!terminal("org.kde.kate"));
}

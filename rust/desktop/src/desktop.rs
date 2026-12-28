//! `nakar desktop`: with no args, starts it; with a command, sends it to the running instance (used by keyboard shortcuts).
use anyhow::{Context, Result, bail, ensure};
use std::{
    env,
    os::unix::process::CommandExt,
    path::PathBuf,
    process::Command,
    thread::sleep,
    time::{Duration, Instant},
};

/// What can be requested and who handles it inside the desktop.
const ORDERS: &[(&str, &[&str])] = &[
    ("start", &["launcher", "toggle"]),
    ("control", &["panel", "open", "control"]),
    ("mixer", &["panel", "page", "control", "sound"]),
    ("today", &["panel", "open", "today"]),
    ("clipboard", &["panel", "open", "clipboard"]),
    ("emojis-panel", &["panel", "open", "emojis"]),
    ("capture", &["orders", "run", "shotArea"]),
    ("read-text", &["orders", "run", "shotText"]),
    ("session", &["panel", "open", "session"]),
    ("project", &["panel", "project"]),
    ("console", &["panel", "terminal"]),
    ("area", &["orders", "run", "shotArea"]),
    ("screen", &["orders", "run", "shotScreen"]),
    ("window", &["orders", "run", "shotWindow"]),
    ("record-area", &["orders", "run", "recordArea"]),
    ("lock", &["orders", "run", "lock"]),
    ("windows", &["overview", "toggle"]),
    ("switch", &["switcher", "nextAlt"]),
    ("switch-back", &["switcher", "prevAlt"]),
    ("mode", &["orders", "run", "mode"]),
    ("quiet", &["orders", "run", "quiet"]),
    ("volume-up", &["orders", "run", "volumeUp"]),
    ("volume-down", &["orders", "run", "volumeDown"]),
    ("mute", &["orders", "run", "mute"]),
    ("microphone", &["orders", "run", "mic"]),
    ("brightness-up", &["orders", "run", "brighter"]),
    ("brightness-down", &["orders", "run", "dimmer"]),
    ("place-widgets", &["widgets", "edit", ""]),
    ("nako", &["mascot", "call"]),
    ("letter", &["mascot", "letter"]),
    ("tour", &["tour", "start"]),
    ("moment", &["moments", "preview"]),
    ("listen", &["mascot", "hear"]),
    ("sky", &["sky", "refresh"]),
    ("voice-ready", &["mascot", "refresh"]),
    ("play", &["orders", "run", "play"]),
    ("next", &["orders", "run", "next"]),
    ("previous", &["orders", "run", "previous"]),
];

/// The screen works: starting with the powerful card went well (`nakar session graphics`).
fn arrived() {
    let state = env::var_os("XDG_STATE_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/state")));
    if let Some(state) = state {
        let _ = std::fs::remove_file(state.join(nakar_machine::graphics::TRYING));
    }
}

pub fn desktop(args: &[String]) -> Result<()> {
    // Direct subcommands that talk to KWin and do not need Quickshell IPC.
    if let Some((first, rest)) = args.split_first() {
        match first.as_str() {
            "thumbnails" => return super::screenshot2::thumbnails(rest),
            "edge" => return super::screenshot2::edge(rest),
            "desktops" => return super::desktops::order(rest),
            // Alone, chooses an area (Print Screen); with anything after it, takes the screenshot
            "capture" if !rest.is_empty() => return super::capture::order(rest),
            "console" if !rest.is_empty() => return super::console::order(rest),
            "notice" => return super::notice(rest),
            "terminal-look" => return super::terminal_look::order(),
            "projection" => return super::projection::order(rest),
            "emojis" => return super::emojis::order(rest),
            "themes" => return super::themes::order(rest),
            "widgets" => return super::widgets::order(rest),
            "gallery" => return super::gallery::order(rest),
            "social" => return super::social::order(rest),
            "login-face" => return super::face::order(rest),
            "saver" => return saver(rest),
            "lock-look" => return super::themes::lock_look(),
            "ready" => return ready(),
            _ => {}
        }
    }
    let data = super::data()?;
    let shell = data.join("base/shell.qml");
    ensure!(
        shell.is_file(),
        "{}",
        nakar_language::tr!("The desktop is missing from {path}", path = data.display())
    );
    let mut order = Command::new("quickshell");
    let Some((which, phrase)) = args.split_first() else {
        let mut modules = data.join("components").into_os_string();
        if let Some(others) = env::var_os("QML2_IMPORT_PATH").filter(|v| !v.is_empty()) {
            modules.push(":");
            modules.push(others);
        }
        nakar_language::turnon(&mut order);
        super::lean::lean(&mut order);
        super::themes::make_folders();
        arrived();
        let bin = env::var_os("NAKAR_BIN").map_or_else(env::current_exe, |b| Ok(b.into()))?;
        return Err(order
            .arg("-p")
            .arg(shell)
            .env("QML2_IMPORT_PATH", modules)
            .env("NAKAR_BIN", bin)
            .env("NAKAR_DATA", data)
            .exec())
        .context(nakar_language::t("Couldn't start the desktop"));
    };
    ensure!(
        phrase.is_empty() || matches!(which.as_str(), "nako" | "letter" | "moment"),
        "Usage: nakar desktop [COMMAND]"
    );
    let Some((_, call)) = ORDERS.iter().find(|(n, _)| n == which) else {
        let all: Vec<_> = ORDERS.iter().map(|o| o.0).collect();
        bail!(
            "{}",
            nakar_language::tr!(
                "There is no {name} command. Available: {all}",
                name = which,
                all = all.join(", ")
            )
        )
    };
    order.args(["ipc", "-p"]).arg(shell).arg("call");
    if which == "tour" {
        return know(order.args(*call));
    }
    // `nakar nako PHRASE`: ask him directly
    let phrase = phrase.join(" ");
    if which == "letter" {
        // a `.bottle` file, with its full path: the desktop is not in this folder
        let a = std::path::absolute(phrase.strip_prefix("file://").unwrap_or(&phrase))?;
        order.args(*call).arg(a);
    } else if which == "moment" {
        order.args(*call).arg(phrase.trim());
    } else if which == "nako" && !phrase.trim().is_empty() {
        order.args(["mascot", "ask", phrase.trim()]);
    } else {
        order.args(*call);
    }
    Err(order.exec()).context(nakar_language::t("Desktop is not responding"))
}

/// Asks the running desktop for something and brings what it says.
pub(super) fn call(what: &[&str]) -> Result<String> {
    let said = Command::new("quickshell")
        .args(["ipc", "-p"])
        .arg(super::data()?.join("base/shell.qml"))
        .arg("call")
        .args(what)
        .output()
        .context(nakar_language::t("Desktop is not responding"))?;
    ensure!(
        said.status.success(),
        nakar_language::t("Desktop is not responding")
    );
    Ok(String::from_utf8_lossy(&said.stdout).trim().to_string())
}

/// What the theme shows while nobody is there: how it is set, after changing it if asked.
fn saver(args: &[String]) -> Result<()> {
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        [] => {}
        ["set", change] => {
            let v: serde_json::Value = serde_json::from_str(change)?;
            ensure!(v.is_object(), "Usage: nakar desktop saver set {{…}}");
            call(&["saver", "set", &v.to_string()])?;
        }
        ["choose", id] if super::creator::id_valid(id) => {
            ensure!(
                call(&["saver", "choose", id])? == "true",
                nakar_language::t("The theme does not have that screensaver")
            );
        }
        ["try"] => {
            call(&["saver", "start"])?;
        }
        _ => bail!("Usage: nakar desktop saver [set JSON|choose ID|try]"),
    }
    println!("{}", call(&["saver", "status"])?);
    Ok(())
}

/// Waits for the desktop to be on screen: a window opened earlier would not know yet where the bar and the dock are.
fn ready() -> Result<()> {
    let shell = super::data()?.join("base/shell.qml");
    let limit = Instant::now() + Duration::from_secs(20);
    while Instant::now() < limit {
        let said = Command::new("quickshell")
            .args(["ipc", "-p"])
            .arg(&shell)
            .args(["call", "windows", "list"])
            .output();
        if said.is_ok_and(|o| o.status.success()) {
            return Ok(());
        }
        sleep(Duration::from_millis(200));
    }
    bail!("{}", nakar_language::t("Desktop is not responding"))
}

/// The desktop introduction. On first login it may not be ready yet: wait for it.
/// If the theme does not want it, or the desktop does not reply, the welcome window covers the same thing.
fn know(order: &mut Command) -> Result<()> {
    let limit = Instant::now() + Duration::from_secs(12);
    while Instant::now() < limit {
        let said = order
            .output()
            .context(nakar_language::t("Desktop is not responding"))?;
        match String::from_utf8_lossy(&said.stdout).trim() {
            "ok" => return Ok(()),
            "no" => break,
            _ => sleep(Duration::from_millis(400)),
        }
    }
    let bin = env::var_os("NAKAR_BIN").map_or_else(env::current_exe, |b| Ok(b.into()))?;
    Err(Command::new(bin).args(["app", "welcome"]).exec())
        .context(nakar_language::t("Couldn't open the welcome window"))
}

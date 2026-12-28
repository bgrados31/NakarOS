//! NakarOS Settings engine (`nakar settings`).
//! Supports one-shot commands (`nakar settings AREA [ACTION]`) and live mode (`listen` or no arguments)
//! with slow requests on separate threads, cancellation by `id`, live D-Bus signals, and ordered writes.
mod accessibility;
mod account;
mod appearance;
mod apps;
mod bluetooth;
mod config;
mod desktop;
mod frame;
mod hour;
mod input;
mod keys;
mod machine;
pub use machine::sensor;
mod mascot;
mod network;
mod notifications;
mod pointer;
mod power;
mod printers;
mod privacy;
mod qr;
mod screens;
pub mod shortcuts;
mod sound;
mod system;
mod windows;

use anyhow::{Context, Result, bail, ensure};
use nakar_language::t;
use serde_json::{Value as V, json};
use std::{
    collections::HashMap,
    env, fs,
    io::{self, IsTerminal, Write},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread,
};
use zbus::blocking::{Connection, MessageIterator};

#[derive(Debug)]
pub(crate) struct Failure(pub &'static str, pub String);
impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.1)
    }
}
impl std::error::Error for Failure {}

pub(crate) fn failure(code: &'static str, msg: impl Into<String>) -> anyhow::Error {
    Failure(code, msg.into()).into()
}

/// Every keyboard there is, with its variants. The installer offers them too.
pub fn layouts() -> Vec<V> {
    input::layouts_available()
}

static OUT_LOCK: Mutex<()> = Mutex::new(());

pub(crate) fn emit(v: V) -> Result<()> {
    let _g = OUT_LOCK.lock().unwrap();
    let mut out = io::stdout().lock();
    serde_json::to_writer(&mut out, &v)?;
    out.write_all(b"\n")?;
    out.flush()?;
    Ok(())
}

fn show_all(session: Option<&Connection>, system: Option<&Connection>) -> Result<V> {
    Ok(json!({
        "ok": true,
        "screens": screens::read(session).unwrap_or_else(|_| json!({"present": false, "outputs": []})),
        "input": input::read(session).unwrap_or_else(|_| json!({})),
        "shortcuts": shortcuts::read().unwrap_or_else(|_| json!({"groups": []})),
        "apps": apps::read().unwrap_or_else(|_| json!({})),
        "datetime": hour::datetime_read(system).unwrap_or_else(|_| json!({})),
        "language": hour::language_read().unwrap_or_else(|_| json!({})),
        "machine": machine::read().unwrap_or_else(|_| json!({})),
        "power": power::read(system).unwrap_or_else(|_| json!({})),
        "account": account::read(system).unwrap_or_else(|_| json!({})),
    }))
}

fn ok_wrap(res: Result<V>) -> Result<V> {
    let mut d = res?;
    d["ok"] = json!(true);
    Ok(d)
}

fn dispatch(
    area: &str,
    action: &str,
    opt: &V,
    session: Option<&Connection>,
    system: Option<&Connection>,
    cancel: &Arc<AtomicBool>,
    req_id: Option<&V>,
) -> Result<V> {
    match (area, action) {
        ("show", "") | ("all", "show") => show_all(session, system),
        ("startup", "" | "show" | "read" | "summary") => machine::summary_startup(session, system),

        // 1. Red
        ("network", "" | "show" | "read") => ok_wrap(network::read(system)),
        ("network", "wifi_activate") => network::wifi_activate(opt, system),
        ("network", "wifi_scan") => network::wifi_scan(system),
        ("network", "wifi_connect") => network::wifi_connect(opt, system),
        ("network", "wifi_disconnect") => network::wifi_disconnect(system),
        ("network", "wifi_forget") => network::wifi_forget(opt, system),
        ("network", "wifi_options") => network::wifi_options(opt, system),
        ("network", "qr") => network::wifi_qr(opt, system),
        ("network", "dns") => network::dns_apply(opt, system),
        ("network", "proxy") => network::proxy_apply(opt, system),
        ("network", "airplane") => network::airplane(opt, system),
        ("network", "vpn_import") => network::vpn_import(opt, system),
        ("network", "vpn_connect") => network::vpn_connect(opt, system),
        ("network", "vpn_forget") => network::vpn_forget(opt, system),
        ("network", "diagnostic") => network::diagnostic(system),
        ("network", "restore") => network::restore(system),

        // 2. Bluetooth
        ("bluetooth", "" | "show" | "read") => ok_wrap(bluetooth::read(system)),
        ("bluetooth", "activate") => bluetooth::activate(opt, system),
        ("bluetooth", "visible") => bluetooth::visible(opt, system),
        ("bluetooth", "search") => bluetooth::search(opt, system),
        ("bluetooth", "connect") => bluetooth::connect(opt, system),
        ("bluetooth", "disconnect") => bluetooth::disconnect(opt, system),
        ("bluetooth", "forget") => bluetooth::forget(opt, system),
        ("bluetooth", "restore") => bluetooth::restore(system),

        // 3. Displays
        ("screens", "" | "show" | "read") => ok_wrap(screens::read(session).map(|mut r| {
            r["gpu"] = system::graphics_info(system);
            r
        })),
        ("screens", "apply") => screens::apply(opt, session),
        ("screens", "confirm") => screens::confirm(),
        ("screens", "undo") => screens::undo(session),
        ("screens", "lighting") => screens::lighting_apply(opt, session),
        ("screens", "lighting_preview") => screens::lighting_preview(opt, session),
        ("screens", "brightness") => screens::brightness_apply(opt, system),
        ("screens", "restore") => screens::restore(session),

        // 4. Sound
        ("sound", "" | "show" | "read") => ok_wrap(sound::read()),
        ("sound", "output") => sound::output(opt),
        ("sound", "input") => sound::input(opt),
        ("sound", "app") => sound::app(opt),
        ("sound", "options") => sound::options(opt),
        ("sound", "test_speaker") => sound::test_speaker(opt),
        ("sound", "test_micro") => sound::test_micro(),
        ("sound", "listen") => sound::listen(cancel, req_id),
        ("sound", "follow") => sound::follow(cancel, req_id),
        ("sound", "restore") => sound::restore(),

        // 5. Appearance
        ("appearance", "" | "show" | "read") => ok_wrap(appearance::read()),
        ("appearance", "apply") => appearance::apply(opt, session),
        ("appearance", "restore") => appearance::restore(session),

        // 6. Desktop and bar
        ("desktop", "" | "show" | "read") => ok_wrap(desktop::read()),
        ("desktop", "apply") => desktop::apply(opt),
        ("desktop", "restore") => desktop::restore(),

        // 7. Windows and desktops
        ("windows", "" | "show" | "read") => ok_wrap(windows::read()),
        ("windows", "apply") => windows::apply(opt, session),
        ("windows", "restore") => windows::restore(session),

        // 8. Notifications
        ("notifications", "" | "show" | "read") => ok_wrap(notifications::read()),
        ("notifications", "apply") => notifications::apply(opt),
        ("notifications", "restore") => notifications::restore(),

        // 8b. Mascot (Nako)
        ("mascot", "" | "show" | "read") => ok_wrap(mascot::read()),
        ("mascot", "apply") => mascot::apply(opt),
        ("mascot", "restore") => mascot::restore(),

        // 8c. The shape of windows, set by the theme
        ("frame", "" | "apply") => frame::put(opt, session),
        // and the pointer it brings
        ("theme-cursor", "" | "apply") => pointer::put(opt, session),

        // 9. Mouse, touchpad, keyboard, touch, and tablet
        ("input", "" | "show" | "read") => ok_wrap(input::read(session)),
        ("input", "apply") => input::apply(opt, session),
        ("input", "restore") => input::restore(session),

        // 10. Shortcuts
        ("shortcuts", "" | "show" | "read") => ok_wrap(shortcuts::read()),
        ("shortcuts", "change") => shortcuts::change(opt, session),
        ("shortcuts", "remove") => shortcuts::remove(opt, session),
        ("shortcuts", "restore") => shortcuts::restore(opt, session),
        ("shortcuts", "create") => shortcuts::create(opt, session),
        ("shortcuts", "delete") => shortcuts::delete(opt, session),

        // 11. Applications
        ("apps", "" | "show" | "read") => ok_wrap(apps::read()),
        ("apps", "defaults") => {
            if opt.get("class").is_some() {
                apps::defaults_apply(opt)
            } else {
                ok_wrap(apps::defaults_read())
            }
        }
        ("apps", "open-with") => ok_wrap(apps::open_with(opt)),
        ("apps", "startup") => apps::action_startup(opt),
        ("apps", "permissions") => {
            if opt.get("key").is_some() || opt["reset"] == true {
                apps::permissions_apply(opt)
            } else {
                apps::permissions_read(opt)
            }
        }
        ("apps", "remove") => apps::remove(opt),
        ("apps", "restore") => apps::restore(),

        // 12. Battery and power
        ("power", "" | "show" | "read") => ok_wrap(power::read(system)),
        ("power", "apply") => power::apply(opt, session, system),
        ("power", "restore") => power::restore(session, system),

        // 13. Storage and disks
        ("space", "" | "show" | "read") => {
            let mut r = machine::space_show(cancel, true, req_id)?;
            r["drives"] = json!(machine::disks_health(system));
            Ok(r)
        }
        ("space", "clean") => machine::space_clean(opt),

        // 14. Printers (CUPS)
        ("printers", "" | "show" | "read") => ok_wrap(printers::read()),
        ("printers", "start") => printers::start_service(system),
        ("printers", "default") => printers::default(opt),
        ("printers", "pause") => printers::pause(opt),
        ("printers", "probe") => printers::probe(opt),
        ("printers", "add") => printers::add(opt),
        ("printers", "remove") => printers::remove(opt),
        ("printers", "cancel_job") => printers::cancel_job(opt),

        // 15. Date, time, language, and region
        ("datetime", "" | "show" | "read") => ok_wrap(hour::datetime_read(system)),
        ("datetime", "apply") => hour::datetime_apply(opt, system),
        ("datetime", "restore") => hour::restore(system),
        ("language", "" | "show" | "read") => ok_wrap(hour::language_read()),
        ("language", "apply") => hour::language_apply(opt),

        // 16. Accounts
        ("account", "" | "show" | "read") => ok_wrap(account::read(system)),
        ("account", "apply") => account::apply(opt, system),
        ("account", "password") => account::change_password(opt, system),
        ("account", "fingerprint_register") => account::fingerprint_register(opt, system, cancel),
        ("account", "fingerprint_delete") => account::fingerprint_delete(opt, system),
        ("account", "finger") => Ok(account::finger(system)),
        ("account", "user_create") => account::user_create(opt, system),
        ("account", "user_remove") => account::user_remove(opt, system),

        // 17. Privacy
        ("privacy", "" | "show" | "read") => ok_wrap(privacy::read(session, system)),
        ("privacy", "apply") => privacy::apply(opt, session, system),
        ("privacy", "clean_recent") => privacy::clean_recent(session, system),
        ("privacy", "restore") => privacy::restore(session, system),

        // 18. Accesibilidad
        ("accessibility", "" | "show" | "read") => ok_wrap(accessibility::read()),
        ("accessibility", "apply") => accessibility::apply(opt, session),
        ("accessibility", "restore") => accessibility::restore(session),

        // 19. Updates and system versions
        ("system", "" | "show" | "read") => ok_wrap(system::read(system)),
        ("system", "diff") => system::diff(opt),
        ("system", "look") => system::look(system),
        ("system", "update") => system::update(system),
        ("system", "back") => system::back(opt, system),
        ("system", "clean") => system::clean(system),
        ("system", "create") => system::create(opt, system),
        ("system", "graphics") => system::graphics(opt, system),
        ("system", "restart") => system::restart(opt, system),

        // 20. About and Diagnostics
        ("machine", "" | "show" | "read") => ok_wrap(machine::read()),
        ("machine", "rename") => machine::rename(opt, system),
        ("diagnostic", "" | "show" | "read") => machine::diagnostic_show(session, system),

        _ => bail!(failure(
            "input",
            nakar_language::tr!("Unknown command: {op}", op = format!("{area} {action}"))
        )),
    }
}

fn pack_response(res: Result<V>, id: Option<V>) -> V {
    let mut resp = match res {
        Ok(data) => {
            if data.get("ok") == Some(&json!(false)) {
                data
            } else {
                json!({"ok": true, "data": data})
            }
        }
        Err(e) => {
            let (code, msg) = if let Some(f) = e.downcast_ref::<Failure>() {
                (f.0, f.1.clone())
            } else {
                ("error", e.to_string())
            };
            json!({"ok": false, "error": msg, "code": code})
        }
    };
    if let Some(id_v) = id {
        resp["id"] = id_v;
    }
    resp
}

fn subscribe_signals(session: Option<&Connection>, system: Option<&Connection>) {
    system::watch_state(system.cloned());
    if let Some(bus) = session {
        let b2 = bus.clone();
        if let Ok(stream) = MessageIterator::for_match_rule(
            "type='signal',path='/org/kde/KWin/NightLight',member='PropertiesChanged'",
            bus,
            Some(64),
        ) {
            thread::spawn(move || {
                for _ in stream.flatten() {
                    if let Ok(data) = screens::read(Some(&b2)) {
                        let _ = emit(json!({"event": "screens", "data": data}));
                    }
                }
            });
        }
    }
    if let Some(bus) = system {
        for (rule, event_name) in [
            (
                "type='signal',path='/org/freedesktop/UPower/PowerProfiles',member='PropertiesChanged'",
                "power",
            ),
            (
                "type='signal',interface='org.freedesktop.NetworkManager',member='StateChanged'",
                "network",
            ),
            (
                "type='signal',path='/org/freedesktop/NetworkManager',member='PropertiesChanged'",
                "network",
            ),
            (
                "type='signal',sender='org.bluez',member='PropertiesChanged'",
                "bluetooth",
            ),
            (
                "type='signal',sender='org.bluez',member='InterfacesAdded'",
                "bluetooth",
            ),
            (
                "type='signal',sender='org.bluez',member='InterfacesRemoved'",
                "bluetooth",
            ),
        ] {
            let b2 = bus.clone();
            if let Ok(stream) = MessageIterator::for_match_rule(rule, bus, Some(64)) {
                thread::spawn(move || {
                    for _ in stream.flatten() {
                        let res = match event_name {
                            "power" => power::read(Some(&b2)),
                            "network" => network::read(Some(&b2)),
                            "bluetooth" => bluetooth::read(Some(&b2)),
                            _ => continue,
                        };
                        if let Ok(data) = res {
                            let _ = emit(json!({"event": event_name, "data": data}));
                        }
                    }
                });
            }
        }
    }
}

fn live_mode(session: Option<Connection>, system: Option<Connection>) -> i32 {
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_IGN);
        libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM);
    }

    subscribe_signals(session.as_ref(), system.as_ref());

    // Map of cancellations by id for concurrent slow requests.
    let cancels: Arc<Mutex<HashMap<String, Arc<AtomicBool>>>> =
        Arc::new(Mutex::new(HashMap::new()));

    for line in io::stdin().lines().map_while(io::Result::ok) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Ok(req) = serde_json::from_str::<V>(trimmed) else {
            let _ = emit(json!({"ok": false, "error": t("Invalid JSON"), "code": "input"}));
            continue;
        };

        if req["cancel"] == true {
            let g = cancels.lock().unwrap();
            if let Some(id_v) = req.get("id") {
                if let Some(flag) = g.get(&id_v.to_string()) {
                    flag.store(true, Ordering::Relaxed);
                }
            } else {
                for flag in g.values() {
                    flag.store(true, Ordering::Relaxed);
                }
            }
            continue;
        }

        // An order about something that has its own `id` (a speaker, an app) brings its number in `request`
        let id = req.get("request").or_else(|| req.get("id")).cloned();
        let complete_action = req["do"].as_str().unwrap_or("").to_string();
        let (area, action) = complete_action
            .split_once('.')
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .unwrap_or((complete_action, String::new()));

        let is_slow = matches!(
            (area.as_str(), action.as_str()),
            ("space", "" | "show" | "read")
                | ("network", "diagnostic")
                | ("system", "diff")
                | ("diagnostic", "" | "show" | "read")
                | ("sound", "test_speaker" | "test_micro" | "listen" | "follow")
                // They wait for something out there: meanwhile, the rest of Settings has to answer
                | ("bluetooth", "connect" | "disconnect" | "forget")
                | ("network", "wifi_connect" | "wifi_scan" | "vpn_connect")
                // and these, for a password
                | (
                    "account",
                    "apply" | "password" | "fingerprint_register" | "fingerprint_delete" | "user_create" | "user_remove"
                )
                | ("datetime", "apply")
                | ("machine", "rename")
        );
        if is_slow {
            let flag = Arc::new(AtomicBool::new(false));
            let key = id.as_ref().map(ToString::to_string);
            if let Some(ref k) = key {
                cancels.lock().unwrap().insert(k.clone(), flag.clone());
            }
            let cancels_ref = cancels.clone();
            let sess = session.clone();
            let sys = system.clone();
            thread::spawn(move || {
                let res = dispatch(
                    &area,
                    &action,
                    &req,
                    sess.as_ref(),
                    sys.as_ref(),
                    &flag,
                    id.as_ref(),
                );
                if let Some(ref k) = key {
                    cancels_ref.lock().unwrap().remove(k);
                }
                let _ = emit(pack_response(res, id));
            });
        } else {
            // Strict ordering of fast writes and reads.
            let dummy = Arc::new(AtomicBool::new(false));
            let res = dispatch(
                &area,
                &action,
                &req,
                session.as_ref(),
                system.as_ref(),
                &dummy,
                id.as_ref(),
            );
            if emit(pack_response(res, id)).is_err() {
                break;
            }
        }
    }
    0
}

/// Reads the session autostart applications (shared with Activity).
pub fn autostart_read() -> Result<V> {
    apps::startup_read()
}

/// Enables, disables, adds, or removes an autostart entry (shared with Activity).
pub fn autostart_action(opt: &V) -> Result<V> {
    apps::action_startup(opt)
}

/// Every radio off, or as they were before.
/// Before signing in (`nakar session prepare`).
pub fn prepare() -> Result<()> {
    power::prepare()
}

pub fn airplane(on: bool, system: &Connection) -> Result<()> {
    network::airplane(&json!({"enabled": on}), Some(system)).map(|_| ())
}

pub fn main(args: &[String]) -> i32 {
    let area = args.first().map_or("", String::as_str);
    let action = args.get(1).map_or("", String::as_str);

    if area == "screens" && action == "_wait-revert" {
        let token = args.get(2).map_or("", String::as_str);
        let secs = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(15);
        let _ = screens::wait_revert(token, secs);
        return 0;
    }
    if area == "screens" && action == "_recover" {
        screens::recover();
        return 0;
    }

    let session = Connection::session().ok();
    let system = Connection::system().ok();

    if area.is_empty() || area == "listen" {
        return live_mode(session, system);
    }

    let cancel = Arc::new(AtomicBool::new(false));
    // The options come after the action, or on its input. They used to be read only there, and what came after was ignored without a word:
    // the installer said it had changed the keyboard and it had not
    let mut first = args.get(2).cloned().unwrap_or_default();
    let opt: V = if first.is_empty() && io::stdin().is_terminal() {
        json!({})
    } else if !first.is_empty() || io::stdin().read_line(&mut first).unwrap_or(0) > 0 {
        match serde_json::from_str(&first).context(t("Invalid options")) {
            Ok(v) => v,
            Err(e) => {
                let _ = emit(json!({"error": e.to_string(), "code": "input"}));
                return 2;
            }
        }
    } else {
        json!({})
    };

    if area == "space" && !io::stdin().is_terminal() {
        let c = cancel.clone();
        thread::spawn(move || {
            for l in io::stdin().lines().map_while(io::Result::ok) {
                if let Ok(v) = serde_json::from_str::<V>(&l)
                    && (v["cancel"] == true || v == "cancel")
                {
                    c.store(true, Ordering::Relaxed);
                    break;
                }
            }
        });
    }

    let res = dispatch(
        area,
        action,
        &opt,
        session.as_ref(),
        system.as_ref(),
        &cancel,
        None,
    );
    match res {
        Ok(v) => {
            let code = if v.get("ok") == Some(&json!(false)) {
                1
            } else {
                0
            };
            let _ = emit(v);
            code
        }
        Err(e) => {
            let (code, msg) = if let Some(f) = e.downcast_ref::<Failure>() {
                (f.0, f.1.clone())
            } else {
                ("error", e.to_string())
            };
            let _ = emit(json!({"error": msg, "code": code}));
            1
        }
    }
}

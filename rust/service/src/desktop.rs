use super::*;
use inotify::{Inotify, WatchMask};
use std::process::Command;
use zbus::zvariant::OwnedFd;

const KWIN: &str = "org.kde.KWin";
const NIGHT: &str = "/org/kde/KWin/NightLight";
const LOGIN1: &str = "org.freedesktop.login1";
const LOGIN1_PATH: &str = "/org/freedesktop/login1";
const LOGIN1_MGR: &str = "org.freedesktop.login1.Manager";
const SCREENSAVER: &str = "org.freedesktop.ScreenSaver";
const NOTIFS: &str = "org.freedesktop.Notifications";

fn setting(file: &str, group: &str, key: &str) -> Option<String> {
    let o = Command::new("kreadconfig6")
        .args(["--file", file, "--group", group, "--key", key])
        .output()
        .ok()?;
    let s = String::from_utf8(o.stdout).ok()?.trim().to_owned();
    (!s.is_empty()).then_some(s)
}

/// The hours someone chose in Settings, if night light follows them.
fn hours() -> Option<(String, String)> {
    if setting("kwinrc", "NightColor", "Mode").as_deref() == Some("Constant")
        || setting("knighttimerc", "General", "Source").as_deref() != Some("Times")
    {
        return None;
    }
    let hour = |key, default: &str| {
        setting("knighttimerc", "Times", key)
            .and_then(|s| s.get(..5).map(str::to_owned))
            .unwrap_or_else(|| default.into())
    };
    Some((hour("SunsetStart", "18:00"), hour("SunriseStart", "06:00")))
}

fn light(bus: &Connection) -> Result<Json> {
    let p = Proxy::new(bus, KWIN, NIGHT, "org.kde.KWin.NightLight")?;
    // The one that was chosen: what KWin says is the one of this moment, so by day it is none
    let temperature = setting("kwinrc", "NightColor", "NightTemperature")
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(4500);
    let (from, to) = hours().unwrap_or_default();
    Ok(
        json!({"present":p.get_property::<bool>("available")?,"on":p.get_property::<bool>("enabled")?,"temperature":temperature,"from":from,"to":to}),
    )
}

fn refresh_light(bus: &Connection, t: &Topic) {
    t.publish(light(bus).unwrap_or(json!({"present":false,"on":false,"temperature":4500})))
}

fn has_owner(bus: Option<&Connection>, name: &str) -> bool {
    let Some(bus) = bus else { return false };
    Proxy::new(
        bus,
        "org.freedesktop.DBus",
        "/org/freedesktop/DBus",
        "org.freedesktop.DBus",
    )
    .and_then(|p| p.call::<_, _, bool>("NameHasOwner", &(name,)))
    .unwrap_or(false)
}

fn can_power(bus: Option<&Connection>, method: &str) -> bool {
    let Some(bus) = bus else { return false };
    Proxy::new(bus, LOGIN1, LOGIN1_PATH, LOGIN1_MGR)
        .and_then(|p| p.call::<_, _, String>(method, &()))
        .is_ok_and(|s| matches!(s.as_str(), "yes" | "challenge"))
}

fn refresh_session(session: Option<&Connection>, system: Option<&Connection>, t: &Topic) {
    t.publish(json!({
        "suspend": can_power(system, "CanSuspend"),
        "hibernate": can_power(system, "CanHibernate"),
        "lock": has_owner(session, SCREENSAVER),
    }));
}

fn map_dbus_error(e: zbus::Error) -> Box<dyn std::error::Error> {
    let msg = match &e {
        zbus::Error::MethodError(name, detail, _) => {
            let n = name.as_str();
            if n.contains("AccessDenied") || n.contains("InteractiveAuthorizationRequired") {
                nakar_language::t("Permission denied by the system").to_string()
            } else if n.contains("NotSupported") {
                nakar_language::t("Operation not supported on this device").to_string()
            } else if n.contains("OperationInProgress") {
                nakar_language::t("A power operation is already in progress").to_string()
            } else if n.contains("ServiceUnknown") || n.contains("NameHasNoOwner") {
                nakar_language::t("Session service is unavailable").to_string()
            } else if let Some(d) = detail.as_deref().filter(|s| !s.is_empty()) {
                d.to_string()
            } else {
                nakar_language::tr!("System error ({n})", n = n)
            }
        }
        _ => nakar_language::t("Session service is unavailable").to_string(),
    };
    UserError(msg).into()
}

pub(super) struct State {
    session: Option<Connection>,
    system: Option<Connection>,
    path: PathBuf,
    flag_keep_awake: bool,
    manual_awake: bool,
    screen_cookie: Option<u32>,
    dnd_cookie: Option<u32>,
    sleep_fd: Option<OwnedFd>,
    awake_topic: Topic,
    session_topic: Topic,
}

impl State {
    fn sync_awake(&mut self) {
        let want = self.flag_keep_awake || self.manual_awake;
        if want {
            if self.screen_cookie.is_none()
                && let Some(bus) = &self.session
                && let Ok(p) = Proxy::new(bus, SCREENSAVER, "/ScreenSaver", SCREENSAVER)
            {
                self.screen_cookie = p
                    .call("Inhibit", &("NakarOS", nakar_language::t("Keep awake")))
                    .ok();
            }
            if self.sleep_fd.is_none()
                && let Some(bus) = &self.system
                && let Ok(p) = Proxy::new(bus, LOGIN1, LOGIN1_PATH, LOGIN1_MGR)
            {
                self.sleep_fd = p
                    .call(
                        "Inhibit",
                        &(
                            "sleep:idle",
                            "NakarOS",
                            nakar_language::t("Keep awake"),
                            "block",
                        ),
                    )
                    .ok();
            }
        } else {
            if let Some(id) = self.screen_cookie.take()
                && let Some(bus) = &self.session
                && let Ok(p) = Proxy::new(bus, SCREENSAVER, "/ScreenSaver", SCREENSAVER)
            {
                let _ = p.call::<_, _, ()>("UnInhibit", &(id,));
            }
            self.sleep_fd = None;
        }
        self.publish_awake();
    }

    fn publish_awake(&self) {
        let present = has_owner(self.session.as_ref(), SCREENSAVER)
            || has_owner(self.system.as_ref(), LOGIN1);
        let on = (self.flag_keep_awake || self.manual_awake)
            && (self.screen_cookie.is_some() || self.sleep_fd.is_some());
        self.awake_topic
            .publish(json!({"present": present, "on": on}));
    }

    fn apply_flags(&mut self) {
        let v: Json = match fs::read(&self.path) {
            Ok(data) => match serde_json::from_slice(&data) {
                Ok(v) => v,
                Err(_) => return,
            },
            Err(e) if e.kind() == io::ErrorKind::NotFound => json!({}),
            _ => return,
        };
        self.flag_keep_awake = v["keepAwake"] == true;
        self.sync_awake();
        if let Some(bus) = &self.session
            && let Ok(p) = Proxy::new(bus, NOTIFS, "/org/freedesktop/Notifications", NOTIFS)
        {
            match (v["dnd"] == true, self.dnd_cookie) {
                (true, None) => {
                    self.dnd_cookie = p
                        .call(
                            "Inhibit",
                            &(
                                "NakarOS",
                                nakar_language::t("Do not disturb"),
                                std::collections::HashMap::<String, zbus::zvariant::Value>::new(),
                            ),
                        )
                        .ok();
                }
                (false, Some(id)) if p.call::<_, _, ()>("UnInhibit", &(id,)).is_ok() => {
                    self.dnd_cookie = None;
                }
                _ => (),
            }
        }
    }

    pub(super) fn is_awake(&self) -> bool {
        self.flag_keep_awake || self.manual_awake
    }

    pub(super) fn set_awake(&mut self, a: &Json) -> Result<()> {
        let on = a
            .get("on")
            .and_then(Json::as_bool)
            .ok_or_else(|| UserError(nakar_language::t("Invalid state").into()))?;
        self.manual_awake = on;
        self.sync_awake();
        if on && self.screen_cookie.is_none() && self.sleep_fd.is_none() {
            self.manual_awake = false;
            self.publish_awake();
            return Err(UserError(nakar_language::t("Couldn't prevent sleep").into()).into());
        }
        Ok(())
    }
}

pub(super) fn call(
    session: Option<&Connection>,
    system: Option<&Connection>,
    state: &Arc<Mutex<State>>,
    name: &str,
    a: &Json,
    light_topic: &Topic,
) -> Result<()> {
    match name {
        "nightlight.toggle" | "nightlight.set" => {
            let bus = session
                .ok_or_else(|| UserError(nakar_language::t("Session unavailable").into()))?;
            let st = light(bus)?;
            let on = if name.ends_with("toggle") {
                st["on"] != true
            } else {
                a["on"].as_bool().ok_or("state")?
            };
            let temp = a
                .get("temperature")
                .unwrap_or(&st["temperature"])
                .as_u64()
                .filter(|n| (1000..=6500).contains(n))
                .ok_or("temperature")?;
            let mut keys = vec![
                ("NightTemperature", temp.to_string()),
                ("Active", on.to_string()),
            ];
            // Without hours of its own, it is for right now
            if on && hours().is_none() {
                keys.insert(0, ("Mode", "Constant".to_owned()));
            }
            for (key, value) in keys {
                if !Command::new("kwriteconfig6")
                    .args([
                        "--file",
                        "kwinrc",
                        "--group",
                        "NightColor",
                        "--notify",
                        "--key",
                        key,
                        &value,
                    ])
                    .status()?
                    .success()
                {
                    return Err("configuración".into()); // untranslated
                }
            }
            refresh_light(bus, light_topic);
        }
        "session.awake" => state.lock().unwrap().set_awake(a)?,
        "session.logout" => {
            let bus = session
                .ok_or_else(|| UserError(nakar_language::t("Session unavailable").into()))?;
            Proxy::new(bus, "org.kde.Shutdown", "/Shutdown", "org.kde.Shutdown")
                .map_err(map_dbus_error)?
                .call::<_, _, ()>("logout", &())
                .map_err(map_dbus_error)?;
        }
        "session.lock" => {
            let bus = session
                .ok_or_else(|| UserError(nakar_language::t("Session unavailable").into()))?;
            Proxy::new(bus, SCREENSAVER, "/ScreenSaver", SCREENSAVER)
                .map_err(map_dbus_error)?
                .call::<_, _, ()>("Lock", &())
                .map_err(map_dbus_error)?;
        }
        "session.reboot" | "session.shutdown" | "session.suspend" | "session.hibernate" => {
            let owned;
            let bus = match system {
                Some(b) => b,
                None => {
                    owned = Connection::system().map_err(map_dbus_error)?;
                    &owned
                }
            };
            let method = match name {
                "session.reboot" => "Reboot",
                "session.shutdown" => "PowerOff",
                "session.hibernate" => "Hibernate",
                _ => "Suspend",
            };
            Proxy::new(bus, LOGIN1, LOGIN1_PATH, LOGIN1_MGR)
                .map_err(map_dbus_error)?
                .call::<_, _, ()>(method, &(false,))
                .map_err(map_dbus_error)?;
        }
        _ => return Err("método".into()), // untranslated
    }
    Ok(())
}

pub(super) fn start(
    session: Option<&Connection>,
    system: Option<&Connection>,
    light_topic: Topic,
    awake_topic: Topic,
    session_topic: Topic,
    dir: PathBuf,
) -> Arc<Mutex<State>> {
    light_topic.publish(json!({"present":false,"on":false,"temperature":4500}));
    awake_topic.publish(json!({"present":false,"on":false}));
    refresh_session(session, system, &session_topic);

    let state = Arc::new(Mutex::new(State {
        session: session.cloned(),
        system: system.cloned(),
        path: dir.join("flags.json"),
        flag_keep_awake: false,
        manual_awake: false,
        screen_cookie: None,
        dnd_cookie: None,
        sleep_fd: None,
        awake_topic,
        session_topic,
    }));

    if let Some(bus) = session {
        let (b, u) = (bus.clone(), light_topic.clone());
        let _ = signals(
            bus,
            "type='signal',path='/org/kde/KWin/NightLight',member='PropertiesChanged'",
            move |_| refresh_light(&b, &u),
        );
        let (b, u, st) = (bus.clone(), light_topic.clone(), state.clone());
        let _ = signals(
            bus,
            "type='signal',sender='org.freedesktop.DBus',member='NameOwnerChanged'",
            move |msg| {
                if let Ok((name, _, _)) = msg.body().deserialize::<(String, String, String)>() {
                    if name == KWIN {
                        refresh_light(&b, &u);
                    }
                    if name == SCREENSAVER || name == NOTIFS {
                        let mut s = st.lock().unwrap();
                        if name == SCREENSAVER {
                            s.screen_cookie = None;
                            refresh_session(
                                s.session.as_ref(),
                                s.system.as_ref(),
                                &s.session_topic,
                            );
                        }
                        if name == NOTIFS {
                            s.dnd_cookie = None;
                        }
                        s.apply_flags();
                    }
                }
            },
        );
        refresh_light(bus, &light_topic);
    }

    if let Some(bus) = system {
        let st = state.clone();
        let _ = signals(
            bus,
            "type='signal',sender='org.freedesktop.DBus',member='NameOwnerChanged'",
            move |msg| {
                if let Ok((name, _, _)) = msg.body().deserialize::<(String, String, String)>()
                    && name == LOGIN1
                {
                    let mut s = st.lock().unwrap();
                    s.sleep_fd = None;
                    s.sync_awake();
                    refresh_session(s.session.as_ref(), s.system.as_ref(), &s.session_topic);
                }
            },
        );
    }

    let st_watch = state.clone();
    thread::spawn(move || -> io::Result<()> {
        let _ = fs::create_dir_all(&dir);
        let mut watch = Inotify::init()?;
        watch.watches().add(
            dir,
            WatchMask::CLOSE_WRITE
                | WatchMask::MOVED_TO
                | WatchMask::DELETE
                | WatchMask::MOVED_FROM,
        )?;
        st_watch.lock().unwrap().apply_flags();
        let mut buf = [0; 4096];
        loop {
            if watch
                .read_events_blocking(&mut buf)?
                .any(|e| e.name == Some("flags.json".as_ref()))
            {
                st_watch.lock().unwrap().apply_flags();
            }
        }
    });

    state
}

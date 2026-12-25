//! NakarOS own power watcher:
//! - Idle via Wayland (`ext-idle-notify-v1`): dim brightness, turn off screen (`org_kde_kwin_dpms`), and suspend (logind).
//! - Low battery via UPower: single notification at 20 % and 10 %; at 4 %, notification and suspend half a minute later.
//! - If PowerDevil (Plasma) is running, it takes over: nothing is done here.
//! - Caps Lock and Num Lock, that KWin tells (`org_kde_kwin_keystate`), for whoever wants to show them.
//! - Automatic reload via inotify on `~/.config/nakar/power.json` without periodic polling.
use super::*;
use inotify::{Inotify, WatchMask};
use std::{
    collections::HashMap,
    os::fd::{AsFd, AsRawFd},
    sync::atomic::{AtomicBool, Ordering},
};
use wayland_client::{
    Connection as WlConnection, Dispatch, QueueHandle,
    protocol::{wl_output::WlOutput, wl_registry, wl_seat::WlSeat},
};
use wayland_protocols::ext::idle_notify::v1::client::{
    ext_idle_notification_v1::{self, ExtIdleNotificationV1},
    ext_idle_notifier_v1::ExtIdleNotifierV1,
};
use wayland_protocols_plasma::dpms::client::{
    org_kde_kwin_dpms::{self, OrgKdeKwinDpms},
    org_kde_kwin_dpms_manager::OrgKdeKwinDpmsManager,
};
use wayland_protocols_plasma::keystate::client::org_kde_kwin_keystate::{self, OrgKdeKwinKeystate};
use zbus::zvariant::Value;

const UPOWER: &str = "org.freedesktop.UPower";
const UPOWER_PATH: &str = "/org/freedesktop/UPower";
const UPOWER_DISPLAY: &str = "/org/freedesktop/UPower/devices/DisplayDevice";
const UPOWER_DEV: &str = "org.freedesktop.UPower.Device";
const LOGIN1: &str = "org.freedesktop.login1";
const LOGIN1_PATH: &str = "/org/freedesktop/login1";
const LOGIN1_MGR: &str = "org.freedesktop.login1.Manager";
const SCREENSAVER: &str = "org.freedesktop.ScreenSaver";
const NOTIFS: &str = "org.freedesktop.Notifications";
const POWERDEVIL: &str = "org.kde.Solid.PowerManagement";
/// When the battery runs low, how long to wait before suspending so work can be saved or the charger plugged in.
const CRITICAL_GRACE_MS: u64 = 30_000;

#[derive(Clone, Debug, PartialEq)]
struct ProfileCfg {
    screen_off_ms: u32,
    suspend_ms: u32,
}

#[derive(Clone, Debug, PartialEq)]
struct EnergyCfg {
    ac: ProfileCfg,
    battery: ProfileCfg,
    lock_on_suspend: bool,
    critical_grace_ms: u64,
}

impl Default for EnergyCfg {
    fn default() -> Self {
        Self {
            ac: ProfileCfg {
                screen_off_ms: 10 * 60_000,
                suspend_ms: 0,
            },
            battery: ProfileCfg {
                screen_off_ms: 5 * 60_000,
                suspend_ms: 15 * 60_000,
            },
            lock_on_suspend: true,
            critical_grace_ms: CRITICAL_GRACE_MS,
        }
    }
}

pub(super) fn power_path() -> PathBuf {
    let cfg = env::var_os("XDG_CONFIG_HOME")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env::var_os("HOME").unwrap_or_default()).join(".config"));
    cfg.join("nakar/power.json")
}

fn read_cfg() -> EnergyCfg {
    let mut cfg = EnergyCfg::default();
    let Ok(data) = fs::read(power_path()) else {
        return cfg;
    };
    let Ok(v) = serde_json::from_slice::<Json>(&data) else {
        return cfg;
    };
    let parse_ms = |obj: &Json, key_min: &str, key_ms: &str, def: u32| -> u32 {
        if let Some(ms) = obj.get(key_ms).and_then(Json::as_u64) {
            return ms.min(u32::MAX as u64) as u32;
        }
        if let Some(min) = obj.get(key_min).and_then(Json::as_u64) {
            return min.saturating_mul(60_000).min(u32::MAX as u64) as u32;
        }
        def
    };
    if let Some(ac) = v.get("ac") {
        cfg.ac.screen_off_ms = parse_ms(ac, "screenOffMin", "screenOffMs", cfg.ac.screen_off_ms);
        cfg.ac.suspend_ms = parse_ms(ac, "suspendMin", "suspendMs", cfg.ac.suspend_ms);
    }
    if let Some(bat) = v.get("battery") {
        cfg.battery.screen_off_ms = parse_ms(
            bat,
            "screenOffMin",
            "screenOffMs",
            cfg.battery.screen_off_ms,
        );
        cfg.battery.suspend_ms = parse_ms(bat, "suspendMin", "suspendMs", cfg.battery.suspend_ms);
    }
    if let Some(the) = v.get("lockOnSuspend").and_then(Json::as_bool) {
        cfg.lock_on_suspend = the;
    }
    if let Some(ms) = v.get("criticalGraceMs").and_then(Json::as_u64) {
        cfg.critical_grace_ms = ms.min(CRITICAL_GRACE_MS);
    }
    cfg
}

fn active_sound() -> bool {
    // Tests use a different folder so they do not depend on what is playing on the computer
    let dir = env::var_os("NAKAR_ASOUND").unwrap_or_else(|| "/proc/asound".into());
    let Ok(cards) = fs::read_dir(dir) else {
        return false;
    };
    for c in cards.flatten() {
        let name = c.file_name().to_string_lossy().into_owned();
        if !name.starts_with("card") {
            continue;
        }
        let Ok(pcms) = fs::read_dir(c.path()) else {
            continue;
        };
        for p in pcms.flatten() {
            let pn = p.file_name().to_string_lossy().into_owned();
            if !pn.starts_with("pcm") || !pn.ends_with('p') {
                continue;
            }
            let Ok(subs) = fs::read_dir(p.path()) else {
                continue;
            };
            for s in subs.flatten() {
                if let Ok(st) = fs::read_to_string(s.path().join("status"))
                    && st.contains("state: RUNNING")
                {
                    return true;
                }
            }
        }
    }
    false
}

fn logind_inhibits_sleep(system: Option<&Connection>) -> bool {
    let Some(bus) = system else { return false };
    let Ok(p) = Proxy::new(bus, LOGIN1, LOGIN1_PATH, LOGIN1_MGR) else {
        return false;
    };
    // ListInhibitors -> a(ssssuu): (what, who, why, mode, uid, pid)
    let Ok(list) =
        p.call::<_, _, Vec<(String, String, String, String, u32, u32)>>("ListInhibitors", &())
    else {
        return false;
    };
    list.into_iter().any(|(what, _, _, mode, _, _)| {
        mode == "block" && what.split(':').any(|w| w == "sleep" || w == "idle")
    })
}

/// PowerDevil does this same job when present: running both would dim and suspend twice.
fn plasma_sends(session: Option<&Connection>) -> bool {
    session.is_some_and(|bus| {
        zbus::blocking::fdo::DBusProxy::new(bus)
            .ok()
            .zip(POWERDEVIL.try_into().ok())
            .and_then(|(p, name)| p.name_has_owner(name).ok())
            .unwrap_or(false)
    })
}

/// `kind`: what it is about, for a theme that already tells it in its own way.
fn notify(session: Option<&Connection>, title: &str, body: &str, urgent: bool, kind: &str) {
    let Some(bus) = session else { return };
    let Ok(p) = Proxy::new(bus, NOTIFS, "/org/freedesktop/Notifications", NOTIFS) else {
        return;
    };
    let mut hints: HashMap<&str, Value<'_>> = HashMap::new();
    hints.insert("urgency", Value::U8(if urgent { 2 } else { 1 }));
    hints.insert("x-nakar-kind", Value::from(kind));
    let _ = p.call::<_, _, u32>(
        "Notify",
        &(
            "NakarOS",
            0u32,
            if urgent {
                "battery-caution"
            } else {
                "battery-low"
            },
            title,
            body,
            Vec::<&str>::new(),
            hints,
            8000i32,
        ),
    );
}

fn suspend(session: Option<&Connection>, system: Option<&Connection>, lock: bool) {
    if lock
        && let Some(bus) = session
        && let Ok(p) = Proxy::new(bus, SCREENSAVER, "/ScreenSaver", SCREENSAVER)
    {
        let _ = p.call::<_, _, ()>("Lock", &());
    }
    if let Some(bus) = system
        && let Ok(p) = Proxy::new(bus, LOGIN1, LOGIN1_PATH, LOGIN1_MGR)
    {
        let _ = p.call::<_, _, ()>("Suspend", &(false,));
    }
}

#[derive(Clone, Copy)]
enum IdleKind {
    Dim,
    ScreenOff,
    Suspend,
}

struct IdleState {
    app: Arc<Service>,
    seat: Option<WlSeat>,
    notifier: Option<ExtIdleNotifierV1>,
    dpms_mgr: Option<OrgKdeKwinDpmsManager>,
    outputs: Vec<WlOutput>,
    dpms_objs: Vec<OrgKdeKwinDpms>,
    timers: Vec<ExtIdleNotificationV1>,
    dimmed_prev: Option<f64>,
    screen_is_off: bool,
    cfg: Arc<Mutex<(EnergyCfg, bool)>>,
    /// Caps Lock and Num Lock, as KWin says they are
    locks: [bool; 2],
    keys: Option<OrgKdeKwinKeystate>,
}

impl IdleState {
    fn rebuild_timers(&mut self, qh: &QueueHandle<Self>) {
        // Old notifications will no longer report activity: anything dimmed or turned off is undone now.
        self.on_resumed();
        for old in self.timers.drain(..) {
            old.destroy();
        }
        let (Some(notifier), Some(seat)) = (&self.notifier, &self.seat) else {
            return;
        };
        let (cfg, on_bat) = self.cfg.lock().unwrap().clone();
        let prof = if on_bat { &cfg.battery } else { &cfg.ac };

        if prof.screen_off_ms > 0 {
            let dim_ms = if prof.screen_off_ms >= 30_000 {
                prof.screen_off_ms - 15_000
            } else {
                (prof.screen_off_ms / 2).max(100)
            };
            self.timers
                .push(notifier.get_idle_notification(dim_ms, seat, qh, IdleKind::Dim));
            self.timers.push(notifier.get_idle_notification(
                prof.screen_off_ms,
                seat,
                qh,
                IdleKind::ScreenOff,
            ));
        }
        if prof.suspend_ms > 0 {
            self.timers.push(notifier.get_idle_notification(
                prof.suspend_ms,
                seat,
                qh,
                IdleKind::Suspend,
            ));
        }
    }

    fn rearm_suspend(&mut self, old: &ExtIdleNotificationV1, qh: &QueueHandle<Self>) {
        let (Some(notifier), Some(seat)) = (&self.notifier, &self.seat) else {
            return;
        };
        let (cfg, on_bat) = self.cfg.lock().unwrap().clone();
        let ms = if on_bat { &cfg.battery } else { &cfg.ac }.suspend_ms;
        self.timers.retain(|t| t != old);
        old.destroy();
        if ms > 0 {
            self.timers
                .push(notifier.get_idle_notification(ms, seat, qh, IdleKind::Suspend));
        }
    }

    fn set_dpms(&mut self, off: bool) {
        let mode = if off {
            org_kde_kwin_dpms::Mode::Off as u32
        } else {
            org_kde_kwin_dpms::Mode::On as u32
        };
        for d in &self.dpms_objs {
            d.set(mode);
        }
        self.screen_is_off = off;
    }

    fn on_resumed(&mut self) {
        if self.screen_is_off {
            self.set_dpms(false);
        }
        if let Some(prev) = self.dimmed_prev.take() {
            self.app.backlight.set_level(prev);
        }
    }
}

impl Dispatch<wl_registry::WlRegistry, ()> for IdleState {
    fn event(
        state: &mut Self,
        reg: &wl_registry::WlRegistry,
        ev: wl_registry::Event,
        _: &(),
        _: &WlConnection,
        qh: &QueueHandle<Self>,
    ) {
        if let wl_registry::Event::Global {
            name,
            interface,
            version,
        } = ev
        {
            match interface.as_str() {
                "wl_seat" if state.seat.is_none() => {
                    state.seat = Some(reg.bind(name, version.min(1), qh, ()));
                }
                "ext_idle_notifier_v1" if state.notifier.is_none() => {
                    state.notifier = Some(reg.bind(name, version.min(1), qh, ()));
                }
                "org_kde_kwin_dpms_manager" if state.dpms_mgr.is_none() => {
                    state.dpms_mgr = Some(reg.bind(name, version.min(1), qh, ()));
                }
                "org_kde_kwin_keystate" if state.keys.is_none() => {
                    let keys: OrgKdeKwinKeystate = reg.bind(name, version.min(1), qh, ());
                    keys.fetchStates();
                    state.keys = Some(keys);
                }
                "wl_output" => {
                    let out: WlOutput = reg.bind(name, version.min(2), qh, ());
                    if let Some(mgr) = &state.dpms_mgr {
                        state.dpms_objs.push(mgr.get(&out, qh, ()));
                    }
                    state.outputs.push(out);
                }
                _ => {}
            }
        }
    }
}

impl Dispatch<WlSeat, ()> for IdleState {
    fn event(
        _: &mut Self,
        _: &WlSeat,
        _: <WlSeat as wayland_client::Proxy>::Event,
        _: &(),
        _: &WlConnection,
        _: &QueueHandle<Self>,
    ) {
    }
}
impl Dispatch<WlOutput, ()> for IdleState {
    fn event(
        _: &mut Self,
        _: &WlOutput,
        _: <WlOutput as wayland_client::Proxy>::Event,
        _: &(),
        _: &WlConnection,
        _: &QueueHandle<Self>,
    ) {
    }
}
impl Dispatch<ExtIdleNotifierV1, ()> for IdleState {
    fn event(
        _: &mut Self,
        _: &ExtIdleNotifierV1,
        _: <ExtIdleNotifierV1 as wayland_client::Proxy>::Event,
        _: &(),
        _: &WlConnection,
        _: &QueueHandle<Self>,
    ) {
    }
}
impl Dispatch<OrgKdeKwinDpmsManager, ()> for IdleState {
    fn event(
        _: &mut Self,
        _: &OrgKdeKwinDpmsManager,
        _: <OrgKdeKwinDpmsManager as wayland_client::Proxy>::Event,
        _: &(),
        _: &WlConnection,
        _: &QueueHandle<Self>,
    ) {
    }
}
impl Dispatch<OrgKdeKwinDpms, ()> for IdleState {
    fn event(
        _: &mut Self,
        _: &OrgKdeKwinDpms,
        _: org_kde_kwin_dpms::Event,
        _: &(),
        _: &WlConnection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<OrgKdeKwinKeystate, ()> for IdleState {
    fn event(
        state: &mut Self,
        _: &OrgKdeKwinKeystate,
        ev: org_kde_kwin_keystate::Event,
        _: &(),
        _: &WlConnection,
        _: &QueueHandle<Self>,
    ) {
        if let org_kde_kwin_keystate::Event::StateChanged { key, state: now } = ev
            && let Some(lock) = state.locks.get_mut(key as usize)
        {
            *lock = now == org_kde_kwin_keystate::State::Locked as u32;
            let [caps, num] = state.locks;
            state
                .app
                .locks
                .publish(json!({"present": true, "caps": caps, "num": num}));
        }
    }
}

impl Dispatch<ExtIdleNotificationV1, IdleKind> for IdleState {
    fn event(
        state: &mut Self,
        note: &ExtIdleNotificationV1,
        ev: ext_idle_notification_v1::Event,
        kind: &IdleKind,
        _: &WlConnection,
        qh: &QueueHandle<Self>,
    ) {
        match ev {
            ext_idle_notification_v1::Event::Idled => {
                if matches!(kind, IdleKind::Suspend) {
                    // Counts again: if something blocks it now, or if it returns untouched, there will be another chance.
                    state.rearm_suspend(note, qh);
                }
                if state.app.desk.lock().unwrap().is_awake()
                    || plasma_sends(state.app.session.as_ref())
                {
                    return;
                }
                match kind {
                    IdleKind::Dim => {
                        if state.dimmed_prev.is_none()
                            && let Some(cur) = state.app.backlight.current_level()
                            && cur > 0.12
                        {
                            state.dimmed_prev = Some(cur);
                            state.app.backlight.set_level((cur * 0.25).max(0.05));
                        }
                    }
                    IdleKind::ScreenOff => {
                        state.set_dpms(true);
                    }
                    IdleKind::Suspend => {
                        if active_sound() || logind_inhibits_sleep(state.app.system.as_ref()) {
                            return;
                        }
                        let lock = state.cfg.lock().unwrap().0.lock_on_suspend;
                        suspend(state.app.session.as_ref(), state.app.system.as_ref(), lock);
                    }
                }
            }
            ext_idle_notification_v1::Event::Resumed => {
                state.on_resumed();
            }
            _ => {}
        }
    }
}

pub(super) fn read_upower(bus: &Connection) -> (bool, Option<f64>) {
    let on_bat = Proxy::new(bus, UPOWER, UPOWER_PATH, UPOWER)
        .and_then(|p| p.get_property::<bool>("OnBattery"))
        .unwrap_or(false);
    let pct = Proxy::new(bus, UPOWER, UPOWER_DISPLAY, UPOWER_DEV)
        .and_then(|p| p.get_property::<f64>("Percentage"))
        .ok();
    (on_bat, pct)
}

fn suspend_exhausted(app: Arc<Service>, cfg: Arc<Mutex<(EnergyCfg, bool)>>) {
    notify(
        app.session.as_ref(),
        nakar_language::t("Battery critically low"),
        nakar_language::t("Your computer will sleep in a few seconds. Plug in the charger."),
        true,
        "suspending",
    );
    thread::spawn(move || {
        let (lock, grace) = {
            let g = cfg.lock().unwrap();
            (g.0.lock_on_suspend, g.0.critical_grace_ms)
        };
        thread::sleep(Duration::from_millis(grace));
        let Some(sys) = app.system.as_ref() else {
            return;
        };
        // Only if nobody plugged in the charger in the meantime
        if let (true, Some(p)) = read_upower(sys)
            && p <= 4.0
        {
            suspend(app.session.as_ref(), app.system.as_ref(), lock);
        }
    });
}

/// `notices`: false when the theme already provides its own battery notifications.
fn evaluate_battery(
    app: &Arc<Service>,
    cfg: &Arc<Mutex<(EnergyCfg, bool)>>,
    tier: &Mutex<u8>,
    notices: bool,
    on_bat: bool,
    pct: Option<f64>,
) {
    let mut t = tier.lock().unwrap();
    if !on_bat {
        *t = 0;
        return;
    }
    // A 0 % while running is data UPower does not have yet
    let Some(p) = pct.filter(|p| *p > 0.0) else {
        return;
    };
    if p > 25.0 {
        *t = 0;
        return;
    }
    let next = match p {
        _ if p <= 4.0 => 3,
        _ if p <= 10.0 => 2,
        _ if p <= 20.0 => 1,
        _ => 0,
    };
    if next <= *t || plasma_sends(app.session.as_ref()) {
        return;
    }
    *t = next;
    if next == 3 {
        suspend_exhausted(app.clone(), cfg.clone());
    } else if next == 2 && notices {
        notify(
            app.session.as_ref(),
            nakar_language::t("Very low battery"),
            nakar_language::t("Less than 10% battery remaining. Plug in the charger."),
            true,
            "battery",
        );
    } else if next == 1 && notices {
        notify(
            app.session.as_ref(),
            nakar_language::t("Low battery"),
            nakar_language::t("Less than 20% battery remaining."),
            false,
            "battery",
        );
    }
}

pub(super) fn start(app: Arc<Service>, notices: bool) {
    let init_on_bat = app
        .system
        .as_ref()
        .map(|b| read_upower(b).0)
        .unwrap_or(false);
    let cfg = Arc::new(Mutex::new((read_cfg(), init_on_bat)));
    let dirty = Arc::new(AtomicBool::new(false));
    let low_tier = Arc::new(Mutex::new(0u8));

    app.care.refresh();
    // Pipe to wake the Wayland poll loop when power.json or UPower changes.
    let mut wake_fds = [0i32; 2];
    if unsafe { libc::pipe2(wake_fds.as_mut_ptr(), libc::O_NONBLOCK | libc::O_CLOEXEC) } != 0 {
        return;
    }
    let (wake_r, wake_w) = (wake_fds[0], wake_fds[1]);
    let awaken = move || {
        let b = [1u8];
        unsafe {
            libc::write(wake_w, b.as_ptr().cast(), 1);
        }
    };

    // 1. Inotify on ~/.config/nakar/power.json
    let cfg_w = cfg.clone();
    let dirty_w = dirty.clone();
    let app_w = app.clone();
    thread::spawn(move || -> io::Result<()> {
        let p = power_path();
        if let Some(par) = p.parent() {
            let _ = fs::create_dir_all(par);
        }
        let mut watch = Inotify::init()?;
        watch.watches().add(
            p.parent().unwrap_or(std::path::Path::new(".")),
            WatchMask::CLOSE_WRITE | WatchMask::MOVED_TO | WatchMask::DELETE,
        )?;
        let mut buf = [0u8; 4096];
        loop {
            if watch
                .read_events_blocking(&mut buf)?
                .any(|e| e.name == Some("power.json".as_ref()))
            {
                cfg_w.lock().unwrap().0 = read_cfg();
                dirty_w.store(true, Ordering::Release);
                awaken();
                app_w.care.refresh();
            }
        }
    });

    // 2. UPower signals (OnBattery and Percentage -> low battery 20 % / 10 % / 4 %)
    if let Some(sys) = app.system.as_ref() {
        let (on_b, pct) = read_upower(sys);
        evaluate_battery(&app, &cfg, &low_tier, notices, on_b, pct);

        let app_u = app.clone();
        let cfg_u = cfg.clone();
        let dirty_u = dirty.clone();
        let tier_u = low_tier.clone();
        let bus_u = sys.clone();
        let _ = signals(
            sys,
            "type='signal',sender='org.freedesktop.UPower',member='PropertiesChanged'",
            move |_| {
                let (on_bat, pct) = read_upower(&bus_u);
                let turned = {
                    let mut g = cfg_u.lock().unwrap();
                    let turned = g.1 != on_bat;
                    if turned {
                        g.1 = on_bat;
                        dirty_u.store(true, Ordering::Release);
                        awaken();
                    }
                    turned
                };
                if turned {
                    app_u.care.turned(Some(&bus_u), on_bat);
                } else {
                    app_u.care.refresh();
                }
                evaluate_battery(&app_u, &cfg_u, &tier_u, notices, on_bat, pct);
            },
        );
    }

    // 3. Wayland thread (`ext-idle-notify-v1` + `org_kde_kwin_dpms`) without periodic polling
    let app_wl = app.clone();
    let cfg_wl = cfg.clone();
    let dirty_wl = dirty.clone();
    thread::spawn(move || {
        // `wake_r` stays open even if this thread exits: writing without a reader would kill the service.
        let Ok(conn) = WlConnection::connect_to_env() else {
            return;
        };
        let mut queue = conn.new_event_queue();
        let qh = queue.handle();
        let mut state = IdleState {
            app: app_wl,
            seat: None,
            notifier: None,
            dpms_mgr: None,
            outputs: Vec::new(),
            dpms_objs: Vec::new(),
            timers: Vec::new(),
            dimmed_prev: None,
            screen_is_off: false,
            cfg: cfg_wl,
            locks: [false; 2],
            keys: None,
        };
        conn.display().get_registry(&qh, ());
        let _ = queue.roundtrip(&mut state);
        // Creates DPMS objects for outputs discovered before the manager.
        if let Some(mgr) = &state.dpms_mgr
            && state.dpms_objs.is_empty()
        {
            for out in &state.outputs {
                state.dpms_objs.push(mgr.get(out, &qh, ()));
            }
        }
        state.rebuild_timers(&qh);
        let _ = conn.flush();

        let wl_fd = conn.as_fd().as_raw_fd();
        loop {
            if dirty_wl.swap(false, Ordering::AcqRel) {
                state.rebuild_timers(&qh);
            }
            let _ = queue.dispatch_pending(&mut state);
            let _ = conn.flush();
            let Some(guard) = conn.prepare_read() else {
                continue;
            };
            let mut pfds = [
                libc::pollfd {
                    fd: wl_fd,
                    events: libc::POLLIN,
                    revents: 0,
                },
                libc::pollfd {
                    fd: wake_r,
                    events: libc::POLLIN,
                    revents: 0,
                },
            ];
            let r = unsafe { libc::poll(pfds.as_mut_ptr(), 2, -1) };
            if r < 0 {
                drop(guard);
                if io::Error::last_os_error().kind() == io::ErrorKind::Interrupted {
                    continue;
                }
                break;
            }
            if pfds[0].revents & libc::POLLIN != 0 {
                match guard.read() {
                    Err(wayland_client::backend::WaylandError::Io(e))
                        if e.kind() == io::ErrorKind::WouldBlock => {}
                    Err(_) => break,
                    Ok(_) => {}
                }
            } else {
                drop(guard);
            }
            if pfds[1].revents & libc::POLLIN != 0 {
                let mut drain = [0u8; 64];
                unsafe {
                    libc::read(wake_r, drain.as_mut_ptr().cast(), drain.len());
                }
            }
            if pfds[0].revents & (libc::POLLHUP | libc::POLLERR) != 0 {
                break;
            }
        }
    });
}

//! NakarOS Installer ("La Perla") — Rune UI + GPU Pearl shader + Nako + Blood pure logic
//! over the `nakar installer` engine.
#![deny(unsafe_code)]

mod bridge;
mod model;
mod steps;

use chrono::{Duration as ChronoDuration, Utc};
use model::{
    AirState, BesideInfo, City, ComputerInfo, DiskInfo, FailureInfo, KeyboardPrinted, ManualSpace,
    OfferedLang, PlacesData, ReplaceInfo, gb_round, ink, lang_hello, lang_keyboard, lang_name,
    offered_languages, own_tongue, password_strength, pick_locale, piece_name, share_apart,
    share_dragged, share_next, share_resized, share_wrong, shop_total_mb, weight_label,
};
use nakar_kit::{
    Kit, blood,
    nako::{Do, Nako},
    parts::{font, title_font},
    window,
    words::{self, fill, said, say},
};
use rune::{
    AppHandle, AppSpec, CloseResponse, Color, Cx, El, Key, KeyEvent, TextEdit, Tx, col, el, row,
    text,
};
use serde_json::{Value, json};
use std::{
    cell::Cell,
    collections::{HashMap, HashSet},
    env,
    ops::{Deref, DerefMut},
    thread,
    time::{Duration, Instant},
};
use steps::{
    MenuRow, pill, render_cards, render_disk, render_done, render_drivers, render_failed,
    render_install, render_internet, render_keyboard, render_language, render_menu0,
    render_pearl_backdrop, render_place, render_programs, render_summary, render_you,
};

#[derive(Debug, Clone)]
pub struct StepDef {
    pub id: &'static str,
    pub icon: &'static str,
    pub name: String,
}

#[derive(Debug, Clone)]
pub struct DiskOption {
    pub id: String,
    pub path: String,
    pub name: String,
    pub what: String,
}

pub struct App {
    pub kit: Kit<App>,
    pub handle: Option<AppHandle<App>>,
    pub nako: Nako,
    pub world_path: String,
    pub run_dir: String,
    pub fullscreen_mode: bool,

    // Wizard navigation
    pub step: usize,
    pub reached: usize,
    pub returning: bool,
    pub steps_menu_open: bool,
    pub confirm_erase: bool,
    pub last_size: Cell<(f32, f32)>,

    // Step 1: Language
    pub tongue: String,
    pub bubble_text: String,

    // Step 2: Place & globe
    pub places: PlacesData,
    pub zone: String,
    pub own_zone: bool,
    pub formats_override: String,
    pub tz_offset_min: i32,
    pub spin_x: f64,
    pub spin_y: f64,
    pub globe_zoom: f32,
    pub ripple_since: f32,
    pub pointer_x: f32,
    pub pointer_y: f32,
    pub globe_drag_origin: Option<(f64, f64, f32, f32)>,
    pub globe_dragged: bool,
    pub city_open: bool,
    pub city_search: TextEdit,

    // Step 3: Keyboard
    pub layout: String,
    pub variant: String,
    pub own_layout: bool,
    pub printed: Option<KeyboardPrinted>,
    pub drawn: HashMap<String, KeyboardPrinted>,
    pub kb_open: bool,
    pub kb_search: TextEdit,
    pub tried_edit: TextEdit,
    pub kb_last_code: Option<u32>,

    // Step 4: Internet
    pub air: AirState,
    pub guess_found: bool,
    pub plugged: bool,
    pub wifi_ask: String,
    pub wifi_pass: TextEdit,

    // Step 5 & 6: Drivers & Cards
    pub computer: Option<ComputerInfo>,
    pub orbit_done: bool,
    pub nvidia: bool,
    pub power: bool,
    pub calm: bool,

    // Step 7: Programs
    pub prog_kind: usize,
    pub programs: Vec<String>,

    // Step 8: Disk & OwnDisk
    pub disks: Option<Vec<DiskInfo>>,
    pub blind: bool,
    pub efi: bool,
    pub tight: u64,
    pub drive: String,
    pub way: String,
    pub piece: String,
    pub share: f64,
    pub encrypt: bool,
    pub disk_menu_open: bool,
    pub leave: Vec<String>,
    pub spaces: Vec<ManualSpace>,
    pub own_at: Option<u64>,
    pub own_menu: Option<&'static str>,
    pub own_gb_edit: TextEdit,
    pub own_drag_x0: f32,

    // Step 9: Account
    pub person_edit: TextEdit,
    pub user: String,
    pub secret_edit: TextEdit,
    pub again_edit: TextEdit,
    pub show_secret: bool,
    pub host_edit: TextEdit,
    pub naming_host: bool,
    pub color: String,

    // Step 11..13: Installing / Done / Failed
    pub progress: f32,
    pub stage: String,
    pub began: Option<Instant>,
    pub eta_min: i32,
    pub later: bool,
    pub missing: Vec<String>,
    pub failure: Option<FailureInfo>,
    pub state_pid: u64,
    pub old_pid: u64,
}

impl Deref for App {
    type Target = Kit<App>;
    fn deref(&self) -> &Self::Target {
        &self.kit
    }
}

impl DerefMut for App {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.kit
    }
}

impl App {
    fn default_empty() -> Self {
        let lang_env = env::var("LC_ALL")
            .or_else(|_| env::var("LC_MESSAGES"))
            .or_else(|_| env::var("LANG"))
            .unwrap_or_else(|_| "en_US.UTF-8".into()); // untranslated
        let tongue = own_tongue(&lang_env);
        let layout = lang_keyboard(&tongue).to_string();
        let bubble = lang_hello(&tongue).to_string();
        let run_dir = env::var("NAKAR_INSTALLER_RUN").unwrap_or_else(|_| "/run/nakar".into()); // untranslated
        let fullscreen_mode = env::var("NAKAR_INSTALLER_RUN").is_err();

        Self {
            kit: Kit::default(),
            handle: None,
            nako: Nako::default(),
            world_path: bridge::ensure_world_png(),
            run_dir,
            fullscreen_mode,
            step: 0,
            reached: 0,
            returning: false,
            steps_menu_open: false,
            confirm_erase: false,
            last_size: Cell::new((1200.0, 800.0)),
            tongue,
            bubble_text: bubble,
            places: PlacesData::default(),
            zone: String::new(),
            own_zone: false,
            formats_override: String::new(),
            tz_offset_min: 0,
            spin_x: 0.0,
            spin_y: 0.25,
            globe_zoom: 1.0,
            ripple_since: 9.0,
            pointer_x: 0.0,
            pointer_y: 0.0,
            globe_drag_origin: None,
            globe_dragged: false,
            city_open: false,
            city_search: TextEdit::new(""),
            layout,
            variant: String::new(),
            own_layout: false,
            printed: None,
            drawn: HashMap::new(),
            kb_open: false,
            kb_search: TextEdit::new(""),
            tried_edit: TextEdit::new(""),
            kb_last_code: None,
            air: AirState::default(),
            guess_found: false,
            plugged: true,
            wifi_ask: String::new(),
            wifi_pass: TextEdit::new(""),
            computer: None,
            orbit_done: false,
            nvidia: true,
            power: false,
            calm: false,
            prog_kind: 1,
            programs: vec![
                // untranslated: from here
                "org.libreoffice.LibreOffice".into(),
                "org.mozilla.thunderbird".into(),
                "org.videolan.VLC".into(),
                // untranslated: to here
            ],
            disks: None,
            blind: false,
            efi: true,
            tight: 20 * model::GIB,
            drive: String::new(),
            way: String::new(),
            piece: String::new(),
            share: 0.5,
            encrypt: false,
            disk_menu_open: false,
            leave: Vec::new(),
            spaces: Vec::new(),
            own_at: None,
            own_menu: None,
            own_gb_edit: TextEdit::new(""),
            own_drag_x0: 0.0,
            person_edit: TextEdit::new(""),
            user: String::new(),
            secret_edit: TextEdit::new(""),
            again_edit: TextEdit::new(""),
            show_secret: false,
            host_edit: TextEdit::new("nakaros"), // untranslated
            naming_host: false,
            color: "coral".into(), // untranslated
            progress: 0.0,
            stage: "start".into(), // untranslated
            began: None,
            eta_min: -1,
            later: false,
            missing: Vec::new(),
            failure: None,
            state_pid: 0,
            old_pid: 0,
        }
    }

    pub fn new(handle: AppHandle<App>) -> Self {
        let mut app = Self::default_empty();
        app.kit.handle = Some(handle.clone());
        app.handle = Some(handle.clone());
        app.plugged = bridge::is_plugged_in();

        // Check optional mock state for deterministic screenshots/testing
        if let Ok(st) = env::var("NAKAR_INSTALLER_MOCK_PERSON")
            && !st.is_empty()
        {
            app.person_edit = TextEdit::new(&st);
            app.sync_login_from_person();
        }
        if let Ok(st) = env::var("NAKAR_INSTALLER_MOCK_WAY")
            && !st.is_empty()
        {
            app.way = st;
        }
        if let Ok(st) = env::var("NAKAR_INSTALLER_MOCK_STAGE")
            && !st.is_empty()
        {
            app.stage = st;
            app.progress = env::var("NAKAR_INSTALLER_MOCK_PROGRESS")
                .ok()
                .and_then(|x| x.parse::<f32>().ok())
                .unwrap_or(0.64);
            app.eta_min = 3;
        }
        if let Ok(err) = env::var("NAKAR_INSTALLER_MOCK_ERROR")
            && !err.is_empty()
        {
            app.failure = Some(FailureInfo {
                error: err,
                detail: "mount: /mnt: special device /dev/nvme0n1p3 does not exist.".into(), // untranslated
            });
        }

        // Load initial keyboard, places, computer, disks, and Wi-Fi off-thread
        app.apply_layout(&app.layout.clone(), &app.variant.clone());
        app.spawn_initial_probes();
        app.check_resumed_install();

        app
    }

    fn spawn_initial_probes(&mut self) {
        let Some(h) = self.handle.clone() else { return };

        // 1. Places + geoip guess
        let h1 = h.clone();
        thread::spawn(move || {
            let places = bridge::load_places();
            let guessed = bridge::guess_place();
            let off = guessed.as_deref().and_then(bridge::zone_offset_minutes);
            h1.update(move |s, _| {
                s.places = places;
                if let Some(z) = guessed {
                    s.guess_found = true;
                    if !s.own_zone && s.places.cities.iter().any(|c| c.zone == z) {
                        s.zone = z.clone();
                        if let Some(o) = off {
                            s.tz_offset_min = o;
                        }
                        if let Some(c) = s.city().cloned() {
                            s.spin_toward(&c);
                            if !s.own_layout && s.layout != c.layout {
                                s.apply_layout(&c.layout, "");
                            }
                        }
                    }
                }
            });
        });

        // 2. Computer hardware
        let h2 = h.clone();
        thread::spawn(move || {
            let comp = bridge::load_computer();
            h2.update(move |s, _| {
                s.power = comp.two && !comp.laptop;
                s.computer = Some(comp);
                s.orbit_done = true;
                if let Ok(target) = env::var("NAKAR_INSTALLER_STEP")
                    && !target.is_empty()
                {
                    s.show_page(&target);
                }
            });
        });

        // 3. Disks
        self.reload_disks();

        // 4. Wi-Fi / wired
        let h4 = h;
        thread::spawn(move || {
            let air = bridge::poll_air(false);
            h4.update(move |s, _| {
                s.air = air;
            });
        });
    }

    fn check_resumed_install(&mut self) {
        if let Some(v) = bridge::read_progress_file(&self.run_dir) {
            let pid = v.get("pid").and_then(Value::as_u64).unwrap_or(0);
            self.state_pid = pid;
            if v.get("state").and_then(Value::as_str) == Some("working") && bridge::pid_alive(pid) {
                self.show_page("install"); // untranslated
                self.start_progress_poller();
            }
        }
    }

    pub fn pages(&self) -> Vec<&'static str> {
        // untranslated: from here
        let mut p = vec!["language", "place", "keyboard", "connection", "computer"];
        if self.computer.as_ref().is_some_and(|c| c.two) {
            p.push("cards");
        }
        p.extend(["programs", "disk", "you", "summary", "install", "done", "failed"]);
        // untranslated: to here
        p
    }

    pub fn asked(&self) -> usize {
        self.pages().len().saturating_sub(3)
    }

    pub fn page(&self) -> &'static str {
        let p = self.pages();
        p.get(self.step).copied().unwrap_or("language") // untranslated
    }

    pub fn step_defs(&self) -> Vec<StepDef> {
        let ps = self.pages();
        let n = self.asked();
        ps[..n]
            .iter()
            .map(|&id| {
                let (ic, nm) = match id {
                    "language" => ("globe", say("Language")),
                    "place" => ("place", said("Region", "installer")),
                    "keyboard" => ("keyboard", say("Keyboard")),
                    "connection" => ("wifi", say("Internet")),
                    "computer" => ("bolt", say("Drivers")),
                    "cards" => ("desktop", said("Graphics", "installer")),
                    "programs" => ("store", said("Programs", "installer")),
                    "disk" => ("drive", say("Disk")),
                    "you" => ("person", say("Account")),
                    _ => ("list", say("Summary")),
                };
                StepDef { id, icon: ic, name: nm }
            })
            .collect()
    }

    pub fn go(&mut self, n: usize) {
        self.returning = false;
        self.steps_menu_open = false;
        let lim = self.asked().saturating_sub(1);
        self.step = n.min(lim);
        self.reached = self.reached.max(self.step);
        self.on_page_entered();
    }

    pub fn show_page(&mut self, name: &str) {
        let ps = self.pages();
        if let Some(idx) = ps.iter().position(|&p| p == name) {
            self.step = idx;
            self.steps_menu_open = false;
            if idx >= self.asked() {
                self.reached = self.asked().saturating_sub(1);
            } else {
                self.reached = self.reached.max(idx);
            }
            self.on_page_entered();
        }
    }

    pub fn change_from_summary(&mut self, name: &str) {
        self.show_page(name);
        self.returning = true;
    }

    fn on_page_entered(&mut self) {
        match self.page() {
            "language" => self.nako.play(Do::Greet),
            "connection" => self.refresh_air(true),
            "summary" => self.nako.play(Do::Nod),
            "done" | "install" => self.nako.play(Do::Celebrate),
            _ => {}
        }
    }

    pub fn next(&mut self, _tx: &mut Tx) {
        match self.page() {
            "done" => bridge::launch_reboot(),
            "failed" => {
                self.failure = None;
                self.reload_disks();
                self.show_page("disk"); // untranslated
            }
            "summary" => {
                if !self.loses_label().is_empty() {
                    self.confirm_erase = true;
                } else {
                    self.begin_install();
                }
            }
            "install" => {}
            _ => {
                if self.problem().is_empty() {
                    if self.returning {
                        self.returning = false;
                        self.show_page("summary"); // untranslated
                    } else {
                        self.go(self.step + 1);
                    }
                }
            }
        }
    }

    // ── Language ────────────────────────────────────────────────────────────
    pub fn offered_langs(&self) -> Vec<OfferedLang> {
        let spoken = if self.places.spoken.is_empty() {
            vec!["en".into(), "es".into()] // untranslated
        } else {
            self.places.spoken.clone()
        };
        offered_languages(&spoken, &self.places.formats)
    }

    pub fn speak(&mut self, code: &str) {
        self.tongue = code.to_string();
        words::switch(code);
        self.bubble_text = lang_hello(code).to_string();
        self.nako.play(Do::Greet);
        if !self.own_layout {
            let kb = lang_keyboard(code).to_string();
            if kb != self.layout {
                self.apply_layout(&kb, "");
            }
        }
    }

    // ── Place & Globe ───────────────────────────────────────────────────────
    pub fn city(&self) -> Option<&City> {
        self.places.cities.iter().find(|c| c.zone == self.zone)
    }

    pub fn country_label(&self, c: &City) -> String {
        if let Some(map) = self.places.countries.get(&self.tongue)
            && let Some(nm) = map.get(&c.code)
        {
            return nm.clone();
        }
        c.country.clone()
    }

    pub fn spin_toward(&mut self, c: &City) {
        self.spin_x = c.lon.to_radians();
        self.spin_y = c.lat.to_radians().clamp(-1.1, 1.1);
    }

    pub fn choose_zone(&mut self, zone: &str) {
        self.own_zone = true;
        self.zone = zone.to_string();
        self.ripple_since = 0.0;
        self.nako.play(Do::Nod);
        if let Some(c) = self.city().cloned() {
            self.spin_toward(&c);
            if !self.own_layout && self.layout != c.layout {
                self.apply_layout(&c.layout, "");
            }
        }
        let z = zone.to_string();
        if let Some(h) = self.handle.clone() {
            thread::spawn(move || {
                if let Some(off) = bridge::zone_offset_minutes(&z) {
                    h.update(move |s, _| {
                        if s.zone == z {
                            s.tz_offset_min = off;
                        }
                    });
                }
            });
        }
    }

    pub fn project_city(&self, c: &City, cx: f32, cy: f32, r: f32) -> (f32, f32, f32) {
        let lo = c.lon.to_radians() - self.spin_x;
        let la = c.lat.to_radians();
        let n = la.cos() * lo.cos();
        let s = self.spin_y.sin();
        let k = self.spin_y.cos();
        let y = la.sin();
        let px = cx + (la.cos() * lo.sin() * (r as f64)) as f32;
        let py = cy - ((y * k - n * s) * (r as f64)) as f32;
        let near = (y * s + n * k) as f32;
        (px, py, near)
    }

    pub fn pick_city_at(&mut self, x: f32, y: f32, cx: f32, cy: f32, r: f32) {
        let px = ((x - cx) / r.max(1.0)) as f64;
        let py = -((y - cy) / r.max(1.0)) as f64;
        let d = px * px + py * py;
        if d > 1.0 {
            return;
        }
        let z = (1.0 - d).sqrt();
        let s = self.spin_y.sin();
        let c = self.spin_y.cos();
        let lon = self.spin_x + px.atan2(-py * s + z * c);
        let lat = (py * c + z * s).clamp(-1.0, 1.0).asin();

        let mut best: Option<String> = None;
        let mut least = 0.35f64;
        for city in &self.places.cities {
            let la = city.lat.to_radians();
            let lo = city.lon.to_radians();
            let cos_d = (lat.sin() * la.sin() + lat.cos() * la.cos() * (lon - lo).cos()).clamp(-1.0, 1.0);
            let dist = cos_d.acos();
            if dist < least {
                least = dist;
                best = Some(city.zone.clone());
            }
        }
        if let Some(zone) = best {
            self.choose_zone(&zone);
        }
    }

    pub fn city_clock_str(&self) -> String {
        let dt = Utc::now() + ChronoDuration::minutes(self.tz_offset_min as i64);
        dt.format("%H:%M").to_string()
    }

    pub fn locale(&self) -> String {
        let cc = self.city().map(|c| c.code.as_str()).unwrap_or("");
        pick_locale(&self.tongue, cc, &self.places.formats)
    }

    pub fn written_formats(&self) -> String {
        if self.formats_override.is_empty() {
            self.locale()
        } else {
            self.formats_override.clone()
        }
    }

    // ── Keyboard ────────────────────────────────────────────────────────────
    pub fn apply_layout(&mut self, layout: &str, variant: &str) {
        self.layout = layout.to_string();
        self.variant = variant.to_string();
        bridge::apply_keyboard(layout, variant);
        let key = format!("{layout}|{variant}");
        if let Some(pr) = self.drawn.get(&key).cloned() {
            self.printed = Some(pr);
            return;
        }
        let l = layout.to_string();
        let v = variant.to_string();
        if let Some(h) = self.handle.clone() {
            thread::spawn(move || {
                let res = bridge::load_keyboard(&l, &v);
                h.update(move |s, _| {
                    if let Some(pr) = res {
                        let k = format!("{}|{}", pr.layout, pr.variant);
                        let matches_now = pr.layout == s.layout && pr.variant == s.variant;
                        s.drawn.insert(k, pr.clone());
                        if matches_now {
                            s.printed = Some(pr);
                        }
                    }
                });
            });
        }
    }

    pub fn board_label(&self, layout: &str, variant: &str) -> String {
        let l = self.places.layouts.iter().find(|x| x.id == layout);
        let v = l.and_then(|li| (!variant.is_empty()).then(|| li.variants.iter().find(|vv| vv.id == variant)).flatten());
        let raw = v.map(|vv| vv.name.as_str()).or_else(|| l.map(|li| li.name.as_str())).unwrap_or(layout);
        let said_nm = self
            .places
            .keyboards
            .get(&self.tongue)
            .and_then(|m| m.get(raw))
            .map(String::as_str)
            .unwrap_or(raw);
        let mut chs = said_nm.chars();
        match chs.next() {
            Some(c) => format!("{}{}", c.to_uppercase(), chs.as_str()),
            None => String::new(),
        }
    }

    pub fn keyboard_choices(&self) -> Vec<(String, String, String)> {
        let mut usual: Vec<(String, String)> = Vec::new();
        let mut push_u = |l: &str, v: &str| {
            if !l.is_empty()
                && !usual.iter().any(|x| x.0 == l && x.1 == v)
                && self.places.layouts.iter().any(|x| x.id == l)
            {
                usual.push((l.into(), v.into()));
            }
        };
        push_u(&self.layout, &self.variant);
        if let Some(c) = self.city() {
            push_u(&c.layout, "");
        }
        if self.tongue == "es" {
            push_u("latam", ""); // untranslated
        }
        push_u(lang_keyboard(&self.tongue), "");
        push_u("us", ""); // untranslated

        let usual_set: HashSet<String> = usual.iter().map(|(l, v)| format!("{l}|{v}")).collect();
        let mut out: Vec<(String, String, String)> = usual
            .into_iter()
            .map(|(l, v)| (format!("{l}|{v}"), self.board_label(&l, &v), l))
            .collect();
        let mut rest = Vec::new();
        for li in &self.places.layouts {
            let k0 = format!("{}|", li.id);
            if !usual_set.contains(&k0) {
                rest.push((k0, self.board_label(&li.id, ""), li.id.clone()));
            }
            for vv in &li.variants {
                let kv = format!("{}|{}", li.id, vv.id);
                if !usual_set.contains(&kv) {
                    rest.push((kv, self.board_label(&li.id, &vv.id), li.id.clone()));
                }
            }
        }
        rest.sort_by(|a, b| a.1.cmp(&b.1));
        out.extend(rest);
        out
    }

    // ── Internet ────────────────────────────────────────────────────────────
    pub fn refresh_air(&self, scan: bool) {
        let Some(h) = self.handle.clone() else { return };
        thread::spawn(move || {
            let air = bridge::poll_air(scan);
            h.update(move |s, _| {
                let busy = s.air.busy.clone();
                let wrong = s.air.wrong.clone();
                s.air = air;
                if s.air.connected_name() != busy {
                    s.air.busy = busy;
                }
                s.air.wrong = wrong;
            });
        });
    }

    pub fn turn_on_wifi(&mut self) {
        let Some(h) = self.handle.clone() else { return };
        thread::spawn(move || {
            bridge::wifi_turn_on();
            let air = bridge::poll_air(true);
            h.update(move |s, _| s.air = air);
        });
    }

    pub fn join_wifi(&mut self, ssid: &str, psk: &str) {
        self.air.wrong.clear();
        self.air.busy = ssid.to_string();
        let s_name = ssid.to_string();
        let p = psk.to_string();
        let Some(h) = self.handle.clone() else { return };
        thread::spawn(move || {
            let ok = bridge::wifi_join(&s_name, &p);
            let mut next_air = bridge::poll_air(false);
            if ok && env::var("NAKAR_INSTALLER_MOCK_AIR").is_ok() {
                for n in &mut next_air.list {
                    n.connected = n.name == s_name;
                    if n.connected {
                        n.known = true;
                    }
                }
            }
            h.update(move |s, _| {
                s.air = next_air;
                s.air.busy.clear();
                if !ok {
                    s.air.wrong = s_name;
                } else {
                    s.wifi_ask.clear();
                    s.wifi_pass = TextEdit::new("");
                }
            });
        });
    }

    // ── Programs ────────────────────────────────────────────────────────────
    pub fn toggle_program(&mut self, id: &str) {
        if let Some(pos) = self.programs.iter().position(|p| p == id) {
            self.programs.remove(pos);
        } else {
            self.programs.push(id.to_string());
        }
    }

    // ── Disk & OwnDisk ──────────────────────────────────────────────────────
    pub fn reload_disks(&mut self) {
        self.disks = None;
        self.blind = false;
        let Some(h) = self.handle.clone() else { return };
        thread::spawn(move || {
            let res = bridge::load_disks();
            h.update(move |s, _| {
                if let Some((efi, tight, disks)) = res {
                    s.efi = efi;
                    s.tight = tight;
                    let before = s.drive.clone();
                    let pick_path = disks
                        .iter()
                        .find(|d| d.path == before)
                        .or_else(|| disks.iter().find(|d| d.ways.beside.is_some()))
                        .or_else(|| disks.iter().find(|d| d.ways.erase && !d.external))
                        .or_else(|| disks.first())
                        .map(|d| d.path.clone())
                        .unwrap_or_default();
                    s.disks = Some(disks);
                    let forced_way = env::var("NAKAR_INSTALLER_MOCK_WAY").ok().filter(|x| !x.is_empty());
                    s.pick_disk(&pick_path);
                    if let Some(w) = forced_way {
                        s.way = w;
                        if s.way == "own" && s.spaces.is_empty() {
                            s.own_apart();
                        }
                    }
                } else {
                    s.blind = true;
                }
            });
        });
    }

    pub fn disk(&self) -> Option<&DiskInfo> {
        self.disks.as_ref()?.iter().find(|d| d.path == self.drive)
    }

    pub fn pick_disk(&mut self, path: &str) {
        self.drive = path.to_string();
        self.piece.clear();
        self.leave.clear();
        self.spaces.clear();
        self.own_at = None;
        self.own_menu = None;
        if let Some(d) = self.disk() {
            self.way = if d.ways.beside.is_some() {
                "beside".into() // untranslated
            } else if d.parts.is_empty() && d.ways.erase {
                "erase".into() // untranslated
            } else {
                String::new()
            };
        } else {
            self.way.clear();
        }
    }

    pub fn room(&self) -> Option<&BesideInfo> {
        self.disk()?.ways.beside.as_ref()
    }

    pub fn leaves(&self) -> Option<&ReplaceInfo> {
        if self.way != "replace" {
            return None;
        }
        let rep = &self.disk()?.ways.replace;
        rep.iter()
            .find(|r| r.path == self.piece)
            .or_else(|| if rep.len() == 1 { rep.first() } else { None })
    }

    pub fn leaves_path(&self) -> &str {
        self.leaves().map_or("", |r| r.path.as_str())
    }

    pub fn windows_on_disk(&self) -> bool {
        self.disk().is_some_and(|d| d.parts.iter().any(|p| p.kind == "windows"))
    }

    pub fn any_windows_remaining(&self) -> bool {
        let Some(disks) = &self.disks else { return false };
        disks.iter().any(|d| {
            d.parts.iter().any(|p| {
                p.kind == "windows"
                    && !(d.path == self.drive
                        && (self.way == "erase"
                            || self.leaves().is_some_and(|l| l.path == p.path)
                            || (self.way == "own" && self.leave.iter().any(|x| x == &p.path))))
            })
        })
    }

    pub fn by_hand(&self) -> bool {
        self.efi && self.disk().is_some_and(|d| d.size >= self.tight)
    }

    pub fn mine_bytes(&self) -> u64 {
        let Some(d) = self.disk() else { return 0 };
        match self.way.as_str() {
            "beside" => self.room().map_or(0, |r| {
                r.least + (((r.most.saturating_sub(r.least)) as f64) * self.share).round() as u64
            }),
            "erase" => d.size,
            "replace" => self.leaves().map_or(0, |l| l.size),
            "own" => self.spaces.iter().map(|s| s.size).sum(),
            _ => 0,
        }
    }

    pub fn shared_bytes(&self) -> u64 {
        let Some(d) = self.disk() else { return 1 };
        if self.way == "beside"
            && let Some(rm) = self.room()
            && !rm.from.starts_with("free:")
            && let Some(p) = d.parts.iter().find(|p| p.path == rm.from)
        {
            return p.size.max(1);
        }
        d.size.max(1)
    }

    pub fn can_grip(&self) -> bool {
        self.way == "beside" && self.room().is_some_and(|r| r.most > r.least)
    }

    pub fn share_to(&mut self, mine: f64) {
        if let Some(rm) = self.room()
            && rm.most > rm.least
        {
            self.share = ((mine - rm.least as f64) / ((rm.most - rm.least) as f64)).clamp(0.0, 1.0);
        }
    }

    pub fn disk_line(&self, d: &DiskInfo) -> String {
        let nm = if d.name.is_empty() { say("Disk") } else { d.name.clone() };
        format!("{nm}, {}", fill("%1 GB", &[&gb_round(d.size).to_string()]))
    }

    pub fn system_name(&self, path: &str) -> String {
        self.disk()
            .and_then(|d| d.parts.iter().find(|p| p.path == path))
            .map(|p| if p.name.is_empty() { "Linux".into() } else { p.name.clone() }) // untranslated
            .unwrap_or_default()
    }

    pub fn disk_stays_label(&self) -> String {
        let Some(d) = self.disk() else { return String::new() };
        if self.way.is_empty() {
            return if self.windows_on_disk() { "Windows".into() } else { say("Files") }; // untranslated
        }
        if self.way == "beside"
            && let Some(rm) = self.room()
            && let Some(p) = d.parts.iter().find(|p| p.path == rm.from)
        {
            return piece_name(p);
        }
        say("The rest")
    }

    pub fn disk_options(&self) -> Vec<DiskOption> {
        let Some(d) = self.disk() else { return Vec::new() };
        let mut out = Vec::new();
        if self.room().is_some() {
            let win = self.windows_on_disk();
            out.push(DiskOption {
                id: "beside".into(), // untranslated
                path: String::new(),
                name: if win { say("Next to Windows") } else { say("In the unused space") },
                what: if win { say("You choose which one to open when you turn it on") } else { say("Nothing you have is touched") },
            });
        }
        for r in &d.ways.replace {
            let keeps_something = d.parts.iter().any(|p| {
                !r.remove.contains(&p.number) && matches!(p.kind.as_str(), "data" | "linux" | "windows")
            });
            if keeps_something {
                out.push(DiskOption {
                    id: "replace".into(), // untranslated
                    path: r.path.clone(),
                    name: fill("Replace %1", &[&self.system_name(&r.path)]),
                    what: say("Your other partitions stay"),
                });
            }
        }
        if d.ways.erase {
            out.push(DiskOption {
                id: "erase".into(), // untranslated
                path: String::new(),
                name: say("The whole disk"),
                what: if !d.parts.is_empty() { say("What there is now is erased") } else { say("It is empty: nothing gets lost") },
            });
        }
        if self.by_hand() {
            out.push(DiskOption {
                id: "own".into(), // untranslated
                path: String::new(),
                name: say("My way"),
                what: say("You share out the disk"),
            });
        }
        out
    }

    pub fn disk_trouble(&self) -> Option<(String, String)> {
        let d = self.disk()?;
        if self.room().is_some() || d.parts.is_empty() || self.way == "own" {
            return None;
        }
        let pair = match d.ways.reason.as_str() {
            "hibernated" => (
                say("Windows is only half turned off"),
                say("To keep it, start Windows, choose Restart (not Shut down), and start again from the USB."),
            ),
            "dirty" => (
                say("Windows needs to check its disk"),
                say("To keep it, start Windows once, let it finish, choose Restart, and come back."),
            ),
            "bitlocker" => (
                say("Windows has this disk locked with BitLocker"),
                say("To keep it, turn off device encryption in Windows (Settings, Privacy and security), wait until it finishes, and come back."),
            ),
            "room" => (
                say("There is not enough room to keep what you have"),
                say("NakarOS needs 20 GB. You can free up space in Windows and come back."),
            ),
            "old" => (
                say("From here it can only use the whole disk"),
                say("The computer started in its old mode. To keep Windows, restart, open the boot menu, and choose the USB that says UEFI."),
            ),
            "small" => (say("This disk is too small"), say("NakarOS needs 20 GB.")),
            _ => return None,
        };
        Some(pair)
    }

    pub fn loses_label(&self) -> String {
        let Some(d) = self.disk() else { return String::new() };
        match self.way.as_str() {
            "erase" => {
                if d.parts.is_empty() {
                    String::new()
                } else if self.windows_on_disk() {
                    "Windows".into() // untranslated
                } else if !d.name.is_empty() {
                    d.name.clone()
                } else {
                    say("Disk")
                }
            }
            "replace" => self.leaves().map(|l| self.system_name(&l.path)).unwrap_or_default(),
            "own" => d
                .parts
                .iter()
                .filter(|p| self.leave.iter().any(|x| x == &p.path) && matches!(p.kind.as_str(), "windows" | "linux" | "data"))
                .map(piece_name)
                .collect::<Vec<_>>()
                .join(", "),
            _ => String::new(),
        }
    }

    // OwnDisk mutations
    pub fn own_select(&mut self, start: u64) {
        self.own_at = Some(start);
        self.own_menu = None;
        if let Some(sp) = self.spaces.iter().find(|s| s.start == start) {
            let txt = if sp.size < model::GIB {
                format!("{:.1}", (sp.size as f64) / (model::GIB as f64))
            } else {
                gb_round(sp.size).to_string()
            };
            self.own_gb_edit = TextEdit::new(&txt);
        }
    }

    pub fn own_add_space(&mut self, start: u64) {
        let Some(disks) = self.disks.as_deref() else { return };
        let Some(d) = self.disk() else { return };
        if let Some(sp) = share_next(disks, d, &self.leave, &self.spaces, start) {
            let at = sp.start;
            self.spaces.push(sp);
            self.own_select(at);
        }
    }

    pub fn own_apart(&mut self) {
        let Some(disks) = self.disks.as_deref() else { return };
        let Some(d) = self.disk() else { return };
        self.spaces = share_apart(disks, d, &self.leave);
        self.own_at = None;
        self.own_menu = None;
    }

    pub fn own_remove_selected(&mut self) {
        let Some(at) = self.own_at else { return };
        if let Some(pos) = self.spaces.iter().position(|s| s.start == at) {
            self.spaces.remove(pos);
        } else if let Some(path) = self
            .disk()
            .and_then(|d| d.parts.iter().find(|p| p.start == at))
            .map(|p| p.path.clone())
        {
            if !self.leave.iter().any(|x| x == &path) {
                self.leave.push(path);
            }
        }
        self.own_at = None;
        self.own_menu = None;
    }

    pub fn own_apply_gb(&mut self, sp_idx: usize) {
        let Some(d) = self.disk().cloned() else { return };
        let raw = self.own_gb_edit.text.trim().replace(',', ".");
        if let Ok(gb) = raw.parse::<f64>()
            && gb > 0.0
        {
            let bytes = (gb * (model::GIB as f64)).round() as u64;
            self.spaces = share_resized(&d, &self.leave, &self.spaces, sp_idx, bytes);
            if let Some(sp) = self.spaces.get(sp_idx) {
                self.own_select(sp.start);
            }
        }
    }

    pub fn own_drag_space(&mut self, sp_idx: usize, target_bytes: u64) {
        let Some(d) = self.disk().cloned() else { return };
        self.spaces = share_dragged(&d, &self.leave, &self.spaces, sp_idx, target_bytes);
        if let Some(sp) = self.spaces.get(sp_idx) {
            self.own_select(sp.start);
        }
    }

    // ── Account ─────────────────────────────────────────────────────────────
    pub fn sync_login_from_person(&mut self) {
        let raw = self.person_edit.text.clone();
        self.user = blood::installer_login_name(&raw);
    }

    pub fn password_strength(&self) -> f32 {
        password_strength(&self.secret_edit.text)
    }

    pub fn finish_host_edit(&mut self) {
        let cleaned = self.host_edit.text.trim().trim_matches('-').to_string();
        self.host_edit = TextEdit::new(if cleaned.is_empty() { "nakaros" } else { &cleaned }); // untranslated
        self.naming_host = false;
    }

    // ── Validation & Titles (`shell.qml`, `Face.qml`) ───────────────────────
    pub fn problem(&self) -> String {
        match self.page() {
            "place" => if self.city().is_some() { String::new() } else { say("Choose your city") },
            "disk" => {
                if self.disks.is_none() {
                    if self.blind { say("The disks could not be read") } else { say("Looking at your disks…") }
                } else if self.disk().is_none() {
                    say("There is no disk to install on")
                } else if self.way.is_empty() || (self.way == "replace" && self.leaves().is_none()) {
                    say("Choose where to put it")
                } else if self.way == "own"
                    && let (Some(ds), Some(d)) = (self.disks.as_deref(), self.disk())
                {
                    match share_wrong(ds, d, &self.leave, &self.spaces) {
                        "old" => say("This disk can only be used whole: remove everything on it"),
                        "root" => say("A space for the system is missing"),
                        "start" => say("A space for the startup is missing"),
                        "tight" => say("Some space is too small"),
                        _ => String::new(),
                    }
                } else {
                    String::new()
                }
            }
            "you" => {
                let name = self.person_edit.text.trim();
                let user = blood::installer_login_name(name);
                if name.is_empty() {
                    say("Write your name")
                } else if user.is_empty() {
                    say("The name needs some letter from A to Z")
                } else if self.secret_edit.text.len() < 4 {
                    say("The password needs at least 4 characters")
                } else if self.secret_edit.text != self.again_edit.text {
                    say("Repeat the password")
                } else if !blood::installer_host_valid(&self.host_edit.text) {
                    say("The computer's name only takes letters, numbers, and dashes")
                } else {
                    String::new()
                }
            }
            _ => String::new(),
        }
    }

    pub fn titles(&self) -> (String, String) {
        let first_name = {
            let w = self.person_edit.text.trim().split_whitespace().next().unwrap_or("");
            if w.chars().count() > 14 {
                format!("{}…", w.chars().take(13).collect::<String>())
            } else {
                w.to_string()
            }
        };
        match self.page() {
            "language" => (String::new(), String::new()),
            "place" => (say("Where are you?"), say("Turn the world and touch your city, or search for it")),
            "keyboard" => (say("Try your keyboard"), String::new()),
            "connection" => {
                if self.air.connected() {
                    (say("You have internet"), say("Your drivers and programs will be downloaded while installing"))
                } else {
                    (say("Connect to the internet"), say("It brings your drivers and programs. You can also go on without it"))
                }
            }
            "computer" => {
                let has_nv = self.computer.as_ref().is_some_and(|c| c.nvidia);
                if !self.orbit_done {
                    (say("Checking your computer"), say("One moment"))
                } else if !has_nv {
                    (say("Everything works"), say("NakarOS already brings every driver your computer needs"))
                } else if self.nvidia {
                    let sub = if self.air.connected() {
                        say("The one for your NVIDIA is downloaded while installing. The rest already works")
                    } else {
                        say("The one for your NVIDIA will be added when there is internet. The rest already works")
                    };
                    (say("Only one driver is missing"), sub)
                } else {
                    (say("Everything works"), say("With what NakarOS already brings"))
                }
            }
            "cards" => (say("Which graphics card do you want to use?"), say("Your computer has two")),
            "programs" => {
                let n = self.programs.len();
                let sub = if n == 0 {
                    say("NakarOS already brings the basics. Add whatever you like")
                } else if self.air.connected() {
                    fill("%1 chosen, about %2 to download", &[&n.to_string(), &weight_label(shop_total_mb(&self.programs))])
                } else {
                    fill("%1 chosen. They need internet: without it, you will find them in the Store", &[&n.to_string()])
                };
                (say("Choose your programs"), sub)
            }
            "disk" => {
                if self.disks.is_none() {
                    (
                        say("Where do we install it?"),
                        if self.blind { say("The disks could not be read") } else { say("Looking at your disks…") },
                    )
                } else if let Some(d) = self.disk() {
                    if self.way == "own" {
                        let p = self.problem();
                        (say("Share out the disk"), if p.is_empty() { say("Everything is in order") } else { p })
                    } else {
                        let sub = if self.disks.as_ref().is_some_and(|ds| ds.len() > 1) {
                            String::new()
                        } else {
                            fill("On your disk %1", &[&self.disk_line(d)])
                        };
                        (say("Where do we install it?"), sub)
                    }
                } else {
                    (say("There is no disk to install on"), say("No disk was found besides the USB"))
                }
            }
            "you" => (say("Your account"), String::new()),
            "summary" => (
                if first_name.is_empty() { say("All set") } else { fill("All set, %1", &[&first_name]) },
                if self.plugged {
                    say("Nothing changes on your computer until you press Install")
                } else {
                    say("You are on battery: plug it in before installing")
                },
            ),
            "install" => (
                say("Installing NakarOS"),
                match self.stage.as_str() {
                    "start" => say("Getting ready"),
                    "shrink" => say("Making room next to Windows"),
                    "disk" => say("Preparing the disk"),
                    "recipe" => say("Writing down your choices"),
                    "copy" => say("Copying the system"),
                    "boot" => say("Preparing the start-up menu"),
                    "finish" => say("Last details"),
                    "programs" => say("Adding your programs"),
                    _ => String::new(),
                },
            ),
            "done" => (
                say("NakarOS is ready"),
                if self.any_windows_remaining() {
                    say("Restart and take out the USB when the screen turns off. When it starts, you can choose NakarOS or Windows")
                } else {
                    say("Restart and take out the USB when the screen turns off")
                },
            ),
            "failed" => {
                let why = match self.failure.as_ref().map(|f| f.error.as_str()).unwrap_or("") {
                    "changed" => say("The disk is not as it was when you chose. Look at it again before continuing; nothing has been touched."),
                    "gone" => say("The disk is no longer there. Check that it is connected; nothing has been touched."),
                    "shrink" => say("Windows could not make room. It has been left as it was: start it once, choose Restart, and try again."),
                    "disk" => say("The disk could not be prepared. If it happens again, the disk may be failing."),
                    "copy" => say("The system could not be copied whole. The USB may be damaged or the disk full. You can try again."),
                    "finish" => say("The system was copied, but the last step failed. You can try again."),
                    _ => say("Something unexpected happened. You can try again"),
                };
                (say("It could not be finished"), why)
            }
            _ => (String::new(), String::new()),
        }
    }

    pub fn summary_value(&self, id: &str) -> String {
        match id {
            "language" => lang_name(&self.tongue).to_string(),
            "place" => self.city().map(|c| c.city.clone()).unwrap_or_else(|| "—".into()),
            "keyboard" => self.board_label(&self.layout, &self.variant),
            "connection" => {
                if self.air.wired {
                    say("Network cable")
                } else if !self.air.connected_name().is_empty() {
                    self.air.connected_name().to_string()
                } else {
                    said("No connection", "installer")
                }
            }
            "computer" => {
                let has_nv = self.computer.as_ref().is_some_and(|c| c.nvidia);
                if !has_nv || self.calm {
                    say("Everything works")
                } else if self.nvidia {
                    say("NVIDIA's own")
                } else {
                    say("The open-source one")
                }
            }
            "cards" => {
                if self.calm {
                    say("Only one")
                } else if self.power {
                    say("The powerful one")
                } else {
                    said("Both", "graphics cards")
                }
            }
            "programs" => match self.programs.len() {
                0 => say("None more"),
                1 => say("1 program"),
                n => fill("%1 programs", &[&n.to_string()]),
            },
            "disk" => {
                let los = self.loses_label();
                if !los.is_empty() {
                    fill("%1 is erased", &[&los])
                } else {
                    fill("%1 GB for NakarOS", &[&gb_round(self.mine_bytes()).to_string()])
                }
            }
            "you" => self.person_edit.text.trim().split_whitespace().next().unwrap_or("—").to_string(),
            _ => String::new(),
        }
    }

    // ── Running the installation ────────────────────────────────────────────
    pub fn begin_install(&mut self) {
        self.confirm_erase = false;
        let Some(d) = self.disk().cloned() else { return };
        self.sync_login_from_person();
        let comp = self.computer.clone().unwrap_or_default();
        let spaces_json: Vec<Value> = if self.way == "own" {
            self.spaces
                .iter()
                .map(|sp| json!({"use": sp.use_kind, "start": sp.start, "size": sp.size, "format": sp.format}))
                .collect()
        } else {
            Vec::new()
        };
        let answers = json!({
            "disk": {
                "disk": self.drive,
                "seal": d.seal,
                "way": self.way,
                "piece": self.piece,
                "size": self.mine_bytes(),
                "encrypt": self.encrypt && self.way != "own",
                "leave": if self.way == "own" { self.leave.clone() } else { Vec::new() },
                "spaces": spaces_json,
            },
            "person": {
                "name": self.person_edit.text.trim(),
                "user": self.user,
                "host": self.host_edit.text.trim(),
                "password": self.secret_edit.text,
                "color": self.color,
                "photo": "",
                "zone": self.zone,
                "locale": format!("{}.UTF-8", self.locale()),
                "formats": format!("{}.UTF-8", self.written_formats()),
                "layout": self.layout,
                "variant": self.variant,
            },
            "computer": {
                "nvidia": comp.nvidia && self.nvidia && !self.calm,
                "power": comp.two && self.power && !self.calm,
                "calm": comp.calm && self.calm,
            },
            "programs": self.programs,
        });

        self.progress = 0.0;
        self.stage = "start".into(); // untranslated
        self.eta_min = -1;
        self.began = Some(Instant::now());
        self.failure = None;
        self.missing.clear();
        self.old_pid = self.state_pid;
        self.show_page("install"); // untranslated

        let payload = answers.to_string();
        if let Some(h) = self.handle.clone() {
            thread::spawn(move || {
                let res = bridge::start_install_process(payload);
                if let Err(stderr) = res {
                    thread::sleep(Duration::from_millis(900));
                    h.update(move |s, _| {
                        if s.page() == "install" && s.failure.is_none() {
                            s.failure = Some(FailureInfo {
                                error: "other".into(), // untranslated
                                detail: stderr,
                            });
                            s.show_page("failed"); // untranslated
                        }
                    });
                }
            });
        }
        self.start_progress_poller();
    }

    fn start_progress_poller(&self) {
        let Some(h) = self.handle.clone() else { return };
        let run_dir = self.run_dir.clone();
        thread::spawn(move || loop {
            thread::sleep(Duration::from_millis(600));
            let val = bridge::read_progress_file(&run_dir);
            let done_flag = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
            let flag2 = done_flag.clone();
            h.update(move |s, _| {
                if s.page() != "install" {
                    flag2.store(true, std::sync::atomic::Ordering::Relaxed);
                    return;
                }
                if let Some(v) = val {
                    let pid = v.get("pid").and_then(Value::as_u64).unwrap_or(0);
                    s.state_pid = pid;
                    if pid == s.old_pid && pid != 0 {
                        return;
                    }
                    let st = v.get("state").and_then(Value::as_str).unwrap_or("");
                    if st == "failed" {
                        s.failure = Some(FailureInfo {
                            error: v.get("error").and_then(Value::as_str).unwrap_or("other").into(),
                            detail: v.get("detail").and_then(Value::as_str).unwrap_or("").into(),
                        });
                        s.show_page("failed"); // untranslated
                        flag2.store(true, std::sync::atomic::Ordering::Relaxed);
                        return;
                    }
                    if let Some(stg) = v.get("stage").and_then(Value::as_str) {
                        s.stage = stg.to_string();
                    }
                    let done = v.get("done").and_then(Value::as_f64).unwrap_or(0.0);
                    s.progress = done.clamp(0.0, 1.0) as f32;
                    let active = matches!(s.stage.as_str(), "copy" | "programs");
                    let spent = s.began.map_or(0.0, |b| b.elapsed().as_secs_f64());
                    let est = blood::installer_eta_minutes(done, spent, active);
                    if est > 0 || !active {
                        s.eta_min = est;
                    }
                    if st == "done" {
                        s.later = v.get("later").and_then(Value::as_bool).unwrap_or(false);
                        s.missing = v
                            .get("missing")
                            .and_then(Value::as_array)
                            .map(|a| a.iter().filter_map(Value::as_str).map(ToString::to_string).collect())
                            .unwrap_or_default();
                        s.progress = 1.0;
                        s.show_page("done"); // untranslated
                        flag2.store(true, std::sync::atomic::Ordering::Relaxed);
                    }
                }
            });
            if done_flag.load(std::sync::atomic::Ordering::Relaxed) {
                break;
            }
        });
    }

    // ── Keyboard shortcuts ──────────────────────────────────────────────────
    pub fn handle_key(&mut self, ev: &KeyEvent, tx: &mut Tx) -> bool {
        if self.confirm_erase {
            if ev.key == Key::Escape {
                self.confirm_erase = false;
                return true;
            }
            if ev.key == Key::Enter {
                self.begin_install();
                return true;
            }
            return true;
        }
        if ev.key == Key::Escape {
            if self.steps_menu_open { self.steps_menu_open = false; return true; }
            if self.city_open { self.city_open = false; return true; }
            if self.kb_open { self.kb_open = false; return true; }
            if self.disk_menu_open { self.disk_menu_open = false; return true; }
            if self.own_menu.is_some() { self.own_menu = None; return true; }
            if self.naming_host { self.finish_host_edit(); return true; }
        }
        if ev.mods.alt {
            if ev.key == Key::Right {
                self.next(tx);
                return true;
            }
            if ev.key == Key::Left && self.step < self.asked() && self.step > 0 {
                self.go(self.step - 1);
                return true;
            }
        }

        let any_input = self.city_search.focused
            || self.kb_search.focused
            || self.tried_edit.focused
            || self.wifi_pass.focused
            || self.own_gb_edit.focused
            || self.person_edit.focused
            || self.secret_edit.focused
            || self.again_edit.focused
            || self.host_edit.focused;
        if any_input {
            return false;
        }

        match self.page() {
            "language" => {
                let all = self.offered_langs();
                let idx = all.iter().position(|l| l.id == self.tongue).unwrap_or(0);
                if ev.key == Key::Up && idx > 0 {
                    let id = all[idx - 1].id.clone();
                    self.speak(&id);
                    return true;
                }
                if ev.key == Key::Down && idx + 1 < all.len() {
                    let id = all[idx + 1].id.clone();
                    self.speak(&id);
                    return true;
                }
            }
            "place" => match ev.key {
                Key::Left => { self.spin_x -= 0.25; return true; }
                Key::Right => { self.spin_x += 0.25; return true; }
                Key::Up => { self.spin_y = (self.spin_y + 0.2).clamp(-1.2, 1.2); return true; }
                Key::Down => { self.spin_y = (self.spin_y - 0.2).clamp(-1.2, 1.2); return true; }
                _ => {}
            },
            "disk" if self.can_grip() => match ev.key {
                Key::Left => { self.share_to(self.mine_bytes() as f64 + model::GIB as f64); return true; }
                Key::Right => { self.share_to((self.mine_bytes() as f64 - model::GIB as f64).max(0.0)); return true; }
                _ => {}
            },
            _ => {}
        }
        false
    }
}

fn pearl_shape(s: &App, w: f32, h: f32) -> (f32, f32, f32, f32) {
    let low = h.max(w * 0.5) * 0.9;
    let horizon = (w * 0.5, h * 0.83 + low, low, 0.8);
    let compact = w < 720.0;
    match s.page() {
        "language" => {
            if compact {
                (w * 0.5, h * 0.26, h * 0.14, 0.0)
            } else {
                (w * 0.5 - 220.0, h * 0.52, h * 0.24, 0.0)
            }
        }
        "place" => (w * 0.5, h * 0.545, h * 0.29 * s.globe_zoom, 0.0),
        "keyboard" | "programs" => horizon,
        "connection" => (w * 0.5, h * 0.265, h * 0.06, 0.0),
        "computer" => (w * 0.5, h * 0.42, h * 0.08, 0.0),
        "cards" => (w * 0.5, h * 0.33, h * 0.05, 0.0),
        "disk" => {
            if s.way == "own" {
                horizon
            } else if h < 580.0 {
                (w * 0.5, h * 0.37, (h * 0.13).clamp(42.0, 115.0), 0.0)
            } else {
                (w * 0.5, h * 0.36, (h * 0.16).clamp(54.0, 145.0), 0.0)
            }
        }
        "you" => {
            if compact {
                (w * 0.5, h * 0.24, h * 0.09, 0.0)
            } else {
                (w * 0.5 - 220.0, h * 0.42, h * 0.135, 0.0)
            }
        }
        "summary" => (w * 0.5, h * 0.265, h * 0.058, 0.0),
        "install" => (w * 0.5, h * 0.48, h * 0.24, 0.0),
        "done" => (w * 0.5, h * 0.50, h * 0.19, 0.0),
        "failed" => (w * 0.5, h * 0.31, h * 0.08, 0.0),
        _ => (w * 0.5, h * 0.5, h * 0.2, 0.0),
    }
}

fn view(s: &App, cx: &mut Cx<App>) -> El {
    let (w, h) = cx.window_size();
    s.last_size.set((w, h));
    let page = s.page();
    let (px, py, pr, dim) = pearl_shape(s, w, h);

    // 1. Live GPU Pearl ocean backdrop
    let mut root = el()
        .key("inst-root")
        .size(w, h)
        .fill(ink::night())
        .child(render_pearl_backdrop(s, w, h, px, py, pr, dim));

    // 2. Nako sitting on top of the Pearl (+ greeting bubble on Language step)
    let (title_s, sub_s) = s.titles();
    let nako_home = matches!(page, "language" | "place" | "you" | "summary" | "install" | "done" | "failed")
        || (page == "disk" && dim < 0.01);
    if nako_home {
        let n_sz = match page {
            "language" | "done" => 80.0,
            "place" => 66.0,
            "install" => 62.0,
            _ => 54.0,
        };
        let tone = if matches!(page, "you" | "summary" | "install" | "done") {
            ink::tint_color(&s.color)
        } else {
            ink::red()
        };
        let ny = if page == "install" {
            let level = 0.1 + 0.9 * s.progress;
            let wave = (level * 2.1 - 1.05).clamp(-0.9, 1.0);
            py - wave * pr - n_sz * 1.15
        } else {
            py - pr - n_sz * 1.15
        };
        let clear_of_title = title_s.is_empty() || ny >= 86.0;
        if ny > -20.0 && clear_of_title {
            let nako_el = s.nako.view(n_sz, "normal", tone, false); // untranslated
            root = root.child(
                el().key("inst-nako")
                    .absolute(px - n_sz * 0.92, ny)
                    .child(nako_el),
            );
            if page == "language" && !s.bubble_text.is_empty() {
                root = root.child(
                    row()
                        .absolute(px - 70.0, (ny - 42.0).max(16.0))
                        .w(140.0)
                        .justify_center()
                        .child(
                            el().h(38.0)
                                .px(18.0)
                                .radius(19.0)
                                .fill(ink::foam())
                                .center()
                                .child(text(s.bubble_text.clone()).font(font(16.0, 680.0)).color(ink::deep())),
                        ),
                );
            }
        }
    }

    // 3. Active step screen
    let step_el = match page {
        "language" => render_language(s, w, h),
        "place" => render_place(s, w, h, px, py, pr),
        "keyboard" => render_keyboard(s, w, h),
        "connection" => render_internet(s, w, h),
        "computer" => render_drivers(s, w, h),
        "cards" => render_cards(s, w, h),
        "programs" => render_programs(s, w, h),
        "disk" => render_disk(s, w, h, px, py, pr),
        "you" => render_you(s, w, h, px, py, pr),
        "summary" => render_summary(s, w, h),
        "install" => render_install(s, w, h),
        "done" => render_done(s, w, h),
        "failed" => render_failed(s, w, h),
        _ => el(),
    };
    root = root.child(step_el);

    // 4. Centered step Title + Subtitle at top (`y = 28`)
    if !title_s.is_empty() {
        let tw = (w - 300.0).max(240.0);
        let mut hdr = col()
            .absolute((w - tw) * 0.5, 28.0)
            .w(tw)
            .items_center()
            .gap(6.0)
            .child(text(title_s).font(title_font(s, if w < 640.0 { 24.0 } else { 32.0 })).color(ink::foam()));
        if !sub_s.is_empty() {
            hdr = hdr.child(text(sub_s).font(font(15.0, 500.0)).color(ink::dim()).wrap().max_w(tw));
        }
        root = root.child(hdr);
    }

    // 5. Top-left Steps pill (`%1 of %2`) + top-right Try NakarOS first / window drag
    let asked = s.asked();
    if s.step < asked {
        let lbl = fill("%1 of %2", &[&(s.step + 1).to_string(), &asked.to_string()]);
        root = root.child(
            el().absolute(24.0, 24.0).child(pill(
                "inst-where",
                "",
                lbl,
                "chev",
                "",
                true,
                40.0,
                |s, _| s.steps_menu_open = !s.steps_menu_open,
            )),
        );
    }
    if s.step < asked || page == "install" {
        let try_lbl = if page == "install" {
            say("Try NakarOS meanwhile")
        } else {
            say("Try NakarOS first")
        };
        let mut tr_row = row().gap(8.0).center_y();
        if s.fullscreen_mode || w >= 640.0 {
            tr_row = tr_row.child(pill("inst-try", "", try_lbl, "", "", true, 40.0, |_, tx| tx.minimize()));
        }
        if !s.fullscreen_mode && page != "install" {
            tr_row = tr_row.child(pill("inst-close", "close", String::new(), "", "", true, 40.0, |_, tx| tx.quit()));
        }
        root = root.child(
            row()
                .absolute(w - 340.0, 24.0)
                .w(316.0)
                .justify_end()
                .child(tr_row),
        );
    }

    // 6. Bottom navigation pills (`Back` + `Next`/`Install`/`Restart`/`Try again`)
    if page != "install" {
        let prob = s.problem();
        if !prob.is_empty() && page == "you" {
            root = root.child(
                row()
                    .absolute(0.0, h - 88.0)
                    .w(w)
                    .justify_center()
                    .child(text(prob.clone()).font(font(13.5, 520.0)).color(ink::dim())),
            );
        }
        let go_kind = if page == "summary" && !s.loses_label().is_empty() { "bad" } else { "go" }; // untranslated
        let go_label = match page {
            "summary" => say("Install"),
            "done" => say("Restart"),
            "failed" => say("Try again"),
            _ if s.returning => said("Done", "installer"),
            "connection" if !s.air.connected() => say("Go on without internet"),
            _ => say("Next"),
        };
        let mut nav = row().gap(12.0).center_y();
        if s.step > 0 && s.step < asked {
            nav = nav.child(pill("inst-back", "back", say("Back"), "", "", true, 46.0, |s, _| {
                if s.step > 0 {
                    s.go(s.step - 1);
                }
            }));
        }
        nav = nav.child(pill("inst-next", "", go_label, "", go_kind, prob.is_empty(), 46.0, |s, tx| s.next(tx)));
        root = root.child(
            row()
                .absolute(0.0, h - 72.0)
                .w(w)
                .justify_center()
                .child(nav),
        );
    }

    // 7. Steps dropdown menu
    if s.steps_menu_open {
        let rows: Vec<MenuRow> = s
            .step_defs()
            .into_iter()
            .enumerate()
            .map(|(i, st)| MenuRow {
                id: i.to_string(),
                name: st.name,
                detail: String::new(),
                on: i == s.step,
                off: i > s.reached,
                done: i < s.reached && i != s.step,
            })
            .collect();
        root = root.child(render_menu0("inst-steps-m", 24.0, 72.0, 260.0, 460.0, &rows, |s, id, _| {
            if let Ok(n) = id.parse::<usize>() {
                s.go(n);
            }
        }));
    }

    // 8. Erase confirmation modal (`ask` in Face.qml)
    if s.confirm_erase {
        let loses = s.loses_label();
        let body = if s.way == "erase" {
            say("Everything on this disk is lost: systems, documents, and photos. It cannot be undone.")
        } else {
            say("Everything inside is lost: programs, documents, and photos. It cannot be undone.")
        };
        let bw = 440.0f32.min((w - 40.0).max(280.0));
        root = root.child(
            el().key("inst-ask-bg")
                .absolute(0.0, 0.0)
                .size(w, h)
                .fill(Color::srgba_u8(0x00, 0x0C, 0x10, 0xA6))
                .center()
                .on_press(|s: &mut App| s.confirm_erase = false)
                .child(
                    col()
                        .w(bw)
                        .padding(26.0)
                        .gap(12.0)
                        .radius(28.0)
                        .fill(ink::panel())
                        .border(1.0, ink::line())
                        .shadow(12.0, 36.0, Color::BLACK.alpha(0.5))
                        .on_press(|_: &mut App| {})
                        .child(text(fill("Erase %1?", &[&loses])).font(title_font(s, 24.0)).color(ink::foam()).wrap().w(bw - 52.0))
                        .child(text(body).font(font(15.0, 480.0)).color(ink::dim()).wrap().w(bw - 52.0))
                        .child(
                            row()
                                .w(bw - 52.0)
                                .pt(8.0)
                                .gap(10.0)
                                .justify_end()
                                .child(pill("ask-no", "", say("Cancel"), "", "", true, 42.0, |s, _| s.confirm_erase = false))
                                .child(pill("ask-yes", "", say("Erase and install"), "", "bad", true, 42.0, |s, _| s.begin_install())),
                        ),
                ),
        );
    }

    window::edges(root)
}

fn keys(s: &mut App, ev: &KeyEvent, tx: &mut Tx) -> bool {
    s.handle_key(ev, tx)
}

fn leave(s: &mut App, _tx: &mut Tx) -> CloseResponse {
    if s.page() == "install" {
        CloseResponse::Defer
    } else {
        s.nako.leave();
        CloseResponse::Close
    }
}

pub fn main() {
    let spec = AppSpec {
        on_key: Some(keys),
        ..AppSpec::new(say("Install NakarOS"), (1200.0, 800.0), App::default_empty, view)
    };
    window::run("org.nakar.installer", spec, App::new, leave); // untranslated
}

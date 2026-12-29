//! The Settings window drawn with Rune, in place of Quickshell. A trial: Home, Sound and Displays are here; the rest still opens the usual Settings.
//! It talks to the same engine (`nakar settings listen`) and reads the same theme and the same translations.
#![forbid(unsafe_code)]

mod engine;
mod icons;
mod pages;
mod parts;
mod search;
mod theme;
mod words;

use engine::{Engine, Told};
use rune::{AppHandle, AppSpec, Key, KeyEvent, TextEdit, Tx, WindowOptions};
use serde_json::{Value, json};
use std::collections::HashMap;
use theme::Theme;
use words::{fill, say, said};

pub struct Pick { from: String, all: Vec<(String, bool)>, act: Box<dyn Fn(&mut App, usize)> }

pub struct App {
    theme: Theme,
    title_font: String,
    engine: Option<Engine>,
    handle: Option<AppHandle<App>>,
    page: &'static str,
    past: Vec<&'static str>,
    ahead: Vec<&'static str>,
    /// Each area as the computer has it.
    real: HashMap<String, Value>,
    /// What waits for "Save changes" in Displays: the whole list of displays, and what changes of the night light.
    displays: Option<Value>,
    night: Value,
    monitor: String,
    /// Seconds left to say that the new displays look good.
    guard: u32,
    round: u32,
    held: Option<(String, f32)>,
    /// What a slider was let go at, until the engine answers: it does not jump back meanwhile.
    sent: Option<(String, f32)>,
    query: TextEdit,
    hit: usize,
    found: String,
    pick: Option<Pick>,
    toast: Option<(String, bool)>,
    toasts: u64,
    recent: Vec<(&'static str, String)>,
    follow: u64,
    listen: u64,
    level: f32,
}

impl App {
    fn new() -> App {
        let theme = Theme::read();
        App {
            title_font: theme.title_family(), theme, engine: None, handle: None, page: "startup", past: vec![], ahead: vec![],
            real: HashMap::new(), displays: None, night: json!({}), monitor: String::new(), guard: 0, round: 0, held: None, sent: None,
            query: TextEdit::new(""), hit: 0, found: String::new(), pick: None, toast: None, toasts: 0, recent: vec![], follow: 0, listen: 0, level: 0.0,
        }
    }
    fn area(&self, name: &str) -> &Value { self.real.get(name).unwrap_or(&Value::Null) }
    fn ask(&self, what: &str, with: Value) -> u64 { self.engine.as_ref().map_or(0, |e| e.ask(what, with)) }

    // ---- sliders ----
    fn held(&self, key: &str) -> Option<f32> {
        [&self.held, &self.sent].into_iter().flatten().find(|(k, _)| k == key).map(|(_, v)| *v)
    }
    fn hold(&mut self, key: &str, v: f32) { self.sent = None; self.held = Some((key.to_owned(), v)); }
    fn let_go(&mut self, key: &str) -> Option<f32> {
        let (k, v) = self.held.take()?;
        if k != key { return None; }
        self.sent = Some((k, v));
        Some(v)
    }

    // ---- where one is ----
    fn go(&mut self, page: &'static str) {
        if page == self.page { return; }
        self.past.push(self.page);
        self.ahead.clear();
        self.enter(page);
    }
    fn back(&mut self) { if let Some(p) = self.past.pop() { self.ahead.push(self.page); self.enter(p); } }
    fn forward(&mut self) { if let Some(p) = self.ahead.pop() { self.past.push(self.page); self.enter(p); } }
    fn enter(&mut self, page: &'static str) {
        self.page = page;
        self.found.clear();
        self.pick = None;
        self.hush();
        if self.follow != 0 { if let Some(e) = &self.engine { e.cancel(self.follow); } self.follow = 0; }
        match page {
            "startup" => { self.ask("startup.summary", json!({})); }
            "sound" => { self.ask("sound.show", json!({})); self.follow = self.ask("sound.follow", json!({})); }
            "screens" => { self.ask("screens.show", json!({})); }
            _ => {}
        }
    }
    /// The microphone is only heard while it is being tried.
    fn hush(&mut self) {
        if self.listen != 0 { if let Some(e) = &self.engine { e.cancel(self.listen); } }
        self.listen = 0;
        self.level = 0.0;
    }

    fn noted(&mut self, page: &'static str, what: String) {
        self.recent.retain(|(p, w)| !(*p == page && *w == what));
        self.recent.insert(0, (page, what));
        self.recent.truncate(4);
    }
    fn notice(&mut self, what: String, bad: bool) {
        self.toast = Some((what, bad));
        self.toasts += 1;
        let (n, Some(h)) = (self.toasts, self.handle.clone()) else { return };
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(if bad { 6000 } else { 2600 }));
            h.update_if(move |s, _| s.toasts == n && s.toast.take().is_some());
        });
    }

    // ---- changes ----
    fn sound(&mut self, action: &str, with: Value, what: &str) {
        self.ask(&format!("sound.{action}"), with);
        self.noted("sound", say(what));
    }
    fn unsaved(&self) -> usize {
        let was = &self.area("screens")["outputs"];
        let displays = self.displays.as_ref().and_then(Value::as_array).map_or(0, |now| now.iter().zip(was.as_array().into_iter().flatten())
            .map(|(a, b)| ["enabled", "primary", "currentModeId", "scale", "rotation"].iter().filter(|k| a[**k] != b[**k]).count()).sum());
        displays + self.night.as_object().map_or(0, |o| o.len())
    }
    fn night_now(&self, what: &str) -> &Value {
        let v = &self.night[what];
        if v.is_null() { &self.area("screens")["nightlight"][what] } else { v }
    }
    /// Putting something back the way it was is not a change.
    fn night_to(&mut self, what: &str, v: Value) {
        let same = self.area("screens")["nightlight"][what] == v;
        let o = self.night.as_object_mut().unwrap();
        if same { o.remove(what); } else { o.insert(what.into(), v); }
    }
    fn outputs(&self) -> &Value { self.displays.as_ref().unwrap_or(&self.area("screens")["outputs"]) }
    fn output_to(&mut self, what: &str, v: Value) {
        let mut all = self.outputs().clone();
        let name = self.monitor().to_owned();
        for o in all.as_array_mut().into_iter().flatten() {
            if o["name"] == name.as_str() { o[what] = v.clone(); }
            else if what == "primary" { o[what] = json!(false); }
        }
        self.displays = (all != self.area("screens")["outputs"]).then_some(all);
    }
    fn monitor(&self) -> &str {
        let all = self.outputs().as_array().map_or(&[][..], Vec::as_slice);
        all.iter().filter_map(|o| o["name"].as_str()).find(|n| *n == self.monitor)
            .or_else(|| all.first().and_then(|o| o["name"].as_str())).unwrap_or("")
    }
    fn save(&mut self) {
        if self.night.as_object().is_some_and(|o| !o.is_empty()) {
            let mut n = std::mem::replace(&mut self.night, json!({}));
            // The hours go together, and only mean something with their mode
            if !n["from"].is_null() || !n["to"].is_null() {
                for k in ["from", "to"] { if n[k].is_null() { n[k] = self.area("screens")["nightlight"][k].clone(); } }
                n["mode"] = json!("schedule");
            }
            self.ask("screens.lighting", n);
            self.noted("screens", say("Night light"));
        }
        if let Some(all) = self.displays.take() {
            self.ask("screens.apply", json!({"outputs": all, "timeoutSec": 15}));
            self.noted("screens", say("Displays"));
        }
    }
    fn discard(&mut self) {
        self.displays = None;
        self.night = json!({});
        self.ask("screens.lighting_preview", json!({}));
    }
    fn watch_displays(&mut self) {
        self.guard = 15;
        self.round += 1;
        let round = self.round;
        let Some(h) = self.handle.clone() else { return };
        std::thread::spawn(move || for _ in 0..15 {
            std::thread::sleep(std::time::Duration::from_secs(1));
            h.update_if(move |s, _| {
                if s.guard == 0 || s.round != round { return false; }
                s.guard -= 1;
                if s.guard == 0 { s.ask("screens.show", json!({})); }
                true
            });
        });
    }

    fn heard(&mut self, told: Told) {
        match told {
            Told::News(area, v) => { self.real.insert(area, v); }
            Told::Piece(what, v) if what == "sound.listen" => self.level = v.as_f64().unwrap_or(0.0) as f32,
            Told::Piece(what, v) if what == "sound.follow" => { self.real.insert("sound".into(), v); }
            Told::Piece(..) => {}
            Told::Answer(what, v) => {
                let (area, action) = what.split_once('.').unwrap_or((&what, ""));
                if v["ok"] != true {
                    self.sent = None;
                    if action != "listen" && action != "follow" { self.notice(v["error"].as_str().unwrap_or(&what).to_owned(), true); }
                    return;
                }
                let d = v["data"].clone();
                match (area, action) {
                    ("sound", "listen" | "follow" | "test_speaker") | ("screens", "lighting_preview") => return,
                    ("screens", "apply") => { self.watch_displays(); self.ask("screens.show", json!({})); }
                    ("screens", "confirm" | "undo") => { self.guard = 0; self.ask("screens.show", json!({})); }
                    ("screens", "brightness") => {
                        for of in ["screens", "startup"] { if let Some(a) = self.real.get_mut(of) { a["brightness"] = d.clone(); } }
                    }
                    ("screens", "lighting") => { self.real.insert("screens".into(), d); self.notice(say("Changes saved"), false); }
                    _ => {
                        if area == "sound" && let Some(o) = d["outputs"].as_array().and_then(|l| l.iter().find(|o| o["default"] == true))
                            && let Some(a) = self.real.get_mut("startup") {
                            a["sound"] = json!({"muted": o["muted"], "volume": o["volume"], "outputName": o["description"]});
                        }
                        self.real.insert(area.to_owned(), d);
                    }
                }
                self.sent = None;
            }
        }
    }
}

fn keys(s: &mut App, e: &KeyEvent, tx: &mut Tx) -> bool {
    match &e.key {
        Key::Left if e.mods.alt => s.back(),
        Key::Right if e.mods.alt => s.forward(),
        Key::Command(c) if *c == 'f' => tx.focus("search", true),
        Key::Command(c) if *c == 's' => s.save(),
        Key::Command(c) if *c == 'q' => tx.quit(),
        _ => return false,
    }
    true
}

/// For the pictures and the measures, which have no loop yet: everything is there before the first frame.
fn at_once(s: &mut App, page: &'static str) {
    let (to, from) = std::sync::mpsc::channel();
    s.engine = Engine::start(move |t| { let _ = to.send(t); }).ok();
    for what in ["startup.summary", "screens.show", "sound.show", "system.show"] { s.ask(what, json!({})); }
    for _ in 0..4 { if let Ok(t) = from.recv_timeout(std::time::Duration::from_secs(5)) { s.heard(t); } }
    s.page = page;
}

fn main() {
    let first = Theme::read();
    let spec = AppSpec::<App> {
        fonts: first.fonts(),
        families: (first.family(), "ui-monospace"),
        min_size: Some((420.0, 360.0)),
        on_key: Some(keys),
        scenes: &[
            ("home", |s| at_once(s, "startup")),
            ("sound", |s| at_once(s, "sound")),
            ("screens", |s| at_once(s, "screens")),
            ("unsaved", |s| { at_once(s, "screens"); s.night_to("on", json!(true)); s.night_to("temperature", json!(3500)); }),
            ("search", |s| { at_once(s, "sound"); s.query = TextEdit::new("la pantalla se ve borrosa"); }),
            ("found", |s| { at_once(s, "screens"); s.found = "scale".into(); }),
        ],
        ..AppSpec::new(said("Settings", ""), (1240.0, 820.0), App::new, pages::view)
    };
    rune::set_app_id("org.nakar.settings");
    let app = rune::App::new(spec).window_options(WindowOptions::default().borderless(true));
    let handle = app.handle();
    app.init(move || {
        let mut s = App::new();
        let to = handle.clone();
        match Engine::start(move |t| to.update(move |s: &mut App, _| s.heard(t))) {
            Ok(e) => s.engine = Some(e),
            Err(e) => s.toast = Some((e.to_string(), true)),
        }
        s.handle = Some(handle);
        for what in ["startup.summary", "system.show"] { s.ask(what, json!({})); }
        s.ask("screens.show", json!({}));
        let wanted = std::env::args().skip(1).find_map(|a| pages::PAGES.iter().find(|p| p.id == a).map(|p| p.id));
        if let Some(p) = wanted { s.enter(p); }
        s
    }).run();
}

pub fn gigas(bytes: &Value) -> String {
    let n = format!("{:.1}", bytes.as_f64().unwrap_or(0.0) / 1_073_741_824.0);
    fill("%1 GB", &[&if say("Sound") == "Sound" { n } else { n.replace('.', ",") }])
}

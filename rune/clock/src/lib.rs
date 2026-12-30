//! Clock (`nakar app clock`): alarms, timers and a stopwatch. They are set and seen here, and ring on the desktop (base/Alarms.qml), which reads
//! the same file: this window can be closed. What only counts is in Blood (blood/nakar/clock.blood).
#![deny(unsafe_code)]

mod alarms;
mod sheet;
mod timers;
mod watch;

use nakar_kit::{Kit, blood, parts::*, place, state, window, words::{fill, said, say}};
use rune::{AppSpec, CloseResponse, Color, Cx, El, Key, KeyEvent, TextEdit, Tx, WakeKey, col, el, row, text, tok::TextStyle};
use serde_json::{Value, json};
use std::{ops::{Deref, DerefMut}, path::PathBuf, time::{SystemTime, UNIX_EPOCH}};

/// Its name in the order (`nakar app clock timer`), its sign and its words.
const PAGES: [(&str, &str, &str); 3] = [("alarmList", "bell", "Alarms"), ("timer", "timer", "Timer"), ("stopwatch", "clock", "Stopwatch")];
const TICK: WakeKey = WakeKey::new(1);

pub struct App {
    kit: Kit<App>,
    page: &'static str,
    /// Now, in milliseconds. It only moves as often as it is seen.
    now: i64,
    /// clock.json, whole: also the reminders, that are not shown here.
    saved: Value,
    sheet: Option<sheet::Sheet>,
}
impl Deref for App {
    type Target = Kit<App>;
    fn deref(&self) -> &Kit<App> { &self.kit }
}
impl DerefMut for App { fn deref_mut(&mut self) -> &mut Kit<App> { &mut self.kit } }

pub fn list(v: &Value) -> &[Value] { v.as_array().map_or(&[], Vec::as_slice) }
pub fn word(v: &Value) -> &str { v.as_str().unwrap_or("") }
pub fn num(v: &Value) -> i64 { v.as_f64().unwrap_or(0.0) as i64 }
fn file() -> PathBuf { state::config().join("clock.json") }
fn now() -> i64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64) }
pub fn comma() -> bool { place::here().point() == "," }

impl App {
    fn new() -> App {
        let mut s = App { kit: Kit::default(), page: PAGES[0].0, now: now(), saved: json!({}), sheet: None };
        s.read();
        s
    }
    /// What is half written, or is not understood, does not take the place of what is known.
    fn read(&mut self) {
        if let Some(v) = std::fs::read(file()).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()).filter(Value::is_object) { self.saved = v; }
    }
    /// A change goes on top of what the file says now: the desktop also writes in it.
    fn change(&mut self, what: &str, new: impl FnOnce(&[Value]) -> Value) {
        self.now = now();
        self.read();
        self.saved[what] = new(list(&self.saved[what]));
        let whole = serde_json::to_string_pretty(&self.saved).unwrap_or_default();
        if let Err(e) = state::write(&file(), &whole) { self.notice(e.to_string(), true); }
    }
    /// One of a list, by its `id`: `None` takes it away.
    fn change_one(&mut self, what: &str, id: &str, new: impl Fn(&Value) -> Option<Value>) {
        self.change(what, |all| all.iter().filter_map(|x| if x["id"] == id { new(x) } else { Some(x.clone()) }).collect());
    }
    fn new_id(&self) -> String { format!("{:x}{:x}", now(), std::process::id()) }

    fn turn(&mut self, to: &'static str) { self.page = to; self.now = now(); }
    fn step(&mut self, by: usize) {
        let at = PAGES.iter().position(|p| p.0 == self.page).unwrap_or(0);
        self.turn(PAGES[(at + by) % 3].0);
    }
    fn create(&mut self) { match self.page { "alarmList" => sheet::alarm(self, None), "timer" => sheet::timer(self), _ => {} } }
    /// How often what is in sight changes.
    fn rate(&self) -> i64 {
        match self.page {
            "stopwatch" if watch::running(self) => 100,
            "timer" if list(&self.saved["timerList"]).iter().any(|t| num(&t["end"]) > self.now) => 250,
            _ => 30_000,
        }
    }
}

/// The time goes by only while the window is seen.
fn poll(s: &mut App, _: f64, tx: &mut Tx) -> bool {
    if !tx.window_visible() { return false; }
    let (is, rate) = (now(), s.rate());
    let due = is - s.now >= rate;
    if due { s.now = is; }
    tx.wake_at_unix_key(TICK, s.now + rate);
    due
}

fn view(s: &App, cx: &mut Cx<App>) -> El {
    let (w, h) = cx.window_size();
    // The mouse does not leave the keyboard on what it presses
    cx.keyboard_focus_only();
    let tabs = signs(s, "pages", s.page, PAGES.map(|(id, sign, n)| (id.to_owned(), if w >= 640.0 { "" } else { sign }, say(n))).into(),
        |s, id| if let Some(p) = PAGES.iter().find(|p| p.0 == id) { s.turn(p.0) });
    let tools = match s.page {
        "alarmList" => vec![Button::sign("plus", say("New alarm  ·  Ctrl+N")).go(s, "create", |s, _| s.create())],
        "timer" => vec![Button::sign("plus", say("Another time  ·  Ctrl+N")).go(s, "create", |s, _| s.create())],
        _ => vec![],
    };
    let page = match s.page {
        "alarmList" => alarms::view(s, w, h),
        "timer" => timers::view(s, w, h),
        _ => watch::view(s, w - 2.0 * RIM, h - window::UNDER - RIM).absolute(RIM, window::UNDER),
    };
    window::edges(window::ground(s).child(window::top(s, w, cx.is_maximized(), ("clock", say("Clock")), Some(tabs), tools)).child(page)
        .children(window::toast(s, RIM)).children(sheet::view(s)))
}

fn keys(s: &mut App, e: &KeyEvent, tx: &mut Tx) -> bool {
    if s.sheet.is_some() { return false; }
    match &e.key {
        Key::Tab | Key::PageDown if e.mods.ctrl && !e.mods.shift => s.step(1),
        Key::Tab | Key::PageUp if e.mods.ctrl => s.step(2),
        Key::Command('n') => s.create(),
        Key::Command('w' | 'q') => tx.quit(),
        Key::Function(11) => tx.toggle_maximized(),
        Key::Text(x) if x == " " && s.page == "stopwatch" => watch::start_stop(s),
        Key::Enter if s.page == "stopwatch" => watch::lap(s),
        _ => return false,
    }
    true
}

pub fn main() {
    let spec = AppSpec::<App> { min_size: Some((300.0, 260.0)), on_key: Some(keys), poll: Some(poll), ..AppSpec::new(say("Clock"), (860.0, 620.0), App::new, view) };
    window::run("org.nakar.clock", spec, |handle| {
        let mut s = App::new();
        s.handle = Some(handle.clone());
        if let Some(p) = std::env::args().nth(1).or_else(|| std::env::var("NAKAR_FILE").ok()).and_then(|a| PAGES.iter().find(|p| p.0 == a)) { s.page = p.0; }
        let _ = std::fs::create_dir_all(state::config());
        window::watch(handle, state::config(), &["clock.json"], |s: &mut App, _| s.read());
        s
    }, |_, _| CloseResponse::Close);
}

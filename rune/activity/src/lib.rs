//! Activity (`nakar app activity`): the programs that are open, how the computer is doing, and what opens when the session starts.
//! The numbers come from `nakar activity listen`; in which order they go and how their line is drawn is in Blood (blood/nakar/activity.blood).
#![deny(unsafe_code)]

mod apps;
mod machine;
mod services;
mod startup;

use nakar_kit::{Kit, blood, engine::Asks, parts::*, place, window, words::{fill, fold, said, say}};
use rune::{AppSpec, CloseResponse, Cx, El, Key, KeyEvent, TextEdit, Tx, WakeKey, col, edit_access, el, row, text, tok::TextStyle};
use serde_json::{Value, json};
use std::{collections::{HashMap, HashSet, VecDeque}, ops::{Deref, DerefMut}, time::Duration};

const PAGES: [(&str, &str, &str); 4] = [("apps", "app", "Applications"), ("machine", "speed", "Computer"), ("services", "gear", "Services"), ("startup", "power", "Startup")];
const TICK: WakeKey = WakeKey::new(1);
/// Seconds between one look and the next.
const EVERY: f64 = 2.0;
/// The services change little, and asking for them costs more.
const SELDOM: f64 = 6.0;

pub struct App {
    kit: Kit<App>,
    talk: Asks<App>,
    page: &'static str,
    /// The last look: `groups`, `machine` and `total_processes`.
    seen: Value,
    startup: Value,
    error: String,
    sort: apps::By,
    up: bool,
    /// The parts of the list that are folded.
    shut: HashSet<&'static str>,
    /// The program told at the side, and the part of the computer in big.
    chosen: String,
    /// The order of the list while the pointer is on it.
    held: Vec<String>,
    part: &'static str,
    /// The last minute of each program: its processor and its memory.
    past: HashMap<String, VecDeque<[f64; 2]>>,
    services: Value,
    /// Also the services that are stopped and those that hold the system.
    every: bool,
    /// Those changed here stay in sight, and those that are changing wait.
    touched: HashSet<String>,
    busy: HashSet<String>,
    /// What to start is being written; and what went wrong with it.
    run: Option<String>,
    /// Also the inner parts of the system, in Startup.
    inner: bool,
    /// What waits for a yes to be closed by force: its name and its processes.
    force: Option<(String, Value)>,
    /// When it was last looked at, in seconds since the start, and whether the answer is on its way.
    last: f64,
    asking: bool,
}
impl Deref for App {
    type Target = Kit<App>;
    fn deref(&self) -> &Kit<App> { &self.kit }
}
impl DerefMut for App { fn deref_mut(&mut self) -> &mut Kit<App> { &mut self.kit } }

pub fn list(v: &Value) -> &[Value] { v.as_array().map_or(&[], Vec::as_slice) }
pub fn word(v: &Value) -> &str { v.as_str().unwrap_or("") }
pub fn num(v: &Value) -> f64 { v.as_f64().unwrap_or(0.0) }
pub fn percent(v: f64) -> String { fill("%1%", &[&place::number(v, usize::from(v < 10.0))]) }
pub fn size(v: f64) -> String { if v <= 0.0 { fill("%1 MB", &["0"]) } else { place::size(v) } }
pub fn speed(v: f64) -> String { format!("{}/s", if v < 1024.0 { fill("%1 KB", &["0"]) } else { place::size(v) }) }
pub fn nums(size: f32, weight: f32) -> TextStyle { TextStyle { features: "'tnum' 1", ..font(size, weight) } }

impl App {
    fn new() -> App {
        App {
            kit: Kit::default(), talk: Asks::default(), page: PAGES[0].0, seen: Value::Null, startup: Value::Null, error: String::new(), sort: apps::By::Cpu, up: false, inner: false,
            shut: HashSet::from(["system"]), chosen: String::new(), held: vec![], part: "cpu", past: HashMap::new(), services: Value::Null, every: false, touched: HashSet::new(), busy: HashSet::new(), run: None, force: None, last: 0.0, asking: false,
        }
    }
    fn query(&self) -> String { fold(self.typed("query").trim()) }
    fn look(&mut self) {
        if self.asking { return; }
        self.asking = true;
        self.talk.ask("sample", json!({}), |s, r| {
            s.asking = false;
            if r["ok"] == true { s.error.clear(); s.seen = r.clone(); s.keep(); }
            else { s.error = if word(&r["error"]).is_empty() { say("Could not read system activity") } else { word(&r["error"]).to_owned() }; }
        });
    }
    /// One point more for each program, and the ones that are gone are forgotten.
    fn keep(&mut self) {
        let mut was = std::mem::take(&mut self.past);
        for g in list(&self.seen["groups"]) {
            let mut p = was.remove(word(&g["id"])).unwrap_or_default();
            if p.len() >= 30 { p.pop_front(); }
            p.push_back([num(&g["cpu"]), num(&g["mem"])]);
            self.past.insert(word(&g["id"]).to_owned(), p);
        }
    }
    fn load_services(&mut self) {
        self.talk.ask("services", json!({}), |s, r| if r["ok"] == true { s.services = r["services"].clone(); } else { s.error = word(&r["error"]).to_owned(); });
    }
    /// The desktop asks for the permission, if it is needed: meanwhile it waits.
    fn serve(&mut self, id: String, name: String, own: bool, what: &'static str) {
        self.busy.insert(id.clone());
        self.touched.insert(id.clone());
        self.talk.ask("service_do", json!({"service": id, "own": own, "what": what}), move |s, r| {
            s.busy.remove(&id);
            if r["ok"] != true { s.notice(format!("{name}: {}", word(&r["error"])), true); }
            s.load_services();
        });
    }
    fn rank(&mut self, group: String, level: String) {
        // It is seen at once; the next look tells the truth
        if let Some(g) = self.seen["groups"].as_array_mut().and_then(|l| l.iter_mut().find(|g| g["id"] == group.as_str())) { g["priority"] = json!(level); }
        self.talk.ask("priority", json!({"group": group, "level": level}), |s, r| if r["ok"] != true { s.notice(word(&r["error"]).to_owned(), true); s.look(); });
    }
    fn start(&mut self) {
        let line = self.typed("line").trim().to_owned();
        if line.is_empty() { return; }
        self.talk.ask("run", json!({"line": line}), move |s, r| {
            if r["ok"] != true { if s.run.is_some() { s.run = Some(word(&r["error"]).to_owned()); } return; }
            s.run = None;
            s.typed.remove("line");
            s.notice(fill("Opening %1", &[&line]), false);
            s.again();
        });
    }
    /// Looks once more in a moment: things take a while to come and to go.
    fn again(&mut self) {
        let Some(h) = self.handle.clone() else { return };
        std::thread::spawn(move || { std::thread::sleep(Duration::from_millis(600)); h.update(|s: &mut App, _| s.look()); });
    }
    fn load_startup(&mut self) {
        self.talk.ask("startup", json!({}), |s, r| {
            if r["ok"] == true { s.startup = r["items"].clone(); } else { s.notice(if word(&r["error"]).is_empty() { say("Could not load startup apps") } else { word(&r["error"]).to_owned() }, true); }
        });
    }
    fn close(&mut self, name: String, pids: Value, force: bool) {
        self.talk.ask("close", json!({"pids": pids, "force": force}), move |s, r| {
            if r["ok"] != true {
                let why = if word(&r["error"]).is_empty() { fill("Could not quit %1", &[&name]) } else { word(&r["error"]).to_owned() };
                return s.notice(why, true);
            }
            s.notice(fill(if force { "%1 was force-quit" } else { "Asked %1 to quit" }, &[&name]), false);
            s.again();
        });
    }
    fn turn(&mut self, to: &'static str) {
        if to == self.page { return; }
        self.page = to;
        self.typed.remove("query");
        self.load();
    }
    fn load(&mut self) { match self.page { "startup" => self.load_startup(), "services" => self.load_services(), _ => self.look() } }
    fn step(&mut self, by: usize) {
        let at = PAGES.iter().position(|p| p.0 == self.page).unwrap_or(0);
        self.turn(PAGES[(at + by) % PAGES.len()].0);
    }
}

/// It only looks while it is looked at.
fn poll(s: &mut App, at: f64, tx: &mut Tx) -> bool {
    if s.page == "startup" || !tx.window_visible() { return false; }
    if s.page == "services" {
        if at - s.last >= SELDOM { s.last = at; s.load_services(); }
        tx.wake_after_key(TICK, Duration::from_secs_f64((s.last + SELDOM - at).max(0.05)));
        return false;
    }
    // The use of the processor is told between two looks: the second comes soon
    let wait = if s.seen["ok"] == true && list(&s.seen["machine"]["history"]["cpu"]).len() < 2 { 0.4 } else { EVERY };
    if at - s.last >= wait { s.last = at; s.look(); }
    tx.wake_after_key(TICK, Duration::from_secs_f64((s.last + wait - at).max(0.05)));
    false
}

fn view(s: &App, cx: &mut Cx<App>) -> El {
    let (w, h) = cx.window_size();
    // The mouse does not leave the keyboard on what it presses
    cx.keyboard_focus_only();
    let tabs = signs(s, "pages", s.page, PAGES.map(|(id, sign, n)| (id.to_owned(), if w >= 940.0 { "" } else { sign }, say(n))).into(),
        |s, id| if let Some(p) = PAGES.iter().find(|p| p.0 == id) { s.turn(p.0) });
    let mut tools = vec![];
    let look = |name: &str, wide: f32| row().w(wide).shrink_by(0.0).child(boxed(&s.theme, "search", input(&s.theme, "query", s.kit.typed.get("query").unwrap_or(&s.nothing), &say(name), false)
        .on_edit(edit_access(|s: &mut App| s.kit.typed.entry("query").or_insert_with(|| TextEdit::new(""))))
        .on_input_key(|s: &mut App, e: &KeyEvent, tx: &mut Tx| { let esc = e.key == Key::Escape; if esc { s.typed.remove("query"); tx.blur(); } esc })));
    // In a narrow window the search goes with the page
    let fits = w >= 640.0;
    let name = match s.page { "startup" => "Search startup apps", "services" => "Search services", _ => "Search apps" };
    if fits && s.page != "machine" { tools.push(look(name, (w * 0.24).clamp(140.0, 280.0)).mr(8.0)); }
    let mut more = (s.page == "apps").then(|| Button::sign("plus", format!("{}  ·  Ctrl+N", say("Run a program"))).go(s, "new", |s, _| s.run = Some(String::new())));
    if fits { tools.extend(more.take()); }
    if s.page == "startup" { tools.push(Button::sign("refresh", say("Refresh list")).go(s, "again", |s, _| s.load_startup())); }
    let own = if fits || s.page == "machine" { None } else { Some(row().gap(4.0).center_y().child(look(name, w - 2.0 * RIM - if more.is_some() { 40.0 } else { 0.0 })).children(more)) };
    let page = match s.page { "apps" => apps::view(s, w, h, own), "machine" => machine::view(s, w, h), "services" => services::view(s, w, h, own), _ => startup::view(s, w, h, own) };
    window::edges(window::ground(s).child(window::top(s, w, cx.is_maximized(), ("speed", say("Activity")), Some(tabs), tools)).child(page)
        .children(window::toast(s, RIM)).children(apps::sure(s)).children(apps::start(s)))
}

fn keys(s: &mut App, e: &KeyEvent, tx: &mut Tx) -> bool {
    if s.force.is_some() || s.run.is_some() { return false; }
    match &e.key {
        Key::Tab | Key::PageDown if e.mods.ctrl && !e.mods.shift => s.step(1),
        Key::Tab | Key::PageUp if e.mods.ctrl => s.step(PAGES.len() - 1),
        Key::Command('f') => tx.focus("query", false),
        Key::Text(x) if x == "/" => tx.focus("query", false),
        Key::Command('r') | Key::Function(5) => s.load(),
        Key::Command('n') => s.run = Some(String::new()),
        Key::Escape if !s.chosen.is_empty() => s.chosen.clear(),
        Key::Command('w' | 'q') => tx.quit(),
        Key::Function(11) => tx.toggle_maximized(),
        _ => return false,
    }
    true
}

pub fn main() {
    let spec = AppSpec::<App> { min_size: Some((320.0, 260.0)), on_key: Some(keys), poll: Some(poll), ..AppSpec::new(say("Activity"), (1120.0, 720.0), App::new, view) };
    window::run("org.nakar.activity", spec, |handle| {
        let mut s = App::new();
        s.handle = Some(handle.clone());
        if let Err(e) = s.talk.start(&["activity", "listen"], handle, |s| &mut s.talk) { s.error = e.to_string(); }
        if let Some(p) = std::env::args().nth(1).or_else(|| std::env::var("NAKAR_FILE").ok()).and_then(|a| PAGES.iter().find(|p| p.0 == a)) { s.page = p.0; }
        s.load();
        s
    }, |_, _| CloseResponse::Close);
}

#[cfg(test)]
mod tests {
    #[test]
    fn amounts() {
        assert_eq!((super::size(0.0), super::speed(10.0)), ("0 MB".into(), "0 KB/s".into()));
        assert!(super::percent(42.4).starts_with("42") && super::percent(4.24).starts_with("4") && super::percent(4.24).contains("2"));
    }
}

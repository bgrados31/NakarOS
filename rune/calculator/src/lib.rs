//! Calculator (`nakar app calculator`): sums with a list of the past ones, and units.
//! The numbers are counted by `nakar calculate`, the same engine as the Launcher; what each key does to what is written is in Blood (blood/nakar/pad.blood).
#![deny(unsafe_code)]

mod measures;
mod sums;

use nakar_kit::{Kit, blood, engine::{Engine, Told}, parts::*, theme, window, words::{fill, say}};
use rune::{AppSpec, CloseResponse, Cx, El, Key, KeyEvent, TextEdit, Tx, col, el, row, text};
use serde_json::{Value, json};
use std::{collections::HashMap, ops::{Deref, DerefMut}};

type Wait = Box<dyn FnOnce(&mut App, &Value)>;
#[derive(Clone, Copy, PartialEq)]
pub enum Page { Sums, Measures }

pub struct App {
    kit: Kit<App>,
    engine: Option<Engine>,
    waits: HashMap<u64, Wait>,
    page: Page,
    sum: TextEdit,
    /// The sum whose result is what is written now. Just worked out, a number starts another and an operator goes on with it.
    before: String,
    /// What it gives, while it is written.
    answer: Value,
    wrong: String,
    /// In a narrow window, the list in place of the keys.
    listing: bool,
    comma: String,
    kinds: Value,
    amount: TextEdit,
    /// The amount in each unit.
    measured: Value,
    /// What is remembered: the list, how angles are measured and the units chosen.
    prefs: Value,
}
impl Deref for App {
    type Target = Kit<App>;
    fn deref(&self) -> &Kit<App> { &self.kit }
}
impl DerefMut for App { fn deref_mut(&mut self) -> &mut Kit<App> { &mut self.kit } }

fn prefs_file() -> std::path::PathBuf { theme::state().join("calculator.json") }
pub fn list(v: &Value) -> &[Value] { v.as_array().map_or(&[], Vec::as_slice) }
pub fn word(v: &Value) -> &str { v.as_str().unwrap_or("") }

impl App {
    fn new() -> App {
        App {
            kit: Kit::default(), engine: None, waits: HashMap::new(), page: Page::Sums, sum: TextEdit::new(""), before: String::new(), answer: Value::Null, wrong: String::new(), listing: false,
            comma: ",".into(), kinds: Value::Null, amount: TextEdit::new("1"), measured: Value::Null,
            prefs: std::fs::read(prefs_file()).ok().and_then(|b| serde_json::from_slice(&b).ok()).filter(Value::is_object).unwrap_or_else(|| json!({})),
        }
    }
    fn ask(&mut self, what: &str, with: Value, then: impl FnOnce(&mut App, &Value) + 'static) {
        let Some(e) = &self.engine else { return };
        let id = e.ask(what, with);
        self.waits.insert(id, Box::new(then));
    }
    fn heard(&mut self, told: Told) {
        if let Told::Answer(id, _, v) = told && let Some(then) = self.waits.remove(&id) {
            let mut r = v["data"].clone();
            (r["ok"], r["error"]) = (v["ok"].clone(), v["error"].clone());
            then(self, &r);
        }
    }
    fn remember(&mut self, what: &str, v: Value) {
        self.prefs[what] = v;
        // Whole or not at all
        let half = prefs_file().with_extension("half");
        let _ = std::fs::create_dir_all(theme::state()).and_then(|()| std::fs::write(&half, self.prefs.to_string())).and_then(|()| std::fs::rename(&half, prefs_file()));
    }
    fn copy(&mut self, what: &str, tx: &mut Tx) {
        if what.is_empty() { return; }
        tx.copy(what);
        self.notice(fill("Copied: %1", &[what]), false);
    }
    fn turn(&mut self, to: Page, tx: &mut Tx) {
        self.page = to;
        self.listing = false;
        if to == Page::Sums { tx.focus("sum", false); } else { self.to_amount(tx); }
    }

    // ---- sums ----
    fn fresh(&self) -> bool { !self.before.is_empty() }
    fn degrees(&self) -> bool { self.prefs["degreed"].as_bool().unwrap_or(true) }
    fn past(&self) -> &[Value] { list(&self.prefs["list"]) }
    fn write(&mut self, what: String, caret: usize) {
        self.before.clear();
        self.wrong.clear();
        put(&mut self.sum, what, caret);
        self.preview();
    }
    fn press(&mut self, key: &str) {
        if key == "=" { return self.solve(); }
        let (what, caret) = blood::pad_press(&self.sum.text, self.sum.focus, key, self.fresh());
        self.write(what, caret);
    }
    /// The result goes to the list, and stays written to go on with it.
    fn solve(&mut self) {
        let q = self.sum.text.trim().to_owned();
        if q.is_empty() || self.fresh() { return; }
        self.ask("count", json!({"q": q, "degreed": self.degrees()}), move |s, r| {
            if q != s.sum.text.trim() { return; }
            if r["ok"] != true { s.wrong = word(&r["error"]).to_owned(); return; }
            let words = r["words"] == true;
            let mut all: Vec<Value> = s.past().iter().filter(|x| x["q"] != q.as_str()).take(59).cloned().collect();
            all.insert(0, json!({"q": q, "text": r["text"], "copy": r["copy"], "words": words}));
            s.remember("list", json!(all));
            if words { s.answer = r.clone(); return; }
            let what = insertable(word(&r["text"]));
            let end = what.len();
            s.write(what, end);
            s.before = q;
        });
    }
    /// From the list: after an operator, its result; if not, the whole sum again.
    fn reuse(&mut self, i: usize) {
        let Some(it) = self.past().get(i).cloned() else { return };
        if it["words"] != true && !self.fresh() && blood::pad_waits(&self.sum.text, self.sum.focus) { return self.press(&insertable(word(&it["text"]))); }
        let q = word(&it["q"]).to_owned();
        let end = q.len();
        self.write(q, end);
    }
    fn preview(&mut self) {
        let q = self.sum.text.trim().to_owned();
        if q.is_empty() { self.answer = Value::Null; return; }
        self.ask("count", json!({"q": q, "degreed": self.degrees()}), move |s, r| if q == s.sum.text.trim() { s.answer = if r["ok"] == true { r.clone() } else { Value::Null }; });
    }

    // ---- units ----
    fn kind(&self) -> &Value {
        let all = list(&self.kinds);
        all.iter().find(|k| k["id"] == self.prefs["family"]).or(all.first()).unwrap_or(&Value::Null)
    }
    fn unit(&self) -> &str {
        let k = self.kind();
        let own = &self.prefs["units"][word(&k["id"])];
        if list(&k["units"]).iter().any(|u| u["id"] == *own) { word(own) } else { word(&k["start"]) }
    }
    /// Ready to write another amount over this one.
    fn to_amount(&mut self, tx: &mut Tx) {
        (self.amount.anchor, self.amount.focus) = (0, self.amount.text.len());
        tx.focus("amount", false);
    }
    fn convert(&mut self) {
        let (q, unit) = (self.amount.text.trim().to_owned(), self.unit().to_owned());
        if unit.is_empty() { return; }
        if q.is_empty() { self.measured = Value::Null; return; }
        self.ask("pass", json!({"q": q, "de": unit}), move |s, r| if q == s.amount.text.trim() && unit == s.unit() { s.measured = if r["ok"] == true { r["units"].clone() } else { Value::Null }; });
    }
    fn set_kind(&mut self, id: &str) { self.remember("family", json!(id)); self.measured = Value::Null; self.convert(); }
    fn set_unit(&mut self, id: &str) {
        let mut all = self.prefs["units"].clone();
        if !all.is_object() { all = json!({}); }
        all[word(&self.kind()["id"])] = json!(id);
        self.remember("units", all);
        self.convert();
    }
    fn tidy(&self, what: &str) -> String { blood::pad_tidy(what, self.comma == ",") }
}
/// 1,5×10⁸ goes inside another sum with parentheses.
fn insertable(t: &str) -> String { if t.contains('×') { format!("({t})") } else { t.to_owned() } }

/// What is written is put as it is drawn, and the caret stays after the same letter.
fn drawn(e: &mut TextEdit, tidy: impl Fn(&str) -> String) {
    let whole = tidy(&e.text);
    if whole == e.text { return; }
    let at = tidy(&e.text[..e.focus]).len();
    put(e, whole, at);
}
/// Another text in the same field, which goes on having the keyboard.
fn put(e: &mut TextEdit, what: String, caret: usize) {
    e.text = what;
    (e.anchor, e.focus) = (caret, caret);
}

fn view(s: &App, cx: &mut Cx<App>) -> El {
    let (w, h) = cx.window_size();
    // The mouse does not leave the keyboard on what it presses
    cx.keyboard_focus_only();
    let t = &s.theme;
    let wide = w >= 720.0;
    let mut top = row().key("top").absolute(RIM, 0.0).w(w - 2.0 * RIM).h(44.0 + 2.0 * RIM).gap(4.0).center_y().window_drag();
    if w >= 480.0 { top = top.child(row().h(36.0).gap(8.0).pr(12.0).center_y().child(icon("calc", 21.0, t.accent_text)).children((w >= 760.0).then(|| text(say("Calculator")).key("title").role("heading").font(title_font(s, 18.0)).color(t.text)))); }
    let tabs = if w >= 400.0 { [("sums", "Calculate"), ("measures", "Units")].map(|(id, n)| (id.to_owned(), say(n))) } else { [("sums", "="), ("measures", "↔")].map(|(id, n)| (id.to_owned(), n.to_owned())) };
    let to = |id: &str| if id == "sums" { Page::Sums } else { Page::Measures };
    top = top.child(segments(s, "tabs", if s.page == Page::Sums { "sums" } else { "measures" }, tabs.into(), move |s, id| {
        let to = to(id);
        if let Some(h) = s.handle.clone() { h.update(move |s: &mut App, tx| s.turn(to, tx)); }
    })).child(el().grow(1.0));
    if !wide && s.page == Page::Sums { top = top.child(Button::sign("clock", say("Past calculations")).on(s.listing).go(s, "past-open", |s, _| s.listing = !s.listing)); }
    top = top.child(window::buttons(s, false, cx.is_maximized(), |_, tx| tx.quit()));
    let under = 44.0 + 2.0 * RIM;
    let (room, tall) = (w - 2.0 * RIM, h - under - RIM);
    let page = if s.page == Page::Sums { sums::view(s, room, tall, wide) } else { measures::view(s, room, tall, wide) };
    let mut root = window::ground(s).child(top).child(col().key(if s.page == Page::Sums { "sums" } else { "measures" }).absolute(RIM, under).size(room, tall).child(page));
    root = root.children(window::toast(s, RIM)).children(choices(s));
    window::edges(root)
}

fn keys(s: &mut App, e: &KeyEvent, tx: &mut Tx) -> bool {
    match &e.key {
        Key::Tab | Key::PageUp | Key::PageDown if e.mods.ctrl => { let to = if s.page == Page::Sums { Page::Measures } else { Page::Sums }; s.turn(to, tx); }
        Key::Command('w' | 'q') => tx.quit(),
        Key::Function(11) => tx.toggle_maximized(),
        _ => return false,
    }
    true
}

pub fn main() {
    let spec = AppSpec::<App> { min_size: Some((300.0, 260.0)), on_key: Some(keys), ..AppSpec::new(say("Calculator"), (820.0, 640.0), App::new, view) };
    window::run("org.nakar.calculator", spec, |handle| {
        let mut s = App::new();
        s.handle = Some(handle.clone());
        if std::env::args().nth(1).or_else(|| std::env::var("NAKAR_FILE").ok()).is_some_and(|a| a == "measures") { s.page = Page::Measures; }
        match Engine::start(&["calculate", "listen"], move |t| handle.update(move |s: &mut App, _| s.heard(t))) {
            Ok(e) => s.engine = Some(e),
            Err(e) => s.toast = Some((e.to_string(), true)),
        }
        s.ask("measures", json!({}), |s, r| {
            if r["ok"] == true { s.comma = word(&r["comma"]).to_owned(); s.kinds = r["items"].clone(); s.convert(); }
        });
        s
    }, |_, _| CloseResponse::Close);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_caret_stays_after_the_same_letter() {
        let mut e = TextEdit::new("3*4*5");
        (e.anchor, e.focus) = (2, 2);
        drawn(&mut e, |t| blood::pad_tidy(t, true));
        assert_eq!((e.text.as_str(), e.focus), ("3×4×5", 3));
        e.focused = true;
        put(&mut e, "7".into(), 1);
        assert!(e.focused);
    }
}

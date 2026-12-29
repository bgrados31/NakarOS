//! The Settings window drawn with Rune, in place of Quickshell.
//! It talks to the same engine (`nakar settings listen`) and reads the same theme and the same translations. What only counts is written in Blood.
#![deny(unsafe_code)]

mod blood;
mod conn;
mod desk;
mod devices;
mod drafts;
mod engine;
mod fingers;
mod forms;
mod guard;
mod icons;
mod look;
mod machine;
mod mascot;
mod nako;
mod pages;
mod parts;
mod pictures;
mod place;
mod rows;
mod search;
mod studio;
mod theme;
mod themes;
mod words;

use drafts::Drafts;
use engine::{Engine, Told};
use pages::list;
use forms::Form;
use rune::{AppHandle, AppSpec, CloseResponse, Key, KeyEvent, TextEdit, Tx, WindowOptions};
use serde_json::{Value, json};
use std::collections::{HashMap, VecDeque};
use theme::Theme;
use words::{fill, said, say};

pub struct Pick { from: String, all: Vec<(String, bool)>, act: Box<dyn Fn(&mut App, usize)> }
type Wait = Box<dyn FnOnce(&mut App, Result<Value, String>)>;
type Order = (&'static str, Value);

/// What is being saved, one order after another.
struct Saving { left: VecDeque<Order>, sent: Vec<(&'static str, Vec<Value>)>, back: Vec<Order>, bad: Vec<(&'static str, String)>, needs: String, page: &'static str, quit: bool }

pub struct App {
    theme: Theme,
    title_font: String,
    pictures: pictures::Pictures,
    engine: Option<Engine>,
    handle: Option<AppHandle<App>>,
    waits: HashMap<u64, Wait>,
    page: &'static str,
    past: Vec<&'static str>,
    ahead: Vec<&'static str>,
    /// Each area as the computer has it, and with what is not saved yet on top.
    real: HashMap<String, Value>,
    shown: HashMap<String, Value>,
    drafts: Drafts,
    saving: Option<Saving>,
    undos: Vec<(String, Vec<Order>)>,
    /// The displays that wait for "Save changes": the whole list, because they are placed one beside another.
    displays: Option<Value>,
    monitor: String,
    carried: Option<desk::Carried>,
    /// Seconds left to say that the new displays look good.
    guard: u32,
    round: u32,
    held: Option<(String, f32)>,
    /// What a slider was let go at, until the engine answers: it does not jump back meanwhile.
    sent: Option<(String, f32)>,
    query: TextEdit,
    hit: usize,
    found: String,
    /// `found` has to be brought into sight as soon as its page is there.
    bring: bool,
    pick: Option<Pick>,
    form: Option<Form>,
    typed: HashMap<&'static str, TextEdit>,
    nothing: TextEdit,
    toast: Option<(String, bool)>,
    toasts: u64,
    /// What Settings remembers: the pages pinned on Home and what was changed last.
    prefs: Value,
    follow: u64,
    listen: u64,
    level: f32,
    /// The check of the network is on.
    looking: bool,
    /// What each page has open: a tab, an app with its permissions in sight.
    open: HashMap<&'static str, String>,
    /// The next keys pressed are for this.
    catching: Option<devices::Catch>,
    /// The last answer that was not good, whole.
    trouble: Value,
    /// The measuring of the disk, while it goes on.
    measuring: u64,
    nako: nako::Nako,
    studio: studio::Studio,
    fingers: fingers::Fingers,
}

fn prefs_file() -> std::path::PathBuf { theme::state().join("settings.json") }
/// The page where an area is changed.
fn page_of(area: &str) -> &str { if area == "language" { "datetime" } else { area } }
/// Is the answer to this order the whole state of its area?
fn whole(area: &str, action: &str) -> bool {
    match area {
        "network" => !["qr", "diagnostic"].contains(&action),
        "bluetooth" | "appearance" | "desktop" | "windows" | "notifications" | "mascot" | "input" | "power" | "printers" | "privacy" | "accessibility" => true,
        "sound" => !["listen", "follow", "test_speaker", "test_micro"].contains(&action),
        "screens" => ["show", "lighting", "restore"].contains(&action),
        "account" => !["password", "finger"].contains(&action),
        "shortcuts" => ["show", "create", "delete"].contains(&action),
        "apps" => ["show", "remove"].contains(&action),
        "language" | "datetime" | "system" => ["show", "apply"].contains(&action),
        _ => ["show", "summary"].contains(&action),
    }
}

impl App {
    fn new() -> App {
        let theme = Theme::read();
        App {
            title_font: theme.title_family(), theme, pictures: Default::default(), engine: None, handle: None, waits: HashMap::new(), page: "startup", past: vec![], ahead: vec![],
            real: HashMap::new(), shown: HashMap::new(), drafts: Drafts::default(), saving: None, undos: vec![], displays: None, monitor: String::new(), carried: None, guard: 0, round: 0, held: None, sent: None,
            query: TextEdit::new(""), hit: 0, found: String::new(), bring: false, pick: None, form: None, typed: HashMap::new(), nothing: TextEdit::new(""), toast: None, toasts: 0,
            prefs: std::fs::read(prefs_file()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_else(|| json!({})), follow: 0, listen: 0, level: 0.0, looking: false, open: HashMap::new(), catching: None, trouble: Value::Null, measuring: 0, nako: Default::default(), studio: Default::default(), fingers: Default::default(),
        }
    }
    /// An area as it is shown: with what is not saved yet.
    fn area(&self, name: &str) -> &Value { self.shown.get(name).unwrap_or(&Value::Null) }
    fn was(&self, name: &str) -> &Value { self.real.get(name).unwrap_or(&Value::Null) }
    fn typed(&self, key: &str) -> &str { self.typed.get(key).map_or("", |e| &e.text) }
    fn view(&self, key: &str) -> &str { self.open.get(key).map_or("", String::as_str) }
    fn set(&mut self, key: &'static str, v: &str) { self.open.insert(key, v.to_owned()); }
    /// A list to choose from, under what has this key.
    fn open(&mut self, from: impl Into<String>, all: Vec<(String, bool)>, act: impl Fn(&mut App, usize) + 'static) {
        self.typed.remove("choices");
        self.pick = Some(Pick { from: from.into(), all, act: Box::new(act) });
    }
    fn set_area(&mut self, area: &str, v: Value) {
        self.drafts.settle(area, &v);
        self.real.insert(area.to_owned(), v);
        self.lay(area);
    }
    fn lay(&mut self, area: &str) { self.shown.insert(area.to_owned(), self.drafts.shown(area, self.was(area))); }
    /// Does this computer have it? What it lacks is not offered.
    fn has(&self, what: &str) -> bool {
        match what {
            "bluetooth" => self.area("startup")["bluetooth"]["present"] != false && self.area("bluetooth")["present"] != false,
            "battery" => self.area("startup")["power"]["battery"]["present"] == true,
            "brightness" => self.area("startup")["brightness"]["present"] == true,
            "touchpad" => self.area("input")["touchpad"]["present"] == true,
            "fingerprint" => self.area("account")["fingerprint"]["present"] == true,
            _ => true,
        }
    }

    // ---- what is asked ----
    fn ask(&self, what: &str, with: Value) -> u64 { self.engine.as_ref().map_or(0, |e| e.ask(what, with)) }
    fn wait(&mut self, what: &str, with: Value, then: impl FnOnce(&mut App, Result<Value, String>) + 'static) {
        let id = self.ask(what, with);
        self.waits.insert(id, Box::new(then));
    }
    /// If it goes wrong, it is said and nothing else.
    fn ask_then(&mut self, what: &str, with: Value, then: impl FnOnce(&mut App, &Value) + 'static) {
        self.wait(what, with, move |s, got| match got { Ok(d) => then(s, &d), Err(e) => s.notice(e, true) });
    }
    /// What happens at once: connect, delete, use. `label` says it when it is done.
    fn now(&mut self, what: &str, with: Value, label: String) {
        let page = self.page;
        self.ask_then(what, with, move |s, d| s.done(page, label, d["needs"].as_str().unwrap_or("")));
    }
    fn done(&mut self, page: &'static str, label: String, needs: &str) {
        if label.is_empty() { return; }
        self.noted(page, label.clone());
        self.notice(match needs { "relogin" => fill("%1 · Applies on next sign-in", &[&label]), "rebuild" => fill("%1 · Requires system rebuild", &[&label]), _ => label }, false);
    }
    /// The same from a form, that stays open with the reason if it does not work.
    fn fill_in(&mut self, what: &str, with: Value, label: String) {
        let page = self.page;
        self.wait(what, with, move |s, got| s.filled(page, got, label));
    }
    fn filled(&mut self, page: &'static str, got: Result<Value, String>, label: String) {
        match got {
            Ok(d) => { forms::close(self); self.done(page, label, d["needs"].as_str().unwrap_or("")); }
            Err(e) => match &mut self.form { Some(f) => { f.busy = false; f.error = e; } None => self.notice(e, true) },
        }
    }
    /// What the engine of Settings does not do: `nakar desktop …`, as anyone would write it.
    fn run(&mut self, args: &[&str], then: impl FnOnce(&mut App, Result<Value, String>) + Send + 'static) { self.run_with(args, String::new(), then); }
    /// The same, with something that it reads.
    fn run_with(&mut self, args: &[&str], reads: String, then: impl FnOnce(&mut App, Result<Value, String>) + Send + 'static) {
        let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
        let go = move || {
            use std::{io::Write, process::Stdio};
            let mut c = std::process::Command::new(std::env::var_os("NAKAR_BIN").unwrap_or_else(|| "nakar".into())).args(args)
                .stdin(if reads.is_empty() { Stdio::null() } else { Stdio::piped() }).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| e.to_string())?;
            if let Some(mut i) = c.stdin.take() { let _ = i.write_all(reads.as_bytes()); }
            let out = c.wait_with_output().map_err(|e| e.to_string())?;
            if out.status.success() { Ok(serde_json::from_slice(&out.stdout).unwrap_or(Value::Null)) } else { Err(String::from_utf8_lossy(&out.stderr).trim().to_owned()) }
        };
        match self.handle.clone() {
            Some(h) => { std::thread::spawn(move || { let got = go(); h.update(move |s: &mut App, _| then(s, got)); }); }
            None => { let got = go(); then(self, got) }
        }
    }
    /// What a page shows that is not of the engine.
    fn look_at(&mut self, what: &'static str) {
        let args: &[&str] = match what { "locks" => &["desktop", "gallery", "local"], "saver" => &["desktop", "saver"], _ => &["desktop", "widgets", "list"] };
        self.run(args, move |s, got| if let Ok(v) = got { s.set_area(what, v); });
    }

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
    fn back(&mut self) {
        // Inside a theme, back is to the gallery
        if self.page == "themes" && self.studio.open() { return studio::leave(self); }
        if self.page == "themes" && !self.view("theme").is_empty() { return self.set("theme", ""); }
        if let Some(p) = self.past.pop() { self.ahead.push(self.page); self.enter(p); }
    }
    fn forward(&mut self) { if let Some(p) = self.ahead.pop() { self.past.push(self.page); self.enter(p); } }
    fn step(&mut self, by: isize) {
        let all: Vec<_> = pages::PAGES.iter().map(|p| p.id).filter(|p| self.has(p)).collect();
        let now = all.iter().position(|p| *p == self.page).unwrap_or(0) as isize;
        self.go(all[(now + by).rem_euclid(all.len() as isize) as usize]);
    }
    fn show(&mut self, page: &'static str, at: &str) {
        self.go(page);
        self.found = search::card(page, at);
        self.bring = !self.found.is_empty();
        if page == "themes" {
            studio::leave(self);
            self.set("theme", if at == "widgets" { at } else { "" });
            if let Some(id) = at.strip_prefix("edit:") { studio::enter(self, id); }
            if at == "import" { themes::import(self); }
        }
    }
    /// Brings into sight what was looked for, if its page is already there.
    fn reveal(&mut self, tx: &mut Tx) {
        if self.bring && !self.area(match self.page { "storage" => "space", "about" => "diagnostic", "themes" => "widgets", p => p }).is_null() {
            self.bring = false;
            tx.scroll_into_view(format!("section-{}", self.found));
            // The first time the page is not laid out yet: once more, when it is
            let Some(h) = self.handle.clone() else { return };
            std::thread::spawn(move || { std::thread::sleep(std::time::Duration::from_millis(90)); h.update(|s: &mut App, tx| { if !s.found.is_empty() { tx.scroll_into_view(format!("section-{}", s.found)); } }); });
        }
    }
    /// Already measured: what is empty is because there is nothing.
    fn sure(&self) -> bool { self.measuring == 0 && !self.area("space").is_null() }
    fn enter(&mut self, page: &'static str) {
        self.page = page;
        self.found.clear();
        self.pick = None;
        self.typed.clear();
        self.catching = None;
        self.stop_measuring();
        self.nako.leave();
        fingers::leave(self);
        self.hush();
        if self.follow != 0 { if let Some(e) = &self.engine { e.cancel(self.follow); } self.follow = 0; }
        self.load();
    }
    fn load(&mut self) {
        match self.page {
            "startup" => { self.ask("startup.summary", json!({})); }
            "sound" => { self.ask("sound.show", json!({})); self.follow = self.ask("sound.follow", json!({})); }
            "appearance" => { self.ask("appearance.show", json!({})); self.look_at("locks"); self.look_at("saver"); }
            "storage" => if self.area("space").is_null() { self.measure(); },
            "datetime" => for a in ["datetime.show", "language.show"] { self.ask(a, json!({})); },
            "themes" => { self.ask("appearance.show", json!({})); self.look_at("widgets"); }
            "mascot" => { for a in ["mascot.show", "sound.show"] { self.ask(a, json!({})); } mascot::load(self); }
            "about" => { self.ask("diagnostic.show", json!({})); }
            p => { self.ask(&format!("{p}.show"), json!({})); }
        }
    }
    /// To add up what everything takes is slow: it comes in pieces, and can be left.
    fn measure(&mut self) {
        self.stop_measuring();
        self.set_area("pieces", json!([]));
        self.measuring = self.ask("space.show", json!({}));
    }
    fn stop_measuring(&mut self) {
        if self.measuring != 0 && let Some(e) = &self.engine { e.cancel(self.measuring); }
        self.measuring = 0;
    }
    /// The microphone is only heard while it is being tried.
    fn hush(&mut self) {
        if self.listen != 0 { if let Some(e) = &self.engine { e.cancel(self.listen); } }
        self.listen = 0;
        self.level = 0.0;
    }

    fn remember(&mut self, what: &str, v: Value) {
        self.prefs[what] = v;
        let _ = std::fs::create_dir_all(theme::state()).and_then(|()| std::fs::write(prefs_file(), self.prefs.to_string()));
    }
    fn noted(&mut self, page: &'static str, label: String) {
        let mut all = self.prefs["recent"].as_array().cloned().unwrap_or_default();
        all.retain(|r| !(r["page"] == page && r["label"] == label.as_str()));
        let ts = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
        all.insert(0, json!({"page": page, "anchor": "", "label": label, "ts": ts}));
        all.truncate(8);
        self.remember("recent", json!(all));
    }
    fn pinned(&self, page: &str) -> bool { self.prefs["pinned"].as_array().is_some_and(|l| l.iter().any(|p| p == page)) }
    fn pin(&mut self) {
        let page = self.page;
        if page == "startup" { return; }
        let on = self.pinned(page);
        let mut all = self.prefs["pinned"].as_array().cloned().unwrap_or_default();
        if on { all.retain(|p| p != page); } else { all.push(json!(page)); }
        self.remember("pinned", json!(all));
        self.notice(say(if on { "Unpinned from Home" } else { "Pinned to Home" }), false);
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
    fn stage(&mut self, area: &'static str, at: &str, v: Value) {
        self.drafts.set(self.real.get(area).unwrap_or(&Value::Null), area, at, v);
        self.lay(area);
    }
    /// About one thing of a list: (how it is told apart, which one, what changes of it). `alone` is what is sent.
    fn stage_one(&mut self, area: &'static str, list: &str, of: (&'static str, String, &'static str), v: Value, alone: Value) {
        self.drafts.set_one(self.real.get(area).unwrap_or(&Value::Null), area, list, of, v, alone);
        self.lay(area);
    }
    fn unsaved(&self, page: &str) -> usize {
        let displays = if page != "screens" { 0 } else {
            self.displays.as_ref().and_then(Value::as_array).map_or(0, |now| now.iter().zip(self.area("screens")["outputs"].as_array().into_iter().flatten())
                .map(|(a, b)| ["enabled", "primary", "currentModeId", "scale", "rotation"].iter().filter(|k| a[**k] != b[**k]).count() + (a["x"] != b["x"] || a["y"] != b["y"]) as usize).sum())
        };
        displays + self.drafts.count(|a| page_of(a) == page)
    }
    fn unsaved_all(&self) -> usize { self.drafts.count(|a| page_of(a) != "screens") + self.unsaved("screens") }

    /// Saves one page, or all of them and closes.
    fn save(&mut self, all: bool, tx: &mut Tx) {
        if self.saving.is_some() { return; }
        let page = self.page;
        if (all || page == "screens") && let Some(o) = self.displays.take() {
            self.wait("screens.apply", json!({"outputs": o, "timeoutSec": 15}), |s, got| match got {
                Ok(_) => { s.watch_displays(); s.ask("screens.show", json!({})); s.noted("screens", say("Displays")); }
                Err(e) => s.notice(e, true),
            });
        }
        let mut job = Saving { left: VecDeque::new(), sent: vec![], back: vec![], bad: vec![], needs: String::new(), page, quit: all };
        for area in self.drafts.areas().into_iter().filter(|a| all || page_of(a) == page) {
            let was = self.real.get(area).unwrap_or(&Value::Null);
            let (mut go, back) = self.drafts.orders(area, was);
            // The hours of the night light go together, and only mean something with their mode
            if area == "screens" && let Some(n) = go.first_mut() && !(n["from"].is_null() && n["to"].is_null()) {
                for k in ["from", "to"] { if n[k].is_null() { n[k] = was["nightlight"][k].clone(); } }
                n["mode"] = json!("schedule");
            }
            job.left.extend(go.into_iter().map(|o| (area, o)));
            job.back.extend(back.into_iter().map(|o| (area, o)));
            job.sent.push((area, self.drafts.values(area)));
        }
        let some = !job.left.is_empty();
        self.saving = Some(job);
        self.save_next();
        if !some && all { tx.quit(); }
    }
    fn save_next(&mut self) {
        let Some(job) = &mut self.saving else { return };
        if let Some((area, o)) = job.left.pop_front() {
            self.wait(&format!("{area}.{}", if area == "screens" { "lighting" } else { "apply" }), o, move |s, got| {
                if let Some(job) = &mut s.saving {
                    match got { Ok(d) => if let Some(n) = d["needs"].as_str() { job.needs = n.to_owned(); }, Err(e) => job.bad.push((area, e)) }
                }
                s.save_next();
            });
            return;
        }
        let Some(mut job) = self.saving.take() else { return };
        if job.sent.is_empty() { return; }
        // What did not work stays there, not saved
        for (area, was) in &job.sent {
            if !job.bad.iter().any(|(a, _)| a == area) { self.drafts.saved(area, was); }
            self.lay(area);
        }
        job.back.retain(|(a, _)| !job.bad.iter().any(|(b, _)| a == b));
        let name = pages::PAGES.iter().find(|p| p.id == job.page).map(|p| say(p.name)).unwrap_or_default();
        let label = fill("Changes in %1", &[&name]);
        if !job.back.is_empty() { self.undos.push((label.clone(), job.back)); }
        if let Some((_, e)) = job.bad.first() {
            self.notice(if e.is_empty() { say("Some changes could not be saved") } else { e.clone() }, true);
            return;
        }
        self.noted(job.page, label);
        self.notice(say(match job.needs.as_str() { "relogin" => "Saved · Applies on next sign-in", "rebuild" => "Saved · Requires system rebuild", _ => "Changes saved" }), false);
        if job.quit && let Some(h) = self.handle.clone() { h.update(|_, tx| tx.quit()); }
    }
    fn discard(&mut self) {
        if self.saving.is_some() { return; }
        let page = self.page;
        for a in self.drafts.areas() { if page_of(a) == page { self.drafts.forget(a); self.lay(a); } }
        if page == "screens" { self.displays = None; self.ask("screens.lighting_preview", json!({})); }
    }
    fn undo(&mut self) {
        let Some((label, all)) = self.undos.pop() else { return self.notice(say("No recent changes to undo"), false) };
        for (area, o) in all.into_iter().rev() {
            self.ask_then(&format!("{area}.{}", if area == "screens" { "lighting" } else { "apply" }), o, |_, _| {});
        }
        self.notice(fill("Undone: %1", &[&label]), false);
    }
    fn restore(&mut self) {
        let Some(p) = pages::PAGES.iter().find(|p| p.id == self.page) else { return };
        let (page, name) = (p.id, say(p.name));
        self.form = Some(Form::new(fill("Reset %1", &[&name]), say("Settings on this page will be reset to their defaults. You can undo this if you change your mind."), said("Restore", "defaults"), move |s, _| {
            s.discard();
            let label = fill("Defaults restored in %1", &[&name]);
            s.ask_then(&format!("{page}.restore"), json!({}), move |s, _| {
                s.noted(page, label);
                s.notice(say("Defaults restored"), false);
                s.ask(&format!("{page}.show"), json!({}));
            });
        }));
    }
    /// The window is closed: if something is not saved, it asks first.
    fn leave(&mut self) -> bool {
        let n = self.unsaved_all();
        if n == 0 { return true; }
        let mut f = Form::new(changes(n), String::new(), say("Save changes"), |s, tx| s.save(true, tx));
        f.other = Some((say("Close without saving"), std::rc::Rc::new(Box::new(|_, tx| tx.quit()))));
        self.form = Some(f);
        false
    }

    fn sound(&mut self, action: &str, with: Value, what: &str) {
        self.ask(&format!("sound.{action}"), with);
        self.noted("sound", say(what));
    }
    fn outputs(&self) -> &Value { self.displays.as_ref().unwrap_or(&self.area("screens")["outputs"]) }
    fn output_to(&mut self, what: &str, v: Value) {
        let mut all = self.outputs().clone();
        let name = self.monitor().to_owned();
        let before = list(&all).iter().find(|o| o["name"] == name.as_str()).cloned().unwrap_or_default();
        for o in all.as_array_mut().into_iter().flatten() {
            if o["name"] == name.as_str() { o[what] = v.clone(); }
            else if what == "primary" { o[what] = json!(false); }
        }
        if what != "primary" && let Some(all) = all.as_array_mut() { desk::again(all, &before, &name); }
        self.displays = (all != self.area("screens")["outputs"]).then_some(all);
    }
    fn output_moved(&mut self, name: &str, to: [f32; 2], pull: i32) {
        let mut all = self.outputs().clone();
        if let Some(all) = all.as_array_mut() { desk::moved(all, name, to, pull); }
        self.displays = (all != self.area("screens")["outputs"]).then_some(all);
    }
    fn monitor(&self) -> &str {
        let all = self.outputs().as_array().map_or(&[][..], Vec::as_slice);
        all.iter().filter_map(|o| o["name"].as_str()).find(|n| *n == self.monitor)
            .or_else(|| all.first().and_then(|o| o["name"].as_str())).unwrap_or("")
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

    /// The theme has changed, or its light and dark.
    fn dress(&mut self, tx: &mut Tx) {
        self.theme = Theme::read();
        self.title_font = self.theme.title_family();
        for f in self.theme.fonts() { tx.add_static_font(f); }
        tx.set_font_families(self.theme.family(), "ui-monospace");
    }

    fn heard(&mut self, told: Told) {
        match told {
            Told::News(area, v) => self.set_area(&area, v),
            Told::Piece(what, v) if what == "sound.listen" => self.level = v.as_f64().unwrap_or(0.0) as f32,
            Told::Piece(what, v) if what == "sound.follow" => self.set_area("sound", v),
            Told::Piece(what, v) if what == "space.show" => {
                let mut all = self.area("pieces").clone();
                if let Some(l) = all.as_array_mut() { l.push(v); }
                self.set_area("pieces", all);
            }
            Told::Piece(..) => {}
            Told::Answer(id, what, v) => {
                let then = self.waits.remove(&id);
                let (area, action) = what.split_once('.').unwrap_or((&what, ""));
                self.sent = None;
                if what == "network.diagnostic" { self.looking = false; }
                if id == self.measuring { self.measuring = 0; }
                if v["ok"] != true {
                    let e = v["error"].as_str().unwrap_or(&what).to_owned();
                    self.trouble = v.clone();
                    if let Some(f) = then { f(self, Err(e)); } else if action != "listen" && action != "follow" { self.notice(e, true); }
                    return;
                }
                let d = v["data"].clone();
                match (area, action) {
                    ("screens", "confirm" | "undo") => { self.guard = 0; self.ask("screens.show", json!({})); }
                    ("screens", "brightness") => for of in ["screens", "startup"] {
                        if let Some(a) = self.real.get_mut(of) { a["brightness"] = d.clone(); self.lay(of); }
                    },
                    _ if whole(area, action) => {
                        if area == "sound" && let Some(o) = d["outputs"].as_array().and_then(|l| l.iter().find(|o| o["default"] == true))
                            && let Some(a) = self.real.get_mut("startup") {
                            a["sound"] = json!({"muted": o["muted"], "volume": o["volume"], "outputName": o["description"]});
                            self.lay("startup");
                        }
                        self.set_area(area, d.clone());
                    }
                    _ => {}
                }
                if let Some(f) = then { f(self, Ok(d)); }
            }
        }
    }
}
fn changes(n: usize) -> String { if n == 1 { say("1 unsaved change") } else { fill("%1 unsaved changes", &[&n.to_string()]) } }

fn keys(s: &mut App, e: &KeyEvent, tx: &mut Tx) -> bool {
    if devices::catch(s, e) { return true; }
    let find = |s: &mut App, tx: &mut Tx, with: &str| { s.hit = 0; s.query = TextEdit::new(with); tx.focus("search", true); };
    match &e.key {
        _ if s.form.is_some() || s.pick.is_some() => return false,
        Key::Left if e.mods.alt => s.back(),
        Key::Right if e.mods.alt => s.forward(),
        Key::Home if e.mods.alt => s.go("startup"),
        Key::Down if e.mods.alt => s.step(1),
        Key::Up if e.mods.alt => s.step(-1),
        Key::Function(5) => { s.load(); s.notice(say("Data refreshed"), false); }
        Key::Function(11) => tx.toggle_maximized(),
        Key::Command('f' | 'k') => tx.focus("search", true),
        Key::Command('s') => s.save(false, tx),
        Key::Command('d') => s.pin(),
        Key::Command('z') if !tx.text_focused() => s.undo(),
        Key::Command('q') => if s.leave() { tx.quit() },
        Key::Escape if !tx.text_focused() && !s.past.is_empty() => s.back(),
        // To write anywhere is to search
        Key::Text(t) if !tx.text_focused() && !e.mods.cmd && !e.mods.alt && t.chars().all(char::is_alphanumeric) => find(s, tx, t),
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

/// Hears when another theme is put on, or it goes from light to dark. It sleeps meanwhile.
fn watch_theme(h: AppHandle<App>) {
    std::thread::spawn(move || {
        let Ok(mut at) = inotify::Inotify::init() else { return };
        if at.watches().add(theme::state(), inotify::WatchMask::CLOSE_WRITE | inotify::WatchMask::MOVED_TO).is_err() { return; }
        let mut room = [0; 4096];
        while let Ok(all) = at.read_events_blocking(&mut room) {
            let ours = all.filter_map(|e| e.name).any(|n| n == "theme" || n == "mode-now");
            if ours { h.update(|s, tx| s.dress(tx)); }
        }
    });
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
            ("unsaved", |s| { at_once(s, "screens"); s.stage("screens", "/nightlight/on", json!(true)); s.stage("screens", "/nightlight/temperature", json!(3500)); }),
            ("search", |s| { at_once(s, "sound"); s.query = TextEdit::new("la pantalla se ve borrosa"); }),
            ("found", |s| { at_once(s, "screens"); s.found = "scale".into(); }),
        ],
        ..AppSpec::new(said("Settings", ""), (1240.0, 820.0), App::new, pages::view)
    };
    rune::set_app_id("org.nakar.settings");
    let app = rune::App::new(spec).window_options(WindowOptions::default().borderless(true))
        .on_close_request(|s, _| if s.leave() { CloseResponse::Close } else { CloseResponse::Defer });
    let handle = app.handle();
    app.init(move || {
        let mut s = App::new();
        let to = handle.clone();
        match Engine::start(move |t| to.update(move |s: &mut App, tx| {
            s.heard(t);
            s.reveal(tx);
        })) {
            Ok(e) => s.engine = Some(e),
            Err(e) => s.toast = Some((e.to_string(), true)),
        }
        let wake = handle.clone();
        s.pictures = pictures::Pictures::new(move || wake.update(|_, _| {}));
        watch_theme(handle.clone());
        s.handle = Some(handle);
        for what in ["startup.summary", "system.show", "screens.show"] { s.ask(what, json!({})); }
        // `nakar app settings PAGE` leaves it here
        let wanted = std::env::args().nth(1).or_else(|| std::env::var("NAKAR_FILE").ok()).and_then(|a| search::target(&a));
        if let Some((p, at)) = wanted { if p == "startup" { return s; } s.enter(p); s.show(p, &at); }
        s
    }).run();
}

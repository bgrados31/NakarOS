//! Welcome (`nakar app welcome`): light or dark, the wallpaper, the programs, and what changes for who comes from Windows. The first time, Nako shows it on
//! the desktop (base/Tour.qml); this is for the themes that do without it, and to come back to one of its pages. Everything is applied at once.
#![deny(unsafe_code)]

mod steps;

use nakar_kit::{Kit, parts::*, state::nakar, theme, window, words::{fill, say}};
use rune::{AppHandle, AppSpec, CloseResponse, Color, Cx, El, Key, KeyEvent, SurfaceFit, Tx, col, el, hex, row, text};
use serde_json::Value;
use std::{ops::{Deref, DerefMut}, process::Command};

/// Its name in the order (`nakar app welcome programs`), and its words.
const STEPS: [(&str, &str); 4] = [("mode", "Look & feel"), ("background", "Background"), ("programs", "Programs"), ("guide", "Guide")];

pub struct App {
    kit: Kit<App>,
    step: usize,
    /// How the person is called, if the computer knows it.
    person: String,
    mode: String,
    wallpaper: String,
    /// A picture of one's own, if there is one.
    own: String,
    /// The theme in use, with its wallpapers and its colors.
    look: Value,
}
impl Deref for App {
    type Target = Kit<App>;
    fn deref(&self) -> &Kit<App> { &self.kit }
}
impl DerefMut for App { fn deref_mut(&mut self) -> &mut Kit<App> { &mut self.kit } }

pub fn list(v: &Value) -> &[Value] { v.as_array().map_or(&[], Vec::as_slice) }
pub fn word(v: &Value) -> &str { v.as_str().unwrap_or("") }

impl App {
    fn new() -> App { App { kit: Kit::default(), step: 0, person: String::new(), mode: "light".into(), wallpaper: String::new(), own: String::new(), look: Value::Null } }
    fn go(&mut self, to: usize, tx: &mut Tx) {
        self.step = to.min(STEPS.len() - 1);
        tx.scroll_to("step", 0.0, 0.0);
    }
    fn next(&mut self, tx: &mut Tx) { if self.step + 1 < STEPS.len() { self.go(self.step + 1, tx); } else { tx.quit(); } }
    fn set_mode(&mut self, to: &str) {
        self.mode = to.to_owned();
        nakar(&["mode", to]);
    }
    fn set_wallpaper(&mut self, to: &str) {
        to.clone_into(&mut self.wallpaper);
        nakar(&["background", to]);
    }
    fn wall(&mut self, now: &str) {
        self.wallpaper = now.trim().to_owned();
        if self.wallpaper.starts_with('/') { self.own = self.wallpaper.clone(); }
    }
}

/// What the computer knows, read apart: the window is already there.
fn load(h: AppHandle<App>) {
    std::thread::spawn(move || {
        let who = std::env::var("USER").ok().and_then(|u| Command::new("getent").args(["passwd", &u]).output().ok()).map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default();
        let person = first_name(&who);
        h.update(move |s, _| s.person = person);
        let got = Command::new(std::env::var_os("NAKAR_BIN").unwrap_or_else(|| "nakar".into())).args(["desktop", "themes", "list"]).output().ok().and_then(|o| serde_json::from_slice::<Value>(&o.stdout).ok()).unwrap_or_default();
        h.update(move |s, _| {
            let all = list(&got["themes"]);
            s.look = all.iter().find(|t| t["path"] == got["activeTheme"]).or(all.first()).cloned().unwrap_or_default();
            if let Some(m) = got["mode"].as_str() { m.clone_into(&mut s.mode); }
            s.wall(word(&got["wallpaper"]));
        });
    });
}
/// "ana:x:1000:100:Ana Ruiz,,,:/home/ana:…" → "Ana".
fn first_name(line: &str) -> String { line.split(':').nth(4).and_then(|n| n.split(',').next()).and_then(|n| n.split_whitespace().next()).unwrap_or("").to_owned() }

fn view(s: &App, cx: &mut Cx<App>) -> El {
    let t = &s.theme;
    let (w, h) = cx.window_size();
    // The mouse does not leave the keyboard on what it presses
    cx.keyboard_focus_only();
    let tabs = (w >= 420.0).then(|| signs(s, "steps", STEPS[s.step].0, STEPS.iter().map(|(id, n)| ((*id).to_owned(), if w >= 620.0 { "" } else { match *id { "mode" => "sun", "background" => "image", "programs" => "store", _ => "keyboard" } }, say(n))).collect(),
        |s, id| if let (Some(i), Some(h)) = (STEPS.iter().position(|p| p.0 == id), s.handle.clone()) { h.update(move |s: &mut App, tx| s.go(i, tx)); }));
    let low = 52.0;
    let room = w - 2.0 * RIM;
    let page = col().key("step").absolute(0.0, window::UNDER).size(w, h - window::UNDER - low - 2.0 * RIM).px(RIM).scroll(rune::ScrollSpec::default())
        .child(col().key(STEPS[s.step].0).w(room).shrink_by(0.0).gap(RIM).children(steps::view(s, room)));
    let last = s.step + 1 == STEPS.len();
    let slim = w < 420.0;
    // Where one is: the long one
    let dots = row().absolute(0.0, 0.0).size(room, low).center().gap(if w < 340.0 { 4.0 } else { 8.0 }).a11y_hidden().children((0..STEPS.len()).map(|i| {
        let on = i == s.step;
        el().key(format!("dot-{i}")).size(if on { if w < 340.0 { 16.0 } else { 24.0 } } else { 8.0 }, 8.0).radius(4.0).fill(if on { t.accent } else { t.ink(0.2) }).motion(rune::tok::motion::SNAPPY)
    }));
    let back = Button { word: if slim { String::new() } else { say("Back") }, ..Button::sign("back", say("Back")).size(40.0) };
    let mut foot = row().w_full().h(low).px(6.0).center_y();
    if s.step > 0 { foot = foot.child(back.go(s, "back", |s, tx| s.go(s.step - 1, tx))); }
    foot = foot.child(el().grow(1.0)).child(Button::word(say(if last { "Get started" } else { "Next" })).filled().size(40.0).go(s, "next", |s, tx| s.next(tx)));
    window::edges(window::ground(s).child(window::top(s, w, cx.is_maximized(), ("sun", "NakarOS".into()), tabs, vec![])).child(page) // untranslated
        .child(glass(t, 26.0, 0.7).key("foot").absolute(RIM, h - low - RIM).size(room, low).child(dots).child(foot)).children(window::toast(s, RIM)))
}

fn keys(s: &mut App, e: &KeyEvent, tx: &mut Tx) -> bool {
    match &e.key {
        Key::Escape | Key::Command('w' | 'q') => tx.quit(),
        Key::Right if e.mods.alt => s.go(s.step + 1, tx),
        Key::Left if e.mods.alt => s.go(s.step.saturating_sub(1), tx),
        Key::Function(11) => tx.toggle_maximized(),
        _ => return false,
    }
    true
}

pub fn main() {
    let spec = AppSpec::<App> { min_size: Some((300.0, 260.0)), on_key: Some(keys), ..AppSpec::new(say("Welcome to NakarOS"), (960.0, 700.0), App::new, view) };
    window::run("org.nakar.welcome", spec, |handle| {
        let mut s = App::new();
        s.handle = Some(handle.clone());
        if let Some(i) = std::env::args().nth(1).or_else(|| std::env::var("NAKAR_FILE").ok()).and_then(|a| STEPS.iter().position(|p| p.0 == a)) { s.step = i; }
        load(handle.clone());
        // "Use one of my photos" opens the Gallery, and it is changed there
        window::watch(handle, theme::state(), &["wallpaper"], |s: &mut App, _| if let Ok(now) = std::fs::read_to_string(theme::state().join("wallpaper")) { s.wall(&now); });
        s
    }, |_, _| CloseResponse::Close);
}

#[cfg(test)]
mod tests {
    #[test]
    fn how_the_person_is_called() {
        assert_eq!(super::first_name("ana:x:1000:100:Ana Ruiz,,,:/home/ana:/bin/sh\n"), "Ana");
        assert_eq!(super::first_name("nobody:x:1:1::/:/bin/sh"), "");
        assert_eq!(super::first_name(""), "");
    }
}

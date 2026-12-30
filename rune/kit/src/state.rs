//! What every app keeps. An app has a `Kit` inside and is read through it: `s.theme`, `s.notice(…)`.
use crate::{pictures::Pictures, theme::Theme};
use rune::{AppHandle, TextEdit, Tx};
use std::{collections::HashMap, ops::DerefMut, time::Duration};

/// An app with a `Kit` inside. It is enough to say where: `impl Deref<Target = Kit<App>>` and `DerefMut`.
pub trait Own: DerefMut<Target = Kit<Self>> + Sized + 'static {}
impl<S: DerefMut<Target = Kit<S>> + 'static> Own for S {}

type Chosen<S> = Box<dyn Fn(&mut S, usize)>;
/// A list that is open to choose from, beside the element with the key `from`.
pub struct Pick<S> { pub from: String, pub all: Vec<(String, bool)>, pub act: Chosen<S> }

pub struct Kit<S: 'static> {
    pub theme: Theme,
    pub title_font: String,
    pub pictures: Pictures,
    pub handle: Option<AppHandle<S>>,
    pub held: Option<(String, f32)>,
    /// What a slider was let go at, until the engine answers: it does not jump back meanwhile.
    pub sent: Option<(String, f32)>,
    /// The card that was looked for, framed.
    pub found: String,
    pub pick: Option<Pick<S>>,
    pub typed: HashMap<&'static str, TextEdit>,
    pub nothing: TextEdit,
    pub toast: Option<(String, bool)>,
    /// True while a desktop top bar carries the buttons of maximized windows (`$XDG_RUNTIME_DIR/nakar-bar.json`).
    pub bar_carried: bool,
    toasts: u64,
}
impl<S: 'static> Default for Kit<S> {
    fn default() -> Self {
        let theme = Theme::read();
        Kit { title_font: theme.title_family(), theme, pictures: Pictures::default(), handle: None, held: None, sent: None, found: String::new(), pick: None, typed: HashMap::new(), nothing: TextEdit::new(""), toast: None, bar_carried: crate::window::bar_carries(), toasts: 0 }
    }
}
impl<S: Own> Kit<S> {
    pub fn typed(&self, key: &str) -> &str { self.typed.get(key).map_or("", |e| &e.text) }
    pub fn open(&mut self, from: impl Into<String>, all: Vec<(String, bool)>, act: impl Fn(&mut S, usize) + 'static) {
        self.typed.remove("choices");
        self.pick = Some(Pick { from: from.into(), all, act: Box::new(act) });
    }
    pub fn held(&self, key: &str) -> Option<f32> {
        [&self.held, &self.sent].into_iter().flatten().find(|(k, _)| k == key).map(|(_, v)| *v)
    }
    pub fn hold(&mut self, key: &str, v: f32) { self.sent = None; self.held = Some((key.to_owned(), v)); }
    pub fn let_go(&mut self, key: &str) -> Option<f32> {
        let (k, v) = self.held.take()?;
        if k != key { return None; }
        self.sent = Some((k, v));
        Some(v)
    }
    /// A line below that goes away by itself.
    pub fn notice(&mut self, what: String, bad: bool) {
        self.toast = Some((what, bad));
        self.toasts += 1;
        let (n, Some(h)) = (self.toasts, self.handle.clone()) else { return };
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(if bad { 6000 } else { 2600 }));
            h.update_if(move |s, _| s.toasts == n && s.toast.take().is_some());
        });
    }
    /// The theme has changed, or its light and dark.
    pub fn dress(&mut self, tx: &mut Tx) {
        self.theme = Theme::read();
        self.title_font = self.theme.title_family();
        for f in self.theme.fonts() { tx.add_static_font(f); }
        tx.set_font_families(self.theme.family(), "ui-monospace");
    }
}

/// Writes a file whole or not at all.
pub fn write(at: &std::path::Path, what: &str) -> std::io::Result<()> {
    if let Some(folder) = at.parent() { std::fs::create_dir_all(folder)?; }
    let half = at.with_extension("half");
    std::fs::write(&half, what)?;
    std::fs::rename(&half, at)
}
pub fn config() -> std::path::PathBuf {
    std::env::var_os("XDG_CONFIG_HOME").map_or_else(|| std::path::Path::new(&std::env::var_os("HOME").unwrap_or_default()).join(".config"), Into::into).join("nakar")
}
/// `nakar …`, without waiting for it.
pub fn nakar(args: &[&str]) {
    let Ok(mut child) = std::process::Command::new(std::env::var_os("NAKAR_BIN").unwrap_or_else(|| "nakar".into())).args(args).spawn() else { return };
    std::thread::spawn(move || child.wait());
}

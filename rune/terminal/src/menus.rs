//! Options menu (from the top bar) and right-click context menu for Terminal panes.
use crate::*;
use nakar_kit::parts::*;
use nakar_kit::words::said;
use rune::{Align, Cursor, El, Side, Transition, Tx, col, el, row, text};

#[derive(Clone)]
pub struct MenuItem {
    pub label: String,
    pub sign: &'static str,
    pub act: String,
    pub key: &'static str,
    pub checked: Option<bool>,
    pub enabled: bool,
    pub sep: bool,
}

impl MenuItem {
    fn sep() -> Self {
        MenuItem { label: String::new(), sign: "", act: String::new(), key: "", checked: None, enabled: false, sep: true }
    }
    fn item(label: String, sign: &'static str, act: impl Into<String>, key: &'static str) -> Self {
        MenuItem { label, sign, act: act.into(), key, checked: None, enabled: true, sep: false }
    }
    fn toggle(label: String, on: bool, act: impl Into<String>) -> Self {
        MenuItem { label, sign: "", act: act.into(), key: "", checked: Some(on), enabled: true, sep: false }
    }
    fn enabled(mut self, ok: bool) -> Self { self.enabled = ok; self }
}

pub enum MenuKind {
    Options,
    Context { x: f32, y: f32, link: Option<(bool, String)> },
}

pub struct OpenMenu {
    pub kind: MenuKind,
    pub items: Vec<MenuItem>,
    pub active: usize,
}

pub fn options_items(s: &App) -> Vec<MenuItem> {
    let p = &s.prefs;
    // untranslated: from here
    vec![
        MenuItem::item(say("New tab"), "plus", "tab", "Ctrl+Shift+T"),
        MenuItem::item(say("New window"), "window", "window", "Ctrl+Shift+N"),
        MenuItem::item(say("Split to the right"), "columns", "split:right", "Ctrl+Shift+D"),
        MenuItem::item(say("Split downward"), "list", "split:down", "Ctrl+Shift+E"),
        MenuItem::sep(),
        MenuItem::item(say("Larger letters"), "type", "size:1", "Ctrl++"),
        MenuItem::item(say("Smaller letters"), "minus", "size:-1", "Ctrl+−"),
        MenuItem::sep(),
        MenuItem::toggle(say("Dark paper"), p.paper == "dark", "paper:dark"),
        MenuItem::toggle(say("Light paper"), p.paper == "light", "paper:light"),
        MenuItem::toggle(say("Like the desktop"), p.paper == "auto", "paper:auto"),
        MenuItem::sep(),
        MenuItem::toggle(say("Suggest while writing"), p.help, "toggle:help"),
        MenuItem::toggle(say("Greeting when opening"), p.hello, "toggle:hello"),
        MenuItem::toggle(say("Drawing in the background"), p.drawing, "toggle:drawing"),
    ]
    // untranslated: to here
}

pub fn context_items(marked: bool, link: Option<&(bool, String)>) -> Vec<MenuItem> {
    let mut items = Vec::new();
    if let Some((is_url, text)) = link {
        let is_dir = !is_url && std::path::Path::new(text).is_dir();
        items.push(MenuItem::item(say(if *is_url { "Open link" } else { "Open" }), "forward", "follow", ""));
        if !*is_url && !is_dir {
            items.push(MenuItem::item(say("Show in its folder"), "folder", "show", ""));
        }
        items.push(MenuItem::item(say(if *is_url { "Copy link" } else { "Copy path" }), "copy", "copyLink", ""));
        items.push(MenuItem::sep());
    }
    // untranslated: from here
    items.extend([
        MenuItem::item(say("Copy"), "copy", "copy", "Ctrl+C").enabled(marked),
        MenuItem::item(say("Paste"), "paste", "paste", "Ctrl+V"),
        MenuItem::item(say("Select all"), "", "all", "Ctrl+Shift+A"),
        MenuItem::sep(),
        MenuItem::item(say("Search"), "search", "search", "Ctrl+Shift+F"),
        MenuItem::item(say("Open this folder"), "folder", "folder", ""),
        MenuItem::item(said("Clear", "terminal"), "erase", "clear", "Ctrl+Shift+K"),
        MenuItem::sep(),
        MenuItem::item(say("Split to the right"), "columns", "split:right", "Ctrl+Shift+D"),
        MenuItem::item(say("Split downward"), "list", "split:down", "Ctrl+Shift+E"),
        MenuItem::item(say("Close"), "close", "close", "Ctrl+Shift+W"),
    ]);
    // untranslated: to here
    items
}

pub fn first_enabled(items: &[MenuItem]) -> usize {
    items.iter().position(|i| !i.sep && i.enabled).unwrap_or(0)
}

pub fn step(menu: &mut OpenMenu, dir: isize) {
    let n = menu.items.len();
    if n == 0 { return; }
    let mut i = menu.active as isize;
    for _ in 0..n {
        i = (i + dir).rem_euclid(n as isize);
        let it = &menu.items[i as usize];
        if !it.sep && it.enabled {
            menu.active = i as usize;
            return;
        }
    }
}

pub fn view(s: &App, w: f32, h: f32) -> Option<El> {
    let menu = s.menu.as_ref()?;
    let t = &s.theme;
    let menu_w = 276.0_f32.min(w - 24.0);
    let est_h = menu.items.iter().map(|i| if i.sep { 9.0 } else { 34.0 }).sum::<f32>() + 12.0;

    let mut rows = col().w_full().gap(2.0);
    for (idx, it) in menu.items.iter().enumerate() {
        if it.sep {
            rows = rows.child(el().w_full().h(7.0).px(8.0).center_y().child(el().w_full().h(1.0).fill(t.ink(0.08))));
            continue;
        }
        let active = idx == menu.active && it.enabled;
        let ink = if !it.enabled {
            t.ink(0.28)
        } else if it.checked == Some(true) {
            t.accent_text
        } else {
            t.text
        };
        let lead = if let Some(on) = it.checked {
            row().size(18.0, 18.0).center().child(if on { icon("check", 14.0, t.accent_text) } else { el().size(14.0, 14.0) })
        } else if !it.sign.is_empty() {
            row().size(18.0, 18.0).center().child(icon(it.sign, 15.0, if it.enabled { t.muted } else { t.ink(0.22) }))
        } else {
            el().size(18.0, 18.0)
        };
        let act = it.act.clone();
        let enabled = it.enabled;
        let mut r = row().key(format!("menu-item-{idx}")).role("menuitem").label(it.label.clone())
            .w_full().h(32.0).px(10.0).gap(10.0).center_y().radius(10.0)
            .fill(if active { t.ink(0.08) } else { t.ink(0.0) })
            .child(lead.a11y_hidden())
            .child(text(it.label.clone()).font(font(13.0, if it.checked == Some(true) { 640.0 } else { 520.0 })).color(ink).truncate().grow(1.0).min_w(0.0).a11y_hidden());
        if !it.key.is_empty() {
            r = r.child(text(it.key).font(font(11.5, 500.0)).color(if it.enabled { t.muted } else { t.ink(0.22) }).shrink_by(0.0).a11y_hidden());
        }
        if enabled {
            r = r.cursor(Cursor::Pointer).hover(t.ink(0.08))
                .on_hover_change(move |s: &mut App, on, _| { if on && let Some(m) = &mut s.menu { m.active = idx; } })
                .on_press(move |s: &mut App, tx: &mut Tx| s.run_menu_action(&act, tx));
        }
        rows = rows.child(r);
    }

    let card = glass(t, 16.0, 0.96).key("term-menu").role("menu").w(menu_w).padding(6.0)
        .modal(true, |s: &mut App| s.menu = None)
        .transition(Transition::opacity())
        .child(rows);

    let positioned = match menu.kind {
        MenuKind::Options => card.anchored("btn-more", Side::Bottom, Align::End, 6.0),
        MenuKind::Context { x, y, .. } => {
            let px = x.clamp(8.0, (w - menu_w - 8.0).max(8.0));
            let py = y.clamp(8.0, (h - est_h - 8.0).max(8.0));
            card.absolute(px, py)
        }
    };
    Some(positioned)
}

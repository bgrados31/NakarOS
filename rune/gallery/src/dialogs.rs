//! Context menus, prompts (New album / Rename album / Rename file), and confirmation dialogs.
use crate::App;
use nakar_kit::{
    parts::{Button, font, glass, icon, input, quiet},
    words::say,
};
use rune::{Color, Cursor, El, TextEdit, Tx, col, edit_access_opt, el, row, text};

#[derive(Clone)]
pub struct MenuItem {
    pub label: String,
    pub icon: &'static str,
    pub shortcut: &'static str,
    pub action: MenuAction,
    pub checked: bool,
    pub danger: bool,
    pub enabled: bool,
    pub separator: bool,
}

impl MenuItem {
    pub fn act(label: String, icon: &'static str, action: MenuAction) -> Self {
        Self {
            label,
            icon,
            shortcut: "",
            action,
            checked: false,
            danger: false,
            enabled: true,
            separator: false,
        }
    }
    pub fn sep() -> Self {
        Self {
            label: String::new(),
            icon: "",
            shortcut: "",
            action: MenuAction::None,
            checked: false,
            danger: false,
            enabled: false,
            separator: true,
        }
    }
    pub fn key(mut self, k: &'static str) -> Self { self.shortcut = k; self }
    pub fn checked(mut self, on: bool) -> Self { self.checked = on; self }
    pub fn danger(mut self) -> Self { self.danger = true; self }
    pub fn enabled(mut self, on: bool) -> Self { self.enabled = on; self }
}

#[derive(Clone)]
pub enum MenuAction {
    None,
    Open(String),
    ToggleFav(Vec<String>, bool),
    CopyPaths(Vec<String>),
    CopyImage,
    SetWallpaper(String),
    Reveal(String),
    NewAlbum(Vec<String>),
    AddToAlbum(String, Vec<String>),
    RemoveFromAlbum(String, Vec<String>),
    Trash(Vec<String>),
    RenameAlbum(String),
    DropAlbum(String),
    SetZoom(i32),
    DrawSatty,
    RotateRight,
    RenameCurrent,
    Slideshow,
    Fullscreen,
    PickSub(String),
    PickAudio(i32),
}

pub struct MenuPopup {
    pub x: f32,
    pub y: f32,
    pub items: Vec<MenuItem>,
    pub active: usize,
    pub width: f32,
}

impl MenuPopup {
    pub fn new(x: f32, y: f32, width: f32, items: Vec<MenuItem>) -> Self {
        let active = items.iter().position(|i| !i.separator && i.enabled).unwrap_or(0);
        Self { x, y, items, active, width }
    }

    pub fn step(&mut self, dir: isize) {
        let n = self.items.len();
        if n == 0 { return; }
        let mut cur = self.active;
        for _ in 0..n {
            cur = ((cur as isize + dir).rem_euclid(n as isize)) as usize;
            if !self.items[cur].separator && self.items[cur].enabled {
                self.active = cur;
                return;
            }
        }
    }
}

#[derive(Clone)]
pub enum PromptKind {
    NewAlbum(Vec<String>),
    RenameAlbum(String),
    RenameFile(String),
}

pub struct PromptDialog {
    pub title: String,
    pub confirm_label: String,
    pub edit: TextEdit,
    pub kind: PromptKind,
}

#[derive(Clone)]
pub enum ConfirmKind {
    DropAlbum(String),
    DiscardEdits,
}

pub struct ConfirmDialog {
    pub title: String,
    pub body: String,
    pub confirm_label: String,
    pub danger: bool,
    pub kind: ConfirmKind,
}

pub fn render_menu(s: &App, w: f32, h: f32) -> Option<El> {
    let menu = s.menu.as_ref()?;
    let t = &s.theme;
    let est_h: f32 = menu
        .items
        .iter()
        .map(|it| if it.separator { 9.0 } else { 36.0 })
        .sum::<f32>()
        + 12.0;
    let mw = menu.width.min((w - 20.0).max(180.0));
    let px = menu.x.clamp(10.0, (w - mw - 10.0).max(10.0));
    let py = menu.y.clamp(10.0, (h - est_h - 10.0).max(10.0));

    let mut list = col().w(mw).padding(6.0).gap(1.0);
    for (i, item) in menu.items.iter().enumerate() {
        if item.separator {
            list = list.child(el().w_full().h(1.0).my(3.0).fill(t.ink(0.10)));
            continue;
        }
        let selected = i == menu.active;
        let enabled = item.enabled;
        let ink = if !enabled {
            t.muted.alpha(0.45)
        } else if item.danger {
            t.danger
        } else if item.checked {
            t.accent_text
        } else {
            t.text
        };
        let act = item.action.clone();
        let mut r = row()
            .key(format!("menu-it-{i}"))
            .role("menuitem")
            .label(item.label.clone())
            .w_full()
            .h(34.0)
            .px(10.0)
            .gap(10.0)
            .center_y()
            .radius(10.0)
            .fill(if selected && enabled { t.ink(0.08) } else { t.ink(0.0) });
        if enabled {
            r = r
                .cursor(Cursor::Pointer)
                .hover(t.ink(0.09))
                .on_press(move |s: &mut App, tx: &mut Tx| {
                    s.menu = None;
                    s.run_menu_action(act.clone(), tx);
                });
        }
        let left_icon = if !item.icon.is_empty() {
            item.icon
        } else if item.checked {
            "check"
        } else {
            ""
        };
        r = r.child(
            el().size(18.0, 18.0)
                .shrink_by(0.0)
                .center()
                .children((!left_icon.is_empty()).then(|| icon(left_icon, 16.0, ink))),
        );
        r = r.child(
            text(item.label.clone())
                .font(font(13.0, if item.checked { 640.0 } else { 520.0 }))
                .color(ink)
                .grow(1.0)
                .min_w(0.0)
                .truncate(),
        );
        if item.checked && !item.icon.is_empty() {
            r = r.child(icon("check", 14.0, t.accent_text));
        } else if !item.shortcut.is_empty() {
            r = r.child(quiet(t, item.shortcut));
        }
        list = list.child(r);
    }

    Some(
        el().key("menu-scrim")
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .on_press(|s: &mut App| s.menu = None)
            .child(
                glass(t, 16.0, 0.96)
                    .key("menu-panel")
                    .absolute(px, py)
                    .shadow(4.0, 22.0, Color::BLACK.alpha(0.22))
                    .on_press(|_: &mut App| {})
                    .child(list),
            ),
    )
}

pub fn render_prompt(s: &App, w: f32) -> Option<El> {
    let p = s.prompt.as_ref()?;
    let t = &s.theme;
    let pw = 360.0f32.min((w - 32.0).max(240.0));
    let can_submit = !p.edit.text.trim().is_empty();
    let card = glass(t, 24.0, 0.96)
        .key("prompt-card")
        .w(pw)
        .padding(22.0)
        .shadow(6.0, 28.0, Color::BLACK.alpha(0.25))
        .on_press(|_: &mut App| {})
        .child(
            col()
                .w_full()
                .gap(14.0)
                .child(text(p.title.clone()).font(font(17.0, 700.0)).color(t.text))
                .child(
                    input(t, "prompt-edit", &p.edit, &p.title, false)
                        .w_full()
                        .on_edit_opt(edit_access_opt(|s: &mut App| {
                            s.prompt.as_mut().map(|pr| &mut pr.edit)
                        }))
                        .on_submit(|s: &mut App, tx: &mut Tx| s.submit_prompt(tx)),
                )
                .child(
                    row()
                        .w_full()
                        .gap(8.0)
                        .justify_end()
                        .child(Button::word(say("Cancel")).size(34.0).go(s, "prompt-cancel", |s, _| {
                            s.prompt = None;
                        }))
                        .child({
                            let btn = Button::word(p.confirm_label.clone())
                                .size(34.0)
                                .filled()
                                .go(s, "prompt-ok", |s, tx| s.submit_prompt(tx));
                            if can_submit { btn } else { btn.opacity(0.45) }
                        }),
                ),
        );

    Some(
        el().key("prompt-scrim")
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .fill(Color::BLACK.alpha(0.32))
            .center()
            .on_press(|s: &mut App| s.prompt = None)
            .child(card),
    )
}

pub fn render_confirm(s: &App, w: f32) -> Option<El> {
    let c = s.confirm.as_ref()?;
    let t = &s.theme;
    let cw = 360.0f32.min((w - 32.0).max(240.0));
    let mut ok = Button::word(c.confirm_label.clone()).size(34.0).filled();
    if c.danger {
        ok = ok.danger();
    }
    let card = glass(t, 24.0, 0.96)
        .key("confirm-card")
        .w(cw)
        .padding(22.0)
        .shadow(6.0, 28.0, Color::BLACK.alpha(0.25))
        .on_press(|_: &mut App| {})
        .child(
            col()
                .w_full()
                .gap(12.0)
                .child(text(c.title.clone()).font(font(17.0, 700.0)).color(t.text))
                .child(text(c.body.clone()).font(font(13.5, 480.0)).color(t.muted).wrap())
                .child(
                    row()
                        .w_full()
                        .gap(8.0)
                        .pt(4.0)
                        .justify_end()
                        .child(Button::word(say("Cancel")).size(34.0).go(s, "confirm-cancel", |s, _| {
                            s.confirm = None;
                        }))
                        .child(ok.go(s, "confirm-ok", |s, tx| s.submit_confirm(tx))),
                ),
        );

    Some(
        el().key("confirm-scrim")
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .fill(Color::BLACK.alpha(0.32))
            .center()
            .on_press(|s: &mut App| s.confirm = None)
            .child(card),
    )
}

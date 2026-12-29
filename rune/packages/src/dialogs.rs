//! Menus, modal prompts (text/password/confirm), conflict dialog (`Clash.qml` parity),
//! and QuickLook overlay for Rune Packages.
use crate::App;
use crate::bridge::WorkerHandle;
use crate::model::{base_name, parent_dir};
use nakar_kit::{
    parts::{Button, RIM, boxed, font, glass, icon, input, title_font},
    words::{fill, say},
};
use rune::{Color, Cursor, El, SurfaceFit, TextEdit, Tx, col, edit_access_opt, el, row, text};

#[derive(Debug, Clone)]
pub struct MenuItem {
    pub sep: bool,
    pub label: String,
    pub icon: &'static str,
    pub act: String,
    pub key: String,
    pub on: bool,
    pub danger: bool,
}

impl MenuItem {
    pub fn sep() -> Self {
        Self { sep: true, label: String::new(), icon: "", act: String::new(), key: String::new(), on: false, danger: false }
    }
    pub fn act(label: String, ic: &'static str, act: impl Into<String>) -> Self {
        Self { sep: false, label, icon: ic, act: act.into(), key: String::new(), on: false, danger: false }
    }
    pub fn key(mut self, k: impl Into<String>) -> Self { self.key = k.into(); self }
    pub fn on(mut self, on: bool) -> Self { self.on = on; self }
    pub fn danger(mut self) -> Self { self.danger = true; self }
}

pub fn tidy_menu(items: Vec<MenuItem>) -> Vec<MenuItem> {
    let mut out: Vec<MenuItem> = Vec::new();
    for it in items {
        if it.sep {
            if !out.is_empty() && !out.last().unwrap().sep {
                out.push(it);
            }
        } else {
            out.push(it);
        }
    }
    while out.last().is_some_and(|x| x.sep) {
        out.pop();
    }
    out
}

#[derive(Debug, Clone)]
pub struct MenuPopup {
    pub x: f32,
    pub y: f32,
    pub items: Vec<MenuItem>,
    pub active: usize,
}

impl MenuPopup {
    pub fn new(x: f32, y: f32, items: Vec<MenuItem>) -> Self {
        let items = tidy_menu(items);
        let active = items.iter().position(|i| !i.sep).unwrap_or(0);
        Self { x, y, items, active }
    }

    pub fn step(&mut self, dir: i32) {
        let n = self.items.len();
        if n == 0 {
            return;
        }
        let mut i = self.active as i32;
        for _ in 0..n {
            i = (i + dir).rem_euclid(n as i32);
            if !self.items[i as usize].sep {
                self.active = i as usize;
                return;
            }
        }
    }
}

#[derive(Debug, Clone)]
pub enum PromptKind {
    Mkdir,
    Rename { path: String, old_name: String },
    SetPassword,
    OpenPassword { wrong: bool },
    JobPassword { args: Vec<String>, opts: serde_json::Value, job_kind: &'static str },
}

#[derive(Debug, Clone)]
pub struct PromptDialog {
    pub title: String,
    pub accept_label: String,
    pub secret: bool,
    pub edit: TextEdit,
    pub kind: PromptKind,
}

#[derive(Clone)]
pub enum ConfirmKind {
    AddReplace { paths: Vec<String>, dest: String },
    RemoveLarge { inner_paths: Vec<String> },
    Bomb { worker: WorkerHandle },
    SaveBack { entry_path: String, temp_path: String },
}

#[derive(Clone)]
pub struct ConfirmDialog {
    pub title: String,
    pub body: String,
    pub accept_label: String,
    pub danger: bool,
    pub kind: ConfirmKind,
}

#[derive(Clone)]
pub enum ClashKind {
    Engine { worker: WorkerHandle },
    CreateFile { file: String, format: String, is_convert: bool, job_index: usize },
}

#[derive(Clone)]
pub struct ClashDialog {
    pub path: String,
    pub single: bool,
    pub apply_all: bool,
    pub kind: ClashKind,
}

#[derive(Debug, Clone, Default)]
pub struct QuickLookState {
    pub open: bool,
    pub loading: bool,
    pub entry_path: String,
    pub disk_path: String,
    pub name: String,
    pub ok: bool,
    pub kind: String,
    pub image: String,
    pub text: String,
    pub msg: String,
}

pub fn render_menu(s: &App, menu: &MenuPopup, w: f32, h: f32) -> El {
    let t = &s.theme;
    let mw = 264.0f32.min((w - 2.0 * RIM).max(180.0));
    let est_h: f32 = menu
        .items
        .iter()
        .map(|it| if it.sep { 9.0 } else { 36.0 })
        .sum::<f32>()
        + 12.0;
    let mh = est_h.min((h - 24.0).max(80.0));
    let mx = menu.x.clamp(10.0, (w - mw - 10.0).max(10.0));
    let my = menu.y.clamp(10.0, (h - mh - 10.0).max(10.0));

    let mut list = col().w(mw - 12.0).gap(2.0);
    for (idx, it) in menu.items.iter().enumerate() {
        if it.sep {
            list = list.child(el().w(mw - 24.0).h(1.0).mx(6.0).my(3.0).fill(t.ink(0.1)));
            continue;
        }
        let act = it.act.clone();
        let active = idx == menu.active;
        let fg = if it.danger {
            t.danger
        } else if it.on {
            t.accent
        } else {
            t.text
        };
        let ic_name = if !it.icon.is_empty() {
            it.icon
        } else if it.on {
            "check" // untranslated
        } else {
            ""
        };
        let mut r = row()
            .key(format!("pmi-{idx}"))
            .w(mw - 12.0)
            .h(34.0)
            .px(10.0)
            .gap(10.0)
            .center_y()
            .radius(9.0)
            .fill(if active { t.ink(0.08) } else { Color::TRANSPARENT })
            .hover(t.ink(0.09))
            .cursor(Cursor::Pointer)
            .on_press(move |s: &mut App, tx: &mut Tx| {
                s.menu = None;
                s.run_action(&act, tx);
            });
        if !ic_name.is_empty() {
            r = r.child(icon(ic_name, 16.0, fg));
        } else {
            r = r.child(el().size(16.0, 16.0));
        }
        r = r.child(text(it.label.clone()).font(font(13.5, if it.on { 620.0 } else { 520.0 })).color(fg).truncate().grow(1.0));
        if !it.key.is_empty() {
            r = r.child(text(it.key.clone()).font(font(11.5, 500.0)).color(t.muted));
        }
        list = list.child(r);
    }

    el().key("pkg-menu-bg")
        .absolute(0.0, 0.0)
        .size(w, h)
        .on_press(|s: &mut App| s.menu = None)
        .on_secondary_press(|s: &mut App, _, _| s.menu = None)
        .child(
            glass(t, 16.0, 0.94)
                .key("pkg-menu-box")
                .absolute(mx, my)
                .w(mw)
                .padding(6.0)
                .shadow(8.0, 26.0, Color::BLACK.alpha(if t.dark { 0.45 } else { 0.16 }))
                .on_press(|_: &mut App| {})
                .child(list),
        )
}

pub fn render_prompt(s: &App, p: &PromptDialog, w: f32, h: f32) -> El {
    let t = &s.theme;
    let bw = 440.0f32.min((w - 2.0 * RIM).max(260.0));
    let field = boxed(
        t,
        if p.secret { "lock" } else { "" },
        input(t, "pkg-prompt-edit", &p.edit, "", p.secret)
            .on_submit(|s: &mut App, tx: &mut Tx| s.submit_prompt(tx))
            .on_edit_opt(edit_access_opt(|s: &mut App| s.prompt.as_mut().map(|x| &mut x.edit))),
    )
    .w(bw - 44.0);

    el().key("pkg-prompt-bg")
        .absolute(0.0, 0.0)
        .size(w, h)
        .fill(Color::BLACK.alpha(if t.dark { 0.56 } else { 0.34 }))
        .center()
        .on_press(|s: &mut App, tx: &mut Tx| s.cancel_prompt(tx))
        .child(
            glass(t, 24.0, 0.94)
                .key("pkg-prompt-box")
                .w(bw)
                .padding(22.0)
                .shadow(10.0, 32.0, Color::BLACK.alpha(if t.dark { 0.5 } else { 0.2 }))
                .on_press(|_: &mut App| {})
                .child(
                    col()
                        .w(bw - 44.0)
                        .gap(14.0)
                        .child(text(p.title.clone()).font(title_font(s, 18.0)).color(t.text))
                        .child(field)
                        .child(
                            row()
                                .w(bw - 44.0)
                                .gap(8.0)
                                .center_y()
                                .child(el().grow(1.0))
                                .child(Button::word(say("Cancel")).go(s, "pr-cancel", |s, tx| s.cancel_prompt(tx)))
                                .child(Button::word(p.accept_label.clone()).filled().go(s, "pr-ok", |s, tx| s.submit_prompt(tx))),
                        ),
                ),
        )
}

pub fn render_confirm(s: &App, cf: &ConfirmDialog, w: f32, h: f32) -> El {
    let t = &s.theme;
    let bw = 468.0f32.min((w - 2.0 * RIM).max(260.0));
    let ok_btn = if cf.danger {
        Button::word(cf.accept_label.clone()).filled().danger().go(s, "cf-ok", |s, tx| s.submit_confirm(tx))
    } else {
        Button::word(cf.accept_label.clone()).filled().go(s, "cf-ok", |s, tx| s.submit_confirm(tx))
    };

    el().key("pkg-confirm-bg")
        .absolute(0.0, 0.0)
        .size(w, h)
        .fill(Color::BLACK.alpha(if t.dark { 0.56 } else { 0.34 }))
        .center()
        .on_press(|s: &mut App| s.cancel_confirm())
        .child(
            glass(t, 24.0, 0.94)
                .key("pkg-confirm-box")
                .w(bw)
                .padding(22.0)
                .shadow(10.0, 32.0, Color::BLACK.alpha(if t.dark { 0.5 } else { 0.2 }))
                .on_press(|_: &mut App| {})
                .child(
                    col()
                        .w(bw - 44.0)
                        .gap(12.0)
                        .child(text(cf.title.clone()).font(title_font(s, 18.0)).color(t.text))
                        .child(text(cf.body.clone()).font(font(13.5, 480.0)).color(t.muted).w(bw - 44.0))
                        .child(
                            row()
                                .w(bw - 44.0)
                                .pt(6.0)
                                .gap(8.0)
                                .center_y()
                                .child(el().grow(1.0))
                                .child(Button::word(say("Cancel")).go(s, "cf-cancel", |s, _| s.cancel_confirm()))
                                .child(ok_btn),
                        ),
                ),
        )
}

pub fn render_clash(s: &App, cl: &ClashDialog, w: f32, h: f32) -> El {
    let t = &s.theme;
    let bw = 520.0f32.min((w - 2.0 * RIM).max(280.0));
    let sub = fill(
        "\"%1\" is already in \"%2\".",
        &[&base_name(&cl.path), &base_name(&parent_dir(&cl.path))],
    );
    let mut inner = col()
        .w(bw - 44.0)
        .gap(12.0)
        .child(text(say("ALREADY EXISTS")).font(title_font(s, 18.0)).color(t.text))
        .child(text(sub).font(font(13.5, 480.0)).color(t.muted).w(bw - 44.0));

    if !cl.single {
        inner = inner.child(
            row()
                .key("clash-all")
                .h(34.0)
                .gap(10.0)
                .center_y()
                .cursor(Cursor::Pointer)
                .on_press(|s: &mut App| {
                    if let Some(c) = s.clash.as_mut() {
                        c.apply_all = !c.apply_all;
                    }
                })
                .child(
                    el().size(18.0, 18.0)
                        .radius(5.0)
                        .fill(if cl.apply_all { t.accent } else { Color::TRANSPARENT })
                        .border(1.5, if cl.apply_all { t.accent } else { t.ink(0.32) })
                        .center()
                        .child(if cl.apply_all { icon("check", 12.0, t.on_accent) } else { el() }),
                )
                .child(text(say("Apply to all conflicts")).font(font(13.5, 520.0)).color(t.text)),
        );
    }

    let first_lbl = if cl.single { say("CANCEL") } else { say("SKIP") };
    inner = inner.child(
        row()
            .w(bw - 44.0)
            .pt(6.0)
            .gap(8.0)
            .center_y()
            .child(el().grow(1.0))
            .child(Button::word(first_lbl).go(s, "cl-skip", |s, tx| s.answer_clash("skip", tx)))
            .child(Button::word(say("REPLACE")).go(s, "cl-rep", |s, tx| s.answer_clash("replace", tx)))
            .child(Button::word(say("KEEP BOTH")).filled().go(s, "cl-both", |s, tx| s.answer_clash("both", tx))),
    );

    el().key("pkg-clash-bg")
        .absolute(0.0, 0.0)
        .size(w, h)
        .fill(Color::BLACK.alpha(if t.dark { 0.56 } else { 0.34 }))
        .center()
        .on_press(|s: &mut App| s.cancel_clash())
        .child(
            glass(t, 24.0, 0.94)
                .key("pkg-clash-box")
                .w(bw)
                .padding(22.0)
                .shadow(10.0, 32.0, Color::BLACK.alpha(if t.dark { 0.5 } else { 0.2 }))
                .on_press(|_: &mut App| {})
                .child(inner),
        )
}

pub fn render_quick_look(s: &App, w: f32, h: f32) -> El {
    let t = &s.theme;
    let q = &s.quick;
    let cw = (w - 88.0).clamp(300.0, 780.0);
    let ch = (h - 110.0).clamp(240.0, 620.0);
    let body_w = cw - 32.0;
    let body_h = ch - 76.0;

    let body = if q.loading {
        el().size(body_w, body_h)
            .center()
            .child(text(say("Opening…")).font(font(14.0, 500.0)).color(t.muted))
    } else if !q.image.is_empty()
        && let Some(px) = s.kit.pictures.contain(&q.image, body_w, body_h)
    {
        el().size(body_w, body_h)
            .radius(14.0)
            .clip_rounded(14.0)
            .fill(if t.dark { Color::srgb_u8(16, 16, 20) } else { t.ink(0.04) })
            .center()
            .child(el().size(body_w, body_h).pixels_fit(&px, SurfaceFit::Fit))
    } else if !q.text.is_empty() {
        el().size(body_w, body_h)
            .radius(14.0)
            .fill(if t.dark { Color::srgb_u8(20, 20, 24) } else { Color::WHITE })
            .border(1.0, t.ink(0.1))
            .padding(18.0)
            .clip_rounded(14.0)
            .child(text(q.text.clone()).font(font(13.0, 460.0)).color(t.text).w(body_w - 36.0))
    } else {
        let msg = if !q.msg.is_empty() { q.msg.clone() } else { say("No preview") };
        el().size(body_w, body_h)
            .center()
            .child(text(msg).font(font(14.0, 500.0)).color(t.muted))
    };

    let mut hdr = row()
        .w(body_w)
        .h(38.0)
        .gap(8.0)
        .center_y()
        .child(text(q.name.clone()).font(title_font(s, 16.0)).color(t.text).truncate().grow(1.0));
    if s.mode == "open" {
        hdr = hdr.child(Button::word(say("Extract")).go(s, "ql-ext", |s, tx| {
            s.quick.open = false;
            s.run_action("extract", tx);
        }));
    }
    hdr = hdr
        .child(Button::word(say("Open")).filled().go(s, "ql-open", |s, tx| {
            s.quick.open = false;
            s.run_action("open", tx);
        }))
        .child(Button::sign("close", say("Close  ·  Esc")).go(s, "ql-close", |s, _| {
            s.quick.open = false;
        }));

    el().key("pkg-quicklook")
        .absolute(0.0, 0.0)
        .size(w, h)
        .fill(Color::BLACK.alpha(if t.dark { 0.62 } else { 0.38 }))
        .center()
        .on_press(|s: &mut App| s.quick.open = false)
        .child(
            glass(t, 24.0, 0.94)
                .w(cw)
                .h(ch)
                .padding(16.0)
                .shadow(12.0, 36.0, Color::BLACK.alpha(if t.dark { 0.52 } else { 0.22 }))
                .on_press(|_: &mut App| {})
                .child(col().w(body_w).gap(12.0).child(hdr).child(body)),
        )
}

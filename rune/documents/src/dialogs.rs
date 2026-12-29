//! Menus, Prompt, Confirm (1–3 buttons), and Signature Pad (`SignPad.qml` parity) for Rune Documents.
use crate::App;
use crate::model::SignData;
use nakar_kit::{
    parts::{Button, RIM, font, glass, icon, input, quiet, title_font},
    words::say,
};
use rune::{
    Color, Cursor, Drag, El, LineCap, Phase, Shape, TextEdit, Tx, col, edit_access_opt, el, row,
    text,
};

#[derive(Debug, Clone)]
pub struct MenuItem {
    pub sep: bool,
    pub label: String,
    pub glyph: &'static str,
    pub act: String,
    pub key: String,
    pub checked: bool,
    pub danger: bool,
}

impl MenuItem {
    pub fn sep() -> Self {
        Self { sep: true, label: String::new(), glyph: "", act: String::new(), key: String::new(), checked: false, danger: false }
    }
    pub fn act(label: String, glyph: &'static str, act: impl Into<String>) -> Self {
        Self { sep: false, label, glyph, act: act.into(), key: String::new(), checked: false, danger: false }
    }
    pub fn key(mut self, k: impl Into<String>) -> Self { self.key = k.into(); self }
    pub fn on(mut self, checked: bool) -> Self { self.checked = checked; self }
    pub fn danger(mut self) -> Self { self.danger = true; self }
}

pub fn tidy_menu(items: Vec<MenuItem>) -> Vec<MenuItem> {
    let mut out: Vec<MenuItem> = Vec::new();
    for it in items {
        if it.sep && (out.is_empty() || out.last().is_some_and(|x| x.sep)) {
            continue;
        }
        out.push(it);
    }
    while out.last().is_some_and(|x| x.sep) {
        out.pop();
    }
    out
}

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
        if self.items.is_empty() { return; }
        let n = self.items.len() as i32;
        for s in 1..=n {
            let idx = (self.active as i32 + dir * s).rem_euclid(n) as usize;
            if !self.items[idx].sep {
                self.active = idx;
                break;
            }
        }
    }
}

#[derive(Clone)]
pub enum PromptKind {
    Password(String),
    Rename(String),
    Goto,
    ProtectFirst,
    ProtectSecond(String),
}

pub struct PromptDialog {
    pub title: String,
    pub confirm_label: String,
    pub edit: TextEdit,
    pub secret: bool,
    pub kind: PromptKind,
}

#[derive(Clone)]
pub enum ConfirmAction {
    Close,
    GuardDrop,
    GuardSave,
    DiskReload,
    DiskKeep,
    SaveForce,
    SaveAs,
    SaveUnsigned,
    OpenUrl(String),
}

#[derive(Clone)]
pub struct ConfirmButton {
    pub label: String,
    pub filled: bool,
    pub danger: bool,
    pub action: ConfirmAction,
}

pub struct ConfirmDialog {
    pub title: String,
    pub body: String,
    pub buttons: Vec<ConfirmButton>,
    pub enter_action: ConfirmAction,
}

#[derive(Default)]
pub struct SignPadDialog {
    pub strokes: Vec<Vec<[f32; 2]>>,
    pub current: Vec<[f32; 2]>,
}

impl SignPadDialog {
    pub fn on_drag(&mut self, d: &Drag, w: f32, h: f32) {
        let p = [d.x.clamp(0.0, w), d.y.clamp(0.0, h)];
        match d.phase {
            Phase::Down => self.current = vec![p],
            Phase::Move => {
                if self.current.last().is_none_or(|l| (l[0] - p[0]).hypot(l[1] - p[1]) > 1.5) {
                    self.current.push(p);
                }
            }
            Phase::Up => {
                if !d.escaped && self.current.len() > 1 {
                    let s = std::mem::take(&mut self.current);
                    self.strokes.push(s);
                } else {
                    self.current.clear();
                }
            }
        }
    }

    pub fn into_sign_data(&self) -> Option<SignData> {
        let mut x0 = f32::MAX;
        let mut y0 = f32::MAX;
        let mut x1 = f32::MIN;
        let mut y1 = f32::MIN;
        let mut any = false;
        for s in &self.strokes {
            for &[x, y] in s {
                any = true;
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x);
                y1 = y1.max(y);
            }
        }
        if !any {
            return None;
        }
        let w = (x1 - x0).max(8.0) as f64;
        let h = (y1 - y0).max(8.0) as f64;
        let strokes: Vec<Vec<f64>> = self
            .strokes
            .iter()
            .map(|s| {
                let mut flat = Vec::with_capacity(s.len() * 2);
                for &[x, y] in s {
                    flat.push((((x as f64 - x0 as f64) / w) * 1e4).round() / 1e4);
                    flat.push((((y as f64 - y0 as f64) / h) * 1e4).round() / 1e4);
                }
                flat
            })
            .collect();
        Some(SignData { strokes, aspect: w / h, width: 2.6 / w })
    }
}

fn backdrop(t: &nakar_kit::theme::Theme, w: f32, content: El) -> El {
    el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(Color::BLACK.alpha(if t.dark { 0.55 } else { 0.32 }))
        .center()
        .on_press(|s: &mut App| s.dismiss_dialogs())
        .child(
            glass(t, 24.0, 0.96)
                .w(w)
                .padding(18.0)
                .on_press(|_: &mut App| {})
                .child(content),
        )
}

pub fn render_menu(s: &App, w: f32, h: f32) -> Option<El> {
    let m = s.menu.as_ref()?;
    let t = &s.theme;
    let mw = 256.0f32;
    let mh = m.items.iter().map(|i| if i.sep { 9.0 } else { 36.0 }).sum::<f32>() + 12.0;
    let mx = m.x.clamp(8.0, (w - mw - 8.0).max(8.0));
    let my = m.y.clamp(8.0, (h - mh - 8.0).max(8.0));

    let mut list = col().w(mw - 12.0).gap(0.0);
    for (idx, it) in m.items.iter().enumerate() {
        if it.sep {
            list = list.child(el().w(mw - 24.0).h(1.0).my(4.0).fill(t.ink(0.09)).self_center());
            continue;
        }
        let on = idx == m.active;
        let act = it.act.clone();
        let fg = if it.danger { t.danger } else if it.checked { t.accent_text } else { t.text };
        let lead_ic = if it.checked {
            icon("check", 15.0, t.accent_text)
        } else if !it.glyph.is_empty() {
            icon(it.glyph, 15.0, fg)
        } else {
            el().size(15.0, 15.0)
        };
        list = list.child(
            row()
                .key(format!("dm-{idx}"))
                .w(mw - 12.0)
                .h(36.0)
                .px(10.0)
                .gap(10.0)
                .center_y()
                .radius(10.0)
                .fill(if on { t.ink(0.09) } else { Color::TRANSPARENT })
                .hover(t.ink(0.09))
                .cursor(Cursor::Pointer)
                .on_press(move |s: &mut App, tx: &mut Tx| {
                    s.menu = None;
                    s.run_action(&act, tx);
                })
                .child(lead_ic)
                .child(text(it.label.clone()).font(font(13.0, if it.checked { 640.0 } else { 520.0 })).color(fg).truncate().grow(1.0))
                .children((!it.key.is_empty()).then(|| quiet(t, it.key.clone()))),
        );
    }

    Some(
        el().key("menu-layer")
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .on_press(|s: &mut App| s.menu = None)
            .child(glass(t, 16.0, 0.96).absolute(mx, my).w(mw).padding(6.0).on_press(|_: &mut App| {}).child(list)),
    )
}

pub fn render_prompt(s: &App, w: f32) -> Option<El> {
    let p = s.prompt.as_ref()?;
    let t = &s.theme;
    let dw = (420.0f32).min(w - 2.0 * RIM);
    let iw = dw - 36.0;
    let field = input(t, "doc-prompt-edit", &p.edit, "", p.secret)
        .on_edit_opt(edit_access_opt(|s: &mut App| s.prompt.as_mut().map(|x| &mut x.edit)))
        .on_submit(|s: &mut App, tx: &mut Tx| s.submit_prompt(tx));

    Some(backdrop(
        t,
        dw,
        col()
            .w(iw)
            .gap(14.0)
            .child(text(p.title.clone()).font(title_font(s, 17.0)).color(t.text))
            .child(
                el().w(iw)
                    .h(40.0)
                    .px(12.0)
                    .radius(14.0)
                    .fill(t.ink(0.08))
                    .border(1.5, t.accent.alpha(0.65))
                    .center_y()
                    .child(field),
            )
            .child(
                row()
                    .w(iw)
                    .justify_end()
                    .gap(8.0)
                    .child(Button::word(say("Cancel")).size(36.0).go(s, "pr-no", |s, _| s.prompt = None))
                    .child(Button::word(p.confirm_label.clone()).size(36.0).filled().go(s, "pr-ok", |s, tx| s.submit_prompt(tx))),
            ),
    ))
}

pub fn render_confirm(s: &App, w: f32) -> Option<El> {
    let c = s.confirm.as_ref()?;
    let t = &s.theme;
    let dw = (460.0f32).min(w - 2.0 * RIM);
    let iw = dw - 36.0;

    let mut btns = row().w(iw).justify_end().gap(8.0);
    for (idx, b) in c.buttons.iter().enumerate() {
        let act = b.action.clone();
        let mut btn = Button::word(b.label.clone()).size(36.0);
        if b.filled { btn = btn.filled(); }
        if b.danger { btn = btn.danger(); }
        btns = btns.child(btn.go(s, format!("cf-{idx}"), move |s, tx| s.run_confirm_action(act.clone(), tx)));
    }

    Some(backdrop(
        t,
        dw,
        col()
            .w(iw)
            .gap(12.0)
            .child(text(c.title.clone()).font(title_font(s, 17.0)).color(t.text))
            .child(text(c.body.clone()).font(font(13.5, 480.0)).color(t.muted).w(iw).wrap())
            .child(el().h(4.0))
            .child(btns),
    ))
}

pub fn render_sign_pad(s: &App, w: f32) -> Option<El> {
    let pad = s.sign_pad.as_ref()?;
    let t = &s.theme;
    let dw = (560.0f32).min(w - 2.0 * RIM);
    let iw = dw - 36.0;
    let ch = 190.0;

    let mut shape = Shape::new();
    let ink = Color::srgb_u8(28, 28, 31);
    for st in &pad.strokes {
        if st.len() >= 2 {
            shape = shape.stroke_with(st.clone(), false, 2.6, LineCap::Round, ink);
        }
    }
    if pad.current.len() >= 2 {
        shape = shape.stroke_with(pad.current.clone(), false, 2.6, LineCap::Round, ink);
    }

    let empty = pad.strokes.is_empty() && pad.current.is_empty();
    let can_save = !pad.strokes.is_empty();
    let mut save_btn = Button::word(say("SAVE")).size(36.0).filled().go(s, "sp-save", |s, _| {
        s.save_signature();
    });
    if !can_save {
        save_btn = save_btn.opacity(0.4);
    }

    let mut footer = row().w(iw).center_y().gap(8.0);
    if !pad.strokes.is_empty() {
        footer = footer.child(Button::word(say("Start over")).size(34.0).plain().go(s, "sp-clr", |s, _| {
            if let Some(p) = s.sign_pad.as_mut() {
                p.strokes.clear();
                p.current.clear();
            }
        }));
    }
    footer = footer
        .child(el().grow(1.0))
        .child(Button::word(say("Cancel")).size(36.0).go(s, "sp-no", |s, _| s.sign_pad = None))
        .child(save_btn);

    Some(backdrop(
        t,
        dw,
        col()
            .w(iw)
            .gap(12.0)
            .child(text(say("YOUR SIGNATURE")).font(title_font(s, 17.0)).color(t.text))
            .child(text(say("Draw it with your mouse or stylus. It stays on this device.")).font(font(13.0, 480.0)).color(t.muted).w(iw).wrap())
            .child(
                el().key("sign-canvas")
                    .size(iw, ch)
                    .radius(18.0)
                    .clip_rounded(18.0)
                    .fill(Color::WHITE)
                    .border(1.0, t.ink(0.2))
                    .cursor(Cursor::Crosshair)
                    .on_drag(move |s: &mut App, d, _| {
                        if let Some(p) = s.sign_pad.as_mut() {
                            p.on_drag(&d, iw, ch);
                        }
                    })
                    .child(el().absolute(24.0, 140.0).size((iw - 48.0).max(20.0), 1.0).fill(Color::BLACK.alpha(0.18)))
                    .children(empty.then(|| {
                        el().size(iw, ch).center().child(text(say("Sign here")).font(font(16.0, 480.0)).color(Color::BLACK.alpha(0.38)))
                    }))
                    .child(el().size(iw, ch).shape(shape.view_box(iw, ch))),
            )
            .child(footer),
    ))
}

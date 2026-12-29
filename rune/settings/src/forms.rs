//! What opens over the window to ask something: to confirm, or with fields to fill in.
use crate::{App, parts::*, words::say};
use rune::{Color, El, TextEdit, Transition, Tx, col, edit_access_opt, el, row, text};

pub struct Entry { pub name: String, pub edit: TextEdit, pub secret: bool }
type Act = Box<dyn Fn(&mut App, &mut Tx)>;
pub struct Form {
    pub title: String,
    pub about: String,
    pub accept: String,
    pub entries: Vec<Entry>,
    pub checks: Vec<(String, bool)>,
    pub error: String,
    pub busy: bool,
    pub danger: bool,
    /// The squares of a QR code, side by side.
    pub code: Option<(usize, Vec<bool>)>,
    pub ready: fn(&Form) -> bool,
    pub act: Option<std::rc::Rc<Act>>,
    /// A second way out, besides Cancel.
    pub other: Option<(String, std::rc::Rc<Act>)>,
}
impl Form {
    pub fn new(title: String, about: String, accept: String, act: impl Fn(&mut App, &mut Tx) + 'static) -> Form {
        Form { title, about, accept, entries: vec![], checks: vec![], error: String::new(), busy: false, danger: false, code: None,
            ready: |_| true, act: Some(std::rc::Rc::new(Box::new(act))), other: None }
    }
    pub fn entry(mut self, name: String, now: &str) -> Self { self.entries.push(Entry { name, edit: TextEdit::new(now), secret: false }); self }
    pub fn secret(mut self, name: String) -> Self { self.entries.push(Entry { name, edit: TextEdit::new(""), secret: true }); self }
    pub fn check(mut self, name: String) -> Self { self.checks.push((name, false)); self }
    pub fn when(mut self, ready: fn(&Form) -> bool) -> Self { self.ready = ready; self }
    pub fn danger(mut self) -> Self { self.danger = true; self }
    pub fn get(&self, i: usize) -> &str { self.entries.get(i).map_or("", |e| &e.edit.text) }
}

fn accept(s: &mut App, tx: &mut Tx) {
    let Some(f) = &s.form else { return };
    if f.busy || !(f.ready)(f) { return; }
    let Some(act) = f.act.clone() else { s.form = None; return };
    // To confirm closes at once; with fields it stays until the answer, in case there is something to correct
    if f.entries.is_empty() { s.form = None; } else if let Some(f) = &mut s.form { f.busy = true; f.error.clear(); }
    act(s, tx);
}
/// The passwords do not stay around.
pub fn close(s: &mut App) { if let Some(f) = &mut s.form { for e in &mut f.entries { e.edit = TextEdit::new(""); } } s.form = None; }

pub fn view(s: &App) -> Option<El> {
    let f = s.form.as_ref()?;
    let t = &s.theme;
    let mut body = col().w_full().gap(16.0);
    let mut head = col().w_full().gap(4.0).child(text(f.title.clone()).role("heading").font(title_font(s, 18.0)).color(t.text).wrap());
    if !f.about.is_empty() { head = head.child(text(f.about.clone()).font(font(13.0, 500.0)).color(t.muted).wrap()); }
    body = body.child(head);
    if let Some((n, dots)) = &f.code {
        // A phone needs dark on light, whatever the theme
        let k = (232.0 / *n as f32).floor();
        let mut grid = col().key("qr").role("img").label(f.title.clone()).size(k * *n as f32, k * *n as f32);
        for line in dots.chunks(*n) {
            let mut r = row().h(k);
            let mut at = 0;
            while at < *n {
                let run = line[at..].iter().take_while(|d| **d == line[at]).count();
                r = r.child(el().size(k * run as f32, k).fill(if line[at] { Color::BLACK } else { Color::WHITE }));
                at += run;
            }
            grid = grid.child(r);
        }
        body = body.child(row().w_full().justify_center().child(el().padding(16.0).radius(16.0).fill(Color::WHITE).child(grid)));
    }
    let hidden = !(f.checks.first().is_some_and(|(n, on)| *on && *n == say("Show password")));
    let mut fields = col().w_full().gap(8.0);
    for (i, e) in f.entries.iter().enumerate() {
        fields = fields.child(boxed(t, if e.secret { "lock" } else { "" }, input(t, &format!("entry-{i}"), &e.edit, &e.name, e.secret && hidden)
            .on_edit_opt(edit_access_opt(move |s: &mut App| s.form.as_mut().and_then(|f| f.entries.get_mut(i)).map(|e| &mut e.edit)))
            .on_submit(accept)));
    }
    for (i, (name, on)) in f.checks.iter().enumerate() {
        let on = *on;
        fields = fields.child(switch(s, &format!("check-{i}"), name, "", on, move |s, _| if let Some(f) = &mut s.form { f.checks[i].1 = !on; }));
    }
    if !f.entries.is_empty() || !f.checks.is_empty() { body = body.child(fields); }
    if !f.error.is_empty() { body = body.child(text(f.error.clone()).role("alert").font(font(12.5, 560.0)).color(t.danger).wrap()); }
    let mut end = row().w_full().gap(8.0).justify_end();
    if f.act.is_some() { end = end.child(Button::word(say("Cancel")).plain().size(36.0).go(t, "form-cancel", |s, _| close(s))); }
    if let Some((word, act)) = &f.other {
        let act = act.clone();
        end = end.child(Button::word(word.clone()).size(36.0).go(t, "form-other", move |s, tx| { s.form = None; act(s, tx); }));
    }
    let ok = !f.busy && (f.ready)(f);
    // What cannot be undone is in red, with the letter that reads best on it
    let mut red = t.clone();
    (red.accent, red.on_accent) = (t.danger, if t.danger.contrast(Color::WHITE) > 4.5 { Color::WHITE } else { Color::BLACK });
    let mut go = Button::word(f.accept.clone()).filled().size(36.0).go(if f.danger { &red } else { t }, "form-accept", accept);
    if !ok { go = go.opacity(0.45); }
    body = body.child(end.child(go));
    let wide = if f.code.is_some() { 340.0 } else { 420.0 };
    Some(el().key("form-back").pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).center().padding(RIM).fill(Color::BLACK.alpha(0.32)).transition(Transition::opacity())
        .child(glass(t, 24.0, 0.97).key("form").role("dialog").label(f.title.clone()).w_full().max_w(wide).padding(24.0).modal(true, close).child(body)))
}

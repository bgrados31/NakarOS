//! The pieces every page is made of. Sizes and margins as docs/design-rules.md: one margin, everything lined up.
use crate::{App, icons::strokes, theme::Theme, words::percent};
use rune::{
    Align, Color, Cursor, El, LineCap, Phase, Shape, Transition, Tx, col, el, row, text,
    tok::{Family, TextStyle, motion},
};

pub const RIM: f32 = 16.0;
pub const GUTTER: f32 = 12.0;
pub const ROW: f32 = 48.0;

pub fn font(size: f32, weight: f32) -> TextStyle { TextStyle::new(size, weight) }
pub fn title_font(s: &App, size: f32) -> TextStyle {
    TextStyle { family: Family::intern(&s.title_font), ..TextStyle::new(size, 700.0) }
}
pub fn icon(name: &str, size: f32, c: Color) -> El {
    let w = if size < 18.0 { 2.1 } else { 1.8 };
    el().size(size, size).a11y_hidden()
        .shape(Shape::new().stroke_svg(strokes(name), w, LineCap::Round, c).view_box(24.0, 24.0))
}
pub fn quiet(t: &Theme, what: impl Into<String>) -> El { text(what.into()).font(font(12.0, 500.0)).color(t.muted) }

/// Something that is pressed: with a word, with a drawing, or with both.
pub struct Button { pub name: String, pub sign: &'static str, pub word: String, pub size: f32, pub filled: bool, pub soft: bool, pub on: bool }
impl Button {
    pub fn word(w: String) -> Button { Button { name: w.clone(), sign: "", word: w, size: 30.0, filled: false, soft: true, on: false } }
    pub fn sign(sign: &'static str, name: String) -> Button { Button { name, sign, word: String::new(), size: 36.0, filled: false, soft: false, on: false } }
    pub fn size(mut self, s: f32) -> Self { self.size = s; self }
    pub fn filled(mut self) -> Self { self.filled = true; self }
    pub fn plain(mut self) -> Self { self.soft = false; self }
    pub fn on(mut self, on: bool) -> Self { self.on = on; self }
    pub fn go(self, t: &Theme, key: impl Into<String>, act: impl Fn(&mut App, &mut Tx) + 'static) -> El {
        let ink = if self.filled { t.on_accent } else if self.on { t.accent_text } else { t.text };
        let fill = if self.filled { t.accent } else if self.on { t.soft() } else if self.soft { t.ink(0.07) } else { t.ink(0.0) };
        let mut b = row().key(key.into()).role("button").label(self.name.clone()).focusable(true)
            .h(self.size).center().gap(6.0).radius(self.size / 2.0).fill(fill)
            .focus_ring(2.0, 2.0, t.accent).cursor(Cursor::Pointer).press_scale(0.96).on_press(act);
        b = if self.filled { b.hover_brightness(1.06) } else { b.hover(t.ink(0.1)) };
        if !self.sign.is_empty() { b = b.child(icon(self.sign, if self.size < 32.0 { 15.0 } else { 17.0 }, ink)); }
        if self.word.is_empty() { b.w(self.size).help(self.name) }
        else { b.px(if self.size < 32.0 { 13.0 } else { 16.0 }).child(text(self.word).font(font(13.0, 620.0)).color(ink).a11y_hidden()) }
    }
}

pub fn switch(s: &App, key: &str, name: &str, hint: &str, on: bool, act: impl Fn(&mut App, &mut Tx) + 'static) -> El {
    let t = &s.theme;
    // The whole row turns it on and off
    field(s, name, hint).key(key.to_owned()).role("switch").label(name.to_owned()).checked(on).focusable(true).cursor(Cursor::Pointer)
        .fill(t.ink(0.0)).hover(t.ink(0.04)).focus_ring(2.0, 0.0, t.accent).on_press(act)
        .child(el().key("rail").size(38.0, 22.0).radius(11.0).fill(if on { t.accent } else { t.ink(0.16) }).motion(motion::SNAPPY)
            .child(el().key("knob").size(18.0, 18.0).radius(9.0).fill(if on { t.on_accent } else { Color::WHITE }).shadow(1.0, 3.0, Color::BLACK.alpha(0.2))
                .absolute(if on { 18.0 } else { 2.0 }, 2.0)))
}

/// A slider. While it is held it shows what the hand says; `done` hears it when it is let go, and `live` all along.
pub struct Slider { pub key: String, pub name: String, pub value: f32, pub width: f32, pub center: bool, pub live: Option<fn(&App, f32)> }
impl Slider {
    pub fn new(key: impl Into<String>, name: impl Into<String>, value: f32, width: f32) -> Slider {
        Slider { key: key.into(), name: name.into(), value: value.clamp(0.0, 1.0), width, center: false, live: None }
    }
    pub fn center(mut self) -> Self { self.center = true; self }
    pub fn live(mut self, f: fn(&App, f32)) -> Self { self.live = Some(f); self }
    pub fn go(self, s: &App, done: impl Fn(&mut App, f32) + Clone + 'static) -> El {
        let t = &s.theme;
        const KNOB: f32 = 16.0;
        let held = s.held(&self.key);
        let at = held.unwrap_or(self.value);
        let (w, from) = (self.width, if self.center { 0.5 } else { 0.0 });
        let x = KNOB / 2.0 + at * (w - KNOB);
        let zero = if self.center { w / 2.0 } else { 0.0 };
        let (key, live, center) = (self.key.clone(), self.live, self.center);
        let (step, key_done, wheel_done) = (self.value, done.clone(), done.clone());
        let thick = if held.is_some() { 10.0 } else { 6.0 };
        el().key(self.key).role("slider").label(self.name).focusable(true).size(w, 24.0).cursor(Cursor::Pointer)
            .focus_ring(2.0, 2.0, t.accent).focus_ring_radius(12.0)
            .range_value(at as f64, 0.0, 1.0)
            .on_drag(move |s: &mut App, d, _| {
                if d.phase == Phase::Up {
                    if let Some(v) = s.let_go(&key) { if !d.escaped { done(s, v); } }
                    return;
                }
                let mut v = ((d.x - KNOB / 2.0) / (w - KNOB)).clamp(0.0, 1.0);
                if center && (v - 0.5).abs() < 0.02 { v = 0.5; }
                s.hold(&key, v);
                if let Some(f) = live { f(s, v); }
            })
            .on_step(move |s: &mut App, by, _| key_done(s, (step + by as f32 * 0.05).clamp(0.0, 1.0)))
            .on_wheel(move |s: &mut App, e, _| {
                if e.dy == 0.0 || e.mods.shift { return false; }
                wheel_done(s, (step + e.dy.signum() * 0.02).clamp(0.0, 1.0));
                true
            })
            .child(el().key("tube").absolute(0.0, 12.0 - thick / 2.0).size(w, thick).radius(thick / 2.0).fill(t.ink(0.14)))
            .child(el().key("full").absolute(zero.min(x), 12.0 - thick / 2.0).size(if self.center { (x - zero).abs() } else { x }, thick)
                .radius(thick / 2.0).fill(t.accent).opacity(if at == from { 0.0 } else { 1.0 }))
            .child(el().key("knob").absolute(x - KNOB / 2.0, 4.0).size(KNOB, KNOB).radius(8.0).fill(Color::WHITE)
                .border(1.0, Color::BLACK.alpha(0.08)).shadow(1.0, 4.0, Color::BLACK.alpha(0.18)))
    }
}

/// One of a few, all in sight.
pub fn segments(t: &Theme, key: &str, now: &str, all: Vec<(String, String)>, act: impl Fn(&mut App, &str) + Clone + 'static) -> El {
    let mut r = row().key(key.to_owned()).role("radiogroup").gap(2.0).padding(3.0).radius(17.0).fill(t.ink(0.06)).focus_group();
    for (id, word) in all {
        let on = id == now;
        let act = act.clone();
        r = r.child(row().key(id.clone()).role("radio").label(word.clone()).checked(on).focusable(true).h(28.0).px(12.0).center().radius(14.0)
            .fill(if !on { t.ink(0.0) } else if t.dark { t.ink(0.2) } else { t.panel }).hover(t.ink(0.06)).cursor(Cursor::Pointer).focus_ring(2.0, 1.0, t.accent)
            .shadow(1.0, 4.0, Color::BLACK.alpha(if on { 0.12 } else { 0.0 }))
            .on_press(move |s: &mut App| act(s, &id))
            .child(text(word).font(font(12.5, if on { 660.0 } else { 540.0 })).color(if on { t.accent_text } else { t.text }).a11y_hidden()));
    }
    r
}

/// A row of a card: its name, one line of help if it is needed, and what is on the right.
pub fn field(s: &App, name: &str, hint: &str) -> El {
    let mut words = col().key("words").gap(1.0).grow(1.0).min_w(0.0).shrink()
        .child(text(name.to_owned()).font(font(13.5, 580.0)).color(s.theme.text).truncate());
    if !hint.is_empty() { words = words.child(quiet(&s.theme, hint).truncate()); }
    row().w_full().min_h(ROW).px(10.0).gap(10.0).center_y().radius(12.0).child(words)
}
pub fn value(t: &Theme, what: String) -> El {
    text(what).font(TextStyle { features: "'tnum' 1", ..font(13.0, 520.0) }).color(t.muted).key("value")
}
pub fn percent_of(t: &Theme, v: f32) -> El { row().key("percent").w(44.0).justify_end().child(value(t, percent(v))) }

/// A row that opens a list to choose from.
pub fn pick_row(s: &App, key: &str, name: &str, now: String, open: impl Fn(&mut App, String) + 'static) -> El {
    let t = &s.theme;
    let own = format!("{key}-now");
    let to = own.clone();
    field(s, name, "").key(key.to_owned()).child(
        row().key(own).role("button").label(format!("{name}: {now}")).focusable(true).h(30.0).px(12.0).gap(4.0).center().radius(15.0)
            .fill(t.ink(0.07)).hover(t.ink(0.1)).focus_ring(2.0, 2.0, t.accent).cursor(Cursor::Pointer)
            .on_press(move |s: &mut App| open(s, to.clone()))
            .child(text(now).font(font(13.0, 580.0)).color(t.text).a11y_hidden()).child(icon("down", 14.0, t.muted)))
}

/// A card with its title. `found` is the row the search was after: only that one is lit.
pub fn section(s: &App, name: &str, aside: String, rows: Vec<El>) -> El {
    let t = &s.theme;
    let mut head = row().h(28.0).gap(8.0).center_y().child(text(name.to_owned()).font(title_font(s, 15.0)).color(t.text));
    if !aside.is_empty() { head = head.child(quiet(t, aside)); }
    col().key(format!("section-{name}")).gap(6.0).grow(1.0).flex_basis(0.0).min_w(0.0).child(head).child(
        col().key("card").w_full().padding(6.0).gap(2.0).radius(20.0).grow(1.0).fill(t.glass()).border(1.0, t.ink(0.07)).children(rows))
}
pub fn lit(s: &App, id: &str, r: El) -> El {
    if s.found == id { r.fill(s.theme.soft()) } else { r }
}

/// The glass of what floats: the side, the bar to save, the lists.
pub fn glass(t: &Theme, radius: f32, tint: f32) -> El {
    el().radius(radius).fill(t.panel.alpha(tint)).border(1.0, t.panel.alpha(if t.dark { 0.1 } else { 0.7 })).backdrop_blur(18.0)
        .shadow(6.0, 24.0, if t.dark { Color::BLACK.alpha(0.42) } else { Color { r: 0.0, g: 0.03, b: 0.05, a: 0.13 } })
}

/// The list a `pick_row` opens.
pub fn choices(s: &App) -> Option<El> {
    let p = s.pick.as_ref()?;
    let t = &s.theme;
    let mut list = glass(t, 16.0, 0.94).key("choices").role("listbox").anchored(p.from.clone(), rune::Side::Bottom, Align::End, 6.0)
        .min_w(200.0).padding(6.0).modal(true, |s: &mut App| s.pick = None).transition(Transition::opacity());
    let mut inside = col().gap(2.0).focus_group();
    for (i, (word, on)) in p.all.iter().enumerate() {
        inside = inside.child(row().key(format!("choice-{i}")).role("option").label(word.clone()).a11y_selected(*on).focusable(true)
            .h(34.0).px(10.0).gap(16.0).center_y().justify_between().radius(10.0).hover(t.ink(0.07)).cursor(Cursor::Pointer)
            .on_press(move |s: &mut App| if let Some(p) = s.pick.take() { (p.act)(s, i) })
            .child(text(word.clone()).font(font(13.0, if *on { 660.0 } else { 540.0 })).color(if *on { t.accent_text } else { t.text }).a11y_hidden())
            .child(if *on { icon("check", 15.0, t.accent_text) } else { el().size(15.0, 15.0) }));
    }
    list = list.child(inside);
    Some(list)
}

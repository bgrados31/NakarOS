//! The pieces every page is made of. Sizes and margins as docs/design-rules.md: one margin, everything lined up.
use crate::{Kit, Own, icons::strokes, pictures::film, theme::Theme, words::{fill, fold, percent, say}};
use rune::{
    Align, Color, Cursor, El, LineCap, Phase, ScrollSpec, Shape, SurfaceFit, TextEdit, Transition, Tx, col, edit_access, el, row, text, text_input,
    tok::{Family, TextStyle, motion},
};
use serde_json::Value;

pub const RIM: f32 = 16.0;
pub const GUTTER: f32 = 12.0;
pub const ROW: f32 = 48.0;

pub fn font(size: f32, weight: f32) -> TextStyle { TextStyle::new(size, weight) }
pub fn title_font<S: 'static>(s: &Kit<S>, size: f32) -> TextStyle {
    TextStyle { family: Family::intern(&s.title_font), ..TextStyle::new(size, 700.0) }
}
pub fn icon(name: &str, size: f32, c: Color) -> El {
    let w = if size < 18.0 { 2.1 } else { 1.8 };
    el().size(size, size).a11y_hidden()
        .shape(Shape::new().stroke_svg(strokes(name), w, LineCap::Round, c).view_box(24.0, 24.0))
}
pub fn quiet(t: &Theme, what: impl Into<String>) -> El { text(what.into()).font(font(12.0, 500.0)).color(t.muted) }

/// Something that is pressed: with a word, with a drawing, or with both.
pub struct Button { pub name: String, pub sign: &'static str, pub word: String, pub size: f32, pub filled: bool, pub soft: bool, pub on: bool, pub danger: bool, pub faint: bool }
impl Button {
    pub fn word(w: String) -> Button { Button { name: w.clone(), sign: "", word: w, size: 30.0, filled: false, soft: true, on: false, danger: false, faint: false } }
    pub fn sign(sign: &'static str, name: String) -> Button { Button { name, sign, word: String::new(), size: 36.0, filled: false, soft: false, on: false, danger: false, faint: false } }
    pub fn size(mut self, s: f32) -> Self { self.size = s; self }
    pub fn filled(mut self) -> Self { self.filled = true; self }
    pub fn plain(mut self) -> Self { self.soft = false; self }
    pub fn on(mut self, on: bool) -> Self { self.on = on; self }
    /// What cannot be undone: in red.
    pub fn danger(mut self) -> Self { self.danger = true; self }
    /// One that is repeated in every row does not call.
    pub fn faint(mut self) -> Self { self.faint = true; self }
    pub fn go<S: Own>(self, s: &S, key: impl Into<String>, act: impl Fn(&mut S, &mut Tx) + 'static) -> El {
        let t = &s.theme;
        // On red, the letter that reads best
        let on = if !self.danger { t.on_accent } else if t.danger.contrast(Color::WHITE) > 4.5 { Color::WHITE } else { Color::BLACK };
        let ink = if self.filled { on } else if self.on { t.accent_text } else if self.faint { t.muted } else { t.text };
        let fill = if self.filled { if self.danger { t.danger } else { t.accent } } else if self.on { t.soft() } else if self.soft { t.ink(0.07) } else { t.ink(0.0) };
        let mut b = row().key(key.into()).role("button").label(self.name.clone()).focusable(true)
            .h(self.size).center().gap(6.0).radius(self.size / 2.0).fill(fill)
            .focus_ring(2.0, 2.0, t.accent).cursor(Cursor::Pointer).press_scale(0.96).on_press(act);
        b = if self.filled { b.hover_brightness(1.06) } else { b.hover(t.ink(0.1)) };
        if !self.sign.is_empty() { b = b.child(icon(self.sign, if self.size < 32.0 { 15.0 } else if self.size < 44.0 { 17.0 } else { 22.0 }, ink)); }
        if self.word.is_empty() { b.w(self.size).help(self.name) }
        else { b.px(if self.size < 32.0 { 13.0 } else { 16.0 }).child(text(self.word).font(font(13.0, 620.0)).color(ink).a11y_hidden()) }
    }
}

pub fn switch<S: Own>(s: &S, key: &str, name: &str, hint: &str, on: bool, act: impl Fn(&mut S, &mut Tx) + 'static) -> El {
    let t = &s.theme;
    // The whole row turns it on and off
    field(s, name, hint).key(key.to_owned()).role("switch").label(name.to_owned()).checked(on).focusable(true).cursor(Cursor::Pointer)
        .fill(t.ink(0.0)).hover(t.ink(0.04)).focus_ring(2.0, 0.0, t.accent).on_press(act)
        .child(rail(t, on))
}
/// Only the switch, without its row.
pub fn rail(t: &Theme, on: bool) -> El {
    el().key("rail").size(38.0, 22.0).radius(11.0).fill(if on { t.accent } else { t.ink(0.16) }).motion(motion::SNAPPY)
        .child(el().key("knob").size(18.0, 18.0).radius(9.0).fill(if on { t.on_accent } else { Color::WHITE }).shadow(1.0, 3.0, Color::BLACK.alpha(0.2))
            .absolute(if on { 18.0 } else { 2.0 }, 2.0))
}

/// A slider. While it is held it shows what the hand says; `done` hears it when it is let go, and `live` all along.
pub struct Slider<S> { pub key: String, pub name: String, pub value: f32, pub width: f32, pub center: bool, pub live: Option<fn(&S, f32)> }
impl<S: Own> Slider<S> {
    pub fn new(key: impl Into<String>, name: impl Into<String>, value: f32, width: f32) -> Slider<S> {
        Slider { key: key.into(), name: name.into(), value: value.clamp(0.0, 1.0), width, center: false, live: None }
    }
    pub fn center(mut self) -> Self { self.center = true; self }
    pub fn live(mut self, f: fn(&S, f32)) -> Self { self.live = Some(f); self }
    pub fn go(self, s: &S, done: impl Fn(&mut S, f32) + Clone + 'static) -> El {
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
            .on_drag(move |s: &mut S, d, _| {
                if d.phase == Phase::Up {
                    if let Some(v) = s.let_go(&key) { if !d.escaped { done(s, v); } }
                    return;
                }
                let mut v = ((d.x - KNOB / 2.0) / (w - KNOB)).clamp(0.0, 1.0);
                if center && (v - 0.5).abs() < 0.02 { v = 0.5; }
                s.hold(&key, v);
                if let Some(f) = live { f(s, v); }
            })
            .on_step(move |s: &mut S, by, _| key_done(s, (step + by as f32 * 0.05).clamp(0.0, 1.0)))
            .on_wheel(move |s: &mut S, e, _| {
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
pub fn segments<S: Own>(s: &S, key: &str, now: &str, all: Vec<(String, String)>, act: impl Fn(&mut S, &str) + Clone + 'static) -> El {
    signs(s, key, now, all.into_iter().map(|(id, w)| (id, "", w)).collect(), act)
}
/// The same, where one that has a drawing shows it in place of its word.
pub fn signs<S: Own>(s: &S, key: &str, now: &str, all: Vec<(String, &'static str, String)>, act: impl Fn(&mut S, &str) + Clone + 'static) -> El {
    let t = &s.theme;
    let mut r = row().key(key.to_owned()).role("radiogroup").gap(2.0).padding(3.0).radius(17.0).fill(t.ink(0.06)).focus_group();
    for (id, sign, word) in all {
        let on = id == now;
        let act = act.clone();
        let ink = if on { t.accent_text } else { t.text };
        let one = row().key(id.clone()).role("radio").label(word.clone()).checked(on).focusable(true).h(28.0).px(12.0).center().radius(14.0)
            .fill(if !on { t.ink(0.0) } else if t.dark { t.ink(0.2) } else { t.panel }).hover(t.ink(0.06)).cursor(Cursor::Pointer).focus_ring(2.0, 1.0, t.accent)
            .shadow(1.0, 4.0, Color::BLACK.alpha(if on { 0.12 } else { 0.0 }))
            .on_press(move |s: &mut S| act(s, &id));
        r = r.child(if sign.is_empty() { one.child(text(word).font(font(12.5, if on { 660.0 } else { 540.0 })).color(ink).a11y_hidden()) } else { one.child(icon(sign, 17.0, ink)).help(word) });
    }
    r
}

/// A row of a card: its name, one line of help if it is needed, and what is on the right.
pub fn field<S: Own>(s: &S, name: &str, hint: &str) -> El {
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
pub fn pick_row<S: Own>(s: &S, key: &str, name: &str, now: String, open: impl Fn(&mut S, String) + 'static) -> El {
    let t = &s.theme;
    let own = format!("{key}-now");
    let to = own.clone();
    field(s, name, "").key(key.to_owned()).child(
        row().key(own).role("button").label(format!("{name}: {now}")).focusable(true).h(30.0).px(12.0).gap(4.0).center().radius(15.0)
            .fill(t.ink(0.07)).hover(t.ink(0.1)).focus_ring(2.0, 2.0, t.accent).cursor(Cursor::Pointer)
            .on_press(move |s: &mut S| open(s, to.clone()))
            .child(text(now).font(font(13.0, 580.0)).color(t.text).a11y_hidden()).child(icon("down", 14.0, t.muted)))
}

/// A card with its title. `tools` are the buttons of the whole card, at the end of its title.
pub fn section_with<S: Own>(s: &S, key: &str, name: &str, aside: String, tools: Vec<El>, rows: Vec<El>) -> El {
    let t = &s.theme;
    let mut head = row().w_full().h(28.0).gap(8.0).center_y().child(text(name.to_owned()).role("heading").font(title_font(s, 15.0)).color(t.text).truncate().shrink());
    if !aside.is_empty() { head = head.child(quiet(t, aside).truncate().shrink()); }
    if !tools.is_empty() { head = head.child(el().grow(1.0)).children(tools); }
    let found = !s.found.is_empty() && s.found == key;
    col().key(format!("section-{key}")).gap(6.0).grow(1.0).flex_basis(0.0).min_w(0.0).child(head).child(
        col().key("card").w_full().padding(6.0).gap(2.0).radius(20.0).grow(1.0).fill(t.glass()).border(if found { 2.0 } else { 1.0 }, if found { t.accent } else { t.ink(0.07) }).children(rows))
}
pub fn section<S: Own>(s: &S, name: &str, aside: String, rows: Vec<El>) -> El { section_with(s, name, name, aside, vec![], rows) }
pub fn lit<S: Own>(s: &S, id: &str, r: El) -> El {
    if s.found == id { r.fill(s.theme.soft()) } else { r }
}

/// The glass of what floats: the side, the bar to save, the lists.
pub fn glass(t: &Theme, radius: f32, tint: f32) -> El {
    el().radius(radius).fill(t.panel.alpha(tint)).border(1.0, t.panel.alpha(if t.dark { 0.1 } else { 0.7 })).backdrop_blur(18.0)
        .shadow(6.0, 24.0, if t.dark { Color::BLACK.alpha(0.42) } else { Color { r: 0.0, g: 0.03, b: 0.05, a: 0.13 } })
}

/// The list a `pick_row` opens.
pub fn choices<S: Own>(s: &S) -> Option<El> {
    let p = s.pick.as_ref()?;
    let t = &s.theme;
    // A long list is looked through by writing
    let many = p.all.len() > 12;
    let want = fold(s.typed("choices"));
    let mut list = glass(t, 16.0, 0.94).key("choices").role("listbox").anchored(p.from.clone(), rune::Side::Bottom, Align::End, 6.0)
        .min_w(200.0).padding(6.0).modal(true, |s: &mut S| { s.pick = None; s.typed.remove("choices"); }).transition(Transition::opacity());
    let mut inside = col().gap(2.0).focus_group();
    let mut n = 0;
    for (i, (word, on)) in p.all.iter().enumerate() {
        if many && !fold(word).contains(&want) { continue; }
        n += 1;
        inside = inside.child(row().key(format!("choice-{i}")).role("option").label(word.clone()).a11y_selected(*on).focusable(true)
            .h(34.0).px(10.0).gap(16.0).center_y().justify_between().radius(10.0).hover(t.ink(0.07)).cursor(Cursor::Pointer)
            .on_press(move |s: &mut S| if let Some(p) = s.pick.take() { s.typed.remove("choices"); (p.act)(s, i) })
            .child(text(word.clone()).font(font(13.0, if *on { 660.0 } else { 540.0 })).color(if *on { t.accent_text } else { t.text }).a11y_hidden())
            .child(if *on { icon("check", 15.0, t.accent_text) } else { el().size(15.0, 15.0) }));
    }
    if many {
        let look = input(t, "choices", s.typed.get("choices").unwrap_or(&s.nothing), &say("Search"), false).autofocus()
            .on_edit(edit_access(|s: &mut S| s.typed.entry("choices").or_insert_with(|| TextEdit::new(""))))
            .on_submit(move |s: &mut S, _| {
                let want = fold(s.typed("choices"));
                let Some(i) = s.pick.as_ref().and_then(|p| p.all.iter().position(|(w, _)| fold(w).contains(&want))) else { return };
                if let Some(p) = s.pick.take() { s.typed.remove("choices"); (p.act)(s, i); }
            });
        list = list.w(300.0).child(col().w_full().gap(6.0).child(boxed(t, "search", look))
            .child(if n == 0 { quiet(t, fill("No results for “%1”", &[s.typed("choices")])).wrap().padding(10.0) } else { col().key("choices-scroll").w_full().h((n as f32 * 36.0).min(320.0)).scroll(ScrollSpec::default()).child(inside.w_full().shrink_by(0.0)) }));
    } else { list = list.child(inside); }
    Some(list)
}

/// Where something is written. `boxed` puts it in its place; who uses it says what it changes.
pub fn input(t: &Theme, key: &str, now: &TextEdit, name: &str, secret: bool) -> El {
    let e = text_input(now, font(13.5, 520.0)).key(key.to_owned()).label(name.to_owned()).single_line().grow(1.0).min_w(0.0)
        .color(t.text).placeholder(name.to_owned(), t.muted).caret(t.accent, t.accent.alpha(0.25));
    if secret { e.secure() } else { e }
}
pub fn boxed(t: &Theme, sign: &str, e: El) -> El {
    let mut r = row().w_full().h(36.0).px(12.0).gap(8.0).center_y().radius(18.0).fill(t.ink(0.06)).focus_within_ring(2.0, 0.0, t.accent);
    if !sign.is_empty() { r = r.child(icon(sign, 15.0, t.muted)); }
    r.child(e)
}
/// What a page keeps while something is written on it: a search, a new name.
pub fn typing<S: Own>(s: &S, key: &'static str, name: &str, sign: &str) -> El {
    boxed(&s.theme, sign, input(&s.theme, key, s.typed.get(key).unwrap_or(&s.nothing), name, false)
        .on_edit(edit_access(move |s: &mut S| s.typed.entry(key).or_insert_with(|| TextEdit::new("")))))
}
/// A row that is all one thing: a field, a picture, a bar.
pub fn wide(e: El) -> El { row().w_full().px(10.0).py(6.0).child(e) }

/// When there is nothing to show: why, and what to do.
pub fn blank<S: Own>(s: &S, sign: &str, name: String, about: String, go: Option<El>) -> El {
    let t = &s.theme;
    let mut c = col().w_full().center().gap(8.0).py(56.0).px(24.0).radius(20.0).fill(t.glass()).border(1.0, t.ink(0.07))
        .child(el().size(48.0, 48.0).center().radius(16.0).fill(t.soft()).mb(8.0).child(icon(sign, 24.0, t.accent_text)))
        .child(text(name).role("heading").font(title_font(s, 18.0)).color(t.text))
        .child(text(about).font(font(13.0, 500.0)).color(t.muted).wrap().align(Align::Center));
    if let Some(g) = go { c = c.child(el().h(8.0)).child(g); }
    c
}
/// The icon of an app, or its first letter.
pub fn badge<S: Own>(s: &S, sign: &str, name: &str) -> El {
    let t = &s.theme;
    let b = el().size(28.0, 28.0).center().radius(9.0).fill(t.ink(0.07)).a11y_hidden();
    match s.pictures.sign(sign) {
        Some(p) => b.child(el().size(22.0, 22.0).pixels_fit(&p, SurfaceFit::Fit)),
        None => b.child(text(name.chars().next().unwrap_or(' ').to_uppercase().to_string()).font(font(12.5, 660.0)).color(t.muted)),
    }
}
/// How much of something.
pub fn gauge(v: f32, tall: f32, back: Color, fill: Color) -> El {
    row().w_full().h(tall).radius(tall / 2.0).fill(back).clip_rounded(tall / 2.0)
        .child(el().h_full().radius(tall / 2.0).fill(fill).grow(v.clamp(0.0, 1.0)).flex_basis(0.0))
        .child(el().h_full().grow(1.0 - v.clamp(0.0, 1.0)).flex_basis(0.0))
}

/// Side by side when they fit, one under another when they do not.
pub fn pair(room: f32, a: El, b: El) -> El {
    if room >= 640.0 { row().w_full().gap(GUTTER).items_stretch().child(a).child(b) } else { col().w_full().gap(GUTTER).child(whole(a)).child(whole(b)) }
}
/// `section` shares a row with another; alone in a column it takes the width and its own height.
pub fn whole(e: El) -> El { col().w_full().child(row().w_full().child(e)) }

/// The slab under each part of a window.
pub fn slab<S: 'static>(s: &Kit<S>) -> El { el().radius(26.0).fill(s.theme.glass()).border(1.0, s.theme.ink(0.07)) }
/// How many go side by side when each one wants `want`, and how wide they are.
pub fn columns(room: f32, want: f32, least: f32) -> (usize, f32) {
    let n = ((room + GUTTER) / (want + GUTTER)).floor().max(least);
    (n as usize, ((room - GUTTER * (n - 1.0)) / n).floor())
}
/// The title of a part of a page.
pub fn title<S: 'static>(s: &Kit<S>, what: String) -> El { row().w_full().h(28.0).center_y().child(text(what).role("heading").font(title_font(s, 15.0)).color(s.theme.text).truncate()) }

/// What is asked over the window. `close` hears Escape and a press outside.
pub fn dialog<S: Own>(s: &S, key: &str, name: String, wide: f32, close: impl Fn(&mut S) + 'static, body: El) -> El {
    el().key(format!("{key}-back")).pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).center().padding(RIM).fill(Color::BLACK.alpha(0.32)).transition(Transition::opacity())
        .child(glass(&s.theme, 24.0, 0.97).key(key.to_owned()).role("dialog").label(name).w_full().max_w(wide).padding(24.0).modal(true, close).child(body))
}

/// Part of a circle, from the top and clockwise.
pub fn ring(size: f32, thick: f32, level: f32, back: Color, ink: Color) -> El {
    let (c, r, v) = (size / 2.0, (size - thick) / 2.0, level.clamp(0.0, 1.0));
    let whole = format!("M{c} {:.2} a{r:.2} {r:.2} 0 1 1 0 {:.2} a{r:.2} {r:.2} 0 1 1 0 {:.2}", c - r, 2.0 * r, -2.0 * r);
    let mut d = Shape::new().stroke_svg(&whole, thick, LineCap::Round, back);
    if v > 0.999 { d = d.stroke_svg(&whole, thick, LineCap::Round, ink); }
    else if v > 0.0 {
        let (sin, cos) = (v * std::f32::consts::TAU).sin_cos();
        d = d.stroke_svg(&format!("M{c} {:.2} A{r:.2} {r:.2} 0 {} 1 {:.2} {:.2}", c - r, i32::from(v > 0.5), c + r * sin, c - r * cos), thick, LineCap::Round, ink);
    }
    el().size(size, size).a11y_hidden().shape(d.view_box(size, size))
}

/// Keys as they are on the keyboard.
pub fn caps(t: &Theme, all: &[String]) -> El {
    row().gap(4.0).role("text").label(all.join(" + ")).children(all.iter().map(|k| row().h(28.0).min_w(28.0).px(8.0).center().radius(9.0).fill(t.ink(0.07)).border(1.0, t.ink(0.14))
        .child(text(k.clone()).font(font(12.5, 640.0)).color(t.text).a11y_hidden())))
}

/// A picture to choose: what it is, its name, its file and, if it is another one at night, that one.
pub type Shot = (Value, String, String, String);
/// Pictures to choose one, as many as fit side by side.
pub fn gallery<S: Own>(s: &S, key: &str, wide: f32, want: f32, ratio: f32, all: Vec<Shot>, now: &Value, act: impl Fn(&mut S, Value) + Clone + 'static) -> El {
    let t = &s.theme;
    let (_, w) = columns(wide, want, 2.0);
    let h = (w * ratio).round();
    let mut r = row().key(key.to_owned()).role("radiogroup").w_full().flex_wrap().gap(GUTTER).focus_group();
    for (i, (id, name, file, night)) in all.into_iter().enumerate() {
        let on = id == *now;
        let act = act.clone();
        let mut shot = el().w_full().h(h).radius(14.0).fill(t.ink(0.07));
        if let Some(px) = s.pictures.file(&file, w, h) { shot = shot.pixels_fit(&px, SurfaceFit::Fill); }
        if film(&file) { shot = shot.child(row().absolute(8.0, 8.0).size(26.0, 26.0).center().radius(13.0).fill(Color::BLACK.alpha(0.45)).child(icon("play", 13.0, Color::WHITE))); }
        if !night.is_empty() && let Some(px) = s.pictures.file(&night, 36.0, 36.0) {
            shot = shot.child(el().pin(None, None, Some(8.0), Some(8.0)).size(36.0, 36.0).radius(18.0).pixels_fit(&px, SurfaceFit::Fill).border(2.0, Color::WHITE.alpha(0.8)));
        }
        r = r.child(col().key(format!("{key}-{i}")).role("radio").label(name.clone()).checked(on).focusable(true).w(w).gap(6.0).radius(14.0).cursor(Cursor::Pointer)
            .focus_ring(2.0, 2.0, t.accent).on_press(move |s: &mut S| act(s, id.clone()))
            // The frame goes over the picture
            .child(shot.child(el().absolute(0.0, 0.0).size(w, h).radius(14.0).border(if on { 3.0 } else { 1.0 }, if on { t.accent } else { t.ink(0.1) }))
                .children(on.then(|| row().absolute(w - 34.0, 8.0).size(26.0, 26.0).center().radius(13.0).fill(t.accent).child(icon("check", 15.0, t.on_accent)))))
            .child(text(name).font(font(12.5, if on { 660.0 } else { 540.0 })).color(if on { t.accent_text } else { t.text }).truncate().a11y_hidden()));
    }
    r
}

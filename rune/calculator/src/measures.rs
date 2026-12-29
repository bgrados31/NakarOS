//! Units: an amount is written and it is seen in every unit of its kind at once.
use crate::{sums::slab, *};
use rune::{Cursor, ScrollSpec, text_input, tok::TextStyle};

fn sign(kind: &str) -> &'static str {
    match kind { "weight" => "weight", "temperature" => "thermo", "volume" => "beaker", "surface" => "area", "speed" => "speed", "time" => "clock", "data" => "drive", _ => "ruler" }
}

pub fn view(s: &App, w: f32, h: f32, wide: bool) -> El {
    let side = if wide { 208.0 } else { 0.0 };
    let room = w - if wide { side + RIM } else { 0.0 };
    let mut all = row().size(w, h).gap(RIM);
    if wide { all = all.child(slab(s).key("kinds").size(side, h).child(col().key("kinds-scroll").size(side, h).padding(8.0).scroll(ScrollSpec::default()).child(kinds(s, false)))); }
    let mut page = col().w(room).shrink_by(0.0).gap(GUTTER);
    if !wide { page = page.child(slab(s).key("kinds").w(room).h(48.0).radius(24.0).child(row().key("kinds-scroll").size(room, 48.0).padding(4.0).scroll_x().child(kinds(s, true)))); }
    page = page.child(amount(s, room)).child(row().h(28.0).pt(4.0).center_y().child(text(say("Is the same as")).role("heading").font(title_font(s, 15.0)).color(s.theme.text))).child(others(s, room));
    all.child(col().key("units-scroll").size(room, h).scroll(ScrollSpec::default()).child(page))
}

fn kinds(s: &App, line: bool) -> El {
    let t = &s.theme;
    let now = s.kind()["id"].clone();
    let all = if line { row().gap(2.0).shrink_by(0.0) } else { col().w_full().gap(2.0).shrink_by(0.0) };
    all.role("tablist").focus_group().children(list(&s.kinds).iter().map(|k| {
        let on = k["id"] == now;
        let id = word(&k["id"]).to_owned();
        let ink = if on { t.accent_text } else { t.text };
        let r = row().key(format!("kind-{id}")).role("tab").label(word(&k["name"]).to_owned()).a11y_selected(on).focusable(true).px(12.0).gap(12.0).center_y().fill(if on { t.soft() } else { t.ink(0.0) }).hover(t.ink(0.07)).cursor(Cursor::Pointer).focus_ring(2.0, -2.0, t.accent);
        let r = if line { r.h(40.0).gap(8.0).radius(20.0) } else { r.w_full().h(44.0).radius(18.0) };
        r.child(icon(sign(&id), 20.0, ink)).child(text(word(&k["name"]).to_owned()).font(font(13.5, if on { 660.0 } else { 520.0 })).color(ink).truncate().a11y_hidden())
            .on_press(move |s: &mut App, tx: &mut Tx| { s.set_kind(&id); s.to_amount(tx); })
    }))
}

fn amount(s: &App, w: f32) -> El {
    let t = &s.theme;
    let small = w < 420.0;
    let units = list(&s.kind()["units"]);
    let unit = units.iter().find(|u| u["id"] == s.unit()).unwrap_or(&Value::Null);
    let shown = word(&unit[if small { "symbol" } else { "name" }]).to_owned();
    slab(s).key("amount-box").w(w).h(104.0).focus_within_ring(2.0, -2.0, t.accent.alpha(0.7)).cursor(Cursor::Text).on_press(|_: &mut App, tx: &mut Tx| tx.focus("amount", false)).child(row().w_full().h(104.0).px(20.0).gap(12.0).center_y()
        .child(text_input(&s.amount, TextStyle { weight: 640.0, ..title_font(s, if small { 28.0 } else { 38.0 }) }).key("amount").label(say("Amount")).single_line().grow(1.0).min_w(0.0).color(t.text)
            .placeholder("0", t.ink(0.28)).caret(t.accent, t.accent.alpha(0.28)).autofocus()
            .on_edit(|s: &mut App| &mut s.amount)
            .on_input_change(|s: &mut App, _| { let comma = s.comma == ","; drawn(&mut s.amount, |t| blood::pad_tidy(t, comma)); s.convert(); })
            .on_input_key(|s: &mut App, e: &KeyEvent, _: &mut Tx| { let esc = e.key == Key::Escape; if esc { put(&mut s.amount, String::new(), 0); s.convert(); } esc }))
        .child(row().key("unit").role("button").label(format!("{}: {shown}", say("Change unit"))).focusable(true).h(40.0).px(16.0).gap(6.0).center().radius(20.0).fill(t.ink(0.07)).hover(t.ink(0.1)).focus_ring(2.0, 2.0, t.accent).cursor(Cursor::Pointer).shrink_by(0.0)
            .on_press(|s: &mut App, _: &mut Tx| {
                let now = s.unit().to_owned();
                let all: Vec<(String, String)> = list(&s.kind()["units"]).iter().map(|u| (word(&u["id"]).to_owned(), word(&u["name"]).to_owned())).collect();
                s.open("unit", all.iter().map(|(id, n)| (n.clone(), *id == now)).collect(), move |s, i| s.set_unit(&all[i].0));
            })
            .child(text(shown.clone()).font(font(13.5, 620.0)).color(t.text).a11y_hidden()).child(icon("down", 14.0, t.muted))))
}

fn others(s: &App, w: f32) -> El {
    let t = &s.theme;
    let cols = ((w + GUTTER) / (210.0 + GUTTER)).floor().max(1.0);
    let one = ((w - GUTTER * (cols - 1.0)) / cols).floor();
    row().w(w).flex_wrap().gap(GUTTER).children(list(&s.kind()["units"]).iter().filter(|u| u["id"] != s.unit()).map(|u| {
        let id = word(&u["id"]);
        let (name, symbol) = (word(&u["name"]).to_owned(), word(&u["symbol"]).to_owned());
        let v = word(&s.measured[id]["text"]).to_owned();
        let shown = if v.is_empty() { "–".to_owned() } else { v.clone() };
        slab(s).key(format!("unit-{id}")).role("button").label(format!("{v} {name}")).focusable(true).size(one, 88.0).hover(t.panel.alpha(0.9)).focus_ring(2.0, 2.0, t.accent).cursor(Cursor::Pointer).help(say("Copy"))
            .on_press(move |s: &mut App, tx: &mut Tx| s.copy(&v, tx))
            .child(col().size(one, 88.0).px(16.0).justify_center().gap(4.0)
                .child(row().w_full().gap(6.0).items_baseline().child(text(shown).font(TextStyle { weight: 660.0, ..title_font(s, 22.0) }).color(t.text).truncate().shrink().a11y_hidden()).child(text(symbol).font(font(14.0, 520.0)).color(t.muted).shrink_by(0.0).a11y_hidden()))
                .child(text(name).font(font(13.0, 500.0)).color(t.muted).truncate().a11y_hidden()))
    }))
}

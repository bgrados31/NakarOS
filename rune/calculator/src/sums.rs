//! What is written, the keys and the list of past sums. With room there are functions too; in a short window the keys go to one side, and if they do not fit even so, there is the keyboard.
use crate::*;
use rune::{Cursor, ScrollSpec, text_input, tok::TextStyle};

#[derive(Clone, Copy, PartialEq)]
enum Kind { Number, Sign, More, Equal }
struct K { label: String, sign: &'static str, put: &'static str, tip: &'static str, kind: Kind }
fn k(label: impl Into<String>, put: &'static str, tip: &'static str, kind: Kind) -> K { K { label: label.into(), sign: "", put, tip, kind } }

/// The size of each part, in whole pixels.
struct Plan { beside: bool, more: bool, typing: bool, list: f32, screen: (f32, f32), pad: (f32, f32, f32, f32) }
fn plan(w: f32, h: f32, wide: bool) -> Plan {
    let list = if wide { (w * 0.32).round().clamp(280.0, 460.0) } else { 0.0 };
    let area = w - if wide { list + RIM } else { 0.0 };
    let low = h < 360.0;
    let beside = low && area >= 440.0;
    let five = h - 5.0 * (28.0 + GUTTER);
    let sh = if beside { h } else if low { if five >= 96.0 { five } else { h } } else { (h * 0.25).round().clamp(120.0, 170.0) };
    let sw = if beside { ((area - RIM) / 2.0).floor() } else { area };
    let pad = if beside { (sw + RIM, 0.0, area - sw - RIM, h) } else { (0.0, sh + GUTTER, area, h - sh - GUTTER) };
    Plan { beside, more: !beside && area >= 520.0, typing: pad.3 < 5.0 * 26.0 + 4.0 * GUTTER, list, screen: (sw, sh), pad }
}

pub fn view(s: &App, w: f32, h: f32, wide: bool) -> El {
    let p = plan(w, h, wide);
    let mut all = el().size(w, h).child(screen(s, p.screen.0, p.screen.1));
    if wide { all = all.child(past(s, p.list, h).absolute(w - p.list, 0.0)); }
    else if s.listing {
        let y = if p.beside { 0.0 } else { p.pad.1 };
        // When there is no room under what is written, the list goes on top of it
        let (y, tall) = if h - y < 80.0 { (0.0, h) } else { (y, h - y) };
        return all.child(past(s, w, tall).absolute(0.0, y));
    }
    if !p.typing { all = all.child(pad(s, &p)); }
    all
}

/// The slab under each part.
pub fn slab(s: &App) -> El { el().radius(26.0).fill(s.theme.glass()).border(1.0, s.theme.ink(0.07)) }

fn screen(s: &App, w: f32, h: f32) -> El {
    let t = &s.theme;
    let inner = w - 40.0;
    // The letter gets smaller as it gets longer
    let size = (h * 0.32).min(inner / s.sum.text.chars().count().max(1) as f32 * 1.75).clamp(22.0, 46.0);
    let big = |size: f32| TextStyle { weight: 640.0, ..title_font(s, size) };
    let field = text_input(&s.sum, big(size)).key("sum").label(say("Calculate")).single_line().w(inner).align(rune::Align::End).color(t.text)
        .placeholder("0", t.ink(0.28)).caret(t.accent, t.accent.alpha(0.28)).autofocus()
        .on_edit(|s: &mut App| &mut s.sum)
        .on_input_change(|s: &mut App, _| {
            s.before.clear();
            s.wrong.clear();
            let comma = s.comma == ",";
            drawn(&mut s.sum, |t| blood::pad_tidy(t, comma));
            s.preview();
        })
        .on_input_key(|s: &mut App, e: &KeyEvent, tx: &mut Tx| {
            let none = s.sum.anchor == s.sum.focus;
            match &e.key {
                Key::Enter => s.solve(),
                Key::Text(x) if x == "=" => s.solve(),
                Key::Escape => s.press("C"),
                Key::Command('c') if none => {
                    let what = if s.fresh() || s.answer.is_null() { s.sum.text.clone() } else { word(&s.answer["text"]).to_owned() };
                    s.copy(&what, tx);
                }
                Key::Backspace if s.fresh() => s.press("C"),
                Key::Text(x) if s.fresh() => { let x = s.tidy(x); s.press(&x); }
                _ => return false,
            }
            true
        });
    let gives = word(&s.answer["text"]);
    let below = if !s.wrong.is_empty() { s.wrong.clone() } else if s.fresh() || gives.is_empty() || gives == s.sum.text { String::new() } else { format!("= {gives}") };
    let mut e = slab(s).key("screen").absolute(0.0, 0.0).size(w, h).focus_within_ring(2.0, 0.0, t.accent.alpha(0.7)).cursor(Cursor::Text).on_press(|_: &mut App, tx: &mut Tx| tx.focus("sum", false))
        .child(row().absolute(20.0, 0.0).size(inner, h).center_y().child(field))
        .child(row().absolute(20.0, h - 42.0).size(inner, 28.0).center_y().justify_end().pl(40.0).child(text(below).key("result").role("status").font(font(18.0, 640.0)).color(if s.wrong.is_empty() { t.accent_text } else { t.danger }).truncate()));
    if s.fresh() { e = e.child(row().absolute(20.0, 14.0).w(inner).justify_end().child(text(format!("{} =", s.before)).font(font(15.0, 520.0)).color(t.muted).truncate())); }
    if !s.answer.is_null() {
        e = e.child(el().absolute(12.0, h - 44.0).child(Button::sign("copy", say("Copy the result  ·  Ctrl+C")).go(s, "copy", |s, tx| { let what = word(&s.answer["text"]).to_owned(); s.copy(&what, tx); tx.focus("sum", false); })));
    }
    e
}

fn pad(s: &App, p: &Plan) -> El {
    use Kind::{Equal, More, Number, Sign};
    let (x, y, w, h) = p.pad;
    let cols = if p.more { 7 } else { 4 };
    let kw = ((w - GUTTER * (cols - 1) as f32) / cols as f32).floor();
    let kh = ((h - 4.0 * GUTTER) / 5.0).floor();
    let at_x = |c: usize| (c as f32 * (kw + (w - cols as f32 * kw) / (cols - 1) as f32)).round();
    let at_y = |r: usize| (r as f32 * (kh + (h - 5.0 * kh) / 4.0)).round();
    let sin = say("sin");
    let mut out = el().key("pad").absolute(x, y).size(w, h);
    if p.more {
        let all = [
            k(sin.clone(), "sen(", "", More), k("cos", "cos(", "", More), k("tan", "tan(", "", More),
            k(format!("{sin}⁻¹"), "asen(", "The angle with that sine", More), k("cos⁻¹", "acos(", "The angle with that cosine", More), k("tan⁻¹", "atan(", "The angle with that tangent", More),
            k("√", "√(", "Square root", More), k("x²", "^2", "Squared", More), k("xʸ", "^", "To the power of", More),
            k("ln", "ln(", "Natural logarithm", More), k("log", "log(", "Base 10 logarithm", More), k("n!", "!", "Factorial", More),
            k("π", "π", "", More), k("e", "e", "", More), k(say(if s.degrees() { "Degrees" } else { "Radians" }), "angle", "How angles are measured", More),
        ];
        for (i, one) in all.into_iter().enumerate() { out = out.child(key(s, format!("more-{i}"), one, kw, kh).absolute(at_x(i % 3), at_y(i / 3))); }
    }
    let point: &'static str = if s.comma == "," { "," } else { "." };
    let n = |d: &'static str| k(d, d, "", Number);
    let all = [
        k("C", "C", "Clear all  ·  Esc", Sign), k("( )", "()", "Parentheses", Sign), k("%", "%", "Percent", Sign), k("÷", "÷", "", Sign),
        n("7"), n("8"), n("9"), k("×", "×", "", Sign), n("4"), n("5"), n("6"), k("−", "−", "", Sign), n("1"), n("2"), n("3"), k("+", "+", "", Sign),
        n("0"), n(point), K { sign: "backspace", ..k("", "<", "Delete", Number) }, k("=", "=", "", Equal),
    ];
    for (i, one) in all.into_iter().enumerate() { out = out.child(key(s, format!("key-{i}"), one, kw, kh).absolute(at_x(i % 4 + if p.more { 3 } else { 0 }), at_y(i / 4))); }
    out
}

fn key(s: &App, id: String, k: K, w: f32, h: f32) -> El {
    let t = &s.theme;
    let ink = match k.kind { Kind::Equal => t.on_accent, Kind::Sign => t.accent_text, _ => t.text };
    let mut size = (h * 0.42).clamp(13.0, if k.kind == Kind::More { 17.0 } else { 24.0 });
    // A long word fits by getting smaller
    size = size.min((w - 12.0) / (k.label.chars().count().max(1) as f32 * 0.6)).max(10.0);
    let (back, over) = match k.kind {
        Kind::Equal => (t.accent, t.accent.brightness(1.08)),
        Kind::Sign => (t.accent.alpha(0.16), t.accent.alpha(0.28)),
        Kind::More => (t.panel.alpha(0.28), t.panel.alpha(0.7)),
        Kind::Number => (t.panel.alpha(0.6), t.panel.alpha(0.95)),
    };
    let put = k.put;
    let name = if k.tip.is_empty() { k.label.clone() } else { say(k.tip) };
    let mut e = el().key(id).role("button").label(name.clone()).size(w, h).center().radius((h / 2.0).min(20.0)).fill(back).hover(over).cursor(Cursor::Pointer).press_scale(0.95).focusable(true).focus_ring(2.0, 2.0, t.accent)
        .on_press(move |s: &mut App, tx: &mut Tx| {
            if put == "angle" {
                let on = !s.degrees();
                s.remember("degreed", json!(on));
                s.before.clear();
                s.preview();
            } else { s.press(put); }
            tx.focus("sum", false);
        });
    if k.kind != Kind::Equal { e = e.border(1.0, t.ink(0.07)); }
    if !k.tip.is_empty() { e = e.help(name); }
    e.child(if k.sign.is_empty() { text(k.label).font(font(size, if k.kind == Kind::Number { 560.0 } else { 620.0 })).color(ink).a11y_hidden() } else { icon(k.sign, (size + 2.0).min(24.0), ink) })
}

fn past(s: &App, w: f32, h: f32) -> El {
    let t = &s.theme;
    let all = s.past();
    let mut head = row().w_full().h(54.0).pl(20.0).pr(12.0).center_y().child(text(say("Past calculations")).role("heading").font(title_font(s, 18.0)).color(t.text).truncate().shrink()).child(el().grow(1.0));
    if !all.is_empty() { head = head.child(Button::sign("trash", say("Clear the list")).go(s, "past-clear", |s, tx| { s.remember("list", json!([])); tx.focus("sum", false); })); }
    let e = slab(s).key("past").size(w, h);
    if all.is_empty() {
        let line = |w: &str| text(say(w)).font(font(14.0, 500.0)).color(t.muted).wrap().w_full();
        return e.child(col().w_full().child(head).child(col().w_full().px(20.0).pt(4.0).gap(8.0).child(line("They are kept here. Click one to use it again.")).child(line("It also understands “15% of 240”, “10 km to miles” and “today + 45 days”."))));
    }
    let rows = all.iter().enumerate().map(|(i, it)| {
        let (q, gives) = (word(&it["q"]), word(&it["text"]));
        col().key(format!("past-{i}")).role("button").label(format!("{q} = {gives}")).focusable(true).w_full().h(60.0).px(12.0).justify_center().items_end().radius(18.0).fill(t.ink(0.0)).hover(t.ink(0.07)).cursor(Cursor::Pointer).focus_ring(2.0, -2.0, t.accent)
            .on_press(move |s: &mut App, tx: &mut Tx| { s.reuse(i); s.listing = false; tx.focus("sum", false); })
            .child(text(format!("{q} =")).font(font(13.0, 520.0)).color(t.muted).truncate().max_w(w - 40.0).a11y_hidden()).child(text(gives.to_owned()).font(font(18.0, 660.0)).color(t.text).truncate().max_w(w - 40.0).a11y_hidden())
    });
    e.child(col().size(w, h).child(head).child(col().key("past-scroll").w_full().px(8.0).pb(8.0).grow(1.0).min_h(0.0).scroll(ScrollSpec::default()).child(col().w_full().shrink_by(0.0).gap(2.0).children(rows))))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn everything_fits() {
        for (w, h) in [(788.0, 548.0), (328.0, 528.0), (268.0, 168.0), (668.0, 208.0), (1468.0, 868.0), (528.0, 428.0)] {
            let p = plan(w, h, w + 2.0 * RIM >= 720.0);
            assert!(p.screen.0 + p.list <= w && p.screen.1 <= h && p.pad.0 + p.pad.2 + p.list <= w && (p.typing || p.pad.1 + p.pad.3 <= h), "{w}x{h}");
        }
        assert!(plan(268.0, 168.0, false).typing && plan(668.0, 208.0, false).beside);
    }
}

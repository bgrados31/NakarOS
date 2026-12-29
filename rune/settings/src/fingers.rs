//! The fingers the computer knows: two hands, where each finger is pressed to teach it or to forget it, and beside them what is happening.
//! While it learns, the reader tells each touch (the news `finger`) and the fingerprint fills up with them.
use crate::{App, forms::Form, parts::*, theme::Theme, words::{fill, say}};
use rune::{Color, Cursor, El, LineCap, Shape, SurfaceFit, col, el, row, text};
use serde_json::json;

#[derive(Default)]
pub struct Fingers {
    /// The order that is learning, to cancel it.
    job: u64,
    learning: String,
    /// The last one it learned: it stays seen for a moment.
    ended: String,
    /// The one under the pointer, or with the keyboard.
    over: String,
}

struct Finger { name: &'static str, line: &'static str, thick: f32, tip: [f32; 2], fades: [f32; 2] }
// untranslated: from here, names of the reader
const FINGERS: [Finger; 5] = [
    Finger { name: "little-finger", line: "M143 129C150 110 157 92 163 74", thick: 24.0, tip: [163.0, 74.0], fades: [146.0, 122.0] },
    Finger { name: "ring-finger", line: "M123 119C126 92 129 68 132 44", thick: 27.0, tip: [132.0, 44.0], fades: [124.0, 112.0] },
    Finger { name: "middle-finger", line: "M101 116C100 88 99 60 98 30", thick: 28.0, tip: [98.0, 30.0], fades: [101.0, 108.0] },
    Finger { name: "index-finger", line: "M80 122C74 98 69 74 66 48", thick: 27.0, tip: [66.0, 48.0], fades: [78.0, 116.0] },
    Finger { name: "thumb", line: "M98 164C76 156 52 134 38 108", thick: 29.0, tip: [38.0, 108.0], fades: [84.0, 158.0] },
];
// untranslated: to here
const PALM: &str = "M80 128C96 118 128 118 142 134C150 152 146 178 136 196C124 206 102 206 92 196C82 184 74 152 80 128Z";
const PRINT: &str = "M4.2 8.6C5.400 4.700 8.400 2.400 12 2.400c4.500 0 8 3.500 8 8.100 0 1.300 0 2.500-.1 3.700 M3.700 12.300c.1 1.400 0 2.700-.3 4 M6.100 18.900c.6-2.200.6-5 .6-8.400A5.300 5.300 0 0 1 12 5.100c3 0 5.300 2.400 5.300 5.400 0 3-.1 5.900-.7 8.700 M9 20.700c.6-2.900.5-6.400.5-10.200A2.550 2.550 0 0 1 12 7.900c1.400 0 2.500 1.100 2.500 2.600 0 3.900 0 7.400-.9 10.900 M12 10.700c.1 3.900 0 7.300-.7 10.900 M19.500 16.800c-.1.9-.2 1.700-.4 2.500";
const HAND: [f32; 2] = [190.0, 214.0];

fn name(finger: &str) -> String {
    say(match finger {
        "left-little-finger" => "Left little finger", "left-ring-finger" => "Left ring finger", "left-middle-finger" => "Left middle finger", "left-index-finger" => "Left index finger", "left-thumb" => "Left thumb",
        "right-thumb" => "Right thumb", "right-index-finger" => "Right index finger", "right-middle-finger" => "Right middle finger", "right-ring-finger" => "Right ring finger", _ => "Right little finger",
    })
}
fn known(s: &App, finger: &str) -> bool { s.area("account")["fingerprint"]["enrolled"].as_array().is_some_and(|l| l.iter().any(|f| f == finger)) }

fn press(s: &mut App, finger: &str) {
    if s.fingers.job != 0 { return; }
    let id = finger.to_owned();
    if known(s, finger) {
        s.form = Some(Form::new(name(finger), say("It will no longer open this computer."), say("Remove"), move |s, _| {
            crate::forms::close(s);
            s.now("account.fingerprint_delete", json!({"finger": id}), say("Fingerprint removed"));
        }).danger());
        return;
    }
    s.set_area("finger", json!({}));
    s.fingers = Fingers { learning: id.clone(), over: std::mem::take(&mut s.fingers.over), ..Default::default() };
    let job = s.ask("account.fingerprint_register", json!({"finger": finger}));
    s.fingers.job = job;
    s.waits.insert(job, Box::new(move |s: &mut App, got| {
        s.fingers.job = 0;
        s.fingers.learning.clear();
        match got {
            Ok(_) => {
                s.fingers.ended = id.clone();
                let Some(h) = s.handle.clone() else { return };
                std::thread::spawn(move || { std::thread::sleep(std::time::Duration::from_millis(3500)); h.update(move |s: &mut App, _| if s.fingers.ended == id { s.fingers.ended.clear(); }); });
            }
            Err(e) => s.notice(e, true),
        }
    }));
}
/// The reader is not left waiting for a finger that nobody is going to put.
pub fn leave(s: &mut App) {
    if s.fingers.job != 0 {
        if let Some(e) = &s.engine { e.cancel(s.fingers.job); }
        s.waits.remove(&s.fingers.job);
    }
    s.fingers = Fingers::default();
}

/// One hand, of thick round strokes one over another; the other is the same, turned over. The fingers it knows are in their color.
fn drawn(t: &Theme, lit: &[bool; 5], left: bool) -> String {
    let base = Color { a: 1.0, ..t.panel };
    let tone = |k: f32| base.mix(Color { a: 1.0, ..t.text }, k).hex();
    let (ink, top, low, own) = (tone(0.24), tone(0.05), tone(0.15), t.accent.hex());
    let body = |paint: &str, more: f32| {
        let bones: String = FINGERS.iter().map(|f| format!(r#"<path stroke-width="{}" d="{}"/>"#, f.thick + more, f.line)).collect();
        format!(r#"<g fill="none" stroke="{paint}" stroke-linecap="round" stroke-linejoin="round">{bones}<path fill="{paint}" stroke-width="{}" d="{PALM}"/></g>"#, 20.0 + more)
    };
    let mine = || FINGERS.iter().zip(lit).filter(|(_, on)| **on).map(|(f, _)| f);
    let fades: String = mine().map(|f| format!(r#"<linearGradient id="{}" gradientUnits="userSpaceOnUse" x1="{}" y1="{}" x2="{}" y2="{}"><stop offset="0" stop-color="{own}" stop-opacity=".55"/><stop offset="1" stop-color="{own}" stop-opacity="0"/></linearGradient>"#, f.name, f.tip[0], f.tip[1], f.fades[0], f.fades[1])).collect();
    let over: String = mine().map(|f| format!(r#"<path fill="none" stroke-linecap="round" stroke="url(#{})" stroke-width="{}" d="{}"/>"#, f.name, f.thick, f.line)).collect();
    let turn = if left { "translate(190 0) scale(-1 1)" } else { "scale(1)" };
    format!(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 190 214" width="190" height="214"><defs><linearGradient id="s" gradientUnits="userSpaceOnUse" x1="0" y1="14" x2="0" y2="208"><stop offset="0" stop-color="{top}"/><stop offset="1" stop-color="{low}"/></linearGradient>{fades}</defs><g transform="{turn}">{}{}{over}<g fill="none" stroke="{ink}" stroke-width="1.3" stroke-linecap="round" stroke-opacity=".7"><path d="M88 142C102 150 122 150 140 142"/><path d="M90 156C104 166 122 168 138 162"/></g></g></svg>"##, body(&ink, 2.4), body("url(#s)", 0.0))
}

/// How much of the finger being learned is known already.
fn learned(s: &App) -> f32 {
    let now = s.area("finger");
    if !s.fingers.ended.is_empty() { 1.0 } else { now["of"].as_f64().filter(|n| *n > 0.0).map_or(0.0, |of| (now["done"].as_f64().unwrap_or(0.0) / of) as f32) }
}
/// The tip of a finger, which is what is pressed.
fn tip(s: &App, finger: String, x: f32, y: f32) -> El {
    let t = &s.theme;
    let on = known(s, &finger);
    let busy = s.fingers.learning == finger;
    let hot = s.fingers.over == finger && s.fingers.job == 0;
    let (a, b, c) = (finger.clone(), finger.clone(), finger.clone());
    let hover = move |s: &mut App, name: &str, on: bool| if on { s.fingers.over = name.to_owned(); } else if s.fingers.over == name { s.fingers.over.clear(); };
    let sign = if on { if hot { "close" } else { "check" } } else { "plus" };
    let mut dot = el().size(24.0, 24.0).center().radius(12.0).fill(if on { t.accent } else { t.accent_text.alpha(if hot || busy { 0.16 } else { 0.0 }) });
    if !on && !busy { dot = dot.border(1.5, if hot { t.accent_text } else { t.ink(0.24) }); }
    if busy { dot = dot.child(el().size(8.0, 8.0).radius(4.0).fill(t.accent)); }
    else if on || hot { dot = dot.child(icon(sign, 14.0, if on { t.on_accent } else { t.accent_text })); }
    let mut e = el().key(finger.clone()).role("button").label(name(&finger)).checked(on).focusable(true).absolute(x - 18.0, y - 18.0).size(36.0, 36.0).center().radius(18.0)
        .focus_ring(2.0, 0.0, t.accent).press_scale(0.9).cursor(if s.fingers.job == 0 { Cursor::Pointer } else { Cursor::Default })
        .on_hover_change(move |s: &mut App, on, _| hover(s, &a, on)).on_focus_change(move |s: &mut App, on, _| hover(s, &b, on)).on_press(move |s: &mut App| press(s, &c)).child(dot);
    if busy {
        const RING: &str = "M18 2A16 16 0 0 1 18 34A16 16 0 0 1 18 2";
        let ring = |c| Shape::new().stroke_svg(RING, 3.0, LineCap::Round, c).view_box(36.0, 36.0);
        e = e.child(el().absolute(0.0, 0.0).size(36.0, 36.0).shape(ring(t.accent.alpha(0.22)))).child(el().absolute(0.0, 0.0).size(36.0, 36.0).shape(ring(t.accent).trimmed(0.0, learned(s).max(0.004))));
    }
    e
}
fn hand(s: &App, left: bool, k: f32) -> El {
    let side = if left { "left" } else { "right" };
    let full = |f: &Finger| format!("{side}-{}", f.name);
    let lit = std::array::from_fn(|i| { let f = full(&FINGERS[i]); known(s, &f) || s.fingers.learning == f });
    let mut e = el().size(HAND[0] * k, HAND[1] * k + 22.0);
    if let Some(px) = s.pictures.svg(&drawn(&s.theme, &lit, left), HAND[1]) { e = e.child(el().absolute(0.0, 0.0).size(HAND[0] * k, HAND[1] * k).pixels_fit(&px, SurfaceFit::Fill)); }
    // From left to right, which is how the keyboard goes through them
    let mut tips: Vec<El> = FINGERS.iter().map(|f| tip(s, full(f), if left { HAND[0] - f.tip[0] } else { f.tip[0] } * k, f.tip[1] * k)).collect();
    if !left { tips.reverse(); }
    e.children(tips).child(row().absolute(0.0, HAND[1] * k + 2.0).w(HAND[0] * k).justify_center().child(quiet(&s.theme, say(if left { "Left hand" } else { "Right hand" }))))
}

fn print(t: &Theme, level: f32) -> El {
    const SIZE: f32 = 104.0;
    let ridges = |c| el().size(SIZE, SIZE).shape(Shape::new().stroke_svg(PRINT, 1.25, LineCap::Round, c).view_box(24.0, 24.0));
    let y = SIZE * (1.0 - level.clamp(0.0, 1.0));
    el().size(SIZE, SIZE).shrink_by(0.0).a11y_hidden().child(ridges(t.ink(0.2)).absolute(0.0, 0.0))
        .child(el().absolute(0.0, y).size(SIZE, SIZE - y).clip_rounded(0.0).child(ridges(t.accent_text).absolute(0.0, -y)))
}
/// What the reader says, as it is said to a person.
fn told(how: &str, swipe: bool) -> &'static str {
    let has = |w: &str| how.contains(w);
    if how.is_empty() { "First, confirm that it’s you" }
    else if has("remove") { "Lift the finger and put it again" }
    else if has("too-short") { "A little slower" }
    else if has("centered") { "Put it more in the middle" }
    else if has("retry") || has("fast") { "It was not read well. Once more" }
    else if swipe { "Slide it over the reader, several times" }
    else { "Put it on the reader and lift it, several times, moving it a little" }
}

pub fn view(s: &App, room: f32) -> El {
    let t = &s.theme;
    let f = &s.fingers;
    let inner = room - 34.0;
    let low = inner < 720.0;
    let k = (inner / (HAND[0] * 2.0 + 20.0)).min(1.0);
    let hands = row().key("hands").shrink_by(0.0).gap(20.0 * k).child(hand(s, true, k)).child(hand(s, false, k));
    let facts = &s.area("account")["fingerprint"];
    let some = facts["enrolled"].as_array().is_some_and(|l| !l.is_empty());
    let title = if !f.ended.is_empty() { say("Done. Try it when the screen locks") } else if !f.learning.is_empty() { name(&f.learning) } else if !f.over.is_empty() { name(&f.over) } else { say(if some { "Press a finger to add it or remove it" } else { "Press the finger you want to use" }) };
    let mut note = col().grow(1.0).min_w(0.0).max_w(420.0).gap(8.0).child(text(title).role("status").font(font(16.0, 640.0)).color(t.text).wrap());
    let now = s.area("finger");
    if f.ended.is_empty() {
        let about = if f.learning.is_empty() { "It is asked for before the password: on the lock screen, to give permission and with sudo. When you turn on the computer, the password is still needed." } else { told(now["how"].as_str().unwrap_or(""), facts["swipe"] == true) };
        note = note.child(text(say(about)).font(font(13.0, 500.0)).color(t.muted).wrap());
    }
    if !f.learning.is_empty() && now["of"].as_u64().is_some_and(|n| n > 0) { note = note.child(quiet(t, fill("%1 of %2", &[&now["done"].as_u64().unwrap_or(0).to_string(), &now["of"].to_string()]))); }
    if f.job != 0 { note = note.child(row().child(Button::word(say("Cancel")).go(s, "finger-stop", |s, _| leave(s)))); }
    let shows = !f.learning.is_empty() || !f.ended.is_empty();
    // Its place is always the same, so that nothing moves when it begins
    let words = row().grow(1.0).min_w(0.0).min_h(132.0).gap(24.0).center_y().children(shows.then(|| print(t, learned(s)))).child(note);
    let all = if low { col().w_full().gap(16.0).child(row().w_full().justify_center().child(hands)).child(row().w_full().child(words)) } else { row().w_full().gap(48.0).center_y().child(hands).child(words) };
    row().key("fingers").w_full().padding(10.0).child(all)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn what_the_reader_says() {
        assert_eq!(told("enroll-remove-and-retry", false), "Lift the finger and put it again");
        assert_eq!(told("enroll-swipe-too-short", true), "A little slower");
        assert_eq!(told("enroll-stage-passed", true), "Slide it over the reader, several times");
    }
}

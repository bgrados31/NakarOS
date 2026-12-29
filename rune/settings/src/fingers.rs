//! The fingers the computer knows: two hands, where each finger is pressed to teach it or to forget it, and beside them what is happening.
//! While it learns, the reader tells each touch (the news `finger`) and the fingerprint fills up with them.
use crate::{App, forms::Form, parts::*, words::{fill, say}};
use rune::{Color, Cursor, El, ElementShader, Live, ShaderSpec, ShaderUniforms, col, el, row, text, tok::motion};
use serde_json::{Value, json};
use std::sync::OnceLock;

/// What moves in the drawings without laying out the page again (rune/finger/finger.wgsl). For each hand, the left first.
struct Moves {
    light: [Live<[f32; 2]>; 3],
    lit: Live<f32>,
    /// Index, middle, ring and little; the thumb goes apart: known, and under the pointer.
    known: [Live<[f32; 4]>; 2],
    over: [Live<[f32; 4]>; 2],
    thumb: [Live<[f32; 2]>; 2],
    much: Live<f32>,
    /// It goes up by one with each touch, and the circle opens on the way.
    touches: Live<f32>,
    wrong: Live<f32>,
}
impl Default for Moves {
    fn default() -> Self {
        let zero = || Live::new(0.0);
        Moves { light: [0; 3].map(|_| Live::new([0.0; 2])), lit: zero(), known: [0; 2].map(|_| Live::new([0.0; 4])), over: [0; 2].map(|_| Live::new([0.0; 4])), thumb: [0; 2].map(|_| Live::new([0.0; 2])), much: zero(), touches: zero(), wrong: zero() }
    }
}
#[derive(Default)]
pub struct Fingers {
    moves: Moves,
    /// The order that is learning, to cancel it.
    job: u64,
    learning: String,
    /// The last one it learned: it stays seen for a moment.
    ended: String,
    /// The one under the pointer, or with the keyboard.
    over: String,
}

// untranslated: from here, names of the reader
/// The fingers from the thumb, and where their tips are in the right hand.
const FINGERS: [(&str, [f32; 2]); 5] = [("thumb", [38.0, 108.0]), ("index-finger", [66.0, 48.0]), ("middle-finger", [98.0, 30.0]), ("ring-finger", [132.0, 44.0]), ("little-finger", [163.0, 74.0])];
// untranslated: to here
const HAND: [f32; 2] = [190.0, 214.0];
const PRINT: f32 = 132.0;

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
    s.fingers.learning = id.clone();
    s.fingers.ended.clear();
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
    s.fingers = Fingers { moves: std::mem::take(&mut s.fingers.moves), ..Default::default() };
}
/// The reader has felt a finger.
pub fn touched(s: &mut App, now: &Value) {
    let how = now["how"].as_str().unwrap_or("");
    if s.fingers.learning.is_empty() || how.is_empty() || how == "ready" { return; }
    let m = &s.fingers.moves;
    m.touches.set(m.touches.get().round() + 1.0);
    m.wrong.pulse(if ["passed", "completed"].iter().any(|w| how.contains(w)) { 0.0 } else { 1.0 }, 0.0, std::time::Duration::from_millis(500));
}

/// The shader of both drawings. `side`: 1 the right hand, -1 the left, 0 the fingerprint alone.
fn drawn(s: &App, side: f32) -> ElementShader {
    static SPEC: OnceLock<ShaderSpec> = OnceLock::new();
    let (t, f) = (&s.theme, &s.fingers);
    let m = &f.moves;
    let rgb = |c: Color, w: f32| { let h = c.hex(); let n = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap_or(0) as f32 / 255.0; [n(1), n(3), n(5), w] };
    let which = if side == 0.0 { 2 } else { usize::from(side > 0.0) };
    let hand = which.min(1);
    let learns = if side == 0.0 { if f.job != 0 { 0.0 } else { -1.0 } } else {
        f.learning.strip_prefix(SIDES[hand]).and_then(|l| FINGERS.iter().position(|(n, _)| l[1..] == **n)).map_or(-1.0, |i| i as f32)
    };
    let soft = motion::SMOOTH;
    let u = ShaderUniforms::new().vec4(rgb(t.text, if t.dark { 1.0 } else { 0.0 })).vec4(rgb(t.accent, side))
        .live_vec2(m.light[which].smooth(motion::SNAPPY)).live_f32(m.lit.smooth(soft)).live_f32(m.touches.smooth(soft))
        .live_vec4(m.known[hand].smooth(soft)).live_vec4(m.over[hand].smooth(motion::SNAPPY))
        .live_vec2(m.thumb[hand].smooth(soft)).f32(learns).live_f32(m.much.smooth(soft))
        .live_f32(m.wrong.smooth(soft)).f32(0.0).vec2([0.0; 2]);
    // The clock only goes while a finger is waited for: the rest of the time nothing is drawn again
    ElementShader::new(SPEC.get_or_init(|| ShaderSpec::new(include_str!("../../finger/finger.wgsl")))).uniforms(u).clock(side == 0.0 && f.job != 0).hide_while_compiling()
}
/// What the drawings have to show now.
fn settle(s: &App) {
    macro_rules! to { ($l:expr, $v:expr) => { let v = $v; if $l.get() != v { $l.set(v); } } }
    let (f, m) = (&s.fingers, &s.fingers.moves);
    for (i, side) in SIDES.iter().enumerate() {
        let id = |n: usize| format!("{side}-{}", FINGERS[n].0);
        let is = |n: usize| if known(s, &id(n)) || f.ended == id(n) { 1.0 } else { 0.0 };
        let hot = |n: usize| if f.job == 0 && f.over == id(n) { 1.0 } else { 0.0 };
        to!(m.known[i], [is(1), is(2), is(3), is(4)]);
        to!(m.over[i], [hot(1), hot(2), hot(3), hot(4)]);
        to!(m.thumb[i], [is(0), hot(0)]);
    }
    to!(m.much, learned(s));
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
    // What pressing it does is only said when it is about to be pressed; what is known, always
    let sign = if hot { if on { "close" } else { "plus" } } else { "check" };
    let mut e = el().key(finger.clone()).role("button").label(name(&finger)).checked(on).focusable(true).absolute((x - 18.0).round(), (y - 18.0).round()).size(36.0, 36.0).radius(18.0)
        .focus_ring(2.0, 0.0, t.accent).cursor(if s.fingers.job == 0 { Cursor::Pointer } else { Cursor::Default })
        .on_hover_change(move |s: &mut App, on, _| hover(s, &a, on)).on_focus_change(move |s: &mut App, on, _| hover(s, &b, on)).on_press(move |s: &mut App| press(s, &c));
    if (on || hot) && !busy {
        e = e.child(el().absolute(21.0, 19.0).size(18.0, 18.0).center().radius(9.0).fill(t.panel).shadow(1.0, 4.0, Color::BLACK.alpha(0.22)).child(icon(sign, 12.0, t.accent_text)));
    }
    e
}
const SIDES: [&str; 2] = ["left", "right"]; // untranslated
fn hand(s: &App, left: bool, k: f32) -> El {
    let side = if left { "left" } else { "right" };
    let e = el().size(HAND[0] * k, HAND[1] * k + 22.0)
        .child(el().absolute(0.0, 0.0).size(HAND[0] * k, HAND[1] * k).a11y_hidden().shader(drawn(s, if left { -1.0 } else { 1.0 })));
    // From left to right, which is how the keyboard goes through them
    let mut tips: Vec<El> = FINGERS.iter().map(|(n, at)| tip(s, format!("{side}-{n}"), if left { HAND[0] - at[0] } else { at[0] } * k, at[1] * k)).collect();
    if left { tips.reverse(); }
    e.children(tips).child(row().absolute(0.0, HAND[1] * k + 2.0).w(HAND[0] * k).justify_center().child(quiet(&s.theme, say(if left { "Left hand" } else { "Right hand" }))))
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
    settle(s);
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
    // Its place is always the same, so that nothing moves when it begins
    let words = row().grow(1.0).min_w(0.0).min_h(132.0).gap(24.0).center_y().child(el().size(PRINT, PRINT).shrink_by(0.0).a11y_hidden().shader(drawn(s, 0.0))).child(note);
    let all = if low { col().w_full().gap(16.0).child(row().w_full().justify_center().child(hands)).child(row().w_full().child(words)) } else { row().w_full().gap(48.0).center_y().child(hands).child(words) };
    // The light goes with the pointer over the three drawings at once, wherever it is on the card
    let wide = 2.0 * HAND[0] * k + 20.0 * k;
    let start = if low { ((inner - wide) / 2.0).max(0.0) } else { 0.0 } + 10.0;
    let print = if low { [10.0, HAND[1] * k + 48.0] } else { [10.0 + wide + 48.0, (HAND[1] * k + 22.0 - PRINT) / 2.0 + 10.0] };
    row().key("fingers").w_full().padding(10.0).child(all)
        .on_pointer_move_local(move |s: &mut App, e, _| {
            let m = &s.fingers.moves;
            for (i, l) in m.light[..2].iter().enumerate() { l.set([(e.x - start - i as f32 * (HAND[0] + 20.0) * k) / k, (e.y - 10.0) / k]); }
            m.light[2].set([(e.x - print[0]) / PRINT, (e.y - print[1]) / PRINT]);
            m.lit.set(1.0);
        })
        .on_hover_change(|s: &mut App, on, _| if !on { s.fingers.moves.lit.set(0.0); })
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

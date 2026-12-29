//! The stopwatch, in a dial that turns once a minute, and its laps: beside it when there is room, or under it.
use crate::*;
use rune::ScrollSpec;

pub fn running(s: &App) -> bool { num(&s.saved["stopwatch"]["from"]) > 0 }
fn elapsed(s: &App) -> i64 {
    let w = &s.saved["stopwatch"];
    let from = num(&w["from"]);
    num(&w["before"]) + if from > 0 { (s.now - from).max(0) } else { 0 }
}
fn set(s: &mut App, new: impl FnOnce(&App) -> Value) {
    s.now = now();
    let v = new(s);
    s.change("stopwatch", |_| v);
}
fn turns(s: &App) -> Vec<i64> { list(&s.saved["stopwatch"]["turns"]).iter().map(num).collect() }
pub fn start_stop(s: &mut App) {
    set(s, |s| if running(s) { json!({"from": 0, "before": elapsed(s), "turns": turns(s)}) } else { json!({"from": s.now, "before": num(&s.saved["stopwatch"]["before"]), "turns": turns(s)}) });
}
pub fn lap(s: &mut App) {
    if !running(s) { return; }
    set(s, |s| {
        let mut all = turns(s);
        all.push(elapsed(s));
        let many = all.len().saturating_sub(99);
        json!({"from": s.saved["stopwatch"]["from"], "before": s.saved["stopwatch"]["before"], "turns": all[many..]})
    });
}
fn zero(s: &mut App) { set(s, |_| json!({"from": 0, "before": 0, "turns": []})); }

pub fn view(s: &App, w: f32, h: f32) -> El {
    let marks = turns(s);
    let wide = w >= 640.0;
    let listed = !marks.is_empty() && (wide || h >= 380.0);
    let mut all = el().size(w, h);
    if !listed { return all.child(dial(s, w, h, &marks)); }
    if wide {
        let side = (w * 0.38).round().clamp(280.0, 420.0);
        all = all.child(dial(s, w - side - RIM, h, &marks)).child(past(s, side, h, &marks).absolute(w - side, 0.0));
    } else {
        let tall = (h * 0.56).round().clamp(220.0, 340.0);
        all = all.child(dial(s, w, tall, &marks)).child(past(s, w, h - tall - GUTTER, &marks).absolute(0.0, tall + GUTTER));
    }
    all
}

fn dial(s: &App, w: f32, h: f32, marks: &[i64]) -> El {
    let t = &s.theme;
    let (is, on) = (elapsed(s), running(s));
    let size = (w.min(h) - 2.0 * RIM).min(420.0);
    let round = size >= 250.0;
    let long = blood::exact(is, comma());
    let letter = if round { size * 0.17 } else { (w * 0.17).min(h * 0.32).clamp(38.0, 96.0) };
    // With hours it takes more room
    let letter = letter * (7.0 / long.len().max(7) as f32).max(0.7);
    let named = w >= 300.0 && !round || size >= 340.0;
    let go = Button { word: if !named { String::new() } else if on { say("Stop") } else if is > 0 { say("Resume") } else { say("Get started") }, ..Button::sign(if on { "pause" } else { "play" }, say("Space")) };
    let tool = |sign, name: &str, key: &str, can: bool, act: fn(&mut App)| {
        let mut b = Button::sign(sign, say(name)).size(48.0);
        b.soft = true;
        let b = b.go(s, key, move |s, _| if can { act(s) });
        if can { b } else { b.opacity(0.4).disabled(true) }
    };
    let words = col().size(w, h).center().gap(if h < 210.0 { 8.0 } else { 20.0 })
        .child(text(long).key("time").role("timer").font(TextStyle { features: "'tnum' 1", ..title_font(s, letter) }).color(t.text))
        .child(row().gap(8.0).center().child(tool("restore", "Reset", "zero", is > 0, zero)).child(go.filled().size(48.0).go(s, "start", |s, _| start_stop(s))).child(tool("bookmark", "Record a lap  ·  Enter", "lap", on, lap)));
    let mut e = slab(s).key("dial").size(w, h);
    if round {
        let (x, y) = ((w - size) / 2.0, (h - size) / 2.0);
        e = e.child(ring(size, 8.0, (is % 60_000) as f32 / 60_000.0, t.ink(0.08), t.accent).absolute(x.round(), y.round()));
        // Where each lap was marked, and the hand
        let r = (size - 8.0) / 2.0;
        let at = |ms: i64, d: f32| { let (sin, cos) = ((ms % 60_000) as f32 / 60_000.0 * std::f32::consts::TAU).sin_cos(); (w / 2.0 + r * sin - d / 2.0, h / 2.0 - r * cos - d / 2.0) };
        for m in marks.iter().rev().take(12) { let (x, y) = at(*m, 6.0); e = e.child(el().absolute(x, y).size(6.0, 6.0).radius(3.0).fill(t.text)); }
        if is > 0 { let (x, y) = at(is, 18.0); e = e.child(el().absolute(x, y).size(18.0, 18.0).radius(9.0).fill(Color::WHITE).border(4.0, t.accent).shadow(1.0, 5.0, Color::BLACK.alpha(0.2))); }
    }
    e.child(words)
}

fn past(s: &App, w: f32, h: f32, marks: &[i64]) -> El {
    let t = &s.theme;
    let (took, [best, worst]) = blood::laps(marks);
    let slow = took.iter().copied().max().unwrap_or(1).max(1);
    let nums = |size, weight| TextStyle { features: "'tnum' 1", ..font(size, weight) };
    let rows = took.iter().zip(marks).enumerate().rev().map(|(i, (took, at))| {
        let ink = if *took == best { t.teal } else if *took == worst { t.danger } else { t.text };
        // Behind each one, how long it was beside the slowest
        el().key(format!("lap-{i}")).w_full().h(40.0).radius(12.0)
            .child(el().absolute(0.0, 2.0).size((w - 16.0) * *took as f32 / slow as f32, 36.0).radius(12.0).fill(ink.alpha(0.07)))
            .child(row().w_full().h(40.0).px(12.0).center_y().child(quiet(t, (i + 1).to_string())).child(el().grow(1.0)).child(text(blood::exact(*took, comma())).font(nums(15.0, 660.0)).color(ink))
                .child(row().w(92.0).justify_end().child(text(blood::exact(*at, comma())).font(nums(13.0, 520.0)).color(t.muted))))
    });
    slab(s).key("laps").size(w, h).child(col().size(w, h)
        .child(row().h(54.0).px(20.0).center_y().child(text(say("Laps")).role("heading").font(title_font(s, 18.0)).color(t.text)))
        .child(col().key("laps-scroll").w_full().px(8.0).pb(8.0).grow(1.0).min_h(0.0).scroll(ScrollSpec::default()).child(col().w_full().shrink_by(0.0).children(rows))))
}

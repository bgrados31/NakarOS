//! How the computer is doing: its parts in a list, and the one chosen in big, with its last minute.
use crate::*;
use rune::{Color, Cursor, LineCap, ScrollSpec, Shape};

/// How many looks a line has: a minute of them.
const POINTS: u64 = 30;

pub struct Part { id: &'static str, sign: &'static str, name: &'static str, big: String, what: String, line: Option<(Vec<f64>, f64, Color)>, facts: Vec<(String, String)> }

/// The last minute of something. `top` is the most it can be.
pub fn chart(s: &App, points: &[f64], top: f64, w: f32, tall: f32, ink: Color) -> El {
    let t = &s.theme;
    let big = tall > 100.0;
    let (round, air) = if big { (16.0, 8.0) } else { (10.0, 4.0) };
    let mut e = el().size(w, tall).radius(round).clip_rounded(round).fill(t.ink(0.04)).a11y_hidden();
    if big { e = e.children([1.0, 2.0, 3.0].map(|i| el().absolute(0.0, (tall * i / 4.0).round()).size(w, 1.0).fill(t.ink(0.05)))); }
    if points.len() > 1 {
        let (high, w) = (tall - 2.0 * air, w - if big { 10.0 } else { 5.0 });
        let at: Vec<[f32; 2]> = blood::trace(points, top, POINTS).into_iter().map(|[x, y]| [x * w, air + y * high]).collect();
        // Rounded from one point to the next
        let mut line = format!("M{:.1} {:.1}", at[0][0], at[0][1]);
        for p in at.windows(2) { let m = (p[0][0] + p[1][0]) / 2.0; line += &format!(" C{m:.1} {:.1} {m:.1} {:.1} {:.1} {:.1}", p[0][1], p[1][1], p[1][0], p[1][1]); }
        let area = format!("{line} L{w:.1} {tall} L{:.1} {tall} z", at[0][0]);
        let (end, dot) = (at[at.len() - 1], if big { 8.0 } else { 5.0 });
        e = e.child(el().absolute(0.0, 0.0).size(w, tall).shape(Shape::new().fill_svg(&area, ink.alpha(0.16)).stroke_svg(&line, if big { 2.2 } else { 1.6 }, LineCap::Round, ink).view_box(w, tall)))
            .child(el().absolute(w - dot / 2.0, end[1] - dot / 2.0).size(dot, dot).radius(dot / 2.0).fill(ink));
    }
    e
}
/// A number with its name on top.
pub fn fact(s: &App, name: String, v: String) -> El {
    col().min_w(0.0).gap(1.0).child(quiet(&s.theme, name).truncate()).child(text(v).font(nums(13.5, 600.0)).color(s.theme.text).truncate())
}

fn capital(w: &str) -> String { let mut c = w.chars(); c.next().map_or(String::new(), |a| a.to_uppercase().chain(c).collect()) }

/// How long, as it is said: "2 h 5 min".
pub fn long(seconds: f64) -> String {
    let m = (seconds / 60.0) as i64;
    let (d, h) = (m / 1440, m / 60 % 24);
    match () {
        _ if d == 1 => fill("1 day %1 h", &[&h.to_string()]),
        _ if d > 1 => fill("%1 days %2 h", &[&d.to_string(), &h.to_string()]),
        _ if h > 0 => fill("%1 h %2 min", &[&h.to_string(), &(m % 60).to_string()]),
        _ => fill("%1 min", &[&m.max(1).to_string()]),
    }
}

/// What the computer has, each thing with what is known of it.
pub fn parts(s: &App) -> Vec<Part> {
    let t = &s.theme;
    let m = &s.seen["machine"];
    if m.is_null() { return vec![]; }
    let (cpu, mem, disk, net, gpu, temp, bat, was) = (&m["cpu"], &m["memory"], &m["disk"], &m["network"], &m["graphics"], &m["temperature"], &m["battery"], &m["history"]);
    let past = |v: &Value| list(v).iter().map(num).collect::<Vec<f64>>();
    let free = |v: Vec<f64>| { let top = blood::ceiling(v.iter().copied().fold(0.0, f64::max)); (v, top) };
    let some = |v: &Value| num(v) > 0.0;
    let cores = num(&cpu["cores"]);
    let mut facts = vec![(capital(&say(if cores == 1.0 { "core" } else { "cores" })), cores.to_string())];
    if some(&cpu["frequency_mhz"]) { facts.push((say("Speed"), format!("{} GHz", place::number(num(&cpu["frequency_mhz"]) / 1000.0, 2)))); }
    if temp.is_object() { facts.push((say("Temperature"), format!("{:.0} °C", num(&temp["cpu_c"])))); }
    facts.push((say("Running processes"), num(&s.seen["total_processes"]).to_string()));
    facts.push((say("Uptime"), long(num(&m["lit_seg"]))));
    if !word(&cpu["load"]).is_empty() { facts.push((say("Load average (1, 5, 15 min)"), word(&cpu["load"]).to_owned())); }
    let mut all = vec![Part { id: "cpu", sign: "speed", name: "Processor", big: percent(num(&cpu["usage"])), what: word(&cpu["model"]).to_owned(), line: Some((past(&was["cpu"]), 100.0, t.accent)), facts }];
    let mut facts = vec![(say("In use"), size(num(&mem["used"]))), (say("Available"), size(num(&mem["free"]))), (say("Cached memory"), size(num(&mem["cache"])))];
    if some(&mem["swap_total"]) { facts.push((say("Swap memory"), fill("%1 of %2", &[&size(num(&mem["swap_used"])), &size(num(&mem["swap_total"]))]))); }
    all.push(Part { id: "memory", sign: "grid", name: "Memory", big: percent(num(&mem["usage_pct"])), what: fill("%1 of %2", &[&size(num(&mem["used"])), &size(num(&mem["total"]))]), line: Some((past(&was["memory"]), 100.0, t.teal)), facts });
    let (points, top) = free(past(&was["disk"]));
    let mut facts = vec![(said("Read", "disk"), speed(num(&disk["reading_bps"]))), (said("Write", "disk"), speed(num(&disk["writing_bps"])))];
    if some(&disk["space_total"]) { facts.extend([(say("Space"), size(num(&disk["space_total"]))), (say("Free"), size(num(&disk["space_total"]) - num(&disk["used_space"])))]); }
    all.push(Part { id: "disk", sign: "drive", name: "Disk", big: speed(num(&disk["total_bps"])), what: if some(&disk["space_total"]) { fill("Used: %1 of %2", &[&size(num(&disk["used_space"])), &size(num(&disk["space_total"]))]) } else { String::new() }, line: Some((points, top, t.accent_text)), facts });
    let (points, top) = free(past(&was["network"]));
    all.push(Part { id: "network", sign: "wifi", name: "Network", big: speed(num(&net["total_bps"])), what: if word(&net["iface"]).is_empty() { say("No traffic right now") } else { fill("Connection: %1", &[word(&net["iface"])]) },
        line: Some((points, top, t.teal)), facts: vec![(said("Download", "noun"), speed(num(&net["descent_bps"]))), (say("Upload"), speed(num(&net["upload_bps"])))] });
    if gpu.is_object() {
        let known = gpu["usage"].is_number();
        let facts = if some(&gpu["vram_total"]) { vec![(say("Memory"), fill("%1 of %2", &[&size(num(&gpu["vram_used"])), &size(num(&gpu["vram_total"]))]))] } else { vec![] };
        // The name says no more than the title when the maker is not known
        let what = if word(&gpu["name"]) == say("Graphics") { String::new() } else { word(&gpu["name"]).to_owned() };
        all.push(Part { id: "graphics", sign: "desktop", name: "Graphics", big: if known { percent(num(&gpu["usage"])) } else { said("Active", "gpu") }, what, line: known.then(|| (past(&was["graphics"]), 100.0, t.accent)), facts });
    }
    if bat.is_object() {
        let mut facts = vec![(say("Status"), word(&bat["state"]).to_owned())];
        if some(&bat["remaining_minutes"]) { facts.push((say("Time left"), long(num(&bat["remaining_minutes"]) * 60.0))); }
        if some(&bat["watts"]) { facts.push((say("Power use"), format!("{} W", place::number(num(&bat["watts"]), 1)))); }
        all.push(Part { id: "battery", sign: "battery", name: "Battery", big: fill("%1%", &[&num(&bat["level"]).to_string()]), what: word(&bat["state"]).to_owned(), line: None, facts });
    }
    all
}

/// A part in one line. `go`: it takes to its page, from another one.
pub fn tile(s: &App, p: &Part, w: f32, on: bool, go: bool) -> El {
    let t = &s.theme;
    let ink = p.line.as_ref().map_or(t.teal, |l| l.2);
    let id = p.id;
    let mut words = col().grow(1.0).min_w(0.0).shrink().gap(1.0).child(text(say(p.name)).font(font(13.5, 620.0)).color(t.text).truncate());
    if !p.what.is_empty() { words = words.child(quiet(t, p.what.clone()).truncate()); }
    row().key(format!("tile-{id}")).role("button").label(format!("{}: {}", say(p.name), p.big)).a11y_selected(on).focusable(true).w(w).h(56.0).px(8.0).gap(12.0).center_y().radius(16.0)
        .fill(if on { t.soft() } else { t.ink(0.0) }).hover(if on { t.soft() } else { t.ink(0.05) }).cursor(Cursor::Pointer).focus_ring(2.0, -2.0, t.accent)
        .on_press(move |s: &mut App| { s.part = id; if go { s.turn("machine"); } })
        .child(row().size(32.0, 32.0).center().radius(11.0).fill(ink.alpha(0.14)).child(icon(p.sign, 18.0, ink))).child(words)
        .children(p.line.as_ref().map(|(all, top, ink)| chart(s, all, *top, 48.0, 28.0, *ink)))
        .child(row().w(72.0).shrink_by(0.0).justify_end().child(text(p.big.clone()).font(nums(13.5, 660.0)).color(t.text)))
}

/// The one chosen, in big. `tall` is what its line takes.
fn whole_part(s: &App, p: &Part, w: f32, tall: f32) -> El {
    let t = &s.theme;
    let inner = w - 32.0;
    let m = &s.seen["machine"];
    let mut out = col().key(format!("part-{}", p.id)).w(w).padding(16.0).gap(16.0).shrink_by(0.0)
        .child(row().w_full().gap(16.0).center_y().child(col().grow(1.0).min_w(0.0).gap(1.0).child(text(say(p.name)).role("heading").font(title_font(s, 20.0)).color(t.text).truncate()).children((!p.what.is_empty()).then(|| quiet(t, p.what.clone()).truncate())))
            .child(text(p.big.clone()).font(TextStyle { features: "'tnum' 1", ..title_font(s, 28.0) }).color(t.text).shrink_by(0.0)));
    if let Some((all, top, ink)) = &p.line {
        let most = if *top == 100.0 { percent(100.0) } else { speed(*top) };
        out = out.child(col().w_full().gap(4.0).child(row().w_full().justify_end().child(quiet(t, most))).child(chart(s, all, *top, inner, tall, *ink))
            .child(row().w_full().justify_between().child(quiet(t, say("1 minute"))).child(quiet(t, say("Now")))));
    }
    if p.id == "cpu" {
        // Each core with its own column
        let each = list(&m["cpu"]["each"]);
        if each.len() > 1 {
            let gap = if each.len() > 16 { 4.0 } else { 8.0 };
            let one = ((inner - gap * (each.len() as f32 - 1.0)) / each.len() as f32).max(4.0);
            out = out.child(col().w_full().gap(8.0).child(quiet(t, say("Each core"))).child(row().w(inner).gap(gap).children(each.iter().map(|v| {
                let part = (num(v) / 100.0) as f32;
                el().size(one, 40.0).radius((one / 2.0).min(10.0)).clip_rounded((one / 2.0).min(10.0)).fill(t.ink(0.06)).child(el().absolute(0.0, 40.0 - (40.0 * part).max(2.0)).size(one, 40.0).fill(t.accent.alpha(0.45 + 0.55 * part)))
            }))));
        }
    }
    if p.id == "memory" {
        let total = num(&m["memory"]["total"]).max(1.0);
        let (used, cache) = ((num(&m["memory"]["used"]) / total) as f32, (num(&m["memory"]["cache"]) / total) as f32);
        out = out.child(row().w(inner).h(16.0).radius(8.0).clip_rounded(8.0).fill(t.ink(0.06)).child(el().size((inner * used).round(), 16.0).fill(t.teal)).child(el().size((inner * cache.min(1.0 - used)).round(), 16.0).fill(t.teal.alpha(0.36))));
    }
    if p.id == "disk" && num(&m["disk"]["space_total"]) > 0.0 || p.id == "battery" {
        let v = if p.id == "disk" { num(&m["disk"]["used_space"]) / num(&m["disk"]["space_total"]) } else { num(&m["battery"]["level"]) / 100.0 };
        let low = if p.id == "disk" { v > 0.92 } else { v <= 0.15 && m["battery"]["loading"] != true };
        out = out.child(gauge(v as f32, 16.0, t.ink(0.06), if low { t.danger } else if p.id == "disk" { t.accent_text } else { t.teal }));
    }
    let (_, one) = columns(inner, 150.0, 2.0);
    out.child(row().w(inner).flex_wrap().gap(GUTTER).children(p.facts.iter().map(|(a, b)| fact(s, a.clone(), b.clone()).w(if one < 160.0 && a.chars().count() > 20 { inner } else { one }))))
}

pub fn view(s: &App, w: f32, h: f32) -> El {
    let room = w - 2.0 * RIM;
    let all = parts(s);
    if all.is_empty() {
        let bad = (!s.error.is_empty()).then(|| blank(s, "info", say("Could not read system status"), s.error.clone(), None));
        return window::page("machine", w, h, col().children(bad));
    }
    // One that went away, like a battery, leaves its place to the first
    let now = all.iter().position(|p| p.id == s.part).unwrap_or(0);
    if w >= 820.0 {
        let (left, tall) = (320.0, h - window::UNDER - RIM);
        let right = room - left - GUTTER;
        return row().key("machine").absolute(RIM, window::UNDER).size(room, tall).gap(GUTTER).items_stretch()
            .child(slab(s).radius(24.0).w(left).min_h(0.0).clip_rounded(24.0).child(col().key("parts").h_full().padding(8.0).scroll(ScrollSpec::default()).child(col().gap(2.0).shrink_by(0.0).children(all.iter().enumerate().map(|(i, p)| tile(s, p, left - 16.0, i == now, false))))))
            .child(slab(s).radius(24.0).w(right).min_h(0.0).clip_rounded(24.0).child(col().key("big").w(right).h_full().scroll(ScrollSpec::default()).child(whole_part(s, &all[now], right, (tall - 340.0).clamp(140.0, 360.0)))));
    }
    // One under another, and the chosen one open in its place
    window::page("machine", w, h, col().gap(8.0).children(all.iter().enumerate().map(|(i, p)| slab(s).radius(20.0).w(room).child(if i == now { whole_part(s, p, room, 140.0) } else { col().padding(8.0).child(tile(s, p, room - 16.0, false, false)) }))))
}

#[cfg(test)]
mod tests {
    #[test]
    fn how_long() {
        // In whatever language: the numbers, in their order
        let numbers = |s| super::long(s).split(|c: char| !c.is_ascii_digit()).filter(|n| !n.is_empty()).collect::<Vec<_>>().join(" ");
        assert_eq!((numbers(30.0), numbers(7540.0), numbers(90_000.0)), ("1".into(), "2 5".into(), "1 1".into()));
    }
}

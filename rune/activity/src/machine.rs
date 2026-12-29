//! How the computer is doing: each part with its last minute.
use crate::*;
use rune::{Color, LineCap, Shape};

const TALL: f32 = 76.0;
/// How many looks a line has: a minute of them.
const POINTS: u64 = 30;

/// The last minute of something. `top` is the most it can be; 0, what there is.
fn chart(s: &App, all: &Value, top: f64, w: f32, ink: Color) -> El {
    let t = &s.theme;
    let points: Vec<f64> = list(all).iter().map(num).collect();
    let mut e = el().size(w, TALL).radius(14.0).clip_rounded(14.0).fill(t.ink(0.035)).a11y_hidden()
        .children([1.0, 2.0, 3.0].map(|i| el().absolute(0.0, (TALL * i / 4.0).round()).size(w, 1.0).fill(t.ink(0.05))));
    if points.len() > 1 {
        let (high, pad, w) = (TALL - 16.0, 8.0, w - 10.0);
        let at: Vec<[f32; 2]> = blood::trace(&points, top, POINTS).into_iter().map(|[x, y]| [x * w, pad + y * high]).collect();
        // Rounded from one point to the next
        let mut line = format!("M{:.1} {:.1}", at[0][0], at[0][1]);
        for p in at.windows(2) { let m = (p[0][0] + p[1][0]) / 2.0; line += &format!(" C{m:.1} {:.1} {m:.1} {:.1} {:.1} {:.1}", p[0][1], p[1][1], p[1][0], p[1][1]); }
        let area = format!("{line} L{w:.1} {TALL} L{:.1} {TALL} z", at[0][0]);
        let end = at[at.len() - 1];
        e = e.child(el().absolute(0.0, 0.0).size(w, TALL).shape(Shape::new().fill_svg(&area, ink.alpha(0.16)).stroke_svg(&line, 2.2, LineCap::Round, ink).view_box(w, TALL)))
            .child(el().absolute(w - 4.0, end[1] - 4.0).size(8.0, 8.0).radius(4.0).fill(ink));
    }
    e
}

/// One part: its number in big, what it is, and its last minute.
fn part(s: &App, key: &'static str, sign: &str, name: &str, big: String, (what, more): (String, String), line: Option<(&Value, f64, Color)>, w: f32) -> El {
    let t = &s.theme;
    let inner = w - 2.0 * RIM;
    let ink = line.map_or(t.accent_text, |l| l.2);
    let mut words = col().w_full().gap(1.0).child(text(what).font(font(13.5, 580.0)).color(t.text).truncate());
    if !more.is_empty() { words = words.child(quiet(t, more).truncate()); }
    slab(s).key(key).radius(22.0).w(w).child(col().w(w).padding(RIM).gap(12.0)
        .child(row().w_full().h(32.0).gap(10.0).center_y().child(row().size(32.0, 32.0).center().radius(11.0).fill(ink.alpha(0.14)).child(icon(sign, 18.0, ink)))
            .child(text(say(name)).role("heading").font(title_font(s, 15.0)).color(t.text).truncate().shrink().grow(1.0)).child(text(big).font(TextStyle { features: "'tnum' 1", ..title_font(s, 22.0) }).color(t.text).shrink_by(0.0)))
        .child(words).children(line.map(|(all, top, ink)| chart(s, all, top, inner, ink))))
}

/// How long, as it is said: "2 h 5 min".
fn long(seconds: f64) -> String {
    let m = (seconds / 60.0) as i64;
    let (d, h) = (m / 1440, m / 60 % 24);
    match () {
        _ if d == 1 => fill("1 day %1 h", &[&h.to_string()]),
        _ if d > 1 => fill("%1 days %2 h", &[&d.to_string(), &h.to_string()]),
        _ if h > 0 => fill("%1 h %2 min", &[&h.to_string(), &(m % 60).to_string()]),
        _ => fill("%1 min", &[&m.max(1).to_string()]),
    }
}

pub fn view(s: &App, w: f32, h: f32) -> El {
    let t = &s.theme;
    let room = w - 2.0 * RIM;
    let m = &s.seen["machine"];
    if m.is_null() {
        let bad = (!s.error.is_empty()).then(|| blank(s, "info", say("Could not read system status"), s.error.clone(), None));
        return window::page("machine", w, h, col().children(bad));
    }
    let (_, one) = columns(room, 360.0, 1.0);
    let (cpu, mem, disk, net, gpu, temp, bat, was) = (&m["cpu"], &m["memory"], &m["disk"], &m["network"], &m["graphics"], &m["temperature"], &m["battery"], &m["history"]);
    let cores = num(&cpu["cores"]);
    let mut about = if cores > 0.0 { format!("{cores} {}", say(if cores == 1.0 { "core" } else { "cores" })) } else { String::new() };
    if num(&cpu["frequency_mhz"]) > 0.0 { about += &format!(" · {} GHz", place::number(num(&cpu["frequency_mhz"]) / 1000.0, 2)); }
    let mut all = vec![
        part(s, "cpu", "speed", "Processor", percent(num(&cpu["usage"])), (word(&cpu["model"]).to_owned(), about), Some((&was["cpu"], 100.0, t.accent)), one),
        part(s, "memory", "grid", "Memory", percent(num(&mem["usage_pct"])), (fill("%1 of %2", &[&size(num(&mem["used"])), &size(num(&mem["total"]))]), fill("Available: %1", &[&size(num(&mem["free"]))])), Some((&was["memory"], 100.0, t.teal)), one),
        part(s, "disk", "drive", "Disk", speed(num(&disk["total_bps"])), (fill("Read %1 · Write %2", &[&speed(num(&disk["reading_bps"])), &speed(num(&disk["writing_bps"]))]),
            if num(&disk["space_total"]) > 0.0 { fill("Used: %1 of %2", &[&size(num(&disk["used_space"])), &size(num(&disk["space_total"]))]) } else { say("Activity over the last minute") }), Some((&was["disk"], 0.0, t.accent_text)), one),
        part(s, "network", "wifi", "Network", speed(num(&net["total_bps"])), (fill("Down %1 · Up %2", &[&speed(num(&net["descent_bps"])), &speed(num(&net["upload_bps"]))]),
            if word(&net["iface"]).is_empty() { say("No traffic right now") } else { fill("Connection: %1", &[word(&net["iface"])]) }), Some((&was["network"], 0.0, t.teal)), one),
    ];
    if gpu.is_object() {
        let known = gpu["usage"].is_number();
        let memory = if num(&gpu["vram_total"]) > 0.0 { fill("Graphics memory: %1 of %2", &[&size(num(&gpu["vram_used"])), &size(num(&gpu["vram_total"]))]) } else { say("Graphics card usage") };
        all.push(part(s, "graphics", "desktop", "Graphics", if known { percent(num(&gpu["usage"])) } else { said("Active", "gpu") }, (word(&gpu["name"]).to_owned(), memory), known.then(|| (&was["graphics"], 100.0, t.accent)), one));
    }
    if temp.is_object() || bat.is_object() {
        let mut rows = vec![];
        if temp.is_object() {
            let (now, most) = (num(&temp["cpu_c"]), num(&temp["maximum_c"]));
            rows.push(field(s, &say("Temperature"), &if most > now { fill("Peak: %1", &[&format!("{most:.0} °C")]) } else { say("Processor") }).child(value(t, format!("{now:.0} °C"))));
        }
        if bat.is_object() {
            let mut more = vec![word(&bat["state"]).to_owned()];
            if num(&bat["remaining_minutes"]) > 0.0 { more.push(long(num(&bat["remaining_minutes"]) * 60.0)); }
            if num(&bat["watts"]) > 0.0 { more.push(format!("{} W", place::number(num(&bat["watts"]), 1))); }
            rows.push(field(s, &say("Battery"), &more.join(" · ")).child(value(t, fill("%1%", &[&num(&bat["level"]).to_string()]))));
            rows.push(row().w_full().px(10.0).pb(8.0).child(gauge(num(&bat["level"]) as f32 / 100.0, 8.0, t.ink(0.1), if num(&bat["level"]) <= 15.0 && bat["loading"] != true { t.danger } else { t.teal })));
        }
        all.push(slab(s).key("energy").radius(22.0).w(one).child(col().w(one).px(6.0).py(RIM).gap(6.0)
            .child(row().w_full().h(32.0).px(10.0).gap(10.0).center_y().child(row().size(32.0, 32.0).center().radius(11.0).fill(t.teal.alpha(0.14)).child(icon("thermo", 18.0, t.teal))).child(text(say("Temperature & battery")).role("heading").font(title_font(s, 15.0)).color(t.text).truncate().shrink()))
            .children(rows)));
    }
    let up = long(num(&m["lit_seg"]));
    let told = |name: &str, v: String| field(s, &say(name), "").child(value(t, v));
    let rows = if !s.details { vec![told("Uptime, load average, and cached memory", up)] } else {
        let mut r = vec![told("Uptime", up), told("Running processes", num(&s.seen["total_processes"]).to_string())];
        if !word(&cpu["load"]).is_empty() { r.push(told("Load average (1, 5, 15 min)", word(&cpu["load"]).to_owned())); }
        r.push(told("Cached memory", size(num(&mem["cache"]))));
        if num(&mem["swap_total"]) > 0.0 { r.push(told("Swap memory", fill("%1 of %2", &[&size(num(&mem["swap_used"])), &size(num(&mem["swap_total"]))]))); }
        if !word(&temp["sensor"]).is_empty() { r.push(told("Primary sensor", word(&temp["sensor"]).to_owned())); }
        r
    };
    let more = Button::word(say(if s.details { "Hide" } else { "Show" })).go(s, "details", |s, _| s.details = !s.details);
    window::page("machine", w, h, col().gap(GUTTER).child(row().w(room).flex_wrap().gap(GUTTER).children(all)).child(whole(section_with(s, "technical", &say("Technical details"), String::new(), vec![more], rows))))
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

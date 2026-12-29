//! The programs that are open, each with its processes inside, and the button to close them.
use crate::*;
use rune::{Color, Cursor, ScrollSpec};

#[derive(Clone, Copy, PartialEq)]
pub enum By { Name, Cpu, Memory, Disk }
impl By { fn of(self, g: &Value) -> f64 { num(&g[match self { By::Memory => "mem", By::Disk => "disk_bps", _ => "cpu" }]) } }

/// What is in sight, in its order.
fn shown(s: &App) -> Vec<&Value> {
    let want = s.query();
    let has = |v: &Value| fold(word(&v["name"])).contains(&want);
    let mut all: Vec<&Value> = list(&s.seen["groups"]).iter().filter(|g| (s.whole || g["internal"] != true)
        && (want.is_empty() || has(g) || list(&g["processes"]).iter().any(|p| has(p) || p["pid"].to_string().contains(&want)))).collect();
    all.sort_by_cached_key(|g| fold(word(&g["name"])));
    let by: Vec<f64> = all.iter().enumerate().map(|(i, g)| if s.sort == By::Name { i as f64 } else { s.sort.of(g) }).collect();
    let then: Vec<f64> = all.iter().map(|g| num(&g["mem"])).collect();
    blood::rank(&by, &then, s.up).into_iter().map(|i| all[i]).collect()
}

/// How wide each column is; 0 when it does not fit.
#[derive(Clone, Copy)]
struct Wide { cpu: f32, memory: f32, disk: f32, act: f32 }

pub fn view(s: &App, w: f32, h: f32, look: Option<El>) -> El {
    let t = &s.theme;
    let room = w - 2.0 * RIM;
    let wide = w >= 640.0;
    let c = Wide { cpu: if wide { 96.0 } else { 0.0 }, memory: if wide { 96.0 } else { 0.0 }, disk: if w >= 820.0 { 96.0 } else { 0.0 }, act: 112.0 };
    let all = shown(s);
    let count = if s.seen.is_null() { String::new() } else if all.len() == 1 { format!("1 {}", say("app")) } else { format!("{} {}", all.len(), say("apps")) };
    let eye = Button { word: if w >= 560.0 { say(if s.whole { "Hide system" } else { "Show system" }) } else { String::new() }, soft: true, ..Button::sign(if s.whole { "app" } else { "eye" }, say(if s.whole { "Hide system processes" } else { "Show system processes" })) };
    let head = row().w_full().h(32.0).gap(8.0).center_y().child(text(say("Running apps")).role("heading").font(title_font(s, 15.0)).color(t.text).truncate().shrink()).child(quiet(t, count)).child(el().grow(1.0)).child(eye.size(30.0).go(s, "whole", |s, _| s.whole = !s.whole));
    let mut page = col().key("apps").absolute(RIM, window::UNDER).size(room, h - window::UNDER - RIM).gap(8.0).children(look).child(head);
    let empty = !s.seen.is_null() && all.is_empty();
    if empty || !s.error.is_empty() && s.seen.is_null() {
        let (raw, bad) = (s.typed("query").trim().to_owned(), s.seen.is_null());
        let go = (!raw.is_empty()).then(|| Button::word(say("Clear search")).size(36.0).go(s, "clear", |s, _| { s.typed.remove("query"); }));
        let (name, about) = if bad { (say("Could not read system activity"), s.error.clone()) } else if raw.is_empty() { (say("No apps"), say("No processes to show right now.")) } else { (say("No matches"), fill("No app matches \"%1\".", &[&raw])) };
        return page.child(blank(s, if bad { "info" } else { "search" }, name, about, go));
    }
    let mut rows = vec![];
    for g in all {
        let id = word(&g["id"]);
        let open = s.open.contains(id);
        rows.push(line(s, g, id, false, open, c));
        if open { rows.extend(list(&g["processes"]).iter().map(|p| line(s, p, id, true, false, c))); }
    }
    let cell = |by: By, name: &str, wide: f32| (wide > 0.0).then(|| row().w(wide).justify_end().child(sorter(s, by, name, false)));
    let small = if wide { None } else { Some(row().w(c.act).justify_end().child(if s.sort == By::Memory { sorter(s, By::Memory, "Memory", true) } else { sorter(s, By::Cpu, "Processor", true) })) };
    page = page.child(slab(s).key("list").radius(24.0).w_full().grow(1.0).min_h(0.0).child(col().w_full().h_full()
        .child(row().w_full().h(44.0).px(8.0).center_y().child(row().grow(1.0).pl(4.0).child(sorter(s, By::Name, "App", false))).children(cell(By::Cpu, "Processor", c.cpu)).children(cell(By::Memory, "Memory", c.memory)).children(cell(By::Disk, "Disk", c.disk)).children(small).children(wide.then(|| el().w(c.act))))
        .child(row().w_full().px(20.0).child(el().w_full().h(1.0).fill(t.ink(0.08))))
        .child(col().key("rows").w_full().px(8.0).py(4.0).grow(1.0).min_h(0.0).scroll(ScrollSpec::default()).child(col().w_full().gap(2.0).shrink_by(0.0).children(rows)))));
    page
}

/// The title of a column: pressing it orders by it, and once more turns it around.
fn sorter(s: &App, by: By, name: &str, small: bool) -> El {
    let t = &s.theme;
    let on = s.sort == by;
    row().key(format!("sort-{name}")).role("button").label(say(name)).a11y_selected(on).focusable(true).h(28.0).px(8.0).gap(4.0).center().radius(9.0).fill(t.ink(0.0)).hover(t.ink(0.08)).cursor(Cursor::Pointer).focus_ring(2.0, 0.0, t.accent)
        .on_press(move |s: &mut App| {
            // Where only one column fits, it goes from one to the other
            if small { s.sort = if s.sort == By::Cpu { By::Memory } else { By::Cpu }; s.up = false; }
            else if s.sort == by { s.up = !s.up; } else { s.sort = by; s.up = by == By::Name; }
        })
        .child(text(say(name)).font(font(12.5, if on { 680.0 } else { 550.0 })).color(if on { t.text } else { t.muted }).a11y_hidden())
        .children(on.then(|| el().size(12.0, 12.0).child(icon("down", 12.0, t.text)).rotate(if s.up { std::f32::consts::PI } else { 0.0 })))
}

/// A program, or one of its processes.
fn line(s: &App, v: &Value, group: &str, child: bool, open: bool, c: Wide) -> El {
    let t = &s.theme;
    let name = word(&v[if word(&v["name"]).is_empty() { "comm" } else { "name" }]).to_owned();
    let (cpu, mem, disk) = (num(&v["cpu"]), num(&v["mem"]), num(&v["disk_bps"]));
    let (guarded, stuck, insists) = (v["guarded"] == true, v["without_response"] == true, v["asking_force"] == true);
    let reason = word(&v["reason"]).to_owned();
    let wide = c.cpu > 0.0;
    let key = if child { format!("process-{}", v["pid"]) } else { format!("app-{group}") };
    let below = if !wide {
        let base = fill("CPU %1 · %2", &[&percent(cpu), &size(mem)]);
        if guarded && !reason.is_empty() { format!("{base} · {reason}") } else { base }
    } else if guarded { reason.clone() } else if child { word(&v["health"]).to_owned() } else { String::new() };
    let mut head = row().w_full().gap(6.0).center_y().child(text(if child { fill("%1  ·  PID %2", &[&name, &v["pid"].to_string()]) } else { name.clone() }).font(font(if child { 12.5 } else { 13.5 }, if child { 500.0 } else { 620.0 })).color(if stuck { t.danger } else { t.text }).truncate().shrink());
    let many = num(&v["amount"]);
    if !child && many > 1.0 { head = head.child(quiet(t, format!("{many:.0}")).shrink_by(0.0)); }
    if stuck { head = head.child(row().h(20.0).px(8.0).center().radius(10.0).fill(t.danger.alpha(0.16)).shrink_by(0.0).child(text(say("Not responding")).font(font(11.0, 650.0)).color(t.danger))); }
    let mut names = col().grow(1.0).min_w(0.0).shrink().gap(1.0).child(head);
    if !below.is_empty() { names = names.child(quiet(t, below).truncate()); }
    // The more it uses, the more its number stands out
    let number = |what: String, much: f64, wide: f32| (wide > 0.0).then(|| row().w(wide).h_full().py(8.0).pl(8.0).child(row().w_full().h_full().px(8.0).justify_end().center_y().radius(9.0).fill(t.accent.alpha((much.clamp(0.0, 1.0) * 0.34) as f32))
        .child(text(what).font(nums(if child { 12.5 } else { 13.0 }, if much > 0.5 { 650.0 } else { 520.0 })).color(if much < 0.002 { t.muted } else { t.text }))));
    let total = num(&s.seen["machine"]["memory"]["total"]).max(1.0);
    let act = if guarded {
        row().w(c.act).justify_end().pr(8.0).gap(4.0).center_y().children((!reason.is_empty()).then(|| el().absolute(0.0, 0.0).size(c.act, 44.0).help(reason))).child(icon("shield", 14.0, t.muted)).child(quiet(t, say("System")))
    } else {
        let pids = if child { json!([v["pid"]]) } else { v["pids_closable"].clone() };
        let mut b = Button::word(say(if insists { "Force" } else { "Close" })).size(if child { 28.0 } else { 30.0 });
        b.name = fill(if insists { "Force quit %1" } else { "Quit %1" }, &[&name]);
        if insists { b = b.filled().danger(); }
        let who = name.clone();
        row().w(c.act).justify_end().pr(4.0).child(b.go(s, format!("{key}-close"), move |s, _| if insists { s.force = Some((who.clone(), pids.clone())); } else { s.close(who.clone(), pids.clone(), false); }))
    };
    let mut r = row().key(key).w_full().h(if child { 44.0 } else if wide { 50.0 } else { 58.0 }).center_y().radius(14.0).fill(t.ink(if child { 0.03 } else { 0.0 }));
    if child { r = r.child(el().w(66.0)); } else {
        let id = group.to_owned();
        r = r.role("button").label(name.clone()).expanded(open).focusable(true).hover(t.ink(0.05)).cursor(Cursor::Pointer).focus_ring(2.0, -2.0, t.accent)
            .on_press(move |s: &mut App| if !s.open.remove(&id) { s.open.insert(id.clone()); })
            .child(row().w(26.0).justify_center().child(icon(if open { "down" } else { "forward" }, 13.0, t.muted)))
            .child(if word(&v["icon"]).is_empty() && guarded { row().size(28.0, 28.0).center().radius(9.0).fill(t.ink(0.07)).child(icon("shield", 16.0, t.muted)) } else { badge(s, word(&v["icon"]), &name) })
            .child(el().w(12.0));
    }
    r.child(names).children(number(percent(cpu), cpu / 60.0, c.cpu)).children(number(size(mem), mem / total * 2.0, c.memory)).children(number(speed(disk), disk / 50_000_000.0, c.disk)).child(act)
}

/// By force what is not saved is lost: it is asked first.
pub fn sure(s: &App) -> Option<El> {
    let (name, _) = s.force.as_ref()?;
    let t = &s.theme;
    let ink = |w: String, size, c: Color| text(w).font(font(size, 500.0)).color(c).wrap();
    Some(dialog(s, "force", say("Force quit"), 420.0, |s: &mut App| s.force = None, col().w_full().gap(16.0)
        .child(col().w_full().gap(4.0).child(text(say("Force quit")).role("heading").font(title_font(s, 18.0)).color(t.text)).child(ink(fill("\"%1\" will close immediately and you may lose unsaved changes.", &[name]), 13.0, t.muted)))
        .child(row().w_full().gap(8.0).justify_end()
            .child(Button::word(say("Cancel")).plain().size(36.0).go(s, "force-no", |s, _| s.force = None))
            .child(Button::word(say("Force quit")).filled().danger().size(36.0).go(s, "force-yes", |s, _| if let Some((n, p)) = s.force.take() { s.close(n, p, true); })))))
}

//! The programs that are open, in one line each. What is chosen is told whole at its side: its last minute, its processes, and what can be done with it.
use crate::*;
use rune::{Align, Color, Cursor, ScrollSpec};

#[derive(Clone, Copy, PartialEq)]
pub enum By { Name, Cpu, Memory, Network, Disk, Card }
impl By {
    fn of(self, g: &Value) -> f64 { num(&g[match self { By::Memory => "mem", By::Network => "net_bps", By::Disk => "disk_bps", By::Card => "gpu", _ => "cpu" }]) }
    fn told(self, v: f64) -> String { match self { By::Memory => size(v), By::Network | By::Disk => speed(v), _ => percent(v) } }
    /// From when it stands out, and when it does all it can.
    fn heat(self, v: f64, memory: f64) -> f32 {
        let mb = 1024.0 * 1024.0;
        let (least, most) = match self { By::Memory => (128.0 * mb, (memory / 4.0).max(256.0 * mb)), By::Network | By::Disk => (0.1 * mb, 50.0 * mb), _ => (2.0, 64.0) };
        blood::heat(v, least, most)
    }
}
/// The columns, from the one that is last to go when there is no room.
const COLUMNS: [(By, &str, f32); 5] = [(By::Cpu, "Processor", 92.0), (By::Memory, "Memory", 88.0), (By::Network, "Network", 88.0), (By::Disk, "Disk", 88.0), (By::Card, "Graphics", 84.0)];
const PARTS: [(&str, &str); 3] = [("apps", "Applications"), ("back", "In the background"), ("system", "System")];
const ACT: f32 = 44.0;

fn part(g: &Value) -> usize { if g["internal"] == true { 2 } else { usize::from(g["is_app"] != true) } }
/// What is in sight, by parts and in its order.
fn shown(s: &App) -> [Vec<&Value>; 3] {
    let want = s.query();
    let has = |v: &Value| fold(word(&v["name"])).contains(&want);
    let mut all: Vec<&Value> = list(&s.seen["groups"]).iter().filter(|g| want.is_empty() || has(g) || list(&g["processes"]).iter().any(|p| has(p) || p["pid"].to_string().contains(&want))).collect();
    all.sort_by_cached_key(|g| fold(word(&g["name"])));
    let by: Vec<f64> = all.iter().enumerate().map(|(i, g)| if s.sort == By::Name { i as f64 } else { s.sort.of(g) }).collect();
    let then: Vec<f64> = all.iter().map(|g| num(&g["mem"])).collect();
    let mut out = [vec![], vec![], vec![]];
    let mut order = blood::rank(&by, &then, s.up);
    // With the pointer on the list nothing changes place: what is pressed is what was seen
    order.sort_by_key(|i| s.held.iter().position(|h| h == word(&all[*i]["id"])).unwrap_or(usize::MAX));
    for i in order { out[part(all[i])].push(all[i]); }
    out
}

pub fn view(s: &App, w: f32, h: f32, look: Option<El>) -> El {
    let t = &s.theme;
    let room = w - 2.0 * RIM;
    let tall = h - window::UNDER - RIM;
    let beside = w >= 900.0;
    let side = if beside { SIDE } else { 0.0 };
    let wide = room - if beside { side + GUTTER } else { 0.0 };
    let mut left = wide - 16.0 - ACT - 200.0;
    let cols: Vec<(By, &str, f32)> = COLUMNS.into_iter().filter(|c| c.0 != By::Card || s.seen["shared_card"] == true).take_while(|c| { left -= c.2; left >= 0.0 }).collect();
    let cols = if cols.len() < 2 { vec![] } else { cols };
    let page = col().key("apps").absolute(RIM, window::UNDER).size(room, tall).gap(8.0).children(look);
    let all = shown(s);
    if all.iter().all(Vec::is_empty) && (!s.seen.is_null() || !s.error.is_empty()) {
        let (raw, bad) = (s.typed("query").trim().to_owned(), s.seen.is_null());
        let go = (!raw.is_empty()).then(|| Button::word(say("Clear search")).size(36.0).go(s, "clear", |s, _| { s.typed.remove("query"); }));
        let (name, about) = if bad { (say("Could not read system activity"), s.error.clone()) } else if raw.is_empty() { (say("No apps"), say("No processes to show right now.")) } else { (say("No matches"), fill("No app matches \"%1\".", &[&raw])) };
        return page.child(blank(s, if bad { "info" } else { "search" }, name, about, go));
    }
    let looking = !s.query().is_empty();
    let mut rows = vec![];
    for (i, (id, name)) in PARTS.into_iter().enumerate() {
        if all[i].is_empty() { continue; }
        // Looking for something, everything is in sight
        let open = looking || !s.shut.contains(id);
        rows.push(head(s, id, name, all[i].len(), open, i > 0 && rows.len() > 1));
        if !open { continue; }
        for g in &all[i] {
            rows.push(line(s, g, &cols));
            if !beside && word(&g["id"]) == s.chosen { rows.push(el().w_full().pb(8.0).child(about(s, g, wide - 16.0).radius(18.0).fill(t.ink(0.035)))); }
        }
    }
    let m = &s.seen["machine"];
    let total = |by: By| match by {
        By::Memory => percent(num(&m["memory"]["usage_pct"])), By::Network => speed(num(&m["network"]["total_bps"])), By::Disk => speed(num(&m["disk"]["total_bps"])),
        By::Card => percent(num(&m["graphics"]["usage"])), _ => percent(num(&m["cpu"]["usage"])),
    };
    let mut top = row().w_full().h(56.0).px(8.0).center_y().child(row().grow(1.0).min_w(0.0).child(sorter(s, By::Name, "Name", None)));
    for c in &cols { top = top.child(row().w(c.2).justify_end().child(sorter(s, c.0, c.1, Some(total(c.0))))); }
    if cols.is_empty() {
        let (by, name) = if s.sort == By::Memory { (By::Memory, "Memory") } else { (By::Cpu, "Processor") };
        top = top.child(sorter(s, by, name, Some(total(by))));
    } else { top = top.child(el().w(ACT)); }
    let order: Vec<String> = all.iter().flatten().map(|g| word(&g["id"]).to_owned()).collect();
    let table = slab(s).key("list").radius(24.0).w(wide).min_h(0.0).clip_rounded(24.0).child(col().w_full().h_full().child(top)
        .child(row().w_full().px(16.0).child(el().w_full().h(1.0).fill(t.ink(0.08))))
        .child(col().key("rows").w_full().px(8.0).grow(1.0).min_h(0.0).scroll(ScrollSpec::default())
            .on_hover_change(move |s: &mut App, on, _| s.held = if on { order.clone() } else { vec![] }).child(col().w_full().gap(2.0).py(8.0).shrink_by(0.0).children(rows))));
    if !beside { return page.child(table.grow(1.0)); }
    let now = list(&s.seen["groups"]).iter().find(|g| word(&g["id"]) == s.chosen);
    let what = match now { Some(g) => about(s, g, side), None => rest(s, side) };
    page.child(row().w(room).grow(1.0).min_h(0.0).gap(GUTTER).items_stretch().child(table).child(slab(s).key("side").radius(24.0).w(side).min_h(0.0).clip_rounded(24.0)
        .child(col().key(format!("side-{}", now.map_or("", |g| word(&g["id"])))).w(side).h_full().scroll(ScrollSpec::default()).child(what.shrink_by(0.0)))))
}
const SIDE: f32 = 320.0;

/// The name of a part, which folds it.
fn head(s: &App, id: &'static str, name: &str, many: usize, open: bool, air: bool) -> El {
    let t = &s.theme;
    row().key(format!("part-{id}")).role("button").label(say(name)).expanded(open).focusable(true).w_full().h(32.0).px(8.0).gap(8.0).center_y().radius(10.0).mt(if air { 12.0 } else { 0.0 })
        .hover(t.ink(0.05)).cursor(Cursor::Pointer).focus_ring(2.0, -2.0, t.accent).on_press(move |s: &mut App| if !s.shut.remove(id) { s.shut.insert(id); })
        .child(text(say(name)).font(title_font(s, 13.5)).color(t.text).a11y_hidden()).child(quiet(t, many.to_string())).child(el().grow(1.0)).child(icon(if open { "less" } else { "down" }, 14.0, t.muted))
}

/// The title of a column, with what the whole computer uses. Pressing it orders by it, and once more turns it around.
fn sorter(s: &App, by: By, name: &str, total: Option<String>) -> El {
    let t = &s.theme;
    let on = s.sort == by;
    let small = by != By::Name && total.is_some();
    let under = row().w_full().gap(2.0).center_y();
    let under = if small { under.justify_end() } else { under };
    let r = row().key(format!("sort-{name}")).role("button").label(say(name)).a11y_selected(on).focusable(true).h(44.0).px(8.0).center_y().radius(12.0).fill(t.ink(0.0)).hover(t.ink(0.06)).cursor(Cursor::Pointer).focus_ring(2.0, 0.0, t.accent)
        .on_press(move |s: &mut App| if s.sort == by { s.up = !s.up; } else { s.sort = by; s.up = by == By::Name; })
        .child(col().gap(1.0).a11y_hidden().children(total.map(|v| row().w_full().justify_end().child(text(v).font(nums(14.5, 660.0)).color(t.text))))
            .child(under.children((on && small).then(|| arrow(s))).child(text(say(name)).font(font(12.0, if on { 660.0 } else { 520.0 })).color(if on { t.text } else { t.muted })).children((on && !small).then(|| arrow(s)))));
    if by == By::Network { r.help(say("Calls and some video (UDP) count only in the total")) } else { r }
}
fn arrow(s: &App) -> El { el().size(12.0, 12.0).child(icon("down", 12.0, s.theme.text)).rotate(if s.up { std::f32::consts::PI } else { 0.0 }) }

/// How it is closed: asked first, and by force only when it did not listen.
fn shut(s: &App, key: String, name: &str, pids: Value, insists: bool) -> El {
    let who = name.to_owned();
    if insists {
        let mut b = Button::word(say("Force")).size(28.0).filled().danger();
        b.name = fill("Force quit %1", &[name]);
        return b.go(s, key, move |s, _| s.force = Some((who.clone(), pids.clone())));
    }
    Button::sign("close", fill("Quit %1", &[name])).size(28.0).faint().go(s, key, move |s, _| s.close(who.clone(), pids.clone(), false))
}
fn face(s: &App, g: &Value, name: &str) -> El {
    let t = &s.theme;
    if word(&g["icon"]).is_empty() && (g["guarded"] == true || part(g) == 2) { row().size(28.0, 28.0).center().radius(9.0).fill(t.ink(0.07)).child(icon("gear", 16.0, t.muted)) } else { badge(s, word(&g["icon"]), name) }
}

/// A program.
fn line(s: &App, g: &Value, cols: &[(By, &str, f32)]) -> El {
    let t = &s.theme;
    let (id, name) = (word(&g["id"]).to_owned(), word(&g["name"]).to_owned());
    let (stuck, on) = (g["without_response"] == true, s.chosen == id);
    let memory = num(&s.seen["machine"]["memory"]["total"]);
    let mut words = row().gap(8.0).center_y().child(text(name.clone()).font(font(13.5, 600.0)).color(if stuck { t.danger } else { t.text }).truncate().shrink());
    if num(&g["amount"]) > 1.0 { words = words.child(quiet(t, g["amount"].to_string()).shrink_by(0.0)); }
    if stuck { words = words.child(pill(s, say("Not responding"))); }
    let mut names = col().grow(1.0).min_w(0.0).shrink().gap(1.0).child(words);
    if cols.is_empty() { names = names.child(quiet(t, fill("CPU %1 · %2", &[&percent(num(&g["cpu"])), &size(num(&g["mem"]))])).truncate()); }
    let mut r = row().key(format!("app-{id}")).role("button").label(name.clone()).a11y_selected(on).focusable(true).w_full().h(if cols.is_empty() { 52.0 } else { 44.0 }).pl(8.0).center_y().radius(14.0)
        .fill(if on { t.soft() } else { t.ink(0.0) }).hover(if on { t.soft() } else { t.ink(0.05) }).cursor(Cursor::Pointer).focus_ring(2.0, -2.0, t.accent)
        .on_press({ let id = id.clone(); move |s: &mut App| if s.chosen == id { s.chosen.clear(); } else { s.chosen = id.clone(); } })
        .child(face(s, g, &name)).child(el().w(12.0)).child(names);
    for (by, _, wide) in cols {
        let v = by.of(g);
        let much = by.heat(v, memory);
        // The more it uses, the more its number stands out
        r = r.child(row().w(*wide).h_full().py(6.0).pl(4.0).child(row().w_full().h_full().px(8.0).justify_end().center_y().radius(9.0).fill(t.accent.alpha(much * 0.36))
            .child(text(by.told(v)).font(nums(13.0, if much > 0.5 { 650.0 } else { 520.0 })).color(if v <= 0.0 { t.muted.alpha(0.6) } else if much <= 0.0 { t.muted } else { t.text }))));
    }
    let insists = g["asking_force"] == true;
    let act = if g["guarded"] == true { row().size(28.0, 28.0).center().help(word(&g["reason"]).to_owned()).child(icon("shield", 15.0, t.muted)) } else { shut(s, format!("close-{id}"), &name, g["pids_closable"].clone(), insists) };
    r.child(row().w(if insists { 84.0 } else { ACT }).justify_end().pr(if insists { 8.0 } else { 1.0 }).child(act))
}
fn pill(s: &App, what: String) -> El {
    let t = &s.theme;
    row().h(20.0).px(8.0).center().radius(10.0).fill(t.danger.alpha(0.16)).shrink_by(0.0).child(text(what).font(font(11.0, 650.0)).color(t.danger))
}

/// All of one program.
fn about(s: &App, g: &Value, w: f32) -> El {
    let t = &s.theme;
    let (id, name) = (word(&g["id"]).to_owned(), word(&g["name"]).to_owned());
    let inner = w - 2.0 * RIM;
    let all = list(&g["processes"]);
    let first = all.iter().rev().max_by_key(|p| p["open_seg"].as_u64()).unwrap_or(&Value::Null);
    let (guarded, insists) = (g["guarded"] == true, g["asking_force"] == true);
    let picture = match s.pictures.sign(word(&g["icon"])) {
        Some(p) => el().size(40.0, 40.0).pixels_fit(&p, rune::SurfaceFit::Fit),
        None => el().size(40.0, 40.0).center().radius(13.0).fill(t.ink(0.07)).child(if guarded || part(g) == 2 { icon("gear", 20.0, t.muted) } else { text(name.chars().next().unwrap_or(' ').to_uppercase().to_string()).font(title_font(s, 17.0)).color(t.muted) }),
    };
    let under = if guarded { word(&g["reason"]).to_owned() } else if num(&first["open_seg"]) > 0.0 { fill("Open for %1", &[&machine::long(num(&first["open_seg"]))]) } else { String::new() };
    let mut out = col().w(w).padding(RIM).gap(16.0).child(row().w_full().gap(12.0).center_y().child(picture.a11y_hidden())
        .child(col().grow(1.0).min_w(0.0).gap(1.0).child(text(name.clone()).role("heading").font(title_font(s, 17.0)).color(t.text).truncate()).children((!under.is_empty()).then(|| quiet(t, under).wrap()))));
    // Its last minute
    let half = ((inner - GUTTER) / 2.0).floor();
    let past = s.past.get(&id);
    let small = |i: usize, name: &str, now: String, top: f64, ink: Color| {
        let points: Vec<f64> = past.map(|p| p.iter().map(|v| v[i]).collect()).unwrap_or_default();
        col().w(half).gap(8.0).child(row().w_full().gap(8.0).center_y().child(quiet(t, say(name)).truncate().shrink().grow(1.0)).child(text(now).font(nums(13.5, 650.0)).color(t.text).shrink_by(0.0)))
            .child(machine::chart(s, &points, top, half, 48.0, ink))
    };
    let most = past.map_or(0.0, |p| p.iter().map(|v| v[1]).fold(0.0, f64::max));
    let busy = past.map_or(0.0, |p| p.iter().map(|v| v[0]).fold(0.0, f64::max));
    out = out.child(row().w_full().gap(GUTTER).child(small(0, "Processor", percent(num(&g["cpu"])), (busy * 1.2).clamp(10.0, 100.0), t.accent)).child(small(1, "Memory", size(num(&g["mem"])), most * 1.6, t.teal)));
    let net_name = say("Network");
    let mut facts = vec![(say("Disk"), speed(num(&g["disk_bps"]))), (net_name.clone(), speed(num(&g["net_bps"])))];
    if s.seen["shared_card"] == true { facts.push((say("Graphics"), percent(num(&g["gpu"])))); }
    let third = ((inner - GUTTER * (facts.len() as f32 - 1.0)) / facts.len() as f32).floor();
    out = out.child(row().w_full().gap(GUTTER).children(facts.into_iter().map(|(a, b)| {
        let is_net = a == net_name;
        let tile = machine::fact(s, a, b).w(third);
        if is_net { tile.help(say("Calls and some video (UDP) count only in the total")) } else { tile }
    })));
    let level = word(&g["priority"]);
    if !level.is_empty() {
        let who = id.clone();
        out = out.child(row().w_full().gap(12.0).center_y().child(text(say("Priority")).font(font(13.0, 580.0)).color(t.text).truncate().shrink().grow(1.0).min_w(0.0))
            .child(segments(s, "priority", level, [("low", "Low"), ("normal", "Normal"), ("high", "High")].map(|(i, n)| (i.to_owned(), said(n, "priority"))).into(), move |s, to| s.rank(who.clone(), to.to_owned())).shrink_by(0.0)));
    }
    if !guarded {
        let (one, two, a, b) = (name.clone(), name.clone(), g["pids_closable"].clone(), g["pids_closable"].clone());
        let close = Button::word(say("Close")).size(36.0).go(s, "about-close", move |s, _| s.close(one.clone(), a.clone(), false)).w(half);
        let mut f = Button::word(say("Force quit")).size(36.0);
        if insists { f = f.filled().danger(); }
        out = out.child(row().w_full().gap(GUTTER).child(close).child(f.go(s, "about-force", move |s, _| s.force = Some((two.clone(), b.clone()))).w(half)));
    }
    if all.len() > 1 {
        let rows = all.iter().map(|p| {
            let (pid, own) = (p["pid"].to_string(), word(&p["name"]));
            row().key(format!("process-{pid}")).w_full().h(36.0).gap(8.0).center_y()
                .child(row().grow(1.0).min_w(0.0).gap(8.0).center_y().child(text(own.to_owned()).font(font(12.5, 560.0)).color(if p["without_response"] == true { t.danger } else { t.text }).truncate().shrink()).child(quiet(t, pid.clone()).shrink_by(0.0)))
                .child(text(percent(num(&p["cpu"]))).font(nums(12.0, 520.0)).color(t.muted).shrink_by(0.0)).child(row().w(60.0).justify_end().child(text(size(num(&p["mem"]))).font(nums(12.0, 520.0)).color(t.muted)))
                .children((p["guarded"] != true).then(|| shut(s, format!("end-{pid}"), &format!("{own} {pid}"), json!([p["pid"]]), p["asking_force"] == true).mr(if p["asking_force"] == true { 0.0 } else { -7.0 })))
        });
        out = out.child(col().w_full().gap(4.0).child(row().gap(8.0).center_y().child(text(say("Processes")).role("heading").font(title_font(s, 13.5)).color(t.text)).child(quiet(t, all.len().to_string()))).children(rows));
    }
    let command = word(&first["command"]);
    if !guarded && !command.is_empty() {
        out = out.child(col().w_full().gap(4.0).child(quiet(t, format!("{} · PID {}", say("Command"), first["pid"]))) // untranslated
            .child(text(command.to_owned()).font(TextStyle { family: rune::Family::Mono, ..font(11.5, 480.0) }).color(t.muted).wrap().max_lines(3)));
    }
    out
}

/// With nothing chosen: how the computer is, and the way to see it bigger.
fn rest(s: &App, w: f32) -> El {
    col().w(w).padding(8.0).gap(2.0).child(row().h(40.0).px(8.0).center_y().child(text(say("Computer")).role("heading").font(title_font(s, 15.0)).color(s.theme.text)))
        .children(machine::parts(s).iter().map(|p| machine::tile(s, p, w - 16.0, false, true)))
        .child(text(say("Choose an app to see its processes and what can be done with it.")).font(font(12.5, 500.0)).color(s.theme.muted).wrap().align(Align::Start).padding(8.0).mt(8.0))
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

/// Starting something by its name.
pub fn start(s: &App) -> Option<El> {
    let bad = s.run.as_ref()?;
    let t = &s.theme;
    let write = input(t, "line", s.kit.typed.get("line").unwrap_or(&s.nothing), &say("Name or command"), false).autofocus()
        .on_edit(edit_access(|s: &mut App| s.kit.typed.entry("line").or_insert_with(|| TextEdit::new("")))).on_submit(|s: &mut App, _| s.start());
    let under = if bad.is_empty() { quiet(t, say("A program, a command, a folder or a web address")) } else { quiet(t, bad.clone()).color(t.danger).role("alert") };
    Some(dialog(s, "run", say("Run a program"), 460.0, |s: &mut App| s.run = None, col().w_full().gap(16.0)
        .child(text(say("Run a program")).role("heading").font(title_font(s, 18.0)).color(t.text))
        .child(col().w_full().gap(8.0).child(boxed(t, "", write).h(40.0).radius(20.0)).child(row().px(12.0).child(under.wrap())))
        .child(row().w_full().gap(8.0).justify_end()
            .child(Button::word(say("Cancel")).plain().size(36.0).go(s, "run-no", |s, _| s.run = None))
            .child(Button::word(say("Open")).filled().size(36.0).go(s, "run-yes", |s, _| s.start())))))
}

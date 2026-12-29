//! Privacy, Accessibility, Updates, About.
use crate::{App, forms::Form, parts::*, place, rows::*, words::{fill, said, say}};
use rune::{El, col, el, row, text};
use serde_json::{Value, json};

fn word(v: &Value) -> String { v.as_str().unwrap_or("").to_owned() }
fn all_of(v: &Value) -> &[Value] { v.as_array().map_or(&[], Vec::as_slice) }

pub fn privacy(s: &App, room: f32) -> Vec<El> {
    let p = Page { s, area: "privacy", room };
    if p.all().is_null() { return vec![]; }
    let mut one = vec![];
    if p.on("/micPresent", false) { one.push(p.tog("/micMuted", "Mute microphone", "Blocks microphone input system-wide", false)); }
    let who = |what: &str| { let l: Vec<String> = all_of(&p.at("/inUse")[what]).iter().map(word).collect(); if l.is_empty() { None } else { Some(l.join(", ")) } };
    let used: Vec<El> = [("camera", "Camera"), ("mic", "Microphone"), ("location", "Location")].into_iter().filter_map(|(id, name)| Some(p.told(name, who(id)?))).collect();
    if used.is_empty() { one.push(p.note("Currently in use", "No app is using them right now")); } else { one.push(p.note("Currently in use", "")); one.extend(used); }
    for (what, name) in [("camera", "Camera"), ("microphone", "Microphone"), ("location", "Location")] {
        for a in p.list(&format!("/permissions/{what}")) {
            let (app, on) = (word(&a["app"]), a["allowed"] == true);
            one.push(switch(s, &format!("{what}-{app}"), &fill("%1 · %2", &[&say(name), &app]), "", on, move |s, _| {
                s.stage_one("privacy", &format!("/permissions/{what}"), ("app", app.clone(), "allowed"), json!(!on), json!({"permission": {"resource": what, "app": app, "allowed": !on}}));
            }));
        }
    }
    one.push(p.note("Non-portal apps", "Not restricted per app; muting the mic blocks everything"));
    let n = p.at("/recentCount").as_u64().unwrap_or(0);
    let on = p.on("/recentFilesEnabled", true);
    let mut clear = p.note("Recently opened list", "Your actual files are not deleted").key("recent-list");
    if n > 0 {
        clear = clear.child(p.button("recent-clear", "Clear history", |s, _| {
            s.form = Some(Form::new(say("Clear recent files"), say("Your list of recently opened files will be cleared."), say("Clear"), |s, _| s.now("privacy.clean_recent", json!({}), say("Recent history cleared"))).danger());
        }));
    }
    let two = vec![
        switch(s, "recent", &say("Remember recent files"), &if n > 0 { fill("%1 items saved", &[&n.to_string()]) } else { say("No items saved") }, on, move |s, _| s.stage("privacy", "/recentFilesEnabled", json!(!on))),
        clear,
    ];
    let lock = field(s, &say("Screen lock"), &say("Timeout and password on wake")).key("lock-row").child(p.button("lock-go", "Configure", |s, tx| { s.show("power", "suspension"); s.reveal(tx); }));
    vec![pair(room, p.sec("sensores", "Camera, microphone & location", one), col().grow(1.0).flex_basis(0.0).min_w(0.0).gap(GUTTER).child(row().w_full().child(p.sec("recent", "Recent files", two))).child(row().w_full().child(p.sec("lock", "Screen lock", vec![lock]))))]
}

pub fn accessibility(s: &App, room: f32) -> Vec<El> {
    let p = Page { s, area: "accessibility", room };
    if p.all().is_null() { return vec![]; }
    let mut two = vec![
        p.tog("/slowKeys", "Slow keys", "Requires holding each key briefly", false),
        p.tog("/bounceKeys", "Bounce keys", "Ignores accidental rapid duplicate keypresses", false),
        p.tog("/stickyKeys", "Sticky keys", "Press Ctrl, Alt, or Shift one key at a time", false),
    ];
    if p.on("/screenReaderAvailable", false) { two.push(p.tog("/screenReader", "Screen reader", "", false)); }
    two.push(p.tog("/visibleBell", "Visual bell", "Flash screen instead of beep", false));
    vec![pair(room, p.sec("vision", "Vision & motion", vec![
        p.tog("/zoomEnabled", "Screen zoom", "Magnify any area of the screen", false),
        p.tog("/largeText", "Large text", "Increases overall text size", false),
        p.tog("/reduceMotion", "Reduce motion", "Turns off animations and transitions", false),
    ]), p.sec("keyboard", "Keyboard & alerts", two))]
}

// ---- Updates ----
/// What a version brings, by kinds. What has to be known first goes apart, tinted.
fn notes(s: &App, r: &Value, room: f32) -> El {
    let t = &s.theme;
    let mut all = col().w_full().px(10.0).pb(10.0).gap(12.0);
    if let Some(w) = r["summary"].as_str().filter(|w| !w.is_empty()) { all = all.child(text(w.to_owned()).font(font(13.5, 520.0)).color(t.text).wrap()); }
    for (key, name) in [("attention", say("Before you update")), ("new", said("New", "changes")), ("better", said("Better", "changes")), ("fixed", said("Fixed", "changes"))] {
        let points = all_of(&r[key]);
        if points.is_empty() { continue; }
        let warns = key == "attention";
        let ink = if warns { t.accent_text } else { t.text };
        let mut list = col().grow(1.0).min_w(0.0).flex_basis(0.0).gap(6.0);
        for w in points {
            list = list.child(row().w_full().gap(10.0).items_start().child(el().mt(7.0).size(4.0, 4.0).radius(2.0).fill(if warns { t.accent_text } else { t.muted }))
                .child(text(word(w)).font(font(13.0, 500.0)).color(t.text).wrap().grow(1.0).min_w(0.0).flex_basis(0.0)));
        }
        let title = text(name).font(font(13.0, 620.0)).color(ink);
        let mut g = if room >= 480.0 { row().w_full().gap(12.0).items_start().child(el().w(112.0).child(title.wrap())).child(list) } else { col().w_full().gap(4.0).child(title).child(row().w_full().child(list)) };
        if warns { g = g.padding(12.0).radius(12.0).fill(t.soft()); }
        all = all.child(g);
    }
    all
}
fn update(s: &mut App) {
    let to = word(&s.area("system")["news"]["to"]);
    let news = s.area("system")["news"].clone();
    let label = fill("Preparing NakarOS %1", &[&to]);
    if news["important"] != true { return s.now("system.update", json!({}), label); }
    let mut about: Vec<String> = all_of(&news["pending"]).iter().flat_map(|r| all_of(&r["attention"])).map(|w| format!("• {}", word(w))).collect();
    about.push(String::new());
    about.push(say("Nothing changes until you restart, and you can roll back afterwards."));
    s.form = Some(Form::new(fill("Before you update to NakarOS %1", &[&to]), about.join("\n"), say("Update anyway"), move |s, _| s.now("system.update", json!({}), label.clone())));
}
pub fn system(s: &App, room: f32) -> Vec<El> {
    let p = Page { s, area: "system", room };
    let t = &s.theme;
    if p.all().is_null() { return vec![]; }
    if !p.on("/servicePresent", false) { return vec![blank(s, "refresh", say("System updates unavailable"), say("This computer does not have the NakarOS update service installed."), None)]; }
    let (st, news) = (p.at("/status"), p.at("/news"));
    let state = st["state"].as_str().unwrap_or("idle");
    let busy = ["checking", "downloading", "building"].contains(&state);
    let pending = all_of(&news["pending"]);
    let offer = !busy && state != "ready" && !pending.is_empty();
    let or = |w: &str| st["message"].as_str().filter(|m| !m.is_empty()).map_or_else(|| say(w), str::to_owned);
    let ago = place::ago(st["when"].as_i64().unwrap_or(0));
    let head = match state {
        "checking" => or("Checking for updates…"), "downloading" => or("Downloading new version…"), "building" => or("Preparing new version…"),
        "ready" => say("An update is ready: it will apply when you restart"), "failed" => say("Could not complete the update"),
        _ if offer => fill("NakarOS %1 is available", &[&word(&news["to"])]),
        _ if st["offline"] == true => say("Could not check for updates"),
        _ if ago.is_empty() => say("All up to date"),
        _ => fill("Up to date · %1", &[&ago]),
    };
    let have = word(&news["current"]);
    let hint = match state {
        "ready" if st["to"].as_str().is_some_and(|w| !w.is_empty()) => fill("Prepared version: %1", &[&word(&st["to"])]),
        "failed" => or("Your current system has not been modified."),
        _ if busy => say("You can keep using the computer."),
        _ if st["offline"] == true => say("There may be no internet. It will be tried again on its own."),
        _ if !have.is_empty() => fill("You have NakarOS %1", &[&have]),
        _ => String::new(),
    };
    let mut tools = vec![];
    if !busy && state != "ready" { tools.push(p.tool("look", "refresh", "Check for updates", |s, _| s.now("system.look", json!({}), say("Checking for updates")))); }
    if offer { tools.push(Button::word(say(if state == "failed" { "Try again" } else { "Update" })).filled().size(28.0).go(t, "update", |s, _| update(s))); }
    if state == "ready" {
        tools.push(Button::word(say("Restart now")).filled().size(28.0).go(t, "restart", |s, _| {
            s.form = Some(Form::new(say("Restart computer"), say("Open apps will close and the computer will start with the prepared version."), say("Restart"), |s, _| s.now("system.restart", json!({"confirm": true}), say("Restarting computer"))));
        }));
    }
    let mut one = vec![];
    let mut line = field(s, &head, &hint).key("state");
    let done = st["percent"].as_f64();
    if busy && let Some(v) = done { line = line.child(value(t, crate::words::percent(v as f32 / 100.0))); }
    let why = word(&st["error"]);
    let open = s.view("why") == "on";
    if state == "failed" && !why.is_empty() { line = line.child(Button::word(say(if open { "Hide details" } else { "Show details" })).on(open).go(t, "why", move |s, _| s.set("why", if open { "" } else { "on" }))); }
    one.push(line);
    if busy { one.push(wide(gauge(done.map_or(0.35, |v| v as f32 / 100.0), 8.0, t.ink(0.12), t.accent))); }
    if state == "failed" && open { one.push(wide(el().w_full().padding(12.0).radius(12.0).fill(t.ink(0.06)).child(quiet(t, why).wrap()))); }
    let mut all = vec![whole(p.sec_with("versions", "Status", "", tools, one))];

    if !pending.is_empty() {
        all.push(whole(p.sec("news", "What changes", pending.iter().flat_map(|r| [field(s, &fill("NakarOS %1", &[&word(&r["version"])]), &place::day(&word(&r["date"]))), notes(s, r, room)]).collect())));
    }
    let past = all_of(&news["history"]);
    if !past.is_empty() {
        let mut rows = vec![];
        for r in past {
            let v = word(&r["version"]);
            let open = s.view("release") == v;
            let mut line = field(s, &fill("NakarOS %1", &[&v]), &place::day(&word(&r["date"]))).key(format!("release-{v}"));
            if v == have { line = line.child(value(t, said("Installed", "version"))); }
            rows.push(line.child(Button::word(say(if open { "Hide" } else { "See changes" })).on(open).go(t, format!("release-go-{v}"), move |s, _| s.set("release", if open { "" } else { &v }))));
            if open { rows.push(notes(s, r, room)); }
        }
        all.push(whole(p.sec("history", "What each version brought", rows)));
    }
    let gens = p.list("/generations");
    if !gens.is_empty() {
        let mut tools = vec![];
        if !busy && gens.len() > 3 {
            tools.push(p.tool("gens-clean", "trash", "Clean old", |s, _| {
                s.form = Some(Form::new(say("Clean old versions"), say("Versions older than 30 days will be removed, always keeping the 3 most recent."), say("Clean"), |s, _| s.now("system.clean", json!({}), say("Old version cleanup started"))).danger());
            }));
        }
        let now = p.at("/currentGeneration").clone();
        let mut rows = vec![];
        for g in gens.iter().take(10) {
            let n = g["number"].to_string();
            let id = g["number"].clone();
            let current = g["current"] == true;
            let when = place::moment(g["mtime"].as_f64().unwrap_or(0.0) as i64);
            let kernel = word(&g["kernel"]).rsplit("linux-").next().unwrap_or("").to_owned();
            let what = if kernel.is_empty() { say("Saved system version") } else { fill("Kernel %1", &[&kernel]) };
            let mut r = field(s, &if when.is_empty() { say("Saved version") } else { when }, &format!("{what} · #{n}")).key(format!("gen-{n}"));
            let open = s.view("gen") == n;
            if current { r = r.child(row().h(24.0).px(10.0).center().radius(12.0).fill(t.soft()).child(text(say("Current")).font(font(11.5, 650.0)).color(t.accent_text))); }
            else {
                if !now.is_null() {
                    let (from, to, own) = (id.clone(), now.clone(), n.clone());
                    r = r.child(Button::word(say("Changes")).on(open).go(t, format!("gen-see-{n}"), move |s, _| {
                        s.set("gen", if open { "" } else { &own });
                        if open { return; }
                        s.set_area("diff", Value::Null);
                        s.ask_then("system.diff", json!({"from": from, "to": to}), |s, d| s.set_area("diff", d.clone()));
                    }));
                }
                if !busy {
                    let n = n.clone();
                    r = r.child(p.button(format!("gen-back-{n}"), "Roll back", move |s, _| {
                        let (id, n) = (id.clone(), n.clone());
                        s.form = Some(Form::new(fill("Roll back to version #%1", &[&n]), say("This version will be prepared for the next restart without deleting the current one."), say("Roll back"), move |s, _| s.now("system.back", json!({"generation": id}), fill("Preparing version #%1", &[&n]))));
                    }));
                }
            }
            rows.push(r);
            let d = s.area("diff");
            if open && !d.is_null() {
                let n = |k: &str| all_of(&d[k]).len().to_string();
                rows.push(el().w_full().pl(16.0).child(field(s, &say("Changes from current version"), &fill("%1 added · %2 updated · %3 removed", &[&n("added"), &n("changed"), &n("removed")]))));
            }
        }
        all.push(whole(p.sec_with("saved", "Saved versions", gens.len().to_string(), tools, rows)));
    }
    if p.on("/create/canSwitch", false) {
        let on = p.on("/create/active", false);
        let mut r = field(s, &say("Tools to create themes and programs"), &say("T3 Code, Claude Code, Codex and the programming languages, with the NakarOS guide for agents. They download now and are ready after a restart.")).key("create-row");
        if on { r = r.child(value(t, said("Installed", "tools"))); }
        if !busy { r = r.child(p.button("create-go", if on { "Remove" } else { "Install" }, move |s, _| s.now("system.create", json!({"on": !on}), say(if on { "Removing the tools" } else { "Preparing the tools" })))); }
        all.push(whole(p.sec("create", "For creators", vec![r])));
    }
    all
}

// ---- About ----
pub fn about(s: &App, room: f32) -> Vec<El> {
    let p = Page { s, area: "diagnostic", room };
    let t = &s.theme;
    if p.all().is_null() { return vec![]; }
    let m = p.at("/machine");
    let version = word(&s.area("system")["news"]["current"]);
    let mut one = vec![];
    one.extend(p.told_if("Computer name", &word(&m["hostname"])));
    one.push(p.told("System", if version.is_empty() { "NakarOS".into() } else { fill("NakarOS %1", &[&version]) }));
    one.extend(p.told_if("Kernel", &word(&m["kernel"])));
    one.extend(p.told_if("Processor", &word(&m["cpu"])));
    one.extend(p.told_if("Graphics", &all_of(&m["gpus"]).iter().map(word).collect::<Vec<_>>().join(", ")));
    if let Some(mb) = m["ramMb"].as_f64() { one.push(p.told("Memory", fill("%1 GB", &[&place::number(mb / 1024.0, 1)]))); }
    if p.on("/hostnameManaged", false) { one.push(p.note("Fixed system hostname", "Set in system configuration")); } else {
        let new = s.typed("host").trim().to_owned();
        let ok = !new.is_empty();
        one.push(row().w_full().px(10.0).py(6.0).gap(8.0).child(el().grow(1.0).min_w(0.0).child(typing(s, "host", &say("Change computer name"), "desktop")))
            .child(p.button("host-save", "Rename", move |s, _| if ok {
                s.typed.remove("host");
                s.ask_then("machine.rename", json!({"hostname": new}), |s, _| { s.done("about", say("Name updated"), ""); s.ask("diagnostic.show", json!({})); });
            }).h(36.0).opacity(if ok { 1.0 } else { 0.45 })));
    }
    let mut two = vec![p.note("Report without personal data", "No username, passwords, or network addresses")];
    for (i, c) in p.list("/checks").iter().enumerate() {
        let (sign, ink) = match c["status"].as_str() { Some("error") => ("close", t.danger), Some("absent") => ("info", t.muted), _ => ("check", t.accent_text) };
        two.push(field(s, c["name"].as_str().unwrap_or(""), c["detail"].as_str().unwrap_or("")).key(format!("check-{i}")).child(icon(sign, 16.0, ink)));
    }
    let copy = p.tool("report", "copy", "Copy report", |s, tx| {
        let r = word(&s.area("diagnostic")["report"]);
        if !r.is_empty() { tx.copy(&r); s.notice(say("Privacy-safe report copied"), false); }
    });
    vec![pair(room, p.sec("machine", "About this computer", one), p.sec_with("diagnostic", "Diagnostics", "", vec![copy], two))]
}

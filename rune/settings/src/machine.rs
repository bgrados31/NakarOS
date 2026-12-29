//! Battery and power, Storage, Date, time and language, Accounts.
use crate::{App, forms::Form, parts::*, place, rows::*, words::{fill, percent, said, say}};
use rune::{Color, El, FileDialogOptions, LineCap, Shape, SurfaceFit, col, el, hex, row, text};
use serde_json::{Value, json};

fn word(v: &Value) -> String { v.as_str().unwrap_or("").to_owned() }
fn num(v: &Value) -> f64 { v.as_f64().unwrap_or(0.0) }

// ---- Battery and power ----
fn minutes(all: &[i64]) -> Choices {
    all.iter().map(|m| (json!(m), match m { 0 => say("Never"), 1 => say("1 minute"), _ => fill("%1 minutes", &[&m.to_string()]) })).collect()
}
/// The charge of the last day.
fn chart(s: &App, points: &[Value], w: f32) -> El {
    let t = &s.theme;
    const H: f32 = 84.0;
    let left = 40.0;
    let w = (w - left).max(80.0);
    let (from, to) = (num(&points[0]["ts"]), num(&points[points.len() - 1]["ts"]));
    let at = |p: &Value| (((num(&p["ts"]) - from) / (to - from).max(1.0)) as f32 * w, H * (1.0 - (num(&p["percent"]) as f32 / 100.0).clamp(0.0, 1.0)));
    let line: String = points.iter().enumerate().map(|(i, p)| { let (x, y) = at(p); format!("{}{x:.1} {y:.1} ", if i == 0 { "M" } else { "L" }) }).collect();
    let area = format!("{line}L{w:.1} {H} L0 {H} z");
    let mut c = el().key("chart").role("img").label(said("Battery", "")).size(w + left, H + 22.0);
    for (i, n) in ["100%", "50%", "0%"].into_iter().enumerate() {
        let y = H * i as f32 / 2.0;
        c = c.child(el().absolute(left, y).size(w, 1.0).fill(t.ink(0.12))).child(quiet(t, n).absolute(0.0, (y - 8.0).max(0.0)));
    }
    c = c.child(el().absolute(left, 0.0).size(w, H).shape(Shape::new().fill_svg(&area, t.accent.alpha(0.18)).stroke_svg(&line, 2.2, LineCap::Round, t.accent).view_box(w, H)));
    c.child(row().absolute(left, H + 4.0).w(w).justify_between().child(quiet(t, "-24 h")).child(quiet(t, "-12 h")).child(quiet(t, say("Now"))))
}
pub fn power(s: &App, room: f32) -> Vec<El> {
    let p = Page { s, area: "power", room };
    let t = &s.theme;
    if p.all().is_null() { return vec![]; }
    let b = p.at("/battery");
    let has = b["present"] == true;
    let level = num(&b["percent"]) as f32 / 100.0;
    let mut one = vec![];
    if has {
        let how = say(match b["status"].as_str() { Some("Charging") => "Charging", Some("Full") => "Fully charged", _ => "On battery" });
        let left = [&b["timeToEmptyMin"], &b["timeToFullMin"]].into_iter().map(num).find(|m| *m > 0.0).unwrap_or(0.0);
        let (pct, n) = (format!("{:.0}", level * 100.0), format!("{:.0}", if left >= 60.0 { left / 60.0 } else { left }));
        let line = if left >= 60.0 { fill("%1% · %2 (about %3 h)", &[&pct, &how, &n]) } else if left > 0.0 { fill("%1% · %2 (%3 min)", &[&pct, &how, &n]) } else { fill("%1% · %2", &[&pct, &how]) };
        let mut r = field(s, &line, "").key("charge");
        if num(&b["watts"]) > 0.0 { r = r.child(value(t, fill("%1 W", &[&place::number(num(&b["watts"]), 1)]))); }
        one.push(r);
        one.push(wide(gauge(level, 10.0, t.ink(0.12), if level <= 0.15 { t.danger } else { t.accent })));
    }
    // Only the ones the computer knows how to do
    let there = p.list("/profiles");
    let all: Choices = of(&[("power-saver", "Power saver"), ("balanced", "Balanced"), ("performance", "High")]).into_iter().filter(|(v, _)| there.is_empty() || there.contains(v)).collect();
    if p.on("/profilePresent", true) { one.push(p.seg("/profile", "Profile", all, json!("balanced"))); }
    else { one.push(p.note("Profile", "Power profiles service is not available")); }
    if has && num(&b["health"]) > 0.0 { one.push(p.told("Battery health", percent(num(&b["health"]) as f32 / 100.0))); }
    if has && num(&b["cycles"]) > 0.0 { one.push(p.told("Charge cycles", b["cycles"].to_string())); }
    if b["chargeLimitPresent"] == true {
        one.push(p.seg_with("/limit", "Charge limit", [60, 80, 90, 100].map(|n| (json!(n), percent(n as f32 / 100.0))).to_vec(), b["chargeLimit"].clone(), |s, v| s.stage("power", "/chargeLimit", v)));
    }
    let points = p.list("/battery/history24h");
    if has && points.len() > 1 { one.push(wide(chart(s, points, p.card() - 34.0))); }

    let mut two = vec![];
    let on_battery = has && s.view("source") == "battery";
    if has { two.push(p.seg_with("/source", "Status", of(&[("ac", "Plugged in"), ("battery", "On battery")]), json!(if on_battery { "battery" } else { "ac" }), |s, v| s.set("source", v.as_str().unwrap_or("")))); }
    let [off, sleep, lid] = if on_battery { ["/battery/screenOffMin", "/battery/suspendMin", "/battery/lidAction"] } else { ["/ac/screenOffMin", "/ac/suspendMin", "/ac/lidAction"] };
    two.push(p.choose(off, "Turn off screen after", minutes(&[0, 3, 5, 10, 15, 30]), json!(0)));
    two.push(p.choose(sleep, "Put computer to sleep after", minutes(&[0, 10, 15, 30, 60]), json!(0)));
    if has { two.push(p.choose(lid, "When closing the lid", of(&[("suspend", "Sleep"), ("lock", "Lock"), ("nothing", "Do nothing")]), json!("suspend"))); }
    two.push(p.choose("/lockMin", "Lock screen after", minutes(&[0, 1, 3, 5, 10, 15, 30]), json!(0)));
    two.push(p.tog("/lockOnSuspend", "Require password on wake", "", true));
    vec![pair(room, p.sec(if has { "battery" } else { "profile" }, if has { "Battery & profile" } else { "Power profile" }, one), p.sec("suspension", "Screen, sleep & lock", two))]
}

// ---- Storage ----
const KINDS: &[(&str, &str, &str)] = &[
    ("documents", "Documents", "#4da3ff"), ("photos", "Pictures", "#f59e0b"), ("videos", "Videos", "#ec4899"), ("music", "Music", "#a855f7"), ("downloads", "Downloads", "#10b981"),
    ("apps", "Programs", "#06b6d4"), ("trash", "Trash", "#ef4444"), ("caches", "Temporary", "#94a3b8"), ("generations", "Previous versions", "#64748b"),
];
pub fn storage(s: &App, room: f32) -> Vec<El> {
    let p = Page { s, area: "space", room };
    let t = &s.theme;
    let going = s.measuring != 0;
    // While it adds up, the pieces that are already known; the disk itself is known since Home
    let kinds = if going || p.all().is_null() { s.area("pieces").as_array() } else { p.at("/categories").as_array() }.map_or(&[][..], Vec::as_slice);
    let disks = [p.list("/disks"), s.area("startup")["machine"]["disks"].as_array().map_or(&[], Vec::as_slice)].into_iter().find(|l| !l.is_empty()).unwrap_or(&[]);
    let disk = disks.iter().find(|d| d["mount"] == "/").or(disks.first()).cloned().unwrap_or_default();
    let (total, free) = (num(&disk["total"]), num(&disk["free"]));
    let sure = s.sure();
    let known: Vec<(String, Color, f64)> = KINDS.iter().filter_map(|(id, name, tone)| {
        let b = num(&kinds.iter().find(|k| k["key"] == *id)?["bytes"]);
        (b > 0.0).then(|| (say(name), hex(tone).unwrap_or(t.accent), b))
    }).collect();
    let rest = (total - free - known.iter().map(|k| k.2).sum::<f64>()).max(0.0);
    let full = room - 34.0;
    let mut bar = row().key("disk").w(full).h(14.0).radius(7.0).fill(t.ink(0.1)).clip_rounded(7.0);
    let mut legend = row().w_full().flex_wrap().gaps(8.0, 16.0);
    let mut part = |tone: Color, bytes: f64, words: String, taken: bool| {
        if taken { bar = std::mem::replace(&mut bar, row()).child(el().h_full().w(((bytes / total.max(1.0)) as f32 * full).max(if bytes > 0.0 { 3.0 } else { 0.0 })).fill(tone)); }
        legend = std::mem::replace(&mut legend, row()).child(row().gap(6.0).center_y().child(el().size(10.0, 10.0).radius(5.0).fill(tone)).child(text(words).font(font(12.5, 520.0)).color(t.text)));
    };
    for (n, c, b) in known { part(c, b, fill("%1 · %2", &[&n, &place::size(b)]), true); }
    if total > 0.0 {
        part(t.ink(0.32), rest, fill("System & other · %1", &[&place::size(rest)]), true);
        part(t.ink(0.14), free, fill("Free · %1", &[&place::size(free)]), false);
    }
    let (sign, name) = if going { ("close", "Cancel") } else { ("refresh", "Analyze") };
    let again = p.tool("measure", sign, name, move |s, _| if going { s.stop_measuring() } else { s.measure() });
    let aside = if total > 0.0 { fill("%1 free of %2", &[&place::size(free), &place::size(total)]) } else { String::new() };
    let mut use_ = vec![wide(bar), wide(legend)];
    if going { use_.push(quiet(t, say("Calculating…")).px(10.0).pb(8.0)); }

    let clean = [("trash", "Trash", "Files moved to Trash"), ("thumbnails", "Thumbnails", "Previews that regenerate automatically"), ("caches", "Temporary files", "Caches without touching your personal files")].map(|(id, name, hint)| {
        field(s, &say(name), &say(hint)).key(format!("clean-{id}")).child(p.button(format!("clean-go-{id}"), "Clean", move |s, _| {
            let title = say(name);
            s.form = Some(Form::new(fill("Clean %1", &[&title.to_lowercase()]), say(hint), say("Clean"), move |s, _| {
                let label = fill("%1 cleared", &[&title]);
                s.ask_then("space.clean", json!({"targets": [id]}), move |s, _| { s.done("storage", label, ""); s.measure(); });
            }).danger());
        }))
    }).to_vec();
    let drives = p.list("/drives");
    let health = if !sure { vec![] } else if drives.is_empty() { vec![p.note("No health data", "Current drives do not report health data")] } else {
        drives.iter().map(|d| {
            let size = place::size(num(&d["size"]));
            let hint = if num(&d["tempC"]) > 0.0 { fill("%1 · %2 °C", &[&size, &d["tempC"].to_string()]) } else { size };
            field(s, &d["model"].as_str().map_or_else(|| say("Storage drive"), str::to_owned), &hint).child(value(t, say(if d["health"] == "good" { "Healthy" } else { "Needs a look" })))
        }).collect()
    };
    vec![whole(p.sec_with("usage", "Disk usage", aside, vec![again], use_)), pair(room, p.sec("cleanup", "Safe cleanup", clean), p.sec("disks", "Drive health", health))]
}

// ---- Date, time and language ----
pub fn datetime(s: &App, room: f32) -> Vec<El> {
    let p = Page { s, area: "datetime", room };
    let t = &s.theme;
    if p.all().is_null() { return vec![]; }
    let here = place::here();
    let (hour, first) = (if here.twelve { "12" } else { "24" }, here.first);
    let twelve = p.at("/use24h").as_bool().map_or(hour == "12", |on| !on);
    let mut one = vec![
        if p.on("/ntpManaged", false) { field(s, &say("Automatic date & time"), &say("Syncs the clock over the internet")).child(value(t, say("Always on"))) }
        else { p.tog("/ntp", "Automatic date & time", "Syncs the clock over the internet", false) },
    ];
    let zones: Vec<String> = p.list("/timezones").iter().map(word).collect();
    let now = p.text("/timezone").to_owned();
    if p.on("/timezoneManaged", false) || zones.is_empty() { one.push(p.told("Time zone", place::zone(&now))); } else {
        let all: Choices = zones.iter().map(|z| {
            let land = z.split('/').next().unwrap_or("");
            (json!(z), if z.contains('/') { format!("{} · {land}", place::zone(z)) } else { z.clone() })
        }).collect();
        one.push(p.choose("/timezone", "Time zone", all, json!(now)));
    }
    one.push(p.seg_with("/use24h", "Clock format", vec![(json!("24"), say("24 h")), (json!("12"), say("12 h"))], json!(if twelve { "12" } else { "24" }), |s, v| s.stage("datetime", "/use24h", json!(v == "24"))));
    one.push(p.seg("/firstDayOfWeek", "First day of week", vec![(json!(1), say("Monday")), (json!(7), say("Sunday")), (json!(6), say("Saturday"))], json!(first)));

    let q = Page { s, area: "language", room };
    let code = q.text("/current").to_owned();
    let mut langs: Choices = q.list("/installed").iter().map(|l| (l.clone(), place::of(l.as_str().unwrap_or("")).name.to_owned())).collect();
    // The same language is there with two spellings of its code: "es_ES.utf8", "es_ES.UTF-8"
    langs.sort_by(|a, b| (&a.1, a.0 != code.as_str()).cmp(&(&b.1, b.0 != code.as_str())));
    langs.dedup_by(|a, b| a.1 == b.1);
    let chosen = place::of(&code);
    let mut two = vec![
        q.choose_with("/current", "System language", langs, json!(if code.is_empty() { Value::Null } else { json!(code) }), |s, v| s.stage("language", "/current", v)),
        q.told("Sample date", chosen.today()),
        q.told("Numbers & currency", chosen.sample),
    ];
    if s.was("language")["current"] != code.as_str() || q.on("/systemManaged", false) { two.push(q.note("When changing language", "Takes effect on next sign-in")); }
    vec![pair(room, p.sec("clock", "Date & time", one), q.sec("language", "Language & region", two))]
}

// ---- Accounts ----
fn password(s: &mut App) {
    s.form = Some(Form::new(say("Change password"), say("Your current password is verified by the system and never stored in plain text."), say("Change"), |s, _| {
        let Some(f) = &s.form else { return };
        if f.get(1) != f.get(2) {
            if let Some(f) = &mut s.form { f.busy = false; f.error = say("New passwords do not match."); }
            return;
        }
        s.fill_in("account.password", json!({"current": f.get(0), "new": f.get(1)}), say("Password updated"));
    }).secret(say("Current password")).secret(say("New password (at least 4 characters)")).secret(say("Repeat new password"))
        .when(|f| !f.get(0).is_empty() && f.get(1).chars().count() >= 4 && !f.get(2).is_empty()));
}
fn person(s: &mut App) {
    s.form = Some(Form::new(say("Add person to computer"), say("Create a new user account via the system accounts service."), say("Create"), |s, _| {
        let Some(f) = &s.form else { return };
        if f.get(2) != f.get(3) {
            if let Some(f) = &mut s.form { f.busy = false; f.error = say("New passwords do not match."); }
            return;
        }
        let user = f.get(0).trim();
        let name = Some(f.get(1).trim()).filter(|n| !n.is_empty()).unwrap_or(user);
        s.fill_in("account.user_create", json!({"user": user, "name": name, "password": f.get(2), "admin": f.checks[0].1}), say("Account created"));
    }).entry(say("Username (lowercase, no spaces)"), "").entry(say("Display name"), "").secret(say("Password (at least 4 characters)")).secret(say("Repeat the password")).check(say("Administrator account"))
        .when(|f| !f.get(0).trim().is_empty() && f.get(2).chars().count() >= 4 && !f.get(3).is_empty()));
}
pub fn account(s: &App, room: f32) -> Vec<El> {
    let p = Page { s, area: "account", room };
    let t = &s.theme;
    if p.all().is_null() { return vec![]; }
    let (user, admin) = (p.text("/user").to_owned(), p.on("/admin", false));
    let name = Some(p.text("/name")).filter(|n| !n.is_empty()).unwrap_or(&user).to_owned();
    let mut face = el().size(56.0, 56.0).radius(28.0).center().fill(t.soft()).a11y_hidden();
    face = match s.pictures.file(p.text("/avatar"), 56.0, 56.0) {
        Some(px) => face.pixels_fit(&px, SurfaceFit::Fill),
        None => face.child(text(name.chars().next().unwrap_or('N').to_uppercase().to_string()).font(title_font(s, 22.0)).color(t.accent_text)),
    };
    let kind = say(if admin { "Administrator" } else { "Standard account" });
    let me = row().key("me").w_full().px(10.0).py(8.0).gap(12.0).center_y().child(face)
        .child(col().grow(1.0).min_w(0.0).shrink().gap(2.0).child(text(name.clone()).font(font(15.0, 640.0)).color(t.text).truncate()).child(quiet(t, format!("@{user} · {kind}")).truncate()))
        .child(Button { sign: "image", ..Button::word(say("Change photo")) }.size(36.0).go(t, "photo", |_, tx| {
            let kinds = vec![(say("Images"), ["png", "jpg", "jpeg", "webp"].map(String::from).to_vec())];
            tx.open_file(FileDialogOptions { title: say("Choose profile photo"), filters: kinds, ..Default::default() }, |s: &mut App, got, _| if let Ok(Some(f)) = got { s.now("account.apply", json!({"avatar": f}), say("Profile photo updated")); });
        }));
    let new = s.typed("name").trim().to_owned();
    let ok = !new.is_empty() && new != name;
    let rename = row().w_full().px(10.0).pb(8.0).gap(8.0).child(el().grow(1.0).min_w(0.0).child(typing(s, "name", &say("Display name"), "people")))
        .child(p.button("name-save", "Save", move |s, _| if ok { s.typed.remove("name"); s.now("account.apply", json!({"name": new}), say("Name updated")); }).h(36.0).opacity(if ok { 1.0 } else { 0.45 }));
    let mut one = vec![me, rename];
    let managed = p.on("/passwordManaged", false);
    let mut pw = field(s, &say("Password"), &say(if managed { "Managed by system configuration" } else { "Protects your session and administrator actions" })).key("password");
    if !managed { pw = pw.child(p.button("password-go", "Change password", |s, _| password(s))); }
    one.push(pw);
    one.push(field(s, &say("Screen lock"), &say("Timeout and password on wake")).key("to-lock").child(p.button("to-lock-go", "Configure", |s, tx| { s.show("power", "suspension"); s.reveal(tx); })));
    one.push(field(s, &say("At startup"), &say("Apps that launch when you sign in")).key("to-start").child(p.button("to-start-go", "Configure", |s, tx| { s.show("apps", "start"); s.reveal(tx); })));

    let users = p.list("/users");
    let mut two = vec![];
    if !users.iter().any(|u| u["user"] != user.as_str()) { two.push(p.note("Only your account exists", "You can add accounts for other people")); }
    for u in users {
        let id = word(&u["user"]);
        let mut r = field(s, u["name"].as_str().filter(|n| !n.is_empty()).unwrap_or(&id), &say(if u["admin"] == true { "Administrator" } else { "Standard" })).key(format!("user-{id}"));
        if id != user {
            let uid = u["uid"].clone();
            r = r.child(p.bin(format!("user-bin-{id}"), "Delete account", move |s, _| {
                let uid = uid.clone();
                s.form = Some(Form::new(fill("Delete account “%1”", &[&id]), say("Requires administrator confirmation."), say("Delete"), move |s, _| s.now("account.user_remove", json!({"uid": uid, "confirm": true}), say("Account deleted"))).danger());
            }));
        }
        two.push(r);
    }
    let mut all = vec![pair(room, p.sec("profile", "Your account", one), p.sec_with("people", "Other people on this computer", "", vec![p.tool("user-add", "plus", "Add", |s, _| person(s))], two))];
    let f = p.at("/fingerprint");
    if f["present"] == true {
        let n = f["enrolled"].as_array().map_or(0, Vec::len);
        all.push(whole(p.sec("fingerprint", "Fingerprint", vec![field(s, &say("Fingerprint"), &if n == 0 { said("None", "fingers") } else { n.to_string() }).child(p.button("fingers", "Open", |_, _| crate::pages::usual("account:fingerprint")))])));
    } else if let Some(who) = f["deaf"].as_str() {
        all.push(whole(p.sec("fingerprint", "Fingerprint", vec![field(s, &say("Your reader does not work on Linux yet"), &fill("Its maker has not published how to use it: %1", &[who]))])));
    }
    all
}

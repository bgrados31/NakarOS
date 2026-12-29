//! The window: the side with every page, the bar on top, and the pages.
use crate::{
    App, Pick, changes,
    parts::*,
    search,
    words::{fill, said, say},
};
use rune::{
    Color, Cx, El, Key, KeyEvent, ResizeEdge, ScrollSpec, SurfaceFit, TextEdit, Transition, Tx, col, el, row, text, text_input,
};
use serde_json::{Value, json};

pub struct Page { pub id: &'static str, pub name: &'static str, pub icon: &'static str, group: u8 }
const fn p(id: &'static str, name: &'static str, icon: &'static str, group: u8) -> Page { Page { id, name, icon, group } }
pub const PAGES: &[Page] = &[
    p("startup", "Home", "home", 0),
    p("network", "Network & internet", "wifi", 1), p("bluetooth", "Bluetooth", "bluetooth", 1),
    p("screens", "Displays", "desktop", 2), p("sound", "Sound", "speaker", 2),
    p("themes", "Themes and widgets", "grid", 3), p("mascot", "Mascot", "heart", 3), p("appearance", "Appearance", "palette", 3),
    p("desktop", "Desktop & bar", "sliders", 3), p("windows", "Windows & desktops", "window", 3), p("notifications", "Notifications", "bell", 3),
    p("input", "Mouse, touchpad & keyboard", "keyboard", 4), p("shortcuts", "Keyboard shortcuts", "bolt", 4), p("apps", "Applications", "folder", 4), p("printers", "Printers", "printer", 4),
    p("power", "Battery & power", "battery", 5), p("storage", "Storage", "drive", 5), p("datetime", "Date, time & language", "clock", 5), p("account", "Accounts", "people", 5),
    p("privacy", "Privacy", "lock", 6), p("accessibility", "Accessibility", "eye", 6), p("system", "Updates", "refresh", 6), p("about", "About & diagnostics", "info", 6),
];
const SIDE: f32 = 240.0;
/// Pages that are not put back as they came: they have things of the person, not settings.
const KEPT: &[&str] = &["startup", "themes", "storage", "printers", "account", "system", "about"];

pub fn list(v: &Value) -> &[Value] { v.as_array().map_or(&[], Vec::as_slice) }
pub fn num(v: &Value) -> f32 { v.as_f64().unwrap_or(0.0) as f32 }
pub fn word(v: &Value) -> String { v.as_str().unwrap_or("").to_owned() }
fn cents(v: f32) -> f64 { (v as f64 * 100.0).round() / 100.0 }

pub fn view(s: &App, cx: &mut Cx<App>) -> El {
    let t = &s.theme;
    let (w, h) = cx.window_size();
    let wide = w >= 820.0;
    let room = w - 2.0 * RIM - if wide { SIDE + RIM } else { 0.0 };
    let page = match s.page {
        "startup" => home(s, room),
        "sound" => sound(s, room),
        "screens" => screens(s, room),
        "input" => crate::devices::input(s, room),
        "shortcuts" => crate::devices::shortcuts(s, room),
        "apps" => crate::devices::apps(s, room),
        "printers" => crate::devices::printers(s, room),
        "power" => crate::machine::power(s, room),
        "storage" => crate::machine::storage(s, room),
        "datetime" => crate::machine::datetime(s, room),
        "account" => crate::machine::account(s, room),
        "privacy" => crate::guard::privacy(s, room),
        "accessibility" => crate::guard::accessibility(s, room),
        "system" => crate::guard::system(s, room),
        "about" => crate::guard::about(s, room),
        "themes" => crate::themes::view(s, room),
        "network" => crate::conn::network(s, room),
        "bluetooth" => crate::conn::bluetooth(s, room),
        "appearance" => crate::look::appearance(s, room),
        "desktop" => crate::look::desktop(s, room),
        "windows" => crate::look::windows(s, room),
        "notifications" => crate::look::notifications(s, room),
        other => elsewhere(s, other),
    };
    let bar = s.unsaved(s.page) > 0;
    let main = col().key("main").grow(1.0).min_w(0.0).h_full().child(top(s, cx.is_maximized(), wide)).child(
        el().key("scroll").w_full().grow(1.0).min_h(0.0).scroll(ScrollSpec::default()).child(
            col().key(format!("page-{}", s.page)).w_full().gap(GUTTER).pb(if bar { 48.0 + 2.0 * RIM } else { RIM }).children(page)));
    let mut body = row().key("body").w_full().h_full().px(RIM).gap(RIM);
    if wide { body = body.child(side(s, h)); }
    let mut root = el().key("window").w_full().h_full().fill(t.nav)
        .child(el().key("nacre").pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).pixels_fit(&t.nacre, SurfaceFit::Stretch))
        .child(body.child(main));
    let left = if wide { SIDE + 2.0 * RIM } else { RIM };
    let float = |key: &str| row().key(key.to_owned()).pin(Some(left), None, Some(RIM), Some(RIM)).justify_center();
    if bar {
        let n = s.unsaved(s.page);
        root = root.child(float("save-place").child(glass(t, 26.0, 0.8).key("save").transition(Transition::offset(0.0, 14.0)).child(
            row().h(52.0).px(8.0).gap(4.0).center_y()
                .child(el().px(12.0).child(text(changes(n)).font(font(13.0, 600.0)).color(t.text)))
                .child(Button::word(say("Discard")).plain().size(36.0).go(t, "discard", |s, _| s.discard()))
                .child(Button::word(say("Save changes")).filled().size(36.0).go(t, "save-now", |s, tx| s.save(false, tx)).opacity(if s.saving.is_some() { 0.45 } else { 1.0 })))));
    } else if let Some((what, bad)) = &s.toast {
        root = root.child(float("toast-place").child(glass(t, 22.0, 0.9).key("toast").role("status").label(what.clone()).transition(Transition::offset(0.0, 14.0)).child(
            row().h(44.0).px(18.0).center_y().child(text(what.clone()).font(font(13.0, 600.0)).color(if *bad { t.danger } else { t.text })))));
    }
    if let Some(f) = crate::forms::view(s) { root = root.child(f); }
    if let Some(l) = choices(s) { root = root.child(l); }
    edges(root)
}

/// Without a frame of the system, the window is made bigger from its own edges.
fn edges(root: El) -> El {
    const E: f32 = 5.0;
    const C: f32 = 12.0;
    let z = Some(0.0);
    let (c, e) = (Some(C), |k: &str| el().key(k.to_owned()));
    root.child(e("n").pin(c, z, c, None).h(E).window_resize(ResizeEdge::North)).child(e("s").pin(c, None, c, z).h(E).window_resize(ResizeEdge::South))
        .child(e("w").pin(z, c, None, c).w(E).window_resize(ResizeEdge::West)).child(e("e").pin(None, c, z, c).w(E).window_resize(ResizeEdge::East))
        .child(e("nw").pin(z, z, None, None).size(C, C).window_resize(ResizeEdge::NorthWest)).child(e("ne").pin(None, z, z, None).size(C, C).window_resize(ResizeEdge::NorthEast))
        .child(e("sw").pin(z, None, None, z).size(C, C).window_resize(ResizeEdge::SouthWest)).child(e("se").pin(None, None, z, z).size(C, C).window_resize(ResizeEdge::SouthEast))
}

// ---- the side ----
fn open_hit(s: &mut App, i: usize, tx: &mut Tx) {
    let Some(h) = search::query(s).into_iter().nth(i) else { return };
    s.query = TextEdit::new("");
    s.show(h.page, h.at);
    // If the page is already there, nothing else will come to say so
    s.reveal(tx);
}

fn side(s: &App, h: f32) -> El {
    let t = &s.theme;
    let field = row().key("search-box").w_full().h(36.0).px(12.0).gap(8.0).center_y().radius(18.0).fill(t.ink(0.06))
        .focus_within_ring(2.0, 0.0, t.accent)
        .child(icon("search", 15.0, t.muted))
        .child(text_input(&s.query, font(13.0, 520.0)).key("search").label(say("Search settings…")).single_line().grow(1.0).min_w(0.0)
            .color(t.text).placeholder(say("Search settings…"), t.muted).caret(t.accent, t.accent.alpha(0.25))
            .on_edit(|s: &mut App| &mut s.query)
            .on_input_change(|s: &mut App, _| s.hit = 0)
            .on_submit(|s: &mut App, tx| { open_hit(s, s.hit, tx); tx.blur(); })
            .on_input_key(|s: &mut App, e: &KeyEvent, tx: &mut Tx| {
                let n = search::query(s).len();
                match e.key {
                    Key::Down if n > 0 => s.hit = (s.hit + 1) % n,
                    Key::Up if n > 0 => s.hit = (s.hit + n - 1) % n,
                    Key::Escape => { s.query = TextEdit::new(""); tx.blur(); }
                    _ => return false,
                }
                true
            }));
    let mut all = col().key("pages").w_full().pt(4.0);
    let line = |key: String, on: bool| row().key(key).w_full().h(30.0).px(12.0).gap(12.0).center_y().radius(12.0).focusable(true)
        .fill(if on { t.soft() } else { t.ink(0.0) }).hover(t.ink(0.06)).focus_ring(2.0, -2.0, t.accent);
    let said_in = |w: String, on: bool| text(w).font(font(13.0, if on { 660.0 } else { 520.0 })).color(if on { t.accent_text } else { t.text }).truncate().grow(1.0).min_w(0.0).shrink();
    if s.query.text.trim().is_empty() {
        let mut group = 0;
        for p in PAGES {
            if !s.has(p.id) { continue; }
            // Groups are told apart by space alone
            if p.group != group { group = p.group; all = all.child(el().h(8.0)); }
            let on = p.id == s.page;
            let id = p.id;
            let mut r = line(format!("go-{id}"), on).role("tab").label(say(p.name)).a11y_selected(on).on_press(move |s: &mut App| s.go(id))
                .child(icon(p.icon, 17.0, if on { t.accent_text } else { t.muted })).child(said_in(say(p.name), on).a11y_hidden());
            if s.unsaved(id) > 0 { r = r.child(el().size(6.0, 6.0).radius(3.0).fill(t.accent)); }
            all = all.child(r);
        }
    } else {
        let hits = search::query(s);
        if hits.is_empty() { all = all.child(el().padding(12.0).child(quiet(t, fill("No results for “%1”", &[s.query.text.trim()])).wrap())); }
        for (i, search::Hit { page, name, .. }) in hits.into_iter().enumerate() {
            let on = i == s.hit;
            let of = PAGES.iter().find(|p| p.id == page).unwrap();
            all = all.child(line(format!("hit-{i}"), on).h(46.0).role("option").label(name.clone()).on_press(move |s: &mut App, tx: &mut Tx| open_hit(s, i, tx))
                .child(icon(of.icon, 17.0, if on { t.accent_text } else { t.muted }))
                .child({
                    // The page itself needs no line saying where it is
                    let whole_page = name == say(of.name);
                    let c = col().grow(1.0).min_w(0.0).shrink().child(row().w_full().child(said_in(name, on)));
                    if whole_page { c } else { c.child(quiet(t, say(of.name)).truncate()) }
                }));
        }
    }
    col().key("side-place").w(SIDE).h_full().py(RIM).child(
        glass(t, 26.0, 0.62).key("side").w_full().h(h - 2.0 * RIM).child(
            col().w_full().h_full().padding(8.0).child(field)
                .child(el().key("side-scroll").w_full().grow(1.0).min_h(0.0).scroll(ScrollSpec::default()).child(all))))
}

// ---- the bar on top ----
fn top(s: &App, max: bool, wide: bool) -> El {
    let t = &s.theme;
    let page = PAGES.iter().find(|p| p.id == s.page).unwrap();
    let mut r = row().key("top").w_full().h(44.0 + 2.0 * RIM).gap(4.0).center_y().window_drag();
    if !wide {
        r = r.child(Button::sign("grid", say("Sections")).go(t, "sections", |s, _| {
            s.pick = Some(Pick { from: "sections".into(), all: PAGES.iter().map(|p| (say(p.name), p.id == s.page)).collect(), act: Box::new(|s, i| s.go(PAGES[i].id)) });
        }));
    }
    if !s.past.is_empty() { r = r.child(Button::sign("back", say("Back")).go(t, "back", |s, _| s.back())); }
    r = r.child(text(say(page.name)).key("title").role("heading").font(title_font(s, 24.0)).color(t.text).truncate().pr(4.0));
    let changed = !list(&s.area(s.page)["modified"]).is_empty();
    r = r.child(el().grow(1.0));
    if s.page != "startup" {
        let on = s.pinned(s.page);
        r = r.child(Button::sign(if on { "star" } else { "starLine" }, say(if on { "Unpin from Home" } else { "Pin to Home" })).on(on).go(t, "pin", |s, _| s.pin()));
    }
    if changed && !KEPT.contains(&s.page) {
        r = r.child(Button { sign: "refresh", ..Button::word(said("Restore", "defaults")) }.size(36.0).go(t, "restore", |s, _| s.restore()));
    }
    r.child(row().key("window-buttons").h(44.0).px(4.0).center_y().radius(22.0).fill(t.glass()).shadow(3.0, 14.0, Color::BLACK.alpha(0.08))
        .child(Button::sign("min", say("Minimize")).go(t, "min", |_, tx| tx.minimize()))
        .child(Button::sign(if max { "unmax" } else { "max" }, say("Maximize")).go(t, "max", |_, tx| tx.toggle_maximized()))
        .child(Button::sign("close", say("Close")).go(t, "close", |s, tx| if s.leave() { tx.quit() })))
}

// ---- Home ----
fn home(s: &App, room: f32) -> Vec<El> {
    let t = &s.theme;
    let st = s.area("startup");
    if st.is_null() { return vec![]; }
    let m = &st["machine"];
    let mut out = vec![];
    // What needs something from the person goes first; when nothing does, it is not there
    let alerts: Vec<El> = list(&st["alerts"]).iter().enumerate().map(|(i, a)| {
        let bad = a["level"] == "danger";
        field(s, a["title"].as_str().unwrap_or(""), a["detail"].as_str().unwrap_or("")).key(format!("alert-{i}")).child(icon("info", 18.0, if bad { t.danger } else { t.accent_text }))
    }).collect();
    if !alerts.is_empty() { out.push(whole(section(s, &say("Needs attention"), String::new(), alerts))); }

    let plate = |key: &str| col().key(key.to_owned()).padding(16.0).radius(20.0).fill(t.glass()).border(1.0, t.ink(0.07));
    let badge = |sign: &str| el().size(36.0, 36.0).center().radius(12.0).fill(t.soft()).child(icon(sign, 19.0, t.accent_text));
    let cpu = word(&m["cpu"]);
    let ram = fill("%1 GB memory", &[&format!("{:.0}", num(&m["ramMb"]) / 1024.0)]);
    out.push(plate("computer").w_full().child(row().w_full().gap(12.0).center_y().child(badge("desktop"))
        .child(col().grow(1.0).min_w(0.0).shrink().gap(2.0)
            .child(text(word(&m["hostname"])).font(title_font(s, 20.0)).color(t.text).truncate())
            .child(quiet(t, [word(&m["os"]), cpu, ram].join(" · ")).truncate()))));

    // What is changed most, at hand
    let wide = room >= 640.0;
    let bar = if wide { (room - GUTTER) / 2.0 } else { room } - 34.0;
    let big = |key: &'static str, sign: &'static str, name: String, v: f32, page: &'static str, done: fn(&mut App, f32)| {
        let at = s.held(key).unwrap_or(v);
        plate(&format!("{key}-plate")).grow(1.0).flex_basis(0.0).min_w(0.0).gap(12.0)
            .child(row().w_full().gap(12.0).center_y().child(badge(sign))
                .child(text(name.clone()).font(font(14.0, 620.0)).color(t.text).truncate().grow(1.0).min_w(0.0).shrink())
                .child(percent_of(t, at))
                .child(Button::sign("forward", say("Open")).size(28.0).go(t, format!("{key}-more"), move |s, _| s.go(page))))
            .child(Slider::new(key, name, v, bar).go(s, done))
    };
    let snd = &st["sound"];
    let a = big("home-volume", if snd["muted"] == true { "mute" } else { "speaker" }, word(&snd["outputName"]), num(&snd["volume"]), "sound", |s, v| {
        let id = list(&s.area("sound")["outputs"]).iter().find(|o| o["default"] == true).map(|o| o["id"].clone());
        let mut what = json!({"volume": cents(v)});
        if let Some(id) = id { what["id"] = id; }
        s.sound("output", what, "Volume");
    });
    let mut quick = vec![a];
    if st["brightness"]["present"] == true {
        quick.push(big("home-light", "sun", say("Brightness"), num(&st["brightness"]["percent"]) / 100.0, "screens", |s, v| bright(s, v)));
    }
    out.push(if wide { row().w_full().gap(GUTTER).children(quick) } else { col().w_full().gap(GUTTER).children(quick.into_iter().map(whole)) });

    let net = &st["network"];
    let disk = list(&m["disks"]).iter().find(|d| d["mount"] == "/").cloned().unwrap_or_default();
    let used = num(&disk["used"]) / num(&disk["total"]).max(1.0);
    let online = if net["connected"] == true { net["name"].as_str().map_or_else(|| said("Connected", "device"), str::to_owned) } else { say("Not connected") };
    let mut tiles: Vec<(&'static str, String, String, Option<f32>)> = vec![("network", say("Network"), online, None)];
    if st["bluetooth"]["present"] == true {
        tiles.push(("bluetooth", say("Bluetooth"), if st["bluetooth"]["powered"] == true { say("Enabled") } else { say("Disabled") }, None));
    }
    let bat = &st["power"]["battery"];
    if bat["present"] == true { tiles.push(("power", say("Battery"), crate::words::percent(num(&bat["percent"]) / 100.0), Some(num(&bat["percent"]) / 100.0))); }
    tiles.push(("storage", say("Storage"), fill("%1 free", &[&crate::place::size(disk["free"].as_f64().unwrap_or(0.0))]), Some(used)));
    tiles.push(("appearance", say("Wallpaper & theme"), say(if t.dark { "Dark mode" } else { "Light mode" }), None));
    // Until the system has answered, nothing is claimed
    let sys = s.area("system");
    let due = list(&sys["flatpakUpdates"]).len() + (sys["systemUpdate"] == true) as usize;
    tiles.push(("system", say("Updates"), match due { _ if sys.is_null() => String::new(), 0 => say("Up to date"), 1 => say("1 pending"), n => fill("%1 pending", &[&n.to_string()]) }, None));
    let across = if wide { tiles.len().min(4) } else { 2 };
    let w = (room - GUTTER * (across as f32 - 1.0)) / across as f32;
    let mut grid = row().key("tiles").w_full().flex_wrap().gap(GUTTER);
    for (page, name, what, level) in tiles {
        let sign = PAGES.iter().find(|p| p.id == page).unwrap().icon;
        let mut words = col().grow(1.0).min_w(0.0).shrink().gap(1.0).child(text(name.clone()).font(font(13.5, 620.0)).color(t.text).truncate()).child(quiet(t, what.clone()).truncate().h(16.0));
        if let Some(v) = level {
            let full = w - 36.0 - 12.0 - 34.0;
            words = words.child(el().mt(5.0).size(full, 4.0).radius(2.0).fill(t.ink(0.12)).child(el().size(full * v.clamp(0.0, 1.0), 4.0).radius(2.0)
                .fill(if page == "storage" && v > 0.92 { t.danger } else { t.teal })));
        }
        grid = grid.child(plate(&format!("tile-{page}")).w(w).h(76.0).justify_center().role("button").label(format!("{name}: {what}")).focusable(true)
            .hover(t.panel.alpha(0.95)).focus_ring(2.0, 2.0, t.accent).cursor(rune::Cursor::Pointer).on_press(move |s: &mut App| s.go(page))
            .child(row().w_full().gap(12.0).center_y().child(badge(sign)).child(words)));
    }
    out.push(grid);
    let line = |key: String, name: &str, hint: String, of: &'static Page| field(s, name, &hint).key(key.clone())
        .child(Button::word(say("Open")).go(t, format!("{key}-go"), move |s, _| s.go(of.id)));
    let page = |v: &Value| PAGES.iter().find(|p| *v == p.id);
    let pins: Vec<El> = list(&s.prefs["pinned"]).iter().filter_map(page).map(|p| line(format!("pin-{}", p.id), &say(p.name), String::new(), p)).collect();
    let last: Vec<El> = list(&s.prefs["recent"]).iter().take(4).enumerate().filter_map(|(i, r)| Some(line(format!("recent-{i}"), r["label"].as_str()?, page(&r["page"]).map(|p| say(p.name))?, page(&r["page"])?))).collect();
    let pins = (!pins.is_empty()).then(|| section(s, &say("Pinned"), String::new(), pins));
    let last = (!last.is_empty()).then(|| section(s, &say("Recently changed"), String::new(), last));
    match (pins, last) { (Some(a), Some(b)) => out.push(pair(room, a, b)), (a, b) => out.extend(a.or(b).map(whole)) }
    out
}

// ---- Sound ----
/// A speaker or a microphone: silence it, its volume, and use it.
fn device(s: &App, it: &Value, action: &'static str, most: f32, several: bool, w: f32) -> El {
    let t = &s.theme;
    let id = it["id"].clone();
    let key = format!("{action}-{}", word(&id));
    let (muted, used) = (it["muted"] == true, it["default"] == true);
    let sign = match (muted, action, it["kind"].as_str().unwrap_or("")) {
        (true, ..) => "mute", (_, "input", _) => "mic", (.., "headphones" | "bluetooth") => "headset", (.., "screen") => "desktop", _ => "speaker",
    };
    let name = word(&it["description"]);
    let v = num(&it["volume"]) / most;
    let (a, b, c) = (id.clone(), id.clone(), id);
    let mut r = field(s, &name, "").key(format!("{key}-row"))
        .child(percent_of(t, s.held(&key).unwrap_or(v) * most))
        .child(Button::sign(sign, say(if muted { "Turn on" } else { "Mute" })).size(30.0).on(used && !muted)
            .go(t, format!("{key}-mute"), move |s, _| s.sound(action, json!({"id": a, "muted": !muted}), "Volume")))
        .child(Slider::new(key.clone(), name, v, w).go(s, move |s, v| s.sound(action, json!({"id": b, "volume": cents(v * most)}), "Volume")));
    if several {
        // The one in use keeps the space of the button, so that every slider stays in the same column
        let what = if used { el().key("used").role("img").label(say("Connected")).child(icon("check", 18.0, t.accent_text)) }
            else { Button::word(say("Use")).go(t, format!("{key}-use"), move |s, _| s.sound(action, json!({"id": c, "default": true}), if action == "input" { "Microphone & inputs" } else { "Audio outputs" })) };
        r = r.child(row().w(64.0).justify_end().child(what));
    }
    r
}

fn ports(s: &App, it: &Value, action: &'static str) -> Option<El> {
    let all = list(&it["ports"]);
    if all.len() < 2 { return None; }
    let now = all.iter().find(|p| p["id"] == it["port"]).map(|p| word(&p["name"])).unwrap_or_default();
    let (all, at) = (all.to_vec(), it["port"].clone());
    Some(pick_row(s, &format!("{action}-port"), &say("Connector"), now, move |s, from| {
        let ids: Vec<Value> = all.iter().map(|p| p["id"].clone()).collect();
        s.pick = Some(Pick { from, all: all.iter().map(|p| (word(&p["name"]), p["id"] == at)).collect(),
            act: Box::new(move |s, i| s.sound(action, json!({"port": ids[i]}), "Connector")) });
    }))
}

fn sound(s: &App, room: f32) -> Vec<El> {
    let t = &s.theme;
    let d = s.area("sound");
    let (outs, ins, apps) = (list(&d["outputs"]), list(&d["inputs"]), list(&d["streams"]));
    let used = |l: &[Value]| l.iter().find(|o| o["default"] == true).cloned().unwrap_or_default();
    let (out, mic) = (used(outs), used(ins));
    let most = if d["overAmplify"] == true { 1.5 } else { 1.0 };
    let w = if room >= 860.0 { 130.0 } else { 96.0 };
    let elsewhere = list(&d["elsewhere"]);

    let mut left: Vec<El> = outs.iter().map(|o| device(s, o, "output", most, outs.len() + elsewhere.len() > 1, w)).collect();
    if outs.is_empty() { left.push(field(s, &say("No audio outputs"), "")); }
    // Plugged in, but its card is busy with another one
    left.extend(elsewhere.iter().enumerate().map(|(i, e)| {
        let what = json!({"card": e["card"], "profile": e["profile"], "port": e["port"]});
        field(s, e["description"].as_str().unwrap_or(""), "").key(format!("else-{i}")).child(row().w(64.0).justify_end()
            .child(Button::word(say("Use")).go(t, format!("else-use-{i}"), move |s, _| s.sound("output", what.clone(), "Audio outputs"))))
    }));
    left.extend(ports(s, &out, "output"));
    let mode = |id: &str| say(if id == "calls" { "Calls (with microphone)" } else { "Music (best sound)" });
    if list(&out["modes"]).len() > 1 {
        let (all, at) = (list(&out["modes"]).to_vec(), word(&out["mode"]));
        left.push(pick_row(s, "mode", &say("Headset mode"), mode(&at), move |s, from| {
            let ids: Vec<String> = all.iter().map(|m| word(&m["id"])).collect();
            s.pick = Some(Pick { from, all: ids.iter().map(|m| (mode(m), *m == at)).collect(), act: Box::new(move |s, i| s.sound("output", json!({"mode": ids[i]}), "Headset mode")) });
        }));
    }
    if out["balances"] == true {
        let v = s.held("balance").map_or(num(&out["balance"]), |v| v * 2.0 - 1.0);
        let side = if v.abs() < 0.02 { said("Centered", "balance") } else { fill(if v < 0.0 { "Left %1%" } else { "Right %1%" }, &[&format!("{:.0}", v.abs() * 100.0)]) };
        left.push(field(s, &say("Balance"), "").key("balance-row").child(value(t, side))
            .child(Slider::new("balance", say("Balance"), (num(&out["balance"]) + 1.0) / 2.0, w).center().go(s, |s, v| s.sound("output", json!({"balance": cents(v * 2.0 - 1.0)}), "Balance"))));
    }
    let boost = d["overAmplify"] == true;
    let name = say("Allow volume above 100%");
    left.push(lit(s, "boost", switch(s, "boost", &name, &say("Useful on laptops with quiet speakers"), boost,
        move |s, _| s.sound("options", json!({"overAmplify": !boost}), "Allow volume above 100%"))));
    if !outs.is_empty() {
        let mut r = field(s, &say("Test speakers"), "").key("test-row").gap(6.0);
        for (id, w) in [("left", said("Left", "short")), ("right", said("Right", "short")), ("both", say("Both"))] {
            r = r.child(Button::word(w).go(t, format!("test-{id}"), move |s, _| { s.ask("sound.test_speaker", json!({"channel": id})); }));
        }
        left.push(lit(s, "test", r));
    }

    let mut right: Vec<El> = ins.iter().map(|o| device(s, o, "input", 1.0, ins.len() > 1, w)).collect();
    if ins.is_empty() { right.push(field(s, &say("No microphones detected"), "")); }
    right.extend(ports(s, &mic, "input"));
    if !ins.is_empty() {
        let on = s.listen != 0;
        let hint = if !on { "Nothing is recorded: you only see how loud you are" } else if mic["muted"] == true { "The microphone is muted" }
            else if s.level > 88.0 { "Too loud: lower it a little" } else if s.level > 35.0 { "You can be heard" } else { "Say something" };
        let b = Button::word(say(if on { "Stop" } else { "Test" }));
        right.push(field(s, &say("Voice test"), &say(hint)).key("voice").child(if on { b.filled() } else { b }.go(t, "voice-go", |s, _| {
            if s.listen != 0 { s.hush() } else { s.listen = s.ask("sound.listen", json!({})) }
        })));
        if on {
            let full = (if room >= 640.0 { (room - GUTTER) / 2.0 } else { room }) - 34.0;
            right.push(el().key("level").mx(10.0).mb(8.0).size(full, 8.0).radius(4.0).fill(t.ink(0.12)).child(
                el().key("heard").size(full * (s.level / 100.0).clamp(0.0, 1.0), 8.0).radius(4.0).fill(if s.level > 88.0 { t.danger } else { t.teal }).motion(rune::tok::motion::SNAPPY)));
        }
    }
    right.extend(list(&d["listening"]).iter().enumerate().map(|(i, a)|
        field(s, a["name"].as_str().unwrap_or(""), &say("Listening to the microphone now")).key(format!("listening-{i}")).child(icon("mic", 17.0, t.teal))));

    let mix: Vec<El> = apps.iter().map(|a| {
        let key = format!("app-{}", word(&a["id"]));
        let name = a["app"].as_str().or(a["name"].as_str()).unwrap_or("").to_owned();
        let muted = a["muted"] == true;
        let v = num(&a["volume"]);
        let (i, j, k) = (a["id"].clone(), a["id"].clone(), a["id"].clone());
        let mut r = field(s, &name, if a["app"].is_string() { a["name"].as_str().unwrap_or("") } else { "" }).key(format!("{key}-row"))
            .child(percent_of(t, s.held(&key).unwrap_or(v)))
            // One drawing for each row: what it is and the button to silence it are the same thing
            .child(Button::sign(if muted { "mute" } else { "speaker" }, say(if muted { "Turn on" } else { "Mute" })).size(30.0)
                .go(t, format!("{key}-mute"), move |s, _| s.sound("app", json!({"id": i, "muted": !muted}), "Volume by app")))
            .child(Slider::new(key.clone(), name, v, if room >= 760.0 { 220.0 } else { 96.0 }).go(s, move |s, v| s.sound("app", json!({"id": j, "volume": cents(v)}), "Volume by app")));
        if outs.len() > 1 && room >= 560.0 {
            let now = outs.iter().find(|o| o["id"] == a["output"]).map(|o| word(&o["description"])).unwrap_or_default();
            let (names, ids): (Vec<String>, Vec<Value>) = outs.iter().map(|o| (word(&o["description"]), o["id"].clone())).unzip();
            let (own, at) = (format!("{key}-where"), a["output"].clone());
            let from = own.clone();
            r = r.child(row().key(own).w(210.0).h(30.0).px(13.0).gap(4.0).center_y().justify_between().radius(15.0).fill(t.ink(0.07)).hover(t.ink(0.1))
                .role("button").label(format!("{}: {now}", say("Where it plays"))).focusable(true).focus_ring(2.0, 2.0, t.accent).cursor(rune::Cursor::Pointer)
                .on_press(move |s: &mut App| {
                    let (k, ids2) = (k.clone(), ids.clone());
                    s.pick = Some(Pick { from: from.clone(), all: names.iter().cloned().zip(ids.iter().map(|i| *i == at)).collect(),
                        act: Box::new(move |s, i| s.sound("app", json!({"id": k, "output": ids2[i]}), "Where it plays")) });
                })
                .child(text(now).font(font(13.0, 580.0)).color(t.text).truncate().min_w(0.0).shrink().a11y_hidden()).child(icon("down", 14.0, t.muted)));
        }
        r
    }).collect();
    let mix = if mix.is_empty() { vec![field(s, &say("Nothing is playing"), &say("Each app shows up here when it makes a sound, with its own volume and device"))] } else { mix };
    vec![
        pair(room, section_with(s, "outputs", &say("Audio outputs"), String::new(), vec![], left), section_with(s, "inputs", &say("Microphone & inputs"), String::new(), vec![], right)),
        whole(section_with(s, "apps", &say("Volume by app"), String::new(), vec![], mix)),
    ]
}

// ---- Displays ----
fn bright(s: &mut App, v: f32) {
    s.ask("screens.brightness", json!({"percent": (v * 100.0).round().max(5.0) as i32}));
    s.noted("screens", say("Brightness"));
}
pub fn monitor_name(o: &Value) -> String {
    let n = o["name"].as_str().unwrap_or("");
    if ["eDP", "LVDS", "DSI"].iter().any(|p| n.starts_with(p)) { return say("Built-in display"); }
    let brand = format!("{} {}", word(&o["brand"]), word(&o["model"])).trim().to_owned();
    if brand.is_empty() { say("External display") } else { brand }
}
pub fn mode_name(m: &Value) -> String { fill("%1×%2 · %3 Hz", &[&m["w"].to_string(), &m["h"].to_string(), &format!("{:.0}", num(&m["hz"]))]) }
pub fn mode_of(o: &Value) -> Value { list(&o["modes"]).iter().find(|m| m["id"] == o["currentModeId"]).cloned().unwrap_or_default() }
fn kelvin(v: f32) -> i32 { ((6000.0 - v * 3500.0) / 100.0).round() as i32 * 100 }

fn screens(s: &App, room: f32) -> Vec<El> {
    let t = &s.theme;
    let d = s.area("screens");
    if d.is_null() { return vec![]; }
    let outs = list(s.outputs());
    let mut all = vec![];
    if s.guard > 0 {
        all.push(row().key("guard").role("alert").w_full().min_h(56.0).px(16.0).gap(8.0).center_y().radius(20.0).fill(t.soft()).border(1.0, t.accent)
            .child(text(fill("Do the displays look good? Reverting in %1 s.", &[&s.guard.to_string()])).font(font(13.0, 600.0)).color(t.text).grow(1.0))
            .child(Button::word(say("Revert")).size(36.0).go(t, "revert", |s, _| { s.ask("screens.undo", json!({})); }))
            .child(Button::word(say("Keep")).filled().size(36.0).go(t, "keep", |s, _| { s.ask("screens.confirm", json!({})); })));
    }

    // With only one there is nothing to arrange
    if outs.len() > 1 { all.push(crate::desk::desk(s, room)); }

    let mut one = vec![];
    let o = outs.iter().find(|o| o["name"] == s.monitor()).cloned().unwrap_or_default();
    if !o.is_null() {
        let flag = |what: &'static str, name: String, hint: String| {
            let on = o[what] == true;
            switch(s, what, &name, &hint, on, move |s, _| s.output_to(what, json!(what == "primary" || !on)))
        };
        if outs.len() > 1 {
            one.push(flag("enabled", say("Display enabled"), String::new()));
            one.push(lit(s, "primary", flag("primary", say("Primary display"), say("Shows the top bar and dock"))));
        }
        // The largest first, and each one once: some differ only in what nobody sees
        let now = mode_name(&mode_of(&o));
        let mut modes: Vec<Value> = list(&o["modes"]).iter().filter(|m| m["id"] == o["currentModeId"] || mode_name(m) != now).cloned().collect();
        modes.sort_by(|a, b| (num(&b["w"]) * num(&b["h"]), num(&b["hz"])).partial_cmp(&(num(&a["w"]) * num(&a["h"]), num(&a["hz"]))).unwrap_or(std::cmp::Ordering::Equal));
        modes.dedup_by(|a, b| mode_name(a) == mode_name(b));
        let at = o["currentModeId"].clone();
        one.push(lit(s, "mode", pick_row(s, "mode", &say("Resolution & refresh rate"), mode_name(&mode_of(&o)), move |s, from| {
            let ids: Vec<Value> = modes.iter().map(|m| m["id"].clone()).collect();
            s.pick = Some(Pick { from, all: modes.iter().map(|m| (if m["preferred"] == true { fill("%1 (recommended)", &[&mode_name(m)]) } else { mode_name(m) }, m["id"] == at)).collect(),
                act: Box::new(move |s, i| s.output_to("currentModeId", ids[i].clone())) });
        })));
        let pad = |r: El| r.min_h(52.0);
        let now = (num(&o["scale"]) * 100.0).round() as i32;
        let mut scales = vec![100, 125, 150, 175, 200, 225, 250, 300];
        if !scales.contains(&now) { scales.push(now); scales.sort_unstable(); }
        let say_it = |n: i32| crate::words::percent(n as f32 / 100.0);
        one.push(lit(s, "scale", pick_row(s, "scale", &say("Scale"), say_it(now), move |s, from| {
            let of = scales.clone();
            s.pick = Some(Pick { from, all: scales.iter().map(|n| (say_it(*n), *n == now)).collect(), act: Box::new(move |s, i| s.output_to("scale", json!(f64::from(of[i]) / 100.0))) });
        })));
        one.push(lit(s, "rotation", pad(field(s, &say("Rotation"), "")).key("rotation-row").child(segments(t, "rotation", &format!("{}", num(&o["rotation"]) as i32),
            ["0", "90", "180", "270"].map(|n| (n.to_owned(), format!("{n}°"))).to_vec(), |s, v| s.output_to("rotation", json!(v.parse::<i64>().unwrap_or(0)))))));
    }

    let mut light = vec![];
    let w = if room >= 860.0 { 180.0 } else { 110.0 };
    if d["brightness"]["present"] == true {
        let v = num(&d["brightness"]["percent"]) / 100.0;
        light.push(lit(s, "brightness", field(s, &say("Brightness"), "").key("light-row").child(percent_of(t, s.held("light").unwrap_or(v))).child(Slider::new("light", say("Brightness"), v, w).go(s, bright))));
    }
    let on = s.area("screens")["nightlight"]["on"] == true;
    let name = say("Night light");
    light.push(lit(s, "night", switch(s, "night", &name, &say("Warmer tone to ease eye strain"), on, move |s, _| s.stage("screens", "/nightlight/on", json!(!on)))));
    if on {
        let now = num(&d["nightlight"]["temperature"]).max(2500.0);
        let v = ((6000.0 - now) / 3500.0).clamp(0.0, 1.0);
        let k = s.held("warmth").map_or(now as i32, kelvin);
        let tone = say(if k >= 5000 { "Soft" } else if k >= 3700 { "Warm" } else { "Very warm" });
        // To the right, warmer. The whole screen shows it while it moves, and until it is saved or discarded
        light.push(field(s, &say("Warmth"), "").key("warmth-row").child(value(t, tone)).child(Slider::new("warmth", say("Warmth"), v, w)
            .live(|s, v| { s.ask("screens.lighting_preview", json!({"temperature": kelvin(v)})); })
            .go(s, |s, v| { s.sent = None; s.stage("screens", "/nightlight/temperature", json!(kelvin(v))); s.ask("screens.lighting_preview", json!({"temperature": kelvin(v)})); })));
        let mode = if d["nightlight"]["mode"] == "always" { "always" } else { "schedule" };
        light.push(field(s, &say("When"), "").min_h(52.0).key("when-row").child(segments(t, "when", mode, vec![("schedule".into(), say("Scheduled")), ("always".into(), say("Always"))], |s, v| s.stage("screens", "/nightlight/mode", json!(v)))));
        if mode == "schedule" {
            let hour = |what: &'static str| {
                let now = word(&d["nightlight"][what]);
                let key = format!("hour-{what}");
                let from = key.clone();
                Button::word(now.clone()).go(t, key, move |s, _| {
                    let all: Vec<String> = (0..24).map(|h| format!("{:02}:00", (h + if what == "from" { 17 } else { 4 }) % 24)).take(8).collect();
                    let words = all.iter().map(|h| (h.clone(), *h == now)).collect();
                    s.pick = Some(Pick { from: from.clone(), all: words, act: Box::new(move |s, i| s.stage("screens", &format!("/nightlight/{what}"), json!(all[i]))) });
                })
            };
            light.push(field(s, &say("Hours"), "").key("hours-row").child(hour("from")).child(quiet(t, say("to"))).child(hour("to")));
        }
    }
    let light = section_with(s, "lighting", &say("Brightness & night light"), String::new(), vec![], light);
    all.push(if one.is_empty() { whole(light) } else { pair(room, section_with(s, "monitors", &monitor_name(&o), String::new(), vec![], one), light) });
    all
}

/// Something that `nakar` opens by itself.
pub fn nakar(args: &[&str]) { let _ = std::process::Command::new(std::env::var_os("NAKAR_BIN").unwrap_or_else(|| "nakar".into())).args(args).spawn(); }
/// What is not here yet is opened in the usual Settings.
pub fn usual(place: &str) { nakar(&["app", "settings", place]); }
fn elsewhere(s: &App, page: &str) -> Vec<El> {
    let id = page.to_owned();
    let p = PAGES.iter().find(|p| p.id == page).unwrap();
    vec![blank(s, p.icon, say(p.name), say("Nako on your desktop: look, color, alerts, and breaks."), Some(Button::word(say("Open")).filled().size(36.0).go(&s.theme, "elsewhere", move |_, _| usual(&id))))]
}

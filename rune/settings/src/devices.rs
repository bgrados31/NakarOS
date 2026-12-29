//! Mouse, touchpad and keyboard; Keyboard shortcuts; Applications; Printers.
use crate::{App, forms::Form, parts::*, rows::*, words::{fill, said, say}};
use rune::{El, Key, KeyEvent, row, text};
use serde_json::{Value, json};

fn word(v: &Value) -> String { v.as_str().unwrap_or("").to_owned() }

// ---- Mouse, touchpad and keyboard ----
fn speed(v: f32) -> String {
    say(if v <= -0.5 { "Very slow" } else if v < -0.1 { "Slower" } else if v <= 0.1 { "Normal" } else if v < 0.5 { "Faster" } else { "Very fast" })
}
/// A layout with its variant, as it is called.
fn layout(all: &[Value], id: &str, variant: &str) -> String {
    let Some(a) = all.iter().find(|a| a["id"] == id) else { return id.to_owned() };
    a["variants"].as_array().into_iter().flatten().find(|v| !variant.is_empty() && v["id"] == variant).unwrap_or(a)["name"].as_str().unwrap_or(id).to_owned()
}
/// Each layout goes with its variant, in two lists of the same length.
fn layouts(s: &mut App, all: &[(String, String)]) {
    s.stage("input", "/keyboard/layouts", all.iter().map(|(l, _)| json!(l)).collect());
    s.stage("input", "/keyboard/variants", all.iter().map(|(_, v)| json!(v)).collect());
}

pub fn input(s: &App, room: f32) -> Vec<El> {
    let p = Page { s, area: "input", room };
    if p.all().is_null() { return vec![]; }
    let there = p.list("/keyboard/available");
    let variants = p.list("/keyboard/variants");
    let now: Vec<(String, String)> = p.list("/keyboard/layouts").iter().enumerate().map(|(i, l)| (word(l), variants.get(i).map(word).unwrap_or_default())).collect();
    let mut keys = vec![];
    for (i, (l, v)) in now.iter().enumerate() {
        let name = layout(there, l, v);
        let mut r = field(s, &if i == 0 && now.len() > 1 { fill("%1 (primary)", &[&name]) } else { name }, "").key(format!("layout-{l}-{v}")).child(value(&s.theme, l.to_uppercase()));
        if i > 0 {
            let mut to = now.clone();
            to.swap(i, i - 1);
            r = r.child(Button::sign("up", say("Move up")).size(30.0).go(&s.theme, format!("layout-up-{i}"), move |s, _| layouts(s, &to)));
        }
        if now.len() > 1 {
            let mut to = now.clone();
            to.remove(i);
            r = r.child(p.bin(format!("layout-bin-{i}"), "Remove", move |s, _| layouts(s, &to)));
        }
        keys.push(r);
    }
    let add = p.tool("layout-add", "plus", "Add", move |s, _| {
        let all = s.area("input")["keyboard"]["available"].as_array().cloned().unwrap_or_default();
        let mut free = vec![];
        for a in &all {
            for v in std::iter::once("").chain(a["variants"].as_array().into_iter().flatten().filter_map(|v| v["id"].as_str())) {
                let one = (word(&a["id"]), v.to_owned());
                if !now.contains(&one) { free.push((layout(&all, &one.0, v), one)); }
            }
        }
        let now = now.clone();
        s.open("layout-add", free.iter().map(|(n, _)| (n.clone(), false)).collect(), move |s, i| {
            let mut to = now.clone();
            to.push(free[i].1.clone());
            layouts(s, &to);
        });
    });
    keys.push(wide(typing(s, "try-keys", &say("Type here to test your keyboard layout…"), "keyboard")));
    keys.push(p.sli("/keyboard/repeatRate", "Repeat rate", (10.0, 60.0, 1.0), 25.0, false, |v| if v <= 18.0 { say("Slow") } else if v >= 38.0 { said("Fast", "repeat") } else { say("Normal") }));
    keys.push(p.sli("/keyboard/repeatDelay", "Repeat delay", (150.0, 1000.0, 25.0), 600.0, false, |v| fill("%1 ms", &[&format!("{v:.0}")])));
    keys.push(p.seg("/keyboard/numLock", "Num Lock", of(&[("keep", "Remember"), ("on", "Yes"), ("off", "No")]), json!("keep")));
    let mut compose = vec![(json!(""), said("Disabled", "compose key"))];
    compose.extend(of(&[("compose:ralt", "Right Alt"), ("compose:menu", "Menu key"), ("compose:caps", "Caps Lock"), ("compose:rctrl", "Right Ctrl")]));
    keys.push(p.choose("/keyboard/composeKey", "Compose key", compose, json!("")));

    let mouse = p.sec("mouse", "Mouse", vec![
        p.sli("/mouse/speed", "Pointer speed", (-1.0, 1.0, 0.05), 0.0, true, speed),
        p.tog("/mouse/flat", "Flat acceleration", "No pointer acceleration; recommended for gaming", false),
        p.tog("/mouse/leftHanded", "Primary button on the right", "Left-handed mode", false),
        p.tog("/mouse/naturalScroll", "Natural scrolling", "Reverses scroll wheel direction", false),
    ]);
    let mut all = vec![pair(room, p.sec_with("keyboard", "Keyboard & layouts", "", vec![add], keys), mouse)];
    let pad = p.on("/touchpad/present", false).then(|| p.sec("touchpad", "Touchpad", vec![
        p.sli("/touchpad/speed", "Speed", (-1.0, 1.0, 0.05), 0.0, true, speed),
        p.tog("/touchpad/tapToClick", "Tap to click", "", true),
        p.tog("/touchpad/disableWhileTyping", "Disable while typing", "", true),
        p.tog("/touchpad/naturalScroll", "Natural scrolling", "", true),
    ]));
    let mut touch = vec![];
    if p.on("/touchscreen/present", false) { touch.push(p.tog("/touchscreen/enabled", "Touchscreen enabled", "", true)); }
    if p.on("/tablet/present", false) { touch.push(p.tog("/tablet/leftHanded", "Left-handed tablet mode", "", false)); }
    let touch = (!touch.is_empty()).then(|| p.sec("touch", "Touchscreen & tablet", touch));
    match (pad, touch) { (Some(a), Some(b)) => all.push(pair(room, a, b)), (a, b) => all.extend(a.or(b).map(whole)) }
    all
}

// ---- Keyboard shortcuts ----
/// What the next keys are for.
pub enum Catch { Filter, Shortcut { component: Value, action: Value, label: String } }

/// The keys as the engine writes them: "Meta+Ctrl+T". Nothing while there are only modifiers.
// untranslated: from here (the names the engine knows the keys by)
fn combo(e: &KeyEvent) -> Option<String> {
    let name = match &e.key {
        Key::Text(t) if t == " " => "Space".into(),
        Key::Text(t) if t.chars().count() == 1 => t.to_uppercase(),
        Key::Command(' ') => "Space".into(),
        Key::Command(c) => c.to_uppercase().to_string(),
        Key::Function(n) => format!("F{n}"),
        Key::Enter => "Return".into(), Key::Tab => "Tab".into(), Key::Backspace => "Backspace".into(), Key::Delete => "Delete".into(), Key::Insert => "Insert".into(),
        Key::Left => "Left".into(), Key::Right => "Right".into(), Key::Up => "Up".into(), Key::Down => "Down".into(), Key::Home => "Home".into(), Key::End => "End".into(),
        Key::PageUp => "PgUp".into(), Key::PageDown => "PgDown".into(), Key::PrintScreen => "Print".into(),
        _ => return None,
    };
    let m = e.mods;
    let mut all: Vec<&str> = [(m.logo, "Meta"), (m.ctrl, "Ctrl"), (m.alt, "Alt"), (m.shift, "Shift")].iter().filter(|(on, _)| *on).map(|(_, n)| *n).collect();
    all.push(&name);
    Some(all.join("+"))
}
// untranslated: to here
/// While keys are being heard, they do nothing else.
pub fn catch(s: &mut App, e: &KeyEvent) -> bool {
    if s.catching.is_none() { return false; }
    if e.key == Key::Escape { s.catching = None; return true; }
    let Some(keys) = combo(e) else { return true };
    match s.catching.take() {
        Some(Catch::Filter) => { s.typed.insert("keys", rune::TextEdit::new(keys)); }
        Some(Catch::Shortcut { component, action, label }) => assign(s, component, action, label, keys, false),
        None => {}
    }
    true
}
fn assign(s: &mut App, component: Value, action: Value, label: String, keys: String, force: bool) {
    s.wait("shortcuts.change", json!({"component": component, "action": action, "keys": keys, "force": force}), move |s, got| match got {
        Ok(_) => {
            s.noted("shortcuts", fill("Shortcut “%1” changed", &[&label]));
            s.notice(fill("Shortcut saved: %1", &[&if keys.is_empty() { said("none", "shortcut") } else { pretty(&keys).join(" + ") }]), false);
            s.ask("shortcuts.show", json!({}));
        }
        Err(_) if s.trouble["code"] == "busy" && !s.trouble["owner"].is_null() => {
            let owner = word(&s.trouble["owner"]["label"]);
            let about = fill("“%1” is already used by “%2”. Reassign it to “%3”?", &[&pretty(&keys).join(" + "), &owner, &label]);
            s.form = Some(Form::new(say("Shortcut in use"), about, say("Replace"), move |s, _| assign(s, component.clone(), action.clone(), label.clone(), keys.clone(), true)));
        }
        Err(e) => s.notice(e, true),
    });
}
/// Each key as it is read on the keyboard.
fn pretty(keys: &str) -> Vec<String> {
    // untranslated: from here (the left of each arrow is the name in the engine)
    keys.split(',').next().unwrap_or("").trim().split('+').filter(|k| !k.is_empty()).map(|k| match k {
        "Up" => "↑".into(), "Down" => "↓".into(), "Left" => "←".into(), "Right" => "→".into(),
        "Meta" => "Super".into(), "Print" => say("PrtSc"), "Del" | "Delete" => say("Del"), "Return" | "Enter" => say("Enter"), "PgDown" => say("PgDn"), "Backtab" => say("Shift+Tab"),
        "Volume Up" => say("Volume +"), "Volume Down" => say("Volume −"), "Volume Mute" => say("Mute volume"),
        "Monitor Brightness Up" => say("Brightness +"), "Monitor Brightness Down" => say("Brightness −"),
        "Media Next" => say("Next"), "Media Previous" => say("Previous"), "Media Play" => say("Play"), "Media Pause" => said("Pause", "noun"), "Microphone Mute" => say("Mute mic"),
        _ => say(k),
    }).collect()
    // untranslated: to here
}

pub fn shortcuts(s: &App, room: f32) -> Vec<El> {
    let p = Page { s, area: "shortcuts", room };
    let t = &s.theme;
    if p.all().is_null() { return vec![]; }
    let hearing = matches!(s.catching, Some(Catch::Filter));
    let by_key = Button { sign: "keyboard", ..Button::word(say(if hearing { "Press a key…" } else { "By key" })) }.size(36.0).on(hearing)
        .go(t, "by-key", move |s, tx| { tx.blur(); s.catching = (!hearing).then_some(Catch::Filter); });
    let new = Button { sign: "plus", ..Button::word(say("New shortcut")) }.size(36.0).filled().go(t, "own", |s, _| {
        s.form = Some(Form::new(say("New custom shortcut"), say("Assign a key combination to launch any app or command."), say("Create"), |s, _| {
            let Some(f) = &s.form else { return };
            // On the keyboard it says Super; the engine calls it Meta
            let keys = f.get(2).split('+').map(|k| if k.trim().eq_ignore_ascii_case("super") { "Meta" } else { k.trim() }).collect::<Vec<_>>().join("+"); // untranslated
            s.fill_in("shortcuts.create", json!({"label": f.get(0).trim(), "command": f.get(1).trim(), "keys": keys}), say("Shortcut created"));
        }).entry(say("Name (e.g. Open notes)"), "").entry(say("Command (e.g. nakar terminal)"), "").entry(say("Keys (e.g. Super+Alt+N)"), "").when(|f| !f.get(0).trim().is_empty() && !f.get(1).trim().is_empty()));
    });
    let mut all = vec![row().key("keys-top").w_full().gap(GUTTER).flex_wrap().center_y().child(rune::el().grow(1.0).min_w(200.0).flex_basis(0.0).child(typing(s, "keys", &say("Filter shortcuts by action or keys…"), "search"))).child(by_key).child(new)];
    let raw = s.typed("keys").trim().to_owned();
    let want = crate::search::fold(&raw);
    let cols = if room >= 900.0 { 2.0 } else { 1.0 };
    let w = ((room - 14.0 - GUTTER * (cols - 1.0)) / cols).floor();
    let mut any = false;
    for g in p.list("/groups") {
        let mut grid = row().w_full().flex_wrap().gaps(0.0, GUTTER);
        let mut n = 0;
        for i in g["items"].as_array().into_iter().flatten() {
            let (label, keys) = (i["label"].as_str().or(i["action"].as_str()).map(|l| if i["custom"] == true { l.to_owned() } else { say(l) }).unwrap_or_default(), i["keys"].as_str().unwrap_or(""));
            let is = pretty(keys);
            if !want.is_empty() && !crate::search::fold(&label).contains(&want) && !keys.to_lowercase().contains(&raw.to_lowercase()) && !is.join("+").to_lowercase().contains(&raw.to_lowercase()) { continue; }
            n += 1;
            let (component, action) = (i["component"].clone(), i["action"].clone());
            let key = format!("key-{}-{}", word(&component), word(&action));
            let editing = matches!(&s.catching, Some(Catch::Shortcut { component: c, action: a, .. }) if *c == component && *a == action);
            let mut caps = row().key(format!("{key}-caps")).role("button").label(format!("{label}: {}", is.join(" + "))).focusable(true).h(30.0).px(4.0).gap(4.0).center_y().radius(9.0)
                .hover(t.ink(0.07)).focus_ring(2.0, 1.0, t.accent).cursor(rune::Cursor::Pointer);
            let cap = |w: String, on: bool| row().h(24.0).px(8.0).center().radius(7.0).fill(if on { t.soft() } else { t.ink(0.07) }).border(1.0, if on { t.accent } else { t.ink(0.12) })
                .child(text(w).font(font(11.5, 600.0)).color(if on { t.accent_text } else { t.text }).a11y_hidden());
            if editing { caps = caps.child(cap(say("Press keys…"), true)); }
            else if is.is_empty() { caps = caps.child(quiet(t, say("Unassigned")).px(4.0)); }
            else { caps = caps.children(is.into_iter().map(|k| cap(k, false))); }
            let (c, a, l) = (component.clone(), action.clone(), label.clone());
            caps = caps.on_press(move |s: &mut App| s.catching = (!editing).then(|| Catch::Shortcut { component: c.clone(), action: a.clone(), label: l.clone() }));
            let mut r = field(s, &label, "").key(key.clone()).w(w).child(caps);
            if i["custom"] == true {
                r = r.child(p.bin(format!("{key}-bin"), "Delete custom shortcut", move |s, _| s.now("shortcuts.delete", json!({"action": action}), say("Custom shortcut deleted"))));
            } else {
                // The space of the button is kept, so that the keys are always in the same column
                let own = i["modified"] == true;
                let (act, name, was) = if own { ("undo", "Restore", word(&i["defaultKeys"])) } else { ("close", "Clear shortcut", String::new()) };
                r = r.child(if own || !keys.is_empty() {
                    Button::sign(act, if own { said("Restore", "defaults") } else { say(name) }).size(30.0).go(t, format!("{key}-clear"), move |s, _| assign(s, component.clone(), action.clone(), label.clone(), was.clone(), true))
                } else { rune::el().size(30.0, 30.0) });
            }
            grid = grid.child(r);
        }
        if n > 0 { any = true; let name = g["name"].as_str().unwrap_or("").to_owned(); all.push(whole(section_with(s, &name, &name, n.to_string(), vec![], vec![grid]))); }
    }
    if !any && !want.is_empty() { all.push(blank(s, "search", fill("No results for “%1”", &[&raw]), String::new(), None)); }
    all
}

// ---- Applications ----
fn permissions(s: &mut App, id: &str) {
    let to = id.to_owned();
    s.ask_then("apps.permissions", json!({"id": id}), move |s, d| s.set_area(&format!("permissions of {to}"), d.clone()));
}
pub fn apps(s: &App, room: f32) -> Vec<El> {
    let p = Page { s, area: "apps", room };
    if p.all().is_null() { return vec![]; }
    let mut one = vec![];
    for (id, name) in [("browser", "Web browser"), ("mail", "Email"), ("photos", "Photos & images"), ("video", "Videos"), ("music", "Music & audio"), ("pdf", "PDF documents"), ("text", "Text"), ("files", "Folders & files"), ("terminal", "Terminal")] {
        let d = &p.all()["defaults"][id];
        let all: Choices = d["options"].as_array().into_iter().flatten().map(|o| (o["id"].clone(), o["name"].as_str().unwrap_or("").to_owned())).collect();
        let now = d["currentName"].as_str().filter(|n| !n.is_empty());
        if all.is_empty() { if let Some(n) = now { one.push(p.told(name, n)); } continue; }
        let is = all.iter().find(|(v, _)| *v == d["current"]).map_or_else(|| json!(now.map_or_else(|| say("Not chosen"), str::to_owned)), |(v, _)| v.clone());
        let title = say(name);
        one.push(p.choose_with(id, name, all.clone(), is, move |s, v| {
            let to = all.iter().find(|(o, _)| *o == v).map(|(_, n)| n.clone()).unwrap_or_default();
            let label = fill("%1: %2", &[&title, &to]);
            s.ask_then("apps.defaults", json!({"class": id, "app": v}), move |s, d| { s.done("apps", label, word(&d["needs"]).as_str()); s.ask("apps.show", json!({})); });
        }));
    }
    if one.is_empty() { one.push(p.note("Not chosen", "")); }

    let start = p.list("/autostart");
    let (own, inner): (Vec<&Value>, Vec<&Value>) = start.iter().partition(|a| a["internal"] != true);
    let system = s.view("system") == "on";
    let change = |s: &mut App, what: Value, label: String| s.ask_then("apps.startup", what, move |s, _| { s.done("apps", label, ""); s.ask("apps.show", json!({})); });
    let mut two = vec![];
    if own.is_empty() { two.push(p.note("No startup apps added", "Click “Add” to launch an app on sign-in")); }
    for a in &own {
        let (id, on) = (a["id"].clone(), a["enabled"] != false);
        let name = a["name"].as_str().or(id.as_str()).unwrap_or("").to_owned();
        let key = format!("start-{}", word(&id));
        let gone = id.clone();
        let r = switch(s, &key, &name, "", on, move |s, _| change(s, json!({"id": id, "enabled": !on}), say("Startup updated")));
        two.push(row().w_full().center_y().child(rune::el().pl(10.0).child(badge(s, a["icon"].as_str().unwrap_or(""), &name))).child(r.shrink().min_w(0.0).grow(1.0))
            .child(p.bin(format!("{key}-bin"), "Remove from startup", move |s, _| change(s, json!({"id": gone, "remove": true}), say("Removed from startup")))).pr(6.0));
    }
    if system { two.extend(inner.iter().map(|a| p.told(a["name"].as_str().or(a["id"].as_str()).unwrap_or(""), say("System-wide")))); }
    let mut tools = vec![];
    if !inner.is_empty() { tools.push(Button::word(say(if system { "Hide system" } else { "Show system items" })).size(28.0).on(system).go(&s.theme, "start-system", move |s, _| s.set("system", if system { "" } else { "on" }))); }
    tools.push(p.tool("start-add", "plus", "Add", move |s, _| {
        s.form = Some(Form::new(say("Add to startup"), say("This app will launch automatically when you sign in."), say("Add"), |s, _| {
            let Some(f) = &s.form else { return };
            let what = json!({"add": {"name": f.get(0).trim(), "exec": f.get(1).trim()}});
            s.wait("apps.startup", what, |s, got| { s.filled("apps", got, say("Added to startup")); s.ask("apps.show", json!({})); });
        }).entry(say("App name"), "").entry(say("Command to run"), "").when(|f| !f.get(0).trim().is_empty() && !f.get(1).trim().is_empty()));
    }));
    let n = if own.is_empty() { String::new() } else { own.len().to_string() };
    let mut all = vec![pair(room, p.sec("defaults", "Default apps", one), p.sec_with("start", "At startup", n, tools, two))];

    let flat = p.list("/flatpaks");
    if !flat.is_empty() {
        let mut rows = vec![];
        for a in flat {
            let id = word(&a["id"]);
            let name = a["name"].as_str().unwrap_or(&id).to_owned();
            let open = s.view("permissions") == id;
            let hint = [&a["version"], &a["size"]].iter().filter_map(|v| v.as_str()).filter(|v| !v.is_empty()).collect::<Vec<_>>().join(" · ");
            let (see, gone, called) = (id.clone(), id.clone(), name.clone());
            rows.push(field(s, &name, &hint).key(format!("flat-{id}")).child(Button::word(say("Permissions")).on(open).go(&s.theme, format!("flat-see-{id}"), move |s, _| { s.set("permissions", if open { "" } else { &see }); if !open { permissions(s, &see); } }))
                .child(p.bin(format!("flat-bin-{id}"), "Uninstall", move |s, _| {
                    let (gone, called) = (gone.clone(), called.clone());
                    s.form = Some(Form::new(fill("Remove %1", &[&called]), say("This app will be uninstalled from your computer."), say("Remove"), move |s, _| s.now("apps.remove", json!({"id": gone, "source": "flatpak", "confirm": true}), fill("%1 uninstalled", &[&called]))).danger());
                })));
            if open {
                for q in s.area(&format!("permissions of {id}"))["permissions"].as_array().into_iter().flatten() {
                    let (of, key, on) = (id.clone(), q["key"].clone(), q["enabled"] == true);
                    let own = word(&key);
                    rows.push(rune::el().w_full().pl(24.0).child(switch(s, &format!("allow-{id}-{own}"), q["label"].as_str().or(Some(&own)).unwrap_or(""), q["description"].as_str().unwrap_or(""), on, move |s, _| {
                        let to = of.clone();
                        s.ask_then("apps.permissions", json!({"id": of, "key": key, "enabled": !on}), move |s, _| { permissions(s, &to); s.ask("apps.show", json!({})); });
                    })));
                }
            }
        }
        all.push(whole(p.sec_with("flatpak", "App permissions", flat.len().to_string(), vec![], rows)));
    }
    all
}

// ---- Printers ----
fn add_printer(s: &mut App) {
    s.form = Some(Form::new(say("Add printer"), say("Enter the printer name and network address."), say("Add"), |s, _| {
        let Some(f) = &s.form else { return };
        let model = Some(f.get(2).trim()).filter(|m| !m.is_empty()).unwrap_or("everywhere");
        s.fill_in("printers.add", json!({"name": f.get(0).trim(), "uri": f.get(1).trim(), "model": model}), say("Printer added"));
    }).entry(say("Name without spaces (e.g. HomePrinter)"), "").entry(say("Address (e.g. ipp://192.168.1.50/ipp/print)"), "ipp://").entry(say("Driver (everywhere)"), "everywhere")
        .when(|f| !f.get(0).trim().is_empty() && f.get(1).split_once("://").is_some_and(|(a, b)| !a.is_empty() && !b.trim().is_empty())));
}
pub fn printers(s: &App, room: f32) -> Vec<El> {
    let p = Page { s, area: "printers", room };
    let t = &s.theme;
    if p.all().is_null() { return vec![]; }
    if !p.on("/present", true) {
        return vec![blank(s, "printer", say("Printing service is stopped"), say("Start it to find and set up printers on this computer."),
            Some(Button::word(say("Start printing service")).filled().size(36.0).go(t, "print-start", |s, _| s.now("printers.start", json!({}), say("Printing service started")))))];
    }
    let list = p.list("/printers");
    if list.is_empty() {
        return vec![blank(s, "printer", say("No printers set up"), say("Add a network or wired printer to start printing."), Some(Button::word(say("Add printer")).filled().size(36.0).go(t, "print-add", |s, _| add_printer(s))))];
    }
    let one = list.iter().map(|q| {
        let name = word(&q["name"]);
        let (used, off) = (q["default"] == true, q["state"] == "paused");
        let (a, b, c, d) = (name.clone(), name.clone(), name.clone(), name.clone());
        let mut r = field(s, &if used { fill("%1 (default)", &[&name]) } else { name.clone() }, &say(if off { "Paused" } else { "Ready" })).key(format!("print-{name}"));
        if !used { r = r.child(Button::sign("check", say("Use by default")).size(30.0).go(t, format!("print-use-{name}"), move |s, _| s.now("printers.default", json!({"name": a}), say("Default printer changed")))); }
        r.child(p.button(format!("print-try-{name}"), "Test", move |s, _| s.now("printers.probe", json!({"name": b}), say("Test page sent"))))
            .child(p.button(format!("print-off-{name}"), if off { "Resume" } else { "Pause" }, move |s, _| s.now("printers.pause", json!({"name": c, "paused": !off}), say("Status updated"))))
            .child(p.bin(format!("print-bin-{name}"), "Remove", move |s, _| {
                let d = d.clone();
                s.form = Some(Form::new(fill("Remove %1", &[&d]), say("This printer will be removed."), say("Remove"), move |s, _| s.now("printers.remove", json!({"name": d}), say("Printer removed"))).danger());
            }))
    }).collect();
    let jobs = p.list("/jobs");
    let two = if jobs.is_empty() { vec![p.note("Queue empty", "No pending documents")] } else {
        jobs.iter().map(|j| {
            let id = j["id"].clone();
            field(s, j["title"].as_str().or(id.as_str()).unwrap_or(""), "").key(format!("job-{id}")).child(Button::sign("close", say("Cancel")).size(30.0).go(t, format!("job-bin-{id}"), move |s, _| s.now("printers.cancel_job", json!({"id": id}), say("Job canceled"))))
        }).collect()
    };
    vec![pair(room, p.sec_with("list", "Printers", "", vec![p.tool("print-more", "plus", "Add", |s, _| add_printer(s))], one), p.sec("queue", "Print queue", two))]
}

#[cfg(test)]
mod tests {
    #[test]
    fn keys_as_they_are_read() {
        assert_eq!(super::pretty("Meta+Shift+S, Print"), ["Super".to_owned(), super::say("Shift"), "S".to_owned()]);
        assert!(super::pretty("").is_empty());
    }
}

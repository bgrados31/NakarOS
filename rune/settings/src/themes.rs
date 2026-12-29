//! Themes and widgets: the gallery, inside a theme, and every widget. The studio where a theme is made is in studio.rs.
use crate::{App, forms::Form, parts::*, rows::*, words::{fill, say}};
use rune::{Cursor, El, FileDialogOptions, SurfaceFit, col, el, hex, row, text};
use serde_json::{Value, json};

fn word(v: &Value) -> String { v.as_str().unwrap_or("").to_owned() }
fn all_of(v: &Value) -> &[Value] { v.as_array().map_or(&[], Vec::as_slice) }
fn num(v: &Value) -> f32 { v.as_f64().unwrap_or(0.0) as f32 }

fn widgets(t: &Value) -> impl Iterator<Item = &Value> { all_of(&t["widgets"]).iter().filter(|w| w["missing"] != true) }
fn placed<'a>(t: &'a Value, use_: &Value) -> Option<&'a Value> { widgets(t).find(|w| w["use"] == *use_) }
fn shown(t: &Value, use_: &Value) -> bool { placed(t, use_).is_some_and(|w| w["enabled"] == true) }
fn meta<'a>(s: &'a App, t: &Value) -> &'a Value { all_of(&s.area("appearance")["themes"]).iter().find(|m| m["path"] == t["path"] || m["id"] == t["id"]).unwrap_or(&Value::Null) }
fn info<'a>(s: &'a App, use_: &Value) -> &'a Value { all_of(&s.area("widgets")["catalog"]).iter().find(|w| w["use"] == *use_).unwrap_or(&Value::Null) }

/// Each change gives back the whole list: what is seen is what is saved.
fn change(s: &mut App, args: &[&str]) {
    let all: Vec<&str> = ["desktop", "widgets"].into_iter().chain(args.iter().copied()).collect();
    s.run(&all, |s, got| match got { Ok(v) => s.set_area("widgets", v), Err(e) => s.notice(if e.is_empty() { say("Couldn't save the change") } else { e }, true) });
}
fn put(s: &mut App, theme: &str, use_: &str, what: Value) { change(s, &["put", theme, use_, &what.to_string()]); }

pub fn use_it(s: &mut App, path: Value) {
    s.ask_then("appearance.apply", json!({"theme": path}), |s, d| {
        s.done("themes", say("Theme changed"), d["needs"].as_str().unwrap_or(""));
        s.look_at("widgets");
    });
}
/// `nakar desktop themes …`; afterwards the lists are read again.
fn order(s: &mut App, args: &[&str], then: fn(&mut App, Value)) {
    let all: Vec<&str> = ["desktop", "themes"].into_iter().chain(args.iter().copied()).collect();
    s.run(&all, move |s, got| match got {
        Ok(v) => { then(s, v); s.ask("appearance.show", json!({})); s.look_at("widgets"); }
        Err(e) => {
            let e = if e.is_empty() { say("Could not complete action") } else { e };
            match &mut s.form { Some(f) => { f.busy = false; f.error = e; } None => s.notice(e, true) }
        }
    });
}
fn create(s: &mut App, from: String, name: String) {
    let about = say("Choose a name and a base theme to start from.");
    let base = all_of(&s.area("widgets")["themes"]).iter().find(|t| t["id"] == from.as_str()).map(|t| word(&t["name"])).unwrap_or_default();
    s.form = Some(Form::new(say("Create a theme"), if base.is_empty() { about } else { format!("{}: {base}", say("Start from")) }, say("Create"), move |s, _| {
        let Some(f) = &s.form else { return };
        let name = f.get(0).trim().to_owned();
        order(s, &["create", &from, &name], |s, v| { crate::forms::close(s); crate::studio::enter(s, v["id"].as_str().unwrap_or("")); });
    }).entry(say("Theme name"), &name).when(|f| !f.get(0).trim().is_empty()));
}
fn kinds() -> Vec<(String, Vec<String>)> { vec![(say("NakarOS themes"), vec!["nakartheme".into(), "zip".into()])] }
pub fn import(s: &mut App) {
    s.form = Some(Form::new(say("Import theme"), say("A theme can include code. Only open it if you trust who gave it to you."), say("Import"), |_, tx| {
        tx.open_file(FileDialogOptions { title: say("Import theme"), filters: kinds(), ..Default::default() }, |s: &mut App, got, _| if let Ok(Some(f)) = got {
            order(s, &["import", &f.to_string_lossy()], |s, v| { let l = match v["name"].as_str() { Some(n) => fill("Theme \"%1\" imported", &[n]), None => say("Theme imported") }; s.notice(l, false); });
        });
    }));
}

/// The desktop of a theme in small: its wallpaper, with its widgets where they go.
fn scene(s: &App, th: &Value, w: f32) -> El {
    let t = &s.theme;
    let m = meta(s, th);
    let h = (w * 9.0 / 16.0).round();
    let dark = s.area("appearance")["mode"]["now"] == "dark";
    let pal = &m[if dark && m["hasDark"] == true { "darkColors" } else { "lightColors" }];
    let tone = |k: &str, or| pal[k].as_str().and_then(hex).unwrap_or(or);
    let chosen = word(&s.area("appearance")["wallpaper"]);
    let own = all_of(&m["wallpapers"]).iter().find(|x| th["active"] == true && chosen == format!("theme:{}", x["id"].as_str().unwrap_or("")));
    let file = if th["active"] == true && chosen.starts_with('/') { chosen } else if let Some(x) = own {
        word(if dark && x["night"].as_str().is_some_and(|n| !n.is_empty()) { &x["night"] } else { &x["day"] })
    } else if dark && m["wallpaperNight"].as_str().is_some_and(|n| !n.is_empty()) { word(&m["wallpaperNight"]) } else { word(&m["wallpaper"]) };
    let k = w / 1600.0;
    let mut out = el().size(w, h).radius(16.0).clip_rounded(16.0).fill(tone("surface", t.nav));
    if let Some(px) = s.pictures.file(&file, w, h) { out = out.pixels_fit(&px, SurfaceFit::Fill); }
    let (top, low) = (52.0, 76.0);
    for q in widgets(th).filter(|q| q["enabled"] == true) {
        let i = info(s, &q["use"]);
        let (iw, ih) = (num(&i["width"]).max(80.0), num(&i["height"]).max(60.0));
        let (gap, dx, dy) = (q["margin"].as_f64().unwrap_or(24.0) as f32, num(&q["dx"]), num(&q["dy"]));
        let (sw, sh) = (1600.0, 900.0 - top - low);
        let x = match q["x"].as_str() { Some("right") => sw - iw - gap - dx, Some("center") => (sw - iw) / 2.0 + dx, _ => gap + dx };
        let y = top + match q["y"].as_str() { Some("bottom") => sh - ih - gap - dy, Some("center") => (sh - ih) / 2.0 + dy, _ => gap + dy };
        let mut one = el().absolute(x * k, y * k).size(iw * k, ih * k).radius(14.0 * k).fill(tone("raised", t.panel).alpha(0.72));
        if let Some(px) = i["preview"].as_str().and_then(|f| s.pictures.file(f, iw * k, ih * k)) { one = one.fill(t.ink(0.0)).pixels_fit(&px, SurfaceFit::Fit); }
        out = out.child(one);
    }
    // The bar and the dock, only hinted
    let glass = tone("raised", t.panel).alpha(0.86);
    out.child(el().absolute(24.0 * k, 12.0 * k).size(w - 48.0 * k, 34.0 * k).radius(17.0 * k).fill(glass))
        .child(row().absolute(w / 2.0 - 170.0 * k, h - 66.0 * k).size(340.0 * k, 54.0 * k).center().gap(16.0 * k).radius(18.0 * k).fill(glass)
            .children((0..5).map(|i| el().size(34.0 * k, 34.0 * k).radius(10.0 * k).fill(tone("accent", t.accent).alpha(if i == 0 { 1.0 } else { 0.28 })))))
}
fn count(n: usize) -> String { match n { 0 => say("No widgets"), 1 => say("1 widget"), _ => fill("%1 widgets", &[&n.to_string()]) } }
fn state(t: &Value) -> String {
    let n = count(widgets(t).filter(|w| w["enabled"] == true).count());
    if t["active"] == true { fill("In use · %1", &[&n]) } else { n }
}
fn photo(s: &App, i: &Value, w: f32, h: f32) -> El {
    let t = &s.theme;
    let b = el().size(w, h).center().radius(12.0).fill(t.ink(0.05)).a11y_hidden();
    match i["preview"].as_str().and_then(|f| s.pictures.file(f, w - 8.0, h - 8.0)) { Some(px) => b.child(el().size(w - 8.0, h - 8.0).pixels_fit(&px, SurfaceFit::Fit)), None => b.child(icon("grid", 20.0, t.muted)) }
}
fn origin(i: &Value, inside: &Value) -> String {
    if i["global"] == true { say("Global") } else if i["owner"] == inside["id"] { say("From this theme") } else { fill("From %1", &[i["ownerName"].as_str().unwrap_or("")]) }
}

pub fn view(s: &App, room: f32) -> Vec<El> {
    if s.studio.open() { return crate::studio::view(s, room); }
    let store = s.area("widgets");
    if store.is_null() || s.area("appearance").is_null() { return vec![]; }
    let all = all_of(&store["themes"]);
    if let Some(t) = all.iter().find(|t| t["id"] == s.view("theme")) { return inside(s, t, room); }
    let t = &s.theme;
    let tab = if s.view("theme") == "widgets" { "widgets" } else { "" };
    let tabs = segments(t, "themes-tabs", tab, vec![(String::new(), say("Themes")), ("widgets".into(), say("All widgets"))], |s, v| s.set("theme", v));
    let tools = [
        Button { sign: "palette", ..Button::word(say("Find more")) }.size(36.0).go(t, "more-themes", |_, _| crate::pages::nakar(&["app", "themes", "theme"])),
        Button { sign: "folder", ..Button::word(say("Import")) }.size(36.0).go(t, "import", |s, _| import(s)),
    ];
    let head = row().key("themes-top").w_full().flex_wrap().gap(8.0).center_y().child(tabs).child(el().grow(1.0)).children(tools);
    if tab == "widgets" {
        let mut out = vec![head];
        for (title, global) in [("Global widgets", true), ("From themes", false)] {
            let rows: Vec<El> = all_of(&store["catalog"]).iter().filter(|w| (w["global"] == true) == global).map(|w| everywhere(s, w, all)).collect();
            if !rows.is_empty() { out.push(whole(section_with(s, title, &say(title), rows.len().to_string(), vec![], rows))); }
        }
        return out;
    }
    let n = ((room + GUTTER) / (300.0 + GUTTER)).floor().max(1.0);
    let w = ((room - GUTTER * (n - 1.0)) / n).floor();
    let card = |key: String, name: String, about: String, on: bool, top: El| col().key(key).role("button").label(format!("{name}: {about}")).focusable(true).w(w).gap(8.0).radius(16.0).cursor(Cursor::Pointer)
        .focus_ring(2.0, 3.0, t.accent).child(top.border(if on { 3.0 } else { 1.0 }, if on { t.accent } else { t.ink(0.12) }))
        .child(col().w_full().px(4.0).gap(1.0).child(text(name).font(font(14.0, 640.0)).color(t.text).truncate().a11y_hidden()).child(quiet(t, about).truncate().a11y_hidden()));
    let mut grid = row().key("themes").w_full().flex_wrap().gap(GUTTER);
    for th in all {
        let id = word(&th["id"]);
        grid = grid.child(card(format!("theme-{id}"), word(&th["name"]), state(th), th["active"] == true, scene(s, th, w)).on_press(move |s: &mut App| s.set("theme", &id)));
    }
    let now = all.iter().find(|t| t["active"] == true).or(all.first()).map_or("tide".into(), |t| word(&t["id"]));
    let new = el().size(w, (w * 9.0 / 16.0).round()).radius(16.0).center().fill(t.glass()).hover(t.panel.alpha(0.9)).child(el().size(44.0, 44.0).radius(22.0).center().fill(t.soft()).child(icon("plus", 22.0, t.accent_text)));
    grid = grid.child(card("theme-new".into(), say("Create a theme"), say("Starting from an existing one"), false, new).on_press(move |s: &mut App| create(s, now.clone(), say("My theme"))));
    vec![head, grid]
}

/// A widget, and the themes that show it.
fn everywhere(s: &App, w: &Value, themes: &[Value]) -> El {
    let use_ = word(&w["use"]);
    let about = if w["global"] == true { word(&w["description"]) } else { [fill("From %1", &[&word(&w["ownerName"])]), word(&w["description"])].iter().filter(|w| !w.is_empty()).cloned().collect::<Vec<_>>().join(" · ") };
    let on: Vec<(String, String, bool)> = themes.iter().map(|t| (word(&t["id"]), word(&t["name"]), shown(t, &w["use"]))).collect();
    let n = on.iter().filter(|t| t.2).count();
    let key = format!("widget-{use_}");
    let from = format!("{key}-in");
    let label = match n { 0 => say("Choose themes"), 1 => say("In 1 theme"), _ => fill("In %1 themes", &[&n.to_string()]) };
    row().key(key).w_full().h(72.0).pl(10.0).center_y().child(photo(s, w, 88.0, 56.0))
        .child(field(s, w["name"].as_str().unwrap_or(""), &about).grow(1.0).min_w(0.0).flex_basis(0.0).child(Button::word(label).on(n > 0).go(&s.theme, from.clone(), move |s, _| {
            let (on, use_) = (on.clone(), use_.clone());
            s.open(from.clone(), on.iter().map(|t| (t.1.clone(), t.2)).collect(), move |s, i| put(s, &on[i].0, &use_, json!({"enabled": !on[i].2})));
        })))
}

fn inside(s: &App, th: &Value, room: f32) -> Vec<El> {
    let t = &s.theme;
    let id = word(&th["id"]);
    let name = word(&th["name"]);
    let own = meta(s, th)["own"] == true;
    let active = th["active"] == true;
    let others: Vec<Value> = all_of(&s.area("widgets")["themes"]).iter().filter(|o| o["id"] != th["id"]).cloned().collect();
    let mut head = row().key("theme-top").w_full().flex_wrap().gap(8.0).center_y()
        .child(Button::sign("back", say("All themes")).go(t, "all-themes", |s, _| s.set("theme", "")))
        .child(col().gap(1.0).min_w(0.0).child(text(name.clone()).role("heading").font(title_font(s, 18.0)).color(t.text).truncate()).child(quiet(t, state(th)))).child(el().grow(1.0));
    if own {
        let (a, b, c, n) = (id.clone(), id.clone(), id.clone(), name.clone());
        head = head.child(Button::word(say("Edit")).size(36.0).go(t, "theme-edit", move |s, _| crate::studio::enter(s, &a)))
            .child(Button::word(say("Export")).size(36.0).go(t, "theme-export", move |_, tx| {
                let b = b.clone();
                tx.save_file(FileDialogOptions { title: say("Export theme"), file_name: Some(format!("{b}.nakartheme")), filters: kinds(), ..Default::default() }, move |s: &mut App, got, _| if let Ok(Some(f)) = got {
                    let mut f = f.to_string_lossy().into_owned();
                    if !f.ends_with(".nakartheme") && !f.ends_with(".zip") { f.push_str(".nakartheme"); }
                    order(s, &["export", &b, &f], |s, _| s.notice(say("Theme exported"), false));
                });
            }))
            .child(Button::sign("trash", say("Delete theme")).go(t, "theme-bin", move |s, _| {
                if active { return s.notice(say("This is the theme you’re using. Switch to another one before deleting it"), true); }
                let c = c.clone();
                s.form = Some(Form::new(say("Delete theme"), fill("\"%1\" will be moved to Trash.", &[&n]), say("Delete"), move |s, _| order(s, &["delete", &c], |s, _| { s.set("theme", ""); s.notice(say("Theme moved to trash"), false); })).danger());
            }));
    }
    let (base, copy) = (id.clone(), if own { fill("Copy of %1", &[&name]) } else { say("My theme") });
    head = head.child(Button { sign: "plus", ..Button::word(say(if own { "Duplicate" } else { "Create one from this" })) }.size(36.0).go(t, "theme-copy", move |s, _| create(s, base.clone(), copy.clone())));
    let path = th["path"].clone();
    head = head.child(if active { Button { sign: "sliders", ..Button::word(say("Arrange on the desktop")) }.filled().size(36.0).go(t, "arrange", |_, _| crate::pages::nakar(&["desktop", "place-widgets"])) }
        else { Button { sign: "check", ..Button::word(say("Use this theme")) }.filled().size(36.0).go(t, "theme-use", move |s, _| use_it(s, path.clone())) });
    let mut out = vec![head];

    let wide = room >= 760.0;
    let w = if wide { ((room - GUTTER) * 0.55).floor() } else { room };
    let mut rows = vec![];
    for q in widgets(th) {
        let i = info(s, &q["use"]);
        let use_ = word(&q["use"]);
        let on = q["enabled"] == true;
        let open = s.view("widget") == use_;
        let (a, b, c, d) = (use_.clone(), use_.clone(), use_.clone(), id.clone());
        let more = format!("w-more-{use_}");
        let (from, own_th, w_own, others) = (more.clone(), id.clone(), q.clone(), others.clone());
        rows.push(row().key(format!("w-{use_}")).w_full().h(60.0).pl(10.0).center_y().radius(12.0).fill(if open { t.soft() } else { t.ink(0.0) })
            .child(photo(s, i, 72.0, 44.0).opacity(if on { 1.0 } else { 0.45 }))
            .child(field(s, i["name"].as_str().unwrap_or(&use_), &origin(i, th)).grow(1.0).min_w(0.0).flex_basis(0.0)
                .child(Button::sign("sliders", say("Options")).size(30.0).on(open).go(t, format!("w-set-{use_}"), move |s, _| s.set("widget", if open { "" } else { &a })))
                .child(Button::sign("more", say("Share and more")).size(30.0).go(t, more, move |s, _| {
                    let above = w_own["above"] == true;
                    let mut list = vec![(say("Above windows"), above)];
                    list.extend(others.iter().map(|o| (fill("Also use in %1", &[&word(&o["name"])]), shown(o, &w_own["use"]))));
                    let last = if w_own["fromTheme"] != true { Some("Remove from this theme") } else if w_own["changed"] == true { Some("Reset to defaults") } else { None };
                    if let Some(l) = last { list.push((say(l), false)); }
                    let (b, others, id) = (b.clone(), others.clone(), own_th.clone());
                    s.open(from.clone(), list, move |s, i| match i {
                        0 => put(s, &id, &b, json!({"above": !above})),
                        i => match others.get(i - 1) { Some(o) => put(s, &word(&o["id"]), &b, json!({"enabled": !shown(o, &json!(b))})), None => change(s, &["remove", &id, &b]) },
                    });
                }))
                .child(el().w(54.0).child(knob(s, format!("w-on-{use_}"), i["name"].as_str().unwrap_or(&use_), on, move |s| put(s, &d, &c, json!({"enabled": !on})))))));
        if open {
            let list = all_of(&i["options"]);
            if list.is_empty() { rows.push(quiet(t, say("Nothing to adjust.")).px(10.0).py(8.0)); }
            for o in list { rows.push(option(s, &id, &use_, q, o, if wide { room - w - GUTTER } else { room })); }
        }
    }
    let none = rows.is_empty();
    let list = if none { col().w_full().h_full().center().padding(24.0).child(text(say("This theme has no widgets yet. Add any you like from the list.")).font(font(13.0, 500.0)).color(t.muted).wrap().align(rune::Align::Center)) } else { col().w_full().children(rows) };
    let slab = col().grow(1.0).flex_basis(0.0).min_w(0.0).padding(6.0).radius(20.0).fill(t.glass()).border(1.0, t.ink(0.07)).child(list);
    out.push(if wide { row().w_full().gap(GUTTER).items_stretch().child(scene(s, th, w)).child(slab) } else { col().w_full().gap(GUTTER).child(scene(s, th, w)).child(whole(slab)) });

    let moments: Vec<El> = all_of(&th["moments"]).iter().map(|m| {
        let kind = word(&m["kind"]);
        let on = m["on"] == true;
        let (name, hint) = match kind.as_str() {
            "boot" => ("When you turn on the computer", "While it starts, before you sign in. Changes show the next time"), "enter" => ("When you sign in", "Covers the desktop while it gets ready"),
            "reload" => ("When the desktop loads", "When you switch to this theme or start the desktop again"), _ => ("When you turn off, restart, or sign out", "Press any key to skip it. It never slows the computer down"),
        };
        let (see, set, id) = (kind.clone(), kind.clone(), id.clone());
        let r = switch(s, &format!("moment-{kind}"), &say(name), &say(hint), on, move |s, _| order(s, &["moment", &id, &set, if on { "off" } else { "on" }], |_, _| {})).grow(1.0).min_w(0.0).flex_basis(0.0);
        let mut line = row().w_full().center_y().child(r);
        if active && kind != "boot" { line = line.child(Button::sign("eye", say("See it")).size(30.0).go(t, format!("moment-see-{kind}"), move |_, _| crate::pages::nakar(&["desktop", "moment", &see]))); }
        line
    }).collect();
    if !moments.is_empty() { out.push(whole(section_with(s, "moments", &say("Its full-screen moments"), String::new(), vec![], moments))); }

    let spare: Vec<&Value> = all_of(&s.area("widgets")["catalog"]).iter().filter(|w| placed(th, &w["use"]).is_none()).collect();
    if !spare.is_empty() {
        let n = ((room - 14.0 + GUTTER) / (220.0 + GUTTER)).floor().max(1.0);
        let w = ((room - 14.0 - GUTTER * (n - 1.0)) / n).floor();
        let mut grid = row().w_full().flex_wrap().gap(GUTTER);
        for i in &spare {
            let (use_, id) = (word(&i["use"]), id.clone());
            let name = word(&i["name"]);
            grid = grid.child(col().key(format!("add-{use_}")).role("button").label(fill("Add %1", &[&name])).focusable(true).w(w).padding(10.0).gap(8.0).radius(14.0).hover(t.ink(0.06)).focus_ring(2.0, 0.0, t.accent).cursor(Cursor::Pointer)
                .on_press(move |s: &mut App| put(s, &id, &use_, json!({"enabled": true}))).child(photo(s, i, w - 20.0, 100.0))
                .child(row().w_full().gap(8.0).center_y().child(col().grow(1.0).min_w(0.0).flex_basis(0.0).child(text(name).font(font(13.5, 580.0)).color(t.text).truncate().a11y_hidden()).child(quiet(t, origin(i, th)).truncate())).child(icon("plus", 16.0, t.accent_text))));
        }
        out.push(whole(section_with(s, "add", &say("Add to this theme"), spare.len().to_string(), vec![], vec![grid])));
    }
    out
}
/// A switch by itself, for rows with more buttons.
fn knob(s: &App, key: String, name: &str, on: bool, act: impl Fn(&mut App) + 'static) -> El {
    let t = &s.theme;
    el().key(key).role("switch").label(name.to_owned()).checked(on).focusable(true).size(38.0, 22.0).radius(11.0).cursor(Cursor::Pointer).fill(if on { t.accent } else { t.ink(0.16) }).focus_ring(2.0, 2.0, t.accent).on_press(act)
        .child(el().size(18.0, 18.0).radius(9.0).fill(if on { t.on_accent } else { rune::Color::WHITE }).absolute(if on { 18.0 } else { 2.0 }, 2.0))
}
/// What a widget lets one choose, from its own card (widget.json).
fn option(s: &App, theme: &str, use_: &str, q: &Value, o: &Value, room: f32) -> El {
    let p = Page { s, area: "widget", room: room * 2.0 };
    let id = word(&o["id"]);
    let now = Some(&q["options"][&id]).filter(|v| !v.is_null()).unwrap_or(&o["default"]).clone();
    let (label, key) = (word(&o["label"]), format!("opt-{use_}-{id}"));
    let (values, theme, use_) = (q["options"].as_object().cloned().unwrap_or_default(), theme.to_owned(), use_.to_owned());
    let set = move |s: &mut App, v: Value| { let mut all = values.clone(); all.insert(id.clone(), v); put(s, &theme, &use_, json!({"options": all})); };
    match o["type"].as_str() {
        Some("toggle") => { let on = now == true; switch(s, &key, &label, "", on, move |s, _| set(s, json!(!on))) }
        Some("choice") => p.seg_with(&key, &label, all_of(&o["choices"]).iter().map(|c| (c["id"].clone(), word(&c["label"]))).collect(), now, set),
        Some("number") => {
            let (lo, hi, by) = (num(&o["min"]), o["max"].as_f64().unwrap_or(100.0) as f32, o["step"].as_f64().unwrap_or(1.0) as f32);
            let to = move |v: f32| ((lo + v * (hi - lo)) / by).round() * by;
            let v = num(&now);
            let shown = s.held(&key).map_or(v, to);
            field(s, &label, "").child(value(&s.theme, format!("{}", (shown * 100.0).round() / 100.0))).child(Slider::new(key, label, (v - lo) / (hi - lo), 120.0).go(s, move |s, v| set(s, json!((to(v) as f64 * 1000.0).round() / 1000.0))))
        }
        _ => {
            // Text is asked in a form: it is saved when it is accepted
            let is = word(&now);
            let title = label.clone();
            let set = std::rc::Rc::new(set);
            field(s, &label, &is).child(Button::word(say("Change")).go(&s.theme, key, move |s, _| {
                let set = set.clone();
                s.form = Some(Form::new(title.clone(), String::new(), say("Save"), move |s, _| { let v = s.form.as_ref().map_or(String::new(), |f| f.get(0).to_owned()); crate::forms::close(s); set(s, json!(v)); }).entry(title.clone(), &is));
            }))
        }
    }
}

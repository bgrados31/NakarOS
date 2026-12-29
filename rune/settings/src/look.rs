//! Appearance, Desktop and bar, Windows, Notifications.
use crate::{App, parts::*, pictures::{FILMS, film}, rows::*, words::{fill, percent, said, say}};
use rune::{El, FileDialogOptions, SurfaceFit, col, el, row, text};
use serde_json::{Value, json};

fn nums(all: &[i64], word: impl Fn(i64) -> String) -> Choices { all.iter().map(|n| (json!(n), word(*n))).collect() }

/// Pictures to choose one, as many as fit side by side.
pub fn gallery(s: &App, key: &str, wide: f32, want: f32, ratio: f32, all: Vec<(Value, String, String)>, now: &Value, act: impl Fn(&mut App, Value) + Clone + 'static) -> El {
    let t = &s.theme;
    let n = ((wide + GUTTER) / (want + GUTTER)).floor().max(2.0);
    let w = ((wide - GUTTER * (n - 1.0)) / n).floor();
    let h = (w * ratio).round();
    let mut r = row().key(key.to_owned()).role("radiogroup").w_full().flex_wrap().gap(GUTTER).focus_group();
    for (i, (id, name, file)) in all.into_iter().enumerate() {
        let on = id == *now;
        let act = act.clone();
        let mut shot = el().w_full().h(h).radius(14.0).fill(t.ink(0.07));
        if let Some(px) = s.pictures.file(&file, w, h) { shot = shot.pixels_fit(&px, SurfaceFit::Fill); }
        r = r.child(col().key(format!("{key}-{i}")).role("radio").label(name.clone()).checked(on).focusable(true).w(w).gap(6.0).radius(14.0).cursor(rune::Cursor::Pointer)
            .focus_ring(2.0, 2.0, t.accent).on_press(move |s: &mut App| act(s, id.clone()))
            .child(shot.children(film(&file).then(|| rune::row().absolute(8.0, 8.0).size(26.0, 26.0).center().radius(13.0).fill(rune::Color::BLACK.alpha(0.45)).child(icon("play", 13.0, rune::Color::WHITE)))).border(if on { 3.0 } else { 1.0 }, if on { t.accent } else { t.ink(0.1) }))
            .child(text(name).font(font(12.5, if on { 660.0 } else { 540.0 })).color(if on { t.accent_text } else { t.text }).truncate().a11y_hidden()));
    }
    r
}

pub fn appearance(s: &App, room: f32) -> Vec<El> {
    let p = Page { s, area: "appearance", room };
    if p.all().is_null() { return vec![]; }
    let theme = p.list("/themes").iter().find(|t| t["path"] == *p.at("/activeTheme"));
    let now = p.text("/wallpaper").to_owned();
    let mut walls: Vec<(Value, String, String)> = theme.and_then(|t| t["wallpapers"].as_array()).into_iter().flatten().map(|w| {
        let file = if s.theme.dark { w["night"].as_str().filter(|n| !n.is_empty()).or(w["day"].as_str()) } else { w["day"].as_str() };
        (json!(format!("theme:{}", w["id"].as_str().unwrap_or(""))), w["name"].as_str().unwrap_or("").to_owned(), file.unwrap_or("").to_owned())
    }).collect();
    if now.starts_with('/') { walls.push((json!(now), now.rsplit('/').next().unwrap_or("").to_owned(), now.clone())); }
    let is = if now.is_empty() { walls.first().map_or(Value::Null, |w| w.0.clone()) } else { json!(now) };
    let mut all = vec![whole(p.sec_with("background", "Wallpaper", "", vec![p.tool("own-wall", "image", "Choose image", |_, tx| {
        let kinds = vec![(say("Images"), ["png", "jpg", "jpeg", "webp", "avif"].iter().chain(FILMS).map(|e| (*e).to_owned()).collect())];
        tx.open_file(FileDialogOptions { title: say("Choose wallpaper"), filters: kinds, ..Default::default() }, |s: &mut App, got, _| if let Ok(Some(f)) = got { s.stage("appearance", "/wallpaper", json!(f)); });
    })], vec![wide(gallery(s, "walls", room - 34.0, 190.0, 0.58, walls, &is, |s, v| s.stage("appearance", "/wallpaper", v)))]))];

    let turn = if p.on("/rotateEnabled", false) { p.at("/rotateMinutes").clone() } else { json!(0) };
    let colors = vec![
        p.seg("/mode/mode", "Mode", of(&[("light", "Light"), ("dark", "Dark"), ("auto", "Auto")]), json!("light")),
        p.seg("/level", "Visual level", of(&[("auto", "Auto"), ("complete", "High"), ("balanced", "Medium"), ("light", "Lightweight")]), json!("auto")),
        p.tog("/transparency", "Transparency & glass", "Turn off to save battery", true),
        p.seg_with("/rotate", "Change it by itself", vec![(json!(0), say("No")), (json!(30), say("30 min")), (json!(60), say("1 h")), (json!(120), say("2 h"))], turn, |s, v| {
            let on = v != 0;
            s.stage("appearance", "/rotateEnabled", json!(on));
            if on { s.stage("appearance", "/rotateMinutes", v); }
        }),
    ];
    let names = p.at("/cursorThemeNames");
    let cursors: Choices = p.list("/cursorThemes").iter().take(24).filter_map(Value::as_str).map(|c| (json!(c), names[c].as_str().unwrap_or(c).to_owned())).collect();
    let letters = vec![
        p.sli("/fontSize", "Text size", (8.0, 20.0, 1.0), 10.0, false, |v| fill("%1 pt", &[&format!("{v:.0}")])),
        p.choose("/cursorTheme", "Cursor theme", cursors, json!("breeze_cursors")),
        p.seg("/cursorSize", "Cursor size", nums(&[24, 32, 40, 48], |n| n.to_string()), json!(24)),
    ];
    all.push(pair(room, p.sec("mode", "Colors and effects", colors), p.sec("lyrics", "Text and cursor", letters)));

    let locks = s.area("locks");
    let mut rows = vec![];
    let there: Choices = locks["locks"].as_array().into_iter().flatten().map(|l| (l["id"].clone(), l["name"].as_str().unwrap_or("").to_owned())).collect();
    if !there.is_empty() {
        rows.push(p.choose_with("/lock", "Lock screen", there, locks["lock"].clone(), |s, v| {
            let id = v.as_str().unwrap_or("").trim_start_matches("own:").to_owned();
            s.run(&["desktop", "gallery", "lock", &id], |s, got| match got {
                Ok(_) => { s.notice(say("Lock screen changed. You’ll see it the next time you lock"), false); s.look_at("locks"); }
                Err(_) => s.notice(say("Could not complete action"), true),
            });
        }));
    }
    let saver = s.area("saver");
    let set = |s: &mut App, what: &'static str, v: Value| {
        if let Some(a) = s.real.get_mut("saver") { a[what] = v.clone(); }
        s.lay("saver");
        s.run(&["desktop", "saver", "set", &json!({what: v}).to_string()], |s, got| if got.is_err() { s.notice(say("Could not complete action"), true); s.look_at("saver"); });
    };
    let mut tools = vec![];
    if saver["present"] == true {
        tools.push(p.tool("see-saver", "eye", "See the screensaver", |s, _| s.run(&["desktop", "saver", "try"], |_, _| {})));
        let on = saver["on"] == true;
        rows.push(switch(s, "saver-on", &say("Screensaver"), &say("What the theme shows while nobody is there"), on, move |s, _| set(s, "on", json!(!on))));
        if on {
            let all: Vec<_> = saver["choices"].as_array().into_iter().flatten().map(|c| (c["id"].clone(), c["name"].as_str().unwrap_or("").to_owned(), c["picture"].as_str().unwrap_or("").to_owned())).collect();
            if !all.is_empty() {
                rows.push(wide(gallery(s, "savers", room - 34.0, 150.0, 0.56, all, &saver["choice"], |s, v| {
                    let id = v.as_str().unwrap_or("").to_owned();
                    if let Some(a) = s.real.get_mut("saver") { a["choice"] = v; }
                    s.lay("saver");
                    s.run(&["desktop", "saver", "choose", &id], |s, got| if got.is_err() { s.notice(say("Could not complete action"), true); });
                })));
            }
            let wait = nums(&[60, 120, 300, 600, 1800], |n| fill("%1 min", &[&(n / 60).to_string()]));
            rows.push(p.seg_with("/wait", "After", wait, saver["wait"].clone(), move |s, v| set(s, "wait", v)));
            rows.push(p.seg_with("/always", "When", vec![(json!(false), say("While kept awake")), (json!(true), say("Always"))], json!(saver["always"] == true), move |s, v| set(s, "always", v)));
        }
    }
    if !rows.is_empty() { all.push(whole(p.sec_with("lock", "Lock screen and screensaver", "", tools, rows))); }
    all
}

pub fn desktop(s: &App, room: f32) -> Vec<El> {
    let p = Page { s, area: "desktop", room };
    if p.all().is_null() { return vec![]; }
    vec![pair(room, p.sec("bar", "Top bar", vec![
        p.tog("/bar/visible", "Show top bar", "", true),
        p.seg("/bar/edge", "Position", of(&[("top", "Top"), ("bottom", "Bottom")]), json!("top")),
        p.tog("/bar/autoHide", "Auto-hide", "Makes room for maximized windows", false),
        p.tog("/bar/blend", "Blend with maximized windows", "Takes their color, their title and their buttons", true),
    ]), p.sec("dock", "App dock", vec![
        p.tog("/dock/visible", "Show dock", "", true),
        p.seg("/dock/edge", "Edge", of(&[("bottom", "Bottom"), ("left", "Left"), ("right", "Right")]), json!("bottom")),
        p.tog("/dock/autoHide", "Auto-hide", "", false),
        p.tog("/dock/yields", "Hide with maximized windows", "It comes back at the edge of the screen", true),
        p.tog("/dock/showRunning", "Show running apps", "", true),
    ]))]
}

pub fn windows(s: &App, room: f32) -> Vec<El> {
    let p = Page { s, area: "windows", room };
    if p.all().is_null() { return vec![]; }
    let corner = |at: &'static str, name: &str| {
        let mut all = vec![(json!("none"), said("None", "corner"))];
        all.extend(of(&[("overview", "Overview"), ("showDesktop", "Show desktop"), ("lock", "Lock screen"), ("krunner", "Quick search"), ("activities", "Activities"), ("launcher", "App launcher")]));
        p.choose(at, name, all, json!("none"))
    };
    vec![
        pair(room, p.sec("mosaic", "Tiling & edges", vec![
            p.tog("/tiling/enabled", "Snap when dragging to screen edges", "Splits the screen into halves or quarters", true),
            p.tog("/tiling/maximizeOnTop", "Maximize when dragged to top", "", true),
            p.sli("/tiling/snapZone", "Snap zone", (0.0, 32.0, 1.0), 10.0, false, |v| fill("%1 px", &[&format!("{v:.0}")])),
        ]), p.sec("desktops", "Virtual desktops", vec![
            p.seg("/desktops/count", "Number of desktops", nums(&[1, 2, 3, 4, 6], |n| n.to_string()), json!(2)),
            p.seg("/desktops/rows", "Rows", nums(&[1, 2, 3, 4], |n| n.to_string()), json!(1)),
        ])),
        pair(room, p.sec("corners", "Hot corners", vec![
            corner("/corners/topLeft", "Top left"), corner("/corners/topRight", "Top right"),
            corner("/corners/bottomLeft", "Bottom left"), corner("/corners/bottomRight", "Bottom right"),
        ]), p.sec("behavior", "Behavior", vec![
            p.choose("/behavior/focusPolicy", "Window focus", of(&[("click", "On click"), ("hover", "On hover"), ("strictHover", "Only the window under the pointer")]), json!("click")),
            p.choose("/behavior/titlebarDoubleClick", "Titlebar double-click", of(&[("maximize", "Maximize"), ("minimize", "Minimize"), ("lower", "Send to back"), ("none", "Do nothing")]), json!("maximize")),
            p.choose("/behavior/placement", "When opening a window", of(&[("smart", "Smart (dodge windows)"), ("centered", "Centered"), ("maximized", "Maximized")]), json!("smart")),
            p.tog("/behavior/raiseOnClick", "Raise on click", "", true),
        ])),
    ]
}

pub fn notifications(s: &App, room: f32) -> Vec<El> {
    let p = Page { s, area: "notifications", room };
    if p.all().is_null() { return vec![]; }
    let mut quiet_ = vec![
        p.tog("/dnd", "Do not disturb", "Silences all notifications", false),
        p.tog("/scheduleEnabled", "Turn on by schedule", "", false),
    ];
    if p.on("/scheduleEnabled", false) { quiet_.push(p.hours("/scheduleFrom", "/scheduleTo")); }
    quiet_.push(p.tog("/dndFullscreen", "Mute in fullscreen", "While watching videos or playing games", true));
    quiet_.push(p.tog("/dndMirroring", "Mute while screen sharing", "", true));
    let mut all = vec![pair(room, p.sec("dnd", "Do not disturb", quiet_), p.sec("how", "How notifications appear", vec![
        p.choose("/position", "Position", of(&[("topRight", "Top right"), ("topLeft", "Top left"), ("bottomRight", "Bottom right"), ("bottomLeft", "Bottom left")]), json!("topRight")),
        p.seg("/timeoutSec", "Duration", nums(&[3, 5, 8, 12], |n| fill("%1 s", &[&n.to_string()])), json!(5)),
        p.seg("/showOnLock", "On lock screen", of(&[("hidden", "Hide"), ("summary", "Title only"), ("full", "Everything")]), json!("hidden")),
        p.tog("/sounds", "Notification sounds", "", true),
    ]))];
    let apps = p.list("/apps");
    if !apps.is_empty() {
        let want = crate::search::fold(s.typed("notice-apps"));
        let two = room >= 760.0;
        let w = if two { ((room - 14.0 - GUTTER) / 2.0).floor() } else { room - 14.0 };
        let mut grid = row().key("notice-list").w_full().flex_wrap().gaps(0.0, GUTTER);
        let mut n = 0;
        for a in apps {
            let (id, name) = (a["id"].as_str().unwrap_or("").to_owned(), a["name"].as_str().unwrap_or(""));
            if !crate::search::fold(&format!("{name} {id}")).contains(&want) { continue; }
            n += 1;
            let on = a["enabled"] != false;
            let key = format!("notice-{id}");
            let title = if name.is_empty() { id.clone() } else { name.to_owned() };
            let r = switch(s, &key, &title, "", on, move |s, _| s.stage_one("notifications", "/apps", ("id", id.clone(), "enabled"), json!(!on), json!({"app": {"id": id, "enabled": !on}})));
            grid = grid.child(row().w(w).gap(0.0).center_y().child(el().pl(10.0).child(badge(s, a["icon"].as_str().unwrap_or(""), name))).child(r.shrink().min_w(0.0)));
        }
        all.push(whole(p.sec_with("apps", "By app", n.to_string(), vec![], vec![wide(typing(s, "notice-apps", &say("Search apps…"), "search")), grid])));
    }
    let _ = percent;
    all
}

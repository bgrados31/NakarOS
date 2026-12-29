//! Its four pages, each with one thing to decide.
use crate::*;
use rune::Cursor;
use serde_json::json;

/// What almost everybody installs on the first day: its name in the store, its sign, how it is called and what it is for.
const PROGRAMS: [(&str, &str, &str, &str); 9] = [
    // untranslated: from here (the last of each line goes through say)
    ("com.discordapp.Discord", "headset", "Discord", "Talk with your people"),
    ("com.valvesoftware.Steam", "gamepad", "Steam", "Your games"),
    ("com.spotify.Client", "music", "Spotify", "Music online"),
    ("com.rtosta.zapzap", "phone", "WhatsApp", "It is called ZapZap"),
    ("org.libreoffice.LibreOffice", "sheet", "LibreOffice", "Instead of Office"),
    ("org.kde.krita", "brush", "Krita", "Draw and paint"),
    ("org.gimp.GIMP", "wand", "GIMP", "Instead of Photoshop"),
    ("com.obsproject.Studio", "camera", "OBS Studio", "Record and stream"),
    ("us.zoom.Zoom", "people", "Zoom", "Classes and meetings"),
    // untranslated: to here
];

/// The keys, by the names they have printed on them.
const MOVE: [&str; 5] = ["Win", "Alt Tab", "Win Tab", "Win ←", "Alt F4"]; // untranslated
const DAY: [&str; 5] = ["Win E", "Win Shift S", "Win V", "Win .", "Win L"]; // untranslated
pub fn view(s: &App, room: f32) -> Vec<El> {
    match s.step { 0 => mode(s, room), 1 => background(s, room), 2 => programs(s, room), _ => guide(s, room) }
}
fn head(s: &App, room: f32, name: String, about: &str) -> El {
    col().w_full().gap(4.0).child(text(name).role("heading").font(title_font(s, if room < 590.0 { 24.0 } else { 30.0 })).color(s.theme.text).wrap()).child(text(say(about)).font(font(15.0, 500.0)).color(s.theme.muted).wrap())
}

/// A desktop in small, in the colors of one of the two modes.
fn mini(s: &App, night: bool, w: f32, h: f32) -> El {
    let t = &s.theme;
    let c = |k: &str| s.look[if night { "darkColors" } else { "lightColors" }][k].as_str().and_then(hex).unwrap_or(t.ink(0.2));
    let file = [if night { "wallpaperNight" } else { "wallpaper" }, "wallpaper"].iter().map(|k| word(&s.look[*k])).find(|f| !f.is_empty()).unwrap_or("");
    let bit = |x: f32, y: f32, w: f32, h: f32, c: Color| el().absolute(x.round(), y.round()).size(w.round(), h).radius(h / 2.0).fill(c);
    let mut e = el().size(w, h).radius(14.0).clip_rounded(14.0).fill(t.ink(0.07));
    if let Some(px) = s.pictures.file(file, w, h) { e = e.pixels_fit(&px, SurfaceFit::Fill); }
    let bar = c("surface").alpha(0.85);
    let (ww, wh) = ((w * 0.56).round(), (h * 0.5).round());
    e.child(bit(10.0, 8.0, w * 0.16, 9.0, bar)).child(bit(w * 0.8 - 10.0, 8.0, w * 0.2, 9.0, bar))
        .child(el().absolute(((w - ww) / 2.0).round(), ((h - wh) / 2.0).round() - 2.0).size(ww, wh).radius(9.0).fill(c("surface")).shadow(2.0, 10.0, Color::BLACK.alpha(0.16))
            .child(bit(10.0, 10.0, ww * 0.4, 7.0, c("text"))).child(bit(10.0, 24.0, ww * 0.7, 5.0, c("muted").alpha(0.6))).child(bit(ww - 43.0, wh - 20.0, 34.0, 11.0, c("accent"))))
        .child(bit(w * 0.33, h - 20.0, w * 0.34, 13.0, bar))
}

fn mode(s: &App, room: f32) -> Vec<El> {
    let t = &s.theme;
    let (n, one) = columns(room, 240.0, 1.0);
    let n = n.min(3);
    let one = if n == 3 { ((room - 2.0 * GUTTER) / 3.0).floor() } else { one };
    let tall = if n == 1 { 120.0 } else { ((one - 24.0) * 0.74).round().min(260.0) };
    let cards = [("light", "Light", "Bright, for daytime"), ("dark", "Dark", "Black, easy on the eyes"), ("auto", "Automatic", "Darkens only at night")].into_iter().map(|(id, name, what)| {
        let on = s.mode == id;
        let shot = match id {
            "auto" => row().gap(6.0).child(mini(s, false, ((one - 30.0) / 2.0).floor(), tall)).child(mini(s, true, ((one - 30.0) / 2.0).floor(), tall)),
            _ => row().child(mini(s, id == "dark", one - 24.0, tall)),
        };
        slab(s).key(format!("mode-{id}")).role("radio").label(say(name)).checked(on).focusable(true).w(one).cursor(Cursor::Pointer).hover(t.panel.alpha(0.9)).focus_ring(2.0, 2.0, t.accent).border(if on { 2.0 } else { 1.0 }, if on { t.accent } else { t.ink(0.07) })
            .on_press(move |s: &mut App| s.set_mode(id))
            .child(col().w(one).padding(12.0).gap(12.0).child(shot).child(row().w_full().px(4.0).gap(12.0).center_y()
                .child(col().grow(1.0).min_w(0.0).shrink().gap(1.0).child(text(say(name)).font(font(15.0, 660.0)).color(t.text).truncate().a11y_hidden()).child(quiet(t, say(what)).truncate()))
                .child(row().size(22.0, 22.0).center().radius(11.0).fill(if on { t.accent } else { t.ink(0.0) }).border(if on { 0.0 } else { 1.5 }, t.ink(0.25)).children(on.then(|| icon("check", 14.0, t.on_accent))))))
    });
    let hello = if s.person.is_empty() { say("Hello") } else { fill("Hello, %1", &[&s.person]) };
    vec![head(s, room, hello, "Make it yours in a minute. Changes apply right away, and you can change everything later in Settings."),
        row().key("modes").role("radiogroup").w(room).flex_wrap().gap(GUTTER).children(cards)]
}

fn background(s: &App, room: f32) -> Vec<El> {
    let mut all: Vec<Shot> = list(&s.look["wallpapers"]).iter().map(|w| (json!(format!("theme:{}", word(&w["id"]))), word(&w["name"]).to_owned(), word(&w["day"]).to_owned(), if w["night"] == w["day"] { String::new() } else { word(&w["night"]).to_owned() })).collect();
    if !s.own.is_empty() { all.push((json!(s.own), say("Your picture"), s.own.clone(), String::new())); }
    let now = if s.wallpaper.is_empty() { all.first().map_or(Value::Null, |w| w.0.clone()) } else { json!(s.wallpaper) };
    let own = Button { word: say("Use one of my photos"), soft: true, ..Button::sign("photos", say("Use one of my photos")).size(40.0) };
    vec![head(s, room, say("Choose your wallpaper"), "The ones with a circle change by themselves in dark mode."),
        gallery(s, "walls", room, 240.0, 0.56, all, &now, |s, v| s.set_wallpaper(word(&v))),
        row().child(own.go(s, "own", |_, _| nakar(&["app", "gallery"])))]
}

fn programs(s: &App, room: f32) -> Vec<El> {
    let t = &s.theme;
    let (_, one) = columns(room, 260.0, 1.0);
    let cards = PROGRAMS.iter().map(|(id, sign, name, what)| {
        slab(s).key(format!("program-{id}")).role("button").label((*name).to_owned()).focusable(true).size(one, 72.0).radius(22.0).hover(t.panel.alpha(0.9)).cursor(Cursor::Pointer).focus_ring(2.0, 2.0, t.accent)
            .on_press(move |_: &mut App| nakar(&["app", "store", &format!("appstream:{id}")]))
            .child(row().size(one, 72.0).px(12.0).gap(12.0).center_y().child(row().size(48.0, 48.0).center().radius(14.0).fill(t.soft()).child(icon(sign, 24.0, t.accent_text)))
                .child(col().grow(1.0).min_w(0.0).shrink().gap(1.0).child(text((*name).to_owned()).font(font(14.5, 640.0)).color(t.text).truncate().a11y_hidden()).child(quiet(t, say(what)).truncate()))
                .child(icon("forward", 16.0, t.muted)))
    });
    let store = Button { word: say("Open the store"), soft: true, ..Button::sign("store", say("Open the store")).size(36.0) }.go(s, "store", |_, _| nakar(&["app", "store"]));
    let (name, hint) = (say("Type its name in the store"), say("If it isn't available here, it tells you what to use instead."));
    let other = if room >= 590.0 { vec![field(s, &name, &hint).child(store)] } else { vec![field(s, &name, ""), row().w_full().px(10.0).child(quiet(t, hint).wrap()), row().w_full().px(10.0).py(6.0).child(store)] };
    vec![head(s, room, say("Your programs"), "Programs come from the store here, no searching the web. Pick one to see its page."),
        row().w(room).flex_wrap().gap(GUTTER).children(cards), whole(section(s, &say("Used something else on Windows?"), String::new(), other))]
}

fn guide(s: &App, room: f32) -> Vec<El> {
    let keys = |name: &str, all: &str| field(s, &say(name), "").child(caps(&s.theme, &all.split(' ').map(say).collect::<Vec<_>>()));
    vec![head(s, room, say("Almost everything is where you expect"), "The same keys as on Windows. Win is the one with its logo."),
        pair(room, section(s, &say("Getting around"), String::new(), vec![keys("Open Start and search", MOVE[0]), keys("Switch windows", MOVE[1]), keys("See all windows", MOVE[2]), keys("Snap the window to one side", MOVE[3]), keys("Close the window", MOVE[4])]),
            section(s, &say("Everyday"), String::new(), vec![keys("Your files", DAY[0]), keys("Capture part of the screen", DAY[1]), keys("What you copied", DAY[2]), keys("Emoji and symbols", DAY[3]), keys("Lock the computer", DAY[4])]))]
}

//! Mascot: Nako on its stage, how it looks and is, how it sounds, what it hears and tells, and its accounts.
use crate::{App, forms::Form, nako::{Do, still, tone}, parts::*, place::size, rows::*, words::{fill, percent, said, say}};
use rune::{Align, Cursor, El, FileDialogOptions, col, el, row, text};
use serde_json::{Value, json};
use std::{io::{BufRead, BufReader, Write}, process::{Command, Stdio}};

const AREA: &str = "mascot";
fn word(v: &Value) -> String { v.as_str().unwrap_or("").to_owned() }
fn all_of(v: &Value) -> &[Value] { v.as_array().map_or(&[], Vec::as_slice) }
fn name(s: &App) -> String { s.area(AREA)["name"].as_str().filter(|n| !n.is_empty()).unwrap_or("Nako").to_owned() } // untranslated
fn on(s: &App) -> bool { s.area(AREA)["enabled"] != false }
fn bin() -> Command { Command::new(std::env::var_os("NAKAR_BIN").unwrap_or_else(|| "nakar".into())) }

pub fn load(s: &mut App) { for what in ["voice", "agent", "memories"] { reload(s, what); } }
/// What the engine of Settings does not know: `nakar voice state`, `nakar agent state` and `nakar memories list`.
fn reload(s: &mut App, what: &'static str) {
    let (args, area): (&[&str], _) = match what { "voice" => (&["voice", "state"], "nako-voice"), "agent" => (&["agent", "state"], "nako-agent"), _ => (&["memories", "list"], "nako-memories") };
    s.run(args, move |s, got| if let Ok(v) = got { s.set_area(area, v); });
}
/// To change something and see Nako like it.
fn put(s: &mut App, at: &str, v: Value, how: Option<Do>) {
    s.stage(AREA, at, v);
    if on(s) && let Some(d) = how { s.nako.play(d); }
}
fn hear(s: &mut App) {
    let c = s.area(AREA)["chirp"].clone();
    if c["on"] == false { return; }
    let what = json!({"text": fill("Hi! I'm %1. How do I sound?", &[&name(s)]), "style": c["style"].as_str().unwrap_or("drop"), "shade": c["pitch"].as_f64().unwrap_or(1.0), "volume": c["volume"].as_f64().unwrap_or(0.6)});
    crate::pages::nakar(&["voice", "chat", &what.to_string()]);
    if !on(s) { return; }
    s.nako.play(Do::Nod);
    s.nako.talk(true);
    s.talks += 1;
    let (n, Some(h)) = (s.talks, s.handle.clone()) else { return };
    std::thread::spawn(move || { std::thread::sleep(std::time::Duration::from_millis(1700)); h.update_if(move |s, _| { if s.talks == n { s.nako.talk(false); } false }); });
}
fn read_aloud(s: &mut App, one: Option<String>) {
    let v = &s.area(AREA)["voice"];
    let mut what = json!({"say": fill("Hi! I’m %1", &[&name(s)]), "voice": one.clone().map_or_else(|| v["id"].clone(), Value::from), "tone": v["pitch"].as_f64().unwrap_or(1.25), "speed": v["speed"].as_f64().unwrap_or(1.0)});
    if one.is_none() && v["service"]["kind"].as_str().is_some_and(|k| !k.is_empty()) { what["service"] = v["service"].clone(); }
    crate::pages::nakar(&["voice", "say", &what.to_string()]);
    if on(s) { s.nako.play(Do::Greet); }
}
/// What has just been downloaded or added is used at once: it is not a change that waits.
fn use_voice(s: &mut App, id: &str, label: &str) { s.now("mascot.apply", json!({"voice": {"id": id}}), say(label)); }
fn download(s: &mut App, id: String) {
    if !s.view("nako-down").is_empty() { return; }
    s.set("nako-down", &id);
    s.set("nako-so-far", "0");
    let Some(h) = s.handle.clone() else { return };
    std::thread::spawn(move || {
        let done = bin().args(["voice", "download", &id]).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().and_then(|mut c| {
            for l in c.stdout.take().into_iter().flat_map(|o| BufReader::new(o).lines()).map_while(Result::ok) {
                let v: Value = serde_json::from_str(&l).unwrap_or_default();
                let (got, all) = (v["sofar"].as_f64().unwrap_or(0.0), v["total"].as_f64().unwrap_or(0.0));
                if all > 0.0 { h.update_if(move |s: &mut App, _| { let p = format!("{:.0}", got * 100.0 / all); let new = s.view("nako-so-far") != p; s.set("nako-so-far", &p); new }); }
            }
            c.wait_with_output()
        });
        h.update(move |s, _| {
            s.set("nako-down", "");
            reload(s, "voice");
            match done {
                Ok(o) if o.status.success() => {
                    if id == "ear" { s.notice(say("Speech recognition downloaded"), false); }
                    else if s.area(AREA)["voice"]["id"].as_str().unwrap_or("").is_empty() { use_voice(s, &id, "Voice downloaded"); } else { s.notice(say("Voice downloaded"), false); }
                }
                got => { let e = got.map(|o| String::from_utf8_lossy(&o.stderr).trim().to_owned()).unwrap_or_default(); s.notice(if e.is_empty() { say("Download failed") } else { e }, true); }
            }
        });
    });
}
fn remove(s: &mut App, id: String) {
    s.run(&["voice", "remove", &id.clone()], move |s, got| {
        reload(s, "voice");
        match got {
            Ok(_) if s.area(AREA)["voice"]["id"] == id.as_str() => use_voice(s, "", "Voice removed"),
            Ok(_) => s.notice(say(if id == "ear" { "Speech recognition removed" } else { "Voice removed" }), false),
            Err(e) => s.notice(if e.is_empty() { say("Couldn't remove") } else { e }, true),
        }
    });
}
/// The key goes in by the door of the program, never among its arguments, where anyone could read it.
fn keep_key(s: &mut App, key: String) {
    let Some(h) = s.handle.clone() else { return };
    std::thread::spawn(move || {
        let none = key.is_empty();
        let ok = bin().args(["voice", "key"]).stdin(Stdio::piped()).stdout(Stdio::null()).spawn().and_then(|mut c| {
            if let Some(mut i) = c.stdin.take() { i.write_all(key.as_bytes())?; }
            c.wait()
        }).is_ok_and(|r| r.success());
        h.update(move |s: &mut App, _| {
            crate::forms::close(s);
            reload(s, "voice");
            s.notice(say(if !ok { "Could not save API key" } else if none { "API key deleted" } else { "API key saved" }), !ok);
        });
    });
}

fn unless(ok: bool, e: El) -> El { if ok { e } else { e.opacity(0.45).inert().disabled(true) } }

/// Choices with a drawing, as many as fit side by side.
pub fn tiles(s: &App, key: &str, room: f32, n: usize, tall: f32, all: Vec<(Value, String, El)>, now: &Value, act: impl Fn(&mut App, Value) + Clone + 'static) -> El {
    let t = &s.theme;
    let w = ((room - 8.0 * (n as f32 - 1.0)) / n as f32).floor();
    let mut r = row().key(key.to_owned()).role("radiogroup").w_full().flex_wrap().gap(8.0).focus_group();
    for (i, (id, name, shot)) in all.into_iter().enumerate() {
        let on = id == *now;
        let act = act.clone();
        r = r.child(col().key(format!("{key}-{i}")).role("radio").label(name.clone()).checked(on).focusable(true).size(w, tall).center().gap(4.0).radius(14.0).cursor(Cursor::Pointer)
            .fill(if on { t.soft() } else { t.ink(0.04) }).hover(t.ink(0.05)).border(if on { 2.0 } else { 1.0 }, if on { t.accent } else { t.ink(0.1) }).focus_ring(2.0, 2.0, t.accent)
            .on_press(move |s: &mut App| act(s, id.clone())).child(shot)
            .child(text(name).font(font(12.0, if on { 660.0 } else { 560.0 })).color(if on { t.accent_text } else { t.text }).truncate().align(Align::Center).a11y_hidden()));
    }
    wide(r)
}
/// The name of what is chosen, above its drawings.
pub fn head(s: &App, name: &str) -> El { row().w_full().h(24.0).px(10.0).center_y().child(text(say(name)).font(font(13.5, 580.0)).color(s.theme.text)) }

/// How each sound looks: falling drops, glasses, wooden bars, or a breath.
fn ripple(s: &App, style: &str, on: bool) -> El {
    let c = if on { s.theme.accent_text } else { s.theme.text };
    let (w, round, gap, tall, low): (f32, f32, f32, [f32; 6], Option<[f32; 6]>) = match style {
        "drop" => (0.0, 1.0, 3.0, [0.24, 0.34, 0.20, 0.42, 0.28, 0.5], Some([0.8, 0.55, 0.75, 0.4, 0.6, 0.16])),
        "whisper" => (6.0, 1.0, 4.0, [0.35, 0.8, 0.5, 1.0, 0.6, 0.4], None),
        "wood" => (8.0, 0.3, 2.0, [0.3, 0.3, 0.6, 0.6, 1.0, 0.45], None),
        _ => (2.0, 1.0, 7.0, [0.5, 1.0, 0.7, 0.4, 0.85, 0.3], None),
    };
    let mut r = row().h(28.0).gap(gap);
    for i in 0..6 {
        let h = (tall[i] * 28.0).max(3.0);
        let w = if low.is_some() { h } else { w };
        let y = match low { Some(l) => (28.0 - h) * l[i], None if style == "wood" => 28.0 - h, None => (28.0 - h) / 2.0 };
        r = r.child(el().size(w, 28.0).child(el().absolute(0.0, y).size(w, h).radius(round * w / 2.0).fill(c)));
    }
    r
}

fn stage(s: &App, room: f32) -> El {
    let t = &s.theme;
    let m = s.area(AREA);
    let on = on(s);
    let low = room < 520.0;
    let size: f32 = match m["size"].as_str() { Some("small") => 88.0, Some("big") => 122.0, _ => 104.0 };
    let size = if low { size.min(100.0) } else { size };
    let look = match m["look"].as_str() { Some("theme") | None => s.theme.mascot().0, Some(l) => l };
    let me = el().key("nako").role("button").label(name(s)).focusable(true).radius(24.0).focus_ring(2.0, 4.0, t.accent).cursor(Cursor::Pointer)
        .on_press(|s: &mut App| {
            if !self::on(s) { return; }
            let n = s.view("nako-turn").parse::<usize>().unwrap_or(0);
            s.set("nako-turn", &(n + 1).to_string());
            s.nako.play([Do::Greet, Do::Skip, Do::Dance, Do::Laugh, Do::Celebrate, Do::Claw][n % 6]);
        }).child(s.nako.view(size, look, tone(&s.theme, m["color"].as_str().unwrap_or("")), !on));
    let words = col().gap(2.0).grow(1.0).min_w(0.0)
        .child(text(name(s)).role("heading").font(title_font(s, 22.0)).color(t.text).truncate())
        .child(text(say(if on { "Keeps you company on your desktop. Tap to say hello." } else { "Fast asleep. Turn Nako on whenever you like." })).font(font(13.0, 500.0)).color(t.muted).wrap());
    let mut go = Button { sign: if on { "eye" } else { "sleep" }, ..Button::word(say(if on { "Active" } else { "Off" })) }.size(36.0);
    if on { go = go.filled(); }
    let go = go.go(s, "nako-on", move |s, _| { s.stage(AREA, "/enabled", json!(!on)); if !on { s.nako.play(Do::Greet); } });
    let side = row().grow(1.0).min_w(0.0).gap(12.0).center_y().child(words).child(go);
    let (w, h) = (room, if low { 248.0 } else { 206.0 });
    let look_at = move |x: f32, y: f32| [((x - if low { w / 2.0 } else { 28.0 + size * 0.65 }) / 180.0).clamp(-1.0, 1.0), ((y - 90.0) / 130.0).clamp(-1.0, 1.0)];
    let inside = if low { col().size(w, h).padding(18.0).justify_between().child(row().w_full().justify_center().child(me)).child(row().w_full().child(side)) }
        else { row().size(w, h).px(28.0).gap(24.0).center_y().child(me).child(side) };
    el().key("stage").w_full().h(h).radius(24.0).clip_rounded(24.0).fill(t.glass()).border(1.0, t.ink(0.07))
        .on_pointer_move_local(move |s: &mut App, e, _| s.nako.look(look_at(e.x, e.y)))
        .on_hover_change(|s: &mut App, on, _| if !on { s.nako.look([0.0, 0.0]) })
        .child(el().pin(Some(0.0), None, Some(0.0), Some(0.0)).h((h * 0.34).round()).fill(t.accent.alpha(if t.dark { 0.08 } else { 0.06 })))
        .child(inside)
}

fn ask_words(s: &mut App, at: &'static str, title: &str, about: &str, now: String, empty: bool) {
    let f = Form::new(say(title), if about.is_empty() { String::new() } else { say(about) }, say("Accept"), move |s, _| {
        let v = s.form.as_ref().map_or(String::new(), |f| f.get(0).trim().to_owned());
        crate::forms::close(s);
        put(s, at, json!(v), Some(Do::Greet));
    }).entry(say(title), &now);
    s.form = Some(if empty { f } else { f.when(|f| (1..=20).contains(&f.get(0).trim().chars().count())) });
}
/// Something written: it is seen, and pressed to change it.
fn written(p: &Page, at: &'static str, name: &'static str, about: &'static str, empty: bool, none: &str) -> El {
    let now = p.text(at).to_owned();
    let shown = if now.is_empty() { none.to_owned() } else { now.clone() };
    field(p.s, &say(name), &if about.is_empty() { String::new() } else { say(about) }).key(format!("nako{at}"))
        .child(Button { name: format!("{}: {shown}", say(name)), ..Button::word(shown) }.go(p.s, format!("nako{at}-go"), move |s, _| ask_words(s, at, name, about, now.clone(), empty)).max_w(p.card() * 0.5).clip_x())
}

fn birthday(p: &Page) -> El {
    let now = p.text("/birthday");
    let part = |r: std::ops::Range<usize>| now.get(r).and_then(|v| v.parse::<usize>().ok()).unwrap_or(0);
    let (month, day) = (part(0..2), part(3..5));
    let months: Vec<String> = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"].iter().map(|m| if *m == "May" { said(m, "month") } else { say(m) }).collect();
    let last = |m: usize| match m { 2 => 29, 4 | 6 | 9 | 11 => 30, _ => 31 };
    let save = |s: &mut App, m: usize, d: usize| put(s, "/birthday", json!(format!("{m:02}-{d:02}")), Some(Do::Celebrate));
    let names = months.clone();
    let mut r = field(p.s, &say("Birthday"), &say("Nako wishes you a happy birthday on this day")).key("nako-birthday")
        .child(Button::word(if day > 0 { day.to_string() } else { say("Day") }).go(p.s, "nako-day", move |s, _| {
            let m = month.max(1);
            s.open("nako-day", (1..=last(m)).map(|d| (d.to_string(), d == day)).collect(), move |s, i| save(s, m, i + 1));
        }))
        .child(Button::word(month.checked_sub(1).and_then(|m| months.get(m)).cloned().unwrap_or_else(|| say("Month"))).go(p.s, "nako-month", move |s, _| {
            s.open("nako-month", names.iter().enumerate().map(|(i, n)| (n.clone(), i + 1 == month)).collect(), move |s, i| save(s, i + 1, day.clamp(1, last(i + 1))));
        }));
    if day > 0 { r = r.child(p.bin("nako-no-day", "Clear birthday", |s, _| s.stage(AREA, "/birthday", json!("")))); }
    r
}

/// Download it, or take it away once it is there.
fn got(p: &Page, id: String, ready: bool) -> El {
    let s = p.s;
    let down = s.view("nako-down");
    if ready { return p.bin(format!("nako-bin-{id}"), "Remove", move |s, _| remove(s, id.clone())); }
    let word = if down == id { fill("%1%", &[s.view("nako-so-far")]) } else { say("Download") };
    unless(down.is_empty() || down == id, Button { sign: "download", ..Button::word(word) }.go(s, format!("nako-get-{id}"), move |s, _| download(s, id.clone())))
}

pub fn view(s: &App, room: f32) -> Vec<El> {
    let p = Page { s, area: AREA, room };
    if p.all().is_null() { return vec![]; }
    let t = &s.theme;
    let card = p.card() - 34.0;
    let me = name(s);
    let min = |v: f32| fill("%1 min", &[&format!("{v:.0}")]);

    let look = p.at("/look").as_str().unwrap_or("theme");
    let shape = |id: &str| if id == "theme" { t.mascot().0.to_owned() } else { id.to_owned() };
    let color = p.at("/color").as_str().unwrap_or("theme");
    let looks = [("theme", "Match theme"), ("soft", "Soft"), ("pixel", "Pixel")].map(|(id, w)| (json!(id), say(w), still(50.0, &shape(id), tone(&s.theme, color)))).into();
    let colors = [("theme", "From theme"), ("coral", "Coral"), ("pearl", "Pearl"), ("mint", "Mint"), ("lilac", "Lilac"), ("honey", "Honey")]
        .map(|(id, w)| (json!(id), say(w), still(38.0, &shape(look), tone(&s.theme, id)))).into();
    let one = vec![
        head(s, "Style"), tiles(s, "nako-look", card, 3, 104.0, looks, &json!(look), |s, v| put(s, "/look", v, Some(Do::Nod))),
        p.seg_with("/size", "Size", of(&[("small", "Small"), ("middle", "Medium"), ("big", "Large")]), json!(p.at("/size").as_str().unwrap_or("middle")), |s, v| put(s, "/size", v, Some(Do::Nod))),
        head(s, "Color"), tiles(s, "nako-color", card, 3, 84.0, colors, &json!(color), |s, v| put(s, "/color", v, Some(Do::Skip))),
    ];
    let two = vec![
        written(&p, "/name", "Name", "", false, &me),
        p.seg_with("/talk", "How much Nako talks", of(&[("quiet", "Quiet now"), ("little", "Quiet"), ("normal", "Normal"), ("much", "Chatty")]), json!(p.at("/talk").as_str().unwrap_or("normal")), |s, v| { let d = if v == "much" { Do::Laugh } else { Do::Nod }; put(s, "/talk", v, Some(d)) }),
        p.seg("/outings", "When to appear", of(&[("never", "Never"), ("clear", "Clear desktop"), ("always", "Always")]), json!("clear")),
        p.tog("/tricks", "Tricks", "Plays little tricks and gestures when idle", true),
        p.tog("/dress", "Dress for the occasion", "Changes hat or outfit on special dates", true),
        birthday(&p),
        p.tog("/sounds", "Little noises", "When it comes out, gets poked, gets dizzy or digs into the sand", true),
    ];

    let chirps = p.on("/chirp/on", true);
    let style = p.at("/chirp/style").as_str().unwrap_or("drop");
    let n = if card >= 400.0 { 4 } else { 2 };
    let styles = [("drop", "Drop"), ("crystal", "Glass"), ("wood", "Wood"), ("whisper", "Whisper")].map(|(id, w)| (json!(id), say(w), ripple(s, id, id == style))).into();
    let sound = vec![
        p.tog("/chirp/on", "Sound while talking", "A few soft notes as each sentence starts", true),
        unless(chirps, tiles(s, "nako-chirp", card, n, 84.0, styles, &json!(style), |s, v| { s.stage(AREA, "/chirp/style", v); hear(s); })),
        unless(chirps, p.sli_then("/chirp/pitch", "Pitch", (0.6, 1.8, 0.05), 1.0, false, |v| crate::place::number(v as f64, 2), hear)),
        unless(chirps, p.sli_then("/chirp/volume", "Volume", (0.0, 1.0, 0.05), 0.6, false, percent, hear)),
    ];

    // What it hears
    let v = s.area("nako-voice");
    let engine = v["engine"] != false;
    let ear = v["ear"]["ready"] == true;
    let bytes = v["ear"]["bytes"].as_f64().unwrap_or(0.0);
    let gone = || vec![p.note("Voice engine unavailable", "This installation does not include Nako’s voice engine.")];
    let listens = if !engine { gone() } else {
        let hint = if ear && bytes > 0.0 { fill("Ready · %1", &[&size(bytes)]) } else if ear { say("Done") } else if bytes > 0.0 { size(bytes) } else { say("Required to listen to you offline") };
        let mut mics: Choices = vec![(json!(""), say("System default"))];
        mics.extend(all_of(&s.area("sound")["inputs"]).iter().map(|i| (i["name"].clone(), i["description"].as_str().unwrap_or("").to_owned())));
        vec![
            field(s, &say("Speech recognition"), &hint).key("nako-ear").child(got(&p, "ear".into(), ear)),
            unless(ear, field(s, &say("Talk to Nako"), &say("Press Meta+H to talk to Nako")).key("nako-keys").child(p.button("nako-keys-go", "Shortcuts", |s, _| s.go("shortcuts")))),
            unless(ear, p.tog("/voice/wake", "Call by name", "The microphone stays open, everything stays on this device, and it uses about 400 MB.", false)),
            unless(ear, p.choose("/voice/mic", "Microphone", mics, json!(""))),
        ]
    };

    // What it reads
    let voices = all_of(&v["voices"]);
    let kind = p.text("/voice/service/kind");
    let reads = if !engine { gone() } else {
        let can = !kind.is_empty() || voices.iter().any(|v| v["ready"] == true);
        let mut all = vec![p.seg("/voice/talk", "When it reads", of(&[("never", "Never"), ("voice", "When I speak"), ("always", "Always")]), json!("never"))];
        for v in voices {
            let (id, ready) = (word(&v["id"]), v["ready"] == true);
            let about: Vec<String> = [v["accent"].as_str().or(v["language"].as_str()).unwrap_or("").to_owned(), v["bytes"].as_f64().filter(|b| *b > 0.0).map(size).unwrap_or_default()].into_iter().filter(|x| !x.is_empty()).collect();
            let mut r = field(s, v["name"].as_str().unwrap_or(&id), &about.join(" · ")).key(format!("nako-voice-{id}"));
            if ready {
                let mine = p.text("/voice/id") == id;
                let (a, b) = (id.clone(), id.clone());
                let pick = Button::word(say(if mine { "Selected" } else { "Choose" }));
                r = r.child((if mine { pick.filled() } else { pick }).go(s, format!("nako-pick-{id}"), move |s, _| { s.stage(AREA, "/voice/id", json!(a)); read_aloud(s, Some(a.clone())); }))
                    .child(Button::sign("play", say("Listen")).size(30.0).go(s, format!("nako-hear-{id}"), move |s, _| read_aloud(s, Some(b.clone()))));
            }
            all.push(r.child(got(&p, id, ready)));
        }
        all.push(unless(can, p.sli_then("/voice/pitch", "Pitch", (0.6, 1.8, 0.05), 1.25, false, |v| crate::place::number(v as f64, 2), |s| read_aloud(s, None))));
        all.push(unless(can, p.sli_then("/voice/speed", "Speed", (0.6, 1.6, 0.05), 1.0, false, |v| format!("{}×", crate::place::number(v as f64, 2)), |s| read_aloud(s, None))));
        all.push(field(s, &say("Add a custom voice…"), &say("Piper .onnx file with its .json beside it")).key("nako-own").child(p.button("nako-own-go", "Choose file", |_, tx| {
            tx.open_file(FileDialogOptions { title: say("Choose Piper voice (.onnx)"), filters: vec![("Piper".into(), vec!["onnx".into()])], ..Default::default() }, |s: &mut App, got, _| if let Ok(Some(f)) = got { // untranslated
                let Some(h) = s.handle.clone() else { return };
                std::thread::spawn(move || {
                    let done = bin().args(["voice", "add"]).arg(&f).output();
                    h.update(move |s, _| { reload(s, "voice"); match done {
                        Ok(o) if o.status.success() => use_voice(s, String::from_utf8_lossy(&o.stdout).trim(), "Voice added"),
                        got => { let e = got.map(|o| String::from_utf8_lossy(&o.stderr).trim().to_owned()).unwrap_or_default(); s.notice(if e.is_empty() { say("Could not add voice") } else { e }, true); }
                    } });
                });
            });
        })));
        all
    };
    let mut service = vec![
        p.seg("/voice/service/kind", "Service", vec![(json!(""), say("None")), (json!("elevenlabs"), "ElevenLabs".into()), (json!("openai"), "OpenAI".into())], json!("")),
        p.note("Privacy", "Only what Nako is about to say is sent, never what it hears."),
    ];
    if !kind.is_empty() {
        if kind == "openai" { service.push(written(&p, "/voice/service/url", "Address", "", true, &say("Not set"))); }
        service.push(written(&p, "/voice/service/voice", "Service voice", "", true, &say("Not set")));
        service.push(written(&p, "/voice/service/model", "Model", "", true, &say("Not set")));
        let has = v["key"] == true;
        let mut r = field(s, &say("API key"), &say(if has { "An API key is saved" } else { "No API key saved" })).key("nako-key").child(p.button("nako-key-go", if has { "Change" } else { "Add" }, |s, _| {
            s.form = Some(Form::new(say("API key"), String::new(), say("Save"), |s, _| { let k = s.form.as_ref().map_or(String::new(), |f| f.get(0).trim().to_owned()); keep_key(s, k); }).secret(say("API key")).when(|f| !f.get(0).trim().is_empty()));
        }));
        if has { r = r.child(p.bin("nako-key-bin", "Delete key", |s, _| keep_key(s, String::new()))); }
        service.push(r);
    }

    let breaks = p.on("/breaks/on", false);
    let tells = vec![
        p.note("Alarms and reminders", "They always ring. Remove them in Clock."),
        p.tog("/notify/battery", "Low battery", "", true), p.tog("/notify/disk", "Low disk space", "", true),
        p.tog("/notify/network", "Network changes", "", true), p.tog("/notify/devices", "Connected devices", "", true),
        p.tog("/notify/downloads", "Finished downloads", "", true), p.tog("/notify/updates", "Updates available", "", true),
        p.tog("/notify/music", "Now playing track", "", true), p.tog("/notify/weather", "Rain on the way", "Uses the city you choose in the “Weather” widget", true),
        p.tog("/away", "Tell me what happened while I was away", "Notifications and downloads you missed", true),
        p.tog("/late", "Remind if it is very late", "Reminds you to rest late at night", true),
    ];
    let mut company = vec![
        p.tog("/breaks/on", "Break reminders", "", false),
        unless(breaks, p.sli("/breaks/minutes", "How often", (15.0, 180.0, 5.0), 50.0, false, min)),
        p.sli("/focus/minutes", "Each session lasts", (10.0, 120.0, 5.0), 25.0, false, min),
        p.sli("/focus/rest", "And the break", (1.0, 30.0, 1.0), 5.0, false, min),
    ];
    let kept = all_of(&s.area("nako-memories")["memories"]);
    company.push(field(s, &say("What it remembers"), &if kept.is_empty() { say("Nothing yet. Say “remember that the key is in the drawer”") } else { String::new() }).key("nako-kept").child(value(t, if kept.is_empty() { String::new() } else { kept.len().to_string() })));
    for m in kept.iter().take(30) {
        let (id, what) = (word(&m["id"]), word(&m["text"]));
        company.push(field(s, &what, "").key(format!("nako-kept-{id}")).child(p.bin(format!("nako-forget-{id}"), "Forget", move |s, _| {
            let id = id.clone();
            s.form = Some(Form::new(say("Forget it?"), what.clone(), say("Forget"), move |s, _| s.run(&["memories", "remove", &id], |s, got| { reload(s, "memories"); s.notice(say(if got.is_ok() { "Forgotten" } else { "Couldn't remove" }), got.is_err()); })).danger());
        })));
    }

    let a = s.area("nako-agent");
    let agent = p.text("/agent/kind");
    let there = |id: &str| all_of(&a["agents"]).iter().any(|x| x["id"] == id && x["ready"] == true);
    let mut agents: Choices = vec![(json!(""), say("None"))];
    for (id, w) in [("claude", "Claude"), ("codex", "Codex")] { if there(id) || agent == id { agents.push((json!(id), w.into())); } } // untranslated
    agents.push((json!("other"), said("Other", "one")));
    let git = &a["github"];
    let linked = git["has"] == true && git["session"] == true;
    let mut accounts = vec![p.seg("/agent/kind", "Your agent", agents, json!(""))];
    if agent == "other" { accounts.push(written(&p, "/agent/command", "Command", "Receives the question on standard input", true, "ollama run llama3")); }
    accounts.push(unless(!agent.is_empty(), p.tog("/agent/ask", "Ask permission every time", "Only the phrase is sent, with no access to your files.", true)));
    accounts.push(unless(linked, p.tog("/notify/github", "Notify about my PRs", if linked { "GitHub connected. Read-only." } else if git["has"] == true { "Run gh auth login to connect your account. Read-only." } else { "Install gh and run gh auth login. Read-only." }, false)));
    if !linked {
        accounts.push(field(s, "gh auth login", &say("Run this command in the terminal and reopen Mascot")).key("nako-gh").child(Button { sign: "copy", ..Button::word(say("Copy")) }.go(s, "nako-gh-copy", |s, tx| { tx.copy("gh auth login"); s.notice(say("Command copied"), false); })));
    }

    let mut ask = vec![];
    for (i, w) in ["remind me in 10 minutes to call mom", "volume to 40", "dance", "how much battery is left"].into_iter().enumerate() {
        ask.push(field(s, &say(w), "").key(format!("nako-ask-{i}"))
            .child(Button::sign("copy", say("Copy phrase")).size(30.0).go(s, format!("nako-ask-copy-{i}"), move |s, tx| { tx.copy(&say(w)); s.notice(say("Phrase copied"), false); }))
            .child(Button::sign("play", say("Try now")).size(30.0).go(s, format!("nako-ask-go-{i}"), move |s, _| {
                let what = say(w);
                crate::pages::nakar(&["nako", &what]);
                if on(s) { s.nako.play(if w == "dance" { Do::Dance } else { Do::Nod }); }
                let line = fill("Asked %1: %2", &[&name(s), &what]);
                s.notice(line, false);
            })));
    }
    ask.push(p.note("Privacy", if kind.is_empty() { "Works offline and everything it notes or hears stays on this computer." } else { "Works offline, and everything it notes or hears stays on this computer. If you use a voice service, only what Nako says is sent to it." }));

    let mut all = vec![
        stage(s, room),
        pair(room, p.sec("look", "Look & feel", one), p.sec("temper", "Personality", two)),
        pair(room, p.sec("sound", "How it sounds", sound), p.sec("escucharte", "Listening to you", listens)),
    ];
    if engine { all.push(pair(room, p.sec("voice", "Read aloud", reads), p.sec("service", "Use a voice service", service))); } else { all.push(whole(p.sec("voice", "Read aloud", reads))); }
    all.push(pair(room, p.sec("notices", "What to alert about", tells), p.sec("company", "Focus and memory", company)));
    all.push(pair(room, p.sec("accounts", "Nako’s accounts", accounts), p.sec("request", "Ask Nako", ask)));
    all
}

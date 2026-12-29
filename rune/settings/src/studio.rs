//! The studio: a theme of one's own, seen as it will be while its colors, wallpapers, letter and windows are changed. Each change is saved at once, and can be undone.
use crate::{App, forms::Form, mascot::{head, tiles}, nako::still, parts::*, rows::of, words::{fill, said, say}};
use rune::{Color, Cursor, El, FileDialogOptions, Phase, SurfaceFit, col, el, hex, row, text};
use serde_json::{Value, json};

#[derive(Default)]
pub struct Studio {
    id: String,
    /// The theme as the engine gives it.
    is: Value,
    dark: bool,
    /// What waits for the order before to end: never two at once.
    next: Option<Value>,
    busy: bool,
    past: Vec<Value>,
    /// The colors of the wallpaper, once they are asked for.
    found: Vec<String>,
    /// The seven colors, one by one.
    fine: bool,
}
impl Studio {
    pub fn open(&self) -> bool { !self.id.is_empty() }
    fn colors(&self) -> &Value { if self.dark { &self.is["dark"]["colors"] } else { &self.is["colors"] } }
    fn color(&self, k: &str, or: Color) -> Color { self.colors()[k].as_str().and_then(hex).unwrap_or(or) }
    fn wall(&self, night: bool) -> &str {
        let day = self.is["wallpaper"].as_str().unwrap_or("");
        if night { self.is["dark"]["wallpaper"].as_str().filter(|w| !w.is_empty()).unwrap_or(day) } else { day }
    }
    fn num(&self, at: &str, or: f32) -> f32 {
        let v = self.is.pointer(at).unwrap_or(&Value::Null);
        v.as_f64().or_else(|| v[0].as_f64()).map_or(or, |v| v as f32)
    }
}

pub fn enter(s: &mut App, id: &str) {
    if id.is_empty() { return; }
    s.studio = Studio { id: id.to_owned(), dark: s.theme.dark, ..Default::default() };
    s.set("theme", id);
    s.run(&["desktop", "themes", "read", id], |s, got| match got {
        Ok(v) if v["own"] == true => s.studio.is = v,
        got => { leave(s); s.notice(got.err().filter(|e| !e.is_empty()).unwrap_or_else(|| say("Could not open theme")), true); }
    });
}
pub fn leave(s: &mut App) {
    if !s.studio.open() { return; }
    // What was about to be saved is saved all the same
    if let Some(v) = s.studio.next.take() { let id = s.studio.id.clone(); s.run_with(&["desktop", "themes", "edit", &id], v.to_string(), |_, _| {}); }
    s.studio = Studio::default();
    s.look_at("widgets");
    s.ask("appearance.show", json!({}));
}

fn mix(a: &mut Value, b: &Value) {
    match (a.as_object_mut(), b.as_object()) {
        (Some(a), Some(b)) => for (k, v) in b { mix(a.entry(k).or_insert(Value::Null), v); },
        _ => *a = b.clone(),
    }
}
/// A change: seen now, and saved as soon as the one before has been.
fn change(s: &mut App, what: Value) {
    let all = s.studio.is["all"].clone();
    if all.is_object() && s.studio.past.last() != Some(&all) { s.studio.past.push(all); }
    if s.studio.past.len() > 30 { s.studio.past.remove(0); }
    mix(&mut s.studio.is, &what);
    match &mut s.studio.next { Some(n) => mix(n, &what), n => *n = Some(what) }
    send(s);
}
fn undo(s: &mut App) {
    let Some(all) = s.studio.past.pop() else { return };
    s.studio.next = Some(json!({"all": all}));
    send(s);
}
fn send(s: &mut App) {
    if s.studio.busy { return; }
    let Some(what) = s.studio.next.take() else { return };
    s.studio.busy = true;
    let id = s.studio.id.clone();
    s.run_with(&["desktop", "themes", "edit", &id.clone()], what.to_string(), move |s, got| {
        if s.studio.id != id { return; }
        s.studio.busy = false;
        match got {
            Ok(v) => if s.studio.next.is_none() { s.studio.is = v; },
            Err(e) => s.notice(if e.is_empty() { say("Couldn't save the change") } else { e }, true),
        }
        send(s);
    });
}

/// A color of the rainbow, as strong as the accents are.
fn tint(h: f32) -> String {
    let (s, l) = (0.76f32, 0.54f32);
    let a = s * l.min(1.0 - l);
    let one = |n: f32| { let k = (n + h * 12.0) % 12.0; ((l - a * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)) * 255.0).round() as u8 };
    format!("#{:02x}{:02x}{:02x}", one(0.0), one(8.0), one(4.0))
}
fn tint_of(c: &str) -> f32 {
    let one = |i: usize| c.get(i..i + 2).and_then(|v| u8::from_str_radix(v, 16).ok()).unwrap_or(0) as f32 / 255.0;
    let (r, g, b) = (one(1), one(3), one(5));
    let (top, low) = (r.max(g).max(b), r.min(g).min(b));
    let d = top - low;
    if d < 0.001 { return 0.0; }
    (if top == r { ((g - b) / d).rem_euclid(6.0) } else if top == g { (b - r) / d + 2.0 } else { (r - g) / d + 4.0 }) / 6.0
}
fn valid(c: &str) -> bool { c.len() == 7 && c.starts_with('#') && c[1..].bytes().all(|b| b.is_ascii_hexdigit()) }

/// The desktop in small, with a window in front: everything that is changed here is seen in it.
fn scene(s: &App, w: f32) -> El {
    let u = &s.studio;
    let t = &s.theme;
    let h = (w * 10.0 / 16.0).round();
    let c = |k: &str, or| u.color(k, or);
    let (ground, card, ink, quiet, accent, on, line) = (c("surface", t.nav), c("raised", t.panel), c("text", t.text), c("muted", t.muted), c("accent", t.accent), c("onAccent", t.on_accent), c("line", t.muted));
    let letter = |size: f32, weight: f32| rune::tok::TextStyle { family: rune::tok::Family::intern(u.is["font"].as_str().unwrap_or("Figtree")), ..font(size, weight) }; // untranslated
    let round = s.held("studio-radius").map_or(u.num("/radius", 20.0), |v| v * 28.0);
    let edge = u.num("/windows/border/width", 1.0);
    let corner = s.held("studio-corner").map_or(u.num("/windows/radius", u.num("/radius", 20.0)).min(28.0), |v| v * 28.0);
    let shade = u.num("/windows/shadow", 1.0);
    let bar = s.held("studio-title").map_or(u.num("/windows/title/height", 42.0), |v| 34.0 + v * 22.0);
    let name = text(word(&u.is["name"])).font(letter(12.5, 640.0)).color(ink).truncate().a11y_hidden();
    let dots = row().gap(6.0).children((0..3).map(|i| el().size(10.0, 10.0).radius(5.0).fill(if i == 2 { accent } else { ink.alpha(0.2) })));
    let title = row().w_full().h(bar * 0.86).px(14.0).gap(12.0).center_y();
    let title = if u.is["windows"]["title"]["align"] == "center" { title.child(el().w(42.0)).child(row().grow(1.0).min_w(0.0).justify_center().child(name)).child(dots) } else { title.child(row().grow(1.0).min_w(0.0).child(name)).child(dots) };
    let say_ = |v: &str, size: f32, weight: f32, c: Color| text(say(v)).font(letter(size, weight)).color(c).truncate().a11y_hidden();
    let inside = col().w_full().px(14.0).pb(14.0).gap(10.0)
        .child(col().w_full().gap(3.0).padding(12.0).radius(round * 0.6).fill(card).child(say_("Text", 13.0, 620.0, ink)).child(say_("Muted text", 11.5, 500.0, quiet)))
        .child(row().w_full().gap(8.0).justify_end().center_y()
            .child(row().h(28.0).px(14.0).center().radius((round * 0.7).min(14.0)).fill(ink.alpha(0.08)).child(say_("Cancel", 12.0, 600.0, ink)))
            .child(row().h(28.0).px(14.0).center().radius((round * 0.7).min(14.0)).fill(accent).child(say_("Accept", 12.0, 640.0, on))));
    let ww = (w * 0.56).round();
    let glass = card.alpha(0.86);
    let mut out = el().key("studio-scene").role("img").label(say("Preview")).size(w, h).radius(16.0).clip_rounded(16.0).fill(ground).border(1.0, t.ink(0.12));
    if let Some(px) = s.pictures.file(u.wall(u.dark), w, h) { out = out.pixels_fit(&px, SurfaceFit::Fill); }
    let look = if u.is["mascot"]["look"] == "pixel" { "pixel" } else { "soft" };
    out.child(row().absolute(12.0, 8.0).size(w - 24.0, 22.0).px(10.0).center_y().justify_between().radius(11.0).fill(glass)
            .child(el().size(10.0, 10.0).radius(5.0).fill(accent)).child(text("9:41").font(letter(11.0, 620.0)).color(ink).a11y_hidden()).child(el().size(22.0, 6.0).radius(3.0).fill(ink.alpha(0.3))))
        .child(col().absolute(((w - ww) / 2.0).round(), (h * 0.19).round()).w(ww).radius(corner).clip_rounded(corner).fill(ground).border(edge, if u.is["windows"]["border"]["color"] == "accent" { accent } else { line })
            .shadow(8.0 * shade, 30.0 * shade, Color::BLACK.alpha((0.28 * shade).min(0.5))).child(title).child(inside))
        .child(row().absolute((w / 2.0 - 84.0).round(), h - 44.0).size(168.0, 34.0).center().gap(8.0).radius((round * 0.6).min(17.0)).fill(glass)
            .children((0..5).map(|i| el().size(22.0, 22.0).radius(7.0).fill(accent.alpha(if i == 0 { 1.0 } else { 0.3 })))))
        .child(el().absolute(w - 78.0, h - 64.0).child(still(46.0, look, paint(s, u.is["mascot"]["color"].as_str().unwrap_or("theme")))))
}
fn word(v: &Value) -> String { v.as_str().unwrap_or("").to_owned() }
/// The color of Nako in this theme, not in the one in use.
fn paint(s: &App, id: &str) -> Color {
    let own = s.studio.color("accent", s.theme.accent);
    if id == "theme" || id.is_empty() { own } else { crate::nako::tone(s, id) }
}

/// A few colors to press.
fn drops(s: &App, key: &str, room: f32, all: Vec<String>) -> El {
    let t = &s.theme;
    let now = s.studio.is["colors"]["accent"].as_str().unwrap_or("").to_lowercase();
    let w = ((room - 32.0) / 5.0).floor();
    let mut r = row().key(key.to_owned()).role("radiogroup").w_full().flex_wrap().gap(8.0).focus_group();
    for c in all {
        let on = c == now;
        let ink = hex(&c).unwrap_or(Color::BLACK);
        r = r.child(row().key(format!("{key}-{c}")).role("radio").label(c.clone()).checked(on).focusable(true).size(w, 32.0).center().radius(10.0).fill(ink).border(1.0, Color::BLACK.alpha(0.14))
            .focus_ring(2.0, 2.0, t.accent).cursor(Cursor::Pointer).press_scale(0.96).on_press(move |s: &mut App| change(s, json!({"accent": c})))
            .children(on.then(|| icon("check", 16.0, if ink.contrast(Color::WHITE) > 2.2 { Color::WHITE } else { Color::BLACK }))));
    }
    wide(r)
}
fn rainbow(s: &App, w: f32) -> El {
    let t = &s.theme;
    const KNOB: f32 = 18.0;
    let now = tint_of(s.studio.is["colors"]["accent"].as_str().unwrap_or("#ff6b4a"));
    let at = s.held("studio-tint").unwrap_or(now);
    let stops: Vec<(f32, Color)> = (0..=12).map(|i| (i as f32 / 12.0, hex(&tint(i as f32 / 12.0)).unwrap_or(t.accent))).collect();
    let go = |s: &mut App, v: f32| change(s, json!({"accent": tint(v)}));
    wide(el().key("studio-tint").role("slider").label(say("Hue and hex code")).focusable(true).size(w, 24.0).cursor(Cursor::Pointer).focus_ring(2.0, 2.0, t.accent).focus_ring_radius(12.0).range_value(at as f64, 0.0, 1.0)
        .on_drag(move |s: &mut App, d, _| {
            if d.phase == Phase::Up { if let Some(v) = s.let_go("studio-tint") { s.sent = None; if !d.escaped { go(s, v); } } return; }
            s.hold("studio-tint", ((d.x - KNOB / 2.0) / (w - KNOB)).clamp(0.0, 0.999));
        })
        .on_step(move |s: &mut App, by, _| go(s, (now + by as f32 * 0.02).rem_euclid(1.0)))
        .child(el().absolute(0.0, 8.0).size(w, 8.0).radius(4.0).linear_gradient(std::f32::consts::FRAC_PI_2, stops))
        .child(el().absolute(at * (w - KNOB), 3.0).size(KNOB, KNOB).radius(9.0).fill(hex(&tint(at)).unwrap_or(t.accent)).border(2.5, Color::WHITE).shadow(1.0, 4.0, Color::BLACK.alpha(0.3))))
}
/// To write a color: "#2574d8".
fn write(s: &mut App, name: String, now: String, act: impl Fn(&mut App, String) + 'static) {
    s.form = Some(Form::new(name.clone(), String::new(), say("Accept"), move |s, _| {
        let v = s.form.as_ref().map_or(String::new(), |f| f.get(0).trim().to_lowercase());
        crate::forms::close(s);
        act(s, v);
    }).entry(name, &now).when(|f| valid(f.get(0).trim())));
}
fn pixels(s: &App, key: &'static str, name: &str, now: f32, (low, high): (f32, f32), act: fn(&mut App, f32)) -> El {
    let to = move |v: f32| (low + v * (high - low)).round();
    let shown = s.held(key).map_or(now, to);
    field(s, &say(name), "").key(format!("{key}-row")).child(value(&s.theme, fill("%1 px", &[&format!("{shown:.0}")])))
        .child(Slider::new(key, say(name), (now - low) / (high - low), 130.0).go(s, move |s, v| { s.sent = None; act(s, to(v)); }))
}
fn few(s: &App, key: &str, name: &str, all: &[(&str, &str)], now: &str, act: impl Fn(&mut App, &str) + Clone + 'static) -> El {
    let all: Vec<(String, String)> = of(all).into_iter().map(|(v, w)| (word(&v), w)).collect();
    field(s, &say(name), "").min_h(52.0).key(format!("{key}-row")).child(segments(&s.theme, key, now, all, act))
}

fn wall(s: &App, night: bool) -> El {
    let file = s.studio.wall(night).to_owned();
    let name = if file.is_empty() { say("No wallpaper") } else { file.rsplit('/').next().unwrap_or("").to_owned() };
    let mut shot = el().size(56.0, 34.0).radius(8.0).fill(s.theme.ink(0.07));
    if let Some(px) = s.pictures.file(&file, 56.0, 34.0) { shot = shot.pixels_fit(&px, SurfaceFit::Fill); }
    field(s, &say(if night { "Nighttime" } else { "Daytime" }), &name).min_h(52.0).key(if night { "studio-night" } else { "studio-day" }).child(shot)
        .child(Button::word(say("Change")).go(&s.theme, if night { "studio-night-go" } else { "studio-day-go" }, move |_, tx| {
            let kinds = vec![(say("Pictures"), ["jpg", "jpeg", "png", "webp"].map(str::to_owned).to_vec())];
            tx.open_file(FileDialogOptions { title: say(if night { "Choose night wallpaper" } else { "Choose day wallpaper" }), filters: kinds, ..Default::default() }, move |s: &mut App, got, _| if let Ok(Some(f)) = got {
                s.studio.found.clear();
                change(s, if night { json!({"dark": {"wallpaper": f}}) } else { json!({"wallpaper": f}) });
            });
        }))
}
/// The letters there are in the computer.
fn letters(s: &mut App) {
    let now = word(&s.studio.is["font"]);
    let Some(h) = s.handle.clone() else { return };
    std::thread::spawn(move || {
        let out = std::process::Command::new("fc-list").args([":", "family"]).output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default();
        let mut all: Vec<String> = out.lines().filter_map(|l| l.split(',').next()).map(|l| l.trim().replace('\\', "")).filter(|l| !l.is_empty() && !l.starts_with('.')).chain([now.clone()]).collect();
        all.sort_by_key(|l| l.to_lowercase());
        all.dedup();
        h.update(move |s: &mut App, _| s.open("studio-font", all.iter().map(|l| (l.clone(), *l == now)).collect(), move |s, i| change(s, json!({"font": all[i]}))));
    });
}

pub fn view(s: &App, room: f32) -> Vec<El> {
    let t = &s.theme;
    let u = &s.studio;
    if !u.is.is_object() { return vec![]; }
    let active = s.area("appearance")["activeTheme"] == u.is["path"];
    let path = u.is["path"].clone();
    let mut top = row().key("studio-top").w_full().flex_wrap().gap(8.0).center_y().child(Button::sign("back", say("Back to theme")).go(t, "studio-back", |s, _| leave(s)))
        .child(col().gap(1.0).min_w(0.0).child(text(word(&u.is["name"])).role("heading").font(title_font(s, 18.0)).color(t.text).truncate())
            .child(quiet(t, say(if u.busy { "Saving changes…" } else { "Changes are saved automatically" })))).child(el().grow(1.0))
        .child(segments(t, "studio-dark", if u.dark { "dark" } else { "light" }, vec![("light".into(), say("Light")), ("dark".into(), say("Dark"))], |s, v| s.studio.dark = v == "dark"));
    let none = u.past.is_empty();
    let back = Button { sign: "undo", ..Button::word(say("Undo")) }.size(36.0).go(t, "studio-undo", |s, _| undo(s));
    top = top.child(if none { back.opacity(0.45).inert().disabled(true) } else { back });
    if !active { top = top.child(Button { sign: "check", ..Button::word(say("Use this theme")) }.filled().size(36.0).go(t, "studio-use", move |s, _| crate::themes::use_it(s, path.clone()))); }

    let two = room >= 760.0;
    let left = if two { ((room - GUTTER) * 0.52).floor() } else { room };
    let right = if two { room - GUTTER - left } else { room };
    let inner = right - 34.0;

    let accent = word(&u.is["colors"]["accent"]);
    let mut color = vec![
        head(s, "Primary color"),
        drops(s, "studio-drops", inner, ["#ff6b4a", "#d94f4f", "#d98a1f", "#2a8f65", "#0d8a8a", "#2574d8", "#5b5ce6", "#8c52d6", "#d1477a", "#4c6375"].map(str::to_owned).to_vec()),
        field(s, &say("Hue and hex code"), "").key("studio-hex").child(Button::word(s.held("studio-tint").map_or(accent.clone(), tint)).go(t, "studio-hex-go", move |s, _| {
            write(s, say("Primary color"), accent.clone(), |s, v| change(s, json!({"accent": v})));
        })),
        rainbow(s, inner),
        field(s, &say("Extract from wallpaper"), "").key("studio-pick").child(Button::word(say("Suggest")).go(t, "studio-pick-go", |s, _| {
            let file = s.studio.wall(s.studio.dark).to_owned();
            if file.is_empty() { return s.notice(say("No wallpaper"), true); }
            s.run(&["desktop", "themes", "colors", &file], |s, got| match got {
                Ok(v) => s.studio.found = v["colors"].as_array().into_iter().flatten().filter_map(Value::as_str).take(5).map(str::to_lowercase).collect(),
                Err(e) => s.notice(if e.is_empty() { say("Could not extract colors from wallpaper") } else { e }, true),
            });
        })),
    ];
    if !u.found.is_empty() { color.push(drops(s, "studio-found", inner, u.found.clone())); }
    let worst = u.color("text", t.text).contrast(u.color("surface", t.nav)).min(u.color("onAccent", t.on_accent).contrast(u.color("accent", t.accent)));
    if worst < 4.5 { color.push(row().w_full().px(10.0).py(6.0).gap(8.0).child(icon("info", 16.0, t.danger)).child(text(fill("Low contrast (%1): some text may be hard to read.", &[&crate::place::number(worst as f64, 1)])).font(font(12.5, 560.0)).color(t.text).wrap().shrink())); }
    let fine = u.fine;
    color.push(field(s, &say("Fine-tune"), &say(if u.dark { "Dark colors" } else { "Light colors" })).key("studio-fine").child(Button::word(say(if fine { "Hide" } else { "Adjust" })).go(t, "studio-fine-go", move |s, _| s.studio.fine = !fine)));
    if fine {
        for (k, name) in [("surface", "Background"), ("raised", "Cards"), ("text", "Text"), ("muted", "Muted text"), ("accent", "Accent"), ("onAccent", "On accent"), ("line", "Borders")] {
            let now = word(&u.colors()[k]);
            color.push(field(s, &say(name), "").key(format!("studio-{k}")).child(el().size(24.0, 24.0).radius(8.0).fill(u.color(k, t.panel)).border(1.0, t.ink(0.16))).child(Button::word(now.clone()).go(t, format!("studio-{k}-go"), move |s, _| {
                write(s, say(name), now.clone(), move |s, v| { let c = json!({k: v}); let dark = s.studio.dark; change(s, if dark { json!({"dark": {"colors": c}}) } else { json!({"colors": c}) }) });
            })));
        }
    }
    let all_round = u.num("/radius", 20.0);
    let shape = vec![
        pick_row(s, "studio-letter", &say("Lyrics"), word(&u.is["font"]), |s, _| letters(s)).key("studio-font"),
        pixels(s, "studio-radius", "Corners", all_round, (0.0, 28.0), |s, v| change(s, json!({"radius": v as i64}))),
    ];
    let edge = u.num("/windows/border/width", 1.0);
    let shade = u.num("/windows/shadow", 1.0);
    let line = few(s, "studio-line", "Border color", &[("line", "Line"), ("accent", "Accent")], if u.is["windows"]["border"]["color"] == "accent" { "accent" } else { "line" }, |s, v| change(s, json!({"windows": {"border": {"color": v}}})));
    let windows = vec![
        pixels(s, "studio-corner", "Corners", u.num("/windows/radius", all_round).min(28.0), (0.0, 28.0), |s, v| change(s, json!({"windows": {"radius": v as i64}}))),
        few(s, "studio-edge", "Edge", &[("0", "None"), ("1", "Thin"), ("2", "Thick")], if edge >= 2.0 { "2" } else if edge > 0.0 { "1" } else { "0" }, |s, v| change(s, json!({"windows": {"border": {"width": v.parse::<i64>().unwrap_or(1)}}}))),
        if edge > 0.0 { line } else { line.opacity(0.45).inert().disabled(true) },
        few(s, "studio-shadow", "Shadow", &[("0", "None"), ("0.5", "Soft"), ("1", "Normal"), ("1.5", "Strong")], if shade <= 0.1 { "0" } else if shade < 0.8 { "0.5" } else if shade < 1.3 { "1" } else { "1.5" }, |s, v| change(s, json!({"windows": {"shadow": v.parse::<f64>().unwrap_or(1.0)}}))),
        field(s, &say("Title"), "").min_h(52.0).key("studio-align-row").child(segments(t, "studio-align", if u.is["windows"]["title"]["align"] == "center" { "center" } else { "left" }, vec![("left".into(), say("Left")), ("center".into(), said("Centered", "title"))], |s, v| change(s, json!({"windows": {"title": {"align": v}}})))),
        pixels(s, "studio-title", "Title bar height", u.num("/windows/title/height", 42.0), (34.0, 56.0), |s, v| change(s, json!({"windows": {"title": {"height": v as i64}}}))),
    ];
    let look = if u.is["mascot"]["look"] == "pixel" { "pixel" } else { "soft" };
    let tones = [("theme", "From theme"), ("coral", "Coral"), ("pearl", "Pearl"), ("mint", "Mint"), ("lilac", "Lilac"), ("honey", "Honey")].map(|(id, w)| (json!(id), say(w), still(38.0, look, paint(s, id)))).into();
    let nako = vec![
        few(s, "studio-nako", "Style", &[("soft", "Soft"), ("pixel", "Pixel")], look, |s, v| change(s, json!({"mascot": {"look": v}}))),
        head(s, "Color"), tiles(s, "studio-tones", inner, 3, 84.0, tones, &json!(u.is["mascot"]["color"].as_str().unwrap_or("theme")), |s, v| change(s, json!({"mascot": {"color": v}}))),
    ];
    let card = |key: &str, name: String, rows: Vec<El>| whole(section_with(s, key, &name, String::new(), vec![], rows));
    let mut a = col().w(left).gap(GUTTER).child(scene(s, left));
    let mut b = col().w(right).gap(GUTTER);
    // The color, which is what is changed most, beside the picture
    b = b.child(card("studio-color", say("Color"), color)).child(card("studio-mascot", "Nako".into(), nako)); // untranslated
    a = a.child(card("studio-walls", say("Background"), vec![wall(s, false), wall(s, true)])).child(card("studio-shape", say("Font and corners"), shape)).child(card("studio-windows", say("Windows"), windows));
    vec![top, if two { row().w_full().gap(GUTTER).items_start().child(a).child(b) } else { col().w_full().gap(GUTTER).child(a).child(b) }]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_tint_there_and_back() {
        for i in 0..20 { let h = i as f32 / 20.0; let d = (tint_of(&tint(h)) - h).abs(); assert!(d.min(1.0 - d) < 0.01, "{h}"); }
        assert!(valid("#2574D8") && !valid("2574d8") && !valid("#25é4d"));
    }
    #[test]
    fn a_change_leaves_the_rest_as_it_was() {
        let mut a = json!({"windows": {"radius": 20, "border": {"width": 1, "color": "line"}}});
        mix(&mut a, &json!({"windows": {"border": {"width": 2}}}));
        assert_eq!(a, json!({"windows": {"radius": 20, "border": {"width": 2, "color": "line"}}}));
    }
}

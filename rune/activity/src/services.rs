//! What works without a window: what is running, what failed, and the way to stop it or to start it again.
use crate::*;

pub fn view(s: &App, w: f32, h: f32, look: Option<El>) -> El {
    let t = &s.theme;
    if s.services.is_null() {
        let bad = (!s.error.is_empty()).then(|| blank(s, "info", say("The services of the system do not answer"), String::new(), None));
        return window::page("services", w, h, col().children(bad));
    }
    let want = s.query();
    let has = |v: &Value| fold(word(v)).contains(&want);
    let at = |i: &Value| match word(&i["state"]) { "failed" => 0, "stopped" => 2, _ => 1 };
    let mut all: Vec<&Value> = list(&s.services).iter().filter(|i| if want.is_empty() { s.every || i["internal"] != true && at(i) < 2 || s.touched.contains(word(&i["id"])) } else { has(&i["name"]) || has(&i["id"]) }).collect();
    all.sort_by_cached_key(|i| (if s.touched.contains(word(&i["id"])) { 1 } else { at(i) }, fold(word(&i["name"]))));
    // With room there are two in each line; one that is narrow tells everything under its name
    let two = w >= 900.0;
    let wide = w >= 640.0;
    let rows: Vec<El> = all.iter().map(|i| {
        let (id, name, state) = (word(&i["id"]).to_owned(), word(&i["name"]), word(&i["state"]));
        let own = i["own"] == true;
        let busy = s.busy.contains(&id) || state == "changing";
        let dot = if state == "failed" { t.danger } else if state == "stopped" { t.ink(0.22) } else { t.teal };
        let told = said(match state { "failed" => "Failed", "stopped" => "Stopped", _ => "Running" }, "service");
        let short = id.trim_end_matches(".service");
        let mut r = field(s, name, &if wide { short.to_owned() } else { format!("{told} · {short}") }).key(format!("service-{id}"));
        if wide {
            r = r.children((num(&i["mem"]) > 0.0).then(|| text(size(num(&i["mem"]))).font(nums(13.0, 520.0)).color(t.muted)))
                .child(row().w(112.0).gap(8.0).center_y().child(el().size(8.0, 8.0).radius(4.0).fill(dot).shrink_by(0.0)).child(text(told).font(font(13.0, 560.0)).color(if state == "failed" { t.danger } else { t.text }).truncate().shrink()));
        }
        let act = |what: &'static str, sign: &'static str, name: String| {
            let (id, who) = (id.clone(), i["name"].as_str().unwrap_or("").to_owned());
            Button::sign(sign, name).size(32.0).faint().go(s, format!("{what}-{id}"), move |s, _| s.serve(id.clone(), who.clone(), own, what))
        };
        let mut tools = row().w(68.0).gap(4.0).justify_end().shrink_by(0.0).mr(-7.0);
        if busy { tools = tools.child(quiet(t, "…")); }
        else if i["reason"] != "" { tools = tools.child(row().size(32.0, 32.0).center().help(word(&i["reason"]).to_owned()).child(icon("shield", 15.0, t.muted))); }
        else {
            // Two columns, always the same: what cannot be done now is there, faded
            let off = |sign: &str| row().size(32.0, 32.0).center().a11y_hidden().child(icon(sign, 17.0, t.ink(0.16)));
            let on = state != "failed" && state != "stopped";
            tools = tools.child(if i["restart"] == true { act("restart", "refresh", fill("Restart %1", &[name])) } else { off("refresh") })
                .child(if i["stop"] == true { act("stop", "stop", fill("Stop %1", &[name])) } else if i["start"] == true { act("start", "play", fill("Start %1", &[name])) } else { off(if on { "stop" } else { "play" }) });
        }
        r.child(tools)
    }).collect();
    let count = all.len().to_string();
    let rows = if rows.is_empty() { vec![field(s, &say("No matches"), "")] } else if two {
        let one = ((w - 2.0 * RIM - 12.0 - GUTTER) / 2.0).floor();
        let mut out = vec![];
        let mut rows = rows.into_iter().map(|r| el().w(one).child(r.w_full()));
        while let Some(a) = rows.next() { out.push(row().w_full().gap(GUTTER).child(a).children(rows.next())); }
        out
    } else { rows };
    let every = Button::word(say(if s.every { "Show less" } else { "Show all" })).size(28.0).go(s, "every", |s, _| s.every = !s.every);
    window::page("services", w, h, col().gap(GUTTER).children(look).child(whole(section_with(s, "services", &say("Services"), count, if want.is_empty() { vec![every] } else { vec![] }, rows))))
}

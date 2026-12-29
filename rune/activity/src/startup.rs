//! What opens when the session starts: the same list as in Settings.
use crate::*;

pub fn view(s: &App, w: f32, h: f32, look: Option<El>) -> El {
    let t = &s.theme;
    let want = s.query();
    let has = |v: &Value| fold(word(v)).contains(&want);
    let all: Vec<&Value> = list(&s.startup).iter().filter(|i| (s.inner || i["internal"] != true) && (want.is_empty() || has(&i["name"]) || has(&i["exec"]))).collect();
    if s.startup.is_null() { return window::page("startup", w, h, col()); }
    let count = format!("{} {}", all.len(), say(if all.len() == 1 { "item" } else { "items" }));
    let mut rows: Vec<El> = all.iter().map(|i| {
        let (id, name, on) = (word(&i["id"]).to_owned(), word(&i[if word(&i["name"]).is_empty() { "id" } else { "name" }]).to_owned(), i["enabled"] == true);
        let exec = word(&i["exec"]);
        let hint = if i["system"] != true { exec.to_owned() } else if exec.is_empty() { say("System-wide") } else { fill("System · %1", &[exec]) };
        let who = name.clone();
        switch(s, &format!("start-{id}"), &name, &hint, on, move |s, _| {
            let (id, who) = (id.clone(), who.clone());
            s.talk.ask("startup_change", json!({"itemId": id, "enabled": !on}), move |s, r| {
                if r["ok"] != true { return s.notice(if word(&r["error"]).is_empty() { fill("Could not update startup for %1", &[&who]) } else { word(&r["error"]).to_owned() }, true); }
                if let Some(i) = s.startup.as_array_mut().and_then(|l| l.iter_mut().find(|i| i["id"] == id.as_str())) { i["enabled"] = json!(!on); }
            });
        })
    }).collect();
    let none = rows.is_empty();
    if none {
        let raw = s.typed("query").trim();
        rows.push(if raw.is_empty() { field(s, &say("No apps open at startup"), &say("Changes take effect next time you sign in.")) } else { field(s, &say("No matches"), &fill("No startup item matches \"%1\".", &[raw])) });
    }
    let mut inner = Button { word: if w >= 540.0 { say(if s.inner { "With internal" } else { "Apps only" }) } else { String::new() }, soft: true, ..Button::sign(if s.inner { "eye" } else { "gear" }, say(if s.inner { "Hide internal system services" } else { "Show internal system services" })) };
    inner.size = 28.0;
    let inner = inner.go(s, "inner", |s, _| s.inner = !s.inner);
    window::page("startup", w, h, col().gap(GUTTER).children(look).child(whole(section_with(s, "startup", &say("Startup apps"), count, vec![inner], rows)))
        .children((!none).then(|| quiet(t, say("Changes take effect next time you sign in. Shares the same list as Settings.")).wrap())))
}

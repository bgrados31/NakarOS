//! Rows tied to a setting: they show what it is, with what is not saved yet on top, and change it.
use crate::{App, Pick, drafts::same, parts::*, words::say};
use rune::El;
use serde_json::{Value, json};

pub type Choices = Vec<(Value, String)>;

/// A page being drawn. `area` is what the engine calls what it shows; `w`, how wide a card is.
#[derive(Clone, Copy)]
pub struct Page<'a> { pub s: &'a App, pub area: &'static str, pub room: f32 }

impl<'a> Page<'a> {
    pub fn all(&self) -> &'a Value { self.s.area(self.area) }
    pub fn at(&self, at: &str) -> &'a Value { self.all().pointer(at).unwrap_or(&Value::Null) }
    pub fn on(&self, at: &str, or: bool) -> bool { self.at(at).as_bool().unwrap_or(or) }
    pub fn text(&self, at: &str) -> &'a str { self.at(at).as_str().unwrap_or("") }
    pub fn list(&self, at: &str) -> &'a [Value] { self.at(at).as_array().map_or(&[], Vec::as_slice) }
    pub fn card(&self) -> f32 { if self.room >= 640.0 { (self.room - GUTTER) / 2.0 } else { self.room } }

    /// On or off. `or` is what it is when the computer does not say.
    pub fn tog(&self, at: &'static str, name: &str, hint: &str, or: bool) -> El {
        let (area, on) = (self.area, self.on(at, or));
        switch(self.s, &format!("{area}{at}"), &say(name), &if hint.is_empty() { String::new() } else { say(hint) }, on, move |s, _| s.stage(area, at, json!(!on)))
    }
    /// A few to choose from, in sight; a list when they do not fit.
    pub fn seg(&self, at: &'static str, name: &str, all: Choices, or: Value) -> El {
        let area = self.area;
        self.seg_with(at, name, all, { let v = self.at(at); if v.is_null() { or } else { v.clone() } }, move |s, v| s.stage(area, at, v))
    }
    pub fn seg_with(&self, key: &str, name: &str, all: Choices, now: Value, act: impl Fn(&mut App, Value) + Clone + 'static) -> El {
        let wide: f32 = all.iter().map(|(_, w)| w.chars().map(|c| if c.is_ascii() { 6.6 } else { 9.0 }).sum::<f32>() + 26.0).sum();
        let words = say(name).chars().count() as f32 * 7.4;
        if wide + words + 60.0 > self.card() { return self.choose_with(key, name, all, now, act); }
        let is = all.iter().position(|(v, _)| same(v, &now)).map_or(String::new(), |i| i.to_string());
        let key = format!("{}{key}", self.area);
        let ids: Vec<(String, String)> = all.iter().enumerate().map(|(i, (_, w))| (i.to_string(), w.clone())).collect();
        field(self.s, &say(name), "").min_h(52.0).key(format!("{key}-row"))
            .child(segments(&self.s.theme, &key, &is, ids, move |s, i| if let Some((v, _)) = i.parse::<usize>().ok().and_then(|i| all.get(i)) { act(s, v.clone()); }))
    }
    /// One of many.
    pub fn choose(&self, at: &'static str, name: &str, all: Choices, or: Value) -> El {
        let area = self.area;
        self.choose_with(at, name, all, { let v = self.at(at); if v.is_null() { or } else { v.clone() } }, move |s, v| s.stage(area, at, v))
    }
    pub fn choose_with(&self, key: &str, name: &str, all: Choices, now: Value, act: impl Fn(&mut App, Value) + Clone + 'static) -> El {
        let is = all.iter().find(|(v, _)| same(v, &now)).map(|(_, w)| w.clone()).or_else(|| now.as_str().map(str::to_owned)).unwrap_or_default();
        pick_row(self.s, &format!("{}{key}", self.area), &say(name), is, move |s, from| {
            let (vs, act) = (all.iter().map(|(v, _)| v.clone()).collect::<Vec<_>>(), act.clone());
            s.pick = Some(Pick { from, all: all.iter().map(|(v, w)| (w.clone(), same(v, &now))).collect(), act: Box::new(move |s, i| act(s, vs[i].clone())) });
        })
    }
    /// A number between two, by steps. `read` says it with words.
    pub fn sli(&self, at: &'static str, name: &str, along: (f32, f32, f32), or: f32, center: bool, read: fn(f32) -> String) -> El {
        self.sli_then(at, name, along, or, center, read, |_| {})
    }
    /// The same, and something else happens when it is let go.
    #[allow(clippy::too_many_arguments)]
    pub fn sli_then(&self, at: &'static str, name: &str, (low, high, step): (f32, f32, f32), or: f32, center: bool, read: fn(f32) -> String, then: fn(&mut App)) -> El {
        let area = self.area;
        let key = format!("{area}{at}");
        let to = move |v: f32| ((low + v * (high - low)) / step).round() * step;
        let now = self.at(at).as_f64().map_or(or, |v| v as f32);
        let shown = self.s.held(&key).map_or(now, to);
        let mut bar = Slider::new(key.clone(), say(name), (now - low) / (high - low), if self.card() >= 420.0 { 160.0 } else { 100.0 });
        if center { bar = bar.center(); }
        field(self.s, &say(name), "").key(format!("{key}-row")).child(value(&self.s.theme, read(shown)))
            .child(bar.go(self.s, move |s, v| { s.sent = None; s.stage(area, at, json!((to(v) as f64 * 1000.0).round() / 1000.0)); then(s); }))
    }
    /// From one hour to another.
    pub fn hours(&self, from: &'static str, to: &'static str) -> El {
        let area = self.area;
        let hour = |at: &'static str, name: String| {
            let now = self.text(at).to_owned();
            let key = format!("{area}{at}");
            let own = key.clone();
            Button { name: format!("{name}: {now}"), ..Button::word(now.clone()) }.go(&self.s.theme, key, move |s, _| {
                let all: Vec<String> = (0..48).map(|h| format!("{:02}:{:02}", h / 2, h % 2 * 30)).collect();
                s.pick = Some(Pick { from: own.clone(), all: all.iter().map(|h| (h.clone(), *h == now)).collect(), act: Box::new(move |s, i| s.stage(area, at, json!(all[i]))) });
            })
        };
        field(self.s, &say("Hours"), "").key(format!("{area}{from}-hours")).child(hour(from, crate::words::said("Start", "hour"))).child(quiet(&self.s.theme, say("to"))).child(hour(to, say("End")))
    }
    /// Something that is only told.
    pub fn told(&self, name: &str, v: impl Into<String>) -> El {
        let v = v.into();
        field(self.s, &say(name), "").child(value(&self.s.theme, v).truncate().max_w(self.card() * 0.62))
    }
    pub fn told_if(&self, name: &str, v: &str) -> Option<El> { (!v.is_empty()).then(|| self.told(name, v)) }
    pub fn note(&self, name: &str, hint: &str) -> El { field(self.s, &say(name), &say(hint)) }
    pub fn sec(&self, key: &str, name: &str, rows: Vec<El>) -> El { section_with(self.s, key, &say(name), String::new(), vec![], rows) }
    pub fn sec_with(&self, key: &str, name: &str, aside: impl Into<String>, tools: Vec<El>, rows: Vec<El>) -> El { section_with(self.s, key, &say(name), aside.into(), tools, rows) }
    /// The button at the end of the title of a card.
    pub fn tool(&self, key: &'static str, sign: &'static str, name: &str, act: impl Fn(&mut App, &mut rune::Tx) + 'static) -> El {
        Button { sign, ..Button::word(say(name)) }.size(28.0).go(&self.s.theme, key, act)
    }
    pub fn button(&self, key: impl Into<String>, name: &str, act: impl Fn(&mut App, &mut rune::Tx) + 'static) -> El { Button::word(say(name)).go(&self.s.theme, key, act) }
    pub fn bin(&self, key: impl Into<String>, name: &str, act: impl Fn(&mut App, &mut rune::Tx) + 'static) -> El { Button::sign("trash", say(name)).size(30.0).go(&self.s.theme, key, act) }
}
/// Words with their value, for what is chosen.
pub fn of(all: &[(&str, &str)]) -> Choices { all.iter().map(|(v, w)| (json!(v), say(w))).collect() }

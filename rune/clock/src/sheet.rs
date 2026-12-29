//! The sheet to set an alarm (hour, name and days) or a timer (how long, and name).
use crate::*;
use rune::{Cursor, edit_access_opt, text_input};

const KEYS: [&str; 3] = ["big", "mid", "low"];

pub struct Sheet {
    alarm: bool,
    /// The one that is being changed; empty when it is new.
    id: String,
    nums: [TextEdit; 3],
    name: TextEdit,
    days: Vec<i64>,
}
impl Sheet {
    fn new(alarm: bool, v: [u32; 3]) -> Sheet { Sheet { alarm, id: String::new(), nums: v.map(|v| TextEdit::new(format!("{v:02}"))), name: TextEdit::new(""), days: vec![] } }
    fn get(&self, i: usize) -> i64 { self.nums[i].text.parse().unwrap_or(0).min(Self::most(i)) }
    fn most(i: usize) -> i64 { if i == 0 { 23 } else { 59 } }
    fn put(&mut self, i: usize, v: i64) {
        let e = &mut self.nums[i];
        e.text = format!("{v:02}");
        (e.anchor, e.focus) = (0, 2);
    }
    fn step(&mut self, i: usize, by: i64) { self.put(i, (self.get(i) + by).rem_euclid(Self::most(i) + 1)); }
    fn long(&self) -> i64 { ((self.get(0) * 60 + self.get(1)) * 60 + self.get(2)) * 1000 }
}

pub fn alarm(s: &mut App, a: Option<&Value>) {
    let mut sheet = Sheet::new(true, a.map_or_else(|| [place::hour_of(now() + 3_600_000), 0, 0], |a| { let (h, m) = alarms::hour(a); [h, m, 0] }));
    if let Some(a) = a {
        sheet.id = word(&a["id"]).to_owned();
        sheet.name = TextEdit::new(word(&a["name"]));
        sheet.days = list(&a["days"]).iter().map(num).collect();
    }
    s.sheet = Some(sheet);
}
pub fn timer(s: &mut App) { s.sheet = Some(Sheet::new(false, [0, 5, 0])); }

fn done(s: &mut App) {
    let Some(f) = &s.sheet else { return };
    let (id, name) = (f.id.clone(), f.name.text.trim().to_owned());
    if f.alarm {
        let what = json!({"hour": format!("{:02}:{:02}", f.get(0), f.get(1)), "days": f.days, "name": name});
        alarms::save(s, &id, what);
    } else {
        let long = f.long();
        if long == 0 { return; }
        timers::start(s, long, &name);
    }
    s.sheet = None;
}

/// A number that is written, or goes up and down with its buttons, the wheel and the arrows.
fn wheel(s: &App, f: &Sheet, i: usize, name: &str) -> El {
    let t = &s.theme;
    let step = move |by: i64| move |s: &mut App, _: &mut Tx| if let Some(f) = &mut s.sheet { f.step(i, by) };
    let mut field = text_input(&f.nums[i], TextStyle { weight: 640.0, ..title_font(s, 40.0) }).key(KEYS[i]).label(say(name)).single_line().w(88.0).align(rune::Align::Center).color(t.text).caret(t.accent, t.accent.alpha(0.28)).select_all_on_focus(true)
        .on_edit_opt(edit_access_opt(move |s: &mut App| s.sheet.as_mut().map(|f| &mut f.nums[i])))
        .on_input_change(move |s: &mut App, tx: &mut Tx| {
            let Some(f) = &mut s.sheet else { return };
            let e = &mut f.nums[i];
            let two: String = e.text.chars().filter(char::is_ascii_digit).take(2).collect();
            if two != e.text { e.text = two; (e.anchor, e.focus) = (e.text.len(), e.text.len()); }
            if e.text.len() < 2 { return; }
            // Written whole: on to the next one
            let v = f.get(i);
            f.put(i, v);
            tx.focus(if i + 1 < if f.alarm { 2 } else { 3 } { KEYS[i + 1] } else { "name" }, false);
        })
        .on_input_key(move |s: &mut App, e: &KeyEvent, _: &mut Tx| {
            let Some(f) = &mut s.sheet else { return false };
            match &e.key { Key::Up => f.step(i, 1), Key::Down => f.step(i, -1), Key::Enter => done(s), _ => return false }
            true
        });
    if i == usize::from(!f.alarm) { field = field.autofocus(); }
    col().w(88.0).gap(4.0).items_center()
        .child(Button::sign("less", format!("{} +1", say(name))).size(30.0).go(s, format!("{}-up", KEYS[i]), step(1)))
        .child(row().size(88.0, 72.0).center().radius(20.0).fill(t.ink(0.06)).focus_within_ring(2.0, 0.0, t.accent).cursor(Cursor::Text).child(field)
            .on_wheel(move |s: &mut App, e, _| { if e.dy == 0.0 { return false; } if let Some(f) = &mut s.sheet { f.step(i, if e.dy > 0.0 { 1 } else { -1 }); } true }))
        .child(Button::sign("down", format!("{} −1", say(name))).size(30.0).go(s, format!("{}-down", KEYS[i]), step(-1)))
        .child(quiet(t, say(name)))
}

pub fn view(s: &App) -> Option<El> {
    let f = s.sheet.as_ref()?;
    let t = &s.theme;
    let name = say(if !f.alarm { "Another time" } else if f.id.is_empty() { "New alarm" } else { "Edit alarm" });
    let mut nums = row().w_full().justify_center().gap(GUTTER).child(wheel(s, f, 0, if f.alarm { "Hour" } else { "Hours" })).child(wheel(s, f, 1, "Minutes"));
    if !f.alarm { nums = nums.child(wheel(s, f, 2, "Seconds")); }
    let field = input(t, "name", &f.name, &say(if f.alarm { "Name, if you like: Class, Medicine…" } else { "Name, if you like: Pasta, Break…" }), false)
        .on_edit_opt(edit_access_opt(|s: &mut App| s.sheet.as_mut().map(|f| &mut f.name))).on_submit(|s: &mut App, _: &mut Tx| done(s));
    let mut body = col().w_full().gap(16.0).child(text(name.clone()).role("heading").font(title_font(s, 18.0)).color(t.text)).child(nums).child(boxed(t, "", field));
    if f.alarm {
        body = body.child(row().w_full().justify_between().children(alarms::week().map(|d| {
            let on = f.days.contains(&d);
            row().key(format!("day-{d}")).role("checkbox").label(place::weekday(d, true)).checked(on).focusable(true).help(place::weekday(d, true)).size(36.0, 36.0).center().radius(18.0)
                .fill(if on { t.accent } else { t.ink(0.07) }).hover(if on { t.accent.brightness(1.06) } else { t.ink(0.13) }).cursor(Cursor::Pointer).focus_ring(2.0, 2.0, t.accent).press_scale(0.94)
                .on_press(move |s: &mut App| if let Some(f) = &mut s.sheet { if on { f.days.retain(|x| *x != d); } else { f.days.push(d); f.days.sort_unstable(); } })
                .child(text(place::initial(d)).font(font(13.0, 640.0)).color(if on { t.on_accent } else { t.text }).a11y_hidden())
        })));
        let mut says = if f.days.is_empty() { say("Rings once. Pick days to make it repeat.") } else { alarms::days_text(&f.days) };
        // Who reads the hour in two halves sees which one it is
        if place::twelve() { says = format!("{} · {says}", place::clock(f.get(0) as u32, f.get(1) as u32)); }
        body = body.child(row().w_full().justify_center().child(quiet(t, says).wrap()));
    }
    let mut end = row().w_full().gap(8.0);
    if !f.id.is_empty() { let id = f.id.clone(); end = end.child(Button::word(say("Delete")).plain().size(36.0).go(s, "delete", move |s, _| { alarms::remove(s, &id); s.sheet = None; })); }
    let mut go = Button::word(say(if f.alarm { "Save" } else { "Get started" })).filled().size(36.0).go(s, "accept", |s, _| done(s));
    if !f.alarm && f.long() == 0 { go = go.opacity(0.45); }
    end = end.child(el().grow(1.0)).child(Button::word(say("Cancel")).plain().size(36.0).go(s, "cancel", |s, _| s.sheet = None)).child(go);
    Some(dialog(s, "sheet", name, 420.0, |s: &mut App| s.sheet = None, body.child(end)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_number_goes_around() {
        let mut f = Sheet::new(false, [23, 59, 5]);
        f.step(0, 1);
        f.step(1, 1);
        f.step(2, -6);
        assert_eq!((f.get(0), f.get(1), f.get(2), f.long()), (0, 0, 59, 59_000));
    }
}

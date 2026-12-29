//! Alarms as cards. Pressing one changes it; its switch turns it on and off.
use crate::*;
use rune::Cursor;

/// The days it repeats, one bit each (0, Sunday).
fn days(a: &Value) -> u8 { list(&a["days"]).iter().fold(0, |m, d| m | 1 << (num(d) & 7)) }
/// "07:30" as numbers.
pub fn hour(a: &Value) -> (u32, u32) {
    let (h, m) = word(&a["hour"]).split_once(':').unwrap_or(("0", "0"));
    (h.parse().unwrap_or(0).min(23), m.parse().unwrap_or(0).min(59))
}
/// When it rings next, or 0.
fn next(a: &Value, from: i64) -> i64 {
    if a["on"] != true { return 0; }
    let days = days(a);
    let set = num(&a["from"]);
    let (h, m) = hour(a);
    let (at, today) = place::days_at(if days == 0 && set > 0 { set } else { from }, h, m);
    blood::next_ring(&at, today, days, set, from)
}
fn until(ms: i64) -> String {
    let m = ((ms + 59_999) / 60_000).max(1);
    let (h, d) = (m / 60, m / 1440);
    let (hs, ms, ds, rest) = (h.to_string(), (m % 60).to_string(), d.to_string(), (h % 24).to_string());
    match (d, h) {
        (0, 0) => fill("Rings in %1 min", &[&m.to_string()]),
        (0, _) => fill("Rings in %1 h %2 min", &[&hs, &ms]),
        (1, _) => fill("Rings in 1 day and %1 h", &[&rest]),
        _ => fill("Rings in %1 days and %2 h", &[&ds, &rest]),
    }
}
/// The days of the week in the order of the place.
pub fn week() -> impl Iterator<Item = i64> { (0..7).map(|i| (place::here().first + i) % 7) }
pub fn days_text(days: &[i64]) -> String {
    let mask = days.iter().fold(0u8, |m, d| m | 1 << (d & 7));
    match mask {
        0 => say("Once"),
        0b111_1111 => say("Every day"),
        0b011_1110 => say("Monday to Friday"),
        0b100_0001 => say("Weekends"),
        _ => {
            let all: Vec<String> = week().filter(|d| mask >> d & 1 == 1).map(|d| place::weekday(d, mask.count_ones() == 1)).collect();
            let t = all.join(", ");
            let mut c = t.chars();
            c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
        }
    }
}

/// `from` is when it was set: without days, it rings the first time after that.
pub fn save(s: &mut App, id: &str, what: Value) {
    let (new, from) = (s.new_id(), now());
    s.change("alarmList", |all| {
        let mut all = all.to_vec();
        let i = all.iter().position(|a| a["id"] == id).unwrap_or_else(|| { all.push(json!({"id": new, "hour": "07:00", "days": [], "name": ""})); all.len() - 1 });
        for (k, v) in what.as_object().into_iter().flatten() { all[i][k] = v.clone(); }
        if what["on"].is_null() { all[i]["on"] = json!(true); }
        all[i]["from"] = json!(from);
        json!(all)
    });
}
pub fn remove(s: &mut App, id: &str) { s.change_one("alarmList", id, |_| None); }

pub fn view(s: &App, w: f32, h: f32) -> El {
    let t = &s.theme;
    let room = w - 2.0 * RIM;
    let mut all: Vec<&Value> = list(&s.saved["alarmList"]).iter().collect();
    all.sort_by_key(|a| hour(a));
    let ring = say("They ring even if you close Clock, but the computer has to be on and awake.");
    if all.is_empty() {
        let go = Button::word(say("New alarm")).filled().size(36.0).go(s, "first", |s, _| s.create());
        return window::page("alarms", w, h, blank(s, "bell", say("No alarms"), ring, Some(go)));
    }
    let first = all.iter().map(|a| next(a, s.now)).filter(|t| *t > 0).min();
    let (_, one) = columns(room, 260.0, 1.0);
    let cards = all.into_iter().map(|a| {
        let (at, id) = (next(a, s.now), word(&a["id"]).to_owned());
        let on = at > 0;
        let (h, m) = hour(a);
        let time = place::clock(h, m);
        // The half of the day goes small beside it
        let (big, half) = time.split_once(' ').map_or((time.clone(), ""), |(b, l)| (b.to_owned(), l));
        let name = if word(&a["name"]).is_empty() { say("Alarm") } else { word(&a["name"]).to_owned() };
        let days: Vec<i64> = list(&a["days"]).iter().map(num).collect();
        let ink = if on { t.text } else { t.muted };
        let (own, mine) = (a.clone(), id.clone());
        slab(s).key(format!("alarm-{id}")).role("button").label(format!("{time} {name}")).focusable(true).size(one, 126.0).hover(t.panel.alpha(0.9)).cursor(Cursor::Pointer).focus_ring(2.0, 2.0, t.accent)
            .border(if on && Some(at) == first { 2.0 } else { 1.0 }, if on && Some(at) == first { t.accent } else { t.ink(0.07) })
            .on_press(move |s: &mut App| sheet::alarm(s, Some(&own)))
            .child(col().absolute(20.0, 14.0).w(one - 40.0).gap(2.0)
                .child(row().h(54.0).gap(6.0).items_baseline().child(text(big).font(TextStyle { features: "'tnum' 1", ..title_font(s, 42.0) }).color(ink)).child(text(half.to_owned()).font(font(15.0, 600.0)).color(ink)))
                .child(text(name).font(font(14.0, 620.0)).color(ink).truncate())
                .child(quiet(t, days_text(&days)).truncate()))
            .child(el().key("on").role("switch").label(said("On", "alarm")).checked(on).focusable(true).absolute(one - 66.0, 22.0).padding(8.0).radius(19.0).cursor(Cursor::Pointer).focus_ring(2.0, 0.0, t.accent)
                .on_press(move |s: &mut App| save(s, &mine, json!({"on": !on}))).child(rail(t, on)))
    });
    let head = first.map_or_else(|| say("None set"), |at| until(at - s.now));
    window::page("alarms", w, h, col().gap(GUTTER).child(title(s, head)).child(row().w(room).flex_wrap().gap(GUTTER).children(cards)).child(quiet(t, ring).wrap()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn an_alarm_rings_when_it_has_to() {
        let from = 1_798_545_600_000; // a day of December 2026
        let once = json!({"on": true, "hour": "07:30", "days": [], "from": from});
        let at = next(&once, from);
        assert!(at > from && at <= from + 86_400_000);
        assert_eq!(next(&once, at), 0);
        assert_eq!(next(&json!({"on": false, "hour": "07:30"}), from), 0);
        let each = json!({"on": true, "hour": "07:30", "days": [0, 1, 2, 3, 4, 5, 6]});
        assert!(next(&each, from) == at && next(&each, at) > at);
    }
    #[test]
    fn hours_that_make_no_sense() { assert_eq!((hour(&json!({"hour": "99:99"})), hour(&json!({}))), ((23, 59), (0, 0))); }
}

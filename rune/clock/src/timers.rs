//! Timers: those that run, and the usual ones a press away.
use crate::*;
use rune::Cursor;

const USUAL: [i64; 11] = [1, 3, 5, 10, 15, 20, 25, 30, 45, 60, 90];
const TALL: f32 = 136.0;

pub fn start(s: &mut App, ms: i64, name: &str) {
    if ms <= 0 { return; }
    let one = json!({"id": s.new_id(), "name": name, "total": ms, "end": now() + ms, "remains": 0});
    s.change("timerList", |all| std::iter::once(one).chain(all.iter().cloned()).take(12).collect());
}
/// 0 stop or go on, 1 one more minute, 2 again.
fn act(s: &mut App, id: &str, what: u8) {
    s.change_one("timerList", id, |t| {
        let [total, end, left] = blood::count([num(&t["total"]), num(&t["end"]), num(&t["remains"])], what, now());
        let mut t = t.clone();
        (t["total"], t["end"], t["remains"]) = (json!(total), json!(end), json!(left));
        Some(t)
    });
}

pub fn view(s: &App, w: f32, h: f32) -> El {
    let t = &s.theme;
    let room = w - 2.0 * RIM;
    let all = list(&s.saved["timerList"]);
    let mut page = col().gap(GUTTER);
    if !all.is_empty() {
        let (_, one) = columns(room, 300.0, 1.0);
        page = page.child(title(s, say("Running"))).child(row().w(room).flex_wrap().gap(GUTTER).children(all.iter().map(|c| card(s, c, one)))).child(el().h(4.0));
    }
    let (_, one) = columns(room, 118.0, 2.0);
    let tile = |key: String, name: String| slab(s).key(key).role("button").label(name).focusable(true).size(one, 84.0).radius(20.0).hover(t.panel.alpha(0.9)).cursor(Cursor::Pointer).focus_ring(2.0, 2.0, t.accent).press_scale(0.97);
    let tiles = USUAL.iter().map(|m| tile(format!("start-{m}"), fill("%1 minutes", &[&m.to_string()])).on_press(move |s: &mut App, tx: &mut Tx| { start(s, m * 60_000, ""); tx.scroll_to("timers", 0.0, 0.0); })
        .child(col().size(one, 84.0).center().child(text(m.to_string()).font(title_font(s, 28.0)).color(t.text)).child(quiet(t, say("min")))))
        .chain(std::iter::once(tile("start-other".into(), say("Another time")).on_press(|s: &mut App| s.create())
            .child(col().size(one, 84.0).center().gap(6.0).child(icon("plus", 24.0, t.accent_text)).child(quiet(t, said("Other", "one"))))));
    window::page("timers", w, h, page.child(title(s, say("Start one"))).child(row().w(room).flex_wrap().gap(GUTTER).children(tiles)))
}

fn card(s: &App, c: &Value, w: f32) -> El {
    let t = &s.theme;
    let id = word(&c["id"]).to_owned();
    let (total, end) = (num(&c["total"]).max(1), num(&c["end"]));
    let going = end > s.now;
    let over = end > 0 && !going;
    let left = if end > 0 { (end - s.now).max(0) } else { num(&c["remains"]) };
    let press = |what: u8| { let id = id.clone(); move |s: &mut App, _: &mut Tx| act(s, &id, what) };
    let gone = id.clone();
    let side = TALL - 2.0 * RIM;
    let level = if over { 1.0 } else { left as f32 / total as f32 };
    let (sign, name) = if over { ("refresh", say("Start again")) } else if going { ("pause", say("Pause")) } else { ("play", say("Resume")) };
    let below = if over { say("Time is up") } else if going { fill("Until %1", &[&place::time(end)]) } else { say("Paused") };
    let name_of = if word(&c["name"]).is_empty() { blood::span(total) } else { word(&c["name"]).to_owned() };
    let mut foot = row().w_full().h(30.0).gap(4.0).center_y().child(quiet(t, below).truncate().shrink().grow(1.0));
    if !over { foot = foot.child(Button::sign("refresh", say("Start again")).size(30.0).go(s, "again", press(2))); }
    foot = foot.child(Button::word(say("+1 min")).go(s, "more", press(1)));
    slab(s).key(format!("timer-{id}")).role("group").label(name_of.clone()).size(w, TALL).border(if over { 2.0 } else { 1.0 }, if over { t.accent } else { t.ink(0.07) })
        // The ring is the button
        .child(el().absolute(RIM, RIM).size(side, side).child(ring(side, 7.0, level, t.ink(0.09), if going || over { t.accent } else { t.muted }).absolute(0.0, 0.0))
            .child(Button::sign(sign, name).size(64.0).go(s, "turn", press(if over { 2 } else { 0 })).absolute((side - 64.0) / 2.0, (side - 64.0) / 2.0)))
        .child(col().absolute(side + 2.0 * RIM, 10.0).w(w - side - 3.0 * RIM + 4.0)
            .child(row().w_full().h(30.0).center_y().child(quiet(t, name_of).truncate().shrink().grow(1.0)).child(Button::sign("close", say("Remove")).size(30.0).go(s, "remove", move |s, _| s.change_one("timerList", &gone, |_| None))))
            .child(row().h(50.0).center_y().child(text(blood::span(left)).font(TextStyle { features: "'tnum' 1", ..title_font(s, 38.0) }).color(if over { t.accent_text } else if going { t.text } else { t.muted })))
            .child(foot.mt(4.0)))
}

//! The screens as they are on the table: each one is dragged beside, above or below another. The sums are in Blood (arrange.blood).
use crate::{App, blood::{self, Spot}, pages::{list, mode_name, mode_of, monitor_name, num, word}, parts::{font, quiet}, words::{say, said}};
use rune::{Cursor, El, Phase, col, el, text};
use serde_json::{Value, json};

const TALL: f32 = 260.0;
const REST: f32 = 112.0;

/// The one being dragged and where it is, in the units of the desktop.
pub struct Carried { name: String, at: [f32; 2] }

/// Has a place of its own: it is on, and does not repeat another.
fn placed(o: &Value) -> bool { o["enabled"] != false && o["mirrors"] != true }
fn spot(o: &Value) -> Spot {
    let (m, k) = (mode_of(o), num(&o["scale"]).max(0.5));
    let (w, h) = (num(&m["w"]).max(1.0) / k, num(&m["h"]).max(1.0) / k);
    let (w, h) = if num(&o["rotation"]) as i32 % 180 == 90 { (h, w) } else { (w, h) };
    [num(&o["x"]) as i32, num(&o["y"]) as i32, w.round() as i32, h.round() as i32]
}
fn those(all: &[Value]) -> (Vec<usize>, Vec<Spot>) { all.iter().enumerate().filter(|(_, o)| placed(o)).map(|(i, o)| (i, spot(o))).unzip() }
fn write(all: &mut [Value], who: &[usize], mut at: Vec<Spot>) {
    if at.is_empty() { return; }
    blood::settle(&mut at, who.iter().position(|i| all[*i]["primary"] == true).unwrap_or(0));
    for (i, p) in who.iter().zip(at) { all[*i]["x"] = json!(p[0]); all[*i]["y"] = json!(p[1]); }
}
/// After changing `name`, which was `before`: its size, its turn, on or off.
pub fn again(all: &mut [Value], before: &Value, name: &str) {
    let (who, mut at) = those(all);
    if let Some(me) = who.iter().position(|i| all[*i]["name"] == name) {
        if placed(before) { let old = spot(before); blood::grown(&mut at, me, old[2], old[3]); }
        else if at.len() > 1 {
            // Just turned on: to the right of everything
            at[me][0] = at.iter().enumerate().filter(|(i, _)| *i != me).map(|(_, p)| p[0] + p[2]).max().unwrap_or(0);
            at[me][1] = at[usize::from(me == 0)][1];
        }
    }
    write(all, &who, at);
}
pub fn moved(all: &mut [Value], name: &str, to: [f32; 2], pull: i32) {
    let (who, mut at) = those(all);
    let Some(me) = who.iter().position(|i| all[*i]["name"] == name) else { return };
    (at[me][0], at[me][1]) = (to[0].round() as i32, to[1].round() as i32);
    blood::land(&mut at, me, pull);
    write(all, &who, at);
}

pub fn desk(s: &App, room: f32) -> El {
    let t = &s.theme;
    let all = list(s.outputs());
    let (who, at) = those(all);
    let resting = all.len() - who.len();
    let table = room - if resting > 0 { REST + 24.0 } else { 0.0 };
    let (x0, y0) = (at.iter().map(|p| p[0]).min().unwrap_or(0) as f32, at.iter().map(|p| p[1]).min().unwrap_or(0) as f32);
    let (w, h) = (at.iter().map(|p| p[0] + p[2]).max().unwrap_or(1) as f32 - x0, at.iter().map(|p| p[1] + p[3]).max().unwrap_or(1) as f32 - y0);
    // Room is kept all around, to take one to the other side
    let k = (table * 0.64 / w).min(TALL * 0.6 / h);
    let (ox, oy) = ((table - w * k) / 2.0 - x0 * k, (TALL - h * k) / 2.0 - y0 * k);
    let pull = (12.0 / k) as i32;
    let (px, py) = (move |v: f32| (ox + v * k).round(), move |v: f32| (oy + v * k).round());
    let mut desk = el().key("desk").w_full().h(TALL).radius(20.0).clip_rounded(20.0).fill(t.glass()).border(1.0, t.ink(0.07));

    // Where the one in the hand will stay
    if let Some(c) = &s.carried && let Some(me) = who.iter().position(|i| all[*i]["name"] == c.name.as_str()) {
        let mut to = at.clone();
        (to[me][0], to[me][1]) = (c.at[0].round() as i32, c.at[1].round() as i32);
        blood::land(&mut to, me, pull);
        let [x, y, w, h] = to[me].map(|v| v as f32);
        desk = desk.child(el().key("landing").absolute(px(x) + 1.0, py(y) + 1.0).size(px(x + w) - px(x) - 2.0, py(y + h) - py(y) - 2.0).radius(10.0).fill(t.accent.alpha(0.14)).border(2.0, t.accent.alpha(0.7)));
    }
    let mut last = None;
    let mut rest = 0;
    for (i, o) in all.iter().enumerate() {
        let (name, on) = (word(&o["name"]), o["name"] == s.monitor());
        let here = who.iter().position(|w| *w == i).map(|n| at[n]);
        let held = s.carried.as_ref().filter(|c| c.name == name);
        let (x, y, w, h) = if let Some([x, y, w, h]) = here {
            let (w, h) = (px((x + w) as f32) - px(x as f32), py((y + h) as f32) - py(y as f32));
            let (x, y) = held.map_or((px(x as f32), py(y as f32)), |c| (px(c.at[0]).clamp(4.0, (table - w - 4.0).max(4.0)), py(c.at[1]).clamp(4.0, (TALL - h - 4.0).max(4.0))));
            (x, y, w, h)
        } else { rest += 1; (room - REST - 12.0, 12.0 + (rest - 1) as f32 * 64.0, REST, 56.0) };
        let about = if o["enabled"] == false { said("Off", "display") } else if o["mirrors"] == true { say("Duplicate") } else { mode_name(&mode_of(o)) };
        let title = format!("{}{}", monitor_name(o), if o["primary"] == true { " ★" } else { "" });
        let to = name.clone();
        let mut one = col().key(format!("monitor-{name}")).role("radio").label(title.clone()).checked(on).focusable(true)
            .absolute(x + 1.0, y + 1.0).size(w - 2.0, h - 2.0).center().gap(2.0).radius(10.0)
            .fill(if on { t.panel.mix(t.accent, 0.16) } else { t.panel }).border(if on { 2.0 } else { 1.0 }, if on { t.accent } else { t.ink(0.2) })
            .opacity(if here.is_some() { 1.0 } else { 0.6 }).focus_ring(2.0, 2.0, t.accent).cursor(if here.is_some() && who.len() > 1 { Cursor::Grab } else { Cursor::Pointer })
            .child(text(title).font(font(12.5, 640.0)).color(t.text).truncate().max_w(w - 16.0).a11y_hidden());
        if h >= 48.0 { one = one.child(quiet(t, about).truncate().max_w(w - 16.0).a11y_hidden()); }
        one = if let Some(from) = here && who.len() > 1 {
            one.on_drag(move |s: &mut App, d, _| match d.phase {
                Phase::Down => s.monitor = to.clone(),
                Phase::Up => if let Some(c) = s.carried.take() && !d.escaped && !d.cancelled { s.output_moved(&c.name, c.at, pull); },
                _ => if s.carried.is_some() || d.dx.abs() + d.dy.abs() >= 6.0 {
                    s.carried = Some(Carried { name: to.clone(), at: [from[0] as f32 + d.dx / k, from[1] as f32 + d.dy / k] });
                },
            })
        } else { one.on_press(move |s: &mut App| s.monitor = to.clone()) };
        // The one in the hand goes above the others
        if held.is_some() { last = Some(one); } else { desk = desk.child(one); }
    }
    desk.children(last)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn screens() -> Vec<Value> {
        let one = |n: &str, x: i32| json!({"name": n, "x": x, "y": 0, "scale": 1.0, "rotation": 0, "enabled": true, "primary": n == "A", "currentModeId": "m", "modes": [{"id": "m", "w": 1920, "h": 1080}]});
        vec![one("A", 0), one("B", 1920)]
    }
    fn at(all: &[Value]) -> Vec<[i64; 2]> { all.iter().map(|o| [o["x"].as_i64().unwrap(), o["y"].as_i64().unwrap()]).collect() }
    #[test]
    fn a_screen_changes_side() {
        let mut all = screens();
        moved(&mut all, "B", [-1500.0, 40.0], 120);
        assert_eq!(at(&all), [[1920, 0], [0, 0]]);
    }
    #[test]
    fn another_scale_leaves_no_gap() {
        let mut all = screens();
        let before = all[0].clone();
        all[0]["scale"] = json!(1.25);
        again(&mut all, &before, "A");
        assert_eq!(at(&all), [[0, 0], [1536, 0]]);
    }
    #[test]
    fn turned_on_it_goes_to_the_right() {
        let mut all = screens();
        all[0]["enabled"] = json!(false);
        let before = all[0].clone();
        all[0]["enabled"] = json!(true);
        all[1]["x"] = json!(0);
        again(&mut all, &before, "A");
        assert_eq!(at(&all), [[1920, 0], [0, 0]]);
    }
}

//! What is written in Blood (blood/nakar). The only place that calls outside Rust.
#![allow(unsafe_code)]

unsafe extern "C" {
    fn nakar_find(query: *const u8, query_n: usize, lines: *const u8, lines_n: usize, out: *mut u32, out_n: usize) -> u64;
    fn nakar_nacre(tones: *const u8, tones_n: usize, strength: f32, w: u32, h: u32, out: *mut u8, out_n: usize) -> u8;
    fn nakar_land(d: *mut i32, d_n: usize, who: u64, pull: i64);
    fn nakar_settle(d: *mut i32, d_n: usize, first: u64);
    fn nakar_grown(d: *mut i32, d_n: usize, who: u64, w: i64, h: i64);
    fn nakar_nako(s: *mut f32, s_n: usize, act: u32, how: u32, gx: f32, gy: f32, dt: f32, out: *mut f32, out_n: usize) -> u8;
    fn nakar_pad_press(d: *mut u8, d_n: usize, spot: *mut u64, spot_n: usize, key: *const u8, key_n: usize, fresh: u8);
    fn nakar_pad_tidy(d: *const u8, d_n: usize, comma: u8, out: *mut u8, out_n: usize) -> u64;
    fn nakar_pad_waits(d: *const u8, d_n: usize, at: u64) -> u8;
    fn nakar_next_ring(at: *const i64, at_n: usize, today: u64, days: u8, set: i64, from: i64) -> i64;
    fn nakar_count(c: *mut i64, c_n: usize, what: u8, now: i64);
    fn nakar_span(ms: i64, out: *mut u8, out_n: usize) -> u64;
    fn nakar_exact(ms: i64, comma: u8, out: *mut u8, out_n: usize) -> u64;
    fn nakar_laps(marks: *const i64, marks_n: usize, took: *mut i64, took_n: usize, ends: *mut i64, ends_n: usize);
    fn nakar_ceiling(most: f64) -> f64;
    fn nakar_heat(v: f64, least: f64, most: f64) -> f64;
    fn nakar_rank(by: *const f64, by_n: usize, then: *const f64, then_n: usize, up: u8, out: *mut u32, out_n: usize);
    fn nakar_trace(points: *const f64, points_n: usize, top: f64, room: u64, out: *mut f32, out_n: usize);
    fn nakar_ini_get(d: *const u8, d_n: usize, header: *const u8, header_n: usize, key: *const u8, key_n: usize, out: *mut u8, out_n: usize) -> i64;
}

/// The numbers of the best lines, the best first. A line: title, tab, description, tab, other words.
pub fn find(query: &str, lines: &str, most: usize) -> Vec<usize> {
    let mut out = vec![0u32; most];
    // SAFETY: each pointer goes with its own length, and `out` belongs only to this call
    let n = unsafe { nakar_find(query.as_ptr(), query.len(), lines.as_ptr(), lines.len(), out.as_mut_ptr(), out.len()) };
    out.truncate((n as usize).min(most));
    out.into_iter().map(|i| i as usize).collect()
}

/// The mother-of-pearl of the background: `tones` is the ground and three reflections.
pub fn nacre(tones: [[u8; 3]; 4], strength: f32, w: u32, h: u32) -> Vec<u8> {
    let mut out = vec![255u8; (w * h * 4) as usize];
    let tones = tones.as_flattened();
    // SAFETY: as above
    unsafe { nakar_nacre(tones.as_ptr(), tones.len(), strength, w, h, out.as_mut_ptr(), out.len()) };
    out
}

/// A screen on the table: x, y, width and height.
pub type Spot = [i32; 4];
/// Where `who` would stay if it were let go here, lined up with what is nearer than `pull`.
pub fn land(all: &mut [Spot], who: usize, pull: i32) {
    let d = all.as_flattened_mut();
    // SAFETY: as above
    unsafe { nakar_land(d.as_mut_ptr(), d.len(), who as u64, pull.into()) }
}
/// All together again, without gaps, from `first` outwards.
pub fn settle(all: &mut [Spot], first: usize) {
    let d = all.as_flattened_mut();
    // SAFETY: as above
    unsafe { nakar_settle(d.as_mut_ptr(), d.len(), first as u64) }
}
/// `who` was `w` × `h` and has another size: what was beside it stays beside it.
pub fn grown(all: &mut [Spot], who: usize, w: i32, h: i32) {
    let d = all.as_flattened_mut();
    // SAFETY: as above
    unsafe { nakar_grown(d.as_mut_ptr(), d.len(), who as u64, w.into(), h.into()) }
}

/// Nako, one step later: what it remembers, what it is asked, where it looks and how long has gone by. False when it is at rest.
pub fn nako(s: &mut [f32; 64], act: u32, how: u32, look: [f32; 2], dt: f32, out: &mut [[f32; 4]; 12]) -> bool {
    let out = out.as_flattened_mut();
    // SAFETY: as above
    unsafe { nakar_nako(s.as_mut_ptr(), s.len(), act, how, look[0], look[1], dt, out.as_mut_ptr(), out.len()) != 0 }
}

/// A key of the calculator, on what is written with the caret at `at` (in bytes). `fresh`: what is written is a result.
pub fn pad_press(text: &str, at: usize, key: &str, fresh: bool) -> (String, usize) {
    let mut d = text.as_bytes().to_vec();
    let mut spot = [d.len() as u64, at.min(d.len()) as u64];
    d.resize(d.len() + key.len() + 1, 0);
    // SAFETY: as above
    unsafe { nakar_pad_press(d.as_mut_ptr(), d.len(), spot.as_mut_ptr(), spot.len(), key.as_ptr(), key.len(), fresh.into()) };
    d.truncate(spot[0] as usize);
    (String::from_utf8_lossy(&d).into_owned(), spot[1] as usize)
}
/// The signs as they are drawn: 3*4 is 3×4.
pub fn pad_tidy(text: &str, comma: bool) -> String {
    let mut out = vec![0u8; text.len() * 3 + 1];
    // SAFETY: as above
    let n = unsafe { nakar_pad_tidy(text.as_ptr(), text.len(), comma.into(), out.as_mut_ptr(), out.len()) };
    out.truncate(n as usize);
    String::from_utf8_lossy(&out).into_owned()
}
/// Is a value expected at `at`, after an operator?
pub fn pad_waits(text: &str, at: usize) -> bool {
    // SAFETY: as above
    unsafe { nakar_pad_waits(text.as_ptr(), text.len(), at.min(text.len()) as u64) != 0 }
}

/// Next time an alarm rings after `from`, or 0. `at`: its hour today and the days that follow; `days`: those it repeats, one bit each (0, Sunday).
pub fn next_ring(at: &[i64; 8], today: u32, days: u8, set: i64, from: i64) -> i64 {
    // SAFETY: as above
    unsafe { nakar_next_ring(at.as_ptr(), at.len(), today.into(), days, set, from) }
}
/// A timer (how long it is, when it ends, what was left when it was stopped) after `what`: 0 stop or go on, 1 one more minute, 2 again.
pub fn count(mut c: [i64; 3], what: u8, now: i64) -> [i64; 3] {
    // SAFETY: as above
    unsafe { nakar_count(c.as_mut_ptr(), c.len(), what, now) };
    c
}
/// 754000 is 12:34.
pub fn span(ms: i64) -> String {
    let mut out = vec![0u8; 32];
    // SAFETY: as above
    let n = unsafe { nakar_span(ms, out.as_mut_ptr(), out.len()) };
    out.truncate(n as usize);
    String::from_utf8_lossy(&out).into_owned()
}
/// With tenths: 1:02,3.
pub fn exact(ms: i64, comma: bool) -> String {
    let mut out = vec![0u8; 32];
    // SAFETY: as above
    let n = unsafe { nakar_exact(ms, comma.into(), out.as_mut_ptr(), out.len()) };
    out.truncate(n as usize);
    String::from_utf8_lossy(&out).into_owned()
}
/// How long each lap took, and which was the fastest and the slowest (-1 when there are few).
pub fn laps(marks: &[i64]) -> (Vec<i64>, [i64; 2]) {
    let (mut took, mut ends) = (vec![0; marks.len()], [-1; 2]);
    // SAFETY: as above
    unsafe { nakar_laps(marks.as_ptr(), marks.len(), took.as_mut_ptr(), took.len(), ends.as_mut_ptr(), ends.len()) };
    (took, ends)
}
/// The order of a list by `by`, and by `then` those that are the same.
pub fn rank(by: &[f64], then: &[f64], up: bool) -> Vec<usize> {
    assert_eq!(by.len(), then.len());
    let mut out = vec![0u32; by.len()];
    // SAFETY: as above
    unsafe { nakar_rank(by.as_ptr(), by.len(), then.as_ptr(), then.len(), up.into(), out.as_mut_ptr(), out.len()) };
    out.into_iter().map(|i| i as usize).collect()
}
/// The last points of a line, from 0 to 1, against the right edge of one of `room` points. With `top` 0, the highest there is.
pub fn trace(points: &[f64], top: f64, room: u64) -> Vec<[f32; 2]> {
    let points = &points[points.len().saturating_sub(room as usize)..];
    let mut out = vec![[0f32; 2]; points.len()];
    let o = out.as_flattened_mut();
    // SAFETY: as above
    unsafe { nakar_trace(points.as_ptr(), points.len(), top, room, o.as_mut_ptr(), o.len()) };
    out
}

/// The top of a line that has none of its own, in bytes: a round number with some air.
pub fn ceiling(most: f64) -> f64 {
    // SAFETY: only numbers
    unsafe { nakar_ceiling(most) }
}
/// How much a number stands out, from 0 to 1.
pub fn heat(v: f64, least: f64, most: f64) -> f32 {
    // SAFETY: only numbers
    unsafe { nakar_heat(v, least, most) as f32 }
}

/// A value of a settings file (`[Section]`, `key=value`).
pub fn ini(d: &[u8], section: &str, key: &str) -> Option<String> {
    let header = format!("[{section}]");
    let mut out = vec![0u8; d.len().max(1)];
    // SAFETY: as above; a value is never longer than its file
    let n = unsafe { nakar_ini_get(d.as_ptr(), d.len(), header.as_ptr(), header.len(), key.as_ptr(), key.len(), out.as_mut_ptr(), out.len()) };
    out.truncate(usize::try_from(n).ok()?);
    Some(String::from_utf8_lossy(&out).into_owned())
}

#[cfg(test)]
mod tests {
    #[test]
    fn blood_answers() {
        assert_eq!(super::find("borrosa", "Luz\t\tnoche\nEscala\t\tpantalla borrosa\n", 4), [1]);
        assert_eq!(super::ini(b"[Formats]\nuse24h=false\n", "Formats", "use24h").as_deref(), Some("false"));
        assert_eq!(super::ini(b"[Formats]\n", "Formats", "use24h"), None);
        let (mut keeps, mut out) = ([0.0; 64], [[0.0; 4]; 12]);
        assert!(super::nako(&mut keeps, 2, 0, [0.0; 2], 0.016, &mut out) && out[2][0] < 0.0 && out[2][2] > 0.0);
        assert_eq!(super::pad_press("12+3", 2, "×", false), ("12×+3".into(), 4));
        assert_eq!(super::pad_press("25", 2, "7", true), ("7".into(), 1));
        assert!(super::pad_tidy("3*1.5", true) == "3×1,5" && super::pad_waits("8×", 3) && !super::pad_waits("8", 1));
        assert_eq!((super::span(754_000), super::exact(62_345, true)), ("12:34".into(), "1:02,3".into()));
        assert_eq!(super::count([10_000, 15_000, 0], 0, 9_000), [10_000, 0, 6_000]);
        assert_eq!(super::laps(&[30, 50, 90]), (vec![30, 20, 40], [20, 40]));
        assert_eq!(super::rank(&[1.0, 9.0, 1.0], &[5.0, 0.0, 7.0], false), [1, 2, 0]);
        assert_eq!(super::trace(&[0.0, 50.0], 100.0, 3), [[0.5, 1.0], [1.0, 0.5]]);
        assert_eq!((super::ceiling(3e6), super::heat(8.0, 1.0, 64.0)), (5_242_880.0, 0.5));
        assert_eq!(super::next_ring(&[5, 15, 25, 35, 45, 55, 65, 75], 0, 0, 9, 9), 15);
        assert_eq!(super::nacre([[9, 8, 7]; 4], 0.5, 2, 2)[..4], [9, 8, 7, 255]);
    }
}

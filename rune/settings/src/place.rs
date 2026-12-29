//! How this person's language writes dates, numbers and sizes. places.txt comes from places.js.
use crate::words::{fill, say};
use chrono::{DateTime, Local, Locale, NaiveDate, Timelike};
use std::{env, sync::OnceLock};

pub struct Place { code: &'static str, pub name: &'static str, long: &'static str, pub sample: &'static str, point: &'static str, pub twelve: bool, pub first: i64 }

fn find(code: &str) -> Option<Place> {
    let code = code.split(['.', '@']).next()?;
    let all = include_str!("places.txt");
    let exact = |c: &str| all.lines().find(|l| l.split('\t').next() == Some(c));
    // Only the language: the country it is named after, or the best known
    let own = match code { "en" => "en_US".into(), "zh" => "zh_CN".into(), "ja" => "ja_JP".into(), "ko" => "ko_KR".into(), "uk" => "uk_UA".into(), c => format!("{c}_{}", c.to_uppercase()) };
    let line = exact(code).or_else(|| exact(&own)).or_else(|| all.lines().find(|l| l.starts_with(&format!("{code}_"))))?;
    let v: Vec<&str> = line.split('\t').collect();
    Some(Place { code: v[0], name: v[1], long: v[2], sample: v[3], point: v[4], twelve: v[5] == "12", first: v[6].parse().unwrap_or(1) })
}
/// The place of a language code ("es_ES.UTF-8"); without one that is known, English.
pub fn of(code: &str) -> Place { find(code).or_else(|| find("en_US")).unwrap() }
pub fn here() -> &'static Place {
    static HERE: OnceLock<Place> = OnceLock::new();
    HERE.get_or_init(|| of(&["LC_ALL", "LC_TIME", "LANG"].into_iter().find_map(|v| env::var(v).ok().filter(|v| !v.is_empty())).unwrap_or_default()))
}
impl Place {
    pub fn date(&self, d: NaiveDate) -> String { d.format_localized(self.long, Locale::try_from(self.code).unwrap_or(Locale::en_US)).to_string() }
    pub fn today(&self) -> String { self.date(Local::now().date_naive()) }
}
pub fn number(v: f64, digits: usize) -> String { format!("{v:.digits$}").replace('.', here().point) }
pub fn size(bytes: f64) -> String {
    const K: f64 = 1024.0;
    if bytes >= K * K * K { fill("%1 GB", &[&number(bytes / K / K / K, 1)]) } else if bytes >= K * K { fill("%1 MB", &[&number(bytes / K / K, 0)]) }
    else if bytes >= K { fill("%1 KB", &[&number(bytes / K, 0)]) } else { fill("%1 B", &[&number(bytes, 0)]) }
}
/// "2026-11-25", as a release brings it.
pub fn day(d: &str) -> String { d.parse::<NaiveDate>().map_or(String::new(), |d| here().date(d)) }
/// When something was saved: today and yesterday, by their name.
pub fn moment(seconds: i64) -> String {
    let Some(d) = DateTime::from_timestamp(seconds, 0).filter(|_| seconds > 0).map(|d| d.with_timezone(&Local)) else { return String::new() };
    let time = clock(d.hour(), d.minute());
    match Local::now().date_naive().signed_duration_since(d.date_naive()).num_days() {
        0 => fill("Today at %1", &[&time]),
        1 => fill("Yesterday at %1", &[&time]),
        _ => format!("{} · {time}", d.date_naive().format_localized("%x", Locale::try_from(here().code).unwrap_or(Locale::en_US))),
    }
}
/// 12 or 24 hours: what the person chose or, without that, what their language does.
fn twelve() -> bool {
    static CHOSEN: OnceLock<Option<bool>> = OnceLock::new();
    CHOSEN.get_or_init(|| {
        let folder = env::var_os("XDG_CONFIG_HOME").map_or_else(|| std::path::Path::new(&env::var_os("HOME").unwrap_or_default()).join(".config"), Into::into);
        crate::blood::ini(&std::fs::read(folder.join("plasma-localerc")).ok()?, "Formats", "use24h").map(|v| v == "false") // untranslated
    }).unwrap_or(here().twelve)
}
fn clock(h: u32, m: u32) -> String { if twelve() { format!("{}:{m:02} {}", (h + 11) % 12 + 1, if h < 12 { "a. m." } else { "p. m." }) } else { format!("{h}:{m:02}") } }
/// How long ago: "checked 5 min ago".
pub fn ago(seconds: i64) -> String {
    if seconds <= 0 { return String::new(); }
    let min = ((Local::now().timestamp() - seconds) / 60).max(0);
    let (h, d) = ((min + 30) / 60, (min + 720) / 1440);
    match () {
        _ if min < 2 => say("checked just now"),
        _ if min < 60 => fill("checked %1 min ago", &[&min.to_string()]),
        _ if h <= 1 => say("checked 1 hour ago"),
        _ if h < 24 => fill("checked %1 hours ago", &[&h.to_string()]),
        _ if d <= 1 => say("checked yesterday"),
        _ => fill("checked %1 days ago", &[&d.to_string()]),
    }
}
/// "America/Bogota" → "Bogota".
pub fn zone(z: &str) -> String { z.rsplit('/').next().unwrap_or(z).replace('_', " ") }

#[cfg(test)]
mod tests {
    #[test]
    fn each_place_its_way() {
        let d = "2026-12-29".parse().unwrap();
        assert_eq!(super::of("es_ES.UTF-8").date(d), "martes, 29 de diciembre de 2026");
        assert_eq!(super::of("en_US.utf8").date(d), "Tuesday, December 29, 2026");
        assert_eq!(super::of("de").name, "Deutsch (Deutschland)");
        assert_eq!(super::of("xx").name, "English (United States)");
    }
}

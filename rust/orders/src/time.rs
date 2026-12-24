//! Parsing a time spoken in words: "in ten minutes", "tomorrow at seven thirty", "Mondays at 8 pm".
//! Works on words: those belonging to the time are consumed and what remains is what to remember.
use std::mem::MaybeUninit;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Now {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    /// 0, domingo
    pub week: u32,
    pub hour: u32,
    pub min: u32,
}

impl Now {
    pub fn from_machine() -> Self {
        // SAFETY: `localtime_r` fills the entire struct from a valid timestamp.
        let tm = unsafe {
            let t = libc::time(std::ptr::null_mut());
            let mut tm = MaybeUninit::<libc::tm>::zeroed();
            libc::localtime_r(&t, tm.as_mut_ptr());
            tm.assume_init()
        };
        Now {
            year: tm.tm_year + 1900,
            month: tm.tm_mon as u32 + 1,
            day: tm.tm_mday as u32,
            week: tm.tm_wday as u32,
            hour: tm.tm_hour as u32,
            min: tm.tm_min as u32,
        }
    }
}

/// Milliseconds of a moment on the computer's calendar; extra days roll over to the next month.
pub fn season(a: &Now, days: i64, hour: u32, min: u32) -> i64 {
    // SAFETY: `mktime` only reads and normalizes the struct it receives.
    unsafe {
        let mut tm = MaybeUninit::<libc::tm>::zeroed().assume_init();
        tm.tm_year = a.year - 1900;
        tm.tm_mon = a.month as i32 - 1;
        tm.tm_mday = a.day as i32 + days as i32;
        tm.tm_hour = hour as i32;
        tm.tm_min = min as i32;
        tm.tm_isdst = -1;
        libc::mktime(&mut tm) * 1000
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum When {
    /// In that many seconds
    Inside(u64),
    /// At a time: in `days` days or, with `each`, on those weekdays
    Hour {
        hour: u32,
        min: u32,
        days: i64,
        each: Vec<u32>,
    },
}

#[derive(Clone, Debug)]
pub struct Word {
    pub how: String,
    pub n: String,
    pub used: bool,
}

pub fn number(w: &str) -> Option<u32> {
    if let Ok(n) = w.parse() {
        return Some(n);
    }
    const ONE: &[(&str, u32)] = &[
        ("un", 1),
        ("una", 1),
        ("uno", 1),
        ("dos", 2),
        ("tres", 3),
        ("cuatro", 4),
        ("cinco", 5),
        ("seis", 6),
        ("siete", 7),
        ("ocho", 8),
        ("nueve", 9),
        ("diez", 10),
        ("once", 11),
        ("doce", 12),
        ("trece", 13),
        ("catorce", 14),
        ("quince", 15),
        ("dieciseis", 16),
        ("diecisiete", 17),
        ("dieciocho", 18),
        ("diecinueve", 19),
        ("veinte", 20),
        ("veintiuno", 21),
        ("veintiuna", 21),
        ("veintidos", 22),
        ("veintitres", 23),
        ("veinticuatro", 24),
        ("veinticinco", 25),
        ("veintiseis", 26),
        ("veintisiete", 27),
        ("veintiocho", 28),
        ("veintinueve", 29),
        ("treinta", 30),
        ("cuarenta", 40),
        ("cincuenta", 50),
        ("sesenta", 60),
        ("setenta", 70),
        ("ochenta", 80),
        ("noventa", 90),
        ("cien", 100),
        ("a", 1),
        ("an", 1),
        ("one", 1),
        ("two", 2),
        ("three", 3),
        ("four", 4),
        ("five", 5),
        ("six", 6),
        ("seven", 7),
        ("eight", 8),
        ("nine", 9),
        ("ten", 10),
        ("eleven", 11),
        ("twelve", 12),
        ("fifteen", 15),
        ("twenty", 20),
        ("thirty", 30),
        ("forty", 40),
        ("fifty", 50),
        ("sixty", 60),
        ("hundred", 100),
    ];
    ONE.iter().find(|u| u.0 == w).map(|u| u.1)
}

fn unit(w: &str) -> Option<u64> {
    Some(match w {
        "segundo" | "segundos" | "seg" | "s" | "second" | "seconds" => 1,
        "minuto" | "minutos" | "min" | "mins" | "minute" | "minutes" => 60,
        "hora" | "horas" | "h" | "hour" | "hours" => 3600,
        "dia" | "dias" | "day" | "days" => 86400,
        "semana" | "semanas" | "week" | "weeks" => 604_800,
        _ => return None,
    })
}

fn week_day(w: &str) -> Option<u32> {
    Some(match w {
        "domingo" | "domingos" | "sunday" | "sundays" => 0,
        "lunes" | "monday" | "mondays" => 1,
        "martes" | "tuesday" | "tuesdays" => 2,
        "miercoles" | "wednesday" | "wednesdays" => 3,
        "jueves" | "thursday" | "thursdays" => 4,
        "viernes" | "friday" | "fridays" => 5,
        "sabado" | "sabados" | "saturday" | "saturdays" => 6,
        _ => return None,
    })
}

fn month(w: &str) -> Option<u32> {
    const M: [&str; 12] = [
        "enero",
        "febrero",
        "marzo",
        "abril",
        "mayo",
        "junio",
        "julio",
        "agosto",
        "septiembre",
        "octubre",
        "noviembre",
        "diciembre",
    ];
    M.iter().position(|m| *m == w).map(|i| i as u32 + 1)
}

/// A number that can span several words: "45", "thirty five". Returns how many it consumes.
fn number_in(p: &[Word], i: usize) -> Option<(u32, usize)> {
    let n = number(&p.get(i)?.n)?;
    if (20..100).contains(&n)
        && n % 10 == 0
        && p.get(i + 1).is_some_and(|w| w.n == "y")
        && let Some(u) = p.get(i + 2).and_then(|w| number(&w.n)).filter(|u| *u < 10)
        && p[i + 2].n != "un"
    {
        return Some((n + u, 3));
    }
    Some((n, 1))
}

/// A duration starting at `i`: "ten minutes", "2 hours and 15 minutes", "hour and a half", "half an hour", "5min".
pub fn duration(p: &[Word], i: usize) -> Option<(u64, usize)> {
    let w = |k: usize| p.get(i + k).map_or("", |w| w.n.as_str());
    match (w(0), w(1), w(2), w(3)) {
        ("media", "hora", ..) => return Some((1800, 2)),
        ("medio", "minuto", ..) => return Some((30, 2)),
        ("half", "an", "hour", _) => return Some((1800, 3)),
        ("un", "cuarto", "de", "hora") => return Some((900, 4)),
        ("cuarto", "de", "hora", _) => return Some((900, 3)),
        ("tres", "cuartos", "de", "hora") => return Some((2700, 4)),
        ("un", "rato", ..) | ("un", "ratito", ..) | ("a", "while", ..) => return Some((1800, 2)),
        _ => {}
    }
    // 5min, 30s, 2h
    let pasted = w(0);
    let cut = pasted.find(|c: char| !c.is_ascii_digit()).unwrap_or(0);
    let (n, u, mut uses) = if cut > 0 {
        (pasted[..cut].parse::<u32>().ok()?, unit(&pasted[cut..])?, 1)
    } else if pasted == "hora" {
        (1, 3600, 1)
    } else {
        let (n, k) = number_in(p, i)?;
        (n, unit(w(k))?, k + 1)
    };
    let mut s = u64::from(n) * u;
    if w(uses) == "y" && w(uses + 1) == "media" {
        s += u / 2;
        uses += 2;
    } else if w(uses) == "y" && w(uses + 1) == "cuarto" {
        s += u / 4;
        uses += 2;
    } else {
        let jump = usize::from(matches!(w(uses), "y" | "and" | "con"));
        if let Some((m, k)) = duration(p, i + uses + jump).filter(|(m, _)| *m < u) {
            s += m;
            uses += jump + k;
        }
    }
    (s > 0 && s <= 366 * 86400).then_some((s, uses))
}

/// The time at `i`, with "a las" already stripped: "7", "7:30", "seven thirty", "quarter to eight", "7pm".
fn clock(p: &[Word], i: usize) -> Option<(u32, u32, Option<bool>, usize)> {
    let w = |k: usize| p.get(i + k).map_or("", |w| w.n.as_str());
    let first = w(0);
    let (mut text, mut pm) = (first, None);
    for (end, v) in [("pm", true), ("am", false)] {
        if let Some(t) = first
            .strip_suffix(end)
            .filter(|t| t.ends_with(|c: char| c.is_ascii_digit()))
        {
            (text, pm) = (t, Some(v));
        }
    }
    let (mut h, mut m, mut uses) = if let Some((h, m)) = text.split_once([':', '.']) {
        (h.parse().ok()?, m.parse().ok()?, 1)
    } else {
        let n: u32 = text.parse().ok().or_else(|| number(text))?;
        (n, 0, 1)
    };
    if m == 0 && w(uses) == "y" {
        match w(uses + 1) {
            "media" => (m, uses) = (30, uses + 2),
            "cuarto" => (m, uses) = (15, uses + 2),
            _ => {
                if let Some((n, k)) = number_in(p, i + uses + 1).filter(|(n, _)| *n < 60)
                    && unit(w(uses + 1 + k)).is_none_or(|u| u == 60)
                {
                    m = n;
                    uses += 1 + k;
                }
            }
        }
    } else if m == 0 && w(uses) == "menos" {
        let subtracts = if w(uses + 1) == "cuarto" {
            Some((15, 1))
        } else {
            number_in(p, i + uses + 1)
        };
        if let Some((n, k)) = subtracts.filter(|(n, _)| *n < 60 && *n > 0) {
            h = if h == 0 { 23 } else { h - 1 };
            m = 60 - n;
            uses += 1 + k;
        }
    } else if m == 0
        && let Some((n, k)) = number_in(p, i + uses).filter(|(n, _)| (10..60).contains(n))
        && unit(w(uses + k)).is_none()
    {
        m = n; // "seven thirty"
        uses += k;
    }
    if w(uses) == "en" && w(uses + 1) == "punto" {
        uses += 2;
    }
    match (w(uses), w(uses + 1)) {
        ("pm" | "p.m." | "p.m", _) => (pm, uses) = (Some(true), uses + 1),
        ("am" | "a.m." | "a.m", _) => (pm, uses) = (Some(false), uses + 1),
        ("h" | "horas" | "hrs", _) => uses += 1,
        _ => {}
    }
    (h < 24 && m < 60).then_some((h, m, pm, uses))
}

/// Finds a time in the sentence and consumes its words.
pub fn when(p: &mut [Word], a: &Now) -> Option<When> {
    let spends =
        |p: &mut [Word], de: usize, n: usize| p[de..de + n].iter_mut().for_each(|w| w.used = true);
    let mut days: Option<i64> = None;
    let mut each: Vec<u32> = Vec::new();
    let mut hour: Option<(u32, u32, Option<bool>)> = None;
    let mut part: Option<(u32, bool)> = None; // default hour and whether it is afternoon
    let mut sum: Option<u64> = None;
    let mut i = 0;
    while i < p.len() {
        let w = |k: usize| p.get(i + k).map_or("", |w| w.n.as_str());
        let preview = if i > 0 {
            p[i - 1].n.clone()
        } else {
            String::new()
        };
        let before = usize::from(
            i > 0
                && matches!(
                    preview.as_str(),
                    "el" | "para" | "de" | "on" | "este" | "proximo"
                )
                && !p[i - 1].used,
        );
        let mut n = 0;
        match (w(0), w(1), w(2)) {
            ("en" | "in", ..) if sum.is_none() => {
                if let Some((s, k)) = duration(p, i + 1) {
                    sum = Some(s);
                    n = 1 + k;
                }
            }
            ("dentro", "de", _) if sum.is_none() => {
                if let Some((s, k)) = duration(p, i + 2) {
                    sum = Some(s);
                    n = 2 + k;
                }
            }
            ("a" | "para" | "sobre", "las" | "la", _) if hour.is_none() => {
                if let Some((h, m, pm, k)) = clock(p, i + 2) {
                    hour = Some((h, m, pm));
                    n = 2 + k;
                }
            }
            ("las", ..) | ("at", ..) if hour.is_none() => {
                if let Some((h, m, pm, k)) = clock(p, i + 1) {
                    hour = Some((h, m, pm));
                    n = 1 + k;
                }
            }
            ("al" | "a", "mediodia", _) => (hour, n) = (Some((12, 0, Some(true))), 2),
            ("a", "medianoche", _) => {
                hour = Some((0, 0, Some(false)));
                n = 2;
            }
            ("de" | "por" | "en", "la", "manana") => (part, n) = (Some((9, false)), 3),
            ("de" | "por" | "en", "la", "madrugada") => (part, n) = (Some((5, false)), 3),
            ("de" | "por" | "en", "la", "tarde") => (part, n) = (Some((17, true)), 3),
            ("de" | "por" | "en", "la", "noche") => (part, n) = (Some((21, true)), 3),
            ("esta", "tarde", _) => (part, days, n) = (Some((17, true)), Some(0), 2),
            ("esta", "noche", _) => (part, days, n) = (Some((21, true)), Some(0), 2),
            ("tonight", ..) => (part, days, n) = (Some((21, true)), Some(0), 1),
            ("pasado", "manana", _) => (days, n) = (Some(2), 2),
            ("manana" | "tomorrow", ..) => (days, n) = (Some(1), 1),
            ("hoy" | "today", ..) => (days, n) = (Some(0), 1),
            ("todos", "los", "dias") => (each, n) = ((0..7).collect(), 3),
            ("cada", "dia", _) | ("every", "day", _) => (each, n) = ((0..7).collect(), 2),
            ("entre", "semana", _) => (each, n) = ((1..6).collect(), 2),
            ("weekdays", ..) => (each, n) = ((1..6).collect(), 1),
            ("fines" | "fin", "de", "semana") => (each, n) = (vec![0, 6], 3),
            ("lunes", "a", "viernes") => (each, n) = ((1..6).collect(), 3),
            _ => {
                if let Some(d) = week_day(w(0)) {
                    let repeats = matches!(preview.as_str(), "los" | "cada" | "every")
                        || (!each.is_empty() && matches!(preview.as_str(), "y" | "and" | ","));
                    if repeats {
                        if !each.contains(&d) {
                            each.push(d);
                        }
                        p[i - 1].used = true;
                    } else {
                        let missing = (i64::from(d) - i64::from(a.week)).rem_euclid(7);
                        days = Some(if missing == 0 { 7 } else { missing });
                    }
                    n = 1;
                } else if let Some((d, k)) = number_in(p, i).filter(|(d, _)| (1..=31).contains(d))
                    && p.get(i + k).is_some_and(|w| w.n == "de")
                    && let Some(m) = p.get(i + k + 1).and_then(|w| month(&w.n))
                {
                    let today = season(a, 0, 12, 0);
                    let en = |year| {
                        season(
                            &Now {
                                year,
                                month: m,
                                day: d,
                                ..*a
                            },
                            0,
                            12,
                            0,
                        )
                    };
                    let when = if en(a.year) < today {
                        en(a.year + 1)
                    } else {
                        en(a.year)
                    };
                    days = Some((when - today + 43_200_000).div_euclid(86_400_000));
                    n = k + 2;
                }
            }
        }
        if n > 0 {
            spends(p, i - before, n + before);
            i += n;
        } else {
            i += 1;
        }
    }
    if matches!(p.iter().rposition(|w| !w.used), Some(k) if matches!(p[k].n.as_str(), "los" | "el" | "y") && k + 1 < p.len())
    {
        let k = p.iter().rposition(|w| !w.used)?;
        p[k].used = true;
    }
    if let Some(s) = sum {
        return Some(When::Inside(s));
    }
    if hour.is_none() && part.is_none() && days.is_none() && each.is_empty() {
        return None;
    }
    let (mut h, m, pm) =
        hour.unwrap_or_else(|| (part.map_or(9, |x| x.0), 0, Some(part.is_some_and(|x| x.1))));
    let afternoon = pm.or(part.map(|x| x.1));
    let ya = a.hour * 60 + a.min;
    match afternoon {
        Some(true) if h < 12 && !(part == Some((21, true)) && h < 5) => h += 12,
        Some(false) if h == 12 => h = 0,
        // "at 7", nothing else: the next one that comes
        None if (1..12).contains(&h)
            && each.is_empty()
            && days.unwrap_or(0) == 0
            && h * 60 + m <= ya
            && (h + 12) * 60 + m > ya =>
        {
            h += 12
        }
        _ => {}
    }
    let pass = h * 60 + m <= ya;
    let days = match days {
        Some(0) | None if each.is_empty() && pass => 1,
        Some(d) => d,
        None => 0,
    };
    each.sort_unstable();
    Some(When::Hour {
        hour: h,
        min: m,
        days,
        each,
    })
}

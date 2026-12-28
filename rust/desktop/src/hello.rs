//! `nakar hello`: the greeting of the terminal. The logo drawn with letters, what computer this is and how it is doing, and one thing worth knowing.
//! It adapts to the size of the window: without room for the logo, only the words; in a small one, only the first line.
use nakar_language::{decimal, t, tr};
use nakar_machine::{graphics, names};
use std::{
    env,
    fmt::Write as _,
    fs,
    io::{IsTerminal, Write},
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

const LOGO: [&str; 11] = [
    " ▗▄█████████▌    ████▄▖ ",
    "▐███████████▌    ██████▌",
    "█████████████    ███████",
    "█████████████▙   ███████",
    "██████████████▖  ███████",
    "███████ ▝██████▖ ███████",
    "███████  ▝██████████████",
    "███████   ▜█████████████",
    "███████    █████████████",
    "▐██████    ▐███████████▌",
    " ▝▀████    ▐█████████▀▘ ",
];
const ACROSS: usize = 24;
/// The nacre of the logo, from one corner to the other.
const NACRE: [(f32, [f32; 3]); 6] = [
    (0.0, [255., 201., 163.]),
    (0.26, [255., 107., 74.]),
    (0.44, [242., 163., 192.]),
    (0.58, [184., 166., 242.]),
    (0.76, [47., 185., 181.]),
    (1.0, [38., 140., 176.]),
];

fn nacre(at: f32) -> String {
    let at = at.clamp(0.0, 1.0);
    let i = NACRE.iter().rposition(|n| n.0 <= at).unwrap_or(0).min(4);
    let ((a, from), (b, to)) = (NACRE[i], NACRE[i + 1]);
    let k = (at - a) / (b - a);
    let [r, g, b] = [0, 1, 2].map(|c| (from[c] + (to[c] - from[c]) * k) as u8);
    format!("\x1b[38;2;{r};{g};{b}m")
}

fn drawing(row: usize) -> String {
    let mut out = String::new();
    for (i, c) in LOGO[row].chars().enumerate() {
        if c != ' ' {
            out += &nacre(
                (i as f32 / (ACROSS - 1) as f32 + row as f32 / (LOGO.len() - 1) as f32) / 2.0,
            );
        }
        out.push(c);
    }
    out + "\x1b[0m"
}

/// A thin bar, filled up to `part`.
fn bar(part: f64) -> String {
    const LONG: usize = 14;
    let full = (part.clamp(0.0, 1.0) * LONG as f64).round() as usize;
    let mut out = String::new();
    for i in 0..LONG {
        if i < full {
            out += &nacre(0.2 + 0.6 * i as f32 / LONG as f32);
        } else if i == full {
            out += "\x1b[90m";
        }
        out.push('━');
    }
    out + "\x1b[0m"
}

fn size(bytes: u64) -> String {
    let gb = bytes as f64 / (1u64 << 30) as f64;
    if gb < 10.0 {
        decimal(format!("{gb:.1}"))
    } else {
        format!("{gb:.0}")
    }
}

fn used(used: u64, all: u64) -> String {
    let says = tr!("{used} of {all} GB", used = size(used), all = size(all));
    format!("{} {says}", bar(used as f64 / all.max(1) as f64))
}

fn memory(root: &Path) -> Option<String> {
    let text = fs::read_to_string(root.join("proc/meminfo")).ok()?;
    let read = |name: &str| -> Option<u64> {
        let line = text.lines().find_map(|l| l.strip_prefix(name))?;
        Some(line.split_whitespace().next()?.parse::<u64>().ok()? * 1024)
    };
    let all = read("MemTotal:")?;
    Some(used(all.saturating_sub(read("MemAvailable:")?), all))
}

fn disk() -> Option<String> {
    let v = rustix::fs::statvfs(env::home_dir()?).ok()?;
    let (all, free) = (v.f_blocks * v.f_frsize, v.f_bavail * v.f_frsize);
    (all > 0).then(|| used(all - free.min(all), all))
}

fn since(root: &Path) -> Option<String> {
    let text = fs::read_to_string(root.join("proc/uptime")).ok()?;
    let m = text.split('.').next()?.parse::<u64>().ok()? / 60;
    Some(match (m / 1440, m / 60 % 24, m % 60) {
        (0, 0, m) => tr!("{m} min", m = m),
        (0, h, m) => tr!("{h} h {m} min", h = h, m = m),
        (d, h, _) => tr!("{d} d {h} h", d = d, h = h),
    })
}

/// "Ana", as they wrote it, or the name of their account.
fn person() -> String {
    let user = env::var("USER").unwrap_or_default();
    let its = fs::read_to_string("/etc/passwd").unwrap_or_default();
    let whole = its
        .lines()
        .find(|l| l.starts_with(&format!("{user}:")))
        .and_then(|l| l.split(':').nth(4))
        .unwrap_or_default();
    let first = whole.split([',', ' ']).next().unwrap_or_default();
    let name = if first.is_empty() { &user } else { first };
    let mut letters = name.chars();
    letters
        .next()
        .map(|c| c.to_uppercase().chain(letters).collect())
        .unwrap_or_default()
}

fn greeting() -> String {
    let hour = glib::DateTime::now_local().map_or(12, |d| d.hour());
    let says = match hour {
        5..=11 => t("Good morning"),
        12..=18 => t("Good afternoon"),
        _ => t("Good evening"),
    };
    match person() {
        p if p.is_empty() => says.into(),
        p => format!("{says}, {p}"),
    }
}

/// One each time: what the terminal can do and is not seen.
fn tip() -> &'static str {
    let all = [
        t("The gray text is something you already wrote: → accepts it"),
        t("Ctrl+Shift+D splits the window in two"),
        t("Ctrl+click opens a link or a file"),
        t("Ctrl+R searches everything you have written"),
        t("Drop a file here to write its path"),
        t("Ctrl++ and Ctrl+− change the size of the letters"),
        t("When something takes long, NakarOS tells you when it ends"),
        t("“nakar hello” brings this back whenever you want"),
        t("Ctrl+Shift+F searches in what is on the screen and above"),
    ];
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.subsec_nanos() / 1000);
    all[now as usize % all.len()]
}

fn width(text: &str) -> usize {
    // enough for what is written here: Chinese, Japanese and Korean letters take two
    text.chars()
        .map(|c| {
            if ('\u{1100}'..='\u{ffdc}').contains(&c) && !('\u{2000}'..='\u{2e7f}').contains(&c) {
                2
            } else {
                1
            }
        })
        .sum()
}

fn cut(text: &str, most: usize) -> String {
    if width(text) <= most {
        return text.into();
    }
    let (mut out, mut has) = (String::new(), 0);
    for c in text.chars() {
        has += width(c.encode_utf8(&mut [0; 4]));
        if has >= most {
            break;
        }
        out.push(c);
    }
    out.push('…'); // untranslated
    out
}

pub fn write(columns: usize, rows: usize, root: &Path) -> String {
    let version = fs::read_to_string(root.join("etc/nakar/version"))
        .map(|v| format!(" {}", v.trim()))
        .unwrap_or_default();
    let system: String = format!("NakarOS{version}");
    let system: String = system
        .chars()
        .enumerate()
        .map(|(i, c)| format!("{}{c}", nacre(0.15 + i as f32 / 18.0)))
        .collect();
    let first = format!("\x1b[1m{}\x1b[0m", greeting());
    if columns < 40 || rows < 14 {
        return format!("\n  {first}  {system}\x1b[0m\n");
    }
    let report = nakar_machine::detect(root);
    let cards: Vec<String> = report
        .gpus
        .iter()
        .filter_map(|g| graphics::name(root, g.ids.0, g.ids.1))
        .collect();
    let kernel = fs::read_to_string(root.join("proc/sys/kernel/osrelease")).unwrap_or_default();
    let kernel = kernel
        .trim()
        .split('-')
        .next()
        .unwrap_or_default()
        .to_owned();
    let facts: Vec<(&str, String)> = [
        (t("Computer"), Some(names::model(root))),
        (t("Processor"), Some(names::processor(root))),
        (nakar_language::t("Graphics"), Some(cards.join(" · "))),
        (t("Memory"), memory(root)),
        (t("Disk"), disk()),
        (t("Running for"), since(root)),
    ]
    .into_iter()
    .filter_map(|(name, v)| v.filter(|v| !v.is_empty()).map(|v| (name, v)))
    .collect();
    let drawn = columns >= ACROSS + 44;
    let left = if drawn { ACROSS + 6 } else { 2 };
    let names = facts.iter().map(|f| width(f.0)).max().unwrap_or(0) + 3;
    // without room, the bars go first
    let bars = columns >= left + names + 32;
    let mut said = vec![
        first,
        format!("{system}\x1b[0m \x1b[90m· Linux {kernel}\x1b[0m"), // untranslated
        String::new(),
    ];
    for (name, value) in &facts {
        let value = if value.contains('\x1b') && bars {
            value.clone()
        } else if let Some((_, words)) = value.split_once("\x1b[0m ") {
            cut(words, columns.saturating_sub(left + names + 1))
        } else {
            cut(value, columns.saturating_sub(left + names + 1))
        };
        said.push(format!(
            "\x1b[90m{name}{}\x1b[0m{value}",
            " ".repeat(names - width(name))
        ));
    }
    said.push(String::new());
    said.push((1..7).map(|i| format!("\x1b[3{i}m●\x1b[0m ")).collect());
    let mut out = String::from("\n");
    for i in 0..said.len().max(if drawn { LOGO.len() } else { 0 }) {
        let art = if drawn {
            LOGO.get(i).map_or(" ".repeat(ACROSS), |_| drawing(i))
        } else {
            String::new()
        };
        let line = said.get(i).map_or("", String::as_str);
        let _ = writeln!(out, "  {art}{}{line}", if drawn { "    " } else { "" });
    }
    let _ = write!(
        out,
        "\n  {}✦\x1b[0m \x1b[90m{}\x1b[0m\n",
        nacre(0.6),
        cut(tip(), columns.saturating_sub(5))
    );
    out
}

pub fn order() -> anyhow::Result<()> {
    let out = std::io::stdout();
    let (columns, rows) = rustix::termios::tcgetwinsize(&out)
        .map_or((80, 24), |s| (s.ws_col as usize, s.ws_row as usize));
    let text = write(columns, rows, Path::new("/"));
    let text = if out.is_terminal() {
        text
    } else {
        plain(&text)
    };
    Ok((&out).write_all(text.as_bytes())?)
}

/// Without colours, for a file or another program.
fn plain(text: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for c in text.chars() {
        match (inside, c) {
            (false, '\x1b') => inside = true,
            (true, 'm') => inside = false,
            (true, _) => (),
            (false, c) => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn never_wider_than_the_window() {
        for columns in [40, 56, 66, 80, 140] {
            for line in plain(&write(columns, 40, Path::new("/"))).lines() {
                assert!(width(line.trim_end()) <= columns, "{columns}: {line}");
            }
        }
        assert_eq!(write(38, 40, Path::new("/")).lines().count(), 2);
        assert!(LOGO.iter().all(|l| l.chars().count() == ACROSS));
    }

    #[test]
    fn cuts_what_does_not_fit() {
        assert_eq!(cut("GeForce RTX 4050", 8), "GeForce…");
        assert_eq!(cut("日本語", 6), "日本語");
        assert_eq!(width(&cut("日本語です", 6)), 5);
    }
}

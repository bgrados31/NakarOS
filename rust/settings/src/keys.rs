// untranslated: from here
//! Key combinations: text ("Meta+Shift+H") and Qt numbers sent by D-Bus.
//! In a list they are separated by ", ", which cannot be confused with the comma key itself ("Meta+,").

const NAMED: &[(&str, i32)] = &[
    ("esc", 0x0100_0000),
    ("escape", 0x0100_0000),
    ("tab", 0x0100_0001),
    ("backtab", 0x0100_0002),
    ("backspace", 0x0100_0003),
    ("return", 0x0100_0004),
    ("enter", 0x0100_0005),
    ("ins", 0x0100_0006),
    ("insert", 0x0100_0006),
    ("del", 0x0100_0007),
    ("delete", 0x0100_0007),
    ("pause", 0x0100_0008),
    ("print", 0x0100_0009),
    ("sysreq", 0x0100_000a),
    ("home", 0x0100_0010),
    ("end", 0x0100_0011),
    ("left", 0x0100_0012),
    ("up", 0x0100_0013),
    ("right", 0x0100_0014),
    ("down", 0x0100_0015),
    ("pgup", 0x0100_0016),
    ("pgdown", 0x0100_0017),
    ("meta", 0x0100_0022),
    ("menu", 0x0100_0055),
    ("space", 0x20),
    ("volume down", 0x0100_0070),
    ("volume mute", 0x0100_0071),
    ("volume up", 0x0100_0072),
    ("media play", 0x0100_0080),
    ("media stop", 0x0100_0081),
    ("media previous", 0x0100_0082),
    ("media next", 0x0100_0083),
    ("media pause", 0x0100_0085),
    ("toggle media play/pause", 0x0100_0086),
    ("home page", 0x0100_0090),
    ("favorites", 0x0100_0091),
    ("search", 0x0100_0092),
    ("launch mail", 0x0100_00a0),
    ("launch media", 0x0100_00a1),
    ("monitor brightness up", 0x0100_00b2),
    ("monitor brightness down", 0x0100_00b3),
    ("keyboard light on/off", 0x0100_00b4),
    ("keyboard brightness up", 0x0100_00b5),
    ("keyboard brightness down", 0x0100_00b6),
    ("power off", 0x0100_00b7),
    ("eject", 0x0100_00b9),
    ("screensaver", 0x0100_00ba),
    ("calculator", 0x0100_00cb),
    ("sleep", 0x0100_0103),
    ("microphone mute", 0x0100_0113),
    ("microphone volume up", 0x0100_011d),
    ("microphone volume down", 0x0100_011e),
];

/// Qt's number for a combination, or nothing if it is not usable.
pub fn code(combo: &str) -> Option<i32> {
    let mut rest = combo.trim();
    let mut code = 0;
    while let Some((m, r)) = rest
        .split_once('+')
        .filter(|(m, r)| !m.is_empty() && !r.is_empty())
    {
        code |= match m.trim().to_ascii_lowercase().as_str() {
            "shift" => 0x0200_0000,
            "ctrl" => 0x0400_0000,
            "alt" => 0x0800_0000,
            "meta" => 0x1000_0000,
            "num" => 0x2000_0000,
            _ => return None,
        };
        rest = r;
    }
    let name = rest.trim().to_lowercase();
    if let Some((_, k)) = NAMED.iter().find(|(n, _)| *n == name) {
        return Some(code | k);
    }
    if let Some(n) = name.strip_prefix('f').and_then(|n| n.parse::<i32>().ok()) {
        return (1..=35).contains(&n).then_some(code | (0x0100_002f + n));
    }
    // Application launch keys: "Launch (0)" … "Launch (F)"
    if let Some(n) = name
        .strip_prefix("launch (")
        .and_then(|n| i32::from_str_radix(n.strip_suffix(')')?, 16).ok())
        .filter(|n| (0..16).contains(n))
    {
        return Some(code | (0x0100_00a2 + n));
    }
    let mut chars = rest.trim().chars();
    match (chars.next(), chars.next()) {
        // Qt only distinguishes letters by uppercase
        (Some(c), None) if !c.is_control() => {
            let mut up = c.to_uppercase();
            let c = up.next().filter(|_| up.next().is_none()).unwrap_or(c);
            Some(code | c as i32)
        }
        _ => None,
    }
}

pub fn list(text: &str) -> Vec<String> {
    text.split(", ")
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "none")
        .map(String::from)
        .collect()
}

/// The value of an action in `kglobalshortcutsrc`: "active,default,description", with each group's keys
/// separated by tabs. Literal commas are escaped with a backslash, and KConfig doubles backslashes.
pub fn separate(value: &str) -> Vec<String> {
    let mut text = String::new();
    let mut it = value.chars();
    while let Some(c) = it.next() {
        match (c, c == '\\') {
            (_, true) => match it.next() {
                Some('t') => text.push('\t'),
                Some('s') => text.push(' '),
                Some('n') => text.push('\n'),
                Some(o) => text.push(o),
                None => {}
            },
            _ => text.push(c),
        }
    }
    let mut out = vec![String::new()];
    let mut it = text.chars();
    while let Some(c) = it.next() {
        match c {
            '\\' => out.last_mut().unwrap().extend(it.next()),
            ',' if out.len() < 3 => out.push(String::new()),
            _ => out.last_mut().unwrap().push(c),
        }
    }
    out
}

pub fn join(parts: &[&str]) -> String {
    parts
        .iter()
        .map(|p| {
            p.replace('\\', "\\\\\\\\")
                .replace(',', "\\\\,")
                .replace('\t', "\\t")
        })
        .collect::<Vec<_>>()
        .join(",")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn qt_numbers() {
        for (t, n) in [
            ("Meta+Shift+H", 0x1200_0048),
            ("shift+meta+h", 0x1200_0048),
            ("Meta", 0x0100_0022),
            ("Ctrl++", 0x0400_002b),
            ("Meta+,", 0x1000_002c),
            ("Alt+F4", 0x0900_0033),
            ("Meta+Ñ", 0x1000_00d1),
            ("Volume Up", 0x0100_0072),
        ] {
            assert_eq!(code(t), Some(n), "{t}");
        }
        for t in ["", "Hello", "Meta+Hola", "F99", "Cosa+A"] {
            assert_eq!(code(t), None, "{t}");
        }
    }

    #[test]
    fn round_trip() {
        let v = join(&["Meta+,\tMeta+Q", "none", "Cerrar, y ya"]);
        assert_eq!(v, "Meta+\\\\,\\tMeta+Q,none,Cerrar\\\\, y ya");
        assert_eq!(separate(&v), ["Meta+,\tMeta+Q", "none", "Cerrar, y ya"]);
        assert_eq!(
            separate("Meta+A\\tMeta+B,none,Una"),
            ["Meta+A\tMeta+B", "none", "Una"]
        );
        assert_eq!(list("Meta+,, Meta+X"), ["Meta+,", "Meta+X"]);
    }
}

// untranslated: to here

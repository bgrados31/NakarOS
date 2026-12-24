//! Whether what was heard is meant for Nako. Speech recognition writes the name as it sounds ("Naco", "Nacko", "Oyennaco"), so it is
//! compared phonetically rather than by spelling. What people say is not translated: untranslated: from here

const GREETINGS: &[&str] = &[
    "oye", "oiga", "hey", "ey", "hola", "ok", "okay", "eh", "hoy", "hi", "hello",
];

/// How a word sounds: no accents, no silent or double letters, and sounds-alike letters mapped together.
fn plays(p: &str) -> String {
    let mut s = String::new();
    let lyrics: Vec<char> = p.to_lowercase().chars().collect();
    for (i, c) in lyrics.iter().enumerate() {
        let sig = lyrics.get(i + 1).copied().unwrap_or(' ');
        let c = match c {
            'á' | 'à' | 'â' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'ï' | 'y' => 'i',
            'ó' | 'ò' | 'ô' | 'ö' => 'o',
            'ú' | 'ù' | 'ü' | 'w' => 'u',
            'c' if sig == 'h' => 'x',
            'c' if matches!(sig, 'e' | 'i' | 'é' | 'í') => 's',
            'c' | 'q' => 'k',
            'v' => 'b',
            'z' => 's',
            'h' => continue,
            c if c.is_alphanumeric() => *c,
            _ => continue,
        };
        if !s.ends_with(c) {
            s.push(c);
        }
    }
    s
}

fn far(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut ant = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let v = (ant + usize::from(x != *y))
                .min(row[j] + 1)
                .min(row[j + 1] + 1);
            ant = row[j + 1];
            row[j + 1] = v;
        }
    }
    row[b.len()]
}

/// Close enough: exact match, or one extra letter in the middle ("narko"). A changed letter does not count: "Nacho" is someone else.
fn seems(p: &str, name: &str) -> bool {
    if p == name {
        return true;
    }
    name.chars().count() >= 4
        && p.chars().next() == name.chars().next()
        && p.chars().last() == name.chars().last()
        && p.chars().count() > name.chars().count()
        && far(p, name) <= 1
}

/// If the sentence starts by calling `name`, returns what follows (empty if only the name was said).
pub fn call(text: &str, name: &str) -> Option<String> {
    let name = plays(name);
    if name.is_empty() {
        return None;
    }
    let words: Vec<&str> = text.split_whitespace().collect();
    let rest = |n: usize| words[n..].join(" ").trim().to_string();
    let mut i = 0;
    while i < words.len().min(3) {
        let p = plays(words[i]);
        if seems(&p, &name) {
            return Some(rest(i + 1));
        }
        // Stuck to the greeting: "oyenako"
        if GREETINGS
            .iter()
            .filter_map(|s| p.strip_prefix(plays(s).as_str()))
            .any(|r| seems(r.trim_start_matches(['e', 'i']), &name) || seems(r, &name))
        {
            return Some(rest(i + 1));
        }
        // Split in two: "na co"
        if let Some(s) = words.get(i + 1)
            && plays(&format!("{}{s}", words[i])) == name
        {
            return Some(rest(i + 2));
        }
        if !GREETINGS.iter().any(|s| plays(s) == p) {
            return None;
        }
        i += 1;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::call;

    #[test]
    fn is_called() {
        for (said, rest) in [
            ("Nako, sube el volumen.", "sube el volumen."),
            ("Naco, sube el volumen.", "sube el volumen."),
            ("Narco sube el volumen.", "sube el volumen."),
            ("Hola, Nacko, ¿qué hora es?", "¿qué hora es?"),
            ("Oyennaco abre la calculadora.", "abre la calculadora."),
            ("Oye na co abre Ajustes", "abre Ajustes"),
            ("oye nako", ""),
            ("Hey Nako", ""),
        ] {
            assert_eq!(call(said, "Nako").as_deref(), Some(rest), "{said}");
        }
        assert_eq!(
            call("Coral, pon música", "Coral").as_deref(),
            Some("pon música")
        );
    }

    #[test]
    fn they_speak_of_something_else() {
        for t in [
            "",
            "México.",
            "Hola, ¿qué tal?",
            "Nada, luego te llamo",
            "Nacho viene mañana",
            "El otro día Nako se cayó",
            "No, como tú quieras",
            "oye, nunca vienes",
            "Saco la basura",
        ] {
            assert_eq!(call(t, "Nako"), None, "{t}");
        }
    }
}

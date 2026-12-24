//! The shape of windows requested by the theme, in the [Nakar] group of kwinrc, where `windows/decoration.cpp` reads it.
//! Sent by the desktop on theme or mode change. If it was already like that, nothing is written and KWin is not disturbed.
use super::*;
use zbus::blocking::Proxy;

/// From what the theme says, already resolved, to kwinrc keys. Anything missing falls back to NakarOS defaults.
fn keys(m: &V) -> Vec<(&'static str, Option<String>)> {
    let number = |v: &V, a: f64, b: f64| v.as_f64().map(|n| n.clamp(a, b));
    let text = |n: f64| format!("{}", (n * 100.0).round() / 100.0);
    let color = |v: &V| {
        v.as_str()
            .filter(|c| {
                c.len() == 7 && c.starts_with('#') && c[1..].bytes().all(|b| b.is_ascii_hexdigit())
            })
            .map(String::from)
    };
    let radio = match m["radius"].as_array() {
        Some(l) if l.len() == 4 => l
            .iter()
            .map(|r| number(r, 0.0, 40.0).map(text))
            .collect::<Option<Vec<_>>>()
            .map(|v| v.join(",")),
        _ => number(&m["radius"], 0.0, 40.0).map(text),
    };
    vec![
        ("Radius", radio),
        (
            "Height",
            number(&m["title"]["height"], 34.0, 56.0).map(text),
        ),
        (
            "Title",
            (m["title"]["align"] == "left").then(|| "left".into()),
        ),
        ("Shadow", number(&m["shadow"], 0.0, 2.0).map(text)),
        ("Edge", number(&m["border"]["width"], 0.0, 4.0).map(text)),
        ("EdgeColor", color(&m["border"]["color"])),
        ("EdgeColorOff", color(&m["border"]["inactive"])),
        ("Buttons", number(&m["buttons"], 0.0, 15.0).map(text)),
    ]
}

pub fn put(m: &V, session: Option<&Connection>) -> Result<V> {
    let path = config::config_dir().join("kwinrc");
    let before = fs::read_to_string(&path).unwrap_or_default();
    let worn = |password: &str| {
        let mut inside = false;
        before.lines().find_map(|l| {
            if l.starts_with('[') {
                inside = l.trim() == "[Nakar]";
                return None;
            }
            l.split_once('=')
                .filter(|(k, _)| inside && k.trim() == password)
                .map(|(_, v)| v.trim().to_string())
        })
    };
    let changes: Vec<_> = keys(m)
        .into_iter()
        .filter(|(k, v)| worn(k) != *v)
        .map(|(k, v)| ("Nakar", k, v))
        .collect();
    if !changes.is_empty() {
        config::ini_patch(&path, &changes)?;
        if let Some(bus) = session
            && let Ok(p) = Proxy::new(bus, "org.kde.KWin", "/KWin", "org.kde.KWin")
        {
            let _ = p.call::<_, _, ()>("reconfigure", &());
        }
    }
    Ok(json!({"ok": true, "changes": changes.len()}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_valid_gets_through() {
        let v = |m: V, k: &str| {
            keys(&m)
                .into_iter()
                .find(|(c, _)| *c == k)
                .and_then(|(_, v)| v)
        };
        assert_eq!(v(json!({"radius": 12}), "Radius").as_deref(), Some("12"));
        assert_eq!(
            v(json!({"radius": [0, 18, 0, 18.5]}), "Radius").as_deref(),
            Some("0,18,0,18.5")
        );
        assert_eq!(v(json!({"radius": 900}), "Radius").as_deref(), Some("40"));
        assert_eq!(v(json!({"radius": [1, 2]}), "Radius"), None);
        assert_eq!(
            v(json!({"border": {"color": "#ff4655"}}), "EdgeColor").as_deref(),
            Some("#ff4655")
        );
        assert_eq!(
            v(json!({"border": {"color": "network\n[Otro]"}}), "EdgeColor"),
            None
        );
        assert_eq!(v(json!({}), "Height"), None);
    }
}

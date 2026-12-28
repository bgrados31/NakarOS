//! User-facing strings in the user's language. In code they are in English: `t("Could not save")` or, with values,
//! `tr!("{n} files left", n = left)`. Reads the same files as the screens (`languages/es.json`); see docs/languages.md.
use std::{collections::HashMap, env, fs, path::Path, process::Command, sync::OnceLock};

type Table = HashMap<String, String>;

/// Languages the user prefers, from highest to lowest, as given by the system: `en_US`, `en`.
fn requests(var: impl Fn(&str) -> Option<String>) -> Vec<String> {
    let worn = |n| var(n).filter(|v| !v.is_empty());
    let Some(format) = ["LC_ALL", "LC_MESSAGES", "LANG"].into_iter().find_map(worn) else {
        return Vec::new();
    };
    if format.starts_with("C.") || format == "C" || format == "POSIX" {
        return Vec::new();
    }
    let mut list = worn("LANGUAGE").map_or_else(Vec::new, |l| {
        l.split(':').map(str::to_owned).collect::<Vec<_>>()
    });
    list.push(format);
    list.iter()
        .map(|l| l.split(['.', '@']).next().unwrap_or(l).to_owned())
        .filter(|l| !l.is_empty())
        .collect()
}

fn read(path: &Path) -> Option<Table> {
    let all: serde_json::Map<String, serde_json::Value> =
        serde_json::from_slice(&fs::read(path).ok()?).ok()?;
    let text = |v: serde_json::Value| match v {
        serde_json::Value::String(s) => Some(s),
        serde_json::Value::Object(mut notes) => {
            notes.remove("").and_then(|s| s.as_str().map(str::to_owned))
        }
        _ => None,
    };
    Some(
        all.into_iter()
            .filter_map(|(k, v)| Some((k, text(v).filter(|s| !s.is_empty())?)))
            .collect(),
    )
}

/// Which language the system uses: "es", "en"… The code's language if none is specified.
pub fn locale() -> String {
    requests(|v| env::var(v).ok())
        .first()
        .map_or("en", |l| l.split(['_', '-']).next().unwrap_or("en"))
        .to_owned()
}

/// The same with its country, where it changes how it is written: "es_CO", "zh_TW", "en".
pub fn region() -> String {
    requests(|v| env::var(v).ok())
        .into_iter()
        .next()
        .unwrap_or_else(|| "en".into())
}

fn search(folder: &Path, requests: &[String]) -> Table {
    for which in requests {
        let short = which.split(['_', '-']).next().unwrap_or(which);
        if short == "en" {
            break; // the one in the code
        }
        if let Some(t) = [which.replace('_', "-").as_str(), short]
            .iter()
            .find_map(|n| read(&folder.join(format!("{n}.json"))))
        {
            return t;
        }
    }
    Table::new()
}

fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| {
        env::var_os("NAKAR_LANGUAGES")
            .filter(|c| !c.is_empty())
            .map_or_else(Table::new, |c| {
                search(Path::new(&c), &requests(|n| env::var(n).ok()))
            })
    })
}

/// The text in the user's language; if untranslated, as-is.
pub fn t(text: &'static str) -> &'static str {
    table().get(text).map_or(text, String::as_str)
}

/// Same for text coming from a data file, such as a widget card.
pub fn of_data(text: &str) -> String {
    table()
        .get(text)
        .cloned()
        .unwrap_or_else(|| text.to_owned())
}

/// Decimal separator for the user's language.
pub fn comma() -> char {
    if t("1.5").contains(',') { ',' } else { '.' }
}

/// A pre-formatted number ("3.5 GB"), with the locale's comma or dot.
pub fn decimal(number: String) -> String {
    number.replace('.', &comma().to_string())
}

/// Where to look up a `.desktop` field, from best to fallback: `Name[es_CO]`, `Name[es]`, `Name`.
fn keys(key: &str, requests: &[String]) -> Vec<String> {
    let wants = requests.first().map_or("en", String::as_str);
    let short = wants.split('_').next().unwrap_or(wants);
    let mut list = vec![format!("{key}[{wants}]")];
    if short != wants {
        list.push(format!("{key}[{short}]"));
    }
    list.push(key.to_owned());
    list
}

/// A field of a `.desktop` (or `index.theme`) in the user's language, given a key reader.
pub fn field(key: &str, read: impl Fn(&str) -> Option<String>) -> Option<String> {
    keys(key, &requests(|n| env::var(n).ok()))
        .iter()
        .find_map(|c| read(c).filter(|v| !v.trim().is_empty()))
}

/// Same, from the whole file text: `field_at(&txt, "Desktop Entry", "Name")`.
pub fn field_at(text: &str, section: &str, key: &str) -> Option<String> {
    let header = format!("[{section}]");
    let lines: Vec<(&str, &str)> = text
        .lines()
        .map(str::trim)
        .skip_while(|l| *l != header)
        .skip(1)
        .take_while(|l| !l.starts_with('['))
        .filter_map(|l| l.split_once('='))
        .collect();
    field(key, |c| {
        lines
            .iter()
            .find(|(k, _)| k.trim() == c)
            .map(|(_, v)| v.trim().to_owned())
    })
}

/// Substitutes each value into its `{name}`. Braces inside a value are not re-scanned.
pub fn fill(text: &str, data: &[(&str, String)]) -> String {
    let mut outside = String::with_capacity(text.len() + 32);
    let mut rest = text;
    while let Some(i) = rest.find('{') {
        outside.push_str(&rest[..i]);
        rest = &rest[i..];
        let datum = rest.find('}').and_then(|f| {
            let name = &rest[1..f];
            data.iter().find(|(n, _)| *n == name).map(|(_, v)| (f, v))
        });
        if let Some((f, v)) = datum {
            outside.push_str(v);
            rest = &rest[f + 1..];
        } else {
            outside.push('{');
            rest = &rest[1..];
        }
    }
    outside + rest
}

/// `tr!("Couldn't open “{name}”", name = file)`: translated text with its values.
#[macro_export]
macro_rules! tr {
    ($text:literal $(, $name:ident = $datum:expr)* $(,)?) => {
        $crate::fill($crate::t($text), &[$((stringify!($name), $datum.to_string())),*])
    };
}

/// For Quickshell launches: also loads the text files (language/language.cpp). Without `NAKAR_LANGUAGES`, stays in English.
pub fn turnon(order: &mut Command) {
    if env::var_os("NAKAR_LANGUAGES").is_none_or(|c| c.is_empty()) {
        return;
    }
    let others = env::var("QT_QPA_GENERIC_PLUGINS").unwrap_or_default();
    let all = if others.is_empty() {
        "nakarlanguage".to_owned()
    } else {
        format!("{others},nakarlanguage")
    };
    order.env("QT_QPA_GENERIC_PLUGINS", all);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(pairs: &[(&str, &str)]) -> Vec<String> {
        requests(|n| pairs.iter().find(|p| p.0 == n).map(|p| p.1.to_owned()))
    }

    #[test]
    fn languages_of_system() {
        assert_eq!(with(&[("LANG", "en_US.UTF-8")]), ["en_US"]);
        assert_eq!(
            with(&[("LANG", "es_CO.UTF-8"), ("LANGUAGE", "pt_BR:en")]),
            ["pt_BR", "en", "es_CO"]
        );
        assert_eq!(
            with(&[("LANG", "es_CO.UTF-8"), ("LC_ALL", "de_DE@euro")]),
            ["de_DE"]
        );
        assert!(with(&[("LC_ALL", "C.UTF-8"), ("LANGUAGE", "en")]).is_empty());
        assert!(with(&[]).is_empty());
    }

    #[test]
    fn fields_of_a_desktop() {
        let l = |s: &str| keys("Name", &[s.to_owned()]);
        assert_eq!(l("es_CO"), ["Name[es_CO]", "Name[es]", "Name"]);
        assert_eq!(l("en"), ["Name[en]", "Name"]);
        assert_eq!(keys("Name", &[]), ["Name[en]", "Name"]);
        let txt = "[Otra]\nName=No\n[Desktop Entry]\nIcon=x\nName= Sola \n[Desktop Action a]\nName=Tampoco\n";
        assert_eq!(
            field_at(txt, "Desktop Entry", "Name").as_deref(),
            Some("Sola")
        );
        assert_eq!(field_at(txt, "Desktop Entry", "Comment"), None);
    }

    #[test]
    fn finds_the_file() {
        let d = env::temp_dir().join(format!("nakar-language-{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        fs::write(
            d.join("es.json"),
            r#"{"Hello":"Hola","Open":{"":"Abrir","state":"Abierto"},"Empty":""}"#,
        )
        .unwrap();
        fs::write(d.join("pt-BR.json"), r#"{"Hello":"Oi"}"#).unwrap();
        fs::write(d.join("fr.json"), "broken").unwrap();
        let b = |l: &[&str]| search(&d, &l.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>());
        assert_eq!(b(&["es_CO"])["Hello"], "Hola");
        assert_eq!(b(&["es_CO"])["Open"], "Abrir");
        assert!(!b(&["es"]).contains_key("Empty"));
        assert_eq!(b(&["pt_BR"])["Hello"], "Oi");
        assert_eq!(b(&["fr_FR", "es"])["Hello"], "Hola");
        assert!(b(&["en_GB", "es"]).is_empty());
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn fills_the_data() {
        assert_eq!(
            tr!("Hay {n} en «{at}»", n = 3, at = "a{n}b"),
            "Hay 3 en «a{n}b»"
        );
        assert_eq!(fill("{ {x} {", &[("x", "1".into())]), "{ 1 {");
    }
}

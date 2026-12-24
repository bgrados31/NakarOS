//! What Nako is asked to remember: `nakar memories save TEXT | search TEXT | list | remove ID | restore JSON`.
//! It is a text file in the user folder that never leaves the computer.
use crate::*;
use anyhow::{bail, ensure};
use nakar_finder::index::fold;

const LIMIT: usize = 500;

fn file() -> Result<PathBuf> {
    Ok(data()?.join("memories.json"))
}
fn read() -> Result<Vec<V>> {
    match fs::read(file()?) {
        Ok(b) => Ok(serde_json::from_slice::<V>(&b)
            .ok()
            .and_then(|v| v["memories"].as_array().cloned())
            .context(t("I can't read my notes"))?),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(vec![]),
        Err(e) => Err(e.into()),
    }
}
fn save_all(l: &[V]) -> Result<()> {
    writes(
        &file()?,
        &serde_json::to_vec_pretty(&json!({"memories": l}))?,
    )
}

/// Words that do not say what is being talked about. untranslated: from here
const FILL: &[&str] = &[
    "a",
    "al",
    "ahi",
    "algo",
    "ante",
    "con",
    "cual",
    "cuales",
    "cuando",
    "cuanto",
    "cuantos",
    "como",
    "de",
    "del",
    "dejo",
    "deje",
    "dije",
    "dijo",
    "donde",
    "el",
    "ella",
    "en",
    "era",
    "es",
    "esa",
    "ese",
    "eso",
    "esta",
    "estaba",
    "estan",
    "este",
    "esto",
    "guarde",
    "guardado",
    "ha",
    "hay",
    "he",
    "la",
    "las",
    "le",
    "llama",
    "llamaba",
    "lo",
    "los",
    "me",
    "mi",
    "mis",
    "mio",
    "nos",
    "o",
    "para",
    "por",
    "puse",
    "que",
    "quien",
    "recuerda",
    "recuerdas",
    "sabes",
    "se",
    "ser",
    "sobre",
    "son",
    "su",
    "sus",
    "te",
    "tengo",
    "tiene",
    "tu",
    "un",
    "una",
    "unas",
    "unos",
    "y",
    "ya",
    "me",
    "acuerdas",
    "an",
    "and",
    "are",
    "about",
    "did",
    "do",
    "does",
    "for",
    "how",
    "i",
    "in",
    "is",
    "it",
    "know",
    "my",
    "of",
    "on",
    "put",
    "remember",
    "the",
    "to",
    "was",
    "what",
    "when",
    "where",
    "which",
    "who",
    "you",
    "your",
    "s",
];
// untranslated: to here

fn roots(text: &str) -> Vec<String> {
    let mut v: Vec<String> = fold(text)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty() && !FILL.contains(w))
        .map(|w| {
            // "keys" and "key" are the same
            let n = w.chars().count();
            let sin = if n > 5 && w.ends_with("es") && !w.ends_with("ses") {
                &w[..w.len() - 2]
            } else if n > 3 && w.ends_with('s') {
                &w[..w.len() - 1]
            } else {
                w
            };
            if n > 5 {
                sin.trim_end_matches(['a', 'e', 'o']).to_string()
            } else {
                sin.to_string()
            }
        })
        .collect();
    v.dedup();
    v
}

/// How much of the query appears in a memory, from 0 to 1.
fn similar(question: &[String], memory: &str) -> f32 {
    if question.is_empty() {
        return 0.0;
    }
    let r = roots(memory);
    let equal = |a: &str, b: &str| {
        a == b || a.len().min(b.len()) >= 4 && (a.starts_with(b) || b.starts_with(a))
    };
    question
        .iter()
        .filter(|p| r.iter().any(|w| equal(p, w)))
        .count() as f32
        / question.len() as f32
}

fn finds(l: &[V], text: &str) -> Vec<V> {
    let p = roots(text);
    let mut v: Vec<(f32, &V)> = l
        .iter()
        .map(|r| (similar(&p, r["text"].as_str().unwrap_or_default()), r))
        .filter(|(n, _)| *n > 0.5)
        .collect();
    // closest matches first; on ties, the most recently said
    v.sort_by(|a, b| {
        b.0.total_cmp(&a.0)
            .then(b.1["when"].as_u64().cmp(&a.1["when"].as_u64()))
    });
    let height = v.first().map_or(0.0, |x| x.0);
    v.into_iter()
        .take_while(|(n, _)| *n >= height)
        .take(3)
        .map(|(_, r)| r.clone())
        .collect()
}

fn uppercase(s: &str) -> String {
    let mut c = s.trim().chars();
    c.next()
        .map(|l| l.to_uppercase().chain(c).collect())
        .unwrap_or_default()
}

/// Stored unencrypted: passwords must go somewhere else.
fn is_key(text: &str) -> bool {
    let n = format!(" {} ", fold(text));
    // untranslated: from here
    [
        " contrasena",
        " clave ",
        " claves ",
        " pin ",
        " cvv ",
        " password",
        " passcode",
        " numero de la tarjeta",
        " tarjeta de credito",
        " credit card",
    ]
    .iter()
    .any(|c| n.contains(c))
        && n.chars().any(|c| c.is_ascii_digit()) // untranslated: to here
        || n.contains(" contrasena ") && n.contains(" es ")
        || n.contains(" password ") && n.contains(" is ")
}

fn save(text: &str) -> Result<V> {
    let text = uppercase(&text.chars().take(600).collect::<String>());
    ensure!(!text.is_empty(), t("What should I remember?"));
    ensure!(
        !is_key(&text),
        t(
            "I don't keep passwords or PINs: my notes aren't encrypted. A password manager is better"
        )
    );
    let mut l = read()?;
    let ya = l
        .iter()
        .position(|r| fold(r["text"].as_str().unwrap_or_default()) == fold(&text));
    if let Some(i) = ya {
        l.remove(i);
    }
    ensure!(
        l.len() < LIMIT,
        t("I'm full. Remove something I remember in Settings")
    );
    let r = json!({"id": format!("{:x}", now()), "text": text, "when": now()});
    l.push(r.clone());
    save_all(&l)?;
    Ok(json!({"memory": r, "known": ya.is_some()}))
}

pub fn main(args: &[String]) -> i32 {
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    answers(match a.as_slice() {
        ["save", text @ ..] => save(&text.join(" ")),
        ["search", text @ ..] => {
            read().map(|l| json!({"found": finds(&l, &text.join(" ")), "has": l.len()}))
        }
        ["list"] => read().map(|mut l| {
            l.reverse();
            json!({"memories": l})
        }),
        ["remove", id] => read().and_then(|mut l| {
            let i = l
                .iter()
                .position(|r| r["id"] == *id)
                .context(t("I'd already forgotten that"))?;
            let r = l.remove(i);
            save_all(&l)?;
            Ok(json!({"removed": r}))
        }),
        // undo: restores it as it was
        ["restore", j] => serde_json::from_str::<V>(j)
            .map_err(Into::into)
            .and_then(|r| {
                ensure!(r["id"].is_string() && r["text"].is_string(), "JSON"); // untranslated
                let mut l = read()?;
                if !l.iter().any(|x| x["id"] == r["id"]) {
                    l.push(r);
                    l.sort_by_key(|r| r["when"].as_u64());
                    save_all(&l)?;
                }
                Ok(json!({}))
            }),
        _ => (|| {
            bail!("Usage: nakar memories save TEXT | search TEXT | list | remove ID | restore JSON") // untranslated
        })(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(t: &[&str]) -> Vec<V> {
        t.iter()
            .enumerate()
            .map(|(i, t)| json!({"id": i.to_string(), "text": t, "when": i}))
            .collect()
    }

    #[test]
    fn finds_what_it_was_told() {
        let l = list(&[
            "El pasaporte está en el cajón azul",
            "Las llaves del trastero están detrás de la puerta",
            "El dentista de Ana se llama Luis",
            "El cumpleaños de Marta es el 3 de mayo",
        ]);
        let what = |q: &str| {
            finds(&l, q)
                .first()
                .map(|r| r["id"].as_str().unwrap().to_string())
        };
        assert_eq!(what("¿dónde está mi pasaporte?").as_deref(), Some("0"));
        assert_eq!(
            what("dónde dejé la llave del trastero").as_deref(),
            Some("1")
        );
        assert_eq!(
            what("cómo se llama el dentista de Ana").as_deref(),
            Some("2")
        );
        assert_eq!(
            what("cuándo es el cumpleaños de Marta").as_deref(),
            Some("3")
        );
        assert_eq!(what("dónde está la aspiradora"), None);
        assert_eq!(what("dónde está"), None);
    }

    #[test]
    fn the_last_thing_said_wins() {
        let l = list(&[
            "El coche está en la planta 1",
            "El coche está en la planta 3",
        ]);
        assert_eq!(finds(&l, "dónde está el coche")[0]["id"], "1");
    }

    #[test]
    fn does_not_keep_passwords() {
        for si in [
            "la contraseña del wifi es gato",
            "mi pin es 1234",
            "the password is hunter2",
            "la clave de la alarma es 4471",
        ] {
            assert!(is_key(si), "{si}");
        }
        for no in [
            "la clave está en practicar",
            "el pasaporte está en el cajón 2",
            "me gusta el pingüino",
        ] {
            assert!(!is_key(no), "{no}");
        }
    }
}

//! Full Unicode catalog (CLDR `es` + `en`) embedded in the binary with no network at runtime,
//! plus arrows, currencies, math, symbols, and text faces. Recents in `$XDG_STATE_HOME/nakar/emojis.json`.
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::{
    fs,
    io::Write,
    path::PathBuf,
    process::{Command, Stdio},
};

const CLDR_TSV: &str = include_str!("../data/emojis.tsv");
const TONES: &[&str] = &[
    "",
    "\u{1F3FB}",
    "\u{1F3FC}",
    "\u{1F3FD}",
    "\u{1F3FE}",
    "\u{1F3FF}",
];

struct Extra {
    ch: &'static str,
    name: &'static str,
    keys: &'static str,
    cat: &'static str,
}

fn extras() -> Vec<Extra> {
    vec![
        // Flechas
        Extra {
            ch: "→", // untranslated
            name: nakar_language::t("Right arrow"),
            keys: "flecha derecha siguiente arrow right next", // untranslated
            cat: "arrows",
        },
        Extra {
            ch: "←", // untranslated
            name: nakar_language::t("Left arrow"),
            keys: "flecha izquierda volver atras arrow left back", // untranslated
            cat: "arrows",
        },
        Extra {
            ch: "↑", // untranslated
            name: nakar_language::t("Up arrow"),
            keys: "flecha arriba subir arrow up", // untranslated
            cat: "arrows",
        },
        Extra {
            ch: "↓", // untranslated
            name: nakar_language::t("Down arrow"),
            keys: "flecha abajo bajar arrow down", // untranslated
            cat: "arrows",
        },
        Extra {
            ch: "↔", // untranslated
            name: nakar_language::t("Left-right arrow"),
            keys: "flecha ambos lados intercambio arrow left right", // untranslated
            cat: "arrows",
        },
        Extra {
            ch: "↕", // untranslated
            name: nakar_language::t("Up-down arrow"),
            keys: "flecha subir bajar arrow up down", // untranslated
            cat: "arrows",
        },
        Extra {
            ch: "⇒", // untranslated
            name: nakar_language::t("Right double arrow"),
            keys: "flecha doble implica entonces double arrow right", // untranslated
            cat: "arrows",
        },
        Extra {
            ch: "⇐", // untranslated
            name: nakar_language::t("Left double arrow"),
            keys: "flecha doble izquierda double arrow left", // untranslated
            cat: "arrows",
        },
        Extra {
            ch: "⇔", // untranslated
            name: nakar_language::t("If and only if"),
            keys: "flecha doble equivalencia iff", // untranslated
            cat: "arrows",
        },
        Extra {
            ch: "↗", // untranslated
            name: nakar_language::t("Up-right arrow"),
            keys: "flecha subir crecer externo arrow ne", // untranslated
            cat: "arrows",
        },
        Extra {
            ch: "↘", // untranslated
            name: nakar_language::t("Down-right arrow"),
            keys: "flecha bajar arrow se", // untranslated
            cat: "arrows",
        },
        Extra {
            ch: "↩", // untranslated
            name: nakar_language::t("Return arrow"),
            keys: "flecha volver enter deshacer return", // untranslated
            cat: "arrows",
        },
        // Monedas
        Extra {
            ch: "€", // untranslated
            name: nakar_language::t("Euro"),
            keys: "moneda dinero europa eur euro currency", // untranslated
            cat: "coins",
        },
        Extra {
            ch: "$", // untranslated
            name: nakar_language::t("Dollar or peso"),
            keys: "moneda dinero dolar peso usd cop mxn dollar currency", // untranslated
            cat: "coins",
        },
        Extra {
            ch: "£", // untranslated
            name: nakar_language::t("Pound sterling"),
            keys: "moneda dinero reino unido gbp pound currency", // untranslated
            cat: "coins",
        },
        Extra {
            ch: "¥", // untranslated
            name: nakar_language::t("Yen or yuan"),
            keys: "moneda dinero japon china jpy cny yen yuan currency", // untranslated
            cat: "coins",
        },
        Extra {
            ch: "¢", // untranslated
            name: nakar_language::t("Cent"),
            keys: "moneda dinero centimo cent currency", // untranslated
            cat: "coins",
        },
        Extra {
            ch: "₹", // untranslated
            name: nakar_language::t("Rupee"),
            keys: "moneda dinero india inr rupee currency", // untranslated
            cat: "coins",
        },
        Extra {
            ch: "₩", // untranslated
            name: nakar_language::t("Won"),
            keys: "moneda dinero corea krw won currency", // untranslated
            cat: "coins",
        },
        Extra {
            ch: "₿", // untranslated
            name: nakar_language::t("Bitcoin"),
            keys: "moneda cripto btc bitcoin crypto", // untranslated
            cat: "coins",
        },
        // Math and typography
        Extra {
            ch: "±", // untranslated
            name: nakar_language::t("Plus-minus"),
            keys: "mas menos tolerancia mate plus minus math", // untranslated
            cat: "math",
        },
        Extra {
            ch: "×", // untranslated
            name: nakar_language::t("Multiplication"),
            keys: "multiplicar por veces cruz multiply times math", // untranslated
            cat: "math",
        },
        Extra {
            ch: "÷", // untranslated
            name: nakar_language::t("Division"),
            keys: "dividir division entre divide math", // untranslated
            cat: "math",
        },
        Extra {
            ch: "≠", // untranslated
            name: nakar_language::t("Not equal"),
            keys: "diferente desigual no igual not equal math", // untranslated
            cat: "math",
        },
        Extra {
            ch: "≈", // untranslated
            name: nakar_language::t("Approximately equal"),
            keys: "aproximado casi igual approx math", // untranslated
            cat: "math",
        },
        Extra {
            ch: "≤", // untranslated
            name: nakar_language::t("Less than or equal"),
            keys: "menor igual limite less equal math", // untranslated
            cat: "math",
        },
        Extra {
            ch: "≥", // untranslated
            name: nakar_language::t("Greater than or equal"),
            keys: "mayor igual limite greater equal math", // untranslated
            cat: "math",
        },
        Extra {
            ch: "∞", // untranslated
            name: nakar_language::t("Infinity"),
            keys: "infinito eterno sin fin infinity math", // untranslated
            cat: "math",
        },
        Extra {
            ch: "√", // untranslated
            name: nakar_language::t("Square root"),
            keys: "raiz cuadrada radical sqrt math", // untranslated
            cat: "math",
        },
        Extra {
            ch: "∑", // untranslated
            name: nakar_language::t("Summation"),
            keys: "suma total sigma sum math", // untranslated
            cat: "math",
        },
        Extra {
            ch: "π", // untranslated
            name: nakar_language::t("Pi"),
            keys: "pi circulo geometria math", // untranslated
            cat: "math",
        },
        Extra {
            ch: "°", // untranslated
            name: nakar_language::t("Degree"),
            keys: "grados temperatura angulo celsius degree", // untranslated
            cat: "math",
        },
        Extra {
            ch: "‰", // untranslated
            name: nakar_language::t("Per mille"),
            keys: "porcentaje mil permille", // untranslated
            cat: "math",
        },
        Extra {
            ch: "©", // untranslated
            name: nakar_language::t("Copyright"),
            keys: "copyright licencia", // untranslated
            cat: "math",
        },
        Extra {
            ch: "®", // untranslated
            name: nakar_language::t("Registered trademark"),
            keys: "registrada registered", // untranslated
            cat: "math",
        },
        Extra {
            ch: "™", // untranslated
            name: nakar_language::t("Trademark"),
            keys: "trademark", // untranslated
            cat: "math",
        },
        Extra {
            ch: "•", // untranslated
            name: nakar_language::t("Bullet"),
            keys: "punto lista separador bullet", // untranslated
            cat: "math",
        },
        Extra {
            ch: "…", // untranslated
            name: nakar_language::t("Ellipsis"),
            keys: "suspensivos elipsis ellipsis", // untranslated
            cat: "math",
        },
        Extra {
            ch: "—", // untranslated
            name: nakar_language::t("Em dash"),
            keys: "guion largo raya dialogo em dash", // untranslated
            cat: "math",
        },
        Extra {
            ch: "«", // untranslated
            name: nakar_language::t("Left guillemet"),
            keys: "comillas espanolas abrir guillemet", // untranslated
            cat: "math",
        },
        Extra {
            ch: "»", // untranslated
            name: nakar_language::t("Right guillemet"),
            keys: "comillas espanolas cerrar guillemet", // untranslated
            cat: "math",
        },
        // Text faces (kaomoji)
        Extra {
            ch: "¯\\_(ツ)_/¯", // untranslated
            name: nakar_language::t("Shrug"),
            keys: "no se shrug da igual kaomoji", // untranslated
            cat: "smileys",
        },
        Extra {
            ch: "(╯°□°)╯︵ ┻━┻", // untranslated
            name: nakar_language::t("Table flip"),
            keys: "enfado rabia mesa table flip kaomoji", // untranslated
            cat: "smileys",
        },
        Extra {
            ch: "┬─┬ノ( º _ ºノ)", // untranslated
            name: nakar_language::t("Put table back"),
            keys: "calma orden mesa unflip kaomoji", // untranslated
            cat: "smileys",
        },
        Extra {
            ch: "(づ｡◕‿‿◕｡)づ", // untranslated
            name: nakar_language::t("Hug"),
            keys: "abrazo carino tierno hug kaomoji", // untranslated
            cat: "smileys",
        },
        Extra {
            ch: "ಠ_ಠ", // untranslated
            name: nakar_language::t("Look of disapproval"),
            keys: "serio mirada juzgar look kaomoji", // untranslated
            cat: "smileys",
        },
        Extra {
            ch: "(^‿^)", // untranslated
            name: nakar_language::t("Happy smile"),
            keys: "feliz alegre sonrisa happy kaomoji", // untranslated
            cat: "smileys",
        },
        Extra {
            ch: "(T_T)", // untranslated
            name: nakar_language::t("Crying"),
            keys: "triste llorar pena cry sad kaomoji", // untranslated
            cat: "smileys",
        },
        Extra {
            ch: "(•_•)", // untranslated
            name: nakar_language::t("Surprised"),
            keys: "mirada neutro neutral kaomoji", // untranslated
            cat: "smileys",
        },
        Extra {
            ch: "(*_*)", // untranslated
            name: nakar_language::t("Starry-eyed"),
            keys: "asombro estrellas starry kaomoji", // untranslated
            cat: "smileys",
        },
        Extra {
            ch: "ʕ•ᴥ•ʔ", // untranslated
            name: nakar_language::t("Little bear"),
            keys: "oso tierno animal bear kaomoji", // untranslated
            cat: "smileys",
        },
    ]
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct StateEmojis {
    #[serde(default)]
    recent: Vec<String>,
    #[serde(default)]
    tone: usize,
}

fn state_path() -> Result<PathBuf> {
    Ok(super::state()?.join("emojis.json"))
}

fn read_state() -> StateEmojis {
    state_path()
        .ok()
        .and_then(|p| fs::read(p).ok())
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

fn save_state(st: &StateEmojis) -> Result<()> {
    let p = state_path()?;
    if let Some(dir) = p.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = tempfile::Builder::new()
        .prefix(".emojis-")
        .suffix(".json")
        .tempfile_in(p.parent().unwrap_or(std::path::Path::new("/tmp")))?;
    serde_json::to_writer(&tmp, st)?;
    tmp.persist(&p).map_err(|e| e.error)?;
    Ok(())
}

fn normalize(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ä' | 'â' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            _ => c,
        })
        .collect()
}

fn with_tone(base: &str, tone: usize, supports: bool) -> String {
    if !supports || tone == 0 || tone >= TONES.len() {
        return base.to_string();
    }
    let clean = base.trim_end_matches('\u{FE0F}');
    format!("{clean}{}", TONES[tone])
}

fn copy_text(text: &str) -> bool {
    let Ok(mut child) = Command::new("wl-copy")
        .args(["--type", "text/plain"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    else {
        return false;
    };
    if let Some(mut stdin) = child.stdin.take()
        && stdin.write_all(text.as_bytes()).is_err()
    {
        return false;
    }
    child.wait().is_ok_and(|s| s.success())
}

fn matches(keys: &str, ch: &str, tokens: &[&str]) -> bool {
    tokens
        .iter()
        .all(|tok| keys.contains(tok) || ch.contains(tok))
}

pub fn order(args: &[String]) -> Result<()> {
    let Some((op, rest)) = args.split_first() else {
        bail!("Usage: nakar desktop emojis list|use|tone");
    };
    match op.as_str() {
        "list" => {
            let mut cat: Option<&str> = None;
            let mut search = String::new();
            let mut tone_arg: Option<usize> = None;
            let mut with_keys = false;
            let mut it = rest.iter();
            while let Some(a) = it.next() {
                match a.as_str() {
                    "--cat" => cat = it.next().map(String::as_str),
                    "--search" => search = it.next().cloned().unwrap_or_default(),
                    "--tone" => tone_arg = it.next().and_then(|v| v.parse::<usize>().ok()),
                    "--with-keys" => with_keys = true,
                    _ => {}
                }
            }
            let st = read_state();
            let tone = tone_arg.unwrap_or(st.tone).min(TONES.len() - 1);
            let q = normalize(search.trim());
            let tokens: Vec<&str> = q.split_whitespace().collect();
            let filter_cat = cat.filter(|s| !s.is_empty() && *s != "all" && *s != "recent");
            let mut items = Vec::with_capacity(if filter_cat.is_none() { 2000 } else { 256 });

            for line in CLDR_TSV.lines() {
                let mut cols = line.splitn(5, '\t');
                let (Some(ch), Some(c), Some(t), Some(nom), Some(keys)) = (
                    cols.next(),
                    cols.next(),
                    cols.next(),
                    cols.next(),
                    cols.next(),
                ) else {
                    continue;
                };
                if let Some(fc) = filter_cat
                    && c != fc
                {
                    continue;
                }
                if !tokens.is_empty() && !matches(keys, ch, &tokens) {
                    continue;
                }
                let supports = t == "1";
                let rendered = with_tone(ch, tone, supports);
                if with_keys {
                    items.push(json!([rendered, nom, c, supports, keys]));
                } else {
                    items.push(json!({"char": rendered, "name": nom, "cat": c, "tone": supports}));
                }
            }

            for e in extras() {
                if let Some(fc) = filter_cat
                    && e.cat != fc
                {
                    continue;
                }
                if !tokens.is_empty() && !matches(e.keys, e.ch, &tokens) {
                    continue;
                }
                if with_keys {
                    items.push(json!([e.ch, e.name, e.cat, false, e.keys]));
                } else {
                    items.push(json!({"char": e.ch, "name": e.name, "cat": e.cat, "tone": false}));
                }
            }

            println!(
                "{}",
                json!({
                    "ok": true,
                    "tone": tone,
                    "recent": st.recent,
                    "items": items
                })
            );
        }
        "use" => {
            let Some(ch) = rest.first().filter(|s| !s.is_empty()) else {
                bail!("Usage: nakar desktop emojis use CHARACTER [--copy]");
            };
            let mut st = read_state();
            st.recent.retain(|x| x != ch);
            st.recent.insert(0, ch.clone());
            st.recent.truncate(32);
            save_state(&st).context(nakar_language::t("Couldn't save recent items"))?;
            let copied = rest.iter().any(|a| a == "--copy") && copy_text(ch);
            println!(
                "{}",
                json!({"ok": true, "char": ch, "copied": copied, "recent": st.recent})
            );
        }
        "tone" => {
            let Some(n) = rest.first().and_then(|v| v.parse::<usize>().ok()) else {
                bail!("Usage: nakar desktop emojis tone 0..5");
            };
            let mut st = read_state();
            st.tone = n.min(TONES.len() - 1);
            save_state(&st)?;
            println!("{}", json!({"ok": true, "tone": st.tone}));
        }
        _ => bail!(
            "{}",
            nakar_language::tr!("Unknown emoji command: {op}", op = op)
        ),
    }
    Ok(())
}

#[test]
fn full_cldr_catalog_searches_es_en_fast() {
    let total = CLDR_TSV.lines().count();
    assert!(total >= 1500, "expected >= 1500 CLDR emojis, got {total}");

    let t0 = std::time::Instant::now();
    let q_es = normalize("corazón");
    let tok_es: Vec<&str> = q_es.split_whitespace().collect();
    let hits_es = CLDR_TSV
        .lines()
        .filter(|l| {
            let mut c = l.splitn(5, '\t');
            matches!((c.next(), c.next(), c.next(), c.next(), c.next()), (Some(ch), _, _, _, Some(k)) if matches(k, ch, &tok_es))
        })
        .count();
    let elapsed = t0.elapsed();
    assert!(hits_es > 10, "Spanish search returned no results");
    assert!(
        elapsed.as_millis() < 5,
        "search too slow: {} ms",
        elapsed.as_millis()
    );

    let hits_en = CLDR_TSV.lines().filter(|l| l.contains("rocket")).count();
    assert!(hits_en >= 1, "English search returned no results");
    assert_eq!(with_tone("👍", 3, true), "👍🏽");
    assert_eq!(with_tone("😀", 3, false), "😀");
}

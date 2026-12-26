//! A keyboard as it is printed: what each key writes on its own, with Shift, and with AltGr. The screens draw it, and light the keys up.
use anyhow::{Result, anyhow};
use serde_json::{Value as V, json};
use xkbcommon::xkb;

/// The keys of the four rows, by the number the computer gives them. The one next to the short left Shift only exists on
/// keyboards sold outside the United States.
const ROWS: [&[u32]; 4] = [
    &[41, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13],
    &[16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27],
    &[30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 43],
    &[86, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53],
];

/// What is printed on the keys that wait for the next letter.
fn waits(name: &str) -> Option<&'static str> {
    Some(match name.strip_prefix("dead_")? {
        "grave" => "`",
        "acute" => "´",
        "circumflex" => "^",
        "tilde" | "perispomeni" => "~",
        "macron" => "¯",
        "breve" => "˘",
        "abovedot" => "˙",
        "diaeresis" => "¨",
        "abovering" => "˚",
        "doubleacute" => "˝",
        "caron" => "ˇ",
        "cedilla" => "¸",
        "ogonek" => "˛",
        "stroke" => "/",
        "greek" => "µ",
        "belowdot" => ".",
        "hook" => "?",
        "horn" => "+",
        _ => return None,
    })
}

fn sign(keymap: &xkb::Keymap, code: u32, level: u32) -> String {
    let key = xkb::Keycode::new(code + 8);
    let Some(sym) = keymap.key_get_syms_by_level(key, 0, level).first().copied() else {
        return String::new();
    };
    if let Some(s) = waits(&xkb::keysym_get_name(sym)) {
        return s.into();
    }
    xkb::keysym_to_utf8(sym)
        .chars()
        .filter(|c| !c.is_control() && !c.is_whitespace())
        .collect()
}

pub fn read(layout: &str, variant: &str) -> Result<V> {
    let context = xkb::Context::new(xkb::CONTEXT_NO_FLAGS);
    let keymap = xkb::Keymap::new_from_names(
        &context,
        "evdev",
        "pc105",
        layout,
        variant,
        None,
        xkb::KEYMAP_COMPILE_NO_FLAGS,
    )
    .ok_or_else(|| anyhow!("there is no keyboard {layout} {variant}"))?; // untranslated
    let rows: Vec<Vec<V>> = ROWS
        .iter()
        .map(|row| {
            row.iter()
                .filter(|c| **c != 86 || !matches!(layout, "us" | "cn" | "kr"))
                .map(|&code| {
                    let [low, high, alt] = [0, 1, 2].map(|l| sign(&keymap, code, l));
                    // A letter is printed once, in capitals
                    let (up, one) = (low.to_uppercase(), low.chars().count() == 1);
                    let letter = one && low != up && up == high;
                    json!({
                        "code": code,
                        "low": if letter { &up } else { &low },
                        "high": if letter { "" } else { &high },
                        "alt": if alt == low || alt == high { "" } else { &alt },
                    })
                })
                .collect()
        })
        .collect();
    Ok(json!({"layout": layout, "variant": variant, "rows": rows}))
}

#[test]
fn the_sign_that_started_it() {
    // Shift+3 writes # in Latin America; in Spain it is AltGr+3
    let three = |l: &str| read(l, "").unwrap()["rows"][0][3].clone();
    assert_eq!(three("latam")["high"], "#");
    assert_eq!(
        (three("es")["high"].clone(), three("es")["alt"].clone()),
        (json!("·"), json!("#"))
    );
    let k = read("latam", "").unwrap();
    assert_eq!(k["rows"][2][9]["low"], "Ñ");
    assert_eq!(k["rows"][1][10]["low"], "´");
    assert_eq!(
        read("us", "").unwrap()["rows"][3].as_array().unwrap().len(),
        10
    );
    assert!(read("nothing", "").is_err());
}

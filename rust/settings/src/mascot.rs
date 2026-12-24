//! Mascot (Nako): appearance, personality, notifications, breaks, and birthday.
use super::*;

const LOOKS: &[&str] = &["theme", "soft", "pixel"];
const SIZES: &[&str] = &["small", "middle", "big"];
const COLORS: &[&str] = &["theme", "coral", "pearl", "mint", "lilac", "honey"];
const TALKS: &[&str] = &["quiet", "little", "normal", "much"];
const OUTINGS: &[&str] = &["never", "clear", "always"];
/// Same as `rust/voice/src/chat.rs`.
const CHIRPS: &[&str] = &["drop", "crystal", "wood", "whisper"];
const VOICE_TALKS: &[&str] = &["never", "voice", "always"];
const SERVICE_KINDS: &[&str] = &["", "openai", "elevenlabs"];
const NOTIFY_KEYS: &[&str] = &[
    "battery",
    "disk",
    "network",
    "devices",
    "downloads",
    "updates",
    "music",
    "weather",
    "github",
];
const AGENT_KINDS: &[&str] = &["", "claude", "codex", "other"];

fn mascot_json_path() -> PathBuf {
    config::config_dir().join("nakar/mascot.json")
}

fn defaults() -> V {
    json!({
        "enabled": true,
        "name": "Nako", // untranslated
        "look": "theme",
        "size": "middle",
        "color": "theme",
        "talk": "normal",
        "outings": "clear",
        "tricks": true,
        "dress": true,
        "sounds": true,
        "late": true,
        "notify": {
            "battery": true,
            "disk": true,
            "network": true,
            "devices": true,
            "downloads": true,
            "updates": true,
            "music": true,
            "weather": true,
            "github": false,
        },
        "breaks": {
            "on": false,
            "minutes": 50,
        },
        "focus": {
            "minutes": 25,
            "rest": 5,
        },
        "away": true,
        "birthday": "",
        "chirp": {
            "on": true,
            "style": "drop",
            "pitch": 1.0,
            "volume": 0.6,
        },
        "voice": {
            "talk": "never",
            "wake": false,
            "id": "",
            "pitch": 1.25,
            "speed": 1.0,
            "mic": "",
            "service": {
                "kind": "",
                "url": "",
                "voice": "",
                "model": "",
            },
        },
        "agent": {
            "kind": "",
            "command": "",
            "ask": true,
        },
    })
}

fn round_2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

fn clean_text(s: &str, max_chars: usize) -> String {
    s.trim()
        .chars()
        .filter(|c| !c.is_control())
        .take(max_chars)
        .collect()
}

fn validate_url_service(s: &str) -> bool {
    s.is_empty() || s.starts_with("http://") || s.starts_with("https://")
}

fn validate_name(s: &str) -> Option<String> {
    let clean = s.trim();
    let n = clean.chars().count();
    if (1..=20).contains(&n) {
        Some(clean.to_string())
    } else {
        None
    }
}

fn validate_birthday(s: &str) -> bool {
    if s.is_empty() {
        return true;
    }
    let b = s.as_bytes();
    if b.len() != 5 || b[2] != b'-' {
        return false;
    }
    if !b[0].is_ascii_digit()
        || !b[1].is_ascii_digit()
        || !b[3].is_ascii_digit()
        || !b[4].is_ascii_digit()
    {
        return false;
    }
    let Ok(m) = s[..2].parse::<u32>() else {
        return false;
    };
    let Ok(d) = s[3..].parse::<u32>() else {
        return false;
    };
    let max_d = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => 29,
        _ => return false,
    };
    (1..=max_d).contains(&d)
}

/// Sanitizes a value read from disk: anything missing or invalid falls back to its default without losing the rest.
fn sanitize(raw: &V) -> V {
    let def = defaults();
    let Some(obj) = raw.as_object() else {
        return def;
    };
    let mut out = def.clone();

    for k in ["enabled", "tricks", "dress", "sounds", "late", "away"] {
        if let Some(b) = obj.get(k).and_then(V::as_bool) {
            out[k] = json!(b);
        }
    }
    if let Some(s) = obj.get("name").and_then(V::as_str).and_then(validate_name) {
        out["name"] = json!(s);
    }
    for (k, allowed) in [
        ("look", LOOKS),
        ("size", SIZES),
        ("color", COLORS),
        ("talk", TALKS),
        ("outings", OUTINGS),
    ] {
        if let Some(s) = obj.get(k).and_then(V::as_str)
            && allowed.contains(&s)
        {
            out[k] = json!(s);
        }
    }
    if let Some(nobj) = obj.get("notify").and_then(V::as_object) {
        for k in NOTIFY_KEYS {
            if let Some(b) = nobj.get(*k).and_then(V::as_bool) {
                out["notify"][*k] = json!(b);
            }
        }
    }
    if let Some(bobj) = obj.get("breaks").and_then(V::as_object) {
        if let Some(on) = bobj.get("on").and_then(V::as_bool) {
            out["breaks"]["on"] = json!(on);
        }
        if let Some(m) = bobj.get("minutes").and_then(V::as_u64) {
            out["breaks"]["minutes"] = json!(m.clamp(15, 180));
        }
    }
    set_whiles(&mut out, &raw["focus"]);
    if let Some(bd) = obj.get("birthday").and_then(V::as_str)
        && validate_birthday(bd)
    {
        out["birthday"] = json!(bd);
    }
    if let Some(c) = obj.get("chirp") {
        if let Some(s) = c["style"].as_str()
            && CHIRPS.contains(&s)
        {
            out["chirp"]["style"] = json!(s);
        }
        set_sound(&mut out, c);
    }
    if let Some(vobj) = obj.get("voice").and_then(V::as_object) {
        if let Some(s) = vobj.get("talk").and_then(V::as_str)
            && VOICE_TALKS.contains(&s)
        {
            out["voice"]["talk"] = json!(s);
        }
        if let Some(b) = vobj.get("wake").and_then(V::as_bool) {
            out["voice"]["wake"] = json!(b);
        }
        if let Some(s) = vobj.get("id").and_then(V::as_str) {
            out["voice"]["id"] = json!(clean_text(s, 80));
        }
        if let Some(p) = vobj
            .get("pitch")
            .and_then(V::as_f64)
            .filter(|x| x.is_finite())
        {
            out["voice"]["pitch"] = json!(round_2(p.clamp(0.6, 1.8)));
        }
        if let Some(sp) = vobj
            .get("speed")
            .and_then(V::as_f64)
            .filter(|x| x.is_finite())
        {
            out["voice"]["speed"] = json!(round_2(sp.clamp(0.6, 1.6)));
        }
        if let Some(s) = vobj.get("mic").and_then(V::as_str) {
            out["voice"]["mic"] = json!(clean_text(s, 200));
        }
        if let Some(sobj) = vobj.get("service").and_then(V::as_object) {
            if let Some(s) = sobj.get("kind").and_then(V::as_str)
                && SERVICE_KINDS.contains(&s)
            {
                out["voice"]["service"]["kind"] = json!(s);
            }
            if let Some(s) = sobj.get("url").and_then(V::as_str) {
                let u = clean_text(s, 300);
                if validate_url_service(&u) {
                    out["voice"]["service"]["url"] = json!(u);
                }
            }
            if let Some(s) = sobj.get("voice").and_then(V::as_str) {
                out["voice"]["service"]["voice"] = json!(clean_text(s, 120));
            }
            if let Some(s) = sobj.get("model").and_then(V::as_str) {
                out["voice"]["service"]["model"] = json!(clean_text(s, 120));
            }
        }
    }
    if let Some(aobj) = obj.get("agent").and_then(V::as_object) {
        if let Some(s) = aobj.get("kind").and_then(V::as_str)
            && AGENT_KINDS.contains(&s)
        {
            out["agent"]["kind"] = json!(s);
        }
        if let Some(s) = aobj.get("command").and_then(V::as_str) {
            out["agent"]["command"] = json!(clean_text(s, 200));
        }
        if let Some(b) = aobj.get("ask").and_then(V::as_bool) {
            out["agent"]["ask"] = json!(b);
        }
    }

    out
}

/// How long focus sessions and their breaks last, in minutes.
fn set_whiles(en: &mut V, f: &V) {
    for (k, de, a) in [("minutes", 5, 240), ("rest", 1, 60)] {
        if let Some(m) = f[k].as_u64() {
            en["focus"][k] = json!(m.clamp(de, a));
        }
    }
}

/// What cannot be misspelled about how it sounds: enabled, pitch, and volume.
fn set_sound(en: &mut V, c: &V) {
    if let Some(b) = c["on"].as_bool() {
        en["chirp"]["on"] = json!(b);
    }
    for (k, de, a) in [("pitch", 0.6, 1.8), ("volume", 0.0, 1.0)] {
        if let Some(x) = c[k].as_f64().filter(|x| x.is_finite()) {
            en["chirp"][k] = json!(round_2(x.clamp(de, a)));
        }
    }
}

fn read_raw() -> V {
    fs::read_to_string(mascot_json_path())
        .ok()
        .and_then(|s| serde_json::from_str::<V>(&s).ok())
        .map(|v| sanitize(&v))
        .unwrap_or_else(defaults)
}

pub fn read() -> Result<V> {
    let mut cur = read_raw();
    let def = defaults();
    let mut modified = Vec::new();
    for k in [
        "enabled", "name", "look", "size", "color", "talk", "outings", "tricks", "dress", "sounds",
        "late", "away", "notify", "breaks", "focus", "birthday", "chirp", "voice", "agent",
    ] {
        if cur[k] != def[k] {
            modified.push(k);
        }
    }
    cur["modified"] = json!(modified);
    Ok(cur)
}

pub fn apply(opt: &V) -> Result<V> {
    let mut cur = read_raw();

    for k in ["enabled", "tricks", "dress", "sounds", "late", "away"] {
        if let Some(b) = opt.get(k).and_then(V::as_bool) {
            cur[k] = json!(b);
        }
    }
    if let Some(s) = opt.get("name").and_then(V::as_str) {
        let Some(clean) = validate_name(s) else {
            bail!(failure(
                "input",
                t("Name must be between 1 and 20 characters")
            ));
        };
        cur["name"] = json!(clean);
    }
    if let Some(s) = opt.get("look").and_then(V::as_str) {
        ensure!(LOOKS.contains(&s), failure("input", t("Invalid look")));
        cur["look"] = json!(s);
    }
    if let Some(s) = opt.get("size").and_then(V::as_str) {
        ensure!(SIZES.contains(&s), failure("input", t("Invalid size")));
        cur["size"] = json!(s);
    }
    if let Some(s) = opt.get("color").and_then(V::as_str) {
        ensure!(COLORS.contains(&s), failure("input", t("Invalid color")));
        cur["color"] = json!(s);
    }
    if let Some(s) = opt.get("talk").and_then(V::as_str) {
        ensure!(
            TALKS.contains(&s),
            failure("input", t("Invalid chattiness option"))
        );
        cur["talk"] = json!(s);
    }
    if let Some(s) = opt.get("outings").and_then(V::as_str) {
        ensure!(
            OUTINGS.contains(&s),
            failure("input", t("Invalid outings option"))
        );
        cur["outings"] = json!(s);
    }
    if let Some(nobj) = opt.get("notify").and_then(V::as_object) {
        for k in NOTIFY_KEYS {
            if let Some(b) = nobj.get(*k).and_then(V::as_bool) {
                cur["notify"][*k] = json!(b);
            }
        }
    }
    if let Some(bobj) = opt.get("breaks").and_then(V::as_object) {
        if let Some(on) = bobj.get("on").and_then(V::as_bool) {
            cur["breaks"]["on"] = json!(on);
        }
        if let Some(m) = bobj.get("minutes").and_then(V::as_u64) {
            cur["breaks"]["minutes"] = json!(m.clamp(15, 180));
        }
    }
    set_whiles(&mut cur, &opt["focus"]);
    if let Some(bd) = opt.get("birthday").and_then(V::as_str) {
        let trimmed = bd.trim();
        ensure!(
            validate_birthday(trimmed),
            failure("input", t("Use MM-DD format for the birthday"))
        );
        cur["birthday"] = json!(trimmed);
    }
    if let Some(c) = opt.get("chirp") {
        if let Some(s) = c["style"].as_str() {
            ensure!(
                CHIRPS.contains(&s),
                failure("input", t("Invalid audio setting"))
            );
            cur["chirp"]["style"] = json!(s);
        }
        set_sound(&mut cur, c);
    }
    if let Some(vobj) = opt.get("voice").and_then(V::as_object) {
        if let Some(s) = vobj.get("talk").and_then(V::as_str) {
            ensure!(
                VOICE_TALKS.contains(&s),
                failure("input", t("Invalid voice reply option"))
            );
            cur["voice"]["talk"] = json!(s);
        }
        if let Some(b) = vobj.get("wake").and_then(V::as_bool) {
            cur["voice"]["wake"] = json!(b);
        }
        if let Some(s) = vobj.get("id").and_then(V::as_str) {
            cur["voice"]["id"] = json!(clean_text(s, 80));
        }
        if let Some(p) = vobj
            .get("pitch")
            .and_then(V::as_f64)
            .filter(|x| x.is_finite())
        {
            cur["voice"]["pitch"] = json!(round_2(p.clamp(0.6, 1.8)));
        }
        if let Some(sp) = vobj
            .get("speed")
            .and_then(V::as_f64)
            .filter(|x| x.is_finite())
        {
            cur["voice"]["speed"] = json!(round_2(sp.clamp(0.6, 1.6)));
        }
        if let Some(s) = vobj.get("mic").and_then(V::as_str) {
            cur["voice"]["mic"] = json!(clean_text(s, 200));
        }
        if let Some(sobj) = vobj.get("service").and_then(V::as_object) {
            if let Some(s) = sobj.get("kind").and_then(V::as_str) {
                ensure!(
                    SERVICE_KINDS.contains(&s),
                    failure("input", t("Invalid voice service"))
                );
                cur["voice"]["service"]["kind"] = json!(s);
            }
            if let Some(s) = sobj.get("url").and_then(V::as_str) {
                let u = clean_text(s, 300);
                ensure!(
                    validate_url_service(&u),
                    failure("input", t("Address must start with http:// or https://"))
                );
                cur["voice"]["service"]["url"] = json!(u);
            }
            if let Some(s) = sobj.get("voice").and_then(V::as_str) {
                cur["voice"]["service"]["voice"] = json!(clean_text(s, 120));
            }
            if let Some(s) = sobj.get("model").and_then(V::as_str) {
                cur["voice"]["service"]["model"] = json!(clean_text(s, 120));
            }
        }
    }
    if let Some(aobj) = opt.get("agent").and_then(V::as_object) {
        if let Some(s) = aobj.get("kind").and_then(V::as_str) {
            ensure!(
                AGENT_KINDS.contains(&s),
                failure("input", t("Invalid agent"))
            );
            cur["agent"]["kind"] = json!(s);
        }
        if let Some(s) = aobj.get("command").and_then(V::as_str) {
            ensure!(
                !s.contains('\n') && !s.contains('\r'),
                failure("input", t("Command must be a single line"))
            );
            ensure!(
                s.trim().chars().count() <= 200,
                failure("input", t("Command cannot exceed 200 characters"))
            );
            cur["agent"]["command"] = json!(clean_text(s, 200));
        }
        if let Some(b) = aobj.get("ask").and_then(V::as_bool) {
            cur["agent"]["ask"] = json!(b);
        }
    }

    config::write_atomic(
        &mascot_json_path(),
        serde_json::to_string_pretty(&cur)?.as_bytes(),
    )?;
    let mut data = read()?;
    data["ok"] = json!(true);
    Ok(data)
}

pub fn restore() -> Result<V> {
    let def = defaults();
    config::write_atomic(
        &mascot_json_path(),
        serde_json::to_string_pretty(&def)?.as_bytes(),
    )?;
    let mut data = read()?;
    data["ok"] = json!(true);
    Ok(data)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn sanitize_keeps_the_valid_and_replaces_the_bad() {
        let raw = json!({
            "enabled": false,
            "name": "   ",
            "look": "3d",
            "size": "big",
            "color": "mint",
            "talk": "infinito",
            "outings": "always",
            "tricks": false,
            "notify": { "battery": false, "disk": "si", "music": false },
            "breaks": { "on": true, "minutes": 999 },
            "birthday": "02-30"
        });
        let s = sanitize(&raw);
        assert_eq!(s["enabled"], false);
        assert_eq!(s["name"], "Nako");
        assert_eq!(s["look"], "theme");
        assert_eq!(s["size"], "big");
        assert_eq!(s["color"], "mint");
        assert_eq!(s["talk"], "normal");
        assert_eq!(s["outings"], "always");
        assert_eq!(s["tricks"], false);
        assert_eq!(s["dress"], true);
        assert_eq!(s["notify"]["battery"], false);
        assert_eq!(s["notify"]["disk"], true);
        assert_eq!(s["notify"]["music"], false);
        assert_eq!(s["breaks"]["on"], true);
        assert_eq!(s["breaks"]["minutes"], 180);
        assert_eq!(s["birthday"], "");
    }

    #[test]
    fn sanitize_non_object_returns_to_defaults() {
        assert_eq!(sanitize(&json!("broken")), defaults());
        assert_eq!(sanitize(&json!([1, 2, 3])), defaults());
    }

    #[test]
    fn valid_and_invalid_birthday() {
        assert!(validate_birthday(""));
        assert!(validate_birthday("01-01"));
        assert!(validate_birthday("02-29"));
        assert!(validate_birthday("04-30"));
        assert!(validate_birthday("12-31"));
        assert!(!validate_birthday("02-30"));
        assert!(!validate_birthday("04-31"));
        assert!(!validate_birthday("13-01"));
        assert!(!validate_birthday("00-10"));
        assert!(!validate_birthday("5-12"));
        assert!(!validate_birthday("ab-cd"));
    }

    #[test]
    fn limits_name() {
        assert_eq!(validate_name("  Nako  "), Some("Nako".into()));
        assert_eq!(validate_name(""), None);
        assert_eq!(validate_name("   "), None);
        assert_eq!(
            validate_name("12345678901234567890"),
            Some("12345678901234567890".into())
        );
        assert_eq!(validate_name("123456789012345678901"), None);
    }

    #[test]
    fn apply_read_and_restore_on_disk() {
        let _g = ENV_LOCK.lock().unwrap();
        let dir = env::temp_dir().join(format!("nakar-mascot-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let prev = env::var_os("XDG_CONFIG_HOME");
        unsafe {
            env::set_var("XDG_CONFIG_HOME", &dir);
        }

        let r = apply(&json!({
            "name": "Coral",
            "look": "pixel",
            "size": "big",
            "color": "lilac",
            "talk": "much",
            "outings": "always",
            "notify": { "music": false },
            "breaks": { "on": true, "minutes": 5 },
            "focus": { "minutes": 900 },
            "away": false,
            "birthday": "07-14"
        }))
        .unwrap();
        assert_eq!(r["focus"], json!({"minutes": 240, "rest": 5}));
        assert_eq!(r["away"], false);
        assert_eq!(r["name"], "Coral");
        assert_eq!(r["look"], "pixel");
        assert_eq!(r["color"], "lilac");
        assert_eq!(r["breaks"]["minutes"], 15);
        assert_eq!(r["birthday"], "07-14");
        assert!(r["modified"].as_array().unwrap().len() >= 7);

        // Rejects invalid values
        assert!(apply(&json!({"look": "vector"})).is_err());
        assert!(apply(&json!({"birthday": "02-30"})).is_err());
        assert!(apply(&json!({"name": ""})).is_err());

        // Restaurar
        let res = restore().unwrap();
        assert_eq!(res["modified"], json!([]));
        assert_eq!(res["name"], "Nako");

        // Voice: apply, clamp tone/speed, reject invalid values and never save a key
        let rv = apply(&json!({
            "voice": {
                "talk": "always",
                "wake": true,
                "id": "es-clara",
                "pitch": 9.0,
                "speed": 0.1,
                "mic": "alsa_input.pci",
                "service": { "kind": "openai", "url": "https://api.example/v1", "voice": "alloy", "model": "tts-1", "key": "secret" }
            }
        }))
        .unwrap();
        assert_eq!(rv["voice"]["talk"], "always");
        assert_eq!(rv["voice"]["wake"], true);
        assert_eq!(rv["voice"]["id"], "es-clara");
        assert_eq!(rv["voice"]["pitch"], 1.8);
        assert_eq!(rv["voice"]["speed"], 0.6);
        assert_eq!(rv["voice"]["mic"], "alsa_input.pci");
        assert_eq!(rv["voice"]["service"]["kind"], "openai");
        assert!(rv["voice"]["service"].get("key").is_none());
        assert!(apply(&json!({"voice": {"talk": "si"}})).is_err());
        assert!(apply(&json!({"voice": {"service": {"kind": "other"}}})).is_err());
        assert!(apply(&json!({"voice": {"service": {"url": "ftp://bad"}}})).is_err());

        let s_voice = sanitize(&json!({
            "voice": { "talk": "bad", "pitch": 0.2, "speed": 5.0, "service": { "kind": "elevenlabs", "url": "ftp://x", "voice": "v1" } }
        }));
        assert_eq!(s_voice["voice"]["talk"], "never");

        // How it sounds when speaking
        let rc = apply(&json!({"chirp": {"style": "wood", "pitch": 7, "volume": 0.355}})).unwrap();
        assert_eq!(
            rc["chirp"],
            json!({"on": true, "style": "wood", "pitch": 1.8, "volume": 0.36})
        );
        assert!(apply(&json!({"chirp": {"style": "gaviota"}})).is_err());
        assert_eq!(
            sanitize(&json!({"chirp": {"style": "gaviota", "on": false}}))["chirp"]["style"],
            "drop"
        );
        assert_eq!(s_voice["voice"]["pitch"], 0.6);
        assert_eq!(s_voice["voice"]["speed"], 1.6);
        assert_eq!(s_voice["voice"]["service"]["kind"], "elevenlabs");
        assert_eq!(s_voice["voice"]["service"]["url"], "");
        assert_eq!(s_voice["voice"]["service"]["voice"], "v1");

        // Agent and notify.github
        let ra = apply(&json!({
            "notify": { "github": true },
            "agent": { "kind": "other", "command": "ollama run llama3", "ask": false }
        }))
        .unwrap();
        assert_eq!(ra["notify"]["github"], true);
        assert_eq!(ra["agent"]["kind"], "other");
        assert_eq!(ra["agent"]["command"], "ollama run llama3");
        assert_eq!(ra["agent"]["ask"], false);
        assert!(apply(&json!({"agent": {"kind": "gpt"}})).is_err());
        assert!(apply(&json!({"agent": {"command": "a\nb"}})).is_err());
        let s_ag = sanitize(&json!({"agent": {"kind": "bad", "command": "a\nb", "ask": false}}));
        assert_eq!(s_ag["agent"]["kind"], "");
        assert_eq!(s_ag["agent"]["command"], "ab");
        assert_eq!(s_ag["agent"]["ask"], false);

        unsafe {
            match prev {
                Some(v) => env::set_var("XDG_CONFIG_HOME", v),
                None => env::remove_var("XDG_CONFIG_HOME"),
            }
        }
        let _ = fs::remove_dir_all(&dir);
    }
}

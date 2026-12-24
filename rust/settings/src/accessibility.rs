//! Accessibility: screen magnifier (`kwinrc`), large text (via `appearance`), reduce motion
//! (`kdeglobals`), slow/bounce/sticky keys, screen reader, and visual alerts (`kaccessrc`).
//! No own JSON file: each setting reads and writes its real owner.
use super::*;
use zbus::blocking::{Connection, Proxy};

fn orca_installed() -> bool {
    if let Ok(v) = env::var("NAKAR_ORCA_MOCK") {
        return v == "1" || v == "true";
    }
    env::var_os("PATH").is_some_and(|p| env::split_paths(&p).any(|d| d.join("orca").is_file()))
}

pub fn read() -> Result<V> {
    let cfg = config::config_dir();
    let kwin = cfg.join("kwinrc");
    let kacc = cfg.join("kaccessrc");
    let kde = cfg.join("kdeglobals");
    let ap = appearance::read().unwrap_or_else(|_| json!({}));

    let zoom_enabled =
        config::ini_get(&kwin, "Plugins", "zoomEnabled").is_some_and(|s| s == "true");
    let zoom_factor: f64 = config::ini_get(&kwin, "Effect-zoom", "ZoomFactor")
        .and_then(|s| s.parse().ok())
        .unwrap_or(1.5);
    let text_scale = ap["fontScale"].as_f64().unwrap_or(1.0);
    let large_text = text_scale > 1.05;
    let anim: f64 = config::ini_get(&kde, "KDE", "AnimationDurationFactor")
        .and_then(|s| s.parse().ok())
        .unwrap_or(1.0);
    let reduce_motion = anim <= 0.01;

    let slow_keys = config::ini_get(&kacc, "Keyboard", "SlowKeys").is_some_and(|s| s == "true");
    let slow_delay: u64 = config::ini_get(&kacc, "Keyboard", "SlowKeysDelay")
        .and_then(|s| s.parse().ok())
        .unwrap_or(300);
    let bounce_keys = config::ini_get(&kacc, "Keyboard", "BounceKeys").is_some_and(|s| s == "true");
    let bounce_delay: u64 = config::ini_get(&kacc, "Keyboard", "BounceKeysDelay")
        .and_then(|s| s.parse().ok())
        .unwrap_or(300);
    let sticky_keys = config::ini_get(&kacc, "Keyboard", "StickyKeys").is_some_and(|s| s == "true");
    let sticky_latch =
        config::ini_get(&kacc, "Keyboard", "StickyKeysLatch").is_none_or(|s| s != "false");
    let screen_reader =
        config::ini_get(&kacc, "ScreenReader", "Enabled").is_some_and(|s| s == "true");
    let visible_bell = config::ini_get(&kacc, "Bell", "VisibleBell").is_some_and(|s| s == "true");

    let mut modified = Vec::new();
    if zoom_enabled {
        modified.push("zoom");
    }
    if slow_keys || bounce_keys || sticky_keys {
        modified.push("keyboard");
    }
    if screen_reader {
        modified.push("screenReader");
    }
    if visible_bell {
        modified.push("visibleBell");
    }

    Ok(json!({
        "zoomEnabled": zoom_enabled,
        "zoomFactor": zoom_factor,
        "largeText": large_text,
        "textScale": text_scale,
        "reduceMotion": reduce_motion,
        "slowKeys": slow_keys,
        "slowKeysDelay": slow_delay,
        "bounceKeys": bounce_keys,
        "bounceKeysDelay": bounce_delay,
        "stickyKeys": sticky_keys,
        "stickyKeysLatch": sticky_latch,
        "screenReader": screen_reader,
        "screenReaderAvailable": orca_installed(),
        "visibleBell": visible_bell,
        "modified": modified,
    }))
}

pub fn apply(opt: &V, session: Option<&Connection>) -> Result<V> {
    let cfg = config::config_dir();
    let kwin = cfg.join("kwinrc");
    let kacc = cfg.join("kaccessrc");
    let kde = cfg.join("kdeglobals");

    let mut kwin_edits: Vec<(&str, &str, Option<String>)> = Vec::new();
    let mut kacc_edits: Vec<(&str, &str, Option<String>)> = Vec::new();
    let mut kde_edits: Vec<(&str, &str, Option<String>)> = Vec::new();

    if let Some(z) = opt["zoomEnabled"].as_bool() {
        kwin_edits.push(("Plugins", "zoomEnabled", Some(z.to_string())));
    }
    if let Some(zf) = opt["zoomFactor"].as_f64() {
        kwin_edits.push((
            "Effect-zoom",
            "ZoomFactor",
            Some(format!("{:.2}", zf.clamp(1.1, 4.0))),
        ));
    }
    if let Some(lt) = opt["largeText"].as_bool() {
        let scale = if lt {
            opt["textScale"].as_f64().unwrap_or(1.25).clamp(1.1, 1.6)
        } else {
            1.0
        };
        let _ = appearance::apply(&json!({"fontScale": scale}), session);
    } else if let Some(ts) = opt["textScale"].as_f64() {
        let clamped = ts.clamp(1.0, 1.6);
        let _ = appearance::apply(&json!({"fontScale": clamped}), session);
    }
    if let Some(rm) = opt["reduceMotion"].as_bool() {
        kde_edits.push((
            "KDE",
            "AnimationDurationFactor",
            Some(if rm { "0.00" } else { "1.00" }.into()),
        ));
    }
    if let Some(sk) = opt["slowKeys"].as_bool() {
        kacc_edits.push(("Keyboard", "SlowKeys", Some(sk.to_string())));
    }
    if let Some(sd) = opt["slowKeysDelay"].as_u64() {
        kacc_edits.push((
            "Keyboard",
            "SlowKeysDelay",
            Some(sd.clamp(100, 2000).to_string()),
        ));
    }
    if let Some(bk) = opt["bounceKeys"].as_bool() {
        kacc_edits.push(("Keyboard", "BounceKeys", Some(bk.to_string())));
    }
    if let Some(bd) = opt["bounceKeysDelay"].as_u64() {
        kacc_edits.push((
            "Keyboard",
            "BounceKeysDelay",
            Some(bd.clamp(100, 2000).to_string()),
        ));
    }
    if let Some(st) = opt["stickyKeys"].as_bool() {
        kacc_edits.push(("Keyboard", "StickyKeys", Some(st.to_string())));
    }
    if let Some(sl) = opt["stickyKeysLatch"].as_bool() {
        kacc_edits.push(("Keyboard", "StickyKeysLatch", Some(sl.to_string())));
    }
    if let Some(sr) = opt["screenReader"].as_bool() {
        kacc_edits.push(("ScreenReader", "Enabled", Some(sr.to_string())));
    }
    if let Some(vb) = opt["visibleBell"].as_bool() {
        kacc_edits.push(("Bell", "VisibleBell", Some(vb.to_string())));
    }

    if !kwin_edits.is_empty() {
        config::ini_patch(&kwin, &kwin_edits)?;
    }
    if !kacc_edits.is_empty() {
        config::ini_patch(&kacc, &kacc_edits)?;
    }
    if !kde_edits.is_empty() {
        config::ini_patch(&kde, &kde_edits)?;
    }
    if let Some(bus) = session
        && let Ok(p) = Proxy::new(bus, "org.kde.KWin", "/KWin", "org.kde.KWin")
    {
        let _ = p.call::<_, _, ()>("reconfigure", &());
    }

    let mut data = read()?;
    data["ok"] = json!(true);
    Ok(data)
}

/// Restores only Accessibility settings (`kwinrc` magnifier and `kaccessrc`).
/// Does not overwrite Appearance's font scale or animations.
pub fn restore(session: Option<&Connection>) -> Result<V> {
    apply(
        &json!({
            "zoomEnabled": false,
            "zoomFactor": 1.5,
            "slowKeys": false,
            "slowKeysDelay": 300,
            "bounceKeys": false,
            "bounceKeysDelay": 300,
            "stickyKeys": false,
            "stickyKeysLatch": true,
            "screenReader": false,
            "visibleBell": false,
        }),
        session,
    )
}

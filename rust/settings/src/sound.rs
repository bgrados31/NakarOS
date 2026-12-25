//! Sound: outputs, inputs, master and per-app volume, speaker and microphone test.
//! Never starts `wireplumber`. Uses `pactl`/`wpctl` if PipeWire/Pulse is active, or the `NAKAR_SOUND_MOCK` simulator.
use super::*;
use std::io::{BufRead, Read};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn sound_json_path() -> PathBuf {
    config::config_dir().join("nakar/sound.json")
}

fn mock_path() -> Option<PathBuf> {
    env::var_os("NAKAR_SOUND_MOCK")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
}

fn audio_disabled() -> bool {
    let p = env::var("PULSE_SERVER").unwrap_or_default();
    let pw = env::var("PIPEWIRE_REMOTE").unwrap_or_default();
    p.contains("/nonexistent") && pw.contains("/nonexistent")
}

fn read_options() -> V {
    fs::read_to_string(sound_json_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .filter(V::is_object)
        .unwrap_or_else(|| json!({"overAmplify": false}))
}

fn calculate_modified(data: &V) -> Vec<&'static str> {
    let mut m = Vec::new();
    if data["overAmplify"].as_bool().unwrap_or(false) {
        m.push("overAmplify");
    }
    m
}

fn read_mock(path: &Path) -> Result<V> {
    let mut v: V = serde_json::from_str(&fs::read_to_string(path)?)?;
    let opts = read_options();
    if v.get("overAmplify").is_none() {
        v["overAmplify"] = opts["overAmplify"].clone();
    }
    v["present"] = json!(true);
    v["modified"] = json!(calculate_modified(&v));
    Ok(v)
}

fn write_mock(path: &Path, v: &V) -> Result<()> {
    config::write_atomic(path, serde_json::to_string_pretty(v)?.as_bytes())
}

fn pactl_json(args: &[&str]) -> Option<V> {
    if audio_disabled() {
        return None;
    }
    let out = Command::new("pactl")
        .arg("-f")
        .arg("json")
        .args(args)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    serde_json::from_slice(&out.stdout).ok()
}

fn pactl_text(args: &[&str]) -> Option<String> {
    if audio_disabled() {
        return None;
    }
    let out = Command::new("pactl").args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// The loudest channel: with the balance to one side, it is what the slider means.
fn parse_vol_pactl(vol_obj: &V) -> f64 {
    let loudest = vol_obj
        .as_object()
        .into_iter()
        .flat_map(|m| m.values())
        .filter_map(|ch| ch["value_percent"].as_str())
        .filter_map(|p| p.trim_end_matches('%').trim().parse::<f64>().ok())
        .fold(-1.0, f64::max);
    if loudest < 0.0 { 1.0 } else { loudest / 100.0 }
}

/// How much goes to each channel of `map` ("front-left,front-right"…), with the balance from -1, all left, to 1.
fn split_volume(map: &str, volume: f64, balance: f64) -> Vec<String> {
    let one = |factor: f64| {
        format!(
            "{}%",
            (volume * factor.clamp(0.0, 1.0) * 100.0).round() as u32
        )
    };
    if !(map.contains("left") && map.contains("right")) {
        return vec![one(1.0)];
    }
    map.split(',')
        .map(|ch| {
            one(if ch.contains("left") {
                1.0 - balance
            } else if ch.contains("right") {
                1.0 + balance
            } else {
                1.0
            })
        })
        .collect()
}

fn list(what: &str) -> Vec<V> {
    match pactl_json(&["list", what]) {
        Some(V::Array(a)) => a,
        _ => vec![],
    }
}

fn is_there(port: &V) -> bool {
    // "availability unknown" is what a socket that cannot notice says: it counts
    port["availability"].as_str().or(port["available"].as_str()) != Some("not available") // untranslated
}

/// What it is, to draw it: `headphones`, `screen`, `bluetooth`, `usb`, or `speaker`.
fn kind(device: &V) -> &'static str {
    let props = &device["properties"];
    let port = device["active_port"].as_str().unwrap_or("").to_lowercase();
    let form = props["device.form_factor"].as_str().unwrap_or("");
    if port.contains("hdmi") || port.contains("displayport") {
        "screen"
    } else if port.contains("head") || form.starts_with("head") {
        "headphones"
    } else if props["device.api"] == "bluez5" {
        "bluetooth"
    } else if props["device.bus"] == "usb" {
        "usb"
    } else {
        "speaker"
    }
}

/// The sockets of a device that has more than one in use, such as speakers and headphones.
fn ports(device: &V) -> V {
    let all: Vec<V> = device["ports"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|p| is_there(p))
        .map(|p| json!({"id": p["name"], "name": p["description"].as_str().or(p["name"].as_str())}))
        .collect();
    json!(if all.len() > 1 { all } else { vec![] })
}

/// A Bluetooth headset either sounds well or lends its microphone: its two ways, and which one it is in.
fn modes(device: &V, cards: &[V]) -> (V, V) {
    let none = (json!([]), json!(""));
    if device["properties"]["device.api"] != "bluez5" {
        return none;
    }
    let Some(card) = card_of(device, cards) else {
        return none;
    };
    let Some(profiles) = card["profiles"].as_object() else {
        return none;
    };
    let best = |calls: bool| {
        profiles
            .iter()
            .filter(|(id, p)| {
                let hears = p["sources"].as_u64().unwrap_or(0) > 0;
                *id != "off"
                    && p["available"] != false
                    && p["sinks"].as_u64() > Some(0)
                    && hears == calls
            })
            .max_by_key(|(_, p)| p["priority"].as_u64())
            .map(|(id, _)| id.clone())
    };
    let (Some(music), Some(calls)) = (best(false), best(true)) else {
        return none;
    };
    let active = card["active_profile"].as_str().unwrap_or("");
    let hears = profiles
        .get(active)
        .is_some_and(|p| p["sources"].as_u64() > Some(0));
    (
        json!([{"id": "music", "profile": music}, {"id": "calls", "profile": calls}]),
        json!(if hears { "calls" } else { "music" }),
    )
}

fn card_of<'a>(device: &V, cards: &'a [V]) -> Option<&'a V> {
    let name = device["properties"]["device.name"].as_str()?;
    cards.iter().find(|c| c["name"] == name)
}

/// Things that are plugged in but whose card is busy with another one: a television, usually. Choosing them changes the card over.
fn elsewhere(sinks: &[V], cards: &[V]) -> Vec<V> {
    let mut found = vec![];
    for card in cards {
        let (Some(ports), Some(profiles)) =
            (card["ports"].as_object(), card["profiles"].as_object())
        else {
            continue;
        };
        for (id, port) in ports {
            let seen = sinks.iter().any(|s| {
                s["properties"]["device.name"] == card["name"]
                    && s["ports"]
                        .as_array()
                        .is_some_and(|a| a.iter().any(|p| p["name"] == id.as_str()))
            });
            let sure =
                port["availability"].as_str().or(port["available"].as_str()) == Some("available");
            if seen || !sure {
                continue;
            }
            // Of the ways that reach it, one that keeps a microphone if possible
            let way = port["profiles"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(V::as_str)
                .filter_map(|n| profiles.get(n).map(|p| (n, p)))
                .filter(|(n, p)| *n != "pro-audio" && p["sinks"].as_u64() > Some(0))
                .max_by_key(|(_, p)| p["priority"].as_u64());
            let Some((way, _)) = way else { continue };
            let screen = port["properties"]["device.product.name"].as_str();
            let what = port["description"].as_str().unwrap_or(id);
            found.push(json!({
                "card": card["name"], "profile": way, "port": id,
                "description": screen.map_or_else(|| what.to_string(), |s| format!("{s} ({what})")),
                "kind": kind(&json!({"active_port": id})),
            }));
        }
    }
    found
}

pub fn read() -> Result<V> {
    if let Some(mp) = mock_path() {
        return read_mock(&mp);
    }
    let opts = read_options();
    let over = opts["overAmplify"].as_bool().unwrap_or(false);

    let Some(sinks_raw) = pactl_json(&["list", "sinks"]) else {
        return Ok(json!({
            "present": false,
            "outputs": [],
            "inputs": [],
            "streams": [],
            "overAmplify": over,
            "modified": if over { json!(["overAmplify"]) } else { json!([]) },
        }));
    };

    let cards = list("cards");
    let def_sink = pactl_text(&["get-default-sink"]).unwrap_or_default();
    let def_source = pactl_text(&["get-default-source"]).unwrap_or_default();

    let sinks: &[V] = sinks_raw.as_array().map_or(&[], |a| a);
    let outputs: Vec<V> = sinks
        .iter()
        .map(|s| {
            let name = s["name"].as_str().unwrap_or("");
            let map = s["channel_map"].as_str().unwrap_or("");
            let (modes, mode) = modes(s, &cards);
            json!({
                "id": s["index"].to_string(),
                "name": name,
                "description": s["description"].as_str().unwrap_or(name),
                "volume": parse_vol_pactl(&s["volume"]),
                "muted": s["mute"].as_bool().unwrap_or(false),
                "default": name == def_sink,
                "port": s["active_port"].as_str().unwrap_or(""),
                "ports": ports(s),
                "kind": kind(s),
                "balance": s["balance"].as_f64().unwrap_or(0.0),
                "balances": map.contains("left") && map.contains("right"),
                "modes": modes,
                "mode": mode,
            })
        })
        .collect();

    let sources_raw = pactl_json(&["list", "sources"]).unwrap_or_else(|| json!([]));
    let inputs: Vec<V> = sources_raw
        .as_array()
        .into_iter()
        .flatten()
        .filter(|s| !s["name"].as_str().unwrap_or("").ends_with(".monitor"))
        .map(|s| {
            let name = s["name"].as_str().unwrap_or("");
            json!({
                "id": s["index"].to_string(),
                "name": name,
                "description": s["description"].as_str().unwrap_or(name),
                "volume": parse_vol_pactl(&s["volume"]),
                "muted": s["mute"].as_bool().unwrap_or(false),
                "default": name == def_source,
                "port": s["active_port"].as_str().unwrap_or(""),
                "ports": ports(s),
                "kind": kind(s),
            })
        })
        .collect();

    let streams_raw = pactl_json(&["list", "sink-inputs"]).unwrap_or_else(|| json!([]));
    let streams: Vec<V> = streams_raw
        .as_array()
        .into_iter()
        .flatten()
        .map(|s| {
            let props = &s["properties"];
            let app = props["application.name"]
                .as_str()
                .or_else(|| props["media.name"].as_str())
                .unwrap_or(t("App"));
            json!({
                "id": s["index"].to_string(),
                "name": app,
                "media": props["media.name"].as_str().unwrap_or(""),
                "icon": icon(props),
                "output": s["sink"].to_string(),
                "volume": parse_vol_pactl(&s["volume"]),
                "muted": s["mute"].as_bool().unwrap_or(false),
            })
        })
        .collect();

    // Who listens to the microphone: neither what records the speakers nor what only measures
    let microphones: Vec<&str> = inputs.iter().filter_map(|i| i["id"].as_str()).collect();
    let listening: Vec<V> = list("source-outputs")
        .iter()
        .filter(|s| microphones.contains(&s["source"].to_string().as_str()))
        .filter(|s| s["properties"]["stream.monitor"] != "true")
        .map(|s| {
            let props = &s["properties"];
            json!({
                "id": s["index"].to_string(),
                "name": props["application.name"].as_str().or(props["media.name"].as_str()).unwrap_or(t("App")),
                "icon": icon(props),
                "input": s["source"].to_string(),
                "muted": s["mute"].as_bool().unwrap_or(false),
            })
        })
        .collect();

    let mut data = json!({
        "present": !outputs.is_empty() || !inputs.is_empty(),
        "outputs": outputs,
        "inputs": inputs,
        "streams": streams,
        "listening": listening,
        "elsewhere": elsewhere(sinks, &cards),
        "overAmplify": over,
    });
    data["modified"] = json!(calculate_modified(&data));
    Ok(data)
}

fn icon(props: &V) -> &str {
    [
        "application.icon_name",
        "application.icon-name",
        "application.id",
        "application.process.binary",
    ]
    .iter()
    .find_map(|k| props[*k].as_str().filter(|v| !v.is_empty()))
    .unwrap_or("")
}

/// The device with that number or name; without either, the one in use.
fn find(what: &str, wanted: &str, default: &str) -> Option<V> {
    let wanted = if wanted.starts_with('@') {
        pactl_text(&[default])?
    } else {
        wanted.to_string()
    };
    list(what).into_iter().find(|d| {
        d["name"] == wanted.as_str() || d["index"].as_u64().is_some_and(|n| wanted.parse() == Ok(n))
    })
}

fn must(done: Option<String>) -> Result<()> {
    ensure!(
        done.is_some(),
        failure("apply", t("The device did not accept the change"))
    );
    Ok(())
}

/// Turns the card over to what was plugged into it and waits for it to appear, to leave it chosen.
fn connect(card: &str, profile: &str, port: &str) -> Result<()> {
    must(pactl_text(&["set-card-profile", card, profile]))?;
    let limit = Instant::now() + Duration::from_secs(3);
    while Instant::now() < limit {
        for s in list("sinks") {
            let has = s["ports"]
                .as_array()
                .is_some_and(|a| a.iter().any(|p| p["name"] == port));
            if s["properties"]["device.name"] == card && has {
                let name = s["name"].as_str().unwrap_or("");
                let _ = pactl_text(&["set-sink-port", name, port]);
                return must(pactl_text(&["set-default-sink", name]));
            }
        }
        thread::sleep(Duration::from_millis(100));
    }
    Err(failure("apply", t("The device did not accept the change")))
}

pub fn output(opt: &V) -> Result<V> {
    let max_vol = if read_options()["overAmplify"].as_bool().unwrap_or(false) {
        1.5
    } else {
        1.0
    };
    if let Some(mp) = mock_path() {
        let mut st = read_mock(&mp)?;
        let target_id = opt["id"].as_str().map(ToString::to_string);
        if let Some(arr) = st["outputs"].as_array_mut() {
            if opt["default"] == true
                && let Some(ref tid) = target_id
            {
                for o in arr.iter_mut() {
                    o["default"] = json!(o["id"].as_str() == Some(tid.as_str()));
                }
            }
            for o in arr.iter_mut() {
                let match_it = target_id
                    .as_deref()
                    .map_or(o["default"] == true, |tid| o["id"].as_str() == Some(tid));
                if match_it {
                    if let Some(v) = opt["volume"].as_f64() {
                        o["volume"] = json!(v.clamp(0.0, max_vol));
                    }
                    if let Some(m) = opt["muted"].as_bool() {
                        o["muted"] = json!(m);
                    }
                    for (key, field) in [("balance", "balance"), ("port", "port"), ("mode", "mode")]
                    {
                        if !opt[key].is_null() {
                            o[field] = opt[key].clone();
                        }
                    }
                }
            }
        }
        write_mock(&mp, &st)?;
        st["ok"] = json!(true);
        return Ok(st);
    }

    let target = opt["name"]
        .as_str()
        .or_else(|| opt["id"].as_str())
        .unwrap_or("@DEFAULT_SINK@");
    if let (Some(card), Some(profile), Some(port)) = (
        opt["card"].as_str(),
        opt["profile"].as_str(),
        opt["port"].as_str(),
    ) {
        connect(card, profile, port)?;
        let mut data = read()?;
        data["ok"] = json!(true);
        return Ok(data);
    }
    if opt["default"] == true {
        must(pactl_text(&["set-default-sink", target]))?;
    }
    if let Some(port) = opt["port"].as_str() {
        must(pactl_text(&["set-sink-port", target, port]))?;
    }
    if let Some(mode) = opt["mode"].as_str() {
        let cards = list("cards");
        let device = find("sinks", target, "get-default-sink").unwrap_or_default();
        let (ways, _) = modes(&device, &cards);
        let way = ways
            .as_array()
            .and_then(|a| a.iter().find(|w| w["id"] == mode))
            .and_then(|w| w["profile"].as_str())
            .ok_or_else(|| failure("input", t("The device did not accept the change")))?;
        let card = device["properties"]["device.name"].as_str().unwrap_or("");
        must(pactl_text(&["set-card-profile", card, way]))?;
        thread::sleep(Duration::from_millis(400)); // its sound goes away and comes back
    }
    if opt["volume"].is_number() || opt["balance"].is_number() {
        // Always each side on its own: a single number would put the balance back in the middle
        let device = find("sinks", target, "get-default-sink").unwrap_or_default();
        let volume = opt["volume"]
            .as_f64()
            .unwrap_or_else(|| parse_vol_pactl(&device["volume"]))
            .clamp(0.0, max_vol);
        let balance = opt["balance"]
            .as_f64()
            .unwrap_or_else(|| device["balance"].as_f64().unwrap_or(0.0))
            .clamp(-1.0, 1.0);
        let parts = split_volume(
            device["channel_map"].as_str().unwrap_or(""),
            volume,
            balance,
        );
        let mut order = vec!["set-sink-volume", target];
        order.extend(parts.iter().map(String::as_str));
        let _ = pactl_text(&order);
    }
    if let Some(m) = opt["muted"].as_bool() {
        let _ = pactl_text(&["set-sink-mute", target, if m { "1" } else { "0" }]);
    }
    let mut data = read()?;
    data["ok"] = json!(true);
    Ok(data)
}

pub fn input(opt: &V) -> Result<V> {
    if let Some(mp) = mock_path() {
        let mut st = read_mock(&mp)?;
        let target_id = opt["id"].as_str().map(ToString::to_string);
        if let Some(arr) = st["inputs"].as_array_mut() {
            if opt["default"] == true
                && let Some(ref tid) = target_id
            {
                for o in arr.iter_mut() {
                    o["default"] = json!(o["id"].as_str() == Some(tid.as_str()));
                }
            }
            for o in arr.iter_mut() {
                let match_it = target_id
                    .as_deref()
                    .map_or(o["default"] == true, |tid| o["id"].as_str() == Some(tid));
                if match_it {
                    if let Some(v) = opt["volume"].as_f64() {
                        o["volume"] = json!(v.clamp(0.0, 1.0));
                    }
                    if let Some(m) = opt["muted"].as_bool() {
                        o["muted"] = json!(m);
                    }
                    if !opt["port"].is_null() {
                        o["port"] = opt["port"].clone();
                    }
                }
            }
        }
        write_mock(&mp, &st)?;
        st["ok"] = json!(true);
        return Ok(st);
    }

    let target = opt["name"]
        .as_str()
        .or_else(|| opt["id"].as_str())
        .unwrap_or("@DEFAULT_SOURCE@");
    if opt["default"] == true {
        must(pactl_text(&["set-default-source", target]))?;
    }
    if let Some(port) = opt["port"].as_str() {
        must(pactl_text(&["set-source-port", target, port]))?;
    }
    if let Some(v) = opt["volume"].as_f64() {
        let pct = format!("{}%", (v.clamp(0.0, 1.0) * 100.0).round() as u32);
        let _ = pactl_text(&["set-source-volume", target, &pct]);
    }
    if let Some(m) = opt["muted"].as_bool() {
        let _ = pactl_text(&["set-source-mute", target, if m { "1" } else { "0" }]);
    }
    let mut data = read()?;
    data["ok"] = json!(true);
    Ok(data)
}

pub fn app(opt: &V) -> Result<V> {
    let id = opt["id"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| failure("input", t("Missing audio app")))?;
    if let Some(mp) = mock_path() {
        let mut st = read_mock(&mp)?;
        if let Some(arr) = st["streams"].as_array_mut() {
            for s in arr.iter_mut() {
                if s["id"].as_str() == Some(id) {
                    if let Some(v) = opt["volume"].as_f64() {
                        s["volume"] = json!(v.clamp(0.0, 1.5));
                    }
                    if let Some(o) = opt["output"].as_str() {
                        s["output"] = json!(o);
                    }
                    if let Some(m) = opt["muted"].as_bool() {
                        s["muted"] = json!(m);
                    }
                }
            }
        }
        write_mock(&mp, &st)?;
        st["ok"] = json!(true);
        return Ok(st);
    }
    if let Some(v) = opt["volume"].as_f64() {
        let pct = format!("{}%", (v.clamp(0.0, 1.5) * 100.0).round() as u32);
        let _ = pactl_text(&["set-sink-input-volume", id, &pct]);
    }
    if let Some(m) = opt["muted"].as_bool() {
        let _ = pactl_text(&["set-sink-input-mute", id, if m { "1" } else { "0" }]);
    }
    if let Some(o) = opt["output"].as_str() {
        must(pactl_text(&["move-sink-input", id, o]))?;
    }
    let mut data = read()?;
    data["ok"] = json!(true);
    Ok(data)
}

pub fn options(opt: &V) -> Result<V> {
    let mut cur = read_options();
    if let Some(over) = opt["overAmplify"].as_bool() {
        cur["overAmplify"] = json!(over);
    }
    config::write_atomic(
        &sound_json_path(),
        serde_json::to_string_pretty(&cur)?.as_bytes(),
    )?;
    if let Some(mp) = mock_path() {
        let mut st = read_mock(&mp)?;
        st["overAmplify"] = cur["overAmplify"].clone();
        write_mock(&mp, &st)?;
    }
    let mut data = read()?;
    data["ok"] = json!(true);
    Ok(data)
}

/// Generates a short stereo 16-bit PCM WAV tone (450 ms) on the left, right, or both channels.
fn wav_tone(channel: &str) -> Vec<u8> {
    let sr = 44100u32;
    let frames = (sr * 45 / 100) as usize;
    let data_bytes = (frames * 4) as u32;
    let mut buf = Vec::with_capacity(44 + data_bytes as usize);
    buf.extend_from_slice(b"RIFF");
    buf.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    buf.extend_from_slice(b"WAVEfmt ");
    buf.extend_from_slice(&16u32.to_le_bytes());
    buf.extend_from_slice(&1u16.to_le_bytes()); // PCM
    buf.extend_from_slice(&2u16.to_le_bytes()); // stereo
    buf.extend_from_slice(&sr.to_le_bytes());
    buf.extend_from_slice(&(sr * 4).to_le_bytes());
    buf.extend_from_slice(&4u16.to_le_bytes());
    buf.extend_from_slice(&16u16.to_le_bytes());
    buf.extend_from_slice(b"data");
    buf.extend_from_slice(&data_bytes.to_le_bytes());

    let freq = if channel == "left" {
        440.0f64
    } else if channel == "right" {
        523.25
    } else {
        493.88
    };
    let (l_gain, r_gain) = match channel {
        "left" => (1.0, 0.0),
        "right" => (0.0, 1.0),
        _ => (0.85, 0.85),
    };
    for i in 0..frames {
        let t = (i as f64) / (sr as f64);
        let env = (t * 25.0).min(1.0) * (((frames - i) as f64) / (sr as f64 * 0.08)).min(1.0);
        let s = (2.0 * std::f64::consts::PI * freq * t).sin() * env * 9000.0;
        let l = (s * l_gain) as i16;
        let r = (s * r_gain) as i16;
        buf.extend_from_slice(&l.to_le_bytes());
        buf.extend_from_slice(&r.to_le_bytes());
    }
    buf
}

pub fn test_speaker(opt: &V) -> Result<V> {
    let channel = opt["channel"].as_str().unwrap_or("both");
    ensure!(
        matches!(channel, "left" | "right" | "both"),
        failure("input", t("Invalid channel (use left, right, or both)"))
    );
    if let Some(mp) = mock_path() {
        let mut st = read_mock(&mp)?;
        st["lastTestChannel"] = json!(channel);
        write_mock(&mp, &st)?;
        return Ok(json!({"ok": true, "channel": channel, "played": true}));
    }
    ensure!(
        !audio_disabled(),
        failure("tool", t("No sound server available"))
    );
    let mut tmp = tempfile::Builder::new().suffix(".wav").tempfile()?;
    tmp.write_all(&wav_tone(channel))?;
    let played = Command::new("pw-play")
        .arg(tmp.path())
        .status()
        .or_else(|_| Command::new("paplay").arg(tmp.path()).status())
        .is_ok_and(|s| s.success());
    ensure!(
        played,
        failure(
            "tool",
            t("Could not play test tone (pw-play or paplay missing)")
        )
    );
    Ok(json!({"ok": true, "channel": channel, "played": true}))
}

pub fn test_micro() -> Result<V> {
    if let Some(mp) = mock_path() {
        let st = read_mock(&mp)?;
        let muted = st["inputs"]
            .as_array()
            .and_then(|a| a.iter().find(|i| i["default"] == true))
            .is_some_and(|i| i["muted"] == true);
        let level = if muted {
            0
        } else {
            st["mockMicLevel"].as_u64().unwrap_or(42)
        };
        return Ok(json!({"ok": true, "level": level, "muted": muted}));
    }
    ensure!(
        !audio_disabled(),
        failure("tool", t("No sound server available"))
    );
    // Takes a short 200 ms sample with parecord if available
    let out = Command::new("parecord")
        .args(["--raw", "--channels=1", "--rate=16000", "--format=s16le"])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn();
    let Ok(mut child) = out else {
        return Ok(
            json!({"ok": true, "level": 0, "note": t("Use a voice app to test the microphone")}),
        );
    };
    let mut buf = vec![0u8; 6400]; // ~200 ms
    let mut read_n = 0usize;
    if let Some(mut stdout) = child.stdout.take() {
        let _ = stdout.read(&mut buf).map(|n| read_n = n);
    }
    let _ = child.kill();
    let _ = child.wait();
    let mut peak = 0i32;
    for pair in buf[..read_n].as_chunks::<2>().0 {
        let s = i32::from(i16::from_le_bytes([pair[0], pair[1]])).abs();
        if s > peak {
            peak = s;
        }
    }
    let level = ((peak as f64 / 32767.0) * 100.0).round().min(100.0) as u32;
    Ok(json!({"ok": true, "level": level, "muted": false}))
}

fn chunk(id: Option<&V>, value: V) -> Result<()> {
    let mut msg = json!({"chunk": value});
    if let Some(id) = id {
        msg["id"] = id.clone();
    }
    emit(msg)?;
    Ok(())
}

/// How loud the microphone is right now, ten times a second, until told to stop or for a minute.
pub fn listen(cancel: &Arc<AtomicBool>, id: Option<&V>) -> Result<V> {
    let limit = Instant::now() + Duration::from_secs(60);
    let done = || Ok(json!({"ok": true}));
    if let Some(mp) = mock_path() {
        while !cancel.load(Ordering::Relaxed) && Instant::now() < limit {
            chunk(id, read_mock(&mp)?["mockMicLevel"].clone())?;
            thread::sleep(Duration::from_millis(100));
        }
        return done();
    }
    ensure!(
        !audio_disabled(),
        failure("tool", t("No sound server available"))
    );
    let mut child = Command::new("parecord")
        .args([
            "--raw",
            "--channels=1",
            "--rate=16000",
            "--format=s16le",
            "--latency-msec=50",
        ])
        .arg("--client-name=NakarOS")
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| failure("tool", t("No sound server available")))?;
    let mut sound = child.stdout.take().unwrap();
    let mut buf = [0u8; 3200]; // 100 ms
    while !cancel.load(Ordering::Relaxed)
        && Instant::now() < limit
        && sound.read_exact(&mut buf).is_ok()
    {
        let peak = buf
            .as_chunks::<2>()
            .0
            .iter()
            .map(|b| i32::from(i16::from_le_bytes(*b)).abs())
            .max()
            .unwrap_or(0);
        if chunk(id, json!(level(peak))).is_err() {
            break;
        }
    }
    let _ = child.kill();
    let _ = child.wait();
    done()
}

/// From 0 to 100 as the ear hears it: a normal voice stays around the middle.
fn level(peak: i32) -> u32 {
    if peak < 1 {
        return 0;
    }
    let db = 20.0 * (f64::from(peak) / 32767.0).log10();
    (((db + 60.0) / 60.0).clamp(0.0, 1.0) * 100.0).round() as u32
}

/// Everything again each time something changes outside: a headset that arrives, an app that starts playing.
pub fn follow(cancel: &Arc<AtomicBool>, id: Option<&V>) -> Result<V> {
    if mock_path().is_some() || audio_disabled() {
        return Ok(json!({"ok": true}));
    }
    let mut child = Command::new("pactl")
        .arg("subscribe")
        .env("LC_ALL", "C")
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| failure("tool", t("No sound server available")))?;
    let news = Arc::new(AtomicBool::new(false));
    let (heard, out) = (news.clone(), child.stdout.take().unwrap());
    thread::spawn(move || {
        for line in io::BufReader::new(out).lines().map_while(io::Result::ok) {
            // Each order of ours is a "client" that comes and goes: following them would never end
            // untranslated: from here
            if !line.contains(" on client") {
                // untranslated: to here
                heard.store(true, Ordering::Relaxed);
            }
        }
    });
    let mut last = V::Null;
    while !cancel.load(Ordering::Relaxed) && child.try_wait()?.is_none() {
        thread::sleep(Duration::from_millis(200));
        if news.swap(false, Ordering::Relaxed) {
            let now = read()?;
            if now != last {
                chunk(id, now.clone())?;
                last = now;
            }
        }
    }
    let _ = child.kill();
    let _ = child.wait();
    Ok(json!({"ok": true}))
}

pub fn restore() -> Result<V> {
    let _ = options(&json!({"overAmplify": false}));
    let _ = output(&json!({"volume": 0.75, "balance": 0.0, "muted": false}));
    let _ = input(&json!({"volume": 0.80, "muted": false}));
    let mut data = read()?;
    data["ok"] = json!(true);
    Ok(data)
}

#[test]
fn balance_goes_side_by_side() {
    let two = "front-left,front-right";
    assert_eq!(split_volume(two, 0.8, 0.0), ["80%", "80%"]);
    assert_eq!(split_volume(two, 0.8, 0.5), ["40%", "80%"]);
    assert_eq!(split_volume(two, 0.8, -1.0), ["80%", "0%"]);
    assert_eq!(split_volume("mono", 0.8, 0.5), ["80%"]);
    assert_eq!(
        split_volume("front-left,front-right,lfe", 0.5, 1.0),
        ["0%", "50%", "50%"]
    );
}

#[test]
fn a_headset_has_two_ways() {
    let card = json!({"name": "bluez_card.1", "active_profile": "a2dp-sink", "profiles": {
        "off": {"sinks": 0, "sources": 0, "priority": 0, "available": true},
        "a2dp-sink": {"sinks": 1, "sources": 0, "priority": 16, "available": true},
        "a2dp-sink-sbc": {"sinks": 1, "sources": 0, "priority": 18, "available": true},
        "headset-head-unit": {"sinks": 1, "sources": 1, "priority": 1, "available": true},
    }});
    let sink = json!({"properties": {"device.api": "bluez5", "device.name": "bluez_card.1"}});
    let (ways, now) = modes(&sink, &[card]);
    assert_eq!(ways[0]["profile"], "a2dp-sink-sbc");
    assert_eq!(ways[1]["profile"], "headset-head-unit");
    assert_eq!(now, "music");
}

#[test]
fn a_television_behind_the_same_card_is_offered() {
    let card = json!({"name": "alsa_card.1", "profiles": {
        "output:analog+input:analog": {"sinks": 1, "sources": 1, "priority": 65},
        "output:hdmi": {"sinks": 1, "sources": 0, "priority": 58},
        "output:hdmi+input:analog": {"sinks": 1, "sources": 1, "priority": 59},
    }, "ports": {
        "analog-output": {"description": "Speakers", "availability": "availability unknown", "profiles": ["output:analog+input:analog"]},
        "hdmi-output-0": {"description": "HDMI", "availability": "available", "profiles": ["output:hdmi", "output:hdmi+input:analog"],
                          "properties": {"device.product.name": "TV"}},
        "hdmi-output-1": {"description": "HDMI 2", "availability": "not available", "profiles": ["output:hdmi"]},
    }});
    let sink =
        json!({"properties": {"device.name": "alsa_card.1"}, "ports": [{"name": "analog-output"}]});
    let found = elsewhere(&[sink], &[card]);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0]["description"], "TV (HDMI)");
    assert_eq!(found[0]["profile"], "output:hdmi+input:analog");
    assert_eq!(found[0]["kind"], "screen");
}

//! Sound: outputs, inputs, master and per-app volume, speaker and microphone test.
//! Never starts `wireplumber`. Uses `pactl`/`wpctl` if PipeWire/Pulse is active, or the `NAKAR_SOUND_MOCK` simulator.
use super::*;
use std::process::Command;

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

fn parse_vol_pactl(vol_obj: &V) -> f64 {
    let Some(map) = vol_obj.as_object() else {
        return 1.0;
    };
    let mut sum = 0.0;
    let mut n = 0usize;
    for ch in map.values() {
        if let Some(pct) = ch["value_percent"].as_str()
            && let Ok(v) = pct.trim_end_matches('%').trim().parse::<f64>()
        {
            sum += v / 100.0;
            n += 1;
        }
    }
    if n > 0 { sum / (n as f64) } else { 1.0 }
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

    let def_sink = pactl_text(&["get-default-sink"]).unwrap_or_default();
    let def_source = pactl_text(&["get-default-source"]).unwrap_or_default();

    let outputs: Vec<V> = sinks_raw
        .as_array()
        .into_iter()
        .flatten()
        .map(|s| {
            let name = s["name"].as_str().unwrap_or("");
            json!({
                "id": s["index"].to_string(),
                "name": name,
                "description": s["description"].as_str().unwrap_or(name),
                "volume": parse_vol_pactl(&s["volume"]),
                "muted": s["mute"].as_bool().unwrap_or(false),
                "default": name == def_sink,
                "port": s["active_port"].as_str().unwrap_or(""),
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
                "volume": parse_vol_pactl(&s["volume"]),
                "muted": s["mute"].as_bool().unwrap_or(false),
            })
        })
        .collect();

    let mut data = json!({
        "present": !outputs.is_empty() || !inputs.is_empty(),
        "outputs": outputs,
        "inputs": inputs,
        "streams": streams,
        "overAmplify": over,
    });
    data["modified"] = json!(calculate_modified(&data));
    Ok(data)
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
    if opt["default"] == true {
        let _ = pactl_text(&["set-default-sink", target]);
    }
    if let Some(v) = opt["volume"].as_f64() {
        let pct = format!("{}%", (v.clamp(0.0, max_vol) * 100.0).round() as u32);
        let _ = pactl_text(&["set-sink-volume", target, &pct]);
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
        let _ = pactl_text(&["set-default-source", target]);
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
        use std::io::Read;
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

pub fn restore() -> Result<V> {
    let _ = options(&json!({"overAmplify": false}));
    let _ = output(&json!({"volume": 0.75, "muted": false}));
    let _ = input(&json!({"volume": 0.80, "muted": false}));
    let mut data = read()?;
    data["ok"] = json!(true);
    Ok(data)
}

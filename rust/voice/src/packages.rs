//! What Nako needs to listen and speak: downloaded only when the user asks, verified, and kept in their folder.
use anyhow::{Context, Result, bail, ensure};
use nakar_language::{t, tr};
use serde_json::{Value as V, json};
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::Duration,
};

const PLACE: &str = "https://github.com/k2-fsa/sherpa-onnx/releases/download";

struct File {
    path: &'static str,
    bytes: u64,
    sha: &'static str,
}

pub struct Package {
    pub id: &'static str,
    pub language: &'static str,
    name: &'static str,
    accent: &'static str,
    license: &'static str,
    files: &'static [File],
}

const EAR: Package = Package {
    id: "ear",
    language: "",
    name: "Oído",               // untranslated: translated by `written`
    accent: "Español e inglés", // untranslated
    license: "CC BY 4.0 · NVIDIA Canary and MIT · Silero", // untranslated
    files: &[
        File {
            path: "asr-models/sherpa-onnx-nemo-canary-180m-flash-en-es-de-fr-int8.tar.bz2",
            bytes: 153_692_328,
            sha: "7a38ed8b13f014ad632b09ff8d22e0c6f1359dd046af9235d281dfae841b9ab9",
        },
        File {
            path: "asr-models/silero_vad.int8.onnx",
            bytes: 212_860,
            sha: "c36d490aff5ab924ca6c7aeec4d8f6bd3d22db6fa17611b9c5b17eae58ac3a20",
        },
    ],
};

// Names are names: untranslated: from here
const VOICES: &[Package] = &[
    Package {
        id: "es-clara",
        language: "es",
        name: "Clara",
        accent: "México",
        license: "Apache 2.0",
        files: &[File {
            path: "tts-models/vits-piper-es_MX-claude-high-int8.tar.bz2",
            bytes: 21_216_685,
            sha: "0f9fc9c07d2e17bdc0f5f33a657addae92085da85704cb86a861e59d32f3bbfa",
        }],
    },
    Package {
        id: "es-aldo",
        language: "es",
        name: "Aldo",
        accent: "México",
        license: "Unlicense",
        files: &[File {
            path: "tts-models/vits-piper-es_MX-ald-medium-int8.tar.bz2",
            bytes: 21_283_187,
            sha: "447e82d080719409db08e54a4b6eec2e4b6ba850b98dcaf09d3fc67bf30ff692",
        }],
    },
    Package {
        id: "es-david",
        language: "es",
        name: "David",
        accent: "España",
        license: "CC0",
        files: &[File {
            path: "tts-models/vits-piper-es_ES-davefx-medium-int8.tar.bz2",
            bytes: 21_171_632,
            sha: "8bb8ac1cefb727caec9bd9c6c3185c673c8b42c53bd29bb25d5a7715dac37125",
        }],
    },
    Package {
        id: "en-kristin",
        language: "en",
        name: "Kristin",
        accent: "Estados Unidos",
        license: "Dominio público",
        files: &[File {
            path: "tts-models/vits-piper-en_US-kristin-medium-int8.tar.bz2",
            bytes: 20_882_061,
            sha: "16289d7ee8e6b2311a0a0af6531a55f498f82499644a1bb6fddb991fe6fa950c",
        }],
    },
    Package {
        id: "en-norman",
        language: "en",
        name: "Norman",
        accent: "Estados Unidos",
        license: "Dominio público",
        files: &[File {
            path: "tts-models/vits-piper-en_US-norman-medium-int8.tar.bz2",
            bytes: 20_987_233,
            sha: "cb481a514bc213ccf3899391c0f27fdcc4e4b814ec30496f28089a027b5aa01b",
        }],
    },
];
// until here

pub fn house() -> PathBuf {
    env::var_os("XDG_DATA_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| env::home_dir().map(|h| h.join(".local/share")))
        .unwrap_or_default()
        .join("nakar/voice")
}

fn search(id: &str) -> Option<&'static Package> {
    if id == EAR.id {
        return Some(&EAR);
    }
    VOICES.iter().find(|p| p.id == id)
}

/// The first file ending like this, without recursing into subfolders.
fn that_ends(d: &Path, end: &str) -> Option<PathBuf> {
    let mut v: Vec<_> = fs::read_dir(d)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.to_string_lossy().ends_with(end))
        .collect();
    v.sort();
    v.into_iter().next()
}

pub struct Hears {
    pub model: PathBuf,
    pub writes: PathBuf,
    pub tokens: PathBuf,
    pub attentive: PathBuf,
}
pub fn ear() -> Option<Hears> {
    let d = house().join(EAR.id);
    let o = Hears {
        model: d.join("encoder.int8.onnx"),
        writes: d.join("decoder.int8.onnx"),
        tokens: d.join("tokens.txt"),
        attentive: d.join("silero_vad.int8.onnx"),
    };
    (o.model.is_file() && o.writes.is_file() && o.tokens.is_file() && o.attentive.is_file())
        .then_some(o)
}

pub struct Speech {
    pub model: PathBuf,
    pub tokens: PathBuf,
    pub data: PathBuf,
}
fn speech(d: &Path) -> Option<Speech> {
    let h = Speech {
        model: that_ends(d, ".onnx")?,
        tokens: d.join("tokens.txt"),
        data: d.join("espeak-ng-data"),
    };
    (h.tokens.is_file() && h.data.is_dir()).then_some(h)
}
/// The requested voice or, if missing, any available one: preferring the system language first.
pub fn voice(id: &str) -> Option<Speech> {
    if !id.is_empty()
        && !id.contains('/')
        && let Some(h) = speech(&house().join(id))
    {
        return Some(h);
    }
    let mut ids: Vec<_> = worn();
    let locale = nakar_language::locale() + "-";
    ids.sort_by_key(|i| !i.starts_with(&locale));
    ids.iter().find_map(|i| speech(&house().join(i)))
}
fn worn() -> Vec<String> {
    let mut v: Vec<_> = fs::read_dir(house())
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| n != EAR.id && !n.starts_with('.') && speech(&house().join(n)).is_some())
        .collect();
    v.sort();
    v
}

/// From the card to what the user reads.
fn written(x: &'static str) -> &'static str {
    match x {
        "Oído" => t("Ears"),
        "Español e inglés" => t("Spanish and English"),
        "México" => t("Mexico"),
        "España" => t("Spain"),
        "Estados Unidos" => t("United States"),
        "Dominio público" => t("Public domain"),
        x => x,
    }
}

pub fn state() -> V {
    let entry = |p: &Package, ready: bool| {
        json!({
            "id": p.id, "language": p.language, "name": written(p.name),
            "accent": written(p.accent), "license": written(p.license),
            "bytes": p.files.iter().map(|a| a.bytes).sum::<u64>(), "ready": ready,
        })
    };
    let worn = worn();
    let mut voices: Vec<_> = VOICES
        .iter()
        .map(|p| entry(p, worn.iter().any(|i| i == p.id)))
        .collect();
    for id in worn.iter().filter(|i| search(i).is_none()) {
        voices.push(json!({"id": id, "name": id.trim_start_matches("mine-"), "language": "", "accent": t("Yours"), "license": "", "bytes": 0, "ready": true, "own": true}));
    }
    json!({
        "engine": crate::library::has(),
        "ear": entry(&EAR, ear().is_some()),
        "voices": voices,
        "key": crate::service::has_key(),
        "folder": house(),
    })
}

fn count(v: V) {
    println!("{v}");
    let _ = std::io::stdout().flush();
}

pub fn lower(id: &str) -> Result<()> {
    let p = search(id).with_context(|| tr!("There is no voice package {id}", id = id))?;
    let house = house();
    fs::create_dir_all(&house)?;
    // Staged separately and moved into place at the end: a half-done download is never used
    let work = house.join(format!(".{id}-{}", std::process::id()));
    let done = prepare(p, &work).and_then(|()| {
        let place = house.join(p.id);
        if place.exists() {
            fs::remove_dir_all(&place)?;
        }
        Ok(fs::rename(&work, &place)?)
    });
    let _ = fs::remove_dir_all(&work);
    done?;
    count(json!({"id": id, "ready": true}));
    Ok(())
}

fn prepare(p: &Package, work: &Path) -> Result<()> {
    fs::create_dir_all(work)?;
    let total: u64 = p.files.iter().map(|a| a.bytes).sum();
    let place = env::var("NAKAR_VOICE_PLACE").unwrap_or_else(|_| PLACE.into());
    let mut before = 0;
    for a in p.files {
        let name = a.path.rsplit('/').next().unwrap_or(a.path);
        let destination = work.join(name);
        let mut curl = Command::new("curl")
            .args(["-sfL", "--retry", "3", "--connect-timeout", "15"])
            .arg("-o")
            .arg(&destination)
            .arg(format!("{place}/{}", a.path))
            .stdin(Stdio::null())
            .spawn()
            .context(t("Couldn't download it"))?;
        let ok = loop {
            if let Some(s) = curl.try_wait()? {
                break s.success();
            }
            let sofar = before + fs::metadata(&destination).map_or(0, |m| m.len());
            count(json!({"id": p.id, "sofar": sofar, "total": total}));
            std::thread::sleep(Duration::from_millis(250));
        };
        ensure!(ok, t("Couldn't download it. Check your connection"));
        ensure!(
            fingerprint(&destination)? == a.sha,
            t("What was downloaded isn't what was expected, so it was discarded")
        );
        before += a.bytes;
        if name.ends_with(".tar.bz2") {
            count(json!({"id": p.id, "sofar": before, "total": total, "opening": true}));
            open(&destination, work)?;
            fs::remove_file(&destination)?;
        }
    }
    let _ = fs::remove_dir_all(work.join("test_wavs"));
    Ok(())
}

fn open(bbox: &Path, at: &Path) -> Result<()> {
    let ok = Command::new("bsdtar")
        .args(["-x", "--strip-components", "1", "--no-same-owner", "-f"])
        .arg(bbox)
        .arg("-C")
        .arg(at)
        .status()?
        .success();
    ensure!(ok, t("Couldn't open the voice package"));
    Ok(())
}

fn fingerprint(r: &Path) -> Result<String> {
    let mut f = fs::File::open(r)?;
    let (mut h, mut b) = (Sha256::new(), vec![0u8; 1 << 16]);
    loop {
        let n = f.read(&mut b)?;
        if n == 0 {
            break;
        }
        h.update(&b[..n]);
    }
    Ok(h.finalize().iter().map(|x| format!("{x:02x}")).collect())
}

pub fn remove(id: &str) -> Result<()> {
    ensure!(
        !id.is_empty() && !id.contains('/') && !id.starts_with('.'),
        tr!("There is no voice package {id}", id = id)
    );
    let d = house().join(id);
    ensure!(d.is_dir(), tr!("There is no voice package {id}", id = id));
    fs::remove_dir_all(d)?;
    Ok(())
}

/// A custom voice made with Piper: `voice.onnx` and, next to it, `voice.onnx.json`.
pub fn add(model: &Path) -> Result<String> {
    let entry = PathBuf::from(format!("{}.json", model.display()));
    if model.extension().is_none_or(|e| e != "onnx") || !entry.is_file() {
        bail!(t(
            "Choose a Piper voice: an .onnx file with its .onnx.json next to it"
        ));
    }
    let data: V = serde_json::from_slice(&fs::read(&entry)?)
        .context(t("The voice's description file can't be read"))?;
    let map = data["phoneme_id_map"]
        .as_object()
        .context(t("The voice's description file can't be read"))?;
    // Pronunciation rules are the same for all: reuse from an existing voice
    let base = voice("").context(t("Download one of the listed voices first"))?;
    let name: String = model
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || "-_ ".contains(c) {
                c
            } else {
                '-'
            }
        })
        .collect();
    let id = format!("mine-{}", name.trim());
    let place = house().join(&id);
    let work = house().join(format!(".{id}"));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work)?;
    let done = (|| -> Result<()> {
        let mut tokens = String::new();
        for (f, n) in map {
            if let Some(n) = n[0].as_i64() {
                tokens += &format!("{f} {n}\n");
            }
        }
        fs::write(work.join("tokens.txt"), tokens)?;
        let destination = work.join("voice.onnx");
        fs::copy(model, &destination)?;
        let mut f = fs::OpenOptions::new().append(true).open(&destination)?;
        f.write_all(&entries(&data))?;
        let ok = Command::new("cp")
            .args(["-r", "--no-preserve=mode"])
            .arg(&base.data)
            .arg(work.join("espeak-ng-data"))
            .status()?
            .success();
        ensure!(ok, t("Couldn't open the voice package"));
        if place.exists() {
            fs::remove_dir_all(&place)?;
        }
        Ok(fs::rename(&work, &place)?)
    })();
    let _ = fs::remove_dir_all(&work);
    done?;
    Ok(id)
}

/// Metadata the engine expects inside the model. In that format (protobuf) it is appended at the end without touching the rest:
/// `metadata_props` is field 14, with key in field 1 and value in field 2.
fn entries(data: &V) -> Vec<u8> {
    let text = |v: &V, yes_or_no: &str| {
        v.as_str()
            .map(String::from)
            .or_else(|| v.as_i64().map(|n| n.to_string()))
            .unwrap_or_else(|| yes_or_no.into())
    };
    let pairs = [
        ("model_type", "vits".to_string()),
        ("comment", "piper".into()),
        ("language", text(&data["language"]["name_english"], "")),
        ("voice", text(&data["espeak"]["voice"], "es")),
        ("has_espeak", "1".into()),
        ("n_speakers", text(&data["num_speakers"], "1")),
        ("sample_rate", text(&data["audio"]["sample_rate"], "22050")),
    ];
    fn long(mut n: usize, b: &mut Vec<u8>) {
        while n > 127 {
            b.push((n & 127) as u8 | 128);
            n >>= 7;
        }
        b.push(n as u8);
    }
    let mut all = Vec::new();
    for (k, v) in pairs {
        let mut one = vec![0x0a];
        long(k.len(), &mut one);
        one.extend(k.as_bytes());
        one.push(0x12);
        long(v.len(), &mut one);
        one.extend(v.as_bytes());
        all.push(0x72);
        long(one.len(), &mut all);
        all.extend(one);
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_entries_are_protobuf() {
        let b = entries(
            &json!({"audio": {"sample_rate": 22050}, "espeak": {"voice": "es-419"}, "num_speakers": 1}),
        );
        // field 14, 18 bytes: key "model_type", value "vits"
        assert_eq!(&b[..4], &[0x72, 18, 0x0a, 10]);
        assert_eq!(&b[4..14], b"model_type");
        assert_eq!(&b[14..20], &[0x12, 4, b'v', b'i', b't', b's']);
        let all = String::from_utf8_lossy(&b).to_string();
        assert!(all.contains("22050") && all.contains("es-419"));
    }

    #[test]
    fn does_not_leave_its_folder() {
        for bad in ["", "..", "../x", ".hidden", "/etc"] {
            assert!(remove(bad).is_err(), "{bad}");
        }
    }
}

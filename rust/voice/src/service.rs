//! Voice from an external service, if the user wants it: only the text Nako is about to say is sent, never what it hears.
//! Any OpenAI-compatible endpoint (`/v1/audio/speech`, including many self-hosted ones) or ElevenLabs works.
use crate::packages::house;
use anyhow::{Context, Result, ensure};
use nakar_language::t;
use serde_json::{Value as V, json};
use std::{
    fs,
    io::Write,
    os::unix::fs::OpenOptionsExt,
    process::{Command, Stdio},
};

const RHYTHM: u32 = 24000;

fn key() -> String {
    fs::read_to_string(house().join("key"))
        .unwrap_or_default()
        .trim()
        .to_string()
}
pub fn has_key() -> bool {
    !key().is_empty()
}
/// Saved in a file only the user can read; if empty, deleted.
pub fn save_key(c: &str) -> Result<()> {
    let c = c.trim();
    let f = house().join("key");
    if c.is_empty() {
        let _ = fs::remove_file(f);
        return Ok(());
    }
    ensure!(
        c.len() < 400 && c.bytes().all(|b| b.is_ascii_graphic()),
        t("The key isn't valid")
    );
    fs::create_dir_all(house())?;
    let _ = fs::remove_file(&f);
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(f)?;
    Ok(f.write_all(c.as_bytes())?)
}

fn at_home(url: &str) -> bool {
    ["http://localhost", "http://127.0.0.1", "http://[::1]"]
        .iter()
        .any(|h| {
            url.strip_prefix(h)
                .is_some_and(|r| r.is_empty() || r.starts_with([':', '/']))
        })
}
fn single(s: &str) -> bool {
    !s.is_empty()
        && s.len() < 120
        && s.chars()
            .all(|c| c.is_alphanumeric() || "-_.:/ ".contains(c))
}

/// What to send: URL, auth header with the key, and body.
fn request(s: &V, text: &str, key: &str) -> Result<(String, String, V)> {
    let url = s["url"].as_str().unwrap_or("").trim().trim_end_matches('/');
    let voice = s["voice"].as_str().unwrap_or("").trim();
    let model = s["model"].as_str().unwrap_or("").trim();
    ensure!(single(voice), t("Say which of the service's voices to use"));
    if s["kind"] == "elevenlabs" {
        ensure!(
            !voice.contains(['/', ' ']),
            t("Say which of the service's voices to use")
        );
        let model = if model.is_empty() {
            "eleven_flash_v2_5"
        } else {
            model
        };
        return Ok((
            format!(
                "https://api.elevenlabs.io/v1/text-to-speech/{voice}?output_format=pcm_{RHYTHM}"
            ),
            format!("xi-api-key: {key}"),
            json!({"text": text, "model_id": model}),
        ));
    }
    // Unencrypted HTTP is only allowed for localhost
    ensure!(
        (url.starts_with("https://") || at_home(url)) && !url.contains(['"', '\\', '\n', ' ']),
        t("The service address must start with https://")
    );
    let body = json!({"input": text, "voice": voice, "response_format": "pcm",
        "model": if model.is_empty() { "gpt-4o-mini-tts" } else { model }});
    Ok((
        format!("{url}/audio/speech"),
        // untranslated
        format!("Authorization: Bearer {key}"),
        body,
    ))
}

pub fn say(s: &V, text: &str) -> Result<(Vec<f32>, u32)> {
    let key = key();
    let (url, header, body) = request(s, text, &key)?;
    // The key goes on stdin, not on the command line where other programs can see it
    let mut o = format!(
        // untranslated
        "url = \"{url}\"\nheader = \"Content-Type: application/json\"\ndata = {}\n",
        V::from(body.to_string())
    );
    if !key.is_empty() {
        o += &format!("header = \"{header}\"\n");
    }
    let mut curl = Command::new("curl")
        .args(["-sf", "--max-time", "20", "--max-filesize", "20000000"])
        .args(["-K", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    curl.stdin.take().context("curl")?.write_all(o.as_bytes())?;
    let r = curl.wait_with_output()?;
    ensure!(
        r.status.success() && r.stdout.len() > 200,
        t("The voice service didn't answer")
    );
    Ok((
        r.stdout
            .as_chunks::<2>()
            .0
            .iter()
            .map(|b| f32::from(i16::from_le_bytes(*b)) / 32768.0)
            .collect(),
        RHYTHM,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_encrypted_or_local() {
        let s = |u: &str| json!({"kind": "openai", "url": u, "voice": "alloy"});
        for ok in [
            "https://api.openai.com/v1",
            "http://localhost:8880/v1",
            "http://127.0.0.1:8880/v1/",
        ] {
            let (u, _, _) = request(&s(ok), "hello", "k").unwrap();
            assert!(u.ends_with("/v1/audio/speech"), "{u}");
        }
        for bad in [
            "",
            "http://example.com/v1",
            "http://localhost.example.com",
            "https://a.com/\"\noutput = \"x",
            "file:///etc/passwd",
        ] {
            assert!(request(&s(bad), "hello", "k").is_err(), "{bad}");
        }
        assert!(
            request(
                &json!({"kind": "elevenlabs", "voice": "../x"}),
                "hello",
                "k"
            )
            .is_err()
        );
    }
}

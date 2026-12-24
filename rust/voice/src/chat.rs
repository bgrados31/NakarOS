//! Nako's chat voice: it does not say words, it sounds like speech. A few notes at the start of each sentence, then silence while typing:
//! one note per syllable gets tiring. If it asks a question, it rises at the end. Everything is computed here: no recordings, nothing to download.
use anyhow::{Context, Result, bail};
use serde_json::Value as V;
use std::{
    f32::consts::{PI, TAU},
    os::unix::process::CommandExt,
    path::Path,
};

const HZ: f32 = 32000.0;
/// How long each letter takes to appear and how long punctuation pauses, in seconds. Same as `Rhythm.js`.
const CHAR_TIME: f32 = 0.028;
const COMMA: f32 = 0.14;
const DOT: f32 = 0.26;
/// Octave 4. Not lower, which gets muddy on a laptop, and not higher, which is piercing.
const LA: f32 = 440.0;
/// Gap between one note and the next, and minimum gap between two sentences for the second to play.
const STEP: [f32; 3] = [0.0, 0.19, 0.40];
const GAP: f32 = 1.3;
/// Fewer letters than this does not count as a sentence.
const SHORT: usize = 9;

pub const STYLES: [&str; 4] = ["drop", "crystal", "wood", "whisper"];

#[derive(Debug, Clone, Copy, PartialEq)]
struct Note {
    when: f32,
    /// In semitones from A.
    tone: f32,
    strength: f32,
}

fn pause(chars: &[char], i: usize) -> f32 {
    // only if followed by a space: "3.5" and "..." do not pause in the middle
    if chars.get(i + 1).is_some_and(|c| c.is_whitespace()) {
        match chars[i] {
            ',' | ';' | ':' => return COMMA,
            '.' | '!' | '?' | '…' | '\n' => return DOT,
            _ => {}
        }
    }
    0.0
}

/// Notes for what it says, each sentence with its own. The same sentence always sounds the same.
fn notes(text: &str) -> Vec<Note> {
    let chars: Vec<char> = text.trim().chars().take(600).collect();
    let mut all: Vec<Note> = Vec::new();
    let (mut t, mut starts, mut howmany, mut sum) = (0.0f32, 0.0f32, 0usize, 0usize);
    for (i, &c) in chars.iter().enumerate() {
        if c.is_alphanumeric() {
            howmany += 1;
            sum += c as usize;
        }
        let p = pause(&chars, i);
        t += CHAR_TIME + p;
        // a "Hi!" is not a sentence: it merges with what follows
        if i + 1 != chars.len() && (p != DOT || howmany < SHORT) {
            continue;
        }
        if howmany > 0 && all.last().is_none_or(|n| starts - n.when > GAP) {
            // all from the same scale: they can be combined in any order without clashing
            let drawing: [f32; 3] = match c {
                '?' => [0.0, -3.0, 5.0],
                '!' => [0.0, 2.0, 5.0],
                _ => [
                    [0.0, -3.0, 2.0],
                    [2.0, 0.0, -3.0],
                    [0.0, 2.0, -3.0],
                    [-3.0, 0.0, -5.0],
                ][sum % 4],
            };
            // a single word or a sentence following another stays at two
            let from = usize::from(howmany < SHORT || !all.is_empty());
            for (k, tone) in drawing[from..].iter().enumerate() {
                all.push(Note {
                    when: starts + STEP[k],
                    tone: *tone,
                    strength: [0.8, 0.62, 0.6][k],
                });
            }
        }
        (starts, howmany, sum) = (t, 0, 0);
    }
    all
}

/// Smooth fade in and out: a hard edge causes a click.
fn edge(t: f32, lasts: f32, enters: f32, leaves: f32) -> f32 {
    let curve = |x: f32| (PI / 2.0 * x.clamp(0.0, 1.0)).sin().powi(2);
    curve(t / enters) * curve((lasts - t) / leaves)
}

fn draws(lasts: f32, ripple: impl FnMut(f32) -> f32) -> Vec<f32> {
    (0..(lasts * HZ) as usize)
        .map(|i| i as f32 / HZ)
        .map(ripple)
        .collect()
}

/// A drop falling into water: the note slides up slightly and fades right away.
fn drop(f: f32) -> Vec<f32> {
    let mut phase = 0.0f32;
    draws(0.34, |t| {
        phase = (phase + f * (0.86 + 0.16 * (1.0 - (-t * 30.0).exp())) / HZ).fract();
        (TAU * phase).sin() * (-t * 15.0).exp() * edge(t, 0.34, 0.014, 0.12)
    })
}

/// A wine glass rim rubbed with a finger.
fn crystal(f: f32) -> Vec<f32> {
    draws(1.1, |t| {
        ((TAU * f * t).sin() * (-t * 4.2).exp()
            + 0.05 * (TAU * 2.0 * f * t).sin() * (-t * 9.0).exp())
            * edge(t, 1.1, 0.022, 0.4)
    })
}

/// A wooden bar struck with something soft.
fn wood(f: f32) -> Vec<f32> {
    draws(0.55, |t| {
        ((TAU * f * t).sin() * (-t * 11.0).exp()
            + 0.035 * (TAU * 3.93 * f * t).sin() * (-t * 45.0).exp())
            * edge(t, 0.55, 0.009, 0.2)
    })
}

/// A pitched breath: mostly air.
fn whisper(f: f32, chance: &mut Noise) -> Vec<f32> {
    let (mut a, mut b) = (
        Resonates::new(f, f * 0.16),
        Resonates::new(f * 1.9, f * 0.7),
    );
    let air: Vec<(f32, f32)> = draws(0.5, |_| chance.draw())
        .into_iter()
        .map(|r| (a.passes(r), b.passes(r)))
        .collect();
    let height = |x: fn(&(f32, f32)) -> f32| air.iter().fold(1e-6f32, |m, p| m.max(x(p).abs()));
    let (pa, pb) = (height(|p| p.0), height(|p| p.1));
    let mut i = 0;
    draws(0.5, |t| {
        let (a, b) = air[i];
        i += 1;
        (a / pa + 0.30 * b / pb + 0.35 * (TAU * f * t).sin()) * edge(t, 0.5, 0.09, 0.4)
    })
}

/// A filter that resonates at one frequency: pulls a note out of noise.
struct Resonates {
    a: f32,
    b: f32,
    c: f32,
    y1: f32,
    y2: f32,
}

impl Resonates {
    fn new(f: f32, width: f32) -> Self {
        let r = (-PI * width / HZ).exp();
        let b = 2.0 * r * (TAU * f / HZ).cos();
        let c = -r * r;
        Self {
            a: 1.0 - b - c,
            b,
            c,
            y1: 0.0,
            y2: 0.0,
        }
    }
    fn passes(&mut self, x: f32) -> f32 {
        let y = self.a * x + self.b * self.y1 + self.c * self.y2;
        self.y2 = self.y1;
        self.y1 = y;
        y
    }
}

/// Consistent noise: the same sentence always sounds the same.
struct Noise(u32);
impl Noise {
    fn draw(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32 * 2.0 - 1.0
    }
}

/// The full track of what it says. Kept well below peak on purpose: nothing clips or startles.
pub fn track(text: &str, style: &str, tone: f32, volume: f32) -> Result<Vec<f32>> {
    // tuned so all four sound equally loud
    let height = match style {
        "drop" => 0.21,
        "crystal" => 0.125,
        "wood" => 0.17,
        "whisper" => 0.155,
        _ => bail!(
            "{}",
            nakar_language::tr!("Unknown sound: {name}", name = style)
        ),
    } * volume.clamp(0.0, 1.0)
        / 0.6;
    let mut chance = Noise(0x5eed);
    let mut clean: Vec<f32> = Vec::new();
    for n in notes(text) {
        let f = LA * tone.clamp(0.6, 1.8) * 2f32.powf(n.tone / 12.0);
        let sound = match style {
            "drop" => drop(f),
            "crystal" => crystal(f),
            "wood" => wood(f),
            _ => whisper(f, &mut chance),
        };
        let i = (n.when * HZ) as usize;
        clean.resize(clean.len().max(i + sound.len()), 0.0);
        for (p, s) in clean[i..].iter_mut().zip(sound) {
            *p += s * n.strength * height;
        }
    }
    // a touch of room reverb, nothing more
    let mut outside = clean.clone();
    for (lingers, howmuch) in [(0.031f32, 0.07f32), (0.053, 0.045)] {
        for (p, s) in outside[..]
            .iter_mut()
            .skip((lingers * HZ) as usize)
            .zip(&clean)
        {
            *p += s * howmuch;
        }
    }
    Ok(outside)
}

fn wav(track: &[f32]) -> Vec<u8> {
    let long = (track.len() * 2) as u32;
    let hz = HZ as u32;
    let mut o = Vec::with_capacity(44 + track.len() * 2);
    o.extend(b"RIFF");
    o.extend((36 + long).to_le_bytes());
    o.extend(b"WAVEfmt ");
    o.extend(16u32.to_le_bytes());
    o.extend(1u16.to_le_bytes());
    o.extend(1u16.to_le_bytes());
    o.extend(hz.to_le_bytes());
    o.extend((hz * 2).to_le_bytes());
    o.extend(2u16.to_le_bytes());
    o.extend(16u16.to_le_bytes());
    o.extend(b"data");
    o.extend(long.to_le_bytes());
    for x in track {
        o.extend(((x.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
    o
}

/// `nakar voice chat {text, style, tone, volume} [file]`. Without a file it plays live, and stops when this process is killed.
pub fn chat(order: &str, file: Option<&Path>) -> Result<()> {
    let o: V = serde_json::from_str(order).context("the command is not JSON")?; // untranslated
    let number = |k: &str, d: f64| o[k].as_f64().filter(|x| x.is_finite()).unwrap_or(d) as f32;
    let p = track(
        o["text"].as_str().unwrap_or_default(),
        o["style"].as_str().unwrap_or(STYLES[0]),
        number("tone", 1.0),
        number("volume", 0.6),
    )?;
    if let Some(f) = file {
        return Ok(std::fs::write(f, wav(&p))?);
    }
    if p.iter().all(|x| *x == 0.0) {
        return Ok(());
    }
    let dir = std::env::var_os("XDG_RUNTIME_DIR").context("falta XDG_RUNTIME_DIR")?; // untranslated
    let dir = Path::new(&dir);
    let (fresh, plays) = (
        dir.join(format!("nakar-chat-{}", std::process::id())),
        dir.join("nakar-chat.wav"),
    );
    std::fs::write(&fresh, wav(&p))?;
    std::fs::rename(&fresh, &plays)?; // if the previous one is still playing, let it finish
    Err(std::process::Command::new("pw-play")
        .arg("--media-role=Notification")
        .arg(&plays)
        .exec()
        .into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn few_notes_and_in_time() {
        assert_eq!(notes("Hola.").len(), 2);
        assert_eq!(notes("Hola, soy Nako y vivo aquí.").len(), 3); // a comma does not start a new sentence
        let n = notes("¡Hola! Soy Nako y vivo en la barra de arriba. ¿Te la enseño?");
        assert_eq!(n.len(), 5); // the greeting joins the first; the second is shorter
        assert!(n[2].when < 0.5 && n[3].when > CHAR_TIME * 45.0);
        assert_eq!(notes("¡Muy bien! ¡Hecho del todo! ¡Qué gusto da!").len(), 3); // back-to-back sentences do not pile up
        // no matter how long it is, it is mostly silence
        assert_eq!(notes(&"palabra ".repeat(70)).len(), 3);
        assert!(notes(" … ").is_empty());
    }

    #[test]
    fn questions_rise_at_the_end() {
        let end = |t: &str| notes(t).last().unwrap().tone;
        for t in [
            "vamos a la playa",
            "te enseño la barra",
            "hace buen día hoy",
        ] {
            assert!(end(&format!("{t}?")) > end(&format!("{t}.")), "{t}");
        }
    }

    #[test]
    fn always_sounds_the_same_and_never_loud() {
        let phrase = "¿Quieres que te enseñe la barra? ¡Es donde vivo!";
        for e in STYLES {
            let a = track(phrase, e, 1.0, 1.0).unwrap();
            assert_eq!(a, track(phrase, e, 1.0, 1.0).unwrap());
            let peak = a.iter().fold(0.0f32, |m, x| m.max(x.abs()));
            assert!(peak > 0.1 && peak < 0.4, "{e}: {peak}");
            // ends in silence with no jumps: no clicks or cuts
            assert!(a.last().unwrap().abs() < 1e-3);
            assert!(a.windows(2).all(|w| (w[1] - w[0]).abs() < 0.05), "{e}");
        }
        assert!(track("hello", "other", 1.0, 1.0).is_err());
        assert!(track("", "wood", 1.0, 1.0).unwrap().is_empty());
        assert!(
            track("hello", "drop", 1.0, 0.0)
                .unwrap()
                .iter()
                .all(|x| *x == 0.0)
        );
    }
}

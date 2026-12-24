//! `nakar voice engine`: the conversation. It reads commands from its input and tells what happens on its output, one per line.
//!
//! In: `{"listens": true}` (one sentence, until silence; with `"prepares": "voice"` it already loads the voice of the answer), `{"hushes": true}`, `{"leaves": true}` (stops listening),
//! `{"say": "text", "voice", "tone", "speed", "service"}`, `{"name": "Nako"}`, `{"attentive": true}` (waits to hear its
//! name) and `{"mic": "name"}`.
//! Out: `ready`, `hearing`, `level`, `talking`, `text`, `nothing`, `call`, `speaking`, `mouth`, `error`.
//!
//! The sound is never saved: it lives in memory as long as the sentence lasts. The microphone is only open while it listens.
use crate::{
    library::{Attentive, Ear, Voice},
    name, packages, service,
};
use anyhow::{Context, Result};
use nakar_language::t;
use serde_json::{Value as V, json};
use std::{
    collections::VecDeque,
    env,
    io::{BufRead, Read, Write},
    process::{Child, Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering::SeqCst},
        mpsc::{Receiver, RecvTimeoutError, Sender, channel},
    },
    thread,
    time::{Duration, Instant},
};

const RHYTHM: usize = 16000;
const CHUNK: usize = 512;
/// Audio kept from before speech starts, to avoid clipping the first syllable
const BEFORE: usize = RHYTHM / 2;
const MAXIMUM: f32 = 15.0;
/// How long it waits for speech to begin
const PATIENCE: Duration = Duration::from_secs(7);
/// How long it stays loaded while idle
const REST: Duration = Duration::from_secs(120);

enum Arrives {
    Order(V),
    Sound(u64, Vec<f32>),
    BrokenMic(u64),
    Speaking(bool),
    End,
}

pub fn count(v: V) {
    let mut o = std::io::stdout().lock();
    let _ = writeln!(o, "{v}");
    let _ = o.flush();
}
fn fails(e: &anyhow::Error) {
    count(json!({"error": format!("{e:#}")}));
}

fn level(s: &[f32]) -> f32 {
    let m = (s.iter().map(|x| x * x).sum::<f32>() / s.len().max(1) as f32).sqrt();
    // From a whisper to a normal voice, 0 to 1
    ((20.0 * m.max(1e-5).log10() + 50.0) / 35.0).clamp(0.0, 1.0)
}

fn hundred(x: f32) -> u8 {
    (x * 100.0).round() as u8
}

/// The microphone, open for as long as it exists.
struct Mic(Child);
impl Mic {
    fn open(which: &str, turn: u64, a: Sender<Arrives>) -> Result<Self> {
        // In tests, a file stands in for the microphone
        let mut o = if let Some(f) = env::var_os("NAKAR_VOICE_MICRO") {
            let mut o = Command::new("sh");
            o.arg("-c").arg(f);
            o
        } else {
            let mut o = Command::new("parec");
            o.args([
                "--raw",
                "--format=float32le",
                "--rate=16000",
                "--channels=1",
                "--latency-msec=40",
                "--client-name=Nako", // untranslated
            ]);
            if !which.is_empty() {
                o.arg(format!("--device={which}"));
            }
            o
        };
        let mut h = o
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .context(t("Couldn't open the microphone"))?;
        let mut leaves = h.stdout.take().context("parec")?;
        thread::spawn(move || {
            let mut b = [0u8; CHUNK * 4];
            while leaves.read_exact(&mut b).is_ok() {
                let s = b
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|x| f32::from_le_bytes(*x))
                    .collect();
                if a.send(Arrives::Sound(turn, s)).is_err() {
                    return;
                }
            }
            let _ = a.send(Arrives::BrokenMic(turn));
        });
        Ok(Self(h))
    }
}
impl Drop for Mic {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn locked() -> bool {
    let ver = || -> zbus::Result<bool> {
        let b = zbus::blocking::Connection::session()?;
        let s = "org.freedesktop.ScreenSaver";
        b.call_method(
            Some(s),
            "/org/freedesktop/ScreenSaver",
            Some(s),
            "GetActive",
            &(),
        )?
        .body()
        .deserialize()
    };
    ver().unwrap_or(false)
}

/// Strips things that are not read aloud: emojis, arrows, and decorations.
fn legible(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            '«' | '»' | '“' | '”' | '"' | '*' | '_' | '`' | '\n' => ' ',
            '·' | '—' => ',',
            c => c,
        })
        .filter(|c| c.is_alphanumeric() || c.is_whitespace() || ".,;:¿?¡!…'()-%€$/+".contains(*c))
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// The mouth: a thread that keeps the voice loaded, reads text, and plays it.
struct Mouth {
    asks: Sender<(u64, V)>,
    /// Every time this changes, whatever was being said is cut off
    turn: Arc<AtomicU64>,
    speaking: Arc<AtomicBool>,
}
impl Mouth {
    fn new(a: Sender<Arrives>) -> Self {
        let (asks, arrives) = channel::<(u64, V)>();
        let turn = Arc::new(AtomicU64::new(0));
        let speaking = Arc::new(AtomicBool::new(false));
        let (whose, aloud) = (turn.clone(), speaking.clone());
        thread::spawn(move || {
            let mut loaded: Loaded = None;
            while let Ok((n, o)) = arrives.recv() {
                if o["prepares"].is_string() {
                    // While listening, preload the voice to reply right away
                    if let Some(h) = packages::voice(o["prepares"].as_str().unwrap_or("")) {
                        let _ = load(&h, &mut loaded);
                    }
                    continue;
                }
                if whose.load(SeqCst) != n {
                    continue;
                }
                aloud.store(true, SeqCst);
                let _ = a.send(Arrives::Speaking(true));
                if let Err(e) = say(&o, &mut loaded, &|| whose.load(SeqCst) != n) {
                    fails(&e);
                }
                // A brief pause so it does not hear itself in the microphone
                thread::sleep(Duration::from_millis(250));
                if whose.load(SeqCst) == n {
                    aloud.store(false, SeqCst);
                }
                let _ = a.send(Arrives::Speaking(false));
            }
        });
        Self {
            asks,
            turn,
            speaking,
        }
    }
    fn hushes(&self) {
        self.turn.fetch_add(1, SeqCst);
        self.speaking.store(false, SeqCst);
    }
    fn say(&self, o: V) {
        let n = self.turn.fetch_add(1, SeqCst) + 1;
        let _ = self.asks.send((n, o));
    }
}

/// Splits into sentences: the first plays while the next is being prepared.
fn phrases(text: &str) -> Vec<String> {
    let mut v = vec![String::new()];
    for p in text.split_whitespace() {
        let u = v.last_mut().expect("there is always one");
        if !u.is_empty() {
            u.push(' ');
        }
        u.push_str(p);
        if p.ends_with(['.', '!', '?', '…', ':']) && u.chars().count() > 24 {
            v.push(String::new());
        }
    }
    v.retain(|f| !f.is_empty());
    v
}

type Loaded = Option<(std::path::PathBuf, Voice)>;
fn load<'a>(h: &packages::Speech, loaded: &'a mut Loaded) -> Result<&'a Voice> {
    if loaded.as_ref().is_none_or(|(m, _)| *m != h.model) {
        *loaded = Some((h.model.clone(), Voice::open(&h.model, &h.tokens, &h.data)?));
    }
    Ok(&loaded
        .as_ref()
        .context(t("Couldn't open the voice package"))?
        .1)
}

fn say(o: &V, loaded: &mut Loaded, short: &dyn Fn() -> bool) -> Result<()> {
    let text = legible(o["say"].as_str().unwrap_or(""));
    if text.is_empty() {
        return Ok(());
    }
    let tone = o["tone"].as_f64().unwrap_or(1.0).clamp(0.6, 1.8) as f32;
    let speed = o["speed"].as_f64().unwrap_or(1.0).clamp(0.6, 1.6) as f32;
    let mut plays: Option<Speaker> = None;
    if o["service"].is_object() {
        match service::say(&o["service"], &text) {
            Ok((s, r)) => {
                if short() {
                    return Ok(());
                }
                Speaker::open(r)?.puts(&s, short)?.finishes(short);
                return Ok(());
            }
            // If the service fails, speak using the local voice
            Err(e) => fails(&e),
        }
    }
    let h = packages::voice(o["voice"].as_str().unwrap_or("")).context(t(
        "Nako has no voice yet. Download one in Settings › Mascot",
    ))?;
    let voice = load(&h, loaded)?;
    for f in phrases(&text) {
        if short() {
            break;
        }
        // Higher pitch: synthesize slower and play back faster
        let Some((s, r)) = voice.say(&f, speed / tone) else {
            continue;
        };
        if plays.is_none() {
            plays = Some(Speaker::open((r as f32 * tone) as u32)?);
        }
        if let Some(a) = plays.as_mut() {
            a.puts(&s, short)?;
        }
    }
    if let Some(mut a) = plays {
        a.finishes(short);
    }
    Ok(())
}

struct Speaker {
    child: Child,
    rhythm: u32,
    worn: usize,
    began: Option<Instant>,
    /// (when it plays, how wide the mouth opens)
    mouth: VecDeque<(Duration, f32)>,
}
impl Speaker {
    fn open(rhythm: u32) -> Result<Self> {
        let mut o = if let Some(f) = env::var_os("NAKAR_VOICE_SPEAKER") {
            let mut o = Command::new("sh");
            o.arg("-c").arg(f);
            o
        } else {
            let mut o = Command::new("pacat");
            o.args([
                "--playback",
                "--raw",
                "--format=float32le",
                "--channels=1",
                "--latency-msec=80",
                "--client-name=Nako", // untranslated
                "--property=media.role=event",
            ])
            .arg(format!("--rate={rhythm}"));
            o
        };
        let child = o
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .context(t("Couldn't use the speaker"))?;
        Ok(Self {
            child,
            rhythm,
            worn: 0,
            began: None,
            mouth: VecDeque::new(),
        })
    }
    fn moves(&mut self) {
        let Some(e) = self.began else { return };
        let spent = e.elapsed();
        let mut last = None;
        while self.mouth.front().is_some_and(|(c, _)| *c <= spent) {
            last = self.mouth.pop_front();
        }
        if let Some((_, v)) = last {
            count(json!({"mouth": hundred(v)}));
        }
    }
    fn puts(&mut self, s: &[f32], short: &dyn Fn() -> bool) -> Result<&mut Self> {
        let step = self.rhythm as usize / 12;
        for x in s.chunks(step) {
            if short() {
                return Ok(self);
            }
            let when = Duration::from_secs_f64(self.worn as f64 / f64::from(self.rhythm) + 0.1);
            self.mouth.push_back((when, level(x)));
            self.worn += x.len();
            let b: Vec<u8> = x.iter().flat_map(|m| m.to_le_bytes()).collect();
            self.child
                .stdin
                .as_mut()
                .context("pacat")?
                .write_all(&b)
                .context(t("Couldn't use the speaker"))?;
            self.began.get_or_insert_with(Instant::now);
            self.moves();
            // Does not queue more than half a second ahead, so it can stop immediately
            while !short() && self.advance() > 0.5 {
                thread::sleep(Duration::from_millis(40));
                self.moves();
            }
        }
        Ok(self)
    }
    fn advance(&self) -> f64 {
        self.worn as f64 / f64::from(self.rhythm)
            - self.began.map_or(0.0, |e| e.elapsed().as_secs_f64())
    }
    fn finishes(&mut self, short: &dyn Fn() -> bool) {
        drop(self.child.stdin.take());
        while !short() && self.advance() > -0.1 {
            thread::sleep(Duration::from_millis(40));
            self.moves();
        }
        count(json!({"mouth": 0}));
    }
}
impl Drop for Speaker {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// `nakar voice say '{"say": "…", "voice", "tone", "speed", "service"}'`: says it and ends. To try a voice in Settings.
pub fn say_once(o: &str) -> Result<()> {
    say(&serde_json::from_str(o)?, &mut None, &|| false)
}

#[derive(PartialEq, Clone, Copy)]
enum Mode {
    Nothing,
    /// Asked to listen to a sentence
    Phrase,
    /// Waits to hear its name
    Name,
}

struct Engine {
    sends: Sender<Arrives>,
    mouth: Mouth,
    ear: Option<(Ear, Attentive)>,
    mic: Option<Mic>,
    which: String,
    turn: u64,
    mode: Mode,
    name: String,
    /// Waits to hear its name when idle
    attentive: bool,
    /// What has been heard of this sentence so far, with a bit from before
    sound: Vec<f32>,
    speech: bool,
    from: Instant,
    used: Instant,
    painted: Instant,
}

impl Engine {
    fn open_ear(&mut self) -> Result<()> {
        if self.ear.is_none() {
            let o = packages::ear().context(t(
                "Nako can't listen yet. Download its ears in Settings › Mascot",
            ))?;
            let locale = match nakar_language::locale().as_str() {
                "es" => "es",
                "de" => "de",
                "fr" => "fr",
                _ => "en",
            };
            self.ear = Some((
                Ear::open(&o, locale)?,
                Attentive::open(&o.attentive, 0.8, MAXIMUM)?,
            ));
        }
        Ok(())
    }

    fn listens(&mut self, mode: Mode) -> Result<()> {
        self.open_ear()?;
        if let Some((_, a)) = &self.ear {
            a.clean();
        }
        self.sound.clear();
        self.speech = false;
        self.mode = mode;
        self.from = Instant::now();
        self.used = self.from;
        if self.mic.is_none() {
            self.turn += 1;
            self.mic = Some(Mic::open(&self.which, self.turn, self.sends.clone())?);
        }
        if mode == Mode::Phrase {
            count(json!({"hearing": true}));
        }
        Ok(())
    }

    /// Stops listening: returns to waiting for its name or closes the microphone.
    fn leaves(&mut self) {
        let before = self.mode;
        self.mode = Mode::Nothing;
        self.sound.clear();
        if before == Mode::Phrase {
            count(json!({"hearing": false}));
        }
        if !self.attentive {
            self.mic = None;
        } else if let Err(e) = self.listens(Mode::Name) {
            self.mode = Mode::Nothing;
            self.attentive = false;
            self.mic = None;
            fails(&e);
        }
    }

    fn sound(&mut self, s: &[f32]) {
        // While speaking, it does not listen to itself
        if self.mode == Mode::Nothing || self.mouth.speaking.load(SeqCst) {
            self.from = Instant::now();
            return;
        }
        let Some((_, attentive)) = &self.ear else {
            return;
        };
        let speech = attentive.hears(s);
        let phrase = attentive.phrase();
        self.sound.extend_from_slice(s);
        if self.mode == Mode::Phrase && self.painted.elapsed() > Duration::from_millis(80) {
            self.painted = Instant::now();
            count(json!({"level": hundred(level(s))}));
        }
        if speech && !self.speech {
            self.speech = true;
            if self.mode == Mode::Phrase {
                count(json!({"talking": true}));
            }
        }
        if phrase || self.sound.len() > (MAXIMUM as usize + 1) * RHYTHM && self.speech {
            return self.understands();
        }
        if !self.speech {
            let spare = self.sound.len().saturating_sub(BEFORE);
            self.sound.drain(..spare);
            if self.mode == Mode::Phrase && self.from.elapsed() > PATIENCE {
                self.leaves();
                count(json!({"nothing": true}));
            }
        }
    }

    fn understands(&mut self) {
        let mut s = std::mem::take(&mut self.sound);
        self.speech = false;
        self.used = Instant::now();
        // A bit of silence on each side improves accuracy on the first and last word
        s.splice(0..0, std::iter::repeat_n(0.0, RHYTHM / 4));
        let Some((ear, attentive)) = &self.ear else {
            return;
        };
        // While the session is locked, it obeys nobody
        let text = if locked() {
            String::new()
        } else {
            ear.writes(&s)
        };
        attentive.clean();
        if self.mode == Mode::Name {
            // Anything not meant for it is discarded right here and never leaves this program
            match name::call(&text, &self.name) {
                Some(r) if r.is_empty() => {
                    count(json!({"call": true}));
                    if let Err(e) = self.listens(Mode::Phrase) {
                        fails(&e);
                    }
                }
                Some(r) => count(json!({"call": true, "text": r})),
                None => {}
            }
            return;
        }
        // It can also be called by name using the hotkey
        let text = name::call(&text, &self.name)
            .filter(|r| !r.is_empty())
            .unwrap_or(text);
        // Close the ear first: whoever answers can speak right away
        self.leaves();
        count(if text.is_empty() {
            json!({"nothing": true})
        } else {
            json!({"text": text})
        });
    }

    fn order(&mut self, o: &V) -> Result<()> {
        self.used = Instant::now();
        if let Some(m) = o["mic"].as_str()
            && m != self.which
        {
            self.which = m.into();
            self.mic = None;
            if self.mode != Mode::Nothing {
                self.listens(self.mode)?;
            }
        }
        if o["hushes"] == true {
            self.mouth.hushes();
        }
        if let Some(n) = o["name"].as_str() {
            self.name = n.into();
        }
        if o["attentive"] == false {
            self.attentive = false;
            if self.mode == Mode::Name {
                self.leaves();
            }
        } else if o["attentive"] == true {
            self.attentive = true;
            if self.mode == Mode::Nothing
                && let Err(e) = self.listens(Mode::Name)
            {
                self.mode = Mode::Nothing;
                self.attentive = false;
                return Err(e);
            }
        }
        if o["listens"] == true {
            self.mouth.hushes();
            if o["prepares"].is_string() {
                let _ = self.mouth.asks.send((0, o.clone()));
            }
            if self.mode == Mode::Phrase {
                // Hotkey pressed again: done speaking
                if self.speech {
                    self.understands();
                } else {
                    self.leaves();
                }
            } else if let Err(e) = self.listens(Mode::Phrase) {
                self.mode = Mode::Nothing;
                return Err(e);
            }
        }
        if o["leaves"] == true && self.mode == Mode::Phrase {
            self.leaves();
        }
        if o["say"].is_string() {
            self.mouth.say(o.clone());
        }
        Ok(())
    }

    fn follows(&mut self, arrives: &Receiver<Arrives>) {
        loop {
            match arrives.recv_timeout(Duration::from_secs(5)) {
                Ok(Arrives::Order(o)) => {
                    if let Err(e) = self.order(&o) {
                        fails(&e);
                    }
                }
                Ok(Arrives::Sound(v, s)) if v == self.turn && self.mic.is_some() => {
                    self.sound(&s);
                }
                Ok(Arrives::BrokenMic(v)) if v == self.turn && self.mic.is_some() => {
                    // Audio ended with a sentence cut short
                    if self.mode == Mode::Phrase && self.speech {
                        self.understands();
                    }
                    self.mic = None;
                    self.attentive = false;
                    if self.mode != Mode::Nothing {
                        self.leaves();
                        count(json!({"error": t("The microphone was disconnected")}));
                    }
                }
                Ok(Arrives::Speaking(s)) => {
                    self.used = Instant::now();
                    count(json!({"speaking": s}));
                    if let (false, Some((_, a))) = (s, &self.ear) {
                        a.clean();
                        self.sound.clear();
                        self.speech = false;
                    }
                }
                Ok(Arrives::End) | Err(RecvTimeoutError::Disconnected) => return,
                Ok(_) | Err(RecvTimeoutError::Timeout) => {}
            }
            if self.mode == Mode::Nothing
                && !self.mouth.speaking.load(SeqCst)
                && self.used.elapsed() > REST
            {
                return;
            }
        }
    }
}

pub fn engine() -> Result<()> {
    let (sends, arrives) = channel();
    let m = sends.clone();
    thread::spawn(move || {
        for l in std::io::stdin().lock().lines().map_while(Result::ok) {
            if let Ok(v) = serde_json::from_str(&l) {
                let _ = m.send(Arrives::Order(v));
            }
        }
        // Whoever started it has gone away
        let _ = m.send(Arrives::End);
    });
    count(json!({"ready": true}));
    let ya = Instant::now();
    Engine {
        mouth: Mouth::new(sends.clone()),
        sends,
        ear: None,
        mic: None,
        which: String::new(),
        turn: 0,
        mode: Mode::Nothing,
        name: "Nako".into(), // untranslated
        attentive: false,
        sound: Vec::new(),
        speech: false,
        from: ya,
        used: ya,
        painted: ya,
    }
    .follows(&arrives);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_only_what_is_read_aloud() {
        assert_eq!(
            legible("Son las 8:30 🦀 «vale» → ya"),
            "Son las 8:30 vale ya"
        );
        assert_eq!(legible("🎉"), "");
    }

    #[test]
    fn splits_into_phrases() {
        assert_eq!(phrases("Hola. ¿Qué tal?").len(), 1);
        assert_eq!(
            phrases("La batería está al veinte por ciento. Enchufa el equipo cuando puedas.").len(),
            2
        );
    }

    #[test]
    fn the_level_goes_from_zero_to_one() {
        assert_eq!(level(&[0.0; 512]), 0.0);
        assert!(level(&[0.3; 512]) > 0.9);
    }
}

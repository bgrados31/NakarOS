//! Local audio playback bridge (`nakar audio play`).
//!
//! Reads JSON commands on stdin and writes JSON events on stdout.
//! Uses GStreamer `playbin3` (fallback `playbin`) with pitch-compensated speed
//! (`scaletempo` when rate != 1.0) and silent `fakesink` in test environments.
//! Blocks at 0 % CPU when paused, stopped, or idle via a bus sync handler.

use std::env;
use std::io::{self, BufRead, Write};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use gstreamer::{self as gst, prelude::*};
use percent_encoding::{AsciiSet, CONTROLS, utf8_percent_encode};
use serde::Deserialize;
use serde_json::{Value, json};

const URI_SET: &AsciiSet = &CONTROLS
    .add(b' ')
    .add(b'"')
    .add(b'#')
    .add(b'%')
    .add(b'?')
    .add(b'[')
    .add(b']');

const POS_INTERVAL: Duration = Duration::from_millis(250);

#[derive(Debug, Deserialize, PartialEq)]
#[serde(tag = "do", rename_all = "lowercase")]
enum Cmd {
    Load {
        path: String,
        #[serde(default)]
        play: bool,
        #[serde(default)]
        pos: u64,
    },
    Play,
    Pause,
    Stop,
    Seek {
        pos: u64,
    },
    Volume {
        v: f64,
        #[serde(default)]
        muted: bool,
    },
    Rate {
        r: f64,
    },
    Quit,
}

enum LoopMsg {
    Cmd(Cmd),
    Bus,
}

#[derive(Default, Clone, PartialEq, Eq)]
struct Tags {
    title: String,
    artist: String,
    album: String,
}

struct Bridge {
    playbin: gst::Element,
    has_tempo: bool,
    path: String,
    loaded: bool,
    playing: bool,
    want_play: bool,
    pending_pos: Option<u64>,
    volume: f64,
    muted: bool,
    rate: f64,
    dur_ms: u64,
    pos_ms: u64,
    tags: Tags,
}

pub(crate) fn die_with_parent() -> bool {
    // SAFETY: standard POSIX/Linux calls.
    unsafe {
        let parent = libc::getppid();
        let _ = libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM, 0, 0, 0);
        let _ = libc::signal(libc::SIGPIPE, libc::SIG_IGN);
        libc::getppid() == parent
    }
}

pub(crate) fn silent_mode() -> bool {
    if env::var("NAKAR_MUSIC_SINK")
        .ok()
        .is_some_and(|v| v == "fakesink")
    {
        return true;
    }
    for var in ["PULSE_SERVER", "PIPEWIRE_REMOTE"] {
        if env::var(var)
            .ok()
            .is_some_and(|v| v.contains("/nonexistent"))
        {
            return true;
        }
    }
    false
}

pub(crate) fn file_uri(path: &str) -> String {
    format!("file://{}", utf8_percent_encode(path, URI_SET))
}

pub(crate) fn create_sink() -> Result<gst::Element, &'static str> {
    if silent_mode() {
        return gst::ElementFactory::make("fakesink")
            .property("sync", true)
            .build()
            .map_err(|_| "missing fakesink in GStreamer"); // untranslated
    }
    gst::ElementFactory::make("pipewiresink")
        .build()
        .or_else(|_| gst::ElementFactory::make("pulsesink").build())
        .or_else(|_| gst::ElementFactory::make("autoaudiosink").build())
        .or_else(|_| {
            gst::ElementFactory::make("fakesink")
                .property("sync", true)
                .build()
        })
        .map_err(|_| "no audio output found") // untranslated
}

pub(crate) fn build_filter(use_tempo: bool) -> Result<gst::Bin, &'static str> {
    let bin = gst::Bin::new();
    let conv1 = gst::ElementFactory::make("audioconvert")
        .build()
        .map_err(|_| "missing audioconvert in GStreamer")?; // untranslated
    let mut chain = vec![conv1];
    if use_tempo
        && let Ok(tempo) = gst::ElementFactory::make("scaletempo").build()
    {
        chain.push(tempo);
        if let Ok(conv2) = gst::ElementFactory::make("audioconvert").build() {
            chain.push(conv2);
        }
        if let Ok(resamp) = gst::ElementFactory::make("audioresample").build() {
            chain.push(resamp);
        }
    }
    let refs: Vec<&gst::Element> = chain.iter().collect();
    bin.add_many(&refs)
        .map_err(|_| "could not build audio filter")?; // untranslated
    gst::Element::link_many(&refs).map_err(|_| "could not link audio filter")?; // untranslated
    if let Some(pad_in) = chain.first().and_then(|e| e.static_pad("sink"))
        && let Ok(gp) = gst::GhostPad::with_target(&pad_in)
    {
        let _ = bin.add_pad(&gp);
    }
    if let Some(pad_out) = chain.last().and_then(|e| e.static_pad("src"))
        && let Ok(gp) = gst::GhostPad::with_target(&pad_out)
    {
        let _ = bin.add_pad(&gp);
    }
    Ok(bin)
}

pub(crate) fn emit(val: Value) {
    let mut out = io::stdout().lock();
    let _ = writeln!(out, "{val}");
    let _ = out.flush();
}

impl Bridge {
    fn new() -> Result<Self, String> {
        gst::init().map_err(|e| format!("couldn't start GStreamer: {e}"))?; // untranslated
        let playbin = gst::ElementFactory::make("playbin3")
            .build()
            .or_else(|_| gst::ElementFactory::make("playbin").build())
            .map_err(|_| "missing GStreamer playbin plugin".to_string())?; // untranslated
        playbin.set_property_from_str("flags", "audio+soft-volume");
        let filter = build_filter(false).map_err(str::to_string)?;
        playbin.set_property("audio-filter", &filter);
        let sink = create_sink().map_err(str::to_string)?;
        playbin.set_property("audio-sink", &sink);
        playbin.set_property("volume", 0.8f64);
        playbin.set_property("mute", false);
        Ok(Self {
            playbin,
            has_tempo: false,
            path: String::new(),
            loaded: false,
            playing: false,
            want_play: false,
            pending_pos: None,
            volume: 0.8,
            muted: false,
            rate: 1.0,
            dur_ms: 0,
            pos_ms: 0,
            tags: Tags::default(),
        })
    }

    fn query_pos(&self) -> Option<u64> {
        self.playbin
            .query_position::<gst::ClockTime>()
            .map(|t| t.mseconds())
    }

    fn query_dur(&self) -> Option<u64> {
        self.playbin
            .query_duration::<gst::ClockTime>()
            .map(|t| t.mseconds())
    }

    fn query_seekable(&self) -> bool {
        let mut q = gst::query::Seeking::new(gst::Format::Time);
        if self.playbin.query(&mut q) {
            q.result().0
        } else {
            self.dur_ms > 0
        }
    }

    fn apply_volume(&self) {
        let vol = if self.muted {
            0.0
        } else {
            self.volume.clamp(0.0, 1.5)
        };
        self.playbin.set_property("volume", vol);
        self.playbin.set_property("mute", self.muted);
    }

    fn seek_ms(&mut self, pos_ms: u64) -> bool {
        let pos = gst::ClockTime::from_mseconds(pos_ms);
        let ok = self
            .playbin
            .seek(
                self.rate.clamp(0.5, 2.5),
                gst::SeekFlags::FLUSH | gst::SeekFlags::ACCURATE,
                gst::SeekType::Set,
                pos,
                gst::SeekType::None,
                gst::ClockTime::NONE,
            )
            .is_ok();
        if ok {
            self.pos_ms = pos_ms;
        }
        ok
    }

    fn emit_position(&mut self) {
        if let Some(p) = self.query_pos() {
            self.pos_ms = p;
        }
        if let Some(d) = self.query_dur()
            && d > 0
        {
            self.dur_ms = d;
        }
        emit(json!({
            "event": "position",
            "pos": self.pos_ms,
            "dur": self.dur_ms,
        }));
    }

    fn emit_state(&self, st: &str) {
        emit(json!({
            "event": "state",
            "state": st,
        }));
    }

    fn handle_cmd(&mut self, cmd: Cmd) -> bool {
        match cmd {
            Cmd::Load { path, play, pos } => {
                let _ = self.playbin.set_state(gst::State::Null);
                self.loaded = false;
                self.playing = false;
                self.dur_ms = 0;
                self.pos_ms = 0;
                self.tags = Tags::default();
                if path.is_empty() {
                    self.path.clear();
                    self.want_play = false;
                    self.pending_pos = None;
                    self.emit_state("stopped");
                    return true;
                }
                self.path = path.clone();
                self.want_play = play;
                self.pending_pos = (pos > 0).then_some(pos);
                let uri = file_uri(&path);
                self.playbin.set_property("uri", &uri);
                self.apply_volume();
                let res = self.playbin.set_state(gst::State::Paused);
                if res.is_err() {
                    let _ = self.playbin.set_state(gst::State::Null);
                    self.want_play = false;
                    self.pending_pos = None;
                    emit(json!({
                        "event": "error",
                        "path": self.path,
                        "msg": "could not open audio file", // untranslated
                    }));
                }
            }
            Cmd::Play => {
                if self.path.is_empty() {
                    return true;
                }
                self.want_play = true;
                self.apply_volume();
                if self.loaded {
                    let _ = self.playbin.set_state(gst::State::Playing);
                } else {
                    let _ = self.playbin.set_state(gst::State::Paused);
                }
            }
            Cmd::Pause => {
                self.want_play = false;
                if self.loaded || self.playing {
                    let _ = self.playbin.set_state(gst::State::Paused);
                    self.playing = false;
                    self.emit_position();
                    self.emit_state("paused");
                }
            }
            Cmd::Stop => {
                self.want_play = false;
                self.pending_pos = None;
                self.playing = false;
                self.loaded = false;
                self.pos_ms = 0;
                let _ = self.playbin.set_state(gst::State::Null);
                self.emit_state("stopped");
            }
            Cmd::Seek { pos } => {
                if self.loaded {
                    let _ = self.seek_ms(pos);
                    self.emit_position();
                } else if !self.path.is_empty() {
                    self.pending_pos = Some(pos);
                    self.pos_ms = pos;
                }
            }
            Cmd::Volume { v, muted } => {
                if v.is_finite() {
                    self.volume = v.clamp(0.0, 1.5);
                }
                self.muted = muted;
                self.apply_volume();
            }
            Cmd::Rate { r } => {
                if !r.is_finite() {
                    return true;
                }
                let next_rate = r.clamp(0.5, 2.5);
                if (next_rate - self.rate).abs() < 1e-4 {
                    return true;
                }
                self.rate = next_rate;
                let use_tempo = (self.rate - 1.0).abs() > 0.01;
                if use_tempo != self.has_tempo {
                    if let Ok(filter) = build_filter(use_tempo) {
                        let cur_pos = self.query_pos().unwrap_or(self.pos_ms);
                        let was_playing = self.playing || self.want_play;
                        let had_path = !self.path.is_empty();
                        self.has_tempo = use_tempo;
                        let _ = self.playbin.set_state(gst::State::Ready);
                        self.playbin.set_property("audio-filter", &filter);
                        if had_path {
                            self.loaded = false;
                            self.playing = false;
                            self.pending_pos = Some(cur_pos);
                            self.want_play = was_playing;
                            self.apply_volume();
                            let _ = self.playbin.set_state(gst::State::Paused);
                        }
                    }
                } else if self.loaded {
                    let cur_pos = self.query_pos().unwrap_or(self.pos_ms);
                    let _ = self.seek_ms(cur_pos);
                }
            }
            Cmd::Quit => return false,
        }
        true
    }

    fn drain_bus(&mut self) {
        let Some(bus) = self.playbin.bus() else {
            return;
        };
        while let Some(msg) = bus.pop() {
            match msg.view() {
                gst::MessageView::AsyncDone(_) => {
                    if let Some(d) = self.query_dur()
                        && d > 0
                    {
                        self.dur_ms = d;
                    }
                    let first_load = !self.loaded;
                    self.loaded = true;
                    if let Some(pos) = self.pending_pos.take() {
                        let _ = self.seek_ms(pos);
                    } else if first_load && (self.rate - 1.0).abs() > 0.01 {
                        let cur = self.query_pos().unwrap_or(0);
                        let _ = self.seek_ms(cur);
                    }
                    if first_load {
                        emit(json!({
                            "event": "loaded",
                            "path": self.path,
                            "dur": self.dur_ms,
                            "seekable": self.query_seekable(),
                            "title": self.tags.title,
                            "artist": self.tags.artist,
                            "album": self.tags.album,
                        }));
                        self.emit_position();
                    }
                    if self.want_play && !self.playing {
                        self.apply_volume();
                        let _ = self.playbin.set_state(gst::State::Playing);
                    }
                }
                gst::MessageView::DurationChanged(_) => {
                    if let Some(d) = self.query_dur()
                        && d > 0
                        && d != self.dur_ms
                    {
                        self.dur_ms = d;
                        self.emit_position();
                    }
                }
                gst::MessageView::Tag(tag_msg) => {
                    let t = tag_msg.tags();
                    let mut changed = false;
                    if let Some(v) = t.get::<gst::tags::Title>() {
                        let s = v.get().trim().to_string();
                        if !s.is_empty() && s != self.tags.title {
                            self.tags.title = s;
                            changed = true;
                        }
                    }
                    let artist = t
                        .get::<gst::tags::Artist>()
                        .map(|v| v.get().trim().to_string())
                        .filter(|s| !s.is_empty())
                        .or_else(|| {
                            t.get::<gst::tags::AlbumArtist>()
                                .map(|v| v.get().trim().to_string())
                                .filter(|s| !s.is_empty())
                        });
                    if let Some(s) = artist
                        && s != self.tags.artist
                    {
                        self.tags.artist = s;
                        changed = true;
                    }
                    if let Some(v) = t.get::<gst::tags::Album>() {
                        let s = v.get().trim().to_string();
                        if !s.is_empty() && s != self.tags.album {
                            self.tags.album = s;
                            changed = true;
                        }
                    }
                    if changed && !self.path.is_empty() {
                        emit(json!({
                            "event": "tags",
                            "path": self.path,
                            "title": self.tags.title,
                            "artist": self.tags.artist,
                            "album": self.tags.album,
                        }));
                    }
                }
                gst::MessageView::StateChanged(sc) => {
                    if msg.src().is_some_and(|s| s == self.playbin.upcast_ref::<gst::Object>()) {
                        let cur = sc.current();
                        let old = sc.old();
                        if cur == old {
                            continue;
                        }
                        match cur {
                            gst::State::Playing => {
                                self.playing = true;
                                self.emit_state("playing");
                            }
                            gst::State::Paused => {
                                self.playing = false;
                                if self.loaded && old == gst::State::Playing {
                                    self.emit_state("paused");
                                }
                            }
                            _ => {}
                        }
                    }
                }
                gst::MessageView::Eos(_) => {
                    self.playing = false;
                    self.want_play = false;
                    self.loaded = false;
                    let _ = self.playbin.set_state(gst::State::Ready);
                    emit(json!({
                        "event": "eos",
                        "path": self.path,
                    }));
                }
                gst::MessageView::Error(err) => {
                    self.playing = false;
                    self.want_play = false;
                    self.loaded = false;
                    self.pending_pos = None;
                    let _ = self.playbin.set_state(gst::State::Null);
                    emit(json!({
                        "event": "error",
                        "path": self.path,
                        "msg": err.error().to_string(),
                    }));
                }
                _ => {}
            }
        }
    }
}

pub fn main(_args: &[String]) -> i32 {
    if !die_with_parent() {
        return 0;
    }
    let mut bridge = match Bridge::new() {
        Ok(b) => b,
        Err(msg) => {
            emit(json!({ "event": "error", "path": "", "msg": msg }));
            return 1;
        }
    };

    let (tx, rx) = mpsc::channel::<LoopMsg>();
    let tx_in = tx.clone();
    thread::spawn(move || {
        let stdin = io::stdin();
        for line in stdin.lock().lines().map_while(Result::ok) {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            if let Ok(cmd) = serde_json::from_str::<Cmd>(trimmed)
                && tx_in.send(LoopMsg::Cmd(cmd)).is_err()
            {
                return;
            }
        }
        let _ = tx_in.send(LoopMsg::Cmd(Cmd::Quit));
    });

    if let Some(bus) = bridge.playbin.bus() {
        let tx_bus = tx;
        bus.set_sync_handler(move |_, _| {
            let _ = tx_bus.send(LoopMsg::Bus);
            gst::BusSyncReply::Pass
        });
    }

    emit(json!({ "event": "ready" }));

    let mut next_tick = Instant::now() + POS_INTERVAL;
    loop {
        let msg = if bridge.playing {
            let wait = next_tick.saturating_duration_since(Instant::now());
            match rx.recv_timeout(wait) {
                Ok(m) => Some(m),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => break,
            }
        } else {
            match rx.recv() {
                Ok(m) => Some(m),
                Err(_) => break,
            }
        };

        match msg {
            Some(LoopMsg::Cmd(cmd)) => {
                if !bridge.handle_cmd(cmd) {
                    break;
                }
                bridge.drain_bus();
                if bridge.playing && Instant::now() >= next_tick {
                    bridge.emit_position();
                    next_tick = Instant::now() + POS_INTERVAL;
                }
            }
            Some(LoopMsg::Bus) => {
                bridge.drain_bus();
            }
            None => {
                bridge.drain_bus();
                if bridge.playing {
                    bridge.emit_position();
                    next_tick = Instant::now() + POS_INTERVAL;
                }
            }
        }
    }

    if let Some(bus) = bridge.playbin.bus() {
        bus.unset_sync_handler();
    }
    let _ = bridge.playbin.set_state(gst::State::Null);
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_file_uri_safely() {
        assert_eq!(
            file_uri("/home/user/Música/01 - Sol #1?50%[a].mp3"),
            "file:///home/user/M%C3%BAsica/01%20-%20Sol%20%231%3F50%25%5Ba%5D.mp3"
        );
    }

    #[test]
    fn parses_json_commands() {
        let load: Cmd = serde_json::from_str(r#"{"do":"load","path":"/a/b.mp3","play":true,"pos":1200}"#).unwrap();
        assert_eq!(
            load,
            Cmd::Load {
                path: "/a/b.mp3".into(),
                play: true,
                pos: 1200
            }
        );
        let rate: Cmd = serde_json::from_str(r#"{"do":"rate","r":1.5}"#).unwrap();
        assert_eq!(rate, Cmd::Rate { r: 1.5 });
        let vol: Cmd = serde_json::from_str(r#"{"do":"volume","v":0.6,"muted":true}"#).unwrap();
        assert_eq!(vol, Cmd::Volume { v: 0.6, muted: true });
        let quit: Cmd = serde_json::from_str(r#"{"do":"quit"}"#).unwrap();
        assert_eq!(quit, Cmd::Quit);
    }
}

//! Local video playback bridge (`nakar photo video [--frame-dir DIR] [--max-side N]`).
//!
//! Reads JSON commands on stdin and writes JSON events on stdout.
//! Uses GStreamer `playbin` with `appsink` video frames written atomically into
//! ping-pong RGBA slot files, `appsink` embedded text subtitles, pitch-compensated
//! speed (`scaletempo` when rate != 1.0), audio/subtitle track selection, and silent
//! `fakesink` in test environments. Blocks at 0 % CPU when paused, stopped, or idle.

use std::env;
use std::fs;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, mpsc::{self, RecvTimeoutError}};
use std::thread;
use std::time::{Duration, Instant};

use gstreamer::{self as gst, prelude::*};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::play::{build_filter, create_sink, die_with_parent, emit, file_uri};

const POS_INTERVAL: Duration = Duration::from_millis(250);
const DEFAULT_MAX_SIDE: u32 = 1280;
const SLOT_COUNT: u64 = 3;

#[derive(Debug, Deserialize, PartialEq)]
#[serde(tag = "do", rename_all = "lowercase")]
enum Cmd {
    Load {
        path: String,
        #[serde(default)]
        play: bool,
        #[serde(default)]
        pos: u64,
        #[serde(default, rename = "loop")]
        looping: bool,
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
    Audio {
        track: i32,
    },
    Sub {
        track: i32,
    },
    Loop {
        on: bool,
    },
    Quit,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct TrackInfo {
    index: i32,
    title: String,
    lang: String,
}

enum LoopMsg {
    Cmd(Cmd),
    Bus,
    Frame {
        w: u32,
        h: u32,
        slot: u8,
        seq: u64,
    },
    Sub {
        text: String,
        end_ms: Option<u64>,
    },
}

struct FrameDirGuard {
    dir: PathBuf,
    owned: bool,
}

impl Drop for FrameDirGuard {
    fn drop(&mut self) {
        if self.owned {
            let _ = fs::remove_dir_all(&self.dir);
        } else {
            for s in 0..SLOT_COUNT {
                let _ = fs::remove_file(self.dir.join(format!("slot{s}.rgba")));
                let _ = fs::remove_file(self.dir.join(format!("slot{s}.rgba.tmp")));
            }
        }
    }
}

struct VideoBridge {
    playbin: gst::Element,
    has_tempo: bool,
    path: String,
    loaded: bool,
    playing: bool,
    want_play: bool,
    looping: bool,
    pending_pos: Option<u64>,
    volume: f64,
    muted: bool,
    rate: f64,
    dur_ms: u64,
    pos_ms: u64,
    width: u32,
    height: u32,
    audio_tracks: Vec<TrackInfo>,
    sub_tracks: Vec<TrackInfo>,
    text_enabled: bool,
    active_sub: i32,
}

fn parse_args(args: &[String]) -> (Option<PathBuf>, u32) {
    let mut frame_dir = None;
    let mut max_side = DEFAULT_MAX_SIDE;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--frame-dir" => {
                if let Some(val) = args.get(i + 1) {
                    frame_dir = Some(PathBuf::from(val));
                    i += 1;
                }
            }
            "--max-side" => {
                if let Some(val) = args.get(i + 1)
                    && let Ok(n) = val.parse::<u32>()
                {
                    max_side = n.clamp(64, 4096);
                    i += 1;
                }
            }
            _ => {}
        }
        i += 1;
    }
    (frame_dir, max_side)
}

fn prepare_frame_dir(custom: Option<PathBuf>) -> Result<FrameDirGuard, String> {
    if let Some(dir) = custom {
        fs::create_dir_all(&dir).map_err(|e| format!("could not create frame dir: {e}"))?; // untranslated
        return Ok(FrameDirGuard { dir, owned: false });
    }
    let base = env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(env::temp_dir);
    let pid = std::process::id();
    let dir = base.join(format!("nakar-video-{pid}"));
    fs::create_dir_all(&dir).map_err(|e| format!("could not create frame dir: {e}"))?; // untranslated
    Ok(FrameDirGuard { dir, owned: true })
}

fn pack_rgba_rows(raw: &[u8], w: usize, h: usize) -> Option<Vec<u8>> {
    if w == 0 || h == 0 {
        return None;
    }
    let row_bytes = w.checked_mul(4)?;
    let expected = row_bytes.checked_mul(h)?;
    if raw.len() == expected {
        return Some(raw.to_vec());
    }
    if raw.len() < expected {
        return None;
    }
    let stride = raw.len() / h;
    if stride < row_bytes {
        return None;
    }
    let mut out = Vec::with_capacity(expected);
    for y in 0..h {
        let start = y * stride;
        out.extend_from_slice(&raw[start..start + row_bytes]);
    }
    Some(out)
}

fn write_slot(dir: &Path, slot: u8, bytes: &[u8]) -> bool {
    let tmp = dir.join(format!("slot{slot}.rgba.tmp"));
    let dst = dir.join(format!("slot{slot}.rgba"));
    let mut file = match fs::File::create(&tmp) {
        Ok(f) => f,
        Err(_) => return false,
    };
    if file.write_all(bytes).is_err() {
        let _ = fs::remove_file(&tmp);
        return false;
    }
    drop(file);
    fs::rename(&tmp, &dst).is_ok()
}

fn handle_video_sample(
    sink: &gst::Element,
    signal_pull: &str,
    dir: &Path,
    seq: &AtomicU64,
    tx: &mpsc::Sender<LoopMsg>,
) {
    let sample: Option<gst::Sample> = sink.emit_by_name(signal_pull, &[]);
    let Some(sample) = sample else {
        return;
    };
    let Some(caps) = sample.caps() else {
        return;
    };
    let Some(s) = caps.structure(0) else {
        return;
    };
    let (Ok(w), Ok(h)) = (s.get::<i32>("width"), s.get::<i32>("height")) else {
        return;
    };
    if w <= 0 || h <= 0 {
        return;
    }
    let Some(buf) = sample.buffer() else {
        return;
    };
    let Ok(map) = buf.map_readable() else {
        return;
    };
    let Some(packed) = pack_rgba_rows(map.as_slice(), w as usize, h as usize) else {
        return;
    };
    let n = seq.fetch_add(1, Ordering::Relaxed) + 1;
    let slot = (n % SLOT_COUNT) as u8;
    if write_slot(dir, slot, &packed) {
        let _ = tx.send(LoopMsg::Frame {
            w: w as u32,
            h: h as u32,
            slot,
            seq: n,
        });
    }
}

fn strip_markup(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars().peekable();
    let mut in_angle = false;
    let mut in_brace = false;
    while let Some(ch) = chars.next() {
        match ch {
            '<' if !in_brace => in_angle = true,
            '>' if in_angle => in_angle = false,
            '{' if !in_angle => in_brace = true,
            '}' if in_brace => in_brace = false,
            '&' if !in_angle && !in_brace => {
                let mut ent = String::new();
                while let Some(&next) = chars.peek() {
                    if ent.len() > 8 {
                        break;
                    }
                    chars.next();
                    if next == ';' {
                        break;
                    }
                    ent.push(next);
                }
                match ent.as_str() {
                    "lt" => out.push('<'),
                    "gt" => out.push('>'),
                    "amp" => out.push('&'),
                    "quot" => out.push('"'),
                    "apos" => out.push('\''),
                    "nbsp" => out.push(' '),
                    _ => {
                        out.push('&');
                        out.push_str(&ent);
                    }
                }
            }
            _ if !in_angle && !in_brace => out.push(ch),
            _ => {}
        }
    }
    out.replace("\r\n", "\n")
        .replace('\r', "\n")
        .trim()
        .to_string()
}

fn handle_text_sample(sink: &gst::Element, tx: &mpsc::Sender<LoopMsg>) {
    let sample: Option<gst::Sample> = sink.emit_by_name("pull-sample", &[]);
    let Some(sample) = sample else {
        return;
    };
    let Some(buf) = sample.buffer() else {
        return;
    };
    let Ok(map) = buf.map_readable() else {
        return;
    };
    let raw = String::from_utf8_lossy(map.as_slice());
    let cleaned = strip_markup(&raw);
    let end_ms = match (buf.pts(), buf.duration()) {
        (Some(pts), Some(dur)) => Some(pts.saturating_add(dur).mseconds()),
        _ => None,
    };
    let _ = tx.send(LoopMsg::Sub {
        text: cleaned,
        end_ms,
    });
}

fn fit_within(w: i32, h: i32, max_side: u32) -> (i32, i32) {
    let w = w.max(1) as f64;
    let h = h.max(1) as f64;
    let lim = max_side.max(64) as f64;
    let scale = (lim / w.max(h)).min(1.0);
    let tw = ((w * scale).round() as i32).max(1);
    let th = ((h * scale).round() as i32).max(1);
    (tw, th)
}

fn build_video_sink(
    max_side: u32,
    frame_dir: PathBuf,
    tx: mpsc::Sender<LoopMsg>,
) -> Result<gst::Bin, &'static str> {
    let bin = gst::Bin::new();
    let conv = gst::ElementFactory::make("videoconvert")
        .build()
        .map_err(|_| "missing videoconvert in GStreamer")?; // untranslated
    let scale = gst::ElementFactory::make("videoscale")
        .property("add-borders", false)
        .build()
        .map_err(|_| "missing videoscale in GStreamer")?; // untranslated
    let caps = gst::Caps::builder("video/x-raw")
        .field("format", "RGBA")
        .field("pixel-aspect-ratio", gst::Fraction::new(1, 1))
        .build();
    let filter = gst::ElementFactory::make("capsfilter")
        .property("caps", &caps)
        .build()
        .map_err(|_| "missing capsfilter in GStreamer")?; // untranslated
    if let Some(sink_pad) = conv.static_pad("sink") {
        let filter_weak = filter.downgrade();
        sink_pad.add_probe(gst::PadProbeType::EVENT_DOWNSTREAM, move |_, info| {
            if let Some(gst::PadProbeData::Event(ev)) = &info.data
                && let gst::EventView::Caps(c) = ev.view()
                && let Some(s) = c.caps().structure(0)
                && let (Ok(w), Ok(h)) = (s.get::<i32>("width"), s.get::<i32>("height"))
                && let Some(f) = filter_weak.upgrade()
            {
                let (par_n, par_d) = s
                    .get::<gst::Fraction>("pixel-aspect-ratio")
                    .map(|fr| (fr.numer().max(1), fr.denom().max(1)))
                    .unwrap_or((1, 1));
                let eff_w = ((w as i64) * (par_n as i64) / (par_d as i64)).max(1) as i32;
                let (tw, th) = fit_within(eff_w, h, max_side);
                let exact = gst::Caps::builder("video/x-raw")
                    .field("format", "RGBA")
                    .field("width", tw)
                    .field("height", th)
                    .field("pixel-aspect-ratio", gst::Fraction::new(1, 1))
                    .build();
                f.set_property("caps", &exact);
            }
            gst::PadProbeReturn::Ok
        });
    }
    let sink = gst::ElementFactory::make("appsink")
        .name("vsink")
        .property("sync", true)
        .property("max-buffers", 2u32)
        .property("drop", true)
        .property("emit-signals", true)
        .build()
        .map_err(|_| "missing appsink in GStreamer")?; // untranslated

    let seq = Arc::new(AtomicU64::new(0));
    let dir_sample = frame_dir.clone();
    let seq_sample = Arc::clone(&seq);
    let tx_sample = tx.clone();
    sink.connect("new-sample", false, move |args| {
        if let Ok(el) = args[0].get::<gst::Element>() {
            handle_video_sample(&el, "pull-sample", &dir_sample, &seq_sample, &tx_sample);
        }
        Some(gst::FlowReturn::Ok.to_value())
    });
    sink.connect("new-preroll", false, move |args| {
        if let Ok(el) = args[0].get::<gst::Element>() {
            handle_video_sample(&el, "pull-preroll", &frame_dir, &seq, &tx);
        }
        Some(gst::FlowReturn::Ok.to_value())
    });

    bin.add_many([&conv, &scale, &filter, &sink])
        .map_err(|_| "could not build video sink")?; // untranslated
    gst::Element::link_many([&conv, &scale, &filter, &sink])
        .map_err(|_| "could not link video sink")?; // untranslated
    if let Some(pad_in) = conv.static_pad("sink")
        && let Ok(gp) = gst::GhostPad::with_target(&pad_in)
    {
        let _ = bin.add_pad(&gp);
    }
    Ok(bin)
}

fn build_text_sink(tx: mpsc::Sender<LoopMsg>) -> Result<gst::Element, &'static str> {
    let sink = gst::ElementFactory::make("appsink")
        .name("tsink")
        .property("sync", true)
        .property("async", false)
        .property("emit-signals", true)
        .build()
        .map_err(|_| "missing appsink in GStreamer")?; // untranslated
    sink.connect("new-sample", false, move |args| {
        if let Ok(el) = args[0].get::<gst::Element>() {
            handle_text_sample(&el, &tx);
        }
        Some(gst::FlowReturn::Ok.to_value())
    });
    Ok(sink)
}

fn collect_tracks(playbin: &gst::Element, count_prop: &str, signal: &str) -> Vec<TrackInfo> {
    let n: i32 = playbin.property(count_prop);
    let mut out = Vec::new();
    for i in 0..n.max(0) {
        let tags: Option<gst::TagList> = playbin.emit_by_name(signal, &[&i]);
        let mut title = String::new();
        let mut lang = String::new();
        if let Some(t) = tags {
            if let Some(v) = t.get::<gst::tags::Title>() {
                title = v.get().trim().to_string();
            }
            if let Some(v) = t.get::<gst::tags::LanguageName>() {
                lang = v.get().trim().to_string();
            } else if let Some(v) = t.get::<gst::tags::LanguageCode>() {
                lang = v.get().trim().to_string();
            }
        }
        out.push(TrackInfo {
            index: i,
            title,
            lang,
        });
    }
    out
}

impl VideoBridge {
    fn new(frame_dir: PathBuf, max_side: u32, tx: mpsc::Sender<LoopMsg>) -> Result<Self, String> {
        gst::init().map_err(|e| format!("couldn't start GStreamer: {e}"))?; // untranslated
        let playbin = gst::ElementFactory::make("playbin")
            .build()
            .map_err(|_| "missing GStreamer playbin plugin".to_string())?; // untranslated
        playbin.set_property_from_str("flags", "video+audio+text+soft-volume");
        let audio_filter = build_filter(false).map_err(str::to_string)?;
        playbin.set_property("audio-filter", &audio_filter);
        let audio_sink = create_sink().map_err(str::to_string)?;
        playbin.set_property("audio-sink", &audio_sink);
        let video_sink =
            build_video_sink(max_side, frame_dir, tx.clone()).map_err(str::to_string)?;
        playbin.set_property("video-sink", &video_sink);
        let text_sink = build_text_sink(tx).map_err(str::to_string)?;
        playbin.set_property("text-sink", &text_sink);
        playbin.set_property("volume", 0.8f64);
        playbin.set_property("mute", false);
        Ok(Self {
            playbin,
            has_tempo: false,
            path: String::new(),
            loaded: false,
            playing: false,
            want_play: false,
            looping: false,
            pending_pos: None,
            volume: 0.8,
            muted: false,
            rate: 1.0,
            dur_ms: 0,
            pos_ms: 0,
            width: 0,
            height: 0,
            audio_tracks: Vec::new(),
            sub_tracks: Vec::new(),
            text_enabled: true,
            active_sub: -1,
        })
    }

    fn set_text_flag(&mut self, on: bool) {
        if self.text_enabled == on {
            return;
        }
        self.text_enabled = on;
        let flags = if on {
            "video+audio+text+soft-volume"
        } else {
            "video+audio+soft-volume"
        };
        self.playbin.set_property_from_str("flags", flags);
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
                self.rate.clamp(0.25, 4.0),
                gst::SeekFlags::FLUSH | gst::SeekFlags::ACCURATE,
                gst::SeekType::Set,
                pos,
                gst::SeekType::None,
                gst::ClockTime::NONE,
            )
            .is_ok();
        if ok {
            self.pos_ms = pos_ms;
            emit(json!({ "event": "sub", "text": "", "end": null }));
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
            Cmd::Load {
                path,
                play,
                pos,
                looping,
            } => {
                let _ = self.playbin.set_state(gst::State::Null);
                self.loaded = false;
                self.playing = false;
                self.dur_ms = 0;
                self.pos_ms = 0;
                self.width = 0;
                self.height = 0;
                self.audio_tracks.clear();
                self.sub_tracks.clear();
                self.looping = looping;
                self.active_sub = -1;
                self.set_text_flag(true);
                emit(json!({ "event": "sub", "text": "", "end": null }));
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
                if self.playbin.set_state(gst::State::Paused).is_err() {
                    let _ = self.playbin.set_state(gst::State::Null);
                    self.want_play = false;
                    self.pending_pos = None;
                    emit(json!({
                        "event": "error",
                        "path": self.path,
                        "msg": "could not open video file", // untranslated
                    }));
                }
            }
            Cmd::Play => {
                if self.path.is_empty() {
                    return true;
                }
                self.want_play = true;
                self.apply_volume();
                let target = if self.loaded {
                    gst::State::Playing
                } else {
                    gst::State::Paused
                };
                let _ = self.playbin.set_state(target);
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
                emit(json!({ "event": "sub", "text": "", "end": null }));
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
                let next_rate = r.clamp(0.25, 4.0);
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
            Cmd::Audio { track } => {
                if track >= 0 {
                    self.playbin.set_property("current-audio", track);
                }
            }
            Cmd::Sub { track } => {
                self.active_sub = track;
                emit(json!({ "event": "sub", "text": "", "end": null }));
                if track < 0 {
                    self.set_text_flag(false);
                } else {
                    self.set_text_flag(true);
                    self.playbin.set_property("current-text", track);
                }
            }
            Cmd::Loop { on } => {
                self.looping = on;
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
                        self.audio_tracks =
                            collect_tracks(&self.playbin, "n-audio", "get-audio-tags");
                        self.sub_tracks =
                            collect_tracks(&self.playbin, "n-text", "get-text-tags");
                        if self.active_sub >= 0 {
                            self.playbin.set_property("current-text", self.active_sub);
                        } else {
                            self.set_text_flag(false);
                        }
                        emit(json!({
                            "event": "loaded",
                            "path": self.path,
                            "dur": self.dur_ms,
                            "w": self.width,
                            "h": self.height,
                            "audio": self.audio_tracks,
                            "subs": self.sub_tracks,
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
                gst::MessageView::StateChanged(sc) => {
                    if msg
                        .src()
                        .is_some_and(|s| s == self.playbin.upcast_ref::<gst::Object>())
                    {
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
                    if self.looping && !self.path.is_empty() {
                        let _ = self.seek_ms(0);
                        let _ = self.playbin.set_state(gst::State::Playing);
                    } else {
                        self.playing = false;
                        self.want_play = false;
                        let _ = self.playbin.set_state(gst::State::Paused);
                        self.emit_state("paused");
                        emit(json!({
                            "event": "eos",
                            "path": self.path,
                        }));
                    }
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

pub fn main(args: &[String]) -> i32 {
    if !die_with_parent() {
        return 0;
    }
    let (custom_dir, max_side) = parse_args(args);
    let guard = match prepare_frame_dir(custom_dir) {
        Ok(g) => g,
        Err(msg) => {
            emit(json!({ "event": "error", "path": "", "msg": msg }));
            return 1;
        }
    };

    let (tx, rx) = mpsc::channel::<LoopMsg>();
    let mut bridge = match VideoBridge::new(guard.dir.clone(), max_side, tx.clone()) {
        Ok(b) => b,
        Err(msg) => {
            emit(json!({ "event": "error", "path": "", "msg": msg }));
            return 1;
        }
    };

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

    emit(json!({
        "event": "ready",
        "frame_dir": guard.dir.to_string_lossy(),
    }));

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
            Some(LoopMsg::Frame { w, h, slot, seq }) => {
                bridge.width = w;
                bridge.height = h;
                emit(json!({
                    "event": "frame",
                    "w": w,
                    "h": h,
                    "slot": slot,
                    "seq": seq,
                }));
            }
            Some(LoopMsg::Sub { text, end_ms }) => {
                if bridge.text_enabled && bridge.active_sub >= 0 {
                    emit(json!({
                        "event": "sub",
                        "text": text,
                        "end": end_ms,
                    }));
                }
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
    fn parses_video_commands() {
        let load: Cmd = serde_json::from_str(
            r#"{"do":"load","path":"/v/a.mkv","play":true,"pos":500,"loop":true}"#,
        )
        .unwrap();
        assert_eq!(
            load,
            Cmd::Load {
                path: "/v/a.mkv".into(),
                play: true,
                pos: 500,
                looping: true
            }
        );
        let audio: Cmd = serde_json::from_str(r#"{"do":"audio","track":1}"#).unwrap();
        assert_eq!(audio, Cmd::Audio { track: 1 });
        let sub: Cmd = serde_json::from_str(r#"{"do":"sub","track":-1}"#).unwrap();
        assert_eq!(sub, Cmd::Sub { track: -1 });
        let lp: Cmd = serde_json::from_str(r#"{"do":"loop","on":false}"#).unwrap();
        assert_eq!(lp, Cmd::Loop { on: false });
    }

    #[test]
    fn strips_subtitle_markup_and_entities() {
        assert_eq!(
            strip_markup("<i>Buenos días &amp; adiós</i>\r\n{\\an8}Hola"),
            "Buenos días & adiós\nHola"
        );
        assert_eq!(strip_markup("<b><i>Line</i></b>"), "Line");
    }

    #[test]
    fn fits_video_dimensions_preserving_aspect() {
        assert_eq!(fit_within(640, 360, 320), (320, 180));
        assert_eq!(fit_within(360, 640, 320), (180, 320));
        assert_eq!(fit_within(320, 180, 1280), (320, 180));
    }

    #[test]
    fn packs_tight_and_padded_rgba_rows() {
        let tight = vec![1u8, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];
        assert_eq!(pack_rgba_rows(&tight, 2, 2).as_deref(), Some(tight.as_slice()));
        let padded = vec![
            1, 2, 3, 4, 5, 6, 7, 8, 99, 99, 9, 10, 11, 12, 13, 14, 15, 16, 88, 88,
        ];
        assert_eq!(
            pack_rgba_rows(&padded, 2, 2).as_deref(),
            Some(tight.as_slice())
        );
        assert_eq!(pack_rgba_rows(&tight[..8], 2, 2), None);
    }
}

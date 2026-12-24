//! GStreamer playback engine and persistent queue manager:
//! - Gapless playback (`about-to-finish`) and optional crossfade (dual channel)
//! - ReplayGain/R128 (`rgvolume` + `rglimiter`), 10-band equalizer, speed (`scaletempo`)
//! - Audio output selection and silent `fakesink` mode for tests
//! - Automatic recovery from network drops and expired URLs
//! - Persistent queue always restored paused (never autoplays)
//! - 0 % CPU when paused/idle (thread blocked in `recv()` when nothing plays)

use crate::library::OwnLibrary;
use crate::model::{OutputDevice, PlaybackState, QueueState, SettingsAudio, Track, failure};
use crate::network::{InfoArtwork, NetworkManager};
use crate::sources::{ResolvedStream, SourcesRegistry};
use anyhow::Result;
use gstreamer::{self as gst, prelude::*};
use nakar_language::{t, tr};
use std::collections::HashMap;
use std::env;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::{Duration, Instant};

const MAX_RETRIES: u8 = 3;

#[derive(Debug, Clone)]
pub enum EngineEvent {
    State(Box<PlaybackState>),
    Position {
        pos: u64,
        dur: u64,
        buffered: u64,
        live: bool,
    },
    Queue(QueueState),
    Notice {
        level: String,
        code: String,
        source: String,
        text: String,
    },
    Library(String),
}

enum Cmd {
    PlayTrack {
        track: Track,
        source_name: String,
        source_id: String,
        resp: mpsc::Sender<Result<PlaybackState>>,
    },
    PlayList {
        items: Vec<Track>,
        start: usize,
        source_name: String,
        source_id: String,
        shuffle: Option<bool>,
        resp: mpsc::Sender<Result<PlaybackState>>,
    },
    PlayIndex {
        index: usize,
        resp: mpsc::Sender<Result<PlaybackState>>,
    },
    Pause(mpsc::Sender<Result<PlaybackState>>),
    Resume(mpsc::Sender<Result<PlaybackState>>),
    Toggle(mpsc::Sender<Result<PlaybackState>>),
    Stop(mpsc::Sender<Result<PlaybackState>>),
    Next(mpsc::Sender<Result<PlaybackState>>),
    Previous(mpsc::Sender<Result<PlaybackState>>),
    Skip {
        pos_ms: u64,
        resp: mpsc::Sender<Result<PlaybackState>>,
    },
    SkipRelative {
        delta_ms: i64,
        resp: mpsc::Sender<Result<PlaybackState>>,
    },
    SetVolume {
        vol: f64,
        resp: mpsc::Sender<Result<PlaybackState>>,
    },
    SetMute {
        muted: bool,
        resp: mpsc::Sender<Result<PlaybackState>>,
    },
    SetShuffle {
        shuffle: bool,
        resp: mpsc::Sender<Result<PlaybackState>>,
    },
    SetRepeat {
        repeat: String,
        resp: mpsc::Sender<Result<PlaybackState>>,
    },
    SetSpeed {
        rate: f64,
        resp: mpsc::Sender<Result<PlaybackState>>,
    },
    SetEqualizer {
        enabled: bool,
        preset: String,
        bands: [f64; 10],
        resp: mpsc::Sender<Result<SettingsAudio>>,
    },
    SetReplayGain {
        mode: String,
        preamp: f64,
        resp: mpsc::Sender<Result<SettingsAudio>>,
    },
    SetFade {
        ms: u32,
        resp: mpsc::Sender<Result<SettingsAudio>>,
    },
    SetOutput {
        output: String,
        resp: mpsc::Sender<Result<SettingsAudio>>,
    },
    QueueAdd {
        items: Vec<Track>,
        next: bool,
        resp: mpsc::Sender<Result<QueueState>>,
    },
    QueueRemove {
        index: usize,
        resp: mpsc::Sender<Result<QueueState>>,
    },
    QueueRelocate {
        from: usize,
        to: usize,
        resp: mpsc::Sender<Result<QueueState>>,
    },
    QueueClean(mpsc::Sender<Result<QueueState>>),
    ObtainState(mpsc::Sender<PlaybackState>),
    NotifyState,
    ObtainQueue(mpsc::Sender<QueueState>),
    RefreshFavorites,
    /// Async result of resolving a track (avoids blocking active playback).
    StreamReady {
        generation: u64,
        track: Track,
        initial_position_ms: u64,
        result: Result<ResolvedStream, (String, String)>,
        is_gapless_next: bool,
        is_fade: bool,
    },
    ListArtwork {
        track_id: String,
        info: InfoArtwork,
    },
    Finish(mpsc::Sender<()>),
}

struct ChannelGst {
    playbin: gst::Element,
    eq: Option<gst::Element>,
    rg: Option<gst::Element>,
    fade_vol: Option<gst::Element>,
    has_eq: bool,
    has_rg: bool,
    has_tempo: bool,
    headers: Arc<Mutex<HashMap<String, String>>>,
    /// Synchronized slot for gapless `about-to-finish`: `(queue_index, uri)`.
    gapless_next: Arc<Mutex<Option<(usize, String)>>>,
    /// Index handed to GStreamer in `about-to-finish`; confirmed when `StreamStart` arrives.
    gapless_queued: Arc<Mutex<Option<usize>>>,
}

struct ArmedFilter {
    bin: gst::Bin,
    eq: Option<gst::Element>,
    rg: Option<gst::Element>,
    fade_vol: Option<gst::Element>,
    has_eq: bool,
    has_rg: bool,
    has_tempo: bool,
}

impl ChannelGst {
    fn build_filter(a: &SettingsAudio) -> Result<ArmedFilter> {
        let bin = gst::Bin::new();
        let conv1 = gst::ElementFactory::make("audioconvert")
            .build()
            .map_err(|_| failure("playback", t("Missing audioconvert in GStreamer")))?;
        let fade_vol = gst::ElementFactory::make("volume").build().ok();

        let use_rg = a.replay_gain != "off";
        let use_eq = a.eq_enabled;
        let use_tempo = (a.rate - 1.0).abs() > 0.01;

        let rg = if use_rg {
            gst::ElementFactory::make("rgvolume").build().ok()
        } else {
            None
        };
        let lim = if use_rg {
            gst::ElementFactory::make("rglimiter").build().ok()
        } else {
            None
        };
        let eq = if use_eq {
            gst::ElementFactory::make("equalizer-10bands").build().ok()
        } else {
            None
        };
        let tempo = if use_tempo {
            gst::ElementFactory::make("scaletempo").build().ok()
        } else {
            None
        };

        let mut string: Vec<gst::Element> = vec![conv1];
        if let Some(ref e) = rg {
            string.push(e.clone());
        }
        if let Some(ref e) = lim {
            string.push(e.clone());
        }
        if let Some(ref e) = eq {
            string.push(e.clone());
        }
        if let Some(ref e) = tempo {
            string.push(e.clone());
        }
        if let Some(ref e) = fade_vol {
            string.push(e.clone());
        }
        if use_rg || use_eq || use_tempo {
            if let Ok(conv2) = gst::ElementFactory::make("audioconvert").build() {
                string.push(conv2);
            }
            if let Ok(resamp) = gst::ElementFactory::make("audioresample").build() {
                string.push(resamp);
            }
        }

        let refs: Vec<&gst::Element> = string.iter().collect();
        bin.add_many(&refs)
            .map_err(|_| failure("playback", t("Could not build audio filter")))?;
        gst::Element::link_many(&refs)
            .map_err(|_| failure("playback", t("Could not link audio filter")))?;

        if let Some(pad_in) = string.first().and_then(|e| e.static_pad("sink"))
            && let Ok(gp) = gst::GhostPad::with_target(&pad_in)
        {
            let _ = bin.add_pad(&gp);
        }
        if let Some(pad_out) = string.last().and_then(|e| e.static_pad("src"))
            && let Ok(gp) = gst::GhostPad::with_target(&pad_out)
        {
            let _ = bin.add_pad(&gp);
        }
        Ok(ArmedFilter {
            bin,
            eq,
            rg,
            fade_vol,
            has_eq: use_eq,
            has_rg: use_rg,
            has_tempo: use_tempo,
        })
    }

    fn create(audio: &SettingsAudio) -> Result<Self> {
        gst::init().map_err(|e| {
            failure(
                "playback",
                nakar_language::tr!("Couldn't start GStreamer: {why}", why = e),
            )
        })?;

        let playbin = gst::ElementFactory::make("playbin3")
            .build()
            .or_else(|_| gst::ElementFactory::make("playbin").build())
            .map_err(|_| failure("playback", t("Missing GStreamer playbin plugin")))?;

        // Audio only + software volume (disables video/subtitle decoding).
        playbin.set_property_from_str("flags", "audio+soft-volume");

        let f = Self::build_filter(audio)?;
        playbin.set_property("audio-filter", &f.bin);

        // Configure audio output (always `fakesink` in test environment)
        let sink = create_sink(&audio.output)?;
        playbin.set_property("audio-sink", &sink);

        // Custom HTTP headers (`User-Agent: nakar` or those returned by `yt-dlp`)
        let headers: Arc<Mutex<HashMap<String, String>>> = Arc::new(Mutex::new(HashMap::new()));
        let hdrs_cb = headers.clone();
        playbin.connect("source-setup", false, move |args| {
            if let Some(src) = args.get(1).and_then(|v| v.get::<gst::Element>().ok()) {
                let map = hdrs_cb.lock().ok().map(|g| g.clone()).unwrap_or_default();
                let ua = map
                    .get("User-Agent")
                    .or_else(|| map.get("user-agent"))
                    .map(String::as_str)
                    .unwrap_or("nakar");
                if src.has_property("user-agent") {
                    src.set_property("user-agent", ua);
                }
                if src.has_property("timeout") {
                    src.set_property("timeout", 15u32);
                }
                if src.has_property("extra-headers") && !map.is_empty() {
                    let mut st = gst::Structure::new_empty("extra-headers");
                    for (k, v) in &map {
                        if !k.eq_ignore_ascii_case("user-agent") {
                            st.set(k.as_str(), v.as_str());
                        }
                    }
                    src.set_property("extra-headers", &st);
                }
            }
            None
        });

        // Gapless playback (`about-to-finish`)
        let gapless_next: Arc<Mutex<Option<(usize, String)>>> = Arc::new(Mutex::new(None));
        let gapless_queued: Arc<Mutex<Option<usize>>> = Arc::new(Mutex::new(None));
        let gs_cb = gapless_next.clone();
        let ga_cb = gapless_queued.clone();
        playbin.connect("about-to-finish", false, move |args| {
            let pb = args.first().and_then(|v| v.get::<gst::Element>().ok())?;
            let next = gs_cb.lock().ok().and_then(|mut g| g.take());
            if let Some((idx, uri)) = next {
                pb.set_property("uri", &uri);
                if let Ok(mut g) = ga_cb.lock() {
                    *g = Some(idx);
                }
            }
            None
        });

        let channel = Self {
            playbin,
            eq: f.eq,
            rg: f.rg,
            fade_vol: f.fade_vol,
            has_eq: f.has_eq,
            has_rg: f.has_rg,
            has_tempo: f.has_tempo,
            headers,
            gapless_next,
            gapless_queued,
        };
        channel.apply_settings(audio);
        Ok(channel)
    }

    /// Rebuilds `audio-filter` only when the topology changes (enabling/disabling EQ, ReplayGain, or speed).
    fn needs_rebuild(&self, a: &SettingsAudio) -> bool {
        let q_eq = a.eq_enabled;
        let q_rg = a.replay_gain != "off";
        let q_tempo = (a.rate - 1.0).abs() > 0.01;
        q_eq != self.has_eq || q_rg != self.has_rg || q_tempo != self.has_tempo
    }

    fn rebuild_filter(&mut self, a: &SettingsAudio) {
        if let Ok(f) = Self::build_filter(a) {
            let _ = self.playbin.set_state(gst::State::Ready);
            self.playbin.set_property("audio-filter", &f.bin);
            self.eq = f.eq;
            self.rg = f.rg;
            self.fade_vol = f.fade_vol;
            self.has_eq = f.has_eq;
            self.has_rg = f.has_rg;
            self.has_tempo = f.has_tempo;
            self.apply_settings(a);
        }
    }

    fn apply_settings(&self, a: &SettingsAudio) {
        let vol = if a.muted {
            0.0
        } else {
            a.volume.clamp(0.0, 1.5)
        };
        self.playbin.set_property("volume", vol);
        self.playbin.set_property("mute", a.muted);

        if let Some(ref eq) = self.eq {
            for (i, &db) in a.eq_bands.iter().enumerate() {
                let prop = format!("band{i}");
                let val = if a.eq_enabled {
                    db.clamp(-12.0, 12.0)
                } else {
                    0.0
                };
                eq.set_property(&prop, val);
            }
        }
        if let Some(ref rg) = self.rg {
            match a.replay_gain.as_str() {
                "off" => {
                    rg.set_property("pre-amp", 0.0f64);
                    rg.set_property("fallback-gain", 0.0f64);
                    rg.set_property("album-mode", false);
                }
                "album" => {
                    rg.set_property("album-mode", true);
                    rg.set_property("pre-amp", a.replay_gain_preamp.clamp(-12.0, 12.0));
                }
                _ => {
                    rg.set_property("album-mode", false);
                    rg.set_property("pre-amp", a.replay_gain_preamp.clamp(-12.0, 12.0));
                }
            }
        }
    }

    fn change_output(&self, output: &str) -> Result<()> {
        let sink = create_sink(output)?;
        let _ = self.playbin.set_state(gst::State::Ready);
        self.playbin.set_property("audio-sink", &sink);
        Ok(())
    }

    fn pin_fade(&self, factor: f64) {
        if let Some(ref fv) = self.fade_vol {
            fv.set_property("volume", factor.clamp(0.0, 1.0));
        }
    }

    fn load_and_play(&self, uri: &str, hdrs: &HashMap<String, String>) -> Result<()> {
        if let Ok(mut g) = self.headers.lock() {
            *g = hdrs.clone();
        }
        if let Ok(mut g) = self.gapless_next.lock() {
            *g = None;
        }
        if let Ok(mut g) = self.gapless_queued.lock() {
            *g = None;
        }
        let _ = self.playbin.set_state(gst::State::Ready);
        self.pin_fade(1.0);
        self.playbin.set_property("uri", uri);
        self.playbin
            .set_state(gst::State::Playing)
            .map_err(|_| failure("playback", t("Could not start playback")))?;
        Ok(())
    }

    fn stop(&self) {
        if let Ok(mut g) = self.gapless_next.lock() {
            *g = None;
        }
        if let Ok(mut g) = self.gapless_queued.lock() {
            *g = None;
        }
        let _ = self.playbin.set_state(gst::State::Null);
    }

    fn pos_ms(&self) -> Option<u64> {
        self.playbin
            .query_position::<gst::ClockTime>()
            .map(|t| t.mseconds())
    }

    fn dur_ms(&self) -> Option<u64> {
        self.playbin
            .query_duration::<gst::ClockTime>()
            .map(|t| t.mseconds())
    }

    fn search_ms(&self, pos_ms: u64, rate: f64) -> bool {
        let pos = gst::ClockTime::from_mseconds(pos_ms);
        self.playbin
            .seek(
                rate.clamp(0.5, 2.5),
                gst::SeekFlags::FLUSH | gst::SeekFlags::ACCURATE,
                gst::SeekType::Set,
                pos,
                gst::SeekType::None,
                gst::ClockTime::NONE,
            )
            .is_ok()
    }
}

/// Detects whether we are in a silent environment (tests / no sound server).
pub fn silent_mode() -> bool {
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

fn create_sink(chosen: &str) -> Result<gst::Element> {
    if silent_mode() || chosen == "fakesink" {
        let sink = gst::ElementFactory::make("fakesink")
            .property("sync", true)
            .build()
            .map_err(|_| failure("playback", t("Missing fakesink in GStreamer")))?;
        return Ok(sink);
    }
    if chosen != "auto" && !chosen.is_empty() {
        // Try to find a specific device in GstDeviceMonitor
        let mon = gst::DeviceMonitor::new();
        mon.add_filter(Some("Audio/Sink"), None);
        if mon.start().is_ok() {
            for dev in mon.devices() {
                let id = id_device(&dev);
                if (id == chosen || dev.display_name().as_str() == chosen)
                    && let Ok(el) = dev.create_element(None)
                {
                    mon.stop();
                    return Ok(el);
                }
            }
            mon.stop();
        }
        if let Ok(el) = gst::ElementFactory::make("pipewiresink")
            .property("target-object", chosen)
            .build()
        {
            return Ok(el);
        }
        if let Ok(el) = gst::ElementFactory::make("pulsesink")
            .property("device", chosen)
            .build()
        {
            return Ok(el);
        }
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
        .map_err(|_| failure("playback", t("No audio output found")))
}

fn id_device(dev: &gst::Device) -> String {
    if let Some(props) = dev.properties() {
        for key in ["node.name", "object.serial", "device.name"] {
            if let Ok(s) = props.get::<String>(key)
                && !s.is_empty()
            {
                return s;
            }
            if let Ok(n) = props.get::<u32>(key) {
                return n.to_string();
            }
        }
    }
    dev.display_name().to_string()
}

/// Lists available audio outputs without waking PipeWire/PulseAudio in tests.
pub fn list_outputs() -> Vec<OutputDevice> {
    let mut outputs = vec![OutputDevice {
        id: "auto".to_string(),
        name: t("System default output").to_string(),
        default: true,
    }];
    if silent_mode() {
        outputs.push(OutputDevice {
            id: "fakesink".to_string(),
            name: t("Silent output (tests)").to_string(),
            default: false,
        });
        return outputs;
    }
    if gst::init().is_ok() {
        let mon = gst::DeviceMonitor::new();
        mon.add_filter(Some("Audio/Sink"), None);
        if mon.start().is_ok() {
            for dev in mon.devices() {
                let id = id_device(&dev);
                let name = dev.display_name().to_string();
                if !outputs.iter().any(|s| s.id == id) {
                    outputs.push(OutputDevice {
                        id,
                        name,
                        default: false,
                    });
                }
            }
            mon.stop();
        }
    }
    outputs
}

struct OngoingFade {
    start_at: Instant,
    duration: Duration,
    next_idx: usize,
    track_next: Track,
}

/// Thread-safe handle to the playback engine.
#[derive(Clone)]
pub struct EngineAudio {
    tx: mpsc::Sender<Cmd>,
    playing: Arc<AtomicBool>,
}

impl EngineAudio {
    pub fn start(
        bib: Arc<OwnLibrary>,
        sources: Arc<SourcesRegistry>,
        net: Arc<NetworkManager>,
        on_event: impl Fn(EngineEvent) + Send + 'static,
    ) -> Result<Self> {
        let (tx, rx) = mpsc::channel::<Cmd>();
        let playing = Arc::new(AtomicBool::new(false));
        let tx_thread = tx.clone();
        let rep_thread = playing.clone();

        let (tx_ready, rx_ready) = mpsc::channel::<Result<()>>();
        thread::spawn(move || {
            let mut core = match CoreAudio::new(bib, sources, net, tx_thread, rep_thread, on_event)
            {
                Ok(c) => {
                    let _ = tx_ready.send(Ok(()));
                    c
                }
                Err(e) => {
                    let _ = tx_ready.send(Err(e));
                    return;
                }
            };
            core.cycle(rx);
        });
        rx_ready
            .recv()
            .map_err(|_| failure("playback", t("Audio thread failed to start")))??;

        Ok(Self { tx, playing })
    }

    pub fn is_playing(&self) -> bool {
        self.playing.load(Ordering::Relaxed)
    }

    fn request<T>(&self, build: impl FnOnce(mpsc::Sender<T>) -> Cmd) -> Result<T> {
        let (tx, rx) = mpsc::channel();
        self.tx
            .send(build(tx))
            .map_err(|_| failure("playback", t("Audio engine stopped")))?;
        rx.recv()
            .map_err(|_| failure("playback", t("Audio engine did not respond")))
    }

    pub fn state(&self) -> Result<PlaybackState> {
        self.request(Cmd::ObtainState)
    }

    /// Have the engine report its current state again, in order with other notifications.
    pub fn notify_state(&self) {
        let _ = self.tx.send(Cmd::NotifyState);
    }

    pub fn queue(&self) -> Result<QueueState> {
        self.request(Cmd::ObtainQueue)
    }

    pub fn play_track(
        &self,
        track: Track,
        source_name: String,
        source_id: String,
    ) -> Result<PlaybackState> {
        self.request(|resp| Cmd::PlayTrack {
            track,
            source_name,
            source_id,
            resp,
        })?
    }

    pub fn play_list(
        &self,
        items: Vec<Track>,
        start: usize,
        source_name: String,
        source_id: String,
        shuffle: Option<bool>,
    ) -> Result<PlaybackState> {
        self.request(|resp| Cmd::PlayList {
            items,
            start,
            source_name,
            source_id,
            shuffle,
            resp,
        })?
    }

    pub fn play_index(&self, index: usize) -> Result<PlaybackState> {
        self.request(|resp| Cmd::PlayIndex { index, resp })?
    }

    pub fn pause(&self) -> Result<PlaybackState> {
        self.request(Cmd::Pause)?
    }

    pub fn resume(&self) -> Result<PlaybackState> {
        self.request(Cmd::Resume)?
    }

    pub fn toggle(&self) -> Result<PlaybackState> {
        self.request(Cmd::Toggle)?
    }

    pub fn stop(&self) -> Result<PlaybackState> {
        self.request(Cmd::Stop)?
    }

    pub fn next(&self) -> Result<PlaybackState> {
        self.request(Cmd::Next)?
    }

    pub fn previous(&self) -> Result<PlaybackState> {
        self.request(Cmd::Previous)?
    }

    pub fn skip(&self, pos_ms: u64) -> Result<PlaybackState> {
        self.request(|resp| Cmd::Skip { pos_ms, resp })?
    }

    pub fn skip_relative(&self, delta_ms: i64) -> Result<PlaybackState> {
        self.request(|resp| Cmd::SkipRelative { delta_ms, resp })?
    }

    pub fn set_volume(&self, vol: f64) -> Result<PlaybackState> {
        self.request(|resp| Cmd::SetVolume { vol, resp })?
    }

    pub fn set_mute(&self, muted: bool) -> Result<PlaybackState> {
        self.request(|resp| Cmd::SetMute { muted, resp })?
    }

    pub fn set_shuffle(&self, shuffle: bool) -> Result<PlaybackState> {
        self.request(|resp| Cmd::SetShuffle { shuffle, resp })?
    }

    pub fn set_repeat(&self, repeat: String) -> Result<PlaybackState> {
        self.request(|resp| Cmd::SetRepeat { repeat, resp })?
    }

    pub fn set_speed(&self, rate: f64) -> Result<PlaybackState> {
        self.request(|resp| Cmd::SetSpeed { rate, resp })?
    }

    pub fn set_equalizer(
        &self,
        enabled: bool,
        preset: String,
        bands: [f64; 10],
    ) -> Result<SettingsAudio> {
        self.request(|resp| Cmd::SetEqualizer {
            enabled,
            preset,
            bands,
            resp,
        })?
    }

    pub fn put_replaygain(&self, mode: String, preamp: f64) -> Result<SettingsAudio> {
        self.request(|resp| Cmd::SetReplayGain { mode, preamp, resp })?
    }

    pub fn set_fade(&self, ms: u32) -> Result<SettingsAudio> {
        self.request(|resp| Cmd::SetFade { ms, resp })?
    }

    pub fn set_output(&self, output: String) -> Result<SettingsAudio> {
        self.request(|resp| Cmd::SetOutput { output, resp })?
    }

    pub fn queue_add(&self, items: Vec<Track>, next: bool) -> Result<QueueState> {
        self.request(|resp| Cmd::QueueAdd { items, next, resp })?
    }

    pub fn queue_remove(&self, index: usize) -> Result<QueueState> {
        self.request(|resp| Cmd::QueueRemove { index, resp })?
    }

    pub fn queue_relocate(&self, from: usize, to: usize) -> Result<QueueState> {
        self.request(|resp| Cmd::QueueRelocate { from, to, resp })?
    }

    pub fn queue_clean(&self) -> Result<QueueState> {
        self.request(Cmd::QueueClean)?
    }

    pub fn refresh_favorites(&self) {
        let _ = self.tx.send(Cmd::RefreshFavorites);
    }

    pub fn finish(&self) {
        let (tx, rx) = mpsc::channel();
        if self.tx.send(Cmd::Finish(tx)).is_ok() {
            let _ = rx.recv_timeout(Duration::from_secs(2));
        }
    }
}

struct CoreAudio {
    bib: Arc<OwnLibrary>,
    sources: Arc<SourcesRegistry>,
    net: Arc<NetworkManager>,
    tx_self: mpsc::Sender<Cmd>,
    playing_flag: Arc<AtomicBool>,
    on_event: Box<dyn Fn(EngineEvent) + Send>,

    channel: ChannelGst,
    helper: Option<ChannelGst>,
    fade: Option<OngoingFade>,
    fade_request_gen: u64,

    queue: QueueState,
    audio: SettingsAudio,
    status: String, // stopped | loading | playing | paused | error
    pos_ms: u64,
    dur_ms: u64,
    buffered_ms: u64,
    seekable: bool,
    live: bool,
    live_title: String,
    cover_local: String,
    cover_colors: Vec<String>,
    last_error: Option<String>,
    generation: u64,
    loaded_in_gst: bool,
    pending_seek_ms: Option<u64>,
    retries: u8,
    last_tick_pos: Instant,
    last_saved_progress: Instant,
    gapless_prepared_for: Option<usize>,
    track_registered_in_hist: Option<String>,
}

impl CoreAudio {
    fn new(
        bib: Arc<OwnLibrary>,
        sources: Arc<SourcesRegistry>,
        net: Arc<NetworkManager>,
        tx_self: mpsc::Sender<Cmd>,
        playing_flag: Arc<AtomicBool>,
        on_event: impl Fn(EngineEvent) + Send + 'static,
    ) -> Result<Self> {
        let audio = bib.settings_audio();
        let mut queue = bib.queue();
        if queue.current.is_some_and(|i| i >= queue.items.len()) {
            queue.current = (!queue.items.is_empty()).then_some(0);
        }
        if queue.shuffle && queue.order.len() != queue.items.len() {
            rebuild_order(&mut queue);
        }

        let channel = ChannelGst::create(&audio)?;

        // The persistent queue returns exactly where it was, ALWAYS paused (never autoplays).
        let (status, pos_ms, dur_ms, live) =
            if let Some(p) = queue.current.and_then(|i| queue.items.get(i)) {
                ("paused".to_string(), queue.saved_pos_ms, p.dur, p.live)
            } else {
                ("stopped".to_string(), 0, 0, false)
            };

        let core = Self {
            bib,
            sources,
            net,
            tx_self,
            playing_flag,
            on_event: Box::new(on_event),
            channel,
            helper: None,
            fade: None,
            fade_request_gen: 0,
            queue,
            audio,
            status,
            pos_ms,
            dur_ms,
            buffered_ms: 0,
            seekable: !live,
            live,
            live_title: String::new(),
            cover_local: String::new(),
            cover_colors: Vec::new(),
            last_error: None,
            generation: 0,
            loaded_in_gst: false,
            pending_seek_ms: None,
            retries: 0,
            last_tick_pos: Instant::now(),
            last_saved_progress: Instant::now(),
            gapless_prepared_for: None,
            track_registered_in_hist: None,
        };
        if let Some(p) = core.current_track().cloned() {
            core.request_artwork(p);
        }
        Ok(core)
    }

    fn current_track(&self) -> Option<&Track> {
        self.queue.current.and_then(|i| self.queue.items.get(i))
    }

    fn next_index(&self, manual: bool) -> Option<usize> {
        let len = self.queue.items.len();
        let cur = self.queue.current?;
        if len == 0 {
            return None;
        }
        if !manual && self.queue.repeat == "one" {
            return Some(cur);
        }
        if self.queue.shuffle && self.queue.order.len() == len {
            let pos = self.queue.order.iter().position(|&i| i == cur)?;
            if pos + 1 < len {
                Some(self.queue.order[pos + 1])
            } else if self.queue.repeat == "all" {
                self.queue.order.first().copied()
            } else {
                None
            }
        } else if cur + 1 < len {
            Some(cur + 1)
        } else if self.queue.repeat == "all" {
            Some(0)
        } else {
            None
        }
    }

    fn previous_index(&self) -> Option<usize> {
        let len = self.queue.items.len();
        let cur = self.queue.current?;
        if len == 0 {
            return None;
        }
        if self.queue.shuffle && self.queue.order.len() == len {
            let pos = self.queue.order.iter().position(|&i| i == cur)?;
            if pos > 0 {
                Some(self.queue.order[pos - 1])
            } else if self.queue.repeat == "all" {
                self.queue.order.last().copied()
            } else {
                None
            }
        } else if cur > 0 {
            Some(cur - 1)
        } else if self.queue.repeat == "all" {
            Some(len - 1)
        } else {
            None
        }
    }

    fn snapshot(&self) -> PlaybackState {
        let cur = self.current_track().cloned();
        let liked = cur.as_ref().is_some_and(|p| self.bib.likes_it(&p.id));
        PlaybackState {
            status: self.status.clone(),
            current: cur,
            current_index: self.queue.current,
            pos_ms: self.pos_ms,
            dur_ms: self.dur_ms,
            buffered_ms: self.buffered_ms,
            seekable: self.seekable,
            live: self.live,
            live_title: self.live_title.clone(),
            cover_local: self.cover_local.clone(),
            cover_colors: self.cover_colors.clone(),
            liked,
            shuffle: self.queue.shuffle,
            repeat: self.queue.repeat.clone(),
            can_next: self.next_index(true).is_some(),
            can_prev: self.previous_index().is_some() || self.pos_ms > 3000,
            source_name: self.queue.source_name.clone(),
            source_id: self.queue.source_id.clone(),
            audio: self.audio.clone(),
            offline: self.net.is_offline(),
            last_error: self.last_error.clone(),
            queue_len: self.queue.items.len(),
        }
    }

    fn emit_state(&self) {
        self.playing_flag.store(
            self.status == "playing" || self.status == "loading",
            Ordering::Relaxed,
        );
        (self.on_event)(EngineEvent::State(Box::new(self.snapshot())));
    }

    fn emit_queue(&mut self) {
        self.queue.saved_pos_ms = self.pos_ms;
        self.bib.save_queue(self.queue.clone());
        (self.on_event)(EngineEvent::Queue(self.queue.clone()));
    }

    fn emit_notice(&self, level: &str, code: &str, source: &str, text: impl Into<String>) {
        (self.on_event)(EngineEvent::Notice {
            level: level.to_string(),
            code: code.to_string(),
            source: source.to_string(),
            text: text.into(),
        });
    }

    fn save_progress_if_podcast(&mut self, completed: Option<bool>) {
        if let Some(p) = self.current_track()
            && p.kind == "episode"
            && !p.podcast_id.is_empty()
        {
            self.bib.save_episode_progress(
                &p.podcast_id,
                &p.id,
                self.pos_ms,
                self.dur_ms.max(p.dur),
                completed,
            );
            (self.on_event)(EngineEvent::Library("podcasts".to_string()));
        }
    }

    fn request_artwork(&self, track: Track) {
        if track.cover.is_empty() {
            return;
        }
        let net = self.net.clone();
        let tx = self.tx_self.clone();
        let id = track.id.clone();
        let cover = track.cover.clone();
        thread::spawn(move || {
            let info = net.obtain_artwork(&cover);
            let _ = tx.send(Cmd::ListArtwork { track_id: id, info });
        });
    }

    /// Starts playback at queue index `idx`.
    fn start_index(
        &mut self,
        idx: usize,
        position_override: Option<u64>,
        force_refresh: bool,
        save_prior: bool,
    ) -> Result<()> {
        if idx >= self.queue.items.len() {
            return Err(failure("input", t("Queue index out of range")));
        }
        if save_prior {
            self.save_progress_if_podcast(None);
        }
        if let Some(aux) = self.helper.as_ref() {
            aux.stop();
        }
        self.fade = None;
        self.queue.current = Some(idx);
        let track = self.queue.items[idx].clone();

        // Initial position: explicit, or "resume where I left off" for podcasts
        let pos_ini = if let Some(pos) = position_override {
            pos
        } else if track.kind == "episode" {
            self.bib
                .episode_progress(&track.id)
                .filter(|pr| !pr.completed && pr.pos_ms >= 1000)
                .map_or(0, |pr| pr.pos_ms)
        } else {
            0
        };

        self.generation = self.generation.wrapping_add(1);
        let gen_id = self.generation;
        self.status = "loading".to_string();
        self.pos_ms = pos_ini;
        self.dur_ms = track.dur;
        self.buffered_ms = 0;
        self.live = track.live;
        self.seekable = !track.live;
        self.live_title.clear();
        self.cover_local.clear();
        self.cover_colors.clear();
        self.last_error = None;
        self.loaded_in_gst = false;
        self.gapless_prepared_for = None;
        self.track_registered_in_hist = None;
        if !force_refresh {
            self.retries = 0;
        }

        // Stop the previous track immediately so skipping feels instant.
        self.channel.stop();
        self.request_artwork(track.clone());
        self.emit_queue();
        self.emit_state();

        // If local (file already on disk), start synchronously (< 20 ms).
        if track.source == "local" {
            match self.sources.resolve_stream(&track, false, None) {
                Ok(flow) => {
                    self.apply_stream_in_channel(gen_id, &track, pos_ini, flow);
                }
                Err(e) => {
                    let ef = crate::sources::error_de_anyhow(&track.source, &e);
                    self.handle_stream_error(&track, &ef.code, &ef.error);
                }
            }
            return Ok(());
        }

        // Network sources: resolve in the background so the audio thread is never blocked.
        let sources = self.sources.clone();
        let tx = self.tx_self.clone();
        let track_bg = track.clone();
        thread::spawn(move || {
            let res = sources
                .resolve_stream(&track_bg, force_refresh, None)
                .map_err(|e| {
                    let ef = crate::sources::error_de_anyhow(&track_bg.source, &e);
                    (ef.code, ef.error)
                });
            let _ = tx.send(Cmd::StreamReady {
                generation: gen_id,
                track: track_bg,
                initial_position_ms: pos_ini,
                result: res,
                is_gapless_next: false,
                is_fade: false,
            });
        });

        Ok(())
    }

    fn apply_stream_in_channel(
        &mut self,
        gen_id: u64,
        track: &Track,
        pos_ini: u64,
        flow: ResolvedStream,
    ) {
        if gen_id != self.generation {
            return;
        }
        if let Some(d) = flow.dur_ms
            && d > 0
        {
            self.dur_ms = d;
        }
        self.live = flow.live;
        self.seekable = !flow.live;
        match self.channel.load_and_play(&flow.uri, &flow.headers) {
            Ok(()) => {
                self.loaded_in_gst = true;
                self.status = "playing".to_string();
                self.pending_seek_ms = (pos_ini > 0 && !flow.live).then_some(pos_ini);
                self.last_tick_pos = Instant::now();
                self.emit_state();
                self.register_current_history();
                self.prepare_next_in_background();
            }
            Err(e) => {
                self.handle_stream_error(track, "playback", &e.to_string());
            }
        }
    }

    fn register_current_history(&mut self) {
        if let Some(p) = self.current_track().cloned()
            && self.track_registered_in_hist.as_deref() != Some(p.id.as_str())
        {
            self.track_registered_in_hist = Some(p.id.clone());
            self.bib.register_playback(&p, 0);
            (self.on_event)(EngineEvent::Library("history".to_string()));
        }
    }

    /// Pre-resolves the next song in the queue so skipping or gapless takes < 150 ms.
    fn prepare_next_in_background(&mut self) {
        let Some(sig_idx) = self.next_index(false) else {
            return;
        };
        if self.gapless_prepared_for == Some(sig_idx) {
            return;
        }
        let Some(sig) = self.queue.items.get(sig_idx).cloned() else {
            return;
        };
        self.gapless_prepared_for = Some(sig_idx);
        let gen_id = self.generation;
        let use_gapless = self.audio.crossfade_ms == 0 && !self.live && !sig.live;

        if sig.source == "local" {
            if use_gapless
                && let Ok(flow) = self.sources.resolve_stream(&sig, false, None)
                && let Ok(mut g) = self.channel.gapless_next.lock()
            {
                *g = Some((sig_idx, flow.uri));
            }
            return;
        }
        // Pre-resolve in the background (populates the `LineSource` cache and arms gapless)
        let sources = self.sources.clone();
        let tx = self.tx_self.clone();
        thread::spawn(move || {
            let res = sources.resolve_stream(&sig, false, None).map_err(|e| {
                let ef = crate::sources::error_de_anyhow(&sig.source, &e);
                (ef.code, ef.error)
            });
            if use_gapless {
                let _ = tx.send(Cmd::StreamReady {
                    generation: gen_id,
                    track: sig,
                    initial_position_ms: 0,
                    result: res,
                    is_gapless_next: true,
                    is_fade: false,
                });
            }
        });
    }

    fn handle_stream_error(&mut self, track: &Track, code: &str, msg: &str) {
        // Auto-recovery for network sources on drops or expired links.
        let recoverable = track.source != "local"
            && matches!(code, "expired" | "offline" | "playback" | "source")
            && self.retries < MAX_RETRIES
            && !self.net.is_offline();

        if recoverable {
            self.retries += 1;
            let delay_ms = 400u64 * (1u64 << (self.retries - 1));
            self.emit_notice(
                "warn",
                code,
                &track.source,
                nakar_language::tr!(
                    "Reconnecting to “{name}” (attempt {n} of {all})…",
                    name = track.title,
                    n = self.retries,
                    all = MAX_RETRIES
                ),
            );
            if track.source == "line" {
                self.sources.line.invalidate_stream(&track.id);
            }
            let pos_recover = if track.live { 0 } else { self.pos_ms };
            let gen_id = self.generation;
            let sources = self.sources.clone();
            let tx = self.tx_self.clone();
            let track_bg = track.clone();
            thread::spawn(move || {
                thread::sleep(Duration::from_millis(delay_ms));
                let res = sources.resolve_stream(&track_bg, true, None).map_err(|e| {
                    let ef = crate::sources::error_de_anyhow(&track_bg.source, &e);
                    (ef.code, ef.error)
                });
                let _ = tx.send(Cmd::StreamReady {
                    generation: gen_id,
                    track: track_bg,
                    initial_position_ms: pos_recover,
                    result: res,
                    is_gapless_next: false,
                    is_fade: false,
                });
            });
            return;
        }

        self.channel.stop();
        self.loaded_in_gst = false;
        self.status = "error".to_string();
        self.last_error = Some(msg.to_string());
        self.emit_notice("error", code, &track.source, msg);
        self.emit_state();
    }

    fn start_fade_if_due(&mut self) {
        if self.audio.crossfade_ms == 0
            || self.fade.is_some()
            || self.fade_request_gen == self.generation
            || self.status != "playing"
            || self.live
            || self.dur_ms < (self.audio.crossfade_ms as u64 + 1000)
        {
            return;
        }
        let remains = self.dur_ms.saturating_sub(self.pos_ms);
        if remains > self.audio.crossfade_ms as u64 {
            return;
        }
        let Some(sig_idx) = self.next_index(false) else {
            return;
        };
        let Some(sig) = self.queue.items.get(sig_idx).cloned() else {
            return;
        };
        if sig.live {
            return;
        }
        self.fade_request_gen = self.generation;
        let gen_id = self.generation;
        let sources = self.sources.clone();
        let tx = self.tx_self.clone();
        thread::spawn(move || {
            let res = sources.resolve_stream(&sig, false, None).map_err(|e| {
                let ef = crate::sources::error_de_anyhow(&sig.source, &e);
                (ef.code, ef.error)
            });
            let _ = tx.send(Cmd::StreamReady {
                generation: gen_id,
                track: sig,
                initial_position_ms: 0,
                result: res,
                is_gapless_next: false,
                is_fade: true,
            });
        });
    }

    fn advance_fade(&mut self) {
        let Some(ref f) = self.fade else { return };
        let t = (f.start_at.elapsed().as_secs_f64() / f.duration.as_secs_f64().max(0.05))
            .clamp(0.0, 1.0);
        self.channel.pin_fade(1.0 - t);
        if let Some(ref aux) = self.helper {
            aux.pin_fade(t);
        }
        if t >= 1.0 {
            let end = self.fade.take().unwrap();
            self.channel.stop();
            if let Some(aux) = self.helper.take() {
                let old = std::mem::replace(&mut self.channel, aux);
                self.helper = Some(old);
            }
            self.channel.pin_fade(1.0);
            self.queue.current = Some(end.next_idx);
            self.generation = self.generation.wrapping_add(1);
            self.pos_ms = self.channel.pos_ms().unwrap_or(0);
            self.dur_ms = self.channel.dur_ms().unwrap_or(end.track_next.dur);
            self.live = end.track_next.live;
            self.seekable = !self.live;
            self.live_title.clear();
            self.cover_local.clear();
            self.cover_colors.clear();
            self.gapless_prepared_for = None;
            self.track_registered_in_hist = None;
            self.request_artwork(end.track_next);
            self.register_current_history();
            self.emit_queue();
            self.emit_state();
            self.prepare_next_in_background();
        }
    }

    fn serve_bus(&mut self) {
        let Some(bus) = self.channel.playbin.bus() else {
            return;
        };
        while let Some(msg) = bus.pop() {
            match msg.view() {
                gst::MessageView::StreamStart(_) => {
                    // Confirm gapless transition right when GStreamer starts playing the new stream.
                    let transition = self
                        .channel
                        .gapless_queued
                        .lock()
                        .ok()
                        .and_then(|mut g| g.take());
                    if let Some(fresh_idx) = transition
                        && fresh_idx < self.queue.items.len()
                    {
                        self.save_progress_if_podcast(Some(true));
                        self.queue.current = Some(fresh_idx);
                        self.generation = self.generation.wrapping_add(1);
                        let p = self.queue.items[fresh_idx].clone();
                        self.pos_ms = 0;
                        self.dur_ms = p.dur;
                        self.live = p.live;
                        self.seekable = !p.live;
                        self.live_title.clear();
                        self.cover_local.clear();
                        self.cover_colors.clear();
                        self.gapless_prepared_for = None;
                        self.track_registered_in_hist = None;
                        self.request_artwork(p);
                        self.register_current_history();
                        self.emit_queue();
                        self.emit_state();
                        self.prepare_next_in_background();
                    }
                }
                gst::MessageView::AsyncDone(_) => {
                    if let Some(d) = self.channel.dur_ms()
                        && d > 0
                    {
                        self.dur_ms = d;
                    }
                    if let Some(pos) = self.pending_seek_ms.take() {
                        let _ = self.channel.search_ms(pos, self.audio.rate);
                        self.pos_ms = pos;
                    } else if (self.audio.rate - 1.0).abs() > 0.01 && !self.live {
                        let p = self.channel.pos_ms().unwrap_or(self.pos_ms);
                        let _ = self.channel.search_ms(p, self.audio.rate);
                    }
                    self.emit_state();
                }
                gst::MessageView::DurationChanged(_) => {
                    if let Some(d) = self.channel.dur_ms()
                        && d > 0
                    {
                        self.dur_ms = d;
                        self.emit_state();
                    }
                }
                gst::MessageView::Tag(tag_msg) => {
                    if self.live {
                        let tags = tag_msg.tags();
                        if let Some(t) = tags.get::<gst::tags::Title>() {
                            let fresh = t.get().trim().to_string();
                            if !fresh.is_empty() && fresh != self.live_title {
                                self.live_title = fresh;
                                self.emit_state();
                            }
                        }
                    }
                }
                gst::MessageView::Buffering(b) => {
                    let pct = b.percent();
                    if self.dur_ms > 0 {
                        self.buffered_ms = (self.dur_ms as f64 * (f64::from(pct) / 100.0)) as u64;
                    }
                }
                gst::MessageView::Eos(_) => {
                    // If a network stream cut off prematurely, try to recover.
                    if let Some(p) = self.current_track().cloned()
                        && p.source != "local"
                        && (p.live || (self.dur_ms > 15_000 && self.pos_ms + 8_000 < self.dur_ms))
                        && self.retries < MAX_RETRIES
                    {
                        self.handle_stream_error(&p, "expired", t("Audio stream interrupted"));
                        continue;
                    }
                    self.save_progress_if_podcast(Some(true));
                    if let Some(sig) = self.next_index(false) {
                        let _ = self.start_index(sig, Some(0), false, false);
                    } else {
                        self.channel.stop();
                        self.loaded_in_gst = false;
                        self.status = "stopped".to_string();
                        self.pos_ms = 0;
                        self.emit_queue();
                        self.emit_state();
                    }
                }
                gst::MessageView::Error(e) => {
                    let debug = e.debug().map(|s| s.to_string()).unwrap_or_default();
                    let err_s = e.error().to_string();
                    let low = format!("{err_s} {debug}").to_ascii_lowercase();
                    let code =
                        if low.contains("403") || low.contains("410") || low.contains("expired") {
                            "expired"
                        } else if low.contains("could not resolve") // untranslated
                            || low.contains("connection")
                            || low.contains("timeout")
                            || low.contains("network")
                        {
                            "offline"
                        } else {
                            "playback"
                        };
                    if let Some(p) = self.current_track().cloned() {
                        let text = match code {
                            "expired" => t("Stream link expired during playback").to_string(),
                            "offline" => t("Connection lost during playback").to_string(),
                            _ => tr!("Could not play \"{title}\"", title = p.title),
                        };
                        self.handle_stream_error(&p, code, &text);
                    }
                }
                _ => {}
            }
        }
    }

    fn serve_cmd(&mut self, cmd: Cmd) -> bool {
        match cmd {
            Cmd::PlayTrack {
                track,
                source_name,
                source_id,
                resp,
            } => {
                self.save_progress_if_podcast(None);
                self.queue.items = vec![track];
                self.queue.current = Some(0);
                self.queue.source_name = source_name;
                self.queue.source_id = source_id;
                rebuild_order(&mut self.queue);
                let r = self
                    .start_index(0, None, false, false)
                    .map(|()| self.snapshot());
                let _ = resp.send(r);
            }
            Cmd::PlayList {
                items,
                start,
                source_name,
                source_id,
                shuffle,
                resp,
            } => {
                if items.is_empty() {
                    let _ = resp.send(Err(failure("input", t("No songs to play"))));
                    return true;
                }
                self.save_progress_if_podcast(None);
                if let Some(sh) = shuffle {
                    self.queue.shuffle = sh;
                }
                let start_at = start.min(items.len() - 1);
                self.queue.items = items;
                self.queue.current = Some(start_at);
                self.queue.source_name = source_name;
                self.queue.source_id = source_id;
                rebuild_order(&mut self.queue);
                let idx_real = if self.queue.shuffle && start == 0 {
                    self.queue.order.first().copied().unwrap_or(0)
                } else {
                    start_at
                };
                let r = self
                    .start_index(idx_real, None, false, false)
                    .map(|()| self.snapshot());
                let _ = resp.send(r);
            }
            Cmd::PlayIndex { index, resp } => {
                let r = self
                    .start_index(index, None, false, true)
                    .map(|()| self.snapshot());
                let _ = resp.send(r);
            }
            Cmd::Pause(resp) => {
                if self.status == "playing" {
                    if let Some(p) = self.channel.pos_ms() {
                        self.pos_ms = p;
                    }
                    let _ = self.channel.playbin.set_state(gst::State::Paused);
                    if let Some(ref aux) = self.helper {
                        let _ = aux.playbin.set_state(gst::State::Paused);
                    }
                    self.status = "paused".to_string();
                    self.save_progress_if_podcast(None);
                    self.emit_queue();
                    self.emit_state();
                }
                let _ = resp.send(Ok(self.snapshot()));
            }
            Cmd::Resume(resp) => {
                let r = self.action_resume().map(|()| self.snapshot());
                let _ = resp.send(r);
            }
            Cmd::Toggle(resp) => {
                let r = if self.status == "playing" {
                    if let Some(p) = self.channel.pos_ms() {
                        self.pos_ms = p;
                    }
                    let _ = self.channel.playbin.set_state(gst::State::Paused);
                    self.status = "paused".to_string();
                    self.save_progress_if_podcast(None);
                    self.emit_queue();
                    self.emit_state();
                    Ok(self.snapshot())
                } else {
                    self.action_resume().map(|()| self.snapshot())
                };
                let _ = resp.send(r);
            }
            Cmd::Stop(resp) => {
                self.save_progress_if_podcast(None);
                self.channel.stop();
                if let Some(ref aux) = self.helper {
                    aux.stop();
                }
                self.fade = None;
                self.loaded_in_gst = false;
                self.status = "stopped".to_string();
                self.pos_ms = 0;
                self.emit_queue();
                self.emit_state();
                let _ = resp.send(Ok(self.snapshot()));
            }
            Cmd::Next(resp) => {
                let r = if let Some(sig) = self.next_index(true) {
                    self.start_index(sig, Some(0), false, true)
                        .map(|()| self.snapshot())
                } else {
                    Ok(self.snapshot())
                };
                let _ = resp.send(r);
            }
            Cmd::Previous(resp) => {
                let r = if self.pos_ms > 3000 && self.seekable && self.loaded_in_gst {
                    let _ = self.channel.search_ms(0, self.audio.rate);
                    self.pos_ms = 0;
                    self.emit_state();
                    Ok(self.snapshot())
                } else if let Some(ant) = self.previous_index() {
                    self.start_index(ant, Some(0), false, true)
                        .map(|()| self.snapshot())
                } else if let Some(cur) = self.queue.current {
                    self.start_index(cur, Some(0), false, true)
                        .map(|()| self.snapshot())
                } else {
                    Ok(self.snapshot())
                };
                let _ = resp.send(r);
            }
            Cmd::Skip { pos_ms, resp } => {
                if self.seekable {
                    let target = if self.dur_ms > 0 {
                        pos_ms.min(self.dur_ms)
                    } else {
                        pos_ms
                    };
                    self.pos_ms = target;
                    if self.loaded_in_gst {
                        let _ = self.channel.search_ms(target, self.audio.rate);
                    }
                    self.save_progress_if_podcast(None);
                    self.queue.saved_pos_ms = target;
                    self.bib.save_queue(self.queue.clone());
                    self.emit_state();
                }
                let _ = resp.send(Ok(self.snapshot()));
            }
            Cmd::SkipRelative { delta_ms, resp } => {
                if self.seekable {
                    let current = self.channel.pos_ms().unwrap_or(self.pos_ms) as i64;
                    let mut target = (current + delta_ms).max(0) as u64;
                    if self.dur_ms > 0 {
                        target = target.min(self.dur_ms);
                    }
                    self.pos_ms = target;
                    if self.loaded_in_gst {
                        let _ = self.channel.search_ms(target, self.audio.rate);
                    }
                    self.emit_state();
                }
                let _ = resp.send(Ok(self.snapshot()));
            }
            Cmd::SetVolume { vol, resp } => {
                self.audio.volume = vol.clamp(0.0, 1.0);
                if self.audio.volume > 0.0 {
                    self.audio.muted = false;
                }
                self.channel.apply_settings(&self.audio);
                if let Some(ref aux) = self.helper {
                    aux.apply_settings(&self.audio);
                }
                self.bib.save_settings_audio(self.audio.clone());
                self.emit_state();
                let _ = resp.send(Ok(self.snapshot()));
            }
            Cmd::SetMute { muted, resp } => {
                self.audio.muted = muted;
                self.channel.apply_settings(&self.audio);
                if let Some(ref aux) = self.helper {
                    aux.apply_settings(&self.audio);
                }
                self.bib.save_settings_audio(self.audio.clone());
                self.emit_state();
                let _ = resp.send(Ok(self.snapshot()));
            }
            Cmd::SetShuffle { shuffle, resp } => {
                self.queue.shuffle = shuffle;
                rebuild_order(&mut self.queue);
                self.gapless_prepared_for = None;
                self.emit_queue();
                self.emit_state();
                if self.status == "playing" {
                    self.prepare_next_in_background();
                }
                let _ = resp.send(Ok(self.snapshot()));
            }
            Cmd::SetRepeat { repeat, resp } => {
                self.queue.repeat = match repeat.as_str() {
                    "one" | "all" | "off" => repeat,
                    _ => "off".to_string(),
                };
                self.gapless_prepared_for = None;
                self.emit_queue();
                self.emit_state();
                if self.status == "playing" {
                    self.prepare_next_in_background();
                }
                let _ = resp.send(Ok(self.snapshot()));
            }
            Cmd::SetSpeed { rate, resp } => {
                let sounded = self.status == "playing";
                let pos = self.channel.pos_ms().unwrap_or(self.pos_ms);
                self.audio.rate = rate.clamp(0.5, 2.5);
                self.bib.save_settings_audio(self.audio.clone());
                if self.channel.needs_rebuild(&self.audio) {
                    self.channel.rebuild_filter(&self.audio);
                    if let Some(ref mut aux) = self.helper {
                        aux.rebuild_filter(&self.audio);
                    }
                    if sounded && let Some(idx) = self.queue.current {
                        let _ = self.start_index(idx, Some(pos), false, false);
                    } else {
                        self.emit_state();
                    }
                } else {
                    if self.loaded_in_gst && !self.live {
                        let _ = self.channel.search_ms(pos, self.audio.rate);
                    }
                    self.emit_state();
                }
                let _ = resp.send(Ok(self.snapshot()));
            }
            Cmd::SetEqualizer {
                enabled,
                preset,
                bands,
                resp,
            } => {
                let sounded = self.status == "playing";
                let pos = self.channel.pos_ms().unwrap_or(self.pos_ms);
                self.audio.eq_enabled = enabled;
                self.audio.eq_preset = preset;
                self.audio.eq_bands = bands.map(|b| b.clamp(-12.0, 12.0));
                self.bib.save_settings_audio(self.audio.clone());
                if self.channel.needs_rebuild(&self.audio) {
                    self.channel.rebuild_filter(&self.audio);
                    if let Some(ref mut aux) = self.helper {
                        aux.rebuild_filter(&self.audio);
                    }
                    if sounded && let Some(idx) = self.queue.current {
                        let _ = self.start_index(idx, Some(pos), false, false);
                    } else {
                        self.emit_state();
                    }
                } else {
                    self.channel.apply_settings(&self.audio);
                    if let Some(ref aux) = self.helper {
                        aux.apply_settings(&self.audio);
                    }
                    self.emit_state();
                }
                let _ = resp.send(Ok(self.audio.clone()));
            }
            Cmd::SetReplayGain { mode, preamp, resp } => {
                let sounded = self.status == "playing";
                let pos = self.channel.pos_ms().unwrap_or(self.pos_ms);
                self.audio.replay_gain = match mode.as_str() {
                    "off" | "track" | "album" => mode,
                    _ => "track".to_string(),
                };
                self.audio.replay_gain_preamp = preamp.clamp(-12.0, 12.0);
                self.bib.save_settings_audio(self.audio.clone());
                if self.channel.needs_rebuild(&self.audio) {
                    self.channel.rebuild_filter(&self.audio);
                    if let Some(ref mut aux) = self.helper {
                        aux.rebuild_filter(&self.audio);
                    }
                    if sounded && let Some(idx) = self.queue.current {
                        let _ = self.start_index(idx, Some(pos), false, false);
                    } else {
                        self.emit_state();
                    }
                } else {
                    self.channel.apply_settings(&self.audio);
                    if let Some(ref aux) = self.helper {
                        aux.apply_settings(&self.audio);
                    }
                    self.emit_state();
                }
                let _ = resp.send(Ok(self.audio.clone()));
            }
            Cmd::SetFade { ms, resp } => {
                self.audio.crossfade_ms = ms.min(12_000);
                self.bib.save_settings_audio(self.audio.clone());
                self.emit_state();
                let _ = resp.send(Ok(self.audio.clone()));
            }
            Cmd::SetOutput { output, resp } => {
                let sounded = self.status == "playing";
                let pos = self.channel.pos_ms().unwrap_or(self.pos_ms);
                let res = self.channel.change_output(&output);
                if let Ok(()) = res {
                    if let Some(ref aux) = self.helper {
                        let _ = aux.change_output(&output);
                    }
                    self.audio.output = output;
                    self.bib.save_settings_audio(self.audio.clone());
                    if sounded && let Some(idx) = self.queue.current {
                        let _ = self.start_index(idx, Some(pos), false, false);
                    } else {
                        self.emit_state();
                    }
                    let _ = resp.send(Ok(self.audio.clone()));
                } else {
                    let _ = resp.send(Err(res.unwrap_err()));
                }
            }
            Cmd::QueueAdd { items, next, resp } => {
                if !items.is_empty() {
                    if self.queue.items.is_empty() {
                        self.queue.items = items;
                        self.queue.current = Some(0);
                        self.status = "paused".to_string();
                        rebuild_order(&mut self.queue);
                    } else if next {
                        let pos = self
                            .queue
                            .current
                            .map_or(0, |i| i + 1)
                            .min(self.queue.items.len());
                        for (k, it) in (pos..).zip(items) {
                            self.queue.items.insert(k, it);
                        }
                        rebuild_order(&mut self.queue);
                    } else {
                        self.queue.items.extend(items);
                        rebuild_order(&mut self.queue);
                    }
                    self.gapless_prepared_for = None;
                    self.emit_queue();
                    self.emit_state();
                    if self.status == "playing" {
                        self.prepare_next_in_background();
                    }
                }
                let _ = resp.send(Ok(self.queue.clone()));
            }
            Cmd::QueueRemove { index, resp } => {
                if index >= self.queue.items.len() {
                    let _ = resp.send(Err(failure("input", t("Queue index out of range"))));
                    return true;
                }
                let was_current = self.queue.current == Some(index);
                self.queue.items.remove(index);
                if self.queue.items.is_empty() {
                    self.queue.current = None;
                    self.channel.stop();
                    self.loaded_in_gst = false;
                    self.status = "stopped".to_string();
                } else if let Some(cur) = self.queue.current {
                    if was_current {
                        let fresh = index.min(self.queue.items.len() - 1);
                        self.queue.current = Some(fresh);
                        if self.status == "playing" {
                            let _ = self.start_index(fresh, Some(0), false, false);
                        }
                    } else if index < cur {
                        self.queue.current = Some(cur - 1);
                    }
                }
                rebuild_order(&mut self.queue);
                self.gapless_prepared_for = None;
                self.emit_queue();
                self.emit_state();
                let _ = resp.send(Ok(self.queue.clone()));
            }
            Cmd::QueueRelocate { from, to, resp } => {
                let len = self.queue.items.len();
                if from >= len || to >= len {
                    let _ = resp.send(Err(failure("input", t("Queue position out of range"))));
                    return true;
                }
                if from != to {
                    let item = self.queue.items.remove(from);
                    self.queue.items.insert(to, item);
                    if let Some(cur) = self.queue.current {
                        self.queue.current = Some(if cur == from {
                            to
                        } else if from < cur && to >= cur {
                            cur - 1
                        } else if from > cur && to <= cur {
                            cur + 1
                        } else {
                            cur
                        });
                    }
                    rebuild_order(&mut self.queue);
                    self.gapless_prepared_for = None;
                    self.emit_queue();
                    self.emit_state();
                    if self.status == "playing" {
                        self.prepare_next_in_background();
                    }
                }
                let _ = resp.send(Ok(self.queue.clone()));
            }
            Cmd::QueueClean(resp) => {
                self.channel.stop();
                self.loaded_in_gst = false;
                self.queue.items.clear();
                self.queue.current = None;
                self.queue.order.clear();
                self.queue.saved_pos_ms = 0;
                self.status = "stopped".to_string();
                self.pos_ms = 0;
                self.dur_ms = 0;
                self.emit_queue();
                self.emit_state();
                let _ = resp.send(Ok(self.queue.clone()));
            }
            Cmd::NotifyState => self.emit_state(),
            Cmd::ObtainState(resp) => {
                let _ = resp.send(self.snapshot());
            }
            Cmd::ObtainQueue(resp) => {
                let _ = resp.send(self.queue.clone());
            }
            Cmd::RefreshFavorites => {
                self.emit_state();
            }
            Cmd::StreamReady {
                generation,
                track,
                initial_position_ms,
                result,
                is_gapless_next,
                is_fade,
            } => {
                if generation != self.generation {
                    return true;
                }
                if is_gapless_next {
                    if let Ok(flow) = result
                        && let Some(sig_idx) = self.next_index(false)
                        && let Ok(mut g) = self.channel.gapless_next.lock()
                    {
                        *g = Some((sig_idx, flow.uri));
                    }
                    return true;
                }
                if is_fade {
                    if let Ok(flow) = result
                        && let Some(sig_idx) = self.next_index(false)
                    {
                        if self.helper.is_none() {
                            self.helper = ChannelGst::create(&self.audio).ok();
                        }
                        if let Some(ref aux) = self.helper
                            && aux.load_and_play(&flow.uri, &flow.headers).is_ok()
                        {
                            aux.pin_fade(0.0);
                            self.fade = Some(OngoingFade {
                                start_at: Instant::now(),
                                duration: Duration::from_millis(self.audio.crossfade_ms as u64),
                                next_idx: sig_idx,
                                track_next: track,
                            });
                        }
                    }
                    return true;
                }
                match result {
                    Ok(flow) => {
                        self.apply_stream_in_channel(generation, &track, initial_position_ms, flow)
                    }
                    Err((code, msg)) => self.handle_stream_error(&track, &code, &msg),
                }
            }
            Cmd::ListArtwork { track_id, info } => {
                if self.current_track().is_some_and(|p| p.id == track_id) {
                    self.cover_local = info.file;
                    self.cover_colors = info.colors;
                    self.emit_state();
                }
            }
            Cmd::Finish(resp) => {
                self.save_progress_if_podcast(None);
                self.queue.saved_pos_ms = self.pos_ms;
                self.bib.save_queue(self.queue.clone());
                self.channel.stop();
                if let Some(ref aux) = self.helper {
                    aux.stop();
                }
                let _ = resp.send(());
                return false;
            }
        }
        true
    }

    fn action_resume(&mut self) -> Result<()> {
        if self.loaded_in_gst && self.status == "paused" {
            self.channel
                .playbin
                .set_state(gst::State::Playing)
                .map_err(|_| failure("playback", t("Could not resume playback")))?;
            self.status = "playing".to_string();
            self.last_tick_pos = Instant::now();
            self.emit_state();
            return Ok(());
        }
        if let Some(idx) = self.queue.current {
            let pos = self.pos_ms;
            self.start_index(idx, Some(pos), false, false)?;
        }
        Ok(())
    }

    fn cycle(&mut self, rx: mpsc::Receiver<Cmd>) {
        loop {
            let active =
                self.status == "playing" || self.status == "loading" || self.fade.is_some();
            if active {
                let delay = if self.fade.is_some() {
                    Duration::from_millis(40)
                } else {
                    Duration::from_millis(160)
                };
                match rx.recv_timeout(delay) {
                    Ok(cmd) => {
                        if !self.serve_cmd(cmd) {
                            break;
                        }
                    }
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                }
                self.serve_bus();
                if self.status == "playing" {
                    if let Some(p) = self.channel.pos_ms() {
                        self.pos_ms = p;
                    }
                    if let Some(d) = self.channel.dur_ms()
                        && d > 0
                    {
                        self.dur_ms = d;
                    }
                    self.start_fade_if_due();
                    if self.fade.is_some() {
                        self.advance_fade();
                    }
                    if self.last_tick_pos.elapsed() >= Duration::from_millis(500) {
                        self.last_tick_pos = Instant::now();
                        (self.on_event)(EngineEvent::Position {
                            pos: self.pos_ms,
                            dur: self.dur_ms,
                            buffered: self.buffered_ms,
                            live: self.live,
                        });
                    }
                    if self.last_saved_progress.elapsed() >= Duration::from_secs(10) {
                        self.last_saved_progress = Instant::now();
                        self.save_progress_if_podcast(None);
                    }
                }
            } else {
                // While paused/stopped: 0 % CPU (sleeps until next command).
                match rx.recv() {
                    Ok(cmd) => {
                        if !self.serve_cmd(cmd) {
                            break;
                        }
                    }
                    Err(_) => break,
                }
            }
        }
    }
}

fn rebuild_order(queue: &mut QueueState) {
    let n = queue.items.len();
    let mut ord: Vec<usize> = (0..n).collect();
    if queue.shuffle && n > 1 {
        for i in (1..n).rev() {
            let j = fastrand::usize(..=i);
            ord.swap(i, j);
        }
        // Keep the current song at the front of the shuffled order.
        if let Some(cur) = queue.current
            && let Some(pos) = ord.iter().position(|&x| x == cur)
        {
            ord.swap(0, pos);
        }
    }
    queue.order = ord;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track_n(n: usize) -> Track {
        Track {
            id: format!("p:{n}"),
            source: "local".to_string(),
            kind: "song".to_string(),
            title: format!("Pista {n}"),
            ..Default::default()
        }
    }

    #[test]
    fn rebuilding_shuffled_order_keeps_current_first_and_all_indexes() {
        let mut queue = QueueState {
            items: (0..12).map(track_n).collect(),
            current: Some(5),
            shuffle: true,
            ..Default::default()
        };
        rebuild_order(&mut queue);
        assert_eq!(queue.order.len(), 12);
        assert_eq!(queue.order[0], 5);
        let mut sorted = queue.order.clone();
        sorted.sort_unstable();
        assert_eq!(sorted, (0..12).collect::<Vec<_>>());

        queue.shuffle = false;
        rebuild_order(&mut queue);
        assert_eq!(queue.order, (0..12).collect::<Vec<_>>());
    }
}

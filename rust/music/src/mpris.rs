//! Full MPRIS2 built into `nakar music serve` (`zbus`).
//! Keeps working even when the window is closed; `Raise` notifies the app or opens it with `nakar app music`.

use crate::model::{PlaybackState, md5_hex};
use crate::sources::path_to_file_uri;
use nakar_language::t;
use std::collections::HashMap;
use std::env;
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::{Duration, Instant};
use zbus::blocking::Connection;
use zbus::fdo::RequestNameFlags;
use zbus::interface;
use zbus::names::WellKnownName;
use zbus::object_server::SignalEmitter;
use zbus::zvariant::{ObjectPath, OwnedObjectPath, OwnedValue, Value as ZVal};

const PATH_OBJ: &str = "/org/mpris/MediaPlayer2";

#[derive(Debug, Clone)]
pub enum OrderMpris {
    Raise,
    Quit,
    Next,
    Prev,
    Pause,
    Play,
    Toggle,
    Stop,
    SeekTo(u64),
    SeekBy(i64),
    Volume(f64),
    Rate(f64),
    Shuffle(bool),
    Repeat(String),
    OpenUri(String),
}

#[derive(Clone)]
struct StateMpris {
    status: String, // Playing | Paused | Stopped
    track_id: String,
    title: String,
    artist: String,
    album: String,
    cover_local: String,
    uri: String,
    dur_ms: u64,
    pos_ms: u64,
    pos_en: Instant,
    rate: f64,
    volume: f64,
    shuffle: bool,
    repeat: String, // None | Playlist | Track
    can_next: bool,
    can_prev: bool,
    can_seek: bool,
}

impl Default for StateMpris {
    fn default() -> Self {
        Self {
            status: "Stopped".to_string(),
            track_id: "/org/mpris/MediaPlayer2/TrackList/NoTrack".to_string(),
            title: String::new(),
            artist: String::new(),
            album: String::new(),
            cover_local: String::new(),
            uri: String::new(),
            dur_ms: 0,
            pos_ms: 0,
            pos_en: Instant::now(),
            rate: 1.0,
            volume: 0.85,
            shuffle: false,
            repeat: "None".to_string(),
            can_next: false,
            can_prev: false,
            can_seek: false,
        }
    }
}

impl StateMpris {
    fn pos_current_ms(&self) -> u64 {
        let mut ms = self.pos_ms;
        if self.status == "Playing" {
            let dt = (self.pos_en.elapsed().as_secs_f64() * 1000.0 * self.rate).max(0.0) as u64;
            ms = ms.saturating_add(dt);
        }
        if self.dur_ms > 0 {
            ms.min(self.dur_ms)
        } else {
            ms
        }
    }

    fn metadata(&self) -> HashMap<String, OwnedValue> {
        let mut m = HashMap::new();
        if let Ok(op) = OwnedObjectPath::try_from(self.track_id.clone())
            && let Ok(v) = OwnedValue::try_from(ZVal::from(op))
        {
            m.insert("mpris:trackid".to_string(), v);
        }
        if self.dur_ms > 0 {
            m.insert(
                "mpris:length".to_string(),
                OwnedValue::from((self.dur_ms as i64).saturating_mul(1000)),
            );
        }
        if !self.title.is_empty()
            && let Ok(v) = OwnedValue::try_from(ZVal::from(self.title.as_str()))
        {
            m.insert("xesam:title".to_string(), v);
        }
        if !self.artist.is_empty()
            && let Ok(v) = OwnedValue::try_from(ZVal::from(vec![self.artist.clone()]))
        {
            m.insert("xesam:artist".to_string(), v);
        }
        if !self.album.is_empty()
            && let Ok(v) = OwnedValue::try_from(ZVal::from(self.album.as_str()))
        {
            m.insert("xesam:album".to_string(), v);
        }
        if !self.cover_local.is_empty() {
            let u = path_to_file_uri(&self.cover_local);
            if let Ok(v) = OwnedValue::try_from(ZVal::from(u.as_str())) {
                m.insert("mpris:artUrl".to_string(), v);
            }
        }
        if !self.uri.is_empty() {
            let u = path_to_file_uri(&self.uri);
            if let Ok(v) = OwnedValue::try_from(ZVal::from(u.as_str())) {
                m.insert("xesam:url".to_string(), v);
            }
        }
        m
    }
}

struct RootIface {
    tx: mpsc::Sender<OrderMpris>,
}

#[interface(name = "org.mpris.MediaPlayer2")]
impl RootIface {
    fn raise(&self) {
        let _ = self.tx.send(OrderMpris::Raise);
    }

    fn quit(&self) {
        let _ = self.tx.send(OrderMpris::Quit);
    }

    #[zbus(property)]
    fn can_quit(&self) -> bool {
        true
    }

    #[zbus(property)]
    fn can_raise(&self) -> bool {
        true
    }

    #[zbus(property)]
    fn has_track_list(&self) -> bool {
        false
    }

    #[zbus(property)]
    fn identity(&self) -> &str {
        t("Music")
    }

    #[zbus(property)]
    fn desktop_entry(&self) -> &str {
        "org.nakar.music"
    }

    #[zbus(property)]
    fn supported_uri_schemes(&self) -> Vec<String> {
        vec!["file".to_string(), "http".to_string(), "https".to_string()]
    }

    #[zbus(property)]
    fn supported_mime_types(&self) -> Vec<String> {
        [
            "audio/mpeg",
            "audio/flac",
            "audio/ogg",
            "audio/opus",
            "audio/wav",
            "audio/mp4",
            "audio/aac",
            "audio/webm",
        ]
        .into_iter()
        .map(ToString::to_string)
        .collect()
    }
}

struct PlayerIface {
    state: Arc<Mutex<StateMpris>>,
    tx: mpsc::Sender<OrderMpris>,
}

#[interface(name = "org.mpris.MediaPlayer2.Player")]
impl PlayerIface {
    fn next(&self) {
        let _ = self.tx.send(OrderMpris::Next);
    }

    fn previous(&self) {
        let _ = self.tx.send(OrderMpris::Prev);
    }

    fn pause(&self) {
        let _ = self.tx.send(OrderMpris::Pause);
    }

    fn play_pause(&self) {
        let _ = self.tx.send(OrderMpris::Toggle);
    }

    fn stop(&self) {
        let _ = self.tx.send(OrderMpris::Stop);
    }

    fn play(&self) {
        let _ = self.tx.send(OrderMpris::Play);
    }

    fn seek(&self, offset: i64) {
        let _ = self.tx.send(OrderMpris::SeekBy(offset / 1000));
    }

    fn set_position(&self, track_id: ObjectPath<'_>, position: i64) {
        let current = self
            .state
            .lock()
            .map(|e| e.track_id.clone())
            .unwrap_or_default();
        if track_id.as_str() == current {
            let _ = self
                .tx
                .send(OrderMpris::SeekTo((position / 1000).max(0) as u64));
        }
    }

    fn open_uri(&self, uri: &str) {
        let _ = self.tx.send(OrderMpris::OpenUri(uri.to_string()));
    }

    #[zbus(signal)]
    async fn seeked(emitter: &SignalEmitter<'_>, position: i64) -> zbus::Result<()>;

    #[zbus(property)]
    fn playback_status(&self) -> String {
        self.state
            .lock()
            .map(|e| e.status.clone())
            .unwrap_or_else(|_| "Stopped".to_string())
    }

    #[zbus(property)]
    fn loop_status(&self) -> String {
        self.state
            .lock()
            .map(|e| e.repeat.clone())
            .unwrap_or_else(|_| "None".to_string())
    }

    #[zbus(property)]
    fn set_loop_status(&self, status: String) {
        let norm = match status.as_str() {
            "Track" => "one",
            "Playlist" => "all",
            _ => "off",
        };
        let _ = self.tx.send(OrderMpris::Repeat(norm.to_string()));
    }

    #[zbus(property)]
    fn rate(&self) -> f64 {
        self.state.lock().map(|e| e.rate).unwrap_or(1.0)
    }

    #[zbus(property)]
    fn set_rate(&self, rate: f64) {
        if rate.is_finite() && rate > 0.0 {
            let _ = self.tx.send(OrderMpris::Rate(rate.clamp(0.5, 2.5)));
        }
    }

    #[zbus(property)]
    fn shuffle(&self) -> bool {
        self.state.lock().map(|e| e.shuffle).unwrap_or(false)
    }

    #[zbus(property)]
    fn set_shuffle(&self, v: bool) {
        let _ = self.tx.send(OrderMpris::Shuffle(v));
    }

    #[zbus(property)]
    fn metadata(&self) -> HashMap<String, OwnedValue> {
        self.state.lock().map(|e| e.metadata()).unwrap_or_default()
    }

    #[zbus(property)]
    fn volume(&self) -> f64 {
        self.state.lock().map(|e| e.volume).unwrap_or(1.0)
    }

    #[zbus(property)]
    fn set_volume(&self, v: f64) {
        if v.is_finite() {
            let _ = self.tx.send(OrderMpris::Volume(v.clamp(0.0, 1.0)));
        }
    }

    #[zbus(property)]
    fn position(&self) -> i64 {
        self.state
            .lock()
            .map(|e| (e.pos_current_ms() as i64).saturating_mul(1000))
            .unwrap_or(0)
    }

    #[zbus(property)]
    fn minimum_rate(&self) -> f64 {
        0.5
    }

    #[zbus(property)]
    fn maximum_rate(&self) -> f64 {
        2.5
    }

    #[zbus(property)]
    fn can_go_next(&self) -> bool {
        self.state.lock().map(|e| e.can_next).unwrap_or(false)
    }

    #[zbus(property)]
    fn can_go_previous(&self) -> bool {
        self.state.lock().map(|e| e.can_prev).unwrap_or(false)
    }

    #[zbus(property)]
    fn can_play(&self) -> bool {
        true
    }

    #[zbus(property)]
    fn can_pause(&self) -> bool {
        true
    }

    #[zbus(property)]
    fn can_seek(&self) -> bool {
        self.state.lock().map(|e| e.can_seek).unwrap_or(false)
    }

    #[zbus(property)]
    fn can_control(&self) -> bool {
        true
    }
}

pub struct BridgeMpris {
    tx_update: Option<mpsc::Sender<PlaybackState>>,
    worker: Option<thread::JoinHandle<()>>,
}

impl Drop for BridgeMpris {
    fn drop(&mut self) {
        self.tx_update.take();
        if let Some(h) = self.worker.take() {
            let _ = h.join();
        }
    }
}

impl BridgeMpris {
    /// Starts MPRIS2 on its own thread if the session bus is available.
    pub fn start(on_order: impl Fn(OrderMpris) + Send + 'static) -> Option<Self> {
        if env::var("NAKAR_MUSIC_NO_MPRIS").is_ok_and(|v| v == "1") {
            return None;
        }
        let conn = Connection::session().ok()?;
        let state = Arc::new(Mutex::new(StateMpris::default()));
        let (tx_ord, rx_ord) = mpsc::channel::<OrderMpris>();

        let root = RootIface { tx: tx_ord.clone() };
        let player = PlayerIface {
            state: Arc::clone(&state),
            tx: tx_ord,
        };
        conn.object_server().at(PATH_OBJ, root).ok()?;
        conn.object_server().at(PATH_OBJ, player).ok()?;

        let flags = RequestNameFlags::DoNotQueue.into();
        let base = WellKnownName::try_from("org.mpris.MediaPlayer2.nakar.music").ok()?;
        if conn.request_name_with_flags(base, flags).is_err() {
            let alt = WellKnownName::try_from(format!(
                "org.mpris.MediaPlayer2.nakar.music.instance{}",
                std::process::id()
            ))
            .ok()?;
            let _ = conn.request_name_with_flags(alt, flags);
        }

        // Dispatcher thread for commands received from D-Bus
        thread::spawn(move || {
            while let Ok(ord) = rx_ord.recv() {
                on_order(ord);
            }
        });

        let (tx_act, rx_act) = mpsc::channel::<PlaybackState>();
        let worker = thread::spawn(move || {
            let Ok(iface_ref) = conn.object_server().interface::<_, PlayerIface>(PATH_OBJ) else {
                return;
            };
            // A caller asking "how are you" right during a change may get the old reply after
            // the new notification and keep it: repeat shortly after the last change.
            let mut repeat = false;
            loop {
                let st = if repeat {
                    match rx_act.recv_timeout(Duration::from_millis(400)) {
                        Ok(st) => st,
                        Err(mpsc::RecvTimeoutError::Timeout) => {
                            repeat = false;
                            let (iface, em) = (iface_ref.get(), iface_ref.signal_emitter());
                            zbus::block_on(async {
                                let _ = iface.playback_status_changed(em).await;
                                let _ = iface.can_go_next_changed(em).await;
                                let _ = iface.can_go_previous_changed(em).await;
                                let _ = iface.can_seek_changed(em).await;
                            });
                            continue;
                        }
                        Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    }
                } else {
                    match rx_act.recv() {
                        Ok(st) => st,
                        Err(_) => break,
                    }
                };
                repeat = true;
                // Drain queued updates and apply only the latest.
                let mut last = st;
                while let Ok(more) = rx_act.try_recv() {
                    last = more;
                }
                apply_state(&state, &iface_ref, &last);
            }
            drop(conn);
        });

        Some(Self {
            tx_update: Some(tx_act),
            worker: Some(worker),
        })
    }

    pub fn update(&self, st: PlaybackState) {
        if let Some(ref tx) = self.tx_update {
            let _ = tx.send(st);
        }
    }
}

fn apply_state(
    state: &Arc<Mutex<StateMpris>>,
    iface_ref: &zbus::blocking::object_server::InterfaceRef<PlayerIface>,
    st: &PlaybackState,
) {
    let mut c_status = false;
    let mut c_meta = false;
    let mut c_rate = false;
    let mut c_vol = false;
    let mut c_shuf = false;
    let mut c_loop = false;
    let mut c_next = false;
    let mut c_prev = false;
    let mut c_seek = false;
    let mut seeked_us: Option<i64> = None;

    {
        let Ok(mut e) = state.lock() else { return };
        let expected = e.pos_current_ms();
        let new_status = match st.status.as_str() {
            "playing" => "Playing",
            "paused" | "loading" => "Paused",
            _ => "Stopped",
        };
        if new_status != e.status {
            e.status = new_status.to_string();
            c_status = true;
        }

        let (new_tid, new_title, new_artist, new_album, new_uri) = match &st.current {
            Some(p) => {
                let tid = format!("/org/nakar/music/track/{}", md5_hex(p.id.as_bytes()));
                let title = if st.live && !st.live_title.is_empty() {
                    st.live_title.clone()
                } else {
                    p.title.clone()
                };
                (tid, title, p.artist.clone(), p.album.clone(), p.uri.clone())
            }
            None => (
                "/org/mpris/MediaPlayer2/TrackList/NoTrack".to_string(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
            ),
        };
        let change_track = new_tid != e.track_id;
        if change_track
            || new_title != e.title
            || new_artist != e.artist
            || new_album != e.album
            || st.cover_local != e.cover_local
            || st.dur_ms != e.dur_ms
            || new_uri != e.uri
        {
            e.track_id = new_tid;
            e.title = new_title;
            e.artist = new_artist;
            e.album = new_album;
            e.cover_local = st.cover_local.clone();
            e.uri = new_uri;
            e.dur_ms = st.dur_ms;
            c_meta = true;
        }
        if !change_track && st.pos_ms.abs_diff(expected) > 1200 {
            seeked_us = Some((st.pos_ms as i64).saturating_mul(1000));
        }
        e.pos_ms = st.pos_ms;
        e.pos_en = Instant::now();

        if (st.audio.rate - e.rate).abs() > 1e-6 {
            e.rate = st.audio.rate;
            c_rate = true;
        }
        let vol = if st.audio.muted { 0.0 } else { st.audio.volume };
        if (vol - e.volume).abs() > 1e-6 {
            e.volume = vol;
            c_vol = true;
        }
        if st.shuffle != e.shuffle {
            e.shuffle = st.shuffle;
            c_shuf = true;
        }
        let new_loop = match st.repeat.as_str() {
            "one" => "Track",
            "all" => "Playlist",
            _ => "None",
        };
        if new_loop != e.repeat {
            e.repeat = new_loop.to_string();
            c_loop = true;
        }
        if st.can_next != e.can_next {
            e.can_next = st.can_next;
            c_next = true;
        }
        if st.can_prev != e.can_prev {
            e.can_prev = st.can_prev;
            c_prev = true;
        }
        if st.seekable != e.can_seek {
            e.can_seek = st.seekable;
            c_seek = true;
        }
    }

    let iface = iface_ref.get();
    let emitter = iface_ref.signal_emitter();
    zbus::block_on(async {
        if c_status {
            let _ = iface.playback_status_changed(emitter).await;
        }
        if c_meta {
            let _ = iface.metadata_changed(emitter).await;
        }
        if c_rate {
            let _ = iface.rate_changed(emitter).await;
        }
        if c_vol {
            let _ = iface.volume_changed(emitter).await;
        }
        if c_shuf {
            let _ = iface.shuffle_changed(emitter).await;
        }
        if c_loop {
            let _ = iface.loop_status_changed(emitter).await;
        }
        if c_next {
            let _ = iface.can_go_next_changed(emitter).await;
        }
        if c_prev {
            let _ = iface.can_go_previous_changed(emitter).await;
        }
        if c_seek {
            let _ = iface.can_seek_changed(emitter).await;
        }
        if let Some(us) = seeked_us {
            let _ = PlayerIface::seeked(emitter, us).await;
        }
    });
}

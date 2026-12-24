//! D-Bus MPRIS2 bridge (`nakar audio mpris VISIBLE_NAME DESKTOP_ID`).
//!
//! Exposes `org.mpris.MediaPlayer2` and `org.mpris.MediaPlayer2.Player` at
//! `/org/mpris/MediaPlayer2` under `org.mpris.MediaPlayer2.nakar` (or
//! `.instance<PID>` if already taken). Reads JSON patches on stdin and writes
//! JSON commands on stdout. Exits when stdin closes or the parent dies.

use std::collections::HashMap;
use std::io::{self, BufRead, Write};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use percent_encoding::{AsciiSet, CONTROLS, utf8_percent_encode};
use serde::Deserialize;
use serde_json::{Value, json};
use zbus::blocking::Connection;
use zbus::fdo::RequestNameFlags;
use zbus::interface;
use zbus::names::WellKnownName;
use zbus::object_server::SignalEmitter;
use zbus::zvariant::{ObjectPath, OwnedObjectPath, OwnedValue, Value as ZVal};

const PATH_OBJ: &str = "/org/mpris/MediaPlayer2";
const URI_SET: &AsciiSet = &CONTROLS
    .add(b' ')
    .add(b'"')
    .add(b'#')
    .add(b'%')
    .add(b'?')
    .add(b'[')
    .add(b']');

#[derive(Debug, Default, Deserialize)]
struct Patch {
    state: Option<String>,
    title: Option<String>,
    artist: Option<String>,
    album: Option<String>,
    cover: Option<String>,
    path: Option<String>,
    dur: Option<i64>,
    pos: Option<i64>,
    rate: Option<f64>,
    volume: Option<f64>,
    shuffle: Option<bool>,
    #[serde(rename = "loop")]
    cycle: Option<String>,
    next: Option<bool>,
    prev: Option<bool>,
}

#[derive(Clone)]
struct State {
    state: String, // "playing" | "paused" | "stopped"
    title: String,
    artist: String,
    album: String,
    cover: String,
    path: String,
    dur_ms: i64,
    pos_ms: i64,
    pos_en: Instant,
    rate: f64,
    volume: f64,
    shuffle: bool,
    cycle: String, // "none" | "track" | "list"
    next: bool,
    prev: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            state: "stopped".to_string(),
            title: String::new(),
            artist: String::new(),
            album: String::new(),
            cover: String::new(),
            path: String::new(),
            dur_ms: 0,
            pos_ms: 0,
            pos_en: Instant::now(),
            rate: 1.0,
            volume: 1.0,
            shuffle: false,
            cycle: "none".to_string(),
            next: false,
            prev: false,
        }
    }
}

impl State {
    fn pos_current_ms(&self) -> i64 {
        let mut ms = self.pos_ms;
        if self.state == "playing" {
            let dt = self.pos_en.elapsed().as_secs_f64() * 1000.0 * self.rate;
            ms = ms.saturating_add(dt.round() as i64);
        }
        if self.dur_ms > 0 {
            ms.clamp(0, self.dur_ms)
        } else {
            ms.max(0)
        }
    }

    fn playback_status(&self) -> &'static str {
        match self.state.as_str() {
            "playing" => "Playing",
            "paused" => "Paused",
            _ => "Stopped",
        }
    }

    fn loop_status(&self) -> &'static str {
        match self.cycle.as_str() {
            "track" => "Track",
            "list" => "Playlist",
            _ => "None",
        }
    }

    fn track_id(&self) -> String {
        if self.path.is_empty() && self.title.is_empty() {
            "/org/mpris/MediaPlayer2/TrackList/NoTrack".to_string()
        } else {
            let key = format!("{}\0{}", self.path, self.title);
            format!("/org/nakar/track/{:x}", md5::compute(key.as_bytes()))
        }
    }

    fn metadata(&self) -> HashMap<String, OwnedValue> {
        let mut m: HashMap<String, OwnedValue> = HashMap::new();
        let track_path = self.track_id();
        if let Ok(op) = OwnedObjectPath::try_from(track_path)
            && let Ok(v) = OwnedValue::try_from(ZVal::from(op))
        {
            m.insert("mpris:trackid".to_string(), v);
        }
        if self.dur_ms > 0 {
            m.insert(
                "mpris:length".to_string(),
                OwnedValue::from(self.dur_ms.saturating_mul(1000)),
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
        if !self.cover.is_empty() {
            let u = path_to_uri(&self.cover);
            if let Ok(v) = OwnedValue::try_from(ZVal::from(u.as_str())) {
                m.insert("mpris:artUrl".to_string(), v);
            }
        }
        if !self.path.is_empty() {
            let u = path_to_uri(&self.path);
            if let Ok(v) = OwnedValue::try_from(ZVal::from(u.as_str())) {
                m.insert("xesam:url".to_string(), v);
            }
        }
        m
    }
}

fn path_to_uri(path: &str) -> String {
    if path.contains("://") {
        return path.to_string();
    }
    format!("file://{}", utf8_percent_encode(path, URI_SET))
}

fn uri_to_path(uri: &str) -> String {
    let without_scheme = uri.strip_prefix("file://").unwrap_or(uri);
    percent_encoding::percent_decode_str(without_scheme)
        .decode_utf8_lossy()
        .into_owned()
}

fn emit(out_lock: &Mutex<()>, value: Value) {
    let Ok(_g) = out_lock.lock() else { return };
    let mut out = io::stdout().lock();
    if serde_json::to_writer(&mut out, &value).is_ok() {
        let _ = out.write_all(b"\n");
        let _ = out.flush();
    }
}

struct MediaPlayer2 {
    identity: String,
    desktop_id: String,
    out: Arc<Mutex<()>>,
}

#[interface(name = "org.mpris.MediaPlayer2")]
impl MediaPlayer2 {
    fn raise(&self) {
        emit(&self.out, json!({"do": "raise"}));
    }

    fn quit(&self) {
        emit(&self.out, json!({"do": "quit"}));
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
        &self.identity
    }

    #[zbus(property)]
    fn desktop_entry(&self) -> &str {
        &self.desktop_id
    }

    #[zbus(property)]
    fn supported_uri_schemes(&self) -> Vec<String> {
        vec!["file".to_string()]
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

struct Player {
    state: Arc<Mutex<State>>,
    out: Arc<Mutex<()>>,
}

#[interface(name = "org.mpris.MediaPlayer2.Player")]
impl Player {
    fn next(&self) {
        emit(&self.out, json!({"do": "next"}));
    }

    fn previous(&self) {
        emit(&self.out, json!({"do": "prev"}));
    }

    fn pause(&self) {
        emit(&self.out, json!({"do": "pause"}));
    }

    fn play_pause(&self) {
        emit(&self.out, json!({"do": "toggle"}));
    }

    fn stop(&self) {
        emit(&self.out, json!({"do": "stop"}));
    }

    fn play(&self) {
        emit(&self.out, json!({"do": "play"}));
    }

    fn seek(&self, offset: i64) {
        emit(&self.out, json!({"do": "by", "ms": offset / 1000}));
    }

    fn set_position(&self, track_id: ObjectPath<'_>, position: i64) {
        let current = self.state.lock().map(|e| e.track_id()).unwrap_or_default();
        if track_id.as_str() == current {
            emit(
                &self.out,
                json!({"do": "seek", "pos": (position / 1000).max(0)}),
            );
        }
    }

    fn open_uri(&self, uri: &str) {
        emit(&self.out, json!({"do": "open", "path": uri_to_path(uri)}));
    }

    #[zbus(signal)]
    async fn seeked(emitter: &SignalEmitter<'_>, position: i64) -> zbus::Result<()>;

    #[zbus(property)]
    fn playback_status(&self) -> String {
        self.state
            .lock()
            .map(|e| e.playback_status().to_string())
            .unwrap_or_else(|_| "Stopped".to_string())
    }

    #[zbus(property)]
    fn loop_status(&self) -> String {
        self.state
            .lock()
            .map(|e| e.loop_status().to_string())
            .unwrap_or_else(|_| "None".to_string())
    }

    #[zbus(property)]
    fn set_loop_status(&self, status: String) {
        let v = match status.as_str() {
            "Track" => "track",
            "Playlist" => "list",
            _ => "none",
        };
        emit(&self.out, json!({"do": "loop", "v": v}));
    }

    #[zbus(property)]
    fn rate(&self) -> f64 {
        self.state.lock().map(|e| e.rate).unwrap_or(1.0)
    }

    #[zbus(property)]
    fn set_rate(&self, rate: f64) {
        if rate.is_finite() && rate > 0.0 {
            emit(&self.out, json!({"do": "rate", "v": rate.clamp(0.25, 4.0)}));
        }
    }

    #[zbus(property)]
    fn shuffle(&self) -> bool {
        self.state.lock().map(|e| e.shuffle).unwrap_or(false)
    }

    #[zbus(property)]
    fn set_shuffle(&self, v: bool) {
        emit(&self.out, json!({"do": "shuffle", "v": v}));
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
            emit(&self.out, json!({"do": "volume", "v": v.clamp(0.0, 1.0)}));
        }
    }

    #[zbus(property)]
    fn position(&self) -> i64 {
        self.state
            .lock()
            .map(|e| e.pos_current_ms().saturating_mul(1000))
            .unwrap_or(0)
    }

    #[zbus(property)]
    fn minimum_rate(&self) -> f64 {
        0.25
    }

    #[zbus(property)]
    fn maximum_rate(&self) -> f64 {
        4.0
    }

    #[zbus(property)]
    fn can_go_next(&self) -> bool {
        self.state.lock().map(|e| e.next).unwrap_or(false)
    }

    #[zbus(property)]
    fn can_go_previous(&self) -> bool {
        self.state.lock().map(|e| e.prev).unwrap_or(false)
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
        true
    }

    #[zbus(property)]
    fn can_control(&self) -> bool {
        true
    }
}

fn die_with_parent() -> bool {
    // SAFETY: standard POSIX/Linux calls.
    unsafe {
        let parent = libc::getppid();
        let _ = libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM, 0, 0, 0);
        let _ = libc::signal(libc::SIGPIPE, libc::SIG_IGN);
        libc::getppid() == parent
    }
}

fn register_name(conn: &Connection) -> zbus::Result<()> {
    let base = WellKnownName::try_from("org.mpris.MediaPlayer2.nakar")?;
    let flags = RequestNameFlags::DoNotQueue.into();
    match conn.request_name_with_flags(base, flags) {
        Ok(
            zbus::fdo::RequestNameReply::PrimaryOwner | zbus::fdo::RequestNameReply::AlreadyOwner,
        ) => Ok(()),
        _ => {
            let alt = WellKnownName::try_from(format!(
                "org.mpris.MediaPlayer2.nakar.instance{}",
                std::process::id()
            ))?;
            let _ = conn.request_name_with_flags(alt, flags)?;
            Ok(())
        }
    }
}

pub fn main(args: &[String]) -> i32 {
    if !die_with_parent() {
        return 0;
    }
    let [identity, desktop_id] = args else {
        eprintln!("Usage: nakar audio mpris VISIBLE_NAME DESKTOP_ID");
        return 2;
    };

    let conn = match Connection::session() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("No session bus for MPRIS: {e}");
            return 1;
        }
    };

    let state = Arc::new(Mutex::new(State::default()));
    let out = Arc::new(Mutex::new(()));

    let root = MediaPlayer2 {
        identity: identity.clone(),
        desktop_id: desktop_id.clone(),
        out: Arc::clone(&out),
    };
    let player = Player {
        state: Arc::clone(&state),
        out: Arc::clone(&out),
    };

    if conn.object_server().at(PATH_OBJ, root).is_err()
        || conn.object_server().at(PATH_OBJ, player).is_err()
    {
        eprintln!("Could not publish the MPRIS object");
        return 1;
    }
    if let Err(e) = register_name(&conn) {
        eprintln!("Could not register the MPRIS name: {e}");
        return 1;
    }

    let Ok(iface_ref) = conn.object_server().interface::<_, Player>(PATH_OBJ) else {
        return 1;
    };

    let stdin = io::stdin();
    for line in stdin.lock().lines().map_while(Result::ok) {
        let t = line.trim();
        if t.is_empty() {
            continue;
        }
        let Ok(patch) = serde_json::from_str::<Patch>(t) else {
            continue;
        };
        apply_patch(&state, &iface_ref, patch);
    }
    0
}

fn apply_patch(
    state: &Arc<Mutex<State>>,
    iface_ref: &zbus::blocking::object_server::InterfaceRef<Player>,
    p: Patch,
) {
    let mut c_status = false;
    let mut c_meta = false;
    let mut c_rate = false;
    let mut c_vol = false;
    let mut c_shuf = false;
    let mut c_loop = false;
    let mut c_next = false;
    let mut c_prev = false;
    let mut seeked_us: Option<i64> = None;

    {
        let Ok(mut e) = state.lock() else { return };
        let expected = e.pos_current_ms();
        let change_track = p.path.as_ref().is_some_and(|x| x != &e.path)
            || p.title.as_ref().is_some_and(|x| x != &e.title);

        if let Some(st) = p.state {
            let norm = match st.as_str() {
                "playing" | "paused" | "stopped" => st,
                _ => e.state.clone(),
            };
            if norm != e.state {
                // Freeze or resume the clock from the current position if no explicit pos is given.
                e.pos_ms = expected;
                e.pos_en = Instant::now();
                e.state = norm;
                c_status = true;
            }
        }
        if let Some(v) = p.title
            && v != e.title
        {
            e.title = v;
            c_meta = true;
        }
        if let Some(v) = p.artist
            && v != e.artist
        {
            e.artist = v;
            c_meta = true;
        }
        if let Some(v) = p.album
            && v != e.album
        {
            e.album = v;
            c_meta = true;
        }
        if let Some(v) = p.cover
            && v != e.cover
        {
            e.cover = v;
            c_meta = true;
        }
        if let Some(v) = p.path
            && v != e.path
        {
            e.path = v;
            c_meta = true;
        }
        if let Some(v) = p.dur
            && v != e.dur_ms
        {
            e.dur_ms = v.max(0);
            c_meta = true;
        }
        if let Some(v) = p.rate
            && v.is_finite()
            && v > 0.0
        {
            let r = v.clamp(0.25, 4.0);
            if (r - e.rate).abs() > 1e-6 {
                e.pos_ms = expected;
                e.pos_en = Instant::now();
                e.rate = r;
                c_rate = true;
            }
        }
        if let Some(v) = p.pos {
            let fresh = v.max(0);
            if !change_track && (fresh - expected).abs() > 1000 {
                seeked_us = Some(fresh.saturating_mul(1000));
            }
            e.pos_ms = fresh;
            e.pos_en = Instant::now();
        }
        if let Some(v) = p.volume
            && v.is_finite()
        {
            let vol = v.clamp(0.0, 1.0);
            if (vol - e.volume).abs() > 1e-6 {
                e.volume = vol;
                c_vol = true;
            }
        }
        if let Some(v) = p.shuffle
            && v != e.shuffle
        {
            e.shuffle = v;
            c_shuf = true;
        }
        if let Some(v) = p.cycle {
            let norm = match v.as_str() {
                "track" | "list" | "none" => v,
                _ => e.cycle.clone(),
            };
            if norm != e.cycle {
                e.cycle = norm;
                c_loop = true;
            }
        }
        if let Some(v) = p.next
            && v != e.next
        {
            e.next = v;
            c_next = true;
        }
        if let Some(v) = p.prev
            && v != e.prev
        {
            e.prev = v;
            c_prev = true;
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
        if let Some(pos_us) = seeked_us {
            let _ = Player::seeked(emitter, pos_us).await;
        }
    });
}

//! Persistent `nakar music serve` service over a private user Unix socket
//! (`$XDG_RUNTIME_DIR/nakar/music.sock`). Keeps playing without a window and shuts down after inactivity.

use crate::audio::{EngineAudio, EngineEvent, list_outputs};
use crate::library::OwnLibrary;
use crate::lyrics::LyricsManager;
use crate::model::{Card, CollectionDetail, Failure, Track, equalizer_profile, failure};
use crate::mpris::{BridgeMpris, OrderMpris};
use crate::network::{NetworkManager, dir_runtime_music};
use crate::recommend;
use crate::sources::{SourcesRegistry, line, local, podcast, radio};
use anyhow::Result;
use nakar_language::{t, tr};
use rustix::fs::{FlockOperation, flock};
use serde_json::{Value as V, json};
use std::collections::HashMap;
use std::env;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Write};
use std::os::fd::{AsRawFd, RawFd};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::{Duration, Instant};

static STOP_SIGNAL: AtomicBool = AtomicBool::new(false);
static WAKE_FD_SIGNAL: AtomicI32 = AtomicI32::new(-1);

extern "C" fn on_signal(_: libc::c_int) {
    STOP_SIGNAL.store(true, Ordering::Relaxed);
    let fd = WAKE_FD_SIGNAL.load(Ordering::Relaxed);
    if fd >= 0 {
        let b = 1u8;
        unsafe {
            libc::write(fd, (&raw const b).cast(), 1);
        }
    }
}

pub fn path_socket() -> PathBuf {
    dir_runtime_music().join("music.sock")
}

pub fn mutex_path() -> PathBuf {
    dir_runtime_music().join("music.lock")
}

struct ClientSub {
    id: u64,
    tx: mpsc::SyncSender<String>,
    subscribed: AtomicBool,
}

struct Context {
    net: Arc<NetworkManager>,
    bib: Arc<OwnLibrary>,
    sources: Arc<SourcesRegistry>,
    lyrics: Arc<LyricsManager>,
    audio: EngineAudio,
    clients: Mutex<Vec<Arc<ClientSub>>>,
    n_clients: AtomicUsize,
    last_activity: Mutex<Instant>,
    turnoff: AtomicBool,
    wake_wr: RawFd,
    mpris: Mutex<Option<BridgeMpris>>,
}

impl Context {
    fn request_power_off(&self) {
        self.turnoff.store(true, Ordering::Relaxed);
        if self.wake_wr >= 0 {
            let b = 1u8;
            unsafe {
                libc::write(self.wake_wr, (&raw const b).cast(), 1);
            }
        }
    }

    fn touch_activity(&self) {
        if let Ok(mut g) = self.last_activity.lock() {
            *g = Instant::now();
        }
    }

    fn spread(&self, event: &V) {
        let Ok(mut line) = serde_json::to_string(event) else {
            return;
        };
        line.push('\n');
        let subs: Vec<Arc<ClientSub>> = self.clients.lock().map(|g| g.clone()).unwrap_or_default();
        for c in subs {
            if c.subscribed.load(Ordering::Relaxed) {
                // Bounded channel: if a client stalls, drop the event without blocking the rest.
                let _ = c.tx.try_send(line.clone());
            }
        }
    }

    fn has_subscribers(&self) -> bool {
        self.clients
            .lock()
            .map(|g| g.iter().any(|c| c.subscribed.load(Ordering::Relaxed)))
            .unwrap_or(false)
    }
}

pub fn serve() -> i32 {
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_IGN);
        libc::signal(libc::SIGTERM, on_signal as *const () as libc::sighandler_t);
        libc::signal(libc::SIGINT, on_signal as *const () as libc::sighandler_t);
    }
    STOP_SIGNAL.store(false, Ordering::Relaxed);

    let dir_rt = dir_runtime_music();
    if let Err(e) = fs::create_dir_all(&dir_rt) {
        eprintln!("Could not create the session folder: {e}");
        return 1;
    }
    let _ = fs::set_permissions(&dir_rt, fs::Permissions::from_mode(0o700));

    let Ok(mutex) = File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(mutex_path())
    else {
        eprintln!("Could not open the lock of the Music service");
        return 1;
    };
    if flock(&mutex, FlockOperation::NonBlockingLockExclusive).is_err() {
        // Another Music service is already running for this user.
        return 0;
    }

    let sock_path = path_socket();
    let _ = fs::remove_file(&sock_path);
    let listener = match UnixListener::bind(&sock_path) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("Could not open the Music socket: {e}");
            return 1;
        }
    };
    let _ = fs::set_permissions(&sock_path, fs::Permissions::from_mode(0o600));
    let _ = listener.set_nonblocking(true);

    let net = NetworkManager::new();
    let bib = OwnLibrary::open();
    let flocal = local::SourceLocal::new();
    let flinea = line::LineSource::new(net.clone());
    let fradio = radio::SourceRadio::new(net.clone());
    let fpodcast = podcast::SourcePodcast::new(net.clone());
    let sources = SourcesRegistry::new(flocal, flinea, fradio, fpodcast);
    let lyrics = LyricsManager::new(net.clone());

    let ctx_slot: Arc<Mutex<Option<Arc<Context>>>> = Arc::new(Mutex::new(None));
    let ctx_ev = ctx_slot.clone();
    let audio = match EngineAudio::start(bib.clone(), sources.clone(), net.clone(), move |ev| {
        let ctx_opt = ctx_ev.lock().ok().and_then(|g| g.clone());
        let Some(ctx) = ctx_opt else { return };
        match ev {
            EngineEvent::State(st) => {
                if let Ok(g) = ctx.mpris.lock()
                    && let Some(ref mp) = *g
                {
                    mp.update((*st).clone());
                }
                ctx.spread(&json!({"event": "state", "data": *st}));
            }
            EngineEvent::Position {
                pos,
                dur,
                buffered,
                live,
            } => {
                ctx.spread(&json!({
                    "event": "position",
                    "data": {"posMs": pos, "durMs": dur, "bufferedMs": buffered, "live": live}
                }));
            }
            EngineEvent::Queue(q) => {
                ctx.spread(&json!({"event": "queue", "data": q}));
            }
            EngineEvent::Notice {
                level,
                code,
                source,
                text,
            } => {
                ctx.spread(&json!({
                    "event": "notice",
                    "data": {"level": level, "code": code, "source": source, "text": text}
                }));
            }
            EngineEvent::Library(what) => {
                ctx.spread(&json!({"event": "library", "data": {"what": what}}));
            }
        }
    }) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("Could not start the audio engine: {e}");
            let _ = fs::remove_file(&sock_path);
            return 1;
        }
    };

    let mut wake_fds = [-1i32; 2];
    if unsafe { libc::pipe2(wake_fds.as_mut_ptr(), libc::O_NONBLOCK | libc::O_CLOEXEC) } != 0 {
        wake_fds = [-1, -1];
    }
    let (wake_rd, wake_wr) = (wake_fds[0], wake_fds[1]);
    WAKE_FD_SIGNAL.store(wake_wr, Ordering::Relaxed);

    let ctx = Arc::new(Context {
        net,
        bib: bib.clone(),
        sources: sources.clone(),
        lyrics,
        audio,
        clients: Mutex::new(Vec::new()),
        n_clients: AtomicUsize::new(0),
        last_activity: Mutex::new(Instant::now()),
        turnoff: AtomicBool::new(false),
        wake_wr,
        mpris: Mutex::new(None),
    });
    *ctx_slot.lock().unwrap() = Some(ctx.clone());

    // Start MPRIS2 built into the service
    let ctx_mp = ctx.clone();
    if let Some(mp) = BridgeMpris::start(move |ord| handle_order_mpris(&ctx_mp, ord)) {
        // Subscribe first, then query: if playback already started, that notification is not lost.
        *ctx.mpris.lock().unwrap() = Some(mp);
        ctx.audio.notify_state();
    }

    // Scan local library and sync `.m3u8` playlists in the background on startup
    if !env::var("NAKAR_MUSIC_SKIP_BOOT_SCAN").is_ok_and(|v| v == "1") {
        let ctx_scan = ctx.clone();
        thread::spawn(move || {
            ctx_scan.sources.local.rescan();
            ctx_scan.bib.sync_local_lists(&ctx_scan.sources);
            ctx_scan.spread(&json!({"event": "library", "data": {"what": "local"}}));
        });
    }

    let idle_secs = env::var("NAKAR_MUSIC_IDLE_SECS")
        .ok()
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(180);
    let seq_client = AtomicU64::new(1);
    let listener_fd = listener.as_raw_fd();

    loop {
        if STOP_SIGNAL.load(Ordering::Relaxed) || ctx.turnoff.load(Ordering::Relaxed) {
            break;
        }

        let mut pfds = [
            libc::pollfd {
                fd: listener_fd,
                events: libc::POLLIN,
                revents: 0,
            },
            libc::pollfd {
                fd: wake_rd,
                events: libc::POLLIN,
                revents: 0,
            },
        ];
        let nfds = if wake_rd >= 0 { 2 } else { 1 };
        let ready = unsafe { libc::poll(pfds.as_mut_ptr(), nfds, 500) };
        if ready > 0 && (pfds[0].revents & libc::POLLIN) != 0 {
            while let Ok((stream, _)) = listener.accept() {
                let _ = stream.set_nonblocking(false);
                let cid = seq_client.fetch_add(1, Ordering::Relaxed);
                let ctx_c = ctx.clone();
                thread::spawn(move || serve_client(ctx_c, cid, stream));
            }
        }
        // Check automatic idle shutdown: no clients and not playing.
        if idle_secs > 0
            && ctx.n_clients.load(Ordering::Relaxed) == 0
            && !ctx.audio.is_playing()
            && ctx
                .last_activity
                .lock()
                .is_ok_and(|t| t.elapsed() >= Duration::from_secs(idle_secs))
        {
            break;
        }
    }

    // Close the socket before stopping audio/MPRIS so no client connects to a shutting-down service.
    drop(listener);
    let _ = fs::remove_file(&sock_path);
    if let Ok(mut mp) = ctx.mpris.lock() {
        *mp = None;
    }
    ctx.audio.finish();
    WAKE_FD_SIGNAL.store(-1, Ordering::Relaxed);
    if wake_rd >= 0 {
        unsafe { libc::close(wake_rd) };
    }
    if wake_wr >= 0 {
        unsafe { libc::close(wake_wr) };
    }
    drop(mutex);
    0
}

fn handle_order_mpris(ctx: &Arc<Context>, ord: OrderMpris) {
    ctx.touch_activity();
    match ord {
        OrderMpris::Raise => {
            if ctx.has_subscribers() {
                ctx.spread(&json!({"event": "raise"}));
            } else {
                let bin = env::var("NAKAR_BIN").unwrap_or_else(|_| "nakar".to_string());
                let _ = Command::new(bin)
                    .args(["app", "music"])
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn();
            }
        }
        OrderMpris::Quit => {
            ctx.request_power_off();
        }
        OrderMpris::Next => {
            let _ = ctx.audio.next();
        }
        OrderMpris::Prev => {
            let _ = ctx.audio.previous();
        }
        OrderMpris::Pause => {
            let _ = ctx.audio.pause();
        }
        OrderMpris::Play => {
            let _ = ctx.audio.resume();
        }
        OrderMpris::Toggle => {
            let _ = ctx.audio.toggle();
        }
        OrderMpris::Stop => {
            let _ = ctx.audio.stop();
        }
        OrderMpris::SeekTo(ms) => {
            let _ = ctx.audio.skip(ms);
        }
        OrderMpris::SeekBy(ms) => {
            let _ = ctx.audio.skip_relative(ms);
        }
        OrderMpris::Volume(v) => {
            let _ = ctx.audio.set_volume(v);
        }
        OrderMpris::Rate(r) => {
            let _ = ctx.audio.set_speed(r);
        }
        OrderMpris::Shuffle(s) => {
            let _ = ctx.audio.set_shuffle(s);
        }
        OrderMpris::Repeat(r) => {
            let _ = ctx.audio.set_repeat(r);
        }
        OrderMpris::OpenUri(u) => {
            let list_tracks = ctx.sources.local.tracks_from_paths(&[u]);
            if let Some(p) = list_tracks.into_iter().next() {
                let _ = ctx
                    .audio
                    .play_track(p, t("Opened file").to_string(), "open".to_string());
            }
        }
    }
}

fn serve_client(ctx: Arc<Context>, cid: u64, stream: UnixStream) {
    let Ok(mut writer) = stream.try_clone() else {
        return;
    };
    let (tx, rx) = mpsc::sync_channel::<String>(256);
    let sub = Arc::new(ClientSub {
        id: cid,
        tx: tx.clone(),
        subscribed: AtomicBool::new(false),
    });

    ctx.n_clients.fetch_add(1, Ordering::Relaxed);
    ctx.touch_activity();
    ctx.clients.lock().unwrap().push(sub.clone());

    let h_writer = thread::spawn(move || {
        while let Ok(line) = rx.recv() {
            if writer.write_all(line.as_bytes()).is_err() || writer.flush().is_err() {
                break;
            }
        }
    });

    let cancellations: Arc<Mutex<HashMap<String, Arc<AtomicBool>>>> =
        Arc::new(Mutex::new(HashMap::new()));
    let reader = BufReader::new(stream);

    for line_res in reader.lines() {
        let Ok(line) = line_res else { break };
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        ctx.touch_activity();
        let Ok(req) = serde_json::from_str::<V>(trimmed) else {
            let _ = send_json(
                &tx,
                &json!({"ok": false, "code": "input", "error": t("Invalid JSON request")}),
            );
            continue;
        };

        if req["cancel"] == true {
            if let Some(id_v) = req.get("id") {
                let k = id_v.to_string();
                if let Some(flag) = cancellations.lock().unwrap().remove(&k) {
                    flag.store(true, Ordering::Relaxed);
                }
            } else {
                for (_, flag) in cancellations.lock().unwrap().drain() {
                    flag.store(true, Ordering::Relaxed);
                }
            }
            continue;
        }

        let op = req["do"].as_str().unwrap_or("").to_string();
        let id = req.get("id").cloned();

        if op == "subscribe" {
            sub.subscribed.store(true, Ordering::Relaxed);
            let snap = build_snapshot(&ctx);
            let _ = send_json(&tx, &pack(Ok(snap), id));
            continue;
        }

        // Network or heavy commands run on their own thread to allow cancellation and progressive chunks.
        let is_slow = matches!(
            op.as_str(),
            "search"
                | "open_artist"
                | "open_album"
                | "open_playlist"
                | "open_podcast"
                | "open_url"
                | "radio_browse"
                | "radio_facets"
                | "podcast_subscribe"
                | "podcast_refresh"
                | "podcast_search"
                | "get_lyrics"
                | "playlist_import"
                | "play_radio_seed"
                | "local_rescan"
                | "cover_info"
                | "home"
        );

        if is_slow {
            let flag = Arc::new(AtomicBool::new(false));
            let id_key = id.as_ref().map(ToString::to_string);
            if let Some(ref k) = id_key {
                cancellations
                    .lock()
                    .unwrap()
                    .insert(k.clone(), flag.clone());
            }
            let ctx_bg = ctx.clone();
            let tx_bg = tx.clone();
            let canc_map = cancellations.clone();
            thread::spawn(move || {
                let res = dispatch(&ctx_bg, &op, &req, id.as_ref(), Some(&flag), &tx_bg);
                if let Some(ref k) = id_key {
                    canc_map.lock().unwrap().remove(k);
                }
                let _ = send_json(&tx_bg, &pack(res, id));
            });
        } else {
            let is_power_off = op == "shutdown";
            let res = dispatch(&ctx, &op, &req, id.as_ref(), None, &tx);
            let _ = send_json(&tx, &pack(res, id));
            if is_power_off {
                thread::sleep(Duration::from_millis(20));
                ctx.request_power_off();
            }
        }
    }

    // On client disconnect: cancel pending jobs and clean up subscription.
    for (_, flag) in cancellations.lock().unwrap().drain() {
        flag.store(true, Ordering::Relaxed);
    }
    ctx.clients.lock().unwrap().retain(|c| c.id != cid);
    ctx.n_clients.fetch_sub(1, Ordering::Relaxed);
    ctx.touch_activity();
    drop(tx);
    let _ = h_writer.join();
}

fn send_json(tx: &mpsc::SyncSender<String>, v: &V) -> bool {
    let Ok(mut s) = serde_json::to_string(v) else {
        return false;
    };
    s.push('\n');
    tx.send(s).is_ok()
}

fn pack(res: Result<V>, id: Option<V>) -> V {
    let mut v = match res {
        Ok(data) => json!({"ok": true, "data": data}),
        Err(e) => {
            let (code, msg) = if let Some(f) = e.downcast_ref::<Failure>() {
                (f.0, f.1.clone())
            } else {
                ("internal", e.to_string())
            };
            json!({"ok": false, "code": code, "error": msg})
        }
    };
    if let Some(id_v) = id {
        v["id"] = id_v;
    }
    v
}

fn build_snapshot(ctx: &Arc<Context>) -> V {
    let state = ctx.audio.state().ok();
    let queue = ctx.audio.queue().ok();
    json!({
        "state": state,
        "queue": queue,
        "sources": ctx.sources.states(),
        "offline": ctx.net.is_offline(),
        "counts": {
            "local": ctx.sources.local.total(),
            "likes": ctx.bib.all_favorites().len(),
            "playlists": ctx.bib.list_lists().len(),
            "podcasts": ctx.bib.podcasts_subscribed().len(),
            "radios": ctx.bib.radios_saved().len(),
            "follows": ctx.bib.followed_artists().len()
        }
    })
}

fn dispatch(
    ctx: &Arc<Context>,
    op: &str,
    req: &V,
    id: Option<&V>,
    cancel: Option<&Arc<AtomicBool>>,
    tx_chunk: &mpsc::SyncSender<String>,
) -> Result<V> {
    let cancel_ref = cancel.map(Arc::as_ref);
    match op {
        "ping" => Ok(json!({"pong": true})),
        "snapshot" => Ok(build_snapshot(ctx)),
        "shutdown" => Ok(json!({"closing": true})),
        "sources_status" => Ok(json!({
            "offline": ctx.net.is_offline(),
            "sources": ctx.sources.states()
        })),
        "offline_mode" => {
            let v = req["offline"].as_bool().unwrap_or(false);
            ctx.net.pin_offline(v);
            if let Ok(st) = ctx.audio.state() {
                ctx.spread(&json!({"event": "state", "data": st}));
            }
            Ok(json!({"offline": ctx.net.is_offline()}))
        }

        // ── Playback ─────────────────────────────────────────────────────────
        "play_track" => {
            let track: Track = serde_json::from_value(req["track"].clone())
                .map_err(|_| failure("input", t("Missing song data")))?;
            let src_name = req["sourceName"]
                .as_str()
                .unwrap_or(&track.title)
                .to_string();
            let src_id = req["sourceId"].as_str().unwrap_or(&track.id).to_string();
            Ok(serde_json::to_value(
                ctx.audio.play_track(track, src_name, src_id)?,
            )?)
        }
        "play_list" => {
            let items: Vec<Track> = serde_json::from_value(req["items"].clone())
                .map_err(|_| failure("input", t("Invalid song list")))?;
            let start = req["start"].as_u64().unwrap_or(0) as usize;
            let src_name = req["sourceName"]
                .as_str()
                .unwrap_or_else(|| t("Playlist"))
                .to_string();
            let src_id = req["sourceId"].as_str().unwrap_or("").to_string();
            let shuffle = req["shuffle"].as_bool();
            Ok(serde_json::to_value(
                ctx.audio
                    .play_list(items, start, src_name, src_id, shuffle)?,
            )?)
        }
        "play_index" => {
            let idx = req["index"]
                .as_u64()
                .ok_or_else(|| failure("input", t("Missing queue index")))?
                as usize;
            Ok(serde_json::to_value(ctx.audio.play_index(idx)?)?)
        }
        "play_radio_seed" => {
            let seed: Track = serde_json::from_value(req["track"].clone())
                .map_err(|_| failure("input", t("Missing song to start radio")))?;
            let items = recommend::radio_from_song(&seed, &ctx.bib, &ctx.sources, 30, cancel_ref);
            let song = tr!("Radio from \"{song}\"", song = seed.title);
            let st = ctx.audio.play_list(
                items,
                0,
                song,
                format!("radio-seed:{}", seed.id),
                Some(false),
            )?;
            Ok(serde_json::to_value(st)?)
        }
        "pause" => Ok(serde_json::to_value(ctx.audio.pause()?)?),
        "resume" => Ok(serde_json::to_value(ctx.audio.resume()?)?),
        "toggle" => Ok(serde_json::to_value(ctx.audio.toggle()?)?),
        "stop" => Ok(serde_json::to_value(ctx.audio.stop()?)?),
        "next" => Ok(serde_json::to_value(ctx.audio.next()?)?),
        "prev" => Ok(serde_json::to_value(ctx.audio.previous()?)?),
        "seek" => {
            let pos = req["posMs"].as_u64().unwrap_or(0);
            Ok(serde_json::to_value(ctx.audio.skip(pos)?)?)
        }
        "seek_by" => {
            let delta = req["deltaMs"].as_i64().unwrap_or(0);
            Ok(serde_json::to_value(ctx.audio.skip_relative(delta)?)?)
        }
        "set_volume" => {
            let vol = req["volume"]
                .as_f64()
                .ok_or_else(|| failure("input", t("Missing volume (0.0 to 1.0)")))?;
            Ok(serde_json::to_value(ctx.audio.set_volume(vol)?)?)
        }
        "set_mute" => {
            let m = req["muted"].as_bool().unwrap_or(false);
            Ok(serde_json::to_value(ctx.audio.set_mute(m)?)?)
        }
        "set_shuffle" => {
            let s = req["shuffle"].as_bool().unwrap_or(false);
            Ok(serde_json::to_value(ctx.audio.set_shuffle(s)?)?)
        }
        "set_repeat" => {
            let r = req["repeat"].as_str().unwrap_or("off").to_string();
            Ok(serde_json::to_value(ctx.audio.set_repeat(r)?)?)
        }
        "set_rate" => {
            let r = req["rate"].as_f64().unwrap_or(1.0);
            Ok(serde_json::to_value(ctx.audio.set_speed(r)?)?)
        }

        // ── Audio avanzado (EQ, ReplayGain, fundido, salidas) ────────────────
        "get_audio_settings" => Ok(json!({
            "audio": ctx.bib.settings_audio(),
            "outputs": list_outputs(),
            "presets": ["flat", "rock", "pop", "electronic", "acoustic", "voices", "bass", "night"]
        })),
        "set_eq" => {
            let playing = ctx.bib.settings_audio();
            let enabled = req["enabled"].as_bool().unwrap_or(playing.eq_enabled);
            let preset = req["preset"]
                .as_str()
                .unwrap_or(&playing.eq_preset)
                .to_string();
            let bands: [f64; 10] = if let Some(arr) = req["bands"].as_array()
                && arr.len() == 10
            {
                let mut b = [0.0; 10];
                for (i, v) in arr.iter().enumerate() {
                    b[i] = v.as_f64().unwrap_or(0.0);
                }
                b
            } else if let Some(p) = req["preset"].as_str().and_then(equalizer_profile) {
                p
            } else {
                playing.eq_bands
            };
            Ok(serde_json::to_value(
                ctx.audio.set_equalizer(enabled, preset, bands)?,
            )?)
        }
        "set_replaygain" => {
            let playing = ctx.bib.settings_audio();
            let mode = req["mode"]
                .as_str()
                .unwrap_or(&playing.replay_gain)
                .to_string();
            let preamp = req["preamp"].as_f64().unwrap_or(playing.replay_gain_preamp);
            Ok(serde_json::to_value(
                ctx.audio.put_replaygain(mode, preamp)?,
            )?)
        }
        "set_crossfade" => {
            let ms = req["ms"].as_u64().unwrap_or(0) as u32;
            Ok(serde_json::to_value(ctx.audio.set_fade(ms)?)?)
        }
        "list_outputs" => Ok(json!({
            "current": ctx.bib.settings_audio().output,
            "outputs": list_outputs()
        })),
        "set_output" => {
            let dev = req["output"]
                .as_str()
                .or_else(|| req["device"].as_str())
                .unwrap_or("auto")
                .to_string();
            Ok(serde_json::to_value(ctx.audio.set_output(dev)?)?)
        }

        // ── Cola ─────────────────────────────────────────────────────────────
        "get_queue" => Ok(serde_json::to_value(ctx.audio.queue()?)?),
        "queue_add" => {
            let items: Vec<Track> = serde_json::from_value(req["items"].clone())
                .map_err(|_| failure("input", t("Invalid songs for queue")))?;
            let next = req["next"].as_bool().unwrap_or(false);
            Ok(serde_json::to_value(ctx.audio.queue_add(items, next)?)?)
        }
        "queue_remove" => {
            let idx = req["index"]
                .as_u64()
                .ok_or_else(|| failure("input", t("Missing index to remove")))?
                as usize;
            Ok(serde_json::to_value(ctx.audio.queue_remove(idx)?)?)
        }
        "queue_move" => {
            let from = req["from"]
                .as_u64()
                .ok_or_else(|| failure("input", t("Missing source position")))?
                as usize;
            let to = req["to"]
                .as_u64()
                .ok_or_else(|| failure("input", t("Missing destination")))?
                as usize;
            Ok(serde_json::to_value(ctx.audio.queue_relocate(from, to)?)?)
        }
        "queue_clear" => Ok(serde_json::to_value(ctx.audio.queue_clean()?)?),
        "queue_save_playlist" => {
            let name = req["name"].as_str().unwrap_or_else(|| t("Saved queue"));
            let q = ctx.audio.queue()?;
            let pl = ctx.bib.create_list(name, q.items)?;
            ctx.spread(&json!({"event": "library", "data": {"what": "playlists"}}));
            Ok(serde_json::to_value(pl)?)
        }

        // ── Progressive search across all sources ────────────────────────────
        "search" => {
            let q = req["q"].as_str().unwrap_or("").trim();
            if q.is_empty() {
                return Ok(json!({"query": "", "sourceErrors": []}));
            }
            let limit = req["limit"].as_u64().unwrap_or(15) as usize;
            let filter: Option<Vec<String>> = req["sources"].as_array().map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(ToString::to_string))
                    .collect()
            });
            let mut totals = HashMap::new();
            let errs = ctx
                .sources
                .search_in_all(q, filter.as_deref(), limit, cancel, |block| {
                    let n = block.songs.len()
                        + block.albums.len()
                        + block.artists.len()
                        + block.playlists.len()
                        + block.radios.len()
                        + block.podcasts.len();
                    totals.insert(block.source.clone(), n);
                    if let Some(id_v) = id {
                        let _ = send_json(tx_chunk, &json!({"id": id_v, "chunk": block}));
                    }
                });
            if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
                return Err(failure("cancelled", t("Search cancelled")));
            }
            Ok(json!({
                "query": q,
                "totals": totals,
                "sourceErrors": errs,
                "offline": ctx.net.is_offline()
            }))
        }

        // ── Meaningful home ──────────────────────────────────────────────────
        "home" => {
            let mixes = recommend::daily_mixes(&ctx.bib, &ctx.sources);
            let mixes_tar = recommend::mix_cards(&mixes);
            let forgotten = recommend::long_since_you_heard(&ctx.bib, &ctx.sources, 12);
            let ongoing: Vec<V> = ctx
                .bib
                .ongoing_episodes(8)
                .into_iter()
                .map(|(ep, pr)| json!({"track": ep, "progress": pr}))
                .collect();
            let news = ctx.bib.recent_episodes(12);
            let radios_saved = ctx.bib.radios_saved();
            let radios_dest = if !radios_saved.is_empty() {
                radios_saved
            } else if !ctx.net.is_offline() {
                ctx.sources
                    .radio
                    .explore(
                        &radio::FilterRadio {
                            order: "clickcount",
                            limit: 8,
                            ..Default::default()
                        },
                        cancel_ref,
                    )
                    .unwrap_or_default()
            } else {
                Vec::new()
            };
            let recent: Vec<Track> = ctx
                .bib
                .recent_history(12)
                .into_iter()
                .map(|e| e.track)
                .collect();
            let (added, _) = ctx.sources.local.list_tracks("", "recent", 0, 8);
            let (artists_loc, _) = ctx.sources.local.list_artists("", 0, 8);
            Ok(json!({
                "continuePodcasts": ongoing,
                "mixes": mixes_tar,
                "newEpisodes": news,
                "radios": radios_dest,
                "forgotten": forgotten,
                "recent": recent,
                "recentlyAdded": added,
                "playlists": ctx.bib.list_lists(),
                "followedArtists": ctx.bib.followed_artists(),
                "localArtists": artists_loc,
                "podcasts": ctx.bib.podcasts_subscribed().iter().map(|p| podcast::podcast_to_card(p, true)).collect::<Vec<_>>(),
                "offline": ctx.net.is_offline(),
                "sources": ctx.sources.states(),
                "localCount": ctx.sources.local.total()
            }))
        }

        // ── Open collections (artist, album, playlist, mix, podcast, URL) ────
        "open_artist" | "open_album" | "open_playlist" | "open_podcast" => {
            let kind = match op {
                "open_artist" => "artist",
                "open_album" => "album",
                "open_podcast" => "podcast",
                _ => "playlist",
            };
            let cid = req["targetId"]
                .as_str()
                .or_else(|| req["itemId"].as_str())
                .or_else(|| req["playlistId"].as_str())
                .or_else(|| req["podcastId"].as_str())
                .unwrap_or("");
            let source = req["source"].as_str().unwrap_or("");
            let uri = req["uri"].as_str().unwrap_or("");

            // Mezcla diaria local
            if cid.starts_with("mix:") {
                let mixes = recommend::daily_mixes(&ctx.bib, &ctx.sources);
                let m = mixes
                    .into_iter()
                    .find(|x| x.id == cid)
                    .ok_or_else(|| failure("missing", t("Mix not found")))?;
                return Ok(serde_json::to_value(m)?);
            }
            // User's own playlist
            if source == "own" || cid.starts_with("pl:") {
                let (pl, can_undo, can_redo) = ctx
                    .bib
                    .obtain_list(cid)
                    .ok_or_else(|| failure("missing", t("Playlist does not exist")))?;
                let total = pl.items.len();
                let cover = pl
                    .items
                    .iter()
                    .find(|i| !i.cover.is_empty())
                    .map(|i| i.cover.clone())
                    .unwrap_or_default();
                let det = CollectionDetail {
                    id: pl.id,
                    kind: "playlist".to_string(),
                    source: "own".to_string(),
                    title: pl.name,
                    subtitle: format!("{total} canciones"),
                    description: pl.description,
                    cover,
                    owned: true,
                    can_undo,
                    can_redo,
                    total,
                    tracks: pl.items,
                    ..Default::default()
                };
                return Ok(serde_json::to_value(det)?);
            }
            // Already subscribed podcast (instant response even offline)
            if kind == "podcast"
                && let Some(pod) = ctx
                    .bib
                    .search_podcast(if !cid.is_empty() { cid } else { uri })
            {
                let total = pod.episodes.len();
                let det = CollectionDetail {
                    id: pod.id,
                    kind: "podcast".to_string(),
                    source: "podcast".to_string(),
                    title: pod.title,
                    subtitle: pod.author,
                    description: pod.description,
                    cover: pod.cover,
                    uri: pod.feed_url,
                    followed: true,
                    total,
                    tracks: pod.episodes,
                    ..Default::default()
                };
                return Ok(json!({
                    "collection": det,
                    "progress": ctx.bib.all_progresses()
                }));
            }

            let src_name = if !source.is_empty() {
                source
            } else if cid.starts_with("local:") {
                "local"
            } else if cid.starts_with("podcast:") || kind == "podcast" {
                "podcast"
            } else {
                "line"
            };
            let f = ctx.sources.obtain(src_name).ok_or_else(|| {
                failure(
                    "source",
                    nakar_language::tr!("Unknown source: {name}", name = src_name),
                )
            })?;
            let mut det = f.open_files(kind, cid, uri, cancel_ref)?;
            if kind == "artist" {
                det.followed = ctx.bib.follows_artist(&det.id);
                if let Some(first) = det.tracks.first() {
                    det.similar = recommend::similar_in_machine(first, &ctx.bib, &ctx.sources, 8);
                }
            } else if kind == "podcast" {
                det.followed = ctx.bib.search_podcast(&det.id).is_some();
                return Ok(json!({
                    "collection": det,
                    "progress": ctx.bib.all_progresses()
                }));
            }
            Ok(serde_json::to_value(det)?)
        }
        "open_url" => {
            let url = req["url"].as_str().unwrap_or("").trim();
            if url.is_empty() {
                return Err(failure("input", t("Missing URL or path to open")));
            }
            if !url.starts_with("http://") && !url.starts_with("https://") {
                let list_tracks = ctx.sources.local.tracks_from_paths(&[url.to_string()]);
                if list_tracks.is_empty() {
                    return Err(failure("missing", t("No audio files found there")));
                }
                let total = list_tracks.len();
                return Ok(serde_json::to_value(CollectionDetail {
                    id: format!("local:open:{url}"),
                    kind: "playlist".to_string(),
                    source: "local".to_string(),
                    title: Path::new(url)
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_else(|| t("Local files").to_string()),
                    total,
                    tracks: list_tracks,
                    ..Default::default()
                })?);
            }
            // Try first if it looks like a podcast RSS feed
            if (url.contains("rss") || url.contains("feed") || url.ends_with(".xml"))
                && let Ok(pod) = ctx.sources.podcast.obtain_feed(url, false, cancel_ref)
            {
                let total = pod.episodes.len();
                return Ok(serde_json::to_value(CollectionDetail {
                    id: pod.id,
                    kind: "podcast".to_string(),
                    source: "podcast".to_string(),
                    title: pod.title,
                    subtitle: pod.author,
                    description: pod.description,
                    cover: pod.cover,
                    uri: pod.feed_url,
                    followed: ctx.bib.search_podcast(url).is_some(),
                    total,
                    tracks: pod.episodes,
                    ..Default::default()
                })?);
            }
            let det = ctx.sources.line.open_link(url, cancel_ref)?;
            Ok(serde_json::to_value(det)?)
        }

        // ── Radios ───────────────────────────────────────────────────────────
        "radio_browse" => {
            let q = req["q"].as_str().unwrap_or("");
            let country = req["country"].as_str().unwrap_or("");
            let language = req["language"].as_str().unwrap_or("");
            let tag = req["tag"].as_str().unwrap_or("");
            let order = req["order"].as_str().unwrap_or("clickcount");
            let limit = req["limit"].as_u64().unwrap_or(30) as usize;
            let stations = ctx.sources.radio.explore(
                &radio::FilterRadio {
                    q,
                    country,
                    language,
                    tag,
                    order,
                    limit,
                },
                cancel_ref,
            )?;
            Ok(json!({
                "stations": stations,
                "saved": ctx.bib.radios_saved()
            }))
        }
        "radio_facets" => Ok(serde_json::to_value(ctx.sources.radio.facets(cancel_ref)?)?),
        "radio_save" => {
            let station: Track = serde_json::from_value(req["station"].clone())
                .map_err(|_| failure("input", t("Invalid station data")))?;
            let saved = req["saved"].as_bool().unwrap_or(true);
            let res = ctx.bib.save_radio(station, saved);
            ctx.spread(&json!({"event": "library", "data": {"what": "radios"}}));
            Ok(json!({"saved": res}))
        }

        // ── Podcasts ─────────────────────────────────────────────────────────
        "podcast_subscribe" => {
            let url = req["url"]
                .as_str()
                .ok_or_else(|| failure("input", t("Missing podcast RSS URL")))?;
            let pod = ctx.sources.podcast.obtain_feed(url, true, cancel_ref)?;
            let (stored, fresh_ones) = ctx.bib.save_podcast(pod);
            ctx.spread(&json!({"event": "library", "data": {"what": "podcasts"}}));
            Ok(json!({"podcast": stored, "newEpisodes": fresh_ones}))
        }
        "podcast_unsubscribe" => {
            let pid = req["podcastId"]
                .as_str()
                .or_else(|| req["targetId"].as_str())
                .ok_or_else(|| failure("input", t("Missing podcast ID")))?;
            let ok = ctx.bib.remove_podcast(pid);
            ctx.spread(&json!({"event": "library", "data": {"what": "podcasts"}}));
            Ok(json!({"removed": ok}))
        }
        "podcast_refresh" => {
            let filter_id = req["podcastId"]
                .as_str()
                .or_else(|| req["targetId"].as_str());
            let list = ctx.bib.podcasts_subscribed();
            let mut updated = 0usize;
            let mut fresh_total = 0usize;
            let mut failures = Vec::new();
            for pod in list {
                if filter_id.is_some_and(|f| f != pod.id) {
                    continue;
                }
                match ctx
                    .sources
                    .podcast
                    .obtain_feed(&pod.feed_url, true, cancel_ref)
                {
                    Ok(fresh) => {
                        let (_, n) = ctx.bib.save_podcast(fresh);
                        updated += 1;
                        fresh_total += n;
                    }
                    Err(e) => {
                        failures.push(json!({
                            "podcast": pod.title,
                            "error": e.to_string()
                        }));
                    }
                }
            }
            ctx.spread(&json!({"event": "library", "data": {"what": "podcasts"}}));
            Ok(json!({
                "updated": updated,
                "newEpisodes": fresh_total,
                "errors": failures
            }))
        }
        "podcast_search" => {
            let q = req["q"].as_str().unwrap_or("");
            let lim = req["limit"].as_u64().unwrap_or(15) as usize;
            let items = ctx.sources.podcast.search_directory(q, lim, cancel_ref)?;
            Ok(json!({"podcasts": items}))
        }
        "podcast_progress" => {
            let pid = req["podcastId"].as_str().unwrap_or("");
            let eid = req["episodeId"]
                .as_str()
                .ok_or_else(|| failure("input", t("Missing episode")))?;
            let pos = req["posMs"].as_u64().unwrap_or(0);
            let dur = req["durMs"].as_u64().unwrap_or(0);
            let comp = req["completed"].as_bool();
            ctx.bib.save_episode_progress(pid, eid, pos, dur, comp);
            ctx.spread(&json!({"event": "library", "data": {"what": "podcasts"}}));
            Ok(json!({"saved": true}))
        }
        "podcast_chapters" => {
            let url = req["url"].as_str().unwrap_or("");
            let chaps = ctx.sources.podcast.load_chapters_json(url, cancel_ref)?;
            Ok(json!({"chapters": chaps}))
        }

        // ── Lyrics ───────────────────────────────────────────────────────────
        "get_lyrics" => {
            let title = req["title"].as_str().unwrap_or("");
            let artist = req["artist"].as_str().unwrap_or("");
            let album = req["album"].as_str().unwrap_or("");
            let dur_ms = req["durMs"].as_u64().unwrap_or(0);
            let path = req["path"].as_str();
            let res = ctx
                .lyrics
                .search(title, artist, album, dur_ms, path, cancel_ref);
            Ok(serde_json::to_value(res)?)
        }

        // ── User library and paginated local library ─────────────────────────
        "library_summary" => Ok(json!({
            "localCount": ctx.sources.local.total(),
            "likesCount": ctx.bib.all_favorites().len(),
            "playlists": ctx.bib.list_lists(),
            "followedArtists": ctx.bib.followed_artists(),
            "podcasts": ctx.bib.podcasts_subscribed().iter().map(|p| podcast::podcast_to_card(p, true)).collect::<Vec<_>>(),
            "radios": ctx.bib.radios_saved(),
            "localAlbums": ctx.sources.local.list_albums("", 0, 40).0,
            "localArtists": ctx.sources.local.list_artists("", 0, 40).0,
        })),
        "library_tracks" => {
            let section = req["section"].as_str().unwrap_or("local");
            let q = req["q"].as_str().unwrap_or("");
            let sort = req["sort"].as_str().unwrap_or("default");
            let offset = req["offset"].as_u64().unwrap_or(0) as usize;
            let limit = req["limit"].as_u64().unwrap_or(100) as usize;
            match section {
                "likes" => {
                    let (items, total) = ctx.bib.list_favorites(q, sort, offset, limit);
                    Ok(json!({"items": items, "total": total, "offset": offset, "limit": limit}))
                }
                "history" => {
                    let (items, total) = ctx.bib.history(q, offset, limit);
                    Ok(json!({"items": items, "total": total, "offset": offset, "limit": limit}))
                }
                "top" => {
                    let (items, total) = ctx.bib.most_played(q, offset, limit);
                    Ok(json!({"items": items, "total": total, "offset": offset, "limit": limit}))
                }
                _ => {
                    let (items, total) = ctx.sources.local.list_tracks(q, sort, offset, limit);
                    Ok(json!({"items": items, "total": total, "offset": offset, "limit": limit}))
                }
            }
        }
        "library_albums" => {
            let q = req["q"].as_str().unwrap_or("");
            let offset = req["offset"].as_u64().unwrap_or(0) as usize;
            let limit = req["limit"].as_u64().unwrap_or(60) as usize;
            let (items, total) = ctx.sources.local.list_albums(q, offset, limit);
            Ok(json!({"items": items, "total": total, "offset": offset, "limit": limit}))
        }
        "library_artists" => {
            let q = req["q"].as_str().unwrap_or("");
            let offset = req["offset"].as_u64().unwrap_or(0) as usize;
            let limit = req["limit"].as_u64().unwrap_or(60) as usize;
            let (items, total) = ctx.sources.local.list_artists(q, offset, limit);
            Ok(json!({"items": items, "total": total, "offset": offset, "limit": limit}))
        }
        "local_rescan" => {
            let total = ctx.sources.local.rescan();
            ctx.bib.sync_local_lists(&ctx.sources);
            ctx.spread(&json!({"event": "library", "data": {"what": "local"}}));
            Ok(json!({"total": total}))
        }
        "local_add_paths" => {
            let raw: Vec<String> = req["paths"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str().map(ToString::to_string))
                        .collect()
                })
                .unwrap_or_default();
            let mut paths = Vec::new();
            for r in raw {
                if let Some(json_path) = r.strip_prefix("with:") {
                    if let Ok(bytes) = fs::read(json_path)
                        && let Ok(list) = serde_json::from_slice::<Vec<String>>(&bytes)
                    {
                        paths.extend(list);
                    }
                    let _ = fs::remove_file(json_path);
                } else {
                    paths.push(r);
                }
            }
            let action = req["action"].as_str().unwrap_or("play");
            let list_tracks = ctx.sources.local.tracks_from_paths(&paths);
            if list_tracks.is_empty() {
                return Err(failure("missing", t("No supported audio files found")));
            }
            let count = list_tracks.len();
            match action {
                "queue" => {
                    let q = ctx.audio.queue_add(list_tracks, false)?;
                    Ok(json!({"added": count, "queue": q}))
                }
                "next" => {
                    let q = ctx.audio.queue_add(list_tracks, true)?;
                    Ok(json!({"added": count, "queue": q}))
                }
                "playlist" => {
                    let pid = req["playlistId"]
                        .as_str()
                        .ok_or_else(|| failure("input", t("Missing destination playlist")))?;
                    let (pl, n, u, r) = ctx.bib.list_add(pid, list_tracks)?;
                    ctx.spread(&json!({"event": "library", "data": {"what": "playlists"}}));
                    Ok(json!({"added": n, "playlist": pl, "canUndo": u, "canRedo": r}))
                }
                _ => {
                    let st = ctx.audio.play_list(
                        list_tracks,
                        0,
                        t("Added files").to_string(),
                        "drop".to_string(),
                        None,
                    )?;
                    Ok(json!({"added": count, "state": st}))
                }
            }
        }

        // ── Likes and follows ────────────────────────────────────────────────
        "toggle_like" => {
            let track: Track = serde_json::from_value(req["track"].clone())
                .map_err(|_| failure("input", t("Invalid song data")))?;
            let force = req["liked"].as_bool();
            let liked = ctx.bib.toggle_favorite(track, force);
            ctx.audio.refresh_favorites();
            ctx.spread(&json!({"event": "library", "data": {"what": "likes"}}));
            Ok(json!({"liked": liked}))
        }
        "toggle_follow" => {
            let kind = req["kind"].as_str().unwrap_or("artist");
            if kind == "podcast" {
                let url = req["url"]
                    .as_str()
                    .or_else(|| req["item"]["uri"].as_str())
                    .unwrap_or("");
                let pid = req["podcastId"]
                    .as_str()
                    .or_else(|| req["targetId"].as_str())
                    .or_else(|| req["item"]["id"].as_str())
                    .unwrap_or("");
                let ya = ctx
                    .bib
                    .search_podcast(if !pid.is_empty() { pid } else { url })
                    .is_some();
                let fresh = req["followed"].as_bool().unwrap_or(!ya);
                if fresh {
                    let pod = ctx.sources.podcast.obtain_feed(url, false, cancel_ref)?;
                    ctx.bib.save_podcast(pod);
                } else {
                    ctx.bib
                        .remove_podcast(if !pid.is_empty() { pid } else { url });
                }
                ctx.spread(&json!({"event": "library", "data": {"what": "podcasts"}}));
                return Ok(json!({"followed": fresh}));
            }
            let tar: Card = serde_json::from_value(req["item"].clone())
                .map_err(|_| failure("input", t("Invalid artist data")))?;
            let force = req["followed"].as_bool();
            let followed = ctx.bib.toggle_follow_artist(tar, force);
            ctx.spread(&json!({"event": "library", "data": {"what": "follows"}}));
            Ok(json!({"followed": followed}))
        }

        // ── Own playlists ────────────────────────────────────────────────────
        "playlists_list" => Ok(json!({"playlists": ctx.bib.list_lists()})),
        "playlist_create" => {
            let name = req["name"].as_str().unwrap_or("");
            let items: Vec<Track> = req
                .get("items")
                .and_then(|v| serde_json::from_value(v.clone()).ok())
                .unwrap_or_default();
            let pl = ctx.bib.create_list(name, items)?;
            ctx.spread(&json!({"event": "library", "data": {"what": "playlists"}}));
            Ok(serde_json::to_value(pl)?)
        }
        "playlist_rename" => {
            let pid = req["playlistId"]
                .as_str()
                .or_else(|| req["targetId"].as_str())
                .unwrap_or("");
            let name = req["name"].as_str().unwrap_or("");
            let pl = ctx.bib.rename_list(pid, name)?;
            ctx.spread(&json!({"event": "library", "data": {"what": "playlists"}}));
            Ok(serde_json::to_value(pl)?)
        }
        "playlist_delete" => {
            let pid = req["playlistId"]
                .as_str()
                .or_else(|| req["targetId"].as_str())
                .unwrap_or("");
            ctx.bib.delete_list(pid)?;
            ctx.spread(&json!({"event": "library", "data": {"what": "playlists"}}));
            Ok(json!({"deleted": true}))
        }
        "playlist_add" => {
            let pid = req["playlistId"]
                .as_str()
                .or_else(|| req["targetId"].as_str())
                .unwrap_or("");
            let items: Vec<Track> = serde_json::from_value(req["items"].clone())
                .map_err(|_| failure("input", t("Invalid songs")))?;
            let (pl, n, u, r) = ctx.bib.list_add(pid, items)?;
            ctx.spread(&json!({"event": "library", "data": {"what": "playlists"}}));
            Ok(json!({"playlist": pl, "added": n, "canUndo": u, "canRedo": r}))
        }
        "playlist_remove" => {
            let pid = req["playlistId"]
                .as_str()
                .or_else(|| req["targetId"].as_str())
                .unwrap_or("");
            let indexes: Vec<usize> = req["indexes"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_u64().map(|n| n as usize))
                        .collect()
                })
                .unwrap_or_default();
            let ids: Vec<String> = req["trackIds"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str().map(ToString::to_string))
                        .collect()
                })
                .unwrap_or_default();
            let (pl, u, r) = ctx.bib.list_remove(pid, &indexes, &ids)?;
            ctx.spread(&json!({"event": "library", "data": {"what": "playlists"}}));
            Ok(json!({"playlist": pl, "canUndo": u, "canRedo": r}))
        }
        "playlist_move" => {
            let pid = req["playlistId"]
                .as_str()
                .or_else(|| req["targetId"].as_str())
                .unwrap_or("");
            let from = req["from"].as_u64().unwrap_or(0) as usize;
            let to = req["to"].as_u64().unwrap_or(0) as usize;
            let (pl, u, r) = ctx.bib.list_relocate(pid, from, to)?;
            ctx.spread(&json!({"event": "library", "data": {"what": "playlists"}}));
            Ok(json!({"playlist": pl, "canUndo": u, "canRedo": r}))
        }
        "playlist_sort" => {
            let pid = req["playlistId"]
                .as_str()
                .or_else(|| req["targetId"].as_str())
                .unwrap_or("");
            let by = req["by"].as_str().unwrap_or("title");
            let (pl, u, r) = ctx.bib.list_sort(pid, by)?;
            ctx.spread(&json!({"event": "library", "data": {"what": "playlists"}}));
            Ok(json!({"playlist": pl, "canUndo": u, "canRedo": r}))
        }
        "playlist_undo" => {
            let pid = req["playlistId"]
                .as_str()
                .or_else(|| req["targetId"].as_str())
                .unwrap_or("");
            let (pl, u, r) = ctx.bib.list_undo(pid)?;
            ctx.spread(&json!({"event": "library", "data": {"what": "playlists"}}));
            Ok(json!({"playlist": pl, "canUndo": u, "canRedo": r}))
        }
        "playlist_redo" => {
            let pid = req["playlistId"]
                .as_str()
                .or_else(|| req["targetId"].as_str())
                .unwrap_or("");
            let (pl, u, r) = ctx.bib.list_redo(pid)?;
            ctx.spread(&json!({"event": "library", "data": {"what": "playlists"}}));
            Ok(json!({"playlist": pl, "canUndo": u, "canRedo": r}))
        }
        "playlist_export" => {
            let pid = req["playlistId"]
                .as_str()
                .or_else(|| req["targetId"].as_str())
                .unwrap_or("");
            let fmt = req["format"].as_str().unwrap_or("m3u");
            let to = req["to"]
                .as_str()
                .ok_or_else(|| failure("input", t("Missing export path")))?;
            let count = ctx.bib.export_list(pid, fmt, Path::new(to))?;
            Ok(json!({"exported": count, "path": to}))
        }
        "playlist_import" => {
            let path = req["path"]
                .as_str()
                .ok_or_else(|| failure("input", t("Missing playlist file to import")))?;
            let name = req["name"].as_str();
            let resolve = req["resolveOnline"].as_bool().unwrap_or(true);
            let (pl, matched, unresolved) = ctx.bib.import_list(
                Path::new(path),
                name,
                resolve,
                &ctx.sources,
                cancel_ref,
                |done, total, ok_n, miss_n, current| {
                    if let Some(id_v) = id {
                        let _ = send_json(
                            tx_chunk,
                            &json!({
                                "id": id_v,
                                "chunk": {
                                    "done": done,
                                    "total": total,
                                    "matched": ok_n,
                                    "unresolved": miss_n,
                                    "current": current
                                }
                            }),
                        );
                    }
                },
            )?;
            ctx.spread(&json!({"event": "library", "data": {"what": "playlists"}}));
            Ok(json!({
                "playlist": pl,
                "matched": matched,
                "unresolved": unresolved
            }))
        }

        // ── Recommendations and cover art ────────────────────────────────────
        "recommendations" => {
            let mixes = recommend::daily_mixes(&ctx.bib, &ctx.sources);
            let forgotten = recommend::long_since_you_heard(&ctx.bib, &ctx.sources, 20);
            Ok(json!({
                "mixes": recommend::mix_cards(&mixes),
                "forgotten": forgotten
            }))
        }
        "similar_tracks" => {
            let track: Track = serde_json::from_value(req["track"].clone())
                .map_err(|_| failure("input", t("Missing seed song")))?;
            let lim = req["limit"].as_u64().unwrap_or(15) as usize;
            let items = recommend::similar_in_machine(&track, &ctx.bib, &ctx.sources, lim);
            Ok(json!({"items": items}))
        }
        "cover_info" => {
            let src = req["source"]
                .as_str()
                .or_else(|| req["url"].as_str())
                .unwrap_or("");
            Ok(serde_json::to_value(ctx.net.obtain_artwork(src))?)
        }

        _ => Err(failure(
            "input",
            nakar_language::tr!("Unknown command: {op}", op = op),
        )),
    }
}

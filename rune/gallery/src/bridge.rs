//! Subprocess bridges to `nakar library photos`, `nakar library thumbnails`,
//! `nakar photo video`, `nakar photo data|rotate|adjust|edit`, `nakar trash`, and `wl-copy`.
use crate::App;
use crate::model::{ExifData, PhotoItem, TrackInfo};
use nakar_kit::words::say;
use rune::{AppHandle, Pixels};
use serde_json::{Value, json};
use std::{
    collections::HashSet,
    env, fs,
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
    process::{Child, ChildStdin, Command, Stdio},
    sync::mpsc,
    thread,
};

fn nakar_bin() -> std::ffi::OsString {
    env::var_os("NAKAR_BIN").unwrap_or_else(|| "nakar".into())
}

pub struct LibraryWatcher {
    child: Option<Child>,
}

impl LibraryWatcher {
    pub fn spawn(handle: AppHandle<App>) -> Option<Self> {
        let mut child = Command::new(nakar_bin())
            .args(["library", "photos", "--watch"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        let stdout = child.stdout.take()?;
        thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                let Ok(v) = serde_json::from_str::<Value>(&line) else { continue };
                let Some(arr) = v.get("items").and_then(Value::as_array) else { continue };
                let is_final = v.get("final").and_then(Value::as_bool).unwrap_or(false);
                let items: Vec<PhotoItem> = arr
                    .iter()
                    .filter_map(|x| serde_json::from_value::<PhotoItem>(x.clone()).ok())
                    .collect();
                handle.update(move |s, tx| s.on_library_update(items, is_final, tx));
            }
            handle.update(|s, _| s.lib_ready = true);
        });
        Some(Self { child: Some(child) })
    }
}

impl Drop for LibraryWatcher {
    fn drop(&mut self) {
        if let Some(mut c) = self.child.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }
}

pub struct ThumbService {
    tx: mpsc::Sender<String>,
    asked: HashSet<String>,
    child: Option<Child>,
}

impl ThumbService {
    pub fn spawn(handle: AppHandle<App>) -> Option<Self> {
        let mut child = Command::new(nakar_bin())
            .args(["library", "thumbnails"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        let mut stdin = child.stdin.take()?;
        let stdout = child.stdout.take()?;
        let (tx, rx) = mpsc::channel::<String>();
        thread::spawn(move || {
            while let Ok(line) = rx.recv() {
                if writeln!(stdin, "{line}").is_err() || stdin.flush().is_err() {
                    break;
                }
            }
        });
        thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                let Ok(v) = serde_json::from_str::<Value>(&line) else { continue };
                let path = v.get("path").and_then(Value::as_str).unwrap_or("").to_string();
                let thumb = v.get("thumb").and_then(Value::as_str).unwrap_or("").to_string();
                if path.is_empty() { continue; }
                handle.update(move |s, _| s.on_thumb_ready(path, thumb));
            }
        });
        Some(Self {
            tx,
            asked: HashSet::new(),
            child: Some(child),
        })
    }

    pub fn request(&mut self, key: String, path: &str) {
        if !self.asked.insert(key) {
            return;
        }
        if let Ok(line) = serde_json::to_string(path) {
            let _ = self.tx.send(line);
        }
    }

    pub fn forget_prefix(&mut self, path: &str) {
        self.asked.retain(|k| !k.starts_with(path));
    }
}

impl Drop for ThumbService {
    fn drop(&mut self) {
        if let Some(mut c) = self.child.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }
}

pub enum VideoEvent {
    Loaded {
        path: String,
        dur_ms: i64,
        w: u32,
        h: u32,
        audio: Vec<TrackInfo>,
        subs: Vec<TrackInfo>,
    },
    State {
        playing: bool,
    },
    Position {
        pos_ms: i64,
        dur_ms: i64,
    },
    Sub {
        text: String,
        end_ms: Option<i64>,
    },
    Eos {
        path: String,
    },
    Error {
        path: String,
        msg: String,
    },
}

pub struct VideoEngine {
    tx: mpsc::Sender<String>,
    frame_dir: PathBuf,
    pub frame: Pixels,
    child: Option<Child>,
}

impl VideoEngine {
    pub fn spawn(handle: AppHandle<App>) -> Option<Self> {
        let base = env::var_os("XDG_RUNTIME_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(env::temp_dir);
        let frame_dir = base.join(format!("nakar-gallery-vid-{}", std::process::id()));
        let _ = fs::create_dir_all(&frame_dir);
        let frame = Pixels::new();

        let mut child = Command::new(nakar_bin())
            .args([
                "photo",
                "video",
                "--frame-dir",
                &frame_dir.to_string_lossy(),
                "--max-side",
                "1280",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;

        let mut stdin: ChildStdin = child.stdin.take()?;
        let stdout = child.stdout.take()?;
        let (tx, rx) = mpsc::channel::<String>();
        thread::spawn(move || {
            while let Ok(line) = rx.recv() {
                if writeln!(stdin, "{line}").is_err() || stdin.flush().is_err() {
                    break;
                }
            }
        });

        let fdir_reader = frame_dir.clone();
        let px_reader = frame.clone();
        thread::spawn(move || {
            let mut last_dims = (0u32, 0u32);
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                let Ok(v) = serde_json::from_str::<Value>(&line) else { continue };
                match v.get("event").and_then(Value::as_str).unwrap_or("") {
                    "frame" => {
                        let w = v.get("w").and_then(Value::as_u64).unwrap_or(0) as u32;
                        let h = v.get("h").and_then(Value::as_u64).unwrap_or(0) as u32;
                        let slot = v.get("slot").and_then(Value::as_u64).unwrap_or(0);
                        if w == 0 || h == 0 { continue; }
                        let slot_path = fdir_reader.join(format!("slot{slot}.rgba"));
                        if let Ok(bytes) = fs::read(&slot_path)
                            && bytes.len() == (w as usize) * (h as usize) * 4
                        {
                            px_reader.set(w, h, bytes);
                            if (w, h) != last_dims {
                                last_dims = (w, h);
                                handle.update(move |s, _| {
                                    s.vid_w = w;
                                    s.vid_h = h;
                                });
                            }
                        }
                    }
                    "loaded" => {
                        let path = v.get("path").and_then(Value::as_str).unwrap_or("").to_string();
                        let dur_ms = v.get("dur").and_then(Value::as_i64).unwrap_or(0);
                        let w = v.get("w").and_then(Value::as_u64).unwrap_or(0) as u32;
                        let h = v.get("h").and_then(Value::as_u64).unwrap_or(0) as u32;
                        let parse_tracks = |key: &str| -> Vec<TrackInfo> {
                            v.get(key)
                                .and_then(Value::as_array)
                                .map(|arr| {
                                    arr.iter()
                                        .map(|t| TrackInfo {
                                            index: t.get("index").and_then(Value::as_i64).unwrap_or(0) as i32,
                                            title: t.get("title").and_then(Value::as_str).unwrap_or("").to_string(),
                                            lang: t.get("lang").and_then(Value::as_str).unwrap_or("").to_string(),
                                        })
                                        .collect()
                                })
                                .unwrap_or_default()
                        };
                        let audio = parse_tracks("audio");
                        let subs = parse_tracks("subs");
                        handle.update(move |s, tx| s.on_video_event(VideoEvent::Loaded { path, dur_ms, w, h, audio, subs }, tx));
                    }
                    "state" => {
                        let st = v.get("state").and_then(Value::as_str).unwrap_or("");
                        let playing = st == "playing";
                        handle.update(move |s, tx| s.on_video_event(VideoEvent::State { playing }, tx));
                    }
                    "position" => {
                        let pos_ms = v.get("pos").and_then(Value::as_i64).unwrap_or(0);
                        let dur_ms = v.get("dur").and_then(Value::as_i64).unwrap_or(0);
                        handle.update(move |s, tx| s.on_video_event(VideoEvent::Position { pos_ms, dur_ms }, tx));
                    }
                    "sub" => {
                        let text = v.get("text").and_then(Value::as_str).unwrap_or("").to_string();
                        let end_ms = v.get("end").and_then(Value::as_i64);
                        handle.update(move |s, tx| s.on_video_event(VideoEvent::Sub { text, end_ms }, tx));
                    }
                    "eos" => {
                        let path = v.get("path").and_then(Value::as_str).unwrap_or("").to_string();
                        handle.update(move |s, tx| s.on_video_event(VideoEvent::Eos { path }, tx));
                    }
                    "error" => {
                        let path = v.get("path").and_then(Value::as_str).unwrap_or("").to_string();
                        let msg = v.get("msg").and_then(Value::as_str).unwrap_or("").to_string();
                        handle.update(move |s, tx| s.on_video_event(VideoEvent::Error { path, msg }, tx));
                    }
                    _ => {}
                }
            }
        });

        Some(Self {
            tx,
            frame_dir,
            frame,
            child: Some(child),
        })
    }

    fn send(&self, val: Value) {
        if let Ok(line) = serde_json::to_string(&val) {
            let _ = self.tx.send(line);
        }
    }

    pub fn load(&self, path: &str, play: bool, pos_ms: i64, looping: bool) {
        self.send(json!({ "do": "load", "path": path, "play": play, "pos": pos_ms.max(0), "loop": looping }));
    }
    pub fn play(&self) { self.send(json!({ "do": "play" })); }
    pub fn pause(&self) { self.send(json!({ "do": "pause" })); }
    pub fn stop(&self) { self.send(json!({ "do": "stop" })); }
    pub fn seek(&self, pos_ms: i64) { self.send(json!({ "do": "seek", "pos": pos_ms.max(0) })); }
    pub fn volume(&self, v: f64, muted: bool) { self.send(json!({ "do": "volume", "v": v, "muted": muted })); }
    pub fn rate(&self, r: f64) { self.send(json!({ "do": "rate", "r": r })); }
    pub fn audio(&self, track: i32) { self.send(json!({ "do": "audio", "track": track })); }
    pub fn sub(&self, track: i32) { self.send(json!({ "do": "sub", "track": track })); }
    pub fn set_loop(&self, on: bool) { self.send(json!({ "do": "loop", "on": on })); }
}

impl Drop for VideoEngine {
    fn drop(&mut self) {
        self.send(json!({ "do": "quit" }));
        if let Some(mut c) = self.child.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
        let _ = fs::remove_dir_all(&self.frame_dir);
    }
}

pub fn read_exif(path: String, handle: AppHandle<App>) {
    thread::spawn(move || {
        let out = Command::new(nakar_bin())
            .args(["photo", "data", &path])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .output();
        let mut data = ExifData::default();
        if let Ok(o) = out
            && let Ok(v) = serde_json::from_slice::<Value>(&o.stdout)
        {
            if let Some(arr) = v.get("rows").and_then(Value::as_array) {
                for r in arr {
                    if let (Some(k), Some(val)) = (
                        r.get(0).and_then(Value::as_str),
                        r.get(1).and_then(Value::as_str),
                    ) {
                        data.rows.push((k.to_string(), val.to_string()));
                    }
                }
            }
            if let Some(gps) = v.get("gps").and_then(Value::as_array)
                && let (Some(lat), Some(lon)) = (
                    gps.first().and_then(Value::as_f64),
                    gps.get(1).and_then(Value::as_f64),
                )
            {
                // untranslated: external map link template
                data.map_url = format!(
                    "https://www.openstreetmap.org/?mlat={lat}&mlon={lon}#map=16/{lat}/{lon}"
                );
            }
        }
        handle.update(move |s, _| {
            if s.current_item().is_some_and(|i| i.path == path) {
                s.exif = data;
                s.exif_loading = false;
            }
        });
    });
}

pub fn run_rotate(path: String, ops: Vec<String>, handle: AppHandle<App>) {
    thread::spawn(move || {
        let mut cmd = Command::new(nakar_bin());
        cmd.args(["photo", "rotate", &path]);
        for op in &ops {
            cmd.arg(op);
        }
        let code = cmd
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map_or(2, |s| s.code().unwrap_or(2));
        handle.update(move |s, tx| s.on_rotate_done(path, ops, code, tx));
    });
}

pub fn run_adjust(path: String, json_str: String, copy: bool, handle: AppHandle<App>) {
    thread::spawn(move || {
        let mut cmd = Command::new(nakar_bin());
        cmd.args(["photo", "adjust", &path, &json_str]);
        if copy {
            cmd.arg("--copy");
        }
        let out = cmd
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .output();
        let (code, saved_path) = match out {
            Ok(o) => (
                o.status.code().unwrap_or(2),
                String::from_utf8_lossy(&o.stdout).trim().to_string(),
            ),
            Err(_) => (2, String::new()),
        };
        let final_path = if saved_path.is_empty() { path } else { saved_path };
        handle.update(move |s, tx| s.on_adjust_done(final_path, copy, code, tx));
    });
}

pub fn run_satty(path: String, handle: AppHandle<App>) {
    thread::spawn(move || {
        let code = Command::new(nakar_bin())
            .args(["photo", "edit", &path])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map_or(2, |s| s.code().unwrap_or(2));
        handle.update(move |s, tx| {
            if code == 0 || code == 5 {
                s.bump_reload(&path);
                s.notice(say("Saved · previous version moved to Trash"), false);
                s.sync_viewer_list(tx);
            } else if code == 3 {
                s.notice(say("Can't open this file"), true);
            }
        });
    });
}

pub fn trash_paths(paths: Vec<String>, handle: AppHandle<App>) {
    thread::spawn(move || {
        let mut cmd = Command::new(nakar_bin());
        cmd.args(["trash", "put"]);
        for p in &paths {
            cmd.arg(p);
        }
        let code = cmd
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map_or(2, |s| s.code().unwrap_or(2));
        handle.update(move |s, tx| s.on_trash_done(paths, code, tx));
    });
}

pub fn undo_trash(batch: Vec<String>, handle: AppHandle<App>) {
    thread::spawn(move || {
        let mut restored = Vec::new();
        let mut conflict = false;
        let mut failed = false;
        for p in batch {
            let code = Command::new(nakar_bin())
                .args(["trash", "undo", &p])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .map_or(2, |s| s.code().unwrap_or(2));
            if code == 0 {
                restored.push(p);
            } else if code == 4 {
                conflict = true;
            } else {
                failed = true;
            }
        }
        handle.update(move |s, tx| s.on_undo_done(restored, conflict, failed, tx));
    });
}

pub fn rename_file(from: String, new_stem: String, handle: AppHandle<App>) {
    thread::spawn(move || {
        let p = Path::new(&from);
        let dir = p.parent().unwrap_or_else(|| Path::new("."));
        let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("");
        let target_name = if ext.is_empty() {
            new_stem.clone()
        } else {
            format!("{new_stem}.{ext}")
        };
        let to = dir.join(&target_name);
        let to_str = to.to_string_lossy().into_owned();
        let res = if to == p {
            Ok(())
        } else if to.exists() {
            Err("exists") // untranslated
        } else {
            fs::rename(p, &to).map_err(|_| "io") // untranslated
        };
        handle.update(move |s, tx| s.on_rename_done(from, to_str, res.is_ok(), res.err() == Some("exists"), tx));
    });
}

pub fn copy_image_bytes(path: String) {
    thread::spawn(move || {
        let Ok(bytes) = fs::read(&path) else { return };
        let Ok(mut child) = Command::new("wl-copy")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        else {
            return;
        };
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(&bytes);
        }
        let _ = child.wait();
    });
}

pub fn copy_uri_list(paths: Vec<String>) {
    thread::spawn(move || {
        let payload: String = paths
            .iter()
            .map(|p| format!("file://{p}\r\n")) // untranslated
            .collect();
        let Ok(mut child) = Command::new("wl-copy")
            .args(["-t", "text/uri-list"])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        else {
            return;
        };
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(payload.as_bytes());
        }
        let _ = child.wait();
    });
}

pub fn set_wallpaper(path: &str) {
    nakar_kit::state::nakar(&["background", path]);
}

pub fn reveal_file(path: &str) {
    nakar_kit::state::nakar(&["show", path]);
}

pub fn open_url(url: &str) {
    let url = url.to_string();
    thread::spawn(move || {
        let _ = Command::new("xdg-open")
            .arg(&url)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    });
}

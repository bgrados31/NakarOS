//! Subprocess bridges to `nakar` CLI: GStreamer playback (`nakar audio play`),
//! library watcher (`nakar library music --watch`), MPRIS2 (`nakar audio mpris`),
//! playlists, lyrics, cover artwork, tag editor, Trash + Undo, and Show in folder.
use crate::{
    App,
    model::{LyricsData, LyricsLine, Song, TagInfo, UserList},
};
use nakar_kit::words::say;
use rune::AppHandle;
use serde_json::{Value, json};
use std::{
    env,
    io::{BufRead, BufReader, Write},
    process::{Child, ChildStdin, Command, Stdio},
    sync::{Arc, Mutex},
    thread,
};

fn nakar_bin() -> std::ffi::OsString {
    env::var_os("NAKAR_BIN").unwrap_or_else(|| "nakar".into())
}

pub fn mpris_disabled() -> bool {
    env::var("NAKAR_MUSIC_NO_MPRIS").is_ok_and(|v| v == "1")
}

/// Persistent bidirectional handle to `nakar audio play`.
pub struct PlayEngine {
    stdin: Arc<Mutex<ChildStdin>>,
    child: Mutex<Child>,
}

impl PlayEngine {
    pub fn start(handle: AppHandle<App>) -> std::io::Result<Self> {
        let mut child = Command::new(nakar_bin())
            .args(["audio", "play"]) // untranslated
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let to = child.stdin.take().unwrap();
        let from = child.stdout.take().unwrap();
        thread::spawn(move || {
            for line in BufReader::new(from).lines().map_while(Result::ok) {
                let Ok(v) = serde_json::from_str::<Value>(&line) else { continue };
                handle.update(move |s: &mut App, tx| s.on_play_event(&v, tx));
            }
        });
        Ok(Self {
            stdin: Arc::new(Mutex::new(to)),
            child: Mutex::new(child),
        })
    }

    pub fn send(&self, val: Value) {
        if let Ok(mut to) = self.stdin.lock() {
            let _ = writeln!(to, "{val}").and_then(|()| to.flush());
        }
    }

    pub fn load(&self, path: &str, play: bool, pos_ms: i64) {
        self.send(json!({ "do": "load", "path": path, "play": play, "pos": pos_ms.max(0) })); // untranslated
    }

    pub fn play(&self) {
        self.send(json!({ "do": "play" })); // untranslated
    }

    pub fn pause(&self) {
        self.send(json!({ "do": "pause" })); // untranslated
    }

    pub fn stop(&self) {
        self.send(json!({ "do": "stop" })); // untranslated
    }

    pub fn seek(&self, pos_ms: i64) {
        self.send(json!({ "do": "seek", "pos": pos_ms.max(0) })); // untranslated
    }

    pub fn volume(&self, vol: f64, muted: bool) {
        self.send(json!({ "do": "volume", "v": vol.clamp(0.0, 1.5), "muted": muted })); // untranslated
    }

    pub fn rate(&self, r: f64) {
        self.send(json!({ "do": "rate", "r": r.clamp(0.5, 2.5) })); // untranslated
    }
}

impl Drop for PlayEngine {
    fn drop(&mut self) {
        self.send(json!({ "do": "quit" })); // untranslated
        if let Ok(c) = self.child.get_mut() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }
}

/// Persistent watcher for `nakar library music --watch`.
pub struct LibraryWatcher {
    child: Mutex<Child>,
}

impl LibraryWatcher {
    pub fn start(handle: AppHandle<App>) -> std::io::Result<Self> {
        let mut child = Command::new(nakar_bin())
            .args(["library", "music", "--watch"]) // untranslated
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let from = child.stdout.take().unwrap();
        thread::spawn(move || {
            for line in BufReader::new(from).lines().map_while(Result::ok) {
                let Ok(v) = serde_json::from_str::<Value>(&line) else { continue };
                let Some(arr) = v["items"].as_array() else { continue };
                let items: Vec<Song> = arr
                    .iter()
                    .filter_map(|it| serde_json::from_value::<Song>(it.clone()).ok())
                    .collect();
                let is_final = v["final"] == true;
                handle.update(move |s: &mut App, _| s.on_library_scan(items, is_final));
            }
        });
        Ok(Self { child: Mutex::new(child) })
    }
}

impl Drop for LibraryWatcher {
    fn drop(&mut self) {
        if let Ok(c) = self.child.get_mut() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }
}

/// Persistent lazy bridge for `nakar audio mpris`.
pub struct MprisBridge {
    stdin: Arc<Mutex<ChildStdin>>,
    child: Mutex<Child>,
}

impl MprisBridge {
    pub fn start(handle: AppHandle<App>) -> std::io::Result<Self> {
        let mut child = Command::new(nakar_bin())
            .args(["audio", "mpris", &say("Player"), "org.nakar.player"]) // untranslated
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let to = child.stdin.take().unwrap();
        let from = child.stdout.take().unwrap();
        thread::spawn(move || {
            for line in BufReader::new(from).lines().map_while(Result::ok) {
                let Ok(v) = serde_json::from_str::<Value>(&line) else { continue };
                handle.update(move |s: &mut App, tx| s.on_mpris_cmd(&v, tx));
            }
        });
        Ok(Self {
            stdin: Arc::new(Mutex::new(to)),
            child: Mutex::new(child),
        })
    }

    pub fn send(&self, patch: Value) {
        if let Ok(mut to) = self.stdin.lock() {
            let _ = writeln!(to, "{patch}").and_then(|()| to.flush());
        }
    }
}

impl Drop for MprisBridge {
    fn drop(&mut self) {
        if let Ok(c) = self.child.get_mut() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }
}

fn run_nakar(args: &[String]) -> Option<(i32, String)> {
    let out = Command::new(nakar_bin()).args(args).output().ok()?;
    let code = out.status.code().unwrap_or(1);
    let txt = String::from_utf8_lossy(&out.stdout).into_owned();
    Some((code, txt))
}

pub fn load_lists(handle: AppHandle<App>) {
    thread::spawn(move || {
        let Some((0, raw)) = run_nakar(&["library".into(), "lists".into()]) else { // untranslated
            handle.update(|s: &mut App, _| s.on_lists_loaded(Vec::new()));
            return;
        };
        let parsed: Value = serde_json::from_str(&raw).unwrap_or_default();
        let mut out = Vec::new();
        if let Some(arr) = parsed["lists"].as_array() {
            for entry in arr {
                let mut l: UserList = serde_json::from_value(entry.clone()).unwrap_or_default();
                if l.name.is_empty() { continue; }
                if let Some((0, lr)) = run_nakar(&["library".into(), "list".into(), l.name.clone()]) // untranslated
                    && let Ok(lv) = serde_json::from_str::<Value>(&lr)
                {
                    l.items = lv["items"]
                        .as_array()
                        .map(|xs| xs.iter().filter_map(|x| x.as_str().map(str::to_owned)).collect())
                        .unwrap_or_default();
                }
                out.push(l);
            }
        }
        handle.update(move |s: &mut App, _| s.on_lists_loaded(out));
    });
}

pub fn save_list(handle: AppHandle<App>, name: String, paths: Vec<String>, toast_ok: Option<String>) {
    thread::spawn(move || {
        let mut args = vec!["library".into(), "list-save".into(), name]; // untranslated
        args.extend(paths);
        let ok = run_nakar(&args).is_some_and(|(c, _)| c == 0);
        handle.update(move |s: &mut App, _| {
            if ok {
                if let Some(msg) = toast_ok {
                    s.say_msg(msg, false);
                }
            } else {
                s.say_msg(say("Couldn't save playlist"), true);
            }
            s.refresh_lists();
        });
    });
}

pub fn rename_list(handle: AppHandle<App>, old_name: String, new_name: String) {
    thread::spawn(move || {
        let args = vec!["library".into(), "list-name".into(), old_name, new_name]; // untranslated
        let ok = run_nakar(&args).is_some_and(|(c, _)| c == 0);
        handle.update(move |s: &mut App, _| {
            if !ok {
                s.say_msg(say("A playlist with that name already exists"), true);
            }
            s.refresh_lists();
        });
    });
}

pub fn delete_list(handle: AppHandle<App>, name: String) {
    thread::spawn(move || {
        let args = vec!["library".into(), "list-delete".into(), name]; // untranslated
        let ok = run_nakar(&args).is_some_and(|(c, _)| c == 0);
        handle.update(move |s: &mut App, _| {
            if ok {
                s.say_msg(say("Playlist removed · moved to Trash"), false);
            } else {
                s.say_msg(say("Couldn't remove"), true);
            }
            s.refresh_lists();
        });
    });
}

pub fn load_lyrics(handle: AppHandle<App>, path: String, seq: u64) {
    thread::spawn(move || {
        let mut data = LyricsData::default();
        if let Some((0, raw)) = run_nakar(&["audio".into(), "lyrics".into(), path.clone()]) // untranslated
            && let Ok(v) = serde_json::from_str::<Value>(&raw)
        {
            data.sync = v["sync"] == true;
            data.lines = v["lines"]
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .map(|l| LyricsLine {
                            t: l["t"].as_i64().unwrap_or(0),
                            text: l["text"].as_str().unwrap_or("").to_owned(),
                        })
                        .collect()
                })
                .unwrap_or_default();
        }
        data.ready = true;
        handle.update(move |s: &mut App, _| s.on_lyrics_loaded(seq, path, data));
    });
}

pub fn load_artwork(handle: AppHandle<App>, path: String, cache_path: String, seq: u64, force_wipe: bool) {
    thread::spawn(move || {
        if force_wipe {
            let _ = std::fs::remove_file(&cache_path);
        }
        let found = run_nakar(&["audio".into(), "artwork".into(), path.clone(), cache_path]) // untranslated
            .and_then(|(c, txt)| (c == 0).then(|| txt.trim().to_owned()))
            .filter(|p| !p.is_empty())
            .unwrap_or_default();
        handle.update(move |s: &mut App, _| s.on_artwork_loaded(seq, path, found));
    });
}

pub fn read_tags(handle: AppHandle<App>, path: String, seq: u64) {
    thread::spawn(move || {
        let mut info = TagInfo { ok: false, msg: say("can't read"), ..Default::default() };
        if let Some((_, raw)) = run_nakar(&["audio".into(), "labels".into(), "read".into(), path.clone()]) // untranslated
            && let Some(line) = raw.lines().rev().find(|l| !l.trim().is_empty())
            && let Ok(v) = serde_json::from_str::<Value>(line)
        {
            info.ok = v["ok"] == true;
            info.msg = v["msg"].as_str().unwrap_or("").to_owned();
            info.title = v["title"].as_str().unwrap_or("").to_owned();
            info.artist = v["artist"].as_str().unwrap_or("").to_owned();
            info.album = v["album"].as_str().unwrap_or("").to_owned();
            info.date = v["date"].as_str().unwrap_or("").to_owned();
            info.track = v["track"].as_str().unwrap_or("").to_owned();
            info.genre = v["genre"].as_str().unwrap_or("").to_owned();
            info.cover = v["cover"] == true;
            info.cover_ok = v["coverOk"] == true;
        }
        handle.update(move |s: &mut App, _| s.on_tags_read(seq, path, info));
    });
}

pub fn write_tags(handle: AppHandle<App>, path: String, want: Value) {
    thread::spawn(move || {
        let payload = want.to_string();
        let (mut ok, mut msg) = (false, say("couldn't save"));
        if let Some((_, raw)) = run_nakar(&["audio".into(), "labels".into(), "write".into(), path.clone(), payload]) // untranslated
            && let Some(line) = raw.lines().rev().find(|l| !l.trim().is_empty())
            && let Ok(v) = serde_json::from_str::<Value>(line)
        {
            ok = v["ok"] == true;
            msg = v["msg"].as_str().unwrap_or(&msg).to_owned();
        }
        handle.update(move |s: &mut App, _| s.on_tags_written(path, ok, msg));
    });
}

pub fn trash_put(handle: AppHandle<App>, paths: Vec<String>) {
    thread::spawn(move || {
        let mut args = vec!["trash".into(), "put".into()]; // untranslated
        args.extend(paths.clone());
        let ok = run_nakar(&args).is_some_and(|(c, _)| c == 0);
        let msg = if ok {
            if paths.len() > 1 {
                nakar_kit::words::fill("%1 moved to Trash · Ctrl+Z to undo", &[&paths.len().to_string()])
            } else {
                say("Moved to Trash · Ctrl+Z to undo")
            }
        } else if paths.len() > 1 {
            say("Couldn't delete all items")
        } else {
            say("Couldn't move to Trash")
        };
        handle.update(move |s: &mut App, _| s.on_trashed(paths, ok, msg));
    });
}

pub fn trash_undo(handle: AppHandle<App>, paths: Vec<String>) {
    thread::spawn(move || {
        let mut worst = 0;
        for p in &paths {
            let code = run_nakar(&["trash".into(), "undo".into(), p.clone()]) // untranslated
                .map_or(1, |(c, _)| c);
            if code > worst {
                worst = code;
            }
        }
        handle.update(move |s: &mut App, _| s.on_trash_undone(worst, paths));
    });
}

pub fn reveal_file(path: &str) {
    let _ = Command::new(nakar_bin())
        .args(["show", path]) // untranslated
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

pub fn come_up() {
    let _ = Command::new(nakar_bin())
        .args(["app", "player"]) // untranslated
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

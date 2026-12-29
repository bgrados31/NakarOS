//! Subprocess bridges to `nakar files`, `nakar photo video`, `nakar audio play`, `nakar recent`,
//! `nakar terminal`, `nakar background`, `nakar photo edit`, `wl-copy`/`wl-paste`, and `inotify` watchers.
use crate::App;
use crate::model::{
    DriveInfo, FileEntry, FolderSizeInfo, QuickPeek, SpaceEntry, SpaceGroup, SpaceResult,
    TransferItem, file_url, from_url, parent_dir, xdg_config_home, xdg_data_home,
    xdg_state_home,
};
use chrono::Local;
use inotify::{Inotify, WatchDescriptor, WatchMask};
use nakar_kit::words::say;
use rune::{AppHandle, Pixels};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    env,
    ffi::OsString,
    fs,
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
    process::{Child, ChildStdin, Command, Stdio},
    sync::{Arc, Mutex, mpsc},
    thread,
    time::UNIX_EPOCH,
};

pub fn nakar_bin() -> OsString {
    env::var_os("NAKAR_BIN").unwrap_or_else(|| "nakar".into()) // untranslated
}

pub fn now_ms() -> i64 {
    Local::now().timestamp_millis()
}

/// Lists a real directory synchronously (including broken symlinks skipped by Qt's FolderListModel).
pub fn read_real_dir(dir: &str, show_hidden: bool) -> (Vec<FileEntry>, bool) {
    let Ok(rd) = fs::read_dir(dir) else {
        return (Vec::new(), false);
    };
    let mut out = Vec::new();
    for entry in rd.flatten() {
        let fname = entry.file_name().to_string_lossy().into_owned();
        if !show_hidden && fname.starts_with('.') {
            continue;
        }
        let path = entry.path();
        let path_str = path.to_string_lossy().into_owned();
        let sym_meta = fs::symlink_metadata(&path).ok();
        let is_link = sym_meta.as_ref().is_some_and(|m| m.file_type().is_symlink());
        let target_meta = if is_link { fs::metadata(&path).ok() } else { sym_meta.clone() };
        if is_link && target_meta.is_none() {
            let target = fs::read_link(&path)
                .map(|t| t.to_string_lossy().into_owned())
                .unwrap_or_default();
            let mtime = sym_meta.as_ref().map_or(0, meta_mtime_ms);
            let mut e = FileEntry::make(fname, path_str, false, 0, mtime);
            e.cat = "other"; // untranslated
            e.icon = "file"; // untranslated
            e.meta = say("Broken link");
            e.broken = true;
            e.target = target;
            out.push(e);
            continue;
        }
        let Some(meta) = target_meta else { continue };
        let is_dir = meta.is_dir();
        let size = if is_dir { 0 } else { meta.len() };
        let mtime = meta_mtime_ms(&meta);
        out.push(FileEntry::make(fname, path_str, is_dir, size, mtime));
    }
    (out, true)
}

fn meta_mtime_ms(m: &fs::Metadata) -> i64 {
    m.modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_millis() as i64)
}

pub fn run_nakar_files(
    args: Vec<String>,
    extra_env: Vec<(String, String)>,
    track_key: Option<u64>,
    pid_slot: Option<Arc<Mutex<Option<u32>>>>,
    handle: AppHandle<App>,
    on_progress: Option<Arc<dyn Fn(Value, &mut App) + Send + Sync>>,
    on_done: impl FnOnce(Value, &mut App, &mut rune::Tx) + Send + 'static,
) {
    thread::spawn(move || {
        let mut cmd = Command::new(nakar_bin());
        cmd.arg("files"); // untranslated
        for a in &args {
            cmd.arg(a);
        }
        for (k, v) in extra_env {
            cmd.env(k, v);
        }
        cmd.stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let Ok(mut child) = cmd.spawn() else {
            let err = json!({ "ok": false, "msg": say("Couldn't finish") });
            handle.update(move |s, tx| on_done(err, s, tx));
            return;
        };
        if let Some(slot) = &pid_slot {
            *slot.lock().unwrap() = Some(child.id());
        }

        let stderr_handle = child.stderr.take().map(|err| {
            let h = handle.clone();
            let cb = on_progress.clone();
            thread::spawn(move || {
                for line in BufReader::new(err).lines().map_while(Result::ok) {
                    let Ok(v) = serde_json::from_str::<Value>(&line) else { continue };
                    if let Some(tk) = track_key {
                        let v2 = v.clone();
                        h.update(move |s, _| s.patch_transfer(tk, &v2));
                    } else if let Some(f) = &cb {
                        let f2 = f.clone();
                        h.update(move |s, _| f2(v, s));
                    }
                }
            })
        });

        let mut last_line = String::new();
        if let Some(out) = child.stdout.take() {
            for line in BufReader::new(out).lines().map_while(Result::ok) {
                if !line.trim().is_empty() {
                    last_line = line;
                }
            }
        }
        let _ = child.wait();
        if let Some(eh) = stderr_handle {
            let _ = eh.join();
        }
        if let Some(slot) = &pid_slot {
            *slot.lock().unwrap() = None;
        }
        let result = serde_json::from_str::<Value>(&last_line)
            .unwrap_or_else(|_| json!({ "ok": false, "msg": say("Couldn't finish") }));
        handle.update(move |s, tx| on_done(result, s, tx));
    });
}

pub fn kill_pid(pid: u32) {
    let _ = Command::new("kill")
        .args(["-TERM", &pid.to_string()]) // untranslated
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

pub fn spawn_detached(args: &[String]) {
    if args.is_empty() {
        return;
    }
    let _ = Command::new(nakar_bin())
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

pub fn spawn_photo_edit(path: String, handle: AppHandle<App>) {
    thread::spawn(move || {
        let code = Command::new(nakar_bin())
            .args(["photo", "edit", &path]) // untranslated
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map_or(2, |s| s.code().unwrap_or(2));
        handle.update(move |s, tx| {
            if code == 0 || code == 5 {
                s.notice(say("Saved · previous version moved to Trash"), false);
                s.refresh_listing(tx);
            } else if code == 3 {
                s.notice(say("Can't open this file"), true);
            }
        });
    });
}

pub fn clipboard_file_path() -> PathBuf {
    xdg_state_home().join("nakar/files-clipboard.json")
}

pub fn write_clipboard_state(mode: &str, paths: &[String]) {
    let f = clipboard_file_path();
    if let Some(p) = f.parent() {
        let _ = fs::create_dir_all(p);
    }
    let payload = json!({ "mode": mode, "paths": paths }).to_string();
    let tmp = f.with_extension("json.tmp");
    if fs::write(&tmp, payload).is_ok() {
        let _ = fs::rename(&tmp, f);
    }
    if !paths.is_empty() {
        let uri_list: String = paths.iter().map(|p| format!("{}\r\n", file_url(p))).collect();
        let is_cut = mode == "cut"; // untranslated
        thread::spawn(move || {
            let mut cmd = Command::new("wl-copy");
            cmd.args(["-t", "text/uri-list"]) // untranslated
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            if let Ok(mut child) = cmd.spawn() {
                if let Some(mut stdin) = child.stdin.take() {
                    let _ = stdin.write_all(uri_list.as_bytes());
                }
                let _ = child.wait();
            }
            let _ = is_cut;
        });
    }
}

pub fn copy_text_to_clipboard(text: String) {
    thread::spawn(move || {
        if let Ok(mut child) = Command::new("wl-copy")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            if let Some(mut stdin) = child.stdin.take() {
                let _ = stdin.write_all(text.as_bytes());
            }
            let _ = child.wait();
        }
    });
}

pub fn read_system_clipboard(dest: String, fallback_mode: String, fallback_paths: Vec<String>, handle: AppHandle<App>) {
    thread::spawn(move || {
        // untranslated: from here
        let script = r#"t=$(wl-paste -l 2>/dev/null) || t=; case "$t" in *text/uri-list*) case "$t" in *application/x-kde-cutselection*) [ "$(wl-paste -n -t application/x-kde-cutselection)" = 1 ] && echo cut || echo copy;; *) echo copy;; esac; exec wl-paste -n -t text/uri-list;; *image/png*) echo image;; *) echo none;; esac"#;
        // untranslated: to here
        let out = Command::new("sh")
            .args(["-c", script]) // untranslated
            .stdin(Stdio::null())
            .output()
            .ok()
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
            .unwrap_or_default();
        let mut lines = out.lines();
        let kind = lines.next().unwrap_or("none"); // untranslated
        let found: Vec<String> = lines
            .filter(|l| l.starts_with("file://")) // untranslated
            .map(from_url)
            .collect();
        let same_as_ours = !fallback_paths.is_empty() && (kind == "none" || found == fallback_paths);
        let (mode, paths) = if same_as_ours {
            (fallback_mode, fallback_paths)
        } else if !found.is_empty() {
            (kind.to_string(), found)
        } else if kind == "image" {
            ("image".to_string(), Vec::new()) // untranslated
        } else {
            (String::new(), Vec::new())
        };
        handle.update(move |s, tx| s.on_clipboard_read(dest, mode, paths, tx));
    });
}

pub fn paste_image_file(dest: String, handle: AppHandle<App>) {
    thread::spawn(move || {
        // untranslated: from here
        let script = r#"cd -- "$1" || exit 1; n="Imagen pegada"; f="$n.png"; i=2; while [ -e "$f" ]; do f="$n $i.png"; i=$((i+1)); done; wl-paste -t image/png >".$f.part" && [ -s ".$f.part" ] && mv -n -- ".$f.part" "$f" && printf %s "$PWD/$f" || { rm -f -- ".$f.part"; exit 1; }"#;
        // untranslated: to here
        let out = Command::new("sh")
            .args(["-c", script, "sh", &dest]) // untranslated
            .stdin(Stdio::null())
            .output()
            .ok()
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
            .unwrap_or_default();
        handle.update(move |s, tx| s.on_image_pasted(out, tx));
    });
}

/// Thread-safe directory & metadata watcher holding `inotify::Watches` directly (0% idle CPU).
pub struct DirWatcher {
    watches: inotify::Watches,
    map: Arc<Mutex<HashMap<WatchDescriptor, &'static str>>>,
    dir_wd: Option<WatchDescriptor>,
    current_dir: String,
}

impl DirWatcher {
    pub fn spawn(handle: AppHandle<App>) -> Option<Self> {
        let mut ino = Inotify::init().ok()?;
        let mut watches = ino.watches();
        let mask = WatchMask::CREATE
            | WatchMask::DELETE
            | WatchMask::MOVED_FROM
            | WatchMask::MOVED_TO
            | WatchMask::CLOSE_WRITE
            | WatchMask::ATTRIB;
        let map = Arc::new(Mutex::new(HashMap::new()));
        let trash = xdg_data_home().join("Trash/files");
        let gtk_dir = xdg_config_home().join("gtk-3.0");
        let state_nakar = xdg_state_home().join("nakar");
        let data_dir = xdg_data_home();
        let _ = fs::create_dir_all(&gtk_dir);
        let _ = fs::create_dir_all(&state_nakar);
        for (p, tag) in [
            (trash, "trash"),       // untranslated
            (gtk_dir, "bookmarks"), // untranslated
            (state_nakar, "state"), // untranslated
            (data_dir, "data"),     // untranslated
        ] {
            if let Ok(wd) = watches.add(&p, mask) {
                map.lock().unwrap().insert(wd, tag);
            }
        }
        let map_r = map.clone();
        thread::spawn(move || {
            let mut buf = [0u8; 4096];
            loop {
                let Ok(events) = ino.read_events_blocking(&mut buf) else {
                    break;
                };
                let (mut hit_dir, mut hit_trash, mut hit_marks, mut hit_clip, mut hit_recent) =
                    (false, false, false, false, false);
                {
                    let m = map_r.lock().unwrap();
                    for ev in events {
                        let name = ev.name.and_then(|n| n.to_str()).unwrap_or("");
                        match m.get(&ev.wd).copied() {
                            Some("dir") => hit_dir = true,
                            Some("trash") => hit_trash = true,
                            Some("bookmarks") if name == "bookmarks" => hit_marks = true,
                            Some("state") if name == "files-clipboard.json" => hit_clip = true,
                            Some("data") if name == "recently-used.xbel" => hit_recent = true,
                            _ => {}
                        }
                    }
                }
                if hit_dir || hit_trash || hit_marks || hit_clip || hit_recent {
                    handle.update(move |s, tx| {
                        s.on_fs_event(hit_dir, hit_trash, hit_marks, hit_clip, hit_recent, tx);
                    });
                }
            }
        });
        Some(Self {
            watches,
            map,
            dir_wd: None,
            current_dir: String::new(),
        })
    }

    pub fn set_dir(&mut self, dir: &str) {
        if self.current_dir == dir {
            return;
        }
        if let Some(wd) = self.dir_wd.take() {
            self.map.lock().unwrap().remove(&wd);
            let _ = self.watches.remove(wd);
        }
        self.current_dir = dir.to_string();
        if !dir.is_empty() && !crate::model::is_virtual(dir) {
            let mask = WatchMask::CREATE
                | WatchMask::DELETE
                | WatchMask::MOVED_FROM
                | WatchMask::MOVED_TO
                | WatchMask::CLOSE_WRITE
                | WatchMask::ATTRIB;
            if let Ok(wd) = self.watches.add(Path::new(dir), mask) {
                self.map.lock().unwrap().insert(wd.clone(), "dir"); // untranslated
                self.dir_wd = Some(wd);
            }
        }
    }
}

pub struct BlockMonitor {
    children: Vec<Child>,
}

impl BlockMonitor {
    pub fn spawn(handle: AppHandle<App>) -> Self {
        let mut children = Vec::new();
        for args in [
            vec!["findmnt", "--poll", "--noheadings", "--output", "ACTION"], // untranslated
            vec!["udevadm", "monitor", "--udev", "--subsystem-match=block"], // untranslated
        ] {
            let is_udev = args[0] == "udevadm";
            if let Ok(mut c) = Command::new(args[0])
                .args(&args[1..])
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
            {
                if let Some(out) = c.stdout.take() {
                    let h = handle.clone();
                    thread::spawn(move || {
                        for line in BufReader::new(out).lines().map_while(Result::ok) {
                            if !is_udev || line.starts_with("UDEV ") {
                                h.update(|s, _| s.refresh_drives());
                            }
                        }
                    });
                }
                children.push(c);
            }
        }
        Self { children }
    }
}

impl Drop for BlockMonitor {
    fn drop(&mut self) {
        for mut c in self.children.drain(..) {
            let _ = c.kill();
            let _ = c.wait();
        }
    }
}

/// QuickLook media helper (video via `nakar photo video`, audio via `nakar audio play`).
pub struct QuickVideo {
    tx: mpsc::Sender<String>,
    frame_dir: PathBuf,
    pub frame: Pixels,
    child: Option<Child>,
}

impl QuickVideo {
    pub fn spawn(handle: AppHandle<App>) -> Option<Self> {
        let base = env::var_os("XDG_RUNTIME_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(env::temp_dir);
        let frame_dir = base.join(format!("nakar-files-ql-vid-{}", std::process::id()));
        let _ = fs::create_dir_all(&frame_dir);
        let frame = Pixels::new();
        let mut child = Command::new(nakar_bin())
            .args([
                "photo", "video", "--frame-dir",
                &frame_dir.to_string_lossy(), "--max-side", "1280",
            ]) // untranslated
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
        let fdir = frame_dir.clone();
        let px = frame.clone();
        thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                let Ok(v) = serde_json::from_str::<Value>(&line) else { continue };
                match v.get("event").and_then(Value::as_str).unwrap_or("") {
                    "frame" => {
                        let w = v.get("w").and_then(Value::as_u64).unwrap_or(0) as u32;
                        let h = v.get("h").and_then(Value::as_u64).unwrap_or(0) as u32;
                        let slot = v.get("slot").and_then(Value::as_u64).unwrap_or(0);
                        if w == 0 || h == 0 { continue; }
                        let sp = fdir.join(format!("slot{slot}.rgba"));
                        if let Ok(bytes) = fs::read(&sp) && bytes.len() == (w * h * 4) as usize {
                            px.set(w, h, bytes);
                        }
                    }
                    "pos" => {
                        let pos = v.get("pos").and_then(Value::as_i64).unwrap_or(0);
                        let dur = v.get("dur").and_then(Value::as_i64).unwrap_or(0);
                        handle.update(move |s, _| {
                            s.quick.pos_ms = pos;
                            if dur > 0 { s.quick.dur_ms = dur; }
                        });
                    }
                    "loaded" => {
                        let dur = v.get("dur").and_then(Value::as_i64).unwrap_or(0);
                        handle.update(move |s, _| {
                            s.quick.dur_ms = dur;
                            s.quick.playing = true;
                            s.quick.media_error.clear();
                        });
                    }
                    "state" => {
                        let playing = v.get("state").and_then(Value::as_str) == Some("playing");
                        handle.update(move |s, _| s.quick.playing = playing);
                    }
                    "error" => {
                        let msg = v.get("msg").and_then(Value::as_str).unwrap_or("").to_string();
                        handle.update(move |s, _| s.quick.media_error = msg);
                    }
                    _ => {}
                }
            }
        });
        Some(Self { tx, frame_dir, frame, child: Some(child) })
    }

    pub fn send(&self, v: Value) {
        if let Ok(s) = serde_json::to_string(&v) {
            let _ = self.tx.send(s);
        }
    }

    pub fn load(&self, path: &str) {
        self.send(json!({ "cmd": "load", "path": path, "loop": true, "volume": 0.8 }));
    }

    pub fn toggle(&self) {
        self.send(json!({ "cmd": "toggle" }));
    }

    pub fn seek(&self, ms: i64) {
        self.send(json!({ "cmd": "seek", "ms": ms.max(0) }));
    }

    pub fn stop(&self) {
        self.send(json!({ "cmd": "stop" }));
    }
}

impl Drop for QuickVideo {
    fn drop(&mut self) {
        if let Some(mut c) = self.child.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
        let _ = fs::remove_dir_all(&self.frame_dir);
    }
}

pub struct QuickAudio {
    tx: mpsc::Sender<String>,
    child: Option<Child>,
}

impl QuickAudio {
    pub fn spawn(handle: AppHandle<App>) -> Option<Self> {
        let mut child = Command::new(nakar_bin())
            .args(["audio", "play"]) // untranslated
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
                match v.get("event").and_then(Value::as_str).unwrap_or("") {
                    "pos" => {
                        let pos = v.get("pos").and_then(Value::as_i64).unwrap_or(0);
                        let dur = v.get("dur").and_then(Value::as_i64).unwrap_or(0);
                        handle.update(move |s, _| {
                            s.quick.pos_ms = pos;
                            if dur > 0 { s.quick.dur_ms = dur; }
                        });
                    }
                    "loaded" => {
                        let dur = v.get("dur").and_then(Value::as_i64).unwrap_or(0);
                        handle.update(move |s, _| {
                            s.quick.dur_ms = dur;
                            s.quick.playing = true;
                            s.quick.media_error.clear();
                        });
                    }
                    "state" => {
                        let playing = v.get("state").and_then(Value::as_str) == Some("playing");
                        handle.update(move |s, _| s.quick.playing = playing);
                    }
                    "error" => {
                        let msg = v.get("msg").and_then(Value::as_str).unwrap_or("").to_string();
                        handle.update(move |s, _| s.quick.media_error = msg);
                    }
                    _ => {}
                }
            }
        });
        Some(Self { tx, child: Some(child) })
    }

    pub fn send(&self, v: Value) {
        if let Ok(s) = serde_json::to_string(&v) {
            let _ = self.tx.send(s);
        }
    }

    pub fn load(&self, path: &str) {
        self.send(json!({ "cmd": "load", "path": path, "volume": 0.8 }));
    }

    pub fn toggle(&self) {
        self.send(json!({ "cmd": "toggle" }));
    }

    pub fn seek(&self, ms: i64) {
        self.send(json!({ "cmd": "seek", "ms": ms.max(0) }));
    }

    pub fn stop(&self) {
        self.send(json!({ "cmd": "stop" }));
    }
}

impl Drop for QuickAudio {
    fn drop(&mut self) {
        if let Some(mut c) = self.child.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }
}

pub fn parse_drives(v: &Value) -> Vec<DriveInfo> {
    let Some(arr) = v.get("drives").and_then(Value::as_array) else {
        return Vec::new();
    };
    arr.iter()
        .filter(|d| d.get("glyph").and_then(Value::as_str) != Some("home"))
        .map(|d| {
            let mounted = d.get("mounted").and_then(Value::as_bool).unwrap_or(false);
            let free = d.get("free").and_then(Value::as_u64).unwrap_or(0);
            let total = d.get("total").and_then(Value::as_u64).unwrap_or(0);
            let glyph = match d.get("glyph").and_then(Value::as_str).unwrap_or("drive") {
                "usb" => "usb",   // untranslated
                _ => "drive",     // untranslated
            };
            DriveInfo {
                path: d.get("path").and_then(Value::as_str).unwrap_or("").to_string(),
                label: d.get("label").and_then(Value::as_str).unwrap_or("").to_string(),
                icon: glyph,
                dev: d.get("dev").and_then(Value::as_str).unwrap_or("").to_string(),
                mounted,
                eject: d.get("eject").and_then(Value::as_bool).unwrap_or(false),
                free,
                total,
                used: if total > 0 && mounted {
                    (1.0 - free as f64 / total as f64).clamp(0.0, 1.0)
                } else {
                    0.0
                },
            }
        })
        .collect()
}

pub fn parse_virtual_items(v: &Value, home: &str) -> Vec<FileEntry> {
    let Some(arr) = v.get("items").and_then(Value::as_array) else {
        return Vec::new();
    };
    arr.iter()
        .filter_map(|it| {
            let path = it.get("path").and_then(Value::as_str)?.to_string();
            let name = it
                .get("name")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .map_or_else(|| crate::model::base_name(&path), str::to_string);
            let is_dir = it.get("dir").and_then(Value::as_bool).unwrap_or(false);
            let size = it.get("size").and_then(Value::as_u64).unwrap_or(0);
            let when = it.get("when").and_then(Value::as_i64).unwrap_or(0);
            let mtime = it.get("mtime").and_then(Value::as_i64).unwrap_or(when);
            let used = it.get("used").and_then(Value::as_i64).unwrap_or(when);
            let orig = it.get("orig").and_then(Value::as_str).map(str::to_string);
            let mut e = FileEntry::make(name, path.clone(), is_dir, size, mtime);
            e.used = used;
            let meta_src = orig.as_deref().unwrap_or(&path);
            e.meta = crate::model::pretty_path(&parent_dir(meta_src), home);
            e.trash_orig = orig;
            e.trash_when = when;
            Some(e)
        })
        .collect()
}

pub fn parse_space_result(v: &Value, is_same: bool) -> SpaceResult {
    let ok = v.get("ok").and_then(Value::as_bool).unwrap_or(false);
    let msg = v.get("msg").and_then(Value::as_str).unwrap_or("").to_string();
    let size = v.get("size").and_then(Value::as_u64).unwrap_or(0);
    let free = v.get("free").and_then(Value::as_u64);
    let waste = v.get("waste").and_then(Value::as_u64).unwrap_or(0);
    let mut items = Vec::new();
    let mut groups = Vec::new();
    if is_same {
        if let Some(gs) = v.get("groups").and_then(Value::as_array) {
            for g in gs {
                let gsize = g.get("size").and_then(Value::as_u64).unwrap_or(0);
                let paths: Vec<String> = g
                    .get("paths")
                    .and_then(Value::as_array)
                    .map(|ps| ps.iter().filter_map(|x| x.as_str().map(str::to_string)).collect())
                    .unwrap_or_default();
                groups.push(SpaceGroup { size: gsize, paths });
            }
        }
    } else if let Some(arr) = v.get("items").and_then(Value::as_array) {
        for it in arr {
            let Some(path) = it.get("path").and_then(Value::as_str) else { continue };
            items.push(SpaceEntry {
                path: path.to_string(),
                size: it.get("size").and_then(Value::as_u64).unwrap_or(0),
                is_dir: it.get("dir").and_then(Value::as_bool).unwrap_or(false),
                group_idx: None,
            });
        }
    }
    SpaceResult { ok, msg, size, free, waste, items, groups }
}

pub fn parse_quick_peek(v: &Value) -> QuickPeek {
    QuickPeek {
        ok: v.get("ok").and_then(Value::as_bool).unwrap_or(false),
        msg: v.get("msg").and_then(Value::as_str).unwrap_or("").to_string(),
        kind: v.get("kind").and_then(Value::as_str).unwrap_or("").to_string(),
        image: v.get("image").and_then(Value::as_str).unwrap_or("").to_string(),
        pages: v.get("pages").and_then(Value::as_u64).unwrap_or(0),
        text: v.get("text").and_then(Value::as_str).unwrap_or("").to_string(),
        truncated: v.get("truncated").and_then(Value::as_bool).unwrap_or(false),
        locked: v.get("locked").and_then(Value::as_bool).unwrap_or(false),
        count: v.get("count").and_then(Value::as_u64).unwrap_or(0),
        hidden: v.get("hidden").and_then(Value::as_u64).unwrap_or(0),
        items: v
            .get("items")
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect())
            .unwrap_or_default(),
    }
}

pub fn parse_info_size(v: &Value) -> FolderSizeInfo {
    FolderSizeInfo {
        size: v.get("size").and_then(Value::as_u64).unwrap_or(0),
        count: v.get("count").and_then(Value::as_u64).unwrap_or(0),
        ready: v.get("ok").and_then(Value::as_bool).unwrap_or(false),
    }
}

pub fn make_transfer_item(key: u64, op: &str, count: usize) -> TransferItem {
    TransferItem {
        key,
        op: op.to_string(),
        p: 0.0,
        t: 0.0,
        n: 0,
        of: count as u64,
        f: String::new(),
        d: String::new(),
        dp: 0.0,
        dt: 0.0,
        replacing: false,
        started_ms: now_ms(),
        cancelling: false,
    }
}

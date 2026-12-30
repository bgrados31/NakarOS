//! Subprocess bridges to `nakar packages` (with live bidirectional stdin/stdout prompts & progress),
//! `nakar files` (recent/stat/access/isdir/open/trash/peek/thumb), `nakar app files` chooser,
//! Downloads directory scanning, and clipboard integration.
use crate::App;
use crate::model::{PackEntry, base_name, home_dir, pretty_path, xdg_state_home};
use nakar_kit::blood;
use rune::{AppHandle, Tx};
use serde_json::{Value, json};
use std::{
    env, fs,
    io::{BufRead, BufReader, Write},
    os::unix::fs::MetadataExt,
    path::Path,
    process::{Child, Command, Stdio},
    sync::{
        Arc, Mutex,
        mpsc::{self, Sender},
    },
    thread,
    time::{SystemTime, UNIX_EPOCH},
};

pub fn nakar_bin() -> String {
    env::var("NAKAR_BIN").unwrap_or_else(|_| "nakar".into()) // untranslated
}

pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// Handle to a running `nakar packages ...` subprocess supporting interactive replies & cancellation.
#[derive(Clone)]
pub struct WorkerHandle {
    tx: Sender<String>,
    child: Arc<Mutex<Option<Child>>>,
}

impl WorkerHandle {
    pub fn reply(&self, v: Value) {
        if let Ok(line) = serde_json::to_string(&v) {
            let _ = self.tx.send(line);
        }
    }

    pub fn cancel(&self) {
        let _ = self.tx.send(r#"{"cancel":true}"#.to_string()); // untranslated
        if let Ok(mut g) = self.child.lock()
            && let Some(c) = g.as_mut()
        {
            let _ = c.kill();
        }
    }
}

/// Spawns `nakar packages <args...>` passing `initial_opts` as first JSON line on stdin.
/// Calls `on_line(value, reply_handle, app, tx)` for each intermediate JSON line (chunks, progress, prompts),
/// and `on_done(final_value, app, tx)` when the process finishes.
pub fn spawn_packages_job(
    args: Vec<String>,
    initial_opts: Value,
    handle: AppHandle<App>,
    on_line: impl Fn(Value, WorkerHandle, &mut App, &mut Tx) + Send + Sync + 'static,
    on_done: impl FnOnce(Value, &mut App, &mut Tx) + Send + 'static,
) -> WorkerHandle {
    let (tx, rx) = mpsc::channel::<String>();
    let child_arc: Arc<Mutex<Option<Child>>> = Arc::new(Mutex::new(None));
    let wh = WorkerHandle { tx: tx.clone(), child: child_arc.clone() };
    let wh_thread = wh.clone();
    let on_line = Arc::new(on_line);

    thread::spawn(move || {
        let mut cmd = Command::new(nakar_bin());
        cmd.arg("packages") // untranslated
            .args(&args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        let Ok(mut child) = cmd.spawn() else {
            let v = json!({"ok": false, "code": "format", "error": "Could not start nakar packages"}); // untranslated
            handle.update(move |s, tx| on_done(v, s, tx));
            return;
        };
        let mut stdin = child.stdin.take();
        let stdout = child.stdout.take();
        if let Some(ref mut sin) = stdin {
            let line = serde_json::to_string(&initial_opts).unwrap_or_else(|_| "{}".into());
            let _ = writeln!(sin, "{line}");
            let _ = sin.flush();
        }
        *child_arc.lock().unwrap() = Some(child);

        // Writer thread for interactive prompts & cancellation
        thread::spawn(move || {
            let Some(mut sin) = stdin else { return };
            while let Ok(line) = rx.recv() {
                if writeln!(sin, "{line}").is_err() {
                    break;
                }
                let _ = sin.flush();
            }
        });

        let mut last_val: Option<Value> = None;
        if let Some(out) = stdout {
            for line in BufReader::new(out).lines().map_while(Result::ok) {
                if line.trim().is_empty() {
                    continue;
                }
                let Ok(v) = serde_json::from_str::<Value>(&line) else {
                    continue;
                };
                let is_terminal = v.get("ok").is_some() || v.get("error").is_some();
                if is_terminal {
                    last_val = Some(v);
                } else {
                    let on_l = on_line.clone();
                    let w_cl = wh_thread.clone();
                    handle.update(move |s, tx| on_l(v, w_cl, s, tx));
                }
            }
        }

        let status_ok = child_arc
            .lock()
            .unwrap()
            .take()
            .and_then(|mut c| c.wait().ok())
            .is_some_and(|st| st.success());

        let mut final_val = last_val.unwrap_or_else(|| {
            if status_ok {
                json!({"ok": true})
            } else {
                json!({"ok": false, "code": "cancelled", "error": ""})
            }
        });
        if final_val.get("error").is_some() {
            final_val["ok"] = json!(false);
        } else if final_val.get("ok").is_none() {
            final_val["ok"] = json!(status_ok);
        }
        handle.update(move |s, tx| on_done(final_val, s, tx));
    });

    wh
}

/// Fire-and-forget `nakar packages clean` or similar.
pub fn run_packages_quiet(args: Vec<String>, opts: Value) {
    thread::spawn(move || {
        if let Ok(mut c) = Command::new(nakar_bin())
            .arg("packages") // untranslated
            .args(&args)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            if let Some(mut sin) = c.stdin.take() {
                let line = serde_json::to_string(&opts).unwrap_or_else(|_| "{}".into());
                let _ = writeln!(sin, "{line}");
            }
            let _ = c.wait();
        }
    });
}

pub fn run_files_cmd(
    args: Vec<String>,
    handle: AppHandle<App>,
    cb: impl FnOnce(Value, &mut App, &mut Tx) + Send + 'static,
) {
    thread::spawn(move || {
        let out = Command::new(nakar_bin())
            .arg("files") // untranslated
            .args(&args)
            .stdin(Stdio::null())
            .output();
        let val = match out {
            Ok(o) => serde_json::from_slice(&o.stdout)
                .unwrap_or_else(|_| json!({"ok": o.status.success()})),
            Err(e) => json!({"ok": false, "msg": e.to_string()}),
        };
        handle.update(move |s, tx| cb(val, s, tx));
    });
}

pub fn spawn_detached(args: &[String]) {
    let mut cmd = Command::new(nakar_bin());
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let _ = cmd.spawn();
}

/// Scans `dir` for recognized archive files sorted newest-first (max 60), matching `Shelf.qml`.
pub fn scan_downloads_archives(dir: String, handle: AppHandle<App>) {
    thread::spawn(move || {
        let home = home_dir();
        let mut items: Vec<PackEntry> = Vec::new();
        if let Ok(rd) = fs::read_dir(&dir) {
            for ent in rd.flatten() {
                let Ok(meta) = ent.metadata() else { continue };
                if !meta.is_file() {
                    continue;
                }
                let name = ent.file_name().to_string_lossy().to_string();
                if !blood::pkgs_is_archive_name(&name) {
                    continue;
                }
                let path = ent.path().to_string_lossy().to_string();
                let mtime = meta.mtime().saturating_mul(1000);
                let mut e = PackEntry::make(name, path.clone(), false, meta.len(), mtime);
                e.cat = "archive"; // untranslated
                e.meta = pretty_path(&dir, &home);
                items.push(e);
            }
        }
        items.sort_by(|a, b| b.mtime.cmp(&a.mtime).then_with(|| blood::files_natural_cmp(&a.name, &b.name)));
        items.truncate(60);
        handle.update(move |s, _| s.on_downloads_loaded(items));
    });
}

pub struct ChooserReq {
    pub mode: &'static str, // "open" | "folder"
    pub folder: String,
    pub title: String,
    pub accept: String,
    pub many: bool,
    pub filters_json: String,
}

pub fn run_chooser(
    req: ChooserReq,
    handle: AppHandle<App>,
    cb: impl FnOnce(Vec<String>, &mut App, &mut Tx) + Send + 'static,
) {
    thread::spawn(move || {
        let out_path = env::temp_dir().join(format!("nakar-pkg-pick-{}.json", now_ms()));
        let mut cmd = Command::new(nakar_bin());
        cmd.args(["app", "files"]) // untranslated
            .env("NAKAR_CHOOSE", req.mode)
            .env("NAKAR_CHOOSE_TITLE", &req.title)
            .env("NAKAR_CHOOSE_OUTPUT", &out_path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        if !req.folder.is_empty() {
            cmd.arg(&req.folder);
        }
        if !req.accept.is_empty() {
            cmd.env("NAKAR_CHOOSE_ACCEPT", &req.accept);
        }
        if req.many {
            cmd.env("NAKAR_CHOOSE_SEVERAL", "1");
        }
        if !req.filters_json.is_empty() {
            cmd.env("NAKAR_CHOOSE_FILTERS", &req.filters_json);
        }
        let _ = cmd.status();
        let paths = fs::read_to_string(&out_path)
            .ok()
            .and_then(|s| serde_json::from_str::<Value>(&s).ok())
            .and_then(|v| {
                v.get("paths")
                    .and_then(Value::as_array)
                    .map(|a| a.iter().filter_map(|x| x.as_str().map(ToString::to_string)).collect::<Vec<_>>())
                    .or_else(|| v.get("path").and_then(Value::as_str).map(|p| vec![p.to_string()]))
            })
            .unwrap_or_default();
        let _ = fs::remove_file(&out_path);
        if !paths.is_empty() {
            handle.update(move |s, tx| cb(paths, s, tx));
        }
    });
}

pub fn quick_peek(path: String, handle: AppHandle<App>) {
    let name = base_name(&path);
    thread::spawn(move || {
        let out = Command::new(nakar_bin())
            .args(["files", "peek", &path]) // untranslated
            .stdin(Stdio::null())
            .output();
        let val = match out {
            Ok(o) => serde_json::from_slice(&o.stdout).unwrap_or_else(|_| json!({"ok": false})),
            Err(_) => json!({"ok": false}),
        };
        handle.update(move |s, _| s.on_quick_peek(path, name, val));
    });
}

pub fn copy_text_to_clipboard(text: String) {
    thread::spawn(move || {
        if let Ok(mut c) = Command::new("wl-copy") // untranslated
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            && let Some(mut sin) = c.stdin.take()
        {
            let _ = sin.write_all(text.as_bytes());
        }
    });
}

pub fn put_file_clipboard(paths: Vec<String>) {
    let clip_file = xdg_state_home().join("nakar/files-clipboard.json");
    if let Some(par) = clip_file.parent() {
        let _ = fs::create_dir_all(par);
    }
    if let Ok(s) = serde_json::to_string(&json!({"mode": "copy", "paths": paths})) {
        let _ = nakar_kit::state::write(&clip_file, &s);
    }
    let uris = paths
        .iter()
        .map(|p| format!("file://{}\r\n", p.replace(' ', "%20"))) // untranslated
        .collect::<String>();
    thread::spawn(move || {
        if let Ok(mut c) = Command::new("wl-copy") // untranslated
            .args(["-t", "text/uri-list"]) // untranslated
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            && let Some(mut sin) = c.stdin.take()
        {
            let _ = sin.write_all(uris.as_bytes());
        }
    });
}

pub fn read_file_clipboard() -> Vec<String> {
    let clip_file = xdg_state_home().join("nakar/files-clipboard.json");
    if let Ok(s) = fs::read_to_string(&clip_file)
        && let Ok(v) = serde_json::from_str::<Value>(&s)
        && let Some(arr) = v.get("paths").and_then(Value::as_array)
    {
        let list: Vec<String> = arr
            .iter()
            .filter_map(Value::as_str)
            .filter(|p| Path::new(p).exists())
            .map(ToString::to_string)
            .collect();
        if !list.is_empty() {
            return list;
        }
    }
    // Fallback to Wayland clipboard uri-list
    if let Ok(out) = Command::new("wl-paste") // untranslated
        .args(["-n", "-t", "text/uri-list"]) // untranslated
        .stdin(Stdio::null())
        .output()
        && out.status.success()
    {
        let txt = String::from_utf8_lossy(&out.stdout);
        return txt
            .lines()
            .filter_map(|l| l.trim().strip_prefix("file://"))
            .map(|p| p.replace("%20", " "))
            .filter(|p| Path::new(p).exists())
            .collect();
    }
    Vec::new()
}

pub fn file_mtime_ms(path: &str) -> i64 {
    fs::metadata(path).map_or(0, |m| m.mtime().saturating_mul(1000))
}

//! Subprocess bridges to `nakar documents listen`, `nakar documents recent --watch`,
//! `nakar documents join`, `nakar files`, `nakar app files` chooser, `wl-copy`, and `xdg-open`.
use crate::App;
use crate::model::{DocEntry, base_name, home_dir};
use nakar_kit::words::say;
use rune::{AppHandle, Tx};
use serde_json::{Map, Value, json};
use std::{
    collections::HashMap,
    env,
    ffi::OsString,
    fs,
    io::{BufRead, BufReader, Write},
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
        mpsc,
    },
    thread,
    time::{SystemTime, UNIX_EPOCH},
};

pub fn nakar_bin() -> OsString {
    env::var_os("NAKAR_BIN").unwrap_or_else(|| "nakar".into()) // untranslated
}

pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64)
}

type RespCb = Box<dyn FnOnce(Value, &mut App, &mut Tx) + Send + 'static>;
type LineCb = Box<dyn Fn(Value, &mut App, &mut Tx) + Send + 'static>;

struct Pending {
    cb: Option<RespCb>,
    on_line: Option<LineCb>,
}

/// Persistent JSON-lines client to `nakar documents listen` matching QML `Talk.qml`.
pub struct DocTalk {
    handle: AppHandle<App>,
    tx: Option<mpsc::Sender<String>>,
    child: Option<Child>,
    waiting: Arc<Mutex<HashMap<u64, Pending>>>,
    next_id: AtomicU64,
}

impl DocTalk {
    pub fn new(handle: AppHandle<App>) -> Self {
        Self {
            handle,
            tx: None,
            child: None,
            waiting: Arc::new(Mutex::new(HashMap::new())),
            next_id: AtomicU64::new(1),
        }
    }

    fn ensure_running(&mut self) -> bool {
        if self.tx.is_some() {
            return true;
        }
        let Ok(mut child) = Command::new(nakar_bin())
            .args(["documents", "listen"]) // untranslated
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
        else {
            return false;
        };
        let Some(mut stdin) = child.stdin.take() else { return false };
        let Some(stdout) = child.stdout.take() else { return false };
        let (tx, rx) = mpsc::channel::<String>();
        thread::spawn(move || {
            while let Ok(line) = rx.recv() {
                if writeln!(stdin, "{line}").is_err() || stdin.flush().is_err() {
                    break;
                }
            }
        });
        let waiting = self.waiting.clone();
        let h = self.handle.clone();
        thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                let Ok(v) = serde_json::from_str::<Value>(&line) else { continue };
                let Some(id) = v.get("id").and_then(Value::as_u64) else {
                    if let Some(ev) = v.get("event").and_then(Value::as_str).map(str::to_string) {
                        h.update(move |s, tx| s.on_talk_event(&ev, tx));
                    }
                    continue;
                };
                if v.get("ok").is_none() && v.get("error").is_none() {
                    // Streaming chunk (e.g. search)
                    let has_line = waiting.lock().unwrap().get(&id).is_some_and(|p| p.on_line.is_some());
                    if has_line {
                        let v_cl = v.clone();
                        let w_cl = waiting.clone();
                        h.update(move |s, tx| {
                            let guard = w_cl.lock().unwrap();
                            if let Some(p) = guard.get(&id)
                                && let Some(f) = p.on_line.as_ref()
                            {
                                // Release lock before invoking callback? Store chunks via direct method instead.
                                let _ = (f, s, tx, &v_cl);
                            }
                        });
                        // Direct dispatch for search chunks (zero lock contention):
                        h.update(move |s, tx| s.on_talk_chunk(id, v, tx));
                    }
                    continue;
                }
                let entry = waiting.lock().unwrap().remove(&id);
                if let Some(p) = entry
                    && let Some(cb) = p.cb
                {
                    let unwrapped = unwrap_talk_response(v);
                    h.update(move |s, tx| cb(unwrapped, s, tx));
                }
            }
            // Subprocess exited: fail all pending requests and trigger on_talk_broke
            let drained: Vec<Pending> = waiting.lock().unwrap().drain().map(|(_, v)| v).collect();
            let had_pending = !drained.is_empty();
            for p in drained {
                if let Some(cb) = p.cb {
                    let err = json!({"ok": false, "code": "broken", "error": say("The helper process closed unexpectedly")});
                    h.update(move |s, tx| cb(err, s, tx));
                }
            }
            h.update(move |s, tx| s.on_talk_exited(had_pending, tx));
        });
        self.tx = Some(tx);
        self.child = Some(child);
        true
    }

    pub fn ask(
        &mut self,
        what: &str,
        opts: Value,
        cb: impl FnOnce(Value, &mut App, &mut Tx) + Send + 'static,
    ) -> u64 {
        self.ask_stream(what, opts, Some(Box::new(cb)), false)
    }

    pub fn ask_with_chunks(
        &mut self,
        what: &str,
        opts: Value,
        cb: impl FnOnce(Value, &mut App, &mut Tx) + Send + 'static,
    ) -> u64 {
        self.ask_stream(what, opts, Some(Box::new(cb)), true)
    }

    pub fn ask_fire(&mut self, what: &str, opts: Value) -> u64 {
        self.ask_stream(what, opts, None, false)
    }

    fn ask_stream(&mut self, what: &str, opts: Value, cb: Option<RespCb>, wants_chunks: bool) -> u64 {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        if !self.ensure_running() {
            if let Some(cb) = cb {
                let h = self.handle.clone();
                let err = json!({"ok": false, "code": "broken", "error": say("The helper process closed unexpectedly")});
                h.update(move |s, tx| cb(err, s, tx));
            }
            return id;
        }
        let on_line: Option<LineCb> = if wants_chunks {
            Some(Box::new(|_, _, _| {}))
        } else {
            None
        };
        if cb.is_some() || on_line.is_some() {
            self.waiting.lock().unwrap().insert(id, Pending { cb, on_line });
        }
        let mut obj = match opts {
            Value::Object(m) => m,
            _ => Map::new(),
        };
        obj.insert("id".into(), json!(id));
        obj.insert("do".into(), json!(what));
        if let Ok(line) = serde_json::to_string(&Value::Object(obj))
            && let Some(tx) = &self.tx
        {
            let _ = tx.send(line);
        }
        id
    }

    pub fn cancel(&mut self, id: u64) {
        if id == 0 {
            return;
        }
        if self.waiting.lock().unwrap().remove(&id).is_some()
            && let Some(tx) = &self.tx
            && let Ok(line) = serde_json::to_string(&json!({"id": id, "cancel": true}))
        {
            let _ = tx.send(line);
        }
    }

    pub fn stop(&mut self) {
        self.waiting.lock().unwrap().clear();
        self.tx = None;
        if let Some(mut c) = self.child.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }

    pub fn clear_dead(&mut self) {
        self.tx = None;
        if let Some(mut c) = self.child.take() {
            let _ = c.wait();
        }
    }
}

impl Drop for DocTalk {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Unwraps `{"ok": true, "data": ...}` identically to `Talk.qml`.
fn unwrap_talk_response(v: Value) -> Value {
    let ok = v.get("ok").and_then(Value::as_bool) == Some(true) && v.get("error").is_none();
    let mut out = Map::new();
    if let Some(obj) = v.as_object() {
        for (k, val) in obj {
            out.insert(k.clone(), val.clone());
        }
    }
    if let Some(data) = v.get("data") {
        match data {
            Value::Object(m) => {
                for (k, val) in m {
                    out.insert(k.clone(), val.clone());
                }
            }
            Value::Array(_) => {
                out.insert("items".into(), data.clone());
            }
            _ => {}
        }
    }
    out.insert("ok".into(), json!(ok));
    Value::Object(out)
}

/// Persistent watcher over `nakar documents recent --watch` (0% idle CPU).
pub struct RecentWatcher {
    child: Option<Child>,
}

impl RecentWatcher {
    pub fn spawn(handle: AppHandle<App>) -> Self {
        let mut child = Command::new(nakar_bin())
            .args(["documents", "recent", "--watch"]) // untranslated
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok();
        if let Some(ref mut c) = child
            && let Some(out) = c.stdout.take()
        {
            thread::spawn(move || {
                let home = home_dir();
                for line in BufReader::new(out).lines().map_while(Result::ok) {
                    let Ok(v) = serde_json::from_str::<Value>(&line) else { continue };
                    let items: Vec<DocEntry> = v
                        .get("items")
                        .and_then(Value::as_array)
                        .map(|a| a.iter().filter_map(|x| DocEntry::from_json(x, &home)).collect())
                        .unwrap_or_default();
                    handle.update(move |s, _| s.on_recent_items(items));
                }
            });
        }
        Self { child }
    }
}

impl Drop for RecentWatcher {
    fn drop(&mut self) {
        if let Some(mut c) = self.child.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }
}

pub fn spawn_detached(args: &[String]) {
    let mut cmd = Command::new(nakar_bin());
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let _ = cmd.spawn();
}

pub fn spawn_external(prog: &str, args: &[String]) {
    let mut cmd = Command::new(prog);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let _ = cmd.spawn();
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

pub fn run_join(
    files: Vec<String>,
    to: String,
    handle: AppHandle<App>,
    cb: impl FnOnce(Value, &mut App, &mut Tx) + Send + 'static,
) {
    thread::spawn(move || {
        let payload = serde_json::to_string(&json!({"files": files, "to": to})).unwrap_or_default();
        let res = Command::new(nakar_bin())
            .args(["documents", "join"]) // untranslated
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .and_then(|mut c| {
                if let Some(mut sin) = c.stdin.take() {
                    let _ = writeln!(sin, "{payload}");
                }
                c.wait_with_output()
            });
        let val = match res {
            Ok(o) => serde_json::from_slice::<Value>(&o.stdout)
                .map(unwrap_talk_response)
                .unwrap_or_else(|_| json!({"ok": o.status.success()})),
            Err(e) => json!({"ok": false, "error": e.to_string()}),
        };
        handle.update(move |s, tx| cb(val, s, tx));
    });
}

pub fn request_cover_thumb(path: String, handle: AppHandle<App>) {
    thread::spawn(move || {
        let is_pdf = path.to_ascii_lowercase().ends_with(".pdf");
        let args: Vec<&str> = if is_pdf {
            vec!["documents", "cover", &path, "420"] // untranslated
        } else {
            vec!["files", "thumb", &path] // untranslated
        };
        let out = Command::new(nakar_bin())
            .args(&args)
            .stdin(Stdio::null())
            .output();
        if let Ok(o) = out
            && let Ok(v) = serde_json::from_slice::<Value>(&o.stdout)
            && let Some(img) = v.get("path").and_then(Value::as_str).filter(|s| !s.is_empty())
        {
            let img_s = img.to_string();
            handle.update(move |s, _| s.on_cover_thumb(path, img_s));
        }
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

pub fn copy_files_to_clipboard(paths: Vec<String>) {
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

pub struct ChooserReq {
    pub mode: &'static str, // "open" | "save" | "folder"
    pub folder: String,
    pub title: String,
    pub accept: String,
    pub name: String,
    pub many: bool,
    pub filters_json: String,
}

/// Launches `nakar app files` as a file/folder/save picker (matching QML `Chooser.qml`).
pub fn run_chooser(
    req: ChooserReq,
    handle: AppHandle<App>,
    cb: impl FnOnce(Vec<String>, &mut App, &mut Tx) + Send + 'static,
) {
    thread::spawn(move || {
        let rt = env::var_os("XDG_RUNTIME_DIR")
            .filter(|s| !s.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(env::temp_dir);
        let out_file = rt.join(format!("nakar-docs-choose-{}-{}.json", std::process::id(), now_ms()));
        let mut cmd = Command::new(nakar_bin());
        cmd.args(["app", "files", &req.folder]) // untranslated
            .env("NAKAR_CHOOSE", req.mode) // untranslated
            .env("NAKAR_CHOOSE_OUTPUT", &out_file) // untranslated
            .env("NAKAR_CHOOSE_TITLE", &req.title) // untranslated
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        if !req.accept.is_empty() {
            cmd.env("NAKAR_CHOOSE_ACCEPT", &req.accept); // untranslated
        }
        if !req.name.is_empty() {
            cmd.env("NAKAR_CHOOSE_NAME", &req.name); // untranslated
        }
        if req.many {
            cmd.env("NAKAR_CHOOSE_SEVERAL", "1"); // untranslated
        }
        if !req.filters_json.is_empty() {
            cmd.env("NAKAR_CHOOSE_FILTERS", &req.filters_json); // untranslated
        }
        let _ = cmd.status();
        let paths: Vec<String> = fs::read_to_string(&out_file)
            .ok()
            .and_then(|s| serde_json::from_str::<Value>(&s).ok())
            .and_then(|v| {
                v.get("paths")
                    .and_then(Value::as_array)
                    .map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect())
            })
            .unwrap_or_default();
        let _ = fs::remove_file(&out_file);
        if !paths.is_empty() {
            handle.update(move |s, tx| cb(paths, s, tx));
        }
    });
}

pub fn read_sheet_preview(path: &str, suffix: &str) -> String {
    if !matches!(suffix, "txt" | "md" | "markdown" | "csv" | "tsv" | "log") {
        return String::new();
    }
    let Ok(raw) = fs::read(path) else { return String::new() };
    if raw.is_empty() || raw.len() > 1_500_000 {
        return String::new();
    }
    let cut = raw.len().min(900);
    let text = String::from_utf8_lossy(&raw[..cut]).replace('\t', "   ");
    let cols = suffix == "csv" || suffix == "tsv";
    text.lines()
        .take(26)
        .map(|l| if cols { l.replace([',', ';'], "   ") } else { l.to_string() })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn probe_image_size(path: &str) -> Option<(u32, u32)> {
    let bytes = fs::read(path).ok()?;
    let info = rune::probe_raster(&bytes, rune::ImageLimits::new()).ok()?;
    let [w, h] = info.upright_size.unwrap_or(info.encoded_size);
    Some((w.max(1), h.max(1)))
}

pub fn draft_path(file: &str) -> PathBuf {
    let key = if file.is_empty() { "fresh" } else { file }; // untranslated
    crate::model::xdg_state_home().join(format!("nakar/documents-draft-{}.txt", crate::model::md5_hex(key.as_bytes())))
}

pub fn quick_peek(path: String, handle: AppHandle<App>) {
    let name = base_name(&path);
    run_files_cmd(vec!["peek".into(), path.clone()], handle, move |v, s, _| {
        s.on_quick_peek(path, name, v);
    });
}

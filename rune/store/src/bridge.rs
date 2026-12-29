//! Persistent bidirectional JSONL client for `nakar store listen`, file chooser, and external launchers.
use crate::App;
use rune::{AppHandle, Tx};
use serde_json::{Map, Value, json};
use std::{
    collections::HashMap,
    env, fs,
    io::{BufRead, BufReader, Write},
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

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

type DoneCb = Box<dyn FnOnce(Value, &mut App, &mut Tx) + Send>;

/// Persistent client over `nakar store listen` matching `Talk.qml` (auto-restarts on exit).
pub struct StoreTalk {
    handle: AppHandle<App>,
    child: Option<Child>,
    tx: Option<Sender<String>>,
    next_id: u64,
    waiting: Arc<Mutex<HashMap<u64, DoneCb>>>,
}

impl StoreTalk {
    pub fn new(handle: AppHandle<App>) -> Self {
        Self {
            handle,
            child: None,
            tx: None,
            next_id: 0,
            waiting: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    fn ensure_started(&mut self) {
        if self.tx.is_some() {
            return;
        }
        let Ok(mut child) = Command::new(nakar_bin())
            .args(["store", "listen"]) // untranslated
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
        else {
            return;
        };
        let stdin = child.stdin.take();
        let stdout = child.stdout.take();
        let (tx, rx) = mpsc::channel::<String>();
        self.tx = Some(tx);
        self.child = Some(child);

        // Writer thread
        thread::spawn(move || {
            let Some(mut sin) = stdin else { return };
            while let Ok(line) = rx.recv() {
                if writeln!(sin, "{line}").is_err() {
                    break;
                }
                let _ = sin.flush();
            }
        });

        // Reader thread
        let waiting = self.waiting.clone();
        let handle = self.handle.clone();
        thread::spawn(move || {
            if let Some(out) = stdout {
                for line in BufReader::new(out).lines().map_while(Result::ok) {
                    if line.trim().is_empty() {
                        continue;
                    }
                    let Ok(v) = serde_json::from_str::<Value>(&line) else {
                        continue;
                    };
                    if let Some(id) = v.get("id").and_then(Value::as_u64) {
                        if let Some(cb) = waiting.lock().unwrap().remove(&id) {
                            let unwrapped = unwrap_talk_response(v);
                            handle.update(move |s, tx| cb(unwrapped, s, tx));
                        }
                    } else if v.get("event").is_some() {
                        handle.update(move |s, tx| s.on_store_event(v, tx));
                    }
                }
            }
            let had_pending = !waiting.lock().unwrap().is_empty();
            waiting.lock().unwrap().clear();
            handle.update(move |s, _| s.on_talk_broke(had_pending));
        });
    }

    pub fn ask(
        &mut self,
        what: &str,
        opts: Value,
        cb: impl FnOnce(Value, &mut App, &mut Tx) + Send + 'static,
    ) -> u64 {
        self.ensure_started();
        self.next_id += 1;
        let id = self.next_id;
        self.waiting.lock().unwrap().insert(id, Box::new(cb));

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

    pub fn clear_dead(&mut self) {
        self.tx = None;
        if let Some(mut c) = self.child.take() {
            let _ = c.wait();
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
}

impl Drop for StoreTalk {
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

pub fn run_file_chooser(
    folder: String,
    title: String,
    handle: AppHandle<App>,
    cb: impl FnOnce(String, &mut App, &mut Tx) + Send + 'static,
) {
    thread::spawn(move || {
        let out_path = env::temp_dir().join(format!("nakar-store-pick-{}.json", now_ms()));
        let mut cmd = Command::new(nakar_bin());
        cmd.args(["app", "files"]) // untranslated
            .env("NAKAR_CHOOSE", "open")
            .env("NAKAR_CHOOSE_TITLE", &title)
            .env("NAKAR_CHOOSE_OUTPUT", &out_path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        if !folder.is_empty() {
            cmd.arg(&folder);
        }
        let _ = cmd.status();
        let chosen = fs::read_to_string(&out_path)
            .ok()
            .and_then(|s| serde_json::from_str::<Value>(&s).ok())
            .and_then(|v| {
                v.get("paths")
                    .and_then(Value::as_array)
                    .and_then(|a| a.first())
                    .and_then(Value::as_str)
                    .or_else(|| v.get("path").and_then(Value::as_str))
                    .map(ToString::to_string)
            });
        let _ = fs::remove_file(&out_path);
        if let Some(p) = chosen {
            handle.update(move |s, tx| cb(p, s, tx));
        }
    });
}

pub fn launch_nakar_app(name: &str) {
    let mut cmd = Command::new(nakar_bin());
    cmd.args(["app", name]) // untranslated
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let _ = cmd.spawn();
}

pub fn open_external_url(url: &str) {
    let mut cmd = Command::new("xdg-open"); // untranslated
    cmd.arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let _ = cmd.spawn();
}

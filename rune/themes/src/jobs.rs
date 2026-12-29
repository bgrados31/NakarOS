//! Background CLI execution queues (`quick` and `slow`), gallery preview fetcher, and streaming social sign-in.
use nakar_kit::words::say;
use rune::AppHandle;
use serde_json::Value;
use std::{
    env,
    io::{BufRead, BufReader, Read, Write},
    process::{Child, Command, Stdio},
    sync::{Arc, Mutex, mpsc},
};

type Done<S> = Box<dyn FnOnce(&mut S, Result<Value, String>) + Send + 'static>;

struct Job<S> {
    args: Vec<String>,
    stdin_json: Option<String>,
    track_progress: bool,
    then: Done<S>,
}

pub struct Queue<S: 'static> {
    tx: mpsc::Sender<Job<S>>,
}

impl<S: 'static> Queue<S> {
    pub fn start(handle: AppHandle<S>, on_progress: fn(&mut S, u8)) -> Self {
        let (tx, rx) = mpsc::channel::<Job<S>>();
        std::thread::spawn(move || {
            for job in rx {
                let res = run_one(&job.args, job.stdin_json.as_deref(), job.track_progress, &handle, on_progress);
                let then = job.then;
                handle.update(move |s: &mut S, _| then(s, res));
            }
        });
        Self { tx }
    }

    pub fn push(&self, args: Vec<String>, stdin_json: Option<Value>, track_progress: bool, then: impl FnOnce(&mut S, Result<Value, String>) + Send + 'static) {
        let _ = self.tx.send(Job {
            args,
            stdin_json: stdin_json.map(|v| v.to_string()),
            track_progress,
            then: Box::new(then),
        });
    }
}

fn nakar_bin() -> std::ffi::OsString {
    env::var_os("NAKAR_BIN").unwrap_or_else(|| "nakar".into())
}

fn clean_err(s: &str) -> String {
    let t = s.trim();
    t.strip_prefix("Error: ").unwrap_or(t).to_owned()
}

fn run_one<S: 'static>(
    args: &[String],
    stdin_json: Option<&str>,
    track_progress: bool,
    handle: &AppHandle<S>,
    on_progress: fn(&mut S, u8),
) -> Result<Value, String> {
    let mut child = Command::new(nakar_bin())
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;

    if let Some(mut stdin) = child.stdin.take() {
        let body = stdin_json.unwrap_or("");
        let _ = writeln!(stdin, "{body}");
    }

    let stderr = child.stderr.take();
    let err_thread = std::thread::spawn(move || {
        let mut s = String::new();
        if let Some(mut r) = stderr {
            let _ = r.read_to_string(&mut s);
        }
        s
    });

    let mut out = String::new();
    if let Some(stdout) = child.stdout.take() {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if track_progress
                && let Ok(v) = serde_json::from_str::<Value>(&line)
                && let Some(p) = v["progress"].as_u64()
                && v.as_object().is_some_and(|m| m.len() == 1)
            {
                let pct = p.min(100) as u8;
                handle.update(move |s: &mut S, _| on_progress(s, pct));
                continue;
            }
            out.push_str(&line);
            out.push('\n');
        }
    }

    let status = child.wait().map_err(|e| e.to_string())?;
    let err_txt = err_thread.join().unwrap_or_default();
    if !status.success() {
        let msg = clean_err(&err_txt);
        return Err(if msg.is_empty() { say("Could not complete action") } else { msg });
    }
    serde_json::from_str::<Value>(out.trim()).map_err(|_| {
        let msg = clean_err(&err_txt);
        if msg.is_empty() { say("Could not complete action") } else { msg }
    })
}

pub fn run_gallery_look<S: 'static>(
    handle: AppHandle<S>,
    refresh: bool,
    on_done: impl FnOnce(&mut S, Result<Value, String>, bool) + Send + 'static,
    on_previews: impl FnOnce(&mut S, Value) + Send + 'static,
) {
    std::thread::spawn(move || {
        let mut args = vec!["desktop".to_owned(), "gallery".to_owned(), "list".to_owned()];
        if refresh {
            args.push("--refresh".to_owned());
        }
        let res = Command::new(nakar_bin()).args(&args).output();
        let parsed = match res {
            Ok(o) if o.status.success() => serde_json::from_slice::<Value>(&o.stdout).map_err(|_| say("Could not complete action")),
            Ok(o) => {
                let msg = clean_err(&String::from_utf8_lossy(&o.stderr));
                Err(if msg.is_empty() { say("Could not complete action") } else { msg })
            }
            Err(e) => Err(e.to_string()),
        };
        let needs_previews = parsed.as_ref().is_ok_and(|v| {
            !v["offline"].as_bool().unwrap_or(false)
                && v["items"].as_array().is_some_and(|l| l.iter().any(|x| x["preview"].as_str().unwrap_or("").is_empty()))
        });
        let h2 = handle.clone();
        handle.update(move |s: &mut S, _| on_done(s, parsed, needs_previews));
        if needs_previews {
            let p_out = Command::new(nakar_bin()).args(["desktop", "gallery", "previews"]).output();
            if let Ok(o) = p_out
                && o.status.success()
                && let Ok(v) = serde_json::from_slice::<Value>(&o.stdout)
            {
                h2.update(move |s: &mut S, _| on_previews(s, v));
            }
        }
    });
}

#[derive(Clone, Default)]
pub struct WebProc(Arc<Mutex<Option<Child>>>);

impl WebProc {
    pub fn stop(&self) {
        if let Some(mut c) = self.0.lock().unwrap().take() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }

    pub fn start<S: 'static>(
        &self,
        handle: AppHandle<S>,
        on_line: impl Fn(&mut S, Value) + Send + Sync + 'static,
        on_err: impl FnOnce(&mut S, String) + Send + 'static,
    ) {
        self.stop();
        let slot = self.0.clone();
        let on_line = Arc::new(on_line);
        std::thread::spawn(move || {
            let child = Command::new(nakar_bin())
                .args(["desktop", "social", "enter"])
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn();
            let mut child = match child {
                Ok(c) => c,
                Err(e) => {
                    let msg = e.to_string();
                    handle.update(move |s: &mut S, _| on_err(s, msg));
                    return;
                }
            };
            let stdout = child.stdout.take();
            let stderr = child.stderr.take();
            *slot.lock().unwrap() = Some(child);

            let err_thread = std::thread::spawn(move || {
                let mut s = String::new();
                if let Some(mut r) = stderr {
                    let _ = r.read_to_string(&mut s);
                }
                s
            });

            if let Some(r) = stdout {
                for line in BufReader::new(r).lines().map_while(Result::ok) {
                    if let Ok(v) = serde_json::from_str::<Value>(&line) {
                        let cb = on_line.clone();
                        handle.update(move |s: &mut S, _| cb(s, v));
                    }
                }
            }
            let _ = slot.lock().unwrap().take().map(|mut c| c.wait());
            let msg = clean_err(&err_thread.join().unwrap_or_default());
            if !msg.is_empty() {
                handle.update(move |s: &mut S, _| on_err(s, msg));
            }
        });
    }
}

//! Per-session job queue manager (`nakar store queue`):
//! - Keeps running even if the Store window is closed.
//! - Shares live progress with one or more open windows at once.
//! - Automatically retries on network drops, cancels cleanly, and writes
//!   `operation-active.json` to detect and repair interrupted operations.
//! - Shuts down once the queue is empty with no connected clients (0% idle CPU).
use crate::{
    catalog, files, flatpak,
    model::{ActiveOperation, Failure, RequestJob, StateJob, failure, now_secs, runtime_dir},
    nix, state,
};
use anyhow::Result;
use nakar_language::{t, tr};
use rustix::{
    event::{PollFd, PollFlags, Timespec, poll},
    fs::{FlockOperation, flock},
};
use serde_json::{Value, json};
use std::{
    collections::VecDeque,
    env,
    fs::{self, File},
    io::{BufRead, BufReader, Write},
    os::unix::{
        fs::PermissionsExt,
        net::{UnixListener, UnixStream},
        process::CommandExt,
    },
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        Arc, Condvar, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

const MAX_NETWORK_RETRIES: u8 = 2;
const A_SECOND: Timespec = Timespec {
    tv_sec: 1,
    tv_nsec: 0,
};

pub fn path_socket() -> PathBuf {
    runtime_dir().join("store-queue.sock")
}

fn mutex_path() -> PathBuf {
    runtime_dir().join("store-queue.lock")
}

struct Client {
    id: u64,
    stream: UnixStream,
}

struct QueueState {
    next_id: u64,
    client_next: u64,
    current: Option<StateJob>,
    cancel_current: Arc<AtomicBool>,
    pendings: VecDeque<(StateJob, RequestJob)>,
    clients: Vec<Client>,
    last_event: Instant,
    stop: bool,
}

impl QueueState {
    fn snapshot(&self) -> Value {
        let hist = state::load().history;
        let pend: Vec<&StateJob> = self.pendings.iter().map(|(s, _)| s).collect();
        json!({
            "current": self.current,
            "pendings": pend,
            "history": hist,
        })
    }

    fn spread(&mut self, msg: &Value) {
        let Ok(mut line) = serde_json::to_vec(msg) else {
            return;
        };
        line.push(b'\n');
        self.clients
            .retain_mut(|c| c.stream.write_all(&line).is_ok() && c.stream.flush().is_ok());
    }
}

fn send_line(stream: &mut UnixStream, v: &Value) -> bool {
    let Ok(mut raw) = serde_json::to_vec(v) else {
        return false;
    };
    raw.push(b'\n');
    stream.write_all(&raw).is_ok() && stream.flush().is_ok()
}

fn extract_error(err: &anyhow::Error) -> (&'static str, String) {
    if let Some(f) = err.downcast_ref::<Failure>() {
        (f.0, f.1.clone())
    } else {
        ("failed", err.to_string())
    }
}

fn run_one(
    pet: &RequestJob,
    cancel: &Arc<AtomicBool>,
    mut on_progress: impl FnMut(&str, f64, u64, u64),
) -> Result<()> {
    // the identifier ends up in a command and a path: only letters, numbers, dots, and dashes
    let healthy = |id: &str| {
        id.starts_with(|c: char| c.is_ascii_alphanumeric())
            && id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
    };
    if pet.origin != "nix"
        && pet.origin != "file"
        && matches!(
            pet.op.as_str(),
            "install" | "remove" | "update" | "rollback"
        )
        && !(healthy(&pet.id) && (pet.remote.is_empty() || healthy(&pet.remote)))
    {
        return Err(failure("input", t("That app name is not valid")));
    }
    match pet.op.as_str() {
        "install" => {
            if pet.origin == "nix" {
                nix::install(
                    &pet.id,
                    pet.allow_unfree,
                    pet.allow_insecure,
                    cancel,
                    |phase, p| on_progress(phase, p, 0, 0),
                )?;
            } else {
                flatpak::install(&pet.id, &pet.remote, cancel, |av| {
                    on_progress(&av.phase, av.progress, av.speed, av.remaining);
                })?;
            }
            state::register_installation(&pet.id);
            Ok(())
        }
        "remove" => {
            if pet.origin == "nix" {
                on_progress(t("Removing from Nix profile…"), 35.0, 0, 0);
                nix::remove(&pet.id)?;
                on_progress(t("Removed"), 100.0, 0, 0);
                Ok(())
            } else if pet.origin == "file" {
                on_progress(t("Removing AppImage…"), 35.0, 0, 0);
                files::remove_appimage(&pet.id)?;
                on_progress(t("Removed"), 100.0, 0, 0);
                Ok(())
            } else {
                flatpak::remove(&pet.id, pet.delete_data, cancel, |av| {
                    on_progress(&av.phase, av.progress, av.speed, av.remaining);
                })
            }
        }
        "update" => flatpak::update(Some(&pet.id), cancel, |av| {
            on_progress(&av.phase, av.progress, av.speed, av.remaining);
        }),
        "update_all" => flatpak::update(None, cancel, |av| {
            on_progress(&av.phase, av.progress, av.speed, av.remaining);
        }),
        "rollback" => flatpak::back_version(&pet.id, &pet.commit, cancel, |av| {
            on_progress(&av.phase, av.progress, av.speed, av.remaining);
        }),
        "repair" => flatpak::repair(cancel, |av| {
            on_progress(&av.phase, av.progress, av.speed, av.remaining);
        }),
        "file_install" => {
            let p = Path::new(&pet.path);
            let ext = p
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if ext == "flatpakref" || ext == "flatpak" {
                flatpak::install_file_flatpak(p, cancel, |av| {
                    on_progress(&av.phase, av.progress, av.speed, av.remaining);
                })
            } else {
                on_progress(t("Integrating AppImage…"), 40.0, 0, 0);
                let reg = files::install_appimage(
                    p,
                    (!pet.name.is_empty()).then_some(pet.name.as_str()),
                )?;
                state::register_installation(&format!("file:{}", reg.id));
                on_progress(t("Installed"), 100.0, 0, 0);
                Ok(())
            }
        }
        "file_remove" => {
            on_progress(t("Removing app…"), 40.0, 0, 0);
            files::remove_appimage(&pet.id)?;
            on_progress(t("Removed"), 100.0, 0, 0);
            Ok(())
        }
        "synchronize" => {
            on_progress(t("Downloading catalog updates…"), 25.0, 0, 0);
            let _ = catalog::download_appstream(true)?;
            on_progress(t("Updating index…"), 75.0, 0, 0);
            let _ = catalog::Catalog::load();
            on_progress(t("Catalog up to date"), 100.0, 0, 0);
            Ok(())
        }
        _ => Err(failure("input", t("Unknown operation"))),
    }
}

/// Session job manager process (`nakar store queue`).
pub fn serve_queue() -> i32 {
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_IGN);
    }
    let dir = runtime_dir();
    if fs::create_dir_all(&dir).is_err() {
        return 1;
    }
    let _ = fs::set_permissions(&dir, fs::Permissions::from_mode(0o700));
    let Ok(lock_file) = File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(mutex_path())
    else {
        return 1;
    };
    if flock(&lock_file, FlockOperation::NonBlockingLockExclusive).is_err() {
        return 0; // another manager is already alive
    }
    let sock_path = path_socket();
    let _ = fs::remove_file(&sock_path);
    let Ok(listener) = UnixListener::bind(&sock_path) else {
        return 1;
    };
    let _ = fs::set_permissions(&sock_path, fs::Permissions::from_mode(0o600));
    let _ = listener.set_nonblocking(true);

    let shared = Arc::new((
        Mutex::new(QueueState {
            // continues the history count: two jobs never share a number
            next_id: 1 + state::load()
                .history
                .iter()
                .map(|t| t.job_id)
                .max()
                .unwrap_or(0),
            client_next: 1,
            current: None,
            cancel_current: Arc::new(AtomicBool::new(false)),
            pendings: VecDeque::new(),
            clients: Vec::new(),
            last_event: Instant::now(),
            stop: false,
        }),
        Condvar::new(),
    ));

    // Job runner thread (one at a time, with retry on network failures).
    let w_shared = shared.clone();
    let worker = thread::spawn(move || {
        loop {
            let (mut job, pet, cancel) = {
                let (lock, cvar) = &*w_shared;
                let mut g = lock.lock().unwrap();
                while g.pendings.is_empty() && !g.stop {
                    g = cvar.wait(g).unwrap();
                }
                if g.stop && g.pendings.is_empty() {
                    break;
                }
                let Some((mut st, pet)) = g.pendings.pop_front() else {
                    continue;
                };
                st.state = "ongoing".into();
                st.started = now_secs();
                let c = Arc::new(AtomicBool::new(false));
                g.current = Some(st.clone());
                g.cancel_current = c.clone();
                g.last_event = Instant::now();
                let snap = g.snapshot();
                g.spread(&json!({"event": "queue", "data": snap}));
                (st, pet, c)
            };

            state::save_active_operation(&ActiveOperation {
                pid: std::process::id(),
                job_id: job.job_id,
                op: job.op.clone(),
                id: job.id.clone(),
                name: job.name.clone(),
                origin: job.origin.clone(),
                started: job.started,
            });

            let mut attempt = 0u8;
            let res_final = loop {
                attempt += 1;
                job.attempt = attempt;
                let res = run_one(&pet, &cancel, |phase, prog, vel, rest| {
                    job.phase = phase.to_string();
                    job.progress = prog;
                    job.speed = vel;
                    job.remaining = rest;
                    let mut g = w_shared.0.lock().unwrap();
                    g.current = Some(job.clone());
                    g.last_event = Instant::now();
                    g.spread(&json!({"event": "job", "data": job}));
                });
                match res {
                    Ok(()) => break Ok(()),
                    Err(e) => {
                        let (code, _) = extract_error(&e);
                        if code == "network"
                            && attempt <= MAX_NETWORK_RETRIES
                            && !cancel.load(Ordering::Relaxed)
                        {
                            job.state = "retrying".into();
                            job.phase = tr!(
                                "Connection lost, retrying ({attempt}/{max})…",
                                attempt = attempt,
                                max = MAX_NETWORK_RETRIES
                            );
                            job.speed = 0;
                            {
                                let mut g = w_shared.0.lock().unwrap();
                                g.current = Some(job.clone());
                                g.spread(&json!({"event": "job", "data": job}));
                            }
                            let delay = env::var("NAKAR_STORE_RETRY_MS")
                                .ok()
                                .and_then(|s| s.parse::<u64>().ok())
                                .unwrap_or(1500);
                            let end = Instant::now() + Duration::from_millis(delay);
                            while Instant::now() < end {
                                if cancel.load(Ordering::Relaxed) {
                                    break;
                                }
                                thread::sleep(Duration::from_millis(50));
                            }
                            if cancel.load(Ordering::Relaxed) {
                                break Err(failure("cancelled", t("Operation cancelled")));
                            }
                            job.state = "ongoing".into();
                            continue;
                        }
                        break Err(e);
                    }
                }
            };

            state::delete_active_operation();
            job.finished = now_secs();
            job.speed = 0;
            job.remaining = 0;
            match res_final {
                Ok(()) => {
                    job.state = "done".into();
                    job.progress = 100.0;
                    if job.phase.is_empty() {
                        job.phase = t("Completed").into();
                    }
                }
                Err(e) => {
                    let (code, msg) = extract_error(&e);
                    job.state = if code == "cancelled" {
                        "cancelled".into()
                    } else {
                        "error".into()
                    };
                    job.code = code.into();
                    job.error = msg.clone();
                    job.phase = msg;
                }
            }
            state::add_history(job.clone());
            let mut g = w_shared.0.lock().unwrap();
            g.current = None;
            g.last_event = Instant::now();
            g.spread(&json!({"event": "job", "data": job}));
            let snap = g.snapshot();
            g.spread(&json!({"event": "queue", "data": snap}));
        }
    });

    // Main loop: accepts new connections and shuts down after sitting idle with no clients.
    loop {
        match listener.accept() {
            Ok((stream, _)) => {
                let _ = stream.set_nonblocking(false);
                // a hung window does not stall the queue
                let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));
                if let Ok(writer) = stream.try_clone() {
                    let s_cli = shared.clone();
                    thread::spawn(move || serve_client(stream, writer, s_cli));
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                let exit = {
                    let g = shared.0.lock().unwrap();
                    g.current.is_none()
                        && g.pendings.is_empty()
                        && g.clients.is_empty()
                        && g.last_event.elapsed() >= Duration::from_secs(3)
                };
                if exit {
                    let mut g = shared.0.lock().unwrap();
                    g.stop = true;
                    shared.1.notify_all();
                    break;
                }
                // sleeps until someone calls
                let mut fds = [PollFd::new(&listener, PollFlags::IN)];
                let _ = poll(&mut fds, Some(&A_SECOND));
            }
            Err(_) => break,
        }
    }

    let _ = worker.join();
    let _ = fs::remove_file(&sock_path);
    drop(lock_file);
    0
}

fn serve_client(
    reader_stream: UnixStream,
    mut writer: UnixStream,
    shared: Arc<(Mutex<QueueState>, Condvar)>,
) {
    let br = BufReader::new(reader_stream);
    let mut subscribed = None;

    for line in br.lines().map_while(std::io::Result::ok) {
        let Ok(v) = serde_json::from_str::<Value>(line.trim()) else {
            continue;
        };
        let cmd = v["cmd"].as_str().unwrap_or("");
        match cmd {
            "subscribe" => {
                let snap = {
                    let mut g = shared.0.lock().unwrap();
                    if subscribed.is_none()
                        && let Ok(stream) = writer.try_clone()
                    {
                        let id = g.client_next;
                        g.client_next += 1;
                        g.clients.push(Client { id, stream });
                        subscribed = Some(id);
                    }
                    g.last_event = Instant::now();
                    g.snapshot()
                };
                let _ = send_line(&mut writer, &json!({"event": "queue", "data": snap}));
            }
            "state" => {
                let snap = {
                    let mut g = shared.0.lock().unwrap();
                    g.last_event = Instant::now();
                    g.snapshot()
                };
                let _ = send_line(&mut writer, &json!({"ok": true, "data": snap}));
            }
            "enqueue" => {
                let Ok(pet) = serde_json::from_value::<RequestJob>(v["request"].clone()) else {
                    let _ = send_line(
                        &mut writer,
                        &json!({"ok": false, "code": "input", "error": t("Invalid job request")}),
                    );
                    continue;
                };
                let (tid, snap) = {
                    let (lock, cvar) = &*shared;
                    let mut g = lock.lock().unwrap();
                    // Avoid exact duplicates in the queue
                    if g.current
                        .as_ref()
                        .is_some_and(|a| a.id == pet.id && a.op == pet.op)
                        || g.pendings
                            .iter()
                            .any(|(s, _)| s.id == pet.id && s.op == pet.op)
                    {
                        let snap = g.snapshot();
                        let _ = send_line(
                            &mut writer,
                            &json!({"ok": false, "code": "busy", "error": t("That operation is already queued"), "data": snap}),
                        );
                        continue;
                    }
                    let id = g.next_id;
                    g.next_id += 1;
                    let st = StateJob {
                        job_id: id,
                        op: pet.op.clone(),
                        id: pet.id.clone(),
                        name: if pet.name.is_empty() {
                            pet.id.clone()
                        } else {
                            pet.name.clone()
                        },
                        origin: if pet.origin.is_empty() {
                            "flathub".into()
                        } else {
                            pet.origin.clone()
                        },
                        icon: pet.icon.clone(),
                        state: "in_queue".into(),
                        phase: t("Queued…").into(),
                        progress: -1.0,
                        speed: 0,
                        remaining: 0,
                        downloaded: 0,
                        total: 0,
                        attempt: 0,
                        error: String::new(),
                        code: String::new(),
                        started: 0,
                        finished: 0,
                        request_detail: Some(pet.clone()),
                    };
                    g.pendings.push_back((st, pet));
                    g.last_event = Instant::now();
                    let snap = g.snapshot();
                    g.spread(&json!({"event": "queue", "data": snap}));
                    cvar.notify_all();
                    (id, snap)
                };
                let _ = send_line(
                    &mut writer,
                    &json!({"ok": true, "data": {"jobId": tid, "queue": snap}}),
                );
            }
            "cancel" => {
                let tid = v["jobId"].as_u64().unwrap_or(0);
                let mut g = shared.0.lock().unwrap();
                let mut ok = false;
                if g.current
                    .as_ref()
                    .is_some_and(|a| a.job_id == tid || tid == 0)
                {
                    g.cancel_current.store(true, Ordering::Relaxed);
                    ok = true;
                } else if let Some(pos) = g.pendings.iter().position(|(s, _)| s.job_id == tid) {
                    if let Some((mut st, _)) = g.pendings.remove(pos) {
                        st.state = "cancelled".into();
                        st.phase = t("Canceled").into();
                        st.finished = now_secs();
                        state::add_history(st.clone());
                        g.spread(&json!({"event": "job", "data": st}));
                    }
                    ok = true;
                }
                g.last_event = Instant::now();
                let snap = g.snapshot();
                g.spread(&json!({"event": "queue", "data": snap}));
                let _ = send_line(&mut writer, &json!({"ok": ok, "data": snap}));
            }
            _ => {}
        }
    }

    // The window closed: with nobody watching, the manager may shut down
    let mut g = shared.0.lock().unwrap();
    g.clients.retain(|c| Some(c.id) != subscribed);
    g.last_event = Instant::now();
}

/// Connects to the job manager if active (without starting it when idle).
pub fn connect_if_active() -> Option<UnixStream> {
    UnixStream::connect(path_socket()).ok()
}

/// Connects to the job manager or starts it detached (`setsid`) so it survives the window.
pub fn connect_or_launch() -> Result<UnixStream> {
    if let Ok(s) = UnixStream::connect(path_socket()) {
        return Ok(s);
    }
    let bin = env::var_os("NAKAR_BIN").map_or_else(env::current_exe, |b| Ok(PathBuf::from(b)))?;
    let mut cmd = Command::new(bin);
    cmd.args(["store", "queue"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    unsafe {
        cmd.pre_exec(|| {
            libc::setsid();
            Ok(())
        });
    }
    cmd.spawn().map_err(|e| {
        failure(
            "failed",
            tr!("Could not start the download manager: {e}", e = e),
        )
    })?;
    let lim = Instant::now() + Duration::from_secs(3);
    while Instant::now() < lim {
        if let Ok(s) = UnixStream::connect(path_socket()) {
            return Ok(s);
        }
        thread::sleep(Duration::from_millis(35));
    }
    Err(failure(
        "failed",
        t("The download manager took too long to respond"),
    ))
}

pub fn request_queue(msg: &Value, launch: bool) -> Result<Value> {
    match ask(msg, launch) {
        // it was just shutting down: the next one is already ready
        Ok(None) => {
            thread::sleep(Duration::from_millis(150));
            ask(msg, launch)?
        }
        r => r?,
    }
    .ok_or_else(|| failure("failed", t("The download queue is not responding")))
}

/// `None` if the manager closed without answering.
fn ask(msg: &Value, launch: bool) -> Result<Option<Value>> {
    let mut s = if launch {
        connect_or_launch()?
    } else if let Some(c) = connect_if_active() {
        c
    } else {
        return Ok(Some(json!({
            "ok": true,
            "data": {
                "current": null,
                "pendings": [],
                "history": state::load().history
            }
        })));
    };
    let _ = s.set_read_timeout(Some(Duration::from_secs(5)));
    if !send_line(&mut s, msg) {
        return Ok(None);
    }
    let mut line = String::new();
    if BufReader::new(s).read_line(&mut line)? == 0 {
        return Ok(None);
    }
    serde_json::from_str(line.trim())
        .map(Some)
        .map_err(|_| failure("failed", t("Unexpected response from the download queue")))
}

pub fn enqueue(pet: &RequestJob) -> Result<Value> {
    let resp = request_queue(&json!({"cmd": "enqueue", "request": pet}), true)?;
    if resp["ok"].as_bool() == Some(true) {
        Ok(resp["data"].clone())
    } else {
        let code = resp["code"].as_str().unwrap_or("failed");
        let msg = resp["error"]
            .as_str()
            .unwrap_or(t("Could not add the job to the queue"));
        let static_code: &'static str = match code {
            "busy" => "busy",
            "input" => "input",
            _ => "failed",
        };
        Err(failure(static_code, msg))
    }
}

pub fn cancel(job_id: u64) -> Result<Value> {
    let resp = request_queue(&json!({"cmd": "cancel", "jobId": job_id}), false)?;
    Ok(resp["data"].clone())
}

pub fn queue_state() -> Value {
    request_queue(&json!({"cmd": "state"}), false)
        .ok()
        .and_then(|v| v.get("data").cloned())
        .unwrap_or_else(|| {
            json!({
                "current": null,
                "pendings": [],
                "history": state::load().history
            })
        })
}

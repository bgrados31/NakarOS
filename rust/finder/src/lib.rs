//! Interactive search for the launcher menu (`nakar search`).
pub mod calc;
pub mod calculator;
pub mod index;

use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    io::{self, BufRead, Write},
    sync::{
        Arc, Condvar, Mutex, RwLock,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    thread,
};

#[derive(Deserialize)]
struct Query {
    id: u64,
    q: String,
}

#[derive(Serialize)]
struct StoreHit {
    title: String,
    detail: String,
    target: String,
}

#[derive(Serialize)]
struct Reply {
    id: u64,
    calc: Option<calc::CalcResult>,
    files: Vec<index::FileHit>,
    #[serde(skip_serializing_if = "Option::is_none")]
    store: Option<StoreHit>,
    done: bool,
}

struct Shared {
    entries: RwLock<Vec<index::Entry>>,
    recents: RwLock<HashSet<String>>,
    ready: AtomicBool,
    latest_id: AtomicU64,
    pending: Mutex<WorkerMsg>,
    cvar: Condvar,
}

#[derive(Default)]
struct WorkerMsg {
    query: Option<(u64, String)>,
    index_refreshed: bool,
    stop: bool,
}

fn setup_lifecycle() {
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_IGN);
        libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM);
        if libc::getppid() == 1 {
            std::process::exit(0);
        }
    }
}

fn emit(out: &mut io::StdoutLock<'_>, reply: &Reply) -> bool {
    serde_json::to_writer(&mut *out, reply).is_ok()
        && out.write_all(b"\n").is_ok()
        && out.flush().is_ok()
}

pub fn main(_args: &[String]) -> i32 {
    setup_lifecycle();
    let home = index::home_dir();
    let cache = index::cache_path();

    // Synchronous load of the previous disk index to respond in milliseconds.
    let initial = index::load_disk(&cache);
    let recents = index::load_recents(&home);

    let shared = Arc::new(Shared {
        entries: RwLock::new(initial),
        recents: RwLock::new(recents),
        ready: AtomicBool::new(false),
        latest_id: AtomicU64::new(0),
        pending: Mutex::new(WorkerMsg::default()),
        cvar: Condvar::new(),
    });

    // Background thread that updates the index from disk and saves the cache.
    let bg_shared = shared.clone();
    let bg_home = home.clone();
    let bg_cache = cache.clone();
    thread::spawn(move || {
        let fresh = index::walk_home(&bg_home);
        let fresh_recents = index::load_recents(&bg_home);
        let _ = index::save_disk(&bg_cache, &fresh);
        if let Ok(mut g) = bg_shared.entries.write() {
            *g = fresh;
        }
        if let Ok(mut g) = bg_shared.recents.write() {
            *g = fresh_recents;
        }
        bg_shared.ready.store(true, Ordering::Release);
        if let Ok(mut m) = bg_shared.pending.lock() {
            m.index_refreshed = true;
            bg_shared.cvar.notify_one();
        }
    });

    // Search thread: handles the latest query and re-emits when the refresh finishes.
    let w_shared = shared.clone();
    let w_home = home.clone();
    let worker = thread::spawn(move || {
        let stdout = io::stdout();
        let mut out = stdout.lock();
        let mut last_open: Option<(u64, String, Option<calc::CalcResult>)> = None;

        loop {
            let (next_q, refreshed) = {
                let mut g = w_shared.pending.lock().unwrap();
                while g.query.is_none() && !g.index_refreshed && !g.stop {
                    g = w_shared.cvar.wait(g).unwrap();
                }
                if g.stop {
                    break;
                }
                let q = g.query.take();
                let r = g.index_refreshed;
                g.index_refreshed = false;
                (q, r)
            };

            if let Some((id, q)) = next_q {
                if w_shared.latest_id.load(Ordering::Relaxed) != id {
                    continue;
                }
                let calc_res = calc::evaluate(&q);
                if q.trim().is_empty() {
                    last_open = None;
                    if !emit(
                        &mut out,
                        &Reply {
                            id,
                            calc: None,
                            files: Vec::new(),
                            store: None,
                            done: true,
                        },
                    ) {
                        break;
                    }
                    continue;
                }
                let ready = w_shared.ready.load(Ordering::Acquire);
                let files = {
                    let entries = w_shared.entries.read().unwrap();
                    let recents = w_shared.recents.read().unwrap();
                    index::search(&entries, &w_home, &recents, &q, id, &w_shared.latest_id)
                };
                let Some(files) = files else {
                    continue;
                };
                if w_shared.latest_id.load(Ordering::Relaxed) != id {
                    continue;
                }
                let store = if calc_res.is_none() {
                    nakar_store::finder_suggestion(&q).map(|(title, detail, target)| StoreHit {
                        title,
                        detail,
                        target,
                    })
                } else {
                    None
                };
                let reply = Reply {
                    id,
                    calc: calc_res.clone(),
                    files,
                    store,
                    done: ready,
                };
                if !emit(&mut out, &reply) {
                    break;
                }
                last_open = if ready { None } else { Some((id, q, calc_res)) };
            } else if refreshed
                && let Some((id, q, calc_res)) = last_open.take()
                && w_shared.latest_id.load(Ordering::Relaxed) == id
            {
                let files = {
                    let entries = w_shared.entries.read().unwrap();
                    let recents = w_shared.recents.read().unwrap();
                    index::search(&entries, &w_home, &recents, &q, id, &w_shared.latest_id)
                };
                let store = if calc_res.is_none() {
                    nakar_store::finder_suggestion(&q).map(|(title, detail, target)| StoreHit {
                        title,
                        detail,
                        target,
                    })
                } else {
                    None
                };
                if let Some(files) = files
                    && w_shared.latest_id.load(Ordering::Relaxed) == id
                    && !emit(
                        &mut out,
                        &Reply {
                            id,
                            calc: calc_res,
                            files,
                            store,
                            done: true,
                        },
                    )
                {
                    break;
                }
            }
        }
    });

    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        let Ok(line) = line else {
            break;
        };
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Ok(q) = serde_json::from_str::<Query>(trimmed) else {
            continue;
        };
        shared.latest_id.store(q.id, Ordering::Relaxed);
        if let Ok(mut g) = shared.pending.lock() {
            g.query = Some((q.id, q.q));
            shared.cvar.notify_one();
        }
    }

    if let Ok(mut g) = shared.pending.lock() {
        g.stop = true;
        shared.cvar.notify_one();
    }
    let _ = worker.join();
    0
}

//! NakarOS Documents engine (`nakar documents`).
//! Live mode (`listen`): a single thread owning PDFium with a priority queue
//! (LIFO for `paint`, FIFO for thumbnails `low:true`, and interleaved during long commands),
//! 200 MB BMP cache in `$XDG_RUNTIME_DIR`, PDF editing, drafts, spreadsheets, and plain text.
mod draft;
mod edit;
mod export;
mod office;
mod pdfium;
mod recent;
mod sheets;
mod text;

use anyhow::{Result, bail, ensure};
use inotify::{Inotify, WatchMask};
use serde_json::{Value as V, json};
use std::{
    collections::VecDeque,
    env, fs,
    io::{self, Read, Write},
    os::{
        fd::AsRawFd,
        unix::{
            fs::{MetadataExt, PermissionsExt},
            net::UnixStream,
        },
    },
    path::{Path, PathBuf},
    sync::{
        Arc, Condvar, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    thread,
    time::{SystemTime, UNIX_EPOCH},
};

const MAX_RENDER_CACHE: u64 = 200 * 1024 * 1024;

#[derive(Debug)]
pub(crate) struct Failure(pub &'static str, pub String);
impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.1)
    }
}
impl std::error::Error for Failure {}

pub(crate) fn failure(code: &'static str, msg: impl Into<String>) -> anyhow::Error {
    Failure(code, msg.into()).into()
}

static OUT_LOCK: Mutex<()> = Mutex::new(());
static SIG_STOP: AtomicBool = AtomicBool::new(false);

extern "C" fn on_signal(_: libc::c_int) {
    SIG_STOP.store(true, Ordering::Relaxed);
}

pub(crate) fn emit(v: V) -> Result<()> {
    let _g = OUT_LOCK.lock().unwrap();
    let mut out = io::stdout().lock();
    serde_json::to_writer(&mut out, &v)?;
    out.write_all(b"\n")?;
    out.flush()?;
    Ok(())
}

pub(crate) fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

pub(crate) fn file_size_mtime(path: &Path) -> (u64, i64) {
    match fs::metadata(path) {
        Ok(m) => {
            let mtime = m.mtime().saturating_mul(1000) + m.mtime_nsec() / 1_000_000;
            (m.len(), mtime)
        }
        Err(_) => (0, 0),
    }
}

pub(crate) fn home_dir() -> PathBuf {
    env::var_os("HOME")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/"))
}

fn runtime_dir() -> PathBuf {
    env::var_os("XDG_RUNTIME_DIR")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(env::temp_dir)
}

/// Deletes `nakar-documents-<pid>` folders from dead processes.
fn clean_orphans() {
    let rt = runtime_dir();
    let Ok(rd) = fs::read_dir(&rt) else { return };
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if let Some(pid_s) = name.strip_prefix("nakar-documents-")
            && pid_s.bytes().all(|b| b.is_ascii_digit())
            && !pid_s.is_empty()
            && !Path::new(&format!("/proc/{pid_s}")).exists()
        {
            let _ = fs::remove_dir_all(e.path());
        }
    }
}

pub(crate) struct RenderCache {
    dir: PathBuf,
    seq: AtomicU64,
}

impl RenderCache {
    fn new() -> Result<Self> {
        clean_orphans();
        let dir = runtime_dir().join(format!("nakar-documents-{}", std::process::id()));
        fs::create_dir_all(&dir)?;
        let _ = fs::set_permissions(&dir, fs::Permissions::from_mode(0o700));
        Ok(Self {
            dir,
            seq: AtomicU64::new(0),
        })
    }

    pub(crate) fn next_bmp(&self, page: usize) -> PathBuf {
        self.evict_if_full();
        let n = self.seq.fetch_add(1, Ordering::Relaxed);
        self.dir.join(format!("p{page}_{n}.bmp"))
    }

    fn evict_if_full(&self) {
        let Ok(rd) = fs::read_dir(&self.dir) else {
            return;
        };
        let mut files: Vec<(SystemTime, u64, PathBuf)> = Vec::new();
        let mut total = 0u64;
        for e in rd.flatten() {
            let p = e.path();
            if let Ok(m) = fs::metadata(&p)
                && m.is_file()
            {
                let sz = m.len();
                total = total.saturating_add(sz);
                let ts = m.modified().unwrap_or(SystemTime::UNIX_EPOCH);
                files.push((ts, sz, p));
            }
        }
        if total <= MAX_RENDER_CACHE {
            return;
        }
        files.sort_by_key(|(ts, _, _)| *ts);
        let target = MAX_RENDER_CACHE * 8 / 10;
        for (_, sz, p) in files {
            if total <= target {
                break;
            }
            if fs::remove_file(&p).is_ok() {
                total = total.saturating_sub(sz);
            }
        }
    }
}

impl Drop for RenderCache {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

struct Req {
    id: Option<V>,
    id_key: Option<String>,
    op: String,
    body: V,
}

struct Queue {
    cmds: VecDeque<Req>,
    paints: Vec<Req>,          // LIFO: the most recently requested goes first
    low_paints: VecDeque<Req>, // FIFO: thumbnails behind all normal paints
    running_id: Option<String>,
    running_cancel: Arc<AtomicBool>,
    closed: bool,
}

enum DocOpen<'a> {
    Nothing,
    Pdf(pdfium::PdfDoc<'a>),
    Sheet(sheets::Book),
    Text(text::TextDoc),
}

/// Notifies when another program changes the open file. Our own writes do not count: compared against how we left it.
struct FileWatcher {
    path: PathBuf,
    known: Arc<Mutex<(u64, i64)>>,
    _alive: UnixStream, // when dropped, the watcher stops
}

impl FileWatcher {
    /// Saves with the watcher paused and records how the file was left.
    fn meanwhile<T>(w: Option<&Self>, f: impl FnOnce() -> T) -> T {
        let mut known = w.map(|w| w.known.lock().unwrap());
        let out = f();
        if let (Some(k), Some(w)) = (known.as_mut(), w) {
            **k = file_size_mtime(&w.path);
        }
        out
    }
}

fn watch_file(path: PathBuf) -> Option<FileWatcher> {
    let fname = path.file_name()?.to_os_string();
    let mut inot = Inotify::init().ok()?;
    inot.watches()
        .add(path.parent()?, WatchMask::CLOSE_WRITE | WatchMask::MOVED_TO)
        .ok()?;
    let (alive, end) = UnixStream::pair().ok()?;
    let known = Arc::new(Mutex::new(file_size_mtime(&path)));
    let (known_bg, path_bg) = (known.clone(), path.clone());
    thread::spawn(move || {
        let mut buf = [0u8; 4096];
        loop {
            let mut fds = [inot.as_raw_fd(), end.as_raw_fd()].map(|fd| libc::pollfd {
                fd,
                events: libc::POLLIN,
                revents: 0,
            });
            let n = unsafe { libc::poll(fds.as_mut_ptr(), 2, -1) };
            if fds[1].revents != 0 || (n < 0 && SIG_STOP.load(Ordering::Relaxed)) {
                return;
            }
            let hit = inot
                .read_events(&mut buf)
                .is_ok_and(|mut events| events.any(|e| e.name == Some(fname.as_os_str())));
            if !hit {
                continue;
            }
            let mut k = known_bg.lock().unwrap();
            let now = file_size_mtime(&path_bg);
            if *k != now {
                *k = now;
                let _ = emit(json!({"event": "change"}));
            }
        }
    });
    Some(FileWatcher {
        path,
        known,
        _alive: alive,
    })
}

fn has_header_pdf(path: &Path) -> bool {
    let Ok(mut f) = fs::File::open(path) else {
        return false;
    };
    let mut buf = [0u8; 1024];
    let Ok(n) = f.read(&mut buf) else {
        return false;
    };
    buf[..n].windows(5).any(|w| w == b"%PDF-")
}

fn pack(res: Result<V>, id: Option<V>) -> V {
    let mut resp = match res {
        Ok(data) => json!({"ok": true, "data": data}),
        Err(e) => {
            let (code, msg) = if let Some(f) = e.downcast_ref::<Failure>() {
                (f.0, f.1.clone())
            } else {
                ("format", e.to_string())
            };
            json!({"ok": false, "error": msg, "code": code})
        }
    };
    if let Some(id_v) = id {
        resp["id"] = id_v;
    }
    resp
}

fn run_paint(pdf: &pdfium::PdfDoc<'_>, body: &V, render_cache: &RenderCache) -> Result<V> {
    let page = body["page"].as_u64().unwrap_or(0) as usize;
    let w = body["w"].as_u64().unwrap_or(1200) as u32;
    let h = body["h"].as_u64().map(|x| x as u32);
    let clip = body["clip"].as_array().and_then(|a| {
        if a.len() == 4 {
            Some([
                a[0].as_f64()?,
                a[1].as_f64()?,
                a[2].as_f64()?,
                a[3].as_f64()?,
            ])
        } else {
            None
        }
    });
    let night = body["night"].as_bool().unwrap_or(false);
    let out = render_cache.next_bmp(page);
    pdf.paint(page, w, h, clip, night, &out)
        .map(|(rw, rh)| json!({"file": out, "w": rw, "h": rh}))
}

/// Dispatches pending normal `paint` requests in the queue (non-blocking) during long commands.
fn drain_painted(
    pdf: &pdfium::PdfDoc<'_>,
    shared: &Arc<(Mutex<Queue>, Condvar)>,
    render_cache: &RenderCache,
) {
    loop {
        let next = {
            let mut g = shared.0.lock().unwrap();
            g.paints.pop()
        };
        let Some(p_req) = next else { break };
        let res = run_paint(pdf, &p_req.body, render_cache);
        let _ = emit(pack(res, p_req.id));
    }
}

fn listen() -> i32 {
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_IGN);
        libc::signal(libc::SIGXFSZ, libc::SIG_IGN);
        libc::signal(libc::SIGTERM, on_signal as *const () as libc::sighandler_t);
        libc::signal(libc::SIGINT, on_signal as *const () as libc::sighandler_t);
        libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM);
    }

    office::clean_cache_old();
    draft::clean_old();
    let Ok(render_cache) = RenderCache::new() else {
        let _ = emit(
            json!({"ok": false, "code": "perm", "error": nakar_language::t("Could not create temporary cache")}),
        );
        return 1;
    };

    let shared = Arc::new((
        Mutex::new(Queue {
            cmds: VecDeque::new(),
            paints: Vec::new(),
            low_paints: VecDeque::new(),
            running_id: None,
            running_cancel: Arc::new(AtomicBool::new(false)),
            closed: false,
        }),
        Condvar::new(),
    ));

    // Stdin reader thread: enqueues requests and cancels directly in the queues without growing memory.
    let reader_q = shared.clone();
    thread::spawn(move || {
        for line in io::stdin().lines().map_while(io::Result::ok) {
            let t = line.trim();
            if t.is_empty() {
                continue;
            }
            let Ok(v) = serde_json::from_str::<V>(t) else {
                let _ = emit(
                    json!({"ok": false, "code": "input", "error": nakar_language::t("Invalid JSON")}),
                );
                continue;
            };
            let (lock, cvar) = &*reader_q;
            let mut g = lock.lock().unwrap();
            if v["cancel"] == true {
                let mut dropped: Vec<Option<V>> = Vec::new();
                if let Some(id_v) = v.get("id") {
                    let k = id_v.to_string();
                    if g.running_id.as_deref() == Some(k.as_str()) {
                        g.running_cancel.store(true, Ordering::Relaxed);
                    }
                    if let Some(pos) = g.cmds.iter().position(|r| r.id_key.as_deref() == Some(&k))
                        && let Some(r) = g.cmds.remove(pos)
                    {
                        dropped.push(r.id);
                    }
                    if let Some(pos) = g
                        .paints
                        .iter()
                        .position(|r| r.id_key.as_deref() == Some(&k))
                    {
                        let r = g.paints.remove(pos);
                        dropped.push(r.id);
                    }
                    if let Some(pos) = g
                        .low_paints
                        .iter()
                        .position(|r| r.id_key.as_deref() == Some(&k))
                        && let Some(r) = g.low_paints.remove(pos)
                    {
                        dropped.push(r.id);
                    }
                } else {
                    g.running_cancel.store(true, Ordering::Relaxed);
                    for r in g.paints.drain(..) {
                        dropped.push(r.id);
                    }
                    for r in g.low_paints.drain(..) {
                        dropped.push(r.id);
                    }
                }
                drop(g);
                for id in dropped {
                    let _ = emit(pack(
                        Err(failure(
                            "cancelled",
                            nakar_language::t("Operation cancelled"),
                        )),
                        id,
                    ));
                }
                cvar.notify_one();
                continue;
            }
            let id = v.get("id").cloned();
            let id_key = id.as_ref().map(ToString::to_string);
            let op = v["do"].as_str().unwrap_or("").to_string();
            let is_low = v["low"].as_bool().unwrap_or(false);
            let req = Req {
                id,
                id_key,
                op: op.clone(),
                body: v,
            };
            if op == "paint" {
                if is_low {
                    g.low_paints.push_back(req);
                } else {
                    g.paints.push(req);
                }
            } else {
                g.cmds.push_back(req);
            }
            cvar.notify_one();
        }
        let (lock, cvar) = &*reader_q;
        let mut g = lock.lock().unwrap();
        g.closed = true;
        cvar.notify_one();
    });

    let mut doc: DocOpen<'_> = DocOpen::Nothing;
    let mut watcher: Option<FileWatcher> = None;

    let get_api =
        |slot: &mut Option<&'static pdfium::PdfiumApi>| -> Result<&'static pdfium::PdfiumApi> {
            if let Some(a) = *slot {
                return Ok(a);
            }
            let loaded = pdfium::PdfiumApi::load()?;
            let leaked: &'static pdfium::PdfiumApi = Box::leak(Box::new(loaded));
            *slot = Some(leaked);
            Ok(leaked)
        };
    let mut api_ref: Option<&'static pdfium::PdfiumApi> = None;

    loop {
        if SIG_STOP.load(Ordering::Relaxed) {
            break;
        }
        let (req, cancel_flag) = {
            let (lock, cvar) = &*shared;
            let mut g = lock.lock().unwrap();
            loop {
                if SIG_STOP.load(Ordering::Relaxed) {
                    return 0;
                }
                if let Some(r) = g
                    .cmds
                    .pop_front()
                    .or_else(|| g.paints.pop())
                    .or_else(|| g.low_paints.pop_front())
                {
                    let c = Arc::new(AtomicBool::new(false));
                    g.running_id = r.id_key.clone();
                    g.running_cancel = c.clone();
                    break (r, c);
                }
                if g.closed {
                    return 0;
                }
                let (ng, _) = cvar
                    .wait_timeout(g, std::time::Duration::from_millis(100))
                    .unwrap();
                g = ng;
            }
        };

        let res = match req.op.as_str() {
            "open" => {
                doc = DocOpen::Nothing;
                watcher = None;
                let path_s = req.body["path"].as_str().unwrap_or("");
                let pw = req.body["password"].as_str();
                if path_s.is_empty() {
                    Err(failure("input", nakar_language::t("Missing document path")))
                } else {
                    let p = PathBuf::from(path_s);
                    if !p.exists() {
                        Err(failure("missing", nakar_language::t("File not found")))
                    } else if !p.is_file() {
                        Err(failure("format", nakar_language::t("Path is not a file")))
                    } else {
                        let ext = p
                            .extension()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .to_ascii_lowercase();
                        if ext == "pdf" || has_header_pdf(&p) {
                            get_api(&mut api_ref).and_then(|api| {
                                let (mut d, mut info) =
                                    pdfium::PdfDoc::open(api, &p, p.clone(), pw, false)?;
                                // Recover draft if it exists and the original file has not changed.
                                if let Some(rec) = d.attempt_recover_draft() {
                                    info["recovered"] = json!(rec);
                                    info["undo"] = json!(d.can_undo());
                                    info["redo"] = json!(d.can_redo());
                                    info["dirty"] = json!(d.is_dirty());
                                    info["pages"] = json!(d.pages);
                                    info["sizes"] = json!(d.sizes);
                                }
                                doc = DocOpen::Pdf(d);
                                watcher = watch_file(p);
                                Ok(info)
                            })
                        } else {
                            match ext.as_str() {
                                "docx" | "doc" | "docm" | "dotx" | "odt" | "rtf" | "pptx"
                                | "ppt" | "odp" | "ppsx" | "pps" => {
                                    office::convert(&p, "pdf", &cancel_flag).and_then(|pdf_p| {
                                        let api = get_api(&mut api_ref)?;
                                        let (d, info) =
                                            pdfium::PdfDoc::open(api, &pdf_p, p.clone(), pw, true)?;
                                        doc = DocOpen::Pdf(d);
                                        watcher = watch_file(p);
                                        Ok(info)
                                    })
                                }
                                "xlsx" | "xlsm" => sheets::Book::open_xlsx(&p, p.clone(), false)
                                    .map(|l| {
                                        let info = l.info();
                                        doc = DocOpen::Sheet(l);
                                        watcher = watch_file(p);
                                        info
                                    }),
                                "xls" | "ods" => office::convert(&p, "xlsx", &cancel_flag)
                                    .and_then(|xp| {
                                        let l = sheets::Book::open_xlsx(&xp, p.clone(), true)?;
                                        let info = l.info();
                                        doc = DocOpen::Sheet(l);
                                        watcher = watch_file(p);
                                        Ok(info)
                                    }),
                                "csv" | "tsv" => sheets::Book::open_csv(&p).map(|l| {
                                    let info = l.info();
                                    doc = DocOpen::Sheet(l);
                                    watcher = watch_file(p);
                                    info
                                }),
                                _ => text::TextDoc::open(&p).map(|(td, info)| {
                                    doc = DocOpen::Text(td);
                                    watcher = watch_file(p);
                                    info
                                }),
                            }
                        }
                    }
                }
            }
            "paint" => match &doc {
                DocOpen::Pdf(pdf) => run_paint(pdf, &req.body, &render_cache),
                _ => Err(failure("format", nakar_language::t("No PDF is open"))),
            },
            "text" => match &doc {
                DocOpen::Pdf(pdf) => {
                    let page = req.body["page"].as_u64().unwrap_or(0) as usize;
                    pdf.text(page)
                        .map(|(text, boxes)| json!({"text": text, "boxes": boxes}))
                }
                _ => Err(failure("format", nakar_language::t("No PDF is open"))),
            },
            "links" => match &doc {
                DocOpen::Pdf(pdf) => {
                    let page = req.body["page"].as_u64().unwrap_or(0) as usize;
                    pdf.links(page).map(|list| json!(list))
                }
                _ => Err(failure("format", nakar_language::t("No PDF is open"))),
            },
            "index" => match &doc {
                DocOpen::Pdf(pdf) => Ok(json!(pdf.index())),
                _ => Ok(json!([])),
            },
            "search" => {
                let q = req.body["q"].as_str().unwrap_or("");
                let mc = req.body["matchCase"].as_bool().unwrap_or(false);
                let whole = req.body["whole"].as_bool().unwrap_or(false);
                match &doc {
                    DocOpen::Pdf(pdf) => {
                        let mut tick = || drain_painted(pdf, &shared, &render_cache);
                        pdf.search(q, mc, whole, &cancel_flag, req.id.as_ref(), &mut tick)
                            .map(|total| json!({"total": total}))
                    }
                    DocOpen::Sheet(book) => book
                        .search(q, mc, whole, &cancel_flag, req.id.as_ref())
                        .map(|total| json!({"total": total})),
                    _ => Ok(json!({"total": 0})),
                }
            }
            "marks" => match &mut doc {
                DocOpen::Pdf(pdf) => pdf.marks(),
                _ => Ok(json!({"notes": [], "fields": []})),
            },
            "change" => match &mut doc {
                DocOpen::Pdf(pdf) => {
                    let ops = req.body["ops"].as_array().cloned().unwrap_or_default();
                    pdf.change(ops)
                }
                _ => Err(failure("format", nakar_language::t("No PDF is open"))),
            },
            "undo" => match &mut doc {
                DocOpen::Pdf(pdf) => pdf.undo(),
                _ => Err(failure("format", nakar_language::t("No PDF is open"))),
            },
            "redo" => match &mut doc {
                DocOpen::Pdf(pdf) => pdf.redo(),
                _ => Err(failure("format", nakar_language::t("No PDF is open"))),
            },
            "forget" => match &mut doc {
                DocOpen::Pdf(pdf) => {
                    pdf.forget_draft();
                    Ok(json!({"ok": true}))
                }
                _ => Ok(json!({"ok": true})),
            },
            "save" => match &mut doc {
                DocOpen::Pdf(pdf) => {
                    let to = req.body["to"].as_str().map(PathBuf::from);
                    let to_copy = req.body["toCopy"].as_str().map(PathBuf::from);
                    let force = req.body["force"].as_bool().unwrap_or(false);
                    let out = FileWatcher::meanwhile(watcher.as_ref(), || {
                        pdf.save(to.as_deref(), to_copy.as_deref(), force)
                    });
                    if out.is_ok()
                        && to_copy.is_none()
                        && let Some(new_p) = to
                    {
                        watcher = watch_file(new_p);
                    }
                    out
                }
                _ => Err(failure("format", nakar_language::t("No PDF is open"))),
            },
            "flatten" => match &doc {
                DocOpen::Pdf(pdf) => {
                    let to = req.body["to"].as_str().unwrap_or("");
                    pdf.flatten(Path::new(to))
                }
                _ => Err(failure("format", nakar_language::t("No PDF is open"))),
            },
            "extract" => match &doc {
                DocOpen::Pdf(pdf) => {
                    let pages: Vec<usize> = req.body["pages"]
                        .as_array()
                        .map(|a| {
                            a.iter()
                                .filter_map(|x| x.as_u64().map(|n| n as usize))
                                .collect()
                        })
                        .unwrap_or_default();
                    let to = req.body["to"].as_str().unwrap_or("");
                    pdf.extract(&pages, Path::new(to))
                }
                _ => Err(failure("format", nakar_language::t("No PDF is open"))),
            },
            "images" => match &doc {
                DocOpen::Pdf(pdf) => {
                    let pages: Vec<usize> = req.body["pages"]
                        .as_array()
                        .map(|a| {
                            a.iter()
                                .filter_map(|x| x.as_u64().map(|n| n as usize))
                                .collect()
                        })
                        .unwrap_or_default();
                    let dir = req.body["dir"].as_str().unwrap_or("");
                    let dpi = req.body["dpi"].as_u64().unwrap_or(150) as u32;
                    let fmt = req.body["format"].as_str().unwrap_or("png");
                    let mut tick = || drain_painted(pdf, &shared, &render_cache);
                    pdf.export_images(&pages, Path::new(dir), dpi, fmt, &cancel_flag, &mut tick)
                }
                _ => Err(failure("format", nakar_language::t("No PDF is open"))),
            },
            "protect" => match &doc {
                DocOpen::Pdf(pdf) => {
                    let to = req.body["to"].as_str().unwrap_or("");
                    let pw = req.body["password"].as_str().unwrap_or("");
                    pdf.protect(Path::new(to), pw)
                }
                _ => Err(failure("format", nakar_language::t("No PDF is open"))),
            },
            "unprotect" => match &doc {
                DocOpen::Pdf(pdf) => {
                    let to = req.body["to"].as_str().unwrap_or("");
                    pdf.unprotect(Path::new(to))
                }
                _ => Err(failure("format", nakar_language::t("No PDF is open"))),
            },
            "light" => match &doc {
                DocOpen::Pdf(pdf) => {
                    let to = req.body["to"].as_str().unwrap_or("");
                    let mut tick = || drain_painted(pdf, &shared, &render_cache);
                    pdf.light(Path::new(to), &cancel_flag, &mut tick)
                }
                _ => Err(failure("format", nakar_language::t("No PDF is open"))),
            },
            "print" => match &doc {
                DocOpen::Pdf(pdf) => {
                    let pages: Option<Vec<usize>> = req.body["pages"].as_array().map(|a| {
                        a.iter()
                            .filter_map(|x| x.as_u64().map(|n| n as usize))
                            .collect()
                    });
                    let copies = req.body["copies"].as_u64().unwrap_or(1).clamp(1, 999) as u32;
                    match pdf.prepare_printing(pages.as_deref(), copies) {
                        Ok(job) => {
                            let bg_id = req.id;
                            thread::spawn(move || {
                                let res = export::run_printing(job);
                                let _ = emit(pack(res, bg_id));
                            });
                            {
                                let mut g = shared.0.lock().unwrap();
                                g.running_id = None;
                            }
                            continue;
                        }
                        Err(e) => Err(e),
                    }
                }
                _ => Err(failure("format", nakar_language::t("No PDF is open"))),
            },
            "sheets" => match &doc {
                DocOpen::Sheet(book) => Ok(json!(book.sheets_summary())),
                _ => Err(failure(
                    "format",
                    nakar_language::t("No spreadsheet is open"),
                )),
            },
            "cells" => match &doc {
                DocOpen::Sheet(book) => {
                    let sh = req.body["sheet"].as_u64().unwrap_or(0) as usize;
                    let row = req.body["row"].as_u64().unwrap_or(0) as usize;
                    let rows = req.body["rows"].as_u64().unwrap_or(100) as usize;
                    book.cells(sh, row, rows)
                }
                _ => Err(failure(
                    "format",
                    nakar_language::t("No spreadsheet is open"),
                )),
            },
            "summary" => match &doc {
                DocOpen::Sheet(book) => {
                    let sh = req.body["sheet"].as_u64().unwrap_or(0) as usize;
                    let r0 = req.body["r0"].as_u64().unwrap_or(0) as usize;
                    let c0 = req.body["c0"].as_u64().unwrap_or(0) as usize;
                    let r1 = req.body["r1"].as_u64().unwrap_or(0) as usize;
                    let c1 = req.body["c1"].as_u64().unwrap_or(0) as usize;
                    book.summary(sh, r0, c0, r1, c1)
                }
                _ => Err(failure(
                    "format",
                    nakar_language::t("No spreadsheet is open"),
                )),
            },
            "copy" => match &doc {
                DocOpen::Sheet(book) => {
                    let sh = req.body["sheet"].as_u64().unwrap_or(0) as usize;
                    let r0 = req.body["r0"].as_u64().unwrap_or(0) as usize;
                    let c0 = req.body["c0"].as_u64().unwrap_or(0) as usize;
                    let r1 = req.body["r1"].as_u64().unwrap_or(0) as usize;
                    let c1 = req.body["c1"].as_u64().unwrap_or(0) as usize;
                    book.copy(sh, r0, c0, r1, c1)
                }
                _ => Err(failure(
                    "format",
                    nakar_language::t("No spreadsheet is open"),
                )),
            },
            "saveText" => {
                let txt = req.body["text"].as_str().unwrap_or("");
                let to = req.body["to"].as_str().map(PathBuf::from);
                let force = req.body["force"].as_bool().unwrap_or(false);
                match &mut doc {
                    DocOpen::Text(td) => FileWatcher::meanwhile(watcher.as_ref(), || {
                        td.save(txt, to.as_deref(), force)
                    }),
                    DocOpen::Nothing => {
                        if let Some(dest) = to {
                            text::TextDoc::save_fresh(txt, &dest).map(|(td, info)| {
                                doc = DocOpen::Text(td);
                                watcher = watch_file(dest);
                                info
                            })
                        } else {
                            Err(failure(
                                "input",
                                nakar_language::t("Missing path to save text"),
                            ))
                        }
                    }
                    _ => Err(failure(
                        "format",
                        nakar_language::t("The open document is not a text file"),
                    )),
                }
            }
            other => Err(failure(
                "input",
                nakar_language::tr!("Unrecognized command: {other}", other = other),
            )),
        };

        {
            let mut g = shared.0.lock().unwrap();
            g.running_id = None;
        }
        if emit(pack(res, req.id)).is_err() {
            break;
        }
    }

    drop(doc);
    drop(render_cache);
    0
}

/// `nakar documents make light | images | pdf INPUT OUTPUT`: same as from the window, without opening it.
fn make(what: &str, de: &Path, a: &Path) -> Result<V> {
    let still = AtomicBool::new(false);
    if what == "pdf" {
        fs::copy(office::convert(de, "pdf", &still)?, a)?;
        return Ok(json!({"path": a}));
    }
    let api = pdfium::PdfiumApi::load()?;
    let (pdf, _) = pdfium::PdfDoc::open(&api, de, de.to_path_buf(), None, false)?;
    match what {
        "light" => pdf.light(a, &still, &mut || {}),
        "images" => pdf.export_images(&[], a, 150, "jpg", &still, &mut || {}),
        _ => bail!("Usage: nakar documents make light|images|pdf INPUT OUTPUT"), // untranslated
    }
}

pub fn main(args: &[String]) -> i32 {
    match args.first().map(String::as_str) {
        Some("listen") | None => listen(),
        Some("can") => match args.get(1) {
            Some(p) => recent::can(Path::new(p)),
            None => 2,
        },
        Some("recent") => {
            let watch = args.iter().any(|a| a == "--watch");
            recent::recent(watch)
        }
        Some("join") => export::cmd_join(),
        Some("make") => match &args[1..] {
            [what, de, a] => {
                let r = make(what, Path::new(de), Path::new(a));
                let ok = r.is_ok();
                let _ = emit(pack(r, None));
                i32::from(!ok)
            }
            _ => 2,
        },
        Some("cover") => {
            let mut path: Option<&str> = None;
            let mut side: u32 = 256;
            let mut dest: Option<&str> = None;
            let mut i = 1;
            while i < args.len() {
                if args[i] == "--a" && i + 1 < args.len() {
                    dest = Some(args[i + 1].as_str());
                    i += 2;
                } else if path.is_none() {
                    path = Some(args[i].as_str());
                    i += 1;
                } else {
                    if let Ok(n) = args[i].parse::<u32>() {
                        side = n;
                    }
                    i += 1;
                }
            }
            match path {
                Some(p) => export::cmd_cover(Path::new(p), side, dest.map(Path::new)),
                None => {
                    eprintln!("Usage: nakar documents cover FILE [SIZE] [--a OUTPUT.png]");
                    2
                }
            }
        }
        _ => {
            eprintln!(
                "Usage: nakar documents listen | can FILE | recent [--watch] | join | make | cover FILE [SIZE]"
            );
            2
        }
    }
}

//! NakarOS Archives (Packages) — Rune UI + Blood pure logic over the `nakar packages` & `nakar files` engines.
#![deny(unsafe_code)]

mod bridge;
mod dialogs;
mod model;
mod views;

use bridge::{ChooserReq, WorkerHandle};
use dialogs::{
    ClashDialog, ClashKind, ConfirmDialog, ConfirmKind, MenuItem, MenuPopup, PromptDialog,
    PromptKind, QuickLookState,
};
use model::{
    EstimateTotal, FORMATS, JobState, LastResult, MakeState, PackEntry, PackInfo, Prefs, SORTS,
    UndoStep, base_name, build_archive_tree, home_dir, human_size,
    parent_dir, place_label, plural, pretty_path, sort_entries, sort_label, xdg_cache_home,
    xdg_dir,
};
use nakar_kit::{
    Kit, blood,
    parts::{Button, RIM, boxed, font, glass, icon, input},
    window,
    words::{fill, say},
};
use rune::{
    AppSpec, CloseResponse, Color, Cursor, Cx, El, Key, KeyEvent, TextEdit, Tx, edit_access, el,
    row, text,
};
use serde_json::{Value, json};
use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
    env, fs,
    ops::{Deref, DerefMut},
    path::Path,
    time::{Duration, Instant},
};

pub const TOP_UNDER: f32 = 60.0;

#[derive(Debug, Clone)]
struct CreateJobSpec {
    paths: Vec<String>,
    file: String,
}

#[derive(Debug, Clone)]
struct PendingCreateBatch {
    jobs: Vec<CreateJobSpec>,
    opts: Value,
    password: String,
    originals: Vec<String>,
    trash_after: bool,
    before_bytes: u64,
    total_size: u64,
    first_path: String,
}

#[derive(Debug, Clone)]
struct OpenedTemp {
    entry_path: String,
    entry_name: String,
    temp_path: String,
    last_mtime: i64,
}

pub struct App {
    pub kit: Kit<App>,
    pub prefs: Prefs,
    pub home_dir_str: String,
    pub dl_dir: String,
    pub desk_dir: String,
    pub docs_dir: String,
    pub taken_dir: String,
    pub stamp: String,

    // Primary mode: "home" | "open" | "make"
    pub mode: &'static str,
    pub converting: bool,
    pub options_open: bool,

    // Archive ("open") state
    pub pack_file: String,
    pub pack_info: Option<PackInfo>,
    pub pack_loading: bool,
    pub pack_error: String,
    pub pack_error_code: String,
    pub pack_password: String,
    pub pack_nodes: HashMap<String, PackEntry>,
    pub pack_kids: HashMap<String, Vec<String>>,
    pub dir: String,
    pub dest: String, // "" = next to archive
    open_seq: u64,
    open_worker: Option<WorkerHandle>,

    // Search & selection
    pub query: String,
    pub search_edit: TextEdit,
    pub sel: HashSet<String>,
    pub sel_focus: String,
    pub sel_anchor: String,
    last_click: Option<(String, Instant)>,
    pending_select: Vec<String>,

    // Start shelves
    pub recents: Vec<PackEntry>,
    pub downloads: Vec<PackEntry>,

    // In-archive thumbnails & extracted temp copies
    pub inside_thumbs: HashMap<String, String>,
    thumb_asked: HashSet<String>,
    thumb_round: u64,
    taken_copies: HashMap<String, String>,
    taken_count: u64,
    opened_temps: Vec<OpenedTemp>,

    // Create / convert state
    pub make: MakeState,
    create_batch: Option<PendingCreateBatch>,

    // Active job, result island, undo/redo
    pub job: Option<JobState>,
    job_seq: u64,
    job_worker: Option<WorkerHandle>,
    pub last_result: Option<LastResult>,
    pub past: Vec<UndoStep>,
    pub future: Vec<UndoStep>,
    keep_seq: u64,

    // Overlays
    pub menu: Option<MenuPopup>,
    pub prompt: Option<PromptDialog>,
    pub confirm: Option<ConfirmDialog>,
    pub clash: Option<ClashDialog>,
    pub quick: QuickLookState,

    // Window geometry & flat visible list cache
    pub last_w: Cell<f32>,
    pub last_h: Cell<f32>,
    last_flat: RefCell<Vec<String>>,
}

impl Deref for App {
    type Target = Kit<App>;
    fn deref(&self) -> &Kit<App> { &self.kit }
}
impl DerefMut for App {
    fn deref_mut(&mut self) -> &mut Kit<App> { &mut self.kit }
}

impl App {
    fn default_empty() -> Self {
        let home = home_dir();
        let dl_dir = xdg_dir("XDG_DOWNLOAD_DIR", "Downloads"); // untranslated
        let desk_dir = xdg_dir("XDG_DESKTOP_DIR", "Desktop"); // untranslated
        let docs_dir = xdg_dir("XDG_DOCUMENTS_DIR", "Documents"); // untranslated
        let taken_dir = xdg_cache_home().join("nakar/packages-view").to_string_lossy().to_string();
        let stamp = format!("{:x}", bridge::now_ms());
        Self {
            kit: Kit::default(),
            prefs: Prefs::default(),
            home_dir_str: home,
            dl_dir,
            desk_dir,
            docs_dir,
            taken_dir,
            stamp,
            mode: "home", // untranslated
            converting: false,
            options_open: false,
            pack_file: String::new(),
            pack_info: None,
            pack_loading: false,
            pack_error: String::new(),
            pack_error_code: String::new(),
            pack_password: String::new(),
            pack_nodes: HashMap::new(),
            pack_kids: HashMap::new(),
            dir: "/".into(), // untranslated
            dest: String::new(),
            open_seq: 0,
            open_worker: None,
            query: String::new(),
            search_edit: TextEdit::new(""),
            sel: HashSet::new(),
            sel_focus: String::new(),
            sel_anchor: String::new(),
            last_click: None,
            pending_select: Vec::new(),
            recents: Vec::new(),
            downloads: Vec::new(),
            inside_thumbs: HashMap::new(),
            thumb_asked: HashSet::new(),
            thumb_round: 0,
            taken_copies: HashMap::new(),
            taken_count: 0,
            opened_temps: Vec::new(),
            make: MakeState::default(),
            create_batch: None,
            job: None,
            job_seq: 0,
            job_worker: None,
            last_result: None,
            past: Vec::new(),
            future: Vec::new(),
            keep_seq: 0,
            menu: None,
            prompt: None,
            confirm: None,
            clash: None,
            quick: QuickLookState::default(),
            last_w: Cell::new(1280.0),
            last_h: Cell::new(820.0),
            last_flat: RefCell::new(Vec::new()),
        }
    }

    fn new(handle: rune::AppHandle<App>) -> Self {
        let mut app = Self::default_empty();
        app.kit.handle = Some(handle.clone());
        app.prefs = Prefs::load();
        app.make.apply_defaults(&app.prefs);

        // Clean stale temp views older than 2 days
        bridge::run_packages_quiet(vec!["clean".into()], json!({"days": 2})); // untranslated
        app.reload_home_shelves();

        // Startup env: NAKAR_WITH (temp JSON path list) or NAKAR_FILE (archive or folder)
        let startup_with = env::var("NAKAR_WITH").ok().filter(|s| !s.is_empty());
        let startup_file = env::var("NAKAR_FILE").ok().filter(|s| !s.is_empty())
            .or_else(|| env::args().nth(1).filter(|s| !s.is_empty()));

        if startup_with.is_some() || startup_file.is_some() {
            let h = handle.clone();
            h.update(move |s, tx| {
                if let Some(with_file) = startup_with {
                    let list: Vec<String> = fs::read_to_string(&with_file)
                        .ok()
                        .and_then(|txt| serde_json::from_str::<Vec<String>>(&txt).ok())
                        .unwrap_or_default();
                    let _ = fs::remove_file(&with_file);
                    if !list.is_empty() {
                        s.make_with(list, tx);
                    }
                } else if let Some(file) = startup_file {
                    let p = Path::new(&file);
                    if p.is_dir() {
                        s.make_with(vec![file], tx);
                    } else {
                        s.open_package(&file, tx);
                    }
                }
            });
        }

        app
    }

    // ── Helpers ──
    pub fn is_making(&self) -> bool {
        self.mode == "make" || self.converting
    }

    pub fn can_up(&self) -> bool {
        self.mode == "open" && self.dir != "/"
    }

    pub fn can_edit_pack(&self) -> bool {
        self.pack_info.as_ref().is_some_and(|i| i.can_edit)
    }

    pub fn pack_stem(&self) -> &str {
        if let Some(i) = &self.pack_info
            && !i.stem.is_empty()
        {
            return &i.stem;
        }
        blood::pkgs_archive_stem(self.pack_file.rsplit('/').next().unwrap_or(&self.pack_file))
    }

    pub fn pack_folder(&self) -> String {
        if self.pack_file.is_empty() {
            self.dl_dir.clone()
        } else {
            parent_dir(&self.pack_file)
        }
    }

    pub fn target_dest(&self) -> String {
        if self.dest.is_empty() { self.pack_folder() } else { self.dest.clone() }
    }

    pub fn inner_path(p: &str) -> String {
        p.trim_start_matches('/').to_string()
    }

    fn at_dir(dir: &str, name: &str) -> String {
        if dir == "/" { format!("/{name}") } else { format!("{}/{name}", dir.trim_end_matches('/')) }
    }

    pub fn pack_trouble(&self) -> Option<(String, String)> {
        if self.pack_error_code.is_empty() {
            return None;
        }
        let pair = match self.pack_error_code.as_str() {
            "password" => (
                say("PASSWORD PROTECTED"),
                say("Even file names are encrypted: password required to view contents"),
            ),
            "damaged" => (
                say("ARCHIVE IS DAMAGED"),
                say("The download may have been interrupted. Try downloading it again"),
            ),
            "perm" => (say("NO PERMISSION"), say("You don't have permission to read this file")),
            _ => (say("CAN'T OPEN"), self.pack_error.clone()),
        };
        Some(pair)
    }

    pub fn notice(&mut self, msg: String, bad: bool) {
        if msg.is_empty() {
            return;
        }
        let mut chars = msg.chars();
        let cap = match chars.next() {
            Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
            None => msg,
        };
        self.kit.notice(cap, bad);
    }

    fn update_title(&self, tx: &mut Tx) {
        let title = if self.mode == "open" && !self.pack_file.is_empty() {
            fill("%1 · Archives", &[&base_name(&self.pack_file)])
        } else if self.mode == "make" {
            say("New archive · Archives")
        } else {
            say("Archives")
        };
        tx.set_title(title);
    }

    pub fn selected_entries(&self) -> Vec<PackEntry> {
        let mut out = Vec::new();
        if self.mode == "open" {
            for p in &self.sel {
                if let Some(e) = self.pack_nodes.get(p) {
                    out.push(e.clone());
                }
            }
        } else if self.mode == "make" {
            for e in &self.make.items {
                if self.sel.contains(&e.path) {
                    out.push(e.clone());
                }
            }
        } else {
            for e in self.recents.iter().chain(self.downloads.iter()) {
                if self.sel.contains(&e.path) && !out.iter().any(|x: &PackEntry| x.path == e.path) {
                    out.push(e.clone());
                }
            }
        }
        out
    }

    pub fn single_selected(&self) -> Option<PackEntry> {
        if self.sel.len() == 1 {
            self.selected_entries().into_iter().next()
        } else {
            None
        }
    }

    fn place_label(&self, p: &str) -> String {
        place_label(p, &self.home_dir_str, &self.dl_dir, &self.desk_dir, &self.docs_dir)
    }

    fn dest_phrase(&self, p: &str) -> String {
        if p == self.home_dir_str {
            say("your home folder")
        } else {
            fill("\"%1\"", &[&self.place_label(p)])
        }
    }

    // ── Home shelves ──
    pub fn reload_home_shelves(&mut self) {
        let Some(h) = self.kit.handle.clone() else { return };
        let home = self.home_dir_str.clone();
        bridge::run_files_cmd(vec!["recent".into(), "200".into()], h.clone(), move |v, s, _| { // untranslated
            let list: Vec<PackEntry> = v
                .get("items")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter(|i| i.get("dir").and_then(Value::as_bool) != Some(true))
                        .filter_map(|i| {
                            let path = i.get("path").and_then(Value::as_str)?;
                            let name = base_name(path);
                            if !blood::pkgs_is_archive_name(&name) {
                                return None;
                            }
                            let size = i.get("size").and_then(Value::as_u64).unwrap_or(0);
                            let mtime = i.get("mtime").and_then(Value::as_i64).unwrap_or(0);
                            let mut e = PackEntry::make(name, path.to_string(), false, size, mtime);
                            e.cat = "archive"; // untranslated
                            e.meta = pretty_path(&parent_dir(path), &home);
                            Some(e)
                        })
                        .take(12)
                        .collect()
                })
                .unwrap_or_default();
            s.recents = list;
        });
        bridge::scan_downloads_archives(self.dl_dir.clone(), h);
    }

    pub fn on_downloads_loaded(&mut self, items: Vec<PackEntry>) {
        self.downloads = items;
    }

    pub fn build_blocks(&self) -> Vec<(String, Vec<PackEntry>)> {
        if self.mode == "home" {
            let mut out = Vec::new();
            if !self.recents.is_empty() {
                out.push((say("Recently opened"), self.recents.clone()));
            }
            let dl_dedup: Vec<PackEntry> = self
                .downloads
                .iter()
                .filter(|d| !self.recents.iter().any(|r| r.path == d.path))
                .cloned()
                .collect();
            if !dl_dedup.is_empty() {
                out.push((say("In Downloads"), dl_dedup));
            }
            return out;
        }

        let q = self.query.trim();
        let mut raw: Vec<PackEntry> = if self.mode == "make" {
            self.make.items.clone()
        } else if !q.is_empty() {
            self.pack_nodes
                .values()
                .filter(|e| blood::files_search_match(q, &e.name))
                .take(2000)
                .cloned()
                .collect()
        } else {
            self.pack_kids
                .get(&self.dir)
                .map(|paths| paths.iter().filter_map(|p| self.pack_nodes.get(p).cloned()).collect())
                .unwrap_or_default()
        };

        let mut dirs: Vec<PackEntry> = raw.iter().filter(|e| e.is_dir).cloned().collect();
        let mut files: Vec<PackEntry> = raw.drain(..).filter(|e| !e.is_dir).collect();
        sort_entries(&mut dirs, &self.prefs.sort);
        sort_entries(&mut files, &self.prefs.sort);
        dirs.extend(files);
        if dirs.is_empty() { Vec::new() } else { vec![(String::new(), dirs)] }
    }

    // ── Mode navigation ──
    fn reset_mode(&mut self, next: &'static str) {
        self.sel.clear();
        self.sel_focus.clear();
        self.sel_anchor.clear();
        self.query.clear();
        self.search_edit.text.clear();
        self.dir = "/".into(); // untranslated
        self.converting = false;
        self.options_open = false;
        self.quick.open = false;
        self.menu = None;
        self.mode = next;
    }

    pub fn go_home(&mut self, tx: &mut Tx) {
        if self.job.is_some() {
            self.notice(say("Wait for the current operation to finish"), true);
            return;
        }
        self.reset_mode("home"); // untranslated
        self.close_pack();
        self.past.clear();
        self.future.clear();
        self.last_result = None;
        self.make.clear(&self.prefs);
        self.reload_home_shelves();
        self.update_title(tx);
    }

    pub fn open_package(&mut self, file: &str, tx: &mut Tx) {
        if self.job.is_some() {
            self.notice(say("Wait for the current operation to finish"), true);
            return;
        }
        self.reset_mode("open"); // untranslated
        self.close_pack();
        self.past.clear();
        self.future.clear();
        self.last_result = None;
        self.dest.clear();
        self.pack_file = file.to_string();
        self.load_pack();
        self.update_title(tx);

        // Register in recent list + check if parent folder is writable
        if let Some(h) = self.kit.handle.clone() {
            let f_cl = file.to_string();
            let home = self.home_dir_str.clone();
            bridge::run_files_cmd(vec!["isdir".into(), f_cl.clone(), home], h.clone(), move |r, _, _| { // untranslated
                if r.get("file").and_then(Value::as_bool) == Some(true) {
                    bridge::spawn_detached(&["recent".into(), "add".into(), f_cl, "packages".into()]); // untranslated
                }
            });
            let f_cl2 = file.to_string();
            bridge::run_files_cmd(vec!["access".into(), parent_dir(file)], h, move |r, s, _| { // untranslated
                if s.pack_file == f_cl2
                    && r.get("ok").and_then(Value::as_bool) == Some(true)
                    && r.get("writable").and_then(Value::as_bool) == Some(false)
                {
                    s.dest = s.dl_dir.clone();
                }
            });
        }
    }

    pub fn make_with(&mut self, paths: Vec<String>, tx: &mut Tx) {
        if self.job.is_some() {
            self.notice(say("Wait for the current operation to finish"), true);
            return;
        }
        if self.mode != "make" {
            self.reset_mode("make"); // untranslated
            self.close_pack();
            self.last_result = None;
            self.make.clear(&self.prefs);
            self.update_title(tx);
        }
        self.make_add_paths(paths);
    }

    pub fn receive_paths(&mut self, paths: Vec<String>, tx: &mut Tx) {
        if paths.is_empty() {
            return;
        }
        if paths.len() == 1 && blood::pkgs_is_archive_name(&base_name(&paths[0])) && Path::new(&paths[0]).is_file() {
            self.open_package(&paths[0], tx);
        } else {
            self.make_with(paths, tx);
        }
    }

    fn close_pack(&mut self) {
        self.open_seq += 1;
        if let Some(w) = self.open_worker.take() {
            w.cancel();
        }
        self.pack_file.clear();
        self.pack_info = None;
        self.pack_loading = false;
        self.pack_error.clear();
        self.pack_error_code.clear();
        self.pack_password.clear();
        self.pack_nodes.clear();
        self.pack_kids.clear();
        self.inside_thumbs.clear();
        self.thumb_asked.clear();
        self.taken_copies.clear();
        self.opened_temps.clear();
    }

    pub fn load_pack(&mut self) {
        let Some(h) = self.kit.handle.clone() else { return };
        if self.pack_file.is_empty() {
            return;
        }
        self.open_seq += 1;
        let seq = self.open_seq;
        if let Some(w) = self.open_worker.take() {
            w.cancel();
        }
        self.pack_loading = true;
        self.pack_error.clear();
        self.pack_error_code.clear();
        self.inside_thumbs.clear();
        self.thumb_asked.clear();

        let opts = if self.pack_password.is_empty() {
            json!({})
        } else {
            json!({"password": self.pack_password})
        };
        let file = self.pack_file.clone();
        let rows_acc = std::sync::Arc::new(std::sync::Mutex::new(Vec::<Value>::new()));
        let head_acc = std::sync::Arc::new(std::sync::Mutex::new(None::<Value>));
        let rows_l = rows_acc.clone();
        let head_l = head_acc.clone();

        let wh = bridge::spawn_packages_job(
            vec!["open".into(), file.clone()], // untranslated
            opts,
            h,
            move |line, _, _, _| {
                if let Some(arr) = line.get("items").and_then(Value::as_array) {
                    rows_l.lock().unwrap().extend(arr.iter().cloned());
                } else if line.get("format").is_some() {
                    *head_l.lock().unwrap() = Some(line);
                }
            },
            move |res, s, tx| {
                if s.open_seq != seq {
                    return;
                }
                s.open_worker = None;
                s.pack_loading = false;
                if res.get("ok").and_then(Value::as_bool) == Some(true) {
                    let rows = std::mem::take(&mut *rows_acc.lock().unwrap());
                    let head = head_acc.lock().unwrap().take();
                    let (nodes, kids) = build_archive_tree(&rows);
                    s.pack_nodes = nodes;
                    s.pack_kids = kids;
                    s.pack_info = head.as_ref().map(|v| PackInfo::from_json(v, &file));
                    while s.dir != "/" && !s.pack_kids.contains_key(&s.dir) {
                        s.dir = parent_dir(&s.dir);
                    }
                    if !s.pending_select.is_empty() {
                        let keep: Vec<String> = s
                            .pending_select
                            .drain(..)
                            .filter(|p| s.pack_nodes.contains_key(p))
                            .collect();
                        s.sel = keep.iter().cloned().collect();
                        if let Some(first) = keep.first() {
                            s.sel_focus = first.clone();
                            s.sel_anchor = first.clone();
                        } else {
                            s.sel_focus.clear();
                            s.sel_anchor.clear();
                        }
                    } else {
                        s.sel.retain(|p| s.pack_nodes.contains_key(p));
                    }
                    s.ask_inside_thumbs();
                    return;
                }
                s.pack_error_code = res.get("code").and_then(Value::as_str).unwrap_or("format").to_string();
                s.pack_error = res.get("error").and_then(Value::as_str).unwrap_or("").to_string();
                if s.pack_error_code == "password" {
                    let wrong = !s.pack_password.is_empty();
                    s.open_password_prompt(wrong, tx);
                }
            },
        );
        self.open_worker = Some(wh);
    }

    fn reload_after_change(&mut self) {
        let keep: Vec<String> = self.sel.iter().cloned().collect();
        self.taken_copies.clear();
        if self.pending_select.is_empty() {
            self.pending_select = keep;
        }
        self.load_pack();
    }

    pub fn navigate(&mut self, p: &str) {
        if self.mode != "open" || p == self.dir || !self.pack_kids.contains_key(p) {
            return;
        }
        self.sel.clear();
        self.sel_focus.clear();
        self.sel_anchor.clear();
        self.query.clear();
        self.search_edit.text.clear();
        self.dir = p.to_string();
        self.ask_inside_thumbs();
    }

    pub fn go_up(&mut self) {
        if !self.query.is_empty() {
            self.query.clear();
            self.search_edit.text.clear();
            return;
        }
        if self.can_up() {
            let was = self.dir.clone();
            let up = parent_dir(&was);
            self.navigate(&up);
            self.sel.clear();
            self.sel.insert(was.clone());
            self.sel_focus = was.clone();
            self.sel_anchor = was;
        }
    }

    pub fn go_back(&mut self, tx: &mut Tx) {
        if self.converting {
            self.converting = false;
        } else if !self.query.is_empty() || self.can_up() {
            self.go_up();
        } else if self.mode != "home" {
            self.go_home(tx);
        }
    }

    // ── In-archive thumbnails ──
    fn is_cheap_for_thumbs(&self) -> bool {
        let Some(i) = &self.pack_info else { return false };
        if i.encrypted && self.pack_password.is_empty() {
            return false;
        }
        i.size < 300 * 1024 * 1024 || !(i.solid || i.format.starts_with("tar.") || i.format == "7z" || i.format == "rar")
    }

    fn ask_inside_thumbs(&mut self) {
        if self.mode != "open" || !self.is_cheap_for_thumbs() {
            return;
        }
        let Some(h) = self.kit.handle.clone() else { return };
        let Some(paths) = self.pack_kids.get(&self.dir) else { return };
        let want: Vec<PackEntry> = paths
            .iter()
            .filter_map(|p| self.pack_nodes.get(p))
            .filter(|e| {
                e.cat == "image"
                    && e.size > 0
                    && e.size < 6 * 1024 * 1024
                    && !matches!(e.suffix.as_str(), "psd" | "xcf" | "kra" | "heic" | "heif" | "jxl" | "avif")
                    && !self.thumb_asked.contains(&e.path)
            })
            .take(80)
            .cloned()
            .collect();
        if want.is_empty() {
            return;
        }
        for e in &want {
            self.thumb_asked.insert(e.path.clone());
        }
        self.thumb_round += 1;
        let round = self.thumb_round;
        let seq = self.open_seq;
        let to = format!("{}/v-{}-m{round}", self.taken_dir, self.stamp);
        let file = self.pack_file.clone();
        let only: Vec<String> = want.iter().map(|e| Self::inner_path(&e.path)).collect();
        let opts = json!({
            "password": self.pack_password,
            "only": only,
            "smart": false,
            "rule": "skip"
        });
        let _ = bridge::spawn_packages_job(
            vec!["extract".into(), file, to.clone()], // untranslated
            opts,
            h,
            |line, wh, _, _| {
                if line.get("ask").is_some() {
                    wh.reply(json!({"cancel": true}));
                }
            },
            move |res, s, _| {
                if s.open_seq != seq || res.get("ok").and_then(Value::as_bool) != Some(true) {
                    return;
                }
                for e in want {
                    let disk = format!("{to}{}", e.path);
                    if Path::new(&disk).is_file() {
                        s.inside_thumbs.insert(e.path, disk);
                    }
                }
            },
        );
    }

    // ── Make items & estimate ──
    fn make_add_paths(&mut self, paths: Vec<String>) {
        let Some(h) = self.kit.handle.clone() else { return };
        let have: HashSet<String> = self.make.items.iter().map(|e| e.path.clone()).collect();
        let fresh: Vec<String> = paths.into_iter().filter(|p| !have.contains(p)).collect();
        if fresh.is_empty() {
            return;
        }
        let mut args = vec!["stat".into()]; // untranslated
        args.extend(fresh);
        bridge::run_files_cmd(args, h, |r, s, _| {
            let got: Vec<PackEntry> = r
                .get("items")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(|i| {
                            let path = i.get("path").and_then(Value::as_str)?;
                            let name = i
                                .get("name")
                                .and_then(Value::as_str)
                                .filter(|x| !x.is_empty())
                                .map(ToString::to_string)
                                .unwrap_or_else(|| base_name(path));
                            let dir = i.get("dir").and_then(Value::as_bool).unwrap_or(false);
                            let size = i.get("size").and_then(Value::as_u64).unwrap_or(0);
                            let mtime = i.get("mtime").and_then(Value::as_i64).unwrap_or(0);
                            Some(PackEntry::make(name, path.to_string(), dir, size, mtime))
                        })
                        .collect()
                })
                .unwrap_or_default();
            if got.is_empty() {
                s.notice(say("Those files could not be found"), true);
                return;
            }
            if s.make.items.is_empty() {
                s.make_begin(&got);
            } else {
                s.notice(plural(got.len(), say("item added"), say("items added")), false);
            }
            s.make.items.extend(got);
            s.measure_make();
        });
    }

    fn make_begin(&mut self, list: &[PackEntry]) {
        let up = parent_dir(&list[0].path);
        let name = if list.len() == 1 {
            if list[0].is_dir {
                list[0].name.clone()
            } else {
                blood::pkgs_archive_stem(&list[0].name).to_string()
            }
        } else if list.iter().all(|e| parent_dir(&e.path) == up) && up != self.home_dir_str {
            self.place_label(&up)
        } else {
            say("Archive")
        };
        self.make.name_edit.text = name;
        self.make.folder = up.clone();
        if let Some(h) = self.kit.handle.clone() {
            bridge::run_files_cmd(vec!["access".into(), up], h, |r, s, _| { // untranslated
                if r.get("ok").and_then(Value::as_bool) == Some(true)
                    && r.get("writable").and_then(Value::as_bool) == Some(false)
                {
                    s.make.folder = s.dl_dir.clone();
                }
            });
        }
    }

    pub fn measure_make(&mut self) {
        self.make.seq += 1;
        let seq = self.make.seq;
        if self.make.items.is_empty() {
            self.make.total = None;
            return;
        }
        let Some(h) = self.kit.handle.clone() else { return };
        let paths: Vec<String> = self.make.items.iter().map(|e| e.path.clone()).collect();
        let junk = self.make.junk;
        let _ = bridge::spawn_packages_job(
            vec!["estimate".into()], // untranslated
            json!({"paths": paths, "excludeJunk": junk}),
            h.clone(),
            |_, _, _, _| {},
            move |r, s, _| {
                if s.make.seq == seq && r.get("ok").and_then(Value::as_bool) == Some(true) {
                    s.make.total = Some(EstimateTotal {
                        size: r.get("size").and_then(Value::as_u64).unwrap_or(0),
                        files: r.get("files").and_then(Value::as_u64).unwrap_or(0) as usize,
                        folders: r.get("folders").and_then(Value::as_u64).unwrap_or(0) as usize,
                        free: r.get("free").and_then(Value::as_u64).unwrap_or(0),
                    });
                }
            },
        );
        // Also estimate individual folders in make list
        let dirs: Vec<String> = self
            .make
            .items
            .iter()
            .filter(|e| e.is_dir && e.bytes == 0 && e.holds == 0)
            .map(|e| e.path.clone())
            .collect();
        for dp in dirs {
            let dp_cl = dp.clone();
            let _ = bridge::spawn_packages_job(
                vec!["estimate".into()], // untranslated
                json!({"paths": [dp], "excludeJunk": junk}),
                h.clone(),
                |_, _, _, _| {},
                move |r, s, _| {
                    if r.get("ok").and_then(Value::as_bool) == Some(true)
                        && let Some(ent) = s.make.items.iter_mut().find(|x| x.path == dp_cl)
                    {
                        ent.bytes = r.get("size").and_then(Value::as_u64).unwrap_or(0);
                        ent.holds = r.get("files").and_then(Value::as_u64).unwrap_or(0) as usize;
                        ent.meta = format!(
                            "{}  ·  {}",
                            plural(ent.holds, say("file"), say("files")),
                            human_size(ent.bytes)
                        );
                    }
                },
            );
        }
    }

    pub fn set_make_format(&mut self, fmt: &str) {
        self.make.format = fmt.to_string();
    }

    fn setup_convert(&mut self) {
        self.make.apply_defaults(&self.prefs);
        self.make.name_edit.text = self.pack_stem().to_string();
        self.make.folder = self.pack_folder();
        let cur_fmt = self.pack_info.as_ref().map(|i| i.format.as_str()).unwrap_or("");
        self.make.format = if FORMATS.iter().any(|(id, _)| *id == cur_fmt) {
            cur_fmt.to_string()
        } else {
            "zip".into() // untranslated
        };
        if self.make.caps().can_password {
            self.make.password_edit.text = self.pack_password.clone();
        }
        self.converting = true;
    }

    fn remember_make_prefs(&mut self) {
        self.prefs.format = self.make.format.clone();
        self.prefs.level = self.make.level;
        self.prefs.encrypt_names = self.make.encrypt_names;
        self.prefs.junk = self.make.junk;
        self.prefs.verify = self.make.verify;
        self.prefs.save();
    }

    fn make_options_json(&self) -> serde_json::Map<String, Value> {
        let caps = self.make.caps();
        let mut m = serde_json::Map::new();
        m.insert("format".into(), json!(self.make.format));
        m.insert("level".into(), json!(self.make.level));
        m.insert("excludeJunk".into(), json!(self.make.junk));
        m.insert("verify".into(), json!(self.make.verify));
        if caps.can_split && self.make.split > 0 {
            m.insert("volumeMB".into(), json!(self.make.split));
        }
        if caps.is_7z {
            m.insert("solid".into(), json!(self.make.solid));
        }
        if caps.can_password && !self.make.password_edit.text.is_empty() {
            m.insert("encryptNames".into(), json!(self.make.encrypt_names && caps.is_7z));
        }
        m
    }

    // ── Job runner (with live progress, password retry, clash & bomb prompts) ──
    fn start_job(
        &mut self,
        kind: &'static str,
        args: Vec<String>,
        opts: Value,
        on_done: impl FnOnce(Value, &mut App, &mut Tx) + Send + 'static,
    ) {
        if self.job.is_some() {
            self.notice(say("Wait for the current operation to finish"), true);
            return;
        }
        let Some(h) = self.kit.handle.clone() else { return };
        self.last_result = None;
        self.job_seq += 1;
        let seq = self.job_seq;
        self.job = Some(JobState::new(kind));

        // Show JobIsland only if job lasts > 280ms
        let h_timer = h.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(280));
            h_timer.update(move |s, _| {
                if s.job_seq == seq
                    && let Some(j) = s.job.as_mut()
                {
                    j.shown = true;
                }
            });
        });

        let args_retry = args.clone();
        let opts_retry = opts.clone();
        let wh = bridge::spawn_packages_job(
            args,
            opts,
            h,
            move |line, wh, s, _| {
                if s.job_seq != seq {
                    return;
                }
                if let Some(ask) = line.get("ask").and_then(Value::as_str) {
                    if ask == "exists" {
                        let p = line.get("path").and_then(Value::as_str).unwrap_or("").to_string();
                        s.clash = Some(ClashDialog {
                            path: p,
                            single: false,
                            apply_all: false,
                            kind: ClashKind::Engine { worker: wh },
                        });
                    } else if ask == "bomb" {
                        let packed = line.get("packed").and_then(Value::as_u64).unwrap_or(0);
                        let size = line.get("size").and_then(Value::as_u64).unwrap_or(0);
                        let free = line.get("free").and_then(Value::as_u64).unwrap_or(0);
                        s.confirm = Some(ConfirmDialog {
                            title: say("VERY LARGE SIZE"),
                            body: fill(
                                "It is %1 now, but extracting will take %2. Only %3 free. If you don't trust the source, don't continue.",
                                &[&human_size(packed), &human_size(size), &human_size(free)],
                            ),
                            accept_label: say("CONTINUE"),
                            danger: true,
                            kind: ConfirmKind::Bomb { worker: wh },
                        });
                    }
                    return;
                }
                if let Some(done) = line.get("done").and_then(Value::as_u64)
                    && let Some(j) = s.job.as_mut()
                {
                    j.done = done;
                    if let Some(t) = line.get("total").and_then(Value::as_u64) { j.total = t; }
                    if let Some(f) = line.get("file").and_then(Value::as_str) { j.file = f.to_string(); }
                    if let Some(sp) = line.get("speed").and_then(Value::as_u64) { j.speed = sp; }
                    if let Some(lf) = line.get("left").and_then(Value::as_u64) { j.left = lf; }
                }
            },
            move |res, s, tx| {
                if s.job_seq != seq {
                    return;
                }
                s.job = None;
                s.job_worker = None;
                if res.get("code").and_then(Value::as_str) == Some("password") {
                    let wrong = opts_retry.get("password").and_then(Value::as_str).is_some_and(|x| !x.is_empty());
                    s.prompt = Some(PromptDialog {
                        title: if wrong { say("WRONG PASSWORD") } else { say("THIS ARCHIVE IS PASSWORD PROTECTED") },
                        accept_label: say("CONTINUE"),
                        secret: true,
                        edit: TextEdit::new(""),
                        kind: PromptKind::JobPassword { args: args_retry, opts: opts_retry, job_kind: kind },
                    });
                    tx.focus("pkg-prompt-edit", false);
                    return;
                }
                on_done(res, s, tx);
            },
        );
        self.job_worker = Some(wh);
    }

    fn report_job_failure(&mut self, res: &Value) {
        let code = res.get("code").and_then(Value::as_str).unwrap_or("");
        if code == "cancelled" {
            self.notice(say("Canceled: nothing was left incomplete"), false);
            return;
        }
        let msg = match code {
            "space" => say("Not enough space left on disk"),
            "perm" => say("You don't have permission to write there"),
            "damaged" => say("Archive is damaged or incomplete"),
            _ => res.get("error").and_then(Value::as_str).unwrap_or("").to_string(),
        };
        if !msg.is_empty() {
            self.notice(msg, true);
        }
    }

    fn run_change(&mut self, kind: &'static str, mut opts: serde_json::Map<String, Value>, label: String, close_convert: bool) {
        self.keep_seq += 1;
        let keep = format!("{}/k-{}-{}", self.taken_dir, self.stamp, self.keep_seq);
        let file = self.pack_file.clone();
        let old_pw = self.pack_password.clone();
        let new_pw = opts.get("newPassword").and_then(Value::as_str).map(ToString::to_string);
        opts.insert("password".into(), json!(self.pack_password));
        opts.insert("keep".into(), json!(keep));
        self.start_job(kind, vec!["change".into(), file.clone()], Value::Object(opts), move |r, s, _| { // untranslated
            if r.get("ok").and_then(Value::as_bool) != Some(true) {
                s.report_job_failure(&r);
                return;
            }
            if let Some(np) = new_pw {
                s.pack_password = np;
            }
            let kept = r.get("kept").and_then(Value::as_bool) == Some(true);
            if kept {
                s.past.push(UndoStep { label: label.clone(), keep, file, password: old_pw });
                if s.past.len() > 20 {
                    s.past.remove(0);
                }
                s.future.clear();
            }
            if close_convert {
                s.converting = false;
            }
            s.reload_after_change();
            s.notice(
                if kept { fill("%1  ·  Ctrl+Z to undo", &[&label]) } else { label },
                false,
            );
        });
    }

    fn swap_undo(&mut self, redo: bool) {
        let step = if redo { self.future.last().cloned() } else { self.past.last().cloned() };
        let Some(st) = step else {
            self.notice(if redo { say("Nothing to redo") } else { say("Nothing to undo") }, false);
            return;
        };
        let file = st.file.clone();
        let keep = st.keep.clone();
        self.start_job("undo", vec!["back".into(), file, keep], json!({}), move |r, s, _| { // untranslated
            if r.get("ok").and_then(Value::as_bool) != Some(true) {
                s.report_job_failure(&r);
                return;
            }
            let popped = if redo { s.future.pop() } else { s.past.pop() };
            if let Some(mut item) = popped {
                let now_pw = s.pack_password.clone();
                s.pack_password = item.password;
                item.password = now_pw;
                let lbl = item.label.clone();
                if redo { s.past.push(item); } else { s.future.push(item); }
                s.reload_after_change();
                let mut chars = lbl.chars();
                let low = match chars.next() {
                    Some(c) => c.to_lowercase().collect::<String>() + chars.as_str(),
                    None => lbl,
                };
                s.notice(
                    if redo { fill("Redone: %1", &[&low]) } else { fill("Undone: %1", &[&low]) },
                    false,
                );
            }
        });
    }

    // ── Extract, Open, QuickLook, Copy ──
    fn extract_entries(&mut self, list: Vec<PackEntry>, custom_to: Option<String>) {
        let Some(info) = &self.pack_info else { return };
        let dest = custom_to.unwrap_or_else(|| self.target_dest());
        let file = self.pack_file.clone();
        let trash = list.is_empty() && self.prefs.trash_after;
        let dir_prefix = format!("{}/", self.dir.trim_end_matches('/'));
        let base = if !list.is_empty() && list.iter().all(|e| self.dir == "/" || e.path.starts_with(&dir_prefix)) {
            self.dir.clone()
        } else {
            "/".into() // untranslated
        };
        let many = if list.is_empty() { info.tops.len() } else { list.len() };
        let only: Vec<String> = list.iter().map(|e| Self::inner_path(&e.path)).collect();
        let opts = json!({
            "password": self.pack_password,
            "only": only,
            "base": Self::inner_path(&base),
            "smart": self.prefs.smart && many > 1,
            "rule": self.prefs.rule,
            "trash": trash,
        });
        let list_len = list.len();
        let open_after = self.prefs.open_after;
        let dest_cl = dest.clone();
        self.start_job("extract", vec!["extract".into(), file, dest], opts, move |r, s, tx| { // untranslated
            if r.get("ok").and_then(Value::as_bool) != Some(true) {
                s.report_job_failure(&r);
                return;
            }
            let out_path = r.get("path").and_then(Value::as_str).unwrap_or(&dest_cl).to_string();
            let lost = r.get("skipped").and_then(Value::as_array).map_or(0, Vec::len);
            if trash {
                s.go_home(tx);
            }
            let where_p = if out_path == dest_cl || parent_dir(&out_path) != dest_cl || many > 1 {
                &out_path
            } else {
                &dest_cl
            };
            let where_lbl = s.dest_phrase(where_p);
            let main_txt = if list_len > 0 {
                let tpl = if list_len == 1 { say("%1 item extracted to %2") } else { say("%1 items extracted to %2") };
                tpl.replace("%1", &list_len.to_string()).replace("%2", &where_lbl)
            } else {
                fill("Extracted to %1", &[&where_lbl])
            };
            let text = if lost > 0 {
                fill(
                    "%1  ·  %2",
                    &[&main_txt, &plural(lost, say("unsafe link skipped"), say("unsafe links skipped"))],
                )
            } else {
                main_txt
            };
            s.last_result = Some(LastResult { text, path: out_path.clone(), open: false });
            if open_after {
                s.reveal_path(&out_path);
            }
        });
    }

    fn take_one(&mut self, entry: PackEntry, cb: impl FnOnce(String, &mut App, &mut Tx) + Send + 'static) {
        if let Some(p) = self.taken_copies.get(&entry.path).cloned()
            && Path::new(&p).exists()
        {
            if let Some(h) = self.kit.handle.clone() {
                h.update(move |s, tx| cb(p, s, tx));
            }
            return;
        }
        let Some(h) = self.kit.handle.clone() else { return };
        let ep = entry.path.clone();
        let file = self.pack_file.clone();
        let opts = json!({"password": self.pack_password});
        let _ = bridge::spawn_packages_job(
            vec!["show".into(), file, Self::inner_path(&ep)], // untranslated
            opts,
            h,
            |line, wh, _, _| {
                if line.get("ask").is_some() {
                    wh.reply(json!({"cancel": true}));
                }
            },
            move |r, s, tx| {
                if r.get("ok").and_then(Value::as_bool) != Some(true) {
                    s.report_job_failure(&r);
                    return;
                }
                if let Some(p) = r.get("path").and_then(Value::as_str) {
                    let p_s = p.to_string();
                    s.taken_copies.insert(ep, p_s.clone());
                    cb(p_s, s, tx);
                }
            },
        );
    }

    fn open_entry(&mut self, e: &PackEntry, tx: &mut Tx) {
        if self.mode == "home" {
            self.open_package(&e.path, tx);
        } else if self.mode == "make" {
            if !e.is_dir && let Some(h) = self.kit.handle.clone() {
                bridge::run_files_cmd(vec!["open".into(), e.path.clone()], h, |r, s, _| { // untranslated
                    if r.get("ok").and_then(Value::as_bool) != Some(true)
                        && let Some(m) = r.get("msg").and_then(Value::as_str)
                    {
                        s.notice(m.to_string(), true);
                    }
                });
            }
        } else if e.is_dir {
            self.navigate(&e.path);
        } else {
            self.notice(fill("Opening \"%1\"…", &[&e.name]), false);
            let e_cl = e.clone();
            self.take_one(e.clone(), move |p, s, _| {
                let Some(h) = s.kit.handle.clone() else { return };
                let p_cl = p.clone();
                bridge::run_files_cmd(vec!["open".into(), p], h.clone(), |r, s, _| { // untranslated
                    if r.get("ok").and_then(Value::as_bool) != Some(true) {
                        if r.get("noexec").and_then(Value::as_bool) == Some(true) {
                            s.notice(say("This is a program: extract it first to run it"), true);
                        } else if let Some(m) = r.get("msg").and_then(Value::as_str) {
                            s.notice(m.to_string(), true);
                        }
                    }
                });
                if s.can_edit_pack() && !s.opened_temps.iter().any(|o| o.temp_path == p_cl) {
                    let mt = bridge::file_mtime_ms(&p_cl);
                    s.opened_temps.push(OpenedTemp {
                        entry_path: e_cl.path.clone(),
                        entry_name: e_cl.name.clone(),
                        temp_path: p_cl.clone(),
                        last_mtime: mt,
                    });
                    // Lightweight background check once file mtime changes (low-cost polling only while an edited temp exists)
                    let seq = s.open_seq;
                    std::thread::spawn(move || {
                        for _ in 0..180 {
                            std::thread::sleep(Duration::from_secs(2));
                            let cur = bridge::file_mtime_ms(&p_cl);
                            if cur == 0 {
                                break;
                            }
                            if cur > mt {
                                let p_hit = p_cl.clone();
                                h.update(move |s, _| s.on_temp_modified(seq, &p_hit, cur));
                                break;
                            }
                        }
                    });
                }
            });
        }
    }

    fn on_temp_modified(&mut self, seq: u64, temp_path: &str, new_mtime: i64) {
        if self.open_seq != seq || !self.can_edit_pack() {
            return;
        }
        let Some(pos) = self.opened_temps.iter().position(|o| o.temp_path == temp_path) else {
            return;
        };
        if new_mtime <= self.opened_temps[pos].last_mtime {
            return;
        }
        self.opened_temps[pos].last_mtime = new_mtime;
        let ep = self.opened_temps[pos].entry_path.clone();
        let ename = self.opened_temps[pos].entry_name.clone();
        self.confirm = Some(ConfirmDialog {
            title: fill("\"%1\" HAS CHANGED", &[&ename.to_uppercase()]),
            body: say("You opened it from the archive and saved changes. Update it inside the archive too?"),
            accept_label: say("SAVE"),
            danger: false,
            kind: ConfirmKind::SaveBack { entry_path: ep, temp_path: temp_path.to_string() },
        });
    }

    fn toggle_quick_look(&mut self) {
        if self.quick.open {
            self.quick.open = false;
            return;
        }
        let Some(e) = self.single_selected() else { return };
        if e.is_dir {
            return;
        }
        self.quick = QuickLookState {
            open: true,
            loading: true,
            entry_path: e.path.clone(),
            disk_path: String::new(),
            name: e.name.clone(),
            ok: false,
            kind: String::new(),
            image: String::new(),
            text: String::new(),
            msg: String::new(),
        };
        if self.mode == "open" {
            self.take_one(e, |p, s, _| {
                if !s.quick.open {
                    return;
                }
                s.quick.disk_path = p.clone();
                if let Some(h) = s.kit.handle.clone() {
                    bridge::quick_peek(p, h);
                }
            });
        } else if let Some(h) = self.kit.handle.clone() {
            self.quick.disk_path = e.path.clone();
            bridge::quick_peek(e.path, h);
        }
    }

    pub fn on_quick_peek(&mut self, path: String, name: String, v: Value) {
        if !self.quick.open || self.quick.disk_path != path {
            return;
        }
        self.quick.loading = false;
        self.quick.name = name;
        self.quick.ok = v.get("ok").and_then(Value::as_bool).unwrap_or(false);
        self.quick.kind = v.get("kind").and_then(Value::as_str).unwrap_or("").to_string();
        self.quick.image = v.get("image").and_then(Value::as_str).unwrap_or("").to_string();
        if self.quick.image.is_empty() && self.quick.kind == "image" {
            self.quick.image = path;
        }
        self.quick.text = v.get("text").and_then(Value::as_str).unwrap_or("").to_string();
        self.quick.msg = v.get("msg").and_then(Value::as_str).unwrap_or("").to_string();
    }

    fn reveal_path(&self, p: &str) {
        let Some(h) = self.kit.handle.clone() else { return };
        let p_cl = p.to_string();
        let home = self.home_dir_str.clone();
        bridge::run_files_cmd(vec!["isdir".into(), p_cl.clone(), home], h, move |r, _, _| { // untranslated
            if r.get("ok").and_then(Value::as_bool) == Some(true) {
                bridge::spawn_detached(&["app".into(), "files".into(), p_cl]); // untranslated
            } else {
                bridge::spawn_detached(&["show".into(), p_cl]); // untranslated
            }
        });
    }

    // ── Create & Convert execution ──
    fn start_create_or_convert(&mut self) {
        let ready = if self.converting { self.pack_info.is_some() } else { !self.make.items.is_empty() };
        if !ready || self.job.is_some() {
            return;
        }
        self.remember_make_prefs();
        if self.converting {
            self.start_convert(self.make.target_file(), false);
            return;
        }
        let several = self.make.several(false);
        let jobs: Vec<CreateJobSpec> = if several {
            self.make
                .items
                .iter()
                .map(|e| {
                    let stem = if e.is_dir { e.name.clone() } else { blood::pkgs_archive_stem(&e.name).to_string() };
                    CreateJobSpec {
                        paths: vec![e.path.clone()],
                        file: format!("{}/{}.{}", self.make.folder.trim_end_matches('/'), stem, self.make.format),
                    }
                })
                .collect()
        } else {
            vec![CreateJobSpec {
                paths: self.make.items.iter().map(|e| e.path.clone()).collect(),
                file: self.make.target_file(),
            }]
        };
        let pw = if self.make.caps().can_password { self.make.password_edit.text.clone() } else { String::new() };
        let batch = PendingCreateBatch {
            jobs,
            opts: Value::Object(self.make_options_json()),
            password: pw,
            originals: self.make.items.iter().map(|e| e.path.clone()).collect(),
            trash_after: self.make.trash_after,
            before_bytes: self.make.total.as_ref().map_or(0, |t| t.size),
            total_size: 0,
            first_path: String::new(),
        };
        self.create_batch = Some(batch);
        self.run_create_step(0, None, false);
    }

    fn run_create_step(&mut self, idx: usize, override_file: Option<String>, overwrite: bool) {
        let Some(batch) = self.create_batch.clone() else { return };
        if idx >= batch.jobs.len() {
            self.create_batch = None;
            if batch.trash_after && let Some(h) = self.kit.handle.clone() {
                let mut args = vec!["trash".into()]; // untranslated
                args.extend(batch.originals);
                bridge::run_files_cmd(args, h, |r, s, _| {
                    if r.get("ok").and_then(Value::as_bool) == Some(true) {
                        s.make.clear(&s.prefs);
                    } else if let Some(m) = r.get("msg").and_then(Value::as_str) {
                        s.notice(m.to_string(), true);
                    }
                });
            }
            let less = blood::pkgs_savings_pct(batch.before_bytes, batch.total_size);
            let sz = human_size(batch.total_size);
            let text = if batch.jobs.len() > 1 {
                if less >= 2 {
                    fill("%1 archives created  ·  %2, %3% smaller", &[&batch.jobs.len().to_string(), &sz, &less.to_string()])
                } else {
                    fill("%1 archives created  ·  %2", &[&batch.jobs.len().to_string(), &sz])
                }
            } else if less >= 2 {
                fill("\"%1\" created  ·  %2, %3% smaller", &[&base_name(&batch.first_path), &sz, &less.to_string()])
            } else {
                fill("\"%1\" created  ·  %2", &[&base_name(&batch.first_path), &sz])
            };
            self.last_result = Some(LastResult {
                text,
                path: batch.first_path,
                open: batch.jobs.len() == 1,
            });
            return;
        }

        let job_spec = &batch.jobs[idx];
        let to = override_file.unwrap_or_else(|| job_spec.file.clone());
        let mut opts = batch.opts.as_object().cloned().unwrap_or_default();
        opts.insert("paths".into(), json!(job_spec.paths));
        opts.insert("password".into(), json!(batch.password));
        if overwrite {
            opts.insert("overwrite".into(), json!(true));
        }
        let fmt = self.make.format.clone();
        let multi = batch.jobs.len() > 1;
        let to_cl = to.clone();
        self.start_job("make", vec!["create".into(), to], Value::Object(opts), move |r, s, _| { // untranslated
            if r.get("ok").and_then(Value::as_bool) == Some(true) {
                let sz = r.get("size").and_then(Value::as_u64).unwrap_or(0);
                let out_p = r.get("path").and_then(Value::as_str).unwrap_or(&to_cl).to_string();
                if let Some(b) = s.create_batch.as_mut() {
                    b.total_size = b.total_size.saturating_add(sz);
                    if b.first_path.is_empty() {
                        b.first_path = out_p;
                    }
                }
                s.run_create_step(idx + 1, None, false);
                return;
            }
            if r.get("code").and_then(Value::as_str) == Some("exists") {
                if multi {
                    let next_name = blood::pkgs_next_copy_name(&to_cl, &fmt);
                    s.run_create_step(idx, Some(next_name), false);
                } else {
                    s.clash = Some(ClashDialog {
                        path: to_cl,
                        single: true,
                        apply_all: false,
                        kind: ClashKind::CreateFile { file: String::new(), format: fmt, is_convert: false, job_index: idx },
                    });
                }
                return;
            }
            s.create_batch = None;
            s.report_job_failure(&r);
        });
    }

    fn start_convert(&mut self, to: String, overwrite: bool) {
        let file = self.pack_file.clone();
        let pw = if self.make.caps().can_password { self.make.password_edit.text.clone() } else { String::new() };
        let fmt = self.make.format.clone();
        let mut opts = self.make_options_json();
        opts.insert("newPassword".into(), json!(pw));
        if to == file && self.can_edit_pack() {
            opts.insert("target".into(), json!(file));
            self.run_change("convert", opts, say("Archive saved"), true); // untranslated
            return;
        }
        let trash = self.make.trash_after;
        opts.insert("password".into(), json!(self.pack_password));
        opts.insert("target".into(), json!(to));
        opts.insert("overwrite".into(), json!(overwrite));
        let to_cl = to.clone();
        self.start_job("convert", vec!["change".into(), file.clone()], Value::Object(opts), move |r, s, tx| { // untranslated
            if r.get("ok").and_then(Value::as_bool) == Some(true) {
                let next = r.get("path").and_then(Value::as_str).unwrap_or(&to_cl).to_string();
                let sz = r.get("size").and_then(Value::as_u64).unwrap_or(0);
                if trash && let Some(h) = s.kit.handle.clone() {
                    bridge::run_files_cmd(vec!["trash".into(), file], h, |tr, s2, _| { // untranslated
                        if tr.get("ok").and_then(Value::as_bool) != Some(true)
                            && let Some(m) = tr.get("msg").and_then(Value::as_str)
                        {
                            s2.notice(m.to_string(), true);
                        }
                    });
                }
                s.open_package(&next, tx);
                s.pack_password = pw;
                s.last_result = Some(LastResult {
                    text: fill("\"%1\" created  ·  %2", &[&base_name(&next), &human_size(sz)]),
                    path: next,
                    open: false,
                });
                return;
            }
            if r.get("code").and_then(Value::as_str) == Some("exists") {
                s.clash = Some(ClashDialog {
                    path: to_cl,
                    single: true,
                    apply_all: false,
                    kind: ClashKind::CreateFile { file: String::new(), format: fmt, is_convert: true, job_index: 0 },
                });
                return;
            }
            s.report_job_failure(&r);
        });
    }

    // ── Edit guards & archive edits ──
    fn check_editable(&mut self) -> bool {
        if self.mode != "open" || self.pack_info.is_none() {
            return false;
        }
        if let Some(i) = &self.pack_info
            && !i.can_edit
        {
            let msg = if i.parts.len() > 1 {
                say("Split archives can't be edited")
            } else {
                fill("%1 archives can't be edited: convert to ZIP", &[&i.format.to_ascii_uppercase()])
            };
            self.notice(msg, true);
            return false;
        }
        true
    }

    fn add_paths_to_archive(&mut self, paths: Vec<String>, dest: String, force: bool) {
        if !self.check_editable() || paths.is_empty() {
            return;
        }
        let names: Vec<String> = paths.iter().map(|p| base_name(p.trim_end_matches('/'))).collect();
        if !force {
            let same: Vec<&String> = names.iter().filter(|n| self.pack_nodes.contains_key(&Self::at_dir(&dest, n))).collect();
            if !same.is_empty() {
                let body = if same.len() == 1 {
                    fill("\"%1\" already exists in this archive folder. Replace it?", &[same[0]])
                } else {
                    fill("%1 of them already exist in this archive folder. Replace them?", &[&same.len().to_string()])
                };
                self.confirm = Some(ConfirmDialog {
                    title: say("ALREADY IN ARCHIVE"),
                    body,
                    accept_label: say("REPLACE"),
                    danger: false,
                    kind: ConfirmKind::AddReplace { paths, dest },
                });
                return;
            }
        }
        self.pending_select = names.iter().map(|n| Self::at_dir(&dest, n)).collect();
        let mut opts = serde_json::Map::new();
        opts.insert("add".into(), json!(paths));
        opts.insert("into".into(), json!(Self::inner_path(&dest)));
        let label = plural(paths.len(), say("item added"), say("items added"));
        self.run_change("add", opts, label, false); // untranslated
    }

    fn remove_from_archive(&mut self, list: Vec<PackEntry>) {
        if !self.check_editable() || list.is_empty() {
            return;
        }
        let inner: Vec<String> = list.iter().map(|e| Self::inner_path(&e.path)).collect();
        if self.pack_info.as_ref().is_some_and(|i| i.packed > 300 * 1024 * 1024) {
            self.confirm = Some(ConfirmDialog {
                title: say("REMOVE FROM ARCHIVE"),
                body: say("This is a large archive and may not be undoable. Files on your disk won't be touched."),
                accept_label: say("REMOVE"),
                danger: true,
                kind: ConfirmKind::RemoveLarge { inner_paths: inner },
            });
            return;
        }
        self.do_remove_inner(inner);
    }

    fn do_remove_inner(&mut self, inner: Vec<String>) {
        let n = inner.len();
        let mut opts = serde_json::Map::new();
        opts.insert("delete".into(), json!(inner));
        let lbl = if n == 1 {
            fill("%1 item removed from archive", &[&n.to_string()])
        } else {
            fill("%1 items removed from archive", &[&n.to_string()])
        };
        self.run_change("remove", opts, lbl, false); // untranslated
    }

    fn lock_archive(&mut self, pw: String) {
        let fmt = self.pack_info.as_ref().map(|i| i.format.as_str()).unwrap_or("");
        if !matches!(fmt, "zip" | "7z") {
            self.notice(say("Only ZIP and 7Z support passwords: convert it first"), true);
            return;
        }
        let mut opts = serde_json::Map::new();
        opts.insert("newPassword".into(), json!(pw));
        opts.insert("encryptNames".into(), json!(!pw.is_empty() && fmt == "7z" && self.prefs.encrypt_names));
        let lbl = if pw.is_empty() { say("Password removed") } else { say("Password set") };
        self.run_change("password", opts, lbl, false); // untranslated
    }

    // ── Prompts, Confirms, Clash handlers ──
    pub fn open_password_prompt(&mut self, wrong: bool, tx: &mut Tx) {
        self.prompt = Some(PromptDialog {
            title: if wrong { say("WRONG PASSWORD") } else { say("THIS ARCHIVE IS PASSWORD PROTECTED") },
            accept_label: say("CONTINUE"),
            secret: true,
            edit: TextEdit::new(""),
            kind: PromptKind::OpenPassword { wrong },
        });
        tx.focus("pkg-prompt-edit", false);
    }

    pub fn submit_prompt(&mut self, tx: &mut Tx) {
        let Some(p) = self.prompt.take() else { return };
        let val = p.edit.text.clone();
        match p.kind {
            PromptKind::Mkdir => {
                let n = blood::pkgs_clean_name(&val);
                if n.is_empty() {
                    return;
                }
                let full = Self::at_dir(&self.dir, &n);
                if self.pack_nodes.contains_key(&full) {
                    self.notice(fill("\"%1\" already exists", &[&n]), true);
                    return;
                }
                self.pending_select = vec![full.clone()];
                let mut opts = serde_json::Map::new();
                opts.insert("mkdir".into(), json!([Self::inner_path(&full)]));
                self.run_change("mkdir", opts, say("Folder created"), false); // untranslated
            }
            PromptKind::Rename { path, old_name } => {
                let n = blood::pkgs_clean_name(&val);
                if n.is_empty() || n == old_name {
                    return;
                }
                let to = Self::at_dir(&parent_dir(&path), &n);
                if self.pack_nodes.contains_key(&to) {
                    self.notice(fill("\"%1\" already exists", &[&n]), true);
                    return;
                }
                self.pending_select = vec![to.clone()];
                let mut rename_map = serde_json::Map::new();
                rename_map.insert(Self::inner_path(&path), json!(Self::inner_path(&to)));
                let mut opts = serde_json::Map::new();
                opts.insert("rename".into(), Value::Object(rename_map));
                self.run_change("rename", opts, say("Renamed"), false); // untranslated
            }
            PromptKind::SetPassword => {
                self.lock_archive(val);
            }
            PromptKind::OpenPassword { .. } => {
                self.pack_password = val;
                self.load_pack();
            }
            PromptKind::JobPassword { args, mut opts, job_kind } => {
                self.pack_password = val.clone();
                if let Some(m) = opts.as_object_mut() {
                    m.insert("password".into(), json!(val));
                }
                let is_extract = job_kind == "extract";
                self.start_job(job_kind, args, opts, move |r, s, _| {
                    if r.get("ok").and_then(Value::as_bool) != Some(true) {
                        s.report_job_failure(&r);
                        return;
                    }
                    if is_extract {
                        let out_p = r.get("path").and_then(Value::as_str).unwrap_or("").to_string();
                        let lbl = s.dest_phrase(&out_p);
                        s.last_result = Some(LastResult { text: fill("Extracted to %1", &[&lbl]), path: out_p, open: false });
                    } else if job_kind == "test" {
                        s.last_result = Some(LastResult { text: say("Archive is OK: everything can be extracted"), path: String::new(), open: false });
                    } else {
                        s.reload_after_change();
                    }
                });
            }
        }
        let _ = tx;
    }

    pub fn cancel_prompt(&mut self, _tx: &mut Tx) {
        self.prompt = None;
    }

    pub fn submit_confirm(&mut self, _tx: &mut Tx) {
        let Some(cf) = self.confirm.take() else { return };
        match cf.kind {
            ConfirmKind::AddReplace { paths, dest } => self.add_paths_to_archive(paths, dest, true),
            ConfirmKind::RemoveLarge { inner_paths } => self.do_remove_inner(inner_paths),
            ConfirmKind::Bomb { worker } => worker.reply(json!({"continue": true})),
            ConfirmKind::SaveBack { entry_path, temp_path } => {
                let mut opts = serde_json::Map::new();
                opts.insert("add".into(), json!([temp_path]));
                opts.insert("into".into(), json!(Self::inner_path(&parent_dir(&entry_path))));
                self.run_change("save", opts, say("Saved to archive"), false); // untranslated
            }
        }
    }

    pub fn cancel_confirm(&mut self) {
        if let Some(cf) = self.confirm.take()
            && let ConfirmKind::Bomb { worker } = cf.kind
        {
            worker.reply(json!({"cancel": true}));
        }
    }

    pub fn answer_clash(&mut self, rule: &str, _tx: &mut Tx) {
        let Some(cl) = self.clash.take() else { return };
        match cl.kind {
            ClashKind::Engine { worker } => {
                worker.reply(json!({"rule": rule, "all": cl.apply_all}));
            }
            ClashKind::CreateFile { format, is_convert, job_index, .. } => {
                if rule == "skip" {
                    self.create_batch = None;
                    return;
                }
                if rule == "replace" {
                    if is_convert {
                        self.start_convert(cl.path, true);
                    } else {
                        self.run_create_step(job_index, Some(cl.path), true);
                    }
                } else {
                    let next = blood::pkgs_next_copy_name(&cl.path, &format);
                    if is_convert {
                        self.start_convert(next, false);
                    } else {
                        self.run_create_step(job_index, Some(next), false);
                    }
                }
            }
        }
    }

    pub fn cancel_clash(&mut self) {
        if let Some(cl) = self.clash.take() {
            match cl.kind {
                ClashKind::Engine { worker } => worker.reply(json!({"cancel": true})),
                ClashKind::CreateFile { .. } => self.create_batch = None,
            }
        }
    }

    // ── Entry selection & clicks ──
    pub fn on_entry_click(&mut self, e: &PackEntry, ctrl: bool, shift: bool, tx: &mut Tx) {
        self.menu = None;
        let now = Instant::now();
        if !ctrl
            && !shift
            && let Some((lp, at)) = &self.last_click
            && lp == &e.path
            && now.duration_since(*at).as_millis() < 420
        {
            self.last_click = None;
            self.open_entry(e, tx);
            return;
        }
        self.last_click = Some((e.path.clone(), now));

        if ctrl {
            if !self.sel.remove(&e.path) {
                self.sel.insert(e.path.clone());
            }
            self.sel_focus = e.path.clone();
            self.sel_anchor = e.path.clone();
        } else if shift && !self.sel_anchor.is_empty() {
            let flat = self.last_flat.borrow();
            if let (Some(a), Some(b)) = (
                flat.iter().position(|x| x == &self.sel_anchor),
                flat.iter().position(|x| x == &e.path),
            ) {
                self.sel = flat[a.min(b)..=a.max(b)].iter().cloned().collect();
            }
            self.sel_focus = e.path.clone();
        } else {
            self.sel.clear();
            self.sel.insert(e.path.clone());
            self.sel_focus = e.path.clone();
            self.sel_anchor = e.path.clone();
        }
    }

    pub fn sort_by_column(&mut self, key: &str) {
        let cur_by = self.prefs.sort.strip_suffix("-desc").unwrap_or(&self.prefs.sort);
        let next = if cur_by == key {
            if self.prefs.sort.ends_with("-desc") { key.to_string() } else { format!("{key}-desc") }
        } else if key == "date" || key == "size" {
            format!("{key}-desc")
        } else {
            key.to_string()
        };
        self.prefs.sort = next.clone();
        self.prefs.save();
        self.notice(fill("Sort: %1", &[&sort_label(&next).to_lowercase()]), false);
    }

    // ── Context & toolbar menus (Menus.js parity) ──
    pub fn open_menu_at(&mut self, x: f32, y: f32, items: Vec<MenuItem>) {
        self.menu = Some(MenuPopup::new(x, y, items));
    }

    pub fn on_entry_menu(&mut self, e: &PackEntry, x: f32, y: f32) {
        if !self.sel.contains(&e.path) {
            self.sel.clear();
            self.sel.insert(e.path.clone());
        }
        self.sel_focus = e.path.clone();
        let one = self.single_selected();
        let edit = self.mode == "open" && self.can_edit_pack();
        let items = if self.mode == "home" {
            vec![
                MenuItem::act(say("Open"), "archive", "open").key(say("Enter")),
                MenuItem::act(say("Show in folder"), "folder", format!("reveal:{}", e.path)),
                MenuItem::sep(),
                MenuItem::act(say("Copy"), "copy", "copy").key("Ctrl+C"),
            ]
        } else if self.mode == "make" {
            let mut m = Vec::new();
            if one.as_ref().is_some_and(|x| !x.is_dir) {
                m.push(MenuItem::act(say("Open"), "eye", "open").key(say("Enter")));
            }
            m.push(MenuItem::act(say("Quick look"), "eye", "look").key(say("Space")));
            m.push(MenuItem::sep());
            m.push(MenuItem::act(say("Remove from playlist"), "close", "remove").key(say("Del")).danger());
            m
        } else {
            let mut m = Vec::new();
            if let Some(o) = &one {
                m.push(MenuItem::act(say("Open"), if o.is_dir { "folder" } else { "file" }, "open").key(say("Enter")));
                m.push(MenuItem::act(say("Quick look"), "eye", "look").key(say("Space")));
                if !self.query.trim().is_empty() {
                    m.push(MenuItem::act(say("Go to folder"), "folder", "parentOf"));
                }
                m.push(MenuItem::sep());
            }
            m.push(MenuItem::act(if one.is_some() { say("Extract this") } else { say("Extract selected") }, "download", "extract").key("Ctrl+E"));
            m.push(MenuItem::act(say("Extract to…"), "folder", "extractTo").key(say("Ctrl+Shift+E")));
            m.push(MenuItem::act(say("Copy"), "copy", "copy").key("Ctrl+C"));
            m.push(MenuItem::sep());
            if edit && one.is_some() {
                m.push(MenuItem::act(say("Rename"), "rename", "rename").key("F2"));
            }
            if edit {
                m.push(MenuItem::act(say("Remove from archive"), "trash", "remove").key(say("Del")).danger());
            }
            m
        };
        self.open_menu_at(x, y, items);
    }

    pub fn open_source_menu(&mut self, x: f32, y: f32) {
        self.open_menu_at(
            x,
            y,
            vec![
                MenuItem::act(say("Files…"), "filePlus", "newPack"),
                MenuItem::act(say("A folder…"), "folder", "newFolderPack"),
            ],
        );
    }

    fn open_add_menu(&mut self, x: f32, y: f32) {
        if self.mode == "make" {
            self.open_source_menu(x, y);
        } else {
            self.open_menu_at(
                x,
                y,
                vec![
                    MenuItem::act(say("Files…"), "filePlus", "add"),
                    MenuItem::act(say("A folder…"), "folder", "addFolder"),
                    MenuItem::sep(),
                    MenuItem::act(say("New empty folder"), "folderPlus", "mkdir").key(say("Ctrl+Shift+N")),
                ],
            );
        }
    }

    fn looks_menu_items(&self) -> Vec<MenuItem> {
        let mut m = vec![
            MenuItem::act(say("Icons"), "", "view:cards").on(self.prefs.view != "list"),
            MenuItem::act(say("List"), "", "view:list").on(self.prefs.view == "list").key("Ctrl+L"),
            MenuItem::sep(),
        ];
        for &s in SORTS {
            m.push(MenuItem::act(sort_label(s), "", format!("sort:{s}")).on(self.prefs.sort == s));
        }
        m
    }

    fn more_menu_items(&self) -> Vec<MenuItem> {
        let info = self.pack_info.as_ref();
        let can_pw = info.is_some_and(|i| matches!(i.format.as_str(), "zip" | "7z") && i.can_edit);
        let mut m = Vec::new();
        if !self.past.is_empty() {
            m.push(MenuItem::act(say("Undo"), "undo", "undo").key("Ctrl+Z"));
        }
        if !self.future.is_empty() {
            m.push(MenuItem::act(say("Redo"), "redo", "redo").key("Ctrl+Y"));
        }
        m.push(MenuItem::sep());
        if info.is_some() {
            m.push(MenuItem::act(say("Test archive integrity"), "check", "test"));
            m.push(MenuItem::act(say("Convert to another format…"), "refresh", "convert"));
        }
        if can_pw {
            let enc = info.is_some_and(|i| i.encrypted);
            m.push(MenuItem::act(if enc { say("Change password…") } else { say("Set password…") }, "lock", "password"));
            if enc {
                m.push(MenuItem::act(say("Remove password"), "lock", "unlock"));
            }
        }
        m.push(MenuItem::sep());
        m.push(MenuItem::act(say("Show in folder"), "folder", "showPack"));
        m.push(MenuItem::act(say("Open another archive…"), "archive", "openPack").key("Ctrl+O"));
        m
    }

    pub fn open_folder_menu(&mut self, x: f32, y: f32) {
        let items = if self.mode == "home" {
            vec![
                MenuItem::act(say("Open archive…"), "archive", "openPack").key("Ctrl+O"),
                MenuItem::act(say("Compress files…"), "plus", "newPack").key("Ctrl+N"),
                MenuItem::act(say("Compress a folder…"), "folderPlus", "newFolderPack"),
            ]
        } else if self.mode == "make" {
            let mut m = vec![
                MenuItem::act(say("Files…"), "filePlus", "newPack"),
                MenuItem::act(say("A folder…"), "folder", "newFolderPack"),
                MenuItem::act(say("Paste"), "paste", "paste").key("Ctrl+V"),
                MenuItem::sep(),
            ];
            m.extend(self.looks_menu_items());
            m
        } else {
            let mut m = Vec::new();
            if self.can_edit_pack() {
                m.push(MenuItem::act(say("Add files…"), "filePlus", "add"));
                m.push(MenuItem::act(say("Add a folder…"), "folder", "addFolder"));
                m.push(MenuItem::act(say("New folder"), "folderPlus", "mkdir").key(say("Ctrl+Shift+N")));
                m.push(MenuItem::act(say("Paste"), "paste", "paste").key("Ctrl+V"));
            }
            m.push(MenuItem::sep());
            m.push(MenuItem::act(say("Select all"), "check", "all").key("Ctrl+A"));
            m.push(MenuItem::sep());
            m.extend(self.more_menu_items());
            m
        };
        self.open_menu_at(x, y, items);
    }

    fn open_dest_menu(&mut self, x: f32, y: f32, for_make: bool) {
        let cur = if for_make { self.make.folder.clone() } else { self.target_dest() };
        let act_prefix = if for_make { "makeIn" } else { "dest" };
        let mut seen: HashSet<String> = HashSet::new();
        let mut items = Vec::new();
        let cur_cmp = cur.clone();
        let mut push_place = |label: String, p: String| {
            if !p.is_empty() && seen.insert(p.clone()) {
                let is_on = p == cur_cmp;
                items.push(MenuItem::act(label, "", format!("{act_prefix}:{p}")).on(is_on));
            }
        };
        if for_make {
            if let Some(first) = self.make.items.first() {
                push_place(say("Next to originals"), parent_dir(&first.path));
            }
        } else {
            push_place(say("Next to archive"), self.pack_folder());
        }
        push_place(say("Downloads"), self.dl_dir.clone());
        push_place(say("Desktop"), self.desk_dir.clone());
        push_place(say("Documents"), self.docs_dir.clone());
        for d in &self.prefs.dests {
            push_place(pretty_path(d, &self.home_dir_str), d.clone());
        }
        if !cur.is_empty() {
            push_place(pretty_path(&cur, &self.home_dir_str), cur);
        }
        items.push(MenuItem::sep());
        items.push(MenuItem::act(say("Other folder…"), "folder", if for_make { "makeFolder" } else { "destPick" }));
        self.open_menu_at(x, y, items);
    }

    fn open_how_menu(&mut self, x: f32, y: f32) {
        let items = vec![
            MenuItem::act(say("In a new folder if multiple items"), "", "toggle:smart").on(self.prefs.smart),
            MenuItem::act(say("Open folder when done"), "", "toggle:openAfter").on(self.prefs.open_after),
            MenuItem::act(say("Move archive to Trash when done"), "", "toggle:trashAfter").on(self.prefs.trash_after),
            MenuItem::sep(),
            MenuItem::act(say("If file exists: ask"), "", "rule:ask").on(self.prefs.rule == "ask"),
            MenuItem::act(say("If file exists: keep both"), "", "rule:both").on(self.prefs.rule == "both"),
            MenuItem::act(say("If file exists: replace"), "", "rule:replace").on(self.prefs.rule == "replace"),
            MenuItem::act(say("If file exists: skip"), "", "rule:skip").on(self.prefs.rule == "skip"),
        ];
        self.open_menu_at(x, y, items);
    }

    // ── Actions table (Actions.qml parity) ──
    pub fn run_action(&mut self, order: &str, tx: &mut Tx) {
        if order.is_empty() {
            return;
        }
        let (name, arg) = match order.find(':') {
            Some(i) => (&order[..i], &order[i + 1..]),
            None => (order, ""),
        };
        let start_dir = if self.mode == "open" { self.pack_folder() } else { self.dl_dir.clone() };
        match name {
            "home" => self.go_home(tx),
            "up" => self.go_up(),
            "back" => self.go_back(tx),
            "go" => self.navigate(arg),
            "openPack" => {
                let Some(h) = self.kit.handle.clone() else { return };
                let filters = json!([
                    {"name": say("Archives"), "globs": ["*.zip", "*.7z", "*.rar", "*.tar", "*.tar.*", "*.tgz", "*.txz", "*.iso", "*.001"]},
                    {"name": say("All files"), "globs": ["*"]}
                ])
                .to_string();
                bridge::run_chooser(
                    ChooserReq { mode: "open", folder: start_dir, title: say("Open archive"), accept: say("Open"), many: false, filters_json: filters }, // untranslated
                    h,
                    |paths, s, tx| s.receive_paths(paths, tx),
                );
            }
            "newPack" => {
                let Some(h) = self.kit.handle.clone() else { return };
                bridge::run_chooser(
                    ChooserReq { mode: "open", folder: start_dir, title: say("What do you want to compress?"), accept: say("Choose"), many: true, filters_json: String::new() }, // untranslated
                    h,
                    |paths, s, tx| s.make_with(paths, tx),
                );
            }
            "newFolderPack" => {
                let Some(h) = self.kit.handle.clone() else { return };
                bridge::run_chooser(
                    ChooserReq { mode: "folder", folder: start_dir, title: say("Which folder do you want to compress?"), accept: say("Choose"), many: false, filters_json: String::new() }, // untranslated
                    h,
                    |paths, s, tx| s.make_with(paths, tx),
                );
            }
            "open" | "enter" => {
                if let Some(e) = self.single_selected() {
                    self.open_entry(&e, tx);
                } else if self.sel.is_empty() {
                    if self.is_making() {
                        self.start_create_or_convert();
                    } else if self.mode == "open" {
                        self.extract_entries(Vec::new(), None);
                    } else {
                        self.run_action("openPack", tx);
                    }
                } else if self.mode == "open" {
                    let list = self.selected_entries();
                    self.extract_entries(list, None);
                }
            }
            "look" => self.toggle_quick_look(),
            "all" => {
                self.sel = self.last_flat.borrow().iter().cloned().collect();
            }
            "invert" => {
                let flat: Vec<String> = self.last_flat.borrow().clone();
                let next: HashSet<String> = flat.into_iter().filter(|p| !self.sel.contains(p)).collect();
                self.sel = next;
            }
            "parentOf" => {
                if let Some(p) = self.sel.iter().next().cloned() {
                    let up = parent_dir(&p);
                    self.query.clear();
                    self.search_edit.text.clear();
                    self.navigate(&up);
                    self.sel.clear();
                    self.sel.insert(p.clone());
                    self.sel_focus = p;
                }
            }
            "copy" => {
                let list = self.selected_entries();
                if list.is_empty() {
                    return;
                }
                if self.mode == "open" {
                    self.taken_count += 1;
                    let to = format!("{}/v-{}-{}", self.taken_dir, self.stamp, self.taken_count);
                    let dir_prefix = format!("{}/", self.dir.trim_end_matches('/'));
                    let base = if list.iter().all(|e| self.dir == "/" || e.path.starts_with(&dir_prefix)) {
                        self.dir.clone()
                    } else {
                        "/".into() // untranslated
                    };
                    let only: Vec<String> = list.iter().map(|e| Self::inner_path(&e.path)).collect();
                    let base_len = if base == "/" { 0 } else { base.len() };
                    let expected: Vec<String> = list.iter().map(|e| format!("{to}{}", &e.path[base_len..])).collect();
                    let opts = json!({
                        "password": self.pack_password,
                        "only": only,
                        "base": Self::inner_path(&base),
                        "smart": false,
                        "rule": "replace"
                    });
                    self.start_job("take", vec!["extract".into(), self.pack_file.clone(), to], opts, move |r, s, _| { // untranslated
                        if r.get("ok").and_then(Value::as_bool) != Some(true) {
                            s.report_job_failure(&r);
                            return;
                        }
                        let n = expected.len();
                        bridge::put_file_clipboard(expected);
                        s.notice(plural(n, say("item copied"), say("items copied")), false);
                    });
                } else {
                    let paths: Vec<String> = list.iter().map(|e| e.path.clone()).collect();
                    let n = paths.len();
                    bridge::put_file_clipboard(paths);
                    self.notice(plural(n, say("item copied"), say("items copied")), false);
                }
            }
            "paste" => {
                let paths = bridge::read_file_clipboard();
                if paths.is_empty() {
                    self.notice(say("No copied files"), false);
                    return;
                }
                if self.mode == "open" {
                    let d = self.dir.clone();
                    self.add_paths_to_archive(paths, d, false);
                } else if self.mode == "make" {
                    self.make_add_paths(paths);
                } else {
                    self.receive_paths(paths, tx);
                }
            }
            "copyName" => {
                let names: Vec<String> = self.selected_entries().into_iter().map(|e| e.name).collect();
                if !names.is_empty() {
                    bridge::copy_text_to_clipboard(names.join("\n"));
                    self.notice(say("Name copied"), false);
                }
            }
            "extract" => {
                let list = self.selected_entries();
                self.extract_entries(list, None);
            }
            "extractAll" => self.extract_entries(Vec::new(), None),
            "extractTo" => {
                let Some(h) = self.kit.handle.clone() else { return };
                let list = self.selected_entries();
                bridge::run_chooser(
                    ChooserReq { mode: "folder", folder: self.target_dest(), title: say("Extract to…"), accept: say("Choose"), many: false, filters_json: String::new() }, // untranslated
                    h,
                    move |paths, s, _| {
                        if let Some(p) = paths.into_iter().next() {
                            s.extract_entries(list, Some(p));
                        }
                    },
                );
            }
            "dest" => {
                let p = if arg.is_empty() || arg == self.pack_folder() { String::new() } else { arg.to_string() };
                if !p.is_empty() && p != self.dl_dir && p != self.desk_dir && p != self.docs_dir && p != self.home_dir_str {
                    self.prefs.remember_dest(p.clone());
                }
                self.dest = p;
            }
            "destPick" => {
                let Some(h) = self.kit.handle.clone() else { return };
                bridge::run_chooser(
                    ChooserReq { mode: "folder", folder: self.target_dest(), title: say("Extract to…"), accept: say("Choose"), many: false, filters_json: String::new() }, // untranslated
                    h,
                    |paths, s, tx| {
                        if let Some(p) = paths.into_iter().next() {
                            s.run_action(&format!("dest:{p}"), tx);
                        }
                    },
                );
            }
            "rule" => {
                self.prefs.rule = arg.to_string();
                self.prefs.save();
            }
            "toggle" => {
                match arg {
                    "smart" => self.prefs.smart = !self.prefs.smart,
                    "openAfter" => self.prefs.open_after = !self.prefs.open_after,
                    "trashAfter" => self.prefs.trash_after = !self.prefs.trash_after,
                    _ => {}
                }
                self.prefs.save();
            }
            "test" => {
                if self.pack_info.is_none() {
                    return;
                }
                let file = self.pack_file.clone();
                let opts = json!({"password": self.pack_password});
                self.start_job("test", vec!["test".into(), file], opts, |r, s, _| { // untranslated
                    if r.get("ok").and_then(Value::as_bool) != Some(true) {
                        s.report_job_failure(&r);
                        return;
                    }
                    s.last_result = Some(LastResult {
                        text: say("Archive is OK: everything can be extracted"),
                        path: String::new(),
                        open: false,
                    });
                });
            }
            "add" => {
                if !self.check_editable() { return; }
                let Some(h) = self.kit.handle.clone() else { return };
                let dir = self.dir.clone();
                bridge::run_chooser(
                    ChooserReq { mode: "open", folder: start_dir, title: say("Add to archive"), accept: say("Add"), many: true, filters_json: String::new() }, // untranslated
                    h,
                    move |paths, s, _| s.add_paths_to_archive(paths, dir, false),
                );
            }
            "addFolder" => {
                if !self.check_editable() { return; }
                let Some(h) = self.kit.handle.clone() else { return };
                let dir = self.dir.clone();
                bridge::run_chooser(
                    ChooserReq { mode: "folder", folder: start_dir, title: say("Add a folder"), accept: say("Add"), many: false, filters_json: String::new() }, // untranslated
                    h,
                    move |paths, s, _| s.add_paths_to_archive(paths, dir, false),
                );
            }
            "mkdir" => {
                if !self.check_editable() { return; }
                self.prompt = Some(PromptDialog {
                    title: say("NEW FOLDER"),
                    accept_label: say("CREATE"),
                    secret: false,
                    edit: TextEdit::new(&say("New folder")),
                    kind: PromptKind::Mkdir,
                });
                tx.focus("pkg-prompt-edit", false);
            }
            "rename" => {
                if !self.check_editable() { return; }
                let Some(e) = self.single_selected() else { return };
                self.prompt = Some(PromptDialog {
                    title: say("RENAME"),
                    accept_label: say("CHANGE"),
                    secret: false,
                    edit: TextEdit::new(&e.name),
                    kind: PromptKind::Rename { path: e.path, old_name: e.name },
                });
                tx.focus("pkg-prompt-edit", false);
            }
            "remove" => {
                if self.mode == "make" {
                    let drop_set = self.sel.clone();
                    self.make.items.retain(|e| !drop_set.contains(&e.path));
                    self.sel.clear();
                    self.measure_make();
                } else {
                    let list = self.selected_entries();
                    self.remove_from_archive(list);
                }
            }
            "password" => {
                if !self.check_editable() { return; }
                let enc = self.pack_info.as_ref().is_some_and(|i| i.encrypted);
                self.prompt = Some(PromptDialog {
                    title: if enc { say("NEW PASSWORD") } else { say("SET PASSWORD") },
                    accept_label: say("SET"),
                    secret: true,
                    edit: TextEdit::new(""),
                    kind: PromptKind::SetPassword,
                });
                tx.focus("pkg-prompt-edit", false);
            }
            "unlock" => {
                if !self.check_editable() { return; }
                self.lock_archive(String::new());
            }
            "convert" => {
                if self.pack_info.is_some() {
                    self.setup_convert();
                }
            }
            "undo" => self.swap_undo(false),
            "redo" => self.swap_undo(true),
            "create" => self.start_create_or_convert(),
            "makeFolder" => {
                let Some(h) = self.kit.handle.clone() else { return };
                let folder = if self.make.folder.is_empty() { self.home_dir_str.clone() } else { self.make.folder.clone() };
                bridge::run_chooser(
                    ChooserReq { mode: "folder", folder, title: say("Save to…"), accept: say("Choose"), many: false, filters_json: String::new() }, // untranslated
                    h,
                    |paths, s, _| {
                        if let Some(p) = paths.into_iter().next() {
                            s.make.folder = p;
                        }
                    },
                );
            }
            "makeIn" => {
                if !arg.is_empty() {
                    self.make.folder = arg.to_string();
                }
            }
            "format" => self.set_make_format(arg),
            "split" => {
                if let Ok(mb) = arg.parse::<u32>() {
                    self.make.split = mb;
                }
            }
            "level" => {
                if let Ok(lv) = arg.parse::<i32>() {
                    self.make.level = lv.clamp(1, 5);
                }
            }
            "view" => {
                self.prefs.view = arg.to_string();
                self.prefs.save();
            }
            "sort" => {
                self.prefs.sort = arg.to_string();
                self.prefs.save();
                self.notice(fill("Sort: %1", &[&sort_label(arg).to_lowercase()]), false);
            }
            "details" => {
                self.prefs.details = !self.prefs.details;
                self.prefs.save();
            }
            "refresh" => {
                if self.mode == "open" {
                    self.reload_after_change();
                } else if self.mode == "home" {
                    self.reload_home_shelves();
                }
            }
            "cancel" => {
                if let Some(j) = self.job.as_mut()
                    && !j.cancelling
                {
                    j.cancelling = true;
                    if let Some(w) = &self.job_worker {
                        w.cancel();
                    }
                }
            }
            "done" => self.last_result = None,
            "reveal" => {
                let target = if !arg.is_empty() {
                    arg.to_string()
                } else if let Some(l) = &self.last_result
                    && !l.path.is_empty()
                {
                    l.path.clone()
                } else {
                    self.pack_file.clone()
                };
                if !target.is_empty() {
                    self.reveal_path(&target);
                }
            }
            "openLast" => {
                if let Some(p) = self.last_result.as_ref().map(|l| l.path.clone())
                    && !p.is_empty()
                {
                    self.open_package(&p, tx);
                }
            }
            "showPack" => {
                if !self.pack_file.is_empty() {
                    self.reveal_path(&self.pack_file);
                }
            }
            "menu" => {
                let w = self.last_w.get();
                let h = self.last_h.get();
                if let Some(e) = self.single_selected() {
                    self.on_entry_menu(&e, w * 0.4, h * 0.4);
                } else {
                    self.open_folder_menu(w * 0.4, h * 0.4);
                }
            }
            _ => {}
        }
    }

    fn leave_step(&mut self) {
        if self.job.is_some() {
            if let Some(j) = self.job.as_mut()
                && !j.cancelling
            {
                j.cancelling = true;
                if let Some(w) = &self.job_worker {
                    w.cancel();
                }
            }
        } else if self.converting {
            self.converting = false;
        } else if self.options_open {
            self.options_open = false;
        } else if !self.query.is_empty() {
            self.query.clear();
            self.search_edit.text.clear();
        } else if !self.sel.is_empty() {
            self.sel.clear();
        } else if self.last_result.is_some() {
            self.last_result = None;
        } else if self.can_up() {
            self.go_up();
        }
    }

    fn move_selection(&mut self, delta: i32, extend: bool) {
        let flat = self.last_flat.borrow().clone();
        if flat.is_empty() {
            return;
        }
        let cur = flat.iter().position(|p| p == &self.sel_focus);
        let next_idx = match cur {
            Some(i) => (i as i32 + delta).clamp(0, flat.len() as i32 - 1) as usize,
            None => if delta < 0 { flat.len() - 1 } else { 0 },
        };
        let target = flat[next_idx].clone();
        if extend && !self.sel_anchor.is_empty() {
            if let Some(a) = flat.iter().position(|p| p == &self.sel_anchor) {
                self.sel = flat[a.min(next_idx)..=a.max(next_idx)].iter().cloned().collect();
            }
        } else {
            self.sel.clear();
            self.sel.insert(target.clone());
            self.sel_anchor = target.clone();
        }
        self.sel_focus = target;
    }

    pub fn handle_key(&mut self, ev: &KeyEvent, tx: &mut Tx) -> bool {
        // Active menu
        if let Some(menu) = self.menu.as_mut() {
            match ev.key {
                Key::Escape => { self.menu = None; return true; }
                Key::Down => { menu.step(1); return true; }
                Key::Up => { menu.step(-1); return true; }
                Key::Enter => {
                    let act = menu.items.get(menu.active).map(|i| i.act.clone()).unwrap_or_default();
                    self.menu = None;
                    if !act.is_empty() { self.run_action(&act, tx); }
                    return true;
                }
                _ => return false,
            }
        }
        // Active modal dialogs
        if self.prompt.is_some() {
            if matches!(ev.key, Key::Escape) { self.cancel_prompt(tx); return true; }
            return false;
        }
        if self.confirm.is_some() {
            match ev.key {
                Key::Escape => { self.cancel_confirm(); return true; }
                Key::Enter => { self.submit_confirm(tx); return true; }
                _ => return true,
            }
        }
        if self.clash.is_some() {
            match ev.key {
                Key::Escape => { self.cancel_clash(); return true; }
                Key::Enter => { self.answer_clash("both", tx); return true; }
                _ => return true,
            }
        }
        if self.quick.open {
            match ev.key {
                Key::Escape => { self.quick.open = false; return true; }
                Key::Text(ref c) if c == " " => { self.quick.open = false; return true; }
                _ => return false,
            }
        }

        // Focused text inputs: let typing flow into them, handle Escape / Ctrl+Enter
        if self.search_edit.focused {
            match ev.key {
                Key::Escape => {
                    self.search_edit.focused = false;
                    self.query.clear();
                    self.search_edit.text.clear();
                    return true;
                }
                Key::Down | Key::Enter => {
                    self.search_edit.focused = false;
                    if self.sel.is_empty() {
                        self.move_selection(0, false);
                    }
                    return true;
                }
                _ => return false,
            }
        }
        if self.make.name_edit.focused || self.make.password_edit.focused {
            if matches!(ev.key, Key::Escape) {
                self.make.name_edit.focused = false;
                self.make.password_edit.focused = false;
                return true;
            }
            if matches!(ev.key, Key::Enter) && ev.mods.ctrl {
                self.run_action("create", tx);
                return true;
            }
            return false;
        }

        // Global shortcuts (KeyMap.js parity)
        if ev.mods.alt && matches!(ev.key, Key::Left | Key::Up) {
            self.run_action("back", tx);
            return true;
        }
        if matches!(ev.key, Key::Enter) && ev.mods.ctrl {
            if self.is_making() {
                self.start_create_or_convert();
            } else if self.mode == "open" {
                self.extract_entries(Vec::new(), None);
            } else {
                self.run_action("openPack", tx);
            }
            return true;
        }
        match ev.key {
            Key::Command('e' | 'E') => {
                let act = if ev.mods.shift {
                    "extractTo"
                } else if self.mode == "open" {
                    "extract"
                } else {
                    "newPack"
                };
                self.run_action(act, tx);
                return true;
            }
            Key::Command('f' | 'F') if self.mode == "open" && self.pack_info.is_some() => {
                tx.focus("pkg-search", false);
                return true;
            }
            Key::Command('c' | 'C') => { self.run_action("copy", tx); return true; }
            Key::Command('v' | 'V') => { self.run_action("paste", tx); return true; }
            Key::Command('z' | 'Z') => { self.run_action(if ev.mods.shift { "redo" } else { "undo" }, tx); return true; }
            Key::Command('y' | 'Y') => { self.run_action("redo", tx); return true; }
            Key::Command('a' | 'A') => { self.run_action("all", tx); return true; }
            Key::Command('i' | 'I') => { self.run_action(if ev.mods.shift { "details" } else { "invert" }, tx); return true; }
            Key::Command('l' | 'L') => {
                let next = if self.prefs.view == "list" { "view:cards" } else { "view:list" };
                self.run_action(next, tx);
                return true;
            }
            Key::Command('o' | 'O') => { self.run_action("openPack", tx); return true; }
            Key::Command('n' | 'N') => { self.run_action(if ev.mods.shift { "mkdir" } else { "newPack" }, tx); return true; }
            Key::Command('w' | 'W') => { tx.quit(); return true; }
            Key::Command('+' | '=') => {
                self.prefs.zoom = ((self.prefs.zoom + 0.1).clamp(0.7, 1.8) * 10.0).round() / 10.0;
                self.prefs.save();
                return true;
            }
            Key::Command('-') => {
                self.prefs.zoom = ((self.prefs.zoom - 0.1).clamp(0.7, 1.8) * 10.0).round() / 10.0;
                self.prefs.save();
                return true;
            }
            Key::Command('0') => {
                self.prefs.zoom = 1.0;
                self.prefs.save();
                return true;
            }
            Key::Escape => { self.leave_step(); return true; }
            Key::Enter => { self.run_action("enter", tx); return true; }
            Key::Backspace => { self.run_action("back", tx); return true; }
            Key::Function(2) => { self.run_action("rename", tx); return true; }
            Key::Function(5) => { self.run_action("refresh", tx); return true; }
            Key::Delete => { self.run_action("remove", tx); return true; }
            Key::Text(ref c) if c == " " => { self.run_action("look", tx); return true; }
            Key::Right | Key::Down => { self.move_selection(1, ev.mods.shift); return true; }
            Key::Left | Key::Up => { self.move_selection(-1, ev.mods.shift); return true; }
            Key::Home => { self.move_selection(-100_000, ev.mods.shift); return true; }
            Key::End => { self.move_selection(100_000, ev.mods.shift); return true; }
            _ => {}
        }
        false
    }
}

fn btn_sign_slot(
    s: &App,
    key: &'static str,
    ic: &'static str,
    tip: String,
    enabled: bool,
    danger: bool,
    act: impl Fn(&mut App, &mut Tx) + 'static,
) -> El {
    let t = &s.theme;
    if !enabled {
        return el()
            .key(key)
            .size(36.0, 36.0)
            .center()
            .opacity(0.32)
            .help(tip)
            .child(icon(ic, 17.0, if danger { t.danger } else { t.muted }));
    }
    let mut b = Button::sign(ic, tip);
    if danger {
        b = b.danger();
    }
    b.go(s, key, act)
}

fn btn_both(
    s: &App,
    key: &'static str,
    ic: &'static str,
    word: String,
    tip: String,
    filled: bool,
    act: impl Fn(&mut App, &mut Tx) + 'static,
) -> El {
    Button {
        name: if tip.is_empty() { word.clone() } else { tip.clone() },
        sign: ic,
        word,
        size: 36.0,
        filled,
        soft: !filled,
        on: false,
        danger: false,
        faint: false,
    }
    .go(s, key, act)
    .help(tip)
}

fn render_top_bar(s: &App, w: f32, rim: f32, max: bool) -> El {
    let t = &s.theme;
    let slim = w < 620.0;
    let is_open = s.mode == "open";
    let has_info = s.pack_info.is_some();

    // Left: back/icon + breadcrumbs
    let mut left = row().gap(8.0).center_y().grow(1.0);
    if s.mode == "home" {
        left = left.child(el().size(36.0, 36.0).center().child(icon("archive", 21.0, t.accent)));
    } else {
        let tip = if s.can_up() || !s.query.is_empty() { say("Up  ·  Backspace") } else { say("Back to start") };
        left = left.child(Button::sign("back", tip).go(s, "tb-back", |s, tx| s.run_action("back", tx)));
    }

    // Breadcrumbs
    let root_lbl = if is_open {
        s.pack_stem().to_string()
    } else if s.mode == "make" {
        say("New archive")
    } else {
        say("Archives")
    };
    let mut crumbs: Vec<(String, String)> = vec![(root_lbl, "/".into())];
    if is_open && s.dir != "/" {
        let mut acc = String::new();
        for seg in s.dir.split('/').filter(|x| !x.is_empty()) {
            acc.push('/');
            acc.push_str(seg);
            crumbs.push((seg.to_string(), acc.clone()));
        }
    }
    let last_i = crumbs.len().saturating_sub(1);
    for (ci, (lbl, path)) in crumbs.into_iter().enumerate() {
        if ci > 0 {
            left = left.child(text("/").font(font(13.0, 500.0)).color(t.muted));
        }
        let is_last = ci == last_i;
        let clickable = is_open && !is_last;
        let p_cl = path.clone();
        let mut seg_el = el()
            .h(32.0)
            .px(if ci == 0 { 4.0 } else { 6.0 })
            .radius(8.0)
            .center_y()
            .child(
                text(lbl)
                    .font(font(if ci == 0 && last_i == 0 { 16.0 } else { 14.0 }, if is_last { 660.0 } else { 520.0 }))
                    .color(if is_last { t.text } else { t.muted })
                    .truncate()
                    .max_w(if slim { 120.0 } else { 220.0 }),
            );
        if clickable {
            seg_el = seg_el
                .hover(t.ink(0.07))
                .cursor(Cursor::Pointer)
                .on_press(move |s: &mut App| s.navigate(&p_cl));
        }
        left = left.child(seg_el);
    }

    // Right tools (fixed columns: disabled faded in place, never shifted!)
    let mut right = row().gap(6.0).center_y();

    if is_open && has_info {
        let sw = if slim { 104.0 } else { (w * 0.24).clamp(150.0, 240.0) };
        let hint = if slim { say("Search") } else { say("Search entire archive") };
        right = right.child(
            boxed(
                t,
                "search",
                input(t, "pkg-search", &s.search_edit, &hint, false)
                    .on_edit(edit_access(|s: &mut App| {
                        s.query = s.search_edit.text.clone();
                        &mut s.search_edit
                    })),
            )
            .w(sw),
        );
    }

    if !slim && (s.mode == "make" || is_open) {
        let can_add = s.mode == "make" || (is_open && s.can_edit_pack());
        right = right.child(btn_sign_slot(s, "tb-add", "plus", say("Add"), can_add, false, |s, _| {
            let wx = s.last_w.get();
            s.open_add_menu((wx - 340.0).max(16.0), TOP_UNDER);
        }));
        let can_look = s.mode == "make" || has_info;
        let view_ic = if s.prefs.view == "list" { "list" } else { "grid" };
        right = right.child(btn_sign_slot(s, "tb-looks", view_ic, say("View and sort"), can_look, false, |s, _| {
            let wx = s.last_w.get();
            let items = s.looks_menu_items();
            s.open_menu_at((wx - 300.0).max(16.0), TOP_UNDER, items);
        }));
    }

    if is_open && has_info && w >= 1040.0 && !s.is_making() {
        right = right.child(
            Button::sign("info", say("Details  ·  Ctrl+Shift+I"))
                .on(s.prefs.details)
                .go(s, "tb-det", |s, tx| s.run_action("details", tx)),
        );
    }

    if is_open || slim {
        right = right.child(
            Button::sign("more", say("More"))
                .go(s, "tb-more", move |s, _| {
                    let wx = s.last_w.get();
                    if slim {
                        s.open_folder_menu((wx - 270.0).max(16.0), TOP_UNDER);
                    } else {
                        let items = s.more_menu_items();
                        s.open_menu_at((wx - 270.0).max(16.0), TOP_UNDER, items);
                    }
                }),
        );
    }

    right = right.child(window::buttons(s, w < 360.0, max, |_, tx| tx.quit()));

    row()
        .key("pkg-topbar")
        .absolute(0.0, 0.0)
        .w(w)
        .h(TOP_UNDER)
        .px(rim)
        .gap(8.0)
        .center_y()
        .window_drag()
        .child(left)
        .child(right)
}

fn render_action_bar(s: &App, area_w: f32, h: f32, rim: f32, wide: bool) -> Option<El> {
    let t = &s.theme;
    let job_shown = s.job.as_ref().is_some_and(|j| j.shown) || (s.last_result.is_some() && s.job.is_none());
    let making = s.is_making();
    let make_ready = if s.converting { s.pack_info.is_some() } else { !s.make.items.is_empty() };
    let shown = !job_shown && !s.quick.open && (if making { make_ready } else { s.mode == "open" && s.pack_info.is_some() });
    if !shown {
        return None;
    }

    let some = !s.sel.is_empty();
    let open_not_conv = s.mode == "open" && !s.converting;
    let can_edit = s.can_edit_pack();
    let mut bar = row().h(48.0).px(8.0).gap(4.0).center_y();

    // Selection controls in fixed columns when items are selected
    if some {
        bar = bar.child(Button::sign("close", say("Clear selection  ·  Esc")).go(s, "ab-clr", |s, _| s.sel.clear()));
        if area_w >= 460.0 {
            bar = bar.child(
                el().px(6.0).child(
                    text(plural(s.sel.len(), say("selected"), say("selected")))
                        .font(font(13.0, 640.0))
                        .color(t.text),
                ),
            );
        }
        if open_not_conv {
            if area_w >= 580.0 {
                bar = bar.child(btn_sign_slot(
                    s,
                    "ab-ql",
                    "eye",
                    format!("{}  ·  {}", say("Quick look"), say("Space")),
                    s.sel.len() == 1,
                    false,
                    |s, tx| s.run_action("look", tx),
                ));
            }
            bar = bar.child(
                Button::sign("copy", format!("{}  ·  Ctrl+C", say("Copy")))
                    .go(s, "ab-cp", |s, tx| s.run_action("copy", tx)),
            );
            bar = bar.child(btn_sign_slot(
                s,
                "ab-ren",
                "rename",
                format!("{}  ·  F2", say("Rename")),
                s.sel.len() == 1 && can_edit,
                false,
                |s, tx| s.run_action("rename", tx),
            ));
            bar = bar.child(btn_sign_slot(
                s,
                "ab-del",
                "trash",
                format!("{}  ·  {}", say("Remove from archive"), say("Del")),
                can_edit,
                true,
                |s, tx| s.run_action("remove", tx),
            ));
        } else if s.mode == "make" {
            bar = bar.child(
                Button::sign("minus", format!("{}  ·  {}", say("Remove from playlist"), say("Del")))
                    .danger()
                    .go(s, "ab-rm", |s, tx| s.run_action("remove", tx)),
            );
        }
        bar = bar.child(el().w(1.0).h(20.0).mx(4.0).fill(t.ink(0.14)));
    }

    // Destination folder button
    let dest_p = if making { s.make.folder.clone() } else { s.target_dest() };
    let dest_lbl = if area_w >= 480.0 { s.place_label(&dest_p) } else { String::new() };
    let dest_tip = fill("Goes to %1", &[&pretty_path(&dest_p, &s.home_dir_str)]);
    let dest_btn = if dest_lbl.is_empty() {
        Button::sign("folder", dest_tip).go(s, "ab-dest", move |s, _| {
            let y = (s.last_h.get() - 320.0).max(TOP_UNDER);
            s.open_dest_menu((area_w * 0.45).max(16.0), y, making);
        })
    } else {
        btn_both(s, "ab-dest", "folder", dest_lbl, dest_tip, false, move |s, _| {
            let y = (s.last_h.get() - 320.0).max(TOP_UNDER);
            s.open_dest_menu((area_w * 0.45).max(16.0), y, making);
        })
    };
    bar = bar.child(dest_btn);

    if open_not_conv && (!some || area_w >= 380.0) {
        bar = bar.child(Button::sign("sliders", say("When extracting")).go(s, "ab-how", move |s, _| {
            let y = (s.last_h.get() - 320.0).max(TOP_UNDER);
            s.open_how_menu((area_w * 0.55).max(16.0), y);
        }));
    }

    if making && !wide && !s.converting {
        let opt_btn = if area_w >= 480.0 {
            btn_both(s, "ab-opts", "sliders", say("Options"), say("Format, password, and more"), false, |s, _| {
                s.options_open = !s.options_open;
            })
        } else {
            Button::sign("sliders", say("Format, password, and more"))
                .go(s, "ab-opts", |s, _| s.options_open = !s.options_open)
        };
        bar = bar.child(opt_btn);
    }

    // Primary Extract / Compress / Save button
    let prim_ic = if making { "archive" } else { "download" };
    let prim_lbl = if s.converting {
        say("Save")
    } else if making {
        if s.make.several(false) {
            fill("Create %1 archives", &[&s.make.items.len().to_string()])
        } else {
            say("Compress")
        }
    } else if some {
        say("Extract")
    } else {
        say("Extract all")
    };
    let prim_tip = if making { say("Ctrl+Enter") } else { "Ctrl+E".into() }; // untranslated
    bar = bar.child(btn_both(s, "ab-prim", prim_ic, prim_lbl, prim_tip, true, move |s, tx| {
        s.run_action(if making { "create" } else { "extract" }, tx);
    }));

    Some(
        row().key("pkg-actionbar-wrap")
            .absolute(0.0, h - 48.0 - rim)
            .w(area_w)
            .h(48.0)
            .justify_center()
            .child(
                glass(t, 24.0, 0.92)
                    .shadow(6.0, 22.0, Color::BLACK.alpha(if t.dark { 0.45 } else { 0.16 }))
                    .child(bar),
            ),
    )
}

fn view(s: &App, cx: &mut Cx<App>) -> El {
    let (w, h) = cx.window_size();
    s.last_w.set(w);
    s.last_h.set(h);
    let max = cx.is_maximized();
    let slim = w < 620.0;
    let rim = if slim { 10.0 } else { RIM };
    let wide = w >= 860.0;
    let making = s.is_making();
    let optioned = making && (s.converting || !s.make.items.is_empty()) && (wide || s.options_open || s.converting);
    let detailed = !making && s.mode == "open" && s.pack_info.is_some() && w >= 1040.0 && s.prefs.details;
    let job_working = s.job.as_ref().is_some_and(|j| j.shown);

    let side_w = if optioned && wide && !job_working {
        342.0 + rim
    } else if detailed {
        292.0 + rim
    } else {
        0.0
    };
    let area_w = (w - side_w).max(200.0);
    let footroom = 64.0 + rim;

    let blocks = s.build_blocks();
    *s.last_flat.borrow_mut() = blocks
        .iter()
        .flat_map(|(_, items)| items.iter().map(|e| e.path.clone()))
        .collect();

    let mut root = window::ground(&s.kit).on_drop_files(|s: &mut App, paths, tx: &mut Tx| {
        let strs: Vec<String> = paths.iter().map(|p| p.to_string_lossy().to_string()).collect();
        if strs.is_empty() {
            return;
        }
        if s.mode == "open" && s.can_edit_pack() {
            let d = s.dir.clone();
            s.add_paths_to_archive(strs, d, false);
        } else {
            s.receive_paths(strs, tx);
        }
    });

    // Main content area
    root = root.child(views::render_main_area(s, area_w, h, TOP_UNDER, footroom, rim, &blocks));

    // TopBar
    root = root.child(render_top_bar(s, w, rim, max));

    // Right Details sheet (wide open archive)
    if detailed {
        root = root.child(views::render_details_sheet(
            s,
            w - 292.0 - rim,
            TOP_UNDER,
            292.0,
            (h - TOP_UNDER - rim).max(120.0),
        ));
    }

    // Right Options sheet (pinned when wide, overlay backdrop when narrow)
    if optioned && !job_working {
        let ow = 342.0f32.min((w - 2.0 * rim).max(260.0));
        if !wide {
            let t = &s.theme;
            root = root.child(
                el().key("opt-backdrop")
                    .absolute(0.0, 0.0)
                    .size(w, h)
                    .fill(Color::BLACK.alpha(if t.dark { 0.55 } else { 0.35 }))
                    .on_press(|s: &mut App| {
                        s.options_open = false;
                        if s.converting {
                            s.converting = false;
                        }
                    }),
            );
        }
        let oy = if wide { TOP_UNDER } else { rim };
        let oh = if wide { h - oy - rim } else { h - oy - 48.0 - 2.0 * rim };
        root = root.child(views::render_options_sheet(
            s,
            w - ow - rim,
            oy,
            ow,
            oh.max(160.0),
            !wide || s.converting,
        ));
    }

    // Floating ActionBar or JobIsland
    if let Some(bar) = render_action_bar(s, area_w, h, rim, wide) {
        root = root.child(bar);
    }
    if let Some(isle) = views::render_job_island(s, area_w, h, rim) {
        root = root.child(isle);
    }

    // Toast notification
    if let Some((msg, bad)) = &s.kit.toast {
        let t = &s.theme;
        let ty = h - 104.0;
        root = root.child(
            row().key("pkg-toast")
                .absolute(0.0, ty)
                .w(area_w)
                .h(40.0)
                .justify_center()
                .child(
                    glass(t, 20.0, 0.92)
                        .px(18.0)
                        .h(38.0)
                        .center()
                        .border(1.0, if *bad { t.danger.alpha(0.6) } else { t.ink(0.12) })
                        .shadow(4.0, 16.0, Color::BLACK.alpha(if t.dark { 0.45 } else { 0.16 }))
                        .child(text(msg.clone()).font(font(13.0, 600.0)).color(if *bad { t.danger } else { t.text })),
                ),
        );
    }

    // QuickLook overlay
    if s.quick.open {
        root = root.child(dialogs::render_quick_look(s, w, h));
    }

    // Menu, Prompt, Confirm, Clash modals
    if let Some(m) = &s.menu {
        root = root.child(dialogs::render_menu(s, m, w, h));
    }
    if let Some(p) = &s.prompt {
        root = root.child(dialogs::render_prompt(s, p, w, h));
    }
    if let Some(cf) = &s.confirm {
        root = root.child(dialogs::render_confirm(s, cf, w, h));
    }
    if let Some(cl) = &s.clash {
        root = root.child(dialogs::render_clash(s, cl, w, h));
    }

    window::edges(root)
}

fn keys(s: &mut App, ev: &KeyEvent, tx: &mut Tx) -> bool {
    s.handle_key(ev, tx)
}

fn leave(s: &mut App, _tx: &mut Tx) -> CloseResponse {
    if let Some(w) = s.job_worker.take() {
        w.cancel();
    }
    if let Some(w) = s.open_worker.take() {
        w.cancel();
    }
    CloseResponse::Close
}

pub fn main() {
    let spec = AppSpec {
        on_key: Some(keys),
        ..AppSpec::new(say("Archives"), (1280.0, 820.0), App::default_empty, view)
    };
    window::run("org.nakar.packages", spec, App::new, leave);
}

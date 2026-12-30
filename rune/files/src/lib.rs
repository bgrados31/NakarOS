//! Files (`nakar app files [PATH]`): Rune UI over `nakar files`, `nakar photo video`,
//! `nakar audio play`, and `wl-copy`/`wl-paste`. Pure sort/kind/layout/batch-rename/glob/search/date/drop
//! logic lives in Blood (`blood/nakar/files.blood`).
#![deny(unsafe_code)]

mod dialogs;
mod engine;
mod model;
mod quicklook;
mod sidebar;
mod views;

use dialogs::{
    BatchDialog, ConfirmDialog, ConfirmKind, ConflictDialog, MenuItem, MenuPopup, PromptDialog,
    PromptKind, PropsDialog, SpaceDialog,
};
use engine::{BlockMonitor, DirWatcher, QuickAudio, QuickVideo};
use model::{
    ConflictItem, ConflictSide, DriveInfo, FileEntry, FolderSizeInfo, KIND_KEYS, ListingGroup,
    PickerState, Places, Prefs, PropsData, TabState, TransferItem, UndoStack, VIRTUAL_RECENT,
    VIRTUAL_STARRED, VIRTUAL_START, archive_stem, base_name, date_filter_options,
    format_date_band, from_url, home_dir, is_virtual, kind_title, parent_dir, plural_copied_items,
    plural_items, plural_ready_move, plural_selected, plural_skipped, plural_starred,
    plural_to_move, plural_unstarred, sort_entries, sort_label, sort_options, strip_trailing_slash,
    trash_dir,
};
use nakar_kit::{
    Kit, blood,
    parts::{Button, RIM, boxed, font, glass, icon, quiet, title_font},
    window,
    words::{fill, say},
};
use quicklook::QuickState;
use rune::{
    AppSpec, CloseResponse, Cursor, Cx, El, Key, KeyEvent, Pixels, TextEdit, Tx, col, edit_access,
    el, row, text,
};
use serde_json::Value;
use std::{
    collections::{HashMap, HashSet},
    env, fs,
    ops::{Deref, DerefMut},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

pub struct App {
    kit: Kit<App>,
    pub prefs: Prefs,
    pub places: Places,
    pub picker: PickerState,

    dir_watcher: Option<DirWatcher>,
    _block_mon: Option<BlockMonitor>,
    ql_video: Option<QuickVideo>,
    ql_audio: Option<QuickAudio>,

    // Navigation & tabs
    pub dir: String,
    pub hist: Vec<String>,
    pub pos: usize,
    pub tabs: Vec<TabState>,
    pub cur_tab: usize,
    pub closed_tabs: Vec<TabState>,
    pending_select: Vec<String>,
    pub drawer_open: bool,

    // Search & view options
    pub query: String,
    pub query_edit: TextEdit,
    query_gen: u64,
    search_seq: u64,
    pub searching: u32,
    pub find_kind: &'static str,
    pub find_date: &'static str,
    pub show_hidden: bool,

    // Listing & selection
    pub entries: Vec<FileEntry>,
    pub deep_entries: Vec<FileEntry>,
    pub deep_more: bool,
    pub content_entries: Vec<FileEntry>,
    pub readable: bool,
    pub writable_flag: bool,
    pub sel: HashSet<String>,
    pub focus_path: String,
    anchor_path: String,
    pub parent_cache: HashMap<String, Vec<FileEntry>>,
    last_click: Option<(String, Instant)>,

    // Path bar editing
    pub path_editing: bool,
    pub path_edit: TextEdit,
    pub pick_name_edit: TextEdit,

    // Clipboard
    pub clip_mode: String,
    pub clip_paths: Vec<String>,

    // Drives, thumbnails, templates, folder sizes, transfers, undo
    pub drives: Vec<DriveInfo>,
    pub busy_drive: String,
    thumb_paths: HashMap<String, String>,
    thumb_asked: HashMap<String, i64>,
    templates: Vec<(String, String)>, // (label, path)
    templates_dir: String,
    pub folder_infos: HashMap<String, FolderSizeInfo>,
    folder_asked: HashSet<String>,
    pub transfers: Vec<TransferItem>,
    transfer_pids: HashMap<u64, Arc<Mutex<Option<u32>>>>,
    next_transfer_key: u64,
    pub undo: UndoStack,

    // Overlays
    pub quick: QuickState,
    pub menu: Option<MenuPopup>,
    menu_last_pos: (f32, f32),
    pub prompt: Option<PromptDialog>,
    pub confirm: Option<ConfirmDialog>,
    pub batch: Option<BatchDialog>,
    pub conflict: Option<ConflictDialog>,
    pub props: Option<PropsDialog>,
    pub space: Option<SpaceDialog>,

    last_w: std::cell::Cell<f32>,
    last_h: std::cell::Cell<f32>,
    last_flat: std::cell::RefCell<Vec<FileEntry>>,
}

impl Deref for App {
    type Target = Kit<App>;
    fn deref(&self) -> &Kit<App> { &self.kit }
}
impl DerefMut for App {
    fn deref_mut(&mut self) -> &mut Kit<App> { &mut self.kit }
}

impl App {
    fn new(handle: rune::AppHandle<App>) -> Self {
        let prefs = Prefs::load();
        let places = Places::load();
        let picker = PickerState::from_env();
        let pick_name = picker.name.clone();
        let start_dir = if picker.active() {
            places.home.clone()
        } else {
            VIRTUAL_START.to_string()
        };
        let env_file = env::var("NAKAR_FILE")
            .ok()
            .filter(|s| !s.is_empty())
            .or_else(|| env::args().nth(1).filter(|s| !s.is_empty() && !s.starts_with('-')))
            .unwrap_or_default();
        let open_props = env::var("NAKAR_PROPERTIES").as_deref() == Ok("1");

        let dir_watcher = DirWatcher::spawn(handle.clone());
        let block_mon = Some(BlockMonitor::spawn(handle.clone()));
        let ql_video = QuickVideo::spawn(handle.clone());
        let ql_audio = QuickAudio::spawn(handle.clone());

        let (clip_mode, clip_paths) = load_clipboard_file();

        let mut app = Self {
            kit: Kit::default(),
            prefs,
            places,
            picker,
            dir_watcher,
            _block_mon: block_mon,
            ql_video,
            ql_audio,
            dir: String::new(),
            hist: Vec::new(),
            pos: 0,
            tabs: vec![TabState::new(start_dir.clone())],
            cur_tab: 0,
            closed_tabs: Vec::new(),
            pending_select: Vec::new(),
            drawer_open: false,
            query: String::new(),
            query_edit: TextEdit::new(""),
            query_gen: 0,
            search_seq: 0,
            searching: 0,
            find_kind: "",
            find_date: "",
            show_hidden: false,
            entries: Vec::new(),
            deep_entries: Vec::new(),
            deep_more: false,
            content_entries: Vec::new(),
            readable: true,
            writable_flag: true,
            sel: HashSet::new(),
            focus_path: String::new(),
            anchor_path: String::new(),
            parent_cache: HashMap::new(),
            last_click: None,
            path_editing: false,
            path_edit: TextEdit::new(""),
            pick_name_edit: TextEdit::new(&pick_name),
            clip_mode,
            clip_paths,
            drives: Vec::new(),
            busy_drive: String::new(),
            thumb_paths: HashMap::new(),
            thumb_asked: HashMap::new(),
            templates: Vec::new(),
            templates_dir: String::new(),
            folder_infos: HashMap::new(),
            folder_asked: HashSet::new(),
            transfers: Vec::new(),
            transfer_pids: HashMap::new(),
            next_transfer_key: 0,
            undo: UndoStack::default(),
            quick: QuickState::default(),
            menu: None,
            menu_last_pos: (120.0, 120.0),
            prompt: None,
            confirm: None,
            batch: None,
            conflict: None,
            props: None,
            space: None,
            last_w: std::cell::Cell::new(1400.0),
            last_h: std::cell::Cell::new(860.0),
            last_flat: std::cell::RefCell::new(Vec::new()),
        };
        app.kit.handle = Some(handle.clone());
        app.refresh_drives();
        app.load_templates();

        let initial = if !env_file.is_empty() { env_file } else { start_dir };
        app.init_open(&initial, open_props);
        app
    }

    fn init_open(&mut self, target: &str, open_props: bool) {
        let cleaned = strip_trailing_slash(&from_url(target));
        if is_virtual(&cleaned) || cleaned == self.places.trash {
            self.set_dir_internal(&cleaned, false);
            return;
        }
        let p = std::path::Path::new(&cleaned);
        if p.is_file() || (p.symlink_metadata().is_ok() && !p.is_dir()) {
            let par = parent_dir(&cleaned);
            self.pending_select = vec![cleaned.clone()];
            self.set_dir_internal(&par, false);
            if open_props {
                let e = FileEntry::make(base_name(&cleaned), cleaned, false, 0, 0);
                self.open_props(e);
            }
        } else if p.is_dir() {
            self.set_dir_internal(&cleaned, false);
            if open_props {
                let e = FileEntry::make(self.places.label(&cleaned), cleaned, true, 0, 0);
                self.open_props(e);
            }
        } else {
            let home = self.places.home.clone();
            self.set_dir_internal(&home, false);
        }
    }

    pub fn in_start(&self) -> bool { self.dir == VIRTUAL_START }
    pub fn in_virtual(&self) -> bool { is_virtual(&self.dir) }
    pub fn in_trash(&self) -> bool { self.dir == self.places.trash }
    pub fn writable(&self) -> bool { !self.dir.is_empty() && !self.in_virtual() && !self.in_trash() && self.readable && self.writable_flag }
    pub fn can_up(&self) -> bool { self.dir != "/" && !self.in_virtual() && !self.in_trash() }
    pub fn can_fav(&self) -> bool { !self.dir.is_empty() && !self.in_virtual() && !self.in_trash() && !self.places.is_known(&self.dir) }
    pub fn can_paste(&self) -> bool { self.writable() && !self.clip_paths.is_empty() }

    pub fn effective_sort(&self) -> String {
        if let Some(s) = self.prefs.folder_get(&self.dir, "sort") {
            return s.to_string();
        }
        if self.dir == self.places.downloads {
            "date-desc".into() // untranslated
        } else {
            self.prefs.sort.clone()
        }
    }

    pub fn effective_view_mode(&self, area_w: f32) -> &'static str {
        let raw = self.prefs.folder_get(&self.dir, "view").unwrap_or(self.prefs.view.as_str());
        if raw != "columns" {
            if raw == "list" { "list" } else { "cards" } // untranslated
        } else if self.in_start() {
            "cards" // untranslated
        } else if self.in_virtual() || self.in_trash() || area_w < 760.0 {
            "list" // untranslated
        } else {
            "columns" // untranslated
        }
    }

    pub fn current_drive(&self) -> Option<&DriveInfo> {
        let mut best: Option<&DriveInfo> = None;
        for d in &self.drives {
            if !d.mounted { continue; }
            let hit = self.dir == d.path || self.dir.starts_with(if d.path == "/" { "/" } else { &d.path });
            if hit && best.is_none_or(|b| d.path.len() > b.path.len()) {
                best = Some(d);
            }
        }
        best
    }

    pub fn breadcrumbs(&self) -> Vec<(String, String)> {
        if self.in_virtual() || self.in_trash() || self.dir.is_empty() {
            return vec![(self.places.label(&self.dir), self.dir.clone())];
        }
        let home = &self.places.home;
        let mine = self.dir == *home || self.dir.starts_with(&format!("{home}/"));
        let mut out = vec![if mine {
            (self.places.label(home), home.clone())
        } else {
            (say("Computer"), "/".into())
        }];
        let mut at = if mine { home.clone() } else { String::new() };
        let tail = self.dir[at.len()..].trim_matches('/');
        if !tail.is_empty() {
            for seg in tail.split('/') {
                at = format!("{at}/{seg}");
                out.push((seg.to_string(), at.clone()));
            }
        }
        out
    }

    pub fn status_text(&self) -> String {
        let mut parts = vec![plural_items(self.last_flat.borrow().len())];
        if !self.sel.is_empty() {
            parts.push(plural_selected(self.sel.len()));
        }
        if !self.clip_paths.is_empty() {
            parts.push(if self.clip_mode == "cut" {
                plural_to_move(self.clip_paths.len())
            } else {
                model::plural_copied(self.clip_paths.len())
            });
        }
        if let Some(d) = self.current_drive() && !self.in_virtual() && !self.in_trash() {
            parts.push(fill("%1 free", &[&model::human_size(d.free)]));
        }
        parts.join("  ·  ")
    }

    pub fn navigate(&mut self, raw: &str, keep_hist: bool, tx: &mut Tx) {
        if raw.is_empty() { return; }
        let p = strip_trailing_slash(raw);
        self.drawer_open = false;
        self.path_editing = false;
        if p == self.dir { return; }
        self.set_dir_internal(&p, keep_hist);
        self.update_title(tx);
        tx.scroll_to("files-scroll", 0.0, 0.0);
    }

    fn set_dir_internal(&mut self, p: &str, keep_hist: bool) {
        if !keep_hist {
            if self.hist.len() > self.pos + 1 {
                self.hist.truncate(self.pos + 1);
            }
            self.hist.push(p.to_string());
            if self.hist.len() > 100 {
                self.hist.remove(0);
            }
            self.pos = self.hist.len().saturating_sub(1);
        }
        self.dir = p.to_string();
        self.sel.clear();
        self.focus_path.clear();
        self.anchor_path.clear();
        self.query.clear();
        self.query_edit.text.clear();
        self.find_kind = "";
        self.find_date = "";
        self.deep_entries.clear();
        self.content_entries.clear();
        self.deep_more = false;
        self.searching = 0;
        self.search_seq += 1;
        self.readable = true;
        self.writable_flag = true;
        self.parent_cache.clear();
        if let Some(w) = self.dir_watcher.as_mut() {
            w.set_dir(&self.dir);
        }
        self.reload_listing();
        self.check_access();
    }

    fn update_title(&self, tx: &mut Tx) {
        let lbl = self.places.label(&self.dir);
        let title = if self.picker.active() {
            fill("%1 · %2 · Files", &[&self.picker.heading, &lbl])
        } else {
            fill("%1 · Files", &[&lbl])
        };
        tx.set_title(title);
    }

    pub fn reload_listing(&mut self) {
        if self.in_virtual() || self.in_trash() {
            let d = self.dir.clone();
            let args = if d == self.places.trash {
                vec!["trashinfo".into()] // untranslated
            } else if d == VIRTUAL_RECENT {
                vec!["recent".into(), "300".into()] // untranslated
            } else if d == VIRTUAL_START {
                vec!["recent".into(), "24".into()] // untranslated
            } else {
                let mut a = vec!["stat".into()]; // untranslated
                a.extend(self.prefs.stars.iter().cloned());
                a
            };
            let Some(h) = self.kit.handle.clone() else { return };
            engine::run_nakar_files(args, vec![], None, None, h, None, move |v, s, _| {
                if s.dir != d { return; }
                s.entries = engine::parse_virtual_items(&v, &s.places.home);
                s.apply_pending_select();
                s.request_visible_thumbs();
            });
            return;
        }
        let (list, ok) = engine::read_real_dir(&self.dir, self.show_hidden);
        self.entries = list;
        self.readable = ok;
        self.apply_pending_select();
        self.request_visible_thumbs();
    }

    pub fn refresh_listing(&mut self, _tx: &mut Tx) {
        self.folder_infos.clear();
        self.folder_asked.clear();
        self.parent_cache.clear();
        self.reload_listing();
        self.check_access();
        self.refresh_drives();
    }

    fn apply_pending_select(&mut self) {
        if self.pending_select.is_empty() { return; }
        let found: Vec<String> = self
            .pending_select
            .iter()
            .filter(|p| self.entries.iter().any(|e| e.path == **p))
            .cloned()
            .collect();
        if !found.is_empty() {
            self.focus_path = found[0].clone();
            self.anchor_path = found[0].clone();
            self.sel = found.into_iter().collect();
            self.pending_select.clear();
        }
    }

    fn check_access(&mut self) {
        if self.in_virtual() || self.in_trash() || self.dir.is_empty() {
            return;
        }
        let d = self.dir.clone();
        let Some(h) = self.kit.handle.clone() else { return };
        engine::run_nakar_files(vec!["access".into(), d.clone()], vec![], None, None, h, None, move |v, s, tx| {
            if s.dir != d || v.get("ok").and_then(Value::as_bool) != Some(true) {
                return;
            }
            if v.get("exists").and_then(Value::as_bool) == Some(false) {
                let to = v.get("parent").and_then(Value::as_str).unwrap_or(&s.places.home).to_string();
                let is_media = d.starts_with("/run/media/") || d.starts_with("/media/") || d.starts_with("/mnt/");
                let msg = if is_media {
                    fill("“%1” was disconnected", &[&s.places.label(&d)])
                } else {
                    fill("“%1” no longer exists", &[&s.places.label(&d)])
                };
                s.notice(msg, true);
                s.navigate(&to, false, tx);
                return;
            }
            s.readable = v.get("readable").and_then(Value::as_bool).unwrap_or(true);
            s.writable_flag = v.get("writable").and_then(Value::as_bool).unwrap_or(true);
        });
    }

    pub fn cached_parent_entries(&self, p_dir: &str) -> Vec<FileEntry> {
        if let Some(v) = self.parent_cache.get(p_dir) {
            return v.clone();
        }
        let (mut list, _) = engine::read_real_dir(p_dir, self.show_hidden);
        let dirs_first = |a: &FileEntry, b: &FileEntry| b.is_dir.cmp(&a.is_dir).then_with(|| blood::files_natural_cmp(&a.name, &b.name));
        list.sort_by(dirs_first);
        list
    }

    pub fn all_dir_paths(&self) -> HashSet<String> {
        self.entries.iter().map(|e| e.path.clone()).collect()
    }

    pub fn build_groups(&self, view_mode: &str) -> Vec<ListingGroup> {
        let q = self.query.trim();
        let (day_start, _) = model::day_and_year_bounds_ms();
        let date_min = match self.find_date {
            "today" => day_start,
            "week" => day_start - 6 * 86_400_000,
            "month" => day_start - 29 * 86_400_000,
            "year" => model::day_and_year_bounds_ms().1,
            _ => 0,
        };
        let keeps = |e: &FileEntry| -> bool {
            if !self.find_kind.is_empty() && e.cat != self.find_kind { return false; }
            if date_min > 0 && e.mtime > 0 && e.mtime < date_min { return false; }
            self.picker.shows(e)
        };
        let mut all: Vec<FileEntry> = self
            .entries
            .iter()
            .filter(|e| (q.is_empty() || blood::files_search_match(q, &e.name)) && keeps(e))
            .cloned()
            .collect();

        let sort = self.effective_sort();
        let by = if self.in_virtual() && self.dir != VIRTUAL_STARRED {
            "used"
        } else {
            sort.trim_end_matches("-desc")
        };
        let down = by == "used" || sort.ends_with("-desc");
        let rows = view_mode != "cards";
        let flow = !self.prefs.grouped;

        let mut out = Vec::new();
        if by == "date" || by == "used" {
            sort_entries(&mut all, by, down);
            if rows || self.in_start() {
                if !all.is_empty() {
                    out.push(ListingGroup {
                        title: if self.in_start() { say("RECENTLY OPENED") } else { String::new() },
                        sub: false,
                        more: false,
                        items: all.clone(),
                    });
                }
            } else {
                for e in &all {
                    let band = format_date_band(if by == "used" { e.used } else { e.mtime });
                    if out.last().is_none_or(|g: &ListingGroup| g.title != band) {
                        out.push(ListingGroup { title: band, sub: false, more: false, items: Vec::new() });
                    }
                    out.last_mut().unwrap().items.push(e.clone());
                }
            }
        } else if rows || flow {
            let mut dirs: Vec<FileEntry> = all.iter().filter(|e| e.is_dir).cloned().collect();
            let mut files: Vec<FileEntry> = all.iter().filter(|e| !e.is_dir).cloned().collect();
            sort_entries(&mut dirs, by, down);
            sort_entries(&mut files, by, down);
            dirs.extend(files);
            if !dirs.is_empty() {
                out.push(ListingGroup { title: String::new(), sub: false, more: false, items: dirs });
            }
        } else {
            for &k in KIND_KEYS {
                let mut part: Vec<FileEntry> = all.iter().filter(|e| e.cat == k).cloned().collect();
                sort_entries(&mut part, by, down);
                if !part.is_empty() {
                    out.push(ListingGroup { title: kind_title(k), sub: false, more: false, items: part });
                }
            }
        }

        if !q.is_empty() {
            let mut seen: HashSet<String> = all.iter().map(|e| e.path.clone()).collect();
            let deep: Vec<FileEntry> = self
                .deep_entries
                .iter()
                .filter(|e| !seen.contains(&e.path) && keeps(e))
                .cloned()
                .collect();
            for e in &deep { seen.insert(e.path.clone()); }
            if !deep.is_empty() {
                out.push(ListingGroup { title: say("IN SUBFOLDERS"), sub: true, more: self.deep_more, items: deep });
            }
            let inside: Vec<FileEntry> = self
                .content_entries
                .iter()
                .filter(|e| !seen.contains(&e.path) && keeps(e))
                .cloned()
                .collect();
            if !inside.is_empty() {
                out.push(ListingGroup { title: say("IN CONTENTS"), sub: true, more: false, items: inside });
            }
        }
        out
    }

    pub fn entry_thumb(&self, e: &FileEntry, w: f32, h: f32) -> Option<Pixels> {
        if e.is_dir || e.broken { return None; }
        if let Some(tp) = self.thumb_paths.get(&e.path) && !tp.is_empty() {
            return self.kit.pictures.file(tp, w, h);
        }
        if e.cat == "image" && e.size <= 3 * 1024 * 1024 {
            return self.kit.pictures.file(&e.path, w, h);
        }
        None
    }

    fn request_visible_thumbs(&mut self) {
        let want: Vec<String> = {
            let mut out = Vec::new();
            for e in &self.entries {
                if out.len() >= 60 { break; }
                if e.wants_thumb() && self.thumb_asked.get(&e.path) != Some(&e.mtime) {
                    self.thumb_asked.insert(e.path.clone(), e.mtime);
                    out.push(e.path.clone());
                }
            }
            out
        };
        if want.is_empty() { return; }
        let mut args = vec!["thumbs".into()]; // untranslated
        args.extend(want);
        let Some(h) = self.kit.handle.clone() else { return };
        let prog_h = h.clone();
        let on_prog: Arc<dyn Fn(Value, &mut App) + Send + Sync> = Arc::new(move |v, s| {
            if let (Some(src), Some(tp)) = (
                v.get("thumb").and_then(Value::as_str),
                v.get("file").and_then(Value::as_str),
            ) {
                s.thumb_paths.insert(src.to_string(), tp.to_string());
            }
        });
        let _ = prog_h;
        engine::run_nakar_files(args, vec![], None, None, h, Some(on_prog), move |v, s, _| {
            if let Some(arr) = v.get("files").and_then(Value::as_array) {
                for pair in arr {
                    if let Some(ps) = pair.as_array()
                        && let (Some(src), Some(tp)) = (ps.first().and_then(Value::as_str), ps.get(1).and_then(Value::as_str))
                    {
                        s.thumb_paths.insert(src.to_string(), tp.to_string());
                    }
                }
            }
        });
    }

    fn measure_selected_folder(&mut self) {
        if self.sel.len() != 1 { return; }
        let p = self.sel.iter().next().unwrap().clone();
        if !self.entries.iter().any(|e| e.path == p && e.is_dir) || self.folder_asked.contains(&p) {
            return;
        }
        self.measure_folder(&p);
    }

    fn measure_folder(&mut self, path: &str) {
        if !self.folder_asked.insert(path.to_string()) { return; }
        let p = path.to_string();
        let Some(h) = self.kit.handle.clone() else { return };
        engine::run_nakar_files(vec!["info".into(), p.clone()], vec![], None, None, h, None, move |v, s, _| {
            s.folder_infos.insert(p, engine::parse_info_size(&v));
        });
    }

    pub fn refresh_drives(&mut self) {
        let Some(h) = self.kit.handle.clone() else { return };
        engine::run_nakar_files(vec!["drives".into()], vec![], None, None, h, None, |v, s, _| {
            if v.get("ok").and_then(Value::as_bool) == Some(true) {
                s.drives = engine::parse_drives(&v);
            }
        });
    }

    pub fn load_templates(&mut self) {
        let Some(h) = self.kit.handle.clone() else { return };
        engine::run_nakar_files(vec!["templates".into()], vec![], None, None, h, None, |v, s, _| {
            s.templates_dir = v.get("dir").and_then(Value::as_str).unwrap_or("").to_string();
            s.templates = v
                .get("items")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter_map(|x| {
                            Some((
                                x.get("label").and_then(Value::as_str)?.to_string(),
                                x.get("path").and_then(Value::as_str)?.to_string(),
                            ))
                        })
                        .collect()
                })
                .unwrap_or_default();
        });
    }

    pub fn on_fs_event(&mut self, hit_dir: bool, hit_trash: bool, hit_marks: bool, hit_clip: bool, hit_recent: bool, _tx: &mut Tx) {
        if hit_marks {
            self.places.reload_bookmarks();
        }
        if hit_clip {
            let (m, p) = load_clipboard_file();
            self.clip_mode = m;
            self.clip_paths = p;
        }
        if hit_dir && !self.in_virtual() && !self.in_trash() {
            self.parent_cache.clear();
            self.reload_listing();
        }
        if hit_trash && self.in_trash() {
            self.reload_listing();
        }
        if hit_recent && (self.dir == VIRTUAL_RECENT || self.in_start()) {
            self.reload_listing();
        }
    }

    pub fn writing_progress(&self, path: &str) -> Option<f32> {
        for tr in &self.transfers {
            if tr.d == path {
                return Some(if tr.dt > 0.0 { (tr.dp / tr.dt).clamp(0.0, 1.0) as f32 } else { 0.0 });
            }
        }
        None
    }

    pub fn patch_transfer(&mut self, key: u64, v: &Value) {
        if let Some(tr) = self.transfers.iter_mut().find(|x| x.key == key) {
            if let Some(p) = v.get("p").and_then(Value::as_f64) { tr.p = p; }
            if let Some(t) = v.get("t").and_then(Value::as_f64) { tr.t = t; }
            if let Some(n) = v.get("n").and_then(Value::as_u64) { tr.n = n; }
            if let Some(of) = v.get("of").and_then(Value::as_u64) { tr.of = of; }
            if let Some(f) = v.get("f").and_then(Value::as_str) { tr.f = f.to_string(); }
            if let Some(d) = v.get("d").and_then(Value::as_str) { tr.d = d.to_string(); }
            if let Some(dp) = v.get("dp").and_then(Value::as_f64) { tr.dp = dp; }
            if let Some(dt) = v.get("dt").and_then(Value::as_f64) { tr.dt = dt; }
            if let Some(r) = v.get("r").and_then(Value::as_bool) { tr.replacing = r; }
        }
    }

    pub fn cancel_transfer(&mut self, key: u64) {
        if let Some(tr) = self.transfers.iter_mut().find(|x| x.key == key) {
            tr.cancelling = true;
        }
        if let Some(slot) = self.transfer_pids.get(&key)
            && let Some(pid) = *slot.lock().unwrap()
        {
            engine::kill_pid(pid);
        }
    }

    // ── Tabs ──
    fn save_current_tab(&mut self) {
        if let Some(t) = self.tabs.get_mut(self.cur_tab) {
            t.dir = self.dir.clone();
            t.hist = self.hist.clone();
            t.pos = self.pos;
            t.sel = self.sel.iter().cloned().collect();
            t.focus = self.focus_path.clone();
            t.query = self.query.clone();
        }
    }

    pub fn new_tab(&mut self, dir: &str, tx: &mut Tx) {
        self.save_current_tab();
        let tab = TabState::new(dir.to_string());
        self.tabs.push(tab);
        let idx = self.tabs.len() - 1;
        self.select_tab(idx, tx);
    }

    pub fn select_tab(&mut self, idx: usize, tx: &mut Tx) {
        if idx >= self.tabs.len() { return; }
        self.save_current_tab();
        self.cur_tab = idx;
        self.close_quick();
        let t = self.tabs[idx].clone();
        self.hist = t.hist;
        self.pos = t.pos;
        self.set_dir_internal(&t.dir, true);
        self.query = t.query.clone();
        self.query_edit.text = t.query;
        self.pending_select = t.sel;
        self.focus_path = t.focus;
        self.update_title(tx);
    }

    pub fn step_tab(&mut self, delta: i32, tx: &mut Tx) {
        if self.tabs.len() < 2 { return; }
        let idx = (self.cur_tab as i32 + delta).rem_euclid(self.tabs.len() as i32) as usize;
        self.select_tab(idx, tx);
    }

    pub fn close_tab(&mut self, idx: usize, tx: &mut Tx) {
        if self.tabs.len() <= 1 {
            tx.quit();
            return;
        }
        self.save_current_tab();
        let removed = self.tabs.remove(idx);
        self.closed_tabs.push(removed);
        if self.closed_tabs.len() > 20 {
            self.closed_tabs.remove(0);
        }
        let next = if idx == self.cur_tab {
            idx.min(self.tabs.len() - 1)
        } else if idx < self.cur_tab {
            self.cur_tab - 1
        } else {
            self.cur_tab
        };
        self.cur_tab = next;
        let t = self.tabs[next].clone();
        self.hist = t.hist;
        self.pos = t.pos;
        self.set_dir_internal(&t.dir, true);
        self.update_title(tx);
    }

    pub fn reopen_tab(&mut self, tx: &mut Tx) {
        let Some(t) = self.closed_tabs.pop() else {
            self.notice(say("No closed tabs to reopen"), false);
            return;
        };
        self.save_current_tab();
        self.tabs.push(t);
        let idx = self.tabs.len() - 1;
        self.select_tab(idx, tx);
    }

    // ── Entry interaction ──
    pub fn on_entry_click(&mut self, e: &FileEntry, ctrl: bool, shift: bool, tx: &mut Tx) {
        let now = Instant::now();
        let is_double = self
            .last_click
            .as_ref()
            .is_some_and(|(p, t)| p == &e.path && now.duration_since(*t) < Duration::from_millis(380));
        self.last_click = Some((e.path.clone(), now));

        if is_double {
            self.open_entry(e, tx);
            return;
        }
        if ctrl {
            if self.sel.contains(&e.path) {
                self.sel.remove(&e.path);
            } else {
                self.sel.insert(e.path.clone());
                self.focus_path = e.path.clone();
                self.anchor_path = e.path.clone();
            }
        } else if shift && !self.anchor_path.is_empty() {
            let flat = self.last_flat.borrow();
            if let (Some(a), Some(b)) = (
                flat.iter().position(|x| x.path == self.anchor_path),
                flat.iter().position(|x| x.path == e.path),
            ) {
                let (lo, hi) = (a.min(b), a.max(b));
                self.sel = flat[lo..=hi].iter().map(|x| x.path.clone()).collect();
                self.focus_path = e.path.clone();
            }
        } else if self.effective_view_mode(self.last_w.get()) == "columns" && e.is_dir {
            self.navigate(&e.path, false, tx);
        } else {
            self.sel.clear();
            self.sel.insert(e.path.clone());
            self.focus_path = e.path.clone();
            self.anchor_path = e.path.clone();
        }
        self.measure_selected_folder();
    }

    pub fn on_entry_right_click(&mut self, e: &FileEntry, x: f32, y: f32) {
        if !self.sel.contains(&e.path) {
            self.sel.clear();
            self.sel.insert(e.path.clone());
            self.anchor_path = e.path.clone();
        }
        self.focus_path = e.path.clone();
        self.open_item_menu(x, y);
    }

    pub fn open_entry(&mut self, e: &FileEntry, tx: &mut Tx) {
        if e.broken {
            self.notice(fill("\"%1\" is a broken link: it points to \"%2\", which does not exist", &[&e.name, &e.target]), true);
            return;
        }
        if self.in_trash() {
            self.notice(say("It's in Trash: restore it to open it"), false);
            return;
        }
        if e.is_dir {
            self.navigate(&e.path, false, tx);
        } else if self.picker.active() {
            if self.picker.mode == "save" {
                self.picker.name = e.name.clone();
                self.pick_name_edit.text = e.name.clone();
            } else {
                self.sel.clear();
                self.sel.insert(e.path.clone());
                self.picker_accept(tx);
            }
        } else {
            self.open_files(vec![e.path.clone()]);
        }
    }

    pub fn open_typed_path(&mut self, raw: &str, tx: &mut Tx) {
        let t = raw.trim();
        if t.is_empty() { return; }
        let cleaned = if t.starts_with("file://") { from_url(t) } else { t.to_string() };
        if is_virtual(&cleaned) || cleaned == self.places.trash {
            self.navigate(&cleaned, false, tx);
            return;
        }
        let base = if self.in_virtual() || self.dir.is_empty() { self.places.home.clone() } else { self.dir.clone() };
        let Some(h) = self.kit.handle.clone() else { return };
        engine::run_nakar_files(vec!["isdir".into(), cleaned, base], vec![], None, None, h, None, |v, s, tx| {
            if v.get("ok").and_then(Value::as_bool) == Some(true) {
                if let Some(p) = v.get("path").and_then(Value::as_str) {
                    s.navigate(p, false, tx);
                }
            } else if v.get("file").and_then(Value::as_bool) == Some(true) {
                if let Some(p) = v.get("path").and_then(Value::as_str) {
                    let par = parent_dir(p);
                    if par == s.dir {
                        s.sel.clear();
                        s.sel.insert(p.to_string());
                        s.focus_path = p.to_string();
                    } else {
                        s.pending_select = vec![p.to_string()];
                        s.navigate(&par, false, tx);
                    }
                }
            } else if let Some(msg) = v.get("msg").and_then(Value::as_str) {
                s.notice(msg.to_string(), true);
            }
        });
    }

    pub fn picker_accept(&mut self, tx: &mut Tx) {
        let mode = self.picker.mode.clone();
        if mode == "folder" {
            let chosen = self.sel.iter().next().filter(|p| self.entries.iter().any(|e| &e.path == *p && e.is_dir)).cloned().unwrap_or_else(|| self.dir.clone());
            self.picker.write_result(&[chosen]);
            tx.quit();
            return;
        }
        if mode == "open" {
            let chosen: Vec<String> = self
                .last_flat
                .borrow()
                .iter()
                .filter(|e| self.sel.contains(&e.path) && !e.is_dir && !e.broken)
                .map(|e| e.path.clone())
                .collect();
            if !chosen.is_empty() {
                let out = if self.picker.many { chosen } else { vec![chosen[0].clone()] };
                self.picker.write_result(&out);
                tx.quit();
                return;
            }
            if let Some(p) = self.sel.iter().next().cloned()
                && self.entries.iter().any(|e| e.path == p && e.is_dir)
            {
                self.navigate(&p, false, tx);
                return;
            }
            self.notice(say("Choose a file"), true);
            return;
        }
        let n = self.pick_name_edit.text.trim().to_string();
        if n.is_empty() {
            tx.focus("pick-name", false);
            self.notice(say("Enter a name"), true);
            return;
        }
        let base = self.dir.clone();
        let replacing = self.picker.replacing.clone();
        let Some(h) = self.kit.handle.clone() else { return };
        engine::run_nakar_files(vec!["isdir".into(), n.clone(), base.clone()], vec![], None, None, h, None, move |v, s, tx| {
            if v.get("ok").and_then(Value::as_bool) == Some(true) {
                if let Some(p) = v.get("path").and_then(Value::as_str) {
                    s.navigate(p, false, tx);
                    s.pick_name_edit.text.clear();
                    s.picker.name.clear();
                    tx.focus("pick-name", false);
                }
                return;
            }
            let rpath = v.get("path").and_then(Value::as_str).map_or_else(|| format!("{base}/{n}"), str::to_string);
            if v.get("file").and_then(Value::as_bool) == Some(true) && replacing != rpath {
                s.picker.replacing = rpath.clone();
                s.notice(fill("\"%1\" already exists. Click again to replace it", &[&base_name(&rpath)]), true);
                return;
            }
            s.picker.write_result(&[rpath]);
            tx.quit();
        });
    }

    // ── Search ──
    fn schedule_search(&mut self) {
        self.query_gen += 1;
        let epoch = self.query_gen;
        let Some(h) = self.kit.handle.clone() else { return };
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(60));
            h.update(move |s, _| {
                if s.query_gen == epoch {
                    let next = s.query_edit.text.clone();
                    if s.query != next {
                        s.query = next;
                        s.trigger_deep_search();
                    }
                }
            });
        });
    }

    fn trigger_deep_search(&mut self) {
        self.search_seq += 1;
        self.deep_entries.clear();
        self.content_entries.clear();
        self.deep_more = false;
        let q = self.query.trim().to_string();
        if q.is_empty() {
            self.find_kind = "";
            self.find_date = "";
            self.searching = 0;
            return;
        }
        if q.chars().count() < 2 || self.in_virtual() || self.in_trash() {
            self.searching = 0;
            return;
        }
        let seq = self.search_seq;
        let d = self.dir.clone();
        let hidden = if self.show_hidden { "1" } else { "0" };
        self.searching = 2;
        if let Some(h) = self.kit.handle.clone() {
            let d2 = d.clone();
            let q2 = q.clone();
            engine::run_nakar_files(
                vec!["find".into(), d.clone(), q.clone(), hidden.into()],
                vec![], None, None, h.clone(), None,
                move |v, s, _| {
                    if s.search_seq != seq { return; }
                    s.searching = s.searching.saturating_sub(1);
                    s.deep_more = v.get("more").and_then(Value::as_bool).unwrap_or(false);
                    s.deep_entries = parse_search_items(&v, &s.dir, &s.places.home, true);
                },
            );
            engine::run_nakar_files(
                vec!["content".into(), d2, q2],
                vec![], None, None, h, None,
                move |v, s, _| {
                    if s.search_seq != seq { return; }
                    s.searching = s.searching.saturating_sub(1);
                    s.content_entries = parse_search_items(&v, &s.dir, &s.places.home, false);
                },
            );
        }
    }

    // ── Sort / View / Actions ──
    pub fn sort_by_column(&mut self, k: &str) {
        let cur = self.effective_sort();
        let by = cur.trim_end_matches("-desc");
        let next = if by == k {
            if cur.ends_with("-desc") { k.to_string() } else { format!("{k}-desc") }
        } else if k == "date" || k == "size" {
            format!("{k}-desc")
        } else {
            k.to_string()
        };
        self.prefs.folder_set(&self.dir, "sort", &next);
        self.prefs.save();
        self.notice(fill("Sort: %1", &[&sort_label(&next)]), false);
    }

    pub fn set_view_mode(&mut self, v: &str) {
        self.prefs.folder_set(&self.dir, "view", v);
        self.prefs.save();
        let lbl = match v {
            "list" => say("List view"),
            "columns" => say("Column view"),
            _ => say("Icon view"),
        };
        self.notice(lbl, false);
    }

    pub fn cycle_view_mode(&mut self) {
        let cur = self.effective_view_mode(self.last_w.get());
        let next = match cur {
            "cards" => "list",
            "list" => "columns",
            _ => "cards",
        };
        self.set_view_mode(next);
    }

    pub fn set_zoom(&mut self, z: f64) {
        self.prefs.zoom = (z.clamp(0.7, 1.8) * 10.0).round() / 10.0;
        self.prefs.save();
    }

    pub fn toggle_hidden(&mut self) {
        self.show_hidden = !self.show_hidden;
        self.reload_listing();
        if !self.query.trim().is_empty() {
            self.trigger_deep_search();
        }
        let msg = say(if self.show_hidden { "Hidden files shown" } else { "Hidden files hidden" });
        self.notice(msg, false);
    }

    pub fn use_everywhere(&mut self) {
        let s = self.effective_sort();
        let v = self.effective_view_mode(self.last_w.get()).to_string();
        self.prefs.folders.clear();
        self.prefs.sort = s.clone();
        self.prefs.view = v;
        if self.dir == self.places.downloads {
            self.prefs.folder_set(&self.dir, "sort", &s);
        }
        self.prefs.save();
        self.notice(say("All folders will use this view"), false);
    }

    pub fn toggle_nav(&mut self) {
        if self.last_w.get() < 900.0 {
            self.drawer_open = !self.drawer_open;
        } else {
            self.prefs.nav = !self.prefs.nav;
            self.prefs.save();
        }
    }

    pub fn run_action(&mut self, order: &str, tx: &mut Tx) {
        let (name, arg) = match order.split_once(':') {
            Some((n, a)) => (n, a),
            None => (order, ""),
        };
        let sel_paths: Vec<String> = self.last_flat.borrow().iter().filter(|e| self.sel.contains(&e.path)).map(|e| e.path.clone()).collect();
        let sel_entries: Vec<FileEntry> = self.last_flat.borrow().iter().filter(|e| self.sel.contains(&e.path)).cloned().collect();
        match name {
            "go" => self.navigate(arg, false, tx),
            "tab" => self.new_tab(arg, tx),
            "window" => engine::spawn_detached(&["app".into(), "files".into(), arg.into()]),
            "back" => if self.pos > 0 { self.pos -= 1; let p = self.hist[self.pos].clone(); self.navigate(&p, true, tx); },
            "forward" => if self.pos + 1 < self.hist.len() { self.pos += 1; let p = self.hist[self.pos].clone(); self.navigate(&p, true, tx); },
            "up" => if self.can_up() { self.pending_select = vec![self.dir.clone()]; let par = parent_dir(&self.dir); self.navigate(&par, false, tx); },
            "newTab" => { let d = self.dir.clone(); self.new_tab(&d, tx); }
            "reopen" => self.reopen_tab(tx),
            "newWindow" => engine::spawn_detached(&["app".into(), "files".into(), self.dir.clone()]),
            "openParent" => if let Some(p) = sel_paths.first() { self.open_typed_path(p, tx); },
            "open" => self.open_chosen(tx),
            "openWith" => self.open_apps_menu("with"),
            "chooseDefault" => self.open_apps_menu("default"),
            "with" => if !sel_paths.is_empty() {
                for p in &sel_paths { engine::spawn_detached(&["recent".into(), "add".into(), p.clone(), "files".into()]); }
                let mut a = vec!["openwith".into(), arg.into()];
                a.extend(sel_paths);
                self.run_simple_files(a);
            },
            "default" => if let Some(p) = sel_paths.first().cloned() {
                let id = arg.to_string();
                let Some(h) = self.kit.handle.clone() else { return };
                engine::run_nakar_files(vec!["defaultapp".into(), id.clone(), p.clone()], vec![], None, None, h, None, move |v, s, _| {
                    let ok = v.get("ok").and_then(Value::as_bool) == Some(true);
                    if let Some(m) = v.get("msg").and_then(Value::as_str) && !m.is_empty() { s.notice(m.to_string(), !ok); }
                    if ok { s.run_simple_files(vec!["openwith".into(), id, p]); }
                });
            },
            "openTab" => {
                let dirs: Vec<String> = sel_entries.iter().filter(|e| e.is_dir).map(|e| e.path.clone()).collect();
                for d in dirs { self.new_tab(&d, tx); }
            }
            "openWindow" => if let Some(p) = sel_paths.first() { engine::spawn_detached(&["app".into(), "files".into(), p.clone()]); },
            "copy" => self.hold_clipboard("copy"),
            "cut" => self.hold_clipboard("cut"),
            "paste" => self.paste_into(if arg.is_empty() { self.dir.clone() } else { arg.to_string() }),
            "duplicate" => if !sel_paths.is_empty() && !self.in_trash() {
                let mut a = vec!["duplicate".into()];
                a.extend(sel_paths);
                self.run_make(say("duplicate"), a);
            },
            "rename" => self.start_rename(tx),
            "trash" => if !sel_paths.is_empty() { self.trash_paths(sel_paths, None); },
            "compress" => if !sel_paths.is_empty() && !self.in_trash() {
                let dest = if self.in_virtual() { parent_dir(&sel_paths[0]) } else { self.dir.clone() };
                let mut a = vec!["compress".into(), dest];
                a.extend(sel_paths);
                self.run_make(say("compress"), a);
            },
            "pack" => if !sel_paths.is_empty() {
                let mut a = vec!["app".into(), "packages".into(), "--with".into()];
                a.extend(sel_paths);
                engine::spawn_detached(&a);
            },
            "gather" => if self.writable() && !sel_paths.is_empty() {
                self.prompt = Some(PromptDialog {
                    title: say("FOLDER FROM SELECTION"),
                    confirm_label: say("CREATE"),
                    edit: TextEdit::new(&say("New folder")),
                    secret: false,
                    kind: PromptKind::Gather(sel_paths),
                });
                tx.focus("prompt-edit", false);
            },
            "extract" => if let Some(p) = sel_paths.first() {
                self.run_extract(p.clone(), arg.to_string(), String::new());
            },
            "shrink" => if !sel_paths.is_empty() {
                let mut a = vec!["shrink".into()];
                a.extend(sel_paths);
                self.run_make(say("shrink"), a);
            },
            "star" => {
                if !sel_paths.is_empty() {
                    let on = !sel_paths.iter().all(|p| self.prefs.is_starred(p));
                    self.prefs.set_starred(&sel_paths, on);
                    self.prefs.save();
                    if self.dir == VIRTUAL_STARRED { self.reload_listing(); }
                    self.notice(if on { plural_starred(sel_paths.len()) } else { plural_unstarred(sel_paths.len()) }, false);
                }
            }
            "copyPath" => if !sel_paths.is_empty() {
                engine::copy_text_to_clipboard(sel_paths.join("\n"));
                self.notice(say(if sel_paths.len() > 1 { "Paths copied" } else { "Path copied" }), false);
            },
            "copyDir" => {
                engine::copy_text_to_clipboard(self.dir.clone());
                self.notice(say("Folder path copied"), false);
            }
            "props" => {
                if sel_entries.len() > 1 {
                    self.notice(say("Select a single item to view its properties"), false);
                } else if let Some(e) = sel_entries.first().cloned() {
                    self.open_props(e);
                } else if !self.in_virtual() {
                    let e = FileEntry::make(self.places.label(&self.dir), self.dir.clone(), true, 0, 0);
                    self.open_props(e);
                }
            }
            "folderProps" => {
                let e = FileEntry::make(self.places.label(&self.dir), self.dir.clone(), true, 0, 0);
                self.open_props(e);
            }
            "wallpaper" => if let Some(p) = sel_paths.first() {
                engine::spawn_detached(&["background".into(), p.clone()]);
                self.notice(say("Wallpaper set"), false);
            },
            "draw" => if let Some(p) = sel_paths.first().cloned() && let Some(h) = self.kit.handle.clone() {
                engine::spawn_photo_edit(p, h);
            },
            "all" => {
                let flat = self.last_flat.borrow();
                self.sel = flat.iter().map(|e| e.path.clone()).collect();
            }
            "invert" => {
                let flat = self.last_flat.borrow();
                let mut next = HashSet::new();
                for e in flat.iter() {
                    if !self.sel.contains(&e.path) { next.insert(e.path.clone()); }
                }
                self.sel = next;
            }
            "restore" => if !sel_paths.is_empty() {
                let mut a = vec!["restore".into()];
                a.extend(sel_paths);
                self.run_make(say("restore"), a);
            },
            "deltrash" => if !sel_paths.is_empty() {
                let body = if sel_paths.len() == 1 {
                    fill("\"%1\" cannot be recovered.", &[&base_name(&sel_paths[0])])
                } else {
                    fill("%1 items cannot be recovered.", &[&sel_paths.len().to_string()])
                };
                self.confirm = Some(ConfirmDialog {
                    title: say("DELETE PERMANENTLY"),
                    body,
                    confirm_label: say("DELETE"),
                    danger: true,
                    kind: ConfirmKind::DeleteForever(sel_paths),
                });
            },
            "empty" => {
                self.confirm = Some(ConfirmDialog {
                    title: say("EMPTY TRASH"),
                    body: say("Everything in Trash will be permanently deleted."),
                    confirm_label: say("EMPTY"),
                    danger: true,
                    kind: ConfirmKind::EmptyTrash,
                });
            }
            "mkdir" => self.open_mkdir_prompt(tx),
            "touch" => if self.writable() {
                self.prompt = Some(PromptDialog {
                    title: say("NEW FILE"),
                    confirm_label: say("CREATE"),
                    edit: TextEdit::new(&say("New document.txt")),
                    secret: false,
                    kind: PromptKind::Touch,
                });
                tx.focus("prompt-edit", false);
            },
            "template" => if self.writable() {
                let def = self.templates.iter().find(|(_, p)| p == arg).map(|(l, _)| l.clone()).unwrap_or_default();
                self.prompt = Some(PromptDialog {
                    title: say("NEW DOCUMENT"),
                    confirm_label: say("CREATE"),
                    edit: TextEdit::new(&def),
                    secret: false,
                    kind: PromptKind::Template(arg.to_string()),
                });
                tx.focus("prompt-edit", false);
            },
            "refresh" => { self.refresh_listing(tx); self.notice(say("Updated"), false); }
            "hidden" => self.toggle_hidden(),
            "view" => if arg.is_empty() { self.cycle_view_mode(); } else { self.set_view_mode(arg); },
            "grouped" => { self.prefs.grouped = !self.prefs.grouped; self.prefs.save(); }
            "details" => { self.prefs.details = !self.prefs.details; self.prefs.save(); }
            "sort" => {
                self.prefs.folder_set(&self.dir, "sort", arg);
                self.prefs.save();
                self.notice(fill("Sort: %1", &[&sort_label(arg)]), false);
            }
            "everywhere" => self.use_everywhere(),
            "space" => {
                let p = if !arg.is_empty() {
                    arg.to_string()
                } else if self.in_virtual() || self.in_trash() {
                    self.places.home.clone()
                } else {
                    self.dir.clone()
                };
                self.open_space(p);
            }
            "terminal" => {
                let p = if !arg.is_empty() {
                    arg.to_string()
                } else if self.in_virtual() || self.in_trash() {
                    self.places.home.clone()
                } else {
                    self.dir.clone()
                };
                engine::spawn_detached(&["terminal".into(), p]);
            }
            "fav" => self.bookmark_op("add", arg),
            "unfav" => self.bookmark_op("remove", arg),
            "favHere" => {
                let d = self.dir.clone();
                if self.places.is_fav(&d) { self.bookmark_op("remove", &d); }
                else if self.can_fav() { self.bookmark_op("add", &d); }
                else { self.notice(say("Already pinned in the sidebar"), false); }
            }
            "findKind" => {
                self.find_kind = KIND_KEYS.iter().copied().find(|k| *k == arg).unwrap_or("");
            }
            "findDate" => {
                self.find_date = match arg { "today" => "today", "week" => "week", "month" => "month", "year" => "year", _ => "" };
            }
            "pickFilter" => if let Ok(i) = arg.parse::<usize>() && i < self.picker.filters.len() {
                self.picker.filter = i;
            },
            "mount" => self.mount_drive(arg),
            "eject" => self.ask_eject(arg),
            "undo" => self.undo_back(),
            "redo" => self.undo_forward(),
            _ => {}
        }
    }

    pub fn open_mkdir_prompt(&mut self, tx: &mut Tx) {
        if !self.writable() {
            self.notice(say("Cannot create items here"), true);
            return;
        }
        self.prompt = Some(PromptDialog {
            title: say("NEW FOLDER"),
            confirm_label: say("CREATE"),
            edit: TextEdit::new(&say("New folder")),
            secret: false,
            kind: PromptKind::Mkdir,
        });
        tx.focus("prompt-edit", false);
    }

    fn open_chosen(&mut self, tx: &mut Tx) {
        let sel_entries: Vec<FileEntry> = self.last_flat.borrow().iter().filter(|e| self.sel.contains(&e.path)).cloned().collect();
        if self.picker.active() {
            if sel_entries.len() == 1 && sel_entries[0].is_dir {
                self.navigate(&sel_entries[0].path, false, tx);
            } else {
                self.picker_accept(tx);
            }
            return;
        }
        if self.in_trash() {
            self.notice(say("It's in Trash: restore it to open it"), false);
            return;
        }
        if sel_entries.len() == 1 {
            self.open_entry(&sel_entries[0], tx);
            return;
        }
        for e in sel_entries.iter().filter(|x| x.is_dir) {
            self.new_tab(&e.path, tx);
        }
        let files: Vec<String> = sel_entries.iter().filter(|x| !x.is_dir && !x.broken).map(|x| x.path.clone()).collect();
        if !files.is_empty() {
            self.open_files(files);
        }
    }

    fn open_files(&mut self, paths: Vec<String>) {
        if paths.is_empty() { return; }
        let mut args = vec!["open".into()]; // untranslated
        args.extend(paths.clone());
        let Some(h) = self.kit.handle.clone() else { return };
        engine::run_nakar_files(args, vec![], None, None, h, None, move |v, s, _| {
            if v.get("ok").and_then(Value::as_bool) == Some(true) { return; }
            let p = v.get("path").and_then(Value::as_str).unwrap_or(&paths[0]).to_string();
            if v.get("noexec").and_then(Value::as_bool) == Some(true) {
                let p_ask = p.clone();
                let Some(h2) = s.kit.handle.clone() else { return };
                engine::run_nakar_files(vec!["props".into(), p], vec![], None, None, h2, None, move |q, s2, _| {
                    let mode = q.get("mode").and_then(Value::as_u64).unwrap_or(0o644) as u32;
                    s2.confirm = Some(ConfirmDialog {
                        title: say("RUN THIS PROGRAM?"),
                        body: fill("\"%1\" is a program and does not yet have permission to run. Only allow it if you trust its source.", &[&base_name(&p_ask)]),
                        confirm_label: say("ALLOW AND OPEN"),
                        danger: false,
                        kind: ConfirmKind::ExecProgram(p_ask, mode),
                    });
                });
            } else if let Some(m) = v.get("msg").and_then(Value::as_str) && !m.is_empty() {
                s.notice(m.to_string(), true);
            }
        });
    }

    fn hold_clipboard(&mut self, mode: &str) {
        if self.sel.is_empty() || self.in_trash() { return; }
        let paths: Vec<String> = self.last_flat.borrow().iter().filter(|e| self.sel.contains(&e.path)).map(|e| e.path.clone()).collect();
        self.clip_mode = mode.to_string();
        self.clip_paths = paths.clone();
        engine::write_clipboard_state(mode, &paths);
        self.notice(if mode == "cut" { plural_ready_move(paths.len()) } else { plural_copied_items(paths.len()) }, false);
    }

    pub fn clear_clipboard(&mut self) {
        self.clip_mode.clear();
        self.clip_paths.clear();
        engine::write_clipboard_state("", &[]);
    }

    fn paste_into(&mut self, dest: String) {
        if dest == self.places.trash {
            self.notice(say("Cannot paste in Trash"), true);
            return;
        }
        if is_virtual(&dest) {
            self.notice(say("Cannot paste here: open a folder"), true);
            return;
        }
        let Some(h) = self.kit.handle.clone() else { return };
        let fm = self.clip_mode.clone();
        let fp = self.clip_paths.clone();
        engine::read_system_clipboard(dest, fm, fp, h);
    }

    pub fn on_clipboard_read(&mut self, dest: String, mode: String, paths: Vec<String>, _tx: &mut Tx) {
        let dest = if std::path::Path::new(&dest).is_dir() { dest } else { self.dir.clone() };
        if mode == "image" {
            if let Some(h) = self.kit.handle.clone() {
                engine::paste_image_file(dest, h);
            }
            return;
        }
        if paths.is_empty() {
            self.notice(say("Nothing to paste"), false);
            return;
        }
        let cut = mode == "cut";
        self.start_transfer(if cut { "move" } else { "copy" }, dest, paths, say(if cut { "move" } else { "copy" }), cut);
    }

    pub fn on_image_pasted(&mut self, path: String, tx: &mut Tx) {
        if path.is_empty() {
            self.notice(say("Could not paste image"), true);
            return;
        }
        self.pending_select = vec![path.clone()];
        self.notice(say("Image pasted"), false);
        let verb = say("paste image");
        self.undo.note(verb.clone(), verb, vec![path], vec![], vec![], vec![]);
        self.refresh_listing(tx);
    }

    fn start_transfer(&mut self, kind: &str, dest: String, paths: Vec<String>, verb: String, clear_clip: bool) {
        let Some(h) = self.kit.handle.clone() else { return };
        let mut args = vec!["conflicts".into(), kind.into(), dest.clone()]; // untranslated
        args.extend(paths.clone());
        let k = kind.to_string();
        engine::run_nakar_files(args, vec![], None, None, h, None, move |v, s, tx| {
            let cs = parse_conflicts(&v);
            if cs.is_empty() {
                s.exec_transfer(&k, &dest, paths, &verb, None, clear_clip, tx);
            } else {
                s.conflict = Some(ConflictDialog {
                    kind: k, dest, verb, paths, list: cs, at: 0,
                    policy: HashMap::new(), apply_rest: false, clear_clip,
                });
            }
        });
    }

    pub fn choose_conflict(&mut self, act: &str, tx: &mut Tx) {
        let Some(mut cf) = self.conflict.take() else { return };
        let upto = if cf.apply_rest { cf.list.len() } else { cf.at + 1 };
        for i in cf.at..upto {
            let c = &cf.list[i];
            let chosen = if c.same && act == "replace" { "both" } else { act };
            cf.policy.insert(c.src.clone(), chosen.to_string());
        }
        if upto < cf.list.len() {
            cf.at = upto;
            cf.apply_rest = false;
            self.conflict = Some(cf);
            return;
        }
        let all_skip = cf.paths.iter().all(|p| cf.policy.get(&strip_trailing_slash(p)).is_some_and(|x| x == "skip"));
        if all_skip {
            self.notice(plural_skipped(cf.paths.len()), false);
            return;
        }
        self.exec_transfer(&cf.kind, &cf.dest, cf.paths, &cf.verb, Some(&cf.policy), cf.clear_clip, tx);
    }

    #[allow(clippy::too_many_arguments)]
    fn exec_transfer(&mut self, kind: &str, dest: &str, paths: Vec<String>, verb: &str, policy: Option<&HashMap<String, String>>, clear_clip: bool, _tx: &mut Tx) {
        self.next_transfer_key += 1;
        let tk = self.next_transfer_key;
        let pid_slot = Arc::new(Mutex::new(None));
        self.transfers.push(engine::make_transfer_item(tk, kind, paths.len()));
        self.transfer_pids.insert(tk, pid_slot.clone());
        let mut args = vec![kind.to_string()];
        if let Some(pol) = policy
            && let Ok(s) = serde_json::to_string(pol)
        {
            args.push(format!("--policy={s}")); // untranslated
        }
        args.push(dest.to_string());
        args.extend(paths);
        let dest_c = dest.to_string();
        let verb_c = verb.to_string();
        let Some(h) = self.kit.handle.clone() else { return };
        engine::run_nakar_files(args, vec![], Some(tk), Some(pid_slot), h, None, move |v, s, tx| {
            s.transfers.retain(|x| x.key != tk);
            s.transfer_pids.remove(&tk);
            let ok = v.get("ok").and_then(Value::as_bool) == Some(true);
            let msg = v.get("msg").and_then(Value::as_str).unwrap_or("");
            let line = if ok && dest_c != s.dir {
                format!("{msg}  →  {}", s.places.label(&dest_c))
            } else {
                msg.to_string()
            };
            if !line.is_empty() { s.notice(line, !ok); }
            let made = str_arr(&v, "made");
            let moved = pair_arr(&v, "pairs");
            let trashed = str_arr(&v, "replaced");
            let at = str_arr(&v, "at");
            if dest_c == s.dir {
                let mut come: Vec<String> = made.clone();
                come.extend(moved.iter().map(|p| p.0.clone()));
                if !come.is_empty() && come.len() <= 200 {
                    s.pending_select = come;
                }
            }
            s.undo.count(verb_c, made, moved, trashed, at);
            if clear_clip && ok { s.clear_clipboard(); }
            s.refresh_listing(tx);
        });
    }

    fn run_make(&mut self, verb: String, args: Vec<String>) {
        let Some(h) = self.kit.handle.clone() else { return };
        engine::run_nakar_files(args, vec![], None, None, h, None, move |v, s, tx| {
            let ok = v.get("ok").and_then(Value::as_bool) == Some(true);
            if let Some(m) = v.get("msg").and_then(Value::as_str) && !m.is_empty() {
                s.notice(m.to_string(), !ok);
            }
            let mut made = str_arr(&v, "made");
            if made.is_empty() && ok && let Some(p) = v.get("path").and_then(Value::as_str) {
                made.push(p.to_string());
            }
            if !made.is_empty() {
                s.pending_select = made.clone();
                let lbl = if made.len() == 1 {
                    fill("%1 \"%2\"", &[&verb, &base_name(&made[0])])
                } else {
                    fill("%1 %2", &[&verb, &plural_items(made.len())])
                };
                s.undo.note(verb, lbl, made, vec![], vec![], vec![]);
            }
            s.refresh_listing(tx);
        });
    }

    fn run_extract(&mut self, file: String, how: String, key: String) {
        let env = if key.is_empty() { vec![] } else { vec![("NAKAR_KEY".into(), key.clone())] };
        let Some(h) = self.kit.handle.clone() else { return };
        engine::run_nakar_files(vec!["extract".into(), file.clone(), how.clone()], env, None, None, h, None, move |v, s, tx| {
            if v.get("locked").and_then(Value::as_bool) == Some(true) {
                s.prompt = Some(PromptDialog {
                    title: say(if key.is_empty() { "PASSWORD PROTECTED" } else { "WRONG PASSWORD" }),
                    confirm_label: say("EXTRACT"),
                    edit: TextEdit::new(""),
                    secret: true,
                    kind: PromptKind::ExtractKey(file, how),
                });
                tx.focus("prompt-edit", false);
                return;
            }
            let ok = v.get("ok").and_then(Value::as_bool) == Some(true);
            if let Some(m) = v.get("msg").and_then(Value::as_str) && !m.is_empty() { s.notice(m.to_string(), !ok); }
            let made = str_arr(&v, "made");
            if !made.is_empty() {
                s.pending_select = made.clone();
                s.undo.count(say("extract"), made, vec![], vec![], vec![]);
            }
            s.refresh_listing(tx);
        });
    }

    fn run_simple_files(&mut self, args: Vec<String>) {
        let Some(h) = self.kit.handle.clone() else { return };
        engine::run_nakar_files(args, vec![], None, None, h, None, |v, s, tx| {
            let ok = v.get("ok").and_then(Value::as_bool) == Some(true);
            if let Some(m) = v.get("msg").and_then(Value::as_str) && !m.is_empty() { s.notice(m.to_string(), !ok); }
            s.refresh_listing(tx);
        });
    }

    fn bookmark_op(&mut self, op: &str, path: &str) {
        let Some(h) = self.kit.handle.clone() else { return };
        engine::run_nakar_files(vec!["bookmark".into(), op.into(), path.into()], vec![], None, None, h, None, |v, s, _| {
            let ok = v.get("ok").and_then(Value::as_bool) == Some(true);
            s.places.reload_bookmarks();
            if let Some(m) = v.get("msg").and_then(Value::as_str) && !m.is_empty() { s.notice(m.to_string(), !ok); }
        });
    }

    fn start_rename(&mut self, tx: &mut Tx) {
        if self.in_trash() { return; }
        let entries: Vec<FileEntry> = self.last_flat.borrow().iter().filter(|e| self.sel.contains(&e.path)).cloned().collect();
        if entries.is_empty() { return; }
        if entries.len() > 1 {
            self.batch = Some(BatchDialog::open(entries));
            tx.focus("br-base", false);
        } else {
            let e = &entries[0];
            self.prompt = Some(PromptDialog {
                title: say("RENAME"),
                confirm_label: say("CHANGE"),
                edit: TextEdit::new(&e.name),
                secret: false,
                kind: PromptKind::Rename(e.path.clone(), e.name.clone()),
            });
            tx.focus("prompt-edit", false);
        }
    }

    pub fn submit_prompt(&mut self, tx: &mut Tx) {
        let Some(pr) = self.prompt.take() else { return };
        let val = pr.edit.text.trim().to_string();
        if val.is_empty() { return; }
        match pr.kind {
            PromptKind::Mkdir => self.run_make(say("create"), vec!["mkdir".into(), self.dir.clone(), val]),
            PromptKind::Touch => self.run_make(say("create"), vec!["touch".into(), self.dir.clone(), val]),
            PromptKind::Template(tpl) => self.run_make(say("create"), vec!["fromtemplate".into(), self.dir.clone(), tpl, val]),
            PromptKind::Gather(paths) => {
                let Some(h) = self.kit.handle.clone() else { return };
                let dir = self.dir.clone();
                engine::run_nakar_files(vec!["mkdir".into(), dir, val], vec![], None, None, h, None, move |v, s, _| {
                    if v.get("ok").and_then(Value::as_bool) != Some(true) {
                        if let Some(m) = v.get("msg").and_then(Value::as_str) { s.notice(m.to_string(), true); }
                        return;
                    }
                    if let Some(np) = v.get("path").and_then(Value::as_str) {
                        let lbl = fill("create \"%1\"", &[&base_name(np)]);
                        s.undo.note(say("create"), lbl, vec![np.to_string()], vec![], vec![], vec![]);
                        s.start_transfer("move", np.to_string(), paths, say("move"), false);
                    }
                });
            }
            PromptKind::Rename(old_path, old_name) => {
                if val == old_name { return; }
                let Some(h) = self.kit.handle.clone() else { return };
                engine::run_nakar_files(vec!["rename".into(), old_path.clone(), val], vec![], None, None, h, None, move |v, s, tx| {
                    let ok = v.get("ok").and_then(Value::as_bool) == Some(true);
                    if let Some(m) = v.get("msg").and_then(Value::as_str) && !m.is_empty() { s.notice(m.to_string(), !ok); }
                    if ok && let Some(np) = v.get("path").and_then(Value::as_str) {
                        s.rename_star(&old_path, np);
                        s.pending_select = vec![np.to_string()];
                        let lbl = fill("rename \"%1\"", &[&old_name]);
                        s.undo.note(say("rename"), lbl, vec![], vec![(np.to_string(), old_path)], vec![], vec![]);
                        s.refresh_listing(tx);
                    }
                });
            }
            PromptKind::ExtractKey(file, how) => self.run_extract(file, how, val),
        }
        let _ = tx;
    }

    pub fn submit_batch_rename(&mut self, _tx: &mut Tx) {
        let Some(br) = self.batch.take() else { return };
        let existing = self.all_dir_paths();
        let rows = br.plan(&existing);
        if rows.iter().any(|r| r.clash) { return; }
        let mut args = vec!["renamemany".into()]; // untranslated
        for r in rows.into_iter().filter(|r| !r.same) {
            args.push(r.path);
            args.push(r.new_name);
        }
        if args.len() <= 1 { return; }
        let Some(h) = self.kit.handle.clone() else { return };
        engine::run_nakar_files(args, vec![], None, None, h, None, |v, s, tx| {
            let ok = v.get("ok").and_then(Value::as_bool) == Some(true);
            if let Some(m) = v.get("msg").and_then(Value::as_str) && !m.is_empty() { s.notice(m.to_string(), !ok); }
            let pairs = pair_arr(&v, "pairs");
            for (now, before) in &pairs {
                s.rename_star(before, now);
            }
            s.undo.count(say("rename"), vec![], pairs, vec![], vec![]);
            s.refresh_listing(tx);
        });
    }

    fn rename_star(&mut self, from: &str, to: &str) {
        if self.prefs.is_starred(from) {
            for p in &mut self.prefs.stars {
                if p == from { *p = to.to_string(); }
            }
            self.prefs.save();
        }
    }

    pub fn submit_confirm(&mut self, _tx: &mut Tx) {
        let Some(cf) = self.confirm.take() else { return };
        match cf.kind {
            ConfirmKind::ExecProgram(p, mode) => {
                let octal = format!("{:03o}", (mode & 0o777) | 0o100);
                let Some(h) = self.kit.handle.clone() else { return };
                engine::run_nakar_files(vec!["chmod".into(), p.clone(), octal], vec![], None, None, h, None, move |v, s, _| {
                    if v.get("ok").and_then(Value::as_bool) == Some(true) {
                        s.open_files(vec![p]);
                    } else if let Some(m) = v.get("msg").and_then(Value::as_str) {
                        s.notice(m.to_string(), true);
                    }
                });
            }
            ConfirmKind::NoTrashDelete(paths) => {
                let mut a = vec!["delete".into()];
                a.extend(paths);
                self.run_simple_files(a);
            }
            ConfirmKind::DeleteForever(paths) => {
                let mut a = vec!["deltrash".into()];
                a.extend(paths);
                self.run_simple_files(a);
            }
            ConfirmKind::EmptyTrash => self.run_simple_files(vec!["empty".into()]),
            ConfirmKind::EjectBusy(dev) => self.do_eject(&dev),
        }
    }

    pub fn trash_paths(&mut self, paths: Vec<String>, after_refresh: Option<String>) {
        if self.in_trash() {
            self.notice(say("Already in Trash"), true);
            return;
        }
        let mut args = vec!["trash".into()]; // untranslated
        args.extend(paths);
        let Some(h) = self.kit.handle.clone() else { return };
        engine::run_nakar_files(args, vec![], None, None, h, None, move |v, s, tx| {
            let ok = v.get("ok").and_then(Value::as_bool) == Some(true);
            let nosup = str_arr(&v, "nosupport");
            if !nosup.is_empty() {
                let body = if nosup.len() == 1 {
                    fill("This drive has no Trash: \"%1\" cannot be recovered. Delete permanently?", &[&base_name(&nosup[0])])
                } else {
                    fill("This drive has no Trash: %1 items cannot be recovered. Delete permanently?", &[&nosup.len().to_string()])
                };
                s.confirm = Some(ConfirmDialog {
                    title: say("NO TRASH HERE"),
                    body,
                    confirm_label: say("DELETE"),
                    danger: true,
                    kind: ConfirmKind::NoTrashDelete(nosup),
                });
            } else if let Some(m) = v.get("msg").and_then(Value::as_str) && !m.is_empty() {
                let msg = if ok { fill("%1  ·  Ctrl+Z to restore", &[m]) } else { m.to_string() };
                s.notice(msg, !ok);
            }
            let trashed = str_arr(&v, "trashed");
            let at = str_arr(&v, "at");
            s.undo.count(say("trash"), vec![], vec![], trashed, at);
            s.sel.clear();
            s.refresh_listing(tx);
            if let Some(sp_path) = after_refresh {
                s.open_space(sp_path);
            }
        });
    }

    fn undo_back(&mut self) {
        let Some(step) = self.undo.past.pop() else {
            self.notice(say("Nothing to undo"), false);
            return;
        };
        let label = step.label.clone();
        let word = say("Undone");
        let mut ops: Vec<Vec<String>> = Vec::new();
        if !step.made.is_empty() {
            let mut a = vec!["trash".into()];
            a.extend(step.made.clone());
            ops.push(a);
        }
        if !step.moved.is_empty() {
            let mut a = vec!["unmove".into()];
            for (now, before) in &step.moved { a.push(now.clone()); a.push(before.clone()); }
            ops.push(a);
        }
        let restore = if !step.at.is_empty() { step.at.clone() } else { step.trashed.clone() };
        if !restore.is_empty() {
            let mut a = vec!["untrash".into()];
            a.extend(restore);
            ops.push(a);
        }
        self.run_undo_chain(ops, step, label, word, true);
    }

    fn undo_forward(&mut self) {
        let Some(step) = self.undo.future.pop() else {
            self.notice(say("Nothing to redo"), false);
            return;
        };
        let label = step.label.clone();
        let word = say("Redone");
        let mut ops: Vec<Vec<String>> = Vec::new();
        if !step.trashed.is_empty() {
            let mut a = vec!["trash".into()];
            a.extend(step.trashed.clone());
            ops.push(a);
        }
        if !step.moved.is_empty() {
            let mut a = vec!["unmove".into()];
            for (now, before) in &step.moved { a.push(before.clone()); a.push(now.clone()); }
            ops.push(a);
        }
        let restore = if !step.made_at.is_empty() { step.made_at.clone() } else { step.made.clone() };
        if !restore.is_empty() {
            let mut a = vec!["untrash".into()];
            a.extend(restore);
            ops.push(a);
        }
        self.run_undo_chain(ops, step, label, word, false);
    }

    fn run_undo_chain(&mut self, ops: Vec<Vec<String>>, step: model::UndoStep, label: String, word: String, is_back: bool) {
        let Some(h) = self.kit.handle.clone() else { return };
        std::thread::spawn(move || {
            let mut good = 0usize;
            let mut bad: Vec<String> = Vec::new();
            let mut show = String::new();
            let mut step = step;
            for args in ops {
                let is_trash = args[0] == "trash";
                let out = std::process::Command::new(engine::nakar_bin())
                    .arg("files")
                    .args(&args)
                    .output();
                let v: Value = out
                    .ok()
                    .and_then(|o| String::from_utf8_lossy(&o.stdout).lines().last().and_then(|l| serde_json::from_str(l).ok()))
                    .unwrap_or_else(|| serde_json::json!({ "ok": false, "msg": say("Couldn't finish") }));
                if is_trash {
                    let at = str_arr(&v, "at");
                    if is_back { step.made_at = at; } else { step.at = at; }
                }
                if v.get("ok").and_then(Value::as_bool) == Some(true) {
                    good += 1;
                } else if let Some(m) = v.get("msg").and_then(Value::as_str) {
                    bad.push(m.split(" · ").last().unwrap_or(m).to_string());
                }
                if let Some(p) = v.get("path").and_then(Value::as_str) { show = p.to_string(); }
            }
            h.update(move |s, tx| {
                if !show.is_empty() { s.pending_select = vec![show]; }
                let msg = if bad.is_empty() {
                    fill("%1: %2", &[&word, &label])
                } else if good > 0 {
                    fill("%1 partially: %2", &[&word, &bad.join(" · ")])
                } else {
                    fill("Couldn't do that: %1", &[&bad.join(" · ")])
                };
                s.notice(msg, !bad.is_empty());
                if bad.is_empty() {
                    if is_back { s.undo.future.push(step); } else { s.undo.past.push(step); }
                }
                s.refresh_listing(tx);
            });
        });
    }

    // ── Drives ──
    pub fn mount_drive(&mut self, dev: &str) {
        if !self.busy_drive.is_empty() { return; }
        self.busy_drive = dev.to_string();
        let Some(h) = self.kit.handle.clone() else { return };
        engine::run_nakar_files(vec!["mount".into(), dev.into()], vec![], None, None, h, None, |v, s, tx| {
            s.busy_drive.clear();
            if v.get("ok").and_then(Value::as_bool) == Some(true) && let Some(p) = v.get("path").and_then(Value::as_str) {
                s.navigate(p, false, tx);
            } else if let Some(m) = v.get("msg").and_then(Value::as_str) {
                s.notice(m.to_string(), true);
            }
        });
    }

    pub fn ask_eject(&mut self, dev: &str) {
        let Some(d) = self.drives.iter().find(|x| x.dev == dev).cloned() else { return };
        let busy = d.mounted && self.transfers.iter().any(|t| t.d == d.path || t.d.starts_with(&format!("{}/", d.path)));
        if busy {
            self.confirm = Some(ConfirmDialog {
                title: say("STILL IN USE"),
                body: fill("Files are being copied or moved on \"%1\". Ejecting now will leave them incomplete.", &[&d.label]),
                confirm_label: say("EJECT"),
                danger: false,
                kind: ConfirmKind::EjectBusy(d.dev),
            });
        } else {
            self.do_eject(&d.dev);
        }
    }

    fn do_eject(&mut self, dev: &str) {
        let Some(d) = self.drives.iter().find(|x| x.dev == dev).cloned() else { return };
        self.busy_drive = d.dev.clone();
        if d.mounted && (self.dir == d.path || self.dir.starts_with(&format!("{}/", d.path))) {
            let home = self.places.home.clone();
            self.set_dir_internal(&home, false);
        }
        let Some(h) = self.kit.handle.clone() else { return };
        engine::run_nakar_files(vec!["eject".into(), d.dev], vec![], None, None, h, None, |v, s, _| {
            s.busy_drive.clear();
            let ok = v.get("ok").and_then(Value::as_bool) == Some(true);
            if let Some(m) = v.get("msg").and_then(Value::as_str) && !m.is_empty() { s.notice(m.to_string(), !ok); }
            s.refresh_drives();
        });
    }

    // ── Props & Space ──
    fn open_props(&mut self, e: FileEntry) {
        let p = e.path.clone();
        if e.is_dir { self.measure_folder(&p); }
        self.props = Some(PropsDialog { entry: e, data: PropsData::default() });
        let Some(h) = self.kit.handle.clone() else { return };
        engine::run_nakar_files(vec!["props".into(), p.clone()], vec![], None, None, h, None, move |v, s, _| {
            if let Some(pr) = s.props.as_mut() && pr.entry.path == p {
                pr.data = PropsData {
                    ok: v.get("ok").and_then(Value::as_bool).unwrap_or(false),
                    msg: v.get("msg").and_then(Value::as_str).unwrap_or("").to_string(),
                    size: v.get("size").and_then(Value::as_u64).unwrap_or(0),
                    mode: v.get("mode").and_then(Value::as_u64).unwrap_or(0) as u32,
                    can_chmod: v.get("canChmod").and_then(Value::as_bool).unwrap_or(false),
                    link: v.get("link").and_then(Value::as_bool).unwrap_or(false),
                    broken: v.get("broken").and_then(Value::as_bool).unwrap_or(false),
                    target: v.get("target").and_then(Value::as_str).unwrap_or("").to_string(),
                    birth: v.get("birth").and_then(Value::as_i64).unwrap_or(0),
                    mtime: v.get("mtime").and_then(Value::as_i64).unwrap_or(0),
                    atime: v.get("atime").and_then(Value::as_i64).unwrap_or(0),
                    owner: v.get("owner").and_then(Value::as_str).unwrap_or("").to_string(),
                    group: v.get("group").and_then(Value::as_str).unwrap_or("").to_string(),
                    ctype: v.get("ctype").and_then(Value::as_str).unwrap_or("").to_string(),
                };
            }
        });
    }

    pub fn toggle_chmod_bit(&mut self, bit: u32) {
        let Some(pr) = self.props.as_ref() else { return };
        if !pr.data.can_chmod { return; }
        let p = pr.entry.path.clone();
        let next = (pr.data.mode ^ bit) & 0o7777;
        let octal = format!("{next:03o}");
        let Some(h) = self.kit.handle.clone() else { return };
        engine::run_nakar_files(vec!["chmod".into(), p.clone(), octal], vec![], None, None, h, None, move |v, s, _| {
            if v.get("ok").and_then(Value::as_bool) == Some(true) {
                if let Some(pr) = s.props.as_mut() && pr.entry.path == p {
                    pr.data.mode = v.get("mode").and_then(Value::as_u64).unwrap_or(next as u64) as u32;
                }
            } else if let Some(m) = v.get("msg").and_then(Value::as_str) {
                s.notice(m.to_string(), true);
            }
        });
    }

    fn open_space(&mut self, path: String) {
        let mode = self.space.as_ref().map_or("big", |sp| sp.mode);
        self.start_space_scan(path, mode);
    }

    pub fn set_space_mode(&mut self, mode: &'static str) {
        let Some(p) = self.space.as_ref().map(|sp| sp.path.clone()) else { return };
        self.start_space_scan(p, mode);
    }

    pub fn space_go_parent(&mut self) {
        let Some(p) = self.space.as_ref().map(|sp| parent_dir(&sp.path)) else { return };
        self.start_space_scan(p, "big");
    }

    pub fn space_open_dir(&mut self, path: String) {
        self.start_space_scan(path, "big");
    }

    fn start_space_scan(&mut self, path: String, mode: &'static str) {
        if let Some(old) = self.space.take()
            && let Some(pid) = *old.pid.lock().unwrap()
        {
            engine::kill_pid(pid);
        }
        let req_id = 1 + self.next_transfer_key;
        self.next_transfer_key = req_id;
        let pid = Arc::new(Mutex::new(None));
        self.space = Some(SpaceDialog {
            path: path.clone(),
            mode,
            result: None,
            seen_files: 0,
            seen_bytes: 0,
            marked: HashMap::new(),
            req_id,
            pid: pid.clone(),
        });
        let Some(h) = self.kit.handle.clone() else { return };
        let on_prog: Arc<dyn Fn(Value, &mut App) + Send + Sync> = Arc::new(move |v, s| {
            if let Some(sp) = s.space.as_mut() && sp.req_id == req_id {
                sp.seen_files = v.get("n").and_then(Value::as_u64).unwrap_or(sp.seen_files);
                sp.seen_bytes = v.get("t").and_then(Value::as_u64).unwrap_or(sp.seen_bytes);
            }
        });
        engine::run_nakar_files(
            vec![mode.into(), path],
            vec![], None, Some(pid), h, Some(on_prog),
            move |v, s, _| {
                if let Some(sp) = s.space.as_mut() && sp.req_id == req_id {
                    sp.result = Some(engine::parse_space_result(&v, mode == "same"));
                }
            },
        );
    }

    pub fn close_space(&mut self) {
        if let Some(old) = self.space.take()
            && let Some(pid) = *old.pid.lock().unwrap()
        {
            engine::kill_pid(pid);
        }
    }

    pub fn space_toggle_mark(&mut self, path: String, size: u64, group: Option<usize>) {
        let Some(sp) = self.space.as_mut() else { return };
        if sp.marked.remove(&path).is_some() {
            return;
        }
        if let Some(gi) = group
            && let Some(res) = sp.result.as_ref()
            && let Some(g) = res.groups.get(gi)
            && g.paths.iter().all(|p| p == &path || sp.marked.contains_key(p))
        {
            self.notice(say("At least one copy must be kept"), true);
            return;
        }
        sp.marked.insert(path, size);
    }

    pub fn space_mark_extras(&mut self) {
        let Some(sp) = self.space.as_mut() else { return };
        let Some(res) = sp.result.as_ref() else { return };
        sp.marked.clear();
        for g in &res.groups {
            for p in g.paths.iter().skip(1) {
                sp.marked.insert(p.clone(), g.size);
            }
        }
    }

    pub fn space_trash_marked(&mut self, _tx: &mut Tx) {
        let Some(sp) = self.space.as_mut() else { return };
        let paths: Vec<String> = sp.marked.keys().cloned().collect();
        let dir = sp.path.clone();
        sp.marked.clear();
        self.trash_paths(paths, Some(dir));
    }

    // ── QuickLook ──
    pub fn toggle_quick(&mut self) {
        if self.quick.shown {
            self.close_quick();
            return;
        }
        let target = {
            let flat = self.last_flat.borrow();
            flat.iter().find(|e| e.path == self.focus_path && self.sel.contains(&e.path))
                .or_else(|| flat.iter().find(|e| self.sel.contains(&e.path)))
                .cloned()
        };
        if let Some(e) = target {
            self.show_quick(e);
        }
    }

    pub fn show_quick(&mut self, e: FileEntry) {
        self.stop_quick_media();
        self.quick.shown = true;
        self.quick.path = e.path.clone();
        self.quick.peek = None;
        self.quick.pos_ms = 0;
        self.quick.dur_ms = 0;
        self.quick.playing = false;
        self.quick.media_error.clear();
        let cat = e.cat;
        let path = e.path.clone();
        self.quick.entry = Some(e);
        if cat == "video" {
            if let Some(v) = self.ql_video.as_ref() { v.load(&path); }
        } else if cat == "audio" {
            if let Some(a) = self.ql_audio.as_ref() { a.load(&path); }
        } else if cat != "image" && let Some(h) = self.kit.handle.clone() {
            let p_check = path.clone();
            engine::run_nakar_files(vec!["peek".into(), path, cat.into()], vec![], None, None, h, None, move |v, s, _| {
                if s.quick.shown && s.quick.path == p_check {
                    s.quick.peek = Some(engine::parse_quick_peek(&v));
                }
            });
        }
    }

    pub fn close_quick(&mut self) {
        self.stop_quick_media();
        self.quick.close();
    }

    fn stop_quick_media(&self) {
        if let Some(v) = self.ql_video.as_ref() { v.stop(); }
        if let Some(a) = self.ql_audio.as_ref() { a.stop(); }
    }

    pub fn quick_step(&mut self, delta: i32, _tx: &mut Tx) {
        let Some(cur) = self.quick.entry.as_ref().map(|e| e.path.clone()) else { return };
        let next = {
            let flat = self.last_flat.borrow();
            let Some(i) = flat.iter().position(|e| e.path == cur) else { return };
            let ni = (i as i32 + delta).clamp(0, flat.len().saturating_sub(1) as i32) as usize;
            flat.get(ni).cloned()
        };
        if let Some(e) = next {
            self.sel.clear();
            self.sel.insert(e.path.clone());
            self.focus_path = e.path.clone();
            self.show_quick(e);
        }
    }

    pub fn quick_open(&mut self, tx: &mut Tx) {
        let Some(e) = self.quick.entry.clone() else { return };
        self.close_quick();
        self.open_entry(&e, tx);
    }

    pub fn quick_toggle_media(&self) {
        let Some(e) = self.quick.entry.as_ref() else { return };
        if e.cat == "video" {
            if let Some(v) = self.ql_video.as_ref() { v.toggle(); }
        } else if e.cat == "audio" && let Some(a) = self.ql_audio.as_ref() {
            a.toggle();
        }
    }

    pub fn quick_seek_frac(&self, frac: f32) {
        if self.quick.dur_ms <= 0 { return; }
        let ms = (self.quick.dur_ms as f32 * frac) as i64;
        if let Some(e) = self.quick.entry.as_ref() {
            if e.cat == "video" {
                if let Some(v) = self.ql_video.as_ref() { v.seek(ms); }
            } else if e.cat == "audio" && let Some(a) = self.ql_audio.as_ref() {
                a.seek(ms);
            }
        }
    }

    pub fn ql_video_frame(&self) -> Pixels {
        self.ql_video.as_ref().map_or_else(Pixels::new, |v| v.frame.clone())
    }

    // ── Menus ──
    pub fn open_item_menu(&mut self, x: f32, y: f32) {
        self.menu_last_pos = (x, y);
        let sel: Vec<FileEntry> = self.last_flat.borrow().iter().filter(|e| self.sel.contains(&e.path)).cloned().collect();
        if sel.is_empty() { return; }
        let n = sel.len();
        let one = (n == 1).then(|| &sel[0]);
        let mut m = Vec::new();
        if self.in_trash() {
            m.push(MenuItem::act(say("Restore"), "restore", "restore"));
            m.push(MenuItem::sep());
            let del_lbl = if n > 1 { fill("Delete all %1 permanently", &[&n.to_string()]) } else { say("Delete permanently") };
            m.push(MenuItem::act(del_lbl, "close", "deltrash").key(say("Del")).danger());
            m.push(MenuItem::act(say("Empty Trash"), "trash", "empty").danger());
        } else if let Some(o) = one && o.broken {
            m.push(MenuItem::act(say("Copy path"), "", "copyPath"));
            m.push(MenuItem::act(say("Properties"), "", "props").key(say("Alt+Enter")));
            m.push(MenuItem::sep());
            m.push(MenuItem::act(say("Move to Trash"), "trash", "trash").key(say("Del")).danger());
        } else {
            m.push(MenuItem::act(say("Open"), if one.is_some_and(|e| e.is_dir) { "folder" } else { "play" }, "open").key(say("Enter")));
            if sel.iter().all(|e| !e.is_dir) { m.push(MenuItem::act(say("Open with…"), "", "openWith")); }
            if let Some(o) = one && (self.in_virtual() || parent_dir(&o.path) != self.dir) {
                m.push(MenuItem::act(say("Show in folder"), "", "openParent"));
            }
            if let Some(o) = one && o.is_dir {
                m.push(MenuItem::act(say("Open in new tab"), "", "openTab").key(say("Middle click")));
                m.push(MenuItem::act(say("Open in new window"), "", "openWindow"));
                m.push(MenuItem::act(say("Terminal here"), "terminal", format!("terminal:{}", o.path)));
            }
            if let Some(o) = one && o.cat == "archive" {
                m.push(MenuItem::sep());
                m.push(MenuItem::act(say("Extract here"), "archive", "extract:here"));
                m.push(MenuItem::act(fill("Extract to \"%1\"", &[&archive_stem(&o.name)]), "", "extract:folder"));
            }
            if let Some(o) = one && o.cat == "image" {
                m.push(MenuItem::sep());
                m.push(MenuItem::act(say("Set as wallpaper"), "image", "wallpaper"));
                m.push(MenuItem::act(say("Crop and draw"), "pencil", "draw"));
            }
            if let Some(o) = one && o.cat == "video" {
                m.push(MenuItem::sep());
                m.push(MenuItem::act(say("Set as wallpaper"), "video", "wallpaper"));
            }
            if sel.iter().all(|e| e.is_shrinkable()) {
                let lbl = if n > 1 { fill("Shrink %1 items", &[&n.to_string()]) } else { say("Make a smaller copy") };
                m.push(MenuItem::act(lbl, "", "shrink"));
            }
            m.push(MenuItem::sep());
            m.push(MenuItem::act(say("Copy"), "copy", "copy").key("Ctrl+C"));
            m.push(MenuItem::act(say("Cut"), "cut", "cut").key("Ctrl+X"));
            if let Some(o) = one && o.is_dir && !self.clip_paths.is_empty() {
                m.push(MenuItem::act(say("Paste into folder"), "paste", format!("paste:{}", o.path)));
            }
            m.push(MenuItem::act(say("Duplicate"), "", "duplicate").key("Ctrl+D"));
            m.push(MenuItem::act(if one.is_some() { say("Rename") } else { fill("Rename all %1…", &[&n.to_string()]) }, "rename", "rename").key("F2"));
            if n > 1 && self.writable() {
                m.push(MenuItem::act(fill("New folder with %1 items", &[&n.to_string()]), "folderPlus", "gather"));
            }
            m.push(MenuItem::act(if n > 1 { fill("Compress %1 items", &[&n.to_string()]) } else { say("Compress") }, "archive", "compress"));
            m.push(MenuItem::act(say("Compress with options…"), "", "pack"));
            let all_st = sel.iter().all(|e| self.prefs.is_starred(&e.path));
            m.push(MenuItem::act(say(if all_st { "Unstar" } else { "Star" }), if all_st { "star" } else { "starLine" }, "star"));
            m.push(MenuItem::sep());
            m.push(MenuItem::act(say(if n > 1 { "Copy paths" } else { "Copy path" }), "", "copyPath"));
            if one.is_some() { m.push(MenuItem::act(say("Properties"), "", "props").key(say("Alt+Enter"))); }
            m.push(MenuItem::sep());
            m.push(MenuItem::act(say("Move to Trash"), "trash", "trash").key(say("Del")).danger());
        }
        self.menu = Some(MenuPopup::new(x, y, m));
    }

    pub fn open_selection_menu_center(&mut self) {
        self.open_item_menu(self.last_w.get() * 0.5 - 120.0, self.last_h.get() - 280.0);
    }

    pub fn open_folder_menu(&mut self, x: f32, y: f32) {
        self.menu_last_pos = (x, y);
        let mut m = Vec::new();
        if let Some(v) = self.undo.verb() { m.push(MenuItem::act(fill("Undo %1", &[v]), "undo", "undo").key("Ctrl+Z")); }
        if let Some(v) = self.undo.next_verb() { m.push(MenuItem::act(fill("Redo %1", &[v]), "redo", "redo").key("Ctrl+Y")); }
        if !m.is_empty() { m.push(MenuItem::sep()); }
        if self.in_trash() {
            if !self.entries.is_empty() {
                m.push(MenuItem::act(say("Empty Trash"), "trash", "empty").danger());
                m.push(MenuItem::sep());
            }
        } else if self.writable() {
            m.push(MenuItem::act(say("New folder"), "folder", "mkdir").key(say("Ctrl+Shift+N")));
            m.push(MenuItem::act(say("New document…"), "filePlus", "touch"));
            m.push(MenuItem::act(say("Paste"), "paste", "paste").key("Ctrl+V"));
            m.push(MenuItem::sep());
        }
        m.extend(self.view_menu_items());
        m.push(MenuItem::act(say("Select all"), "", "all").key("Ctrl+A"));
        m.push(MenuItem::act(say("Refresh"), "refresh", "refresh").key("F5"));
        if !self.in_virtual() {
            m.push(MenuItem::sep());
            m.push(MenuItem::act(say("Terminal here"), "terminal", "terminal"));
            m.push(MenuItem::act(say("Folder usage"), "drive", "space"));
            m.push(MenuItem::act(say("Properties"), "", "folderProps").key(say("Alt+Enter")));
        }
        self.menu = Some(MenuPopup::new(x, y, m));
    }

    pub fn open_new_menu(&mut self) {
        self.load_templates();
        let x = (self.last_w.get() - 340.0).max(16.0);
        if !self.writable() {
            self.menu = Some(MenuPopup::new(x, TOP_UNDER - 4.0, vec![MenuItem::disabled(say("Cannot create items here"))]));
            return;
        }
        let mut m = vec![
            MenuItem::act(say("Folder"), "folder", "mkdir").key(say("Ctrl+Shift+N")),
            MenuItem::act(say("Text file"), "docs", "touch"),
        ];
        if !self.templates.is_empty() {
            m.push(MenuItem::sep());
            for (lbl, p) in &self.templates {
                m.push(MenuItem::act(lbl.clone(), "file", format!("template:{p}")));
            }
        }
        if !self.templates_dir.is_empty() {
            m.push(MenuItem::sep());
            m.push(MenuItem::act(say(if self.templates.is_empty() { "Add templates…" } else { "Open templates folder" }), "", format!("go:{}", self.templates_dir)));
        }
        self.menu = Some(MenuPopup::new(x, TOP_UNDER - 4.0, m));
    }

    pub fn open_looks_menu(&mut self) {
        let cur_mode = self.effective_view_mode(self.last_w.get());
        let cur_sort = self.effective_sort();
        let mut m = vec![
            MenuItem::act(say("Icons"), "grid", "view:cards").on(cur_mode == "cards"),
            MenuItem::act(say("List"), "list", "view:list").on(cur_mode == "list"),
        ];
        if !self.in_virtual() && !self.in_trash() {
            m.push(MenuItem::act(say("Columns"), "columns", "view:columns").on(cur_mode == "columns"));
        }
        m.push(MenuItem::sep());
        for (k, lbl) in sort_options() {
            m.push(MenuItem::act(lbl, "", format!("sort:{k}")).on(cur_sort == k));
        }
        m.push(MenuItem::sep());
        m.push(MenuItem::act(say("Group by type"), "", "grouped").on(self.prefs.grouped));
        if !self.in_virtual() && !self.in_trash() {
            m.push(MenuItem::act(say("Show hidden files"), "eye", "hidden").key("Ctrl+H").on(self.show_hidden));
        }
        m.push(MenuItem::act(say("Use this view for all folders"), "", "everywhere"));
        self.menu = Some(MenuPopup::new((self.last_w.get() - 320.0).max(16.0), TOP_UNDER - 4.0, m));
    }

    pub fn open_more_menu(&mut self) {
        let mut m = vec![
            MenuItem::act(say("New tab"), "plus", "newTab").key("Ctrl+T"),
            MenuItem::act(say("New window"), "", "newWindow").key("Ctrl+N"),
        ];
        if !self.closed_tabs.is_empty() {
            m.push(MenuItem::act(say("Reopen closed tab"), "", "reopen").key(say("Ctrl+Shift+T")));
        }
        m.push(MenuItem::sep());
        m.push(MenuItem::act(say("Select all"), "", "all").key("Ctrl+A"));
        m.push(MenuItem::act(say("Invert selection"), "", "invert").key("Ctrl+I"));
        m.push(MenuItem::act(say("Refresh"), "refresh", "refresh").key("F5"));
        if !self.in_virtual() {
            m.push(MenuItem::sep());
            if self.places.is_fav(&self.dir) {
                m.push(MenuItem::act(say("Remove from bookmarks"), "star", format!("unfav:{}", self.dir)).key("Ctrl+B"));
            } else if self.can_fav() {
                m.push(MenuItem::act(say("Add to bookmarks"), "star", format!("fav:{}", self.dir)).key("Ctrl+B"));
            }
            m.push(MenuItem::act(say("Terminal here"), "terminal", "terminal"));
            m.push(MenuItem::act(say("Folder usage"), "drive", "space"));
            m.push(MenuItem::act(say("Copy folder path"), "", "copyDir"));
            m.push(MenuItem::act(say("Folder properties"), "", "folderProps").key(say("Alt+Enter")));
        }
        self.menu = Some(MenuPopup::new((self.last_w.get() - 280.0).max(16.0), TOP_UNDER - 4.0, m));
    }

    pub fn open_place_menu(&mut self, path: &str, x: f32, y: f32) {
        let mut m = vec![
            MenuItem::act(say("Open"), "", format!("go:{path}")),
            MenuItem::act(say("Open in new tab"), "", format!("tab:{path}")).key(say("Middle click")),
            MenuItem::act(say("Open in new window"), "", format!("window:{path}")),
        ];
        if path == self.places.trash {
            m.push(MenuItem::sep());
            m.push(MenuItem::act(say("Empty Trash"), "trash", "empty").danger());
        } else if self.places.is_fav(path) {
            m.push(MenuItem::sep());
            m.push(MenuItem::act(say("Remove from bookmarks"), "star", format!("unfav:{path}")));
        } else if !self.places.is_known(path) {
            m.push(MenuItem::sep());
            m.push(MenuItem::act(say("Add to bookmarks"), "star", format!("fav:{path}")));
        }
        self.menu = Some(MenuPopup::new(x, y, m));
    }

    pub fn open_drive_menu(&mut self, d: &DriveInfo, x: f32, y: f32) {
        let mut m = if !d.mounted {
            vec![
                MenuItem::act(say("Open"), "", format!("mount:{}", d.dev)),
                MenuItem::sep(),
                MenuItem::act(say("Eject"), "eject", format!("eject:{}", d.dev)),
            ]
        } else {
            let mut v = vec![
                MenuItem::act(say("Open"), "", format!("go:{}", d.path)),
                MenuItem::act(say("Open in new window"), "", format!("window:{}", d.path)),
                MenuItem::act(say("Folder usage"), "drive", format!("space:{}", d.path)),
            ];
            if d.eject {
                v.push(MenuItem::sep());
                v.push(MenuItem::act(say("Eject"), "eject", format!("eject:{}", d.dev)));
            }
            v
        };
        let _ = &mut m;
        self.menu = Some(MenuPopup::new(x, y, m));
    }

    fn open_apps_menu(&mut self, how: &'static str) {
        let Some(p) = self.sel.iter().next().cloned() else { return };
        let (x, y) = self.menu_last_pos;
        let Some(h) = self.kit.handle.clone() else { return };
        engine::run_nakar_files(vec!["apps".into(), p], vec![], None, None, h, None, move |v, s, _| {
            let apps: Vec<MenuItem> = v
                .get("apps")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter_map(|a| {
                            let id = a.get("id").and_then(Value::as_str)?;
                            let name = a.get("name").and_then(Value::as_str)?;
                            let def = a.get("default").and_then(Value::as_bool).unwrap_or(false);
                            Some(MenuItem::act(name.to_string(), "", format!("{how}:{id}")).on(def))
                        })
                        .collect()
                })
                .unwrap_or_default();
            if apps.is_empty() {
                s.notice(say("No apps available for this file type"), true);
                return;
            }
            let mut list = if how == "default" {
                vec![]
            } else {
                vec![MenuItem::act(say("Change default…"), "", "chooseDefault"), MenuItem::sep()]
            };
            list.extend(apps);
            s.menu = Some(MenuPopup::new(x, y, list));
        });
    }

    pub fn open_kind_filter_menu(&mut self) {
        let mut m = vec![MenuItem::act(say("ALL"), "", "findKind:").on(self.find_kind.is_empty())];
        for &k in KIND_KEYS {
            m.push(MenuItem::act(kind_title(k), "", format!("findKind:{k}")).on(self.find_kind == k));
        }
        self.menu = Some(MenuPopup::new(self.last_w.get() * 0.5 - 160.0, self.last_h.get() - 320.0, m));
    }

    pub fn open_date_filter_menu(&mut self) {
        let m: Vec<MenuItem> = date_filter_options()
            .into_iter()
            .map(|(k, lbl)| MenuItem::act(lbl, "", format!("findDate:{k}")).on(self.find_date == k))
            .collect();
        self.menu = Some(MenuPopup::new(self.last_w.get() * 0.5 - 60.0, self.last_h.get() - 260.0, m));
    }

    pub fn open_picker_filter_menu(&mut self) {
        let m: Vec<MenuItem> = self
            .picker
            .filters
            .iter()
            .enumerate()
            .map(|(i, f)| MenuItem::act(f.name.clone(), "", format!("pickFilter:{i}")).on(i == self.picker.filter))
            .collect();
        self.menu = Some(MenuPopup::new(self.last_w.get() - 300.0, self.last_h.get() - 220.0, m));
    }

    fn view_menu_items(&self) -> Vec<MenuItem> {
        let cur = self.effective_view_mode(self.last_w.get());
        let mut v = vec![
            MenuItem::act(say("Icons"), "grid", "view:cards").on(cur == "cards"),
            MenuItem::act(say("List"), "list", "view:list").on(cur == "list"),
        ];
        if !self.in_virtual() && !self.in_trash() {
            v.push(MenuItem::act(say("Columns"), "columns", "view:columns").on(cur == "columns"));
            v.push(MenuItem::act(say(if self.show_hidden { "Hide hidden files" } else { "Show hidden files" }), "eye", "hidden").key("Ctrl+H"));
        }
        v
    }

    fn move_selection(&mut self, delta: i32, extend: bool) {
        let flat = self.last_flat.borrow();
        if flat.is_empty() { return; }
        let cur = flat.iter().position(|e| e.path == self.focus_path).unwrap_or(0) as i32;
        let next = (cur + delta).clamp(0, flat.len() as i32 - 1) as usize;
        let np = flat[next].path.clone();
        if extend && !self.anchor_path.is_empty()
            && let Some(a) = flat.iter().position(|e| e.path == self.anchor_path)
        {
            let (lo, hi) = (a.min(next), a.max(next));
            self.sel = flat[lo..=hi].iter().map(|e| e.path.clone()).collect();
        } else {
            self.sel.clear();
            self.sel.insert(np.clone());
            self.anchor_path = np.clone();
        }
        self.focus_path = np;
    }

    fn handle_key(&mut self, ev: &KeyEvent, tx: &mut Tx) -> bool {
        if matches!(ev.key, Key::Command('q' | 'Q')) {
            tx.quit();
            return true;
        }
        if let Some(menu) = self.menu.as_mut() {
            match ev.key {
                Key::Escape => { self.menu = None; return true; }
                Key::Down => { menu.step(1); return true; }
                Key::Up => { menu.step(-1); return true; }
                Key::Enter => {
                    let act = menu.items.get(menu.active).map(|i| i.action.clone()).unwrap_or_default();
                    self.menu = None;
                    if !act.is_empty() { self.run_action(&act, tx); }
                    return true;
                }
                _ => return false,
            }
        }
        if self.prompt.is_some() || self.confirm.is_some() || self.batch.is_some() || self.conflict.is_some() || self.props.is_some() || self.space.is_some() {
            if matches!(ev.key, Key::Escape) {
                self.prompt = None; self.confirm = None; self.batch = None;
                self.conflict = None; self.props = None; self.close_space();
                return true;
            }
            return false;
        }
        if self.quick.shown {
            match &ev.key {
                Key::Escape => { self.close_quick(); return true; }
                Key::Text(c) if c == " " => { self.close_quick(); return true; }
                Key::Left | Key::Up => { self.quick_step(-1, tx); return true; }
                Key::Right | Key::Down => { self.quick_step(1, tx); return true; }
                Key::Enter => { self.quick_open(tx); return true; }
                _ => return true,
            }
        }
        if tx.text_focused() {
            if matches!(ev.key, Key::Escape) {
                if self.path_editing {
                    self.path_editing = false;
                } else if !self.query.is_empty() || !self.query_edit.text.is_empty() {
                    self.query.clear();
                    self.query_edit.text.clear();
                    self.trigger_deep_search();
                }
                tx.blur();
                return true;
            }
            return false;
        }

        // Ctrl / Alt shortcuts
        if ev.mods.alt {
            match ev.key {
                Key::Left => { self.run_action("back", tx); return true; }
                Key::Right => { self.run_action("forward", tx); return true; }
                Key::Up => { self.run_action("up", tx); return true; }
                Key::Home => { self.navigate(VIRTUAL_START, false, tx); return true; }
                Key::Enter => { self.run_action("props", tx); return true; }
                _ => {}
            }
        }
        match ev.key {
            Key::Command('1') => { self.select_tab(0, tx); return true; }
            Key::Command('2') => { self.select_tab(1, tx); return true; }
            Key::Command('3') => { self.select_tab(2, tx); return true; }
            Key::Command('4') => { self.select_tab(3, tx); return true; }
            Key::Command('5') => { self.select_tab(4, tx); return true; }
            Key::Command('6') => { self.select_tab(5, tx); return true; }
            Key::Command('7') => { self.select_tab(6, tx); return true; }
            Key::Command('8') => { self.select_tab(7, tx); return true; }
            Key::Command('9') => { self.select_tab(8, tx); return true; }
            Key::Command('c' | 'C') => { self.run_action(if ev.mods.shift { "copyPath" } else { "copy" }, tx); return true; }
            Key::Command('x' | 'X') => { self.run_action("cut", tx); return true; }
            Key::Command('v' | 'V') => { self.run_action("paste", tx); return true; }
            Key::Command('z' | 'Z') => { self.run_action(if ev.mods.shift { "redo" } else { "undo" }, tx); return true; }
            Key::Command('y' | 'Y') => { self.run_action("redo", tx); return true; }
            Key::Command('a' | 'A') => { self.run_action("all", tx); return true; }
            Key::Command('i' | 'I') => { self.run_action(if ev.mods.shift { "details" } else { "invert" }, tx); return true; }
            Key::Command('d' | 'D') => { self.run_action("duplicate", tx); return true; }
            Key::Command('h' | 'H') => { self.run_action("hidden", tx); return true; }
            Key::Command('l' | 'L') => {
                if ev.mods.shift { self.cycle_view_mode(); }
                else {
                    self.path_editing = true;
                    self.path_edit.text = if self.in_virtual() { self.places.home.clone() } else { self.dir.clone() };
                    tx.focus("path-edit", false);
                }
                return true;
            }
            Key::Command('n' | 'N') => { self.run_action(if ev.mods.shift { "mkdir" } else { "newWindow" }, tx); return true; }
            Key::Command('w' | 'W') => { self.close_tab(self.cur_tab, tx); return true; }
            Key::Command('t' | 'T') => { self.run_action(if ev.mods.shift { "reopen" } else { "newTab" }, tx); return true; }
            Key::Command('b' | 'B') => { self.run_action("favHere", tx); return true; }
            Key::Command('f' | 'F') => { tx.focus("files-search", false); return true; }
            Key::Command('+' | '=') => { self.set_zoom(self.prefs.zoom + 0.1); return true; }
            Key::Command('-') => { self.set_zoom(self.prefs.zoom - 0.1); return true; }
            Key::Command('0') => { self.set_zoom(1.0); return true; }
            Key::Tab if ev.mods.ctrl => { self.step_tab(if ev.mods.shift { -1 } else { 1 }, tx); return true; }
            Key::PageDown if ev.mods.ctrl => { self.step_tab(1, tx); return true; }
            Key::PageUp if ev.mods.ctrl => { self.step_tab(-1, tx); return true; }
            _ => {}
        }

        match &ev.key {
            Key::Escape => {
                if self.drawer_open { self.drawer_open = false; }
                else if !self.query.is_empty() { self.query.clear(); self.query_edit.text.clear(); self.trigger_deep_search(); }
                else if !self.sel.is_empty() { self.sel.clear(); }
                else if self.picker.active() { tx.quit(); }
                true
            }
            Key::Enter => { self.run_action("open", tx); true }
            Key::Backspace => { self.run_action("back", tx); true }
            Key::Function(2) => { self.run_action("rename", tx); true }
            Key::Function(5) => { self.run_action("refresh", tx); true }
            Key::Function(9) => { self.toggle_nav(); true }
            Key::Function(10) if ev.mods.shift => { self.open_folder_menu(120.0, 120.0); true }
            Key::Delete => { self.run_action(if self.in_trash() { "deltrash" } else { "trash" }, tx); true }
            Key::Right => {
                if self.effective_view_mode(self.last_w.get()) == "columns" && !ev.mods.shift {
                    let dir_opt = self.last_flat.borrow().iter().find(|e| e.path == self.focus_path && e.is_dir).map(|e| e.path.clone());
                    if let Some(d) = dir_opt { self.navigate(&d, false, tx); }
                } else { self.move_selection(1, ev.mods.shift); }
                true
            }
            Key::Left => {
                if self.effective_view_mode(self.last_w.get()) == "columns" && !ev.mods.shift {
                    self.run_action("up", tx);
                } else { self.move_selection(-1, ev.mods.shift); }
                true
            }
            Key::Down => { self.move_selection(1, ev.mods.shift); true }
            Key::Up => { self.move_selection(-1, ev.mods.shift); true }
            Key::Home => { self.move_selection(-999_999, ev.mods.shift); true }
            Key::End => { self.move_selection(999_999, ev.mods.shift); true }
            Key::Text(ch) if ch == " " => { self.toggle_quick(); true }
            Key::Text(ch) if ch.len() >= 1 && !ev.mods.ctrl && !ev.mods.alt && ch.chars().all(|c| !c.is_control()) => {
                self.query_edit.text.push_str(ch);
                tx.focus("files-search", false);
                self.schedule_search();
                true
            }
            _ => false,
        }
    }
}

const TOP_UNDER: f32 = views::TOP_UNDER;

fn view(s: &App, cx: &mut Cx<App>) -> El {
    let (w, h) = cx.window_size();
    s.last_w.set(w);
    s.last_h.set(h);
    let max = cx.is_maximized();
    let drawer = w < 900.0;
    let nav_shown = if drawer { s.drawer_open } else { s.prefs.nav };
    let pinned = nav_shown && !drawer;
    let side_w = (232.0f32).min((w - 2.0 * RIM).max(160.0));
    let main_x = if pinned { RIM + side_w } else { 0.0 };
    let main_w = (w - main_x).max(200.0);
    let rim = if main_w < 620.0 { 10.0 } else { RIM };

    let tabbed = s.tabs.len() > 1 && !s.picker.active();
    let detailed = w >= 1080.0 && s.prefs.details && !s.picker.active() && !s.in_start();
    let sheet_w = 292.0f32;
    let area_w = (main_w - if detailed { sheet_w + RIM } else { 0.0 }).max(160.0);
    let mode = s.effective_view_mode(area_w);
    let groups = s.build_groups(mode);
    let flat: Vec<FileEntry> = groups.iter().flat_map(|g| g.items.iter().cloned()).collect();
    *s.last_flat.borrow_mut() = flat.clone();

    let headroom = TOP_UNDER + if tabbed { 52.0 } else { 0.0 };
    let dock_up = s.picker.active() || (!s.sel.is_empty() && !s.quick.shown) || !s.query.is_empty() || s.can_paste();
    let footroom = if dock_up { 76.0 + RIM } else { RIM };

    let mut root = window::ground(&s.kit);
    root = root.child(views::render_main_area(s, main_x, 0.0, area_w, h, &groups, headroom, footroom));

    if tabbed {
        root = root.child(render_tab_strip(s, main_x + rim, TOP_UNDER, area_w - 2.0 * rim));
    }
    if detailed {
        root = root.child(views::render_info_sheet(s, w - sheet_w - RIM, TOP_UNDER, sheet_w, (h - TOP_UNDER - RIM).max(120.0), &groups));
    }
    if let Some(bar) = views::render_bottom_island(s, main_x, area_w, h, &groups) {
        root = root.child(bar);
    }
    root = root.child(render_topbar(s, main_x, main_w, max, pinned, drawer, rim));
    if nav_shown {
        root = root.child(sidebar::render_sidebar(s, w, h, drawer));
    }
    if let Some(ql) = quicklook::render_quicklook(s, w, h, &flat) {
        root = root.child(ql);
    }
    if let Some(tr) = dialogs::render_transfers(s, w, h, dock_up) {
        root = root.child(tr);
    }
    if let Some(m) = dialogs::render_menu(s, w, h) { root = root.child(m); }
    if let Some(p) = dialogs::render_prompt(s, w) { root = root.child(p); }
    if let Some(c) = dialogs::render_confirm(s, w) { root = root.child(c); }
    if let Some(b) = dialogs::render_batch_rename(s, w, h) { root = root.child(b); }
    if let Some(cf) = dialogs::render_conflict(s, w) { root = root.child(cf); }
    if let Some(pr) = dialogs::render_props(s, w) { root = root.child(pr); }
    if let Some(sp) = dialogs::render_space(s, w, h) { root = root.child(sp); }
    if let Some(toast) = window::toast(&s.kit, main_x + rim) {
        if dock_up {
            root = root.child(el().pin(Some(0.0), Some(0.0), Some(0.0), Some(72.0)).child(toast));
        } else {
            root = root.child(toast);
        }
    }
    window::edges(root)
}

fn render_topbar(s: &App, main_x: f32, main_w: f32, max: bool, pinned: bool, drawer: bool, rim: f32) -> El {
    let t = &s.theme;
    let slim = main_w < 620.0;
    let mut lead = row().gap(4.0).center_y();
    if !pinned || drawer {
        lead = lead.child(Button::sign("sidebar", say("Places  ·  F9")).size(36.0).on(drawer && s.drawer_open).go(s, "tb-side", |s, _| s.toggle_nav()));
    }
    let can_back = s.pos > 0;
    let can_fwd = s.pos + 1 < s.hist.len();
    let mut back_b = Button::sign("back", say("Back  ·  Alt+←")).size(36.0).go(s, "tb-back", |s, tx| s.run_action("back", tx));
    if !can_back { back_b = back_b.opacity(0.35); }
    lead = lead.child(back_b);
    if !slim {
        let mut fwd_b = Button::sign("forward", say("Forward  ·  Alt+→")).size(36.0).go(s, "tb-fwd", |s, tx| s.run_action("forward", tx));
        if !can_fwd { fwd_b = fwd_b.opacity(0.35); }
        lead = lead.child(fwd_b);
    }

    let tight = main_w < 520.0;
    let path_widget = if s.path_editing {
        el().h(36.0)
            .grow(1.0)
            .min_w(0.0)
            .px(12.0)
            .radius(18.0)
            .fill(t.ink(0.08))
            .border(1.5, t.accent.alpha(0.7))
            .center_y()
            .child(
                nakar_kit::parts::input(t, "path-edit", &s.path_edit, "", false)
                    .on_edit(edit_access(|s: &mut App| &mut s.path_edit))
                    .on_submit(|s: &mut App, tx: &mut Tx| {
                        let txt = s.path_edit.text.clone();
                        s.path_editing = false;
                        s.open_typed_path(&txt, tx);
                    }),
            )
    } else {
        let crumbs = s.breadcrumbs();
        let mut cr_row = row().gap(2.0).center_y().min_w(0.0).shrink();
        let keep = if main_w < 780.0 { 1 } else if slim { 2 } else { 4 };
        let start = crumbs.len().saturating_sub(keep);
        if start > 0 && main_w >= 540.0 {
            cr_row = cr_row.child(icon("more", 15.0, t.muted));
        }
        for (i, (lbl, path)) in crumbs.iter().enumerate().skip(start) {
            let last = i + 1 == crumbs.len();
            if i > start {
                cr_row = cr_row.child(icon("chev", 12.0, t.muted).rotate(-std::f32::consts::FRAC_PI_2));
            }
            let p_go = path.clone();
            cr_row = cr_row.child(
                el().px(if tight { 2.0 } else { 6.0 }).py(2.0).radius(8.0)
                    .min_w(0.0)
                    .shrink()
                    .hover(if last { t.ink(0.0) } else { t.ink(0.09) })
                    .cursor(if last { Cursor::Default } else { Cursor::Pointer })
                    .on_press(move |s: &mut App, tx: &mut Tx| {
                        if !last { s.navigate(&p_go, false, tx); }
                    })
                    .child(
                        text(lbl.clone())
                            .font(if last { title_font(s, 14.5) } else { font(13.5, 520.0) })
                            .color(if last { t.text } else { t.muted })
                            .truncate()
                            .min_w(0.0)
                            .shrink(),
                    ),
            );
        }
        let mut col_p = col()
            .grow(1.0)
            .min_w(0.0)
            .shrink()
            .px(if tight { 0.0 } else { 4.0 })
            .cursor(Cursor::Text)
            .on_press(|s: &mut App, tx: &mut Tx| {
                s.path_editing = true;
                s.path_edit.text = if s.in_virtual() { s.places.home.clone() } else { s.dir.clone() };
                tx.focus("path-edit", false);
            })
            .child(cr_row);
        if !s.in_start() && !tight {
            col_p = col_p.child(quiet(t, s.status_text()).truncate().min_w(0.0).shrink());
        }
        col_p
    };

    let search_w = if tight {
        96.0
    } else {
        (main_w * 0.28).clamp(110.0, 230.0)
    };
    let hint = if tight {
        say("Search")
    } else if s.in_virtual() || s.in_trash() {
        say("Search here")
    } else {
        say("Search here and subfolders")
    };
    let search_box = boxed(
        t,
        "search",
        nakar_kit::parts::input(t, "files-search", &s.query_edit, &hint, false)
            .on_edit(edit_access(|s: &mut App| {
                s.schedule_search();
                &mut s.query_edit
            })),
    )
    .w(search_w)
    .h(36.0);

    let mut tools = row().gap(4.0).center_y().child(search_box);
    if !slim {
        let mut new_b = Button::sign("plus", say("New")).size(36.0).go(s, "tb-new", |s, _| {
            if s.writable() { s.open_new_menu(); }
        });
        if !s.writable() { new_b = new_b.opacity(0.35); }
        tools = tools.child(new_b);
    }
    if s.in_trash() && !s.entries.is_empty() {
        let empty_b = if slim {
            Button::sign("trash", say("Empty Trash")).size(36.0).danger()
        } else {
            Button::word(say("Empty")).size(34.0).danger()
        };
        tools = tools.child(empty_b.go(s, "tb-empty", |s, tx| s.run_action("empty", tx)));
    }
    if main_w >= 420.0 {
        let cur_mode = s.effective_view_mode(main_w);
        let ic = match cur_mode { "list" => "list", "columns" => "columns", _ => "grid" };
        let mut looks_b = Button::sign(ic, say("View and sort  ·  Ctrl+Shift+L")).size(36.0).go(s, "tb-looks", |s, _| {
            if !s.in_start() { s.open_looks_menu(); }
        });
        if s.in_start() { looks_b = looks_b.opacity(0.35); }
        tools = tools.child(looks_b);
    }
    if main_w >= 760.0 && s.last_w.get() >= 1080.0 {
        let mut info_b = Button::sign("info", say("Details  ·  Ctrl+Shift+I"))
            .size(36.0)
            .on(!s.in_start() && s.prefs.details)
            .go(s, "tb-info", |s, tx| {
                if !s.in_start() { s.run_action("details", tx); }
            });
        if s.in_start() { info_b = info_b.opacity(0.35); }
        tools = tools.child(info_b);
    }
    tools = tools.child(Button::sign("more", say("More")).size(36.0).go(s, "tb-more", |s, _| s.open_more_menu()));
    tools = tools.child(window::buttons(s, main_w < 460.0, max, |_, tx| tx.quit()));

    row()
        .key("topbar")
        .absolute(main_x + rim, 0.0)
        .w(main_w - 2.0 * rim)
        .h(TOP_UNDER)
        .gap(if tight { 4.0 } else { 8.0 })
        .center_y()
        .window_drag()
        .child(lead)
        .child(path_widget)
        .child(tools)
}

fn render_tab_strip(s: &App, x: f32, y: f32, w: f32) -> El {
    let t = &s.theme;
    let n = s.tabs.len();
    let tw = ((w - 44.0 - (n as f32 * 4.0)) / n as f32).clamp(90.0, 260.0);
    let mut r = row().h(40.0).gap(4.0).center_y();
    for (i, tab) in s.tabs.iter().enumerate() {
        let on = i == s.cur_tab;
        let d = if on { &s.dir } else { &tab.dir };
        let lbl = s.places.label(d);
        let ic = s.places.icon(d);
        r = r.child(
            row()
                .key(format!("tab-{i}"))
                .size(tw, 34.0)
                .px(10.0)
                .gap(8.0)
                .center_y()
                .radius(14.0)
                .fill(if on { t.soft() } else { t.ink(0.05) })
                .hover(if on { t.soft() } else { t.ink(0.09) })
                .cursor(Cursor::Pointer)
                .on_press(move |s: &mut App, tx: &mut Tx| s.select_tab(i, tx))
                .child(icon(ic, 15.0, if on { t.accent_text } else { t.muted }))
                .child(text(lbl).font(font(13.0, if on { 640.0 } else { 520.0 })).color(if on { t.accent_text } else { t.text }).truncate().grow(1.0))
                .child(
                    el().size(20.0, 20.0).radius(10.0).hover(t.ink(0.12)).center()
                        .on_press(move |s: &mut App, tx: &mut Tx| s.close_tab(i, tx))
                        .child(icon("close", 11.0, t.muted)),
                ),
        );
    }
    r = r.child(Button::sign("plus", say("New tab")).size(34.0).go(s, "tab-add", |s, tx| s.new_tab(VIRTUAL_START, tx)));
    glass(t, 20.0, 0.88).key("tab-strip").absolute(x, y).w(w).h(42.0).px(6.0).center_y().child(r)
}

fn load_clipboard_file() -> (String, Vec<String>) {
    let Ok(text) = fs::read_to_string(engine::clipboard_file_path()) else {
        return (String::new(), Vec::new());
    };
    let Ok(v) = serde_json::from_str::<Value>(&text) else {
        return (String::new(), Vec::new());
    };
    let mode = v.get("mode").and_then(Value::as_str).unwrap_or("").to_string();
    let paths = str_arr(&v, "paths");
    (mode, paths)
}

fn parse_search_items(v: &Value, root: &str, home: &str, rel_meta: bool) -> Vec<FileEntry> {
    let Some(arr) = v.get("items").and_then(Value::as_array) else { return Vec::new() };
    arr.iter()
        .filter_map(|it| {
            let p = it.get("path").and_then(Value::as_str)?.to_string();
            let is_dir = it.get("dir").and_then(Value::as_bool).unwrap_or(false);
            let size = it.get("size").and_then(Value::as_u64).unwrap_or(0);
            let mtime = it.get("mtime").and_then(Value::as_i64).unwrap_or(0);
            let mut e = FileEntry::make(base_name(&p), p.clone(), is_dir, size, mtime);
            e.is_sub = true;
            e.meta = if rel_meta {
                let par = parent_dir(&p);
                let cut = if root == "/" { 1 } else { root.len() + 1 };
                par.get(cut..).unwrap_or(&par).to_string()
            } else {
                it.get("snip").and_then(Value::as_str).map_or_else(|| model::pretty_path(&parent_dir(&p), home), str::to_string)
            };
            Some(e)
        })
        .collect()
}

fn parse_conflicts(v: &Value) -> Vec<ConflictItem> {
    let Some(arr) = v.get("conflicts").and_then(Value::as_array) else { return Vec::new() };
    arr.iter()
        .map(|c| {
            let side = |k: &str| {
                let s = c.get(k);
                ConflictSide {
                    size: s.and_then(|x| x.get("size")).and_then(Value::as_i64).unwrap_or(-1),
                    mtime: s.and_then(|x| x.get("mtime")).and_then(Value::as_i64).unwrap_or(0),
                }
            };
            ConflictItem {
                src: c.get("src").and_then(Value::as_str).unwrap_or("").to_string(),
                name: c.get("name").and_then(Value::as_str).unwrap_or("").to_string(),
                is_dir: c.get("isDir").and_then(Value::as_bool).unwrap_or(false),
                same: c.get("same").and_then(Value::as_bool).unwrap_or(false),
                have: side("have"),
                incoming: side("new"),
            }
        })
        .collect()
}

fn str_arr(v: &Value, key: &str) -> Vec<String> {
    v.get(key)
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect())
        .unwrap_or_default()
}

fn pair_arr(v: &Value, key: &str) -> Vec<(String, String)> {
    v.get(key)
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|p| {
                    let xs = p.as_array()?;
                    Some((xs.first()?.as_str()?.to_string(), xs.get(1)?.as_str()?.to_string()))
                })
                .collect()
        })
        .unwrap_or_default()
}

impl App {
    fn default_empty() -> Self {
        Self {
            kit: Kit::default(),
            prefs: Prefs::default(),
            places: Places::load(),
            picker: PickerState::default(),
            dir_watcher: None,
            _block_mon: None,
            ql_video: None,
            ql_audio: None,
            dir: String::new(),
            hist: Vec::new(),
            pos: 0,
            tabs: Vec::new(),
            cur_tab: 0,
            closed_tabs: Vec::new(),
            pending_select: Vec::new(),
            drawer_open: false,
            query: String::new(),
            query_edit: TextEdit::new(""),
            query_gen: 0,
            search_seq: 0,
            searching: 0,
            find_kind: "",
            find_date: "",
            show_hidden: false,
            entries: Vec::new(),
            deep_entries: Vec::new(),
            deep_more: false,
            content_entries: Vec::new(),
            readable: true,
            writable_flag: true,
            sel: HashSet::new(),
            focus_path: String::new(),
            anchor_path: String::new(),
            parent_cache: HashMap::new(),
            last_click: None,
            path_editing: false,
            path_edit: TextEdit::new(""),
            pick_name_edit: TextEdit::new(""),
            clip_mode: String::new(),
            clip_paths: Vec::new(),
            drives: Vec::new(),
            busy_drive: String::new(),
            thumb_paths: HashMap::new(),
            thumb_asked: HashMap::new(),
            templates: Vec::new(),
            templates_dir: String::new(),
            folder_infos: HashMap::new(),
            folder_asked: HashSet::new(),
            transfers: Vec::new(),
            transfer_pids: HashMap::new(),
            next_transfer_key: 0,
            undo: UndoStack::default(),
            quick: QuickState::default(),
            menu: None,
            menu_last_pos: (120.0, 120.0),
            prompt: None,
            confirm: None,
            batch: None,
            conflict: None,
            props: None,
            space: None,
            last_w: std::cell::Cell::new(1400.0),
            last_h: std::cell::Cell::new(860.0),
            last_flat: std::cell::RefCell::new(Vec::new()),
        }
    }
}

fn keys(s: &mut App, ev: &KeyEvent, tx: &mut Tx) -> bool {
    s.handle_key(ev, tx)
}

fn leave(_s: &mut App, _tx: &mut Tx) -> CloseResponse {
    CloseResponse::Close
}

pub fn main() {
    let _ = (trash_dir, home_dir);
    let spec = AppSpec {
        on_key: Some(keys),
        ..AppSpec::new(say("Files"), (1400.0, 860.0), App::default_empty, view)
    };
    window::run("org.nakar.files", spec, App::new, leave);
}

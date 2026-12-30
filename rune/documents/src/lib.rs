//! Documents (`nakar app documents [FILE]`): Rune UI over `nakar documents listen`,
//! `nakar documents recent --watch`, `nakar documents join`, and `nakar files`.
//! Pure grouping, date bands, paper format, spreadsheet column letters, zoom stepping, word count,
//! cursor line/col, smart list Enter, Shift-snapped drawing, and accent-folded search live in Blood (`blood/nakar/documents.blood`).
#![deny(unsafe_code)]

mod bridge;
mod dialogs;
mod home;
mod model;
mod paper;
mod table;
mod writer;

use bridge::{ChooserReq, DocTalk, RecentWatcher};
use dialogs::{
    ConfirmAction, ConfirmButton, ConfirmDialog, MenuItem, MenuPopup, PromptDialog, PromptKind,
    SignPadDialog,
};
use home::HomeQuickLook;
use model::{
    DRAW_TOOLS, DocEntry, DocInfo, FormFieldItem, LinkItem, NoteItem, OutlineItem,
    Prefs, ReadingItem, SHAPE_TOOLS, SearchHit, ShelfBand, TABS, TOOL_COLORS, Trouble, band_title,
    base_name, day_start_ms, file_ext, file_stem, format_date, home_dir, human_size,
    paper_size_label, parent_dir, parse_hex_color, plural, pretty_path, tab_label, tool_is_colored,
    tool_is_thick, tool_label, xdg_dir,
};
use nakar_kit::{
    Kit, blood,
    parts::{Button, RIM, blank, boxed, font, glass, icon, input, quiet, segments, signs, title_font},
    window,
    words::{fill, say},
};
use paper::PaperState;
use rune::{
    AppSpec, CloseResponse, Cursor, Cx, El, Key, KeyEvent, TextEdit, Tx, col, edit_access,
    el, row, text,
};
use serde_json::{Value, json};
use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
    env,
    ops::{Deref, DerefMut},
    time::{Duration, Instant},
};
use table::TableState;
use writer::WriterState;

pub const TOP_UNDER: f32 = 44.0 + 2.0 * RIM;

#[derive(Clone)]
enum PendingGuard {
    OpenFile(String, Option<String>),
    NewText,
    GoHome,
    OpenOffice,
    Reload,
    Quit,
}

pub struct App {
    kit: Kit<App>,
    pub prefs: Prefs,
    home_dir_str: String,

    talk: Option<DocTalk>,
    _recent: Option<RecentWatcher>,

    // Top-level mode
    pub mode: &'static str, // "home" | "open"
    pub fresh: bool,
    pub marking: bool,
    pub arranging: bool,
    pub full: bool,
    pub showing: bool,
    pub tab: &'static str, // "all" | "pdf" | "text" | "sheet" | "slides" | "star"
    pub tool: String,

    // Start page state
    pub recent_all: Vec<DocEntry>,
    pub recent_ready: bool,
    pub home_query: String,
    pub home_sel: HashSet<String>,
    pub home_focus: String,
    home_anchor: String,
    home_last_click: Option<(String, Instant)>,
    pub cover_thumbs: HashMap<String, String>,
    cover_asked: HashSet<String>,
    pub sheet_previews: HashMap<String, String>,
    pub quick: HomeQuickLook,

    // Open document state
    pub doc_file: String,
    pub doc_password: String,
    pub doc_info: Option<DocInfo>,
    pub doc_loading: bool,
    pub doc_converting: bool,
    pub doc_trouble: Option<Trouble>,
    pub doc_epoch: u64,
    pub doc_stamps: HashMap<usize, u64>,
    pub outline: Vec<OutlineItem>,
    pub notes: Vec<NoteItem>,
    pub fields: Vec<FormFieldItem>,
    pub doc_undoable: bool,
    pub doc_redoable: bool,
    pub doc_dirty: bool,
    pub doc_saving: bool,
    pub mine_overwrite: bool,
    pub unsign_accepted: String,
    last_broke_at: Option<Instant>,

    // Search (shared search bar in TopBar)
    pub search_edit: TextEdit,
    pub doc_query: String,
    pub doc_hits: Vec<SearchHit>,
    pub doc_hit: i32,
    pub doc_searching: bool,
    search_job: u64,
    search_gen: u64,

    // Sub-views
    pub paper: PaperState,
    pub table: TableState,
    pub writer: WriterState,

    // Newly created derived file banner
    pub made_path: String,
    made_gen: u64,

    // Overlays
    pub menu: Option<MenuPopup>,
    pub prompt: Option<PromptDialog>,
    pub confirm: Option<ConfirmDialog>,
    pub sign_pad: Option<SignPadDialog>,
    pending_guard: Option<PendingGuard>,
    pending_combo_field: Option<(String, Vec<String>)>,

    pub last_w: Cell<f32>,
    pub last_h: Cell<f32>,
    pub sized: Cell<bool>,
    pub prev_w: Cell<f32>,
    last_home_flat: RefCell<Vec<String>>,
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
        Self {
            kit: Kit::default(),
            prefs: Prefs::default(),
            home_dir_str: home_dir(),
            talk: None,
            _recent: None,
            mode: "home", // untranslated
            fresh: false,
            marking: false,
            arranging: false,
            full: false,
            showing: false,
            tab: "all", // untranslated
            tool: String::new(),
            recent_all: Vec::new(),
            recent_ready: false,
            home_query: String::new(),
            home_sel: HashSet::new(),
            home_focus: String::new(),
            home_anchor: String::new(),
            home_last_click: None,
            cover_thumbs: HashMap::new(),
            cover_asked: HashSet::new(),
            sheet_previews: HashMap::new(),
            quick: HomeQuickLook::default(),
            doc_file: String::new(),
            doc_password: String::new(),
            doc_info: None,
            doc_loading: false,
            doc_converting: false,
            doc_trouble: None,
            doc_epoch: 0,
            doc_stamps: HashMap::new(),
            outline: Vec::new(),
            notes: Vec::new(),
            fields: Vec::new(),
            doc_undoable: false,
            doc_redoable: false,
            doc_dirty: false,
            doc_saving: false,
            mine_overwrite: false,
            unsign_accepted: String::new(),
            last_broke_at: None,
            search_edit: TextEdit::new(""),
            doc_query: String::new(),
            doc_hits: Vec::new(),
            doc_hit: -1,
            doc_searching: false,
            search_job: 0,
            search_gen: 0,
            paper: PaperState::new(),
            table: TableState::new(),
            writer: WriterState::default(),
            made_path: String::new(),
            made_gen: 0,
            menu: None,
            prompt: None,
            confirm: None,
            sign_pad: None,
            pending_guard: None,
            pending_combo_field: None,
            last_w: Cell::new(1320.0),
            last_h: Cell::new(860.0),
            sized: Cell::new(false),
            prev_w: Cell::new(0.0),
            last_home_flat: RefCell::new(Vec::new()),
        }
    }

    fn new(handle: rune::AppHandle<App>) -> Self {
        let mut app = Self::default_empty();
        app.prefs = Prefs::load();
        app.kit.handle = Some(handle.clone());
        app.talk = Some(DocTalk::new(handle.clone()));
        app._recent = Some(RecentWatcher::spawn(handle.clone()));

        let initial = env::var("NAKAR_FILE")
            .ok()
            .filter(|s| !s.is_empty())
            .or_else(|| env::args().nth(1).filter(|s| !s.is_empty() && !s.starts_with('-')))
            .unwrap_or_default();
        if !initial.is_empty() {
            app.mode = "open"; // untranslated
            app.doc_file = initial;
            app.doc_load();
        }
        app
    }

    pub fn is_paged(&self) -> bool {
        self.mode == "open" && self.doc_info.as_ref().is_some_and(|i| i.kind == "pdf")
    }

    pub fn is_sheeted(&self) -> bool {
        self.mode == "open" && self.doc_info.as_ref().is_some_and(|i| i.kind == "sheet")
    }

    pub fn is_texted(&self) -> bool {
        self.mode == "open" && (self.fresh || self.doc_info.as_ref().is_some_and(|i| i.kind == "text"))
    }

    pub fn is_filling(&self) -> bool {
        self.is_paged() && !self.fields.is_empty() && self.tool.is_empty() && !self.arranging
    }

    pub fn can_edit(&self) -> bool {
        self.doc_info.as_ref().is_some_and(|i| i.can_edit)
    }

    pub fn is_dirty(&self) -> bool {
        if self.is_texted() { self.writer.dirty } else { self.doc_dirty }
    }

    pub fn doc_name(&self) -> String {
        if self.doc_file.is_empty() { String::new() } else { base_name(&self.doc_file) }
    }

    pub fn doc_folder(&self) -> String {
        if !self.doc_file.is_empty() {
            parent_dir(&self.doc_file)
        } else {
            xdg_dir("XDG_DOCUMENTS_DIR", "Documents") // untranslated
        }
    }

    pub fn notice(&mut self, msg: String, bad: bool) {
        if msg.is_empty() { return; }
        let mut chars = msg.chars();
        let cap = match chars.next() {
            Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
            None => msg,
        };
        self.kit.notice(cap, bad);
    }

    fn update_title(&self, tx: &mut Tx) {
        let title = if self.mode == "open" && !self.doc_file.is_empty() {
            fill("%1 · Documents", &[&self.doc_name()])
        } else if self.fresh {
            say("New text · Documents")
        } else {
            say("Documents")
        };
        tx.set_title(title);
    }

    // ── Start page data & events ──
    pub fn on_recent_items(&mut self, items: Vec<DocEntry>) {
        self.recent_ready = true;
        for e in &items {
            if !self.sheet_previews.contains_key(&e.path) {
                let prev = bridge::read_sheet_preview(&e.path, &e.suffix);
                if !prev.is_empty() {
                    self.sheet_previews.insert(e.path.clone(), prev);
                }
            }
            if !self.cover_asked.contains(&e.path) && matches!(e.group, "pdf" | "slides") {
                self.cover_asked.insert(e.path.clone());
                if let Some(h) = self.kit.handle.clone() {
                    bridge::request_cover_thumb(e.path.clone(), h);
                }
            }
        }
        self.recent_all = items;
    }

    pub fn on_cover_thumb(&mut self, path: String, img: String) {
        self.cover_thumbs.insert(path, img);
    }

    pub fn on_quick_peek(&mut self, path: String, name: String, v: Value) {
        if !self.quick.open || self.quick.path != path {
            return;
        }
        self.quick.loading = false;
        self.quick.name = name;
        self.quick.ok = v.get("ok").and_then(Value::as_bool).unwrap_or(false);
        self.quick.kind = v.get("kind").and_then(Value::as_str).unwrap_or("").to_string();
        self.quick.image = v.get("image").and_then(Value::as_str).unwrap_or("").to_string();
        self.quick.pages = v.get("pages").and_then(Value::as_u64).unwrap_or(0);
        self.quick.text = v.get("text").and_then(Value::as_str).unwrap_or("").to_string();
        self.quick.msg = v.get("msg").and_then(Value::as_str).unwrap_or("").to_string();
    }

    pub fn build_home_shelf(&self) -> (Vec<ReadingItem>, Vec<ShelfBand>) {
        let q = self.home_query.trim();
        let tab = self.tab;
        let list: Vec<DocEntry> = self
            .recent_all
            .iter()
            .filter(|e| {
                let tab_ok = match tab {
                    "all" => true,
                    "star" => self.prefs.is_starred(&e.path),
                    other => e.group == other,
                };
                if !tab_ok {
                    return false;
                }
                q.is_empty() || blood::docs_find_folded(&e.name, q, 0).is_some()
            })
            .cloned()
            .collect();

        let mut reading: Vec<ReadingItem> = self
            .recent_all
            .iter()
            .filter_map(|e| {
                let p = self.prefs.places.get(&e.path)?;
                (p.of > 1 && p.page > 0 && !p.end).then(|| ReadingItem {
                    entry: e.clone(),
                    page: p.page,
                    of: p.of,
                })
            })
            .collect();
        reading.sort_by_key(|r| {
            std::cmp::Reverse(self.prefs.places.get(&r.entry.path).map_or(0, |p| p.t))
        });
        reading.truncate(6);

        let bands = if !q.is_empty() || tab == "star" {
            if list.is_empty() {
                Vec::new()
            } else {
                vec![ShelfBand { title: String::new(), items: list }]
            }
        } else {
            let day = day_start_ms();
            let mut buckets: [Vec<DocEntry>; 5] = Default::default();
            for e in list {
                let b = blood::docs_date_band(e.when, day).clamp(0, 4) as usize;
                buckets[b].push(e);
            }
            buckets
                .into_iter()
                .enumerate()
                .filter(|(_, items)| !items.is_empty())
                .map(|(i, items)| ShelfBand { title: band_title(i as i32), items })
                .collect()
        };

        (reading, bands)
    }

    pub fn forget_place(&mut self, path: &str) {
        self.prefs.places.remove(path);
        self.prefs.save();
    }

    pub fn on_home_card_click(&mut self, path: &str, ctrl: bool, shift: bool, tx: &mut Tx) {
        let now = Instant::now();
        if !ctrl && !shift
            && let Some((lp, at)) = &self.home_last_click
            && lp == path
            && now.duration_since(*at).as_millis() < 420
        {
            self.home_last_click = None;
            self.open_file(path, None, tx);
            return;
        }
        self.home_last_click = Some((path.to_string(), now));
        if ctrl {
            if !self.home_sel.remove(path) {
                self.home_sel.insert(path.to_string());
            }
            self.home_focus = path.to_string();
            self.home_anchor = path.to_string();
        } else if shift && !self.home_anchor.is_empty() {
            let flat = self.last_home_flat.borrow();
            if let (Some(a), Some(b)) = (
                flat.iter().position(|x| x == &self.home_anchor),
                flat.iter().position(|x| x == path),
            ) {
                self.home_sel = flat[a.min(b)..=a.max(b)].iter().cloned().collect();
            }
            self.home_focus = path.to_string();
        } else {
            self.home_sel.clear();
            self.home_sel.insert(path.to_string());
            self.home_focus = path.to_string();
            self.home_anchor = path.to_string();
        }
    }

    pub fn on_home_card_menu(&mut self, path: &str, x: f32, y: f32) {
        if !self.home_sel.contains(path) {
            self.home_sel.clear();
            self.home_sel.insert(path.to_string());
        }
        self.home_focus = path.to_string();
        let one = self.home_sel.len() == 1;
        let paths: Vec<String> = self.home_sel.iter().cloned().collect();
        let all_star = !paths.is_empty() && paths.iter().all(|p| self.prefs.is_starred(p));
        let all_pdf = paths.len() > 1 && paths.iter().all(|p| file_ext(p) == "pdf");
        let mut m = Vec::new();
        if one {
            m.push(MenuItem::act(say("Open"), "docs", "open").key(say("Enter")));
            m.push(MenuItem::act(say("Quick look"), "eye", "look").key(say("Space")));
        }
        if all_pdf {
            m.push(MenuItem::act(say("Merge into a PDF…"), "merge", "join"));
        }
        m.push(MenuItem::sep());
        m.push(MenuItem::act(
            if all_star { say("Remove from favorites") } else { say("Favorite") },
            "star",
            "star",
        ).key("Ctrl+D"));
        m.push(MenuItem::act(say("Copy"), "copy", "copyFile").key("Ctrl+C"));
        if one {
            m.push(MenuItem::act(say("Rename"), "rename", "rename").key("F2"));
            m.push(MenuItem::act(say("Show in folder"), "folder", "reveal"));
        }
        m.push(MenuItem::sep());
        m.push(MenuItem::act(say("Move to Trash"), "trash", "trash").key(say("Del")).danger());
        self.menu = Some(MenuPopup::new(x, y, m));
    }

    pub fn open_home_menu(&mut self, x: f32, y: f32) {
        let mut m = self.create_menu_items();
        m.push(MenuItem::sep());
        m.push(MenuItem::act(say("Larger"), "plus", "zoomIn").key("Ctrl++"));
        m.push(MenuItem::act(say("Smaller"), "minus", "zoomOut").key("Ctrl+−"));
        self.menu = Some(MenuPopup::new(x, y, m));
    }

    fn create_menu_items(&self) -> Vec<MenuItem> {
        vec![
            MenuItem::act(say("Open document…"), "folder", "pick").key("Ctrl+O"),
            MenuItem::act(say("Write a text document"), "rename", "newText").key("Ctrl+N"),
            MenuItem::act(say("Merge files into a PDF…"), "merge", "join"),
        ]
    }

    // ── Opening, closing, saving, guard ──
    fn run_guarded(&mut self, next: PendingGuard, tx: &mut Tx) {
        self.close_popups_and_commit();
        if !self.is_dirty() {
            self.exec_guarded(next, tx);
            return;
        }
        self.pending_guard = Some(next);
        let sub = if self.fresh {
            say("This text has not been saved to a file yet.")
        } else {
            fill("\"%1\" has unsaved changes.", &[&self.doc_name()])
        };
        self.confirm = Some(ConfirmDialog {
            title: say("SAVE CHANGES?"),
            body: sub,
            buttons: vec![
                ConfirmButton { label: say("CANCEL"), filled: false, danger: false, action: ConfirmAction::Close },
                ConfirmButton { label: say("DON'T SAVE"), filled: false, danger: true, action: ConfirmAction::GuardDrop },
                ConfirmButton { label: say("SAVE"), filled: true, danger: false, action: ConfirmAction::GuardSave },
            ],
            enter_action: ConfirmAction::GuardSave,
        });
    }

    fn exec_guarded(&mut self, next: PendingGuard, tx: &mut Tx) {
        match next {
            PendingGuard::OpenFile(p, pass) => self.open_file_now(&p, pass, tx),
            PendingGuard::NewText => self.new_text_now(tx),
            PendingGuard::GoHome => self.go_home_now(tx),
            PendingGuard::OpenOffice => {
                if !self.doc_file.is_empty() {
                    bridge::spawn_external("soffice", &[self.doc_file.clone()]); // untranslated
                }
            }
            PendingGuard::Reload => self.doc_load(),
            PendingGuard::Quit => {
                self.keep_place();
                tx.quit();
            }
        }
    }

    pub fn open_file(&mut self, path: &str, pass: Option<String>, tx: &mut Tx) {
        if path.is_empty() {
            return;
        }
        self.run_guarded(PendingGuard::OpenFile(path.to_string(), pass), tx);
    }

    fn open_file_now(&mut self, path: &str, pass: Option<String>, tx: &mut Tx) {
        self.keep_place();
        self.reset_open_state(tx);
        self.mode = "open"; // untranslated
        self.quick.open = false;
        if path != self.doc_file {
            self.doc_password.clear();
        }
        self.doc_file = path.to_string();
        if let Some(pw) = pass {
            self.doc_password = pw;
        }
        bridge::spawn_detached(&["recent".into(), "add".into(), path.to_string(), "documents".into()]); // untranslated
        self.update_title(tx);
        self.doc_load();
    }

    fn new_text_now(&mut self, tx: &mut Tx) {
        self.keep_place();
        self.reset_open_state(tx);
        self.doc_close();
        self.fresh = true;
        self.mode = "open"; // untranslated
        self.writer.start("", false, 0, "");
        self.update_title(tx);
        tx.focus("writer-edit", false);
    }

    fn go_home_now(&mut self, tx: &mut Tx) {
        self.keep_place();
        self.reset_open_state(tx);
        self.doc_close();
        self.mode = "home"; // untranslated
        self.update_title(tx);
    }

    fn reset_open_state(&mut self, tx: &mut Tx) {
        self.marking = false;
        self.arranging = false;
        self.fresh = false;
        if self.showing {
            self.stop_show(tx);
        }
        self.tool.clear();
        self.doc_query.clear();
        self.search_edit.text.clear();
        self.doc_hits.clear();
        self.doc_hit = -1;
        self.doc_searching = false;
        self.paper.clear_all();
    }

    fn doc_close(&mut self) {
        if let Some(talk) = self.talk.as_mut() {
            talk.stop();
        }
        self.doc_file.clear();
        self.doc_password.clear();
        self.doc_info = None;
        self.doc_trouble = None;
        self.doc_loading = false;
        self.doc_converting = false;
        self.outline.clear();
        self.notes.clear();
        self.fields.clear();
        self.doc_dirty = false;
        self.doc_undoable = false;
        self.doc_redoable = false;
        self.doc_stamps.clear();
    }

    pub fn doc_load(&mut self) {
        let f = self.doc_file.clone();
        if f.is_empty() {
            return;
        }
        self.doc_loading = true;
        self.doc_converting = false;
        self.doc_trouble = None;
        let mut opts = json!({"path": f});
        if !self.doc_password.is_empty() {
            opts["password"] = json!(self.doc_password);
        }
        if let Some(talk) = self.talk.as_mut() {
            talk.ask("open", opts, move |v, s, tx| { // untranslated
                if s.doc_file != f {
                    return;
                }
                s.doc_loading = false;
                s.doc_converting = false;
                if v.get("ok").and_then(Value::as_bool) != Some(true) {
                    let code = v.get("code").and_then(Value::as_str).unwrap_or("");
                    let err = v.get("error").and_then(Value::as_str).unwrap_or("");
                    s.doc_info = None;
                    s.doc_trouble = Some(Trouble::from_err(code, err, !s.doc_password.is_empty()));
                    if code == "password" {
                        s.ask_password(tx);
                    }
                    return;
                }
                let info = DocInfo::from_json(&v);
                s.doc_undoable = v.get("undo").and_then(Value::as_bool).unwrap_or(false);
                s.doc_redoable = v.get("redo").and_then(Value::as_bool).unwrap_or(false);
                s.doc_dirty = v.get("dirty").and_then(Value::as_bool).unwrap_or(false);
                s.outline.clear();
                s.notes.clear();
                s.fields.clear();
                s.doc_stamps.clear();
                s.doc_epoch += 1;
                s.paper.clear_all();
                let kind = info.kind.clone();
                let has_outline = info.has_outline;
                let recovered = info.recovered;
                let signed = info.signed;
                let has_form = info.has_form;
                let can_edit = info.can_edit;
                let initial_text = info.text.clone();
                let read_only = info.read_only;
                let sort_k = info.sort_kind(&f);
                s.doc_info = Some(info);

                if kind == "text" {
                    let at = s.prefs.places.get(&f).map_or(0, |p| p.at);
                    let rec = s.writer.start(&initial_text, read_only, at, &f);
                    if rec {
                        s.notice(say("Recovered unsaved changes"), false);
                    }
                    tx.focus("writer-edit", false);
                } else if kind == "sheet" {
                    let sh = s.prefs.places.get(&f).map_or(0, |p| p.sheet);
                    s.table_show(sh);
                } else {
                    // Restore PDF reading progress
                    let saved = s.prefs.places.get(&f).cloned().unwrap_or_default();
                    s.paper.pairs = saved.pairs;
                    s.paper.cover = saved.cover;
                    s.paper.fit = if !saved.fit.is_empty() {
                        saved.fit
                    } else if sort_k == "slides" {
                        "page".into() // untranslated
                    } else {
                        "auto".into() // untranslated
                    };
                    if saved.free > 0.05 {
                        s.paper.free = saved.free;
                    }
                    if !s.sized.get() {
                        s.paper.pending_jump = Some((saved.page, saved.f));
                    }
                    s.paper_go_to(saved.page, saved.f);
                    if has_outline {
                        let ep = s.doc_epoch;
                        if let Some(talk) = s.talk.as_mut() {
                            talk.ask("index", json!({}), move |ov, s2, _| { // untranslated
                                if s2.doc_epoch != ep { return; }
                                if let Some(arr) = ov.get("items").and_then(Value::as_array) {
                                    s2.outline = arr
                                        .iter()
                                        .map(|it| OutlineItem {
                                            title: it.get("t").and_then(Value::as_str).unwrap_or("").to_string(),
                                            depth: it.get("d").and_then(Value::as_u64).unwrap_or(0) as usize,
                                            page: it.get("page").and_then(Value::as_u64).unwrap_or(0) as usize,
                                            y: it.get("y").and_then(Value::as_f64).unwrap_or(0.0),
                                        })
                                        .collect();
                                }
                            });
                        }
                    }
                    s.read_marks();
                    s.paper_request_visible();
                }

                if recovered {
                    s.notice(say("Recovered unsaved changes  ·  Ctrl+S to save"), false);
                } else if signed {
                    s.notice(say("Digitally signed: editing it will invalidate the signature"), false);
                } else if has_form && can_edit && !s.doc_dirty {
                    s.notice(say("This document is fillable: click the fields to type"), false);
                }
                s.update_title(tx);
            });
        }
    }

    pub fn read_marks(&mut self) {
        let ep = self.doc_epoch;
        if let Some(talk) = self.talk.as_mut() {
            talk.ask("marks", json!({}), move |v, s, _| { // untranslated
                if s.doc_epoch != ep || v.get("ok").and_then(Value::as_bool) != Some(true) {
                    return;
                }
                s.notes = v
                    .get("notes")
                    .and_then(Value::as_array)
                    .map(|a| a.iter().filter_map(NoteItem::from_json).collect())
                    .unwrap_or_default();
                s.fields = v
                    .get("fields")
                    .and_then(Value::as_array)
                    .map(|a| a.iter().filter_map(FormFieldItem::from_json).collect())
                    .unwrap_or_default();
            });
        }
    }

    pub fn doc_change(&mut self, ops: Vec<Value>) {
        if !self.can_edit() {
            let msg = if self.doc_info.as_ref().is_some_and(|i| i.office) {
                say("This is a preview: open it in LibreOffice to edit")
            } else {
                say("This PDF does not allow edits")
            };
            self.notice(msg, true);
            return;
        }
        self.doc_step("change", json!({"ops": ops})); // untranslated
    }

    fn doc_step(&mut self, what: &str, opts: Value) {
        if let Some(talk) = self.talk.as_mut() {
            talk.ask(what, opts, move |v, s, _| {
                if v.get("ok").and_then(Value::as_bool) == Some(true) {
                    s.settle_change(&v);
                } else {
                    let err = v.get("error").and_then(Value::as_str).unwrap_or("");
                    s.notice(if err.is_empty() { say("Operation failed") } else { err.to_string() }, true);
                }
            });
        }
    }

    fn settle_change(&mut self, v: &Value) {
        self.doc_undoable = v.get("undo").and_then(Value::as_bool).unwrap_or(false);
        self.doc_redoable = v.get("redo").and_then(Value::as_bool).unwrap_or(false);
        self.doc_dirty = v.get("dirty").and_then(Value::as_bool).unwrap_or(false);
        if let Some(sizes_arr) = v.get("sizes").and_then(Value::as_array) {
            let sizes: Vec<[f64; 2]> = sizes_arr
                .iter()
                .filter_map(|p| {
                    let a = p.as_array()?;
                    Some([a.first()?.as_f64()?, a.get(1)?.as_f64()?])
                })
                .collect();
            let pages = v.get("pages").and_then(Value::as_u64).unwrap_or(sizes.len() as u64) as usize;
            if let Some(info) = self.doc_info.as_mut() {
                info.pages = pages;
                info.sizes = sizes;
            }
            self.doc_stamps.clear();
            self.doc_epoch += 1;
            self.paper.clear_renders();
            self.paper.texts.clear();
            self.paper.texts_asked.clear();
            self.paper.links.clear();
            self.paper.page_sel.retain(|&p| p < pages);
        } else if let Some(changed) = v.get("changed").and_then(Value::as_array) {
            for p_val in changed {
                if let Some(p) = p_val.as_u64().map(|x| x as usize) {
                    *self.doc_stamps.entry(p).or_insert(0) += 1;
                    self.paper.texts.remove(&p);
                    self.paper.texts_asked.remove(&p);
                }
            }
        }
        self.read_marks();
        self.paper_request_visible();
    }

    pub fn on_talk_event(&mut self, ev: &str, _tx: &mut Tx) {
        if ev == "converting" {
            self.doc_converting = true;
        } else if ev == "change" {
            if self.is_dirty() {
                self.confirm = Some(ConfirmDialog {
                    title: say("CHANGED ON DISK"),
                    body: fill("Another app saved \"%1\" while you had unsaved changes.", &[&self.doc_name()]),
                    buttons: vec![
                        ConfirmButton { label: say("RELOAD"), filled: false, danger: false, action: ConfirmAction::DiskReload },
                        ConfirmButton { label: say("KEEP MINE"), filled: true, danger: false, action: ConfirmAction::DiskKeep },
                    ],
                    enter_action: ConfirmAction::DiskKeep,
                });
            } else {
                self.keep_place();
                self.doc_load();
                self.notice(say("Reloaded: file changed on disk"), false);
            }
        }
    }

    pub fn on_talk_chunk(&mut self, id: u64, v: Value, _tx: &mut Tx) {
        if id != self.search_job {
            return;
        }
        if let Some(chunk) = v.get("chunk").and_then(Value::as_array) {
            let was_empty = self.doc_hits.is_empty();
            for item in chunk {
                self.doc_hits.push(SearchHit::from_json(item));
            }
            if was_empty && !self.doc_hits.is_empty() {
                let here = if self.is_paged() { self.current_page() } else { self.table.sheet };
                let idx = self
                    .doc_hits
                    .iter()
                    .position(|h| h.page.or(h.sheet).unwrap_or(0) >= here)
                    .unwrap_or(0);
                self.go_doc_hit(idx as i32);
            }
        }
    }

    pub fn on_talk_exited(&mut self, had_pending: bool, _tx: &mut Tx) {
        if let Some(talk) = self.talk.as_mut() {
            talk.clear_dead();
        }
        if !had_pending || self.doc_file.is_empty() || self.doc_trouble.is_some() || self.doc_loading {
            return;
        }
        if self.is_texted() {
            return;
        }
        let recently = self.last_broke_at.is_some_and(|t| t.elapsed() < Duration::from_secs(20));
        if recently {
            self.doc_trouble = Some(Trouble::from_err("broken", "", false)); // untranslated
        } else {
            self.last_broke_at = Some(Instant::now());
            self.doc_load();
        }
    }

    pub fn keep_place(&mut self) {
        if self.mode != "open" || self.doc_file.is_empty() || self.doc_info.is_none() {
            return;
        }
        let mut rec = self.prefs.places.get(&self.doc_file).cloned().unwrap_or_default();
        rec.t = bridge::now_ms();
        if self.is_paged() {
            let pages = self.doc_info.as_ref().map_or(0, |i| i.pages);
            let m = self.paper_metrics();
            let row_idx = m.current_row(self.paper.scroll_y, self.last_h.get());
            let page = m.rows.get(row_idx).map_or(0, |r| r.a);
            let at_end = self.paper.scroll_y >= m.content_h - self.last_h.get() - 4.0
                || page + usize::from(m.rows.get(row_idx).is_some_and(|r| r.b.is_some())) >= pages.saturating_sub(1);
            rec.page = page;
            rec.of = pages;
            rec.end = at_end;
            rec.fit = self.paper.fit.clone();
            rec.free = (self.paper.free * 1000.0).round() / 1000.0;
            rec.pairs = self.paper.pairs;
            rec.cover = self.paper.cover;
        } else if self.is_sheeted() {
            rec.sheet = self.table.sheet;
        } else if self.is_texted() {
            rec.at = self.writer.edit.focus;
        }
        self.prefs.places.insert(self.doc_file.clone(), rec);
        self.prefs.trim_places();
        self.prefs.save();
    }

    fn note_made_file(&mut self, path: String) {
        self.made_path = path;
        self.made_gen += 1;
        let seq = self.made_gen;
        if let Some(h) = self.kit.handle.clone() {
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_secs(9));
                h.update(move |s, _| {
                    if s.made_gen == seq {
                        s.made_path.clear();
                    }
                });
            });
        }
    }

    // ── Search ──
    fn on_search_edited(&mut self) {
        let txt = self.search_edit.text.clone();
        if self.mode == "home" {
            self.home_query = txt;
            return;
        }
        self.search_gen += 1;
        let seq = self.search_gen;
        if let Some(h) = self.kit.handle.clone() {
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(180));
                h.update(move |s, _| {
                    if s.search_gen == seq {
                        let q = s.search_edit.text.clone();
                        s.trigger_doc_find(&q);
                    }
                });
            });
        }
    }

    pub fn trigger_doc_find(&mut self, q: &str) {
        if self.mode == "home" {
            self.home_query = q.to_string();
            return;
        }
        if self.is_texted() {
            self.writer.find(q);
            return;
        }
        if self.search_job > 0
            && let Some(talk) = self.talk.as_mut()
        {
            talk.cancel(self.search_job);
            self.search_job = 0;
        }
        self.doc_query = q.to_string();
        self.doc_hits.clear();
        self.doc_hit = -1;
        let trimmed = q.trim().to_string();
        self.doc_searching = !trimmed.is_empty();
        if trimmed.is_empty() {
            return;
        }
        let here = if self.is_paged() { self.current_page() } else { self.table.sheet };
        if let Some(talk) = self.talk.as_mut() {
            self.search_job = talk.ask_with_chunks("search", json!({"q": trimmed}), move |_v, s, _| { // untranslated
                s.doc_searching = false;
                s.search_job = 0;
                if s.doc_hit < 0 && !s.doc_hits.is_empty() {
                    let idx = s
                        .doc_hits
                        .iter()
                        .position(|h| h.page.or(h.sheet).unwrap_or(0) >= here)
                        .unwrap_or(0);
                    s.go_doc_hit(idx as i32);
                }
            });
        }
    }

    pub fn go_doc_hit(&mut self, idx: i32) {
        if self.doc_hits.is_empty() {
            return;
        }
        let n = self.doc_hits.len() as i32;
        self.doc_hit = idx.rem_euclid(n);
        let hit = self.doc_hits[self.doc_hit as usize].clone();
        if self.is_paged()
            && let Some(p) = hit.page
            && let Some(&b) = hit.boxes.first()
        {
            self.paper_reveal(p, b);
        } else if self.is_sheeted()
            && let Some(sh) = hit.sheet
        {
            self.table_go(sh, hit.row, hit.col);
        }
    }

    pub fn next_hit(&mut self, dir: i32) {
        if self.is_texted() {
            self.writer.next_hit(dir);
        } else if !self.doc_hits.is_empty() {
            let next = if self.doc_hit < 0 { 0 } else { self.doc_hit + dir };
            self.go_doc_hit(next);
        }
    }

    // ── Actions dispatch (`Actions.qml` parity) ──
    pub fn run_action(&mut self, order: &str, tx: &mut Tx) {
        if order.is_empty() {
            return;
        }
        let (name, arg) = match order.split_once(':') {
            Some((n, a)) => (n, a),
            None => (order, ""),
        };
        match name {
            "home" => self.run_guarded(PendingGuard::GoHome, tx),
            "pick" => self.action_pick(),
            "newText" => self.run_guarded(PendingGuard::NewText, tx),
            "tab" => {
                self.home_query.clear();
                self.search_edit.text.clear();
                self.home_sel.clear();
                self.tab = match arg {
                    "pdf" => "pdf",
                    "text" => "text",
                    "sheet" => "sheet",
                    "slides" => "slides",
                    "star" => "star",
                    _ => "all",
                };
            }
            "open" => {
                if let Some(p) = self.home_sel.iter().next().cloned() {
                    self.open_file(&p, None, tx);
                }
            }
            "look" => {
                if self.quick.open {
                    self.quick.open = false;
                } else if let Some(p) = self.home_sel.iter().next().cloned() {
                    self.quick = HomeQuickLook {
                        open: true,
                        path: p.clone(),
                        name: base_name(&p),
                        loading: true,
                        ..HomeQuickLook::default()
                    };
                    if let Some(h) = self.kit.handle.clone() {
                        bridge::quick_peek(p, h);
                    }
                }
            }
            "all" => {
                if self.mode == "home" {
                    self.home_sel = self.last_home_flat.borrow().iter().cloned().collect();
                } else if self.is_sheeted() {
                    if let Some((rows, cols)) = self.table_meta().map(|m| (m.rows, m.cols)) {
                        self.table.a = (0, 0);
                        self.table.b = (rows.saturating_sub(1), cols.saturating_sub(1));
                        self.table_request_summary();
                    }
                } else if self.arranging {
                    let pages = self.doc_info.as_ref().map_or(0, |i| i.pages);
                    self.paper.page_sel = (0..pages).collect();
                } else if self.is_paged() {
                    let p = self.current_page();
                    self.request_page_text(p);
                    if let Some(pt) = self.paper.texts.get(&p) {
                        self.paper.set_sel_ordered((p, 0), (p, pt.chars.len()));
                    }
                }
            }
            "join" => self.action_join(),
            "star" => {
                let paths = self.action_targets();
                if !paths.is_empty() {
                    let on = !paths.iter().all(|p| self.prefs.is_starred(p));
                    self.prefs.set_starred(&paths, on);
                    self.prefs.save();
                    self.notice(say(if on { "Added to favorites" } else { "Removed from favorites" }), false);
                }
            }
            "trash" => {
                let paths: Vec<String> = self.home_sel.iter().cloned().collect();
                if paths.is_empty() { return; }
                let Some(h) = self.kit.handle.clone() else { return };
                let mut args = vec!["trash".into()]; // untranslated
                args.extend(paths.clone());
                bridge::run_files_cmd(args, h, move |v, s, _| {
                    let ok = v.get("ok").and_then(Value::as_bool) == Some(true);
                    if ok {
                        s.recent_all.retain(|e| !paths.contains(&e.path));
                        s.home_sel.clear();
                        let msg = if paths.len() == 1 {
                            fill("%1 document moved to Trash", &["1"])
                        } else {
                            fill("%1 documents moved to Trash", &[&paths.len().to_string()])
                        };
                        s.notice(msg, false);
                    } else if let Some(m) = v.get("msg").and_then(Value::as_str) {
                        s.notice(m.to_string(), true);
                    }
                });
            }
            "rename" => {
                if self.home_sel.len() == 1
                    && let Some(p) = self.home_sel.iter().next().cloned()
                {
                    let cur = base_name(&p);
                    self.prompt = Some(PromptDialog {
                        title: say("RENAME"),
                        confirm_label: say("CHANGE"),
                        edit: TextEdit::new(&cur),
                        secret: false,
                        kind: PromptKind::Rename(p),
                    });
                    tx.focus("doc-prompt-edit", false);
                }
            }
            "copyFile" => {
                let paths = self.action_targets();
                if !paths.is_empty() {
                    let n = paths.len();
                    bridge::copy_files_to_clipboard(paths);
                    self.notice(
                        if n > 1 { fill("%1 files copied", &[&n.to_string()]) } else { say("File copied") },
                        false,
                    );
                }
            }
            "reveal" => {
                if let Some(p) = self.action_targets().into_iter().next() {
                    bridge::spawn_detached(&["show".into(), p]); // untranslated
                }
            }
            "office" => self.run_guarded(PendingGuard::OpenOffice, tx),
            "save" => self.action_save(false, tx),
            "saveAs" => self.action_save_as(false),
            "saveCopy" => self.action_save_as(true),
            "undo" => {
                if self.is_texted() {
                    let f = self.doc_file.clone();
                    self.writer.undo(&f);
                } else if self.doc_undoable {
                    self.doc_step("undo", json!({})); // untranslated
                }
            }
            "redo" => {
                if self.is_texted() {
                    let f = self.doc_file.clone();
                    self.writer.redo(&f);
                } else if self.doc_redoable {
                    self.doc_step("redo", json!({})); // untranslated
                }
            }
            "reload" => self.run_guarded(PendingGuard::Reload, tx),
            "print" => {
                if self.mode == "open" && !self.fresh {
                    self.notice(say("Opening print dialog…"), false);
                    if let Some(talk) = self.talk.as_mut() {
                        talk.ask("print", json!({}), |v, s, _| { // untranslated
                            if v.get("ok").and_then(Value::as_bool) != Some(true)
                                && v.get("code").and_then(Value::as_str) != Some("cancelled")
                            {
                                let err = v.get("error").and_then(Value::as_str).unwrap_or("");
                                s.notice(if err.is_empty() { say("Could not print") } else { err.to_string() }, true);
                            }
                        });
                    }
                }
            }
            "info" => self.open_doc_properties(),
            "protect" => {
                self.prompt = Some(PromptDialog {
                    title: say("SET PASSWORD"),
                    confirm_label: say("CONTINUE"),
                    edit: TextEdit::new(""),
                    secret: true,
                    kind: PromptKind::ProtectFirst,
                });
                tx.focus("doc-prompt-edit", false);
            }
            "unprotect" => self.action_derive("unprotect", &say(" unlocked"), json!({}), say("Unlocked copy saved")),
            "light" => self.action_derive_light(),
            "images" => self.action_export_images(),
            "flat" => {
                if !self.notes.is_empty() {
                    self.action_derive(
                        "flatten", // untranslated
                        &say(" flattened"),
                        json!({}),
                        say("Copy saved: annotations are now permanent"),
                    );
                }
            }
            // Navigation & view
            "first" => self.paper_go_to(0, 0.0),
            "last" => {
                let last = self.doc_info.as_ref().map_or(0, |i| i.pages.saturating_sub(1));
                self.paper_go_to(last, 0.0);
            }
            "next" => self.paper_turn_page(1),
            "prev" => self.paper_turn_page(-1),
            "goto" => {
                if let Ok(n) = arg.parse::<usize>() && n >= 1 {
                    self.paper_go_to(n - 1, 0.0);
                } else {
                    let cur = (self.current_page() + 1).to_string();
                    self.prompt = Some(PromptDialog {
                        title: say("GO TO PAGE"),
                        confirm_label: say("GO"),
                        edit: TextEdit::new(&cur),
                        secret: false,
                        kind: PromptKind::Goto,
                    });
                    tx.focus("doc-prompt-edit", false);
                }
            }
            "zoomIn" => self.zoom_step_action(1),
            "zoomOut" => self.zoom_step_action(-1),
            "zoom" => {
                if self.is_paged() {
                    let z = arg.parse::<f64>().unwrap_or(100.0);
                    self.paper_zoom_to(z / 100.0 * 96.0 / 72.0);
                } else if self.is_texted() {
                    self.prefs.letter = 15;
                    self.prefs.save();
                } else if self.is_sheeted() {
                    self.table.mag = 1.0;
                    self.table_fetch_visible();
                }
            }
            "fit" => {
                self.paper.fit = arg.to_string();
                self.paper.scroll_x = 0.0;
                self.paper_request_visible();
            }
            "pairs" => {
                let p = self.current_page();
                self.paper.pairs = !self.paper.pairs;
                self.paper_go_to(p, 0.0);
            }
            "cover" => {
                let p = self.current_page();
                self.paper.cover = !self.paper.cover;
                self.paper_go_to(p, 0.0);
            }
            "night" => {
                self.prefs.night = !self.prefs.night;
                self.prefs.save();
                self.paper.clear_renders();
                self.paper_request_visible();
            }
            "side" => {
                self.prefs.side = if self.prefs.side == arg { String::new() } else { arg.to_string() };
                self.prefs.save();
                self.paper_request_visible();
            }
            "full" => {
                self.full = !self.full;
                tx.set_full_screen(self.full);
            }
            "show" => self.start_show(tx),
            "hide" => self.stop_show(tx),
            "find" => {
                if self.is_paged() && self.paper.has_sel() {
                    let sel = self.paper.sel_text();
                    let short: String = sel.chars().take(80).collect();
                    self.search_edit.text = short;
                }
                tx.focus("doc-search", false);
            }
            "hit" => {
                let d = arg.parse::<i32>().unwrap_or(1);
                self.next_hit(d);
            }
            // Annotating
            "annotate" => self.toggle_marking(),
            "tool" => {
                if !self.marking {
                    if !self.can_edit() {
                        self.doc_change(vec![]);
                        return;
                    }
                    self.marking = true;
                    self.arranging = false;
                }
                if self.paper.has_sel() && matches!(arg, "mark" | "under" | "strike") {
                    self.draw_mark(arg, None);
                    return;
                }
                self.tool = if self.tool == arg { String::new() } else { arg.to_string() };
                self.paper.held = None;
                if self.tool == "sign" && self.prefs.sign.is_none() {
                    self.open_sign_pad();
                }
            }
            "color" => {
                if let Some(id) = self.paper.held.clone() && self.tool.is_empty() {
                    self.doc_change(vec![json!({"op": "edit", "id": id, "color": arg})]);
                } else if !self.tool.is_empty() {
                    self.prefs.inks.insert(self.tool.clone(), arg.to_string());
                    self.prefs.save();
                }
            }
            "width" => {
                if let Ok(w) = arg.parse::<f64>() && !self.tool.is_empty() {
                    self.prefs.thick.insert(self.tool.clone(), w);
                    self.prefs.save();
                }
            }
            "letter" => {
                if let Ok(sz) = arg.parse::<f64>() {
                    self.prefs.text_size = sz;
                    self.prefs.save();
                }
            }
            "newSign" => self.open_sign_pad(),
            "mark" => self.draw_mark(arg, None),
            "noteHere" => {
                if let Some((page, boxes)) = self.paper.sel_boxes().into_iter().next()
                    && let Some(&last) = boxes.last()
                {
                    self.draw_mark("mark", None);
                    self.marking = true;
                    self.tool = "note".into(); // untranslated
                    self.draw_put(page, (last[0] + last[2]).min(0.96), last[1], tx);
                }
            }
            "noteAt" => {
                let parts: Vec<&str> = arg.split(',').collect();
                if parts.len() == 3
                    && let (Ok(p), Ok(x), Ok(y)) = (parts[0].parse::<usize>(), parts[1].parse::<f64>(), parts[2].parse::<f64>())
                {
                    self.marking = true;
                    self.tool = "note".into(); // untranslated
                    self.draw_put(p, x, y, tx);
                }
            }
            "edit" => {
                if let Some(id) = self.paper.held.as_deref()
                    && let Some(n) = self.notes.iter().find(|n| n.id == id).cloned()
                {
                    self.open_edit_note(&n, tx);
                }
            }
            "remove" => {
                if self.mode == "home" {
                    self.run_action("trash", tx);
                } else if self.arranging {
                    self.run_action("pDelete", tx);
                } else if self.is_paged()
                    && let Some(id) = self.paper.held.take()
                {
                    self.doc_change(vec![json!({"op": "delete", "id": id})]);
                }
            }
            "copy" => self.action_copy(tx),
            "search" => {
                let t = self.paper.sel_text().split_whitespace().collect::<Vec<_>>().join(" ");
                if !t.is_empty() {
                    let encoded = url_encode(&t.chars().take(200).collect::<String>());
                    bridge::spawn_external("xdg-open", &[format!("https://duckduckgo.com/?q={encoded}")]); // untranslated
                }
            }
            "link" => {
                if !arg.is_empty() {
                    bridge::copy_text_to_clipboard(arg.to_string());
                    self.notice(say("Link copied"), false);
                }
            }
            // Page organizer
            "arrange" => self.toggle_arranging(),
            "pTurn" => {
                let deg = arg.parse::<i32>().unwrap_or(90);
                let ps = self.selected_pages_sorted();
                if !ps.is_empty() {
                    self.doc_change(vec![json!({"op": "rotate", "pages": ps, "deg": deg})]);
                }
            }
            "pDelete" => {
                let pages_n = self.doc_info.as_ref().map_or(0, |i| i.pages);
                let ps = self.selected_pages_sorted();
                if ps.is_empty() { return; }
                if ps.len() >= pages_n {
                    self.notice(say("At least one page must remain"), true);
                    return;
                }
                let cnt = ps.len();
                self.paper.page_sel.clear();
                self.doc_change(vec![json!({"op": "remove", "pages": ps})]);
                let msg = if cnt == 1 {
                    fill("%1 page removed  ·  Ctrl+Z to undo", &["1"])
                } else {
                    fill("%1 pages removed  ·  Ctrl+Z to undo", &[&cnt.to_string()])
                };
                self.notice(msg, false);
            }
            "pDouble" => {
                let ps = self.selected_pages_sorted();
                if !ps.is_empty() {
                    self.doc_change(vec![json!({"op": "duplicate", "pages": ps})]);
                }
            }
            "pBlank" => {
                let pages_n = self.doc_info.as_ref().map_or(0, |i| i.pages);
                let ps = self.selected_pages_sorted();
                let at = ps.iter().copied().max().map_or(pages_n, |m| m + 1);
                self.doc_change(vec![json!({"op": "white", "at": at})]);
                self.paper.page_sel = vec![at];
            }
            "pMove" => {
                let to = arg.parse::<usize>().unwrap_or(0);
                let ps = self.selected_pages_sorted();
                if !ps.is_empty() {
                    let before = ps.iter().filter(|&&x| x < to).count();
                    let at = to.saturating_sub(before);
                    self.paper.page_sel = (0..ps.len()).map(|i| at + i).collect();
                    self.doc_change(vec![json!({"op": "sort", "pages": ps, "to": to})]);
                }
            }
            "pInsert" => self.action_page_insert(),
            "pExtract" => self.action_page_extract(),
            // Sheets & Writer
            "sheet" => {
                if let Ok(i) = arg.parse::<usize>() {
                    self.table_show(i);
                }
            }
            "formulas" => self.table.formulas = !self.table.formulas,
            "wrap" => {
                self.prefs.wrap = !self.prefs.wrap;
                self.prefs.save();
            }
            "preview" => {
                self.writer.preview = !self.writer.preview;
                if !self.writer.preview {
                    tx.focus("writer-edit", false);
                }
            }
            "replace" => {
                self.writer.replacing = !self.writer.replacing;
                if self.writer.replacing {
                    tx.focus("doc-search", false);
                }
            }
            "option" => {
                if let Ok(idx) = arg.parse::<usize>()
                    && let Some((fid, opts)) = self.pending_combo_field.take()
                    && let Some(val) = opts.get(idx)
                {
                    self.doc_change(vec![json!({"op": "field", "id": fid, "value": val})]);
                }
            }
            _ => {}
        }
    }

    fn action_targets(&self) -> Vec<String> {
        if self.mode == "home" {
            self.home_sel.iter().cloned().collect()
        } else if !self.doc_file.is_empty() {
            vec![self.doc_file.clone()]
        } else {
            Vec::new()
        }
    }

    fn selected_pages_sorted(&self) -> Vec<usize> {
        let mut ps = if self.arranging || (self.prefs.side == "pages" && !self.paper.page_sel.is_empty()) {
            self.paper.page_sel.clone()
        } else if self.is_paged() {
            vec![self.current_page()]
        } else {
            Vec::new()
        };
        ps.sort_unstable();
        ps.dedup();
        ps
    }

    pub fn zoom_step_action(&mut self, dir: i32) {
        if self.mode == "home" {
            self.prefs.zoom = ((self.prefs.zoom + dir as f64 * 0.1).clamp(0.7, 1.8) * 10.0).round() / 10.0;
            self.prefs.save();
        } else if self.is_paged() {
            self.paper_zoom_by(dir);
        } else if self.is_texted() {
            self.prefs.letter = (self.prefs.letter + dir).clamp(9, 40);
            self.prefs.save();
        } else if self.is_sheeted() {
            self.table.mag = ((self.table.mag + dir as f64 * 0.1).clamp(0.5, 2.5) * 10.0).round() / 10.0;
            self.table_fetch_visible();
        }
    }

    fn action_copy(&mut self, tx: &mut Tx) {
        if self.mode == "home" {
            self.run_action("copyFile", tx);
            return;
        }
        if self.is_sheeted() {
            let (r0, c0, r1, c1) = self.table.zone();
            let sev = self.table.several();
            let sh = self.table.sheet;
            if let Some(talk) = self.talk.as_mut() {
                talk.ask(
                    "copy", // untranslated
                    json!({"sheet": sh, "r0": r0, "c0": c0, "r1": r1, "c1": c1}),
                    move |v, s, _| {
                        if v.get("ok").and_then(Value::as_bool) != Some(true) {
                            let err = v.get("error").and_then(Value::as_str).unwrap_or("");
                            s.notice(if err.is_empty() { say("Couldn't copy") } else { err.to_string() }, true);
                            return;
                        }
                        if let Some(txt) = v.get("text").and_then(Value::as_str) {
                            bridge::copy_text_to_clipboard(txt.to_string());
                            s.notice(say(if sev { "Cells copied" } else { "Copied" }), false);
                        }
                    },
                );
            }
            return;
        }
        if !self.is_paged() {
            return;
        }
        if let Some(id) = self.paper.held.as_deref()
            && let Some(n) = self.notes.iter().find(|n| n.id == id && !n.text.is_empty())
        {
            bridge::copy_text_to_clipboard(n.text.clone());
            self.notice(say("Note text copied"), false);
            return;
        }
        let t = self.paper.sel_text();
        if t.is_empty() {
            self.notice(say("Select the text you want to copy first"), false);
            return;
        }
        if self.doc_info.as_ref().is_some_and(|i| !i.can_copy) {
            self.notice(say("This document restricts copying text"), true);
            return;
        }
        bridge::copy_text_to_clipboard(t);
        self.notice(say("Copied"), false);
    }

    fn action_pick(&mut self) {
        let Some(h) = self.kit.handle.clone() else { return };
        let filters = serde_json::to_string(&json!([
            {"name": say("Documents"), "globs": ["*.pdf", "*.docx", "*.doc", "*.odt", "*.rtf", "*.xlsx", "*.xls", "*.ods", "*.csv", "*.pptx", "*.ppt", "*.odp", "*.txt", "*.md"]},
            {"name": say("All files"), "globs": ["*"]}
        ])).unwrap_or_default();
        bridge::run_chooser(
            ChooserReq {
                mode: "open", // untranslated
                folder: self.doc_folder(),
                title: say("Open document"),
                accept: String::new(),
                name: String::new(),
                many: false,
                filters_json: filters,
            },
            h,
            |paths, s, tx| {
                if let Some(p) = paths.into_iter().next() {
                    s.open_file(&p, None, tx);
                }
            },
        );
    }

    fn action_join(&mut self) {
        let pdfs: Vec<String> = self
            .home_sel
            .iter()
            .filter(|p| file_ext(p) == "pdf")
            .cloned()
            .collect();
        if pdfs.len() > 1 {
            self.join_files(pdfs);
            return;
        }
        let Some(h) = self.kit.handle.clone() else { return };
        let filters = serde_json::to_string(&json!([
            {"name": say("PDFs and images"), "globs": ["*.pdf", "*.png", "*.jpg", "*.jpeg", "*.webp"]}
        ])).unwrap_or_default();
        bridge::run_chooser(
            ChooserReq {
                mode: "open", // untranslated
                folder: self.doc_folder(),
                title: say("What do you want to merge into one PDF?"),
                accept: say("Merge"),
                name: String::new(),
                many: true,
                filters_json: filters,
            },
            h,
            |paths, s, _| s.join_files(paths),
        );
    }

    fn join_files(&mut self, files: Vec<String>) {
        if files.len() < 2 {
            self.notice(say("Choose two or more files to merge"), true);
            return;
        }
        let Some(h) = self.kit.handle.clone() else { return };
        let folder = parent_dir(&files[0]);
        let name = fill("%1 and %2 more.pdf", &[&file_stem(&files[0]), &(files.len() - 1).to_string()]);
        let filters = serde_json::to_string(&json!([{"name": "PDF", "globs": ["*.pdf"]}])).unwrap_or_default();
        bridge::run_chooser(
            ChooserReq {
                mode: "save", // untranslated
                folder,
                title: say("Save merged PDF"),
                accept: say("Merge"),
                name,
                many: false,
                filters_json: filters,
            },
            h,
            move |paths, s, _| {
                let Some(to) = paths.into_iter().next() else { return };
                let Some(h2) = s.kit.handle.clone() else { return };
                s.notice(fill("Merging %1 files…", &[&files.len().to_string()]), false);
                bridge::run_join(files, to.clone(), h2, move |v, s2, tx| {
                    if v.get("ok").and_then(Value::as_bool) == Some(true) {
                        s2.open_file(&to, None, tx);
                    } else {
                        let err = v.get("error").and_then(Value::as_str).unwrap_or("");
                        s2.notice(if err.is_empty() { say("Could not merge files") } else { err.to_string() }, true);
                    }
                });
            },
        );
    }

    fn action_save(&mut self, from_guard: bool, tx: &mut Tx) {
        self.close_popups_and_commit();
        if self.fresh {
            self.action_save_as(false);
            return;
        }
        if !self.is_dirty() {
            if from_guard && let Some(next) = self.pending_guard.take() {
                self.exec_guarded(next, tx);
            }
            return;
        }
        if self.doc_info.as_ref().is_some_and(|i| i.signed) && self.unsign_accepted != self.doc_file {
            self.confirm = Some(ConfirmDialog {
                title: say("DIGITALLY SIGNED"),
                body: fill(
                    "\"%1\" is digitally signed. Saving edits will invalidate the signature. You can save changes to a copy instead.",
                    &[&self.doc_name()],
                ),
                buttons: vec![
                    ConfirmButton { label: say("Cancel"), filled: false, danger: false, action: ConfirmAction::Close },
                    ConfirmButton { label: say("SAVE ANYWAY"), filled: true, danger: true, action: ConfirmAction::SaveUnsigned },
                ],
                enter_action: ConfirmAction::SaveUnsigned,
            });
            return;
        }
        if self.doc_saving {
            return;
        }
        self.doc_saving = true;
        let is_text = self.is_texted();
        let mut opts = if self.mine_overwrite { json!({"force": true}) } else { json!({}) };
        let cmd = if is_text {
            opts["text"] = json!(self.writer.edit.text);
            "saveText" // untranslated
        } else {
            "save" // untranslated
        };
        if let Some(talk) = self.talk.as_mut() {
            talk.ask(cmd, opts, move |v, s, tx| {
                s.doc_saving = false;
                if v.get("ok").and_then(Value::as_bool) == Some(true) {
                    s.mine_overwrite = false;
                    s.doc_dirty = false;
                    if let Some(p) = v.get("path").and_then(Value::as_str) && !p.is_empty() {
                        s.doc_file = p.to_string();
                    }
                    if is_text {
                        let f = s.doc_file.clone();
                        s.writer.saved(&f);
                    }
                    s.keep_place();
                    s.notice(say("Saved"), false);
                    if from_guard && let Some(next) = s.pending_guard.take() {
                        s.exec_guarded(next, tx);
                    }
                    return;
                }
                let code = v.get("code").and_then(Value::as_str).unwrap_or("");
                if code == "changed" {
                    s.confirm = Some(ConfirmDialog {
                        title: say("CHANGED ON DISK"),
                        body: fill(
                            "Another app saved \"%1\" since you opened it. If you continue, your version is kept and the other goes to Trash.",
                            &[&s.doc_name()],
                        ),
                        buttons: vec![
                            ConfirmButton { label: say("Cancel"), filled: false, danger: false, action: ConfirmAction::Close },
                            ConfirmButton { label: say("SAVE MINE"), filled: true, danger: false, action: ConfirmAction::SaveForce },
                        ],
                        enter_action: ConfirmAction::SaveForce,
                    });
                } else if code == "perm" {
                    s.confirm = Some(ConfirmDialog {
                        title: say("CANNOT WRITE THERE"),
                        body: say("This file is read-only. You can save a copy elsewhere."),
                        buttons: vec![
                            ConfirmButton { label: say("Cancel"), filled: false, danger: false, action: ConfirmAction::Close },
                            ConfirmButton { label: say("SAVE AS…"), filled: true, danger: false, action: ConfirmAction::SaveAs },
                        ],
                        enter_action: ConfirmAction::SaveAs,
                    });
                } else {
                    let err = v.get("error").and_then(Value::as_str).unwrap_or("");
                    s.notice(if err.is_empty() { say("Couldn't save") } else { err.to_string() }, true);
                }
            });
        }
    }

    fn action_save_as(&mut self, copy: bool) {
        let Some(h) = self.kit.handle.clone() else { return };
        let plain = self.is_texted();
        let name = if self.fresh {
            let first = self
                .writer
                .edit
                .text
                .trim()
                .lines()
                .next()
                .unwrap_or("")
                .replace(['#', '*', '_', '/', '\\', ':'], "")
                .trim()
                .chars()
                .take(50)
                .collect::<String>();
            format!("{}.txt", if first.is_empty() { say("Text") } else { first })
        } else {
            let ext = if plain {
                let e = file_ext(&self.doc_file);
                if e.is_empty() { "txt".into() } else { e } // untranslated
            } else {
                "pdf".into() // untranslated
            };
            if copy {
                fill("%1 (copy).%2", &[&file_stem(&self.doc_file), &ext])
            } else {
                format!("{}.{ext}", file_stem(&self.doc_file))
            }
        };
        let filters = if plain {
            serde_json::to_string(&json!([{"name": say("Text files"), "globs": ["*.txt", "*.md", "*"]}])).unwrap_or_default()
        } else {
            serde_json::to_string(&json!([{"name": "PDF", "globs": ["*.pdf"]}])).unwrap_or_default()
        };
        bridge::run_chooser(
            ChooserReq {
                mode: "save", // untranslated
                folder: self.doc_folder(),
                title: if copy { say("Save a copy") } else { say("Save as") },
                accept: String::new(),
                name,
                many: false,
                filters_json: filters,
            },
            h,
            move |paths, s, _tx| {
                let Some(mut to) = paths.into_iter().next() else { return };
                if plain && file_ext(&to).is_empty() {
                    to.push_str(".txt"); // untranslated
                }
                s.doc_saving = true;
                let (cmd, opts) = if plain {
                    ("saveText", json!({"text": s.writer.edit.text, "to": to, "force": true})) // untranslated
                } else if copy {
                    ("save", json!({"toCopy": to})) // untranslated
                } else {
                    ("save", json!({"to": to, "force": true})) // untranslated
                };
                let to_cl = to.clone();
                if let Some(talk) = s.talk.as_mut() {
                    talk.ask(cmd, opts, move |v, s2, tx2| {
                        s2.doc_saving = false;
                        if v.get("ok").and_then(Value::as_bool) != Some(true) {
                            let err = v.get("error").and_then(Value::as_str).unwrap_or("");
                            s2.notice(if err.is_empty() { say("Couldn't save") } else { err.to_string() }, true);
                            return;
                        }
                        s2.notice(fill("Saved: %1", &[&base_name(&to_cl)]), false);
                        if !copy {
                            s2.doc_dirty = false;
                            if plain {
                                let old_f = s2.doc_file.clone();
                                s2.writer.saved(&old_f);
                                s2.fresh = false;
                                s2.doc_file = to_cl.clone();
                                s2.update_title(tx2);
                            } else {
                                s2.doc_file = to_cl.clone();
                                s2.update_title(tx2);
                            }
                            if let Some(next) = s2.pending_guard.take() {
                                s2.exec_guarded(next, tx2);
                            }
                        } else {
                            s2.note_made_file(to_cl);
                        }
                    });
                }
            },
        );
    }

    fn action_derive(&mut self, what: &'static str, extra: &str, more: Value, said: String) {
        let Some(h) = self.kit.handle.clone() else { return };
        let name = format!("{}{extra}.pdf", file_stem(&self.doc_file));
        let filters = serde_json::to_string(&json!([{"name": "PDF", "globs": ["*.pdf"]}])).unwrap_or_default();
        bridge::run_chooser(
            ChooserReq {
                mode: "save", // untranslated
                folder: self.doc_folder(),
                title: say("Save new PDF"),
                accept: String::new(),
                name,
                many: false,
                filters_json: filters,
            },
            h,
            move |paths, s, _| {
                let Some(to) = paths.into_iter().next() else { return };
                s.notice(say("One moment…"), false);
                let mut opts = more;
                opts["to"] = json!(to);
                let to_cl = to.clone();
                if let Some(talk) = s.talk.as_mut() {
                    talk.ask(what, opts, move |v, s2, _| {
                        let ok = v.get("ok").and_then(Value::as_bool) == Some(true);
                        if ok {
                            s2.notice(said, false);
                            s2.note_made_file(to_cl);
                        } else {
                            let err = v.get("error").and_then(Value::as_str).unwrap_or("");
                            s2.notice(if err.is_empty() { say("Operation failed") } else { err.to_string() }, true);
                        }
                    });
                }
            },
        );
    }

    fn action_derive_light(&mut self) {
        let Some(h) = self.kit.handle.clone() else { return };
        let name = format!("{}{}.pdf", file_stem(&self.doc_file), say(" compressed"));
        let filters = serde_json::to_string(&json!([{"name": "PDF", "globs": ["*.pdf"]}])).unwrap_or_default();
        bridge::run_chooser(
            ChooserReq {
                mode: "save", // untranslated
                folder: self.doc_folder(),
                title: say("Save new PDF"),
                accept: String::new(),
                name,
                many: false,
                filters_json: filters,
            },
            h,
            move |paths, s, _| {
                let Some(to) = paths.into_iter().next() else { return };
                s.notice(say("One moment…"), false);
                let to_cl = to.clone();
                if let Some(talk) = s.talk.as_mut() {
                    talk.ask("light", json!({"to": to}), move |v, s2, _| { // untranslated
                        if v.get("ok").and_then(Value::as_bool) == Some(true) {
                            let before = v.get("before").and_then(Value::as_u64).unwrap_or(0);
                            let after = v.get("after").and_then(Value::as_u64).unwrap_or(0);
                            let msg = if after < before {
                                fill("Was %1, now %2", &[&human_size(before), &human_size(after)])
                            } else {
                                say("Already as small as it can get")
                            };
                            s2.notice(msg, false);
                            s2.note_made_file(to_cl);
                        } else {
                            let err = v.get("error").and_then(Value::as_str).unwrap_or("");
                            s2.notice(if err.is_empty() { say("Operation failed") } else { err.to_string() }, true);
                        }
                    });
                }
            },
        );
    }

    fn action_export_images(&mut self) {
        let Some(h) = self.kit.handle.clone() else { return };
        let pages_n = self.doc_info.as_ref().map_or(0, |i| i.pages);
        let pages = if self.arranging && !self.paper.page_sel.is_empty() {
            self.selected_pages_sorted()
        } else {
            (0..pages_n).collect()
        };
        bridge::run_chooser(
            ChooserReq {
                mode: "folder", // untranslated
                folder: self.doc_folder(),
                title: say("Where should the images be saved?"),
                accept: String::new(),
                name: String::new(),
                many: false,
                filters_json: String::new(),
            },
            h,
            move |paths, s, _| {
                let Some(dir) = paths.into_iter().next() else { return };
                s.notice(say("Saving pages as images…"), false);
                if let Some(talk) = s.talk.as_mut() {
                    talk.ask(
                        "images", // untranslated
                        json!({"pages": pages, "dir": dir, "dpi": 200, "format": "png"}),
                        |v, s2, _| {
                            if v.get("ok").and_then(Value::as_bool) == Some(true) {
                                let n = v.get("files").and_then(Value::as_array).map_or(0, Vec::len);
                                s2.notice(plural(n, "image saved", "images saved"), false);
                            } else {
                                let err = v.get("error").and_then(Value::as_str).unwrap_or("");
                                s2.notice(if err.is_empty() { say("Operation failed") } else { err.to_string() }, true);
                            }
                        },
                    );
                }
            },
        );
    }

    fn action_page_insert(&mut self) {
        let Some(h) = self.kit.handle.clone() else { return };
        let pages_n = self.doc_info.as_ref().map_or(0, |i| i.pages);
        let ps = self.selected_pages_sorted();
        let at = ps.iter().copied().max().map_or(pages_n, |m| m + 1);
        let filters = serde_json::to_string(&json!([
            {"name": say("PDFs and images"), "globs": ["*.pdf", "*.png", "*.jpg", "*.jpeg", "*.webp"]}
        ])).unwrap_or_default();
        bridge::run_chooser(
            ChooserReq {
                mode: "open", // untranslated
                folder: self.doc_folder(),
                title: say("Insert pages from…"),
                accept: say("Add"),
                name: String::new(),
                many: true,
                filters_json: filters,
            },
            h,
            move |paths, s, _| {
                let good: Vec<String> = paths
                    .into_iter()
                    .filter(|p| matches!(file_ext(p).as_str(), "pdf" | "png" | "jpg" | "jpeg" | "webp" | "bmp" | "tif" | "tiff"))
                    .collect();
                if good.is_empty() {
                    s.notice(say("Only PDFs and images can be added"), true);
                    return;
                }
                let ops: Vec<Value> = good.into_iter().rev().map(|p| json!({"op": "insert", "path": p, "at": at})).collect();
                s.doc_change(ops);
                s.notice(say("Pages inserted"), false);
            },
        );
    }

    fn action_page_extract(&mut self) {
        let ps = self.selected_pages_sorted();
        if ps.is_empty() {
            return;
        }
        let Some(h) = self.kit.handle.clone() else { return };
        let extra = if ps.len() == 1 {
            fill(" · page %1", &[&(ps[0] + 1).to_string()])
        } else {
            fill(" · %1 pages", &[&ps.len().to_string()])
        };
        let name = format!("{}{extra}.pdf", file_stem(&self.doc_file));
        let filters = serde_json::to_string(&json!([{"name": "PDF", "globs": ["*.pdf"]}])).unwrap_or_default();
        bridge::run_chooser(
            ChooserReq {
                mode: "save", // untranslated
                folder: self.doc_folder(),
                title: say("Extract pages to a new PDF"),
                accept: String::new(),
                name,
                many: false,
                filters_json: filters,
            },
            h,
            move |paths, s, _| {
                let Some(to) = paths.into_iter().next() else { return };
                let to_cl = to.clone();
                if let Some(talk) = s.talk.as_mut() {
                    talk.ask("extract", json!({"pages": ps, "to": to}), move |v, s2, _| { // untranslated
                        if v.get("ok").and_then(Value::as_bool) == Some(true) {
                            s2.notice(fill("Saved: %1", &[&base_name(&to_cl)]), false);
                            s2.note_made_file(to_cl);
                        } else {
                            let err = v.get("error").and_then(Value::as_str).unwrap_or("");
                            s2.notice(if err.is_empty() { say("Operation failed") } else { err.to_string() }, true);
                        }
                    });
                }
            },
        );
    }

    fn open_doc_properties(&mut self) {
        let Some(i) = self.doc_info.as_ref() else { return };
        let mut rows: Vec<(String, String)> = Vec::new();
        if !i.title.is_empty() { rows.push((say("Title"), i.title.clone())); }
        if !i.author.is_empty() { rows.push((say("Author"), i.author.clone())); }
        rows.push((say("Location"), pretty_path(&self.doc_folder(), &self.home_dir_str)));
        if i.size > 0 { rows.push((say("Size"), human_size(i.size))); }
        if i.pages > 0 {
            let p_str = if let Some(&sz) = i.sizes.first() {
                fill("%1  ·  %2", &[&i.pages.to_string(), &paper_size_label(sz[0], sz[1])])
            } else {
                i.pages.to_string()
            };
            rows.push((say("Pages"), p_str));
        }
        if !i.created.is_empty() { rows.push((say("Created"), i.created.clone())); }
        if i.modified > 0 { rows.push((say("Modified"), format_date(i.modified))); }
        if !i.producer.is_empty() { rows.push((say("Created with"), i.producer.clone())); }
        if i.encrypted { rows.push((say("Password"), say("Yes"))); }
        if !i.encoding.is_empty() { rows.push((say("Encoding"), i.encoding.to_uppercase())); }
        let body = rows.into_iter().map(|(k, v)| format!("{k}:  {v}")).collect::<Vec<_>>().join("\n");
        self.confirm = Some(ConfirmDialog {
            title: self.doc_name(),
            body,
            buttons: vec![ConfirmButton {
                label: say("GOT IT"),
                filled: true,
                danger: false,
                action: ConfirmAction::Close,
            }],
            enter_action: ConfirmAction::Close,
        });
    }

    // ── Mode toggles, forms, links, dialogs ──
    pub fn toggle_marking(&mut self) {
        if !self.is_paged() { return; }
        if !self.can_edit() && !self.marking {
            self.doc_change(vec![]);
            return;
        }
        self.marking = !self.marking;
        self.arranging = false;
        if !self.marking {
            self.close_popups_and_commit();
            self.tool.clear();
            self.paper.held = None;
        }
    }

    pub fn toggle_arranging(&mut self) {
        if !self.is_paged() { return; }
        self.close_popups_and_commit();
        self.marking = false;
        self.tool.clear();
        self.arranging = !self.arranging;
        if self.arranging {
            self.paper.page_sel.clear();
            self.paper.page_cursor = self.current_page();
            self.paper_request_visible();
        }
    }

    pub fn start_show(&mut self, tx: &mut Tx) {
        if !self.is_paged() { return; }
        self.close_popups_and_commit();
        self.marking = false;
        self.arranging = false;
        self.tool.clear();
        self.paper.held = None;
        self.paper.show_black = false;
        self.paper.show_page = self.current_page();
        self.showing = true;
        tx.set_full_screen(true);
        self.request_show_paint();
    }

    pub fn show_step(&mut self, dir: i32, tx: &mut Tx) {
        let pages = self.doc_info.as_ref().map_or(0, |i| i.pages);
        if pages == 0 {
            self.stop_show(tx);
            return;
        }
        self.paper.show_black = false;
        let to = self.paper.show_page as i32 + dir;
        if dir == 1 && self.paper.show_page + 1 >= pages {
            self.stop_show(tx);
            return;
        }
        self.paper.show_page = to.clamp(0, pages as i32 - 1) as usize;
        self.request_show_paint();
    }

    pub fn stop_show(&mut self, tx: &mut Tx) {
        if !self.showing { return; }
        self.showing = false;
        tx.set_full_screen(self.full);
        let p = self.paper.show_page;
        self.paper_go_to(p, 0.0);
    }

    pub fn follow_link(&mut self, link: &LinkItem, tx: &mut Tx) {
        if let Some(p) = link.page {
            self.paper_go_to(p, link.y);
            return;
        }
        if !link.url.is_empty() {
            self.follow_url(&link.url, tx);
        }
    }

    pub fn follow_url(&mut self, url: &str, _tx: &mut Tx) {
        self.confirm = Some(ConfirmDialog {
            title: say("OPEN LINK"),
            body: fill("This document wants to open:\n%1", &[url]),
            buttons: vec![
                ConfirmButton { label: say("Cancel"), filled: false, danger: false, action: ConfirmAction::Close },
                ConfirmButton { label: say("OPEN"), filled: true, danger: false, action: ConfirmAction::OpenUrl(url.to_string()) },
            ],
            enter_action: ConfirmAction::OpenUrl(url.to_string()),
        });
    }

    pub fn activate_form_field(&mut self, f: &FormFieldItem, menu_x: f32, menu_y: f32, tx: &mut Tx) {
        self.commit_active_field();
        match f.kind.as_str() {
            "text" => {
                self.paper.active_field = Some(f.id.clone());
                self.paper.field_edit = TextEdit::new(&f.value_str);
                tx.focus("pdf-form-field", false);
            }
            "check" => {
                self.doc_change(vec![json!({"op": "field", "id": f.id, "value": !f.value_bool})]);
            }
            "radio" => {
                self.doc_change(vec![json!({"op": "field", "id": f.id, "value": true})]);
            }
            "combo" | "list" => {
                let items: Vec<MenuItem> = f
                    .options
                    .iter()
                    .enumerate()
                    .map(|(i, opt)| MenuItem::act(opt.clone(), "", format!("option:{i}")).on(opt == &f.value_str))
                    .collect();
                self.pending_combo_field = Some((f.id.clone(), f.options.clone()));
                self.menu = Some(MenuPopup::new(menu_x, menu_y, items));
            }
            "sign" => {
                self.tool = "sign".into(); // untranslated
                self.draw_put(f.page, f.rect[0] + f.rect[2] * 0.5, f.rect[1] + f.rect[3] * 0.5, tx);
            }
            _ => {}
        }
    }

    pub fn ask_password(&mut self, tx: &mut Tx) {
        let f = self.doc_file.clone();
        self.prompt = Some(PromptDialog {
            title: say("PASSWORD"),
            confirm_label: say("OPEN"),
            edit: TextEdit::new(""),
            secret: true,
            kind: PromptKind::Password(f),
        });
        tx.focus("doc-prompt-edit", false);
    }

    pub fn open_sign_pad(&mut self) {
        self.sign_pad = Some(SignPadDialog::default());
    }

    pub fn save_signature(&mut self) {
        let Some(pad) = self.sign_pad.take() else { return };
        if let Some(data) = pad.into_sign_data() {
            self.prefs.sign = Some(data);
            self.prefs.save();
            self.tool = "sign".into(); // untranslated
            self.notice(say("Signature saved: click where you want to place it"), false);
        }
    }

    pub fn dismiss_dialogs(&mut self) {
        self.prompt = None;
        self.confirm = None;
        self.sign_pad = None;
        self.pending_guard = None;
    }

    pub fn submit_prompt(&mut self, tx: &mut Tx) {
        let Some(p) = self.prompt.take() else { return };
        let val = p.edit.text.clone();
        match p.kind {
            PromptKind::Password(file) => {
                self.open_file_now(&file, Some(val), tx);
            }
            PromptKind::Rename(path) => {
                let next = val.trim().to_string();
                if next.is_empty() { return; }
                let Some(h) = self.kit.handle.clone() else { return };
                bridge::run_files_cmd(vec!["rename".into(), path, next], h, |v, s, _| { // untranslated
                    if v.get("ok").and_then(Value::as_bool) != Some(true)
                        && let Some(m) = v.get("msg").and_then(Value::as_str)
                    {
                        s.notice(m.to_string(), true);
                    }
                });
            }
            PromptKind::Goto => {
                let pages = self.doc_info.as_ref().map_or(0, |i| i.pages);
                if let Ok(n) = val.trim().parse::<usize>() && n >= 1 && n <= pages {
                    self.paper_go_to(n - 1, 0.0);
                } else {
                    self.notice(fill("This document has pages 1 to %1", &[&pages.to_string()]), true);
                }
            }
            PromptKind::ProtectFirst => {
                if val.is_empty() { return; }
                self.prompt = Some(PromptDialog {
                    title: say("TYPE IT AGAIN"),
                    confirm_label: say("PROTECT"),
                    edit: TextEdit::new(""),
                    secret: true,
                    kind: PromptKind::ProtectSecond(val),
                });
                tx.focus("doc-prompt-edit", false);
            }
            PromptKind::ProtectSecond(first) => {
                if first == val {
                    self.action_derive(
                        "protect", // untranslated
                        &say(" protected"),
                        json!({"password": first}),
                        say("Password-protected copy saved"),
                    );
                } else {
                    self.notice(say("Passwords don't match: try again"), true);
                }
            }
        }
    }

    pub fn run_confirm_action(&mut self, act: ConfirmAction, tx: &mut Tx) {
        self.confirm = None;
        match act {
            ConfirmAction::Close => {
                self.pending_guard = None;
            }
            ConfirmAction::GuardDrop => {
                let f = self.doc_file.clone();
                self.writer.dirty = false;
                self.writer.drop_draft(&f);
                if self.doc_dirty && self.is_paged()
                    && let Some(talk) = self.talk.as_mut()
                {
                    talk.ask_fire("forget", json!({})); // untranslated
                }
                self.doc_dirty = false;
                if let Some(next) = self.pending_guard.take() {
                    self.exec_guarded(next, tx);
                }
            }
            ConfirmAction::GuardSave => {
                self.action_save(true, tx);
            }
            ConfirmAction::DiskReload => {
                self.writer.dirty = false;
                self.doc_load();
            }
            ConfirmAction::DiskKeep => {
                self.mine_overwrite = true;
            }
            ConfirmAction::SaveForce => {
                self.mine_overwrite = true;
                self.action_save(self.pending_guard.is_some(), tx);
            }
            ConfirmAction::SaveAs => {
                self.action_save_as(false);
            }
            ConfirmAction::SaveUnsigned => {
                self.unsign_accepted = self.doc_file.clone();
                self.action_save(self.pending_guard.is_some(), tx);
            }
            ConfirmAction::OpenUrl(url) => {
                bridge::spawn_external("xdg-open", &[url]); // untranslated
            }
        }
    }

    // ── Context menus (`Menus.js` parity) ──
    pub fn open_create_menu(&mut self) {
        let x = (self.last_w.get() - 320.0).max(16.0);
        self.menu = Some(MenuPopup::new(x, TOP_UNDER - 4.0, self.create_menu_items()));
    }

    pub fn open_looks_menu(&mut self, x: f32, y: f32) {
        let pct = self.paper_metrics().percent;
        let mut m = vec![
            MenuItem::act(say("Fit to width"), "", "fit:width").on(self.paper.fit == "width").key("W"),
            MenuItem::act(say("Fit page"), "", "fit:page").on(self.paper.fit == "page").key("P"),
            MenuItem::act(say("Actual size"), "", "zoom:100").on(self.paper.fit == "free" && pct == 100).key("Ctrl+0"),
            MenuItem::sep(),
            MenuItem::act(say("Two pages side by side"), "", "pairs").on(self.paper.pairs).key("D"),
        ];
        if self.paper.pairs {
            m.push(MenuItem::act(say("Cover page alone"), "", "cover").on(self.paper.cover));
        }
        m.push(MenuItem::act(say("Dark paper"), "", "night").on(self.prefs.night).key("N"));
        self.menu = Some(MenuPopup::new(x, y, m));
    }

    pub fn open_more_menu(&mut self) {
        let office = self.doc_info.as_ref().is_some_and(|i| i.office);
        let encrypted = self.doc_info.as_ref().is_some_and(|i| i.encrypted);
        let pdf = self.is_paged() && !office;
        let mut m = Vec::new();
        if self.is_texted() || pdf {
            m.push(MenuItem::act(say("Save as…"), "save", "saveAs").key(say("Ctrl+Shift+S")));
        } else if self.is_paged() {
            m.push(MenuItem::act(say("Save as PDF…"), "save", "saveCopy"));
        }
        if !self.fresh && self.mode == "open" {
            m.push(MenuItem::act(say("Print…"), "print", "print").key("Ctrl+P"));
        }
        m.push(MenuItem::sep());
        if self.is_paged() {
            m.push(MenuItem::act(say("Slideshow"), "slides", "show").key("F5"));
        }
        m.push(MenuItem::act(say("Fullscreen"), "full", "full").key(if self.is_paged() { "F" } else { "F11" }));
        if self.is_texted() {
            m.push(MenuItem::act(say("Wrap lines to window"), "", "wrap").on(self.prefs.wrap));
            m.push(MenuItem::act(say("Find and replace…"), "refresh", "replace").key("Ctrl+H"));
        }
        if self.is_sheeted() {
            m.push(MenuItem::act(say("Show formulas"), "", "formulas").on(self.table.formulas));
        }
        m.push(MenuItem::sep());
        if pdf && self.can_edit() {
            m.push(MenuItem::act(say("Organize pages"), "grid", "arrange").key("O"));
        }
        if pdf {
            if encrypted {
                m.push(MenuItem::act(say("Save copy without password…"), "lock", "unprotect"));
            } else {
                m.push(MenuItem::act(say("Save password-protected copy…"), "lock", "protect"));
            }
            m.push(MenuItem::act(say("Save smaller copy…"), "archive", "light"));
        }
        if self.is_paged() {
            m.push(MenuItem::act(say("Export pages as images…"), "image", "images"));
        }
        m.push(MenuItem::sep());
        if !self.fresh {
            m.push(MenuItem::act(
                if self.prefs.is_starred(&self.doc_file) { say("Remove from favorites") } else { say("Favorite") },
                "star",
                "star",
            ).key("Ctrl+D"));
            m.push(MenuItem::act(say("Copy file"), "copy", "copyFile"));
            m.push(MenuItem::act(say("Show in folder"), "folder", "reveal"));
        }
        if office || self.is_sheeted() {
            m.push(MenuItem::act(say("Edit in LibreOffice"), "rename", "office"));
        }
        if !self.fresh {
            m.push(MenuItem::act(say("Document properties"), "info", "info"));
        }
        let x = (self.last_w.get() - 280.0).max(16.0);
        self.menu = Some(MenuPopup::new(x, TOP_UNDER - 4.0, m));
    }

    pub fn open_page_context_menu(&mut self, page: usize, nx: f64, ny: f64, x: f32, y: f32) {
        if let Some(n) = self.note_at(page, nx, ny) {
            self.paper.held = Some(n.id.clone());
            self.open_note_context_menu(&n, x, y);
            return;
        }
        if let Some(l) = self.link_at(page, nx, ny) && !l.url.is_empty() {
            self.menu = Some(MenuPopup::new(x, y, vec![MenuItem::act(say("Copy link"), "copy", format!("link:{}", l.url))]));
            return;
        }
        let can = self.can_edit();
        if self.paper.has_sel() {
            let mut m = vec![
                MenuItem::act(say("Copy"), "copy", "copy").key("Ctrl+C"),
                MenuItem::act(say("Search online"), "search", "search"),
                MenuItem::sep(),
            ];
            if can {
                m.push(MenuItem::act(say("Highlight"), "marker", "mark:mark"));
                m.push(MenuItem::act(say("Underline"), "underline", "mark:under"));
                m.push(MenuItem::act(say("Strikethrough"), "strike", "mark:strike"));
                m.push(MenuItem::act(say("Add a note"), "note", "noteHere"));
            }
            self.menu = Some(MenuPopup::new(x, y, m));
            return;
        }
        let mut m = Vec::new();
        if can {
            m.push(MenuItem::act(say("Add note here"), "note", format!("noteAt:{page},{nx:.4},{ny:.4}")));
        }
        m.push(MenuItem::act(say("Select page text"), "check", "all").key("Ctrl+A"));
        m.push(MenuItem::sep());
        let pct = self.paper_metrics().percent;
        m.push(MenuItem::act(say("Fit to width"), "", "fit:width").on(self.paper.fit == "width").key("W"));
        m.push(MenuItem::act(say("Fit page"), "", "fit:page").on(self.paper.fit == "page").key("P"));
        m.push(MenuItem::act(say("Actual size"), "", "zoom:100").on(self.paper.fit == "free" && pct == 100).key("Ctrl+0"));
        m.push(MenuItem::act(say("Two pages side by side"), "", "pairs").on(self.paper.pairs).key("D"));
        m.push(MenuItem::act(say("Dark paper"), "", "night").on(self.prefs.night).key("N"));
        self.menu = Some(MenuPopup::new(x, y, m));
    }

    pub fn open_note_context_menu(&mut self, n: &NoteItem, x: f32, y: f32) {
        let can = self.can_edit();
        let mut m = Vec::new();
        if matches!(n.kind.as_str(), "note" | "text") || !n.text.is_empty() {
            m.push(MenuItem::act(if can { say("Edit note") } else { say("Read note") }, "rename", "edit").key(say("Enter")));
        }
        if !n.text.is_empty() {
            m.push(MenuItem::act(say("Copy text"), "copy", "copy"));
        }
        if can {
            m.push(MenuItem::sep());
            m.push(MenuItem::act(say("Remove"), "trash", "remove").key(say("Del")).danger());
        }
        self.menu = Some(MenuPopup::new(x, y, m));
    }

    pub fn open_pages_context_menu(&mut self, x: f32, y: f32) {
        let m = vec![
            MenuItem::act(say("Rotate right"), "rotate", "pTurn:90").key("R"),
            MenuItem::act(say("Rotate left"), "undo", "pTurn:-90").key(say("Shift+R")),
            MenuItem::act(say("Duplicate"), "copy", "pDouble").key("D"),
            MenuItem::sep(),
            MenuItem::act(say("Insert pages after…"), "filePlus", "pInsert").key("U"),
            MenuItem::act(say("Blank page after"), "file", "pBlank"),
            MenuItem::act(say("Extract to a new PDF…"), "share", "pExtract").key("E"),
            MenuItem::sep(),
            MenuItem::act(say("Remove"), "trash", "pDelete").key(say("Del")).danger(),
        ];
        self.menu = Some(MenuPopup::new(x, y, m));
    }

    pub fn open_table_menu(&mut self, x: f32, y: f32) {
        let m = vec![
            MenuItem::act(say("Copy"), "copy", "copy").key("Ctrl+C"),
            MenuItem::act(say("Select all"), "check", "all").key("Ctrl+A"),
            MenuItem::sep(),
            MenuItem::act(say("Show formulas"), "", "formulas").on(self.table.formulas),
        ];
        self.menu = Some(MenuPopup::new(x, y, m));
    }

    pub fn open_shapes_menu(&mut self, x: f32, y: f32) {
        let items: Vec<MenuItem> = SHAPE_TOOLS
            .iter()
            .map(|&(id, glyph)| {
                let lbl = if id == "image" { say("An image…") } else { tool_label(id) };
                MenuItem::act(lbl, glyph, format!("tool:{id}")).on(self.tool == id)
            })
            .collect();
        self.menu = Some(MenuPopup::new(x, y, items));
    }

    pub fn open_size_menu(&mut self, x: f32, y: f32) {
        let items: Vec<MenuItem> = if self.tool == "text" {
            [9, 11, 12, 14, 18, 24, 36]
                .into_iter()
                .map(|sz| {
                    MenuItem::act(fill("Font size %1", &[&sz.to_string()]), "", format!("letter:{sz}"))
                        .on((self.prefs.text_size - sz as f64).abs() < 0.5)
                })
                .collect()
        } else {
            let vals: [f64; 5] = if self.tool == "brush" { [6.0, 9.0, 12.0, 18.0, 26.0] } else { [1.0, 2.0, 3.0, 5.0, 8.0] };
            let labels = [say("Very thin"), say("Thin"), say("Normal"), say("Thick"), say("Very thick")];
            let cur = self.prefs.width_of(&self.tool);
            vals.into_iter()
                .zip(labels)
                .map(|(v, lbl)| MenuItem::act(lbl, "", format!("width:{v}")).on((cur - v).abs() < 0.5))
                .collect()
        };
        self.menu = Some(MenuPopup::new(x, y, items));
    }

    // ── Escape / leave stack ──
    fn leave_step(&mut self, tx: &mut Tx) {
        if self.showing {
            self.stop_show(tx);
        } else if self.quick.open {
            self.quick.open = false;
        } else if self.paper.inline_text.is_some() || self.paper.note_bubble.is_some() || self.paper.active_field.is_some() {
            self.close_popups_and_commit();
        } else if !self.tool.is_empty() {
            self.tool.clear();
        } else if self.paper.has_sel() {
            self.paper.clear_sel();
        } else if self.paper.held.is_some() {
            self.paper.held = None;
        } else if !self.doc_query.is_empty() || !self.writer.query.is_empty() {
            self.search_edit.text.clear();
            self.trigger_doc_find("");
            self.writer.replacing = false;
        } else if self.arranging {
            if !self.paper.page_sel.is_empty() {
                self.paper.page_sel.clear();
            } else {
                self.arranging = false;
            }
        } else if self.marking {
            self.toggle_marking();
        } else if self.full {
            self.full = false;
            tx.set_full_screen(false);
        } else if self.mode == "home" {
            if !self.home_query.is_empty() {
                self.home_query.clear();
                self.search_edit.text.clear();
            } else {
                self.home_sel.clear();
            }
        }
    }

    // ── Keyboard (`KeyMap.js` parity) ──
    fn handle_key(&mut self, ev: &KeyEvent, tx: &mut Tx) -> bool {
        if matches!(ev.key, Key::Command('q' | 'Q')) {
            self.run_guarded(PendingGuard::Quit, tx);
            return true;
        }

        // Menu keyboard navigation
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
            if matches!(ev.key, Key::Escape) { self.prompt = None; return true; }
            return false;
        }
        if let Some(cf) = self.confirm.as_ref() {
            if matches!(ev.key, Key::Escape) {
                self.confirm = None;
                self.pending_guard = None;
                return true;
            }
            if matches!(ev.key, Key::Enter) {
                let act = cf.enter_action.clone();
                self.run_confirm_action(act, tx);
                return true;
            }
            return true;
        }
        if self.sign_pad.is_some() {
            if matches!(ev.key, Key::Escape) { self.sign_pad = None; return true; }
            return false;
        }

        // Active inline popup / form field
        if self.paper.inline_text.is_some() || self.paper.note_bubble.is_some() {
            if matches!(ev.key, Key::Escape) || (matches!(ev.key, Key::Enter) && ev.mods.ctrl) {
                self.close_popups_and_commit();
                return true;
            }
            return false;
        }
        if self.paper.active_field.is_some() {
            match ev.key {
                Key::Escape => { self.commit_active_field(); return true; }
                Key::Tab => { self.step_form_field(if ev.mods.shift { -1 } else { 1 }, tx); return true; }
                _ => return false,
            }
        }

        // Presentation mode
        if self.showing {
            match &ev.key {
                Key::Escape | Key::Function(5) => self.stop_show(tx),
                Key::Text(c) if c.eq_ignore_ascii_case("q") => self.stop_show(tx),
                Key::Right | Key::Down | Key::PageDown | Key::Enter => self.show_step(1, tx),
                Key::Text(c) if c == " " => self.show_step(1, tx),
                Key::Left | Key::Up | Key::PageUp | Key::Backspace => self.show_step(-1, tx),
                Key::Home => self.show_step(-1_000_000, tx),
                Key::End => self.show_step(1_000_000, tx),
                Key::Text(c) if c.eq_ignore_ascii_case("b") || c == "." => self.paper.show_black = !self.paper.show_black,
                _ => {}
            }
            return true;
        }

        // Active search or replace text inputs
        if self.search_edit.focused {
            match ev.key {
                Key::Escape => {
                    self.search_edit.focused = false;
                    self.leave_step(tx);
                    return true;
                }
                Key::Enter if self.mode == "open" => {
                    let q = self.search_edit.text.clone();
                    if q != self.doc_query {
                        self.trigger_doc_find(&q);
                    } else {
                        self.run_action(if ev.mods.shift { "hit:-1" } else { "hit:1" }, tx);
                    }
                    return true;
                }
                Key::Function(3) if self.mode == "open" => {
                    self.run_action(if ev.mods.shift { "hit:-1" } else { "hit:1" }, tx);
                    return true;
                }
                Key::Command('s' | 'S') if self.mode == "open" => {
                    self.run_action(if ev.mods.shift { "saveAs" } else { "save" }, tx);
                    return true;
                }
                _ => return false,
            }
        }
        if self.is_texted() && self.writer.replacing && self.writer.replace_edit.focused {
            match ev.key {
                Key::Escape => {
                    self.writer.replacing = false;
                    self.writer.replace_edit.focused = false;
                    return true;
                }
                Key::Enter => {
                    let by = self.writer.replace_edit.text.clone();
                    self.writer.swap_one(&by, &self.doc_file);
                    return true;
                }
                Key::Command('s' | 'S') => {
                    self.run_action(if ev.mods.shift { "saveAs" } else { "save" }, tx);
                    return true;
                }
                _ => return false,
            }
        }

        // Global Ctrl shortcuts
        match ev.key {
            Key::Command('o' | 'O') => { self.run_action("pick", tx); return true; }
            Key::Command('n' | 'N') => { self.run_action("newText", tx); return true; }
            Key::Command('w' | 'W') => {
                if self.mode == "open" { self.run_action("home", tx); } else { tx.quit(); }
                return true;
            }
            Key::Command('c' | 'C') if !self.is_texted() => { self.run_action("copy", tx); return true; }
            Key::Command('a' | 'A') if !self.is_texted() => { self.run_action("all", tx); return true; }
            _ => {}
        }

        if self.mode == "home" {
            match ev.key {
                Key::Command('1') => { self.run_action("tab:all", tx); return true; }
                Key::Command('2') => { self.run_action("tab:pdf", tx); return true; }
                Key::Command('3') => { self.run_action("tab:text", tx); return true; }
                Key::Command('4') => { self.run_action("tab:sheet", tx); return true; }
                Key::Command('5') => { self.run_action("tab:slides", tx); return true; }
                Key::Command('6') => { self.run_action("tab:star", tx); return true; }
                Key::Command('d' | 'D') => { self.run_action("star", tx); return true; }
                Key::Command('f' | 'F') => { tx.focus("doc-search", false); return true; }
                Key::Command('+' | '=') => { self.run_action("zoomIn", tx); return true; }
                Key::Command('-') => { self.run_action("zoomOut", tx); return true; }
                Key::Escape => { self.leave_step(tx); return true; }
                Key::Enter => { self.run_action("open", tx); return true; }
                Key::Function(2) => { self.run_action("rename", tx); return true; }
                Key::Function(11) => { self.run_action("full", tx); return true; }
                Key::Delete => { self.run_action("trash", tx); return true; }
                Key::Text(ref c) if c == " " => { self.run_action("look", tx); return true; }
                _ => return false,
            }
        }

        // Open-document Ctrl shortcuts
        match ev.key {
            Key::Command('s' | 'S') => { self.run_action(if ev.mods.shift { "saveAs" } else { "save" }, tx); return true; }
            Key::Command('p' | 'P') => { self.run_action("print", tx); return true; }
            Key::Command('f' | 'F') => { self.run_action("find", tx); return true; }
            Key::Command('z' | 'Z') => { self.run_action(if ev.mods.shift { "redo" } else { "undo" }, tx); return true; }
            Key::Command('y' | 'Y') => { self.run_action("redo", tx); return true; }
            Key::Command('g' | 'G') if self.is_paged() => { self.run_action("goto", tx); return true; }
            Key::Command('h' | 'H') => {
                if self.is_texted() { self.run_action("replace", tx); return true; }
                if self.is_paged() { self.run_action("tool:mark", tx); return true; }
            }
            Key::Command('u' | 'U') if self.is_paged() => { self.run_action("tool:under", tx); return true; }
            Key::Command('d' | 'D') => { self.run_action("star", tx); return true; }
            Key::Command('+' | '=') => { self.run_action("zoomIn", tx); return true; }
            Key::Command('-') => { self.run_action("zoomOut", tx); return true; }
            Key::Command('0') => { self.run_action("zoom:100", tx); return true; }
            _ => {}
        }

        if ev.mods.alt && matches!(ev.key, Key::Left) {
            self.run_action("home", tx);
            return true;
        }
        match ev.key {
            Key::Escape => { self.leave_step(tx); return true; }
            Key::Function(3) => { self.run_action(if ev.mods.shift { "hit:-1" } else { "hit:1" }, tx); return true; }
            Key::Function(11) => { self.run_action("full", tx); return true; }
            _ => {}
        }

        if self.is_texted() {
            return self.writer_handle_key(ev);
        }
        if self.is_sheeted() {
            return self.table_handle_key(ev);
        }
        if self.arranging {
            match &ev.key {
                Key::Text(c) if c.eq_ignore_ascii_case("r") => { self.run_action(if ev.mods.shift { "pTurn:-90" } else { "pTurn:90" }, tx); return true; }
                Key::Delete | Key::Backspace => { self.run_action("pDelete", tx); return true; }
                Key::Text(c) if c.eq_ignore_ascii_case("e") => { self.run_action("pExtract", tx); return true; }
                Key::Text(c) if c.eq_ignore_ascii_case("d") => { self.run_action("pDouble", tx); return true; }
                Key::Text(c) if c.eq_ignore_ascii_case("u") => { self.run_action("pInsert", tx); return true; }
                Key::Text(c) if c.eq_ignore_ascii_case("o") => { self.run_action("arrange", tx); return true; }
                _ => return self.page_list_handle_key(ev, tx),
            }
        }
        if self.is_paged() {
            match &ev.key {
                Key::Down => { self.paper_scroll_by(70.0); return true; }
                Key::Up => { self.paper_scroll_by(-70.0); return true; }
                Key::Right | Key::PageDown => { self.run_action("next", tx); return true; }
                Key::Left | Key::PageUp => { self.run_action("prev", tx); return true; }
                Key::Text(c) if c == " " => {
                    let step = (self.last_h.get() - TOP_UNDER - 84.0).max(120.0) * if ev.mods.shift { -0.9 } else { 0.9 };
                    self.paper_scroll_by(step);
                    return true;
                }
                Key::Home => { self.run_action("first", tx); return true; }
                Key::End => { self.run_action("last", tx); return true; }
                Key::Function(9) => { self.run_action("side:pages", tx); return true; }
                Key::Function(5) => { self.run_action("show", tx); return true; }
                Key::Delete | Key::Backspace => { self.run_action("remove", tx); return true; }
                Key::Enter => {
                    if self.paper.held.is_some() { self.run_action("edit", tx); return true; }
                    if !self.doc_query.is_empty() { self.run_action(if ev.mods.shift { "hit:-1" } else { "hit:1" }, tx); return true; }
                }
                Key::Text(c) if !ev.mods.ctrl && !ev.mods.alt => match c.as_str() {
                    "+" | "=" => { self.run_action("zoomIn", tx); return true; }
                    "-" => { self.run_action("zoomOut", tx); return true; }
                    "0" => { self.run_action("fit:auto", tx); return true; }
                    "w" | "W" => { self.run_action("fit:width", tx); return true; }
                    "p" | "P" => { self.run_action("fit:page", tx); return true; }
                    "d" | "D" => { self.run_action("pairs", tx); return true; }
                    "n" | "N" => { self.run_action("night", tx); return true; }
                    "i" | "I" => { self.run_action("side:index", tx); return true; }
                    "a" | "A" => { self.run_action("annotate", tx); return true; }
                    "o" | "O" => { self.run_action("arrange", tx); return true; }
                    "f" | "F" => { self.run_action("full", tx); return true; }
                    "1" if self.marking => { self.run_action("tool:mark", tx); return true; }
                    "2" if self.marking => { self.run_action("tool:under", tx); return true; }
                    "3" if self.marking => { self.run_action("tool:strike", tx); return true; }
                    "4" if self.marking => { self.run_action("tool:note", tx); return true; }
                    "5" if self.marking => { self.run_action("tool:text", tx); return true; }
                    "6" if self.marking => { self.run_action("tool:pen", tx); return true; }
                    "7" if self.marking => { self.run_action("tool:brush", tx); return true; }
                    "8" if self.marking => { self.run_action("tool:sign", tx); return true; }
                    "9" if self.marking => { self.run_action("tool:erase", tx); return true; }
                    _ => {}
                },
                _ => {}
            }
        }
        false
    }
}

fn view(s: &App, cx: &mut Cx<App>) -> El {
    let (w, h) = cx.window_size();
    s.last_w.set(w);
    s.last_h.set(h);
    let was_sized = s.sized.get();
    let w_changed = !was_sized || (w - s.prev_w.get()).abs() > 2.0;
    if w_changed {
        s.sized.set(true);
        s.prev_w.set(w);
        if s.is_paged()
            && let Some(h_app) = s.kit.handle.clone()
        {
            h_app.update(|app, _| {
                if let Some((p, f)) = app.paper.pending_jump.take() {
                    app.paper_go_to(p, f);
                } else {
                    app.paper_request_visible();
                }
            });
        }
    }
    let slim = w < 620.0;
    let rim = if slim { 10.0 } else { RIM };
    let max = cx.is_maximized();
    let sided = s.is_sided(w);
    let left_room = if sided { 212.0 + RIM } else { 0.0 };
    let headroom = if s.full && s.mode == "open" { 12.0 } else { TOP_UNDER };

    let mut root = window::ground(&s.kit);

    // ── Main content layer ──
    if s.mode == "home" {
        let (reading, bands) = s.build_home_shelf();
        let flat: Vec<String> = bands.iter().flat_map(|b| b.items.iter().map(|e| e.path.clone())).collect();
        *s.last_home_flat.borrow_mut() = flat;
        let footroom = if slim && h >= 420.0 { 60.0 + 2.0 * rim } else { rim };
        root = root.child(home::render_home(s, w, h, TOP_UNDER, footroom, &reading, &bands));
    } else if s.doc_loading {
        let t = &s.theme;
        let title = if s.doc_converting { say("Preparing document") } else { say("Opening") };
        let sub = if s.doc_converting { say("First time takes a few seconds") } else { s.doc_name() };
        root = root.child(
            el().pin(Some(0.0), Some(TOP_UNDER), Some(0.0), Some(0.0))
                .center()
                .child(
                    col()
                        .gap(12.0)
                        .center()
                        .child(
                            el().size(76.0, 76.0)
                                .radius(24.0)
                                .fill(t.soft())
                                .center()
                                .child(icon("docs", 34.0, t.accent_text)),
                        )
                        .child(text(title).font(title_font(s, 18.0)).color(t.text))
                        .child(quiet(t, sub)),
                ),
        );
    } else if let Some(tr) = s.doc_trouble.as_ref() {
        let is_pw = tr.code == "password";
        let ic = if is_pw { "lock" } else { "docs" };
        let act = Button::word(if is_pw { say("Enter password") } else { say("Back") })
            .size(36.0)
            .filled()
            .go(s, "tr-act", move |s, tx| {
                if is_pw { s.ask_password(tx); } else { s.run_action("home", tx); }
            });
        root = root.child(
            el().pin(Some(rim), Some(TOP_UNDER), Some(rim), Some(rim))
                .center()
                .child(el().w((w - 2.0 * rim).min(460.0)).child(blank(s, ic, tr.title.clone(), tr.text.clone(), Some(act)))),
        );
    } else if s.is_paged() && s.arranging {
        root = root.child(paper::render_page_board(s, w, h, TOP_UNDER, 68.0 + rim));
    } else if s.is_paged() {
        root = root.child(paper::render_paper(s, w, h, headroom, 68.0 + rim, left_room));
    } else if s.is_sheeted() {
        root = root.child(table::render_table(s, w, h, TOP_UNDER, 48.0 + 2.0 * rim));
    } else if s.is_texted() {
        root = root.child(writer::render_writer(s, w, h, TOP_UNDER, 48.0 + 2.0 * rim));
    }

    // ── Sidebar (Pages / Outline / Notes) ──
    if sided && !s.showing {
        root = root.child(paper::render_sidebar(s, h, TOP_UNDER));
    }

    // ── TopBar ──
    if !s.showing && (!s.full || s.mode == "home") {
        root = root.child(render_topbar(s, w, max, rim, slim));
    }

    // ── Context-sensitive bottom ActionBar ──
    if !s.showing {
        if let Some(bar) = render_bottom_bar(s, w, h, rim, slim, left_room) {
            root = root.child(bar);
        }
        // Newly created derived file banner
        if !s.made_path.is_empty() {
            let p_open = s.made_path.clone();
            let p_rev = s.made_path.clone();
            let t = &s.theme;
            root = root.child(
                row()
                    .pin(Some(left_room + rim), None, Some(rim), Some(60.0 + rim + 14.0))
                    .justify_center()
                    .child(
                        glass(t, 22.0, 0.94)
                            .h(44.0)
                            .px(8.0)
                            .child(
                                row()
                                    .h(44.0)
                                    .gap(6.0)
                                    .center_y()
                                    .child(text(base_name(&s.made_path)).font(font(13.0, 560.0)).color(t.text).truncate().max_w((w * 0.45).max(120.0)).pl(6.0))
                                    .child(Button::word(say("Open")).size(32.0).filled().go(s, "md-open", move |s, tx| {
                                        s.made_path.clear();
                                        s.open_file(&p_open, None, tx);
                                    }))
                                    .child(Button::sign("folder", say("Show in folder")).size(32.0).go(s, "md-rev", move |s, _| {
                                        s.made_path.clear();
                                        bridge::spawn_detached(&["show".into(), p_rev.clone()]); // untranslated
                                    })),
                            ),
                    ),
            );
        }
    }

    // ── QuickLook (Start page), Show (Presentation), Menus, Dialogs, Toast ──
    if let Some(ql) = home::render_home_quicklook(s, w, h) {
        root = root.child(ql);
    }
    if s.showing {
        root = root.child(paper::render_show(s, w, h));
    }
    if let Some(m) = dialogs::render_menu(s, w, h) { root = root.child(m); }
    if let Some(p) = dialogs::render_prompt(s, w) { root = root.child(p); }
    if let Some(c) = dialogs::render_confirm(s, w) { root = root.child(c); }
    if let Some(sp) = dialogs::render_sign_pad(s, w) { root = root.child(sp); }
    if let Some(toast) = window::toast(&s.kit, left_room + rim) {
        let lift = if s.mode == "home" && !slim { 10.0 } else { 66.0 };
        root = root.child(el().pin(Some(0.0), Some(0.0), Some(0.0), Some(lift)).child(toast));
    }
    window::edges(root)
}

fn render_topbar(s: &App, w: f32, max: bool, rim: f32, slim: bool) -> El {
    let t = &s.theme;
    let is_home = s.mode == "home";
    let tight = w < 520.0;

    let mut lead = row().gap(6.0).center_y().min_w(0.0).shrink();
    if !is_home {
        lead = lead.child(Button::sign("back", say("Back to your documents  ·  Alt+←")).size(36.0).go(s, "tb-back", |s, tx| {
            s.run_action("home", tx);
        }));
    } else {
        lead = lead.child(el().size(36.0, 36.0).center().child(icon("docs", 21.0, t.accent_text)));
    }

    if !is_home || !slim {
        let title_str = if is_home {
            say("Documents")
        } else if s.fresh {
            say("New text")
        } else {
            s.doc_name()
        };
        let state_str = if is_home || s.doc_loading {
            String::new()
        } else if s.doc_saving {
            say("Saving…")
        } else if s.is_dirty() {
            say("Unsaved")
        } else if s.fresh {
            say("Press Ctrl+S to save")
        } else if s.doc_info.as_ref().is_some_and(|i| i.office) {
            fill("%1 preview", &[&file_ext(&s.doc_file).to_uppercase()])
        } else if s.doc_info.is_some() {
            say("Saved")
        } else {
            String::new()
        };
        let mut names = col()
            .min_w(0.0)
            .shrink()
            .child(
                text(title_str)
                    .font(title_font(s, if state_str.is_empty() { 17.5 } else { 14.5 }))
                    .color(t.text)
                    .truncate()
                    .min_w(0.0)
                    .shrink(),
            );
        if !state_str.is_empty() && !tight {
            names = names.child(quiet(t, state_str).truncate().min_w(0.0).shrink());
        }
        lead = lead.child(names);
    }

    // Center island: Start page category tabs OR Page Organizer status pill
    let center_el = if is_home && !slim {
        let compact = w < 1240.0;
        let opts: Vec<(String, &'static str, String)> = TABS
            .iter()
            .map(|&(id, ic)| (id.into(), if compact { ic } else { "" }, tab_label(id)))
            .collect();
        Some(glass(t, 20.0, 0.88).h(40.0).px(4.0).center_y().child(signs(s, "home-tabs", s.tab, opts, |s, id| {
            s.home_query.clear();
            s.search_edit.text.clear();
            s.home_sel.clear();
            s.tab = match id {
                "pdf" => "pdf",
                "text" => "text",
                "sheet" => "sheet",
                "slides" => "slides",
                "star" => "star",
                _ => "all",
            };
        })))
    } else if s.arranging && !slim {
        let msg = if s.paper.page_sel.is_empty() {
            say("Drag pages to reorder them")
        } else {
            plural(s.paper.page_sel.len(), "page selected", "pages selected")
        };
        Some(glass(t, 20.0, 0.88).h(40.0).px(16.0).center().child(text(msg).font(font(13.0, 640.0)).color(t.text)))
    } else {
        None
    };

    // Right tools — fixed columns per mode (disabled items fade in place without shifting siblings)
    let mut tools = row().gap(4.0).center_y();
    let show_search = !s.arranging && (is_home || s.doc_info.is_some() || s.fresh);
    if show_search {
        let sw = if tight {
            96.0
        } else if is_home {
            (w * 0.22).clamp(130.0, 220.0)
        } else {
            (w * 0.24).clamp(120.0, 240.0)
        };
        let hint = if tight {
            say("Search")
        } else if is_home {
            say("Search documents")
        } else {
            say("Find in document")
        };
        let search_el = boxed(
            t,
            "search",
            input(t, "doc-search", &s.search_edit, &hint, false)
                .on_edit(edit_access(|s: &mut App| {
                    s.on_search_edited();
                    &mut s.search_edit
                }))
                .on_submit(|s: &mut App, _| {
                    let q = s.search_edit.text.clone();
                    if s.mode == "open" {
                        let cur = if s.is_texted() { &s.writer.query } else { &s.doc_query };
                        if cur == &q { s.next_hit(1); } else { s.trigger_doc_find(&q); }
                    }
                }),
        )
        .w(sw)
        .h(36.0);
        tools = tools.child(search_el);

        if !is_home && !s.search_edit.text.is_empty() {
            let (hit_n, hit_i) = if s.is_texted() {
                (s.writer.hits.len(), s.writer.hit)
            } else {
                (s.doc_hits.len(), s.doc_hit)
            };
            let lbl = if hit_n > 0 {
                if s.doc_searching {
                    fill("%1 of %2+", &[&(hit_i + 1).max(1).to_string(), &hit_n.to_string()])
                } else {
                    fill("%1 of %2", &[&(hit_i + 1).max(1).to_string(), &hit_n.to_string()])
                }
            } else if s.doc_searching {
                "…".into() // untranslated
            } else {
                say("Nothing")
            };
            tools = tools.child(quiet(t, lbl).px(4.0));
            if !slim {
                let mut prev_h = Button::sign("up", say("Previous  ·  Shift+F3")).size(32.0).go(s, "fh-prev", |s, _| s.next_hit(-1));
                let mut next_h = Button::sign("chev", say("Next  ·  F3")).size(32.0).go(s, "fh-next", |s, _| s.next_hit(1));
                if hit_n <= 1 {
                    prev_h = prev_h.opacity(0.35);
                    next_h = next_h.opacity(0.35);
                }
                tools = tools.child(prev_h).child(next_h);
            }
        }
    }

    if is_home {
        tools = tools.child(Button::sign("plus", say("Open, write, or merge")).size(36.0).go(s, "tb-add", |s, _| s.open_create_menu()));
    } else if s.doc_trouble.is_none() {
        let can_undo = if s.is_texted() { !s.writer.undo_stack.is_empty() } else { s.doc_undoable };
        let can_redo = if s.is_texted() { !s.writer.redo_stack.is_empty() } else { s.doc_redoable };
        let dirty = s.is_dirty();
        let editable_doc = s.is_texted() || (s.is_paged() && s.can_edit());
        if editable_doc && !slim {
            let mut u_b = Button::sign("undo", say("Undo  ·  Ctrl+Z")).size(36.0).go(s, "tb-undo", |s, tx| {
                if s.is_texted() { if !s.writer.undo_stack.is_empty() { s.run_action("undo", tx); } }
                else if s.doc_undoable { s.run_action("undo", tx); }
            });
            if !can_undo { u_b = u_b.opacity(0.35); }
            let mut r_b = Button::sign("redo", say("Redo  ·  Ctrl+Y")).size(36.0).go(s, "tb-redo", |s, tx| {
                if s.is_texted() { if !s.writer.redo_stack.is_empty() { s.run_action("redo", tx); } }
                else if s.doc_redoable { s.run_action("redo", tx); }
            });
            if !can_redo { r_b = r_b.opacity(0.35); }
            let mut s_b = if dirty {
                Button::word(say("Save")).size(34.0).filled()
            } else {
                Button::word(say("Save")).size(34.0)
            }
            .go(s, "tb-save", |s, tx| {
                if s.is_dirty() || s.fresh { s.run_action("save", tx); }
            });
            if !dirty && !s.fresh { s_b = s_b.opacity(0.35); }
            tools = tools.child(u_b).child(r_b).child(s_b);
        } else if editable_doc && slim && (dirty || s.fresh) {
            tools = tools.child(Button::sign("save", say("Save")).size(36.0).filled().go(s, "tb-save", |s, tx| s.run_action("save", tx)));
        }
        if s.is_paged() && !s.arranging && w >= 700.0 {
            let sided = !s.prefs.side.is_empty();
            tools = tools.child(
                Button::sign("sidebar", say("Pages, contents, and notes  ·  F9"))
                    .size(36.0)
                    .on(sided)
                    .go(s, "tb-side", |s, tx| {
                        let target = if s.prefs.side.is_empty() { "pages" } else { &s.prefs.side.clone() };
                        s.run_action(&format!("side:{target}"), tx);
                    }),
            );
        }
        if s.is_texted() && s.is_markdown() && !slim {
            let tip = if s.writer.preview { say("Write") } else { say("Preview") };
            tools = tools.child(Button::sign("eye", tip).size(36.0).on(s.writer.preview).go(s, "tb-prev", |s, tx| s.run_action("preview", tx)));
        }
        if !s.arranging {
            tools = tools.child(Button::sign("more", say("More")).size(36.0).go(s, "tb-more", |s, _| s.open_more_menu()));
        }
    }

    tools = tools.child(window::buttons(s, w < 460.0, max, |s, tx| s.run_guarded(PendingGuard::Quit, tx)));

    row()
        .key("doc-topbar")
        .absolute(rim, 0.0)
        .w(w - 2.0 * rim)
        .h(TOP_UNDER)
        .gap(if tight { 4.0 } else { 8.0 })
        .center_y()
        .window_drag()
        .child(lead)
        .child(el().grow(1.0).min_w(0.0))
        .children(center_el)
        .child(el().grow(1.0).min_w(0.0))
        .child(tools)
}

fn bar_sep(t: &nakar_kit::theme::Theme) -> El {
    el().w(1.0).h(20.0).mx(4.0).fill(t.ink(0.14))
}

fn render_bottom_bar(s: &App, w: f32, h: f32, rim: f32, slim: bool, left_room: f32) -> Option<El> {
    let t = &s.theme;
    let wrap_bar = |key: &'static str, content: El| -> El {
        row()
            .key(key)
            .pin(Some(left_room + rim), None, Some(rim), Some(rim))
            .justify_center()
            .child(glass(t, 22.0, 0.94).h(46.0).px(6.0).center_y().on_press(|_: &mut App| {}).child(content))
    };

    // Narrow start page tabs
    if s.mode == "home" {
        if slim && h >= 420.0 && !s.quick.open {
            let opts: Vec<(String, &'static str, String)> = TABS.iter().map(|&(id, ic)| (id.into(), ic, tab_label(id))).collect();
            return Some(wrap_bar("bar-home-tabs", signs(s, "nb-tabs", s.tab, opts, |s, id| {
                s.home_query.clear();
                s.search_edit.text.clear();
                s.home_sel.clear();
                s.tab = match id {
                    "pdf" => "pdf",
                    "text" => "text",
                    "sheet" => "sheet",
                    "slides" => "slides",
                    "star" => "star",
                    _ => "all",
                };
            })));
        }
        return None;
    }

    if s.doc_loading || s.doc_trouble.is_some() {
        return None;
    }

    // ── PDF Reading bar ──
    if s.is_paged() && !s.arranging && !s.marking && !s.full {
        let m = s.paper_metrics();
        let cur_row = m.current_row(s.paper.scroll_y, h);
        let cur_page = m.current_page(s.paper.scroll_y, h);
        let pages = s.doc_info.as_ref().map_or(0, |i| i.pages);
        let at_end = s.paper.scroll_y >= m.content_h - h - 4.0;
        let can_edit = s.can_edit();
        let is_slides = s.doc_info.as_ref().is_some_and(|i| i.sort_kind(&s.doc_file) == "slides");

        let mut r = row().h(46.0).gap(2.0).center_y();
        if !slim {
            let mut pb = Button::sign("back", say("Previous page  ·  ←")).size(34.0).go(s, "rd-prev", |s, tx| s.run_action("prev", tx));
            if cur_row == 0 { pb = pb.opacity(0.35); }
            r = r.child(pb);
        }
        r = r.child(
            Button::word(fill("%1 of %2", &[&(cur_page + 1).to_string(), &pages.to_string()]))
                .size(34.0)
                .plain()
                .go(s, "rd-goto", |s, tx| s.run_action("goto", tx)),
        );
        if !slim {
            let mut nb = Button::sign("forward", say("Next page  ·  →")).size(34.0).go(s, "rd-next", |s, tx| s.run_action("next", tx));
            if at_end { nb = nb.opacity(0.35); }
            r = r.child(nb).child(bar_sep(t));
        }
        let looks_x = (left_room + (w - left_room) * 0.5 - 120.0).max(16.0);
        let looks_y = (h - 260.0).max(TOP_UNDER);
        r = r
            .child(Button::sign("minus", say("Zoom out  ·  −")).size(34.0).go(s, "rd-zout", |s, tx| s.run_action("zoomOut", tx)))
            .child(Button::word(fill("%1%", &[&m.percent.to_string()])).size(34.0).plain().go(s, "rd-pct", move |s, _| {
                s.open_looks_menu(looks_x, looks_y);
            }))
            .child(Button::sign("plus", say("Zoom in  ·  +")).size(34.0).go(s, "rd-zin", |s, tx| s.run_action("zoomIn", tx)));

        if can_edit {
            r = r.child(bar_sep(t));
            let ann_btn = if w >= 820.0 {
                Button { name: say("Highlight, write, and sign  ·  A"), sign: "marker", word: say("Annotate"), size: 34.0, filled: false, soft: false, on: false, danger: false, faint: false }
            } else {
                Button::sign("marker", say("Highlight, write, and sign  ·  A")).size(34.0)
            };
            r = r.child(ann_btn.go(s, "rd-ann", |s, tx| s.run_action("annotate", tx)));
            if !slim {
                let pg_btn = if w >= 940.0 {
                    Button { name: say("Reorder, rotate, and remove pages  ·  O"), sign: "grid", word: say("Pages"), size: 34.0, filled: false, soft: false, on: false, danger: false, faint: false }
                } else {
                    Button::sign("grid", say("Reorder, rotate, and remove pages  ·  O")).size(34.0)
                };
                r = r.child(pg_btn.go(s, "rd-pgs", |s, tx| s.run_action("arrange", tx)));
            }
        }
        if is_slides && !slim {
            r = r.child(
                Button { name: "F5".into(), sign: "play", word: say("Present"), size: 34.0, filled: true, soft: false, on: false, danger: false, faint: false }
                    .go(s, "rd-show", |s, tx| s.run_action("show", tx)),
            );
        }
        return Some(wrap_bar("bar-reads", r));
    }

    // ── PDF Annotation bar ──
    if s.is_paged() && s.marking && !s.arranging {
        let mut r = row().h(46.0).gap(2.0).center_y();
        for (idx, &(id, glyph)) in DRAW_TOOLS.iter().enumerate() {
            if w < 560.0 && (4..=6).contains(&idx) {
                continue;
            }
            let on = s.tool == id;
            let tip = format!("{}  ·  {}", tool_label(id), idx + 1);
            r = r.child(Button::sign(glyph, tip).size(34.0).on(on).go(s, format!("mt-{id}"), move |s, tx| {
                s.run_action(&format!("tool:{id}"), tx);
            }));
        }
        let shape_on = SHAPE_TOOLS.iter().any(|&(id, _)| id == s.tool);
        let sh_x = (left_room + (w - left_room) * 0.5).max(16.0);
        let sh_y = (h - 240.0).max(TOP_UNDER);
        r = r.child(
            Button::sign("shapes", if shape_on { tool_label(&s.tool) } else { say("Shapes and images") })
                .size(34.0)
                .on(shape_on)
                .go(s, "mt-shapes", move |s, _| s.open_shapes_menu(sh_x, sh_y)),
        );
        if tool_is_colored(&s.tool) && w >= 760.0 {
            r = r.child(bar_sep(t));
            let cur_col = s.prefs.color_of(&s.tool);
            for &hex in TOOL_COLORS {
                let on = cur_col.eq_ignore_ascii_case(hex);
                let c = parse_hex_color(hex, t.accent);
                r = r.child(
                    el().size(24.0, 34.0)
                        .center()
                        .cursor(Cursor::Pointer)
                        .on_press(move |s: &mut App, tx: &mut Tx| s.run_action(&format!("color:{hex}"), tx))
                        .child(
                            el().size(if on { 20.0 } else { 15.0 }, if on { 20.0 } else { 15.0 })
                                .radius(10.0)
                                .fill(c)
                                .border(if on { 2.5 } else { 1.0 }, if on { t.text } else { t.ink(0.24) }),
                        ),
                );
            }
        }
        if tool_is_thick(&s.tool) || s.tool == "text" {
            let lbl = if s.tool == "text" {
                fill("Font %1", &[&(s.prefs.text_size.round() as i32).to_string()])
            } else {
                fill("%1 pt", &[&(s.prefs.width_of(&s.tool).round() as i32).to_string()])
            };
            r = r.child(Button::word(lbl).size(32.0).plain().go(s, "mt-sz", move |s, _| s.open_size_menu(sh_x, sh_y)));
        }
        if s.tool == "sign" {
            r = r.child(Button::word(say("New signature")).size(32.0).go(s, "mt-newsig", |s, tx| s.run_action("newSign", tx)));
        }
        r = r.child(bar_sep(t)).child(Button::word(say("Done")).size(34.0).go(s, "mt-done", |s, _| s.toggle_marking()));
        return Some(wrap_bar("bar-marks", r));
    }

    // ── PDF Page Organizer bar ──
    if s.is_paged() && s.arranging {
        let some = !s.paper.page_sel.is_empty();
        let words = w >= 1000.0;
        let mk = |ic: &'static str, lbl: String, act: &'static str, enabled: bool, danger: bool| -> El {
            let b = if words {
                Button { name: lbl.clone(), sign: ic, word: lbl, size: 34.0, filled: false, soft: false, on: false, danger, faint: false }
            } else {
                let mut x = Button::sign(ic, lbl).size(34.0);
                if danger { x = x.danger(); }
                x
            };
            let mut el_b = b.go(s, format!("po-{act}"), move |s, tx| {
                if enabled { s.run_action(act, tx); }
            });
            if !enabled { el_b = el_b.opacity(0.35); }
            el_b
        };
        let r = row()
            .h(46.0)
            .gap(4.0)
            .center_y()
            .child(mk("undo", say("Rotate left  ·  Shift+R"), "pTurn:-90", some, false))
            .child(mk("redo", say("Rotate right  ·  R"), "pTurn:90", some, false))
            .child(mk("copy", say("Duplicate"), "pDouble", some, false))
            .child(mk("share", say("Extract to new PDF"), "pExtract", some, false))
            .child(mk("filePlus", say("Add"), "pInsert", true, false))
            .child(mk("trash", say("Remove"), "pDelete", some, true))
            .child(bar_sep(t))
            .child(Button::word(say("Done")).size(34.0).go(s, "po-done", |s, _| s.toggle_arranging()));
        return Some(wrap_bar("bar-sorts", r));
    }

    // ── Spreadsheet bottom bar ──
    if s.is_sheeted() {
        let sheets = s.doc_info.as_ref().map(|i| i.sheets.as_slice()).unwrap_or(&[]);
        let cur_val = if s.table.several() {
            s.table.stat_text()
        } else {
            let d = s.table.cell(s.table.a.0, s.table.a.1);
            if let Some(c) = d && !c.formula.is_empty() {
                format!("={}", c.formula)
            } else {
                s.table.cell_text(d)
            }
        };
        let mut r = row()
            .h(46.0)
            .gap(6.0)
            .center_y()
            .child(text(s.table.place_label()).font(font(13.0, 680.0)).color(t.text).pl(10.0));
        if !cur_val.is_empty() && (w >= 400.0 || sheets.len() < 2) {
            r = r.child(quiet(t, cur_val).truncate().max_w((w * 0.3).max(80.0)));
        }
        r = r.child(bar_sep(t));
        if sheets.len() > 1 {
            let opts: Vec<(String, String)> = sheets.iter().enumerate().map(|(i, sh)| (i.to_string(), sh.name.clone())).collect();
            r = r.child(segments(s, "sh-tabs", &s.table.sheet.to_string(), opts, |s, id| {
                if let Ok(i) = id.parse::<usize>() {
                    s.table_show(i);
                }
            }));
        }
        if !slim {
            r = r
                .child(Button::sign("minus", say("Zoom out")).size(32.0).go(s, "sh-zout", |s, tx| s.run_action("zoomOut", tx)))
                .child(text(fill("%1%", &[&(s.table.mag * 100.0).round().to_string()])).font(font(12.5, 540.0)).color(t.text))
                .child(Button::sign("plus", say("Zoom in")).size(32.0).go(s, "sh-zin", |s, tx| s.run_action("zoomIn", tx)));
        }
        return Some(wrap_bar("bar-sheets", r));
    }

    // ── Text / Markdown writer bottom bar ──
    if s.is_texted() {
        if s.writer.replacing {
            let mut rep_one = Button::word(say("Replace")).size(32.0).go(s, "wr-one", |s, _| {
                let by = s.writer.replace_edit.text.clone();
                let f = s.doc_file.clone();
                s.writer.swap_one(&by, &f);
            });
            if s.writer.hit < 0 { rep_one = rep_one.opacity(0.35); }
            let mut rep_all = Button::word(say("All")).size(32.0).go(s, "wr-all", |s, _| s.writer_swap_all());
            if s.writer.hits.is_empty() { rep_all = rep_all.opacity(0.35); }
            let r = row()
                .h(46.0)
                .gap(6.0)
                .center_y()
                .child(
                    boxed(
                        t,
                        "",
                        input(t, "wr-rep", &s.writer.replace_edit, &say("Replace with…"), false)
                            .on_edit(edit_access(|s: &mut App| &mut s.writer.replace_edit))
                            .on_submit(|s: &mut App, _| {
                                let by = s.writer.replace_edit.text.clone();
                                let f = s.doc_file.clone();
                                s.writer.swap_one(&by, &f);
                            }),
                    )
                    .w((w * 0.28).clamp(130.0, 220.0))
                    .h(34.0),
                )
                .child(rep_one)
                .child(rep_all)
                .child(Button::sign("close", say("Close")).size(32.0).go(s, "wr-cls", |s, _| s.writer.replacing = false));
            return Some(wrap_bar("bar-replace", r));
        }

        let words = plural(s.writer.words, "word", "words");
        let mut meta_parts = vec![fill("Line %1, column %2", &[&s.writer.row.to_string(), &s.writer.col_pos.to_string()])];
        if let Some(enc) = s.doc_info.as_ref().map(|i| i.encoding.as_str())
            && !enc.is_empty()
            && !enc.eq_ignore_ascii_case("utf-8")
            && !enc.eq_ignore_ascii_case("utf8")
        {
            meta_parts.push(enc.to_string());
        }
        if s.writer.locked {
            meta_parts.push(say("Read-only"));
        }
        let mut r = row()
            .h(46.0)
            .gap(6.0)
            .center_y()
            .child(text(words).font(font(13.0, 620.0)).color(t.text).pl(10.0));
        if !slim {
            r = r.child(quiet(t, meta_parts.join("  ·  ")).px(6.0));
        }
        r = r
            .child(bar_sep(t))
            .child(Button::sign("minus", say("Smaller text")).size(32.0).go(s, "wr-zout", |s, tx| s.run_action("zoomOut", tx)))
            .child(Button::sign("plus", say("Larger text")).size(32.0).go(s, "wr-zin", |s, tx| s.run_action("zoomIn", tx)));
        if !s.writer.locked && !slim {
            r = r.child(Button::sign("refresh", say("Find and replace  ·  Ctrl+H")).size(32.0).go(s, "wr-findrep", |s, tx| s.run_action("replace", tx)));
        }
        return Some(wrap_bar("bar-writer", r));
    }

    None
}

fn url_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else if b == b' ' {
            out.push('+');
        } else {
            use std::fmt::Write;
            let _ = write!(&mut out, "%{b:02X}");
        }
    }
    out
}

fn keys(s: &mut App, ev: &KeyEvent, tx: &mut Tx) -> bool {
    s.handle_key(ev, tx)
}

fn leave(s: &mut App, tx: &mut Tx) -> CloseResponse {
    s.close_popups_and_commit();
    if !s.is_dirty() {
        s.keep_place();
        return CloseResponse::Close;
    }
    s.run_guarded(PendingGuard::Quit, tx);
    CloseResponse::Defer
}

pub fn main() {
    let spec = AppSpec {
        on_key: Some(keys),
        ..AppSpec::new(say("Documents"), (1320.0, 860.0), App::default_empty, view)
    };
    window::run("org.nakar.documents", spec, App::new, leave);
}

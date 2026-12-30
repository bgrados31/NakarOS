//! NakarOS Store — Rune UI + Blood pure logic over the `nakar store listen` engine.
#![deny(unsafe_code)]

mod bridge;
mod dialogs;
mod model;
mod pages;

use bridge::{StoreTalk, open_external_url, run_file_chooser};
use dialogs::{
    ConfirmDialog, ConfirmKind, MenuItem, MenuPopup, render_confirm, render_file_dialog,
    render_lightbox, render_menu, render_remotes_dialog, render_versions_dialog,
};
use model::{
    AppDetail, AppItem, CollectionItem, FileInspection, HomeData, JobItem, QueueData, RemoteItem,
    SearchResult, ShotItem, UpdateItem, VersionCommit, local_image_if_path, op_done, op_verb,
    starter_collections_json, xdg_dir,
};
use nakar_kit::{
    Kit,
    parts::{Button, RIM, boxed, font, glass, icon, input, segments},
    window,
    words::{fill, say},
};
use pages::{
    render_app_art, render_entry, render_explore, render_mine, render_news, render_search,
    render_start,
};
use rune::{
    AppHandle, AppSpec, CloseResponse, Color, Cursor, Cx, El, Key, KeyEvent, TextEdit, Tx, col,
    edit_access, el, row, text,
};
use serde_json::{Value, json};
use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
    env,
    ops::{Deref, DerefMut},
    thread,
    time::Duration,
};

pub const TOP_UNDER: f32 = 66.0;

#[derive(Debug, Clone, Default)]
pub struct InstalledCounters {
    pub all: usize,
    pub flathub: usize,
    pub nix: usize,
    pub file: usize,
    pub system: usize,
    pub unused: usize,
}

impl InstalledCounters {
    pub fn from_json(v: &Value) -> Self {
        Self {
            all: v.get("all").and_then(Value::as_u64).unwrap_or(0) as usize,
            flathub: v.get("flathub").and_then(Value::as_u64).unwrap_or(0) as usize,
            nix: v.get("nix").and_then(Value::as_u64).unwrap_or(0) as usize,
            file: v.get("file").and_then(Value::as_u64).unwrap_or(0) as usize,
            system: v.get("system").and_then(Value::as_u64).unwrap_or(0) as usize,
            unused: v.get("unused").and_then(Value::as_u64).unwrap_or(0) as usize,
        }
    }

    pub fn of(&self, id: &str) -> usize {
        match id {
            "flathub" => self.flathub,
            "nix" => self.nix,
            "file" => self.file,
            "system" => self.system,
            "unused" => self.unused,
            _ => self.all,
        }
    }
}

pub struct ActionState {
    pub kind: &'static str,
    pub label: String,
    pub icon: &'static str,
    pub can: bool,
    pub progress: f32,
}

pub struct App {
    pub kit: Kit<App>,
    pub handle: Option<AppHandle<App>>,
    pub talk: Option<StoreTalk>,

    pub ready: bool,
    pub offline: bool,
    pub apps_catalog: usize,
    pub auto_update: bool,
    pub verify_daily: bool,
    pub full_screen: bool,
    pub last_size: Cell<(f32, f32)>,

    // Primary navigation: "start" | "explore" | "library" | "updates"
    pub page: &'static str,
    pub active_collection: Option<CollectionItem>,
    pub hero_index: usize,
    pub home: HomeData,
    pub home_loaded: bool,

    // Browse ("explore")
    pub cat_key: String,
    pub cat_sort: String,
    pub cat_origin: String,
    pub cat_verified: bool,
    pub cat_items: Vec<AppItem>,
    pub cat_total: usize,
    pub cat_loading: bool,
    cat_req_id: u64,

    // Search
    pub query: String,
    pub search_edit: TextEdit,
    pub search_open: bool,
    pub search_origin: String,
    pub search_verified: bool,
    pub search_res: SearchResult,
    pub search_loading: bool,
    search_seq: u64,
    search_req_id: u64,

    // App Detail ("entry")
    pub detail_card: Option<AppItem>,
    pub detail: Option<AppDetail>,
    pub detail_loading: bool,
    pub shot_offset: usize,
    pub desc_expanded: bool,
    detail_req_id: u64,

    // My apps ("library")
    pub installed_items: Vec<AppItem>,
    pub installed_map: HashMap<String, AppItem>,
    pub installed_counters: InstalledCounters,
    pub installed_total_bytes: u64,
    pub lib_filter: String,
    pub lib_sort: String,
    pub lib_loading: bool,
    lib_req_id: u64,

    // Updates & Queue ("updates")
    pub updates: Vec<UpdateItem>,
    pub updates_map: HashMap<String, UpdateItem>,
    pub updates_last_check: i64,
    pub updates_loading: bool,
    pub queue: QueueData,
    pub history_all: bool,
    pub recovery_name: String,

    // Dialogs & overlays
    pub remotes: Vec<RemoteItem>,
    pub remotes_open: bool,
    pub rem_name_edit: TextEdit,
    pub rem_url_edit: TextEdit,

    pub versions_open: bool,
    pub versions_loading: bool,
    pub versions_list: Vec<VersionCommit>,
    pub versions_app_id: String,
    pub versions_app_name: String,

    pub file_inspect: Option<FileInspection>,
    pub file_name_edit: TextEdit,

    pub lightbox_open: bool,
    pub lightbox_shots: Vec<ShotItem>,
    pub lightbox_index: usize,

    pub menu: Option<MenuPopup>,
    pub confirm: Option<ConfirmDialog>,

    // Cached remote image URLs -> local paths
    pub img_cache: HashMap<String, String>,
    pub img_asked: RefCell<HashSet<String>>,
}

impl Deref for App {
    type Target = Kit<App>;
    fn deref(&self) -> &Self::Target {
        &self.kit
    }
}

impl DerefMut for App {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.kit
    }
}

impl App {
    fn default_empty() -> Self {
        Self {
            kit: Kit::default(),
            handle: None,
            talk: None,
            ready: false,
            offline: false,
            apps_catalog: 0,
            auto_update: true,
            verify_daily: true,
            full_screen: false,
            last_size: Cell::new((1200.0, 780.0)),
            page: "start", // untranslated
            active_collection: None,
            hero_index: 0,
            home: HomeData::default(),
            home_loaded: false,
            cat_key: "all".into(),       // untranslated
            cat_sort: "relevance".into(), // untranslated
            cat_origin: "flathub".into(), // untranslated
            cat_verified: false,
            cat_items: Vec::new(),
            cat_total: 0,
            cat_loading: false,
            cat_req_id: 0,
            query: String::new(),
            search_edit: TextEdit::new(""),
            search_open: false,
            search_origin: "all".into(), // untranslated
            search_verified: false,
            search_res: SearchResult::default(),
            search_loading: false,
            search_seq: 0,
            search_req_id: 0,
            detail_card: None,
            detail: None,
            detail_loading: false,
            shot_offset: 0,
            desc_expanded: false,
            detail_req_id: 0,
            installed_items: Vec::new(),
            installed_map: HashMap::new(),
            installed_counters: InstalledCounters::default(),
            installed_total_bytes: 0,
            lib_filter: "all".into(), // untranslated
            lib_sort: "name".into(),  // untranslated
            lib_loading: false,
            lib_req_id: 0,
            updates: Vec::new(),
            updates_map: HashMap::new(),
            updates_last_check: 0,
            updates_loading: false,
            queue: QueueData::default(),
            history_all: false,
            recovery_name: String::new(),
            remotes: Vec::new(),
            remotes_open: false,
            rem_name_edit: TextEdit::new(""),
            rem_url_edit: TextEdit::new(""),
            versions_open: false,
            versions_loading: false,
            versions_list: Vec::new(),
            versions_app_id: String::new(),
            versions_app_name: String::new(),
            file_inspect: None,
            file_name_edit: TextEdit::new(""),
            lightbox_open: false,
            lightbox_shots: Vec::new(),
            lightbox_index: 0,
            menu: None,
            confirm: None,
            img_cache: HashMap::new(),
            img_asked: RefCell::new(HashSet::new()),
        }
    }

    pub fn new(handle: AppHandle<App>) -> Self {
        let mut app = Self::default_empty();
        app.kit.handle = Some(handle.clone());
        app.handle = Some(handle.clone());
        app.talk = Some(StoreTalk::new(handle));
        app.bootstrap();

        let start_arg = env::var("NAKAR_FILE")
            .ok()
            .filter(|s| !s.is_empty())
            .or_else(|| env::args().nth(1).filter(|s| !s.starts_with('-')));
        if let Some(entry) = start_arg {
            app.resolve_entry(&entry);
        }

        app
    }

    fn ask(
        &mut self,
        what: &str,
        opts: Value,
        cb: impl FnOnce(Value, &mut App, &mut Tx) + Send + 'static,
    ) -> u64 {
        if let Some(t) = &mut self.talk {
            t.ask(what, opts, cb)
        } else {
            0
        }
    }

    fn cancel_req(&mut self, id: u64) {
        if let Some(t) = &mut self.talk {
            t.cancel(id);
        }
    }

    fn bootstrap(&mut self) {
        self.load_state();
        self.load_home();
        self.load_installed(false);
        self.load_updates(false);
        self.load_queue();
        self.load_remotes();
    }

    fn load_state(&mut self) {
        self.ask("state", json!({}), |res, s, _| {
            if res.get("ok").and_then(Value::as_bool) != Some(true) {
                return;
            }
            s.ready = true;
            s.offline = res.get("offline").and_then(Value::as_bool).unwrap_or(false);
            s.apps_catalog = res.get("appsCatalog").and_then(Value::as_u64).unwrap_or(0) as usize;
            if let Some(sets) = res.get("settings") {
                if let Some(a) = sets.get("autoUpdate").and_then(Value::as_bool) {
                    s.auto_update = a;
                }
                if let Some(v) = sets.get("verifyDaily").and_then(Value::as_bool) {
                    s.verify_daily = v;
                }
            }
            if let Some(rems) = res.get("remotes").and_then(Value::as_array) {
                s.remotes = rems.iter().map(RemoteItem::from_json).collect();
            }
            if let Some(rec) = res.get("recovery").filter(|x| x.is_object()) {
                s.recovery_name = rec.get("name").and_then(Value::as_str).unwrap_or("").to_string();
            } else {
                s.recovery_name.clear();
            }
        });
    }

    pub fn load_home(&mut self) {
        let cols = starter_collections_json();
        self.ask("cover", json!({"collections": cols}), |res, s, _| {
            s.home_loaded = true;
            if res.get("ok").and_then(Value::as_bool) == Some(true) {
                s.home = HomeData::from_json(&res);
                s.ready = true;
                if let Some(off) = res.get("offline").and_then(Value::as_bool) {
                    s.offline = off;
                }
            }
        });
    }

    pub fn load_category(&mut self, limit: usize) {
        if self.cat_req_id != 0 {
            let id = self.cat_req_id;
            self.cancel_req(id);
        }
        self.cat_loading = true;
        let opts = json!({
            "key": self.cat_key,
            "order": self.cat_sort,
            "origin": self.cat_origin,
            "verifiedOnly": self.cat_verified,
            "offset": 0,
            "limit": limit,
        });
        self.cat_req_id = self.ask("category", opts, |res, s, _| {
            s.cat_req_id = 0;
            s.cat_loading = false;
            if res.get("ok").and_then(Value::as_bool) == Some(true) {
                s.cat_items = res
                    .get("items")
                    .and_then(Value::as_array)
                    .map(|a| a.iter().filter_map(AppItem::from_json).collect())
                    .unwrap_or_default();
                s.cat_total = res.get("total").and_then(Value::as_u64).unwrap_or(s.cat_items.len() as u64) as usize;
            }
        });
    }

    pub fn load_more_category(&mut self) {
        let next = (self.cat_items.len() + 120).max(200);
        self.load_category(next);
    }

    pub fn pick_category(&mut self, key: &str) {
        self.cat_key = key.to_string();
        self.load_category(80);
    }

    pub fn load_installed(&mut self, force: bool) {
        if self.lib_req_id != 0 {
            let id = self.lib_req_id;
            self.cancel_req(id);
        }
        self.lib_loading = true;
        let opts = json!({
            "filter": self.lib_filter,
            "order": self.lib_sort,
        });
        let _ = force;
        self.lib_req_id = self.ask("installed", opts, |res, s, _| {
            s.lib_req_id = 0;
            s.lib_loading = false;
            if res.get("ok").and_then(Value::as_bool) == Some(true) {
                let items: Vec<AppItem> = res
                    .get("items")
                    .and_then(Value::as_array)
                    .map(|a| a.iter().filter_map(AppItem::from_json).collect())
                    .unwrap_or_default();
                if s.lib_filter == "all" {
                    s.installed_map.clear();
                }
                for it in &items {
                    s.installed_map.insert(it.id.clone(), it.clone());
                }
                s.installed_items = items;
                if let Some(c) = res.get("counters") {
                    s.installed_counters = InstalledCounters::from_json(c);
                }
                if let Some(tb) = res.get("totalBytes").and_then(Value::as_u64) {
                    s.installed_total_bytes = tb;
                }
            }
        });
    }

    pub fn set_lib_filter(&mut self, id: &str) {
        self.lib_filter = id.to_string();
        self.load_installed(false);
    }

    pub fn load_updates(&mut self, check: bool) {
        self.updates_loading = true;
        self.ask("updates", json!({"check": check}), move |res, s, _| {
            s.updates_loading = false;
            if res.get("ok").and_then(Value::as_bool) == Some(true) {
                let list: Vec<UpdateItem> = res
                    .get("items")
                    .and_then(Value::as_array)
                    .map(|a| a.iter().filter_map(UpdateItem::from_json).collect())
                    .unwrap_or_default();
                s.updates_map.clear();
                for u in &list {
                    s.updates_map.insert(u.id.clone(), u.clone());
                }
                let n = list.len();
                s.updates = list;
                if let Some(ts) = res.get("lastCheck").and_then(Value::as_i64) {
                    s.updates_last_check = ts;
                }
                if check {
                    let msg = if n > 0 {
                        fill("%1 updates available", &[&n.to_string()])
                    } else {
                        say("All your apps are up to date")
                    };
                    s.kit.notice(msg, false);
                }
            }
        });
    }

    pub fn load_queue(&mut self) {
        self.ask("state_queue", json!({}), |res, s, _| {
            if res.get("ok").and_then(Value::as_bool) == Some(true) {
                s.queue = QueueData::from_json(&res);
            }
        });
    }

    pub fn load_remotes(&mut self) {
        self.ask("origins", json!({}), |res, s, _| {
            if res.get("ok").and_then(Value::as_bool) == Some(true) {
                s.remotes = res
                    .get("remotes")
                    .or_else(|| res.get("items"))
                    .and_then(Value::as_array)
                    .map(|a| a.iter().map(RemoteItem::from_json).collect())
                    .unwrap_or_default();
            }
        });
    }

    pub fn sync_catalog(&mut self, force: bool) {
        self.kit.notice(say("Updating catalog…"), false);
        self.ask("synchronize", json!({"force": force}), |res, s, _| {
            if res.get("ok").and_then(Value::as_bool) == Some(true) {
                let msg = if res.get("offline").and_then(Value::as_bool).unwrap_or(false) {
                    say("Offline: using local catalog")
                } else if res.get("change").and_then(Value::as_bool).unwrap_or(false) {
                    let n = res.get("appsCatalog").and_then(Value::as_u64).unwrap_or(0);
                    fill("Catalog updated (%1 apps)", &[&n.to_string()])
                } else {
                    say("Catalog is already up to date")
                };
                s.kit.notice(msg, false);
                s.load_state();
                s.load_home();
                if s.page == "explore" {
                    s.load_category(80);
                }
            } else {
                let err = res
                    .get("error")
                    .and_then(Value::as_str)
                    .map(ToString::to_string)
                    .unwrap_or_else(|| say("Could not update the catalog"));
                s.kit.notice(err, true);
            }
        });
    }

    pub fn on_store_event(&mut self, v: Value, _tx: &mut Tx) {
        let ev = v.get("event").and_then(Value::as_str).unwrap_or("");
        let data = v.get("data").unwrap_or(&v);
        if ev == "queue" {
            self.queue = QueueData::from_json(data);
        } else if ev == "job" {
            let j = JobItem::from_json(data);
            if j.state == "ongoing" || j.state == "retrying" {
                self.queue.current = Some(j);
            } else if j.state == "done" {
                let msg = format!("{}  ·  {}", j.name, op_done(&j.op));
                self.kit.notice(msg, false);
                self.load_installed(true);
                self.load_updates(false);
                if let Some(dc) = self.detail_card.clone()
                    && (dc.id == j.id || j.op == "update_all")
                {
                    self.fetch_detail(&dc);
                }
                self.load_queue();
            } else if j.state == "error" {
                let err = if j.error.is_empty() { say("operation failed") } else { j.error.clone() };
                self.kit.notice(fill("%1: %2", &[&j.name, &err]), true);
                self.load_queue();
            } else if j.state == "cancelled" {
                self.kit.notice(fill("%1 · operation canceled", &[&j.name]), false);
                self.load_queue();
            }
        }
    }

    pub fn on_talk_broke(&mut self, had_pending: bool) {
        if let Some(t) = &mut self.talk {
            t.clear_dead();
        }
        if had_pending {
            self.kit.notice(say("Internet connection lost. Check your network and try again"), true);
        }
    }

    pub fn resolve_image(&self, url: &str) -> Option<String> {
        if url.is_empty() {
            return None;
        }
        if let Some(p) = local_image_if_path(url) {
            return Some(p.to_string());
        }
        if let Some(cached) = self.img_cache.get(url) {
            return Some(cached.clone());
        }
        if (url.starts_with("http://") || url.starts_with("https://"))
            && self.img_asked.borrow_mut().insert(url.to_string())
            && let Some(h) = &self.handle
        {
            let u = url.to_string();
            h.update(move |s, _| s.request_remote_image(u));
        }
        None
    }

    fn request_remote_image(&mut self, url: String) {
        let u_key = url.clone();
        self.ask("image", json!({"url": url}), move |res, s, _| {
            if let Some(p) = res.get("path").and_then(Value::as_str)
                && !p.is_empty()
            {
                s.img_cache.insert(u_key, p.to_string());
            }
        });
    }

    pub fn job_for(&self, id: &str) -> Option<&JobItem> {
        if let Some(c) = &self.queue.current
            && c.id == id
        {
            return Some(c);
        }
        self.queue.pendings.iter().find(|p| p.id == id)
    }

    pub fn action_state(&self, app: &AppItem) -> ActionState {
        if let Some(j) = self.job_for(&app.id) {
            let p = if j.progress >= 0.0 { (j.progress as f32) / 100.0 } else { -1.0 };
            return ActionState {
                kind: "busy", // untranslated
                label: op_verb(&j.op),
                icon: "clock", // untranslated
                can: false,
                progress: p,
            };
        }
        if self.updates_map.contains_key(&app.id) {
            return ActionState {
                kind: "update", // untranslated
                label: say("Update"),
                icon: "download", // untranslated
                can: true,
                progress: -1.0,
            };
        }
        if self.installed_map.contains_key(&app.id)
            || self.detail.as_ref().is_some_and(|d| d.item.id == app.id && d.installed.is_some())
        {
            return ActionState {
                kind: "open", // untranslated
                label: say("Open"),
                icon: "play", // untranslated
                can: true,
                progress: -1.0,
            };
        }
        ActionState {
            kind: "install", // untranslated
            label: say("Install"),
            icon: "download", // untranslated
            can: true,
            progress: -1.0,
        }
    }

    pub fn primary_action(&mut self, app: &AppItem) {
        let act = self.action_state(app);
        match act.kind {
            "open" => self.launch_app(app),
            "update" => self.update_app(app),
            "install" => self.install_app(app),
            _ => {}
        }
    }

    fn send_enqueue(&mut self, opts: Value) {
        let retry_opts = opts.clone();
        let name_lbl = opts
            .get("name")
            .or_else(|| opts.get("appId"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        self.ask("enqueue", opts, move |res, s, _| {
            if res.get("ok").and_then(Value::as_bool) == Some(true) {
                if let Some(q) = res.get("queue") {
                    s.queue = QueueData::from_json(q);
                } else {
                    s.load_queue();
                }
                if !name_lbl.is_empty() {
                    s.kit.notice(fill("%1 · added to downloads", &[&name_lbl]), false);
                }
                return;
            }
            let code = res.get("code").and_then(Value::as_str).unwrap_or("");
            let err = res.get("error").and_then(Value::as_str).unwrap_or("").to_string();
            match code {
                "metered" => {
                    let mut next = retry_opts.clone();
                    if let Some(m) = next.as_object_mut() {
                        m.insert("acceptMeasure".into(), json!(true));
                    }
                    s.confirm = Some(ConfirmDialog {
                        title: say("Metered connection"),
                        body: if err.is_empty() {
                            say("You are on a metered connection. Are you sure you want to download now?")
                        } else {
                            err
                        },
                        accept_label: say("Download anyway"),
                        danger: false,
                        kind: ConfirmKind::EnqueueRetry(next),
                    });
                }
                "unfree" => {
                    let mut next = retry_opts.clone();
                    if let Some(m) = next.as_object_mut() {
                        m.insert("allowUnfree".into(), json!(true));
                    }
                    s.confirm = Some(ConfirmDialog {
                        title: say("Non-free app (Nix)"),
                        body: fill("%1\n\nThis app's source code is proprietary and not reviewed by the community.", &[&err]),
                        accept_label: say("Install anyway"),
                        danger: false,
                        kind: ConfirmKind::EnqueueRetry(next),
                    });
                }
                "insecure" => {
                    let mut next = retry_opts.clone();
                    if let Some(m) = next.as_object_mut() {
                        m.insert("allowInsecure".into(), json!(true));
                    }
                    s.confirm = Some(ConfirmDialog {
                        title: say("Security warning (Nix)"),
                        body: fill("%1\n\nInstalling packages marked as insecure may expose your data.", &[&err]),
                        accept_label: say("I understand the risk, install"),
                        danger: true,
                        kind: ConfirmKind::EnqueueRetry(next),
                    });
                }
                _ => {
                    let msg = if err.is_empty() { say("Could not start the operation") } else { err };
                    s.kit.notice(msg, true);
                }
            }
        });
    }

    pub fn install_app(&mut self, app: &AppItem) {
        self.send_enqueue(json!({
            "op": "install",
            "appId": app.id,
            "name": app.name,
            "origin": if app.origin.is_empty() { "flathub" } else { &app.origin },
            "remote": if app.remote.is_empty() { "flathub" } else { &app.remote },
            "icon": app.icon,
        }));
    }

    pub fn update_app(&mut self, app: &AppItem) {
        self.send_enqueue(json!({
            "op": "update",
            "appId": app.id,
            "name": app.name,
            "origin": if app.origin.is_empty() { "flathub" } else { &app.origin },
            "icon": app.icon,
        }));
    }

    pub fn update_all(&mut self) {
        self.send_enqueue(json!({
            "op": "update_all",
            "appId": "all",
            "name": say("All apps"),
            "origin": "flathub",
        }));
    }

    pub fn uninstall_app(&mut self, app: &AppItem, wipe: bool) {
        if app.guarded || app.origin == "system" {
            self.kit.notice(say("This app comes with NakarOS and cannot be uninstalled"), true);
            return;
        }
        if wipe {
            self.confirm = Some(ConfirmDialog {
                title: say("Uninstall and delete data"),
                body: fill("\"%1\" will be removed and its data folder sent to trash if possible.", &[&app.name]),
                accept_label: say("Uninstall and delete"),
                danger: true,
                kind: ConfirmKind::UninstallWipe {
                    id: app.id.clone(),
                    name: app.name.clone(),
                    origin: app.origin.clone(),
                    icon: app.icon.clone(),
                },
            });
            return;
        }
        self.send_enqueue(json!({
            "op": "remove",
            "appId": app.id,
            "name": app.name,
            "origin": if app.origin.is_empty() { "flathub" } else { &app.origin },
            "icon": app.icon,
            "deleteData": false,
        }));
    }

    pub fn launch_app(&mut self, app: &AppItem) {
        let nm = app.name.clone();
        self.ask(
            "open",
            json!({"appId": app.id, "origin": app.origin}),
            move |res, s, _| {
                if res.get("ok").and_then(Value::as_bool) == Some(true) {
                    s.kit.notice(fill("Opening %1", &[&nm]), false);
                } else {
                    let err = res
                        .get("error")
                        .and_then(Value::as_str)
                        .map(ToString::to_string)
                        .unwrap_or_else(|| say("Could not open the app"));
                    s.kit.notice(err, true);
                }
            },
        );
    }

    pub fn cancel_job(&mut self, job_id: u64) {
        self.ask("cancel_job", json!({"jobId": job_id}), |_, s, _| s.load_queue());
    }

    pub fn retry_job(&mut self, job_id: u64) {
        self.ask("retry_job", json!({"jobId": job_id}), |_, s, _| s.load_queue());
    }

    pub fn clear_history(&mut self) {
        self.ask("clean_history", json!({}), |_, s, _| s.load_queue());
    }

    pub fn save_settings(&mut self, auto: bool, daily: bool) {
        self.auto_update = auto;
        self.verify_daily = daily;
        self.ask(
            "settings",
            json!({"autoUpdate": auto, "verifyDaily": daily}),
            |_, _, _| {},
        );
    }

    pub fn recover_queue(&mut self, action: &str) {
        self.recovery_name.clear();
        self.ask("recover", json!({"action": action}), |res, s, _| {
            if let Some(m) = res.get("message").and_then(Value::as_str) {
                s.kit.notice(m.to_string(), false);
            }
            s.load_queue();
        });
    }

    // ── Navigation & Detail ─────────────────────────────────────────────────
    pub fn go_page(&mut self, page: &'static str, tx: &mut Tx) {
        self.page = page;
        self.detail_card = None;
        self.detail = None;
        self.active_collection = None;
        self.clear_search(tx);
        self.menu = None;
        match page {
            "start" => if !self.home_loaded { self.load_home(); },
            "explore" => if self.cat_items.is_empty() { self.load_category(80); },
            "library" => self.load_installed(false),
            "updates" => {
                self.load_updates(false);
                self.load_queue();
            }
            _ => {}
        }
    }

    pub fn open_collection(&mut self, c: CollectionItem) {
        self.page = "start"; // untranslated
        self.detail_card = None;
        self.detail = None;
        self.active_collection = Some(c);
    }

    pub fn open_app(&mut self, app: AppItem, tx: &mut Tx) {
        self.menu = None;
        self.shot_offset = 0;
        self.desc_expanded = false;
        self.detail_card = Some(app.clone());
        self.detail = None;
        self.search_edit.focused = false;
        tx.blur();
        self.fetch_detail(&app);
    }

    fn fetch_detail(&mut self, app: &AppItem) {
        if self.detail_req_id != 0 {
            let id = self.detail_req_id;
            self.cancel_req(id);
        }
        self.detail_loading = true;
        let opts = json!({
            "appId": app.id,
            "origin": app.origin,
        });
        self.detail_req_id = self.ask("entry", opts, |res, s, _| {
            s.detail_req_id = 0;
            s.detail_loading = false;
            if res.get("ok").and_then(Value::as_bool) == Some(true)
                && let Some(d) = AppDetail::from_json(&res)
            {
                if let Some(inst) = &d.installed {
                    s.installed_map.insert(inst.id.clone(), inst.clone());
                }
                s.detail = Some(d);
            }
        });
    }

    pub fn go_back(&mut self, tx: &mut Tx) {
        if self.detail_card.is_some() {
            self.detail_card = None;
            self.detail = None;
            return;
        }
        if self.active_collection.is_some() {
            self.active_collection = None;
            return;
        }
        if !self.query.is_empty() || self.search_open {
            self.clear_search(tx);
        }
    }

    // ── Search ──────────────────────────────────────────────────────────────
    pub fn schedule_search_from_edit(&mut self) {
        self.search_seq += 1;
        let seq = self.search_seq;
        if let Some(handle) = self.handle.clone() {
            thread::spawn(move || {
                thread::sleep(Duration::from_millis(140));
                handle.update(move |s, _| {
                    if s.search_seq != seq {
                        return;
                    }
                    let q = s.search_edit.text.trim().to_string();
                    if q == s.query {
                        return;
                    }
                    s.query = q.clone();
                    s.detail_card = None;
                    s.detail = None;
                    s.active_collection = None;
                    if q.is_empty() {
                        if s.search_req_id != 0 {
                            let id = s.search_req_id;
                            s.cancel_req(id);
                            s.search_req_id = 0;
                        }
                        s.search_res = SearchResult::default();
                        s.search_loading = false;
                    } else {
                        s.run_search();
                    }
                });
            });
        }
    }

    pub fn run_search(&mut self) {
        let q = self.search_edit.text.trim().to_string();
        self.query = q.clone();
        if q.is_empty() {
            self.search_res = SearchResult::default();
            self.search_loading = false;
            return;
        }
        self.detail_card = None;
        self.detail = None;
        self.active_collection = None;
        if self.search_req_id != 0 {
            let id = self.search_req_id;
            self.cancel_req(id);
        }
        self.search_loading = true;
        let opts = json!({
            "q": q,
            "origin": self.search_origin,
            "verifiedOnly": self.search_verified,
            "limit": 80,
        });
        self.search_req_id = self.ask("search", opts, |res, s, _| {
            s.search_req_id = 0;
            s.search_loading = false;
            if res.get("ok").and_then(Value::as_bool) == Some(true) {
                s.search_res = SearchResult::from_json(&res);
            }
        });
    }

    pub fn clear_search(&mut self, tx: &mut Tx) {
        self.query.clear();
        self.search_edit = TextEdit::new("");
        self.search_open = false;
        self.search_res = SearchResult::default();
        self.search_loading = false;
        if self.search_req_id != 0 {
            let id = self.search_req_id;
            self.cancel_req(id);
            self.search_req_id = 0;
        }
        tx.blur();
    }

    pub fn focus_search(&mut self, tx: &mut Tx) {
        self.search_open = true;
        self.search_edit.focused = true;
        self.search_edit.anchor = 0;
        self.search_edit.focus = self.search_edit.text.len();
        tx.focus("st-search-in", false); // untranslated
    }

    // ── Permissions, Versions, Remotes, Files, Lightbox ─────────────────────
    pub fn toggle_permission(&mut self, app_id: &str, key: &str, active: bool) {
        let id = app_id.to_string();
        let id_cmp = id.clone();
        self.ask(
            "change_permission",
            json!({"appId": id, "key": key, "active": active}),
            move |res, s, _| {
                if res.get("ok").and_then(Value::as_bool) == Some(true) {
                    if let Some(d) = &mut s.detail
                        && d.item.id == id_cmp
                    {
                        d.permissions = Some(model::PermissionsData::from_json(&res));
                    }
                    s.kit.notice(say("Permission updated"), false);
                } else {
                    let err = res
                        .get("error")
                        .and_then(Value::as_str)
                        .map(ToString::to_string)
                        .unwrap_or_else(|| say("Could not change the permission"));
                    s.kit.notice(err, true);
                }
            },
        );
    }

    pub fn reset_permissions(&mut self, app_id: &str) {
        let id_cmp = app_id.to_string();
        self.ask("reset_permissions", json!({"appId": app_id}), move |res, s, _| {
            if res.get("ok").and_then(Value::as_bool) == Some(true) {
                if let Some(d) = &mut s.detail
                    && d.item.id == id_cmp
                {
                    d.permissions = Some(model::PermissionsData::from_json(&res));
                }
                s.kit.notice(say("Default permissions restored"), false);
            } else {
                let err = res
                    .get("error")
                    .and_then(Value::as_str)
                    .map(ToString::to_string)
                    .unwrap_or_else(|| say("Could not reset"));
                s.kit.notice(err, true);
            }
        });
    }

    pub fn open_versions(&mut self, id: &str, name: &str) {
        let remote = self
            .detail
            .as_ref()
            .map(|d| d.item.remote.as_str())
            .filter(|r| !r.is_empty())
            .unwrap_or("flathub") // untranslated
            .to_string();
        self.versions_open = true;
        self.versions_loading = true;
        self.versions_list.clear();
        self.versions_app_id = id.to_string();
        self.versions_app_name = name.to_string();
        self.ask("versions", json!({"appId": id, "remote": remote}), |res, s, _| {
            s.versions_loading = false;
            if res.get("ok").and_then(Value::as_bool) == Some(true) {
                s.versions_list = res
                    .get("commits")
                    .or_else(|| res.get("items"))
                    .and_then(Value::as_array)
                    .map(|a| {
                        a.iter()
                            .map(|v| VersionCommit {
                                commit: v.get("commit").and_then(Value::as_str).unwrap_or("").to_string(),
                                subject: v.get("subject").and_then(Value::as_str).unwrap_or("").to_string(),
                                date: v.get("date").and_then(Value::as_str).unwrap_or("").to_string(),
                            })
                            .collect()
                    })
                    .unwrap_or_default();
            }
        });
    }

    pub fn rollback_to(&mut self, commit: &str) {
        let id = self.versions_app_id.clone();
        let name = self.versions_app_name.clone();
        let icon_url = self.detail.as_ref().map(|d| d.item.icon.clone()).unwrap_or_default();
        self.versions_open = false;
        self.send_enqueue(json!({
            "op": "rollback",
            "appId": id,
            "name": name,
            "origin": "flathub",
            "icon": icon_url,
            "commit": commit,
        }));
    }

    pub fn open_remotes(&mut self) {
        self.remotes_open = true;
        self.load_remotes();
    }

    pub fn toggle_remote(&mut self, name: &str, active: bool) {
        self.ask("origin_activate", json!({"name": name, "active": active}), |res, s, _| {
            if res.get("ok").and_then(Value::as_bool) == Some(true) {
                if let Some(a) = res.get("remotes").and_then(Value::as_array) {
                    s.remotes = a.iter().map(RemoteItem::from_json).collect();
                } else {
                    s.load_remotes();
                }
            } else if let Some(err) = res.get("error").and_then(Value::as_str) {
                s.kit.notice(err.to_string(), true);
            }
        });
    }

    pub fn confirm_remove_remote(&mut self, name: &str) {
        self.confirm = Some(ConfirmDialog {
            title: say("Remove source"),
            body: fill("\"%1\" will no longer be checked for new installations and updates.", &[name]),
            accept_label: say("Remove source"),
            danger: true,
            kind: ConfirmKind::RemoveRemote(name.to_string()),
        });
    }

    pub fn submit_add_remote(&mut self) {
        let name = self.rem_name_edit.text.trim().to_string();
        let url = self.rem_url_edit.text.trim().to_string();
        if name.is_empty() || !url.starts_with("http") {
            return;
        }
        self.ask("origin_add", json!({"name": name, "url": url}), |res, s, _| {
            if res.get("ok").and_then(Value::as_bool) == Some(true) {
                s.rem_name_edit = TextEdit::new("");
                s.rem_url_edit = TextEdit::new("");
                s.kit.notice(say("Source added"), false);
                if let Some(a) = res.get("remotes").and_then(Value::as_array) {
                    s.remotes = a.iter().map(RemoteItem::from_json).collect();
                } else {
                    s.load_remotes();
                }
            } else if let Some(err) = res.get("error").and_then(Value::as_str) {
                s.kit.notice(err.to_string(), true);
            }
        });
    }

    pub fn choose_file(&mut self) {
        let Some(h) = self.handle.clone() else { return };
        let folder = xdg_dir("XDG_DOWNLOAD_DIR", "Downloads"); // untranslated
        run_file_chooser(folder, say("Install from file"), h, |path, s, _| {
            s.inspect_file(&path);
        });
    }

    pub fn inspect_file(&mut self, path: &str) {
        self.ask("inspect_file", json!({"path": path}), |res, s, _| {
            if res.get("ok").and_then(Value::as_bool) == Some(true) {
                let fi = FileInspection::from_json(&res);
                s.file_name_edit = TextEdit::new(&fi.name);
                s.file_inspect = Some(fi);
            } else if let Some(err) = res.get("error").and_then(Value::as_str) {
                s.kit.notice(err.to_string(), true);
            }
        });
    }

    pub fn install_inspected_file(&mut self, _tx: &mut Tx) {
        let Some(fi) = self.file_inspect.take() else { return };
        let chosen_name = if fi.kind == "appimage" && !self.file_name_edit.text.trim().is_empty() {
            self.file_name_edit.text.trim().to_string()
        } else {
            fi.name.clone()
        };
        let app_id = if fi.id.is_empty() { format!("file:{chosen_name}") } else { fi.id.clone() }; // untranslated
        let origin = if fi.kind == "appimage" { "file" } else { "flathub" }; // untranslated
        self.send_enqueue(json!({
            "op": "file_install",
            "appId": app_id,
            "name": chosen_name,
            "path": fi.path,
            "icon": fi.icon,
            "origin": origin,
        }));
    }

    pub fn resolve_entry(&mut self, entry: &str) {
        self.ask("resolve_input", json!({"value": entry}), |res, s, tx| {
            if res.get("ok").and_then(Value::as_bool) != Some(true) {
                return;
            }
            match res.get("action").and_then(Value::as_str).unwrap_or("") {
                "file" => {
                    if let Some(insp) = res.get("inspection") {
                        let fi = FileInspection::from_json(insp);
                        s.file_name_edit = TextEdit::new(&fi.name);
                        s.file_inspect = Some(fi);
                    }
                }
                "entry" => {
                    if let Some(id) = res.get("id").and_then(Value::as_str) {
                        let stub = AppItem {
                            id: id.to_string(),
                            name: id.to_string(),
                            origin: res.get("origin").and_then(Value::as_str).unwrap_or("").to_string(),
                            ..AppItem::default()
                        };
                        s.open_app(stub, tx);
                    }
                }
                "search" => {
                    if let Some(q) = res.get("q").and_then(Value::as_str) {
                        s.search_edit = TextEdit::new(q);
                        s.query = q.to_string();
                        s.search_open = true;
                        s.run_search();
                    }
                }
                _ => {}
            }
        });
    }

    pub fn open_lightbox(&mut self, shots: Vec<ShotItem>, index: usize) {
        if shots.is_empty() { return; }
        self.lightbox_shots = shots;
        self.lightbox_index = index.min(self.lightbox_shots.len().saturating_sub(1));
        self.lightbox_open = true;
    }

    pub fn step_lightbox(&mut self, dir: i32) {
        let n = self.lightbox_shots.len();
        if n == 0 { return; }
        self.lightbox_index = (self.lightbox_index as i32 + dir).rem_euclid(n as i32) as usize;
    }

    pub fn submit_confirm(&mut self, _tx: &mut Tx) {
        let Some(cf) = self.confirm.take() else { return };
        match cf.kind {
            ConfirmKind::EnqueueRetry(opts) => self.send_enqueue(opts),
            ConfirmKind::UninstallWipe { id, name, origin, icon } => {
                self.send_enqueue(json!({
                    "op": "remove",
                    "appId": id,
                    "name": name,
                    "origin": if origin.is_empty() { "flathub" } else { &origin },
                    "icon": icon,
                    "deleteData": true,
                }));
            }
            ConfirmKind::RemoveRemote(name) => {
                self.ask("origin_remove", json!({"name": name}), |res, s, _| {
                    if res.get("ok").and_then(Value::as_bool) == Some(true) {
                        s.kit.notice(say("Source removed"), false);
                        if let Some(a) = res.get("remotes").and_then(Value::as_array) {
                            s.remotes = a.iter().map(RemoteItem::from_json).collect();
                        } else {
                            s.load_remotes();
                        }
                    } else if let Some(err) = res.get("error").and_then(Value::as_str) {
                        s.kit.notice(err.to_string(), true);
                    }
                });
            }
        }
    }

    // ── Menus ───────────────────────────────────────────────────────────────
    pub fn open_top_menu(&mut self) {
        let (w, _) = self.last_size.get();
        let items = vec![
            MenuItem::act(say("Install downloaded file…"), "folder", "choose_file").key("Ctrl+O"), // untranslated
            MenuItem::act(say("Download sources…"), "globe", "remotes"), // untranslated
            MenuItem::sep(),
            MenuItem::act(say("Refresh catalog"), "refresh", "sync").key("F5"), // untranslated
            MenuItem::act(say("Check for updates"), "download", "check_updates"), // untranslated
            MenuItem::act(say("Repair Flatpak"), "gear", "repair_all"), // untranslated
        ];
        self.menu = Some(MenuPopup::new(w - 300.0, TOP_UNDER - 4.0, items));
    }

    pub fn open_cat_sort_menu(&mut self) {
        let (w, _) = self.last_size.get();
        let items = vec![
            MenuItem::act(say("Relevance"), "", "cat_sort:relevance").on(self.cat_sort == "relevance"), // untranslated
            MenuItem::act(say("New arrivals"), "", "cat_sort:recent").on(self.cat_sort == "recent"),   // untranslated
            MenuItem::act(say("Name A–Z"), "", "cat_sort:name").on(self.cat_sort == "name"),           // untranslated
        ];
        self.menu = Some(MenuPopup::new(w - 320.0, 140.0, items));
    }

    pub fn open_lib_sort_menu(&mut self) {
        let (w, _) = self.last_size.get();
        let items = vec![
            MenuItem::act(say("Name"), "", "lib_sort:name").on(self.lib_sort == "name"),           // untranslated
            MenuItem::act(say("Size"), "", "lib_sort:size").on(self.lib_sort == "size"),           // untranslated
            MenuItem::act(say("Last used"), "", "lib_sort:usage").on(self.lib_sort == "usage"),   // untranslated
            MenuItem::act(say("Date"), "", "lib_sort:date").on(self.lib_sort == "date"),           // untranslated
        ];
        self.menu = Some(MenuPopup::new(w - 320.0, 120.0, items));
    }

    pub fn open_origin_menu(&mut self, for_search: bool) {
        let (w, _) = self.last_size.get();
        let cur_origin = if for_search { &self.search_origin } else { &self.cat_origin };
        let cur_ver = if for_search { self.search_verified } else { self.cat_verified };
        let pfx = if for_search { "sr" } else { "cat" }; // untranslated
        let items = vec![
            MenuItem::act(say("All sources"), "", format!("{pfx}_origin:all")).on(cur_origin == "all"),
            MenuItem::act("Flathub".into(), "", format!("{pfx}_origin:flathub")).on(cur_origin == "flathub"), // untranslated
            MenuItem::act("Nix".into(), "", format!("{pfx}_origin:nix")).on(cur_origin == "nix"),             // untranslated
            MenuItem::sep(),
            MenuItem::act(say("Verified only"), "shield", format!("{pfx}_ver")).on(cur_ver),
        ];
        self.menu = Some(MenuPopup::new(w - 300.0, 140.0, items));
    }

    pub fn detail_menu_items(&self) -> Vec<MenuItem> {
        let Some(d) = &self.detail else { return Vec::new() };
        let inst = d.installed.as_ref().or_else(|| self.installed_map.get(&d.item.id));
        let mut items = Vec::new();
        if !d.web.is_empty() {
            items.push(MenuItem::act(say("Website"), "globe", "det:web")); // untranslated
        }
        if !d.bugs_url.is_empty() {
            items.push(MenuItem::act(say("Report a problem"), "info", "det:bugs")); // untranslated
        }
        if !d.donate_url.is_empty() {
            items.push(MenuItem::act(say("Support the developer"), "heart", "det:donate")); // untranslated
        }
        if let Some(u) = inst {
            if u.origin == "flathub" {
                items.push(MenuItem::sep());
                items.push(MenuItem::act(say("Roll back to a previous version…"), "clock", "det:versions")); // untranslated
                items.push(MenuItem::act(say("Repair installation"), "gear", "det:repair")); // untranslated
            }
            if !u.guarded && u.origin != "system" {
                items.push(MenuItem::sep());
                items.push(MenuItem::act(say("Uninstall"), "trash", "det:uninstall").danger()); // untranslated
                items.push(MenuItem::act(say("Uninstall and delete data"), "trash", "det:wipe").danger()); // untranslated
            }
        }
        items
    }

    pub fn open_detail_menu(&mut self) {
        let items = self.detail_menu_items();
        if items.is_empty() { return; }
        let (w, _) = self.last_size.get();
        self.menu = Some(MenuPopup::new(w - 320.0, 180.0, items));
    }

    pub fn run_action(&mut self, act: &str, _tx: &mut Tx) {
        if let Some(s) = act.strip_prefix("cat_sort:") {
            self.cat_sort = s.to_string();
            self.load_category(80);
            return;
        }
        if let Some(s) = act.strip_prefix("lib_sort:") {
            self.lib_sort = s.to_string();
            self.load_installed(false);
            return;
        }
        if let Some(s) = act.strip_prefix("cat_origin:") {
            self.cat_origin = s.to_string();
            self.load_category(80);
            return;
        }
        if let Some(s) = act.strip_prefix("sr_origin:") {
            self.search_origin = s.to_string();
            self.run_search();
            return;
        }
        match act {
            "cat_ver" => {
                self.cat_verified = !self.cat_verified;
                self.load_category(80);
            }
            "sr_ver" => {
                self.search_verified = !self.search_verified;
                self.run_search();
            }
            "choose_file" => self.choose_file(),
            "remotes" => self.open_remotes(),
            "sync" => self.sync_catalog(true),
            "check_updates" => self.load_updates(true),
            "repair_all" => {
                self.send_enqueue(json!({"op": "repair", "appId": "flatpak:repair", "name": say("Flatpak repair"), "origin": "flathub"}));
            }
            "det:web" => if let Some(d) = &self.detail { open_external_url(&d.web); },
            "det:bugs" => if let Some(d) = &self.detail { open_external_url(&d.bugs_url); },
            "det:donate" => if let Some(d) = &self.detail { open_external_url(&d.donate_url); },
            "det:versions" => {
                if let Some(d) = self.detail.clone() {
                    self.open_versions(&d.item.id, &d.item.name);
                }
            }
            "det:repair" => {
                if let Some(d) = self.detail.clone() {
                    self.send_enqueue(json!({
                        "op": "repair",
                        "appId": d.item.id,
                        "name": d.item.name,
                        "origin": "flathub",
                        "icon": d.item.icon,
                    }));
                }
            }
            "det:uninstall" => {
                if let Some(d) = self.detail.clone() {
                    let target = d.installed.unwrap_or(d.item);
                    self.uninstall_app(&target, false);
                }
            }
            "det:wipe" => {
                if let Some(d) = self.detail.clone() {
                    let target = d.installed.unwrap_or(d.item);
                    self.uninstall_app(&target, true);
                }
            }
            _ => {}
        }
    }

    // ── Keyboard (`KeyMap.js`) ──────────────────────────────────────────────
    pub fn handle_key(&mut self, ev: &KeyEvent, tx: &mut Tx) -> bool {
        if self.lightbox_open {
            match ev.key {
                Key::Escape => { self.lightbox_open = false; return true; }
                Key::Left => { self.step_lightbox(-1); return true; }
                Key::Right => { self.step_lightbox(1); return true; }
                _ => return false,
            }
        }
        if let Some(m) = &mut self.menu {
            match ev.key {
                Key::Escape => { self.menu = None; return true; }
                Key::Down => { m.step(1); return true; }
                Key::Up => { m.step(-1); return true; }
                Key::Enter => {
                    if let Some(it) = m.items.get(m.active).cloned()
                        && !it.sep
                    {
                        self.menu = None;
                        self.run_action(&it.act, tx);
                    }
                    return true;
                }
                _ => return false,
            }
        }

        if ev.key == Key::Escape {
            if self.confirm.is_some() { self.confirm = None; return true; }
            if self.file_inspect.is_some() { self.file_inspect = None; return true; }
            if self.remotes_open { self.remotes_open = false; return true; }
            if self.versions_open { self.versions_open = false; return true; }
            if self.search_edit.focused || !self.query.is_empty() || self.detail_card.is_some() || self.active_collection.is_some() {
                self.go_back(tx);
                return true;
            }
            return false;
        }

        if ev.key == Key::Function(11) {
            self.full_screen = !self.full_screen;
            tx.set_full_screen(self.full_screen);
            return true;
        }
        if ev.key == Key::Function(5) {
            match self.page {
                "updates" => self.load_updates(true),
                "library" => self.load_installed(true),
                "explore" => self.load_category(80),
                _ => self.sync_catalog(true),
            }
            return true;
        }

        match ev.key {
            Key::Command('1') => { self.go_page("start", tx); return true; }   // untranslated
            Key::Command('2') => { self.go_page("explore", tx); return true; } // untranslated
            Key::Command('3') => { self.go_page("library", tx); return true; } // untranslated
            Key::Command('4') | Key::Command('5') => { self.go_page("updates", tx); return true; } // untranslated
            Key::Command('f' | 'F') => { self.focus_search(tx); return true; }
            Key::Command('o' | 'O') => { self.choose_file(); return true; }
            Key::Command('q' | 'Q') => { tx.quit(); return true; }
            _ => {}
        }

        let any_input = self.search_edit.focused
            || self.file_name_edit.focused
            || self.rem_name_edit.focused
            || self.rem_url_edit.focused;
        let any_modal = self.confirm.is_some() || self.file_inspect.is_some() || self.remotes_open || self.versions_open;
        if any_input || any_modal || ev.mods.ctrl || ev.mods.alt {
            return false;
        }

        if ev.key == Key::Backspace {
            self.go_back(tx);
            return true;
        }
        if let Key::Text(ref s) = ev.key {
            if s == "/" {
                self.focus_search(tx);
                return true;
            }
            let trimmed = s.trim();
            if !trimmed.is_empty() && !trimmed.chars().any(char::is_control) {
                self.search_edit = TextEdit::new(trimmed);
                self.search_edit.focused = true;
                self.search_edit.anchor = trimmed.len();
                self.search_edit.focus = trimmed.len();
                self.search_open = true;
                tx.focus("st-search-in", false); // untranslated
                self.schedule_search_from_edit();
                return true;
            }
        }
        false
    }
}

fn view(s: &App, cx: &mut Cx<App>) -> El {
    let (w, h) = cx.window_size();
    s.last_size.set((w, h));
    let max = cx.is_maximized();

    let t = &s.theme;
    let rim = if w < 620.0 { 10.0 } else { RIM };
    let narrow = w < 620.0;
    let inline_tabs = w >= 820.0;
    let in_detail = s.detail_card.is_some();
    let in_collection = s.active_collection.is_some() && !in_detail;
    let in_search = !s.query.is_empty() && !in_detail;
    let show_back = in_detail || in_collection || in_search;
    let show_bottom_tabs = !inline_tabs && !in_detail && !in_search;
    let show_work_pill = s.queue.current.is_some() && (s.page != "updates" || in_detail);

    let headroom = TOP_UNDER + if !s.recovery_name.is_empty() { 76.0 } else { 12.0 };
    let footroom = 24.0
        + if show_bottom_tabs { 68.0 } else { 0.0 }
        + if show_work_pill { 64.0 } else { 0.0 };

    // Active page content
    let content = if in_detail {
        render_entry(s, w, h, headroom, footroom, rim)
    } else if in_search {
        render_search(s, w, h, headroom, footroom, rim)
    } else {
        match s.page {
            "explore" => render_explore(s, w, h, headroom, footroom, rim),
            "library" => render_mine(s, w, h, headroom, footroom, rim),
            "updates" => render_news(s, w, h, headroom, footroom, rim),
            _ => render_start(s, w, h, headroom, footroom, rim),
        }
    };

    // TopBar
    let title_str = if let Some(d) = &s.detail {
        d.item.name.clone()
    } else if let Some(dc) = &s.detail_card {
        dc.name.clone()
    } else if let Some(c) = &s.active_collection {
        c.title.clone()
    } else {
        say("Store")
    };

    let left_slot = if show_back {
        row()
            .gap(8.0)
            .center_y()
            .child(Button::sign("back", say("Back")).size(34.0).go(s, "st-back", |s, tx| s.go_back(tx)))
            .child(text(title_str).font(font(15.0, 660.0)).color(t.text).truncate().max_w(if narrow { 110.0 } else { 220.0 }))
    } else {
        row()
            .gap(8.0)
            .center_y()
            .child(icon("store", 20.0, t.accent))
            .child(text(title_str).font(font(15.0, 680.0)).color(t.text).truncate())
    };

    let upd_count = s.updates.len() + s.queue.active_count();
    let upd_label = if upd_count > 0 {
        format!("{} ({upd_count})", say("Updates"))
    } else {
        say("Updates")
    };
    let tab_items = vec![
        ("start".into(), say("Home")),       // untranslated
        ("explore".into(), say("Browse")),   // untranslated
        ("library".into(), say("My apps")),  // untranslated
        ("updates".into(), upd_label),       // untranslated
    ];

    let search_w = if w >= 1100.0 { 220.0 } else if w >= 620.0 { 168.0 } else { 118.0 };
    let search_box = boxed(
        t,
        "search",
        input(t, "st-search-in", &s.search_edit, &say("Search apps"), false)
            .on_submit(|s: &mut App, _| s.run_search())
            .on_edit(edit_access(|s: &mut App| {
                s.schedule_search_from_edit();
                &mut s.search_edit
            })),
    )
    .w(search_w);

    let mut bar_row = row()
        .w(w)
        .h(TOP_UNDER)
        .px(rim)
        .gap(10.0)
        .center_y()
        .child(left_slot)
        .child(el().grow(1.0));

    if inline_tabs && !in_detail {
        bar_row = bar_row
            .child(segments(s, "st-tabs-top", s.page, tab_items, |s, id| {
                let p: &'static str = match id {
                    "explore" => "explore", // untranslated
                    "library" => "library", // untranslated
                    "updates" => "updates", // untranslated
                    _ => "start",           // untranslated
                };
                s.page = p;
                s.detail_card = None;
                s.detail = None;
                s.active_collection = None;
                s.query.clear();
                s.search_edit = TextEdit::new("");
                s.search_res = SearchResult::default();
                match p {
                    "explore" => if s.cat_items.is_empty() { s.load_category(80); },
                    "library" => s.load_installed(false),
                    "updates" => { s.load_updates(false); s.load_queue(); }
                    _ => if !s.home_loaded { s.load_home(); },
                }
            }))
            .child(el().grow(1.0));
    }

    bar_row = bar_row
        .child(search_box)
        .child(Button::sign("more", say("More")).size(34.0).go(s, "st-menu-btn", |s, _| s.open_top_menu()))
        .child(window::buttons(s, narrow, max, |_, tx| tx.quit()));

    let top_bar = el()
        .key("st-topbar")
        .absolute(0.0, 0.0)
        .size(w, TOP_UNDER)
        .fill(t.panel.alpha(if t.dark { 0.86 } else { 0.88 }))
        .window_drag()
        .child(bar_row)
        .child(el().absolute(0.0, TOP_UNDER - 1.0).size(w, 1.0).fill(t.ink(0.08)));

    let mut root = window::ground(&s.kit)
        .on_drop_files(|s: &mut App, paths: &[std::path::PathBuf], _: &mut Tx| {
            if let Some(p) = paths.first().and_then(|p| p.to_str()) {
                s.inspect_file(p);
            }
        })
        .child(content)
        .child(top_bar);

    // Recovery banner (if any interrupted job from previous run)
    if !s.recovery_name.is_empty() {
        let bw = (w - 2.0 * rim).min(640.0);
        let rec_bar = glass(t, 18.0, 0.94)
            .absolute((w - bw) * 0.5, TOP_UNDER + 8.0)
            .w(bw)
            .px(16.0)
            .py(10.0)
            .child(
                row()
                    .w(bw - 32.0)
                    .gap(10.0)
                    .center_y()
                    .child(icon("info", 18.0, Color::srgb_u8(218, 152, 34)))
                    .child(
                        col()
                            .grow(1.0)
                            .min_w(0.0)
                            .child(text(say("Something was interrupted")).font(font(13.0, 640.0)).color(t.text).truncate())
                            .child(text(fill("Interrupted while working on %1.", &[&s.recovery_name])).font(font(12.0, 480.0)).color(t.muted).truncate()),
                    )
                    .child(Button::word(say("Repair")).size(30.0).filled().go(s, "rec-yes", |s, _| s.recover_queue("repair"))),
            );
        root = root.child(rec_bar);
    }

    // Bottom floating navigation bar on narrow windows
    if show_bottom_tabs {
        let nav_items: &[(&'static str, &'static str, String)] = &[
            ("start", "home", say("Home")),          // untranslated
            ("explore", "grid", say("Browse")),      // untranslated
            ("library", "desktop", say("My apps")),  // untranslated
            ("updates", "download", say("Updates")), // untranslated
        ];
        let mut pills = row().gap(4.0).center_y();
        for &(pid, ic, ref lbl) in nav_items {
            let on = s.page == pid;
            let fg = if on { t.accent } else { t.muted };
            pills = pills.child(
                row()
                    .key(format!("st-btab-{pid}"))
                    .h(38.0)
                    .px(if w < 440.0 { 12.0 } else { 14.0 })
                    .gap(6.0)
                    .center()
                    .radius(19.0)
                    .fill(if on { t.accent.alpha(if t.dark { 0.22 } else { 0.14 }) } else { Color::TRANSPARENT })
                    .hover(t.ink(0.08))
                    .cursor(Cursor::Pointer)
                    .on_press(move |s: &mut App, tx: &mut Tx| s.go_page(pid, tx))
                    .child(icon(ic, 17.0, fg))
                    .child(if w >= 460.0 {
                        text(lbl.clone()).font(font(12.5, if on { 660.0 } else { 540.0 })).color(fg)
                    } else {
                        el()
                    }),
            );
        }
        root = root.child(
            row()
                .absolute(0.0, h - 62.0)
                .w(w)
                .justify_center()
                .child(
                    glass(t, 24.0, 0.94)
                        .h(48.0)
                        .px(6.0)
                        .center_y()
                        .shadow(8.0, 24.0, Color::BLACK.alpha(if t.dark { 0.42 } else { 0.16 }))
                        .child(pills),
                ),
        );
    }

    // Floating bottom active download pill (`Work.qml`)
    if show_work_pill
        && let Some(cur) = &s.queue.current
    {
        let py = if show_bottom_tabs { h - 122.0 } else { h - 66.0 };
        let pw = (w - 2.0 * rim).min(380.0);
        let frac = if cur.progress >= 0.0 { (cur.progress as f32 / 100.0).clamp(0.08, 1.0) } else { 0.35 };
        let extra = if s.queue.pendings.is_empty() {
            op_verb(&cur.op)
        } else {
            let pend = if s.queue.pendings.len() == 1 {
                say("1 pending")
            } else {
                fill("%1 pending", &[&s.queue.pendings.len().to_string()])
            };
            format!("{}  ·  {pend}", op_verb(&cur.op))
        };
        root = root.child(
            row()
                .absolute(0.0, py)
                .w(w)
                .justify_center()
                .child(
                    glass(t, 22.0, 0.94)
                        .key("st-work-pill")
                        .size(pw, 52.0)
                        .px(14.0)
                        .cursor(Cursor::Pointer)
                        .shadow(8.0, 24.0, Color::BLACK.alpha(if t.dark { 0.42 } else { 0.16 }))
                        .on_press(|s: &mut App, tx: &mut Tx| s.go_page("updates", tx))
                        .child(
                            row()
                                .size(pw - 28.0, 44.0)
                                .gap(10.0)
                                .center_y()
                                .child(render_app_art(s, &cur.icon, &cur.name, 30.0, 30.0, 8.0, false))
                                .child(
                                    col()
                                        .grow(1.0)
                                        .min_w(0.0)
                                        .child(text(cur.name.clone()).font(font(13.0, 640.0)).color(t.text).truncate())
                                        .child(text(extra).font(font(11.5, 480.0)).color(t.muted).truncate()),
                                )
                                .child(icon("forward", 16.0, t.muted)),
                        )
                        .child(
                            el().absolute(14.0, 46.0)
                                .size((pw - 28.0) * frac, 3.0)
                                .radius(1.5)
                                .fill(t.accent),
                        ),
                ),
        );
    }

    // Toast notification
    if let Some((msg, bad)) = &s.kit.toast {
        let ty = h - if show_bottom_tabs { 126.0 } else { 78.0 };
        root = root.child(
            row()
                .key("st-toast")
                .absolute(0.0, ty)
                .w(w)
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

    // Overlays (modals, menus, lightbox)
    if let Some(fi) = &s.file_inspect {
        root = root.child(render_file_dialog(s, fi, &s.file_name_edit, w, h));
    }
    if s.remotes_open {
        root = root.child(render_remotes_dialog(s, w, h));
    }
    if s.versions_open {
        root = root.child(render_versions_dialog(s, w, h));
    }
    if let Some(cf) = &s.confirm {
        root = root.child(render_confirm(s, cf, w, h));
    }
    if let Some(m) = &s.menu {
        root = root.child(render_menu(s, m, w, h));
    }
    if s.lightbox_open {
        root = root.child(render_lightbox(s, w, h));
    }

    window::edges(root)
}

fn keys(s: &mut App, ev: &KeyEvent, tx: &mut Tx) -> bool {
    s.handle_key(ev, tx)
}

fn leave(s: &mut App, _tx: &mut Tx) -> CloseResponse {
    if let Some(t) = &mut s.talk {
        t.stop();
    }
    CloseResponse::Close
}

pub fn main() {
    let spec = AppSpec {
        on_key: Some(keys),
        ..AppSpec::new(say("Store"), (1200.0, 780.0), App::default_empty, view)
    };
    window::run("org.nakar.store", spec, App::new, leave); // untranslated
}

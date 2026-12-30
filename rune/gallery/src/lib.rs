//! Gallery (`nakar app gallery [FILE]`): Rune UI over `nakar library photos --watch`,
//! `nakar library thumbnails`, `nakar photo video`, `nakar photo data|rotate|adjust|edit`,
//! and `nakar trash`. Grid layout, crop geometry, straighten scale, anchored zoom,
//! accent-folded search, subtitle cue lookup, and movie resume rules live in Blood (`blood/nakar/gallery.blood`).
#![deny(unsafe_code)]

mod albums;
mod bridge;
mod dialogs;
mod editor;
mod grid;
mod model;
mod viewer;

use bridge::{LibraryWatcher, ThumbService, VideoEngine, VideoEvent};
use dialogs::{ConfirmDialog, ConfirmKind, MenuAction, MenuItem, MenuPopup, PromptDialog, PromptKind};
use editor::EditorState;
use model::{
    AlbumView, ExifData, MemoryView, PhotoItem, Prefs, SidecarSub, SubCue, TrackInfo, UserAlbum,
    build_folders, build_memories, build_search_haystack, build_sections, day_name, file_dir,
    file_name, file_stem, is_dark_order, is_image_path, is_turnable, is_video_path,
    load_subtitle_file, order_label, plural_items, plural_selected, scan_sidecar_subs,
    sort_folder_items, time_hm,
};
use nakar_kit::{
    Kit, blood,
    parts::{Button, RIM, boxed, font, glass, icon, quiet, title_font},
    window,
    words::{fill, say},
};
use rune::{
    AppSpec, CloseResponse, Cursor, Cx, El, Image, ImageCache, Key, KeyEvent, Pixels, TextEdit, Tx,
    col, edit_access, el, row, text,
};
use std::{
    collections::{HashMap, HashSet},
    env, fs,
    ops::{Deref, DerefMut},
    time::{Duration, Instant},
};

pub struct App {
    kit: Kit<App>,
    pub prefs: Prefs,

    _watcher: Option<LibraryWatcher>,
    thumbs: Option<ThumbService>,
    video: Option<VideoEngine>,
    pub video_frame: Pixels,
    viewer_cache: Option<ImageCache>,
    viewer_images: HashMap<String, Image>,

    pub lib_items: Vec<PhotoItem>,
    pub lib_ready: bool,
    gone: HashSet<String>,
    thumb_paths: HashMap<String, String>,
    edit_revs: HashMap<String, u32>,

    // Navigation & library state
    pub home: bool,
    pub from_home: bool,
    pub tab: &'static str, // "photos" | "albums" | "favorites" | "videos"
    pub open_album_id: String,
    pub open_memory: Option<MemoryView>,
    pub query_edit: TextEdit,
    pub query: String,
    query_gen: u64,
    pub picked: HashSet<String>,
    pick_anchor: Option<usize>,
    pub grid_cursor: Option<usize>,
    pub grid_scroll_y: f32,
    pub timeline_active: bool,

    // Viewer state
    pub viewer_pool: Option<Vec<PhotoItem>>,
    pub viewer_dir: String,
    pub viewer_items: Vec<PhotoItem>,
    pub viewer_index: usize,
    want_path: String,
    pub only_favs: bool,
    pub viewer_failed: bool,
    pub zoom_k: Option<f32>,
    pub pan_x: f32,
    pub pan_y: f32,
    pan_drag_start: Option<(f32, f32, f32, f32)>,
    last_click: Option<Instant>,
    pub fullscreen: bool,
    pub info_open: bool,
    pub exif: ExifData,
    pub exif_loading: bool,

    // Video state
    pub vid_w: u32,
    pub vid_h: u32,
    pub vid_playing: bool,
    pub vid_pos_ms: i64,
    pub vid_dur_ms: i64,
    pub vid_muted: bool,
    pub vid_rate: f64,
    pub vid_failed: bool,
    pub vid_audio_tracks: Vec<TrackInfo>,
    pub vid_sub_tracks: Vec<TrackInfo>,
    pub vid_active_audio: i32,
    pub vid_controls_awake: bool,
    vid_awake_gen: u64,
    pub sidecar_subs: Vec<SidecarSub>,
    pub active_sub_id: String, // "" | "inside:N" | path
    pub sub_cues: Vec<SubCue>,
    pub embedded_sub_text: String,
    pub embedded_sub_end: Option<i64>,
    seen_movie_path: String,

    // Slideshow state
    pub showing: bool,
    pub show_paused: bool,
    show_made_full: bool,
    pub slide_secs: u64,
    show_gen: u64,
    pub show_note_awake: bool,
    show_note_gen: u64,

    // Editor & rotate queue
    pub editor: EditorState,
    rotate_busy: bool,
    rotate_path: String,
    rotate_ops: Vec<String>,
    rotate_queue: Vec<String>,

    // Undo trash stack
    binned: Vec<Vec<String>>,

    // Overlays
    pub menu: Option<MenuPopup>,
    pub prompt: Option<PromptDialog>,
    pub confirm: Option<ConfirmDialog>,
    last_view_w: std::cell::Cell<f32>,
    last_view_h: std::cell::Cell<f32>,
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
            _watcher: None,
            thumbs: None,
            video: None,
            video_frame: Pixels::new(),
            viewer_cache: None,
            viewer_images: HashMap::new(),
            lib_items: Vec::new(),
            lib_ready: false,
            gone: HashSet::new(),
            thumb_paths: HashMap::new(),
            edit_revs: HashMap::new(),
            home: true,
            from_home: false,
            tab: "photos",
            open_album_id: String::new(),
            open_memory: None,
            query_edit: TextEdit::new(""),
            query: String::new(),
            query_gen: 0,
            picked: HashSet::new(),
            pick_anchor: None,
            grid_cursor: None,
            grid_scroll_y: 0.0,
            timeline_active: false,
            viewer_pool: None,
            viewer_dir: String::new(),
            viewer_items: Vec::new(),
            viewer_index: 0,
            want_path: String::new(),
            only_favs: false,
            viewer_failed: false,
            zoom_k: None,
            pan_x: 0.0,
            pan_y: 0.0,
            pan_drag_start: None,
            last_click: None,
            fullscreen: false,
            info_open: false,
            exif: ExifData::default(),
            exif_loading: false,
            vid_w: 0,
            vid_h: 0,
            vid_playing: false,
            vid_pos_ms: 0,
            vid_dur_ms: 0,
            vid_muted: false,
            vid_rate: 1.0,
            vid_failed: false,
            vid_audio_tracks: Vec::new(),
            vid_sub_tracks: Vec::new(),
            vid_active_audio: 0,
            vid_controls_awake: true,
            vid_awake_gen: 0,
            sidecar_subs: Vec::new(),
            active_sub_id: String::new(),
            sub_cues: Vec::new(),
            embedded_sub_text: String::new(),
            embedded_sub_end: None,
            seen_movie_path: String::new(),
            showing: false,
            show_paused: false,
            show_made_full: false,
            slide_secs: 5,
            show_gen: 0,
            show_note_awake: false,
            show_note_gen: 0,
            editor: EditorState::default(),
            rotate_busy: false,
            rotate_path: String::new(),
            rotate_ops: Vec::new(),
            rotate_queue: Vec::new(),
            binned: Vec::new(),
            menu: None,
            prompt: None,
            confirm: None,
            last_view_w: std::cell::Cell::new(1120.0),
            last_view_h: std::cell::Cell::new(720.0),
        }
    }

    fn new(handle: rune::AppHandle<App>) -> Self {
        let prefs = Prefs::load();
        let start_file = env::var("NAKAR_FILE")
            .ok()
            .filter(|s| !s.is_empty())
            .or_else(|| env::args().nth(1).filter(|s| !s.is_empty() && !s.starts_with('-')))
            .unwrap_or_default();

        let wake = handle.clone();
        let viewer_cache = Some(ImageCache::new(std::sync::Arc::new(move || {
            wake.update(|_, _| {});
        })));
        let watcher = LibraryWatcher::spawn(handle.clone());
        let thumbs = ThumbService::spawn(handle.clone());
        let video = VideoEngine::spawn(handle.clone());
        let video_frame = video.as_ref().map_or_else(Pixels::new, |v| v.frame.clone());

        let mut app = Self {
            kit: Kit::default(),
            prefs,
            _watcher: watcher,
            thumbs,
            video,
            video_frame,
            viewer_cache,
            viewer_images: HashMap::new(),
            lib_items: Vec::new(),
            lib_ready: false,
            gone: HashSet::new(),
            thumb_paths: HashMap::new(),
            edit_revs: HashMap::new(),
            home: start_file.is_empty(),
            from_home: false,
            tab: "photos",
            open_album_id: String::new(),
            open_memory: None,
            query_edit: TextEdit::new(""),
            query: String::new(),
            query_gen: 0,
            picked: HashSet::new(),
            pick_anchor: None,
            grid_cursor: None,
            grid_scroll_y: 0.0,
            timeline_active: false,
            viewer_pool: None,
            viewer_dir: String::new(),
            viewer_items: Vec::new(),
            viewer_index: 0,
            want_path: String::new(),
            only_favs: false,
            viewer_failed: false,
            zoom_k: None,
            pan_x: 0.0,
            pan_y: 0.0,
            pan_drag_start: None,
            last_click: None,
            fullscreen: false,
            info_open: false,
            exif: ExifData::default(),
            exif_loading: false,
            vid_w: 0,
            vid_h: 0,
            vid_playing: false,
            vid_pos_ms: 0,
            vid_dur_ms: 0,
            vid_muted: false,
            vid_rate: 1.0,
            vid_failed: false,
            vid_audio_tracks: Vec::new(),
            vid_sub_tracks: Vec::new(),
            vid_active_audio: 0,
            vid_controls_awake: true,
            vid_awake_gen: 0,
            sidecar_subs: Vec::new(),
            active_sub_id: String::new(),
            sub_cues: Vec::new(),
            embedded_sub_text: String::new(),
            embedded_sub_end: None,
            seen_movie_path: String::new(),
            showing: false,
            show_paused: false,
            show_made_full: false,
            slide_secs: 5,
            show_gen: 0,
            show_note_awake: false,
            show_note_gen: 0,
            editor: EditorState::default(),
            rotate_busy: false,
            rotate_path: String::new(),
            rotate_ops: Vec::new(),
            rotate_queue: Vec::new(),
            binned: Vec::new(),
            menu: None,
            prompt: None,
            confirm: None,
            last_view_w: std::cell::Cell::new(1120.0),
            last_view_h: std::cell::Cell::new(720.0),
        };
        app.kit.handle = Some(handle);
        if !start_file.is_empty() {
            app.open_external_file(&start_file);
        }
        app
    }

    pub fn current_item(&self) -> Option<&PhotoItem> {
        self.viewer_items.get(self.viewer_index)
    }

    pub fn user_albums(&self) -> Vec<AlbumView> {
        let by_path: HashMap<&str, &PhotoItem> = self.lib_items.iter().map(|i| (i.path.as_str(), i)).collect();
        self.prefs
            .albums
            .iter()
            .map(|a: &UserAlbum| AlbumView {
                id: format!("own:{}", a.name),
                name: a.name.clone(),
                own: true,
                items: a.items.iter().filter_map(|p| by_path.get(p.as_str()).copied().cloned()).collect(),
            })
            .collect()
    }

    pub fn folders(&self) -> Vec<AlbumView> {
        build_folders(&self.lib_items)
    }

    pub fn open_album_view(&self) -> Option<AlbumView> {
        if self.open_album_id.is_empty() {
            return None;
        }
        self.user_albums()
            .into_iter()
            .chain(self.folders())
            .find(|a| a.id == self.open_album_id)
    }

    pub fn shown_items(&self) -> Vec<PhotoItem> {
        if !self.query.is_empty() {
            let haystack = build_search_haystack(&self.lib_items);
            let favs: Vec<u8> = self
                .lib_items
                .iter()
                .map(|i| u8::from(self.prefs.is_fav(&i.path)))
                .collect();
            let idxs = blood::gallery_search(&self.query, &haystack, &favs, self.lib_items.len());
            return idxs.into_iter().filter_map(|i| self.lib_items.get(i).cloned()).collect();
        }
        if let Some(mem) = &self.open_memory {
            let by_path: HashMap<&str, &PhotoItem> = self.lib_items.iter().map(|i| (i.path.as_str(), i)).collect();
            return mem.items.iter().filter_map(|i| by_path.get(i.path.as_str()).copied().cloned()).collect();
        }
        if let Some(alb) = self.open_album_view() {
            return alb.items;
        }
        match self.tab {
            "favorites" => {
                let by_path: HashMap<&str, &PhotoItem> = self.lib_items.iter().map(|i| (i.path.as_str(), i)).collect();
                self.prefs.favs.iter().filter_map(|p| by_path.get(p.as_str()).copied().cloned()).collect()
            }
            "videos" => self.lib_items.iter().filter(|i| i.video).cloned().collect(),
            _ => self.lib_items.clone(),
        }
    }

    pub fn on_library_update(&mut self, items: Vec<PhotoItem>, is_final: bool, tx: &mut Tx) {
        if is_final {
            let alive: HashSet<String> = items.iter().map(|i| i.path.clone()).collect();
            self.gone.retain(|p| alive.contains(p));
            self.lib_ready = true;
        }
        self.lib_items = items
            .into_iter()
            .filter(|i| !self.gone.contains(&i.path))
            .collect();
        let to_req: Vec<PhotoItem> = self.lib_items.iter().take(120).cloned().collect();
        self.ensure_thumb_requests(&to_req);
        if self.viewer_pool.is_some() && !self.home {
            self.viewer_pool = Some(self.shown_items());
            self.sync_viewer_list(tx);
        }
    }

    pub fn on_thumb_ready(&mut self, path: String, thumb: String) {
        if !thumb.is_empty() {
            self.thumb_paths.insert(path, thumb);
        }
    }

    pub fn thumb_pixels(&self, it: &PhotoItem, w: f32, h: f32) -> Option<Pixels> {
        let rev = self.edit_revs.get(&it.path).copied().unwrap_or(0);
        if let Some(cached) = self.thumb_paths.get(&it.path)
            && !cached.is_empty()
            && rev == 0
        {
            return self.kit.pictures.file(cached, w, h);
        }
        if !it.video {
            if rev > 0 {
                return self.viewer_pixels(&it.path);
            }
            let key = format!("{}|{}", it.path, it.mtime);
            if let Some(ts) = self.thumbs.as_ref() {
                let _ = (ts, key);
            }
            return self.kit.pictures.file(&it.path, w, h);
        }
        None
    }

    fn ensure_thumb_requests(&mut self, items: &[PhotoItem]) {
        let Some(ts) = self.thumbs.as_mut() else { return };
        for it in items.iter().take(60) {
            if it.video || !self.thumb_paths.contains_key(&it.path) {
                let key = format!("{}|{}", it.path, it.mtime);
                ts.request(key, &it.path);
            }
        }
    }

    pub fn current_failed(&self) -> bool {
        if self.viewer_failed {
            return true;
        }
        let Some(it) = self.current_item() else { return false };
        if it.video {
            return self.vid_failed;
        }
        let rev = self.edit_revs.get(&it.path).copied().unwrap_or(0);
        let key = format!("{}#{rev}", it.path);
        self.viewer_images.get(&key).is_some_and(|img| img.error().is_some())
    }

    pub fn viewer_pixels(&self, path: &str) -> Option<Pixels> {
        let rev = self.edit_revs.get(path).copied().unwrap_or(0);
        let key = format!("{path}#{rev}");
        let img = self.viewer_images.get(&key)?;
        (img.is_ready() && img.error().is_none()).then(|| img.pixels().clone())
    }

    pub fn viewer_nat_size(&self) -> (f32, f32) {
        let Some(it) = self.current_item() else { return (1.0, 1.0) };
        let rev = self.edit_revs.get(&it.path).copied().unwrap_or(0);
        let key = format!("{}#{rev}", it.path);
        if let Some(img) = self.viewer_images.get(&key)
            && let Some([w, h]) = img.size()
            && w > 0
            && h > 0
        {
            return (w as f32, h as f32);
        }
        if it.w > 0 && it.h > 0 {
            (it.w as f32, it.h as f32)
        } else {
            (1.0, 1.0)
        }
    }

    fn ensure_current_image_loaded(&mut self) {
        let Some(it) = self.current_item().cloned() else {
            self.viewer_failed = false;
            return;
        };
        if it.video {
            self.viewer_failed = false;
            return;
        }
        let rev = self.edit_revs.get(&it.path).copied().unwrap_or(0);
        let key = format!("{}#{rev}", it.path);
        if !self.viewer_images.contains_key(&key) {
            if let Some(cache) = self.viewer_cache.as_ref() {
                let path_clone = it.path.clone();
                if let Ok(bytes) = fs::read(&path_clone) {
                    let mut hash = [0u8; 32];
                    for (i, b) in key.bytes().enumerate() {
                        hash[i % 32] ^= b.wrapping_add((i as u8).wrapping_mul(31));
                    }
                    let img = cache.load_keyed(hash, bytes);
                    self.viewer_images.insert(key.clone(), img);
                } else {
                    self.viewer_failed = true;
                    return;
                }
            }
        }
        if let Some(img) = self.viewer_images.get(&key) {
            self.viewer_failed = img.error().is_some();
        }
    }

    pub fn bump_reload(&mut self, path: &str) {
        let r = self.edit_revs.entry(path.to_string()).or_insert(0);
        *r += 1;
        self.kit.pictures.forget(path);
        if let Some(ts) = self.thumbs.as_mut() {
            ts.forget_prefix(path);
        }
        self.thumb_paths.remove(path);
        self.viewer_images.retain(|k, _| !k.starts_with(&format!("{path}#")));
        self.ensure_current_image_loaded();
        if self.info_open {
            self.refresh_exif();
        }
    }

    fn open_external_file(&mut self, path: &str) {
        let abs = fs::canonicalize(path).map_or_else(|_| path.to_string(), |p| p.to_string_lossy().into_owned());
        self.viewer_pool = None;
        self.viewer_dir = file_dir(&abs);
        self.want_path = abs;
        self.from_home = false;
        self.home = false;
        self.load_folder_items();
        self.activate_current_media();
    }

    fn load_folder_items(&mut self) {
        let dir = &self.viewer_dir;
        if dir.is_empty() {
            return;
        }
        let mut out = Vec::new();
        if let Ok(rd) = fs::read_dir(dir) {
            for entry in rd.flatten() {
                let p = entry.path();
                if !p.is_file() { continue; }
                let s = p.to_string_lossy().into_owned();
                let name = file_name(&s);
                if name.starts_with('.') { continue; }
                if is_image_path(&s) || is_video_path(&s) {
                    out.push(PhotoItem::from_path(&s));
                }
            }
        }
        let order = is_dark_order(&self.want_path, &out, &self.prefs.order);
        sort_folder_items(&mut out, &order);
        if !self.want_path.is_empty() && !out.iter().any(|i| i.path == self.want_path) {
            out.insert(0, PhotoItem::from_path(&self.want_path));
        }
        if self.only_favs && !out.iter().any(|i| self.prefs.is_fav(&i.path)) {
            self.only_favs = false;
        }
        if self.only_favs {
            out.retain(|i| self.prefs.is_fav(&i.path));
        }
        let idx = if !self.want_path.is_empty() {
            out.iter().position(|i| i.path == self.want_path).unwrap_or(0)
        } else {
            self.viewer_index.min(out.len().saturating_sub(1))
        };
        self.want_path.clear();
        self.viewer_items = out;
        self.viewer_index = idx;
    }

    pub fn sync_viewer_list(&mut self, _tx: &mut Tx) {
        if self.viewer_pool.is_none() {
            self.load_folder_items();
            self.activate_current_media();
            return;
        }
        let keep = if !self.want_path.is_empty() {
            std::mem::take(&mut self.want_path)
        } else if self.rotate_busy {
            self.rotate_path.clone()
        } else {
            self.current_item().map(|i| i.path.clone()).unwrap_or_default()
        };
        let list = self.viewer_pool.clone().unwrap_or_default();
        if self.rotate_busy && !list.iter().any(|i| i.path == self.rotate_path) {
            return;
        }
        let idx = list.iter().position(|i| i.path == keep).unwrap_or_else(|| self.viewer_index.min(list.len().saturating_sub(1)));
        self.viewer_items = list;
        self.viewer_index = idx;
        self.activate_current_media();
    }

    pub fn open_viewer_from_grid(&mut self, idx: usize, tx: &mut Tx) {
        let list = self.shown_items();
        let Some(it) = list.get(idx) else { return };
        self.viewer_pool = Some(list.clone());
        self.want_path = it.path.clone();
        self.viewer_index = idx;
        self.from_home = true;
        self.home = false;
        self.menu = None;
        self.sync_viewer_list(tx);
        self.update_window_title(tx);
    }

    pub fn go_home(&mut self, tx: &mut Tx) {
        self.stop_slideshow(tx);
        self.remember_current_movie();
        if let Some(v) = self.video.as_ref() {
            v.stop();
        }
        self.vid_playing = false;
        self.editor.open = false;
        self.info_open = false;
        if self.fullscreen {
            self.fullscreen = false;
            tx.set_full_screen(false);
        }
        self.home = true;
        self.update_window_title(tx);
    }

    fn update_window_title(&self, tx: &mut Tx) {
        let title = if self.home {
            say("Gallery · Home")
        } else if let Some(cur) = self.current_item() {
            fill("Gallery · %1", &[&cur.name])
        } else {
            say("Gallery")
        };
        tx.set_title(title);
    }

    pub fn go_tab(&mut self, tab: &'static str) {
        self.query.clear();
        self.query_edit.text.clear();
        self.open_memory = None;
        self.open_album_id.clear();
        self.picked.clear();
        self.grid_cursor = None;
        self.grid_scroll_y = 0.0;
        self.tab = tab;
    }

    pub fn open_album(&mut self, id: &str, _tx: &mut Tx) {
        self.open_album_id = id.to_string();
        self.open_memory = None;
        self.picked.clear();
        self.grid_scroll_y = 0.0;
    }

    pub fn open_memory(&mut self, idx: usize, _tx: &mut Tx) {
        let mems = build_memories(&self.lib_items);
        if let Some(m) = mems.into_iter().nth(idx) {
            self.open_memory = Some(m);
            self.open_album_id.clear();
            self.picked.clear();
            self.grid_scroll_y = 0.0;
        }
    }

    pub fn step_zoom(&mut self, delta: i32, _tx: &mut Tx) {
        self.prefs.zoom = (self.prefs.zoom + delta).clamp(0, 4);
        self.prefs.save();
    }

    pub fn toggle_pick_idx(&mut self, idx: usize, path: &str, range: bool) {
        let shown = self.shown_items();
        if range && let Some(anchor) = self.pick_anchor {
            let (a, b) = (anchor.min(idx), anchor.max(idx));
            for i in a..=b {
                if let Some(it) = shown.get(i) {
                    self.picked.insert(it.path.clone());
                }
            }
        } else if self.picked.contains(path) {
            self.picked.remove(path);
        } else {
            self.picked.insert(path.to_string());
            self.pick_anchor = Some(idx);
        }
        self.grid_cursor = Some(idx);
    }

    pub fn toggle_section(&mut self, from: usize, count: usize) {
        let shown = self.shown_items();
        let slice = &shown[from..(from + count).min(shown.len())];
        let all = slice.iter().all(|i| self.picked.contains(&i.path));
        for it in slice {
            if all {
                self.picked.remove(&it.path);
            } else {
                self.picked.insert(it.path.clone());
            }
        }
    }

    pub fn grid_here_label(
        &self,
        items: &[PhotoItem],
        sections: &[model::SectionMeta],
        layout: &blood::GalleryLayout,
        mem_h: f32,
    ) -> String {
        let target_y = (self.grid_scroll_y - mem_h + 40.0).max(0.0);
        let row = layout.rows.iter().rev().find(|r| r.y <= target_y).or_else(|| layout.rows.first());
        let Some(r) = row else { return String::new() };
        if !r.is_cells
            && let Some(hd) = layout.heads.get(r.first)
            && let Some(sec) = sections.get(hd.sec_idx)
        {
            return sec.title.clone();
        }
        if r.is_cells
            && let Some(cell) = layout.cells.get(r.first)
            && let Some(it) = items.get(cell.item_idx)
        {
            return model::month_name(it.taken);
        }
        String::new()
    }

    fn activate_current_media(&mut self) {
        self.remember_current_movie();
        self.reset_zoom();
        self.exif = ExifData::default();
        self.embedded_sub_text.clear();
        self.embedded_sub_end = None;
        self.vid_audio_tracks.clear();
        self.vid_sub_tracks.clear();
        self.vid_failed = false;
        self.sidecar_subs.clear();
        self.sub_cues.clear();
        self.active_sub_id.clear();

        let Some(cur) = self.current_item().cloned() else {
            if let Some(v) = self.video.as_ref() { v.stop(); }
            self.vid_playing = false;
            self.viewer_failed = false;
            return;
        };

        if cur.video {
            self.viewer_failed = false;
            self.seen_movie_path = cur.path.clone();
            self.sidecar_subs = scan_sidecar_subs(&cur.path);
            let resume = self.prefs.seen.get(&cur.path).copied().unwrap_or(0);
            if let Some(v) = self.video.as_ref() {
                v.volume(self.prefs.volume, self.vid_muted);
                v.rate(self.vid_rate);
                v.load(&cur.path, true, resume, false);
            }
            if let Some(first) = self.sidecar_subs.first().cloned() {
                self.choose_sub_id(first.path);
            }
            self.wake_video_controls();
        } else {
            if let Some(v) = self.video.as_ref() { v.stop(); }
            self.vid_playing = false;
            self.ensure_current_image_loaded();
        }
        if self.info_open {
            self.refresh_exif();
        }
    }

    fn remember_current_movie(&mut self) {
        if !self.seen_movie_path.is_empty() && self.vid_dur_ms > 300_000 {
            self.prefs.remember_movie(&self.seen_movie_path, self.vid_dur_ms, self.vid_pos_ms);
            self.prefs.save();
        }
    }

    pub fn step_viewer(&mut self, dir: i32, tx: &mut Tx) {
        let n = self.viewer_items.len();
        if n == 0 { return; }
        self.viewer_index = ((self.viewer_index as isize + dir as isize).rem_euclid(n as isize)) as usize;
        self.activate_current_media();
        self.update_window_title(tx);
        if self.showing && !self.show_paused {
            self.schedule_slideshow_tick();
            self.wake_show_note();
        }
    }

    pub fn select_viewer_index(&mut self, idx: usize, tx: &mut Tx) {
        if idx >= self.viewer_items.len() { return; }
        self.viewer_index = idx;
        self.activate_current_media();
        self.update_window_title(tx);
    }

    pub fn reset_zoom(&mut self) {
        self.zoom_k = None;
        self.pan_x = 0.0;
        self.pan_y = 0.0;
        self.pan_drag_start = None;
    }

    pub fn zoom_by(&mut self, factor: f32, vw: f32, vh: f32, px: f32, py: f32) {
        let (nat_w, nat_h) = self.viewer_nat_size();
        if nat_w <= 1.0 || nat_h <= 1.0 { return; }
        let fit_k = 1.0f32.min((vw / nat_w).min(vh / nat_h));
        let cur_k = self.zoom_k.unwrap_or(fit_k);
        let (nk, sx, sy) = blood::gallery_zoom_point(
            cur_k as f64,
            (cur_k * factor) as f64,
            nat_w as f64,
            nat_h as f64,
            vw as f64,
            vh as f64,
            self.pan_x as f64,
            self.pan_y as f64,
            px as f64,
            py as f64,
        );
        self.zoom_k = Some(nk as f32);
        self.pan_x = sx as f32;
        self.pan_y = sy as f32;
    }

    pub fn drag_pan(&mut self, phase: rune::Phase, x: f32, y: f32, vw: f32, vh: f32) {
        let (nat_w, nat_h) = self.viewer_nat_size();
        let fit_k = 1.0f32.min((vw / nat_w.max(1.0)).min(vh / nat_h.max(1.0)));
        let k = self.zoom_k.unwrap_or(fit_k);
        if k <= fit_k + 0.01 { return; }
        match phase {
            rune::Phase::Down => self.pan_drag_start = Some((x, y, self.pan_x, self.pan_y)),
            rune::Phase::Move => {
                if let Some((sx, sy, px, py)) = self.pan_drag_start {
                    let max_x = ((nat_w * k) - vw).max(0.0);
                    let max_y = ((nat_h * k) - vh).max(0.0);
                    self.pan_x = (px - (x - sx)).clamp(0.0, max_x);
                    self.pan_y = (py - (y - sy)).clamp(0.0, max_y);
                }
            }
            _ => self.pan_drag_start = None,
        }
    }

    pub fn on_photo_click(&mut self, _vw: f32, _vh: f32, _tx: &mut Tx) {
        let now = Instant::now();
        let is_double = self.last_click.is_some_and(|t| now.duration_since(t) < Duration::from_millis(320));
        self.last_click = if is_double { None } else { Some(now) };
        if is_double {
            if self.zoom_k.is_some() {
                self.reset_zoom();
            } else {
                self.zoom_k = Some(1.0);
            }
        }
    }

    pub fn on_video_click(&mut self, tx: &mut Tx) {
        let now = Instant::now();
        let is_double = self.last_click.is_some_and(|t| now.duration_since(t) < Duration::from_millis(320));
        self.last_click = if is_double { None } else { Some(now) };
        self.toggle_video_play();
        if is_double {
            self.toggle_fullscreen(tx);
        }
        self.wake_video_controls();
    }

    pub fn on_viewer_pointer_move(&mut self, _x: f32, _y: f32, _tx: &mut Tx) {
        self.wake_video_controls();
    }

    pub fn wake_video_controls(&mut self) {
        self.vid_controls_awake = true;
        self.vid_awake_gen += 1;
        let epoch = self.vid_awake_gen;
        let Some(h) = self.kit.handle.clone() else { return };
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(2400));
            h.update_if(move |s, _| {
                if s.vid_awake_gen == epoch && s.vid_playing {
                    s.vid_controls_awake = false;
                    true
                } else {
                    false
                }
            });
        });
    }

    pub fn on_video_event(&mut self, ev: VideoEvent, _tx: &mut Tx) {
        match ev {
            VideoEvent::Loaded { path, dur_ms, w, h, audio, subs } => {
                if !self.current_item().is_some_and(|i| i.path == path) {
                    return;
                }
                self.vid_dur_ms = dur_ms;
                if w > 0 && h > 0 { self.vid_w = w; self.vid_h = h; }
                self.vid_audio_tracks = audio;
                self.vid_sub_tracks = subs;
                self.vid_failed = false;
                let looping = dur_ms > 0 && dur_ms <= 60_000;
                if let Some(v) = self.video.as_ref() {
                    v.set_loop(looping);
                    if let Some(idx_s) = self.active_sub_id.strip_prefix("inside:")
                        && let Ok(n) = idx_s.parse::<i32>()
                    {
                        v.sub(n);
                    }
                }
            }
            VideoEvent::State { playing } => {
                self.vid_playing = playing;
                if !playing {
                    self.vid_controls_awake = true;
                    self.remember_current_movie();
                } else {
                    self.wake_video_controls();
                }
            }
            VideoEvent::Position { pos_ms, dur_ms } => {
                self.vid_pos_ms = pos_ms;
                if dur_ms > 0 { self.vid_dur_ms = dur_ms; }
                if let Some(end) = self.embedded_sub_end && pos_ms >= end {
                    self.embedded_sub_text.clear();
                    self.embedded_sub_end = None;
                }
            }
            VideoEvent::Sub { text, end_ms } => {
                if self.active_sub_id.starts_with("inside:") {
                    self.embedded_sub_text = text;
                    self.embedded_sub_end = end_ms;
                }
            }
            VideoEvent::Eos { .. } => {
                self.vid_playing = false;
                self.vid_controls_awake = true;
            }
            VideoEvent::Error { path, .. } => {
                if self.current_item().is_some_and(|i| i.path == path) {
                    self.vid_failed = true;
                    self.vid_playing = false;
                }
            }
        }
    }

    pub fn video_sub_options(&self) -> Vec<(String, String)> {
        let mut out = vec![(String::new(), say("No subtitles"))];
        for f in &self.sidecar_subs {
            out.push((f.path.clone(), f.label.clone()));
        }
        for (i, t) in self.vid_sub_tracks.iter().enumerate() {
            let lbl = if !t.title.is_empty() {
                t.title.clone()
            } else if !t.lang.is_empty() && t.lang != "und" {
                t.lang.clone()
            } else {
                fill("Track %1", &[&(i + 1).to_string()])
            };
            out.push((format!("inside:{i}"), lbl));
        }
        out
    }

    pub fn choose_sub_id(&mut self, id: String) {
        self.active_sub_id = id.clone();
        self.sub_cues.clear();
        self.embedded_sub_text.clear();
        self.embedded_sub_end = None;
        if let Some(v) = self.video.as_ref() {
            if let Some(idx_s) = id.strip_prefix("inside:") {
                v.sub(idx_s.parse::<i32>().unwrap_or(-1));
            } else {
                v.sub(-1);
            }
        }
        if id.starts_with('/') {
            self.sub_cues = load_subtitle_file(&id);
        }
    }

    pub fn active_subtitle_line(&self) -> String {
        if self.active_sub_id.starts_with("inside:") {
            return self.embedded_sub_text.clone();
        }
        if self.sub_cues.is_empty() {
            return String::new();
        }
        let starts: Vec<i64> = self.sub_cues.iter().map(|c| c.from_ms).collect();
        let ends: Vec<i64> = self.sub_cues.iter().map(|c| c.to_ms).collect();
        match blood::gallery_sub_at(&starts, &ends, self.vid_pos_ms) {
            Some(i) => self.sub_cues.get(i).map_or_else(String::new, |c| c.text.clone()),
            None => String::new(),
        }
    }

    pub fn toggle_video_play(&mut self) {
        if let Some(v) = self.video.as_ref() {
            if self.vid_playing {
                v.pause();
            } else {
                v.play();
            }
        }
    }

    pub fn toggle_video_mute(&mut self) {
        self.vid_muted = !self.vid_muted;
        if let Some(v) = self.video.as_ref() {
            v.volume(self.prefs.volume, self.vid_muted);
        }
    }

    pub fn set_video_volume(&mut self, vol: f64) {
        self.prefs.volume = vol.clamp(0.0, 1.0);
        self.vid_muted = false;
        if let Some(v) = self.video.as_ref() {
            v.volume(self.prefs.volume, false);
        }
        self.prefs.save();
    }

    pub fn seek_video(&mut self, pos_ms: i64) {
        let clamped = pos_ms.clamp(0, self.vid_dur_ms.max(0).saturating_sub(200));
        self.vid_pos_ms = clamped;
        if let Some(v) = self.video.as_ref() {
            v.seek(clamped);
        }
        self.wake_video_controls();
    }

    pub fn cycle_video_rate(&mut self) {
        let all = [1.0, 1.25, 1.5, 2.0, 0.5];
        let pos = all.iter().position(|&r| (r - self.vid_rate).abs() < 0.01).unwrap_or(0);
        self.vid_rate = all[(pos + 1) % all.len()];
        if let Some(v) = self.video.as_ref() {
            v.rate(self.vid_rate);
        }
    }

    pub fn toggle_fullscreen(&mut self, tx: &mut Tx) {
        self.fullscreen = !self.fullscreen;
        tx.set_full_screen(self.fullscreen);
    }

    pub fn toggle_info(&mut self) {
        self.info_open = !self.info_open;
        if self.info_open {
            self.refresh_exif();
        }
    }

    fn refresh_exif(&mut self) {
        self.exif = ExifData::default();
        let Some(path) = self.current_item().filter(|i| !i.video).map(|i| i.path.clone()) else { return };
        let Some(h) = self.kit.handle.clone() else { return };
        self.exif_loading = true;
        bridge::read_exif(path, h);
    }

    pub fn toggle_fav_current(&mut self) {
        let Some(p) = self.current_item().map(|i| i.path.clone()) else { return };
        let on = !self.prefs.is_fav(&p);
        self.prefs.set_fav(&[p], on);
        self.prefs.save();
        self.notice(say(if on { "ADDED TO FAVORITES" } else { "REMOVED FROM FAVORITES" }), false);
    }

    pub fn toggle_only_favs(&mut self, tx: &mut Tx) {
        if self.viewer_pool.is_some() { return; }
        self.only_favs = !self.only_favs;
        self.load_folder_items();
        self.activate_current_media();
        self.update_window_title(tx);
    }

    pub fn cycle_order(&mut self) {
        self.prefs.order = match self.prefs.order.as_str() {
            "name" => "new".into(),
            "new" => "old".into(),
            _ => "name".into(),
        };
        self.prefs.save();
        let lbl = order_label(&self.prefs.order);
        self.notice(fill("Sorted %1", &[&lbl]), false);
        if self.viewer_pool.is_none() {
            self.load_folder_items();
        }
    }

    pub fn start_slideshow(&mut self, tx: &mut Tx) {
        if self.home || self.current_item().is_none() { return; }
        if self.viewer_items.len() < 2 {
            self.notice(say("Only one file in this folder"), false);
            return;
        }
        self.showing = true;
        self.show_paused = false;
        self.show_made_full = !self.fullscreen;
        if !self.fullscreen {
            self.fullscreen = true;
            tx.set_full_screen(true);
        }
        self.schedule_slideshow_tick();
        self.wake_show_note();
    }

    pub fn stop_slideshow(&mut self, tx: &mut Tx) {
        if !self.showing { return; }
        self.showing = false;
        self.show_paused = false;
        self.show_gen += 1;
        if self.show_made_full && self.fullscreen {
            self.fullscreen = false;
            tx.set_full_screen(false);
        }
        self.show_made_full = false;
        self.notice(say("Slideshow ended"), false);
    }

    pub fn pause_slideshow(&mut self, _tx: &mut Tx) {
        self.show_paused = !self.show_paused;
        if self.current_item().is_some_and(|i| i.video) {
            self.toggle_video_play();
        }
        if self.show_paused {
            self.show_gen += 1;
        } else {
            self.schedule_slideshow_tick();
        }
        self.wake_show_note();
    }

    pub fn speed_slideshow(&mut self, delta: i64, _tx: &mut Tx) {
        self.slide_secs = (self.slide_secs as i64 + delta).clamp(2, 30) as u64;
        self.wake_show_note();
    }

    fn schedule_slideshow_tick(&mut self) {
        self.show_gen += 1;
        let epoch = self.show_gen;
        let secs = if self.current_item().is_some_and(|i| i.video) && self.vid_dur_ms > 0 {
            (self.vid_dur_ms as u64 / 1000).clamp(5, 60)
        } else {
            self.slide_secs
        };
        let Some(h) = self.kit.handle.clone() else { return };
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(secs));
            h.update_if(move |s, tx| {
                if s.show_gen == epoch && s.showing && !s.show_paused {
                    s.step_viewer(1, tx);
                    true
                } else {
                    false
                }
            });
        });
    }

    fn wake_show_note(&mut self) {
        self.show_note_awake = true;
        self.show_note_gen += 1;
        let epoch = self.show_note_gen;
        let Some(h) = self.kit.handle.clone() else { return };
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(2600));
            h.update_if(move |s, _| {
                if s.show_note_gen == epoch {
                    s.show_note_awake = false;
                    true
                } else {
                    false
                }
            });
        });
    }

    pub fn open_editor(&mut self) {
        let Some(cur) = self.current_item().cloned() else { return };
        if cur.video || self.current_failed() {
            self.notice(say("Can't open this file"), true);
            return;
        }
        self.editor.start(cur.path);
        self.info_open = false;
    }

    pub fn ask_close_editor(&mut self) {
        if self.editor.busy { return; }
        if self.editor.params.is_dirty() {
            self.confirm = Some(ConfirmDialog {
                title: say("Discard changes"),
                body: say("The photo will stay as it was."),
                confirm_label: say("Discard"),
                danger: true,
                kind: ConfirmKind::DiscardEdits,
            });
        } else {
            self.editor.open = false;
        }
    }

    pub fn save_editor(&mut self, copy: bool, _tx: &mut Tx) {
        if self.editor.busy || !self.editor.params.is_dirty() { return; }
        self.editor.busy = true;
        self.editor.error.clear();
        let Some(h) = self.kit.handle.clone() else { return };
        let json_str = serde_json::to_string(&self.editor.params.clean_json()).unwrap_or_else(|_| "{}".into());
        bridge::run_adjust(self.editor.path.clone(), json_str, copy, h);
    }

    pub fn on_adjust_done(&mut self, saved_path: String, copy: bool, code: i32, tx: &mut Tx) {
        self.editor.busy = false;
        if code != 0 && code != 5 {
            self.editor.error = match code {
                4 => say("Can't save in this folder. Try \"Save copy\"."),
                6 => say("This image format can't be edited."),
                _ => say("Couldn't save."),
            };
            return;
        }
        self.editor.open = false;
        self.bump_reload(&saved_path);
        self.want_path = saved_path;
        self.sync_viewer_list(tx);
        self.notice(
            say(if copy { "Copy saved" } else { "Saved · previous version moved to Trash" }),
            false,
        );
    }

    pub fn request_rotate(&mut self, op: &'static str) {
        let Some(cur) = self.current_item().cloned() else { return };
        if cur.video || self.current_failed() || self.editor.open { return; }
        if !is_turnable(&cur.path) {
            self.notice(say("This image type can't be rotated"), true);
            return;
        }
        if self.rotate_busy {
            if cur.path == self.rotate_path {
                self.rotate_queue.push(op.to_string());
            }
            return;
        }
        let Some(h) = self.kit.handle.clone() else { return };
        self.rotate_busy = true;
        self.rotate_path = cur.path.clone();
        self.rotate_ops = vec![op.to_string()];
        bridge::run_rotate(cur.path, vec![op.to_string()], h);
    }

    pub fn on_rotate_done(&mut self, path: String, ops: Vec<String>, code: i32, tx: &mut Tx) {
        let mirrored = ops.iter().all(|o| o == "h" || o == "v");
        if code == 0 || code == 5 {
            self.bump_reload(&path);
            self.want_path = path.clone();
        }
        let msg = match code {
            0 => say(if mirrored { "Flipped · previous version moved to Trash" } else { "Rotated · previous version moved to Trash" }),
            5 => say(if mirrored { "Flipped · previous version kept as \"_ANTERIOR\"" } else { "Rotated · previous version kept as \"_ANTERIOR\"" }),
            4 => say("Can't save to this folder"),
            6 => say("This image type can't be rotated"),
            _ => say("Couldn't rotate"),
        };
        self.notice(msg, code != 0 && code != 5);
        if !self.rotate_queue.is_empty() && (code == 0 || code == 5) {
            let next_ops = std::mem::take(&mut self.rotate_queue);
            self.rotate_ops = next_ops.clone();
            if let Some(h) = self.kit.handle.clone() {
                bridge::run_rotate(path, next_ops, h);
                return;
            }
        }
        self.rotate_busy = false;
        self.rotate_path.clear();
        self.sync_viewer_list(tx);
    }

    pub fn trash_paths(&mut self, paths: Vec<String>) {
        if paths.is_empty() { return; }
        let Some(h) = self.kit.handle.clone() else { return };
        bridge::trash_paths(paths, h);
    }

    pub fn on_trash_done(&mut self, paths: Vec<String>, code: i32, tx: &mut Tx) {
        if code != 0 {
            self.notice(say("Couldn't move to Trash"), true);
            return;
        }
        for p in &paths {
            self.gone.insert(p.clone());
            self.picked.remove(p);
        }
        self.lib_items.retain(|i| !self.gone.contains(&i.path));
        if let Some(pool) = self.viewer_pool.as_mut() {
            pool.retain(|i| !self.gone.contains(&i.path));
        }
        self.binned.push(paths);
        if !self.home {
            self.sync_viewer_list(tx);
        }
        self.notice(say("Moved to Trash · Ctrl+Z to undo"), false);
    }

    pub fn undo_trash(&mut self) {
        let Some(batch) = self.binned.pop() else { return };
        let Some(h) = self.kit.handle.clone() else { return };
        bridge::undo_trash(batch, h);
    }

    pub fn on_undo_done(&mut self, restored: Vec<String>, conflict: bool, failed: bool, tx: &mut Tx) {
        for p in &restored {
            self.gone.remove(p);
            if !self.lib_items.iter().any(|i| i.path == *p) && std::path::Path::new(p).is_file() {
                self.lib_items.push(PhotoItem::from_path(p));
            }
        }
        self.lib_items.sort_by(|a, b| b.taken.cmp(&a.taken));
        if !restored.is_empty() && !self.home {
            self.want_path = restored[0].clone();
            self.sync_viewer_list(tx);
        }
        if conflict {
            self.notice(say("Another file already has that name"), true);
        } else if failed && restored.is_empty() {
            self.notice(say("Couldn't restore"), true);
        } else if !restored.is_empty() {
            self.notice(say("RESTORED"), false);
        }
    }

    pub fn open_new_album_prompt(&mut self, paths: Vec<String>, tx: &mut Tx) {
        self.prompt = Some(PromptDialog {
            title: say("New album"),
            confirm_label: say("CREATE"),
            edit: TextEdit::new(""),
            kind: PromptKind::NewAlbum(paths),
        });
        tx.focus("prompt-edit", false);
    }

    pub fn open_rename_prompt(&mut self, tx: &mut Tx) {
        let Some(cur) = self.current_item() else { return };
        self.prompt = Some(PromptDialog {
            title: say("Rename"),
            confirm_label: say("CHANGE"),
            edit: TextEdit::new(&file_stem(&cur.path)),
            kind: PromptKind::RenameFile(cur.path.clone()),
        });
        tx.focus("prompt-edit", false);
    }

    pub fn submit_prompt(&mut self, tx: &mut Tx) {
        let Some(pr) = self.prompt.take() else { return };
        let val = pr.edit.text.trim().to_string();
        if val.is_empty() { return; }
        match pr.kind {
            PromptKind::NewAlbum(paths) => {
                let name = self.prefs.unique_album_name(&val);
                let had_paths = !paths.is_empty();
                self.prefs.albums.insert(0, UserAlbum { name: name.clone(), items: paths });
                self.prefs.save();
                self.picked.clear();
                if !had_paths {
                    self.go_tab("albums");
                    self.open_album_id = format!("own:{name}");
                } else {
                    self.notice(fill("Album \"%1\" created", &[&name]), false);
                }
            }
            PromptKind::RenameAlbum(old_name) => {
                let new_name = if val == old_name { val } else { self.prefs.unique_album_name(&val) };
                for a in &mut self.prefs.albums {
                    if a.name == old_name {
                        a.name = new_name.clone();
                    }
                }
                self.prefs.save();
                if self.open_album_id == format!("own:{old_name}") {
                    self.open_album_id = format!("own:{new_name}");
                }
            }
            PromptKind::RenameFile(from) => {
                if let Some(h) = self.kit.handle.clone() {
                    bridge::rename_file(from, val, h);
                }
            }
        }
        let _ = tx;
    }

    pub fn on_rename_done(&mut self, from: String, to: String, ok: bool, exists: bool, tx: &mut Tx) {
        if !ok {
            self.notice(
                say(if exists { "Another file already has that name" } else { "Could not rename" }),
                true,
            );
            return;
        }
        for p in &mut self.prefs.favs {
            if *p == from { *p = to.clone(); }
        }
        for a in &mut self.prefs.albums {
            for p in &mut a.items {
                if *p == from { *p = to.clone(); }
            }
        }
        self.prefs.save();
        for it in &mut self.lib_items {
            if it.path == from {
                it.path = to.clone();
                it.name = file_name(&to);
            }
        }
        if let Some(pool) = self.viewer_pool.as_mut() {
            for it in pool.iter_mut() {
                if it.path == from {
                    it.path = to.clone();
                    it.name = file_name(&to);
                }
            }
        }
        self.want_path = to;
        self.sync_viewer_list(tx);
        self.update_window_title(tx);
        self.notice(say("RENAMED"), false);
    }

    pub fn submit_confirm(&mut self, _tx: &mut Tx) {
        let Some(c) = self.confirm.take() else { return };
        match c.kind {
            ConfirmKind::DropAlbum(name) => {
                self.prefs.albums.retain(|a| a.name != name);
                self.prefs.save();
                if self.open_album_id == format!("own:{name}") {
                    self.open_album_id.clear();
                }
            }
            ConfirmKind::DiscardEdits => {
                self.editor.open = false;
            }
        }
    }

    pub fn open_size_menu(&mut self, x: f32, y: f32) {
        let opts = [
            say("Years"),
            say("Small"),
            say("Medium"),
            say("Large"),
            say("Extra large"),
        ];
        let items = opts
            .into_iter()
            .enumerate()
            .map(|(i, lbl)| MenuItem::act(lbl, "", MenuAction::SetZoom(i as i32)).checked(self.prefs.zoom == i as i32))
            .collect();
        self.menu = Some(MenuPopup::new(x, y, 200.0, items));
    }

    pub fn open_album_pick_menu(&mut self, x: f32, y: f32, paths: Vec<String>) {
        let mut items = vec![MenuItem::act(say("New album…"), "plus", MenuAction::NewAlbum(paths.clone()))];
        if !self.prefs.albums.is_empty() {
            items.push(MenuItem::sep());
            for a in &self.prefs.albums {
                items.push(MenuItem::act(a.name.clone(), "albums", MenuAction::AddToAlbum(a.name.clone(), paths.clone())));
            }
        }
        self.menu = Some(MenuPopup::new(x, y, 230.0, items));
    }

    pub fn open_photo_menu(&mut self, path: &str, x: f32, y: f32) {
        let paths: Vec<String> = if self.picked.contains(path) {
            self.picked.iter().cloned().collect()
        } else {
            vec![path.to_string()]
        };
        let many = paths.len() > 1;
        let all_fav = paths.iter().all(|p| self.prefs.is_fav(p));
        let mut items = Vec::new();
        if !many {
            items.push(MenuItem::act(say("Open"), "image", MenuAction::Open(path.to_string())));
        }
        items.push(MenuItem::act(
            say(if all_fav { "Remove from favorites" } else { "Favorite" }),
            if all_fav { "heartFill" } else { "heart" },
            MenuAction::ToggleFav(paths.clone(), !all_fav),
        ));
        items.push(MenuItem::act(
            if many { fill("Copy %1", &[&paths.len().to_string()]) } else { say("Copy") },
            "copy",
            MenuAction::CopyPaths(paths.clone()),
        ));
        if !many {
            items.push(MenuItem::act(say("Set as wallpaper"), "desktop", MenuAction::SetWallpaper(path.to_string())));
            items.push(MenuItem::act(say("Show in folder"), "folder", MenuAction::Reveal(path.to_string())));
        }
        items.push(MenuItem::sep());
        items.push(MenuItem::act(say("Add to new album…"), "plus", MenuAction::NewAlbum(paths.clone())));
        let cur_alb = self.open_album_view();
        for a in self.prefs.albums.iter().take(6) {
            if cur_alb.as_ref().is_none_or(|ca| ca.name != a.name || !ca.own) {
                items.push(MenuItem::act(
                    fill("Add to \"%1\"", &[&a.name]),
                    "albums",
                    MenuAction::AddToAlbum(a.name.clone(), paths.clone()),
                ));
            }
        }
        if let Some(ca) = cur_alb && ca.own {
            items.push(MenuItem::act(say("Remove from album"), "minus", MenuAction::RemoveFromAlbum(ca.name, paths.clone())));
        }
        items.push(MenuItem::sep());
        items.push(MenuItem::act(say("Move to Trash"), "trash", MenuAction::Trash(paths)).danger().key("Del"));
        self.menu = Some(MenuPopup::new(x, y, 250.0, items));
    }

    pub fn open_album_menu(&mut self, name: &str, x: f32, y: f32) {
        self.menu = Some(MenuPopup::new(
            x,
            y,
            210.0,
            vec![
                MenuItem::act(say("Rename"), "rename", MenuAction::RenameAlbum(name.to_string())),
                MenuItem::act(say("Remove album"), "trash", MenuAction::DropAlbum(name.to_string())).danger(),
            ],
        ));
    }

    pub fn open_viewer_menu(&mut self, x: f32, y: f32) {
        let Some(cur) = self.current_item().cloned() else { return };
        let img = !cur.video;
        let readable = !self.current_failed();
        let mut items = Vec::new();
        if img {
            items.push(MenuItem::act(say("Copy image"), "copy", MenuAction::CopyImage).key("Ctrl+C").enabled(readable));
        }
        items.push(MenuItem::act(say("Set as wallpaper"), "desktop", MenuAction::SetWallpaper(cur.path.clone())).key("W").enabled(readable));
        if img {
            items.push(MenuItem::act(say("Draw on image"), "pencil", MenuAction::DrawSatty).enabled(readable));
            items.push(MenuItem::act(say("Rotate"), "turn", MenuAction::RotateRight).key("R").enabled(readable));
        }
        items.push(MenuItem::act(say("Rename"), "rename", MenuAction::RenameCurrent).key("F2"));
        items.push(MenuItem::act(say("Add to new album…"), "albums", MenuAction::NewAlbum(vec![cur.path.clone()])));
        items.push(MenuItem::act(say("Show in folder"), "folder", MenuAction::Reveal(cur.path.clone())));
        items.push(MenuItem::sep());
        items.push(MenuItem::act(say("Slideshow"), "play", MenuAction::Slideshow).key("P"));
        items.push(MenuItem::act(say("Fullscreen"), "full", MenuAction::Fullscreen).key("F"));
        items.push(MenuItem::sep());
        items.push(MenuItem::act(say("Move to Trash"), "trash", MenuAction::Trash(vec![cur.path])).danger().key("Del"));
        self.menu = Some(MenuPopup::new(x, y, 250.0, items));
    }

    pub fn open_video_tracks_menu(&mut self, x: f32, y: f32) {
        let mut items: Vec<MenuItem> = self
            .video_sub_options()
            .into_iter()
            .map(|(id, lbl)| {
                let on = self.active_sub_id == id;
                MenuItem::act(lbl, "", MenuAction::PickSub(id)).checked(on)
            })
            .collect();
        if self.vid_audio_tracks.len() > 1 {
            items.push(MenuItem::sep());
            for (i, t) in self.vid_audio_tracks.iter().enumerate() {
                let name = if !t.title.is_empty() { t.title.clone() } else if !t.lang.is_empty() && t.lang != "und" { t.lang.clone() } else { fill("Track %1", &[&(i + 1).to_string()]) };
                items.push(MenuItem::act(fill("Audio: %1", &[&name]), "", MenuAction::PickAudio(i as i32)).checked(self.vid_active_audio == i as i32));
            }
        }
        self.menu = Some(MenuPopup::new(x, y, 240.0, items));
    }

    pub fn run_menu_action(&mut self, act: MenuAction, tx: &mut Tx) {
        match act {
            MenuAction::None => {}
            MenuAction::Open(p) => {
                let shown = self.shown_items();
                if let Some(idx) = shown.iter().position(|i| i.path == p) {
                    self.open_viewer_from_grid(idx, tx);
                }
            }
            MenuAction::ToggleFav(paths, on) => {
                self.prefs.set_fav(&paths, on);
                self.prefs.save();
            }
            MenuAction::CopyPaths(paths) => {
                let n = paths.len();
                bridge::copy_uri_list(paths);
                self.notice(if n > 1 { fill("%1 files copied", &[&n.to_string()]) } else { say("File copied") }, false);
            }
            MenuAction::CopyImage => {
                if let Some(cur) = self.current_item() && !cur.video {
                    bridge::copy_image_bytes(cur.path.clone());
                    self.notice(say("COPIED TO CLIPBOARD"), false);
                }
            }
            MenuAction::SetWallpaper(p) => {
                bridge::set_wallpaper(&p);
                self.notice(say("Wallpaper set"), false);
            }
            MenuAction::Reveal(p) => bridge::reveal_file(&p),
            MenuAction::NewAlbum(paths) => self.open_new_album_prompt(paths, tx),
            MenuAction::AddToAlbum(name, paths) => {
                for a in &mut self.prefs.albums {
                    if a.name == name {
                        let existing: HashSet<String> = a.items.iter().cloned().collect();
                        let mut fresh: Vec<String> = paths.iter().filter(|p| !existing.contains(*p)).cloned().collect();
                        fresh.extend(a.items.drain(..));
                        a.items = fresh;
                    }
                }
                self.prefs.save();
                self.picked.clear();
                self.notice(fill("Added to \"%1\"", &[&name]), false);
            }
            MenuAction::RemoveFromAlbum(name, paths) => {
                let drop_set: HashSet<&str> = paths.iter().map(String::as_str).collect();
                for a in &mut self.prefs.albums {
                    if a.name == name {
                        a.items.retain(|p| !drop_set.contains(p.as_str()));
                    }
                }
                self.prefs.save();
                self.picked.clear();
            }
            MenuAction::Trash(paths) => self.trash_paths(paths),
            MenuAction::RenameAlbum(name) => {
                self.prompt = Some(PromptDialog {
                    title: say("Rename"),
                    confirm_label: say("CHANGE"),
                    edit: TextEdit::new(&name),
                    kind: PromptKind::RenameAlbum(name),
                });
                tx.focus("prompt-edit", false);
            }
            MenuAction::DropAlbum(name) => {
                self.confirm = Some(ConfirmDialog {
                    title: say("Remove album"),
                    body: say("Photos won't be deleted; they stay in their folder."),
                    confirm_label: say("REMOVE"),
                    danger: true,
                    kind: ConfirmKind::DropAlbum(name),
                });
            }
            MenuAction::SetZoom(z) => {
                self.prefs.zoom = z.clamp(0, 4);
                self.prefs.save();
            }
            MenuAction::DrawSatty => {
                if let Some(cur) = self.current_item() && !cur.video && !self.current_failed()
                    && let Some(h) = self.kit.handle.clone()
                {
                    bridge::run_satty(cur.path.clone(), h);
                }
            }
            MenuAction::RotateRight => self.request_rotate("r"),
            MenuAction::RenameCurrent => self.open_rename_prompt(tx),
            MenuAction::Slideshow => self.start_slideshow(tx),
            MenuAction::Fullscreen => self.toggle_fullscreen(tx),
            MenuAction::PickSub(id) => self.choose_sub_id(id),
            MenuAction::PickAudio(idx) => {
                self.vid_active_audio = idx;
                if let Some(v) = self.video.as_ref() {
                    v.audio(idx);
                }
            }
        }
    }

    pub fn back_action(&mut self, tx: &mut Tx) {
        if self.editor.open {
            self.ask_close_editor();
            return;
        }
        if !self.home {
            if self.from_home {
                self.go_home(tx);
            } else {
                tx.quit();
            }
            return;
        }
        if !self.query.is_empty() {
            self.query.clear();
            self.query_edit.text.clear();
        } else if self.open_memory.is_some() {
            self.open_memory = None;
        } else if !self.open_album_id.is_empty() {
            self.open_album_id.clear();
        }
    }

    fn schedule_query_read(&mut self) {
        self.query_gen += 1;
        let epoch = self.query_gen;
        let Some(h) = self.kit.handle.clone() else { return };
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(24));
            h.update_if(move |s, _| {
                if s.query_gen == epoch {
                    let next = s.query_edit.text.trim().to_string();
                    if s.query != next {
                        s.query = next;
                        s.grid_scroll_y = 0.0;
                        return true;
                    }
                }
                false
            });
        });
    }

    fn handle_key(&mut self, ev: &KeyEvent, tx: &mut Tx) -> bool {
        if matches!(ev.key, Key::Command('q' | 'Q')) {
            self.remember_current_movie();
            tx.quit();
            return true;
        }
        if let Some(menu) = self.menu.as_mut() {
            match ev.key {
                Key::Escape => { self.menu = None; return true; }
                Key::Down => { menu.step(1); return true; }
                Key::Up => { menu.step(-1); return true; }
                Key::Enter => {
                    let act = menu.items.get(menu.active).map(|i| i.action.clone()).unwrap_or(MenuAction::None);
                    self.menu = None;
                    self.run_menu_action(act, tx);
                    return true;
                }
                _ => return false,
            }
        }
        if self.prompt.is_some() {
            if matches!(ev.key, Key::Escape) { self.prompt = None; return true; }
            return false;
        }
        if self.confirm.is_some() {
            if matches!(ev.key, Key::Escape) { self.confirm = None; return true; }
            return false;
        }
        if self.editor.open {
            match &ev.key {
                Key::Escape => { self.ask_close_editor(); return true; }
                Key::Command('z' | 'Z') => {
                    if ev.mods.shift { self.editor.redo(); } else { self.editor.undo(); }
                    return true;
                }
                Key::Command('y' | 'Y') => { self.editor.redo(); return true; }
                Key::Command('s' | 'S') => { self.save_editor(ev.mods.shift, tx); return true; }
                Key::Text(ch) if ch == "r" => { let (nw, nh) = self.viewer_nat_size(); self.editor.turn(1, nw as f64, nh as f64); return true; }
                Key::Text(ch) if ch == "R" => { let (nw, nh) = self.viewer_nat_size(); self.editor.turn(-1, nw as f64, nh as f64); return true; }
                Key::Text(ch) if ch.eq_ignore_ascii_case("h") => { self.editor.mirror(false); return true; }
                Key::Text(ch) if ch.eq_ignore_ascii_case("v") => { self.editor.mirror(true); return true; }
                _ => return false,
            }
        }

        // Ctrl shortcuts via Key::Command
        match ev.key {
            Key::Command('1') if self.home => { self.go_tab("photos"); return true; }
            Key::Command('2') if self.home => { self.go_tab("albums"); return true; }
            Key::Command('3') if self.home => { self.go_tab("favorites"); return true; }
            Key::Command('4') if self.home => { self.go_tab("videos"); return true; }
            Key::Command('f' | 'F') if self.home => { tx.focus("gallery-search", false); return true; }
            Key::Command('z' | 'Z') => { self.undo_trash(); return true; }
            Key::Command('a' | 'A') if self.home && !tx.text_focused() => {
                for it in self.shown_items() {
                    self.picked.insert(it.path);
                }
                return true;
            }
            Key::Command('c' | 'C') if !tx.text_focused() => {
                if self.home && !self.picked.is_empty() {
                    let paths: Vec<String> = self.picked.iter().cloned().collect();
                    let n = paths.len();
                    bridge::copy_uri_list(paths);
                    self.notice(if n > 1 { fill("%1 files copied", &[&n.to_string()]) } else { say("File copied") }, false);
                    return true;
                } else if !self.home && let Some(cur) = self.current_item() && !cur.video {
                    bridge::copy_image_bytes(cur.path.clone());
                    self.notice(say("COPIED TO CLIPBOARD"), false);
                    return true;
                }
            }
            _ => {}
        }

        if self.home {
            if tx.text_focused() {
                if matches!(ev.key, Key::Escape) {
                    tx.blur();
                    self.query.clear();
                    self.query_edit.text.clear();
                    return true;
                }
                return false;
            }
            match &ev.key {
                Key::Escape => {
                    if !self.picked.is_empty() {
                        self.picked.clear();
                    } else if !self.query.is_empty() || self.open_memory.is_some() || !self.open_album_id.is_empty() {
                        self.back_action(tx);
                    }
                    return true;
                }
                Key::Delete => {
                    if !self.picked.is_empty() {
                        let paths: Vec<String> = self.picked.iter().cloned().collect();
                        self.trash_paths(paths);
                        return true;
                    } else if let Some(c) = self.grid_cursor
                        && let Some(it) = self.shown_items().get(c)
                    {
                        self.trash_paths(vec![it.path.clone()]);
                        return true;
                    }
                }
                Key::Text(ch) if ch == "+" || ch == "=" => { self.step_zoom(1, tx); return true; }
                Key::Text(ch) if ch == "-" => { self.step_zoom(-1, tx); return true; }
                Key::Text(ch) if ch.eq_ignore_ascii_case("d") => {
                    let paths: Vec<String> = if !self.picked.is_empty() {
                        self.picked.iter().cloned().collect()
                    } else if let Some(c) = self.grid_cursor
                        && let Some(it) = self.shown_items().get(c)
                    {
                        vec![it.path.clone()]
                    } else {
                        Vec::new()
                    };
                    if !paths.is_empty() {
                        let on = !paths.iter().all(|p| self.prefs.is_fav(p));
                        self.prefs.set_fav(&paths, on);
                        self.prefs.save();
                        return true;
                    }
                }
                Key::Right => {
                    let n = self.shown_items().len();
                    if n > 0 { self.grid_cursor = Some(self.grid_cursor.map_or(0, |c| (c + 1).min(n - 1))); }
                    return true;
                }
                Key::Left => {
                    if self.shown_items().is_empty() { return false; }
                    self.grid_cursor = Some(self.grid_cursor.map_or(0, |c| c.saturating_sub(1)));
                    return true;
                }
                Key::Down => {
                    let n = self.shown_items().len();
                    if n > 0 { self.grid_cursor = Some(self.grid_cursor.map_or(0, |c| (c + 3).min(n - 1))); }
                    return true;
                }
                Key::Up => {
                    if self.shown_items().is_empty() { return false; }
                    self.grid_cursor = Some(self.grid_cursor.map_or(0, |c| c.saturating_sub(3)));
                    return true;
                }
                Key::Text(ch) if ch == " " => {
                    if let Some(c) = self.grid_cursor
                        && let Some(it) = self.shown_items().get(c)
                    {
                        self.toggle_pick_idx(c, &it.path, ev.mods.shift);
                        return true;
                    }
                }
                Key::Home => {
                    self.grid_scroll_y = 0.0;
                    tx.scroll_to("grid-scroll", 0.0, 0.0);
                    return true;
                }
                Key::End => {
                    tx.scroll_to_bottom("grid-scroll");
                    return true;
                }
                Key::PageDown => {
                    self.grid_scroll_y += (self.last_view_h.get() - 140.0).max(120.0);
                    tx.scroll_to("grid-scroll", 0.0, self.grid_scroll_y);
                    return true;
                }
                Key::PageUp => {
                    self.grid_scroll_y = (self.grid_scroll_y - (self.last_view_h.get() - 140.0).max(120.0)).max(0.0);
                    tx.scroll_to("grid-scroll", 0.0, self.grid_scroll_y);
                    return true;
                }
                Key::Enter => {
                    if let Some(c) = self.grid_cursor {
                        self.open_viewer_from_grid(c, tx);
                        return true;
                    }
                }
                _ => {}
            }
            return false;
        }

        // Viewer / slideshow keys
        if self.showing {
            match &ev.key {
                Key::Escape => { self.stop_slideshow(tx); return true; }
                Key::Text(ch) if ch.eq_ignore_ascii_case("q") || ch.eq_ignore_ascii_case("p") => { self.stop_slideshow(tx); return true; }
                Key::Text(ch) if ch == " " => { self.pause_slideshow(tx); return true; }
                Key::Right | Key::PageDown => { self.step_viewer(1, tx); return true; }
                Key::Left | Key::PageUp => { self.step_viewer(-1, tx); return true; }
                Key::Up => { self.speed_slideshow(-1, tx); return true; }
                Key::Down => { self.speed_slideshow(1, tx); return true; }
                Key::Text(ch) if ch.eq_ignore_ascii_case("m") => { self.toggle_video_mute(); return true; }
                _ => return false,
            }
        }

        let is_video = self.current_item().is_some_and(|i| i.video);
        match &ev.key {
            Key::Escape => {
                if self.info_open { self.info_open = false; }
                else if self.fullscreen { self.toggle_fullscreen(tx); }
                else if self.from_home { self.go_home(tx); }
                else { self.remember_current_movie(); tx.quit(); }
                true
            }
            Key::Backspace => {
                if self.from_home { self.go_home(tx); true } else { false }
            }
            Key::Text(ch) if ch.eq_ignore_ascii_case("f") => { self.toggle_fullscreen(tx); true }
            Key::Function(11) => { self.toggle_fullscreen(tx); true }
            Key::Right if is_video => { self.seek_video(self.vid_pos_ms + 10_000); true }
            Key::Left if is_video => { self.seek_video(self.vid_pos_ms - 10_000); true }
            Key::Up if is_video => { self.set_video_volume(self.prefs.volume + 0.05); true }
            Key::Down if is_video => { self.set_video_volume(self.prefs.volume - 0.05); true }
            Key::Right | Key::PageDown => { self.step_viewer(1, tx); true }
            Key::Left | Key::PageUp => { self.step_viewer(-1, tx); true }
            Key::Home => { self.select_viewer_index(0, tx); true }
            Key::End => { self.select_viewer_index(self.viewer_items.len().saturating_sub(1), tx); true }
            Key::Text(ch) if ch == " " && is_video => { self.toggle_video_play(); true }
            Key::Text(ch) if ch.eq_ignore_ascii_case("m") && is_video => { self.toggle_video_mute(); true }
            Key::Text(ch) if ch.eq_ignore_ascii_case("s") && is_video => {
                let opts = self.video_sub_options();
                if opts.len() > 1 {
                    let cur = opts.iter().position(|(id, _)| *id == self.active_sub_id).unwrap_or(0);
                    let next = opts[(cur + 1) % opts.len()].0.clone();
                    self.choose_sub_id(next);
                }
                true
            }
            Key::Text(ch) if ch == "+" || ch == "=" => { let (lw, lh) = (self.last_view_w.get(), self.last_view_h.get()); self.zoom_by(1.25, lw, lh, lw * 0.5, lh * 0.5); true }
            Key::Text(ch) if ch == "-" => { let (lw, lh) = (self.last_view_w.get(), self.last_view_h.get()); self.zoom_by(0.8, lw, lh, lw * 0.5, lh * 0.5); true }
            Key::Text(ch) if ch == "0" => { self.reset_zoom(); true }
            Key::Text(ch) if ch == "1" => { self.zoom_k = Some(1.0); true }
            Key::Text(ch) if ch.eq_ignore_ascii_case("e") => { self.open_editor(); true }
            Key::Text(ch) if ch.eq_ignore_ascii_case("w") => {
                if let Some(cur) = self.current_item() && !self.current_failed() {
                    bridge::set_wallpaper(&cur.path);
                    self.notice(say("WALLPAPER SET"), false);
                }
                true
            }
            Key::Function(2) => { self.open_rename_prompt(tx); true }
            Key::Text(ch) if ch == "r" => { self.request_rotate("r"); true }
            Key::Text(ch) if ch == "R" => { self.request_rotate("l"); true }
            Key::Text(ch) if ch.eq_ignore_ascii_case("h") => { self.request_rotate("h"); true }
            Key::Text(ch) if ch.eq_ignore_ascii_case("v") => { self.request_rotate("v"); true }
            Key::Text(ch) if ch.eq_ignore_ascii_case("p") => { self.start_slideshow(tx); true }
            Key::Text(ch) if ch.eq_ignore_ascii_case("i") => { self.toggle_info(); true }
            Key::Text(ch) if ch.eq_ignore_ascii_case("o") => { self.cycle_order(); true }
            Key::Text(ch) if ch == "d" => { self.toggle_fav_current(); true }
            Key::Text(ch) if ch == "D" => { self.toggle_only_favs(tx); true }
            Key::Delete => {
                if let Some(cur) = self.current_item().map(|i| i.path.clone()) {
                    if let Some(v) = self.video.as_ref() { v.stop(); }
                    self.trash_paths(vec![cur]);
                }
                true
            }
            _ => false,
        }
    }
}

fn view(s: &App, cx: &mut Cx<App>) -> El {
    let (w, h) = cx.window_size();
    s.last_view_w.set(w);
    s.last_view_h.set(h);
    let max = cx.is_maximized();
    let narrow = w < 640.0;
    let rim = if w < 620.0 { 10.0 } else { RIM };

    let mut root = window::ground(&s.kit);

    if s.editor.open {
        root = root.child(editor::render_editor(s, w, h));
    } else if !s.home {
        root = root.child(viewer::render_viewer(s, w, h));
    } else {
        let shown = s.shown_items();
        let grid_up = !s.query.is_empty() || s.open_memory.is_some() || !s.open_album_id.is_empty() || s.tab != "albums";
        if grid_up {
            if shown.is_empty() {
                root = root.child(render_empty(s, w, h));
            } else {
                let memories = if s.tab == "photos" && s.query.is_empty() && s.open_memory.is_none() && s.open_album_id.is_empty() {
                    build_memories(&s.lib_items)
                } else {
                    Vec::new()
                };
                let by = grid::zoom_by_kind(s.prefs.zoom);
                let sections = build_sections(&shown, by);
                let room = (w - 2.0 * rim).max(100.0);
                let layout = grid::compute_layout(&shown, &sections, room, s.prefs.zoom);
                let bottom_inset = if !s.picked.is_empty() || narrow { 60.0 + 2.0 * RIM } else { RIM };
                root = root.child(grid::render_grid(s, &shown, &sections, &memories, &layout, w, h, bottom_inset));
            }
        } else {
            let bottom_inset = if narrow { 60.0 + 2.0 * RIM } else { RIM };
            root = root.child(albums::render_albums(s, w, h, bottom_inset));
        }

        // Narrow bottom section bar (only when no multi-selection active)
        if narrow && h >= 420.0 && s.picked.is_empty() {
            root = root.child(
                row()
                    .pin(Some(rim), None, Some(rim), Some(rim))
                    .justify_center()
                    .child(
                        glass(&s.theme, 22.0, 0.92)
                            .h(48.0)
                            .px(6.0)
                            .center_y()
                            .shadow(3.0, 16.0, rune::Color::BLACK.alpha(0.14))
                            .child(section_buttons(s, true, w < 440.0)),
                    ),
            );
        }

        // Floating multi-select ActionBar
        if grid_up && !s.picked.is_empty() {
            root = root.child(render_selection_bar(s, w, h, narrow));
        }
    }

    // Top bar (hidden only in fullscreen during slideshow)
    if !s.fullscreen || (!s.showing && s.vid_controls_awake) {
        root = root.child(render_topbar(s, w, max, narrow, rim));
    }

    if let Some(m) = dialogs::render_menu(s, w, h) {
        root = root.child(m);
    }
    if let Some(p) = dialogs::render_prompt(s, w) {
        root = root.child(p);
    }
    if let Some(c) = dialogs::render_confirm(s, w) {
        root = root.child(c);
    }
    if let Some(toast) = window::toast(&s.kit, RIM) {
        let lift = if !s.home && !s.editor.open && s.viewer_items.len() > 1 && h >= 420.0 && !s.fullscreen {
            60.0 + RIM
        } else {
            0.0
        };
        if lift > 0.0 {
            root = root.child(
                el().pin(Some(0.0), Some(0.0), Some(0.0), Some(lift))
                    .child(toast),
            );
        } else {
            root = root.child(toast);
        }
    }
    window::edges(root)
}

fn render_topbar(s: &App, w: f32, max: bool, narrow: bool, rim: f32) -> El {
    let t = &s.theme;
    let show_back = if s.editor.open {
        false
    } else if !s.home {
        s.from_home
    } else {
        !s.query.is_empty() || s.open_memory.is_some() || !s.open_album_id.is_empty()
    };
    let title = if s.editor.open {
        say("Edit")
    } else if !s.home {
        s.current_item().map(|i| day_name(i.taken)).unwrap_or_else(|| say("Gallery"))
    } else if !s.query.is_empty() {
        say("Search")
    } else if let Some(m) = &s.open_memory {
        m.title.clone()
    } else if let Some(a) = s.open_album_view() {
        a.name
    } else {
        say("Gallery")
    };
    let detail = if s.editor.open {
        file_name(&s.editor.path)
    } else if !s.home {
        s.current_item()
            .map(|cur| {
                let hm = time_hm(cur.taken);
                if s.viewer_items.len() > 1 {
                    fill("%1  ·  %2 of %3", &[&hm, &(s.viewer_index + 1).to_string(), &s.viewer_items.len().to_string()])
                } else {
                    hm
                }
            })
            .unwrap_or_default()
    } else if !s.query.is_empty() || s.open_memory.is_some() || !s.open_album_id.is_empty() || s.tab != "albums" {
        let n = s.shown_items().len();
        if n > 0 { plural_items(n) } else { String::new() }
    } else {
        String::new()
    };

    let mut bar = row()
        .key("top")
        .absolute(rim, 0.0)
        .w((w - 2.0 * rim).max(160.0))
        .h(grid::TOP_UNDER)
        .gap(6.0)
        .center_y()
        .window_drag();

    if show_back {
        bar = bar.child(Button::sign("back", say("Back")).size(36.0).go(s, "top-back", |s, tx| s.back_action(tx)));
    } else {
        bar = bar.child(el().pl(4.0).child(icon("photos", 21.0, t.accent_text)));
    }

    if w >= 480.0 || !s.home {
        let mut tcol = col().min_w(0.0).shrink().pr(6.0);
        tcol = tcol.child(text(title).font(title_font(&s.kit, 17.0)).color(t.text).truncate());
        if !detail.is_empty() && w >= 540.0 {
            tcol = tcol.child(quiet(t, detail).truncate());
        }
        bar = bar.child(tcol);
    }

    if s.home && !narrow {
        bar = bar.child(
            glass(t, 22.0, 0.88)
                .h(44.0)
                .px(4.0)
                .center_y()
                .child(section_buttons(s, w < 1060.0, w < 860.0)),
        );
    }

    bar = bar.child(el().grow(1.0));

    // Fixed-column tool slots
    if s.editor.open {
        let undo_ok = !s.editor.past.is_empty();
        let redo_ok = !s.editor.next.is_empty();
        let mut undo_btn = Button::sign("undo", say("Undo  ·  Ctrl+Z")).size(36.0).go(s, "ed-undo", |s, _| s.editor.undo());
        let mut redo_btn = Button::sign("redo", say("Redo  ·  Ctrl+Y")).size(36.0).go(s, "ed-redo", |s, _| s.editor.redo());
        if !undo_ok { undo_btn = undo_btn.opacity(0.35); }
        if !redo_ok { redo_btn = redo_btn.opacity(0.35); }
        bar = bar
            .child(undo_btn)
            .child(redo_btn)
            .child(Button::word(say("Cancel")).size(34.0).go(s, "ed-cancel", |s, _| s.ask_close_editor()));
    } else if !s.home {
        let is_fav = s.current_item().is_some_and(|i| s.prefs.is_fav(&i.path));
        let can_edit = s.current_item().is_some_and(|i| !i.video) && !s.current_failed();
        let fav_btn = Button::sign(if is_fav { "heartFill" } else { "heart" }, say("Favorite  ·  D"))
            .size(36.0)
            .on(is_fav)
            .go(s, "vw-fav", |s, _| s.toggle_fav_current());
        let mut edit_btn = Button::sign("sliders", say("Edit  ·  E"))
            .size(36.0)
            .go(s, "vw-edit", |s, _| s.open_editor());
        if !can_edit {
            edit_btn = edit_btn.opacity(0.35);
        }
        let info_btn = Button::sign("info", say("Info  ·  I"))
            .size(36.0)
            .on(s.info_open)
            .go(s, "vw-info", |s, _| s.toggle_info());
        let more_btn = Button::sign("more", say("More"))
            .size(36.0)
            .go(s, "vw-more", move |s, _| s.open_viewer_menu(w - 270.0, grid::TOP_UNDER - 4.0));
        bar = bar.child(fav_btn).child(edit_btn).child(info_btn).child(more_btn);
    } else {
        let sw = if w < 480.0 {
            (w - 2.0 * rim - 165.0).clamp(110.0, 220.0)
        } else {
            (w * 0.28).clamp(140.0, 220.0)
        };
        let search_box = row().key("gallery-search-box").w(sw).shrink_by(0.0).child(boxed(
            t,
            "search",
            nakar_kit::parts::input(t, "gallery-search", &s.query_edit, &say("Search \"January\", \"beach\"…"), false)
                .on_edit(edit_access(|s: &mut App| {
                    s.schedule_query_read();
                    &mut s.query_edit
                }))
                .on_submit(|_: &mut App, tx: &mut Tx| tx.blur()),
        ));
        bar = bar.child(search_box);
        if w >= 460.0 {
            bar = bar.child(
                Button::sign("grid", say("Size  ·  + and −"))
                    .size(36.0)
                    .go(s, "top-size", move |s, _| s.open_size_menu(w - 240.0, grid::TOP_UNDER - 4.0)),
            );
        }
    }

    bar.child(window::buttons(s, w < 340.0, max, |s, tx| {
        s.remember_current_movie();
        tx.quit();
    }))
}

fn section_buttons(s: &App, compact: bool, mini: bool) -> El {
    let t = &s.theme;
    let items: [(&'static str, &'static str, &'static str); 4] = [
        ("photos", "photos", "Photos"),
        ("albums", "albums", "Albums"),
        ("favorites", "heart", "Favorites"),
        ("videos", "video", "Videos"),
    ];
    let mut r = row().gap(2.0).center_y();
    for (id, ic, lbl) in items {
        let on = s.query.is_empty() && s.open_memory.is_none() && s.tab == id;
        let word = say(lbl);
        let mut btn = row()
            .key(format!("tab-{id}"))
            .role("tab")
            .label(word.clone())
            .h(34.0)
            .px(if mini { 9.0 } else if compact { 10.0 } else { 13.0 })
            .gap(6.0)
            .center_y()
            .radius(17.0)
            .fill(if on { t.accent } else { t.ink(0.0) })
            .hover(if on { t.accent } else { t.ink(0.08) })
            .cursor(Cursor::Pointer)
            .on_press(move |s: &mut App| s.go_tab(id))
            .child(icon(ic, 15.0, if on { t.on_accent } else { t.text }));
        if !mini {
            btn = btn.child(
                text(word)
                    .font(font(if compact { 12.0 } else { 13.0 }, 620.0))
                    .color(if on { t.on_accent } else { t.text }),
            );
        }
        r = r.child(btn);
    }
    r
}

fn render_selection_bar(s: &App, w: f32, h: f32, narrow: bool) -> El {
    let t = &s.theme;
    let paths: Vec<String> = s.picked.iter().cloned().collect();
    let all_fav = paths.iter().all(|p| s.prefs.is_fav(p));
    let own_alb = s.open_album_view().filter(|a| a.own);

    let (p_fav, p_alb, p_copy, p_trash) = (paths.clone(), paths.clone(), paths.clone(), paths.clone());
    let lbl = |w: &'static str| if narrow { String::new() } else { say(w) };
    let mut fav_b = Button::word(lbl("Favorite")).size(34.0);
    fav_b.sign = if all_fav { "heartFill" } else { "heart" };
    let mut alb_b = Button::word(lbl("Album")).size(34.0);
    alb_b.sign = "albums";
    let mut copy_b = Button::word(lbl("Copy")).size(34.0);
    copy_b.sign = "copy";
    let mut trash_b = Button::word(lbl("Trash")).size(34.0).danger();
    trash_b.sign = "trash";

    let mut bar = glass(t, 24.0, 0.94)
        .key("selection-bar")
        .h(50.0)
        .px(10.0)
        .shadow(4.0, 22.0, rune::Color::BLACK.alpha(0.18))
        .child(
            row()
                .h(50.0)
                .gap(6.0)
                .center_y()
                .child(Button::sign("close", say("Clear selection  ·  Esc")).size(32.0).go(s, "sel-clear", |s, _| s.picked.clear()))
                .child(text(plural_selected(paths.len())).font(font(13.0, 640.0)).color(t.text).px(6.0))
                .child(fav_b.go(s, "sel-fav", move |s, _| {
                    s.prefs.set_fav(&p_fav, !all_fav);
                    s.prefs.save();
                }))
                .child(alb_b.go(s, "sel-album", move |s, _| {
                    s.open_album_pick_menu((w - 220.0) * 0.5, h - 220.0, p_alb.clone());
                }))
                .child(copy_b.go(s, "sel-copy", move |s, _| {
                    let n = p_copy.len();
                    bridge::copy_uri_list(p_copy.clone());
                    s.notice(if n > 1 { fill("%1 files copied", &[&n.to_string()]) } else { say("File copied") }, false);
                }))
                .child({
                    let can_rm = own_alb.is_some();
                    let rm_name = own_alb.map(|a| a.name).unwrap_or_default();
                    let p_rm = paths.clone();
                    let mut rm_b = Button::word(lbl("Remove")).size(34.0);
                    rm_b.sign = "minus";
                    let el_b = rm_b.go(s, "sel-rm-alb", move |s, _| {
                        if !can_rm { return; }
                        let drop_set: HashSet<&str> = p_rm.iter().map(String::as_str).collect();
                        for al in &mut s.prefs.albums {
                            if al.name == rm_name {
                                al.items.retain(|p| !drop_set.contains(p.as_str()));
                            }
                        }
                        s.prefs.save();
                        s.picked.clear();
                    });
                    if can_rm { el_b } else { el_b.opacity(0.35) }
                })
                .child(trash_b.go(s, "sel-trash", move |s, _| s.trash_paths(p_trash.clone()))),
        );
    let _ = &mut bar;
    row().pin(Some(RIM), None, Some(RIM), Some(RIM)).justify_center().child(bar)
}

fn render_empty(s: &App, w: f32, h: f32) -> El {
    let t = &s.theme;
    let (ic, title, body) = if !s.lib_ready && s.lib_items.is_empty() {
        ("photos", say("Scanning your photos…"), String::new())
    } else if !s.query.is_empty() {
        ("search", fill("Nothing matches \"%1\"", &[&s.query]), say("Try a month, year, folder or camera."))
    } else if s.open_album_view().is_some() {
        ("albums", say("This album is empty"), say("Select photos in your library and add them from the bar below."))
    } else if s.tab == "favorites" {
        ("heart", say("No favorites yet"), say("Click the heart on a photo, or press D, and it'll appear here."))
    } else if s.tab == "videos" {
        ("video", say("No videos"), say("Anything you save in Pictures, Videos, Downloads, Documents or Desktop appears here automatically."))
    } else {
        ("photos", say("No photos yet"), say("Anything you save in Pictures, Videos, Downloads, Documents or Desktop appears here automatically."))
    };

    col()
        .absolute(0.0, grid::TOP_UNDER)
        .size(w, (h - grid::TOP_UNDER).max(120.0))
        .center()
        .px(32.0)
        .gap(10.0)
        .child(icon(ic, 40.0, t.muted))
        .child(text(title).font(title_font(&s.kit, 19.0)).color(t.text))
        .children((!body.is_empty()).then(|| {
            text(body).font(font(13.5, 480.0)).color(t.muted).max_w(420.0).wrap()
        }))
}

fn keys(s: &mut App, ev: &KeyEvent, tx: &mut Tx) -> bool {
    s.handle_key(ev, tx)
}

fn leave(s: &mut App, _tx: &mut Tx) -> CloseResponse {
    s.remember_current_movie();
    CloseResponse::Close
}

pub fn main() {
    let spec = AppSpec {
        on_key: Some(keys),
        ..AppSpec::new(say("Gallery"), (1240.0, 780.0), App::default_empty, view)
    };
    window::run("org.nakar.gallery", spec, App::new, leave);
}

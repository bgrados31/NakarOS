//! Player (`nakar app player [FILE|SECTION]`): Rune UI over `nakar audio play`,
//! `nakar library music --watch`, `nakar library list*`, `nakar audio labels`,
//! `nakar audio lyrics`, `nakar audio artwork`, `nakar audio mpris`, and `nakar trash`.
//! Shuffle, order mending, queue move permutation, speed stepping, sleep fade/minutes,
//! long-track resume threshold, duration summary, and accent-folded search live in Blood (`blood/nakar/player.blood`).
#![deny(unsafe_code)]

mod audio;
mod dialogs;
mod model;
mod now_playing;
mod pages;
mod widgets;

use audio::{LibraryWatcher, MprisBridge, PlayEngine};
use dialogs::{ConfirmDialog, MenuItem, MenuKind, MenuPopup, PromptDialog, PromptMode, TagEditorDialog};
use model::{
    LastSession, Library, LyricsData, Prefs, RecentEntry, Song, TagInfo, Thing, ThingKind, UserList,
    added_to_list_msg, artwork_cache_path, file_dir, file_name, is_audio_file, now_ms, plural_selected,
    sort_options,
};
use nakar_kit::{
    Kit, blood,
    parts::{Button, RIM, boxed, font, glass, icon, input, quiet, title_font},
    window,
    words::{fill, fold, say, said},
};
use rune::{
    AppSpec, CloseResponse, Cx, El, FileDialogOptions, Key, KeyEvent, Pixels, TextEdit, Tx,
    col, edit_access, el, row, text,
};
use serde_json::{Value, json};
use std::{
    collections::{HashMap, HashSet},
    env, fs,
    ops::{Deref, DerefMut},
    time::Duration,
};

pub struct App {
    kit: Kit<App>,
    play_eng: Option<PlayEngine>,
    watcher: Option<LibraryWatcher>,
    mpris: Option<MprisBridge>,

    pub prefs: Prefs,
    pub lib: Library,
    pub home: bool,
    pub from_home: bool,
    pub tab: &'static str,
    pub open_id: String,
    pub trail: Vec<String>,

    pub query_edit: TextEdit,
    pub query: String,
    query_gen: u64,
    pub search_songs: Vec<Song>,
    pub search_things: Vec<Thing>,

    pub selected: HashSet<String>,
    anchor_pick: Option<String>,

    // Folder & queue playback
    pub dir: String,
    want: String,
    extra: String,
    pub pool: Option<Vec<Song>>,
    pub items: Vec<Song>,
    pub index: Option<usize>,
    pub order: Vec<String>,
    pub list_id: String,
    pub list_name: String,

    pub loaded: String,
    pub playing: bool,
    pub pos_ms: i64,
    pub dur_ms: i64,
    pub seekable: bool,
    pub muted: bool,
    pub repeat: u8, // 0 = off, 1 = list, 2 = song
    pub failed: String,
    skips: i32,
    heard: String,
    swap_path: String,
    swap_gen: u64,
    resume_at: Option<i64>,
    resume_play: bool,

    pub tag_title: String,
    pub tag_artist: String,
    pub tag_album: String,

    pub active_cover: String,
    cover_gen: u64,
    pub ambient_pixels: Option<Pixels>,
    ambient_key: String,

    // Sleep timer
    pub sleep_at: i64,
    pub sleep_after: bool,
    pub sleep_now: i64,
    sleep_gen: u64,

    // Now Playing panel & lyrics
    pub now_panel: &'static str,
    pub lyrics: LyricsData,
    lyrics_path: String,
    lyrics_gen: u64,

    // Overlays
    pub menu: Option<MenuPopup>,
    pub prompt: Option<PromptDialog>,
    pub confirm: Option<ConfirmDialog>,
    pub tag_editor: Option<TagEditorDialog>,
    tag_gen: u64,

    // Timers & caches
    held_sliders: HashMap<&'static str, f32>,
    binned: Vec<Vec<String>>,
    save_gen: u64,
    periodic_active: bool,
    mpris_gen: u64,
    last_mpris_pos: i64,
    rand_seq: u64,
    pending_startup_file: Option<String>,
    restored: bool,
}

impl Deref for App {
    type Target = Kit<App>;
    fn deref(&self) -> &Self::Target { &self.kit }
}
impl DerefMut for App {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.kit }
}

impl App {
    fn default_empty() -> Self {
        Self {
            kit: Kit::default(),
            play_eng: None,
            watcher: None,
            mpris: None,
            prefs: Prefs::default(),
            lib: Library::default(),
            home: true,
            from_home: false,
            tab: "listen", // untranslated
            open_id: String::new(),
            trail: Vec::new(),
            query_edit: TextEdit::new(""),
            query: String::new(),
            query_gen: 0,
            search_songs: Vec::new(),
            search_things: Vec::new(),
            selected: HashSet::new(),
            anchor_pick: None,
            dir: String::new(),
            want: String::new(),
            extra: String::new(),
            pool: None,
            items: Vec::new(),
            index: None,
            order: Vec::new(),
            list_id: String::new(),
            list_name: String::new(),
            loaded: String::new(),
            playing: false,
            pos_ms: 0,
            dur_ms: 0,
            seekable: false,
            muted: false,
            repeat: 0,
            failed: String::new(),
            skips: -1,
            heard: String::new(),
            swap_path: String::new(),
            swap_gen: 0,
            resume_at: None,
            resume_play: false,
            tag_title: String::new(),
            tag_artist: String::new(),
            tag_album: String::new(),
            active_cover: String::new(),
            cover_gen: 0,
            ambient_pixels: None,
            ambient_key: String::new(),
            sleep_at: 0,
            sleep_after: false,
            sleep_now: 0,
            sleep_gen: 0,
            now_panel: "queue", // untranslated
            lyrics: LyricsData::default(),
            lyrics_path: String::new(),
            lyrics_gen: 0,
            menu: None,
            prompt: None,
            confirm: None,
            tag_editor: None,
            tag_gen: 0,
            held_sliders: HashMap::new(),
            binned: Vec::new(),
            save_gen: 0,
            periodic_active: false,
            mpris_gen: 0,
            last_mpris_pos: 0,
            rand_seq: now_ms() as u64 ^ 0x9E37_79B9_7F4A_7C15,
            pending_startup_file: None,
            restored: false,
        }
    }

    fn new(handle: rune::AppHandle<App>) -> Self {
        let mut s = Self::default_empty();
        s.prefs = Prefs::load();
        s.handle = Some(handle.clone());
        s.refresh_ambient();
        s.play_eng = PlayEngine::start(handle.clone()).ok();
        if let Some(eng) = &s.play_eng {
            eng.volume(s.effective_volume(), s.muted);
            eng.rate(s.prefs.speed);
        }
        s.watcher = LibraryWatcher::start(handle.clone()).ok();
        audio::load_lists(handle);

        let arg = env::args().nth(1).filter(|a| !a.is_empty());
        let env_file = env::var("NAKAR_FILE").ok().filter(|v| !v.is_empty());
        if let Some(target) = env_file.or(arg) {
            match target.as_str() {
                "listen" | "songs" | "albums" | "artists" | "lists" => {
                    s.tab = match target.as_str() {
                        "songs" => "songs",     // untranslated
                        "albums" => "albums",   // untranslated
                        "artists" => "artists", // untranslated
                        "lists" => "lists",     // untranslated
                        _ => "listen",          // untranslated
                    };
                }
                "playing" => {
                    s.home = false;
                }
                "lyrics" => {
                    s.home = false;
                    s.now_panel = "lyrics"; // untranslated
                }
                path => {
                    s.pending_startup_file = Some(path.to_owned());
                }
            }
        }
        if let Some(p) = s.pending_startup_file.take() {
            s.open_file(&p);
            s.from_home = false;
        }
        s
    }

    fn next_seed(&mut self) -> u64 {
        self.rand_seq = self.rand_seq.wrapping_add(0x9E37_79B9_7F4A_7C15);
        self.rand_seq ^ (now_ms() as u64)
    }

    pub fn held(&self, key: &'static str) -> Option<f32> {
        self.held_sliders.get(key).copied()
    }
    pub fn hold(&mut self, key: &'static str, v: f32) {
        self.held_sliders.insert(key, v);
    }
    pub fn let_go(&mut self, key: &'static str) -> Option<f32> {
        self.held_sliders.remove(key)
    }

    pub fn say_msg(&mut self, msg: String, bad: bool) {
        self.kit.notice(msg, bad);
    }

    pub fn cur_song(&self) -> Option<&Song> {
        self.index.and_then(|i| self.items.get(i))
    }

    pub fn cur_path(&self) -> String {
        self.cur_song().map(|s| s.path.clone()).unwrap_or_default()
    }

    pub fn is_failed_cur(&self) -> bool {
        let p = self.cur_path();
        !self.failed.is_empty() && self.failed == p
    }

    pub fn shown_title(&self) -> String {
        if !self.tag_title.trim().is_empty() {
            return self.tag_title.trim().to_owned();
        }
        self.cur_song().map(Song::display_title).unwrap_or_default()
    }

    pub fn is_fav(&self, path: &str) -> bool {
        self.prefs.favs.iter().any(|p| p == path)
    }

    fn effective_volume(&self) -> f64 {
        let dim = blood::player_sleep_dim(self.sleep_at, now_ms());
        (self.prefs.volume * dim).clamp(0.0, 1.0)
    }

    pub fn sleep_text(&self) -> String {
        if self.sleep_after {
            say("After this song")
        } else if self.sleep_at > 0 {
            let mins = blood::player_sleep_mins(self.sleep_at, self.sleep_now);
            fill("%1 min", &[&mins.to_string()])
        } else {
            String::new()
        }
    }

    pub fn sleeping(&self) -> bool {
        self.sleep_at > 0 || self.sleep_after
    }

    pub fn current_thing(&self) -> Option<Thing> {
        if self.open_id.is_empty() {
            None
        } else {
            self.lib.find(&self.open_id).cloned()
        }
    }

    fn schedule_save(&mut self) {
        self.save_gen = self.save_gen.wrapping_add(1);
        let seq = self.save_gen;
        if let Some(h) = self.handle.clone() {
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(500));
                h.update(move |s: &mut App, _| {
                    if s.save_gen == seq {
                        s.prefs.save();
                    }
                });
            });
        }
    }

    fn schedule_mpris(&mut self) {
        if audio::mpris_disabled() {
            return;
        }
        self.mpris_gen = self.mpris_gen.wrapping_add(1);
        let seq = self.mpris_gen;
        if let Some(h) = self.handle.clone() {
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(80));
                h.update(move |s: &mut App, _| {
                    if s.mpris_gen != seq { return; }
                    if s.cur_song().is_none() && s.mpris.is_none() { return; }
                    if s.mpris.is_none() {
                        if let Some(hh) = s.handle.clone() {
                            s.mpris = MprisBridge::start(hh).ok();
                        }
                    }
                    s.send_mpris_patch();
                });
            });
        }
    }

    fn send_mpris_patch(&self) {
        let Some(m) = &self.mpris else { return };
        let st = if self.playing {
            "playing" // untranslated
        } else if self.cur_song().is_some() {
            "paused" // untranslated
        } else {
            "stopped" // untranslated
        };
        let loop_s = match self.repeat {
            1 => "list",  // untranslated
            2 => "track", // untranslated
            _ => "none",  // untranslated
        };
        let artist = if !self.tag_artist.is_empty() {
            self.tag_artist.clone()
        } else {
            self.cur_song().map(|c| c.artist.clone()).unwrap_or_default()
        };
        m.send(json!({
            "state": st,
            "title": self.shown_title(),
            "artist": artist,
            "album": self.tag_album,
            "cover": self.active_cover,
            "path": self.cur_path(),
            "dur": self.dur_ms,
            "pos": self.pos_ms,
            "rate": self.prefs.speed,
            "volume": self.prefs.volume,
            "shuffle": self.prefs.shuffle,
            "loop": loop_s,
            "next": self.items.len() > 1,
            "prev": self.items.len() > 1,
        }));
    }

    fn start_periodic_save(&mut self) {
        if self.periodic_active {
            return;
        }
        self.periodic_active = true;
        if let Some(h) = self.handle.clone() {
            std::thread::spawn(move || loop {
                std::thread::sleep(Duration::from_secs(10));
                let alive = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
                let alive_c = alive.clone();
                h.update(move |s: &mut App, _| {
                    if s.playing {
                        s.note_place();
                        s.note_last();
                        alive_c.store(true, std::sync::atomic::Ordering::SeqCst);
                    } else {
                        s.periodic_active = false;
                    }
                });
                std::thread::sleep(Duration::from_millis(50));
                if !alive.load(std::sync::atomic::Ordering::SeqCst) {
                    break;
                }
            });
        }
    }

    fn refresh_ambient(&mut self) {
        let seed = if !self.tag_album.is_empty() {
            self.tag_album.clone()
        } else if !self.shown_title().is_empty() {
            self.shown_title()
        } else {
            "Nakar".to_owned() // untranslated
        };
        let key = format!("{seed}|{}", if self.theme.dark { 1 } else { 0 });
        if key != self.ambient_key {
            self.ambient_key = key;
            self.ambient_pixels = Some(widgets::make_ambient_pixels(&seed, &self.theme));
        }
    }

    // ── Library & lists ──

    pub fn on_library_scan(&mut self, items: Vec<Song>, is_final: bool) {
        self.lib.set_items(items, is_final, &self.prefs);
        if is_final && !self.restored {
            self.restored = true;
            self.restore_last();
        }
        if !self.open_id.is_empty() && self.lib.find(&self.open_id).is_none() && self.lib.ready {
            self.go_back();
        }
        if !self.query.is_empty() {
            self.run_search();
        }
        if self.cur_song().is_some() && self.active_cover.is_empty() {
            let p = self.cur_path();
            if let Some(song) = self.lib.song(&p) && !song.cover.is_empty() {
                self.active_cover = song.cover.clone();
            }
        }
    }

    pub fn on_lists_loaded(&mut self, lists: Vec<UserList>) {
        self.lib.own = lists;
        self.lib.rebuild(&self.prefs, now_ms());
        if !self.open_id.is_empty() && self.lib.find(&self.open_id).is_none() && self.lib.ready {
            self.go_back();
        }
        if !self.query.is_empty() {
            self.run_search();
        }
    }

    pub fn refresh_lists(&self) {
        if let Some(h) = self.handle.clone() {
            audio::load_lists(h);
        }
    }

    pub fn set_list_paths(&mut self, name: String, paths: Vec<String>) {
        for l in &mut self.lib.own {
            if l.name == name {
                l.items = paths.clone();
                l.count = paths.len();
            }
        }
        self.lib.rebuild(&self.prefs, now_ms());
        if let Some(h) = self.handle.clone() {
            audio::save_list(h, name, paths, None);
        }
    }

    fn create_list(&mut self, base_name: String, paths: Vec<String>) {
        let mut name = base_name.trim().to_owned();
        if name.is_empty() { return; }
        let mut i = 2usize;
        let orig = name.clone();
        while self.lib.own.iter().any(|l| fold(&l.name) == fold(&name)) {
            name = format!("{orig} {i}");
            i += 1;
        }
        let msg = if !paths.is_empty() {
            fill("Saved to \"%1\"", &[&name])
        } else {
            say("Playlist created")
        };
        if let Some(h) = self.handle.clone() {
            audio::save_list(h, name, paths, Some(msg));
        }
    }

    fn add_to_list(&mut self, name: String, paths: Vec<String>) {
        let Some(existing) = self.lib.own.iter().find(|l| l.name == name) else { return };
        let mut merged = existing.items.clone();
        let mut added = 0usize;
        for p in paths {
            if !merged.contains(&p) {
                merged.push(p);
                added += 1;
            }
        }
        if added == 0 {
            self.say_msg(fill("Already in \"%1\"", &[&name]), false);
            return;
        }
        let msg = added_to_list_msg(added, &name);
        if let Some(h) = self.handle.clone() {
            audio::save_list(h, name, merged, Some(msg));
        }
    }

    // ── Folder opening & queue management ──

    pub fn open_file(&mut self, path: &str) {
        if path.is_empty() { return; }
        self.from_home = self.from_home || self.home;
        self.home = false;
        self.skips = -1;
        self.pool = None;
        self.list_id.clear();
        self.list_name.clear();
        self.want = path.to_owned();
        self.dir = file_dir(path);
        self.sync_folder();
    }

    fn sync_folder(&mut self) {
        if self.pool.is_some() || self.dir.is_empty() {
            return;
        }
        let mut out: Vec<Song> = Vec::new();
        if let Ok(entries) = fs::read_dir(&self.dir) {
            for e in entries.flatten() {
                let p = e.path();
                if !p.is_file() { continue; }
                let s = p.to_string_lossy().into_owned();
                if file_name(&s).starts_with('.') { continue; }
                if !is_audio_file(&s) { continue; }
                let song = self.lib.song(&s).cloned().unwrap_or_else(|| Song::from_path(s));
                out.push(song);
            }
        }
        out.sort_by(|a, b| fold(&a.name).cmp(&fold(&b.name)));

        let keep = if !self.want.is_empty() { self.want.clone() } else { self.cur_path() };
        if !self.swap_path.is_empty() && keep == self.swap_path && !out.iter().any(|it| it.path == keep) {
            return;
        }
        let asked = !self.want.is_empty();
        self.want.clear();
        if asked {
            self.extra = keep.clone();
        }
        if !self.extra.is_empty() && (file_dir(&self.extra) != self.dir || out.iter().any(|it| it.path == self.extra)) {
            self.extra.clear();
        }
        if !self.extra.is_empty() {
            let ex = self.lib.song(&self.extra).cloned().unwrap_or_else(|| Song::from_path(self.extra.clone()));
            out.insert(0, ex);
        }
        let was = self.index.unwrap_or(0);
        let idx = out.iter().position(|it| it.path == keep);
        self.items = out;
        self.index = if let Some(i) = idx {
            Some(i)
        } else if !self.items.is_empty() {
            Some(was.min(self.items.len() - 1))
        } else {
            None
        };
        if self.prefs.shuffle {
            if asked { self.reshuffle(); } else { self.mend_order(); }
        }
        self.load_current(false);
        if asked {
            self.restart_current();
        }
    }

    pub fn play_thing(&mut self, thing: &Thing, mixed: Option<bool>) {
        if thing.items.is_empty() { return; }
        self.play_list(thing.items.clone(), None, &thing.id, &thing.title, mixed);
    }

    pub fn play_from(&mut self, songs: Vec<Song>, i: usize, id: &str, name: &str) {
        if songs.get(i).is_some_and(|s| s.path == self.cur_path()) && self.list_id == id {
            self.toggle_play();
        } else {
            self.play_list(songs, Some(i), id, name, None);
        }
    }

    pub fn mix_all(&mut self) {
        if self.lib.items.is_empty() { return; }
        self.play_list(self.lib.items.clone(), None, "all", &say("All your music"), Some(true)); // untranslated
    }

    pub fn play_list(&mut self, list: Vec<Song>, index: Option<usize>, id: &str, name: &str, mixed: Option<bool>) {
        if list.is_empty() { return; }
        if let Some(m) = mixed && m != self.prefs.shuffle {
            self.prefs.shuffle = m;
            self.schedule_save();
        }
        let at = if let Some(i) = index {
            i.min(list.len() - 1)
        } else if self.prefs.shuffle {
            let seed = self.next_seed();
            blood::player_shuffle_indices(list.len(), None, seed).first().copied().unwrap_or(0)
        } else {
            0
        };
        let keep_path = list[at].path.clone();
        self.list_id = id.to_owned();
        self.list_name = name.to_owned();
        self.want.clear();
        self.extra.clear();
        self.skips = -1;
        self.set_pool(list, Some(&keep_path));
        if self.prefs.shuffle {
            self.reshuffle();
        }
        self.restart_current();
    }

    fn set_pool(&mut self, list: Vec<Song>, keep: Option<&str>) {
        let target = keep.map(str::to_owned).unwrap_or_else(|| self.cur_path());
        let found = list.iter().position(|it| it.path == target);
        let prev = self.index.unwrap_or(0);
        self.pool = Some(list.clone());
        self.items = list;
        self.index = if let Some(i) = found {
            Some(i)
        } else if !self.items.is_empty() {
            Some(prev.min(self.items.len() - 1))
        } else {
            None
        };
        if self.prefs.shuffle {
            self.mend_order();
        }
        self.load_current(false);
    }

    pub fn up_next(&self) -> Vec<Song> {
        let Some(cur_idx) = self.index else { return Vec::new() };
        let Some(cur) = self.items.get(cur_idx) else { return Vec::new() };
        if !self.prefs.shuffle {
            return self.items[cur_idx + 1..].to_vec();
        }
        let by: HashMap<&str, &Song> = self.items.iter().map(|it| (it.path.as_str(), it)).collect();
        let pos = self.order.iter().position(|p| p == &cur.path).unwrap_or(0);
        self.order[pos.saturating_add(1).min(self.order.len())..]
            .iter()
            .filter_map(|p| by.get(p.as_str()).copied().cloned())
            .collect()
    }

    fn set_next(&mut self, next_list: Vec<Song>) {
        let Some(cur) = self.cur_song().cloned() else { return };
        let cur_p = cur.path.clone();
        let later: HashSet<String> = next_list.iter().map(|it| it.path.clone()).collect();
        let keep_paths: Vec<String> = if self.prefs.shuffle {
            let at = self.order.iter().position(|p| p == &cur_p).unwrap_or(0);
            self.order[..=at.min(self.order.len().saturating_sub(1))].to_vec()
        } else {
            let at = self.index.unwrap_or(0);
            self.items[..=at.min(self.items.len().saturating_sub(1))]
                .iter()
                .map(|it| it.path.clone())
                .collect()
        };
        let before: Vec<String> = keep_paths
            .into_iter()
            .filter(|p| *p == cur_p || !later.contains(p))
            .collect();
        let mut by: HashMap<String, Song> = HashMap::new();
        for it in self.items.iter().chain(next_list.iter()) {
            by.insert(it.path.clone(), it.clone());
        }
        if self.prefs.shuffle {
            let mut new_ord = before.clone();
            new_ord.extend(next_list.iter().map(|it| it.path.clone()));
            self.order = new_ord;
        }
        let mut merged: Vec<Song> = before.iter().filter_map(|p| by.get(p).cloned()).collect();
        merged.extend(next_list);
        self.set_pool(merged, Some(&cur_p));
    }

    fn fresh_songs(&self, list: Vec<Song>) -> Vec<Song> {
        let cur_p = self.cur_path();
        let mut seen = HashSet::new();
        list.into_iter()
            .filter(|it| it.path != cur_p && seen.insert(it.path.clone()))
            .collect()
    }

    pub fn queue_next(&mut self, list: Vec<Song>) {
        if self.cur_song().is_none() {
            self.play_list(list, Some(0), "", "", None);
            return;
        }
        let l = self.fresh_songs(list);
        let has: HashSet<String> = l.iter().map(|it| it.path.clone()).collect();
        let mut next = l;
        next.extend(self.up_next().into_iter().filter(|it| !has.contains(&it.path)));
        self.set_next(next);
    }

    pub fn queue_last(&mut self, list: Vec<Song>) {
        if self.cur_song().is_none() {
            self.play_list(list, Some(0), "", "", None);
            return;
        }
        let l = self.fresh_songs(list);
        let has: HashSet<String> = l.iter().map(|it| it.path.clone()).collect();
        let mut next: Vec<Song> = self.up_next().into_iter().filter(|it| !has.contains(&it.path)).collect();
        next.extend(l);
        self.set_next(next);
    }

    pub fn queue_move(&mut self, from: usize, to: usize) {
        let up = self.up_next();
        if from >= up.len() || to >= up.len() || from == to { return; }
        let perm = blood::player_queue_move(up.len(), from, to);
        let reordered: Vec<Song> = perm.into_iter().filter_map(|i| up.get(i).cloned()).collect();
        self.set_next(reordered);
    }

    pub fn queue_drop(&mut self, idx: usize) {
        let mut up = self.up_next();
        if idx >= up.len() { return; }
        up.remove(idx);
        self.set_next(up);
    }

    pub fn play_now(&mut self, path: &str) {
        if let Some(i) = self.items.iter().position(|it| it.path == path) {
            self.skips = -1;
            self.index = Some(i);
            self.load_current(false);
            self.restart_current();
        }
    }

    fn forget_paths(&mut self, paths: &[String]) {
        if self.pool.is_none() { return; }
        let set: HashSet<&str> = paths.iter().map(String::as_str).collect();
        let cur_p = self.cur_path();
        let kept: Vec<Song> = self.pool.as_ref().unwrap().iter().filter(|it| !set.contains(it.path.as_str())).cloned().collect();
        if kept.len() != self.pool.as_ref().unwrap().len() {
            let was = self.playing;
            let gone = set.contains(cur_p.as_str());
            if kept.is_empty() {
                if let Some(e) = &self.play_eng { e.stop(); }
                self.playing = false;
            }
            self.set_pool(kept, None);
            if gone && was && !self.items.is_empty() {
                self.restart_current();
            }
        }
    }

    fn reshuffle(&mut self) {
        let cur_p = self.cur_path();
        let keep = if !cur_p.is_empty() {
            self.items.iter().position(|it| it.path == cur_p)
        } else {
            None
        };
        let seed = self.next_seed();
        let perm = blood::player_shuffle_indices(self.items.len(), keep, seed);
        self.order = perm.into_iter().filter_map(|i| self.items.get(i).map(|s| s.path.clone())).collect();
    }

    fn mend_order(&mut self) {
        let mut id_map: HashMap<String, u32> = HashMap::new();
        let mut rev: Vec<String> = Vec::new();
        let mut cur_ids: Vec<u32> = Vec::with_capacity(self.items.len());
        for it in &self.items {
            let id = *id_map.entry(it.path.clone()).or_insert_with(|| {
                let next = rev.len() as u32;
                rev.push(it.path.clone());
                next
            });
            cur_ids.push(id);
        }
        let old_ids: Vec<u32> = self
            .order
            .iter()
            .filter_map(|p| id_map.get(p).copied())
            .collect();
        let cur_p = self.cur_path();
        let cur_id = id_map.get(&cur_p).copied().unwrap_or(u32::MAX);
        let seed = self.next_seed();
        let out_ids = blood::player_mend_order(&old_ids, cur_id, &cur_ids, seed);
        self.order = out_ids.into_iter().filter_map(|id| rev.get(id as usize).cloned()).collect();
    }

    fn at_last(&self) -> bool {
        if self.prefs.shuffle {
            let cur_p = self.cur_path();
            !self.order.is_empty() && self.order.iter().position(|p| p == &cur_p) == Some(self.order.len() - 1)
        } else {
            self.index.is_some_and(|i| i + 1 >= self.items.len())
        }
    }

    // ── Playback engine actions ──

    fn load_current(&mut self, force_play: bool) {
        let cur_p = self.cur_path();
        if cur_p == self.loaded {
            if force_play {
                self.restart_current();
            }
            return;
        }
        self.note_place();
        self.playing = false;
        self.loaded = cur_p.clone();
        self.failed.clear();
        self.tag_title.clear();
        self.tag_artist.clear();
        self.tag_album.clear();
        self.pos_ms = 0;
        self.dur_ms = self.cur_song().map_or(0, |s| s.dur as i64);
        self.seekable = false;

        if cur_p.is_empty() {
            self.active_cover.clear();
            if let Some(e) = &self.play_eng { e.stop(); }
            self.refresh_ambient();
            self.schedule_mpris();
            return;
        }

        if let Some(song) = self.lib.song(&cur_p) {
            self.tag_title = song.title.clone();
            self.tag_artist = song.artist.clone();
            self.tag_album = song.album.clone();
            self.active_cover = song.cover.clone();
        } else {
            self.active_cover.clear();
        }

        let start_pos = if let Some(at) = self.resume_at.take() {
            at
        } else {
            self.prefs.places.get(&cur_p).copied().unwrap_or(0)
        };
        self.pos_ms = start_pos.max(0);
        let should_play = force_play || self.resume_play;
        self.resume_play = false;

        if let Some(e) = &self.play_eng {
            e.load(&cur_p, should_play, start_pos);
        }
        self.request_cover(&cur_p, false);
        if self.now_panel == "lyrics" && !self.home {
            self.request_lyrics(&cur_p);
        }
        self.refresh_ambient();
        self.note_last();
        self.schedule_mpris();
    }

    fn restart_current(&mut self) {
        self.failed.clear();
        let Some(cur) = self.cur_song().cloned() else { return };
        if cur.path != self.loaded {
            self.resume_play = true;
            self.load_current(true);
            return;
        }
        if let Some(e) = &self.play_eng {
            let start = self.prefs.places.get(&cur.path).copied().unwrap_or(0);
            e.load(&cur.path, true, start);
        }
    }

    pub fn toggle_play(&mut self) {
        let Some(cur) = self.cur_song().cloned() else { return };
        if self.is_failed_cur() { return; }
        if self.playing {
            if let Some(e) = &self.play_eng { e.pause(); }
        } else if cur.path != self.loaded {
            self.load_current(true);
        } else if let Some(e) = &self.play_eng {
            e.play();
        }
    }

    pub fn seek_to(&mut self, pos_ms: i64) {
        let clamped = if self.dur_ms > 0 {
            pos_ms.clamp(0, self.dur_ms)
        } else {
            pos_ms.max(0)
        };
        self.pos_ms = clamped;
        if let Some(e) = &self.play_eng {
            e.seek(clamped);
        }
        self.schedule_mpris();
    }

    pub fn seek_by(&mut self, delta_ms: i64) {
        if self.seekable {
            self.seek_to(self.pos_ms + delta_ms);
        }
    }

    pub fn go(&mut self, d: isize) {
        if self.items.is_empty() { return; }
        let len = self.items.len() as isize;
        let next_idx = if self.prefs.shuffle && !self.order.is_empty() {
            let cur_p = self.cur_path();
            let at = self.order.iter().position(|p| p == &cur_p).unwrap_or_else(|| {
                self.reshuffle();
                0
            }) as isize;
            let o_len = self.order.len() as isize;
            let target_p = &self.order[((at + d).rem_euclid(o_len)) as usize];
            self.items.iter().position(|it| &it.path == target_p).unwrap_or(0)
        } else {
            let cur = self.index.unwrap_or(0) as isize;
            ((cur + d).rem_euclid(len)) as usize
        };
        self.index = Some(next_idx);
        self.load_current(true);
        self.restart_current();
    }

    pub fn set_volume(&mut self, v: f64) {
        self.prefs.volume = v.clamp(0.0, 1.0);
        self.muted = false;
        if let Some(e) = &self.play_eng {
            e.volume(self.effective_volume(), false);
        }
        self.schedule_save();
        self.schedule_mpris();
    }

    pub fn toggle_mute(&mut self) {
        self.muted = !self.muted;
        if let Some(e) = &self.play_eng {
            e.volume(self.effective_volume(), self.muted);
        }
    }

    pub fn set_speed(&mut self, r: f64) {
        self.prefs.speed = blood::player_nearest_speed(r);
        if let Some(e) = &self.play_eng {
            e.rate(self.prefs.speed);
        }
        self.prefs.save();
        self.schedule_mpris();
    }

    pub fn step_speed(&mut self, delta: i32, wrap: bool) {
        let next = blood::player_step_speed(self.prefs.speed, delta, wrap);
        self.set_speed(next);
    }

    pub fn toggle_shuffle(&mut self) {
        self.prefs.shuffle = !self.prefs.shuffle;
        self.prefs.save();
        if self.prefs.shuffle {
            self.reshuffle();
        }
        self.schedule_mpris();
    }

    pub fn cycle_repeat(&mut self) {
        self.repeat = (self.repeat + 1) % 3;
        self.schedule_mpris();
    }

    pub fn toggle_fav_current(&mut self) {
        let p = self.cur_path();
        if !p.is_empty() {
            self.toggle_fav_path(&p);
        }
    }

    pub fn toggle_fav_path(&mut self, path: &str) {
        let on = !self.is_fav(path);
        self.set_fav(&[path.to_owned()], on);
        self.say_msg(
            if on {
                said("Added to favorites", "song") // untranslated
            } else {
                said("Removed from favorites", "feminine") // untranslated
            },
            false,
        );
    }

    pub fn set_fav(&mut self, paths: &[String], on: bool) {
        let set: HashSet<&str> = paths.iter().map(String::as_str).collect();
        let rest: Vec<String> = self.prefs.favs.iter().filter(|p| !set.contains(p.as_str())).cloned().collect();
        if on {
            let mut next = paths.to_vec();
            next.extend(rest);
            self.prefs.favs = next;
        } else {
            self.prefs.favs = rest;
        }
        self.lib.rebuild(&self.prefs, now_ms());
        self.schedule_save();
    }

    fn note_place(&mut self) {
        if self.loaded.is_empty() { return; }
        if let Some(pos) = blood::player_resume_pos(self.dur_ms, self.pos_ms) {
            self.prefs.places.insert(self.loaded.clone(), pos);
        } else if self.dur_ms >= 1_200_000 {
            self.prefs.places.remove(&self.loaded);
        }
    }

    fn note_last(&mut self) {
        if let (Some(pool), Some(idx)) = (&self.pool, self.index) {
            self.prefs.last = Some(LastSession {
                id: self.list_id.clone(),
                name: self.list_name.clone(),
                paths: pool.iter().take(1000).map(|s| s.path.clone()).collect(),
                at: idx,
                pos: self.pos_ms,
            });
            self.schedule_save();
        }
    }

    fn restore_last(&mut self) {
        if self.cur_song().is_some() { return; }
        let Some(last) = self.prefs.last.clone() else { return };
        if last.paths.is_empty() { return; }
        let list = self.lib.some(&last.paths);
        if list.is_empty() { return; }
        self.list_id = last.id;
        self.list_name = last.name;
        let keep_p = last.paths.get(last.at).cloned().unwrap_or_default();
        self.resume_at = if self.lib.song(&keep_p).is_some() && last.pos > 0 {
            Some(last.pos)
        } else {
            None
        };
        self.resume_play = false;
        self.set_pool(list, if keep_p.is_empty() { None } else { Some(&keep_p) });
    }

    fn remember_play(&mut self, path: &str) {
        if path.is_empty() { return; }
        *self.prefs.plays.entry(path.to_owned()).or_insert(0) += 1;
        let mut recent = vec![RecentEntry { path: path.to_owned(), time: now_ms() }];
        recent.extend(self.prefs.recent.iter().filter(|r| r.path != path).cloned());
        recent.truncate(200);
        self.prefs.recent = recent;
        self.lib.rebuild(&self.prefs, now_ms());
        self.schedule_save();
    }

    fn set_sleep(&mut self, minutes: i64) {
        let now = now_ms();
        self.sleep_now = now;
        self.sleep_after = minutes < 0;
        self.sleep_at = if minutes > 0 { now + minutes * 60_000 } else { 0 };
        self.sleep_gen = self.sleep_gen.wrapping_add(1);
        let seq = self.sleep_gen;
        if let Some(e) = &self.play_eng {
            e.volume(self.effective_volume(), self.muted);
        }
        if self.sleep_at > 0 && let Some(h) = self.handle.clone() {
            std::thread::spawn(move || loop {
                let wait_ms = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0));
                let w_c = wait_ms.clone();
                h.update(move |s: &mut App, _| {
                    if s.sleep_gen != seq || s.sleep_at <= 0 {
                        return;
                    }
                    let cur_now = now_ms();
                    s.sleep_now = cur_now;
                    if cur_now >= s.sleep_at {
                        if let Some(e) = &s.play_eng { e.pause(); }
                        s.set_sleep(0);
                        return;
                    }
                    if let Some(e) = &s.play_eng {
                        e.volume(s.effective_volume(), s.muted);
                    }
                    let left = s.sleep_at - cur_now;
                    w_c.store(if left < 25_000 { 250 } else { 5_000 }, std::sync::atomic::Ordering::SeqCst);
                });
                std::thread::sleep(Duration::from_millis(50));
                let delay = wait_ms.load(std::sync::atomic::Ordering::SeqCst);
                if delay == 0 {
                    break;
                }
                std::thread::sleep(Duration::from_millis(delay));
            });
        }
    }

    // ── Engine events ──

    pub fn on_play_event(&mut self, v: &Value, _tx: &mut Tx) {
        let ev = v["event"].as_str().unwrap_or("");
        match ev {
            "loaded" => {
                if v["path"].as_str() == Some(&self.loaded) {
                    self.dur_ms = v["dur"].as_i64().unwrap_or(self.dur_ms);
                    self.seekable = v["seekable"] == true;
                    let tt = v["title"].as_str().unwrap_or("").trim();
                    let ta = v["artist"].as_str().unwrap_or("").trim();
                    let tb = v["album"].as_str().unwrap_or("").trim();
                    if !tt.is_empty() { self.tag_title = tt.to_owned(); }
                    if !ta.is_empty() { self.tag_artist = ta.to_owned(); }
                    if !tb.is_empty() { self.tag_album = tb.to_owned(); }
                    self.refresh_ambient();
                    self.schedule_mpris();
                }
            }
            "tags" => {
                if v["path"].as_str() == Some(&self.loaded) {
                    let tt = v["title"].as_str().unwrap_or("").trim();
                    let ta = v["artist"].as_str().unwrap_or("").trim();
                    let tb = v["album"].as_str().unwrap_or("").trim();
                    if !tt.is_empty() { self.tag_title = tt.to_owned(); }
                    if !ta.is_empty() { self.tag_artist = ta.to_owned(); }
                    if !tb.is_empty() { self.tag_album = tb.to_owned(); }
                    self.refresh_ambient();
                    self.schedule_mpris();
                }
            }
            "state" => {
                let st = v["state"].as_str().unwrap_or("");
                let now_playing = st == "playing";
                let was = self.playing;
                self.playing = now_playing;
                if now_playing && !was {
                    self.skips = -1;
                    if self.heard != self.loaded {
                        let p = self.loaded.clone();
                        self.heard = p.clone();
                        self.remember_play(&p);
                    }
                    self.note_last();
                    self.start_periodic_save();
                } else if !now_playing && was {
                    self.note_place();
                    self.note_last();
                }
                self.schedule_mpris();
            }
            "position" => {
                self.pos_ms = v["pos"].as_i64().unwrap_or(self.pos_ms);
                let d = v["dur"].as_i64().unwrap_or(0);
                if d > 0 {
                    self.dur_ms = d;
                }
                if (self.pos_ms - self.last_mpris_pos).abs() > 1200 {
                    self.last_mpris_pos = self.pos_ms;
                    self.schedule_mpris();
                }
            }
            "eos" => {
                if v["path"].as_str() == Some(&self.loaded) {
                    self.playing = false;
                    self.handle_ended();
                }
            }
            "error" => {
                let p = v["path"].as_str().unwrap_or("").to_owned();
                if p == self.loaded && !p.is_empty() {
                    self.playing = false;
                    self.failed = p;
                    if self.skips >= 0 && (self.skips as usize) < self.items.len() {
                        self.skips += 1;
                        self.handle_ended();
                    } else {
                        self.skips = -1;
                        self.say_msg(say("Can't play this file"), true);
                    }
                }
            }
            _ => {}
        }
    }

    fn handle_ended(&mut self) {
        if !self.loaded.is_empty() && self.prefs.places.contains_key(&self.loaded) {
            self.note_place();
        }
        if self.sleep_after {
            self.set_sleep(0);
            return;
        }
        if self.repeat == 2 {
            self.restart_current();
            return;
        }
        if self.at_last() && self.repeat != 1 {
            self.skips = -1;
            return;
        }
        if self.skips < 0 {
            self.skips = 0;
        }
        if self.at_last() && self.prefs.shuffle {
            self.reshuffle();
        }
        self.go(1);
    }

    pub fn on_mpris_cmd(&mut self, o: &Value, tx: &mut Tx) {
        match o["do"].as_str().unwrap_or("") {
            "toggle" => self.toggle_play(),
            "play" => { if !self.playing { self.toggle_play(); } }
            "pause" | "stop" => { if self.playing { self.toggle_play(); } }
            "next" => self.go(1),
            "prev" => self.go(-1),
            "seek" => self.seek_to(o["pos"].as_i64().unwrap_or(0)),
            "by" => self.seek_by(o["ms"].as_i64().unwrap_or(0)),
            "volume" => self.set_volume(o["v"].as_f64().unwrap_or(self.prefs.volume)),
            "rate" => self.set_speed(o["v"].as_f64().unwrap_or(1.0)),
            "shuffle" => {
                let on = o["v"] == true;
                if on != self.prefs.shuffle { self.toggle_shuffle(); }
            }
            "loop" => {
                self.repeat = match o["v"].as_str().unwrap_or("none") {
                    "list" => 1,
                    "track" => 2,
                    _ => 0,
                };
            }
            "open" => {
                if let Some(p) = o["path"].as_str() {
                    self.open_file(p);
                }
            }
            "raise" => audio::come_up(),
            "quit" => tx.quit(),
            _ => {}
        }
        self.schedule_mpris();
    }

    // ── Cover, lyrics, tags, trash ──

    fn request_cover(&mut self, path: &str, force_wipe: bool) {
        self.cover_gen = self.cover_gen.wrapping_add(1);
        let seq = self.cover_gen;
        let cache = artwork_cache_path(path).to_string_lossy().into_owned();
        if force_wipe {
            self.pictures.forget(&cache);
            if !self.active_cover.is_empty() {
                self.pictures.forget(&self.active_cover);
            }
        }
        if let Some(h) = self.handle.clone() {
            audio::load_artwork(h, path.to_owned(), cache, seq, force_wipe);
        }
    }

    pub fn on_artwork_loaded(&mut self, seq: u64, path: String, found: String) {
        if seq == self.cover_gen && path == self.loaded && !found.is_empty() {
            self.pictures.forget(&found);
            self.active_cover = found;
            self.schedule_mpris();
        }
    }

    pub fn request_lyrics(&mut self, path: &str) {
        if path.is_empty() {
            self.lyrics = LyricsData::default();
            self.lyrics_path.clear();
            return;
        }
        if path == self.lyrics_path && self.lyrics.ready {
            return;
        }
        self.lyrics_gen = self.lyrics_gen.wrapping_add(1);
        let seq = self.lyrics_gen;
        self.lyrics = LyricsData::default();
        self.lyrics_path = path.to_owned();
        if let Some(h) = self.handle.clone() {
            audio::load_lyrics(h, path.to_owned(), seq);
        }
    }

    pub fn on_lyrics_loaded(&mut self, seq: u64, path: String, data: LyricsData) {
        if seq == self.lyrics_gen && path == self.lyrics_path {
            self.lyrics = data;
        }
    }

    pub fn open_tag_editor(&mut self, path: String) {
        if path.is_empty() || (!self.failed.is_empty() && path == self.failed) {
            return;
        }
        self.tag_gen = self.tag_gen.wrapping_add(1);
        let seq = self.tag_gen;
        self.tag_editor = Some(TagEditorDialog::new(path.clone(), seq));
        if let Some(h) = self.handle.clone() {
            audio::read_tags(h, path, seq);
        }
    }

    pub fn on_tags_read(&mut self, seq: u64, path: String, info: TagInfo) {
        if let Some(ed) = self.tag_editor.as_mut() && ed.seq == seq && ed.path == path {
            ed.fill_from(info);
        }
    }

    pub fn save_tags(&mut self, _tx: &mut Tx) {
        let Some(ed) = self.tag_editor.as_mut() else { return };
        if ed.saving || !ed.info.as_ref().is_some_and(|i| i.ok) { return; }
        let want = json!({
            "cover": ed.new_cover,
            "title": ed.title.text,
            "artist": ed.artist.text,
            "album": ed.album.text,
            "date": ed.date.text,
            "track": ed.track.text,
            "genre": ed.genre.text,
        });
        let path = ed.path.clone();
        ed.saving = true;
        ed.error.clear();
        self.swap_path = path.clone();
        if let Some(h) = self.handle.clone() {
            audio::write_tags(h, path, want);
        }
    }

    pub fn on_tags_written(&mut self, path: String, ok: bool, msg: String) {
        if !ok {
            self.swap_path.clear();
            if let Some(ed) = self.tag_editor.as_mut() {
                ed.saving = false;
                ed.error = msg;
            }
            return;
        }
        self.tag_editor = None;
        self.swap_gen = self.swap_gen.wrapping_add(1);
        let seq = self.swap_gen;
        if let Some(h) = self.handle.clone() {
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_secs(5));
                h.update(move |s: &mut App, _| {
                    if s.swap_gen == seq {
                        s.swap_path.clear();
                        s.sync_folder();
                    }
                });
            });
        }
        self.say_msg(msg, false);
        if path == self.loaded {
            let at = self.pos_ms;
            let was = self.playing;
            self.request_cover(&path, true);
            if let Some(e) = &self.play_eng {
                e.load(&path, was, at);
            }
        }
        // Restart library watcher to refresh metadata promptly
        if let Some(h) = self.handle.clone() {
            self.watcher = LibraryWatcher::start(h).ok();
        }
    }

    pub fn trash_paths(&mut self, paths: Vec<String>) {
        if paths.is_empty() { return; }
        if let Some(h) = self.handle.clone() {
            audio::trash_put(h, paths);
        }
    }

    pub fn on_trashed(&mut self, paths: Vec<String>, ok: bool, msg: String) {
        if ok {
            self.binned.push(paths.clone());
            self.lib.forget(&paths, &self.prefs);
            self.forget_paths(&paths);
            for p in &paths { self.selected.remove(p); }
        }
        self.say_msg(msg, !ok);
    }

    pub fn undo_trash(&mut self) {
        let Some(paths) = self.binned.pop() else {
            self.say_msg(say("NOTHING TO UNDO"), false);
            return;
        };
        if let Some(h) = self.handle.clone() {
            audio::trash_undo(h, paths);
        }
    }

    pub fn on_trash_undone(&mut self, worst: i32, paths: Vec<String>) {
        if worst == 0 {
            self.lib.recall(&paths);
            if let Some(h) = self.handle.clone() {
                self.watcher = LibraryWatcher::start(h).ok();
            }
            let msg = if paths.len() > 1 {
                said("RESTORED", "plural") // untranslated
            } else {
                say("RESTORED")
            };
            self.say_msg(msg, false);
        } else if worst == 4 {
            self.say_msg(say("Another file already has that name"), true);
        } else {
            self.say_msg(say("Couldn't restore"), true);
        }
    }

    // ── Navigation, search, selection ──

    pub fn go_section(&mut self, id: &'static str) {
        self.query_edit = TextEdit::new("");
        self.query.clear();
        self.search_songs.clear();
        self.search_things.clear();
        self.open_id.clear();
        self.trail.clear();
        self.tab = id;
        self.selected.clear();
        self.anchor_pick = None;
    }

    pub fn open_thing(&mut self, thing: &Thing) {
        if thing.kind == ThingKind::Song {
            self.play_thing(thing, None);
            return;
        }
        self.trail.push(self.open_id.clone());
        self.open_id = thing.id.clone();
        self.selected.clear();
        self.anchor_pick = None;
        self.query_edit = TextEdit::new("");
        self.query.clear();
        self.search_songs.clear();
        self.search_things.clear();
        self.home = true;
    }

    pub fn open_current_album(&mut self) {
        let p = self.cur_path();
        if let Some(a) = self.lib.album_for_path(&p).cloned() {
            self.open_thing(&a);
        }
    }

    pub fn open_current_artist(&mut self) {
        let name = if !self.tag_artist.is_empty() {
            self.tag_artist.clone()
        } else {
            self.cur_song().map(|s| s.artist.clone()).unwrap_or_default()
        };
        let first = model::split_artists(&Song { artist: name, ..Default::default() })
            .into_iter()
            .next()
            .unwrap_or_default();
        if !first.is_empty() && let Some(a) = self.lib.find_artist(&first).cloned() {
            self.open_thing(&a);
        }
    }

    pub fn go_back(&mut self) {
        if !self.home {
            self.home = true;
        } else if !self.query.is_empty() {
            self.clear_search();
        } else if !self.open_id.is_empty() {
            self.open_id = self.trail.pop().unwrap_or_default();
            self.selected.clear();
        }
    }

    pub fn clear_search(&mut self) {
        self.query_edit = TextEdit::new("");
        self.query.clear();
        self.search_songs.clear();
        self.search_things.clear();
    }

    pub fn on_query_edited(&mut self) {
        self.query_gen = self.query_gen.wrapping_add(1);
        let seq = self.query_gen;
        if let Some(h) = self.handle.clone() {
            std::thread::spawn(move || {
                // Defer briefly so Rune applies the keystroke to `query_edit.text` first.
                std::thread::sleep(Duration::from_millis(24));
                h.update(move |s: &mut App, _| {
                    if s.query_gen != seq { return; }
                    let q = s.query_edit.text.trim().to_owned();
                    if q != s.query {
                        s.query = q;
                        s.selected.clear();
                        s.run_search();
                    }
                });
            });
        }
    }

    fn run_search(&mut self) {
        if self.query.is_empty() {
            self.search_songs.clear();
            self.search_things.clear();
            return;
        }
        let (songs, things) = self.lib.search(&self.query);
        self.search_songs = songs;
        self.search_things = things;
    }

    pub fn toggle_select(&mut self, path: &str, shift: bool, list: &[Song]) {
        if shift && let Some(ref anchor) = self.anchor_pick {
            if let (Some(a), Some(b)) = (
                list.iter().position(|it| &it.path == anchor),
                list.iter().position(|it| it.path == path),
            ) {
                let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
                for it in &list[lo..=hi] {
                    self.selected.insert(it.path.clone());
                }
                return;
            }
        }
        if !self.selected.remove(path) {
            self.selected.insert(path.to_owned());
        }
        self.anchor_pick = Some(path.to_owned());
    }

    pub fn chosen_from(&self, list: &[Song]) -> Vec<Song> {
        list.iter().filter(|it| self.selected.contains(&it.path)).cloned().collect()
    }

    fn active_list_songs(&self) -> Vec<Song> {
        if !self.home {
            return Vec::new();
        }
        if !self.query.is_empty() {
            self.search_songs.clone()
        } else if let Some(th) = self.current_thing() {
            th.items
        } else if self.tab == "songs" {
            self.lib.sorted(&self.prefs.sort, &self.prefs.plays)
        } else {
            Vec::new()
        }
    }

    pub fn choose_file(&mut self, tx: &mut Tx) {
        let exts = model::AUDIO_EXTS
            .iter()
            .map(|e| format!("*.{e}"))
            .collect::<Vec<_>>()
            .join(" "); // untranslated
        let opts = FileDialogOptions {
            title: say("Open audio file"),
            directory: Some(if !self.dir.is_empty() { self.dir.clone().into() } else { model::music_dir() }),
            filters: vec![(fill("Audio (%1)", &[&exts]), model::AUDIO_EXTS.iter().map(|s| (*s).to_owned()).collect())],
            ..Default::default()
        };
        tx.open_file(opts, |s: &mut App, res, _| {
            if let Ok(Some(path)) = res {
                s.open_file(&path.to_string_lossy());
            }
        });
    }

    // ── Context menus & dialogs ──

    pub fn open_song_menu(&mut self, songs: Vec<Song>, queue_index: Option<usize>, anchor: String, in_own_list: bool) {
        if songs.is_empty() { return; }
        let one = (songs.len() == 1).then(|| &songs[0]);
        let all_fav = songs.iter().all(|it| self.is_fav(&it.path));
        let has_album = one.is_some_and(|s| {
            self.lib.album_for_path(&s.path).is_some_and(|a| a.id != self.open_id)
        });
        let has_artist = one.is_some_and(|s| {
            model::split_artists(s).first().is_some_and(|n| self.lib.find_artist(n).is_some())
        });
        let mut items = vec![
            MenuItem::item(say("Play next"), "next", "", "next"), // untranslated
            MenuItem::item(say("Add to end of queue"), "playlist", "", "last"), // untranslated
            MenuItem::item(say("Add to playlist…"), "plus", "", "list"), // untranslated
            MenuItem::item(say(if all_fav { "Remove from favorites" } else { "Favorite" }), if all_fav { "heartFill" } else { "heart" }, "", "fav"), // untranslated
            MenuItem::sep(),
        ];
        if has_album { items.push(MenuItem::item(say("Go to album"), "disc", "", "album")); } // untranslated
        if has_artist { items.push(MenuItem::item(say("Go to artist"), "person", "", "artist")); } // untranslated
        if one.is_some() {
            items.push(MenuItem::item(say("Edit tags"), "pencil", "E", "tags")); // untranslated
            items.push(MenuItem::item(say("Show in folder"), "folder", "", "where")); // untranslated
        }
        items.push(MenuItem::sep());
        if in_own_list {
            items.push(MenuItem::item(say("Remove from playlist"), "minus", "", "out")); // untranslated
        }
        if queue_index.is_some() && self.pool.is_some() {
            items.push(MenuItem::item(say("Remove from queue"), "minus", "", "drop")); // untranslated
        }
        items.push(MenuItem::item(say("Move to Trash"), "trash", "Del", "trash").danger()); // untranslated
        self.menu = Some(MenuPopup { anchor, kind: MenuKind::Songs { songs, queue_index }, items, selected: 0 });
    }

    pub fn open_add_to_list_menu(&mut self, paths: Vec<String>, anchor: String) {
        let mut items = vec![MenuItem::item(say("New playlist…"), "plus", "", "new")]; // untranslated
        if !self.lib.own.is_empty() {
            items.push(MenuItem::sep());
            for l in &self.lib.own {
                items.push(MenuItem::item(l.name.clone(), "playlist", "", format!("pl:{}", l.name)));
            }
        }
        self.menu = Some(MenuPopup { anchor, kind: MenuKind::AddToList { paths }, items, selected: 0 });
    }

    pub fn open_thing_menu(&mut self, thing: Thing, anchor: String) {
        if thing.kind == ThingKind::Song {
            self.open_song_menu(thing.items, None, anchor, false);
            return;
        }
        let mut items = vec![
            MenuItem::item(say("Listen"), "play", "", "play"), // untranslated
            MenuItem::item(say("Shuffle"), "shuffle", "", "mix"), // untranslated
            MenuItem::item(say("Play next"), "next", "", "next"), // untranslated
            MenuItem::item(say("Add to end of queue"), "playlist", "", "last"), // untranslated
            MenuItem::item(say("Add to playlist…"), "plus", "", "list"), // untranslated
        ];
        if thing.name.is_some() {
            items.push(MenuItem::sep());
            items.push(MenuItem::item(say("Rename"), "rename", "", "name")); // untranslated
            items.push(MenuItem::item(say("Remove playlist"), "trash", "", "drop").danger()); // untranslated
        }
        self.menu = Some(MenuPopup { anchor, kind: MenuKind::Thing { id: thing.id }, items, selected: 0 });
    }

    pub fn open_now_menu(&mut self, anchor: String) {
        let mut items = vec![
            MenuItem::item(say("Add to playlist…"), "plus", "", "list"), // untranslated
            MenuItem::item(say("Edit tags"), "pencil", "E", "tags"), // untranslated
            MenuItem::item(say("Show in folder"), "folder", "", "where"), // untranslated
            MenuItem::sep(),
            MenuItem::item(say("Stop in 15 minutes"), "timer", "", "s15"), // untranslated
            MenuItem::item(say("Stop in 30 minutes"), "timer", "", "s30"), // untranslated
            MenuItem::item(say("Stop in 45 minutes"), "timer", "", "s45"), // untranslated
            MenuItem::item(say("Stop in 1 hour"), "timer", "", "s60"), // untranslated
            MenuItem::item(say("Stop after this song"), "timer", "", "s-1"), // untranslated
        ];
        if self.sleeping() {
            items.push(MenuItem::item(say("Turn off timer"), "close", "", "s0")); // untranslated
        }
        self.menu = Some(MenuPopup { anchor, kind: MenuKind::Now, items, selected: 0 });
    }

    pub fn open_sort_menu(&mut self, anchor: String) {
        let items = sort_options()
            .into_iter()
            .map(|(id, lbl)| MenuItem::item(lbl, "sort", "", id).checked(self.prefs.sort == id))
            .collect();
        self.menu = Some(MenuPopup { anchor, kind: MenuKind::Sort, items, selected: 0 });
    }

    pub fn run_menu_action(&mut self, act: &str, _tx: &mut Tx) {
        let Some(menu) = self.menu.take() else { return };
        match menu.kind {
            MenuKind::Songs { songs, queue_index } => {
                let paths: Vec<String> = songs.iter().map(|s| s.path.clone()).collect();
                let one = songs.first().cloned();
                let all_fav = songs.iter().all(|s| self.is_fav(&s.path));
                match act {
                    "next" => { self.queue_next(songs); self.say_msg(say("Playing next"), false); }
                    "last" => { self.queue_last(songs); self.say_msg(say("Added to end of queue"), false); }
                    "list" => self.open_add_to_list_menu(paths, menu.anchor),
                    "fav" => self.set_fav(&paths, !all_fav),
                    "album" => if let Some(s) = one && let Some(a) = self.lib.album_for_path(&s.path).cloned() { self.open_thing(&a); },
                    "artist" => if let Some(s) = one && let Some(n) = model::split_artists(&s).first() && let Some(a) = self.lib.find_artist(n).cloned() { self.open_thing(&a); },
                    "tags" => if let Some(s) = one { self.open_tag_editor(s.path); },
                    "where" => if let Some(s) = one { audio::reveal_file(&s.path); },
                    "out" => {
                        if let Some(th) = self.current_thing() && let Some(name) = th.name {
                            let drop_set: HashSet<&str> = paths.iter().map(String::as_str).collect();
                            let kept: Vec<String> = th.items.iter().filter(|it| !drop_set.contains(it.path.as_str())).map(|it| it.path.clone()).collect();
                            self.set_list_paths(name, kept);
                        }
                    }
                    "drop" => if let Some(qi) = queue_index { self.queue_drop(qi); },
                    "trash" => self.trash_paths(paths),
                    _ => {}
                }
            }
            MenuKind::AddToList { paths } => {
                if act == "new" {
                    self.open_prompt(PromptMode::NewList, String::new(), paths);
                } else if let Some(name) = act.strip_prefix("pl:") {
                    self.add_to_list(name.to_owned(), paths);
                    self.selected.clear();
                }
            }
            MenuKind::Thing { id } => {
                let Some(thing) = self.lib.find(&id).cloned() else { return };
                match act {
                    "play" => self.play_thing(&thing, Some(false)),
                    "mix" => self.play_thing(&thing, Some(true)),
                    "next" => { self.queue_next(thing.items); self.say_msg(say("Playing next"), false); }
                    "last" => { self.queue_last(thing.items); self.say_msg(say("Added to end of queue"), false); }
                    "list" => {
                        let paths = thing.items.into_iter().map(|s| s.path).collect();
                        self.open_add_to_list_menu(paths, menu.anchor);
                    }
                    "name" => if let Some(name) = thing.name {
                        self.open_prompt(PromptMode::RenameList, name, Vec::new());
                    },
                    "drop" => if let Some(name) = thing.name {
                        self.confirm = Some(ConfirmDialog {
                            title: fill("Remove \"%1\"", &[&name]),
                            body: say("Songs won't be deleted. The playlist will be moved to Trash."),
                            accept: say("Remove"),
                            name,
                            thing_id: thing.id,
                        });
                    },
                    _ => {}
                }
            }
            MenuKind::Now => match act {
                "list" => {
                    let p = self.cur_path();
                    if !p.is_empty() {
                        self.open_add_to_list_menu(vec![p], menu.anchor);
                    }
                }
                "tags" => {
                    let p = self.cur_path();
                    self.open_tag_editor(p);
                }
                "where" => {
                    let p = self.cur_path();
                    if !p.is_empty() { audio::reveal_file(&p); }
                }
                other => if let Some(num) = other.strip_prefix('s') && let Ok(mins) = num.parse::<i64>() {
                    self.set_sleep(mins);
                    let msg = if self.sleeping() {
                        fill("Music will stop: %1", &[&self.sleep_text().to_lowercase()])
                    } else {
                        say("Sleep timer off")
                    };
                    self.say_msg(msg, false);
                },
            },
            MenuKind::Sort => {
                self.prefs.sort = act.to_owned();
                self.prefs.save();
            }
        }
    }

    pub fn open_prompt(&mut self, mode: PromptMode, old_name: String, pending_paths: Vec<String>) {
        self.prompt = Some(PromptDialog {
            mode,
            edit: TextEdit::new(&old_name),
            old_name,
            pending_paths,
        });
    }

    pub fn submit_prompt(&mut self, _tx: &mut Tx) {
        let Some(p) = self.prompt.take() else { return };
        let name = p.edit.text.trim().to_owned();
        if name.is_empty() { return; }
        match p.mode {
            PromptMode::NewList => {
                self.create_list(name, p.pending_paths);
                self.selected.clear();
            }
            PromptMode::RenameList => {
                if name != p.old_name {
                    let old = p.old_name;
                    if self.open_id == format!("list:own:{old}") {
                        self.trail.clear();
                        self.open_id.clear();
                        self.tab = "lists"; // untranslated
                    }
                    if let Some(h) = self.handle.clone() {
                        audio::rename_list(h, old, name);
                    }
                }
            }
        }
    }

    pub fn submit_confirm(&mut self) {
        let Some(c) = self.confirm.take() else { return };
        if self.open_id == c.thing_id {
            self.go_back();
        }
        if let Some(h) = self.handle.clone() {
            audio::delete_list(h, c.name);
        }
    }

    // ── Keyboard shortcuts ──

    fn handle_key(&mut self, ev: &KeyEvent, tx: &mut Tx) -> bool {
        if let Some(ed) = self.tag_editor.as_ref() {
            if ev.key == Key::Escape && !ed.saving {
                self.tag_editor = None;
            }
            return true;
        }
        if self.prompt.is_some() || self.confirm.is_some() {
            if ev.key == Key::Escape {
                self.prompt = None;
                self.confirm = None;
                return true;
            }
            return false;
        }
        if let Some(m) = self.menu.as_mut() {
            match ev.key {
                Key::Escape => { self.menu = None; return true; }
                Key::Down => {
                    let n = m.items.len();
                    for step in 1..=n {
                        let idx = (m.selected + step) % n;
                        if !m.items[idx].sep && m.items[idx].enabled { m.selected = idx; break; }
                    }
                    return true;
                }
                Key::Up => {
                    let n = m.items.len();
                    for step in 1..=n {
                        let idx = (m.selected + n - step) % n;
                        if !m.items[idx].sep && m.items[idx].enabled { m.selected = idx; break; }
                    }
                    return true;
                }
                Key::Enter => {
                    let act = m.items.get(m.selected).map(|i| i.act.clone()).unwrap_or_default();
                    if !act.is_empty() { self.run_menu_action(&act, tx); }
                    return true;
                }
                _ => return false,
            }
        }

        let ctrl = ev.mods.ctrl || ev.mods.cmd;
        match &ev.key {
            Key::Command('1') => { self.home = true; self.go_section("listen"); return true; }
            Key::Command('2') => { self.home = true; self.go_section("songs"); return true; }
            Key::Command('3') => { self.home = true; self.go_section("albums"); return true; }
            Key::Command('4') => { self.home = true; self.go_section("artists"); return true; }
            Key::Command('5') => { self.home = true; self.go_section("lists"); return true; }
            Key::Command('f') => {
                self.home = true;
                tx.focus("query", false);
                return true;
            }
            Key::Command('o') => { self.choose_file(tx); return true; }
            Key::Command('z') => { self.undo_trash(); return true; }
            Key::Command('a') if !tx.text_focused() => {
                let list = self.active_list_songs();
                if !list.is_empty() {
                    for s in list { self.selected.insert(s.path); }
                    return true;
                }
            }
            _ => {}
        }
        if ctrl {
            match &ev.key {
                Key::Text(ch) if ch == "1" => { self.home = true; self.go_section("listen"); return true; }
                Key::Text(ch) if ch == "2" => { self.home = true; self.go_section("songs"); return true; }
                Key::Text(ch) if ch == "3" => { self.home = true; self.go_section("albums"); return true; }
                Key::Text(ch) if ch == "4" => { self.home = true; self.go_section("artists"); return true; }
                Key::Text(ch) if ch == "5" => { self.home = true; self.go_section("lists"); return true; }
                Key::Text(ch) if ch.eq_ignore_ascii_case("f") => {
                    self.home = true;
                    tx.focus("query", false);
                    return true;
                }
                Key::Text(ch) if ch.eq_ignore_ascii_case("o") => { self.choose_file(tx); return true; }
                Key::Text(ch) if ch.eq_ignore_ascii_case("z") => { self.undo_trash(); return true; }
                Key::Text(ch) if ch.eq_ignore_ascii_case("a") && !tx.text_focused() => {
                    let list = self.active_list_songs();
                    if !list.is_empty() {
                        for s in list { self.selected.insert(s.path); }
                        return true;
                    }
                }
                Key::Up => { self.set_volume(self.prefs.volume + 0.05); return true; }
                Key::Down => { self.set_volume(self.prefs.volume - 0.05); return true; }
                _ => {}
            }
            return false;
        }

        if tx.text_focused() {
            return false;
        }

        match &ev.key {
            Key::Escape => {
                if !self.selected.is_empty() && self.home {
                    self.selected.clear();
                } else if !self.home || !self.query.is_empty() || !self.open_id.is_empty() {
                    self.go_back();
                } else {
                    tx.quit();
                }
                true
            }
            Key::Backspace if !self.home || !self.query.is_empty() || !self.open_id.is_empty() => {
                self.go_back();
                true
            }
            Key::Text(ch) if ch == " " || ch.eq_ignore_ascii_case("k") => { self.toggle_play(); true }
            Key::Right => { self.seek_by(5_000); true }
            Key::Text(ch) if ch.eq_ignore_ascii_case("l") => { self.seek_by(5_000); true }
            Key::Left => { self.seek_by(-5_000); true }
            Key::Text(ch) if ch.eq_ignore_ascii_case("j") => { self.seek_by(-5_000); true }
            Key::PageDown => { self.go(1); true }
            Key::Text(ch) if ch.eq_ignore_ascii_case("n") => { self.go(1); true }
            Key::PageUp => { self.go(-1); true }
            Key::Text(ch) if ch.eq_ignore_ascii_case("p") => { self.go(-1); true }
            Key::Up if !self.home => { self.set_volume(self.prefs.volume + 0.05); true }
            Key::Down if !self.home => { self.set_volume(self.prefs.volume - 0.05); true }
            Key::Text(ch) if ch.eq_ignore_ascii_case("m") => { self.toggle_mute(); true }
            Key::Text(ch) if ch.eq_ignore_ascii_case("r") => { self.cycle_repeat(); true }
            Key::Text(ch) if ch.eq_ignore_ascii_case("s") => { self.toggle_shuffle(); true }
            Key::Text(ch) if ch.eq_ignore_ascii_case("d") => { self.toggle_fav_current(); true }
            Key::Home => { self.seek_to(0); true }
            Key::Text(ch) if ch == "]" => { self.step_speed(1, false); true }
            Key::Text(ch) if ch == "[" => { self.step_speed(-1, false); true }
            Key::Text(ch) if ch == "=" => { self.set_speed(1.0); true }
            Key::Text(ch) if ch.eq_ignore_ascii_case("e") => {
                let p = self.cur_path();
                self.open_tag_editor(p);
                true
            }
            Key::Text(ch) if ch.eq_ignore_ascii_case("c") => {
                if self.home {
                    self.now_panel = "queue"; // untranslated
                    self.home = false;
                } else {
                    self.now_panel = if self.now_panel == "queue" { "" } else { "queue" }; // untranslated
                }
                true
            }
            Key::Text(ch) if ch.eq_ignore_ascii_case("t") => {
                if self.home {
                    self.now_panel = "lyrics"; // untranslated
                    self.home = false;
                } else {
                    self.now_panel = if self.now_panel == "lyrics" { "" } else { "lyrics" }; // untranslated
                }
                if self.now_panel == "lyrics" {
                    let p = self.cur_path();
                    self.request_lyrics(&p);
                }
                true
            }
            Key::Delete if self.home && !self.selected.is_empty() => {
                let list = self.chosen_from(&self.active_list_songs());
                let paths: Vec<String> = list.into_iter().map(|s| s.path).collect();
                self.trash_paths(paths);
                true
            }
            Key::Text(ch) if ch.eq_ignore_ascii_case("q") => { tx.quit(); true }
            _ => false,
        }
    }
}

fn section_buttons(s: &App, compact: bool, mini: bool) -> El {
    let t = &s.theme;
    let cur = if !s.query.is_empty() || !s.open_id.is_empty() { "" } else { s.tab };
    let defs: [(&'static str, &'static str, &str); 5] = [
        ("listen", "home", "Listen"),
        ("songs", "music", "Songs"),
        ("albums", "disc", "Albums"),
        ("artists", "people", "Artists"),
        ("lists", "playlist", "Playlists"),
    ];
    let mut r = row().h(36.0).gap(2.0).center_y();
    for (id, ic, lbl) in defs {
        let on = cur == id;
        let word = say(lbl);
        let btn = if mini {
            Button::sign(ic, word).size(34.0).on(on).go(s, format!("sec-{id}"), move |s, _| {
                s.home = true;
                s.go_section(id);
            }).focusable(false)
        } else {
            row()
                .key(format!("sec-{id}"))
                .role("tab")
                .label(word.clone())
                .a11y_selected(on)
                .focusable(false)
                .h(34.0)
                .px(if compact { 10.0 } else { 13.0 })
                .gap(6.0)
                .center_y()
                .radius(17.0)
                .fill(if on { t.accent } else { rune::Color::TRANSPARENT })
                .hover(if on { t.accent } else { t.ink(0.08) })
                .cursor(rune::Cursor::Pointer)
                .on_press(move |s: &mut App| {
                    s.home = true;
                    s.go_section(id);
                })
                .child(icon(ic, 15.0, if on { t.on_accent } else { t.muted }))
                .child(text(word).font(font(if compact { 12.5 } else { 13.0 }, if on { 660.0 } else { 540.0 })).color(if on { t.on_accent } else { t.text }))
        };
        r = r.child(btn);
    }
    glass(t, 22.0, 0.94).h(44.0).px(5.0).center_y().border(1.0, t.ink(0.08)).child(r)
}

fn view(s: &App, cx: &mut Cx<App>) -> El {
    let (w, h) = cx.window_size();
    let t = &s.theme;
    let rim = if w < 620.0 { 10.0 } else { RIM };
    let under = window::UNDER;
    let narrow = w < 720.0;
    let dock_shown = s.home && s.cur_song().is_some();
    let dock_space = if dock_shown { 76.0 + 2.0 * rim } else { rim };
    let avail_w = (w - 2.0 * rim).max(200.0);
    let show_sec_bar = narrow && h >= 420.0 && s.home && s.selected.is_empty();
    let bottom_pad = dock_space + if show_sec_bar { 56.0 } else { 0.0 };

    // Top bar
    let has_back = !s.home || !s.query.is_empty() || !s.open_id.is_empty();
    let page_title = if !s.home {
        say("Now playing")
    } else if !s.query.is_empty() {
        say("Search")
    } else if let Some(th) = s.current_thing() {
        th.title
    } else {
        say("Player")
    };
    let detail_txt = if !s.home {
        if !s.list_name.is_empty() { s.list_name.clone() } else if !s.dir.is_empty() { file_name(&s.dir) } else { String::new() }
    } else if s.sleeping() {
        fill("Stops in: %1", &[&s.sleep_text().to_lowercase()])
    } else {
        String::new()
    };

    let mut top = row()
        .key("top")
        .absolute(rim, 0.0)
        .w(avail_w)
        .h(under)
        .gap(6.0)
        .center_y()
        .window_drag();

    if has_back {
        top = top.child(
            Button::sign("back", say("Back"))
                .size(36.0)
                .go(s, "nav-back", |s, _| s.go_back())
                .focusable(false),
        );
    } else {
        top = top.child(icon("music", 21.0, t.accent_text));
    }

    if w >= 560.0 || (!s.home && w >= 480.0) {
        let mut tcol = col().min_w(0.0).shrink().gap(0.0).child(
            text(page_title)
                .key("title")
                .role("heading")
                .font(title_font(s, 18.0))
                .color(t.text)
                .truncate(),
        );
        if !detail_txt.is_empty() && w >= 660.0 {
            tcol = tcol.child(quiet(t, detail_txt).truncate());
        }
        top = top.child(row().pr(6.0).min_w(0.0).shrink().child(tcol));
    }

    if s.home && !narrow {
        top = top.child(section_buttons(s, w < 1200.0, w < 1040.0));
    }

    top = top.child(el().grow(1.0));

    if s.home {
        let sw = (w * if narrow { 0.42 } else { 0.20 }).clamp(124.0, 224.0);
        let search_box = row().w(sw).shrink_by(0.0).child(boxed(
            t,
            "search",
            input(t, "query", &s.query_edit, &say("Search your music"), false)
                .on_edit(edit_access(|s: &mut App| {
                    s.on_query_edited();
                    &mut s.query_edit
                }))
                .on_submit(|s: &mut App, tx: &mut Tx| {
                    tx.blur();
                    if !s.search_songs.is_empty() {
                        let list = s.search_songs.clone();
                        let q = format!("«{}»", s.query); // untranslated
                        s.play_from(list, 0, "find", &q);
                    }
                })
                .on_input_key(|s: &mut App, e: &KeyEvent, tx: &mut Tx| {
                    if e.key == Key::Escape {
                        s.clear_search();
                        tx.blur();
                        return true;
                    }
                    false
                }),
        ));
        top = top.child(search_box);

        if s.query.is_empty() && s.open_id.is_empty() && s.tab == "songs" {
            top = top.child(Button::sign("sort", say("Sort")).size(36.0).go(s, "btn-sort", |s, _| s.open_sort_menu("btn-sort".into())).focusable(false));
        }
        if s.query.is_empty() && s.open_id.is_empty() && s.tab == "lists" {
            top = top.child(Button::sign("plus", say("New playlist")).size(36.0).go(s, "btn-new-list", |s, _| s.open_prompt(PromptMode::NewList, String::new(), Vec::new())).focusable(false));
        }
    } else {
        top = top
            .child(Button::sign("lines", say("Lyrics  ·  T")).size(36.0).on(s.now_panel == "lyrics").go(s, "btn-lyrics", |s, _| {
                s.now_panel = if s.now_panel == "lyrics" { "" } else { "lyrics" }; // untranslated
                if s.now_panel == "lyrics" {
                    let p = s.cur_path();
                    s.request_lyrics(&p);
                }
            }).focusable(false))
            .child(Button::sign("playlist", say("Up next  ·  C")).size(36.0).on(s.now_panel == "queue").go(s, "btn-queue", |s, _| {
                s.now_panel = if s.now_panel == "queue" { "" } else { "queue" }; // untranslated
            }).focusable(false));
        if s.cur_song().is_some() {
            top = top.child(Button::sign(if s.sleeping() { "timer" } else { "more" }, if s.sleeping() {
                fill("Stops in: %1", &[&s.sleep_text().to_lowercase()])
            } else {
                say("More")
            }).size(36.0).on(s.sleeping()).go(s, "btn-now-more", |s, _| s.open_now_menu("btn-now-more".into())).focusable(false));
        }
    }

    top = top.child(window::buttons(s, w < 340.0, cx.is_maximized(), |_, tx| tx.quit()));

    // Main content
    let main_el: El = if !s.home {
        now_playing::now_playing_view(s, w, h, rim, under)
    } else if !s.query.is_empty() {
        pages::search_view(s, avail_w, h, rim, under, bottom_pad)
    } else if let Some(th) = s.current_thing() {
        pages::detail_view(s, &th, avail_w, h, rim, under, bottom_pad)
    } else if !s.lib.ready && s.lib.items.is_empty() {
        el().absolute(rim, under).size(avail_w, h - under).center().child(quiet(t, say("Scanning your music…")))
    } else if s.lib.items.is_empty() && s.tab != "lists" {
        col().absolute(rim, under).size(avail_w, h - under).pt(12.0).child(widgets::blank_card(
            s,
            "music",
            say("No music yet"),
            say("Save songs in your Music folder and they'll appear here automatically with their artwork."),
            Some((say("Open file…"), |s: &mut App, tx: &mut Tx| s.choose_file(tx))),
        ))
    } else {
        match s.tab {
            "songs" => pages::songs_view(s, avail_w, h, rim, under, bottom_pad),
            "albums" | "artists" | "lists" => pages::covers_view(s, avail_w, h, rim, under, bottom_pad),
            _ => pages::listen_view(s, avail_w, h, rim, under, bottom_pad),
        }
    };

    // Narrow bottom sections bar (exact y above Dock with 10px gap, glass container, icon-only below 560px)
    let sec_bar = show_sec_bar.then(|| {
        let bar_y = h - dock_space - 44.0;
        let bar = section_buttons(s, true, w < 560.0);
        row()
            .key("narrow-secs")
            .absolute(rim, bar_y)
            .w(avail_w)
            .h(44.0)
            .justify_center()
            .child(bar)
    });

    // Multi-select floating ActionBar
    let sel_bar = (!s.selected.is_empty() && s.home).then(|| {
        let count = s.selected.len();
        let active_list = s.active_list_songs();
        let l1 = active_list.clone();
        let l2 = active_list.clone();
        let l3 = active_list.clone();
        let l4 = active_list.clone();
        let l5 = active_list;
        row()
            .key("sel-bar")
            .pin(Some(rim), None, Some(rim), Some(dock_space))
            .justify_center()
            .child(
                glass(t, 22.0, 0.94)
                    .h(46.0)
                    .px(8.0)
                    .border(1.0, t.ink(0.08))
                    .child(
                        row()
                            .h(46.0)
                            .gap(4.0)
                            .center_y()
                            .child(Button::sign("close", say("Clear selection  ·  Esc")).size(34.0).go(s, "sel-clr", |s, _| s.selected.clear()).focusable(false))
                            .child(row().px(6.0).child(text(plural_selected(count)).font(font(13.0, 640.0)).color(t.text)))
                            .child(if narrow {
                                Button::sign("play", say("Listen")).size(34.0).go(s, "sel-play", move |s, _| {
                                    let chosen = s.chosen_from(&l1);
                                    s.selected.clear();
                                    s.play_list(chosen, Some(0), "pick", &say("Your selection"), None);
                                }).focusable(false)
                            } else {
                                Button { sign: "play", ..Button::word(say("Listen")) }.size(34.0).go(s, "sel-play", move |s, _| {
                                    let chosen = s.chosen_from(&l1);
                                    s.selected.clear();
                                    s.play_list(chosen, Some(0), "pick", &say("Your selection"), None);
                                }).focusable(false)
                            })
                            .child(if narrow {
                                Button::sign("next", say("Up next")).size(34.0).go(s, "sel-next", move |s, _| {
                                    let chosen = s.chosen_from(&l2);
                                    s.selected.clear();
                                    s.queue_next(chosen);
                                    s.say_msg(said("Playing next", "plural"), false); // untranslated
                                }).focusable(false)
                            } else {
                                Button { sign: "next", ..Button::word(say("Up next")) }.size(34.0).go(s, "sel-next", move |s, _| {
                                    let chosen = s.chosen_from(&l2);
                                    s.selected.clear();
                                    s.queue_next(chosen);
                                    s.say_msg(said("Playing next", "plural"), false); // untranslated
                                }).focusable(false)
                            })
                            .child(if narrow {
                                Button::sign("plus", said("Playlist", "short")).size(34.0).go(s, "sel-list", move |s, _| { // untranslated
                                    let paths = s.chosen_from(&l3).into_iter().map(|it| it.path).collect();
                                    s.open_add_to_list_menu(paths, "sel-list".into());
                                }).focusable(false)
                            } else {
                                Button { sign: "plus", ..Button::word(said("Playlist", "short")) }.size(34.0).go(s, "sel-list", move |s, _| { // untranslated
                                    let paths = s.chosen_from(&l3).into_iter().map(|it| it.path).collect();
                                    s.open_add_to_list_menu(paths, "sel-list".into());
                                }).focusable(false)
                            })
                            .child(if narrow {
                                Button::sign("heart", say("Favorites")).size(34.0).go(s, "sel-fav", move |s, _| {
                                    let paths: Vec<String> = s.chosen_from(&l4).into_iter().map(|it| it.path).collect();
                                    s.set_fav(&paths, true);
                                    s.selected.clear();
                                }).focusable(false)
                            } else {
                                Button { sign: "heart", ..Button::word(say("Favorites")) }.size(34.0).go(s, "sel-fav", move |s, _| {
                                    let paths: Vec<String> = s.chosen_from(&l4).into_iter().map(|it| it.path).collect();
                                    s.set_fav(&paths, true);
                                    s.selected.clear();
                                }).focusable(false)
                            })
                            .child(Button::sign("trash", say("Move to Trash")).size(34.0).danger().go(s, "sel-trash", move |s, _| {
                                let paths: Vec<String> = s.chosen_from(&l5).into_iter().map(|it| it.path).collect();
                                s.trash_paths(paths);
                            }).focusable(false)),
                    ),
            )
    });

    let dock = if dock_shown { now_playing::dock_view(s, w, h, rim) } else { None };
    let toast = window::toast(s, 0.0).map(|el_t| {
        if dock_shown {
            el().pin(Some(0.0), None, Some(0.0), Some(dock_space)).child(el_t)
        } else {
            el_t
        }
    });

    let root = window::ground(s)
        .child(main_el)
        .child(top)
        .children(sec_bar)
        .children(sel_bar)
        .children(dock)
        .children(toast)
        .children(dialogs::menu_view(s))
        .children(dialogs::prompt_dialog_view(s))
        .children(dialogs::confirm_dialog_view(s))
        .children(dialogs::tag_editor_view(s, w));

    window::edges(root)
}

fn keys(s: &mut App, e: &KeyEvent, tx: &mut Tx) -> bool {
    s.handle_key(e, tx)
}

pub fn main() {
    let spec = AppSpec::<App> {
        min_size: Some((360.0, 420.0)),
        on_key: Some(keys),
        ..AppSpec::new(say("Player"), (1100.0, 640.0), App::default_empty, view)
    };
    window::run(
        "org.nakar.player", // untranslated
        spec,
        |handle| App::new(handle),
        |s, _| {
            s.note_place();
            s.note_last();
            s.prefs.save();
            CloseResponse::Close
        },
    );
}

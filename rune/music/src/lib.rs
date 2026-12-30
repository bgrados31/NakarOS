//! Music (`nakar app music [PAGE|FILE|URL]`): Rune UI over the persistent `nakar music listen` engine.
//! Clock formatting, synced lyrics & chapter lookup, EQ presets & drag math, grid layout, cover seed gradients,
//! repeat cycling, and rate stepping live in Blood (`blood/nakar/music.blood`).
#![deny(unsafe_code)]

mod dialogs;
mod model;
mod pages;
mod player;
mod talk;
mod widgets;

use dialogs::{ConfirmDialog, MenuItem, MenuPopup, PlDialog, PlMode};
use model::{
    Card, CollectionDetail, HomeData, ImportProgress, LibSection, LyricsResult, NowPanel, OutputDevice, Page,
    PlaybackState, QueueState, RadioFacets, SearchBlock, SearchError, SearchFilter, SourceState, Track,
    TrackMenuCtx, music_dir, parse_cards, parse_collection_detail, parse_home, parse_track_list, safe_filename,
};
use nakar_kit::{
    Kit, blood,
    parts::{Button, boxed, font, glass, icon, input, signs, title_font},
    window,
    words::{fill, say},
};
use rune::{
    AppSpec, CloseResponse, Cx, El, FileDialogOptions, Key, KeyEvent, Pixels, ScrollSpec, TextEdit, Tx,
    col, edit_access, el, row, text,
};
use serde_json::{Value, json};
use std::{
    collections::{HashMap, HashSet},
    env,
    ops::{Deref, DerefMut},
    time::Duration,
};
use talk::Talk;

pub struct App {
    kit: Kit<App>,
    pub talk: Talk,
    pub ready: bool,
    pub state: PlaybackState,
    pub queue: QueueState,
    pub sources: Vec<SourceState>,
    pub offline: bool,

    pub page: Page,
    pub now_playing: bool,
    pub now_panel: NowPanel,
    pub lib_section: LibSection,
    pub search_open: bool,
    pub nav_stack: Vec<CollectionDetail>,
    pub detail: Option<CollectionDetail>,
    pub detail_loading: bool,
    detail_req: u64,

    pub home: HomeData,
    pub home_loaded: bool,
    pub home_searching: bool,
    popular: Vec<Track>,

    pub search_filter: SearchFilter,
    search_chunks: HashMap<String, SearchBlock>,
    pub search_loading: bool,
    search_req: u64,
    search_gen: u64,
    pub search_errors: Vec<SearchError>,
    pub search_songs: Vec<Track>,
    pub search_albums: Vec<Card>,
    pub search_artists: Vec<Card>,
    pub search_playlists: Vec<Card>,
    pub search_podcasts: Vec<Card>,
    pub search_radios: Vec<Track>,

    pub lib_tracks: Vec<Track>,
    pub lib_total: usize,
    pub lib_loading: bool,
    lib_filter_gen: u64,
    pub lib_albums: Vec<Card>,
    pub lib_artists: Vec<Card>,
    pub playlists: Vec<Card>,
    liked_set: HashSet<String>,
    saved_radio_set: HashSet<String>,

    pub radio_stations: Vec<Track>,
    pub radio_loading: bool,
    pub radio_facets: RadioFacets,
    pub radio_country: String,
    pub radio_language: String,
    pub radio_tag: String,

    pub podcasts: Vec<Card>,
    pub podcast_results: Vec<Card>,
    pub podcast_loading: bool,

    lyrics_track_id: String,
    pub lyrics: LyricsResult,
    pub lyrics_loading: bool,
    lyrics_req: u64,

    pub outputs: Vec<OutputDevice>,
    pub import_progress: Option<ImportProgress>,
    pub audio_open: bool,
    pub menu: Option<MenuPopup>,
    menu_track: Option<Track>,
    menu_ctx: TrackMenuCtx,
    pub pl_dlg: Option<PlDialog>,
    pub confirm: Option<ConfirmDialog>,

    cover_cache: HashMap<String, String>,
    cover_pending: HashSet<String>,
    ambient_key: String,
    pub ambient_pixels: Option<Pixels>,
    pending_entry: Option<String>,
}

impl Deref for App {
    type Target = Kit<App>;
    fn deref(&self) -> &Kit<App> { &self.kit }
}
impl DerefMut for App {
    fn deref_mut(&mut self) -> &mut Kit<App> { &mut self.kit }
}

impl App {
    fn new() -> Self {
        Self {
            kit: Kit::default(),
            talk: Talk::default(),
            ready: false,
            state: PlaybackState::default(),
            queue: QueueState::default(),
            sources: Vec::new(),
            offline: false,
            page: Page::Start,
            now_playing: false,
            now_panel: NowPanel::Lyrics,
            lib_section: LibSection::Likes,
            search_open: false,
            nav_stack: Vec::new(),
            detail: None,
            detail_loading: false,
            detail_req: 0,
            home: HomeData::default(),
            home_loaded: false,
            home_searching: false,
            popular: Vec::new(),
            search_filter: SearchFilter::All,
            search_chunks: HashMap::new(),
            search_loading: false,
            search_req: 0,
            search_gen: 0,
            search_errors: Vec::new(),
            search_songs: Vec::new(),
            search_albums: Vec::new(),
            search_artists: Vec::new(),
            search_playlists: Vec::new(),
            search_podcasts: Vec::new(),
            search_radios: Vec::new(),
            lib_tracks: Vec::new(),
            lib_total: 0,
            lib_loading: false,
            lib_filter_gen: 0,
            lib_albums: Vec::new(),
            lib_artists: Vec::new(),
            playlists: Vec::new(),
            liked_set: HashSet::new(),
            saved_radio_set: HashSet::new(),
            radio_stations: Vec::new(),
            radio_loading: false,
            radio_facets: RadioFacets::default(),
            radio_country: String::new(),
            radio_language: String::new(),
            radio_tag: String::new(),
            podcasts: Vec::new(),
            podcast_results: Vec::new(),
            podcast_loading: false,
            lyrics_track_id: String::new(),
            lyrics: LyricsResult::default(),
            lyrics_loading: false,
            lyrics_req: 0,
            outputs: Vec::new(),
            import_progress: None,
            audio_open: false,
            menu: None,
            menu_track: None,
            menu_ctx: TrackMenuCtx::default(),
            pl_dlg: None,
            confirm: None,
            cover_cache: HashMap::new(),
            cover_pending: HashSet::new(),
            ambient_key: String::new(),
            ambient_pixels: None,
            pending_entry: None,
        }
    }

    pub fn current_track(&self) -> Option<&Track> {
        self.state.current.as_ref()
    }
    pub fn is_playing(&self) -> bool {
        self.state.status == "playing" // untranslated
    }
    pub fn is_liked(&self, id: &str) -> bool {
        !id.is_empty() && (self.liked_set.contains(id) || (self.current_track().is_some_and(|c| c.id == id) && self.state.liked))
    }
    pub fn is_radio_saved(&self, id: &str) -> bool {
        !id.is_empty() && self.saved_radio_set.contains(id)
    }
    pub fn searching(&self) -> bool {
        !self.typed("query").trim().is_empty()
    }
    pub fn can_go_back(&self) -> bool {
        self.now_playing || self.detail.is_some() || self.searching()
    }
    pub fn any_modal(&self) -> bool {
        self.menu.is_some() || self.audio_open || self.pl_dlg.is_some() || self.confirm.is_some()
    }

    pub fn current_cover_url(&self) -> String {
        if !self.state.cover_local.is_empty() {
            return self.state.cover_local.clone();
        }
        if let Some(c) = self.current_track()
            && !c.cover.is_empty()
            && !c.cover.starts_with("http://")
            && !c.cover.starts_with("https://")
        {
            return c.cover.clone();
        }
        String::new()
    }

    pub fn resolve_cover(&self, url: &str) -> String {
        if url.is_empty() {
            return String::new();
        }
        if let Some(stripped) = url.strip_prefix("file://") {
            return stripped.to_owned();
        }
        if !url.starts_with("http://") && !url.starts_with("https://") {
            return url.to_owned();
        }
        self.cover_cache.get(url).cloned().unwrap_or_default()
    }

    fn prefetch_cover(&mut self, url: &str) {
        if !(url.starts_with("http://") || url.starts_with("https://")) {
            return;
        }
        if self.cover_cache.contains_key(url) || !self.cover_pending.insert(url.to_owned()) {
            return;
        }
        let u = url.to_owned();
        let u_cb = u.clone();
        self.talk.ask("cover_info", json!({ "url": u }), move |s, r| { // untranslated
            s.cover_pending.remove(&u_cb);
            if r["ok"] == true
                && let Some(file) = r["file"].as_str()
                && !file.is_empty()
            {
                s.cover_cache.insert(u_cb, file.to_owned());
            }
        });
    }

    fn prefetch_tracks(&mut self, list: &[Track]) {
        let urls: Vec<String> = list.iter().map(|t| t.cover.clone()).filter(|u| !u.is_empty()).collect();
        for u in urls { self.prefetch_cover(&u); }
    }

    fn prefetch_cards(&mut self, list: &[Card]) {
        let urls: Vec<String> = list.iter().map(|c| c.cover.clone()).filter(|u| !u.is_empty()).collect();
        for u in urls { self.prefetch_cover(&u); }
    }

    fn refresh_ambient(&mut self) {
        let key = format!("{}:{:?}", self.theme.dark, self.state.cover_colors);
        if key == self.ambient_key && self.ambient_pixels.is_some() {
            return;
        }
        self.ambient_key = key;
        self.ambient_pixels = Some(widgets::make_ambient_pixels(&self.state.cover_colors, &self.theme));
    }

    fn apply_sources(&mut self, v: &Value) {
        if let Some(arr) = v.as_array() {
            self.sources = arr.iter().filter_map(|x| serde_json::from_value(x.clone()).ok()).collect();
        }
    }

    fn subscribe(&mut self) {
        self.talk.ask("subscribe", json!({}), |s, r| { // untranslated
            if r["ok"] != true {
                return;
            }
            if let Ok(st) = serde_json::from_value::<PlaybackState>(r["state"].clone()) {
                s.state = st;
                s.refresh_ambient();
            }
            if let Ok(q) = serde_json::from_value::<QueueState>(r["queue"].clone()) {
                s.queue = q;
            }
            s.apply_sources(&r["sources"]);
            s.offline = r["offline"] == true;
            s.ready = true;
            s.load_home();
            s.load_playlists();
            s.load_liked_ids();
            s.load_saved_radios();
            if let Some(cur) = s.current_track().cloned() {
                s.fetch_lyrics_for(&cur);
            }
            if let Some(entry) = s.pending_entry.take() {
                s.handle_entry(&entry);
            }
        });
    }

    pub fn handle_event(&mut self, event: &str, data: &Value, tx: &mut Tx) {
        match event {
            "state" => { // untranslated
                let prev_id = self.current_track().map_or(String::new(), |c| c.id.clone());
                if let Ok(st) = serde_json::from_value::<PlaybackState>(data.clone()) {
                    let next_cur = st.current.clone();
                    self.offline = st.offline;
                    self.state = st;
                    self.refresh_ambient();
                    if let Some(c) = next_cur
                        && !c.id.is_empty()
                        && c.id != prev_id
                    {
                        self.prefetch_cover(&c.cover);
                        self.fetch_lyrics_for(&c);
                        if !c.chapters.is_empty() && self.now_panel == NowPanel::Lyrics {
                            self.now_panel = NowPanel::Chapters;
                        }
                    }
                }
            }
            "position" => { // untranslated
                if let Some(p) = data["posMs"].as_i64() { self.state.pos_ms = p; }
                if let Some(d) = data["durMs"].as_i64() { self.state.dur_ms = d; }
                if let Some(b) = data["bufferedMs"].as_i64() { self.state.buffered_ms = b; }
                if let Some(l) = data["live"].as_bool() { self.state.live = l; }
            }
            "queue" => { // untranslated
                if let Ok(q) = serde_json::from_value::<QueueState>(data.clone()) {
                    self.prefetch_tracks(&q.items);
                    self.queue = q;
                }
            }
            "library" => { // untranslated
                let w = data["what"].as_str().unwrap_or("");
                if w == "likes" { self.load_liked_ids(); }
                if w == "playlists" { self.load_playlists(); }
                if w == "radios" { self.load_saved_radios(); }
                if w == "podcasts" { self.load_podcasts(); }
                if self.page == Page::Library { self.load_lib_section(false); }
                if self.page == Page::Start && self.detail.is_none() { self.load_home(); }
            }
            "notice" => { // untranslated
                if let Some(t) = data["text"].as_str() && !t.is_empty() {
                    self.notice(t.to_owned(), data["level"] == "error");
                }
            }
            "raise" => { // untranslated
                tx.focus_window("main");
            }
            _ => {}
        }
    }

    pub fn play_track(&mut self, track: Track, source_name: String, source_id: String) {
        let sn = if !source_name.is_empty() { source_name } else { track.title.clone() };
        let sid = if !source_id.is_empty() { source_id } else { track.id.clone() };
        self.talk.ask("play_track", json!({ "track": track, "sourceName": sn, "sourceId": sid }), |s, r| { // untranslated
            if r["ok"] != true {
                s.notice(r["error"].as_str().unwrap_or(&say("Could not play")).to_owned(), true);
            }
        });
    }

    pub fn play_list(&mut self, items: Vec<Track>, start: usize, source_name: String, source_id: String, shuffle: Option<bool>) {
        if items.is_empty() { return; }
        let mut opts = json!({ "items": items, "start": start, "sourceName": source_name, "sourceId": source_id });
        if let Some(sh) = shuffle { opts["shuffle"] = json!(sh); }
        self.talk.ask("play_list", opts, |s, r| { // untranslated
            if r["ok"] != true {
                s.notice(r["error"].as_str().unwrap_or(&say("Could not play playlist")).to_owned(), true);
            }
        });
    }

    pub fn play_queue_index(&mut self, index: usize) {
        self.talk.ask("play_index", json!({ "index": index }), |_, _| {}); // untranslated
    }

    pub fn play_radio_seed(&mut self, track: Track) {
        self.notice(fill("Starting radio for \"%1\"…", &[&track.title]), false);
        self.talk.ask("play_radio_seed", json!({ "track": track }), |s, r| { // untranslated
            if r["ok"] != true {
                s.notice(r["error"].as_str().unwrap_or(&say("Could not start radio")).to_owned(), true);
            }
        });
    }

    pub fn toggle_play(&mut self) {
        if self.current_track().is_none() && self.queue.items.is_empty() { return; }
        self.talk.ask("toggle", json!({}), |_, _| {}); // untranslated
    }
    pub fn pause(&mut self) { self.talk.ask("pause", json!({}), |_, _| {}); } // untranslated
    pub fn stop_playback(&mut self) { self.talk.ask("stop", json!({}), |_, _| {}); } // untranslated
    pub fn next_track(&mut self) { self.talk.ask("next", json!({}), |_, _| {}); } // untranslated
    pub fn prev_track(&mut self) { self.talk.ask("prev", json!({}), |_, _| {}); } // untranslated
    pub fn seek(&mut self, ms: i64) { self.talk.ask("seek", json!({ "posMs": ms.max(0) }), |_, _| {}); } // untranslated
    pub fn seek_by(&mut self, delta: i64) { self.talk.ask("seek_by", json!({ "deltaMs": delta }), |_, _| {}); } // untranslated
    pub fn set_volume(&mut self, v: f64) {
        let clamped = v.clamp(0.0, 1.0);
        self.state.audio.volume = clamped;
        self.talk.ask("set_volume", json!({ "volume": clamped }), |_, _| {}); // untranslated
    }
    pub fn step_volume(&mut self, d: f64) {
        self.set_volume(self.state.audio.volume + d);
    }
    pub fn toggle_mute(&mut self) {
        let next = !self.state.audio.muted;
        self.state.audio.muted = next;
        self.talk.ask("set_mute", json!({ "muted": next }), |_, _| {}); // untranslated
    }
    pub fn toggle_shuffle(&mut self) {
        let next = !self.state.shuffle;
        self.talk.ask("set_shuffle", json!({ "shuffle": next }), |_, _| {}); // untranslated
    }
    pub fn cycle_repeat(&mut self) {
        let next = blood::music_next_repeat(&self.state.repeat);
        self.talk.ask("set_repeat", json!({ "repeat": next }), |_, _| {}); // untranslated
    }
    pub fn set_rate(&mut self, r: f64) {
        let clamped = r.clamp(0.5, 2.5);
        self.state.audio.rate = clamped;
        self.talk.ask("set_rate", json!({ "rate": clamped }), |_, _| {}); // untranslated
    }
    pub fn step_rate(&mut self, d: f64) {
        let next = blood::music_step_rate(self.state.audio.rate, d);
        self.set_rate(next);
    }

    pub fn set_eq(&mut self, enabled: bool, preset: &str, bands: Option<[f64; 10]>) {
        self.state.audio.eq_enabled = enabled;
        self.state.audio.eq_preset = preset.to_owned();
        if let Some(b) = bands { self.state.audio.eq_bands = b; }
        let mut opts = json!({ "enabled": enabled, "preset": preset });
        if let Some(b) = bands { opts["bands"] = json!(b); }
        self.talk.ask("set_eq", opts, |_, _| {}); // untranslated
    }
    pub fn set_replay_gain(&mut self, mode: &str, preamp: f64) {
        self.state.audio.replay_gain = mode.to_owned();
        self.state.audio.replay_gain_preamp = preamp;
        self.talk.ask("set_replaygain", json!({ "mode": mode, "preamp": preamp }), |_, _| {}); // untranslated
    }
    pub fn set_crossfade(&mut self, ms: u32) {
        let clamped = ms.min(12000);
        self.state.audio.crossfade_ms = clamped;
        self.talk.ask("set_crossfade", json!({ "ms": clamped }), |_, _| {}); // untranslated
    }
    pub fn load_outputs(&mut self) {
        self.talk.ask("list_outputs", json!({}), |s, r| { // untranslated
            if r["ok"] == true
                && let Ok(devs) = serde_json::from_value::<Vec<OutputDevice>>(r["outputs"].clone())
            {
                s.outputs = devs;
            }
        });
    }
    pub fn set_output(&mut self, device: &str) {
        self.state.audio.output = device.to_owned();
        self.talk.ask("set_output", json!({ "device": device }), |s, r| { // untranslated
            if r["ok"] != true {
                s.notice(r["error"].as_str().unwrap_or(&say("Could not switch output")).to_owned(), true);
            }
        });
    }

    pub fn queue_add(&mut self, items: Vec<Track>, next: bool) {
        if items.is_empty() { return; }
        self.talk.ask("queue_add", json!({ "items": items, "next": next }), move |s, r| { // untranslated
            if r["ok"] == true {
                s.notice(say(if next { "Will play next" } else { "Added to queue" }), false);
            } else {
                s.notice(r["error"].as_str().unwrap_or(&say("Could not add to queue")).to_owned(), true);
            }
        });
    }
    pub fn queue_remove(&mut self, index: usize) { self.talk.ask("queue_remove", json!({ "index": index }), |_, _| {}); } // untranslated
    pub fn queue_move(&mut self, from: usize, to: usize) { self.talk.ask("queue_move", json!({ "from": from, "to": to }), |_, _| {}); } // untranslated
    pub fn queue_clear(&mut self) { self.talk.ask("queue_clear", json!({}), |_, _| {}); } // untranslated
    pub fn save_queue_as_playlist(&mut self, name: &str) {
        let nm = name.to_owned();
        self.talk.ask("queue_save_playlist", json!({ "name": nm }), move |s, r| { // untranslated
            if r["ok"] == true {
                s.load_playlists();
                s.notice(fill("Queue saved as \"%1\"", &[&nm]), false);
            } else {
                s.notice(r["error"].as_str().unwrap_or(&say("Could not save queue")).to_owned(), true);
            }
        });
    }

    pub fn load_home(&mut self) {
        self.talk.ask("home", json!({}), |s, r| { // untranslated
            s.home_loaded = true;
            if r["ok"] != true { return; }
            s.home = parse_home(r);
            s.apply_sources(&r["sources"]);
            s.offline = r["offline"] == true;
            let mixes = s.home.mixes.clone();
            let f_art = s.home.followed_artists.clone();
            let l_art = s.home.local_artists.clone();
            let c_pod = s.home.continue_podcasts.clone();
            let n_ep = s.home.new_episodes.clone();
            let rads = s.home.radios.clone();
            let add = s.home.recently_added.clone();
            let forg = s.home.forgotten.clone();
            s.prefetch_cards(&mixes);
            s.prefetch_cards(&f_art);
            s.prefetch_cards(&l_art);
            s.prefetch_tracks(&c_pod);
            s.prefetch_tracks(&n_ep);
            s.prefetch_tracks(&rads);
            s.prefetch_tracks(&add);
            s.prefetch_tracks(&forg);
            if s.home.radios.is_empty() && !s.offline {
                s.load_popular();
            }
        });
    }

    fn load_popular(&mut self) {
        if !self.popular.is_empty() {
            self.home.radios = self.popular.clone();
            return;
        }
        self.home_searching = true;
        self.talk.ask("radio_browse", json!({ "q": "", "country": "", "language": "", "tag": "", "order": "clickcount", "limit": 8 }), |s, r| { // untranslated
            s.home_searching = false;
            if r["ok"] != true || !s.home.radios.is_empty() { return; }
            let list = if r["stations"].is_array() { parse_track_list(&r["stations"]) } else { parse_track_list(&r["items"]) };
            s.prefetch_tracks(&list);
            s.popular = list.clone();
            s.home.radios = list;
        });
    }

    pub fn load_playlists(&mut self) {
        self.talk.ask("playlists_list", json!({}), |s, r| { // untranslated
            if r["ok"] == true {
                let list = parse_cards(&r["playlists"]);
                s.prefetch_cards(&list);
                s.playlists = list;
            }
        });
    }

    fn load_liked_ids(&mut self) {
        self.talk.ask("library_tracks", json!({ "section": "likes", "offset": 0, "limit": 500 }), |s, r| { // untranslated
            if r["ok"] != true { return; }
            let tracks = parse_track_list(&r["items"]);
            s.liked_set = tracks.into_iter().map(|t| t.id).collect();
        });
    }

    fn load_saved_radios(&mut self) {
        self.talk.ask("library_summary", json!({}), |s, r| { // untranslated
            if r["ok"] != true { return; }
            let rads = parse_track_list(&r["radios"]);
            s.saved_radio_set = rads.into_iter().map(|t| t.id).collect();
            if r["podcasts"].is_array() {
                let pods = parse_cards(&r["podcasts"]);
                s.prefetch_cards(&pods);
                s.podcasts = pods;
            }
        });
    }

    pub fn set_lib_section(&mut self, sec: LibSection) {
        self.lib_section = sec;
        self.kit.typed.remove("lib-filter");
        self.load_lib_section(false);
    }

    pub fn lib_filter_dirty(&mut self) {
        self.lib_filter_gen += 1;
        let seq = self.lib_filter_gen;
        let Some(handle) = self.handle.clone() else { return };
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(160));
            handle.update(move |s: &mut App, _| {
                if s.lib_filter_gen == seq {
                    s.load_lib_section(false);
                }
            });
        });
    }

    pub fn load_lib_section(&mut self, append: bool) {
        let q = self.typed("lib-filter").to_owned();
        match self.lib_section {
            LibSection::Playlists => self.load_playlists(),
            LibSection::Albums => {
                self.lib_loading = true;
                self.talk.ask("library_albums", json!({ "q": q, "offset": 0, "limit": 200 }), |s, r| { // untranslated
                    s.lib_loading = false;
                    if r["ok"] == true {
                        let list = parse_cards(&r["items"]);
                        s.prefetch_cards(&list);
                        s.lib_albums = list;
                        s.lib_total = r["total"].as_u64().unwrap_or(0) as usize;
                    }
                });
            }
            LibSection::Artists => {
                self.lib_loading = true;
                self.talk.ask("library_artists", json!({ "q": q, "offset": 0, "limit": 200 }), |s, r| { // untranslated
                    s.lib_loading = false;
                    if r["ok"] == true {
                        let list = parse_cards(&r["items"]);
                        s.prefetch_cards(&list);
                        s.lib_artists = list;
                        s.lib_total = r["total"].as_u64().unwrap_or(0) as usize;
                    }
                });
            }
            sec => {
                let offset = if append { self.lib_tracks.len() } else { 0 };
                self.lib_loading = true;
                self.talk.ask("library_tracks", json!({ "section": sec.id(), "q": q, "sort": "default", "offset": offset, "limit": 120 }), move |s, r| { // untranslated
                    s.lib_loading = false;
                    if r["ok"] != true { return; }
                    let items = parse_track_list(&r["items"]);
                    s.prefetch_tracks(&items);
                    s.lib_total = r["total"].as_u64().unwrap_or(0) as usize;
                    if append { s.lib_tracks.extend(items); } else { s.lib_tracks = items; }
                });
            }
        }
    }

    pub fn load_radios(&mut self) {
        self.radio_loading = true;
        let q = self.typed("radio-q").to_owned();
        self.talk.ask("radio_browse", json!({ // untranslated
            "q": q,
            "country": self.radio_country,
            "language": self.radio_language,
            "tag": self.radio_tag,
            "order": "clickcount", // untranslated
            "limit": 60,
        }), |s, r| {
            s.radio_loading = false;
            if r["ok"] == true {
                let list = if r["stations"].is_array() { parse_track_list(&r["stations"]) } else { parse_track_list(&r["items"]) };
                s.prefetch_tracks(&list);
                s.radio_stations = list;
            } else {
                s.notice(r["error"].as_str().unwrap_or(&say("Could not load radio stations")).to_owned(), true);
            }
        });
        if self.radio_facets.countries.is_empty() {
            self.talk.ask("radio_facets", json!({}), |s, r| { // untranslated
                if r["ok"] == true
                    && let Ok(f) = serde_json::from_value::<RadioFacets>(r.clone())
                {
                    s.radio_facets = f;
                }
            });
        }
    }

    pub fn clear_radio_filters(&mut self) {
        self.kit.typed.remove("radio-q");
        self.radio_country.clear();
        self.radio_language.clear();
        self.radio_tag.clear();
        self.load_radios();
    }

    pub fn load_podcasts(&mut self) {
        self.talk.ask("library_summary", json!({}), |s, r| { // untranslated
            if r["ok"] == true && r["podcasts"].is_array() {
                let pods = parse_cards(&r["podcasts"]);
                s.prefetch_cards(&pods);
                s.podcasts = pods;
            }
        });
    }

    pub fn refresh_podcasts(&mut self) {
        if self.offline {
            self.notice(say("Offline: can't refresh podcasts"), true);
            return;
        }
        self.notice(say("Checking for new episodes…"), false);
        self.talk.ask("podcast_refresh", json!({}), |s, r| { // untranslated
            if r["ok"] == true {
                s.load_podcasts();
                s.load_home();
                let n = r["newEpisodes"].as_u64().unwrap_or(0);
                if n > 0 {
                    s.notice(fill("%1 new episodes", &[&n.to_string()]), false);
                } else {
                    s.notice(say("Your podcasts are up to date"), false);
                }
            }
        });
    }

    pub fn submit_podcast_bar(&mut self) {
        let q = self.typed("podcast-q").trim().to_owned();
        if q.is_empty() { return; }
        if q.starts_with("http://") || q.starts_with("https://") {
            self.subscribe_podcast(&q);
            self.kit.typed.remove("podcast-q");
        } else {
            self.podcast_loading = true;
            self.talk.ask("podcast_search", json!({ "q": q, "limit": 20 }), |s, r| { // untranslated
                s.podcast_loading = false;
                if r["ok"] == true {
                    let list = if r["podcasts"].is_array() { parse_cards(&r["podcasts"]) } else { parse_cards(&r["items"]) };
                    s.prefetch_cards(&list);
                    s.podcast_results = list;
                } else {
                    s.notice(r["error"].as_str().unwrap_or(&say("Could not search podcasts")).to_owned(), true);
                }
            });
        }
    }

    pub fn subscribe_podcast(&mut self, url: &str) {
        if url.is_empty() { return; }
        self.notice(say("Subscribing to podcast…"), false);
        self.talk.ask("podcast_subscribe", json!({ "url": url }), |s, r| { // untranslated
            if r["ok"] == true {
                let name = r["podcast"]["title"].as_str().unwrap_or(&say("podcast")).to_owned();
                s.notice(fill("Subscribed to \"%1\"", &[&name]), false);
                s.load_podcasts();
                s.load_home();
                if let Some(d) = &mut s.detail && d.kind == "podcast" {
                    d.followed = true;
                }
            } else {
                s.notice(r["error"].as_str().unwrap_or(&say("Could not subscribe to podcast")).to_owned(), true);
            }
        });
    }

    pub fn unsubscribe_podcast(&mut self, id: &str) {
        let pid = id.to_owned();
        self.talk.ask("podcast_unsubscribe", json!({ "podcastId": pid }), move |s, r| { // untranslated
            if r["ok"] == true {
                s.notice(say("Unsubscribed"), false);
                s.load_podcasts();
                if let Some(d) = &mut s.detail && d.id == pid {
                    d.followed = false;
                }
            }
        });
    }

    pub fn on_query_edited(&mut self) {
        self.search_gen += 1;
        let seq = self.search_gen;
        if let Some(handle) = self.handle.clone() {
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(180));
                handle.update(move |s: &mut App, _| {
                    if s.search_gen != seq { return; }
                    let q = s.typed("query").trim().to_owned();
                    if q.is_empty() {
                        s.clear_search_results();
                    } else {
                        s.now_playing = false;
                        s.detail = None;
                        s.search_open = true;
                        s.run_search();
                    }
                });
            });
        }
    }

    pub fn clear_search_results(&mut self) {
        if self.search_req != 0 {
            let id = self.search_req;
            self.search_req = 0;
            self.talk.cancel(id);
        }
        self.search_loading = false;
        self.search_chunks.clear();
        self.search_errors.clear();
        self.search_songs.clear();
        self.search_albums.clear();
        self.search_artists.clear();
        self.search_playlists.clear();
        self.search_podcasts.clear();
        self.search_radios.clear();
    }

    pub fn set_search_filter(&mut self, f: SearchFilter) {
        self.search_filter = f;
        self.rebuild_search_lists();
    }

    fn rebuild_search_lists(&mut self) {
        let f = self.search_filter;
        let (mut songs, mut albums, mut artists, mut pls, mut pods, mut rads, mut errs) =
            (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for k in ["local", "line", "radio", "podcast"] { // untranslated
            let Some(b) = self.search_chunks.get(k) else { continue };
            if let Some(err) = &b.error && !err.error.is_empty() {
                errs.push(SearchError { source: k.to_owned(), error: err.error.clone() });
            }
            if f != SearchFilter::All && f.id() != k { continue; }
            songs.extend(b.songs.clone());
            albums.extend(b.albums.clone());
            artists.extend(b.artists.clone());
            pls.extend(b.playlists.clone());
            pods.extend(b.podcasts.clone());
            rads.extend(b.radios.clone());
        }
        self.search_songs = songs;
        self.search_albums = albums;
        self.search_artists = artists;
        self.search_playlists = pls;
        self.search_podcasts = pods;
        self.search_radios = rads;
        self.search_errors = errs;
    }

    pub fn on_search_chunk(&mut self, chunk: &Value) {
        let Ok(block) = serde_json::from_value::<SearchBlock>(chunk.clone()) else { return };
        if block.source.is_empty() { return; }
        self.prefetch_tracks(&block.songs);
        self.prefetch_tracks(&block.radios);
        self.prefetch_cards(&block.albums);
        self.prefetch_cards(&block.artists);
        self.prefetch_cards(&block.playlists);
        self.prefetch_cards(&block.podcasts);
        self.search_chunks.insert(block.source.clone(), block);
        self.rebuild_search_lists();
    }

    pub fn on_import_chunk(&mut self, chunk: &Value) {
        if let Ok(p) = serde_json::from_value::<ImportProgress>(chunk.clone()) {
            self.import_progress = Some(p);
        }
    }

    pub fn run_search(&mut self) {
        let q = self.typed("query").trim().to_owned();
        if q.is_empty() { return; }
        self.clear_search_results();
        self.search_loading = true;
        self.search_req = self.talk.ask_with_id("search", json!({ "q": q, "limit": 15 }), |s, r| { // untranslated
            s.search_req = 0;
            s.search_loading = false;
            if r["ok"] == true {
                s.offline = r["offline"] == true;
                s.apply_sources(&r["sources"]);
            }
        });
    }

    pub fn clear_search(&mut self) {
        self.search_gen += 1;
        self.kit.typed.remove("query");
        self.search_open = false;
        self.clear_search_results();
    }

    pub fn go(&mut self, p: Page) {
        self.menu = None;
        self.now_playing = false;
        self.detail = None;
        self.nav_stack.clear();
        if self.searching() || self.search_open {
            self.clear_search();
        }
        self.page = p;
        match p {
            Page::Start => self.load_home(),
            Page::Library => self.load_lib_section(false),
            Page::Radios => self.load_radios(),
            Page::Podcasts => self.load_podcasts(),
        }
    }

    fn ask_collection(&mut self, kind: &str, item: &Card, then: impl FnOnce(&mut App, &Value) + 'static) -> u64 {
        let op = match kind {
            "artist" => "open_artist", // untranslated
            "album" => "open_album", // untranslated
            "podcast" => "open_podcast", // untranslated
            _ => "open_playlist", // untranslated
        };
        let src = if !item.source.is_empty() { item.source.as_str() } else { "local" }; // untranslated
        self.talk.ask_with_id(op, json!({ "targetId": item.id, "source": src, "name": item.title, "uri": item.uri }), then)
    }

    pub fn play_collection(&mut self, kind: &str, item: Card) {
        let fallback_title = item.title.clone();
        let fallback_id = item.id.clone();
        let _ = self.ask_collection(kind, &item, move |s, r| {
            if r["ok"] == true
                && let Some(det) = parse_collection_detail(r)
                && !det.tracks.is_empty()
            {
                let nm = if !det.title.is_empty() { det.title } else { fallback_title };
                let id = if !det.id.is_empty() { det.id } else { fallback_id };
                s.play_list(det.tracks, 0, nm, id, None);
            } else {
                s.notice(r["error"].as_str().unwrap_or(&say("This collection is empty")).to_owned(), true);
            }
        });
    }

    pub fn open_collection(&mut self, kind: &str, item: Card) {
        self.menu = None;
        self.now_playing = false;
        if let Some(prev) = self.detail.take() {
            self.nav_stack.push(prev);
        }
        self.detail = Some(CollectionDetail {
            id: item.id.clone(),
            kind: kind.to_owned(),
            source: if !item.source.is_empty() { item.source.clone() } else { "local".into() }, // untranslated
            title: item.title.clone(),
            subtitle: item.subtitle.clone(),
            cover: item.cover.clone(),
            uri: item.uri.clone(),
            owned: item.owned,
            followed: item.followed,
            ..Default::default()
        });
        self.detail_loading = true;
        if self.detail_req != 0 {
            let old = self.detail_req;
            self.detail_req = 0;
            self.talk.cancel(old);
        }
        self.detail_req = self.ask_collection(kind, &item, |s, r| {
            s.detail_req = 0;
            s.detail_loading = false;
            if r["ok"] == true
                && let Some(det) = parse_collection_detail(r)
            {
                s.prefetch_cover(&det.cover);
                s.prefetch_tracks(&det.tracks);
                s.prefetch_cards(&det.albums);
                s.detail = Some(det);
            } else if r["ok"] != true {
                s.notice(r["error"].as_str().unwrap_or(&say("Could not open collection")).to_owned(), true);
            }
        });
    }

    pub fn open_url(&mut self, url: &str) {
        if url.trim().is_empty() { return; }
        self.notice(say("Opening link…"), false);
        self.talk.ask("open_url", json!({ "url": url }), |s, r| { // untranslated
            if r["ok"] != true {
                s.notice(r["error"].as_str().unwrap_or(&say("Could not open that link")).to_owned(), true);
                return;
            }
            if let Some(det) = parse_collection_detail(r) {
                if det.kind != "podcast" && det.tracks.len() == 1 {
                    let tr = det.tracks[0].clone();
                    s.play_track(tr, det.title, det.id);
                } else if det.kind == "podcast" || !det.tracks.is_empty() {
                    s.prefetch_tracks(&det.tracks);
                    s.detail = Some(det);
                    s.now_playing = false;
                }
            }
        });
    }

    pub fn go_back(&mut self) {
        if self.now_playing { self.now_playing = false; return; }
        if let Some(prev) = self.nav_stack.pop() { self.detail = Some(prev); return; }
        if self.detail.is_some() { self.detail = None; return; }
        if self.searching() || self.search_open { self.clear_search(); return; }
        if self.page != Page::Start { self.go(Page::Start); }
    }

    pub fn toggle_like(&mut self, track: &Track) {
        let next = !self.is_liked(&track.id);
        let tid = track.id.clone();
        self.talk.ask("toggle_like", json!({ "track": track, "liked": next }), move |s, r| { // untranslated
            if r["ok"] != true { return; }
            let liked = r["liked"] == true;
            if liked { s.liked_set.insert(tid); } else { s.liked_set.remove(&tid); }
            s.notice(say(if liked { "Saved to Liked" } else { "Removed from Liked" }), false);
        });
    }
    pub fn toggle_like_current(&mut self) {
        if let Some(cur) = self.current_track().cloned() {
            self.toggle_like(&cur);
        }
    }

    pub fn toggle_save_radio(&mut self, station: &Track) {
        let next = !self.is_radio_saved(&station.id);
        let sid = station.id.clone();
        self.talk.ask("radio_save", json!({ "station": station, "saved": next }), move |s, r| { // untranslated
            if r["ok"] != true { return; }
            let saved = r["saved"] == true;
            if saved { s.saved_radio_set.insert(sid); } else { s.saved_radio_set.remove(&sid); }
            s.notice(say(if saved { "Station saved" } else { "Station removed" }), false);
        });
    }

    pub fn toggle_follow(&mut self, kind: &str, item: Card) {
        let next = !item.followed;
        let id = item.id.clone();
        let name = item.title.clone();
        self.talk.ask("toggle_follow", json!({ "kind": kind, "item": item, "followed": next }), move |s, r| { // untranslated
            if r["ok"] != true { return; }
            let followed = r["followed"] == true;
            if let Some(d) = &mut s.detail && d.id == id { d.followed = followed; }
            s.notice(if followed { fill("Following %1", &[&name]) } else { say("Unfollowed") }, false);
        });
    }

    pub fn create_playlist(&mut self, name: &str, items: Vec<Track>) {
        let nm = name.to_owned();
        self.talk.ask("playlist_create", json!({ "name": nm, "items": items }), move |s, r| { // untranslated
            if r["ok"] == true {
                s.load_playlists();
                s.notice(fill("Created playlist \"%1\"", &[&nm]), false);
            } else {
                s.notice(r["error"].as_str().unwrap_or(&say("Could not create playlist")).to_owned(), true);
            }
        });
    }
    pub fn rename_playlist(&mut self, id: &str, name: &str) {
        let pid = id.to_owned();
        let nm = name.to_owned();
        self.talk.ask("playlist_rename", json!({ "playlistId": pid, "name": nm }), move |s, r| { // untranslated
            if r["ok"] == true {
                s.load_playlists();
                if let Some(d) = &mut s.detail && d.id == pid { d.title = nm; }
                s.notice(say("Playlist renamed"), false);
            } else {
                s.notice(r["error"].as_str().unwrap_or(&say("Could not rename")).to_owned(), true);
            }
        });
    }
    pub fn ask_delete_playlist(&mut self, id: String, name: String) {
        self.confirm = Some(ConfirmDialog {
            id,
            title: say("Delete playlist"),
            body: fill("Playlist \"%1\" will be deleted. Songs on your device won't be removed.", &[&name]),
            accept: say("Delete"),
        });
    }
    pub fn submit_confirm(&mut self) {
        let Some(c) = self.confirm.take() else { return };
        let pid = c.id;
        self.talk.ask("playlist_delete", json!({ "playlistId": pid }), move |s, r| { // untranslated
            if r["ok"] == true {
                s.load_playlists();
                if s.detail.as_ref().is_some_and(|d| d.id == pid) { s.detail = None; }
                s.notice(say("Playlist deleted"), false);
            }
        });
    }
    pub fn add_to_playlist(&mut self, pl_id: &str, items: Vec<Track>) {
        self.talk.ask("playlist_add", json!({ "playlistId": pl_id, "items": items }), |s, r| { // untranslated
            if r["ok"] == true {
                s.load_playlists();
                s.notice(say("Added to playlist"), false);
            } else {
                s.notice(r["error"].as_str().unwrap_or(&say("Could not add")).to_owned(), true);
            }
        });
    }
    pub fn remove_from_playlist(&mut self, pl_id: &str, idx: usize) {
        let pid = pl_id.to_owned();
        self.talk.ask("playlist_remove", json!({ "playlistId": pid, "indexes": [idx] }), move |s, r| { // untranslated
            if r["ok"] == true { s.patch_detail_playlist(&pid, r); }
        });
    }
    pub fn move_in_playlist(&mut self, pl_id: &str, from: usize, to: usize) {
        let pid = pl_id.to_owned();
        self.talk.ask("playlist_move", json!({ "playlistId": pid, "from": from, "to": to }), move |s, r| { // untranslated
            if r["ok"] == true { s.patch_detail_playlist(&pid, r); }
        });
    }
    pub fn sort_playlist(&mut self, pl_id: &str, by: &str) {
        let pid = pl_id.to_owned();
        self.talk.ask("playlist_sort", json!({ "playlistId": pid, "by": by }), move |s, r| { // untranslated
            if r["ok"] == true {
                s.patch_detail_playlist(&pid, r);
                s.notice(say("Playlist sorted"), false);
            }
        });
    }
    pub fn undo_detail_playlist(&mut self) {
        let Some(d) = &self.detail else { return };
        if !d.owned || !d.can_undo { return; }
        let pid = d.id.clone();
        self.talk.ask("playlist_undo", json!({ "playlistId": pid }), move |s, r| { // untranslated
            if r["ok"] == true {
                s.patch_detail_playlist(&pid, r);
                s.notice(say("Change undone"), false);
            }
        });
    }
    pub fn redo_detail_playlist(&mut self) {
        let Some(d) = &self.detail else { return };
        if !d.owned || !d.can_redo { return; }
        let pid = d.id.clone();
        self.talk.ask("playlist_redo", json!({ "playlistId": pid }), move |s, r| { // untranslated
            if r["ok"] == true {
                s.patch_detail_playlist(&pid, r);
                s.notice(say("Change redone"), false);
            }
        });
    }
    fn patch_detail_playlist(&mut self, pid: &str, r: &Value) {
        if let Some(d) = &mut self.detail && d.id == pid {
            let tracks = parse_track_list(&r["playlist"]["items"]);
            d.total = tracks.len();
            d.tracks = tracks;
            d.can_undo = r["canUndo"] == true;
            d.can_redo = r["canRedo"] == true;
        }
    }

    pub fn fetch_lyrics_for(&mut self, track: &Track) {
        if track.id.is_empty() || track.live {
            self.lyrics_track_id.clear();
            self.lyrics = LyricsResult::default();
            self.lyrics_loading = false;
            return;
        }
        if self.lyrics_req != 0 {
            let old = self.lyrics_req;
            self.lyrics_req = 0;
            self.talk.cancel(old);
        }
        let tid = track.id.clone();
        self.lyrics_track_id = tid.clone();
        self.lyrics_loading = true;
        let path = if track.source == "local" { track.uri.as_str() } else { "" }; // untranslated
        self.lyrics_req = self.talk.ask_with_id("get_lyrics", json!({ // untranslated
            "trackId": tid,
            "title": track.title,
            "artist": track.artist,
            "album": track.album,
            "durMs": track.dur,
            "path": path,
        }), move |s, r| {
            s.lyrics_req = 0;
            s.lyrics_loading = false;
            if r["ok"] == true && s.lyrics_track_id == tid {
                let lyr = serde_json::from_value::<LyricsResult>(r.clone()).unwrap_or_default();
                let empty = lyr.lines.is_empty() && !lyr.instrumental;
                s.lyrics = lyr;
                if empty && s.now_panel == NowPanel::Lyrics && !s.queue.items.is_empty() {
                    s.now_panel = NowPanel::Queue;
                }
            }
        });
    }

    pub fn rescan_local(&mut self) {
        self.notice(say("Scanning your device's music…"), false);
        self.talk.ask("local_rescan", json!({}), |s, r| { // untranslated
            if r["ok"] == true {
                let n = r["total"].as_u64().unwrap_or(0);
                s.notice(fill("%1 songs on your device", &[&n.to_string()]), false);
                s.load_home();
                if s.page == Page::Library { s.load_lib_section(false); }
            }
        });
    }

    pub fn choose_files(&mut self, tx: &mut Tx) {
        let dir = music_dir();
        tx.open_files(FileDialogOptions { title: say("Open audio file"), directory: Some(dir.into()), ..Default::default() }, |s: &mut App, got, _| {
            if let Ok(Some(paths)) = got {
                let list: Vec<String> = paths.into_iter().map(|p| p.to_string_lossy().into_owned()).collect();
                s.add_local_paths(list, "play", ""); // untranslated
            }
        });
    }

    pub fn choose_import_playlist(&mut self, tx: &mut Tx) {
        let home = env::var("HOME").unwrap_or_default();
        let filters = vec![(say("Playlists"), vec!["m3u".into(), "m3u8".into(), "csv".into()])];
        tx.open_file(FileDialogOptions { title: say("Import playlist (M3U / CSV)"), directory: Some(home.into()), filters, ..Default::default() }, |s: &mut App, got, _| {
            if let Ok(Some(p)) = got {
                let path = p.to_string_lossy().into_owned();
                s.notice(say("Importing playlist…"), false);
                let online = !s.offline;
                s.talk.ask("playlist_import", json!({ "path": path, "resolveOnline": online }), |s, r| { // untranslated
                    s.import_progress = None;
                    if r["ok"] == true {
                        s.load_playlists();
                        let n = r["matched"].as_u64().unwrap_or(0);
                        s.notice(fill("Imported playlist with %1 songs", &[&n.to_string()]), false);
                    } else {
                        s.notice(r["error"].as_str().unwrap_or(&say("Could not import playlist")).to_owned(), true);
                    }
                });
            }
        });
    }

    pub fn export_playlist(&mut self, pl_id: &str, title: &str, format: &str) {
        let ext = if format == "csv" { ".csv" } else { ".m3u8" }; // untranslated
        let dest = format!("{}/{}{ext}", music_dir(), safe_filename(title));
        let dest_cb = dest.clone();
        self.talk.ask("playlist_export", json!({ "playlistId": pl_id, "format": format, "to": dest }), move |s, r| { // untranslated
            if r["ok"] == true {
                s.notice(fill("Exported to %1", &[&dest_cb]), false);
            } else {
                s.notice(r["error"].as_str().unwrap_or(&say("Could not export playlist")).to_owned(), true);
            }
        });
    }

    pub fn add_local_paths(&mut self, paths: Vec<String>, action: &str, playlist_id: &str) {
        if paths.is_empty() { return; }
        let clean: Vec<String> = paths.into_iter().map(|p| p.strip_prefix("file://").unwrap_or(&p).to_owned()).collect();
        let mut opts = json!({ "paths": clean, "action": action });
        if !playlist_id.is_empty() { opts["playlistId"] = json!(playlist_id); }
        let is_pl = action == "playlist"; // untranslated
        let pl_id = playlist_id.to_owned();
        self.talk.ask("local_add_paths", opts, move |s, r| { // untranslated
            if r["ok"] != true {
                s.notice(r["error"].as_str().unwrap_or(&say("Could not open those files")).to_owned(), true);
                return;
            }
            if is_pl {
                let n = r["added"].as_u64().unwrap_or(0);
                s.notice(fill("Added %1 songs to playlist", &[&n.to_string()]), false);
                if let Some(d) = s.detail.clone() && d.id == pl_id {
                    let c = Card { id: d.id, kind: d.kind, source: d.source, title: d.title, owned: d.owned, ..Default::default() };
                    s.open_collection("playlist", c);
                }
            }
        });
    }

    pub fn open_audio_dialog(&mut self) {
        self.audio_open = true;
        self.load_outputs();
    }
    pub fn open_create_playlist(&mut self, tracks: Vec<Track>) { self.pl_dlg = Some(PlDialog::create(tracks)); }
    pub fn open_save_queue_dialog(&mut self) { self.pl_dlg = Some(PlDialog::save_queue()); }
    pub fn open_url_dialog(&mut self) { self.pl_dlg = Some(PlDialog::open_url()); }

    pub fn submit_pl_dialog(&mut self) {
        let Some(d) = self.pl_dlg.take() else { return };
        let val = d.edit.text.trim().to_owned();
        if val.is_empty() { return; }
        match d.mode {
            PlMode::Create | PlMode::AddTrack => self.create_playlist(&val, d.pending),
            PlMode::SaveQueue => self.save_queue_as_playlist(&val),
            PlMode::Rename => self.rename_playlist(&d.target_id, &val),
            PlMode::OpenUrl => self.open_url(&val),
        }
    }

    pub fn open_more_menu(&mut self, anchor: String) {
        self.menu = Some(MenuPopup {
            anchor,
            items: vec![
                MenuItem::item(say("Open audio file…"), "folder", "Ctrl+O", "chooseFiles"), // untranslated
                MenuItem::item(say("Open link or RSS podcast…"), "globe", "Ctrl+U", "openUrl"), // untranslated
                MenuItem::sep(),
                MenuItem::item(say("New playlist…"), "plus", "", "createPlaylist"), // untranslated
                MenuItem::item(say("Import playlist (M3U / CSV)…"), "download", "", "importPlaylist"), // untranslated
                MenuItem::sep(),
                MenuItem::item(say("Sound & equalizer settings…"), "sliders", "", "audioSettings"), // untranslated
                MenuItem::item(say("Rescan device music"), "refresh", "", "rescanLocal"), // untranslated
                MenuItem::item(say("Offline mode"), "wifiOff", "", "toggleOffline").checked(self.offline), // untranslated
            ],
        });
    }

    pub fn open_track_menu(&mut self, track: Track, ctx: TrackMenuCtx, anchor: String) {
        let mut items = vec![
            MenuItem::item(say("Play now"), "play", "", "track:play"), // untranslated
            MenuItem::item(say("Play next"), "playlist", "", "track:next"), // untranslated
            MenuItem::item(say("Add to end of queue"), "plus", "", "track:queue"), // untranslated
        ];
        if !track.live && track.kind != "episode" {
            items.push(MenuItem::item(say("Start radio from this song"), "wifi", "", "track:radio")); // untranslated
        }
        items.push(MenuItem::sep());
        if track.kind == "radio" {
            let saved = self.is_radio_saved(&track.id);
            items.push(MenuItem::item(
                say(if saved { "Remove from my stations" } else { "Save station" }),
                if saved { "heartFill" } else { "heart" }, // untranslated
                "",
                "track:saveRadio", // untranslated
            ));
        } else {
            let liked = self.is_liked(&track.id);
            items.push(MenuItem::item(
                say(if liked { "Unlike" } else { "Like" }),
                if liked { "heartFill" } else { "heart" }, // untranslated
                "",
                "track:like", // untranslated
            ));
            items.push(MenuItem::item(say("Add to playlist…"), "playlist", "", "track:addToPlaylist")); // untranslated
        }
        if !track.artist.is_empty() && track.kind != "radio" {
            items.push(MenuItem::sep());
            items.push(MenuItem::item(say("Go to artist"), "person", "", "track:artist")); // untranslated
        }
        if !track.album.is_empty() && !track.album_id.is_empty() && track.kind != "radio" && track.kind != "episode" {
            items.push(MenuItem::item(say("Go to album"), "disc", "", "track:album")); // untranslated
        }
        if ctx.queue_index.is_some() {
            items.push(MenuItem::sep());
            items.push(MenuItem::item(say("Remove from queue"), "trash", "", "track:removeQueue").danger()); // untranslated
        }
        if ctx.playlist_id.is_some() && ctx.playlist_index.is_some() {
            items.push(MenuItem::sep());
            items.push(MenuItem::item(say("Remove from playlist"), "trash", "", "track:removePlaylist").danger()); // untranslated
        }
        self.menu_track = Some(track);
        self.menu_ctx = ctx;
        self.menu = Some(MenuPopup { anchor, items });
    }

    pub fn open_playlist_menu(&mut self, anchor: String) {
        let Some(d) = &self.detail else { return };
        if !d.owned { return; }
        self.menu = Some(MenuPopup {
            anchor,
            items: vec![
                MenuItem::item(say("Rename playlist…"), "rename", "", "pl:rename"), // untranslated
                MenuItem::sep(),
                MenuItem::item(say("Sort by title"), "sort", "", "pl:sort:title"), // untranslated
                MenuItem::item(say("Sort by artist"), "sort", "", "pl:sort:artist"), // untranslated
                MenuItem::item(say("Sort by album"), "sort", "", "pl:sort:album"), // untranslated
                MenuItem::item(say("Sort by duration"), "sort", "", "pl:sort:duration"), // untranslated
                MenuItem::sep(),
                MenuItem::item(say("Undo last change"), "undo", "", "pl:undo").enabled(d.can_undo), // untranslated
                MenuItem::item(say("Redo change"), "restore", "", "pl:redo").enabled(d.can_redo), // untranslated
                MenuItem::sep(),
                MenuItem::item(say("Export as M3U8…"), "download", "", "pl:export:m3u"), // untranslated
                MenuItem::item(say("Export as CSV…"), "download", "", "pl:export:csv"), // untranslated
                MenuItem::sep(),
                MenuItem::item(say("Delete playlist…"), "trash", "", "pl:delete").danger(), // untranslated
            ],
        });
    }

    pub fn run_action(&mut self, act: &str, tx: &mut Tx) {
        match act {
            "chooseFiles" => self.choose_files(tx), // untranslated
            "openUrl" => self.open_url_dialog(), // untranslated
            "createPlaylist" => self.open_create_playlist(vec![]), // untranslated
            "importPlaylist" => self.choose_import_playlist(tx), // untranslated
            "audioSettings" => self.open_audio_dialog(), // untranslated
            "rescanLocal" => self.rescan_local(), // untranslated
            "toggleOffline" => { // untranslated
                let next = !self.offline;
                self.talk.ask("offline_mode", json!({ "offline": next }), |s, r| { // untranslated
                    if r["ok"] == true {
                        s.offline = r["offline"] == true;
                        let msg = say(if s.offline { "Offline mode enabled" } else { "Back online" });
                        s.notice(msg, false);
                    }
                });
            }
            a if a.starts_with("track:") => { // untranslated
                let Some(tr) = self.menu_track.clone() else { return };
                match &a[6..] {
                    "play" => self.play_track(tr.clone(), tr.title, tr.id), // untranslated
                    "next" => self.queue_add(vec![tr], true), // untranslated
                    "queue" => self.queue_add(vec![tr], false), // untranslated
                    "radio" => self.play_radio_seed(tr), // untranslated
                    "like" => self.toggle_like(&tr), // untranslated
                    "saveRadio" => self.toggle_save_radio(&tr), // untranslated
                    "addToPlaylist" => { // untranslated
                        self.load_playlists();
                        self.pl_dlg = Some(PlDialog::add_track(tr));
                    }
                    "artist" => self.open_collection("artist", Card { id: tr.artist_id, source: tr.source, title: tr.artist, kind: "artist".into(), ..Default::default() }), // untranslated
                    "album" => self.open_collection("album", Card { id: tr.album_id, source: tr.source, title: tr.album, kind: "album".into(), ..Default::default() }), // untranslated
                    "removeQueue" => if let Some(i) = self.menu_ctx.queue_index { self.queue_remove(i); }, // untranslated
                    "removePlaylist" => if let (Some(pid), Some(i)) = (self.menu_ctx.playlist_id.clone(), self.menu_ctx.playlist_index) { self.remove_from_playlist(&pid, i); }, // untranslated
                    _ => {}
                }
            }
            a if a.starts_with("pl:") => { // untranslated
                let Some(d) = self.detail.clone() else { return };
                match &a[3..] {
                    "rename" => self.pl_dlg = Some(PlDialog::rename(d.id, &d.title)), // untranslated
                    s if s.starts_with("sort:") => self.sort_playlist(&d.id, &s[5..]), // untranslated
                    "undo" => self.undo_detail_playlist(), // untranslated
                    "redo" => self.redo_detail_playlist(), // untranslated
                    "export:m3u" => self.export_playlist(&d.id, &d.title, "m3u"), // untranslated
                    "export:csv" => self.export_playlist(&d.id, &d.title, "csv"), // untranslated
                    "delete" => self.ask_delete_playlist(d.id, d.title), // untranslated
                    _ => {}
                }
            }
            _ => {}
        }
    }

    pub fn handle_entry(&mut self, arg: &str) {
        if arg.is_empty() { return; }
        if arg.starts_with("http://") || arg.starts_with("https://") {
            self.open_url(arg);
        } else if let Some(p) = Page::from_id(arg) {
            self.go(p);
        } else if arg == "playing" { // untranslated
            self.now_playing = true;
        } else {
            self.add_local_paths(vec![arg.to_owned()], "play", ""); // untranslated
        }
    }
}

fn view(s: &App, cx: &mut Cx<App>) -> El {
    cx.keyboard_focus_only();
    let (w, h) = cx.window_size();
    let t = &s.theme;
    let rim = if w < 620.0 { 10.0 } else { 16.0 };
    let under: f32 = 44.0 + 2.0 * rim;
    let mini = w < 480.0 || h < 340.0;
    let in_now = s.now_playing && !mini;
    let slim = w < 780.0;
    let show_nav = slim && !in_now && !mini && s.detail.is_none();
    let nav_h: f32 = if show_nav { 44.0 + rim } else { 0.0 };
    let show_dock = s.current_track().is_some() && !in_now && !mini;
    let dock_h: f32 = if show_dock { (if w - 2.0 * rim < 560.0 { 68.0 } else { 80.0 }) + rim } else { 0.0 };
    let foot = rim + nav_h + dock_h;
    let searching = s.searching();

    let tabs_el = |compact: bool| {
        let all: Vec<_> = Page::ALL
            .iter()
            .map(|p| (p.id().to_owned(), if compact && w < 460.0 { p.icon() } else { "" }, p.label()))
            .collect();
        signs(s, "music-pages", s.page.id(), all, |s, id| {
            if let Some(p) = Page::from_id(id) { s.go(p); }
        })
    };

    let mut top = row()
        .key("top")
        .absolute(rim, 0.0)
        .w(w - 2.0 * rim)
        .h(under)
        .gap(8.0)
        .center_y()
        .window_drag();
    if s.can_go_back() && !mini {
        top = top.child(Button::sign("back", say("Back")).size(36.0).go(s, "btn-back", |s, _| s.go_back()).focusable(false));
    } else {
        top = top.child(icon("music", 21.0, t.accent_text));
    }
    let title_str = if mini {
        say("Music")
    } else if in_now {
        say("Now playing")
    } else if let Some(d) = &s.detail {
        if !d.title.is_empty() { d.title.clone() } else { say("Music") }
    } else if searching {
        say("Search")
    } else {
        say("Music")
    };
    if !(w < 520.0 && searching) {
        top = top.child(text(title_str).key("title").role("heading").font(title_font(s, 18.0)).color(t.text).truncate().shrink());
    }
    if !slim && !in_now && !mini && s.detail.is_none() {
        top = top.child(el().grow(1.0)).child(glass(t, 22.0, 0.9).padding(4.0).child(tabs_el(false)));
    }
    top = top.child(el().grow(1.0));

    if !mini && !in_now {
        let sw = (w * if w < 520.0 { 0.42 } else { 0.22 }).clamp(120.0, 280.0);
        let search_box = row().w(sw).shrink_by(0.0).child(boxed(
            t,
            "search",
            input(t, "query", s.kit.typed.get("query").unwrap_or(&s.nothing), &say("Search music, radio, or podcasts"), false)
                .on_edit(edit_access(|s: &mut App| {
                    s.on_query_edited();
                    s.kit.typed.entry("query").or_insert_with(|| TextEdit::new(""))
                }))
                .on_submit(|s: &mut App, tx: &mut Tx| {
                    if !s.search_songs.is_empty() {
                        let songs = s.search_songs.clone();
                        s.play_list(songs, 0, say("Search results"), "search".into(), None); // untranslated
                    } else if !s.typed("query").trim().is_empty() {
                        s.now_playing = false;
                        s.detail = None;
                        s.search_open = true;
                        s.run_search();
                    } else {
                        tx.blur();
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
    }
    if !mini {
        let eq_on = s.state.audio.eq_enabled || s.state.audio.crossfade_ms > 0;
        top = top
            .child(Button::sign("sliders", say("Sound & equalizer")).size(36.0).on(eq_on).go(s, "btn-eq", |s, _| s.open_audio_dialog()).focusable(false))
            .child(Button::sign("more", say("More options")).size(36.0).go(s, "btn-more", |s, _| s.open_more_menu("btn-more".into())).focusable(false));
    }
    top = top.child(window::buttons(s, w < 340.0, cx.is_maximized(), |_, tx| tx.quit()));

    let main_layer: El = if mini {
        player::mini_view(s, w, h, rim, under)
    } else if in_now {
        player::now_playing_view(s, w, h, rim, under)
    } else {
        let room = (w - 2.0 * rim).max(200.0);
        let body = if s.detail.is_some() {
            pages::detail_view(s, room)
        } else if searching {
            pages::search_view(s, room)
        } else {
            match s.page {
                Page::Start => pages::start_view(s, room),
                Page::Library => pages::library_view(s, room),
                Page::Radios => pages::radios_view(s, room),
                Page::Podcasts => pages::podcasts_view(s, room),
            }
        };
        let mut content = col().w(room).shrink_by(0.0).gap(16.0);
        if let Some(pr) = &s.import_progress && pr.total > 0 {
            content = content.child(widgets::notice_banner(
                s,
                "import-prog",
                "download",
                t.accent_text,
                say("Importing playlist…"),
                format!("{} / {} · {}", pr.done, pr.total, pr.current),
                None::<(String, fn(&mut App, &mut Tx))>,
            ));
        }
        content = content.child(body).pb(foot);
        col()
            .key(format!("scroll-{}", if s.detail.is_some() { "detail" } else if searching { "search" } else { s.page.id() }))
            .absolute(0.0, under)
            .size(w, (h - under).max(40.0))
            .px(rim)
            .scroll(ScrollSpec::default())
            .child(content)
    };

    let bottom_nav = show_nav.then(|| {
        row().key("nav-place").pin(Some(rim), None, Some(rim), Some(rim)).justify_center()
            .child(glass(t, 26.0, 0.92).padding(4.0).child(tabs_el(true)))
    });

    let dock = show_dock.then(|| player::dock_view(s, w, h, rim, nav_h)).flatten();

    let toast = s.toast.as_ref().map(|(what, bad)| {
        row().key("toast-place").pin(Some(rim), None, Some(rim), Some(foot + 8.0)).justify_center()
            .child(glass(t, 22.0, 0.92).key("toast").role("status").label(what.clone())
                .child(row().h(42.0).px(18.0).center_y().child(text(what.clone()).font(font(13.0, 600.0)).color(if *bad { t.danger } else { t.text }))))
    });

    let root = window::ground(s)
        .on_drop_files(|s: &mut App, paths, _| {
            let list: Vec<String> = paths.into_iter().map(|p| p.to_string_lossy().into_owned()).collect();
            if list.is_empty() { return; }
            if let Some(d) = &s.detail && d.owned {
                let pid = d.id.clone();
                s.add_local_paths(list, "playlist", &pid); // untranslated
            } else {
                s.add_local_paths(list, "play", ""); // untranslated
            }
        })
        .child(main_layer)
        .child(top)
        .children(dock)
        .children(bottom_nav)
        .children(toast)
        .children(dialogs::menu_view(s))
        .children(dialogs::audio_dialog_view(s, w))
        .children(dialogs::playlist_dialog_view(s))
        .children(dialogs::confirm_dialog_view(s));
    window::edges(root)
}

fn keys(s: &mut App, e: &KeyEvent, tx: &mut Tx) -> bool {
    if s.any_modal() {
        if e.key == Key::Escape {
            if s.menu.is_some() { s.menu = None; }
            else if s.audio_open { s.audio_open = false; }
            else if s.pl_dlg.is_some() { s.pl_dlg = None; }
            else if s.confirm.is_some() { s.confirm = None; }
            return true;
        }
        return false;
    }
    let typing = tx.text_focused();
    let ctrl = e.mods.ctrl;
    let alt = e.mods.alt;
    let shift = e.mods.shift;
    match &e.key {
        Key::Escape if !typing => {
            if s.now_playing { s.now_playing = false; return true; }
            if s.can_go_back() { s.go_back(); return true; }
            return false;
        }
        Key::Function(11) => tx.toggle_maximized(),
        Key::Command('f') => { s.now_playing = false; tx.focus("query", false); }
        Key::Command('o') => s.choose_files(tx),
        Key::Command('u') => s.open_url_dialog(),
        Key::Command('q') => tx.quit(),
        Key::Command('z') if shift => s.redo_detail_playlist(),
        Key::Command('z') => s.undo_detail_playlist(),
        Key::Command('y') => s.redo_detail_playlist(),
        Key::Left if alt && s.can_go_back() => s.go_back(),
        Key::Command('1') if !shift => s.go(Page::Start),
        Key::Command('2') if !shift => s.go(Page::Library),
        Key::Command('3') if !shift => s.go(Page::Radios),
        Key::Command('4') if !shift => s.go(Page::Podcasts),
        _ if !typing && !ctrl && !alt => match &e.key {
            Key::Text(ch) if ch == "/" => { s.now_playing = false; tx.focus("query", false); }
            Key::Text(ch) if ch == " " => s.toggle_play(),
            Key::Text(ch) if ch.eq_ignore_ascii_case("k") => s.toggle_play(),
            Key::Right => s.seek_by(5000),
            Key::Text(ch) if ch.eq_ignore_ascii_case("l") => s.seek_by(5000),
            Key::Left => s.seek_by(-5000),
            Key::Text(ch) if ch.eq_ignore_ascii_case("j") => s.seek_by(-5000),
            Key::PageDown => s.next_track(),
            Key::Text(ch) if ch.eq_ignore_ascii_case("n") => s.next_track(),
            Key::PageUp => s.prev_track(),
            Key::Text(ch) if ch.eq_ignore_ascii_case("p") => s.prev_track(),
            Key::Up => s.step_volume(0.05),
            Key::Down => s.step_volume(-0.05),
            Key::Text(ch) if ch.eq_ignore_ascii_case("m") => s.toggle_mute(),
            Key::Text(ch) if ch.eq_ignore_ascii_case("s") => s.toggle_shuffle(),
            Key::Text(ch) if ch.eq_ignore_ascii_case("r") => s.cycle_repeat(),
            Key::Text(ch) if ch.eq_ignore_ascii_case("d") => s.toggle_like_current(),
            Key::Text(ch) if ch == "]" => s.step_rate(0.25),
            Key::Text(ch) if ch == "[" => s.step_rate(-0.25),
            Key::Text(ch) if ch == "=" => s.set_rate(1.0),
            Key::Backspace if s.can_go_back() => s.go_back(),
            _ => return false,
        },
        _ => return false,
    }
    true
}

pub fn main() {
    let spec = AppSpec::<App> {
        min_size: Some((300.0, 240.0)),
        on_key: Some(keys),
        ..AppSpec::new(say("Music"), (1320.0, 840.0), App::new, view)
    };
    window::run(
        "org.nakar.music",
        spec,
        |handle| {
            let mut s = App::new();
            s.handle = Some(handle.clone());
            s.refresh_ambient();
            let entry = env::var("NAKAR_WITH")
                .ok()
                .filter(|v| !v.is_empty())
                .map(|v| format!("with:{v}"))
                .or_else(|| env::var("NAKAR_FILE").ok().filter(|v| !v.is_empty()))
                .or_else(|| env::args().nth(1).filter(|v| !v.is_empty()));
            s.pending_entry = entry;
            if let Err(e) = s.talk.start(handle) {
                s.notice(fill("Music will restart the next time you use it", &[]) + &format!(": {e}"), true);
            } else {
                s.subscribe();
            }
            s
        },
        |_, _| CloseResponse::Close,
    );
}

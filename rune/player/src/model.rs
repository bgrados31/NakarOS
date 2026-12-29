//! Data structures, prefs persistence (`player.json`), library grouping, sorting, and search.
use nakar_kit::{
    blood,
    words::{fill, fold, say},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    env, fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

pub const AUDIO_EXTS: &[&str] = &[
    "mp3", "flac", "ogg", "oga", "opus", "wav", "m4a", "aac", "wma", "aiff", "aif", "ape", "wv",
    "mka", "weba",
];

pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64)
}

pub fn state_dir() -> PathBuf {
    env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|p| !p.as_os_str().is_empty())
        .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/state")))
        .unwrap_or_else(|| PathBuf::from("/tmp"))
}

pub fn cache_dir() -> PathBuf {
    env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .filter(|p| !p.as_os_str().is_empty())
        .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))
        .unwrap_or_else(|| PathBuf::from("/tmp"))
}

pub fn music_dir() -> PathBuf {
    if let Some(m) = env::var_os("XDG_MUSIC_DIR").filter(|v| !v.is_empty()) {
        return PathBuf::from(m);
    }
    let home = env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/"));
    for name in ["Music", "Música"] { // untranslated
        let p = home.join(name);
        if p.is_dir() {
            return p;
        }
    }
    home.join("Music") // untranslated
}

pub fn artwork_cache_path(song_path: &str) -> PathBuf {
    let mut h: u64 = 14695981039346656037;
    for b in song_path.as_bytes() {
        h ^= u64::from(*b);
        h = h.wrapping_mul(1099511628211);
    }
    cache_dir().join("nakar/artworks").join(format!("p-{h:016x}.jpg"))
}

pub fn file_name(p: &str) -> String {
    Path::new(p)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| p.to_owned())
}

pub fn file_stem(p: &str) -> String {
    let name = file_name(p);
    match name.rfind('.') {
        Some(i) if i > 0 => name[..i].to_owned(),
        _ => name,
    }
}

pub fn file_ext(p: &str) -> String {
    Path::new(p)
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default()
}

pub fn file_dir(p: &str) -> String {
    Path::new(p)
        .parent()
        .map(|d| d.to_string_lossy().into_owned())
        .unwrap_or_default()
}

pub fn is_audio_file(p: &str) -> bool {
    let ext = file_ext(p);
    AUDIO_EXTS.contains(&ext.as_str())
}

pub fn use_comma_decimal() -> bool {
    let loc = env::var("LC_NUMERIC")
        .ok()
        .filter(|v| !v.is_empty())
        .or_else(|| env::var("LC_ALL").ok().filter(|v| !v.is_empty()))
        .or_else(|| env::var("LANG").ok().filter(|v| !v.is_empty()))
        .unwrap_or_default()
        .to_lowercase();
    let short = loc.split(['_', '-', '.', '@']).next().unwrap_or("");
    matches!(
        short,
        "es" | "fr" | "de" | "it" | "pt" | "nl" | "pl" | "ru" | "uk" | "cs" | "sv" | "da" | "fi" | "no" | "nb" | "nn" | "ro" | "tr" | "ca" | "eu" | "gl"
    )
}

pub fn speed_text(rate: f64) -> String {
    let s = if (rate - rate.round()).abs() < 0.001 {
        format!("{}", rate.round() as i32)
    } else if ((rate * 10.0) - (rate * 10.0).round()).abs() < 0.01 {
        format!("{rate:.1}")
    } else {
        format!("{rate:.2}")
    };
    let s = if use_comma_decimal() { s.replace('.', ",") } else { s };
    format!("{s}×") // untranslated
}

pub fn plural(n: usize, one: &str, many: &str) -> String {
    let word = if n == 1 { say(one) } else { say(many) };
    format!("{n} {word}") // untranslated
}

pub fn span_text(items: &[Song]) -> String {
    let total_ms: i64 = items.iter().map(|it| it.dur as i64).sum();
    let (h, m) = blood::player_span_hm(total_ms);
    if h == 0 && m == 0 {
        String::new()
    } else if h == 0 {
        format!("{m} min") // untranslated
    } else if m == 0 {
        format!("{h} h") // untranslated
    } else {
        format!("{h} h {m} min") // untranslated
    }
}

pub fn sort_options() -> Vec<(&'static str, String)> {
    vec![
        ("title", say("Title")),
        ("artist", say("Artist")),
        ("album", say("Album")),
        ("new", say("Recently added")),
        ("plays", say("Most played")),
        ("dur", say("Duration")),
    ]
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Song {
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub dir: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub artist: String,
    #[serde(default)]
    pub album: String,
    #[serde(rename = "albumArtist", default)]
    pub album_artist: String,
    #[serde(default)]
    pub track: u32,
    #[serde(default)]
    pub disc: u32,
    #[serde(default)]
    pub year: u32,
    #[serde(default)]
    pub genre: String,
    #[serde(default)]
    pub dur: u64,
    #[serde(default)]
    pub size: u64,
    #[serde(default)]
    pub mtime: i64,
    #[serde(default)]
    pub cover: String,
}

impl Song {
    pub fn from_path(path: String) -> Self {
        let name = file_name(&path);
        let dir = file_dir(&path);
        Self {
            path,
            name,
            dir,
            ..Default::default()
        }
    }

    pub fn display_title(&self) -> String {
        if !self.title.trim().is_empty() {
            self.title.trim().to_owned()
        } else {
            file_stem(if self.name.is_empty() { &self.path } else { &self.name })
        }
    }

    pub fn search_line(&self) -> String {
        let hay = format!(
            "{} {} {} {} {} {} {}",
            self.title,
            self.artist,
            self.album,
            self.album_artist,
            self.genre,
            if self.year > 0 { self.year.to_string() } else { String::new() },
            self.name
        );
        let t = self.title.replace(['\t', '\n', '\r'], " ");
        let h = hay.replace(['\t', '\n', '\r'], " ");
        format!("{t}\t{h}\n")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThingKind {
    Album,
    Artist,
    List,
    Genre,
    Song,
}

#[derive(Clone, Debug)]
pub struct Thing {
    pub id: String,
    pub kind: ThingKind,
    pub title: String,
    pub artist: String,
    pub text: String,
    pub year: u32,
    pub time: i64,
    pub cover: String,
    pub icon: &'static str,
    pub auto: bool,
    pub name: Option<String>,
    pub items: Vec<Song>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct UserList {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub count: usize,
    #[serde(default)]
    pub mtime: i64,
    #[serde(default)]
    pub items: Vec<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct RecentEntry {
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub time: i64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct LastSession {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub paths: Vec<String>,
    #[serde(default)]
    pub at: usize,
    #[serde(default)]
    pub pos: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Prefs {
    #[serde(default = "default_vol")]
    pub volume: f64,
    #[serde(default = "default_speed")]
    pub speed: f64,
    #[serde(default)]
    pub shuffle: bool,
    #[serde(default)]
    pub recent: Vec<RecentEntry>,
    #[serde(default)]
    pub favs: Vec<String>,
    #[serde(default)]
    pub plays: HashMap<String, u64>,
    #[serde(default)]
    pub places: HashMap<String, i64>,
    #[serde(default)]
    pub last: Option<LastSession>,
    #[serde(default = "default_sort")]
    pub sort: String,
}

fn default_vol() -> f64 { 0.8 }
fn default_speed() -> f64 { 1.0 }
fn default_sort() -> String { "title".into() } // untranslated

impl Default for Prefs {
    fn default() -> Self {
        Self {
            volume: 0.8,
            speed: 1.0,
            shuffle: false,
            recent: Vec::new(),
            favs: Vec::new(),
            plays: HashMap::new(),
            places: HashMap::new(),
            last: None,
            sort: default_sort(),
        }
    }
}

impl Prefs {
    pub fn file_path() -> PathBuf {
        state_dir().join("nakar/player.json")
    }

    pub fn load() -> Self {
        let p = Self::file_path();
        let mut prefs: Self = fs::read_to_string(&p)
            .ok()
            .and_then(|txt| serde_json::from_str(&txt).ok())
            .unwrap_or_default();
        prefs.volume = prefs.volume.clamp(0.0, 1.0);
        prefs.speed = blood::player_nearest_speed(prefs.speed);
        if !["title", "artist", "album", "new", "plays", "dur"].contains(&prefs.sort.as_str()) {
            prefs.sort = default_sort();
        }
        prefs
    }

    pub fn save(&self) {
        let p = Self::file_path();
        if let Some(dir) = p.parent() {
            let _ = fs::create_dir_all(dir);
        }
        let Ok(json) = serde_json::to_string_pretty(self) else { return };
        let tmp = p.with_extension("json.tmp");
        if fs::write(&tmp, json).is_ok() {
            let _ = fs::rename(&tmp, &p);
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct LyricsLine {
    pub t: i64,
    pub text: String,
}

#[derive(Clone, Debug, Default)]
pub struct LyricsData {
    pub sync: bool,
    pub lines: Vec<LyricsLine>,
    pub ready: bool,
}

#[derive(Clone, Debug, Default)]
pub struct TagInfo {
    pub ok: bool,
    pub msg: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub date: String,
    pub track: String,
    pub genre: String,
    pub cover: bool,
    pub cover_ok: bool,
}

/// Splits contributing artist credits on `;`, `feat.`, `ft.`, or ` / ` (case-insensitive).
pub fn split_artists(song: &Song) -> Vec<String> {
    let raw = if !song.artist.trim().is_empty() {
        song.artist.as_str()
    } else {
        song.album_artist.as_str()
    };
    if raw.trim().is_empty() {
        return Vec::new();
    }
    let mut parts = Vec::new();
    let lower = raw.to_lowercase();
    let mut start = 0usize;
    let mut i = 0usize;
    let bytes = lower.as_bytes();
    while i < bytes.len() {
        let sep_len = if bytes[i] == b';' {
            1
        } else if lower[i..].starts_with(" / ") {
            3
        } else if i > 0 && bytes[i - 1].is_ascii_whitespace() && lower[i..].starts_with("feat. ") {
            6
        } else if i > 0 && bytes[i - 1].is_ascii_whitespace() && lower[i..].starts_with("feat ") {
            5
        } else if i > 0 && bytes[i - 1].is_ascii_whitespace() && lower[i..].starts_with("ft. ") {
            4
        } else if i > 0 && bytes[i - 1].is_ascii_whitespace() && lower[i..].starts_with("ft ") {
            3
        } else {
            0
        };
        if sep_len > 0 {
            let seg = raw[start..i].trim();
            if !seg.is_empty() {
                parts.push(seg.to_owned());
            }
            start = i + sep_len;
            i = start;
        } else {
            // Advance one UTF-8 character safely
            let ch = lower[i..].chars().next().map_or(1, char::len_utf8);
            i += ch;
        }
    }
    let tail = raw[start..].trim();
    if !tail.is_empty() {
        parts.push(tail.to_owned());
    }
    parts
}

#[derive(Default)]
pub struct Library {
    pub items: Vec<Song>,
    pub ready: bool,
    pub gone: HashSet<String>,
    pub own: Vec<UserList>,

    pub by_path: HashMap<String, usize>,
    pub albums: Vec<Thing>,
    pub album_of: HashMap<String, usize>,
    pub artists: Vec<Thing>,
    pub lists: Vec<Thing>,
    pub recent_things: Vec<Thing>,
    pub new_albums: Vec<Thing>,
    pub forgotten: Vec<Thing>,
    pub genres: Vec<Thing>,
}

impl Library {
    pub fn set_items(&mut self, incoming: Vec<Song>, is_final: bool, prefs: &Prefs) {
        if is_final {
            let incoming_set: HashSet<&str> = incoming.iter().map(|s| s.path.as_str()).collect();
            self.gone.retain(|p| incoming_set.contains(p.as_str()));
        }
        self.items = incoming
            .into_iter()
            .filter(|s| !self.gone.contains(&s.path))
            .collect();
        if is_final {
            self.ready = true;
        }
        self.rebuild(prefs, now_ms());
    }

    pub fn forget(&mut self, paths: &[String], prefs: &Prefs) {
        for p in paths {
            self.gone.insert(p.clone());
        }
        self.items.retain(|s| !self.gone.contains(&s.path));
        self.rebuild(prefs, now_ms());
    }

    pub fn recall(&mut self, paths: &[String]) {
        for p in paths {
            self.gone.remove(p);
        }
    }

    pub fn song(&self, path: &str) -> Option<&Song> {
        self.by_path.get(path).and_then(|&i| self.items.get(i))
    }

    pub fn some(&self, paths: &[String]) -> Vec<Song> {
        paths.iter().filter_map(|p| self.song(p).cloned()).collect()
    }

    pub fn rebuild(&mut self, prefs: &Prefs, now: i64) {
        self.by_path.clear();
        for (i, s) in self.items.iter().enumerate() {
            self.by_path.insert(s.path.clone(), i);
        }

        // Albums keyed by fold(album) | fold(albumArtist || dir)
        let mut album_map: HashMap<String, (String, Vec<Song>)> = HashMap::new();
        for s in &self.items {
            if s.album.trim().is_empty() {
                continue;
            }
            let by = if !s.album_artist.trim().is_empty() { &s.album_artist } else { &s.dir };
            let k = format!("{}|{}", fold(&s.album), fold(by));
            album_map
                .entry(k)
                .or_insert_with(|| (s.album.clone(), Vec::new()))
                .1
                .push(s.clone());
        }
        let mut albums: Vec<Thing> = album_map
            .into_iter()
            .map(|(k, (title, mut tracks))| {
                tracks.sort_by(|a, b| {
                    a.disc
                        .cmp(&b.disc)
                        .then_with(|| a.track.cmp(&b.track))
                        .then_with(|| fold(&a.name).cmp(&fold(&b.name)))
                });
                let first = &tracks[0];
                let same = tracks.iter().all(|it| it.artist == first.artist);
                let artist = if !first.album_artist.trim().is_empty() {
                    first.album_artist.clone()
                } else if same {
                    first.artist.clone()
                } else {
                    say("Various artists")
                };
                let text = if !artist.is_empty() { artist.clone() } else { say("Unknown artist") };
                let year = first.year;
                let cover = tracks
                    .iter()
                    .find(|it| !it.cover.is_empty())
                    .map(|it| it.cover.clone())
                    .unwrap_or_default();
                let time = tracks.iter().map(|it| it.mtime).max().unwrap_or(0);
                Thing {
                    id: format!("album:{k}"),
                    kind: ThingKind::Album,
                    title,
                    artist,
                    text,
                    year,
                    time,
                    cover,
                    icon: "disc",
                    auto: false,
                    name: None,
                    items: tracks,
                }
            })
            .collect();
        albums.sort_by(|a, b| fold(&a.title).cmp(&fold(&b.title)));
        self.album_of.clear();
        for (ai, al) in albums.iter().enumerate() {
            for s in &al.items {
                self.album_of.insert(s.path.clone(), ai);
            }
        }
        self.albums = albums;

        // Artists (split on `;`, `feat.`, `ft.`, `/`)
        let mut artist_map: HashMap<String, (String, Vec<Song>)> = HashMap::new();
        for s in &self.items {
            for name in split_artists(s) {
                let k = fold(&name);
                artist_map
                    .entry(k)
                    .or_insert_with(|| (name, Vec::new()))
                    .1
                    .push(s.clone());
            }
        }
        let mut artists: Vec<Thing> = artist_map
            .into_iter()
            .map(|(k, (title, mut tracks))| {
                tracks.sort_by(|a, b| {
                    fold(&a.album)
                        .cmp(&fold(&b.album))
                        .then_with(|| a.disc.cmp(&b.disc))
                        .then_with(|| a.track.cmp(&b.track))
                        .then_with(|| fold(&a.title).cmp(&fold(&b.title)))
                });
                let tk = fold(&title);
                let cover = tracks
                    .iter()
                    .find(|it| !it.cover.is_empty() && fold(&it.album_artist) == tk)
                    .or_else(|| tracks.iter().find(|it| !it.cover.is_empty()))
                    .map(|it| it.cover.clone())
                    .unwrap_or_default();
                let text = plural(tracks.len(), "song", "songs");
                Thing {
                    id: format!("artist:{k}"),
                    kind: ThingKind::Artist,
                    title,
                    artist: String::new(),
                    text,
                    year: 0,
                    time: 0,
                    cover,
                    icon: "person",
                    auto: false,
                    name: None,
                    items: tracks,
                }
            })
            .collect();
        artists.sort_by(|a, b| fold(&a.title).cmp(&fold(&b.title)));
        self.artists = artists;

        // Auto + user playlists
        let mut most_played: Vec<Song> = self
            .items
            .iter()
            .filter(|it| prefs.plays.get(&it.path).copied().unwrap_or(0) > 1)
            .cloned()
            .collect();
        most_played.sort_by(|a, b| {
            let pa = prefs.plays.get(&a.path).copied().unwrap_or(0);
            let pb = prefs.plays.get(&b.path).copied().unwrap_or(0);
            pb.cmp(&pa).then_with(|| fold(&a.title).cmp(&fold(&b.title)))
        });
        most_played.truncate(50);

        let mut recently_added = self.sorted("new", &prefs.plays);
        recently_added.truncate(50);

        let fav_items = self.some(&prefs.favs);
        let mut lists = vec![
            Thing {
                id: "list:favs".into(),
                kind: ThingKind::List,
                title: say("Favorites"),
                artist: String::new(),
                text: plural(fav_items.len(), "song", "songs"),
                year: 0,
                time: 0,
                cover: String::new(),
                icon: "heartFill",
                auto: true,
                name: None,
                items: fav_items,
            },
            Thing {
                id: "list:plays".into(),
                kind: ThingKind::List,
                title: say("Most played"),
                artist: String::new(),
                text: plural(most_played.len(), "song", "songs"),
                year: 0,
                time: 0,
                cover: String::new(),
                icon: "bolt",
                auto: true,
                name: None,
                items: most_played,
            },
            Thing {
                id: "list:new".into(),
                kind: ThingKind::List,
                title: say("Recently added"),
                artist: String::new(),
                text: plural(recently_added.len(), "song", "songs"),
                year: 0,
                time: 0,
                cover: String::new(),
                icon: "clock",
                auto: true,
                name: None,
                items: recently_added,
            },
        ];
        for l in &self.own {
            let items = self.some(&l.items);
            let cover = items
                .iter()
                .find(|it| !it.cover.is_empty())
                .map(|it| it.cover.clone())
                .unwrap_or_default();
            let text = plural(items.len(), "song", "songs");
            lists.push(Thing {
                id: format!("list:own:{}", l.name),
                kind: ThingKind::List,
                title: l.name.clone(),
                artist: String::new(),
                text,
                year: 0,
                time: l.mtime,
                cover,
                icon: "playlist",
                auto: false,
                name: Some(l.name.clone()),
                items,
            });
        }
        self.lists = lists;

        // Recent things (grouped: once per multi-song album)
        let mut seen = HashSet::new();
        let mut recent = Vec::new();
        for r in &prefs.recent {
            let Some(song) = self.song(&r.path) else { continue };
            let album_opt = self
                .album_of
                .get(&song.path)
                .and_then(|&i| self.albums.get(i))
                .filter(|a| a.items.len() > 1);
            let key = album_opt.map_or_else(|| song.path.clone(), |a| a.id.clone());
            if !seen.insert(key) {
                continue;
            }
            if let Some(a) = album_opt {
                recent.push(a.clone());
            } else {
                recent.push(Thing {
                    id: format!("song:{}", song.path),
                    kind: ThingKind::Song,
                    title: song.display_title(),
                    artist: song.artist.clone(),
                    text: song.artist.clone(),
                    year: song.year,
                    time: r.time,
                    cover: song.cover.clone(),
                    icon: "music",
                    auto: false,
                    name: None,
                    items: vec![song.clone()],
                });
            }
            if recent.len() >= 16 {
                break;
            }
        }
        self.recent_things = recent;

        // New albums
        let mut new_albums = self.albums.clone();
        new_albums.sort_by(|a, b| b.time.cmp(&a.time));
        new_albums.truncate(16);
        self.new_albums = new_albums;

        // Forgotten: played > 1 time, none heard in last 30 days
        let mut last_seen: HashMap<&str, i64> = HashMap::new();
        for r in &prefs.recent {
            last_seen
                .entry(r.path.as_str())
                .and_modify(|t| {
                    if r.time > *t { *t = r.time; }
                })
                .or_insert(r.time);
        }
        let cutoff = now - 30 * 86_400_000;
        let mut forgotten: Vec<Thing> = self
            .albums
            .iter()
            .filter(|a| {
                a.items.iter().any(|it| prefs.plays.get(&it.path).copied().unwrap_or(0) > 1)
                    && a.items.iter().all(|it| last_seen.get(it.path.as_str()).copied().unwrap_or(0) <= cutoff)
            })
            .take(16)
            .cloned()
            .collect();
        forgotten.sort_by(|a, b| fold(&a.title).cmp(&fold(&b.title)));
        self.forgotten = forgotten;

        // Genres (>= 5 songs, max 12)
        let mut genre_map: HashMap<String, (String, Vec<Song>)> = HashMap::new();
        for s in &self.items {
            if s.genre.trim().is_empty() {
                continue;
            }
            let k = fold(&s.genre);
            genre_map
                .entry(k)
                .or_insert_with(|| (s.genre.clone(), Vec::new()))
                .1
                .push(s.clone());
        }
        let mut genres: Vec<Thing> = genre_map
            .into_iter()
            .filter(|(_, (_, items))| items.len() >= 5)
            .map(|(k, (title, items))| {
                let text = plural(items.len(), "song", "songs");
                let cover = items
                    .iter()
                    .find(|it| !it.cover.is_empty())
                    .map(|it| it.cover.clone())
                    .unwrap_or_default();
                Thing {
                    id: format!("genre:{k}"),
                    kind: ThingKind::Genre,
                    title,
                    artist: String::new(),
                    text,
                    year: 0,
                    time: 0,
                    cover,
                    icon: "music",
                    auto: false,
                    name: None,
                    items,
                }
            })
            .collect();
        genres.sort_by(|a, b| b.items.len().cmp(&a.items.len()).then_with(|| fold(&a.title).cmp(&fold(&b.title))));
        genres.truncate(12);
        self.genres = genres;
    }

    pub fn sorted(&self, sort_id: &str, plays: &HashMap<String, u64>) -> Vec<Song> {
        let mut list = self.items.clone();
        match sort_id {
            "new" => list.sort_by(|a, b| b.mtime.cmp(&a.mtime)),
            "plays" => list.sort_by(|a, b| {
                let pa = plays.get(&a.path).copied().unwrap_or(0);
                let pb = plays.get(&b.path).copied().unwrap_or(0);
                pb.cmp(&pa).then_with(|| fold(&a.title).cmp(&fold(&b.title)))
            }),
            "dur" => list.sort_by(|a, b| b.dur.cmp(&a.dur)),
            "artist" => list.sort_by(|a, b| {
                fold(&a.artist)
                    .cmp(&fold(&b.artist))
                    .then_with(|| fold(&a.album).cmp(&fold(&b.album)))
                    .then_with(|| a.disc.cmp(&b.disc))
                    .then_with(|| a.track.cmp(&b.track))
                    .then_with(|| fold(&a.title).cmp(&fold(&b.title)))
            }),
            "album" => list.sort_by(|a, b| {
                fold(&a.album)
                    .cmp(&fold(&b.album))
                    .then_with(|| a.disc.cmp(&b.disc))
                    .then_with(|| a.track.cmp(&b.track))
                    .then_with(|| fold(&a.title).cmp(&fold(&b.title)))
            }),
            _ => list.sort_by(|a, b| {
                fold(&a.title)
                    .cmp(&fold(&b.title))
                    .then_with(|| fold(&a.artist).cmp(&fold(&b.artist)))
            }),
        }
        list
    }

    pub fn album_for_path(&self, path: &str) -> Option<&Thing> {
        self.album_of.get(path).and_then(|&i| self.albums.get(i))
    }

    pub fn find_artist(&self, name: &str) -> Option<&Thing> {
        let target = fold(name);
        self.artists.iter().find(|a| fold(&a.title) == target)
    }

    pub fn albums_of(&self, artist: &Thing) -> Vec<Thing> {
        let mut seen = HashSet::new();
        let mut out = Vec::new();
        for s in &artist.items {
            if let Some(a) = self.album_for_path(&s.path)
                && seen.insert(a.id.clone())
            {
                out.push(a.clone());
            }
        }
        out.sort_by(|a, b| b.year.cmp(&a.year));
        out
    }

    pub fn find(&self, id: &str) -> Option<&Thing> {
        if id.starts_with("genre:") {
            self.genres.iter().find(|g| g.id == id)
        } else if id.starts_with("album:") {
            self.albums.iter().find(|a| a.id == id)
        } else if id.starts_with("artist:") {
            self.artists.iter().find(|a| a.id == id)
        } else {
            self.lists.iter().find(|l| l.id == id)
        }
    }

    pub fn search(&self, query: &str) -> (Vec<Song>, Vec<Thing>) {
        let q = query.trim();
        if q.is_empty() {
            return (Vec::new(), Vec::new());
        }
        // Songs via Blood accent-folded multi-word search
        let mut lines = String::with_capacity(self.items.len() * 64);
        for s in &self.items {
            lines.push_str(&s.search_line());
        }
        let idxs = blood::player_search(q, &lines, 300);
        let songs: Vec<Song> = idxs.into_iter().filter_map(|i| self.items.get(i).cloned()).collect();

        // Artists, albums, non-empty playlists
        let folded_q = fold(q);
        let words: Vec<&str> = folded_q.split_whitespace().collect();
        let hit = |title: &str| {
            let f = fold(title);
            words.iter().all(|w| f.contains(w))
        };
        let mut things: Vec<Thing> = Vec::new();
        things.extend(self.artists.iter().filter(|a| hit(&a.title)).take(6).cloned());
        things.extend(self.albums.iter().filter(|a| hit(&a.title)).take(10).cloned());
        things.extend(
            self.lists
                .iter()
                .filter(|l| !l.items.is_empty() && hit(&l.title))
                .take(6)
                .cloned(),
        );
        (songs, things)
    }
}

pub fn plural_selected(n: usize) -> String {
    let w = if n == 1 {
        nakar_kit::words::said("selected", "feminine") // untranslated
    } else {
        nakar_kit::words::said("selected", "feminine plural") // untranslated
    };
    format!("{n} {w}") // untranslated
}

pub fn added_to_list_msg(n: usize, name: &str) -> String {
    if n == 1 {
        fill("1 song added to \"%1\"", &[name])
    } else {
        fill("%1 songs added to \"%2\"", &[&n.to_string(), name])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk_song(path: &str, title: &str, artist: &str, album_artist: &str, album: &str, track: u32, genre: &str, mtime: i64) -> Song {
        Song {
            path: path.into(),
            name: file_name(path),
            dir: file_dir(path),
            title: title.into(),
            artist: artist.into(),
            album: album.into(),
            album_artist: album_artist.into(),
            track,
            disc: 1,
            year: 2024,
            genre: genre.into(),
            dur: 180_000,
            size: 1024,
            mtime,
            cover: String::new(),
        }
    }

    #[test]
    fn groups_albums_guest_artists_and_genres() {
        let mut items = Vec::new();
        for i in 1..=5 {
            items.push(mk_song(
                &format!("/m/A/{i}.mp3"),
                &format!("Song {i}"),
                if i == 3 { "Marina feat. Teo Ñu" } else { "Marina" },
                "Marina",
                "Orilla",
                i,
                "Indie",
                i as i64 * 1000,
            ));
        }
        items.push(mk_song("/m/B/1.mp3", "Dársena", "Teo Ñu", "Teo Ñu", "Puerto", 1, "Rock", 9000));
        let mut prefs = Prefs::default();
        prefs.favs = vec!["/m/A/1.mp3".into()];
        prefs.plays.insert("/m/A/1.mp3".into(), 3);
        let mut lib = Library::default();
        lib.set_items(items, true, &prefs);
        assert!(lib.ready);
        assert_eq!(lib.albums.len(), 2);
        assert_eq!(lib.artists.len(), 2);
        assert_eq!(lib.genres.len(), 1); // Rock has only 1 song, Indie has 5
        assert_eq!(lib.genres[0].title, "Indie");
        let (songs, things) = lib.search("darsena");
        assert_eq!(songs.len(), 1);
        assert_eq!(songs[0].title, "Dársena");
        assert!(things.is_empty());
        let (_s2, t2) = lib.search("orilla");
        assert!(t2.iter().any(|t| t.kind == ThingKind::Album && t.title == "Orilla"));
    }
}

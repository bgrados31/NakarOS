//! Data models, tolerant JSON parsers, navigation enums, and localized labels for Music.
use nakar_kit::{
    place,
    words::{said, say},
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Chapter {
    pub title: String,
    #[serde(rename = "startMs")]
    pub start_ms: i64,
    #[serde(rename = "endMs")]
    pub end_ms: Option<i64>,
    pub url: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Track {
    pub id: String,
    pub source: String,
    pub kind: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    #[serde(rename = "artistId")]
    pub artist_id: String,
    #[serde(rename = "albumId")]
    pub album_id: String,
    #[serde(rename = "podcastId")]
    pub podcast_id: String,
    pub dur: i64,
    pub cover: String,
    pub uri: String,
    pub genre: String,
    pub year: u32,
    pub track: u32,
    pub disc: u32,
    pub live: bool,
    pub country: String,
    pub language: String,
    pub bitrate: u32,
    pub description: String,
    #[serde(rename = "pubDate")]
    pub pub_date: i64,
    pub chapters: Vec<Chapter>,
    #[serde(rename = "chaptersUrl")]
    pub chapters_url: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Card {
    pub id: String,
    pub kind: String,
    pub source: String,
    pub title: String,
    pub subtitle: String,
    pub cover: String,
    pub uri: String,
    pub count: usize,
    pub owned: bool,
    pub followed: bool,
    pub extra: String,
}

impl Card {
    pub fn from_track(tr: &Track) -> Self {
        Self {
            id: tr.id.clone(),
            kind: if tr.kind.is_empty() { "radio".into() } else { tr.kind.clone() },
            source: tr.source.clone(),
            title: tr.title.clone(),
            subtitle: if !tr.artist.is_empty() { tr.artist.clone() } else { source_label(&tr.source) },
            cover: tr.cover.clone(),
            uri: tr.uri.clone(),
            count: 0,
            owned: false,
            followed: false,
            extra: String::new(),
        }
    }

    pub fn to_track(&self) -> Track {
        Track {
            id: self.id.clone(),
            source: self.source.clone(),
            kind: if self.kind.is_empty() { "song".into() } else { self.kind.clone() },
            title: self.title.clone(),
            artist: self.subtitle.clone(),
            cover: self.cover.clone(),
            uri: self.uri.clone(),
            live: self.kind == "radio",
            ..Default::default()
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CollectionDetail {
    pub id: String,
    pub kind: String,
    pub source: String,
    pub title: String,
    pub subtitle: String,
    pub description: String,
    pub cover: String,
    pub uri: String,
    pub owned: bool,
    pub followed: bool,
    #[serde(rename = "canUndo")]
    pub can_undo: bool,
    #[serde(rename = "canRedo")]
    pub can_redo: bool,
    pub total: usize,
    pub tracks: Vec<Track>,
    pub albums: Vec<Card>,
    pub similar: Vec<Track>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SettingsAudio {
    pub volume: f64,
    pub muted: bool,
    pub rate: f64,
    #[serde(rename = "eqEnabled")]
    pub eq_enabled: bool,
    #[serde(rename = "eqPreset")]
    pub eq_preset: String,
    #[serde(rename = "eqBands")]
    pub eq_bands: [f64; 10],
    #[serde(rename = "replayGain")]
    pub replay_gain: String,
    #[serde(rename = "replayGainPreamp")]
    pub replay_gain_preamp: f64,
    #[serde(rename = "crossfadeMs")]
    pub crossfade_ms: u32,
    pub output: String,
}

impl Default for SettingsAudio {
    fn default() -> Self {
        Self {
            volume: 0.85,
            muted: false,
            rate: 1.0,
            eq_enabled: false,
            eq_preset: "flat".into(), // untranslated
            eq_bands: [0.0; 10],
            replay_gain: "track".into(), // untranslated
            replay_gain_preamp: 0.0,
            crossfade_ms: 0,
            output: "auto".into(), // untranslated
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct QueueState {
    pub items: Vec<Track>,
    pub current: Option<usize>,
    #[serde(rename = "sourceName")]
    pub source_name: String,
    #[serde(rename = "sourceId")]
    pub source_id: String,
    pub shuffle: bool,
    pub order: Vec<usize>,
    pub repeat: String,
    #[serde(rename = "savedPosMs")]
    pub saved_pos_ms: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PlaybackState {
    pub status: String,
    pub current: Option<Track>,
    #[serde(rename = "currentIndex")]
    pub current_index: Option<usize>,
    #[serde(rename = "posMs")]
    pub pos_ms: i64,
    #[serde(rename = "durMs")]
    pub dur_ms: i64,
    #[serde(rename = "bufferedMs")]
    pub buffered_ms: i64,
    pub seekable: bool,
    pub live: bool,
    #[serde(rename = "liveTitle")]
    pub live_title: String,
    #[serde(rename = "coverLocal")]
    pub cover_local: String,
    #[serde(rename = "coverColors")]
    pub cover_colors: Vec<String>,
    pub liked: bool,
    pub shuffle: bool,
    pub repeat: String,
    #[serde(rename = "canNext")]
    pub can_next: bool,
    #[serde(rename = "canPrev")]
    pub can_prev: bool,
    #[serde(rename = "sourceName")]
    pub source_name: String,
    #[serde(rename = "sourceId")]
    pub source_id: String,
    pub audio: SettingsAudio,
    pub offline: bool,
    #[serde(rename = "lastError")]
    pub last_error: Option<String>,
    #[serde(rename = "queueLen")]
    pub queue_len: usize,
}

impl Default for PlaybackState {
    fn default() -> Self {
        Self {
            status: "stopped".into(), // untranslated
            current: None,
            current_index: None,
            pos_ms: 0,
            dur_ms: 0,
            buffered_ms: 0,
            seekable: false,
            live: false,
            live_title: String::new(),
            cover_local: String::new(),
            cover_colors: Vec::new(),
            liked: false,
            shuffle: false,
            repeat: "off".into(), // untranslated
            can_next: false,
            can_prev: false,
            source_name: String::new(),
            source_id: String::new(),
            audio: SettingsAudio::default(),
            offline: false,
            last_error: None,
            queue_len: 0,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OutputDevice {
    pub id: String,
    pub name: String,
    pub default: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LyricsLine {
    pub t: i64,
    pub text: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LyricsResult {
    pub synced: bool,
    pub instrumental: bool,
    pub source: String,
    pub lines: Vec<LyricsLine>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SourceState {
    pub id: String,
    pub name: String,
    pub ok: bool,
    pub detail: String,
    pub code: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RadioFacet {
    pub name: String,
    pub count: u64,
    pub code: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RadioFacets {
    pub countries: Vec<RadioFacet>,
    pub languages: Vec<RadioFacet>,
    pub tags: Vec<RadioFacet>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ImportProgress {
    pub done: usize,
    pub total: usize,
    pub matched: usize,
    pub unresolved: usize,
    pub current: String,
}

#[derive(Clone, Debug, Default)]
pub struct HomeData {
    pub mixes: Vec<Card>,
    pub continue_podcasts: Vec<Track>,
    pub new_episodes: Vec<Track>,
    pub radios: Vec<Track>,
    pub forgotten: Vec<Track>,
    pub recent: Vec<Track>,
    pub recently_added: Vec<Track>,
    pub followed_artists: Vec<Card>,
    pub local_artists: Vec<Card>,
}

#[derive(Clone, Debug, Default)]
pub struct SearchError {
    pub source: String,
    pub error: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchBlock {
    pub source: String,
    pub songs: Vec<Track>,
    pub albums: Vec<Card>,
    pub artists: Vec<Card>,
    pub playlists: Vec<Card>,
    pub radios: Vec<Track>,
    pub podcasts: Vec<Card>,
    pub error: Option<SearchBlockErr>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchBlockErr {
    pub source: String,
    pub code: String,
    pub error: String,
}

#[derive(Clone, Debug, Default)]
pub struct TrackMenuCtx {
    pub queue_index: Option<usize>,
    pub playlist_id: Option<String>,
    pub playlist_index: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Start,
    Library,
    Radios,
    Podcasts,
}

impl Page {
    pub const ALL: [Page; 4] = [Page::Start, Page::Library, Page::Radios, Page::Podcasts];
    pub fn id(self) -> &'static str {
        // untranslated: from here
        match self {
            Page::Start => "start",
            Page::Library => "library",
            Page::Radios => "radios",
            Page::Podcasts => "podcasts",
        }
        // untranslated: to here
    }
    pub fn from_id(id: &str) -> Option<Self> {
        // untranslated: from here
        match id {
            "start" | "home" => Some(Page::Start),
            "library" => Some(Page::Library),
            "radios" | "radio" => Some(Page::Radios),
            "podcasts" | "podcast" => Some(Page::Podcasts),
            _ => None,
        }
        // untranslated: to here
    }
    pub fn icon(self) -> &'static str {
        // untranslated: from here
        match self {
            Page::Start => "home",
            Page::Library => "music",
            Page::Radios => "wifi",
            Page::Podcasts => "mic",
        }
        // untranslated: to here
    }
    pub fn label(self) -> String {
        match self {
            Page::Start => say("Home"),
            Page::Library => say("Library"),
            Page::Radios => say("Radio"),
            Page::Podcasts => say("Podcasts"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LibSection {
    Likes,
    Playlists,
    Local,
    Albums,
    Artists,
    History,
    Top,
}

impl LibSection {
    pub const ALL: [LibSection; 7] = [
        LibSection::Likes,
        LibSection::Playlists,
        LibSection::Local,
        LibSection::Albums,
        LibSection::Artists,
        LibSection::History,
        LibSection::Top,
    ];
    pub fn id(self) -> &'static str {
        // untranslated: from here
        match self {
            LibSection::Likes => "likes",
            LibSection::Playlists => "playlists",
            LibSection::Local => "local",
            LibSection::Albums => "albums",
            LibSection::Artists => "artists",
            LibSection::History => "history",
            LibSection::Top => "top",
        }
        // untranslated: to here
    }
    pub fn label(self) -> String {
        match self {
            LibSection::Likes => say("Like"),
            LibSection::Playlists => say("Playlists"),
            LibSection::Local => say("On this device"),
            LibSection::Albums => say("Albums"),
            LibSection::Artists => say("Artists"),
            LibSection::History => say("History"),
            LibSection::Top => say("Most played"),
        }
    }
    pub fn is_track_list(self) -> bool {
        matches!(self, LibSection::Likes | LibSection::Local | LibSection::History | LibSection::Top)
    }
    pub fn has_filter(self) -> bool {
        matches!(self, LibSection::Local | LibSection::Likes | LibSection::Albums | LibSection::Artists)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NowPanel {
    None,
    Lyrics,
    Queue,
    Chapters,
}

impl NowPanel {
    pub fn id(self) -> &'static str {
        // untranslated: from here
        match self {
            NowPanel::None => "",
            NowPanel::Lyrics => "lyrics",
            NowPanel::Queue => "queue",
            NowPanel::Chapters => "chapters",
        }
        // untranslated: to here
    }
    pub fn from_id(id: &str) -> Self {
        // untranslated: from here
        match id {
            "lyrics" => NowPanel::Lyrics,
            "queue" => NowPanel::Queue,
            "chapters" => NowPanel::Chapters,
            _ => NowPanel::None,
        }
        // untranslated: to here
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchFilter {
    All,
    Local,
    Line,
    Radio,
    Podcast,
}

impl SearchFilter {
    pub const ALL: [SearchFilter; 5] = [
        SearchFilter::All,
        SearchFilter::Local,
        SearchFilter::Line,
        SearchFilter::Radio,
        SearchFilter::Podcast,
    ];
    pub fn id(self) -> &'static str {
        // untranslated: from here
        match self {
            SearchFilter::All => "all",
            SearchFilter::Local => "local",
            SearchFilter::Line => "line",
            SearchFilter::Radio => "radio",
            SearchFilter::Podcast => "podcast",
        }
        // untranslated: to here
    }
    pub fn from_id(id: &str) -> Self {
        // untranslated: from here
        match id {
            "local" => SearchFilter::Local,
            "line" => SearchFilter::Line,
            "radio" => SearchFilter::Radio,
            "podcast" => SearchFilter::Podcast,
            _ => SearchFilter::All,
        }
        // untranslated: to here
    }
    pub fn label(self) -> String {
        match self {
            SearchFilter::All => say("Everything"),
            SearchFilter::Local => say("Computer"),
            SearchFilter::Line => say("Online"),
            SearchFilter::Radio => say("Radio"),
            SearchFilter::Podcast => say("Podcasts"),
        }
    }
}

/// Parses a JSON array of tracks, handling both bare `Track` objects and `{ "track": Track }` wrappers.
pub fn parse_track_list(v: &Value) -> Vec<Track> {
    let Some(arr) = v.as_array() else { return Vec::new() };
    arr.iter()
        .filter_map(|item| {
            let obj = if item.get("track").is_some_and(Value::is_object) {
                &item["track"]
            } else {
                item
            };
            serde_json::from_value::<Track>(obj.clone()).ok()
        })
        .collect()
}

/// Parses a JSON array of cards.
pub fn parse_cards(v: &Value) -> Vec<Card> {
    let Some(arr) = v.as_array() else { return Vec::new() };
    arr.iter().filter_map(|x| serde_json::from_value::<Card>(x.clone()).ok()).collect()
}

/// Parses `open_*` replies: direct `CollectionDetail` OR `{ "collection": CollectionDetail, "progress": [...] }`.
pub fn parse_collection_detail(v: &Value) -> Option<CollectionDetail> {
    let target = if v.get("collection").is_some_and(Value::is_object) {
        &v["collection"]
    } else {
        v
    };
    let det = serde_json::from_value::<CollectionDetail>(target.clone()).ok()?;
    (!det.title.is_empty() || !det.id.is_empty()).then_some(det)
}

pub fn parse_home(v: &Value) -> HomeData {
    HomeData {
        mixes: parse_cards(&v["mixes"]),
        continue_podcasts: parse_track_list(&v["continuePodcasts"]),
        new_episodes: parse_track_list(&v["newEpisodes"]),
        radios: parse_track_list(&v["radios"]),
        forgotten: parse_track_list(&v["forgotten"]),
        recent: parse_track_list(&v["recent"]),
        recently_added: parse_track_list(&v["recentlyAdded"]),
        followed_artists: parse_cards(&v["followedArtists"]),
        local_artists: parse_cards(&v["localArtists"]),
    }
}

pub fn source_label(src: &str) -> String {
    match src {
        "local" => say("Computer"),
        "line" => say("Online"),
        "radio" => said("Radio", "singular"),
        "podcast" => say("Podcast"),
        other => other.to_owned(),
    }
}

pub fn repeat_label(r: &str) -> String {
    match r {
        "one" => say("Repeat this song"),
        "all" => say("Repeat queue"),
        _ => say("Repeat off"),
    }
}

pub fn eq_presets() -> Vec<(&'static str, String)> {
    vec![
        ("flat", say("Flat")), // untranslated
        ("rock", say("Rock")), // untranslated
        ("pop", say("Pop")), // untranslated
        ("jazz", say("Jazz")), // untranslated
        ("classical", say("Classical")), // untranslated
        ("electronic", say("Electronic")), // untranslated
        ("voice", say("Vocal")), // untranslated
        ("bass", say("Bass")), // untranslated
        ("soft", say("Soft")), // untranslated
    ]
}

pub fn eq_band_labels() -> [&'static str; 10] {
    // untranslated: from here
    ["30", "60", "120", "240", "480", "1k", "2k", "4k", "8k", "16k"]
    // untranslated: to here
}

pub fn replay_gain_options() -> Vec<(String, String)> {
    vec![
        ("off".into(), say("Disabled")), // untranslated
        ("track".into(), say("Per track")), // untranslated
        ("album".into(), say("Per album")), // untranslated
    ]
}

pub fn country_name(code: &str, fallback: &str) -> String {
    let c = code.to_ascii_uppercase();
    let known = match c.as_str() {
        "ES" => Some(say("Spain")),
        "MX" => Some(say("Mexico")),
        "CO" => Some(say("Colombia")),
        "AR" => Some(say("Argentina")),
        "CL" => Some(say("Chile")),
        "PE" => Some(say("Peru")),
        "US" => Some(say("United States")),
        "GB" => Some(say("United Kingdom")),
        "DE" => Some(say("Germany")),
        "FR" => Some(say("France")),
        "IT" => Some(say("Italy")),
        "PT" => Some(say("Portugal")),
        "BR" => Some(say("Brazil")),
        "CA" => Some(say("Canada")),
        "NL" => Some(say("Netherlands")),
        "BE" => Some(say("Belgium")),
        "CH" => Some(say("Switzerland")),
        "AT" => Some(say("Austria")),
        "PL" => Some(say("Poland")),
        "RU" => Some(say("Russia")),
        "SE" => Some(say("Sweden")),
        "GR" => Some(say("Greece")),
        "TR" => Some(say("Turkey")),
        "JP" => Some(say("Japan")),
        "AU" => Some(say("Australia")),
        "IN" => Some(say("India")),
        "UA" => Some(say("Ukraine")),
        "RO" => Some(say("Romania")),
        "CZ" => Some(say("Czechia")),
        "CN" => Some(say("China")),
        "KR" => Some(say("South Korea")),
        "VE" => Some(say("Venezuela")),
        "EC" => Some(say("Ecuador")),
        "UY" => Some(say("Uruguay")),
        "PY" => Some(say("Paraguay")),
        "BO" => Some(say("Bolivia")),
        "CR" => Some(say("Costa Rica")),
        "PA" => Some(say("Panama")),
        "DO" => Some(say("Dominican Republic")),
        _ => None,
    };
    known.unwrap_or_else(|| if !fallback.is_empty() { fallback.to_owned() } else { c })
}

pub fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { say(one) } else { say(many) })
}

pub fn rate_text(r: f64) -> String {
    let v = ((r.max(0.5) * 100.0).round()) / 100.0;
    let s = format!("{v}").replace('.', place::here().point());
    format!("{s}×") // untranslated
}

pub fn dedupe_artists(followed: &[Card], local: &[Card], limit: usize) -> Vec<Card> {
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for a in followed.iter().chain(local.iter()) {
        let key = if !a.title.is_empty() { a.title.to_lowercase() } else { a.id.to_lowercase() };
        if !key.is_empty() && seen.insert(key) {
            out.push(a.clone());
            if out.len() >= limit { break; }
        }
    }
    out
}

pub fn safe_filename(title: &str) -> String {
    let base = if title.trim().is_empty() { "list" } else { title.trim() }; // untranslated
    base.chars()
        .map(|c| if matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') { '_' } else { c })
        .collect()
}

pub fn music_dir() -> String {
    if let Ok(d) = std::env::var("XDG_MUSIC_DIR") && !d.trim().is_empty() {
        return d;
    }
    let home = std::env::var("HOME").unwrap_or_default();
    let es = format!("{home}/Música"); // untranslated
    if std::path::Path::new(&es).is_dir() { return es; }
    let en = format!("{home}/Music"); // untranslated
    if std::path::Path::new(&en).is_dir() { return en; }
    home
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_wrapped_and_bare_tracks() {
        let v = json!([
            { "id": "t1", "title": "One", "source": "local" },
            { "track": { "id": "t2", "title": "Two", "source": "podcast" }, "progress": { "posMs": 100 } }
        ]);
        let list = parse_track_list(&v);
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].id, "t1");
        assert_eq!(list[1].id, "t2");
    }

    #[test]
    fn parses_direct_and_wrapped_collection_detail() {
        let direct = json!({ "id": "a1", "kind": "album", "title": "Amanecer", "tracks": [] });
        assert_eq!(parse_collection_detail(&direct).unwrap().title, "Amanecer");
        let wrapped = json!({ "collection": { "id": "p1", "kind": "podcast", "title": "Ciencia", "tracks": [] }, "progress": [] });
        assert_eq!(parse_collection_detail(&wrapped).unwrap().id, "p1");
    }

    #[test]
    fn dedupes_artists_and_sanitizes_filenames() {
        let a = Card { id: "1".into(), title: "Estrella".into(), ..Default::default() };
        let b = Card { id: "2".into(), title: "estrella".into(), ..Default::default() };
        let c = Card { id: "3".into(), title: "Brisa".into(), ..Default::default() };
        assert_eq!(dedupe_artists(&[a], &[b, c], 8).len(), 2);
        assert_eq!(safe_filename("My/List:1?"), "My_List_1_");
    }
}

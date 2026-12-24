//! Shared data models for the Music engine.

use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

/// Stable error codes for the Music protocol.
#[derive(Debug)]
pub struct Failure(pub &'static str, pub String);

impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.1)
    }
}

impl std::error::Error for Failure {}

pub fn failure(code: &'static str, msg: impl Into<String>) -> anyhow::Error {
    Failure(code, msg.into()).into()
}

pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64)
}

/// Normalizes text for accent- and case-insensitive search and matching.
pub fn fold(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        for lc in ch.to_lowercase() {
            let base = match lc {
                'á' | 'à' | 'ä' | 'â' | 'ã' | 'å' => 'a',
                'é' | 'è' | 'ë' | 'ê' => 'e',
                'í' | 'ì' | 'ï' | 'î' => 'i',
                'ó' | 'ò' | 'ö' | 'ô' | 'õ' => 'o',
                'ú' | 'ù' | 'ü' | 'û' => 'u',
                'ñ' => 'n',
                'ç' => 'c',
                'ý' | 'ÿ' => 'y',
                other => other,
            };
            out.push(base);
        }
    }
    out
}

pub fn md5_hex(data: &[u8]) -> String {
    format!("{:x}", md5::compute(data))
}

/// Chapter inside a podcast episode or long track.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chapter {
    pub title: String,
    #[serde(rename = "startMs")]
    pub start_ms: u64,
    #[serde(rename = "endMs", default, skip_serializing_if = "Option::is_none")]
    pub end_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub url: String,
}

/// Playable unit from any source (local, online, radio, or podcast episode).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Track {
    pub id: String,
    /// Fuente: `local`, `line`, `radio`, `podcast`.
    pub source: String,
    /// Tipo: `song`, `radio`, `episode`.
    #[serde(default = "def_kind_song")]
    pub kind: String,
    pub title: String,
    #[serde(default)]
    pub artist: String,
    #[serde(default)]
    pub album: String,
    #[serde(rename = "artistId", default)]
    pub artist_id: String,
    #[serde(rename = "albumId", default)]
    pub album_id: String,
    #[serde(
        rename = "podcastId",
        default,
        skip_serializing_if = "String::is_empty"
    )]
    pub podcast_id: String,
    /// Duration in milliseconds (0 for live radio or unknown).
    #[serde(default)]
    pub dur: u64,
    /// Local path or URL of the cover art.
    #[serde(default)]
    pub cover: String,
    /// Local path, page URL (`yt-dlp`), or direct stream URL.
    #[serde(default)]
    pub uri: String,
    #[serde(default)]
    pub genre: String,
    #[serde(default)]
    pub year: u32,
    #[serde(default)]
    pub track: u32,
    #[serde(default)]
    pub disc: u32,
    #[serde(default)]
    pub live: bool,
    /// Extra source-specific metadata (country, language, bitrate, chapters, date…).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub country: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub language: String,
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub bitrate: u32,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    #[serde(rename = "pubDate", default, skip_serializing_if = "is_zero_i64")]
    pub pub_date: i64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub chapters: Vec<Chapter>,
    #[serde(
        rename = "chaptersUrl",
        default,
        skip_serializing_if = "String::is_empty"
    )]
    pub chapters_url: String,
}

fn def_kind_song() -> String {
    "song".to_string()
}

fn is_zero_u32(v: &u32) -> bool {
    *v == 0
}

fn is_zero_i64(v: &i64) -> bool {
    *v == 0
}

impl Default for Track {
    fn default() -> Self {
        Self {
            id: String::new(),
            source: "local".to_string(),
            kind: "song".to_string(),
            title: String::new(),
            artist: String::new(),
            album: String::new(),
            artist_id: String::new(),
            album_id: String::new(),
            podcast_id: String::new(),
            dur: 0,
            cover: String::new(),
            uri: String::new(),
            genre: String::new(),
            year: 0,
            track: 0,
            disc: 0,
            live: false,
            country: String::new(),
            language: String::new(),
            bitrate: 0,
            description: String::new(),
            pub_date: 0,
            chapters: Vec::new(),
            chapters_url: String::new(),
        }
    }
}

/// Summary card for an album, artist, playlist, podcast, or radio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Card {
    pub id: String,
    /// `album` | `artist` | `playlist` | `podcast` | `radio` | `mix`
    pub kind: String,
    pub source: String,
    pub title: String,
    #[serde(default)]
    pub subtitle: String,
    #[serde(default)]
    pub cover: String,
    #[serde(default)]
    pub uri: String,
    #[serde(default)]
    pub count: usize,
    #[serde(default)]
    pub owned: bool,
    #[serde(default)]
    pub followed: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub extra: String,
}

/// Localized error from a source (to isolate failures without stopping the others).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorSource {
    pub source: String,
    pub code: String,
    pub error: String,
}

/// Search result from a source.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SearchBlock {
    pub source: String,
    #[serde(default)]
    pub songs: Vec<Track>,
    #[serde(default)]
    pub albums: Vec<Card>,
    #[serde(default)]
    pub artists: Vec<Card>,
    #[serde(default)]
    pub playlists: Vec<Card>,
    #[serde(default)]
    pub radios: Vec<Track>,
    #[serde(default)]
    pub podcasts: Vec<Card>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<ErrorSource>,
}

/// Details of an album, artist, playlist, or podcast.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CollectionDetail {
    pub id: String,
    pub kind: String,
    pub source: String,
    pub title: String,
    #[serde(default)]
    pub subtitle: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub cover: String,
    #[serde(default)]
    pub uri: String,
    #[serde(default)]
    pub owned: bool,
    #[serde(default)]
    pub followed: bool,
    #[serde(rename = "canUndo", default)]
    pub can_undo: bool,
    #[serde(rename = "canRedo", default)]
    pub can_redo: bool,
    #[serde(default)]
    pub total: usize,
    #[serde(default)]
    pub tracks: Vec<Track>,
    #[serde(default)]
    pub albums: Vec<Card>,
    #[serde(default)]
    pub similar: Vec<Track>,
}

/// Subscribed podcast and its episode cache.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PodcastSaved {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub cover: String,
    #[serde(rename = "feedUrl")]
    pub feed_url: String,
    #[serde(default)]
    pub link: String,
    #[serde(rename = "updatedAt", default)]
    pub updated_at: i64,
    #[serde(rename = "lastChecked", default)]
    pub last_checked: i64,
    #[serde(default)]
    pub episodes: Vec<Track>,
}

/// Saved progress for a podcast episode ("resume where I left off").
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EpisodeProgress {
    #[serde(rename = "podcastId")]
    pub podcast_id: String,
    #[serde(rename = "episodeId")]
    pub episode_id: String,
    #[serde(rename = "posMs")]
    pub pos_ms: u64,
    #[serde(rename = "durMs")]
    pub dur_ms: u64,
    #[serde(default)]
    pub completed: bool,
    #[serde(rename = "updatedAt")]
    pub updated_at: i64,
}

/// User's custom playlist (can mix tracks from any source).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OwnList {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(rename = "createdAt")]
    pub created_at: i64,
    #[serde(rename = "updatedAt")]
    pub updated_at: i64,
    #[serde(default)]
    pub items: Vec<Track>,
    #[serde(rename = "localM3u", default, skip_serializing_if = "Option::is_none")]
    pub local_m3u: Option<String>,
}

/// Playback history entry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryInput {
    pub track: Track,
    #[serde(rename = "playedAt")]
    pub played_at: i64,
    #[serde(rename = "listenedMs", default)]
    pub listened_ms: u64,
}

/// Cumulative play count per track.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackCount {
    pub track: Track,
    pub plays: u64,
    #[serde(rename = "lastPlayed")]
    pub last_played: i64,
}

/// Audio settings for the GStreamer engine.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SettingsAudio {
    pub volume: f64,
    pub muted: bool,
    pub rate: f64,
    #[serde(rename = "eqEnabled")]
    pub eq_enabled: bool,
    #[serde(rename = "eqPreset")]
    pub eq_preset: String,
    /// Gain in dB (-12.0 .. 12.0) for the 10 bands of `equalizer-10bands`.
    #[serde(rename = "eqBands")]
    pub eq_bands: [f64; 10],
    /// `off` | `track` | `album`
    #[serde(rename = "replayGain")]
    pub replay_gain: String,
    #[serde(rename = "replayGainPreamp")]
    pub replay_gain_preamp: f64,
    /// Crossfade duration between songs in ms (0 = gapless).
    #[serde(rename = "crossfadeMs")]
    pub crossfade_ms: u32,
    /// Chosen output device (`auto` or GStreamer name/identifier).
    pub output: String,
}

impl Default for SettingsAudio {
    fn default() -> Self {
        Self {
            volume: 0.85,
            muted: false,
            rate: 1.0,
            eq_enabled: false,
            eq_preset: "flat".to_string(),
            eq_bands: [0.0; 10],
            replay_gain: "track".to_string(),
            replay_gain_preamp: 0.0,
            crossfade_ms: 0,
            output: "auto".to_string(),
        }
    }
}

/// Built-in presets for the 10-band equalizer.
pub fn equalizer_profile(name: &str) -> Option<[f64; 10]> {
    // untranslated: from here
    Some(match name.to_ascii_lowercase().as_str() {
        "flat" => [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        "rock" => [4.5, 3.0, 1.5, 0.0, -1.0, 0.5, 2.5, 3.5, 4.0, 4.0],
        "pop" => [-1.0, 1.5, 3.5, 4.0, 2.5, 0.0, -1.0, -1.0, 1.0, 2.0],
        "jazz" => [3.0, 2.0, 1.0, 1.5, -1.0, -1.0, 0.0, 1.5, 2.5, 3.0],
        "classical" => [3.5, 2.5, 1.5, 0.5, -0.5, -0.5, 0.5, 2.0, 3.0, 3.5],
        "electronic" => [5.0, 4.0, 1.5, 0.0, -1.5, 1.5, 0.5, 2.0, 4.0, 4.5],
        "acoustic" => [2.5, 2.0, 1.0, 0.5, 1.5, 1.5, 2.5, 3.0, 2.5, 1.5],
        "voice" | "voices" | "podcast" => [-2.5, -1.5, 0.5, 3.0, 4.5, 4.0, 2.5, 0.5, -1.0, -2.0],
        "bass" => [6.0, 5.0, 3.5, 1.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        "night" | "soft" => [-2.0, -1.0, 0.5, 1.5, 1.0, 0.5, -0.5, -1.5, -2.5, -3.5],
        _ => return None,
    })
    // untranslated: to here
}

/// Persistent playback queue.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueueState {
    pub items: Vec<Track>,
    pub current: Option<usize>,
    #[serde(rename = "sourceName", default)]
    pub source_name: String,
    #[serde(rename = "sourceId", default)]
    pub source_id: String,
    #[serde(default)]
    pub shuffle: bool,
    /// Shuffled order (indices into `items`).
    #[serde(default)]
    pub order: Vec<usize>,
    /// `off` | `all` | `one`
    #[serde(default = "def_repeat_off")]
    pub repeat: String,
    /// Last saved position in ms to restore paused.
    #[serde(rename = "savedPosMs", default)]
    pub saved_pos_ms: u64,
}

impl Default for QueueState {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            current: None,
            source_name: String::new(),
            source_id: String::new(),
            shuffle: false,
            order: Vec::new(),
            repeat: "off".to_string(),
            saved_pos_ms: 0,
        }
    }
}

fn def_repeat_off() -> String {
    "off".to_string()
}

/// Audio output device enumerated by GStreamer.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutputDevice {
    pub id: String,
    pub name: String,
    pub default: bool,
}

/// Live playback state emitted to the client.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaybackState {
    /// `stopped` | `loading` | `playing` | `paused` | `error`
    pub status: String,
    pub current: Option<Track>,
    #[serde(rename = "currentIndex")]
    pub current_index: Option<usize>,
    #[serde(rename = "posMs")]
    pub pos_ms: u64,
    #[serde(rename = "durMs")]
    pub dur_ms: u64,
    #[serde(rename = "bufferedMs")]
    pub buffered_ms: u64,
    pub seekable: bool,
    pub live: bool,
    /// Live title received from radio ICY/tag metadata.
    #[serde(rename = "liveTitle")]
    pub live_title: String,
    /// Cached local cover art (`file://` or path) and extracted colors.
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

/// Synced or plain lyrics response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LyricsResult {
    pub synced: bool,
    pub instrumental: bool,
    pub source: String,
    pub lines: Vec<LyricsLineJson>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LyricsLineJson {
    pub t: i64,
    pub text: String,
}

/// Status of each source in the registry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceState {
    pub id: String,
    pub name: String,
    pub ok: bool,
    pub detail: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
}

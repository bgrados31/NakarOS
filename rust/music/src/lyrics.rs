//! Synced lyrics: embedded tags in the file (no external `.lrc`) and LRCLIB with cache.

use crate::model::{LyricsLineJson, LyricsResult, md5_hex};
use crate::network::{NetworkManager, dir_cache_music, prune_cache, save_atomic};
use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
use serde_json::Value as V;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

const LRCLIB_DEFAULT: &str = "https://lrclib.net";
const PAUSE_LRCLIB: Duration = Duration::from_millis(250);
const MAX_LYRICS_CACHE_BYTES: u64 = 15 * 1024 * 1024;

pub struct LyricsManager {
    net: Arc<NetworkManager>,
    base_url: String,
    dir_cache: PathBuf,
}

impl LyricsManager {
    pub fn new(net: Arc<NetworkManager>) -> Arc<Self> {
        let base_url = env::var("NAKAR_MUSIC_LRCLIB_URL")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| LRCLIB_DEFAULT.to_string())
            .trim_end_matches('/')
            .to_string();
        let dir_cache = dir_cache_music().join("lyrics");
        let _ = fs::create_dir_all(&dir_cache);
        Arc::new(Self {
            net,
            base_url,
            dir_cache,
        })
    }

    pub fn search(
        &self,
        title: &str,
        artist: &str,
        album: &str,
        dur_ms: u64,
        local_path: Option<&str>,
        cancel: Option<&AtomicBool>,
    ) -> LyricsResult {
        // 1. Embedded tags of the local file itself (SYLT/USLT/Vorbis/MP4), without reading `.lrc`.
        if let Some(p) = local_path
            && !p.is_empty()
            && !p.contains("://")
            && Path::new(p).is_file()
        {
            let inc = nakar_media::read_file_embedded_lyrics(Path::new(p));
            if !inc.lines.is_empty() {
                return LyricsResult {
                    synced: inc.sync,
                    instrumental: false,
                    source: "file".to_string(),
                    lines: inc
                        .lines
                        .into_iter()
                        .map(|l| LyricsLineJson {
                            t: l.t,
                            text: l.text,
                        })
                        .collect(),
                };
            }
        }

        let song = clean_search_title(title);
        let by = artist.trim();
        if song.is_empty() {
            return LyricsResult::default();
        }

        // 2. On-disk cache
        let key = md5_hex(
            format!(
                "{}\0{}\0{}",
                song.to_lowercase(),
                by.to_lowercase(),
                dur_ms / 2000
            )
            .as_bytes(),
        );
        let path_cache = self.dir_cache.join(format!("{key}.json"));
        if let Ok(bytes) = fs::read(&path_cache)
            && let Ok(res) = serde_json::from_slice::<LyricsResult>(&bytes)
        {
            return res;
        }

        // 3. LRCLIB /api/get
        let mut params = vec![format!("track_name={}", enc(&song))];
        if !by.is_empty() {
            params.push(format!("artist_name={}", enc(by)));
        }
        if !album.trim().is_empty() {
            params.push(format!("album_name={}", enc(album.trim())));
        }
        if dur_ms > 0 {
            params.push(format!("duration={}", (dur_ms + 500) / 1000));
        }
        let url_get = format!("{}/api/get?{}", self.base_url, params.join("&"));
        if let Ok(txt) = self.net.get_text(
            "lrclib",
            &url_get,
            Duration::from_secs(3600),
            PAUSE_LRCLIB,
            10,
            cancel,
        ) && let Ok(v) = serde_json::from_str::<V>(&txt)
            && let Some(res) = parse_lrclib_response(&v)
        {
            self.save_cache(&path_cache, &res);
            return res;
        }

        // 4. Respaldo LRCLIB /api/search
        let q = if by.is_empty() {
            song.clone()
        } else {
            format!("{by} {song}")
        };
        let url_search = format!("{}/api/search?q={}", self.base_url, enc(&q));
        if let Ok(txt) = self.net.get_text(
            "lrclib",
            &url_search,
            Duration::from_secs(3600),
            PAUSE_LRCLIB,
            10,
            cancel,
        ) && let Ok(V::Array(arr)) = serde_json::from_str::<V>(&txt)
        {
            // Prefer synced lyrics with a close duration.
            let dur_s = (dur_ms as f64) / 1000.0;
            let best = arr.iter().min_by_key(|e| {
                let has_sync = e["syncedLyrics"]
                    .as_str()
                    .is_some_and(|s| !s.trim().is_empty());
                let diff = if dur_s > 0.0 {
                    (e["duration"].as_f64().unwrap_or(dur_s) - dur_s).abs() as u64
                } else {
                    0
                };
                (if has_sync { 0u8 } else { 1u8 }, diff)
            });
            if let Some(v) = best
                && let Some(res) = parse_lrclib_response(v)
            {
                self.save_cache(&path_cache, &res);
                return res;
            }
        }

        LyricsResult::default()
    }

    fn save_cache(&self, path: &Path, res: &LyricsResult) {
        if let Ok(bytes) = serde_json::to_vec(res) {
            let _ = save_atomic(path, &bytes);
            prune_cache(&self.dir_cache, MAX_LYRICS_CACHE_BYTES);
        }
    }
}

fn enc(s: &str) -> String {
    utf8_percent_encode(s, NON_ALPHANUMERIC).to_string()
}

/// Strips typical music video suffixes (`(Official Video)`, `[Lyrics]`, etc.) to improve matches.
fn clean_search_title(s: &str) -> String {
    let mut t = s.trim().to_string();
    // untranslated: from here
    for pat in [
        "(Official Video)",
        "(Official Music Video)",
        "(Official Audio)",
        "(Official Lyric Video)",
        "(Lyric Video)",
        "(Audio)",
        "[Official Video]",
        "[Official Audio]",
        "[Lyrics]",
        "(HD)",
    ] {
        // untranslated: to here
        if let Some(pos) = t.to_lowercase().find(&pat.to_lowercase()) {
            t.replace_range(pos..pos + pat.len(), "");
        }
    }
    t.trim().to_string()
}

fn parse_lrclib_response(v: &V) -> Option<LyricsResult> {
    if v["instrumental"].as_bool() == Some(true) {
        return Some(LyricsResult {
            synced: false,
            instrumental: true,
            source: "lrclib".to_string(),
            lines: Vec::new(),
        });
    }
    if let Some(sync) = v["syncedLyrics"].as_str()
        && !sync.trim().is_empty()
    {
        let parsed = nakar_media::parse_lrc_or_text(sync);
        if !parsed.lines.is_empty() {
            return Some(LyricsResult {
                synced: parsed.sync,
                instrumental: false,
                source: "lrclib".to_string(),
                lines: parsed
                    .lines
                    .into_iter()
                    .map(|l| LyricsLineJson {
                        t: l.t,
                        text: l.text,
                    })
                    .collect(),
            });
        }
    }
    if let Some(plain) = v["plainLyrics"].as_str()
        && !plain.trim().is_empty()
    {
        let parsed = nakar_media::parse_lrc_or_text(plain);
        if !parsed.lines.is_empty() {
            return Some(LyricsResult {
                synced: false,
                instrumental: false,
                source: "lrclib".to_string(),
                lines: parsed
                    .lines
                    .into_iter()
                    .map(|l| LyricsLineJson {
                        t: l.t,
                        text: l.text,
                    })
                    .collect(),
            });
        }
    }
    None
}

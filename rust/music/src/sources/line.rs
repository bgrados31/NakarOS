//! Online source via `yt-dlp`: search songs, albums, artists, and public playlists,
//! and resolve audio URLs for playback only (no accounts, no cookies, no downloads).

use super::{ResolvedStream, Source};
use crate::model::{
    Card, Chapter, CollectionDetail, SearchBlock, SourceState, Track, failure, md5_hex,
};
use crate::network::NetworkManager;
use anyhow::Result;
use nakar_language::{t, tr};
use serde_json::Value as V;
use std::collections::{HashMap, HashSet};
use std::env;
use std::io::Read;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

const STREAM_TTL: Duration = Duration::from_secs(45 * 60);
const PAUSE_YTDLP: Duration = Duration::from_millis(250);

struct CacheSearch {
    saved: Instant,
    block: SearchBlock,
}

pub struct LineSource {
    net: Arc<NetworkManager>,
    bin: String,
    stream_cache: Mutex<HashMap<String, ResolvedStream>>,
    cache_searches: Mutex<HashMap<String, CacheSearch>>,
    cache_collections: Mutex<HashMap<String, (Instant, CollectionDetail)>>,
}

impl LineSource {
    pub fn new(net: Arc<NetworkManager>) -> Arc<Self> {
        let bin = env::var("NAKAR_MUSIC_YTDLP")
            .ok()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "yt-dlp".to_string());
        Arc::new(Self {
            net,
            bin,
            stream_cache: Mutex::new(HashMap::new()),
            cache_searches: Mutex::new(HashMap::new()),
            cache_collections: Mutex::new(HashMap::new()),
        })
    }

    pub fn invalidate_stream(&self, id: &str) {
        if let Ok(mut g) = self.stream_cache.lock() {
            g.remove(id);
        }
    }

    fn execute_ytdlp(
        &self,
        args: &[&str],
        timeout: Duration,
        cancel: Option<&AtomicBool>,
    ) -> Result<V> {
        if self.net.is_forced_offline() {
            return Err(failure("offline", t("No internet connection")));
        }
        self.net.wait_turn("yt-dlp", PAUSE_YTDLP, cancel)?;

        let mut child = Command::new(&self.bin)
            .args(["--no-warnings", "--no-cookies", "--user-agent", "nakar"])
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| {
                if e.kind() == std::io::ErrorKind::NotFound {
                    failure(
                        "unavailable",
                        t("yt-dlp is not available on this device for online search"),
                    )
                } else {
                    failure("source", tr!("Could not launch yt-dlp: {e}", e = e))
                }
            })?;

        // Drain stdout and stderr on separate threads to avoid deadlock when `yt-dlp -J` exceeds 64 KB.
        let out_pipe = child.stdout.take();
        let err_pipe = child.stderr.take();
        let h_out = thread::spawn(move || {
            let mut buf = Vec::new();
            if let Some(mut r) = out_pipe {
                let _ = r.read_to_end(&mut buf);
            }
            buf
        });
        let h_err = thread::spawn(move || {
            let mut buf = Vec::new();
            if let Some(mut r) = err_pipe {
                let _ = r.read_to_end(&mut buf);
            }
            buf
        });

        let start = Instant::now();
        let status = loop {
            if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
                let _ = child.kill();
                let _ = child.wait();
                let _ = h_out.join();
                let _ = h_err.join();
                return Err(failure("cancelled", t("Online search cancelled")));
            }
            if start.elapsed() > timeout {
                let _ = child.kill();
                let _ = child.wait();
                let _ = h_out.join();
                let _ = h_err.join();
                return Err(failure("source", t("Online source timed out")));
            }
            if let Some(st) = child.try_wait()? {
                break st;
            }
            std::thread::sleep(Duration::from_millis(20));
        };

        let stdout_bytes = h_out.join().unwrap_or_default();
        let stderr_bytes = h_err.join().unwrap_or_default();
        if !status.success() {
            let err_txt = String::from_utf8_lossy(&stderr_bytes);
            let low = err_txt.to_ascii_lowercase();
            // untranslated: from here
            if low.contains("name resolution")
                || low.contains("unable to download")
                || low.contains("failed to resolve")
                || low.contains("network is unreachable")
                || low.contains("connection refused")
                || low.contains("timed out")
            // untranslated: to here
            {
                self.net.mark_without_network();
                return Err(failure("offline", t("Offline: can't search online music")));
            }
            // untranslated: from here
            if low.contains("429")
                || low.contains("too many requests")
                || low.contains("rate limit")
            // untranslated: to here
            {
                return Err(failure(
                    "rate_limit",
                    t("Online service asked to wait before searching again"),
                ));
            }
            if low.contains("expired") || low.contains("403") {
                return Err(failure("expired", t("Audio link expired")));
            }
            if low.contains("drm") || low.contains("private") || low.contains("members-only") {
                return Err(failure(
                    "source",
                    t("This content is protected or private and cannot be played"),
                ));
            }
            return Err(failure("source", t("Online source returned an error")));
        }
        self.net.mark_network_ok();
        let v: V = serde_json::from_slice(&stdout_bytes).map_err(|_| {
            failure(
                "format",
                t("Online source response was incomplete or corrupted"),
            )
        })?;
        Ok(v)
    }

    /// Opens any public link (video, album, playlist, or channel) supported by `yt-dlp`.
    pub fn open_link(&self, url: &str, cancel: Option<&AtomicBool>) -> Result<CollectionDetail> {
        if !(url.starts_with("http://") || url.starts_with("https://")) {
            return Err(failure("input", t("Invalid URL")));
        }
        let v = self.execute_ytdlp(
            &["--flat-playlist", "--playlist-end", "100", "-J", url],
            Duration::from_secs(25),
            cancel,
        )?;
        Ok(parse_ytdlp_collection(&v, url))
    }
}

fn extract_artwork(v: &V) -> String {
    if let Some(t) = v["thumbnail"].as_str()
        && !t.is_empty()
    {
        return t.to_string();
    }
    if let Some(arr) = v["thumbnails"].as_array() {
        // Prefer a medium-high cover art (up to 720px) without going overboard.
        let mut best: Option<(u64, &str)> = None;
        for th in arr {
            let Some(u) = th["url"].as_str() else {
                continue;
            };
            let w = th["width"].as_u64().unwrap_or(0);
            if best.is_none_or(|(bw, _)| (w <= 720 && w > bw) || (bw == 0 && !u.is_empty())) {
                best = Some((w, u));
            }
        }
        if let Some((_, u)) = best {
            return u.to_string();
        }
    }
    String::new()
}

fn clean_artist_title(title_raw: &str, channel: &str) -> (String, String) {
    let mut artist = channel
        .trim()
        .strip_suffix(" - Topic")
        .unwrap_or(channel.trim())
        .to_string();
    let mut title = title_raw.trim().to_string();
    if let Some((left, right)) = title_raw.split_once(" - ") {
        let a = left.trim();
        let t = right.trim();
        if !a.is_empty() && !t.is_empty() && a.len() <= 60 {
            artist = a.to_string();
            title = t.to_string();
        }
    }
    (title, artist)
}

fn entry_to_clean_track(e: &V) -> Option<Track> {
    let raw_id = e["id"].as_str().unwrap_or("");
    let url = e["url"]
        .as_str()
        .or_else(|| e["webpage_url"].as_str())
        .map(ToString::to_string)
        .or_else(|| {
            (!raw_id.is_empty()).then(|| format!("https://www.youtube.com/watch?v={raw_id}"))
        })?;
    let title_raw = e["title"].as_str().unwrap_or("").trim();
    // untranslated: from here
    if title_raw.is_empty() || title_raw == "[Deleted video]" || title_raw == "[Private video]" {
        return None;
    }
    // untranslated: to here
    let channel = e["artist"]
        .as_str()
        .or_else(|| e["channel"].as_str())
        .or_else(|| e["uploader"].as_str())
        .unwrap_or("");
    let (title, artist) = if e["artist"].as_str().is_some_and(|s| !s.is_empty()) {
        (title_raw.to_string(), channel.to_string())
    } else {
        clean_artist_title(title_raw, channel)
    };
    let dur_secs = e["duration"].as_f64().unwrap_or(0.0);
    let dur = if dur_secs > 0.0 {
        (dur_secs * 1000.0) as u64
    } else {
        0
    };
    let live =
        e["is_live"].as_bool().unwrap_or(false) || e["live_status"].as_str() == Some("is_live");
    let chan_id = e["channel_id"].as_str().unwrap_or("");
    let artist_id = if !chan_id.is_empty() {
        format!("line:artist:{chan_id}")
    } else if !artist.is_empty() {
        format!("line:artist:{}", md5_hex(artist.to_lowercase().as_bytes()))
    } else {
        String::new()
    };
    let album = e["album"].as_str().unwrap_or("").to_string();
    let album_id = if !album.is_empty() {
        format!(
            "line:album:{}",
            md5_hex(format!("{}\0{}", artist.to_lowercase(), album.to_lowercase()).as_bytes())
        )
    } else {
        String::new()
    };
    let id = if !raw_id.is_empty() {
        format!("line:{raw_id}")
    } else {
        format!("line:{}", md5_hex(url.as_bytes()))
    };
    let chapters = parse_ytdlp_chapters(e);

    Some(Track {
        id,
        source: "line".to_string(),
        kind: "song".to_string(),
        title,
        artist,
        album,
        artist_id,
        album_id,
        dur,
        cover: extract_artwork(e),
        uri: url,
        live,
        chapters,
        ..Default::default()
    })
}

fn parse_ytdlp_chapters(e: &V) -> Vec<Chapter> {
    e["chapters"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|c| {
                    let title = c["title"].as_str()?.trim().to_string();
                    let start_ms = (c["start_time"].as_f64()? * 1000.0).max(0.0) as u64;
                    let end_ms = c["end_time"].as_f64().map(|t| (t * 1000.0).max(0.0) as u64);
                    Some(Chapter {
                        title,
                        start_ms,
                        end_ms,
                        url: String::new(),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

fn parse_ytdlp_collection(v: &V, url: &str) -> CollectionDetail {
    let entries = v["entries"].as_array();
    let mut tracks = Vec::new();
    if let Some(arr) = entries {
        for e in arr {
            if let Some(p) = entry_to_clean_track(e) {
                tracks.push(p);
            }
        }
    } else if let Some(p) = entry_to_clean_track(v) {
        tracks.push(p);
    }
    let is_channel = url.contains("/channel/") || url.contains("/@") || url.contains("/c/");
    let raw_id = v["id"].as_str().unwrap_or("");
    let kind = if is_channel {
        "artist"
    } else if v["album"].as_str().is_some_and(|s| !s.is_empty())
        || v["title"]
            .as_str()
            .is_some_and(|t| t.to_ascii_lowercase().contains("album"))
    {
        "album"
    } else {
        "playlist"
    };
    let title = v["title"]
        .as_str()
        .or_else(|| v["channel"].as_str())
        .unwrap_or_else(|| t("Public playlist"))
        .to_string();
    let subtitle = v["channel"]
        .as_str()
        .or_else(|| v["uploader"].as_str())
        .unwrap_or("")
        .to_string();
    let cover = {
        let c = extract_artwork(v);
        if !c.is_empty() {
            c
        } else {
            tracks.first().map(|t| t.cover.clone()).unwrap_or_default()
        }
    };
    let total = tracks.len();
    CollectionDetail {
        id: format!(
            "line:{kind}:{}",
            if raw_id.is_empty() {
                md5_hex(url.as_bytes())
            } else {
                raw_id.to_string()
            }
        ),
        kind: kind.to_string(),
        source: "line".to_string(),
        title,
        subtitle,
        description: v["description"].as_str().unwrap_or("").to_string(),
        cover,
        uri: url.to_string(),
        total,
        tracks,
        ..Default::default()
    }
}

impl Source for LineSource {
    fn id(&self) -> &'static str {
        "line"
    }

    fn name(&self) -> &'static str {
        t("Online music (yt-dlp)")
    }

    fn state(&self) -> SourceState {
        if self.net.is_offline() {
            return SourceState {
                id: self.id().to_string(),
                name: self.name().to_string(),
                ok: false,
                detail: t("No internet connection").to_string(),
                code: Some("offline".to_string()),
            };
        }
        SourceState {
            id: self.id().to_string(),
            name: self.name().to_string(),
            ok: true,
            detail: t("Ready to search and stream online").to_string(),
            code: None,
        }
    }

    fn search(
        &self,
        query: &str,
        limit: usize,
        cancel: Option<&AtomicBool>,
    ) -> Result<SearchBlock> {
        let q = query.trim();
        if q.is_empty() {
            return Ok(SearchBlock {
                source: "line".to_string(),
                ..Default::default()
            });
        }
        // If the query is a direct public link, open it as a playlist/song.
        if q.starts_with("http://") || q.starts_with("https://") {
            let det = self.open_link(q, cancel)?;
            let mut block = SearchBlock {
                source: "line".to_string(),
                songs: det.tracks.clone(),
                ..Default::default()
            };
            let tar = Card {
                id: det.id,
                kind: det.kind.clone(),
                source: "line".to_string(),
                title: det.title,
                subtitle: det.subtitle,
                cover: det.cover,
                uri: det.uri,
                count: det.total,
                owned: false,
                followed: false,
                extra: String::new(),
            };
            match det.kind.as_str() {
                "album" => block.albums.push(tar),
                "artist" => block.artists.push(tar),
                _ => block.playlists.push(tar),
            }
            return Ok(block);
        }

        let key = format!("{}:{}", q.to_lowercase(), limit);
        if let Ok(g) = self.cache_searches.lock()
            && let Some(hit) = g.get(&key)
            && hit.saved.elapsed() < super::CACHE_TTL_SEARCH
        {
            return Ok(hit.block.clone());
        }

        let n = limit.clamp(5, 25);
        let arg = format!("ytsearch{n}:{q}");
        let v = self.execute_ytdlp(
            &["--flat-playlist", "-J", &arg],
            Duration::from_secs(20),
            cancel,
        )?;

        let mut songs = Vec::new();
        let mut artists = Vec::new();
        let mut albums = Vec::new();
        let mut playlists = Vec::new();
        let mut seen_art = HashSet::new();
        let mut seen_alb = HashSet::new();
        let mut seen_pl = HashSet::new();

        if let Some(entries) = v["entries"].as_array() {
            for e in entries {
                let kind_e = e["_type"].as_str().unwrap_or("url");
                if kind_e == "playlist" {
                    let pid = e["id"].as_str().unwrap_or("");
                    let purl = e["url"].as_str().unwrap_or("");
                    if !purl.is_empty() && seen_pl.insert(purl.to_string()) {
                        let es_album = e["title"]
                            .as_str()
                            .is_some_and(|t| t.to_ascii_lowercase().contains("album"));
                        let tar = Card {
                            id: format!(
                                "line:{}:{}",
                                if es_album { "album" } else { "playlist" },
                                if pid.is_empty() {
                                    md5_hex(purl.as_bytes())
                                } else {
                                    pid.to_string()
                                }
                            ),
                            kind: if es_album { "album" } else { "playlist" }.to_string(),
                            source: "line".to_string(),
                            title: e["title"].as_str().unwrap_or("Lista").to_string(),
                            subtitle: e["channel"].as_str().unwrap_or("").to_string(),
                            cover: extract_artwork(e),
                            uri: purl.to_string(),
                            count: e["playlist_count"].as_u64().unwrap_or(0) as usize,
                            owned: false,
                            followed: false,
                            extra: String::new(),
                        };
                        if es_album {
                            albums.push(tar);
                        } else {
                            playlists.push(tar);
                        }
                    }
                    continue;
                }
                if let Some(p) = entry_to_clean_track(e) {
                    if !p.artist.is_empty() && seen_art.insert(p.artist_id.clone()) {
                        let chan_url = e["channel_url"]
                            .as_str()
                            .or_else(|| e["uploader_url"].as_str())
                            .unwrap_or("")
                            .to_string();
                        artists.push(Card {
                            id: p.artist_id.clone(),
                            kind: "artist".to_string(),
                            source: "line".to_string(),
                            title: p.artist.clone(),
                            subtitle: t("Online artist").to_string(),
                            cover: p.cover.clone(),
                            uri: chan_url,
                            count: 0,
                            owned: false,
                            followed: false,
                            extra: String::new(),
                        });
                    }
                    if !p.album.is_empty() && seen_alb.insert(p.album_id.clone()) {
                        albums.push(Card {
                            id: p.album_id.clone(),
                            kind: "album".to_string(),
                            source: "line".to_string(),
                            title: p.album.clone(),
                            subtitle: p.artist.clone(),
                            cover: p.cover.clone(),
                            uri: format!("ytsearch12:{} {} album", p.artist, p.album),
                            count: 0,
                            owned: false,
                            followed: false,
                            extra: String::new(),
                        });
                    }
                    songs.push(p);
                }
            }
        }

        // If the search JSON also included explicit playlists or albums (e.g. adapters).
        if let Some(arr) = v["playlists"].as_array() {
            for pl in arr {
                let purl = pl["url"].as_str().unwrap_or("");
                let pid = pl["id"].as_str().unwrap_or("");
                if !purl.is_empty() && seen_pl.insert(purl.to_string()) {
                    playlists.push(Card {
                        id: format!(
                            "line:playlist:{}",
                            if pid.is_empty() {
                                md5_hex(purl.as_bytes())
                            } else {
                                pid.to_string()
                            }
                        ),
                        kind: "playlist".to_string(),
                        source: "line".to_string(),
                        title: pl["title"]
                            .as_str()
                            .unwrap_or_else(|| t("Playlist"))
                            .to_string(),
                        subtitle: pl["channel"].as_str().unwrap_or("").to_string(),
                        cover: extract_artwork(pl),
                        uri: purl.to_string(),
                        count: pl["playlist_count"].as_u64().unwrap_or(0) as usize,
                        owned: false,
                        followed: false,
                        extra: String::new(),
                    });
                }
            }
        }
        if let Some(arr) = v["albums"].as_array() {
            for al in arr {
                let aurl = al["url"].as_str().unwrap_or("");
                let aid = al["id"].as_str().unwrap_or("");
                if !aurl.is_empty() && seen_alb.insert(aurl.to_string()) {
                    albums.push(Card {
                        id: format!(
                            "line:album:{}",
                            if aid.is_empty() {
                                md5_hex(aurl.as_bytes())
                            } else {
                                aid.to_string()
                            }
                        ),
                        kind: "album".to_string(),
                        source: "line".to_string(),
                        title: al["title"]
                            .as_str()
                            .unwrap_or_else(|| t("Album"))
                            .to_string(),
                        subtitle: al["artist"]
                            .as_str()
                            .or_else(|| al["channel"].as_str())
                            .unwrap_or("")
                            .to_string(),
                        cover: extract_artwork(al),
                        uri: aurl.to_string(),
                        count: al["playlist_count"].as_u64().unwrap_or(0) as usize,
                        owned: false,
                        followed: false,
                        extra: String::new(),
                    });
                }
            }
        }

        let block = SearchBlock {
            source: "line".to_string(),
            songs,
            albums,
            artists,
            playlists,
            ..Default::default()
        };
        if let Ok(mut g) = self.cache_searches.lock() {
            if g.len() > 64 {
                g.clear();
            }
            g.insert(
                key,
                CacheSearch {
                    saved: Instant::now(),
                    block: block.clone(),
                },
            );
        }
        Ok(block)
    }

    fn resolve_stream(
        &self,
        track: &Track,
        force_refresh: bool,
        cancel: Option<&AtomicBool>,
    ) -> Result<ResolvedStream> {
        if !force_refresh
            && let Ok(g) = self.stream_cache.lock()
            && let Some(hit) = g.get(&track.id)
            && hit.expires_at.is_none_or(|t| Instant::now() < t)
        {
            return Ok(hit.clone());
        }
        if track.uri.is_empty() {
            return Err(failure("input", t("Song has no playable URL")));
        }

        let v = self.execute_ytdlp(
            &[
                "--no-playlist",
                "-f",
                "bestaudio[acodec!=none]/bestaudio/best",
                "-J",
                &track.uri,
            ],
            Duration::from_secs(20),
            cancel,
        )?;

        let stream_url = v["url"]
            .as_str()
            .filter(|s| !s.is_empty())
            .or_else(|| {
                v["requested_formats"]
                    .as_array()
                    .and_then(|arr| arr.iter().find_map(|f| f["url"].as_str()))
            })
            .ok_or_else(|| failure("source", t("Could not obtain a valid audio URL")))?
            .to_string();

        let mut headers = HashMap::new();
        if let Some(m) = v["http_headers"].as_object() {
            for (k, val) in m {
                if let Some(s) = val.as_str() {
                    headers.insert(k.clone(), s.to_string());
                }
            }
        }
        let ttl = v["expires_in"]
            .as_u64()
            .map(Duration::from_secs)
            .unwrap_or(STREAM_TTL);
        let dur_ms = v["duration"]
            .as_f64()
            .filter(|&d| d > 0.0)
            .map(|d| (d * 1000.0) as u64);
        let live = v["is_live"].as_bool().unwrap_or(track.live);

        let flow = ResolvedStream {
            uri: stream_url,
            headers,
            expires_at: Some(Instant::now() + ttl),
            dur_ms,
            live,
        };
        if let Ok(mut g) = self.stream_cache.lock() {
            if g.len() > 128 {
                g.clear();
            }
            g.insert(track.id.clone(), flow.clone());
        }
        Ok(flow)
    }

    fn open_files(
        &self,
        kind: &str,
        id: &str,
        uri: &str,
        cancel: Option<&AtomicBool>,
    ) -> Result<CollectionDetail> {
        let key = format!("{kind}:{id}:{uri}");
        if let Ok(g) = self.cache_collections.lock()
            && let Some((ts, det)) = g.get(&key)
            && ts.elapsed() < super::CACHE_TTL_COLLECTION
        {
            return Ok(det.clone());
        }

        let target = if !uri.is_empty() {
            uri.to_string()
        } else if let Some(cid) = id.strip_prefix("line:artist:")
            && cid.starts_with("UC")
        {
            format!("https://www.youtube.com/channel/{cid}")
        } else {
            return Err(failure(
                "missing",
                t("Missing URL for this online collection"),
            ));
        };

        let v = self.execute_ytdlp(
            &["--flat-playlist", "--playlist-end", "60", "-J", &target],
            Duration::from_secs(25),
            cancel,
        )?;
        let mut det = parse_ytdlp_collection(&v, &target);
        if !id.is_empty() {
            det.id = id.to_string();
        }
        if !kind.is_empty() {
            det.kind = kind.to_string();
        }
        if let Ok(mut g) = self.cache_collections.lock() {
            if g.len() > 32 {
                g.clear();
            }
            g.insert(key, (Instant::now(), det.clone()));
        }
        Ok(det)
    }

    fn related(
        &self,
        track: &Track,
        limit: usize,
        cancel: Option<&AtomicBool>,
    ) -> Result<Vec<Track>> {
        let q = if !track.artist.is_empty() {
            format!("{} {}", track.artist, track.title)
        } else {
            track.title.clone()
        };
        let b = self.search(&q, limit.saturating_add(4), cancel)?;
        Ok(b.songs
            .into_iter()
            .filter(|s| s.id != track.id)
            .take(limit)
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn filters_invalid_entries_and_splits_artist_title() {
        assert!(entry_to_clean_track(&json!({"id": "x", "title": "[Deleted video]"})).is_none());
        assert!(entry_to_clean_track(&json!({"id": "x", "title": "[Private video]"})).is_none());
        assert!(entry_to_clean_track(&json!({"id": "x", "title": "   "})).is_none());

        let p = entry_to_clean_track(&json!({
            "id": "abc123",
            "title": "Daft Punk - Instant Crush",
            "channel": "Daft Punk - Topic",
            "duration": 337.5,
            "thumbnails": [
                {"url": "https://img/small.jpg", "width": 120},
                {"url": "https://img/med.jpg", "width": 640},
                {"url": "https://img/huge.jpg", "width": 1920}
            ],
            "chapters": [{"title": "Enter", "start_time": 0.0, "end_time": 30.0}]
        }))
        .unwrap();
        assert_eq!(p.id, "line:abc123");
        assert_eq!(p.artist, "Daft Punk");
        assert_eq!(p.title, "Instant Crush");
        assert_eq!(p.dur, 337_500);
        assert_eq!(p.cover, "https://img/med.jpg");
        assert_eq!(p.chapters.len(), 1);
    }

    #[test]
    fn parses_collection_list_and_channel() {
        let v = json!({
            "id": "PL1",
            "title": "Favoritas 2026",
            "uploader": "Nakar",
            "entries": [
                {"id": "1", "title": "Tema Uno", "artist": "Sol", "duration": 180},
                {"id": "2", "title": "[Deleted video]"},
                {"id": "3", "title": "Tema Dos", "channel": "Luna - Topic", "duration": 200}
            ]
        });
        let det = parse_ytdlp_collection(&v, "https://www.youtube.com/playlist?list=PL1");
        assert_eq!(det.kind, "playlist");
        assert_eq!(det.tracks.len(), 2);
        assert_eq!(det.tracks[1].artist, "Luna");

        let channel = parse_ytdlp_collection(&v, "https://www.youtube.com/@moon");
        assert_eq!(channel.kind, "artist");
    }
}

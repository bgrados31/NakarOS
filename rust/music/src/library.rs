//! Persistent personal library in `$XDG_STATE_HOME/nakar/music/`:
//! likes, mixed playlists with undo/redo and M3U/CSV/other service import/export,
//! history, top tracks, followed artists, podcasts with progress, saved radios, and queue.

use crate::model::{
    Card, EpisodeProgress, HistoryInput, OwnList, PodcastSaved, QueueState, SettingsAudio, Track,
    TrackCount, failure, fold, md5_hex, now_ms,
};
use crate::network::{dir_state_music, save_atomic};
use crate::sources::{Source, SourcesRegistry};
use anyhow::Result;
use nakar_language::t;
use serde::{Deserialize, Serialize};
use serde_json::{Value as V, json};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock};

const MAX_HISTORY: usize = 2000;
const MAX_UNDO: usize = 30;

#[derive(Debug, Default, Serialize, Deserialize)]
struct FilePodcasts {
    #[serde(default)]
    podcasts: Vec<PodcastSaved>,
    #[serde(default)]
    progress: HashMap<String, EpisodeProgress>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct HistoryFile {
    #[serde(default)]
    entries: Vec<HistoryInput>,
    #[serde(default)]
    counts: HashMap<String, TrackCount>,
}

#[derive(Debug, Default)]
struct ListStacks {
    undo: Vec<Vec<Track>>,
    redo: Vec<Vec<Track>>,
}

struct DataState {
    likes: Vec<Track>,
    likes_ids: HashSet<String>,
    playlists: Vec<OwnList>,
    stacks: HashMap<String, ListStacks>,
    history: HistoryFile,
    followed_artists: Vec<Card>,
    radios_saved: Vec<Track>,
    podcasts: FilePodcasts,
    queue: QueueState,
    audio: SettingsAudio,
}

pub struct OwnLibrary {
    dir: PathBuf,
    data: RwLock<DataState>,
}

impl OwnLibrary {
    pub fn open() -> Arc<Self> {
        let dir = dir_state_music();
        let _ = fs::create_dir_all(&dir);

        let likes: Vec<Track> = read_json(&dir.join("likes.json")).unwrap_or_default();
        let likes_ids: HashSet<String> = likes.iter().map(|p| p.id.clone()).collect();
        let playlists: Vec<OwnList> = read_json(&dir.join("playlists.json")).unwrap_or_default();
        let history: HistoryFile = read_json(&dir.join("history.json")).unwrap_or_default();
        let followed_artists: Vec<Card> = read_json(&dir.join("follows.json")).unwrap_or_default();
        let radios_saved: Vec<Track> = read_json(&dir.join("radios.json")).unwrap_or_default();
        let podcasts: FilePodcasts = read_json(&dir.join("podcasts.json")).unwrap_or_default();
        let queue: QueueState = read_json(&dir.join("queue.json")).unwrap_or_default();
        let audio: SettingsAudio = read_json(&dir.join("audio.json")).unwrap_or_default();

        Arc::new(Self {
            dir,
            data: RwLock::new(DataState {
                likes,
                likes_ids,
                playlists,
                stacks: HashMap::new(),
                history,
                followed_artists,
                radios_saved,
                podcasts,
                queue,
                audio,
            }),
        })
    }

    /// Imports existing `.m3u8` playlists in `<Music>/Listas` if not yet imported.
    pub fn sync_local_lists(&self, sources: &SourcesRegistry) {
        let locales = nakar_library::load_local_lists();
        if locales.is_empty() {
            return;
        }
        let mut g = self.data.write().unwrap();
        let mut change = false;
        for ml in locales {
            let ya = g
                .playlists
                .iter()
                .any(|p| p.local_m3u.as_deref() == Some(ml.path.as_str()));
            if ya {
                continue;
            }
            let items: Vec<Track> = ml
                .items
                .iter()
                .filter_map(|r| sources.local.track_by_path(r))
                .collect();
            let id = format!("pl:local:{}", md5_hex(ml.path.as_bytes()));
            g.playlists.push(OwnList {
                id,
                name: ml.name,
                description: t("Playlist from Music folder").to_string(),
                created_at: ml.mtime,
                updated_at: ml.mtime,
                items,
                local_m3u: Some(ml.path),
            });
            change = true;
        }
        if change {
            let _ = write_json(&self.dir.join("playlists.json"), &g.playlists);
        }
    }

    // ── Audio settings and persistent queue ──────────────────────────────────

    pub fn settings_audio(&self) -> SettingsAudio {
        self.data.read().unwrap().audio.clone()
    }

    pub fn save_settings_audio(&self, audio: SettingsAudio) {
        let mut g = self.data.write().unwrap();
        g.audio = audio;
        let _ = write_json(&self.dir.join("audio.json"), &g.audio);
    }

    pub fn queue(&self) -> QueueState {
        self.data.read().unwrap().queue.clone()
    }

    pub fn save_queue(&self, queue: QueueState) {
        let mut g = self.data.write().unwrap();
        g.queue = queue;
        let _ = write_json(&self.dir.join("queue.json"), &g.queue);
    }

    // ── Me gusta ─────────────────────────────────────────────────────────────

    pub fn likes_it(&self, track_id: &str) -> bool {
        self.data.read().unwrap().likes_ids.contains(track_id)
    }

    pub fn toggle_favorite(&self, track: Track, force: Option<bool>) -> bool {
        let mut g = self.data.write().unwrap();
        let ya = g.likes_ids.contains(&track.id);
        let fresh = force.unwrap_or(!ya);
        if fresh && !ya {
            g.likes_ids.insert(track.id.clone());
            g.likes.insert(0, track);
        } else if !fresh && ya {
            g.likes_ids.remove(&track.id);
            g.likes.retain(|x| x.id != track.id);
        }
        let _ = write_json(&self.dir.join("likes.json"), &g.likes);
        fresh
    }

    pub fn list_favorites(
        &self,
        q: &str,
        sort: &str,
        offset: usize,
        limit: usize,
    ) -> (Vec<Track>, usize) {
        let g = self.data.read().unwrap();
        filter_and_paginate(&g.likes, q, sort, offset, limit)
    }

    pub fn all_favorites(&self) -> Vec<Track> {
        self.data.read().unwrap().likes.clone()
    }

    // ── History and top tracks ───────────────────────────────────────────────

    pub fn register_playback(&self, track: &Track, listened_ms: u64) {
        let mut g = self.data.write().unwrap();
        let now = now_ms();
        // Avoid immediate duplicate of the same song within < 30 s
        let repeat_limit = g
            .history
            .entries
            .first()
            .is_some_and(|e| e.track.id == track.id && now - e.played_at < 30_000);
        if repeat_limit {
            if let Some(first) = g.history.entries.first_mut() {
                first.listened_ms = first.listened_ms.max(listened_ms);
            }
        } else {
            g.history.entries.insert(
                0,
                HistoryInput {
                    track: track.clone(),
                    played_at: now,
                    listened_ms,
                },
            );
            if g.history.entries.len() > MAX_HISTORY {
                g.history.entries.truncate(MAX_HISTORY);
            }
            let entry = g
                .history
                .counts
                .entry(track.id.clone())
                .or_insert_with(|| TrackCount {
                    track: track.clone(),
                    plays: 0,
                    last_played: now,
                });
            entry.plays += 1;
            entry.last_played = now;
            entry.track = track.clone();
        }
        let _ = write_json(&self.dir.join("history.json"), &g.history);
    }

    pub fn history(&self, q: &str, offset: usize, limit: usize) -> (Vec<Track>, usize) {
        let g = self.data.read().unwrap();
        let tracks: Vec<Track> = g.history.entries.iter().map(|e| e.track.clone()).collect();
        filter_and_paginate(&tracks, q, "default", offset, limit)
    }

    pub fn most_played(&self, q: &str, offset: usize, limit: usize) -> (Vec<V>, usize) {
        let g = self.data.read().unwrap();
        let qf = fold(q.trim());
        let mut accounts: Vec<&TrackCount> = g
            .history
            .counts
            .values()
            .filter(|c| {
                qf.is_empty()
                    || fold(&c.track.title).contains(&qf)
                    || fold(&c.track.artist).contains(&qf)
            })
            .collect();
        accounts.sort_by(|a, b| {
            b.plays
                .cmp(&a.plays)
                .then_with(|| b.last_played.cmp(&a.last_played))
        });
        let total = accounts.len();
        let items = accounts
            .into_iter()
            .skip(offset)
            .take(limit.clamp(1, 200))
            .map(|c| {
                let mut v = serde_json::to_value(&c.track).unwrap_or_else(|_| json!({}));
                if let Some(obj) = v.as_object_mut() {
                    obj.insert("plays".to_string(), json!(c.plays));
                    obj.insert("lastPlayed".to_string(), json!(c.last_played));
                }
                v
            })
            .collect();
        (items, total)
    }

    pub fn accounts_snapshot(&self) -> Vec<TrackCount> {
        self.data
            .read()
            .unwrap()
            .history
            .counts
            .values()
            .cloned()
            .collect()
    }

    pub fn recent_history(&self, limit: usize) -> Vec<HistoryInput> {
        self.data
            .read()
            .unwrap()
            .history
            .entries
            .iter()
            .take(limit)
            .cloned()
            .collect()
    }

    // ── Followed artists and saved radios ────────────────────────────────────

    pub fn follows_artist(&self, id: &str) -> bool {
        self.data
            .read()
            .unwrap()
            .followed_artists
            .iter()
            .any(|a| a.id == id)
    }

    pub fn toggle_follow_artist(&self, mut tar: Card, force: Option<bool>) -> bool {
        let mut g = self.data.write().unwrap();
        let ya = g.followed_artists.iter().any(|a| a.id == tar.id);
        let fresh = force.unwrap_or(!ya);
        if fresh && !ya {
            tar.kind = "artist".to_string();
            tar.followed = true;
            g.followed_artists.insert(0, tar);
        } else if !fresh && ya {
            g.followed_artists.retain(|a| a.id != tar.id);
        }
        let _ = write_json(&self.dir.join("follows.json"), &g.followed_artists);
        fresh
    }

    pub fn followed_artists(&self) -> Vec<Card> {
        self.data.read().unwrap().followed_artists.clone()
    }

    pub fn save_radio(&self, radio: Track, save: bool) -> bool {
        let mut g = self.data.write().unwrap();
        let ya = g.radios_saved.iter().any(|r| r.id == radio.id);
        if save && !ya {
            g.radios_saved.insert(0, radio);
        } else if !save && ya {
            g.radios_saved.retain(|r| r.id != radio.id);
        }
        let _ = write_json(&self.dir.join("radios.json"), &g.radios_saved);
        save
    }

    pub fn radios_saved(&self) -> Vec<Track> {
        self.data.read().unwrap().radios_saved.clone()
    }

    // ── Subscribed podcasts and progress ─────────────────────────────────────

    pub fn podcasts_subscribed(&self) -> Vec<PodcastSaved> {
        self.data.read().unwrap().podcasts.podcasts.clone()
    }

    pub fn search_podcast(&self, id_o_url: &str) -> Option<PodcastSaved> {
        let g = self.data.read().unwrap();
        g.podcasts
            .podcasts
            .iter()
            .find(|p| p.id == id_o_url || p.feed_url == id_o_url)
            .cloned()
    }

    pub fn save_podcast(&self, pod: PodcastSaved) -> (PodcastSaved, usize) {
        let mut g = self.data.write().unwrap();
        let fresh = if let Some(pos) = g
            .podcasts
            .podcasts
            .iter()
            .position(|p| p.id == pod.id || p.feed_url == pod.feed_url)
        {
            let old: HashSet<&str> = g.podcasts.podcasts[pos]
                .episodes
                .iter()
                .map(|e| e.id.as_str())
                .collect();
            let c = pod
                .episodes
                .iter()
                .filter(|e| !old.contains(e.id.as_str()))
                .count();
            g.podcasts.podcasts[pos] = pod.clone();
            c
        } else {
            let c = pod.episodes.len();
            g.podcasts.podcasts.insert(0, pod.clone());
            c
        };
        let _ = write_json(&self.dir.join("podcasts.json"), &g.podcasts);
        (pod, fresh)
    }

    pub fn remove_podcast(&self, id: &str) -> bool {
        let mut g = self.data.write().unwrap();
        let before = g.podcasts.podcasts.len();
        g.podcasts
            .podcasts
            .retain(|p| p.id != id && p.feed_url != id);
        let change = g.podcasts.podcasts.len() != before;
        if change {
            let _ = write_json(&self.dir.join("podcasts.json"), &g.podcasts);
        }
        change
    }

    pub fn save_episode_progress(
        &self,
        podcast_id: &str,
        episode_id: &str,
        pos_ms: u64,
        dur_ms: u64,
        completed: Option<bool>,
    ) {
        let mut g = self.data.write().unwrap();
        let comp = completed.unwrap_or_else(|| {
            (dur_ms >= 60_000 && pos_ms + 15_000 >= dur_ms)
                || (dur_ms > 0 && pos_ms.saturating_mul(100) >= dur_ms.saturating_mul(95))
        });
        g.podcasts.progress.insert(
            episode_id.to_string(),
            EpisodeProgress {
                podcast_id: podcast_id.to_string(),
                episode_id: episode_id.to_string(),
                pos_ms: if comp { 0 } else { pos_ms },
                dur_ms,
                completed: comp,
                updated_at: now_ms(),
            },
        );
        let _ = write_json(&self.dir.join("podcasts.json"), &g.podcasts);
    }

    pub fn episode_progress(&self, episode_id: &str) -> Option<EpisodeProgress> {
        self.data
            .read()
            .unwrap()
            .podcasts
            .progress
            .get(episode_id)
            .cloned()
    }

    pub fn all_progresses(&self) -> HashMap<String, EpisodeProgress> {
        self.data.read().unwrap().podcasts.progress.clone()
    }

    /// Episodes started and not finished, sorted most recent to oldest.
    pub fn ongoing_episodes(&self, limit: usize) -> Vec<(Track, EpisodeProgress)> {
        let g = self.data.read().unwrap();
        let mut out = Vec::new();
        for pod in &g.podcasts.podcasts {
            for ep in &pod.episodes {
                if let Some(prog) = g.podcasts.progress.get(&ep.id)
                    && !prog.completed
                    && prog.pos_ms >= 1_000
                {
                    out.push((ep.clone(), prog.clone()));
                }
            }
        }
        out.sort_by_key(|a| std::cmp::Reverse(a.1.updated_at));
        out.truncate(limit);
        out
    }

    /// Recent episodes from subscribed podcasts for "New from what you follow".
    pub fn recent_episodes(&self, limit: usize) -> Vec<Track> {
        let g = self.data.read().unwrap();
        let mut eps: Vec<Track> = g
            .podcasts
            .podcasts
            .iter()
            .flat_map(|p| p.episodes.iter().take(5).cloned())
            .collect();
        eps.sort_by_key(|a| std::cmp::Reverse(a.pub_date));
        eps.truncate(limit);
        eps
    }

    // ── Own playlists (mixed, undo/redo, sort, import/export) ──────

    pub fn list_lists(&self) -> Vec<Card> {
        let g = self.data.read().unwrap();
        g.playlists
            .iter()
            .map(|pl| Card {
                id: pl.id.clone(),
                kind: "playlist".to_string(),
                source: "own".to_string(),
                title: pl.name.clone(),
                subtitle: format!(
                    "{} {}",
                    pl.items.len(),
                    if pl.items.len() == 1 {
                        t("song")
                    } else {
                        t("songs")
                    }
                ),
                cover: pl
                    .items
                    .iter()
                    .find(|i| !i.cover.is_empty())
                    .map(|i| i.cover.clone())
                    .unwrap_or_default(),
                uri: String::new(),
                count: pl.items.len(),
                owned: true,
                followed: false,
                extra: pl.description.clone(),
            })
            .collect()
    }

    pub fn obtain_list(&self, id: &str) -> Option<(OwnList, bool, bool)> {
        let g = self.data.read().unwrap();
        let pl = g.playlists.iter().find(|p| p.id == id)?.clone();
        let (undo, redo) = g
            .stacks
            .get(id)
            .map_or((false, false), |s| (!s.undo.is_empty(), !s.redo.is_empty()));
        Some((pl, undo, redo))
    }

    pub fn create_list(&self, caption: &str, items: Vec<Track>) -> Result<OwnList> {
        let clean = caption.trim();
        if clean.is_empty() {
            return Err(failure("input", t("Playlist needs a name")));
        }
        let mut g = self.data.write().unwrap();
        let now = now_ms();
        let id = format!("pl:{:x}-{}", fastrand::u64(..), now);
        let pl = OwnList {
            id,
            name: clean.to_string(),
            description: String::new(),
            created_at: now,
            updated_at: now,
            items,
            local_m3u: None,
        };
        g.playlists.insert(0, pl.clone());
        let _ = write_json(&self.dir.join("playlists.json"), &g.playlists);
        Ok(pl)
    }

    pub fn rename_list(&self, id: &str, new_name: &str) -> Result<OwnList> {
        let clean = new_name.trim();
        if clean.is_empty() {
            return Err(failure("input", t("Playlist name cannot be empty")));
        }
        let mut g = self.data.write().unwrap();
        let pl = g
            .playlists
            .iter_mut()
            .find(|p| p.id == id)
            .ok_or_else(|| failure("missing", t("Playlist does not exist")))?;
        pl.name = clean.to_string();
        pl.updated_at = now_ms();
        let res = pl.clone();
        let _ = write_json(&self.dir.join("playlists.json"), &g.playlists);
        Ok(res)
    }

    pub fn delete_list(&self, id: &str) -> Result<()> {
        let mut g = self.data.write().unwrap();
        let pos = g
            .playlists
            .iter()
            .position(|p| p.id == id)
            .ok_or_else(|| failure("missing", t("Playlist does not exist")))?;
        let deleted = g.playlists.remove(pos);
        g.stacks.remove(id);
        // If backed by a local `.m3u8` file, move it to the trash (reversible).
        if let Some(ref m3u) = deleted.local_m3u
            && Path::new(m3u).is_file()
        {
            let _ = nakar_media::move_to_trash(Path::new(m3u));
        }
        let _ = write_json(&self.dir.join("playlists.json"), &g.playlists);
        Ok(())
    }

    fn mutate_list(
        &self,
        id: &str,
        mutation: impl FnOnce(&mut Vec<Track>) -> Result<bool>,
    ) -> Result<(OwnList, bool, bool)> {
        let mut g = self.data.write().unwrap();
        let pos = g
            .playlists
            .iter()
            .position(|p| p.id == id)
            .ok_or_else(|| failure("missing", t("Playlist does not exist")))?;
        let prior = g.playlists[pos].items.clone();
        let change = mutation(&mut g.playlists[pos].items)?;
        if change {
            g.playlists[pos].updated_at = now_ms();
            let stack = g.stacks.entry(id.to_string()).or_default();
            stack.undo.push(prior);
            if stack.undo.len() > MAX_UNDO {
                stack.undo.remove(0);
            }
            stack.redo.clear();
            let _ = write_json(&self.dir.join("playlists.json"), &g.playlists);
        }
        let pl = g.playlists[pos].clone();
        let (u, r) = g
            .stacks
            .get(id)
            .map_or((false, false), |s| (!s.undo.is_empty(), !s.redo.is_empty()));
        Ok((pl, u, r))
    }

    pub fn list_add(&self, id: &str, items: Vec<Track>) -> Result<(OwnList, usize, bool, bool)> {
        let mut added = 0usize;
        let (pl, u, r) = self.mutate_list(id, |list| {
            let mut change = false;
            for it in items {
                if !list.iter().any(|x| x.id == it.id) {
                    list.push(it);
                    added += 1;
                    change = true;
                }
            }
            Ok(change)
        })?;
        Ok((pl, added, u, r))
    }

    pub fn list_remove(
        &self,
        id: &str,
        indexes: &[usize],
        track_ids: &[String],
    ) -> Result<(OwnList, bool, bool)> {
        self.mutate_list(id, |list| {
            let before = list.len();
            if !indexes.is_empty() {
                let remove: HashSet<usize> = indexes.iter().copied().collect();
                let mut idx = 0usize;
                list.retain(|_| {
                    let keep = !remove.contains(&idx);
                    idx += 1;
                    keep
                });
            }
            if !track_ids.is_empty() {
                let remove: HashSet<&str> = track_ids.iter().map(String::as_str).collect();
                list.retain(|p| !remove.contains(p.id.as_str()));
            }
            Ok(list.len() != before)
        })
    }

    pub fn list_relocate(&self, id: &str, from: usize, to: usize) -> Result<(OwnList, bool, bool)> {
        self.mutate_list(id, |list| {
            if from >= list.len() || to >= list.len() {
                return Err(failure("input", t("Position out of range in playlist")));
            }
            if from == to {
                return Ok(false);
            }
            let item = list.remove(from);
            list.insert(to, item);
            Ok(true)
        })
    }

    pub fn list_sort(&self, id: &str, by: &str) -> Result<(OwnList, bool, bool)> {
        self.mutate_list(id, |list| {
            if list.len() < 2 {
                return Ok(false);
            }
            let before = list.clone();
            match by {
                "title" => list.sort_by_key(|a| fold(&a.title)),
                "artist" => list.sort_by(|a, b| {
                    fold(&a.artist)
                        .cmp(&fold(&b.artist))
                        .then_with(|| fold(&a.title).cmp(&fold(&b.title)))
                }),
                "album" => list.sort_by(|a, b| {
                    fold(&a.album)
                        .cmp(&fold(&b.album))
                        .then_with(|| a.track.cmp(&b.track))
                }),
                "duration" => list.sort_by_key(|a| a.dur),
                "duration_desc" => list.sort_by_key(|a| std::cmp::Reverse(a.dur)),
                "source" => list.sort_by(|a, b| a.source.cmp(&b.source)),
                "reverse" => list.reverse(),
                _ => return Err(failure("input", t("Unknown sort order"))),
            }
            Ok(*list != before)
        })
    }

    pub fn list_undo(&self, id: &str) -> Result<(OwnList, bool, bool)> {
        let mut g = self.data.write().unwrap();
        let pos = g
            .playlists
            .iter()
            .position(|p| p.id == id)
            .ok_or_else(|| failure("missing", t("Playlist does not exist")))?;
        let prior = g
            .stacks
            .get_mut(id)
            .and_then(|s| s.undo.pop())
            .ok_or_else(|| failure("input", t("Nothing to undo in this playlist")))?;
        let current = std::mem::replace(&mut g.playlists[pos].items, prior);
        g.playlists[pos].updated_at = now_ms();
        g.stacks
            .entry(id.to_string())
            .or_default()
            .redo
            .push(current);
        let _ = write_json(&self.dir.join("playlists.json"), &g.playlists);
        let pl = g.playlists[pos].clone();
        let (u, r) = g
            .stacks
            .get(id)
            .map_or((false, false), |s| (!s.undo.is_empty(), !s.redo.is_empty()));
        Ok((pl, u, r))
    }

    pub fn list_redo(&self, id: &str) -> Result<(OwnList, bool, bool)> {
        let mut g = self.data.write().unwrap();
        let pos = g
            .playlists
            .iter()
            .position(|p| p.id == id)
            .ok_or_else(|| failure("missing", t("Playlist does not exist")))?;
        let sig = g
            .stacks
            .get_mut(id)
            .and_then(|s| s.redo.pop())
            .ok_or_else(|| failure("input", t("Nothing to redo in this playlist")))?;
        let current = std::mem::replace(&mut g.playlists[pos].items, sig);
        g.playlists[pos].updated_at = now_ms();
        g.stacks
            .entry(id.to_string())
            .or_default()
            .undo
            .push(current);
        let _ = write_json(&self.dir.join("playlists.json"), &g.playlists);
        let pl = g.playlists[pos].clone();
        let (u, r) = g
            .stacks
            .get(id)
            .map_or((false, false), |s| (!s.undo.is_empty(), !s.redo.is_empty()));
        Ok((pl, u, r))
    }

    // ── Exportar M3U / CSV ───────────────────────────────────────────────────

    pub fn export_list(&self, id: &str, kind_of: &str, destination: &Path) -> Result<usize> {
        let (pl, _, _) = self
            .obtain_list(id)
            .ok_or_else(|| failure("missing", t("Playlist does not exist")))?;
        let content = match kind_of.to_ascii_lowercase().as_str() {
            "m3u" | "m3u8" => {
                let mut s = String::from("#EXTM3U\n");
                for p in &pl.items {
                    let segs = if p.live { -1i64 } else { (p.dur / 1000) as i64 };
                    let caption = if p.artist.is_empty() {
                        p.title.clone()
                    } else {
                        format!("{} - {}", p.artist, p.title)
                    };
                    s.push_str(&format!("#EXTINF:{segs},{caption}\n"));
                    s.push_str(&format!("#NAKAR-SOURCE:{}\n", p.source));
                    s.push_str(&p.uri);
                    s.push('\n');
                }
                s
            }
            "csv" => {
                let mut s = String::from("title,artist,album,duration_ms,source,uri,id\n");
                for p in &pl.items {
                    s.push_str(&format!(
                        "{},{},{},{},{},{},{}\n",
                        csv_cell(&p.title),
                        csv_cell(&p.artist),
                        csv_cell(&p.album),
                        p.dur,
                        csv_cell(&p.source),
                        csv_cell(&p.uri),
                        csv_cell(&p.id)
                    ));
                }
                s
            }
            _ => {
                return Err(failure(
                    "input",
                    t("Unsupported export format (use m3u or csv)"),
                ));
            }
        };
        save_atomic(destination, content.as_bytes())
            .map_err(|_| failure("perm", t("Could not save file in that folder")))?;
        Ok(pl.items.len())
    }

    /// Imports a playlist from M3U/M3U8, CSV (Nakar, Spotify/Exportify, TuneMyMusic, Soundiiz), or JSON.
    /// Matches against the local library first and optionally resolves the rest online.
    pub fn import_list(
        &self,
        path: &Path,
        name_opt: Option<&str>,
        resolve_online: bool,
        sources: &SourcesRegistry,
        cancel: Option<&AtomicBool>,
        mut on_progress: impl FnMut(usize, usize, usize, usize, &str),
    ) -> Result<(OwnList, usize, Vec<String>)> {
        if !path.is_file() {
            return Err(failure("missing", t("Import file not found")));
        }
        let text = fs::read_to_string(path)
            .map_err(|_| failure("perm", t("Could not read playlist file")))?;
        let base_dir = path.parent().unwrap_or_else(|| Path::new("."));
        let ext = path
            .extension()
            .unwrap_or_default()
            .to_string_lossy()
            .to_ascii_lowercase();
        let name_def = path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| t("Imported playlist").to_string());
        let caption = name_opt
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(&name_def);

        let raw = if ext == "json"
            || text.trim_start().starts_with('{')
            || text.trim_start().starts_with('[')
        {
            parse_import_json(&text)?
        } else if ext == "csv" || ext == "tsv" {
            parse_import_csv(&text)?
        } else {
            parse_import_m_3_u(&text, base_dir)
        };

        let total = raw.len();
        let mut resolved: Vec<Track> = Vec::new();
        let mut unresolved: Vec<String> = Vec::new();

        for (i, raw_one) in raw.into_iter().enumerate() {
            if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
                return Err(failure("cancelled", t("Import cancelled")));
            }
            let label = if raw_one.artist.is_empty() {
                raw_one.title.clone()
            } else {
                format!("{} - {}", raw_one.artist, raw_one.title)
            };
            on_progress(i, total, resolved.len(), unresolved.len(), &label);

            // 1. Direct local file
            if !raw_one.uri.is_empty() && !raw_one.uri.contains("://") {
                let cand = Path::new(&raw_one.uri);
                let abs = if cand.is_absolute() {
                    cand.to_path_buf()
                } else {
                    base_dir.join(cand)
                };
                if abs.is_file()
                    && let Some(p) = sources.local.track_by_path(&abs.to_string_lossy())
                {
                    resolved.push(p);
                    continue;
                }
            }
            // 2. Direct HTTP/HTTPS URI already known (radio, podcast, or online link)
            if raw_one.uri.starts_with("http://") || raw_one.uri.starts_with("https://") {
                let src = if !raw_one.source.is_empty() {
                    raw_one.source.clone()
                } else if raw_one.uri.contains("youtube.com") || raw_one.uri.contains("youtu.be") {
                    "line".to_string()
                } else {
                    "radio".to_string()
                };
                let live = src == "radio";
                resolved.push(Track {
                    id: format!("{src}:{}", md5_hex(raw_one.uri.as_bytes())),
                    source: src.clone(),
                    kind: if live { "radio" } else { "song" }.to_string(),
                    title: if raw_one.title.is_empty() {
                        raw_one.uri.clone()
                    } else {
                        raw_one.title
                    },
                    artist: raw_one.artist,
                    album: raw_one.album,
                    dur: raw_one.dur_ms,
                    uri: raw_one.uri,
                    live,
                    ..Default::default()
                });
                continue;
            }
            // 3. Match in the local library on the computer
            if let Some(p) = sources.local.search_match(&raw_one.title, &raw_one.artist) {
                resolved.push(p);
                continue;
            }
            // 4. Online search with `yt-dlp` (Spotify/Apple/YouTube export)
            if resolve_online && !raw_one.title.is_empty() {
                let q = if raw_one.artist.is_empty() {
                    raw_one.title.clone()
                } else {
                    format!("{} {}", raw_one.artist, raw_one.title)
                };
                if let Ok(block) = sources.line.search(&q, 3, cancel)
                    && let Some(mut hit) = block.songs.into_iter().next()
                {
                    if hit.album.is_empty() && !raw_one.album.is_empty() {
                        hit.album = raw_one.album;
                    }
                    resolved.push(hit);
                    continue;
                }
            }
            unresolved.push(label);
        }
        on_progress(total, total, resolved.len(), unresolved.len(), "");

        let matched = resolved.len();
        let pl = self.create_list(caption, resolved)?;
        Ok((pl, matched, unresolved))
    }
}

#[derive(Debug)]
struct RowImport {
    title: String,
    artist: String,
    album: String,
    dur_ms: u64,
    source: String,
    uri: String,
}

fn parse_import_m_3_u(text: &str, base_dir: &Path) -> Vec<RowImport> {
    let mut out = Vec::new();
    let mut pending_title = String::new();
    let mut pending_artist = String::new();
    let mut pending_dur = 0u64;
    let mut pending_source = String::new();

    for line in text.lines() {
        let l = line.trim();
        if l.is_empty() {
            continue;
        }
        if let Some(rest) = l.strip_prefix("#EXTINF:") {
            let (dur_s, name_s) = rest.split_once(',').unwrap_or((rest, ""));
            if let Ok(d) = dur_s.trim().parse::<i64>()
                && d > 0
            {
                pending_dur = (d as u64) * 1000;
            }
            if let Some((a, t)) = name_s.split_once(" - ") {
                pending_artist = a.trim().to_string();
                pending_title = t.trim().to_string();
            } else {
                pending_title = name_s.trim().to_string();
            }
            continue;
        }
        if let Some(src) = l.strip_prefix("#NAKAR-SOURCE:") {
            pending_source = src.trim().to_string();
            continue;
        }
        if l.starts_with('#') {
            continue;
        }
        let uri = if l.contains("://") {
            l.to_string()
        } else {
            let p = Path::new(l);
            if p.is_absolute() {
                l.to_string()
            } else {
                base_dir.join(p).to_string_lossy().into_owned()
            }
        };
        let title = if pending_title.is_empty() {
            Path::new(&uri)
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| uri.clone())
        } else {
            std::mem::take(&mut pending_title)
        };
        out.push(RowImport {
            title,
            artist: std::mem::take(&mut pending_artist),
            album: String::new(),
            dur_ms: std::mem::take(&mut pending_dur),
            source: std::mem::take(&mut pending_source),
            uri,
        });
    }
    out
}

fn parse_import_csv(text: &str) -> Result<Vec<RowImport>> {
    let sin_bom = text.strip_prefix('\u{feff}').unwrap_or(text);
    let rows = parse_csv_rows(sin_bom);
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let cab: Vec<String> = rows[0].iter().map(|s| fold(s.trim())).collect();
    let idx = |keys: &[&str]| -> Option<usize> {
        cab.iter()
            .position(|h| keys.iter().any(|k| h == k || h.contains(k)))
    };

    // untranslated: from here
    let c_title = idx(&[
        "track name",
        "title",
        "titulo",
        "song",
        "cancion",
        "name",
        "nombre",
    ]);
    let c_artist = idx(&["artist name", "artist", "artista", "artists", "artistas"]);
    let c_album = idx(&["album name", "album"]);
    let c_dur = idx(&["duration_ms", "duration (ms)", "duracion", "duration"]);
    let c_src = idx(&["source", "fuente"]);
    let c_uri = idx(&["uri", "url", "path", "ruta"]);
    // untranslated: to here

    let Some(ti) = c_title else {
        return Err(failure(
            "format",
            t("CSV has no recognizable title or song column"),
        ));
    };

    let mut out = Vec::new();
    for row in rows.into_iter().skip(1) {
        let title = row.get(ti).map(|s| s.trim()).unwrap_or("").to_string();
        if title.is_empty() {
            continue;
        }
        let artist = c_artist
            .and_then(|i| row.get(i))
            .map(|s| s.trim().replace(';', ", "))
            .unwrap_or_default();
        let album = c_album
            .and_then(|i| row.get(i))
            .map(|s| s.trim().to_string())
            .unwrap_or_default();
        let dur_ms = c_dur
            .and_then(|i| row.get(i))
            .and_then(|s| s.trim().parse::<u64>().ok())
            .unwrap_or(0);
        let source = c_src
            .and_then(|i| row.get(i))
            .map(|s| s.trim().to_string())
            .unwrap_or_default();
        let raw_uri = c_uri
            .and_then(|i| row.get(i))
            .map(|s| s.trim().to_string())
            .unwrap_or_default();
        // `spotify:track:...` URIs are not directly playable: leave uri empty to resolve by title/artist.
        let uri = if raw_uri.starts_with("spotify:") {
            String::new()
        } else {
            raw_uri
        };
        out.push(RowImport {
            title,
            artist,
            album,
            dur_ms,
            source,
            uri,
        });
    }
    Ok(out)
}

fn parse_import_json(text: &str) -> Result<Vec<RowImport>> {
    let v: V = serde_json::from_str(text)
        .map_err(|_| failure("format", t("Playlist JSON file is corrupted")))?;
    let arr = v
        .as_array()
        .or_else(|| v["items"].as_array())
        .or_else(|| v["tracks"].as_array())
        .or_else(|| {
            v["playlists"]
                .as_array()
                .and_then(|a| a.first())
                .and_then(|p| p["items"].as_array())
        })
        .ok_or_else(|| failure("format", t("No song list found in JSON")))?;

    let mut out = Vec::new();
    for item in arr {
        let obj = item.get("track").unwrap_or(item);
        let title = obj["title"]
            .as_str()
            .or_else(|| obj["trackName"].as_str())
            .or_else(|| obj["name"].as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        if title.is_empty() {
            continue;
        }
        let artist = obj["artist"]
            .as_str()
            .or_else(|| obj["artistName"].as_str())
            .map(ToString::to_string)
            .or_else(|| {
                obj["artists"].as_array().map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str().or_else(|| x["name"].as_str()))
                        .collect::<Vec<_>>()
                        .join(", ")
                })
            })
            .unwrap_or_default();
        let album = obj["album"]
            .as_str()
            .or_else(|| obj["albumName"].as_str())
            .or_else(|| obj["album"]["name"].as_str())
            .unwrap_or("")
            .to_string();
        let uri = obj["uri"]
            .as_str()
            .or_else(|| obj["url"].as_str())
            .filter(|u| !u.starts_with("spotify:"))
            .unwrap_or("")
            .to_string();
        let dur_ms = obj["dur"]
            .as_u64()
            .or_else(|| obj["duration_ms"].as_u64())
            .unwrap_or(0);
        let source = obj["source"].as_str().unwrap_or("").to_string();
        out.push(RowImport {
            title,
            artist,
            album,
            dur_ms,
            source,
            uri,
        });
    }
    Ok(out)
}

fn parse_csv_rows(s: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut cell = String::new();
    let mut in_quotes = false;
    let mut chars = s.chars().peekable();

    while let Some(c) = chars.next() {
        if in_quotes {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    cell.push('"');
                } else {
                    in_quotes = false;
                }
            } else {
                cell.push(c);
            }
        } else {
            match c {
                '"' if cell.is_empty() => in_quotes = true,
                ',' => {
                    row.push(std::mem::take(&mut cell));
                }
                '\r' => {
                    if chars.peek() == Some(&'\n') {
                        chars.next();
                    }
                    row.push(std::mem::take(&mut cell));
                    if !row.iter().all(|x| x.is_empty()) {
                        rows.push(std::mem::take(&mut row));
                    } else {
                        row.clear();
                    }
                }
                '\n' => {
                    row.push(std::mem::take(&mut cell));
                    if !row.iter().all(|x| x.is_empty()) {
                        rows.push(std::mem::take(&mut row));
                    } else {
                        row.clear();
                    }
                }
                _ => cell.push(c),
            }
        }
    }
    if !cell.is_empty() || !row.is_empty() {
        row.push(cell);
        if !row.iter().all(|x| x.is_empty()) {
            rows.push(row);
        }
    }
    rows
}

fn csv_cell(s: &str) -> String {
    if s.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn filter_and_paginate(
    list: &[Track],
    q: &str,
    sort: &str,
    offset: usize,
    limit: usize,
) -> (Vec<Track>, usize) {
    let qf = fold(q.trim());
    let mut out: Vec<Track> = list
        .iter()
        .filter(|p| {
            qf.is_empty()
                || fold(&p.title).contains(&qf)
                || fold(&p.artist).contains(&qf)
                || fold(&p.album).contains(&qf)
        })
        .cloned()
        .collect();
    match sort {
        "title" => out.sort_by_key(|a| fold(&a.title)),
        "artist" => out.sort_by_key(|a| fold(&a.artist)),
        "album" => out.sort_by_key(|a| fold(&a.album)),
        "duration" => out.sort_by_key(|a| std::cmp::Reverse(a.dur)),
        _ => {}
    }
    let total = out.len();
    let page = out
        .into_iter()
        .skip(offset)
        .take(limit.clamp(1, 500))
        .collect();
    (page, total)
}

fn read_json<T: for<'de> Deserialize<'de>>(path: &Path) -> Option<T> {
    let bytes = fs::read(path).ok()?;
    serde_json::from_slice(&bytes).ok()
}

fn write_json<T: Serialize>(path: &Path, value: &T) -> std::io::Result<()> {
    let bytes = serde_json::to_vec(value).map_err(std::io::Error::other)?;
    save_atomic(path, &bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Failure;

    fn track(id: &str, title: &str, artist: &str) -> Track {
        Track {
            id: id.to_string(),
            source: "local".to_string(),
            kind: "song".to_string(),
            title: title.to_string(),
            artist: artist.to_string(),
            ..Default::default()
        }
    }

    fn bib_temporal() -> (tempfile::TempDir, OwnLibrary) {
        let tmp = tempfile::tempdir().unwrap();
        let bib = OwnLibrary {
            dir: tmp.path().to_path_buf(),
            data: RwLock::new(DataState {
                likes: Vec::new(),
                likes_ids: HashSet::new(),
                playlists: Vec::new(),
                stacks: HashMap::new(),
                history: HistoryFile::default(),
                followed_artists: Vec::new(),
                radios_saved: Vec::new(),
                podcasts: FilePodcasts::default(),
                queue: QueueState::default(),
                audio: SettingsAudio::default(),
            }),
        };
        (tmp, bib)
    }

    #[test]
    fn undo_and_redo_in_own_lists() {
        let (_tmp, bib) = bib_temporal();
        let p1 = track("1", "Zeta", "Art B");
        let p2 = track("2", "Alfa", "Art A");
        let p3 = track("3", "Beta", "Art C");

        let pl = bib
            .create_list("Viaje", vec![p1.clone(), p2.clone()])
            .unwrap();
        assert!(bib.list_undo(&pl.id).is_err());

        bib.list_add(&pl.id, vec![p3.clone()]).unwrap();
        let (cur, can_u, can_r) = bib.obtain_list(&pl.id).unwrap();
        assert_eq!(cur.items.len(), 3);
        assert!(can_u && !can_r);

        bib.list_sort(&pl.id, "title").unwrap();
        let (ord, _, _) = bib.obtain_list(&pl.id).unwrap();
        assert_eq!(ord.items[0].title, "Alfa");
        assert_eq!(ord.items[2].title, "Zeta");

        let (after_u, _, can_r2) = bib.list_undo(&pl.id).unwrap();
        assert_eq!(after_u.items[0].title, "Zeta");
        assert!(can_r2);

        let (after_r, _, _) = bib.list_redo(&pl.id).unwrap();
        assert_eq!(after_r.items[0].title, "Alfa");

        // A new change clears the redo stack
        bib.list_undo(&pl.id).unwrap();
        bib.list_relocate(&pl.id, 0, 2).unwrap();
        let (mov, _, can_r3) = bib.obtain_list(&pl.id).unwrap();
        assert!(!can_r3);
        assert_eq!(mov.items[2].id, "1");
    }

    #[test]
    fn imports_csv_with_bom_quotes_and_spotify() {
        let csv = "\u{feff}Track URI,Track Name,Artist Name(s),Album Name,Duration (ms)\r\n\
spotify:track:99,\"Hola, \"\"Mundo\"\"\",Ana;Luis,Disco 1,210000\r\n\
https://ej.test/stream,Radio Libre,Emisora,,0\r\n";
        let rows = parse_import_csv(csv).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].title, "Hola, \"Mundo\"");
        assert_eq!(rows[0].artist, "Ana, Luis");
        assert_eq!(rows[0].uri, "");
        assert_eq!(rows[0].dur_ms, 210_000);
        assert_eq!(rows[1].uri, "https://ej.test/stream");

        let err = parse_import_csv("colA,colB\n1,2\n").unwrap_err();
        assert_eq!(err.downcast_ref::<Failure>().map(|f| f.0), Some("format"));
    }

    #[test]
    fn imports_m_3_u_and_json() {
        let m3u = "#EXTM3U\n#EXTINF:185,Artista X - Canción Uno\n#NAKAR-SOURCE:local\nsub/one.mp3\n\
#EXTINF:-1,Radio Norte\nhttps://radio.test/live\n";
        let rows = parse_import_m_3_u(m3u, Path::new("/music"));
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].artist, "Artista X");
        assert_eq!(rows[0].title, "Canción Uno");
        assert_eq!(rows[0].dur_ms, 185_000);
        assert_eq!(rows[0].uri, "/music/sub/one.mp3");
        assert_eq!(rows[1].uri, "https://radio.test/live");

        let jf =
            parse_import_json(r#"{"tracks":[{"trackName":"Luz","artists":[{"name":"Sol"}]}]}"#)
                .unwrap();
        assert_eq!(jf.len(), 1);
        assert_eq!(jf[0].title, "Luz");
        assert_eq!(jf[0].artist, "Sol");
        assert!(parse_import_json("{broken").is_err());
    }
}

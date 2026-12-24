//! Local source: reuses `nakar-library` and provides a fast paginated index for 50,000+ tracks.

use super::{ResolvedStream, Source, path_to_file_uri};
use crate::model::{
    Card, CollectionDetail, SearchBlock, SourceState, Track, failure, fold, md5_hex,
};
use anyhow::Result;
use nakar_language::{t, tr};
use nakar_library::{ItemMusic, parse_file, read_fast_cache, scan_music};
use std::collections::HashMap;
use std::env;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, RwLock};

#[derive(Clone)]
struct TrackIndex {
    track: Track,
    /// Folded fields in a single block: `title\0artista\0album\0genero` to minimize allocations.
    folded: Box<str>,
    title_end: u16,
    artist_end: u16,
    end_album: u16,
    mtime: i64,
}

impl TrackIndex {
    fn title_f(&self) -> &str {
        &self.folded[..self.title_end as usize]
    }
    fn artist_f(&self) -> &str {
        &self.folded[self.title_end as usize + 1..self.artist_end as usize]
    }
    fn album_f(&self) -> &str {
        &self.folded[self.artist_end as usize + 1..self.end_album as usize]
    }
    fn genre_f(&self) -> &str {
        &self.folded[self.end_album as usize + 1..]
    }
}

#[derive(Default)]
struct CatalogLocal {
    tracks: Vec<TrackIndex>,
    by_path: HashMap<String, usize>,
    albums: Vec<(Card, Vec<usize>)>,
    artists: Vec<(Card, Vec<usize>, Vec<usize>)>, // (card, tracks, albums_indexes)
    ready: bool,
}

pub struct SourceLocal {
    extras: Vec<PathBuf>,
    cat: RwLock<CatalogLocal>,
}

impl SourceLocal {
    pub fn new() -> Arc<Self> {
        let mut extras = Vec::new();
        if let Ok(v) = env::var("NAKAR_MUSIC_EXTRA_DIRS") {
            for part in v.split(':').filter(|s| !s.is_empty()) {
                extras.push(PathBuf::from(part));
            }
        }
        let f = Arc::new(Self {
            extras,
            cat: RwLock::new(CatalogLocal::default()),
        });
        // Instant load from the shared `nakar library` cache if it exists.
        if let Some(items) = read_fast_cache(&f.extras) {
            f.load_items(items);
        }
        f
    }

    pub fn rescan(&self) -> usize {
        let items = scan_music(&self.extras);
        let n = items.len();
        self.load_items(items);
        n
    }

    pub fn load_items(&self, items: Vec<ItemMusic>) {
        let mut tracks = Vec::with_capacity(items.len());
        let mut by_path = HashMap::with_capacity(items.len());

        let mut map_album: HashMap<String, (Card, Vec<usize>)> = HashMap::new();
        let mut artist_map: HashMap<String, (Card, Vec<usize>, Vec<String>)> = HashMap::new();

        for it in items {
            let idx = tracks.len();
            let p = item_to_track(&it);
            let tf = fold(&p.title);
            let af = fold(&p.artist);
            let alf = fold(&p.album);
            let gf = fold(&p.genre);
            let title_end = tf.len().min(u16::MAX as usize) as u16;
            let mut blob = String::with_capacity(tf.len() + af.len() + alf.len() + gf.len() + 3);
            blob.push_str(&tf[..title_end as usize]);
            blob.push('\0');
            let ini_art = blob.len();
            let art_take = af.len().min((u16::MAX as usize).saturating_sub(ini_art));
            blob.push_str(&af[..art_take]);
            let artist_end = blob.len() as u16;
            blob.push('\0');
            let ini_alb = blob.len();
            let alb_take = alf.len().min((u16::MAX as usize).saturating_sub(ini_alb));
            blob.push_str(&alf[..alb_take]);
            let end_album = blob.len() as u16;
            blob.push('\0');
            blob.push_str(&gf);

            by_path.insert(p.uri.clone(), idx);

            if !p.album.is_empty() {
                let alb_id = p.album_id.clone();
                let entry = map_album.entry(alb_id.clone()).or_insert_with(|| {
                    (
                        Card {
                            id: alb_id,
                            kind: "album".to_string(),
                            source: "local".to_string(),
                            title: p.album.clone(),
                            subtitle: if !it.album_artist.is_empty() {
                                it.album_artist.clone()
                            } else {
                                p.artist.clone()
                            },
                            cover: p.cover.clone(),
                            uri: it.dir.clone(),
                            count: 0,
                            owned: false,
                            followed: false,
                            extra: if p.year > 0 {
                                p.year.to_string()
                            } else {
                                String::new()
                            },
                        },
                        Vec::new(),
                    )
                });
                if entry.0.cover.is_empty() && !p.cover.is_empty() {
                    entry.0.cover = p.cover.clone();
                }
                entry.1.push(idx);
            }

            let nom_art = if !it.album_artist.is_empty() {
                it.album_artist.clone()
            } else {
                p.artist.clone()
            };
            if !nom_art.is_empty() {
                let art_id = p.artist_id.clone();
                let entry = artist_map.entry(art_id.clone()).or_insert_with(|| {
                    (
                        Card {
                            id: art_id,
                            kind: "artist".to_string(),
                            source: "local".to_string(),
                            title: nom_art.clone(),
                            subtitle: String::new(),
                            cover: p.cover.clone(),
                            uri: String::new(),
                            count: 0,
                            owned: false,
                            followed: false,
                            extra: String::new(),
                        },
                        Vec::new(),
                        Vec::new(),
                    )
                });
                if entry.0.cover.is_empty() && !p.cover.is_empty() {
                    entry.0.cover = p.cover.clone();
                }
                entry.1.push(idx);
                if !p.album_id.is_empty() && !entry.2.contains(&p.album_id) {
                    entry.2.push(p.album_id.clone());
                }
            }

            tracks.push(TrackIndex {
                track: p,
                folded: blob.into_boxed_str(),
                title_end,
                artist_end,
                end_album,
                mtime: it.mtime,
            });
        }

        let mut albums: Vec<(Card, Vec<usize>)> = map_album
            .into_values()
            .map(|(mut t, mut idxs)| {
                idxs.sort_by_key(|&i| (tracks[i].track.disc, tracks[i].track.track, i));
                t.count = idxs.len();
                (t, idxs)
            })
            .collect();
        albums.sort_by_key(|a| fold(&a.0.title));

        let album_idx_by_id: HashMap<String, usize> = albums
            .iter()
            .enumerate()
            .map(|(i, (t, _))| (t.id.clone(), i))
            .collect();

        let mut artists: Vec<(Card, Vec<usize>, Vec<usize>)> = artist_map
            .into_values()
            .map(|(mut t, idxs, alb_ids)| {
                t.count = idxs.len();
                let alb_idxs: Vec<usize> = alb_ids
                    .into_iter()
                    .filter_map(|id| album_idx_by_id.get(&id).copied())
                    .collect();
                t.subtitle = if alb_idxs.is_empty() {
                    if t.count == 1 {
                        tr!("{n} song", n = t.count)
                    } else {
                        tr!("{n} songs", n = t.count)
                    }
                } else {
                    format!(
                        "{} {} · {} {}",
                        alb_idxs.len(),
                        if alb_idxs.len() == 1 {
                            nakar_language::t("album")
                        } else {
                            nakar_language::t("albums")
                        },
                        t.count,
                        if t.count == 1 {
                            nakar_language::t("song")
                        } else {
                            nakar_language::t("songs")
                        }
                    )
                };
                (t, idxs, alb_idxs)
            })
            .collect();
        artists.sort_by_key(|a| fold(&a.0.title));

        let mut g = self.cat.write().unwrap();
        *g = CatalogLocal {
            tracks,
            by_path,
            albums,
            artists,
            ready: true,
        };
        drop(g);
        // Return temporary JSON parsing pages to the OS on large libraries.
        #[cfg(target_env = "gnu")]
        unsafe {
            libc::malloc_trim(0);
        }
    }

    pub fn total(&self) -> usize {
        self.cat.read().unwrap().tracks.len()
    }

    pub fn track_by_path(&self, path: &str) -> Option<Track> {
        let g = self.cat.read().unwrap();
        if let Some(&i) = g.by_path.get(path) {
            return Some(g.tracks[i].track.clone());
        }
        drop(g);
        parse_file(Path::new(path)).map(|it| item_to_track(&it))
    }

    /// Fuzzy match by title and artist in the local library (for importing playlists).
    pub fn search_match(&self, title: &str, artist: &str) -> Option<Track> {
        let tf = fold(title);
        let af = fold(artist);
        if tf.is_empty() {
            return None;
        }
        let g = self.cat.read().unwrap();
        let mut best: Option<(i32, usize)> = None;
        for (i, it) in g.tracks.iter().enumerate() {
            let mut pts = 0i32;
            let tf_it = it.title_f();
            let af_it = it.artist_f();
            if tf_it == tf {
                pts += 100;
            } else if tf_it.contains(&tf) || tf.contains(tf_it) {
                pts += 50;
            } else {
                continue;
            }
            if !af.is_empty() {
                if af_it == af {
                    pts += 80;
                } else if af_it.contains(&af) || af.contains(af_it) {
                    pts += 40;
                }
            }
            if best.is_none_or(|(b, _)| pts > b) {
                best = Some((pts, i));
            }
        }
        best.filter(|(pts, _)| *pts >= if af.is_empty() { 100 } else { 90 })
            .map(|(_, i)| g.tracks[i].track.clone())
    }

    /// Fast pagination and sorting of local tracks (designed for 50,000+ tracks).
    pub fn list_tracks(
        &self,
        q: &str,
        sort: &str,
        offset: usize,
        limit: usize,
    ) -> (Vec<Track>, usize) {
        let g = self.cat.read().unwrap();
        let qf = fold(q.trim());
        let terminos: Vec<&str> = qf.split_whitespace().collect();

        let mut idxs: Vec<usize> = if terminos.is_empty() {
            (0..g.tracks.len()).collect()
        } else {
            g.tracks
                .iter()
                .enumerate()
                .filter(|(_, p)| terminos.iter().all(|t| p.folded.contains(t)))
                .map(|(i, _)| i)
                .collect()
        };

        match sort {
            "title" => {
                idxs.sort_unstable_by(|&a, &b| g.tracks[a].title_f().cmp(g.tracks[b].title_f()))
            }
            "artist" => idxs.sort_unstable_by(|&a, &b| {
                g.tracks[a]
                    .artist_f()
                    .cmp(g.tracks[b].artist_f())
                    .then_with(|| g.tracks[a].album_f().cmp(g.tracks[b].album_f()))
                    .then_with(|| g.tracks[a].track.track.cmp(&g.tracks[b].track.track))
            }),
            "album" => idxs.sort_unstable_by(|&a, &b| {
                g.tracks[a]
                    .album_f()
                    .cmp(g.tracks[b].album_f())
                    .then_with(|| g.tracks[a].track.disc.cmp(&g.tracks[b].track.disc))
                    .then_with(|| g.tracks[a].track.track.cmp(&g.tracks[b].track.track))
            }),
            "recent" => idxs.sort_unstable_by(|&a, &b| g.tracks[b].mtime.cmp(&g.tracks[a].mtime)),
            "duration" => {
                idxs.sort_unstable_by(|&a, &b| g.tracks[b].track.dur.cmp(&g.tracks[a].track.dur))
            }
            _ => {}
        }

        let total = idxs.len();
        let lim = limit.clamp(1, 500);
        let items = idxs
            .into_iter()
            .skip(offset)
            .take(lim)
            .map(|i| g.tracks[i].track.clone())
            .collect();
        (items, total)
    }

    pub fn list_albums(&self, q: &str, offset: usize, limit: usize) -> (Vec<Card>, usize) {
        let g = self.cat.read().unwrap();
        let qf = fold(q.trim());
        let filtered: Vec<&Card> = g
            .albums
            .iter()
            .map(|(t, _)| t)
            .filter(|t| {
                qf.is_empty() || fold(&t.title).contains(&qf) || fold(&t.subtitle).contains(&qf)
            })
            .collect();
        let total = filtered.len();
        let lim = limit.clamp(1, 200);
        let items = filtered
            .into_iter()
            .skip(offset)
            .take(lim)
            .cloned()
            .collect();
        (items, total)
    }

    pub fn list_artists(&self, q: &str, offset: usize, limit: usize) -> (Vec<Card>, usize) {
        let g = self.cat.read().unwrap();
        let qf = fold(q.trim());
        let filtered: Vec<&Card> = g
            .artists
            .iter()
            .map(|(t, _, _)| t)
            .filter(|t| qf.is_empty() || fold(&t.title).contains(&qf))
            .collect();
        let total = filtered.len();
        let lim = limit.clamp(1, 200);
        let items = filtered
            .into_iter()
            .skip(offset)
            .take(lim)
            .cloned()
            .collect();
        (items, total)
    }

    /// Scans local files or folders dragged into the window.
    pub fn tracks_from_paths(&self, paths: &[String]) -> Vec<Track> {
        let mut out = Vec::new();
        for r in paths {
            let clean = r.strip_prefix("file://").map_or_else(
                || r.to_string(),
                |rest| {
                    percent_encoding::percent_decode_str(
                        rest.strip_prefix("localhost").unwrap_or(rest),
                    )
                    .decode_utf8_lossy()
                    .into_owned()
                },
            );
            let p = Path::new(&clean);
            if p.is_file() {
                let ext = p
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(str::to_ascii_lowercase)
                    .unwrap_or_default();
                if matches!(ext.as_str(), "m3u" | "m3u8") {
                    if let Ok(txt) = std::fs::read_to_string(p) {
                        let base = p.parent().unwrap_or_else(|| Path::new("."));
                        for line in txt.lines() {
                            let l = line.trim();
                            if l.is_empty() || l.starts_with('#') {
                                continue;
                            }
                            if l.starts_with("http://") || l.starts_with("https://") {
                                out.push(Track {
                                    id: format!("radio:{}", md5_hex(l.as_bytes())),
                                    source: "radio".to_string(),
                                    kind: "radio".to_string(),
                                    title: l.to_string(),
                                    uri: l.to_string(),
                                    live: true,
                                    ..Default::default()
                                });
                            } else {
                                let cand = Path::new(l);
                                let abs = if cand.is_absolute() {
                                    cand.to_path_buf()
                                } else {
                                    base.join(cand)
                                };
                                if let Some(s) = abs.to_str()
                                    && let Some(track) = self.track_by_path(s)
                                {
                                    out.push(track);
                                }
                            }
                        }
                    }
                } else if let Some(track) = self.track_by_path(&clean) {
                    out.push(track);
                }
            } else if p.is_dir() {
                let mut sub = Vec::new();
                collect_dir_audio(p, 4, &mut sub);
                sub.sort();
                for f in sub {
                    if let Some(s) = f.to_str()
                        && let Some(track) = self.track_by_path(s)
                    {
                        out.push(track);
                    }
                }
            }
        }
        out
    }
}

fn collect_dir_audio(dir: &Path, prof: u8, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        let p = e.path();
        if e.file_type().is_ok_and(|t| t.is_dir()) {
            if prof > 0 {
                collect_dir_audio(&p, prof - 1, out);
            }
        } else if p.is_file() {
            out.push(p);
        }
    }
}

pub fn item_to_track(it: &ItemMusic) -> Track {
    let art_base = if !it.album_artist.is_empty() {
        &it.album_artist
    } else {
        &it.artist
    };
    let album_id = if it.album.is_empty() {
        String::new()
    } else {
        format!(
            "local:album:{}",
            md5_hex(format!("{}\0{}", fold(art_base), fold(&it.album)).as_bytes())
        )
    };
    let artist_id = if art_base.is_empty() {
        String::new()
    } else {
        format!("local:artist:{}", md5_hex(fold(art_base).as_bytes()))
    };
    Track {
        id: format!("local:{}", md5_hex(it.path.as_bytes())),
        source: "local".to_string(),
        kind: "song".to_string(),
        title: if it.title.is_empty() {
            it.name.clone()
        } else {
            it.title.clone()
        },
        artist: it.artist.clone(),
        album: it.album.clone(),
        artist_id,
        album_id,
        dur: it.dur,
        cover: it.cover.clone(),
        uri: it.path.clone(),
        genre: it.genre.clone(),
        year: it.year,
        track: it.track,
        disc: it.disc,
        ..Default::default()
    }
}

impl Source for SourceLocal {
    fn id(&self) -> &'static str {
        "local"
    }

    fn name(&self) -> &'static str {
        t("Device music")
    }

    fn state(&self) -> SourceState {
        let g = self.cat.read().unwrap();
        SourceState {
            id: self.id().to_string(),
            name: self.name().to_string(),
            ok: true,
            detail: if g.ready {
                tr!("{n} songs on device", n = g.tracks.len())
            } else {
                t("Scanning music folder…").to_string()
            },
            code: None,
        }
    }

    fn search(
        &self,
        query: &str,
        limit: usize,
        _cancel: Option<&AtomicBool>,
    ) -> Result<SearchBlock> {
        let (songs, _) = self.list_tracks(query, "default", 0, limit.min(40));
        let (albums, _) = self.list_albums(query, 0, limit.min(16));
        let (artists, _) = self.list_artists(query, 0, limit.min(16));
        Ok(SearchBlock {
            source: "local".to_string(),
            songs,
            albums,
            artists,
            ..Default::default()
        })
    }

    fn resolve_stream(
        &self,
        track: &Track,
        _force_refresh: bool,
        _cancel: Option<&AtomicBool>,
    ) -> Result<ResolvedStream> {
        let p = Path::new(&track.uri);
        if !p.is_file() {
            return Err(failure(
                "missing",
                tr!("File \"{title}\" not found", title = track.title),
            ));
        }
        Ok(ResolvedStream {
            uri: path_to_file_uri(&track.uri),
            headers: HashMap::new(),
            expires_at: None,
            dur_ms: (track.dur > 0).then_some(track.dur),
            live: false,
        })
    }

    fn open_files(
        &self,
        kind: &str,
        id: &str,
        _uri: &str,
        _cancel: Option<&AtomicBool>,
    ) -> Result<CollectionDetail> {
        let g = self.cat.read().unwrap();
        match kind {
            "album" => {
                let (tar, idxs) = g
                    .albums
                    .iter()
                    .find(|(t, _)| t.id == id)
                    .ok_or_else(|| failure("missing", t("Album not found on device")))?;
                let tracks: Vec<Track> = idxs.iter().map(|&i| g.tracks[i].track.clone()).collect();
                Ok(CollectionDetail {
                    id: tar.id.clone(),
                    kind: "album".to_string(),
                    source: "local".to_string(),
                    title: tar.title.clone(),
                    subtitle: tar.subtitle.clone(),
                    cover: tar.cover.clone(),
                    uri: tar.uri.clone(),
                    total: tracks.len(),
                    tracks,
                    ..Default::default()
                })
            }
            "artist" => {
                let (tar, idxs, alb_idxs) = g
                    .artists
                    .iter()
                    .find(|(t, _, _)| t.id == id)
                    .ok_or_else(|| failure("missing", t("Artist not found on device")))?;
                let tracks: Vec<Track> = idxs.iter().map(|&i| g.tracks[i].track.clone()).collect();
                let albums: Vec<Card> = alb_idxs.iter().map(|&i| g.albums[i].0.clone()).collect();
                Ok(CollectionDetail {
                    id: tar.id.clone(),
                    kind: "artist".to_string(),
                    source: "local".to_string(),
                    title: tar.title.clone(),
                    subtitle: tar.subtitle.clone(),
                    cover: tar.cover.clone(),
                    total: tracks.len(),
                    tracks,
                    albums,
                    ..Default::default()
                })
            }
            _ => Err(failure("input", t("Unsupported local collection type"))),
        }
    }

    fn related(
        &self,
        track: &Track,
        limit: usize,
        _cancel: Option<&AtomicBool>,
    ) -> Result<Vec<Track>> {
        let g = self.cat.read().unwrap();
        let art_f = fold(&track.artist);
        let gen_f = fold(&track.genre);
        let mut scored: Vec<(i32, &Track)> = g
            .tracks
            .iter()
            .filter(|it| it.track.id != track.id)
            .filter_map(|it| {
                let mut pts = 0i32;
                if !art_f.is_empty() && it.artist_f() == art_f {
                    pts += 40;
                }
                if !gen_f.is_empty() && !it.genre_f().is_empty() && it.genre_f() == gen_f {
                    pts += 30;
                }
                if !track.album.is_empty() && it.track.album == track.album {
                    pts += 15;
                }
                (pts > 0).then_some((pts, &it.track))
            })
            .collect();
        scored.sort_by_key(|a| std::cmp::Reverse(a.0));
        Ok(scored
            .into_iter()
            .take(limit)
            .map(|(_, p)| p.clone())
            .collect())
    }
}

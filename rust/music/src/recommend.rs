//! 100% local recommendations on the computer, sending nothing anywhere:
//! daily mixes, similar tracks, "you haven't heard this in a while", and radio from a song.

use crate::library::OwnLibrary;
use crate::model::{Card, CollectionDetail, Track, fold, now_ms};
use crate::sources::SourcesRegistry;
use nakar_language::{t, tr};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::AtomicBool;

const DAY_MS: i64 = 86_400_000;

/// Generates up to 4 "Daily Mixes" by grouping artist/genre affinity locally.
pub fn daily_mixes(bib: &OwnLibrary, sources: &SourcesRegistry) -> Vec<CollectionDetail> {
    let pool = build_pool_candidates(bib, sources);
    if pool.is_empty() {
        return Vec::new();
    }

    let likes: HashSet<String> = bib.all_favorites().into_iter().map(|p| p.id).collect();
    let accounts: HashMap<String, (u64, i64)> = bib
        .accounts_snapshot()
        .into_iter()
        .map(|c| (c.track.id, (c.plays, c.last_played)))
        .collect();

    // Score favorite genres and artists with a deterministic daily seed (changes each day).
    let day_seed = (now_ms() / DAY_MS) as u64;
    let mut by_genre: HashMap<String, Vec<(i64, Track)>> = HashMap::new();
    let mut by_artist: HashMap<String, (String, i64, Vec<Track>)> = HashMap::new();

    for p in &pool {
        if p.live || p.kind == "episode" {
            continue;
        }
        let (plays, _) = accounts.get(&p.id).copied().unwrap_or((0, 0));
        let weight = (plays as i64 * 12) + if likes.contains(&p.id) { 35 } else { 5 };
        if !p.genre.trim().is_empty() {
            let key = p.genre.split([',', ';', '/']).next().unwrap_or("").trim();
            if !key.is_empty() {
                by_genre
                    .entry(key.to_string())
                    .or_default()
                    .push((weight, p.clone()));
            }
        }
        if !p.artist.trim().is_empty() {
            let k = fold(&p.artist);
            let e = by_artist
                .entry(k)
                .or_insert_with(|| (p.artist.clone(), 0, Vec::new()));
            e.1 += weight;
            e.2.push(p.clone());
        }
    }

    let mut mixes = Vec::new();

    type GenreGroup = (String, i64, Vec<(i64, Track)>);
    // 1. Mixes by genre if there is enough variety
    let mut genres: Vec<GenreGroup> = by_genre
        .into_iter()
        .filter(|(_, v)| v.len() >= 3)
        .map(|(g, v)| {
            let total: i64 = v.iter().map(|(w, _)| *w).sum();
            (g, total, v)
        })
        .collect();
    genres.sort_by_key(|a| std::cmp::Reverse(a.1));

    for (idx, (genre, _, mut picks)) in genres.into_iter().take(3).enumerate() {
        picks.sort_by(|a, b| {
            let ha = hash_daily(&a.1.id, day_seed + idx as u64);
            let hb = hash_daily(&b.1.id, day_seed + idx as u64);
            (b.0 + (hb % 25) as i64).cmp(&(a.0 + (ha % 25) as i64))
        });
        let tracks: Vec<Track> = picks.into_iter().take(25).map(|(_, p)| p).collect();
        let cover = tracks
            .iter()
            .find(|t| !t.cover.is_empty())
            .map(|t| t.cover.clone())
            .unwrap_or_default();
        let artists_sub: Vec<String> = artists_summary(&tracks, 3);
        let num = mixes.len() + 1;
        mixes.push(CollectionDetail {
            id: format!("mix:day:{num}"),
            kind: "mix".to_string(),
            source: "local".to_string(),
            title: tr!("Daily mix {num} · {genre}", num = num, genre = genre),
            subtitle: artists_sub.join(", "),
            description: tr!(
                "Built on your device from your {genre} listening.",
                genre = genre
            ),
            cover,
            total: tracks.len(),
            tracks,
            ..Default::default()
        });
    }

    // 2. Fill in with artist-affinity mixes if needed
    let mut top_artists: Vec<(String, i64, Vec<Track>)> = by_artist.into_values().collect();
    top_artists.sort_by_key(|a| std::cmp::Reverse(a.1));
    if mixes.len() < 3 && !top_artists.is_empty() {
        let mut tracks: Vec<Track> = Vec::new();
        let mut seen = HashSet::new();
        for (_, _, list) in top_artists.iter().take(8) {
            for p in list.iter().take(4) {
                if seen.insert(p.id.clone()) {
                    tracks.push(p.clone());
                }
            }
        }
        tracks.sort_by_key(|p| hash_daily(&p.id, day_seed + 77));
        tracks.truncate(25);
        if !tracks.is_empty() {
            let num = mixes.len() + 1;
            let cover = tracks
                .iter()
                .find(|t| !t.cover.is_empty())
                .map(|t| t.cover.clone())
                .unwrap_or_default();
            mixes.push(CollectionDetail {
                id: format!("mix:day:{num}"),
                kind: "mix".to_string(),
                source: "local".to_string(),
                title: tr!("Daily mix {num}", num = num),
                subtitle: artists_summary(&tracks, 3).join(", "),
                description: t("Daily mix of your favorite artists and songs.").to_string(),
                cover,
                total: tracks.len(),
                tracks,
                ..Default::default()
            });
        }
    }

    // 3. Discovery mix ("Rediscover")
    let forgotten = long_since_you_heard(bib, sources, 25);
    if !forgotten.is_empty() {
        let cover = forgotten
            .iter()
            .find(|t| !t.cover.is_empty())
            .map(|t| t.cover.clone())
            .unwrap_or_default();
        mixes.push(CollectionDetail {
            id: "mix:forgotten".to_string(),
            kind: "mix".to_string(),
            source: "local".to_string(),
            title: t("Haven't played in a while").to_string(),
            subtitle: artists_summary(&forgotten, 3).join(", "),
            description: t("Songs you liked that haven't played in a while.").to_string(),
            cover,
            total: forgotten.len(),
            tracks: forgotten,
            ..Default::default()
        });
    }

    mixes
}

pub fn mix_cards(mixes: &[CollectionDetail]) -> Vec<Card> {
    mixes
        .iter()
        .map(|m| Card {
            id: m.id.clone(),
            kind: "mix".to_string(),
            source: "local".to_string(),
            title: m.title.clone(),
            subtitle: m.subtitle.clone(),
            cover: m.cover.clone(),
            uri: String::new(),
            count: m.total,
            owned: false,
            followed: false,
            extra: m.description.clone(),
        })
        .collect()
}

/// "You haven't heard this in a while": played or liked songs not heard recently.
pub fn long_since_you_heard(
    bib: &OwnLibrary,
    sources: &SourcesRegistry,
    limit: usize,
) -> Vec<Track> {
    let now = now_ms();
    let recent_ids: HashSet<String> = bib
        .recent_history(20)
        .into_iter()
        .map(|e| e.track.id)
        .collect();
    let mut candidates: Vec<(i64, Track)> = Vec::new();
    let mut seen = HashSet::new();

    for c in bib.accounts_snapshot() {
        if c.track.live || c.track.kind == "episode" {
            continue;
        }
        let antig = now.saturating_sub(c.last_played);
        // Prefer those not in the last 20 or unplayed for days
        if (!recent_ids.contains(&c.track.id) || antig > 7 * DAY_MS)
            && seen.insert(c.track.id.clone())
        {
            let score = (antig / 60_000) + (c.plays as i64 * 120);
            candidates.push((score, c.track));
        }
    }
    for p in bib.all_favorites() {
        if !p.live
            && p.kind != "episode"
            && !recent_ids.contains(&p.id)
            && seen.insert(p.id.clone())
        {
            candidates.push((500, p));
        }
    }
    // If still too few, pick local tracks that have not been played lately
    if candidates.len() < limit {
        let (locales, _) = sources.local.list_tracks("", "default", 0, 120);
        for p in locales {
            if !recent_ids.contains(&p.id) && seen.insert(p.id.clone()) {
                candidates.push((10, p));
            }
        }
    }

    candidates.sort_by_key(|a| std::cmp::Reverse(a.0));
    candidates.into_iter().take(limit).map(|(_, p)| p).collect()
}

/// Similar songs on the computer (artist, genre, co-occurrence in playlists and history).
pub fn similar_in_machine(
    seed: &Track,
    bib: &OwnLibrary,
    sources: &SourcesRegistry,
    limit: usize,
) -> Vec<Track> {
    let pool = build_pool_candidates(bib, sources);
    let art_f = fold(&seed.artist);
    let gen_f = fold(&seed.genre);
    let alb_f = fold(&seed.album);

    // Co-occurrence in the user's own playlists
    let mut co_lists: HashMap<String, i32> = HashMap::new();
    for t in bib.list_lists() {
        if let Some((pl, _, _)) = bib.obtain_list(&t.id)
            && pl.items.iter().any(|x| x.id == seed.id)
        {
            for x in &pl.items {
                if x.id != seed.id {
                    *co_lists.entry(x.id.clone()).or_default() += 45;
                }
            }
        }
    }

    // Co-occurrence in history (songs played right before or after)
    let hist = bib.recent_history(300);
    for w in hist.windows(2) {
        if w[0].track.id == seed.id && w[1].track.id != seed.id {
            *co_lists.entry(w[1].track.id.clone()).or_default() += 30;
        } else if w[1].track.id == seed.id && w[0].track.id != seed.id {
            *co_lists.entry(w[0].track.id.clone()).or_default() += 30;
        }
    }

    let mut scored: Vec<(i32, Track)> = Vec::new();
    for p in pool {
        if p.id == seed.id || p.live || p.kind == "episode" {
            continue;
        }
        let mut pts = *co_lists.get(&p.id).unwrap_or(&0);
        if !art_f.is_empty() && fold(&p.artist) == art_f {
            pts += 50;
        }
        if !gen_f.is_empty() && !p.genre.is_empty() {
            let pg = fold(&p.genre);
            if pg == gen_f || pg.contains(&gen_f) || gen_f.contains(&pg) {
                pts += 35;
            }
        }
        if !alb_f.is_empty() && fold(&p.album) == alb_f {
            pts += 15;
        }
        if seed.year > 0 && p.year > 0 && seed.year.abs_diff(p.year) <= 5 {
            pts += 10;
        }
        if pts > 0 {
            scored.push((pts, p));
        }
    }
    scored.sort_by_key(|a| std::cmp::Reverse(a.0));
    scored.into_iter().take(limit).map(|(_, p)| p).collect()
}

/// Radio from a song: mixes similar local tracks and related online tracks.
pub fn radio_from_song(
    seed: &Track,
    bib: &OwnLibrary,
    sources: &SourcesRegistry,
    limit: usize,
    cancel: Option<&AtomicBool>,
) -> Vec<Track> {
    let mut queue = vec![seed.clone()];
    let mut seen = HashSet::new();
    seen.insert(seed.id.clone());

    let locales = similar_in_machine(seed, bib, sources, limit);
    let mut remote = Vec::new();
    if let Some(f) = sources.obtain(&seed.source)
        && seed.source != "local"
        && let Ok(r) = f.related(seed, limit, cancel)
    {
        remote = r;
    } else if locales.len() < 8
        && let Some(fl) = sources.obtain("line")
        && let Ok(r) = fl.related(seed, limit, cancel)
    {
        remote = r;
    }

    // Interleave local and online tracks for a varied radio
    let max_n = locales.len().max(remote.len());
    for i in 0..max_n {
        if let Some(p) = locales.get(i)
            && seen.insert(p.id.clone())
        {
            queue.push(p.clone());
        }
        if let Some(p) = remote.get(i)
            && seen.insert(p.id.clone())
        {
            queue.push(p.clone());
        }
        if queue.len() >= limit {
            break;
        }
    }
    queue
}

fn build_pool_candidates(bib: &OwnLibrary, sources: &SourcesRegistry) -> Vec<Track> {
    let mut map: HashMap<String, Track> = HashMap::new();
    for p in bib.all_favorites() {
        map.insert(p.id.clone(), p);
    }
    for c in bib.accounts_snapshot() {
        map.entry(c.track.id.clone()).or_insert(c.track);
    }
    for t in bib.list_lists() {
        if let Some((pl, _, _)) = bib.obtain_list(&t.id) {
            for p in pl.items {
                map.entry(p.id.clone()).or_insert(p);
            }
        }
    }
    // Limit local sample so the calculation takes a few ms even with 50,000 songs.
    let (locales, _) = sources.local.list_tracks("", "recent", 0, 500);
    for p in locales {
        map.entry(p.id.clone()).or_insert(p);
    }
    map.into_values().collect()
}

fn artists_summary(tracks: &[Track], max: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for t in tracks {
        let a = t.artist.trim();
        if !a.is_empty() && seen.insert(fold(a)) {
            out.push(a.to_string());
            if out.len() >= max {
                break;
            }
        }
    }
    out
}

fn hash_daily(id: &str, seed: u64) -> u64 {
    let mut h = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0x517c_c1b7_2722_0a95;
    for b in id.as_bytes() {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x1000_0000_01b3);
    }
    h
}

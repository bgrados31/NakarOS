//! RSS/Atom podcast source with chapters (Podlove, Podcasting 2.0, and description timestamps).

use super::{ResolvedStream, Source};
use crate::model::{
    Card, Chapter, CollectionDetail, PodcastSaved, SearchBlock, SourceState, Track, failure,
    md5_hex, now_ms,
};
use crate::network::NetworkManager;
use anyhow::Result;
use nakar_language::t;
use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
use serde_json::Value as V;
use std::collections::HashMap;
use std::env;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

const DEFAULT_SEARCH_URL: &str = "https://itunes.apple.com/search";
const PAUSE_PODCAST: Duration = Duration::from_millis(200);
const TTL_FEED: Duration = Duration::from_secs(600);
const TTL_SEARCH: Duration = Duration::from_secs(300);

pub struct SourcePodcast {
    net: Arc<NetworkManager>,
    search_url: String,
}

impl SourcePodcast {
    pub fn new(net: Arc<NetworkManager>) -> Arc<Self> {
        let search_url = env::var("NAKAR_MUSIC_PODCAST_SEARCH_URL")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| DEFAULT_SEARCH_URL.to_string());
        Arc::new(Self { net, search_url })
    }

    /// Downloads and parses a full RSS 2.0 or Atom feed.
    pub fn obtain_feed(
        &self,
        feed_url: &str,
        force: bool,
        cancel: Option<&AtomicBool>,
    ) -> Result<PodcastSaved> {
        let url = feed_url.trim();
        if !(url.starts_with("http://") || url.starts_with("https://")) {
            return Err(failure(
                "input",
                "The podcast URL must start with http:// or https://",
            ));
        }
        let ttl = if force { Duration::ZERO } else { TTL_FEED };
        let xml = self
            .net
            .get_text("podcast-rss", url, ttl, PAUSE_PODCAST, 15, cancel)?;
        parse_feed_xml(&xml, url)
    }

    /// Loads external JSON chapters (Podcasting 2.0 `<podcast:chapters>`) if the episode links them.
    pub fn load_chapters_json(
        &self,
        url: &str,
        cancel: Option<&AtomicBool>,
    ) -> Result<Vec<Chapter>> {
        if url.is_empty() {
            return Ok(Vec::new());
        }
        let txt = self.net.get_text(
            "podcast-chapters",
            url,
            Duration::from_secs(3600),
            PAUSE_PODCAST,
            10,
            cancel,
        )?;
        let v: V = serde_json::from_str(&txt)
            .map_err(|_| failure("format", t("Chapters file is not valid JSON")))?;
        Ok(parse_json_chapters(&v))
    }

    /// Searches public podcasts in the directory (or opens an RSS URL directly).
    pub fn search_directory(
        &self,
        q: &str,
        limit: usize,
        cancel: Option<&AtomicBool>,
    ) -> Result<Vec<Card>> {
        let q = q.trim();
        if q.is_empty() {
            return Ok(Vec::new());
        }
        if q.starts_with("http://") || q.starts_with("https://") {
            let pod = self.obtain_feed(q, false, cancel)?;
            return Ok(vec![podcast_to_card(&pod, false)]);
        }
        let lim = limit.clamp(1, 25);
        let sep = if self.search_url.contains('?') {
            '&'
        } else {
            '?'
        };
        let url = format!(
            "{}{sep}media=podcast&entity=podcast&limit={lim}&term={}",
            self.search_url,
            utf8_percent_encode(q, NON_ALPHANUMERIC)
        );
        let txt = self.net.get_text(
            "podcast-search",
            &url,
            TTL_SEARCH,
            PAUSE_PODCAST,
            12,
            cancel,
        )?;
        let v: V = serde_json::from_str(&txt)
            .map_err(|_| failure("format", t("Podcast directory returned invalid data")))?;
        let mut out = Vec::new();
        if let Some(arr) = v["results"].as_array() {
            for e in arr {
                let feed = e["feedUrl"].as_str().unwrap_or("").trim();
                let title = e["collectionName"]
                    .as_str()
                    .or_else(|| e["trackName"].as_str())
                    .unwrap_or("")
                    .trim();
                if feed.is_empty() || title.is_empty() {
                    continue;
                }
                let cover = e["artworkUrl600"]
                    .as_str()
                    .or_else(|| e["artworkUrl100"].as_str())
                    .unwrap_or("")
                    .to_string();
                out.push(Card {
                    id: format!("podcast:{}", md5_hex(feed.as_bytes())),
                    kind: "podcast".to_string(),
                    source: "podcast".to_string(),
                    title: title.to_string(),
                    subtitle: e["artistName"].as_str().unwrap_or("").to_string(),
                    cover,
                    uri: feed.to_string(),
                    count: e["trackCount"].as_u64().unwrap_or(0) as usize,
                    owned: false,
                    followed: false,
                    extra: e["primaryGenreName"].as_str().unwrap_or("").to_string(),
                });
            }
        }
        Ok(out)
    }
}

pub fn podcast_to_card(pod: &PodcastSaved, followed: bool) -> Card {
    Card {
        id: pod.id.clone(),
        kind: "podcast".to_string(),
        source: "podcast".to_string(),
        title: pod.title.clone(),
        subtitle: pod.author.clone(),
        cover: pod.cover.clone(),
        uri: pod.feed_url.clone(),
        count: pod.episodes.len(),
        owned: false,
        followed,
        extra: String::new(),
    }
}

pub fn parse_feed_xml(xml: &str, feed_url: &str) -> Result<PodcastSaved> {
    let doc = roxmltree::Document::parse(xml)
        .map_err(|_| failure("format", t("Podcast RSS feed has invalid XML")))?;
    let root = doc.root_element();
    let pod_id = format!("podcast:{}", md5_hex(feed_url.as_bytes()));

    if root.tag_name().name() == "feed" {
        return parse_atom(root, &pod_id, feed_url);
    }
    let channel = root
        .children()
        .find(|n| n.is_element() && n.tag_name().name() == "channel")
        .ok_or_else(|| failure("format", t("File is not a podcast RSS feed")))?;

    let title = text_child(channel, "title")
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| t("Untitled podcast").to_string());
    let author = text_child_ns(channel, "author")
        .or_else(|| text_child(channel, "managingEditor"))
        .unwrap_or_default();
    let description = clean_html(
        &text_child(channel, "description")
            .or_else(|| text_child_ns(channel, "summary"))
            .unwrap_or_default(),
    );
    let link = text_child(channel, "link").unwrap_or_default();
    let cover = node_image(channel).unwrap_or_default();

    let mut episodes = Vec::new();
    for item in channel
        .children()
        .filter(|n| n.is_element() && n.tag_name().name() == "item")
    {
        let audio_url = item
            .children()
            .find(|n| n.is_element() && n.tag_name().name() == "enclosure")
            .and_then(|n| n.attribute("url"))
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let Some(enclosure) = audio_url else {
            continue;
        };
        let ep_title = text_child(item, "title")
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "Episodio".to_string());
        let guid = text_child(item, "guid").unwrap_or_else(|| enclosure.to_string());
        let ep_id = format!(
            "podcast:ep:{}",
            md5_hex(format!("{pod_id}\0{guid}").as_bytes())
        );
        let dur_ms = text_child_ns(item, "duration")
            .and_then(|d| parse_itunes_duration(&d))
            .unwrap_or(0);
        let raw_desc = text_child_ns(item, "encoded")
            .or_else(|| text_child(item, "description"))
            .or_else(|| text_child_ns(item, "summary"))
            .unwrap_or_default();
        let desc = clean_html(&raw_desc);
        let pub_date = text_child(item, "pubDate")
            .and_then(|d| parse_rss_date(&d))
            .unwrap_or(0);
        let ep_cover = node_image(item).unwrap_or_else(|| cover.clone());

        let mut chapters = parse_podlove_chapters(item);
        if chapters.is_empty() {
            chapters = parse_description_chapters(&desc);
        }
        let chapters_url = item
            .children()
            .find(|n| {
                n.is_element() && n.tag_name().name() == "chapters" && n.attribute("url").is_some()
            })
            .and_then(|n| n.attribute("url"))
            .unwrap_or("")
            .to_string();

        episodes.push(Track {
            id: ep_id,
            source: "podcast".to_string(),
            kind: "episode".to_string(),
            title: ep_title,
            artist: if author.is_empty() {
                title.clone()
            } else {
                author.clone()
            },
            album: title.clone(),
            podcast_id: pod_id.clone(),
            dur: dur_ms,
            cover: ep_cover,
            uri: enclosure.to_string(),
            description: desc,
            pub_date,
            chapters,
            chapters_url,
            ..Default::default()
        });
    }

    Ok(PodcastSaved {
        id: pod_id,
        title,
        author,
        description,
        cover,
        feed_url: feed_url.to_string(),
        link,
        updated_at: episodes.first().map_or(0, |e| e.pub_date),
        last_checked: now_ms(),
        episodes,
    })
}

fn parse_atom(root: roxmltree::Node<'_, '_>, pod_id: &str, feed_url: &str) -> Result<PodcastSaved> {
    let title = text_child(root, "title").unwrap_or_else(|| "Podcast".to_string());
    let author = root
        .children()
        .find(|n| n.is_element() && n.tag_name().name() == "author")
        .and_then(|a| text_child(a, "name"))
        .unwrap_or_default();
    let description = clean_html(&text_child(root, "subtitle").unwrap_or_default());
    let cover = text_child(root, "logo")
        .or_else(|| text_child(root, "icon"))
        .or_else(|| node_image(root))
        .unwrap_or_default();

    let mut episodes = Vec::new();
    for entry in root
        .children()
        .filter(|n| n.is_element() && n.tag_name().name() == "entry")
    {
        let enc = entry
            .children()
            .find(|n| {
                n.is_element()
                    && n.tag_name().name() == "link"
                    && n.attribute("rel") == Some("enclosure")
            })
            .and_then(|n| n.attribute("href"));
        let Some(enclosure) = enc else { continue };
        let ep_title = text_child(entry, "title").unwrap_or_else(|| "Episodio".to_string());
        let guid = text_child(entry, "id").unwrap_or_else(|| enclosure.to_string());
        let ep_id = format!(
            "podcast:ep:{}",
            md5_hex(format!("{pod_id}\0{guid}").as_bytes())
        );
        let desc = clean_html(
            &text_child(entry, "content")
                .or_else(|| text_child(entry, "summary"))
                .unwrap_or_default(),
        );
        let chapters = parse_description_chapters(&desc);
        let pub_date = text_child(entry, "published")
            .or_else(|| text_child(entry, "updated"))
            .and_then(|s| parse_iso_8601(&s))
            .unwrap_or(0);
        episodes.push(Track {
            id: ep_id,
            source: "podcast".to_string(),
            kind: "episode".to_string(),
            title: ep_title,
            artist: if author.is_empty() {
                title.clone()
            } else {
                author.clone()
            },
            album: title.clone(),
            podcast_id: pod_id.to_string(),
            dur: 0,
            cover: cover.clone(),
            uri: enclosure.to_string(),
            description: desc,
            pub_date,
            chapters,
            ..Default::default()
        });
    }

    Ok(PodcastSaved {
        id: pod_id.to_string(),
        title,
        author,
        description,
        cover,
        feed_url: feed_url.to_string(),
        link: String::new(),
        updated_at: episodes.first().map_or(0, |e| e.pub_date),
        last_checked: now_ms(),
        episodes,
    })
}

fn text_child(node: roxmltree::Node<'_, '_>, name: &str) -> Option<String> {
    node.children()
        .find(|n| n.is_element() && n.tag_name().name() == name)
        .and_then(|n| n.text())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn text_child_ns(node: roxmltree::Node<'_, '_>, local: &str) -> Option<String> {
    node.children()
        .find(|n| n.is_element() && n.tag_name().name() == local)
        .and_then(|n| n.text())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn node_image(node: roxmltree::Node<'_, '_>) -> Option<String> {
    for c in node.children().filter(|n| n.is_element()) {
        if c.tag_name().name() == "image" {
            if let Some(href) = c.attribute("href").filter(|s| !s.trim().is_empty()) {
                return Some(href.trim().to_string());
            }
            if let Some(u) = text_child(c, "url") {
                return Some(u);
            }
        }
    }
    None
}

fn parse_podlove_chapters(item: roxmltree::Node<'_, '_>) -> Vec<Chapter> {
    let mut out = Vec::new();
    let Some(chaps) = item
        .children()
        .find(|n| n.is_element() && n.tag_name().name() == "chapters")
    else {
        return out;
    };
    for ch in chaps
        .children()
        .filter(|n| n.is_element() && n.tag_name().name() == "chapter")
    {
        let Some(start) = ch.attribute("start").and_then(parse_time_ms) else {
            continue;
        };
        let title = ch
            .attribute("title")
            .unwrap_or_else(|| t("Chapter"))
            .trim()
            .to_string();
        let url = ch.attribute("href").unwrap_or("").trim().to_string();
        out.push(Chapter {
            title,
            start_ms: start,
            end_ms: None,
            url,
        });
    }
    out.sort_by_key(|c| c.start_ms);
    out
}

pub fn parse_json_chapters(v: &V) -> Vec<Chapter> {
    let mut out: Vec<Chapter> = v["chapters"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|c| {
                    let start_ms = (c["startTime"].as_f64()? * 1000.0).max(0.0) as u64;
                    let title = c["title"]
                        .as_str()
                        .unwrap_or_else(|| t("Chapter"))
                        .trim()
                        .to_string();
                    let url = c["url"].as_str().unwrap_or("").trim().to_string();
                    Some(Chapter {
                        title,
                        start_ms,
                        end_ms: None,
                        url,
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    out.sort_by_key(|c| c.start_ms);
    out
}

/// Extracts timestamps like `00:00 Intro`, `(12:34) Topic`, `1:05:10 - Outro` from the description.
pub fn parse_description_chapters(desc: &str) -> Vec<Chapter> {
    let mut out = Vec::new();
    for line in desc.lines() {
        let l = line.trim();
        if l.is_empty() {
            continue;
        }
        let sin_par = l
            .strip_prefix('(')
            .or_else(|| l.strip_prefix('['))
            .unwrap_or(l);
        let mut end = 0;
        for (i, ch) in sin_par.char_indices() {
            if ch.is_ascii_digit() || ch == ':' || ch == '.' {
                end = i + ch.len_utf8();
            } else {
                break;
            }
        }
        if end < 4 {
            continue;
        }
        let ts_str = &sin_par[..end];
        if !ts_str.contains(':') {
            continue;
        }
        let Some(ms) = parse_time_ms(ts_str) else {
            continue;
        };
        let rest = sin_par[end..]
            .trim_start_matches([')', ']', ' ', '-', '–', '—', '|', ':'])
            .trim();
        if !rest.is_empty() && rest.len() <= 160 {
            out.push(Chapter {
                title: rest.to_string(),
                start_ms: ms,
                end_ms: None,
                url: String::new(),
            });
        }
    }
    if out.len() < 2 {
        return Vec::new();
    }
    out.sort_by_key(|c| c.start_ms);
    out
}

fn parse_itunes_duration(s: &str) -> Option<u64> {
    let t = s.trim();
    if t.bytes().all(|b| b.is_ascii_digit()) {
        return t.parse::<u64>().ok().map(|sec| sec * 1000);
    }
    parse_time_ms(t)
}

pub fn parse_time_ms(s: &str) -> Option<u64> {
    let parts: Vec<&str> = s.trim().split(':').collect();
    let (h, m, seg_s) = match parts.as_slice() {
        [m, s] => (0u64, m.parse::<u64>().ok()?, *s),
        [h, m, s] => (h.parse::<u64>().ok()?, m.parse::<u64>().ok()?, *s),
        _ => return None,
    };
    let (sec, frac_ms) = if let Some((a, b)) = seg_s.split_once('.') {
        let frac = match b.len() {
            0 => 0,
            1 => b.parse::<u64>().ok()? * 100,
            2 => b.parse::<u64>().ok()? * 10,
            _ => b[..3].parse::<u64>().ok()?,
        };
        (a.parse::<u64>().ok()?, frac)
    } else {
        (seg_s.parse::<u64>().ok()?, 0)
    };
    Some(((h * 3600) + (m * 60) + sec) * 1000 + frac_ms)
}

fn clean_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut en_tag = false;
    for ch in s.chars() {
        match ch {
            '<' => {
                en_tag = true;
                out.push(' ');
            }
            '>' => en_tag = false,
            _ if !en_tag => out.push(ch),
            _ => {}
        }
    }
    out.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&nbsp;", " ")
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

/// Parses common RSS RFC 2822 dates (`Tue, 22 Dec 2026 10:00:00 +0000`) to epoch ms.
fn parse_rss_date(s: &str) -> Option<i64> {
    if let Ok(dt) = glib::DateTime::from_iso8601(s, None) {
        return Some(dt.to_unix() * 1000);
    }
    // RFC 2822 simplificado: "[Day,] DD Mon YYYY HH:MM:SS ..."
    let without_day = s.split_once(',').map_or(s, |(_, r)| r).trim();
    let toks: Vec<&str> = without_day.split_whitespace().collect();
    if toks.len() < 4 {
        return None;
    }
    let day: i32 = toks[0].parse().ok()?;
    let mon: i32 = match toks[1].to_ascii_lowercase().as_str() {
        "jan" => 1,
        "feb" => 2,
        "mar" => 3,
        "apr" => 4,
        "may" => 5,
        "jun" => 6,
        "jul" => 7,
        "aug" => 8,
        "sep" => 9,
        "oct" => 10,
        "nov" => 11,
        "dec" => 12,
        _ => return None,
    };
    let year: i32 = toks[2].parse().ok()?;
    let hms: Vec<i32> = toks[3].split(':').filter_map(|x| x.parse().ok()).collect();
    let (h, m, sec) = (
        *hms.first().unwrap_or(&0),
        *hms.get(1).unwrap_or(&0),
        *hms.get(2).unwrap_or(&0),
    );
    let iso = format!("{year:04}-{mon:02}-{day:02}T{h:02}:{m:02}:{sec:02}Z");
    glib::DateTime::from_iso8601(&iso, None)
        .ok()
        .map(|dt| dt.to_unix() * 1000)
}

fn parse_iso_8601(s: &str) -> Option<i64> {
    glib::DateTime::from_iso8601(s.trim(), None)
        .ok()
        .map(|dt| dt.to_unix() * 1000)
}

impl Source for SourcePodcast {
    fn id(&self) -> &'static str {
        "podcast"
    }

    fn name(&self) -> &'static str {
        t("Podcasts (RSS)")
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
            detail: t("RSS feeds available").to_string(),
            code: None,
        }
    }

    fn search(
        &self,
        query: &str,
        limit: usize,
        cancel: Option<&AtomicBool>,
    ) -> Result<SearchBlock> {
        let podcasts = self.search_directory(query, limit.min(12), cancel)?;
        Ok(SearchBlock {
            source: "podcast".to_string(),
            podcasts,
            ..Default::default()
        })
    }

    fn resolve_stream(
        &self,
        track: &Track,
        _force_refresh: bool,
        _cancel: Option<&AtomicBool>,
    ) -> Result<ResolvedStream> {
        if track.uri.is_empty() {
            return Err(failure("input", t("Episode has no audio file")));
        }
        Ok(ResolvedStream {
            uri: track.uri.clone(),
            headers: HashMap::new(),
            expires_at: None,
            dur_ms: (track.dur > 0).then_some(track.dur),
            live: false,
        })
    }

    fn open_files(
        &self,
        _kind: &str,
        _id: &str,
        uri: &str,
        cancel: Option<&AtomicBool>,
    ) -> Result<CollectionDetail> {
        let pod = self.obtain_feed(uri, false, cancel)?;
        let total = pod.episodes.len();
        Ok(CollectionDetail {
            id: pod.id,
            kind: "podcast".to_string(),
            source: "podcast".to_string(),
            title: pod.title,
            subtitle: pod.author,
            description: pod.description,
            cover: pod.cover,
            uri: pod.feed_url,
            total,
            tracks: pod.episodes,
            ..Default::default()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Failure;
    use serde_json::json;

    #[test]
    fn rejects_broken_rss_or_without_channel() {
        let err =
            parse_feed_xml("<rss><channel><item>sin cerrar", "https://ej.test/rss").unwrap_err();
        assert_eq!(err.downcast_ref::<Failure>().map(|f| f.0), Some("format"));

        let err2 = parse_feed_xml("<html/>", "https://ej.test/rss").unwrap_err();
        assert_eq!(err2.downcast_ref::<Failure>().map(|f| f.0), Some("format"));

        let err3 = parse_feed_xml("", "https://ej.test/rss").unwrap_err();
        assert_eq!(err3.downcast_ref::<Failure>().map(|f| f.0), Some("format"));
    }

    #[test]
    fn parses_rss_with_podlove_and_description_and_skips_without_audio() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<rss version="2.0" xmlns:itunes="http://www.itunes.com/dtds/podcast-1.0.dtd" xmlns:psc="http://podlove.org/simple-chapters">
  <channel>
    <title>Radio Ciencia</title>
    <itunes:author>Equipo Ciencia</itunes:author>
    <description>&lt;p&gt;Programa &amp;amp; debate&lt;/p&gt;</description>
    <item>
      <title>Sin audio</title>
      <description>Solo texto</description>
    </item>
    <item>
      <title>Episodio 1</title>
      <guid>ep-1</guid>
      <enclosure url="https://ej.test/ep1.mp3" type="audio/mpeg" length="1234"/>
      <itunes:duration>1:02:03</itunes:duration>
      <pubDate>Tue, 22 Dec 2026 10:00:00 +0000</pubDate>
      <psc:chapters>
        <psc:chapter start="00:00:00" title="Inicio"/>
        <psc:chapter start="00:15:30.5" title="Entrevista" href="https://ej.test/e"/>
      </psc:chapters>
    </item>
    <item>
      <title>Episodio 2</title>
      <enclosure url="https://ej.test/ep2.mp3" type="audio/mpeg"/>
      <itunes:duration>95</itunes:duration>
      <description>00:00 Introduccion
(05:10) Tema central
12:00 - Cierre</description>
    </item>
  </channel>
</rss>"#;
        let pod = parse_feed_xml(xml, "https://ej.test/feed.xml").unwrap();
        assert_eq!(pod.title, "Radio Ciencia");
        assert_eq!(pod.author, "Equipo Ciencia");
        assert_eq!(pod.episodes.len(), 2);
        assert_eq!(pod.episodes[0].dur, (3600 + 120 + 3) * 1000);
        assert_eq!(pod.episodes[0].chapters.len(), 2);
        assert_eq!(
            pod.episodes[0].chapters[1].start_ms,
            (15 * 60 + 30) * 1000 + 500
        );
        assert_eq!(pod.episodes[1].dur, 95_000);
        assert_eq!(pod.episodes[1].chapters.len(), 3);
        assert_eq!(pod.episodes[1].chapters[1].title, "Tema central");
    }

    #[test]
    fn parses_atom_and_json_chapters() {
        let atom = r#"<?xml version="1.0" encoding="UTF-8"?>
<feed xmlns="http://www.w3.org/2005/Atom">
  <title>Bitácora</title>
  <author><name>Ana</name></author>
  <entry>
    <id>a1</id>
    <title>Capítulo 1</title>
    <published>2026-12-22T10:00:00Z</published>
    <link rel="enclosure" href="https://ej.test/a1.ogg"/>
  </entry>
</feed>"#;
        let pod = parse_feed_xml(atom, "https://ej.test/atom.xml").unwrap();
        assert_eq!(pod.title, "Bitácora");
        assert_eq!(pod.episodes.len(), 1);
        assert_eq!(pod.episodes[0].uri, "https://ej.test/a1.ogg");

        let chaps = parse_json_chapters(&json!({
            "chapters": [
                {"startTime": 120.0, "title": "Segundo"},
                {"startTime": 0.0, "title": "Primero"}
            ]
        }));
        assert_eq!(chaps.len(), 2);
        assert_eq!(chaps[0].title, "Primero");
        assert_eq!(chaps[1].start_ms, 120_000);
    }
}

//! Local Flathub/AppStream catalog: conditional download (ETag/Last-Modified), low-memory
//! streaming parse, fast two-part cache, and optional Flathub API query.
use crate::model::{
    AgeOars, AppDetailExtra, AppIndex, CATEGORIES, Capture, VersionNews, cache_dir,
    flatpak_user_dir, fold, now_secs, write_atomic,
};
use anyhow::{Context, Result};
use flate2::read::GzDecoder;
use nakar_language::{t, tr};
use roxmltree::{Document, Node};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::{HashMap, HashSet},
    env,
    fs::{self, File},
    io::{BufRead, BufReader, BufWriter, Read, Seek, SeekFrom, Write},
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
    process::Command,
};

const DEFAULT_APPSTREAM_URL: &str = "https://dl.flathub.org/repo/appstream/x86_64/appstream.xml.gz";
const DEFAULT_API_BASE: &str = "https://flathub.org/api/v2";
const CACHE_VER: u32 = 2;
const API_TTL_SECS: i64 = 6 * 3600;
const XML_NS: &str = "http://www.w3.org/XML/1998/namespace";

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MetaDownload {
    pub etag: String,
    pub last_modified: String,
    pub downloaded_at: i64,
    pub source: String,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct FileIndex {
    version: u32,
    fingerprint: String,
    generated_at: i64,
    apps: Vec<AppIndex>,
}

pub struct Catalog {
    pub apps: Vec<AppIndex>,
    pub by_id: HashMap<String, usize>,
    pub last_sync: i64,
    pub offline: bool,
    pub popular_ids: Vec<String>,
    pub recent_ids: Vec<String>,
    details_path: PathBuf,
}

impl Default for Catalog {
    fn default() -> Self {
        Self {
            apps: Vec::new(),
            by_id: HashMap::new(),
            last_sync: 0,
            offline: false,
            popular_ids: Vec::new(),
            recent_ids: Vec::new(),
            details_path: cache_dir().join("catalog-details.ndjson"),
        }
    }
}

pub fn offline_mode() -> bool {
    env::var("NAKAR_STORE_OFFLINE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

fn appstream_url() -> String {
    env::var("NAKAR_STORE_APPSTREAM_URL")
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| DEFAULT_APPSTREAM_URL.into())
}

pub fn api_base() -> String {
    env::var("NAKAR_STORE_API")
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| DEFAULT_API_BASE.into())
        .trim_end_matches('/')
        .to_string()
}

fn path_cache_xml() -> PathBuf {
    cache_dir().join("appstream.xml.gz")
}

fn path_meta() -> PathBuf {
    cache_dir().join("appstream.meta.json")
}

fn index_path() -> PathBuf {
    cache_dir().join("catalog-index.json")
}

fn details_path() -> PathBuf {
    cache_dir().join("catalog-details.ndjson")
}

fn read_meta() -> MetaDownload {
    fs::read_to_string(path_meta())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

/// Finds available AppStream sources on disk (test env, user flatpak, own cache, system).
pub fn locate_appstream() -> Vec<(PathBuf, Option<PathBuf>, String)> {
    let mut sources = Vec::new();
    if let Ok(p) = env::var("NAKAR_STORE_APPSTREAM")
        && !p.is_empty()
    {
        let pb = PathBuf::from(&p);
        if pb.is_file() {
            let icon_dir = pb.parent().map(|d| d.join("icons")).filter(|d| d.is_dir());
            sources.push((pb, icon_dir, "flathub".into()));
            return sources;
        }
    }

    // Local flatpak remotes (user first, for all added remotes)
    let user_appstream = flatpak_user_dir().join("appstream");
    if let Ok(rd) = fs::read_dir(&user_appstream) {
        for e in rd.flatten() {
            let remote = e.file_name().to_string_lossy().into_owned();
            let active = e.path().join("x86_64/active");
            let xml = if active.join("appstream.xml.gz").is_file() {
                Some(active.join("appstream.xml.gz"))
            } else if active.join("appstream.xml").is_file() {
                Some(active.join("appstream.xml"))
            } else {
                None
            };
            if let Some(x) = xml {
                let icons = active.join("icons");
                sources.push((x, icons.is_dir().then_some(icons), remote));
            }
        }
    }

    // Cache downloaded directly by the Store
    let own = path_cache_xml();
    if own.is_file() && !sources.iter().any(|(_, _, r)| r == "flathub") {
        sources.push((own, None, "flathub".into()));
    }

    // System AppStream (if not disabled in tests)
    if env::var("NAKAR_STORE_WITHOUT_SYSTEM").ok().as_deref() != Some("1") {
        let sys = PathBuf::from("/var/lib/flatpak/appstream/flathub/x86_64/active");
        if !sources.iter().any(|(_, _, r)| r == "flathub") {
            for name in ["appstream.xml.gz", "appstream.xml"] {
                let p = sys.join(name);
                if p.is_file() {
                    let icons = sys.join("icons");
                    sources.push((p, icons.is_dir().then_some(icons), "flathub".into()));
                    break;
                }
            }
        }
    }
    sources
}

/// Active user language (`es`, `en`, …) from standard environment variables.
pub fn user_locale() -> String {
    for k in ["LC_ALL", "LC_MESSAGES", "LANG", "LANGUAGE"] {
        if let Ok(v) = env::var(k) {
            let first = v.split(':').next().unwrap_or("").trim();
            if first.is_empty() || first == "C" || first == "POSIX" || first.starts_with("C.") {
                continue;
            }
            let code = first.split(['.', '@']).next().unwrap_or(first);
            if let Some((lang, _)) = code.split_once(['_', '-']) {
                return lang.to_ascii_lowercase();
            }
            return code.to_ascii_lowercase();
        }
    }
    "en".into()
}

fn sources_fingerprint(sources: &[(PathBuf, Option<PathBuf>, String)]) -> String {
    let mut s = format!("v{CACHE_VER}:{}:", user_locale());
    for (p, _, r) in sources {
        if let Ok(m) = fs::metadata(p) {
            s.push_str(&format!("{}|{}|{}|{};", r, p.display(), m.len(), m.mtime()));
        }
    }
    format!("{:x}", md5::compute(s.as_bytes()))
}

/// Downloads the compressed AppStream only if it changed (ETag / If-Modified-Since), with a generic User-Agent.
pub fn download_appstream(force: bool) -> Result<(bool, bool)> {
    if offline_mode() {
        return Ok((false, true));
    }
    let meta = read_meta();
    let dest = path_cache_xml();
    if let Some(p) = dest.parent() {
        fs::create_dir_all(p)?;
    }
    let tmp = dest.with_extension(format!("dl.{}", std::process::id()));
    let hdr = dest.with_extension(format!("hdr.{}", std::process::id()));

    let mut cmd = Command::new("curl");
    cmd.args([
        "-sSL",
        "--max-time",
        "45",
        "--connect-timeout",
        "10",
        "-A",
        "nakar",
        "-D",
    ])
    .arg(&hdr)
    .args(["-o"])
    .arg(&tmp)
    .args(["-w", "%{http_code}"]);

    if !force && dest.is_file() {
        if !meta.etag.is_empty() {
            cmd.args(["-H", &format!("If-None-Match: {}", meta.etag)]);
        }
        if !meta.last_modified.is_empty() {
            cmd.args(["-H", &format!("If-Modified-Since: {}", meta.last_modified)]);
        }
    }
    cmd.arg(appstream_url());

    let out = match cmd.output() {
        Ok(o) => o,
        Err(_) => {
            let _ = fs::remove_file(&tmp);
            let _ = fs::remove_file(&hdr);
            return Ok((false, true));
        }
    };
    let code_str = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let code: u16 = code_str.parse().unwrap_or(0);
    let headers_txt = fs::read_to_string(&hdr).unwrap_or_default();
    let _ = fs::remove_file(&hdr);

    if !out.status.success() || code == 0 || code >= 500 {
        let _ = fs::remove_file(&tmp);
        return Ok((false, true));
    }
    if code == 304 {
        let _ = fs::remove_file(&tmp);
        let mut nm = meta;
        nm.downloaded_at = now_secs();
        if let Ok(b) = serde_json::to_vec_pretty(&nm) {
            let _ = write_atomic(&path_meta(), &b);
        }
        return Ok((false, false));
    }
    if code != 200 {
        let _ = fs::remove_file(&tmp);
        return Ok((false, true));
    }

    fs::rename(&tmp, &dest)?;
    let mut etag = String::new();
    let mut lm = String::new();
    for line in headers_txt.lines() {
        if let Some((k, v)) = line.split_once(':') {
            let kl = k.trim().to_ascii_lowercase();
            if kl == "etag" {
                etag = v.trim().to_string();
            } else if kl == "last-modified" {
                lm = v.trim().to_string();
            }
        }
    }
    let nm = MetaDownload {
        etag,
        last_modified: lm,
        downloaded_at: now_secs(),
        source: appstream_url(),
    };
    if let Ok(b) = serde_json::to_vec_pretty(&nm) {
        let _ = write_atomic(&path_meta(), &b);
    }
    Ok((true, false))
}

/// Strips raw or dangerous HTML tags from any text coming from the catalog.
pub fn safe_clean_text(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut inside = false;
    let mut prev_space = true;
    for ch in raw.chars() {
        match ch {
            '<' => inside = true,
            '>' => inside = false,
            _ if !inside => {
                if ch.is_whitespace() {
                    if !prev_space {
                        out.push(' ');
                        prev_space = true;
                    }
                } else {
                    out.push(ch);
                    prev_space = false;
                }
            }
            _ => {}
        }
    }
    out.trim().to_string()
}

fn node_text(node: Node<'_, '_>) -> String {
    let mut buf = String::new();
    for d in node.descendants() {
        if d.is_text()
            && let Some(t) = d.text()
        {
            buf.push_str(t);
        }
    }
    safe_clean_text(&buf)
}

fn lang_attr<'a>(node: Node<'a, '_>) -> Option<&'a str> {
    node.attribute((XML_NS, "lang"))
        .or_else(|| node.attribute("lang"))
}

/// Picks text in the user's language (`lang`, `lang-*`); otherwise the language-neutral version.
fn choose_language<'a>(comp: Node<'a, 'a>, tag: &str, lang: &str) -> Option<Node<'a, 'a>> {
    let mut default = None;
    let mut reg = None;
    let pref_script = format!("{lang}-");
    let pref_low = format!("{lang}_");
    for ch in comp
        .children()
        .filter(|n| n.is_element() && n.has_tag_name(tag))
    {
        match lang_attr(ch) {
            None => {
                if default.is_none() {
                    default = Some(ch);
                }
            }
            Some(l) if l == lang => return Some(ch),
            Some(l)
                if (l.starts_with(&pref_script) || l.starts_with(&pref_low)) && reg.is_none() =>
            {
                reg = Some(ch);
            }
            _ => {}
        }
    }
    if lang == "en" {
        default.or(reg)
    } else {
        reg.or(default)
    }
}

/// Apps nobody calls by their full name.
fn short_name(id: &str, name: String) -> String {
    match id {
        "org.gimp.GIMP" => "GIMP".into(),
        "org.videolan.VLC" => "VLC".into(),
        "com.visualstudio.code" => "Visual Studio Code".into(), // untranslated
        _ => name,
    }
}

fn choose_without_language<'a>(comp: Node<'a, 'a>, tag: &str) -> Option<Node<'a, 'a>> {
    comp.children()
        .find(|n| n.is_element() && n.has_tag_name(tag) && lang_attr(*n).is_none())
        .or_else(|| {
            comp.children()
                .find(|n| n.is_element() && n.has_tag_name(tag))
        })
}

fn extract_description(node: Node<'_, '_>) -> String {
    let mut blocks = Vec::new();
    for ch in node.children().filter(|n| n.is_element()) {
        if ch.has_tag_name("p") {
            let t = node_text(ch);
            if !t.is_empty() {
                blocks.push(t);
            }
        } else if ch.has_tag_name("ul") || ch.has_tag_name("ol") {
            let mut lines = Vec::new();
            for li in ch
                .children()
                .filter(|n| n.is_element() && n.has_tag_name("li"))
            {
                let t = node_text(li);
                if !t.is_empty() {
                    lines.push(format!("• {t}"));
                }
            }
            if !lines.is_empty() {
                blocks.push(lines.join("\n"));
            }
        }
    }
    if blocks.is_empty() {
        node_text(node)
    } else {
        blocks.join("\n\n")
    }
}

/// Computes the OARS 1.1 age rating without inventing one if `<content_rating>` is absent.
fn calculate_age_oars(comp: Node<'_, '_>) -> Option<AgeOars> {
    let cr = comp
        .children()
        .find(|n| n.is_element() && n.has_tag_name("content_rating"))?;
    let mut age = 0u8;
    let mut reasons: Vec<String> = Vec::new();

    for attr in cr
        .children()
        .filter(|n| n.is_element() && n.has_tag_name("content_attribute"))
    {
        let id = attr.attribute("id").unwrap_or("");
        let level = attr.text().unwrap_or("").trim();
        if level.is_empty() || level == "none" {
            continue;
        }
        let (e, desc) = match (id, level) {
            ("violence-cartoon", "mild") => (3, t("Mild cartoon violence")),
            ("violence-cartoon", "moderate") => (4, t("Cartoon violence")),
            ("violence-cartoon", "intense") => (6, t("Intense cartoon violence")),
            ("violence-fantasy", "mild") => (3, t("Mild fantasy violence")),
            ("violence-fantasy", "moderate") => (7, t("Fantasy violence")),
            ("violence-fantasy", "intense") => (8, t("Intense fantasy violence")),
            ("violence-realistic", "mild") => (4, t("Mild realistic violence")),
            ("violence-realistic", "moderate") => (9, t("Realistic violence")),
            ("violence-realistic", "intense") => (14, t("Intense realistic violence")),
            ("violence-bloodshed", "mild") => (9, t("Mild blood")),
            ("violence-bloodshed", "moderate") => (11, t("Blood")),
            ("violence-bloodshed", "intense") => (18, t("Graphic violence")),
            ("violence-sexual", _) => (18, t("Sexual violence")),
            ("drugs-alcohol", "mild") => (11, t("References to alcohol")),
            ("drugs-alcohol", "moderate") => (16, t("Alcohol use")),
            ("drugs-alcohol", "intense") => (18, t("Intense alcohol use")),
            ("drugs-narcotics", "mild") => (12, t("References to drugs")),
            ("drugs-narcotics", "moderate") => (14, t("Drug use")),
            ("drugs-narcotics", "intense") => (18, t("Intense drug use")),
            ("drugs-tobacco", "mild") => (10, t("References to tobacco")),
            ("drugs-tobacco", "moderate") => (13, t("Tobacco use")),
            ("drugs-tobacco", "intense") => (18, t("Intense tobacco use")),
            ("sex-nudity", "mild") => (12, t("Mild nudity")),
            ("sex-nudity", "moderate") => (14, t("Nudity")),
            ("sex-nudity", "intense") => (18, t("Explicit sexual content")),
            ("sex-themes", "mild") => (13, t("Mild mature themes")),
            ("sex-themes", "moderate") => (14, t("Mature themes")),
            ("sex-themes", "intense") => (18, t("Adult content")),
            ("language-profanity", "mild") => (8, t("Mild profanity")),
            ("language-profanity", "moderate") => (11, t("Profanity")),
            ("language-profanity", "intense") => (14, t("Strong language")),
            ("language-humor", "mild") => (3, t("Mild suggestive humor")),
            ("language-humor", "moderate") => (8, t("Mature humor")),
            ("language-humor", "intense") => (14, t("Crude humor")),
            ("language-discrimination", _) => (11, t("References to discrimination")),
            ("money-gambling", "mild") => (7, t("Simulated gambling")),
            ("money-gambling", "moderate") => (10, t("Gambling")),
            ("money-gambling", "intense") => (18, t("Real-money gambling")),
            ("money-purchasing", _) => (12, t("In-app purchases")),
            ("social-chat", "mild") => (4, t("Moderated chat")),
            ("social-chat", "moderate") => (10, t("Online chat")),
            ("social-chat", "intense") => (13, t("Unmoderated chat")),
            ("social-audio", _) => (15, t("Online voice chat")),
            ("social-contacts", _) => (12, t("Access to contacts")),
            ("social-info", _) => (13, t("Shares data online")),
            ("social-location", _) => (13, t("Shares location")),
            _ => (0, ""),
        };
        if e > age {
            age = e;
        }
        if !desc.is_empty() && !reasons.iter().any(|m| m == desc) {
            reasons.push(desc.into());
        }
    }

    let label = if age == 0 {
        t("Everyone").into()
    } else {
        format!("+{age}")
    };
    Some(AgeOars {
        age,
        label,
        reasons,
    })
}

pub fn is_free_license(lic: &str) -> bool {
    let l = lic.trim();
    if l.is_empty() {
        return false;
    }
    let low = l.to_ascii_lowercase();
    if low.contains("proprietary") || low.contains("non-free") || low.contains("unfree") {
        return false;
    }
    true
}

fn parse_component(
    xml: &str,
    icon_dir: Option<&Path>,
    remote: &str,
    lang: &str,
) -> Option<(AppIndex, AppDetailExtra)> {
    let doc = Document::parse(xml).ok()?;
    let comp = doc.root_element();
    if !comp.has_tag_name("component") {
        return None;
    }
    let ctype = comp.attribute("type").unwrap_or("");
    if !matches!(
        ctype,
        "desktop" | "desktop-application" | "console-application"
    ) {
        return None;
    }
    let mut id = comp
        .children()
        .find(|n| n.is_element() && n.has_tag_name("id"))
        .and_then(|n| n.text())
        .unwrap_or("")
        .trim()
        .to_string();
    if id.is_empty() {
        return None;
    }
    if let Some(stripped) = id.strip_suffix(".desktop") {
        id = stripped.to_string();
    }

    // The official name is usually a brand; keep the localized name in keywords.
    let name = choose_without_language(comp, "name")
        .map(node_text)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| id.clone());
    let name = short_name(&id, name);
    let name_loc = choose_language(comp, "name", lang)
        .map(node_text)
        .unwrap_or_default();
    let summary = choose_language(comp, "summary", lang)
        .map(node_text)
        .unwrap_or_default();
    let summary_in = choose_without_language(comp, "summary")
        .map(node_text)
        .unwrap_or_default();
    let description = choose_language(comp, "description", lang)
        .map(extract_description)
        .unwrap_or_default();

    let mut categories = Vec::new();
    if let Some(cats) = comp
        .children()
        .find(|n| n.is_element() && n.has_tag_name("categories"))
    {
        for c in cats
            .children()
            .filter(|n| n.is_element() && n.has_tag_name("category"))
        {
            if let Some(t) = c.text().map(str::trim)
                && !t.is_empty()
            {
                categories.push(t.to_string());
            }
        }
    }
    let category = CATEGORIES
        .iter()
        .find(|(k, _, _)| categories.iter().any(|c| c == k))
        .map_or("", |(k, _, _)| *k)
        .to_string();

    // Local icon (if flatpak icon folder exists) and remote 128 px icon
    let mut icon_local = String::new();
    if let Some(dir) = icon_dir {
        for sub in ["128x128", "64x64"] {
            let cand = dir.join(sub).join(format!("{id}.png"));
            if cand.is_file() {
                icon_local = cand.to_string_lossy().into_owned();
                break;
            }
        }
    }
    let mut remote_icon = String::new();
    let mut best_w = 0u32;
    for ic in comp
        .children()
        .filter(|n| n.is_element() && n.has_tag_name("icon"))
    {
        let kind = ic.attribute("type").unwrap_or("");
        let txt = ic.text().unwrap_or("").trim();
        if kind == "remote" && (txt.starts_with("https://") || txt.starts_with("http://")) {
            let w: u32 = ic
                .attribute("width")
                .and_then(|s| s.parse().ok())
                .unwrap_or(64);
            if remote_icon.is_empty() || (w >= best_w && w <= 256) {
                best_w = w;
                remote_icon = txt.to_string();
            }
        }
    }

    // Screenshots: pick thumbnail (~624-752 px) and large (<= 1600 px or source)
    let mut captures = Vec::new();
    if let Some(ss) = comp
        .children()
        .find(|n| n.is_element() && n.has_tag_name("screenshots"))
    {
        for s in ss
            .children()
            .filter(|n| n.is_element() && n.has_tag_name("screenshot"))
        {
            let mut thumbs: Vec<(u32, String)> = Vec::new();
            let mut source = String::new();
            for img in s
                .children()
                .filter(|n| n.is_element() && n.has_tag_name("image"))
            {
                let url = img.text().unwrap_or("").trim();
                // a hand-crafted catalog (in tests) can supply screenshots from disk
                let from_disk =
                    url.starts_with('/') && env::var_os("NAKAR_STORE_APPSTREAM").is_some();
                if !url.starts_with("https://") && !url.starts_with("http://") && !from_disk {
                    continue;
                }
                let kind = img.attribute("type").unwrap_or("");
                if kind == "source" {
                    source = url.to_string();
                } else {
                    let w: u32 = img
                        .attribute("width")
                        .and_then(|v| v.parse().ok())
                        .unwrap_or(0);
                    thumbs.push((w, url.to_string()));
                }
            }
            thumbs.sort_by_key(|(w, _)| *w);
            let thumb = thumbs
                .iter()
                .find(|(w, _)| *w >= 500)
                .or_else(|| thumbs.last())
                .map(|(_, u)| u.clone())
                .unwrap_or_else(|| source.clone());
            let full = thumbs
                .iter()
                .rev()
                .find(|(w, _)| *w <= 1600 && *w >= 800)
                .map(|(_, u)| u.clone())
                .or_else(|| (!source.is_empty()).then_some(source))
                .unwrap_or_else(|| thumb.clone());
            let caption = choose_language(s, "caption", lang)
                .map(node_text)
                .unwrap_or_default();
            if !full.is_empty() {
                captures.push(Capture {
                    thumb,
                    full,
                    caption,
                });
            }
            if captures.len() >= 8 {
                break;
            }
        }
    }

    // Clean versions and release notes
    let mut versions = Vec::new();
    if let Some(rels) = comp
        .children()
        .find(|n| n.is_element() && n.has_tag_name("releases"))
    {
        for r in rels
            .children()
            .filter(|n| n.is_element() && n.has_tag_name("release"))
        {
            let ver = r.attribute("version").unwrap_or("").trim().to_string();
            let date: i64 = r
                .attribute("timestamp")
                .and_then(|s| s.parse().ok())
                .unwrap_or(0);
            let notes = choose_language(r, "description", lang)
                .map(extract_description)
                .unwrap_or_default();
            if !ver.is_empty() {
                versions.push(VersionNews {
                    version: ver,
                    date,
                    notes,
                });
            }
            if versions.len() >= 10 {
                break;
            }
        }
    }

    // Desarrollador
    let developer = comp
        .children()
        .find(|n| n.is_element() && n.has_tag_name("developer"))
        .and_then(|d| choose_language(d, "name", lang))
        .map(node_text)
        .filter(|s| !s.is_empty())
        .or_else(|| choose_language(comp, "developer_name", lang).map(node_text))
        .unwrap_or_default();

    let license = comp
        .children()
        .find(|n| n.is_element() && n.has_tag_name("project_license"))
        .map(node_text)
        .unwrap_or_default();

    let mut web = String::new();
    let mut bugs_url = String::new();
    let mut donate_url = String::new();
    for u in comp
        .children()
        .filter(|n| n.is_element() && n.has_tag_name("url"))
    {
        let href = u.text().unwrap_or("").trim();
        if !href.starts_with("https://") && !href.starts_with("http://") {
            continue;
        }
        match u.attribute("type").unwrap_or("") {
            "homepage" if web.is_empty() => web = href.to_string(),
            "bugtracker" if bugs_url.is_empty() => bugs_url = href.to_string(),
            "donation" if donate_url.is_empty() => donate_url = href.to_string(),
            _ => {}
        }
    }

    // Flathub verification (real XML data only)
    let mut verified = false;
    let mut verif_web = String::new();
    let mut verif_login = String::new();
    let mut verif_prov = String::new();
    if let Some(cust) = comp
        .children()
        .find(|n| n.is_element() && n.has_tag_name("custom"))
    {
        for v in cust
            .children()
            .filter(|n| n.is_element() && n.has_tag_name("value"))
        {
            let k = v.attribute("key").unwrap_or("");
            let t = v.text().unwrap_or("").trim();
            match k {
                "flathub::verification::verified" => verified = t == "true",
                "flathub::verification::website" => verif_web = t.to_string(),
                "flathub::verification::login_name" => verif_login = t.to_string(),
                "flathub::verification::login_provider" => verif_prov = t.to_string(),
                _ => {}
            }
        }
    }
    let verified_by = if !verified {
        String::new()
    } else if !verif_web.is_empty() {
        verif_web
    } else if !verif_login.is_empty() {
        if !verif_prov.is_empty() {
            format!("{verif_login} ({verif_prov})")
        } else {
            verif_login
        }
    } else {
        developer.clone()
    };

    // Bundle: branch and runtime
    let mut branch = "stable".to_string();
    let mut runtime = String::new();
    if let Some(b) = comp
        .children()
        .find(|n| n.is_element() && n.has_tag_name("bundle"))
    {
        if let Some(rt) = b.attribute("runtime") {
            runtime = rt.to_string();
        }
        if let Some(txt) = b.text()
            && let Some(last) = txt.trim().rsplit('/').next()
            && !last.is_empty()
        {
            branch = last.to_string();
        }
    }

    // Search keywords (active language + English + categories)
    let mut kws: Vec<String> = Vec::new();
    if !name_loc.is_empty() && name_loc != name {
        kws.push(fold(&name_loc));
    }
    if !summary_in.is_empty() && summary_in != summary {
        kws.push(fold(&summary_in));
    }
    let pref_script = format!("{lang}-");
    for kw_el in comp
        .children()
        .filter(|n| n.is_element() && n.has_tag_name("keywords"))
    {
        if lang_attr(kw_el).is_none()
            || lang_attr(kw_el).is_some_and(|l| l == lang || l.starts_with(&pref_script))
        {
            for k in kw_el
                .children()
                .filter(|n| n.is_element() && n.has_tag_name("keyword"))
            {
                let t = node_text(k);
                if !t.is_empty() {
                    kws.push(fold(&t));
                }
            }
        }
    }
    for c in &categories {
        kws.push(fold(c));
    }

    let cover_capture = captures
        .first()
        .map(|c| c.thumb.clone())
        .unwrap_or_default();
    let version = versions
        .first()
        .map(|v| v.version.clone())
        .unwrap_or_default();
    let version_date = versions.first().map_or(0, |v| v.date);
    let age = calculate_age_oars(comp);

    let index = AppIndex {
        p_name: fold(&name),
        p_summary: fold(&summary),
        p_kw: kws.join(" "),
        id: id.clone(),
        name,
        summary,
        origin: remote.to_string(),
        remote: remote.to_string(),
        category,
        categories,
        icon: remote_icon,
        icon_local,
        cover_capture,
        developer,
        free_license: is_free_license(&license),
        license,
        verified,
        verified_by,
        version,
        version_date,
        age,
        download: 0,
        installed_bytes: 0,
        popularity: 0,
        branch,
        runtime,
        not_free: false,
        insecure: false,
        insecure_notice: String::new(),
        detail_off: 0,
        detail_len: 0,
    };
    let detail = AppDetailExtra {
        id,
        description,
        captures,
        versions,
        web,
        bugs_url,
        donate_url,
    };
    Some((index, detail))
}

/// Streams an AppStream file (.xml or .xml.gz) in `<component>...</component>` blocks.
fn parse_appstream_file(
    path: &Path,
    icon_dir: Option<&Path>,
    remote: &str,
    apps: &mut Vec<AppIndex>,
    seen: &mut HashSet<String>,
    details_out: &mut BufWriter<File>,
    details_off: &mut u64,
) -> Result<()> {
    let lang = user_locale();
    let f = File::open(path).with_context(|| tr!("Could not open {p}", p = path.display()))?;
    let is_gz = path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("gz"));
    let reader: Box<dyn Read> = if is_gz {
        Box::new(GzDecoder::new(f))
    } else {
        Box::new(f)
    };
    let mut br = BufReader::with_capacity(64 * 1024, reader);
    let mut line = String::new();
    let mut buf = String::with_capacity(8192);
    let mut en_comp = false;

    loop {
        line.clear();
        let n = br.read_line(&mut line)?;
        if n == 0 {
            break;
        }
        let mut rest = line.as_str();
        while !rest.is_empty() {
            if !en_comp {
                if let Some(pos) = rest.find("<component") {
                    en_comp = true;
                    buf.clear();
                    rest = &rest[pos..];
                } else {
                    break;
                }
            }
            if let Some(end) = rest.find("</component>") {
                let done_at = end + "</component>".len();
                buf.push_str(&rest[..done_at]);
                en_comp = false;
                if let Some((mut idx, det)) = parse_component(&buf, icon_dir, remote, &lang)
                    && seen.insert(idx.id.clone())
                {
                    let mut raw = serde_json::to_vec(&det)?;
                    raw.push(b'\n');
                    idx.detail_off = *details_off;
                    idx.detail_len = raw.len() as u32;
                    details_out.write_all(&raw)?;
                    *details_off += raw.len() as u64;
                    apps.push(idx);
                }
                buf.clear();
                rest = &rest[done_at..];
            } else {
                buf.push_str(rest);
                break;
            }
        }
    }
    Ok(())
}

impl Catalog {
    /// Loads the catalog from the fast disk cache (< 30 ms); only rebuilds if AppStream changed.
    pub fn load() -> Self {
        let sources = locate_appstream();
        if sources.is_empty() {
            return Self::default();
        }
        let fingerprint = sources_fingerprint(&sources);
        let idx_path = index_path();
        let det_path = details_path();

        if det_path.is_file()
            && let Ok(bytes) = fs::read(&idx_path)
            && let Ok(arch) = serde_json::from_slice::<FileIndex>(&bytes)
            && arch.version == CACHE_VER
            && arch.fingerprint == fingerprint
        {
            return Self::from_apps(arch.apps, arch.generated_at, det_path);
        }

        // Rebuilds from the AppStream files
        Self::rebuild(&sources, &fingerprint).unwrap_or_default()
    }

    fn from_apps(apps: Vec<AppIndex>, last_sync: i64, details_path: PathBuf) -> Self {
        let mut by_id = HashMap::with_capacity(apps.len());
        for (i, a) in apps.iter().enumerate() {
            by_id.insert(a.id.clone(), i);
        }
        let mut cat = Self {
            apps,
            by_id,
            last_sync,
            offline: offline_mode(),
            popular_ids: Vec::new(),
            recent_ids: Vec::new(),
            details_path,
        };
        cat.load_cached_lists();
        cat
    }

    fn rebuild(sources: &[(PathBuf, Option<PathBuf>, String)], fingerprint: &str) -> Result<Self> {
        let dir = cache_dir();
        fs::create_dir_all(&dir)?;
        let det_path = details_path();
        let det_tmp = det_path.with_extension(format!("tmp.{}", std::process::id()));
        let mut det_w = BufWriter::with_capacity(64 * 1024, File::create(&det_tmp)?);
        let mut det_off = 0u64;
        let mut apps = Vec::with_capacity(4096);
        let mut seen = HashSet::with_capacity(4096);

        for (p, icon_dir, remote) in sources {
            let _ = parse_appstream_file(
                p,
                icon_dir.as_deref(),
                remote,
                &mut apps,
                &mut seen,
                &mut det_w,
                &mut det_off,
            );
        }
        det_w.flush()?;
        drop(det_w);
        fs::rename(&det_tmp, &det_path)?;

        let now = now_secs();
        let file = FileIndex {
            version: CACHE_VER,
            fingerprint: fingerprint.to_string(),
            generated_at: now,
            apps: apps.clone(),
        };
        if let Ok(bytes) = serde_json::to_vec(&file) {
            let _ = write_atomic(&index_path(), &bytes);
        }
        Ok(Self::from_apps(apps, now, det_path))
    }

    /// Reads an app's full description, screenshots, and release notes in O(1) via offset.
    pub fn read_detail_extra(&self, app: &AppIndex) -> AppDetailExtra {
        if app.detail_len == 0 {
            return AppDetailExtra::default();
        }
        let Ok(mut f) = File::open(&self.details_path) else {
            return AppDetailExtra::default();
        };
        if f.seek(SeekFrom::Start(app.detail_off)).is_err() {
            return AppDetailExtra::default();
        }
        let mut buf = vec![0u8; app.detail_len as usize];
        if f.read_exact(&mut buf).is_err() {
            return AppDetailExtra::default();
        }
        serde_json::from_slice(&buf).unwrap_or_default()
    }

    pub fn obtain(&self, id: &str) -> Option<&AppIndex> {
        self.by_id.get(id).map(|&i| &self.apps[i])
    }

    /// Reads popular/recent lists from disk cache (no network; never invents data).
    fn load_cached_lists(&mut self) {
        if let Some(v) = read_api_cache("popular", true) {
            self.apply_popular(&v);
        }
        if let Some(v) = read_api_cache("recently-updated", true) {
            self.apply_recent(&v);
        }
    }

    fn apply_popular(&mut self, v: &Value) {
        let Some(hits) = v.get("hits").and_then(Value::as_array) else {
            return;
        };
        let mut ids = Vec::new();
        for h in hits {
            let Some(aid) = h.get("app_id").and_then(Value::as_str) else {
                continue;
            };
            if let Some(&idx) = self.by_id.get(aid) {
                if let Some(inst) = h.get("installs_last_month").and_then(Value::as_u64) {
                    self.apps[idx].popularity = inst;
                }
                ids.push(aid.to_string());
            }
        }
        if !ids.is_empty() {
            self.popular_ids = ids;
        }
    }

    fn apply_recent(&mut self, v: &Value) {
        let Some(hits) = v.get("hits").and_then(Value::as_array) else {
            return;
        };
        let mut ids = Vec::new();
        for h in hits {
            if let Some(aid) = h.get("app_id").and_then(Value::as_str)
                && self.by_id.contains_key(aid)
            {
                ids.push(aid.to_string());
            }
        }
        if !ids.is_empty() {
            self.recent_ids = ids;
        }
    }

    /// Fills in the most popular and latest releases, if they arrived.
    pub fn set_lists(&mut self, l: &ListsApi) {
        self.offline = l.popular.is_none();
        if let Some(v) = &l.popular {
            self.apply_popular(v);
        }
        if let Some(v) = &l.recent {
            self.apply_recent(v);
        }
    }
}

#[derive(Default)]
pub struct ListsApi {
    popular: Option<Value>,
    recent: Option<Value>,
}

/// Requests the lists from Flathub. Separate from the catalog so searching stays responsive.
pub fn request_lists() -> ListsApi {
    if offline_mode() {
        return ListsApi::default();
    }
    ListsApi {
        popular: fetch_api_json("popular", "/collection/popular?page=1&per_page=80"),
        recent: fetch_api_json(
            "recently-updated",
            "/collection/recently-updated?page=1&per_page=40",
        ),
    }
}

fn api_cache_path(key: &str) -> PathBuf {
    let hash = format!("{:x}", md5::compute(key.as_bytes()));
    cache_dir().join("api").join(format!("{hash}.json"))
}

fn read_api_cache(key: &str, accept_old: bool) -> Option<Value> {
    let p = api_cache_path(key);
    let m = fs::metadata(&p).ok()?;
    let age = now_secs() - m.mtime();
    if !accept_old && age > API_TTL_SECS {
        return None;
    }
    let bytes = fs::read(&p).ok()?;
    serde_json::from_slice(&bytes).ok()
}

pub fn fetch_api_json(key: &str, path_url: &str) -> Option<Value> {
    if let Some(v) = read_api_cache(key, false) {
        return Some(v);
    }
    if offline_mode() {
        return read_api_cache(key, true);
    }
    let url = format!("{}{}", api_base(), path_url);
    let out = Command::new("curl")
        .args([
            "-fsSL",
            "--max-time",
            "10",
            "--connect-timeout",
            "5",
            "-A",
            "nakar",
            "-H",
            "Accept: application/json", // untranslated
            &url,
        ])
        .output()
        .ok();
    if let Some(o) = out
        && o.status.success()
        && let Ok(v) = serde_json::from_slice::<Value>(&o.stdout)
    {
        let _ = write_atomic(&api_cache_path(key), &o.stdout);
        return Some(v);
    }
    read_api_cache(key, true)
}

/// Fetches the Flathub summary (real sizes, permissions, EOL runtime) with caching and offline fallback.
pub fn obtain_summary_api(id: &str) -> Option<Value> {
    fetch_api_json(&format!("summary:{id}"), &format!("/summary/{id}"))
}

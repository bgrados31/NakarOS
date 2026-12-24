//! In-memory and disk index of the home folder and fuzzy/chunk search.
use percent_encoding::percent_decode_str;
use serde::Serialize;
use std::{
    collections::{HashMap, HashSet},
    env, fs,
    io::{self, BufWriter, Write},
    os::unix::fs::{MetadataExt, PermissionsExt},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::UNIX_EPOCH,
};

const MAGIC: &[u8; 5] = b"NKBI\x01";
const MAX_RESULTS: usize = 30;
const EXCLUDE_DIRS: &[&str] = &[
    "node_modules",
    "target",
    "__pycache__",
    "cache",
    "caches",
    "Cache",
    "Caches",
];

#[derive(Clone, Copy)]
#[repr(u8)]
enum Kind {
    Dir = 0,
    Image = 1,
    Video = 2,
    Audio = 3,
    Doc = 4,
    Code = 5,
    Archive = 6,
    File = 7,
}

impl Kind {
    fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::Dir,
            1 => Self::Image,
            2 => Self::Video,
            3 => Self::Audio,
            4 => Self::Doc,
            5 => Self::Code,
            6 => Self::Archive,
            _ => Self::File,
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Dir => "dir",
            Self::Image => "image",
            Self::Video => "video",
            Self::Audio => "audio",
            Self::Doc => "doc",
            Self::Code => "code",
            Self::Archive => "archive",
            Self::File => "file",
        }
    }

    fn from_name(name: &str, is_dir: bool) -> Self {
        if is_dir {
            return Self::Dir;
        }
        let Some((_, ext)) = name.rsplit_once('.') else {
            return Self::File;
        };
        match ext.to_ascii_lowercase().as_str() {
            "png" | "jpg" | "jpeg" | "webp" | "gif" | "svg" | "bmp" | "heic" | "avif" | "jxl"
            | "tif" | "tiff" => Self::Image,
            "mp4" | "mkv" | "webm" | "mov" | "avi" | "m4v" => Self::Video,
            "mp3" | "flac" | "ogg" | "opus" | "wav" | "m4a" | "aac" => Self::Audio,
            "pdf" | "doc" | "docx" | "odt" | "txt" | "md" | "rtf" | "xls" | "xlsx" | "ods"
            | "ppt" | "pptx" | "odp" | "csv" => Self::Doc,
            "rs" | "py" | "js" | "ts" | "qml" | "nix" | "c" | "cpp" | "h" | "hpp" | "go" | "sh"
            | "json" | "toml" | "yaml" | "yml" | "html" | "css" | "xml" | "sql" => Self::Code,
            "zip" | "tar" | "gz" | "xz" | "zst" | "bz2" | "7z" | "rar" => Self::Archive,
            _ => Self::File,
        }
    }
}

pub struct Entry {
    rel: String,
    name_off: u32,
    folded: String,
    kind: Kind,
    depth: u16,
    size: u64,
    mtime: i64,
}

#[derive(Serialize, Clone, Debug)]
pub struct FileHit {
    pub path: String,
    pub name: String,
    pub dir: String,
    pub kind: &'static str,
    pub size: u64,
    pub mtime: i64,
}

pub fn fold(s: &str) -> String {
    if s.is_ascii() {
        return s.to_ascii_lowercase();
    }
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            'á' | 'à' | 'ä' | 'â' | 'ã' | 'å' | 'Á' | 'À' | 'Ä' | 'Â' | 'Ã' | 'Å' => {
                out.push('a')
            }
            'é' | 'è' | 'ë' | 'ê' | 'É' | 'È' | 'Ë' | 'Ê' => out.push('e'),
            'í' | 'ì' | 'ï' | 'î' | 'Í' | 'Ì' | 'Ï' | 'Î' => out.push('i'),
            'ó' | 'ò' | 'ö' | 'ô' | 'õ' | 'ø' | 'Ó' | 'Ò' | 'Ö' | 'Ô' | 'Õ' | 'Ø' => {
                out.push('o')
            }
            'ú' | 'ù' | 'ü' | 'û' | 'Ú' | 'Ù' | 'Ü' | 'Û' => out.push('u'),
            'ñ' | 'Ñ' => out.push('n'),
            'ç' | 'Ç' => out.push('c'),
            'ý' | 'ÿ' | 'Ý' | 'Ÿ' => out.push('y'),
            '\u{0300}'..='\u{036f}' => {}
            _ => {
                for lc in c.to_lowercase() {
                    out.push(lc);
                }
            }
        }
    }
    out
}

pub fn home_dir() -> PathBuf {
    env::var_os("HOME")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/"))
}

pub fn cache_path() -> PathBuf {
    let base = env::var_os("XDG_CACHE_HOME")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".cache"));
    base.join("nakar/finder/index.bin")
}

pub fn load_recents(home: &Path) -> HashSet<String> {
    let xbel = env::var_os("RECENT_XBEL")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            env::var_os("XDG_DATA_HOME")
                .filter(|s| !s.is_empty())
                .map(PathBuf::from)
                .unwrap_or_else(|| home.join(".local/share"))
                .join("recently-used.xbel")
        });
    let Ok(xml) = fs::read_to_string(xbel) else {
        return HashSet::new();
    };
    let Ok(doc) = roxmltree::Document::parse(&xml) else {
        return HashSet::new();
    };
    let mut set = HashSet::new();
    for node in doc.descendants().filter(|n| n.has_tag_name("bookmark")) {
        let Some(href) = node.attribute("href") else {
            continue;
        };
        let Some(raw) = href.strip_prefix("file://") else {
            continue;
        };
        let decoded = percent_decode_str(raw).decode_utf8_lossy();
        if let Ok(rel) = Path::new(decoded.as_ref()).strip_prefix(home) {
            set.insert(rel.to_string_lossy().into_owned());
        }
    }
    set
}

pub fn load_disk(path: &Path) -> Vec<Entry> {
    let Ok(data) = fs::read(path) else {
        return Vec::new();
    };
    if data.len() < 9 || &data[..5] != MAGIC {
        return Vec::new();
    }
    let count = u32::from_le_bytes(data[5..9].try_into().unwrap_or([0; 4])) as usize;
    if count > 5_000_000 {
        return Vec::new();
    }
    let mut entries = Vec::with_capacity(count);
    let mut pos = 9usize;
    for _ in 0..count {
        if pos + 27 > data.len() {
            break;
        }
        let kind = Kind::from_u8(data[pos]);
        let depth = u16::from_le_bytes([data[pos + 1], data[pos + 2]]);
        let name_off = u32::from_le_bytes(data[pos + 3..pos + 7].try_into().unwrap_or([0; 4]));
        let size = u64::from_le_bytes(data[pos + 7..pos + 15].try_into().unwrap_or([0; 8]));
        let mtime = i64::from_le_bytes(data[pos + 15..pos + 23].try_into().unwrap_or([0; 8]));
        let rel_len = u16::from_le_bytes([data[pos + 23], data[pos + 24]]) as usize;
        let fold_len = u16::from_le_bytes([data[pos + 25], data[pos + 26]]) as usize;
        pos += 27;
        if pos + rel_len + fold_len > data.len() {
            break;
        }
        let Ok(rel) = std::str::from_utf8(&data[pos..pos + rel_len]) else {
            break;
        };
        pos += rel_len;
        let Ok(folded) = std::str::from_utf8(&data[pos..pos + fold_len]) else {
            break;
        };
        pos += fold_len;
        entries.push(Entry {
            rel: rel.to_string(),
            name_off: name_off.min(rel.len() as u32),
            folded: folded.to_string(),
            kind,
            depth,
            size,
            mtime,
        });
    }
    entries
}

pub fn save_disk(path: &Path, entries: &[Entry]) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
        let _ = fs::set_permissions(parent, fs::Permissions::from_mode(0o700));
    }
    let tmp = path.with_extension(format!("tmp.{}", std::process::id()));
    {
        let f = fs::File::create(&tmp)?;
        fs::set_permissions(&tmp, fs::Permissions::from_mode(0o600))?;
        let mut w = BufWriter::new(f);
        w.write_all(MAGIC)?;
        w.write_all(&(entries.len() as u32).to_le_bytes())?;
        for e in entries {
            let rel_b = e.rel.as_bytes();
            let fold_b = e.folded.as_bytes();
            if rel_b.len() > u16::MAX as usize || fold_b.len() > u16::MAX as usize {
                continue;
            }
            w.write_all(&[e.kind as u8])?;
            w.write_all(&e.depth.to_le_bytes())?;
            w.write_all(&e.name_off.to_le_bytes())?;
            w.write_all(&e.size.to_le_bytes())?;
            w.write_all(&e.mtime.to_le_bytes())?;
            w.write_all(&(rel_b.len() as u16).to_le_bytes())?;
            w.write_all(&(fold_b.len() as u16).to_le_bytes())?;
            w.write_all(rel_b)?;
            w.write_all(fold_b)?;
        }
        w.flush()?;
    }
    fs::rename(&tmp, path)?;
    fs::set_permissions(path, fs::Permissions::from_mode(0o600))?;
    Ok(())
}

pub fn walk_home(home: &Path) -> Vec<Entry> {
    let mut out = Vec::new();
    let mut visited: HashSet<(u64, u64)> = HashSet::new();
    if let Ok(m) = fs::metadata(home) {
        visited.insert((m.dev(), m.ino()));
    }
    let mut stack: Vec<(PathBuf, String, u16)> = vec![(home.to_path_buf(), String::new(), 0)];
    while let Some((dir, rel_dir, depth)) = stack.pop() {
        let Ok(rd) = fs::read_dir(&dir) else {
            continue;
        };
        for item in rd.flatten() {
            let os_name = item.file_name();
            let Some(name) = os_name.to_str() else {
                continue;
            };
            if name.starts_with('.') {
                continue;
            }
            let Ok(ft) = item.file_type() else {
                continue;
            };
            let is_dir = ft.is_dir();
            if is_dir && EXCLUDE_DIRS.contains(&name) {
                continue;
            }
            let full = item.path();
            if matches!(full.to_str(), Some("/proc" | "/sys" | "/dev" | "/run")) {
                continue;
            }
            let Ok(meta) = item.metadata() else {
                continue;
            };
            let rel = if rel_dir.is_empty() {
                name.to_string()
            } else {
                format!("{rel_dir}/{name}")
            };
            let name_off = (rel.len() - name.len()) as u32;
            let mtime = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_millis() as i64)
                .unwrap_or(0);
            let kind = Kind::from_name(name, is_dir);
            out.push(Entry {
                folded: fold(name),
                kind,
                depth: depth + 1,
                size: if is_dir { 0 } else { meta.len() },
                mtime,
                name_off,
                rel: rel.clone(),
            });
            if is_dir && visited.insert((meta.dev(), meta.ino())) {
                stack.push((full, rel, depth + 1));
            }
        }
    }
    out
}

fn is_sep(b: u8) -> bool {
    !b.is_ascii_alphanumeric() && b < 128
}

fn token_score(folded: &str, tok: &str) -> Option<i32> {
    let pos = folded.find(tok)?;
    let bytes = folded.as_bytes();
    let end = pos + tok.len();
    let start_ok = pos == 0 || is_sep(bytes[pos - 1]);
    let end_ok = end == bytes.len() || is_sep(bytes[end]);
    let score = if pos == 0 && end == bytes.len() {
        120
    } else if pos == 0 {
        80 + if end_ok { 20 } else { 0 }
    } else if start_ok && end_ok {
        55
    } else if start_ok {
        30
    } else {
        10
    };
    Some(score)
}

pub fn search(
    entries: &[Entry],
    home: &Path,
    recents: &HashSet<String>,
    q: &str,
    id: u64,
    latest_id: &AtomicU64,
) -> Option<Vec<FileHit>> {
    let folded_q = fold(q.trim());
    let tokens: Vec<&str> = folded_q.split_whitespace().collect();
    if tokens.is_empty() {
        return Some(Vec::new());
    }
    let single = tokens.len() == 1;
    let first_tok = tokens[0];
    let mut top: Vec<(i32, i64, usize)> = Vec::with_capacity(MAX_RESULTS + 1);
    let mut min_score = i32::MIN;

    for (idx, e) in entries.iter().enumerate() {
        if idx & 4095 == 0 && latest_id.load(Ordering::Relaxed) != id {
            return None;
        }
        let mut score = if single {
            let Some(s) = token_score(&e.folded, first_tok) else {
                continue;
            };
            s
        } else {
            let mut sum = 0i32;
            let mut matched = true;
            for &t in &tokens {
                if let Some(s) = token_score(&e.folded, t) {
                    sum += s;
                } else {
                    matched = false;
                    break;
                }
            }
            if !matched {
                continue;
            }
            if e.folded.starts_with(folded_q.as_str()) {
                sum += 60;
            }
            sum
        };
        score += 40i32.saturating_sub(i32::from(e.depth) * 8).max(0);
        if recents.contains(&e.rel) {
            score += 70;
        }
        if top.len() == MAX_RESULTS && score < min_score {
            continue;
        }
        top.push((score, e.mtime, idx));
        if top.len() > MAX_RESULTS * 2 {
            top.sort_unstable_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.cmp(&a.1)));
            top.truncate(MAX_RESULTS);
            min_score = top[MAX_RESULTS - 1].0;
        }
    }
    if latest_id.load(Ordering::Relaxed) != id {
        return None;
    }
    top.sort_unstable_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| b.1.cmp(&a.1))
            .then_with(|| entries[a.2].rel.len().cmp(&entries[b.2].rel.len()))
    });
    top.truncate(MAX_RESULTS);

    let home_str = home.to_string_lossy();
    let home_prefix = home_str.trim_end_matches('/');
    let mut hits = Vec::with_capacity(top.len());
    let mut dir_cache: HashMap<&str, String> = HashMap::new();
    for (_, _, idx) in top {
        let e = &entries[idx];
        let off = e.name_off as usize;
        let name = e.rel.get(off..).unwrap_or(&e.rel).to_string();
        let rel_dir = if off > 0 { &e.rel[..off - 1] } else { "" };
        let dir = dir_cache
            .entry(rel_dir)
            .or_insert_with(|| {
                if rel_dir.is_empty() {
                    home_prefix.to_string()
                } else {
                    format!("{home_prefix}/{rel_dir}")
                }
            })
            .clone();
        let path = format!("{home_prefix}/{}", e.rel);
        hits.push(FileHit {
            path,
            name,
            dir,
            kind: e.kind.as_str(),
            size: e.size,
            mtime: e.mtime,
        });
    }
    Some(hits)
}

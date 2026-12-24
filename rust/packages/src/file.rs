//! Format detection by content, parts (UTF-8 safe), batched listing, and integrity check.
use super::*;
use std::io::{Seek, SeekFrom};

#[derive(Default, Clone)]
pub struct Input {
    pub path: String,
    pub size: u64,
    pub packed: u64,
    pub dir: bool,
    pub mtime: i64,
    pub encrypted: bool,
    pub mode: u32,
    pub link: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Engine {
    Zip,
    Native,
    Raw,
    Seven,
}

pub struct Bundle {
    pub path: PathBuf,
    pub format: String,
    pub parts: Vec<PathBuf>,
    pub packed: u64,
    pub headers_encrypted: bool,
    pub stem: String,
    pub engine: Engine,
}

pub fn normalize_input(s: &str) -> String {
    let norm = s.replace('\\', "/");
    let mut parts = Vec::new();
    for seg in norm.split('/') {
        match seg {
            "" | "." => {}
            other => parts.push(other),
        }
    }
    parts.join("/")
}

fn check_sequence(mut nums: Vec<u32>) -> Result<()> {
    if nums.len() <= 1 {
        return Ok(());
    }
    nums.sort_unstable();
    nums.dedup();
    let max = *nums.last().unwrap_or(&0);
    for k in 1..=max {
        if nums.binary_search(&k).is_err() {
            bail!(failure(
                "damaged",
                nakar_language::tr!("Part {n} is missing", n = k)
            ));
        }
    }
    Ok(())
}

/// Devuelve `(path_primary_a_open, list_of_parts)` sin cortar cadenas UTF-8 a ciegas.
pub fn detect_parts(p: &Path) -> Result<(PathBuf, Vec<PathBuf>)> {
    let dir = parent(p);
    let full = name(p);
    let low = full.to_ascii_lowercase();

    // Pattern .partN.rar
    if let Some(no_rar) = low.strip_suffix(".rar")
        && let Some(idx) = no_rar.rfind(".part")
        && !no_rar[idx + 5..].is_empty()
        && no_rar[idx + 5..].bytes().all(|b| b.is_ascii_digit())
    {
        let pref = &no_rar[..idx + 5];
        let mut found: Vec<(u32, PathBuf)> = fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| {
                let cand = e.path();
                let n = name(&cand).to_ascii_lowercase();
                let body = n.strip_prefix(pref)?.strip_suffix(".rar")?;
                let num: u32 = body.parse().ok()?;
                Some((num, cand))
            })
            .collect();
        found.sort_by_key(|(n, _)| *n);
        if !found.is_empty() {
            check_sequence(found.iter().map(|(n, _)| *n).collect())?;
            let list: Vec<PathBuf> = found.into_iter().map(|(_, p)| p).collect();
            let first = list[0].clone();
            return Ok((first, list));
        }
    }

    // Pattern .001, .002, ...
    if let Some((base, ext)) = full.rsplit_once('.')
        && ext.len() == 3
        && ext.bytes().all(|b| b.is_ascii_digit())
    {
        let mut found: Vec<(u32, PathBuf)> = fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| {
                let cand = e.path();
                let n = name(&cand);
                let (b, ex) = n.rsplit_once('.')?;
                if b == base && ex.len() == 3 && ex.bytes().all(|c| c.is_ascii_digit()) {
                    let num: u32 = ex.parse().ok()?;
                    Some((num, cand))
                } else {
                    None
                }
            })
            .collect();
        found.sort_by_key(|(n, _)| *n);
        if !found.is_empty() {
            check_sequence(found.iter().map(|(n, _)| *n).collect())?;
            let list: Vec<PathBuf> = found.into_iter().map(|(_, p)| p).collect();
            let first = list[0].clone();
            return Ok((first, list));
        }
    }

    // Pattern .z01, .z02, ..., .zip -> always open the .zip
    if let Some((base, ext)) = full.rsplit_once('.') {
        let ext_low = ext.to_ascii_lowercase();
        let es_zpart = ext_low.len() >= 3
            && ext_low.starts_with('z')
            && ext_low[1..].bytes().all(|b| b.is_ascii_digit());
        if ext_low == "zip" || es_zpart {
            let mut znums = Vec::new();
            let mut zparts: Vec<(u32, PathBuf)> = Vec::new();
            let mut zip_file: Option<PathBuf> = None;
            for e in fs::read_dir(dir).into_iter().flatten().flatten() {
                let cand = e.path();
                let n = name(&cand);
                let Some((b, ex)) = n.rsplit_once('.') else {
                    continue;
                };
                if b != base {
                    continue;
                }
                let ex_low = ex.to_ascii_lowercase();
                if ex_low == "zip" {
                    zip_file = Some(cand);
                } else if ex_low.len() >= 3
                    && ex_low.starts_with('z')
                    && ex_low[1..].bytes().all(|c| c.is_ascii_digit())
                    && let Ok(num) = ex_low[1..].parse::<u32>()
                {
                    znums.push(num);
                    zparts.push((num, cand));
                }
            }
            if !zparts.is_empty() {
                check_sequence(znums)?;
                zparts.sort_by_key(|(n, _)| *n);
                let mut list: Vec<PathBuf> = zparts.into_iter().map(|(_, p)| p).collect();
                let main_zip = zip_file.ok_or_else(|| {
                    failure(
                        "damaged",
                        nakar_language::tr!("The main file, “{name}.zip”, is missing", name = base),
                    )
                })?;
                list.push(main_zip.clone());
                return Ok((main_zip, list));
            }
        }
    }

    Ok((p.to_path_buf(), vec![p.to_path_buf()]))
}

fn stem_without_part(p: &Path) -> String {
    let n = name(p);
    let low = n.to_ascii_lowercase();
    let clean = if let Some((base, ext)) = n.rsplit_once('.')
        && ext.len() == 3
        && ext.bytes().all(|b| b.is_ascii_digit())
    {
        base.to_string()
    } else if let Some(no_rar) = low.strip_suffix(".rar")
        && let Some(idx) = no_rar.rfind(".part")
        && !no_rar[idx + 5..].is_empty()
        && no_rar[idx + 5..].bytes().all(|b| b.is_ascii_digit())
    {
        format!("{}.rar", &n[..idx])
    } else {
        n
    };
    package_name(Path::new(&clean))
}

fn ext_suggested(p: &Path) -> &'static str {
    let n = name(p).to_ascii_lowercase();
    let clean = if let Some((base, ext)) = n.rsplit_once('.')
        && ext.len() == 3
        && ext.bytes().all(|b| b.is_ascii_digit())
    {
        base
    } else {
        n.as_str()
    };
    for (suffix, fmt) in [
        (".tar.gz", "tar.gz"),
        (".tgz", "tar.gz"),
        (".tar.xz", "tar.xz"),
        (".txz", "tar.xz"),
        (".tar.zst", "tar.zst"),
        (".tzst", "tar.zst"),
        (".tar.bz2", "tar.bz2"),
        (".tbz2", "tar.bz2"),
        (".tar", "tar"),
        (".jar", "jar"),
        (".apk", "apk"),
        (".epub", "epub"),
        (".zip", "zip"),
        (".7z", "7z"),
        (".rar", "rar"),
        (".iso", "iso"),
        (".cab", "cab"),
        (".deb", "deb"),
        (".rpm", "rpm"),
        (".gz", "gz"),
        (".xz", "xz"),
        (".bz2", "bz2"),
        (".zst", "zst"),
    ] {
        if clean.ends_with(suffix) {
            return fmt;
        }
    }
    ""
}

/// Detects the real format by magic header (ignores fake or missing extensions).
fn content_magic(p: &Path) -> &'static str {
    let Ok(mut f) = File::open(p) else {
        return "";
    };
    let mut head = [0u8; 512];
    let n = f.read(&mut head).unwrap_or(0);
    let h = &head[..n];
    if h.len() >= 4 && matches!(&h[..4], b"PK\x03\x04" | b"PK\x05\x06" | b"PK\x07\x08") {
        return "zip";
    }
    if h.len() >= 6 && &h[..6] == b"7z\xBC\xAF\x27\x1C" {
        return "7z";
    }
    if h.len() >= 7 && &h[..7] == b"Rar!\x1A\x07\x00"
        || (h.len() >= 8 && &h[..8] == b"Rar!\x1A\x07\x01\x00")
    {
        return "rar";
    }
    if h.len() >= 8 && &h[..8] == b"MSCF\x00\x00\x00\x00" {
        return "cab";
    }
    if h.len() >= 8 && &h[..8] == b"!<arch>\n" {
        if h.windows(13).any(|w| w == b"debian-binary") {
            return "deb";
        }
        return "ar";
    }
    if h.len() >= 4 && &h[..4] == b"\xED\xAB\xEE\xDB" {
        return "rpm";
    }
    if h.len() >= 2 && &h[..2] == b"\x1F\x8B" {
        return "gz";
    }
    if h.len() >= 6 && &h[..6] == b"\xFD7zXZ\x00" {
        return "xz";
    }
    if h.len() >= 3 && &h[..3] == b"BZh" {
        return "bz2";
    }
    if h.len() >= 4 && &h[..4] == b"\x28\xB5\x2F\xFD" {
        return "zst";
    }
    if h.len() >= 262 && &h[257..262] == b"ustar" {
        return "tar";
    }
    // ISO 9660: "CD001" signature at offset 32769
    if f.seek(SeekFrom::Start(32769)).is_ok() {
        let mut iso = [0u8; 5];
        if f.read_exact(&mut iso).is_ok() && &iso == b"CD001" {
            return "iso";
        }
    }
    ""
}

fn is_raw_loose(fmt: &str) -> bool {
    matches!(fmt, "gz" | "xz" | "bz2" | "zst")
}

impl Bundle {
    pub fn open(p: &Path, t: &mut Job) -> Result<Self> {
        let meta = fs::metadata(p).map_err(|e| match e.kind() {
            io::ErrorKind::NotFound => failure("format", nakar_language::t("Archive not found")),
            io::ErrorKind::PermissionDenied => denied(),
            _ => e.into(),
        })?;
        ensure!(
            meta.is_file(),
            "{}",
            nakar_language::t("Path is not a file")
        );

        let (main_path, parts) = detect_parts(p)?;
        let packed: u64 = parts
            .iter()
            .filter_map(|x| fs::metadata(x).ok())
            .map(|m| m.len())
            .sum();
        let stem = stem_without_part(&main_path);
        let ext = ext_suggested(&main_path);
        let magic = content_magic(&main_path);
        let pw = text(&t.opt["password"]).to_string();

        // Multiparte (.001, .part1.rar, .z01/.zip) -> prioriza 7z.
        if parts.len() > 1 {
            let format = match (magic, ext) {
                ("zip", _) => "zip",
                ("7z", _) => "7z",
                ("rar", _) => "rar",
                (_, e) if !e.is_empty() => e,
                _ => "7z",
            }
            .to_string();
            let headers_encrypted = if !pw.is_empty() {
                seven::encrypted_headers(&main_path, t)
            } else {
                false
            };
            return Ok(Self {
                path: main_path,
                format,
                parts,
                packed,
                headers_encrypted,
                stem,
                engine: Engine::Seven,
            });
        }

        // ZIP / JAR / APK / EPUB real by content (or valid extension).
        if (magic == "zip" || (magic.is_empty() && matches!(ext, "zip" | "jar" | "apk" | "epub")))
            && zip::read_cd(&main_path).is_ok()
        {
            let fmt = if matches!(ext, "jar" | "apk" | "epub") {
                ext
            } else {
                "zip"
            };
            return Ok(Self {
                path: main_path,
                format: fmt.to_string(),
                parts,
                packed,
                headers_encrypted: false,
                stem,
                engine: Engine::Zip,
            });
        }

        // 7z real by content: use 7zz/7z if available (supports header encryption, solid, packed).
        if magic == "7z" && seven::binary().is_some() {
            let headers_encrypted = if !pw.is_empty() {
                seven::encrypted_headers(&main_path, t)
            } else {
                false
            };
            return Ok(Self {
                path: main_path,
                format: "7z".to_string(),
                parts,
                packed,
                headers_encrypted,
                stem,
                engine: Engine::Seven,
            });
        }

        // First try libarchive in normal mode (detects tar.gz/tar.xz/tar.zst/tar.bz2/iso/cab/deb/rpm/rar/tar).
        match native::Reader::open(&main_path, &pw, false) {
            Ok(mut l) => match l.next() {
                Ok(_) => {
                    let det = l.format().unwrap_or_default();
                    let format = if magic == "deb" || ext == "deb" {
                        "deb".to_string()
                    } else if magic == "rpm" || ext == "rpm" {
                        "rpm".to_string()
                    } else if magic == "iso" {
                        "iso".to_string()
                    } else if magic == "cab" {
                        "cab".to_string()
                    } else if !det.is_empty() {
                        det
                    } else if !magic.is_empty() {
                        magic.to_string()
                    } else {
                        ext.to_string()
                    };
                    return Ok(Self {
                        path: main_path,
                        format,
                        parts,
                        packed,
                        headers_encrypted: false,
                        stem,
                        engine: Engine::Native,
                    });
                }
                Err(e) => {
                    if seven::binary().is_some() && matches!(magic, "7z" | "rar") {
                        let headers_encrypted = if !pw.is_empty() {
                            seven::encrypted_headers(&main_path, t)
                        } else {
                            true
                        };
                        return Ok(Self {
                            path: main_path,
                            format: magic.to_string(),
                            parts,
                            packed,
                            headers_encrypted,
                            stem,
                            engine: Engine::Seven,
                        });
                    }
                    // If it is a standalone compressed file (gz/xz/bz2/zst without tar inside), try raw mode below.
                    if !is_raw_loose(magic) && !is_raw_loose(ext) {
                        return Err(e);
                    }
                }
            },
            Err(e) => {
                if seven::binary().is_some() && matches!(magic, "7z" | "rar" | "cab" | "iso") {
                    return Ok(Self {
                        path: main_path,
                        format: magic.to_string(),
                        parts,
                        packed,
                        headers_encrypted: false,
                        stem,
                        engine: Engine::Seven,
                    });
                }
                if !is_raw_loose(magic) && !is_raw_loose(ext) {
                    return Err(e);
                }
            }
        }

        // Standalone compressed file (.gz, .xz, .bz2, .zst) in libarchive raw mode.
        let mut l = native::Reader::open(&main_path, &pw, true)?;
        let _ = l.next()?;
        let det = l.format().unwrap_or_default();
        let format = if !det.is_empty() && det != "raw" {
            det
        } else if !magic.is_empty() {
            magic.to_string()
        } else {
            ext.to_string()
        };
        Ok(Self {
            path: main_path,
            format,
            parts,
            packed,
            headers_encrypted: false,
            stem,
            engine: Engine::Raw,
        })
    }

    pub fn can_edit(&self) -> bool {
        self.parts.len() == 1
            && matches!(
                self.format.as_str(),
                "zip" | "7z" | "tar" | "tar.gz" | "tar.xz" | "tar.zst" | "tar.bz2"
            )
    }

    pub fn inputs(&self, t: &mut Job) -> Result<(Vec<Input>, bool, String)> {
        let pw = text(&t.opt["password"]).to_string();
        match self.engine {
            Engine::Zip => {
                let info = zip::read_cd(&self.path)?;
                Ok((info.entries, false, info.comment))
            }
            Engine::Seven => {
                let list = seven::list(&self.path, &pw, t)?;
                Ok((list.entries, list.solid, list.comment))
            }
            Engine::Raw => {
                let mut l = native::Reader::open(&self.path, &pw, true)?;
                let mut entries = Vec::new();
                if let Some(mut e) = l.next()? {
                    e.path = self.stem.clone();
                    e.dir = false;
                    if e.size == 0 {
                        let mut buf = [0u8; 65536];
                        let mut total = 0u64;
                        loop {
                            t.check()?;
                            let n = l.read(&mut buf)?;
                            if n == 0 {
                                break;
                            }
                            total = total.saturating_add(n as u64);
                        }
                        e.size = total;
                    }
                    e.packed = self.packed;
                    entries.push(e);
                }
                Ok((entries, false, String::new()))
            }
            Engine::Native => {
                let mut l = native::Reader::open(&self.path, &pw, false)?;
                let mut entries = Vec::new();
                while let Some(e) = l.next()? {
                    t.check()?;
                    entries.push(e);
                }
                Ok((entries, false, String::new()))
            }
        }
    }

    pub fn list(&self, t: &mut Job) -> Result<V> {
        let (entries, solid, comment) = self.inputs(t)?;
        let mut size = 0u64;
        let mut files = 0u64;
        let mut folders = 0u64;
        let mut encrypted = self.headers_encrypted;
        let mut tops_set: HashSet<String> = HashSet::new();

        for e in &entries {
            let norm = normalize_input(&e.path);
            if norm.is_empty() {
                continue;
            }
            if let Some(top) = norm.split('/').next()
                && !top.is_empty()
            {
                tops_set.insert(top.to_string());
            }
            if e.dir {
                folders += 1;
            } else {
                files += 1;
                size = size.saturating_add(e.size);
            }
            encrypted |= e.encrypted;
        }
        let mut tops: Vec<String> = tops_set.into_iter().collect();
        tops.sort();
        let parts_names: Vec<String> = self.parts.iter().map(|p| name(p)).collect();

        emit(json!({
            "format": self.format,
            "size": size,
            "packed": self.packed,
            "files": files,
            "folders": folders,
            "encrypted": encrypted,
            "headersEncrypted": self.headers_encrypted,
            "solid": solid,
            "parts": parts_names,
            "comment": comment,
            "canEdit": self.can_edit(),
            "stem": self.stem,
            "tops": tops,
        }))?;

        let mut batch = Vec::with_capacity(500);
        for e in &entries {
            t.check()?;
            let norm = normalize_input(&e.path);
            if norm.is_empty() {
                continue;
            }
            let (folder, name) = match norm.rsplit_once('/') {
                Some((f, n)) => (f, n),
                None => ("", norm.as_str()),
            };
            batch.push(json!({
                "path": norm,
                "name": name,
                "dir": e.dir,
                "size": e.size,
                "packed": e.packed,
                "mtime": e.mtime,
                "folder": folder,
                "encrypted": e.encrypted,
                "link": e.link,
            }));
            if batch.len() >= 500 {
                emit(json!({"items": batch}))?;
                batch.clear();
            }
        }
        if !batch.is_empty() {
            emit(json!({"items": batch}))?;
        }
        Ok(json!({"ok": true}))
    }

    pub fn test(&self, t: &mut Job) -> Result<()> {
        let pw = text(&t.opt["password"]).to_string();
        if self.engine == Engine::Seven {
            let (entries, _, _) = self.inputs(t)?;
            t.total = entries.iter().filter(|e| !e.dir).map(|e| e.size).sum();
            return seven::test(&self.path, &pw, t);
        }

        let (entries, _, _) = self.inputs(t)?;
        t.total = entries.iter().filter(|e| !e.dir).map(|e| e.size).sum();

        let raw = self.engine == Engine::Raw;
        let mut l = native::Reader::open(&self.path, &pw, raw)?;
        let mut buf = vec![0u8; 131_072];
        while let Some(e) = l.next()? {
            t.check()?;
            if e.dir {
                continue;
            }
            let name = if raw {
                self.stem.clone()
            } else {
                normalize_input(&e.path)
            };
            loop {
                match l.read(&mut buf) {
                    Ok(0) => break,
                    Ok(n) => t.progress(n as u64, &name)?,
                    Err(err) => {
                        if err
                            .downcast_ref::<Failure>()
                            .is_some_and(|f| f.0 == "password")
                        {
                            return Err(err);
                        }
                        t.failures.push(name);
                        break;
                    }
                }
            }
        }
        if !t.failures.is_empty() {
            bail!(broken());
        }
        Ok(())
    }
}

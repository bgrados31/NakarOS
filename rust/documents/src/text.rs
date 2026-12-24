//! Opening and atomic saving of plain text documents (up to 8 MB), preserving encoding and EOL.
use super::*;
use std::{ffi::CString, os::unix::fs::MetadataExt};

const MAX_TEXT: u64 = 8 * 1024 * 1024;

pub struct TextDoc {
    pub path: PathBuf,
    pub encoding: String, // "utf-8" | "utf-8-bom" | "latin-1"
    pub eol: String,      // "lf" | "crlf" | "cr"
    pub mtime: i64,
    pub size: u64,
}

fn is_read_only(p: &Path) -> bool {
    if p.starts_with("/nix/store") {
        return true;
    }
    if let Ok(m) = fs::metadata(p)
        && m.permissions().readonly()
    {
        return true;
    }
    if p.exists()
        && let Ok(c) = CString::new(p.as_os_str().as_encoded_bytes())
        && unsafe { libc::access(c.as_ptr(), libc::W_OK) } != 0
    {
        return true;
    }
    false
}

pub fn seems_text(path: &Path) -> bool {
    let Ok(mut f) = fs::File::open(path) else {
        return false;
    };
    let mut buf = [0u8; 8192];
    let Ok(n) = std::io::Read::read(&mut f, &mut buf) else {
        return false;
    };
    !buf[..n].contains(&0)
}

impl TextDoc {
    pub fn open(path: &Path) -> Result<(Self, V)> {
        let meta = fs::metadata(path).map_err(|e| match e.kind() {
            io::ErrorKind::NotFound => failure("missing", nakar_language::t("File not found")),
            io::ErrorKind::PermissionDenied => {
                failure("perm", nakar_language::t("No permission to read the file"))
            }
            _ => e.into(),
        })?;
        ensure!(
            meta.len() <= MAX_TEXT,
            failure("big", nakar_language::t("Text file exceeds the 8 MB limit"))
        );
        let bytes = fs::read(path)?;
        let sample = &bytes[..bytes.len().min(8192)];
        let bad_ctrl = sample
            .iter()
            .filter(|&&b| b == 0 || (b < 0x09) || (0x0E..0x20).contains(&b) && b != 0x1B)
            .count();
        ensure!(
            !sample.contains(&0) && (sample.is_empty() || bad_ctrl * 10 <= sample.len()),
            failure(
                "format",
                nakar_language::t("The file looks like binary data, not plain text")
            )
        );

        let (encoding, raw_text) = if let Some(rest) = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
            (
                "utf-8-bom".to_string(),
                String::from_utf8_lossy(rest).into_owned(),
            )
        } else if let Ok(s) = std::str::from_utf8(&bytes) {
            ("utf-8".to_string(), s.to_string())
        } else {
            let s: String = bytes.iter().map(|&b| b as char).collect();
            ("latin-1".to_string(), s)
        };

        let eol = if raw_text.contains("\r\n") {
            "crlf"
        } else if raw_text.contains('\r') {
            "cr"
        } else {
            "lf"
        }
        .to_string();

        let normalized = raw_text.replace("\r\n", "\n").replace('\r', "\n");
        let target = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        let read_only = is_read_only(&target);
        let mtime = meta.mtime().saturating_mul(1000) + meta.mtime_nsec() / 1_000_000;
        let size = meta.len();

        let info = json!({
            "kind": "text",
            "text": normalized,
            "encoding": encoding,
            "eol": eol,
            "readOnly": read_only,
            "pages": 0,
            "sizes": [],
            "title": path.file_name().unwrap_or_default().to_string_lossy(),
            "source": path,
            "size": size,
            "modified": mtime,
            "office": false,
            "canEdit": !read_only,
            "canCopy": true,
        });

        Ok((
            Self {
                path: path.to_path_buf(),
                encoding,
                eol,
                mtime,
                size,
            },
            info,
        ))
    }

    pub fn save(&mut self, text: &str, to: Option<&Path>, force: bool) -> Result<V> {
        let dest_given = to.unwrap_or(&self.path);
        let target = match fs::symlink_metadata(dest_given) {
            Ok(m) if m.file_type().is_symlink() => fs::canonicalize(dest_given)?,
            _ => dest_given.to_path_buf(),
        };
        if is_read_only(&target) {
            bail!(failure("perm", nakar_language::t("The file is read-only")));
        }

        // Checks if it changed on disk since opened (only when saving to the same file).
        if to.is_none()
            && !force
            && let Ok(m) = fs::metadata(&target)
        {
            let cur_mtime = m.mtime().saturating_mul(1000) + m.mtime_nsec() / 1_000_000;
            if cur_mtime != self.mtime || m.len() != self.size {
                bail!(failure(
                    "changed",
                    nakar_language::t("The file changed on disk since it was opened")
                ));
            }
        }

        let with_eol = match self.eol.as_str() {
            "crlf" => text.replace("\r\n", "\n").replace('\n', "\r\n"),
            "cr" => text.replace("\r\n", "\n").replace('\n', "\r"),
            _ => text.replace("\r\n", "\n"),
        };

        // Legacy text that now has a "€" or emoji that does not fit there: switches to UTF-8 instead of losing them.
        if self.encoding == "latin-1" && with_eol.chars().any(|c| c as u32 > 0xFF) {
            self.encoding = "utf-8".to_string();
        }

        let mut bytes = Vec::with_capacity(with_eol.len() + 3);
        match self.encoding.as_str() {
            "utf-8-bom" => {
                bytes.extend_from_slice(&[0xEF, 0xBB, 0xBF]);
                bytes.extend_from_slice(with_eol.as_bytes());
            }
            "latin-1" => {
                for c in with_eol.chars() {
                    let u = c as u32;
                    bytes.push(u as u8);
                }
            }
            _ => bytes.extend_from_slice(with_eol.as_bytes()),
        }

        export::write_atomic(&target, &bytes, false)?;

        if to.is_none()
            && let Ok(m) = fs::metadata(&target)
        {
            self.mtime = m.mtime().saturating_mul(1000) + m.mtime_nsec() / 1_000_000;
            self.size = m.len();
        }
        let (_, modified) = file_size_mtime(&target);
        Ok(json!({"ok": true, "path": target, "modified": modified}))
    }

    pub fn save_fresh(text: &str, to: &Path) -> Result<(Self, V)> {
        let mut tmp_doc = Self {
            path: to.to_path_buf(),
            encoding: "utf-8".to_string(),
            eol: "lf".to_string(),
            mtime: 0,
            size: 0,
        };
        let res = tmp_doc.save(text, Some(to), true)?;
        let (size, mtime) = file_size_mtime(to);
        tmp_doc.size = size;
        tmp_doc.mtime = mtime;
        Ok((tmp_doc, res))
    }
}

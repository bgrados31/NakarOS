//! libarchive adapter. Its disk extraction is never used: each path
//! is checked by Packages first.
use super::*;
use std::ffi::{CStr, CString, c_char, c_void};
type Ptr = *mut c_void;
type Str = *const c_char;
unsafe extern "C" {
    fn archive_read_new() -> Ptr;
    fn archive_read_free(a: Ptr) -> i32;
    fn archive_read_support_filter_all(a: Ptr) -> i32;
    fn archive_read_support_format_all(a: Ptr) -> i32;
    fn archive_read_support_format_raw(a: Ptr) -> i32;
    fn archive_read_add_passphrase(a: Ptr, s: Str) -> i32;
    fn archive_read_open_filename(a: Ptr, s: Str, n: usize) -> i32;
    fn archive_read_next_header(a: Ptr, e: *mut Ptr) -> i32;
    fn archive_read_data(a: Ptr, b: Ptr, n: usize) -> isize;
    fn archive_entry_pathname(e: Ptr) -> Str;
    fn archive_entry_pathname_utf8(e: Ptr) -> Str;
    fn archive_entry_symlink(e: Ptr) -> Str;
    fn archive_entry_hardlink(e: Ptr) -> Str;
    fn archive_entry_mtime(e: Ptr) -> i64;
    fn archive_entry_mtime_nsec(e: Ptr) -> i64;
    fn archive_entry_mode(e: Ptr) -> u32;
    fn archive_entry_size(e: Ptr) -> i64;
    fn archive_entry_is_encrypted(e: Ptr) -> i32;
    fn archive_error_string(a: Ptr) -> Str;
    fn archive_format(a: Ptr) -> i32;
    fn archive_filter_name(a: Ptr, i: i32) -> Str;
    fn archive_write_new() -> Ptr;
    fn archive_write_free(a: Ptr) -> i32;
    fn archive_write_close(a: Ptr) -> i32;
    fn archive_write_set_format_zip(a: Ptr) -> i32;
    fn archive_write_set_format_7zip(a: Ptr) -> i32;
    fn archive_write_set_format_pax_restricted(a: Ptr) -> i32;
    fn archive_write_add_filter_by_name(a: Ptr, s: Str) -> i32;
    fn archive_write_set_options(a: Ptr, s: Str) -> i32;
    fn archive_write_set_passphrase(a: Ptr, s: Str) -> i32;
    fn archive_write_open_filename(a: Ptr, s: Str) -> i32;
    fn archive_write_header(a: Ptr, e: Ptr) -> i32;
    fn archive_write_data(a: Ptr, b: *const c_void, n: usize) -> isize;
    fn archive_entry_new() -> Ptr;
    fn archive_entry_free(e: Ptr);
    fn archive_entry_set_pathname_utf8(e: Ptr, s: Str);
    fn archive_entry_set_symlink_utf8(e: Ptr, s: Str);
    fn archive_entry_set_mode(e: Ptr, m: u32);
    fn archive_entry_set_size(e: Ptr, n: i64);
    fn archive_entry_set_mtime(e: Ptr, s: i64, ns: i64);
}
// Strings belong to the current header. They are copied before advancing.
unsafe fn string(p: Str) -> String {
    if p.is_null() {
        String::new()
    } else {
        unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned()
    }
}
fn error(a: Ptr) -> anyhow::Error {
    let s = unsafe { string(archive_error_string(a)) }.to_ascii_lowercase();
    if ["password", "passphrase", "encrypted", "encryption"]
        .iter()
        .any(|k| s.contains(k))
    {
        password()
    } else if s.contains("space") {
        failure("space", nakar_language::t("Not enough disk space"))
    } else if s.contains("unrecognized") || s.contains("unsupported") {
        failure("format", nakar_language::t("Unrecognized archive format"))
    } else {
        broken()
    }
}
pub struct Reader(Ptr);
impl Drop for Reader {
    fn drop(&mut self) {
        unsafe {
            archive_read_free(self.0);
        }
    }
}
impl Reader {
    pub fn open(p: &Path, pw: &str, raw: bool) -> Result<Self> {
        let path = CString::new(p.as_os_str().as_encoded_bytes())?;
        unsafe {
            let a = archive_read_new();
            ensure!(
                !a.is_null(),
                "{}",
                nakar_language::t("Could not start reading")
            );
            let l = Self(a);
            archive_read_support_filter_all(a);
            archive_read_support_format_all(a);
            if raw {
                archive_read_support_format_raw(a);
            }
            if !pw.is_empty() {
                archive_read_add_passphrase(a, CString::new(pw)?.as_ptr());
            }
            if archive_read_open_filename(a, path.as_ptr(), 131072) < 0 {
                bail!(error(a))
            }
            Ok(l)
        }
    }
    pub fn format(&self) -> Result<String> {
        let f = unsafe { archive_format(self.0) } >> 16;
        let filter = unsafe { string(archive_filter_name(self.0, 0)) };
        let suffix = match filter.as_str() {
            "gzip" => "gz",
            "bzip2" => "bz2",
            "zstd" => "zst",
            "none" => "",
            s => s,
        };
        Ok(match f {
            1 => "cpio",
            3 if !suffix.is_empty() => return Ok(format!("tar.{suffix}")),
            3 => "tar",
            4 => "iso",
            5 => "zip",
            7 => "ar",
            9 if !suffix.is_empty() => suffix,
            13 | 16 => "rar",
            12 => "cab",
            14 => "7z",
            _ => bail!("{}", nakar_language::t("Unrecognized archive format")),
        }
        .into())
    }
    pub fn next(&mut self) -> Result<Option<Input>> {
        unsafe {
            let mut e = std::ptr::null_mut();
            let r = archive_read_next_header(self.0, &mut e);
            if r == 1 {
                return Ok(None);
            }
            if r < -20 || e.is_null() {
                bail!(error(self.0))
            }
            let mut path = string(archive_entry_pathname_utf8(e));
            if path.is_empty() {
                let raw = archive_entry_pathname(e);
                if !raw.is_null() {
                    path = zip::decode_name(CStr::from_ptr(raw).to_bytes(), false);
                }
            }
            let mode = archive_entry_mode(e);
            let family = mode & libc::S_IFMT;
            let mut link = string(archive_entry_symlink(e));
            if link.is_empty() {
                link = string(archive_entry_hardlink(e))
            }
            if family != libc::S_IFREG && family != libc::S_IFDIR && link.is_empty() {
                link = nakar_language::t("(special)").into()
            }
            Ok(Some(Input {
                path,
                size: archive_entry_size(e).max(0) as u64,
                dir: family == libc::S_IFDIR,
                mtime: archive_entry_mtime(e)
                    .saturating_mul(1000)
                    .saturating_add(archive_entry_mtime_nsec(e) / 1000000),
                encrypted: archive_entry_is_encrypted(e) > 0,
                mode,
                link,
                ..Default::default()
            }))
        }
    }
    pub fn read(&mut self, b: &mut [u8]) -> Result<usize> {
        let n = unsafe { archive_read_data(self.0, b.as_mut_ptr().cast(), b.len()) };
        if n < 0 {
            bail!(error(self.0))
        }
        Ok(n as usize)
    }
}
struct Writer(Ptr);
impl Drop for Writer {
    fn drop(&mut self) {
        unsafe {
            archive_write_free(self.0);
        }
    }
}
pub fn write(
    t: &mut Job,
    d: &Path,
    fmt: &str,
    level: u8,
    pw: &str,
    sources: &[(PathBuf, String)],
) -> Result<()> {
    let path = CString::new(d.as_os_str().as_encoded_bytes())?;
    let a = unsafe { archive_write_new() };
    ensure!(
        !a.is_null(),
        "{}",
        nakar_language::t("Could not start compression")
    );
    let _output = Writer(a);
    // The writer copies the options and password on each call.
    unsafe {
        let options = if fmt == "zip" {
            ensure!(
                archive_write_set_format_zip(a) == 0,
                "{}",
                nakar_language::t("ZIP not available")
            );
            let mut o = format!("zip:compression-level={level}");
            if !pw.is_empty() {
                ensure!(
                    archive_write_set_passphrase(a, CString::new(pw)?.as_ptr()) == 0,
                    "{}",
                    nakar_language::t("Could not encrypt ZIP")
                );
                o.push_str(",zip:encryption=aes256")
            }
            o
        } else if fmt == "7z" {
            ensure!(
                pw.is_empty(),
                "{}",
                nakar_language::t("To use a password with 7z, the 7z tool is required")
            );
            ensure!(
                archive_write_set_format_7zip(a) == 0,
                "{}",
                nakar_language::t("7z not available")
            );
            format!("7zip:compression-level={level}")
        } else {
            ensure!(
                pw.is_empty(),
                "{}",
                nakar_language::t("To use a password, choose ZIP or 7z")
            );
            ensure!(
                archive_write_set_format_pax_restricted(a) == 0,
                "{}",
                nakar_language::t("TAR not available")
            );
            let filter = match fmt {
                "tar" => "",
                "tar.gz" => "gzip",
                "tar.bz2" => "bzip2",
                "tar.xz" => "xz",
                "tar.zst" => "zstd",
                _ => bail!("{}", nakar_language::t("Unsupported output format")),
            };
            if filter.is_empty() {
                String::new()
            } else {
                ensure!(
                    archive_write_add_filter_by_name(a, CString::new(filter)?.as_ptr()) == 0,
                    "{}",
                    nakar_language::t("Compression not available")
                );
                match filter {
                    "zstd" => format!("zstd:compression-level={level},zstd:threads=0"),
                    "xz" => format!("xz:compression-level={level},xz:threads=0"),
                    _ => format!("{filter}:compression-level={level}"),
                }
            }
        };
        if !options.is_empty() {
            ensure!(
                archive_write_set_options(a, CString::new(options)?.as_ptr()) == 0,
                "{}",
                nakar_language::t("This version of libarchive doesn't support those options")
            )
        }
        if archive_write_open_filename(a, path.as_ptr()) < 0 {
            bail!(error(a))
        }
    }
    let mut buf = vec![0; 131072];
    for (p, n) in sources {
        t.progress(0, n)?;
        let m = p.symlink_metadata()?;
        let is_symlink = m.file_type().is_symlink();
        ensure!(
            m.is_file() || m.is_dir() || is_symlink,
            "{}",
            nakar_language::t("Source changed while reading")
        );
        let name = CString::new(n.as_str())?;
        let link_target = if is_symlink {
            Some(CString::new(
                fs::read_link(p)?.as_os_str().as_encoded_bytes(),
            )?)
        } else {
            None
        };
        unsafe {
            let e = archive_entry_new();
            ensure!(
                !e.is_null(),
                "{}",
                nakar_language::t("Could not create entry")
            );
            archive_entry_set_pathname_utf8(e, name.as_ptr());
            archive_entry_set_mode(e, m.mode() & (libc::S_IFMT | 0o777));
            archive_entry_set_size(
                e,
                if m.is_dir() || is_symlink {
                    0
                } else {
                    m.len() as i64
                },
            );
            archive_entry_set_mtime(e, m.mtime(), m.mtime_nsec());
            if let Some(ref lt) = link_target {
                archive_entry_set_symlink_utf8(e, lt.as_ptr());
            }
            let r = archive_write_header(a, e);
            archive_entry_free(e);
            if r < 0 {
                bail!(error(a))
            }
        }
        if m.is_dir() || is_symlink {
            continue;
        }
        let mut f = File::open(p)?;
        let mut bytes = 0;
        loop {
            let k = f.read(&mut buf)?;
            if k == 0 {
                break;
            }
            let r = unsafe { archive_write_data(a, buf.as_ptr().cast(), k) };
            if r != k as isize {
                bail!(error(a))
            }
            bytes += k as u64;
            t.progress(k as u64, n)?
        }
        ensure!(
            bytes == m.len() && m.modified()? == f.metadata()?.modified()?,
            "{}",
            nakar_language::t("Source changed while reading")
        )
    }
    if unsafe { archive_write_close(a) } < 0 {
        bail!(error(a))
    }
    Ok(())
}

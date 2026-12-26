//! Atomic save, flattening, extraction, export to images, encryption (`qpdf`),
//! shrinking with inline JPEG, background printing (XDG portal / `lp`), and joining (`nakar documents join`).
use super::{
    draft, edit,
    pdfium::{PdfDoc, PdfiumApi},
    *,
};
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC};
use std::{
    ffi::{CString, c_int, c_ulong},
    io::Write,
    os::{
        fd::{AsFd, OwnedFd},
        unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt},
    },
    process::{Command, Stdio},
    ptr,
};

/// Set of bytes to encode in `Path=` of `.trashinfo` (FreeDesktop Trash spec: keeps `/` and unreserved).
const TRASH_PATH_SET: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'/')
    .remove(b'-')
    .remove(b'_')
    .remove(b'.')
    .remove(b'~');

/// Reads the process umask from `/proc/self/status` without thread races and returns `0666 & !umask`.
pub(crate) fn new_file_permissions() -> u32 {
    if let Ok(st) = fs::read_to_string("/proc/self/status") {
        for line in st.lines() {
            if let Some(rest) = line.strip_prefix("Umask:")
                && let Ok(mask) = u32::from_str_radix(rest.trim(), 8)
            {
                return 0o666 & !mask;
            }
        }
    }
    0o644
}

fn search_binary(name: &str) -> Option<PathBuf> {
    let path_var = env::var_os("PATH").unwrap_or_default();
    for dir in env::split_paths(&path_var) {
        let c = dir.join(name);
        if c.is_file() {
            return Some(c);
        }
    }
    None
}

/// Returns a path that does not overwrite any existing file (`name (2).ext`, …).
fn unique_name(cand: &Path) -> PathBuf {
    if !cand.exists() {
        return cand.to_path_buf();
    }
    let parent = cand.parent().unwrap_or(Path::new("."));
    let stem = cand.file_stem().unwrap_or_default().to_string_lossy();
    let ext = cand.extension().map(|e| e.to_string_lossy());
    for n in 2..10_000 {
        let name = match &ext {
            Some(e) => format!("{stem} ({n}).{e}"),
            None => format!("{stem} ({n})"),
        };
        let p = parent.join(name);
        if !p.exists() {
            return p;
        }
    }
    cand.to_path_buf()
}

/// Sends a COPY (`hard_link` if possible, else `copy`) of the previous file to the XDG trash.
/// Never deletes or moves the original before the new one is in place via `rename`.
fn copy_to_trash(orig: &Path) -> Result<()> {
    let data = env::var_os("XDG_DATA_HOME")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".local/share"));
    let files_dir = data.join("Trash/files");
    let info_dir = data.join("Trash/info");
    for d in [&files_dir, &info_dir] {
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(d)?;
    }

    let fname = orig
        .file_name()
        .ok_or_else(|| failure("input", nakar_language::t("Path has no file name")))?;
    let mut dst = files_dir.join(fname);
    let mut info_p = info_dir.join(format!("{}.trashinfo", fname.to_string_lossy()));
    let mut n = 2usize;
    while dst.exists() || info_p.exists() {
        let stem = orig.file_stem().unwrap_or_default().to_string_lossy();
        let name = match orig.extension() {
            Some(e) => format!("{stem}.{n}.{}", e.to_string_lossy()),
            None => format!("{stem}.{n}"),
        };
        dst = files_dir.join(&name);
        info_p = info_dir.join(format!("{name}.trashinfo"));
        n += 1;
    }

    let encoded =
        percent_encoding::percent_encode(orig.as_os_str().as_encoded_bytes(), TRASH_PATH_SET)
            .to_string();
    let mut t: libc::time_t = 0;
    unsafe { libc::time(&mut t) };
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    unsafe { libc::localtime_r(&t, &mut tm) };
    let dt = format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}",
        tm.tm_year + 1900,
        tm.tm_mon + 1,
        tm.tm_mday,
        tm.tm_hour,
        tm.tm_min,
        tm.tm_sec
    );
    fs::write(
        &info_p,
        // untranslated
        format!("[Trash Info]\nPath={encoded}\nDeletionDate={dt}\n"),
    )?;
    if fs::hard_link(orig, &dst).is_err() {
        fs::copy(orig, &dst)?;
    }
    Ok(())
}

fn same_real_path(a: &Path, b: &Path) -> bool {
    let ca = fs::canonicalize(a).unwrap_or_else(|_| a.to_path_buf());
    let cb = fs::canonicalize(b).unwrap_or_else(|_| b.to_path_buf());
    ca == cb
}

fn is_path_read_only(p: &Path) -> bool {
    if p.starts_with("/nix/store") {
        return true;
    }
    if p.exists() {
        if let Ok(m) = fs::metadata(p)
            && m.permissions().readonly()
        {
            return true;
        }
        if let Ok(c) = CString::new(p.as_os_str().as_encoded_bytes())
            && unsafe { libc::access(c.as_ptr(), libc::W_OK) } != 0
        {
            return true;
        }
    }
    false
}

/// An error when writing, stated plainly if out of space. Checks the error kind rather than the code: `tempfile` wraps and loses it.
fn on_typing(e: io::Error) -> anyhow::Error {
    use io::ErrorKind::{FileTooLarge, QuotaExceeded, StorageFull};
    if matches!(e.kind(), StorageFull | FileTooLarge | QuotaExceeded) {
        failure("space", nakar_language::t("Not enough disk space to save"))
    } else {
        e.into()
    }
}

/// Writes bytes to a file atomically (temp file beside + fsync + permissions + rename).
/// If the file is new, applies `0666 & !umask` instead of `0600`.
pub(crate) fn write_atomic(dest_given: &Path, bytes: &[u8], follow_link: bool) -> Result<PathBuf> {
    let target = if follow_link {
        match fs::symlink_metadata(dest_given) {
            Ok(m) if m.file_type().is_symlink() => fs::canonicalize(dest_given)?,
            _ => dest_given.to_path_buf(),
        }
    } else {
        dest_given.to_path_buf()
    };

    if is_path_read_only(&target) {
        bail!(failure("perm", nakar_language::t("The file is read-only")));
    }

    let mode = fs::metadata(&target)
        .ok()
        .map_or_else(new_file_permissions, |m| m.mode() & 0o777);
    let dir = target.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(dir).map_err(|e| match e.kind() {
        io::ErrorKind::PermissionDenied => failure(
            "perm",
            nakar_language::t("No permission to write to that folder"),
        ),
        _ => e.into(),
    })?;

    let mut tmp = tempfile::NamedTempFile::new_in(dir).map_err(|e| match e.kind() {
        io::ErrorKind::PermissionDenied => failure(
            "perm",
            nakar_language::t("No permission to write to that folder"),
        ),
        _ => e.into(),
    })?;
    tmp.write_all(bytes).map_err(on_typing)?;
    tmp.as_file().sync_all().map_err(on_typing)?;
    let _ = fs::set_permissions(tmp.path(), fs::Permissions::from_mode(mode));
    tmp.persist(&target).map_err(|e| match e.error.kind() {
        io::ErrorKind::PermissionDenied => failure(
            "perm",
            nakar_language::t("No permission to replace the file"),
        ),
        _ => e.into(),
    })?;
    Ok(target)
}

/// Runs `qpdf @-` passing ALL arguments (including passwords) via stdin:
/// they never appear in `/proc/*/cmdline` or temporary files.
fn execute_qpdf(args_stdin: &[String]) -> Result<()> {
    let qpdf = search_binary("qpdf").ok_or_else(|| {
        failure(
            "format",
            nakar_language::t("qpdf is required for this operation"),
        )
    })?;
    let mut child = Command::new(qpdf)
        .arg("@-")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|_| failure("format", nakar_language::t("Could not run qpdf")))?;

    if let Some(mut sin) = child.stdin.take() {
        for a in args_stdin {
            let clean = a.replace(['\r', '\n'], "");
            writeln!(sin, "{clean}")?;
        }
    }
    let out = child.wait_with_output()?;
    let code = out.status.code().unwrap_or(1);
    if code != 0 && code != 3 {
        let err = String::from_utf8_lossy(&out.stderr);
        bail!(failure(
            "damaged",
            nakar_language::tr!(
                "qpdf couldn't process the PDF: {why}",
                why = err.lines().next().unwrap_or("error")
            )
        ));
    }
    Ok(())
}

fn encrypt_bytes_with_qpdf(pdf_bytes: &[u8], password: &str) -> Result<Vec<u8>> {
    let dir = tempfile::tempdir()?;
    let _ = fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o700));
    let in_p = dir.path().join("in.pdf");
    let out_p = dir.path().join("out.pdf");
    fs::write(&in_p, pdf_bytes)?;

    let args = vec![
        "--encrypt".to_string(),
        format!("--user-password={password}"),
        format!("--owner-password={password}"),
        "--bits=256".to_string(),
        "--".to_string(),
        in_p.to_string_lossy().into_owned(),
        out_p.to_string_lossy().into_owned(),
    ];
    execute_qpdf(&args)?;
    let out = fs::read(&out_p)?;
    ensure!(
        out.starts_with(b"%PDF-"),
        failure("damaged", nakar_language::t("qpdf produced invalid output"))
    );
    Ok(out)
}

pub struct PrintingJob {
    pub _dir: tempfile::TempDir,
    pub pdf: PathBuf,
    pub title: String,
    pub copies: u32,
}

impl PdfDoc<'_> {
    fn encrypt_if_guarded(&self, bytes: Vec<u8>) -> Result<Vec<u8>> {
        if self.encrypted
            && let Some(ref pw) = self.password
            && !pw.is_empty()
        {
            return encrypt_bytes_with_qpdf(&bytes, pw);
        }
        Ok(bytes)
    }

    pub fn save(&mut self, to: Option<&Path>, to_copy: Option<&Path>, force: bool) -> Result<V> {
        if let Some(copy_dest) = to_copy {
            let bytes = self.encrypt_if_guarded(self.api.save_doc_bytes(self.doc)?)?;
            let final_p = write_atomic(copy_dest, &bytes, true)?;
            let (_, modified) = file_size_mtime(&final_p);
            return Ok(json!({"path": final_p, "modified": modified}));
        }

        ensure!(
            !self.office || to.is_some(),
            failure(
                "perm",
                nakar_language::t("Use \"Save copy\" to save an Office document")
            )
        );

        let in_place = to.is_none() || to.is_some_and(|p| same_real_path(p, &self.source_path));
        let dest = to.unwrap_or(&self.source_path).to_path_buf();

        if in_place && !force {
            let (cur_sz, cur_mt) = file_size_mtime(&dest);
            if cur_sz != self.base_size || cur_mt != self.base_mtime {
                bail!(failure(
                    "changed",
                    nakar_language::t("The file changed on disk since it was opened")
                ));
            }
        }

        let bytes = self.encrypt_if_guarded(self.api.save_doc_bytes(self.doc)?)?;

        let target = match fs::symlink_metadata(&dest) {
            Ok(m) if m.file_type().is_symlink() => fs::canonicalize(&dest)?,
            _ => dest.clone(),
        };
        if is_path_read_only(&target) {
            bail!(failure("perm", nakar_language::t("The file is read-only")));
        }
        let mode = fs::metadata(&target)
            .ok()
            .map_or_else(new_file_permissions, |m| m.mode() & 0o777);
        let dir = target.parent().unwrap_or(Path::new("."));
        fs::create_dir_all(dir).map_err(|e| match e.kind() {
            io::ErrorKind::PermissionDenied => failure(
                "perm",
                nakar_language::t("No permission to write to that folder"),
            ),
            _ => e.into(),
        })?;
        let mut tmp = tempfile::NamedTempFile::new_in(dir).map_err(|e| match e.kind() {
            io::ErrorKind::PermissionDenied => failure(
                "perm",
                nakar_language::t("No permission to write to that folder"),
            ),
            _ => e.into(),
        })?;
        tmp.write_all(&bytes).map_err(on_typing)?;
        tmp.as_file().sync_all().map_err(on_typing)?;
        let _ = fs::set_permissions(tmp.path(), fs::Permissions::from_mode(mode));

        // First save in the same place: send COPY to the trash (original stays there until rename).
        if in_place && !self.trashed_once && target.is_file() && copy_to_trash(&target).is_ok() {
            self.trashed_once = true;
        }

        tmp.persist(&target).map_err(|e| match e.error.kind() {
            io::ErrorKind::PermissionDenied => failure(
                "perm",
                nakar_language::t("No permission to replace the file"),
            ),
            _ => e.into(),
        })?;

        // Delete draft and update state WITHOUT losing undo history.
        draft::delete(&self.source_path);
        self.source_path = dest.clone();
        self.office = false;
        let (new_sz, new_mt) = file_size_mtime(&target);
        self.base_size = new_sz;
        self.base_mtime = new_mt;
        self.saved_at = Some(self.history.len());

        Ok(json!({"path": dest, "modified": new_mt}))
    }

    pub fn flatten(&self, to: &Path) -> Result<V> {
        ensure!(
            !to.as_os_str().is_empty(),
            failure("input", nakar_language::t("Missing export path"))
        );
        let bytes = self.api.save_doc_bytes(self.doc)?;
        let d = unsafe {
            (self.api.load_mem_doc)(bytes.as_ptr().cast(), bytes.len() as c_int, ptr::null())
        };
        ensure!(
            !d.is_null(),
            failure(
                "damaged",
                nakar_language::t("Could not prepare document to flatten")
            )
        );

        let n = unsafe { (self.api.page_count)(d) }.max(0);
        for i in 0..n {
            let p = unsafe { (self.api.load_page)(d, i) };
            if !p.is_null() {
                unsafe {
                    (self.api.page_flatten)(p, 0);
                    (self.api.close_page)(p);
                }
            }
        }
        let flat_bytes = self.api.save_doc_bytes(d);
        unsafe { (self.api.close_doc)(d) };
        let protected = self.encrypt_if_guarded(flat_bytes?)?;
        let final_p = write_atomic(to, &protected, true)?;
        Ok(json!({"path": final_p}))
    }

    pub fn extract(&self, pages: &[usize], to: &Path) -> Result<V> {
        ensure!(
            !to.as_os_str().is_empty(),
            failure("input", nakar_language::t("Missing export path"))
        );
        ensure!(
            !pages.is_empty(),
            failure("input", nakar_language::t("Choose at least one page"))
        );
        ensure!(
            pages.iter().all(|&p| p < self.pages),
            failure("input", nakar_language::t("Page out of range"))
        );

        let fresh = unsafe { (self.api.create_doc)() };
        ensure!(
            !fresh.is_null(),
            failure("damaged", nakar_language::t("Could not create new PDF"))
        );
        let idx: Vec<c_int> = pages.iter().map(|&p| p as c_int).collect();
        let ok = unsafe {
            (self.api.import_pages_by_index)(fresh, self.doc, idx.as_ptr(), idx.len() as c_ulong, 0)
        };
        if ok == 0 {
            unsafe { (self.api.close_doc)(fresh) };
            bail!(failure(
                "damaged",
                nakar_language::t("Could not extract pages")
            ));
        }
        let bytes = self.api.save_doc_bytes(fresh);
        unsafe { (self.api.close_doc)(fresh) };
        let protected = self.encrypt_if_guarded(bytes?)?;
        let final_p = write_atomic(to, &protected, true)?;
        Ok(json!({"path": final_p}))
    }

    pub fn export_images(
        &self,
        pages: &[usize],
        dir: &Path,
        dpi: u32,
        fmt: &str,
        cancel: &AtomicBool,
        tick: &mut dyn FnMut(),
    ) -> Result<V> {
        ensure!(
            !dir.as_os_str().is_empty(),
            failure("input", nakar_language::t("Missing destination folder"))
        );
        fs::create_dir_all(dir).map_err(|e| match e.kind() {
            io::ErrorKind::PermissionDenied => failure(
                "perm",
                nakar_language::t("No permission to write to that folder"),
            ),
            _ => e.into(),
        })?;
        let target_pages: Vec<usize> = if pages.is_empty() {
            (0..self.pages).collect()
        } else {
            pages.to_vec()
        };
        ensure!(
            target_pages.iter().all(|&p| p < self.pages),
            failure("input", nakar_language::t("Page out of range"))
        );

        let dpi_c = dpi.clamp(36, 600) as f64;
        let ext = match fmt.to_ascii_lowercase().as_str() {
            "jpg" | "jpeg" => "jpg",
            "webp" => "webp",
            _ => "png",
        };
        let stem = self
            .source_path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let stem = if stem.is_empty() {
            "page".to_string()
        } else {
            stem
        };

        let mut files = Vec::with_capacity(target_pages.len());
        for &pi in &target_pages {
            tick();
            if cancel.load(Ordering::Relaxed) {
                bail!(failure("cancelled", nakar_language::t("Export canceled")));
            }
            let [pw, _] = self.sizes.get(pi).copied().unwrap_or([595.0, 842.0]);
            let w_px = ((pw / 72.0) * dpi_c).round().clamp(64.0, 8192.0) as u32;
            let (rw, rh, stride, bgra) = self.render_bgra(pi, w_px, None, None, false)?;

            let mut rgb = Vec::with_capacity((rw as usize) * (rh as usize) * 3);
            for y in 0..rh as usize {
                let row = &bgra[y * (stride as usize)..y * (stride as usize) + (rw as usize) * 4];
                for px in row.as_chunks::<4>().0 {
                    rgb.push(px[2]);
                    rgb.push(px[1]);
                    rgb.push(px[0]);
                }
            }
            let img = image::RgbImage::from_raw(rw, rh, rgb)
                .ok_or_else(|| failure("damaged", nakar_language::t("Error building image")))?;
            let cand = dir.join(format!("{stem}-{:03}.{ext}", pi + 1));
            let dest = unique_name(&cand);
            img.save(&dest)
                .map_err(|_| failure("perm", nakar_language::t("Could not save image")))?;
            files.push(dest);
        }
        Ok(json!({"files": files}))
    }

    pub fn protect(&self, to: &Path, password: &str) -> Result<V> {
        ensure!(
            !to.as_os_str().is_empty(),
            failure("input", nakar_language::t("Missing export path"))
        );
        ensure!(
            !password.is_empty(),
            failure("input", nakar_language::t("Password cannot be empty"))
        );
        let bytes = self.api.save_doc_bytes(self.doc)?;
        let enc = encrypt_bytes_with_qpdf(&bytes, password)?;
        let final_p = write_atomic(to, &enc, true)?;
        Ok(json!({"path": final_p}))
    }

    pub fn unprotect(&self, to: &Path) -> Result<V> {
        ensure!(
            !to.as_os_str().is_empty(),
            failure("input", nakar_language::t("Missing export path"))
        );
        let bytes = self.api.save_doc_bytes(self.doc)?;
        let final_p = write_atomic(to, &bytes, true)?;
        Ok(json!({"path": final_p}))
    }

    pub fn light(&self, to: &Path, cancel: &AtomicBool, tick: &mut dyn FnMut()) -> Result<V> {
        ensure!(
            !to.as_os_str().is_empty(),
            failure("input", nakar_language::t("Missing export path"))
        );
        let plain_orig = self.api.save_doc_bytes(self.doc)?;
        let before_bytes = self.encrypt_if_guarded(plain_orig.clone())?;
        let before = before_bytes.len() as u64;

        let work = unsafe {
            (self.api.load_mem_doc)(
                plain_orig.as_ptr().cast(),
                plain_orig.len() as c_int,
                ptr::null(),
            )
        };
        ensure!(
            !work.is_null(),
            failure("damaged", nakar_language::t("Could not prepare PDF"))
        );

        // Downscale large images (including 24-bit BGR JPEGs) and reinsert as quality-80 JPEG.
        let n = unsafe { (self.api.page_count)(work) }.max(0);
        let mut modified_any = false;
        for i in 0..n {
            tick();
            if cancel.load(Ordering::Relaxed) {
                unsafe { (self.api.close_doc)(work) };
                bail!(failure(
                    "cancelled",
                    nakar_language::t("Operation cancelled")
                ));
            }
            let page = unsafe { (self.api.load_page)(work, i) };
            if page.is_null() {
                continue;
            }
            let oc = unsafe { (self.api.page_count_objs)(page) }.max(0);
            let mut page_changed = false;
            for oi in 0..oc {
                let obj = unsafe { (self.api.page_get_obj)(page, oi) };
                if obj.is_null() || unsafe { (self.api.obj_type)(obj) } != 3 {
                    continue;
                }
                let raw_len = unsafe { (self.api.img_get_raw)(obj, ptr::null_mut(), 0) } as usize;
                let (mut pw, mut ph) = (0u32, 0u32);
                if unsafe { (self.api.img_pixel_size)(obj, &mut pw, &mut ph) } == 0 {
                    continue;
                }
                if pw.max(ph) <= 1400 && raw_len < 150_000 {
                    continue;
                }
                let bmp = unsafe { (self.api.img_get_bmp)(obj) };
                if bmp.is_null() {
                    continue;
                }
                let bw = unsafe { (self.api.bmp_width)(bmp) }.max(0) as u32;
                let bh = unsafe { (self.api.bmp_height)(bmp) }.max(0) as u32;
                let fmt = unsafe { (self.api.bmp_format)(bmp) };
                let stride = unsafe { (self.api.bmp_stride)(bmp) }.max(0) as usize;
                let ptr_b = unsafe { (self.api.bmp_buf)(bmp) };

                if let Some(rgb_img) = extract_rgb_opaque(ptr_b, bw, bh, stride, fmt) {
                    let resized = if bw.max(bh) > 1400 {
                        let scale = 1400.0 / f64::from(bw.max(bh));
                        let nw = ((f64::from(bw) * scale).round() as u32).max(1);
                        let nh = ((f64::from(bh) * scale).round() as u32).max(1);
                        image::imageops::resize(
                            &rgb_img,
                            nw,
                            nh,
                            image::imageops::FilterType::Triangle,
                        )
                    } else {
                        rgb_img
                    };
                    let mut jpeg = Vec::new();
                    let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 80);
                    if enc.encode_image(&resized).is_ok()
                        && (raw_len == 0 || jpeg.len() < raw_len)
                        && self.api.load_jpeg_in_obj(Some(page), obj, &jpeg)
                    {
                        page_changed = true;
                        modified_any = true;
                    }
                }
                unsafe { (self.api.bmp_destroy)(bmp) };
            }
            if page_changed {
                unsafe { (self.api.page_gen_content)(page) };
            }
            unsafe { (self.api.close_page)(page) };
        }

        let mid_bytes = if modified_any {
            self.api.save_doc_bytes(work)?
        } else {
            plain_orig
        };
        unsafe { (self.api.close_doc)(work) };

        let opt_bytes = if search_binary("qpdf").is_some() {
            let dir = tempfile::tempdir()?;
            let p_mid = dir.path().join("mid.pdf");
            let p_out = dir.path().join("out.pdf");
            fs::write(&p_mid, &mid_bytes)?;
            let args = vec![
                "--object-streams=generate".to_string(),
                "--recompress-flate".to_string(),
                "--compression-level=9".to_string(),
                p_mid.to_string_lossy().into_owned(),
                p_out.to_string_lossy().into_owned(),
            ];
            if execute_qpdf(&args).is_ok()
                && let Ok(qb) = fs::read(&p_out)
                && qb.starts_with(b"%PDF-")
            {
                qb
            } else {
                mid_bytes
            }
        } else {
            mid_bytes
        };

        let final_bytes = self.encrypt_if_guarded(opt_bytes)?;
        let after = final_bytes.len() as u64;
        if before == 0 || after.saturating_mul(100) > before.saturating_mul(97) {
            return Ok(json!({"before": before, "after": before}));
        }

        let final_p = write_atomic(to, &final_bytes, true)?;
        Ok(json!({"before": before, "after": after, "path": final_p}))
    }

    /// Prepares the temporary PDF on the PDFium thread; sending to portal/`lp` runs on another thread.
    pub fn prepare_printing(&self, pages: Option<&[usize]>, copies: u32) -> Result<PrintingJob> {
        let dir = tempfile::tempdir()?;
        let _ = fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o700));
        let tmp_pdf = dir.path().join("print.pdf");

        let bytes = if let Some(ps) = pages
            && !ps.is_empty()
        {
            ensure!(
                ps.iter().all(|&p| p < self.pages),
                failure("input", nakar_language::t("Page out of range"))
            );
            let fresh = unsafe { (self.api.create_doc)() };
            ensure!(
                !fresh.is_null(),
                failure("damaged", nakar_language::t("Could not prepare printing"))
            );
            let idx: Vec<c_int> = ps.iter().map(|&p| p as c_int).collect();
            let ok = unsafe {
                (self.api.import_pages_by_index)(
                    fresh,
                    self.doc,
                    idx.as_ptr(),
                    idx.len() as c_ulong,
                    0,
                )
            };
            let b = if ok != 0 {
                self.api.save_doc_bytes(fresh)
            } else {
                Err(failure(
                    "damaged",
                    nakar_language::t("Could not prepare pages"),
                ))
            };
            unsafe { (self.api.close_doc)(fresh) };
            b?
        } else {
            self.api.save_doc_bytes(self.doc)?
        };
        fs::write(&tmp_pdf, &bytes)?;

        let title = self
            .source_path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        Ok(PrintingJob {
            _dir: dir,
            pdf: tmp_pdf,
            title,
            copies,
        })
    }
}

/// Converts a PDFium bitmap (`1`=Gray, `2`=BGR, `3`=BGRx, `4`=BGRA) to `RgbImage`
/// only if it has no real transparency.
fn extract_rgb_opaque(
    ptr_b: *mut u8,
    bw: u32,
    bh: u32,
    stride: usize,
    fmt: c_int,
) -> Option<image::RgbImage> {
    if bw == 0 || bh == 0 || ptr_b.is_null() {
        return None;
    }
    let bpp = match fmt {
        1 => 1usize,
        2 => 3usize,
        3 | 4 => 4usize,
        _ => return None,
    };
    if stride < (bw as usize) * bpp {
        return None;
    }
    let raw = unsafe { std::slice::from_raw_parts(ptr_b, stride * bh as usize) };
    let mut rgb = Vec::with_capacity((bw as usize) * (bh as usize) * 3);
    for y in 0..bh as usize {
        let row = &raw[y * stride..y * stride + (bw as usize) * bpp];
        match fmt {
            1 => {
                for &g in row {
                    rgb.push(g);
                    rgb.push(g);
                    rgb.push(g);
                }
            }
            2 => {
                for px in row.as_chunks::<3>().0 {
                    rgb.push(px[2]);
                    rgb.push(px[1]);
                    rgb.push(px[0]);
                }
            }
            3 => {
                for px in row.as_chunks::<4>().0 {
                    rgb.push(px[2]);
                    rgb.push(px[1]);
                    rgb.push(px[0]);
                }
            }
            4 => {
                for px in row.as_chunks::<4>().0 {
                    if px[3] < 255 {
                        return None;
                    }
                    rgb.push(px[2]);
                    rgb.push(px[1]);
                    rgb.push(px[0]);
                }
            }
            _ => return None,
        }
    }
    image::RgbImage::from_raw(bw, bh, rgb)
}

pub fn run_printing(job: PrintingJob) -> Result<V> {
    match print_via_portal(&job.pdf, &job.title, job.copies) {
        Ok(()) => return Ok(json!({"ok": true, "via": "portal"})),
        Err(e) => {
            if let Some(f) = e.downcast_ref::<Failure>()
                && f.0 == "cancelled"
            {
                return Err(e);
            }
        }
    }

    if let Some(lp) = search_binary("lp") {
        let st = Command::new(lp)
            .args(["-n", &job.copies.to_string(), "--"])
            .arg(&job.pdf)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .output()?;
        if st.status.success() {
            return Ok(json!({"ok": true, "via": "lp"}));
        }
        let err = String::from_utf8_lossy(&st.stderr);
        bail!(failure(
            "format",
            nakar_language::tr!(
                "Couldn't print: {why}",
                why = err.lines().next().unwrap_or("error")
            )
        ));
    }

    bail!(failure(
        "format",
        nakar_language::t("No print service available")
    ))
}

fn print_via_portal(pdf_path: &Path, title: &str, copies: u32) -> Result<()> {
    use std::collections::HashMap;
    use zbus::blocking::{Connection, Proxy};
    use zbus::zvariant::{Fd, OwnedObjectPath, Value};

    let conn = Connection::session()?;
    let proxy = Proxy::new(
        &conn,
        "org.freedesktop.portal.Desktop",
        "/org/freedesktop/portal/desktop",
        "org.freedesktop.portal.Print",
    )?;
    let sender_clean = conn
        .unique_name()
        .map(|n| n.as_str().trim_start_matches(':').replace('.', "_"))
        .unwrap_or_else(|| "sender".to_string());

    // 1. PreparePrint waiting for its Response
    let tok1 = format!("nakar_prep_{}_{}", std::process::id(), now_ms());
    let req1_path = format!("/org/freedesktop/portal/desktop/request/{sender_clean}/{tok1}");
    let req1_proxy = Proxy::new(
        &conn,
        "org.freedesktop.portal.Desktop",
        req1_path.as_str(),
        "org.freedesktop.portal.Request",
    )?;
    let mut sig1 = req1_proxy.receive_signal("Response")?;

    let mut settings: HashMap<&str, Value<'_>> = HashMap::new();
    settings.insert("n-copies", Value::from(copies.to_string()));
    let page_setup: HashMap<&str, Value<'_>> = HashMap::new();
    let mut opts1: HashMap<&str, Value<'_>> = HashMap::new();
    opts1.insert("handle_token", Value::from(tok1.as_str()));

    let _: OwnedObjectPath =
        proxy.call("PreparePrint", &("", title, settings, page_setup, opts1))?;

    let mut print_token: u32 = 0;
    if let Some(sig) = sig1.next() {
        let (code, res): (u32, HashMap<String, zbus::zvariant::OwnedValue>) =
            sig.body().deserialize()?;
        if code != 0 {
            bail!(failure("cancelled", nakar_language::t("Printing canceled")));
        }
        if let Some(v) = res.get("token")
            && let Ok(t) = u32::try_from(v)
        {
            print_token = t;
        }
    }

    // 2. Print also waiting for its Response before dropping the connection
    let tok2 = format!("nakar_prt_{}_{}", std::process::id(), now_ms());
    let req2_path = format!("/org/freedesktop/portal/desktop/request/{sender_clean}/{tok2}");
    let req2_proxy = Proxy::new(
        &conn,
        "org.freedesktop.portal.Desktop",
        req2_path.as_str(),
        "org.freedesktop.portal.Request",
    )?;
    let mut sig2 = req2_proxy.receive_signal("Response")?;

    let file = fs::File::open(pdf_path)?;
    let owned: OwnedFd = file.into();
    let mut opts2: HashMap<&str, Value<'_>> = HashMap::new();
    opts2.insert("handle_token", Value::from(tok2.as_str()));
    if print_token != 0 {
        opts2.insert("token", Value::from(print_token));
    }
    let _: OwnedObjectPath = proxy.call("Print", &("", title, Fd::from(owned.as_fd()), opts2))?;

    if let Some(sig) = sig2.next() {
        let (code, _): (u32, HashMap<String, zbus::zvariant::OwnedValue>) =
            sig.body().deserialize()?;
        if code != 0 {
            bail!(failure("cancelled", nakar_language::t("Printing canceled")));
        }
    }
    Ok(())
}

/// Subcommand `nakar documents join`: reads `{files:[…], to:"…"}` from stdin and joins PDFs and images.
pub fn cmd_join() -> i32 {
    let mut line = String::new();
    if io::stdin().read_line(&mut line).is_err() {
        let _ = emit(
            json!({"ok": false, "code": "input", "error": nakar_language::t("Missing JSON input")}),
        );
        return 1;
    }
    let Ok(v) = serde_json::from_str::<V>(line.trim()) else {
        let _ =
            emit(json!({"ok": false, "code": "input", "error": nakar_language::t("Invalid JSON")}));
        return 1;
    };

    let mut err_path: Option<PathBuf> = None;
    let res = (|| -> Result<V> {
        let files: Vec<PathBuf> = v["files"]
            .as_array()
            .ok_or_else(|| failure("input", nakar_language::t("Missing file list")))?
            .iter()
            .filter_map(|x| x.as_str().map(PathBuf::from))
            .collect();
        ensure!(
            files.len() >= 2 || v["alone"] == true && files.len() == 1,
            failure(
                "input",
                nakar_language::t("At least two files are required")
            )
        );
        let to_s = v["to"].as_str().unwrap_or("");
        ensure!(
            !to_s.is_empty(),
            failure("input", nakar_language::t("Missing export path"))
        );

        let api = PdfiumApi::load()?;
        let out_doc = unsafe { (api.create_doc)() };
        ensure!(
            !out_doc.is_null(),
            failure("damaged", nakar_language::t("Could not create merged PDF"))
        );

        let mut total_pages = 0usize;
        for f in &files {
            if !f.is_file() {
                unsafe { (api.close_doc)(out_doc) };
                err_path = Some(f.clone());
                bail!(failure(
                    "missing",
                    nakar_language::tr!("{path} not found", path = f.display())
                ));
            }
            if has_header_pdf(f) {
                let c_p = CString::new(f.as_os_str().as_encoded_bytes())?;
                let src = unsafe { (api.load_doc)(c_p.as_ptr(), ptr::null()) };
                if src.is_null() {
                    let last = unsafe { (api.last_error)() };
                    unsafe { (api.close_doc)(out_doc) };
                    err_path = Some(f.clone());
                    if last == 4 {
                        bail!(failure(
                            "password",
                            nakar_language::tr!(
                                "{path} is protected with a password",
                                path = f.display()
                            )
                        ));
                    }
                    bail!(failure(
                        "damaged",
                        nakar_language::tr!("Couldn't open {name}", name = f.display())
                    ));
                }
                let cnt = unsafe { (api.page_count)(src) }.max(0) as usize;
                let idx: Vec<c_int> = (0..cnt as c_int).collect();
                let ok = unsafe {
                    (api.import_pages_by_index)(
                        out_doc,
                        src,
                        idx.as_ptr(),
                        idx.len() as c_ulong,
                        total_pages as c_int,
                    )
                };
                unsafe { (api.close_doc)(src) };
                if ok == 0 {
                    unsafe { (api.close_doc)(out_doc) };
                    err_path = Some(f.clone());
                    bail!(failure(
                        "damaged",
                        nakar_language::tr!("Error merging {path}", path = f.display())
                    ));
                }
                total_pages += cnt;
            } else {
                if let Err(e) = edit::insert_image_in_doc(&api, out_doc, total_pages, f) {
                    unsafe { (api.close_doc)(out_doc) };
                    err_path = Some(f.clone());
                    return Err(e);
                }
                total_pages += 1;
            }
        }

        let bytes = api.save_doc_bytes(out_doc);
        unsafe { (api.close_doc)(out_doc) };
        let final_p = write_atomic(Path::new(to_s), &bytes?, true)?;
        Ok(json!({"path": final_p, "pages": total_pages}))
    })();

    let mut out = pack(res, None);
    let ok = out["ok"] == true;
    if !ok && let Some(p) = err_path {
        out["path"] = json!(p);
    }
    let _ = emit(out);
    if ok { 0 } else { 1 }
}

fn insert_text_png(mut png: Vec<u8>, uri: &str, mtime_secs: i64) -> Result<Vec<u8>> {
    ensure!(
        png.starts_with(b"\x89PNG\r\n\x1a\n") && png.len() > 33,
        failure("damaged", nakar_language::t("Invalid PNG"))
    );
    let mut extra = Vec::new();
    let mt_s = mtime_secs.to_string();
    for (k, v) in [
        ("Thumb::URI", uri),
        ("Thumb::MTime", mt_s.as_str()),
        ("Software", "NakarOS"),
    ] {
        let mut chunk = format!("tEXt{k}\0").into_bytes();
        chunk.extend_from_slice(v.as_bytes());
        let data_len = (chunk.len() - 4) as u32;
        let mut crc = flate2::Crc::new();
        crc.update(&chunk);
        extra.extend_from_slice(&data_len.to_be_bytes());
        extra.extend_from_slice(&chunk);
        extra.extend_from_slice(&crc.sum().to_be_bytes());
    }
    png.splice(33..33, extra);
    Ok(png)
}

/// Subcommand `nakar documents cover PATH SIDE [--a DEST.png]`:
/// generates the cover of the 1st page with PDFium (SIDE = longest side).
pub fn cmd_cover(path: &Path, side: u32, dest: Option<&Path>) -> i32 {
    let res = (|| -> Result<V> {
        ensure!(
            path.is_file(),
            failure("missing", nakar_language::t("File not found"))
        );
        ensure!(
            has_header_pdf(path),
            failure("format", nakar_language::t("The file is not a PDF"))
        );
        let real = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        let meta = fs::metadata(&real)?;
        let mtime_secs = meta.mtime();

        let encoded =
            percent_encoding::percent_encode(real.as_os_str().as_encoded_bytes(), TRASH_PATH_SET)
                .to_string();
        let uri = format!("file://{encoded}");

        let (dst, is_cache) = if let Some(d) = dest {
            (d.to_path_buf(), false)
        } else {
            let key = format!("{:x}.png", md5::compute(uri.as_bytes()));
            let cache = env::var_os("XDG_CACHE_HOME")
                .filter(|s| !s.is_empty())
                .map(PathBuf::from)
                .unwrap_or_else(|| home_dir().join(".cache"));
            let bucket = match side {
                0..=128 => "normal",
                129..=256 => "large",
                257..=512 => "x-large",
                _ => "xx-large",
            };
            let dir = cache.join("thumbnails").join(bucket);
            let cand = dir.join(&key);
            if let Ok(dm) = fs::metadata(&cand)
                && dm.is_file()
                && dm.len() > 0
                && dm.mtime() >= mtime_secs
            {
                return Ok(json!({"ok": true, "path": cand, "cached": true}));
            }
            (cand, true)
        };

        let api = PdfiumApi::load()?;
        let (doc, info) = PdfDoc::open(&api, &real, real.clone(), None, false)?;
        ensure!(
            doc.pages > 0,
            failure("damaged", nakar_language::t("The PDF has no pages"))
        );
        let signed = info["signed"].as_bool().unwrap_or(false);

        let [pw, ph] = doc.sizes.first().copied().unwrap_or([595.0, 842.0]);
        let cap = if is_cache { 1024 } else { 4096 };
        let max_side = f64::from(side.clamp(32, cap));
        let (w_req, h_req) = if pw >= ph {
            let w = max_side.round() as u32;
            let h = ((max_side * ph / pw.max(1.0)).round() as u32).clamp(16, cap);
            (w, h)
        } else {
            let h = max_side.round() as u32;
            let w = ((max_side * pw / ph.max(1.0)).round() as u32).clamp(16, cap);
            (w, h)
        };

        let (rw, rh, stride, bgra) = doc.render_bgra(0, w_req, Some(h_req), None, false)?;
        let mut rgb = Vec::with_capacity((rw as usize) * (rh as usize) * 3);
        for y in 0..rh as usize {
            let row = &bgra[y * (stride as usize)..y * (stride as usize) + (rw as usize) * 4];
            for px in row.as_chunks::<4>().0 {
                rgb.push(px[2]);
                rgb.push(px[1]);
                rgb.push(px[0]);
            }
        }
        let img = image::RgbImage::from_raw(rw, rh, rgb)
            .ok_or_else(|| failure("damaged", nakar_language::t("Could not build thumbnail")))?;
        let mut png_buf = Vec::new();
        img.write_to(&mut io::Cursor::new(&mut png_buf), image::ImageFormat::Png)
            .map_err(|_| {
                failure(
                    "damaged",
                    nakar_language::t("Could not encode PNG thumbnail"),
                )
            })?;

        if is_cache {
            let png_final = insert_text_png(png_buf, &uri, mtime_secs)?;
            let dir = dst.parent().unwrap_or(Path::new("."));
            fs::create_dir_all(dir)?;
            let _ = fs::set_permissions(dir, fs::Permissions::from_mode(0o700));
            let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
            let _ = fs::set_permissions(tmp.path(), fs::Permissions::from_mode(0o600));
            tmp.write_all(&png_final)?;
            tmp.as_file().sync_all()?;
            tmp.persist(&dst)?;
            Ok(json!({
                "ok": true,
                "path": dst,
                "pages": doc.pages,
                "signed": signed,
                "cached": false,
            }))
        } else {
            let final_p = write_atomic(&dst, &png_buf, true)?;
            Ok(json!({
                "ok": true,
                "path": final_p,
                "pages": doc.pages,
                "signed": signed,
            }))
        }
    })();

    match res {
        Ok(v) => {
            let _ = emit(v);
            0
        }
        Err(e) => {
            let _ = emit(pack(Err(e), None));
            1
        }
    }
}

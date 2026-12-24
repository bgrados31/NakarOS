//! Annotations (`marks`), atomic editing (`change`), undo/redo, and draft recovery.
use super::{
    draft,
    pdfium::{
        Annot, FPDF_BITMAP_BGRA, FsPointF, FsQuadPointsF, FsRectF, PageObj, PdfDoc,
        str_a_utf16_nul, utf16_a_string,
    },
    *,
};
use std::{
    collections::BTreeSet,
    ffi::{CString, c_float, c_int, c_ulong},
    os::fd::AsRawFd,
    ptr,
};

const ANNOT_TEXT: c_int = 1;
const ANNOT_LINK: c_int = 2;
const ANNOT_FREETEXT: c_int = 3;
const ANNOT_LINE: c_int = 4;
const ANNOT_SQUARE: c_int = 5;
const ANNOT_CIRCLE: c_int = 6;
const ANNOT_POLYGON: c_int = 7;
const ANNOT_POLYLINE: c_int = 8;
const ANNOT_HIGHLIGHT: c_int = 9;
const ANNOT_UNDERLINE: c_int = 10;
const ANNOT_SQUIGGLY: c_int = 11;
const ANNOT_STRIKEOUT: c_int = 12;
const ANNOT_STAMP: c_int = 13;
const ANNOT_INK: c_int = 15;
const ANNOT_POPUP: c_int = 16;
const ANNOT_WIDGET: c_int = 20;

const ANNOT_FLAG_PRINT: c_int = 4;

fn parse_color(hex: &str, default: (u8, u8, u8)) -> (u8, u8, u8) {
    let s = hex.trim().trim_start_matches('#');
    if s.len() == 6
        && let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&s[0..2], 16),
            u8::from_str_radix(&s[2..4], 16),
            u8::from_str_radix(&s[4..6], 16),
        )
    {
        return (r, g, b);
    }
    if s.len() == 8
        && let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&s[2..4], 16),
            u8::from_str_radix(&s[4..6], 16),
            u8::from_str_radix(&s[6..8], 16),
        )
    {
        return (r, g, b);
    }
    default
}

fn color_a_hex(r: u32, g: u32, b: u32) -> String {
    format!("#{:02x}{:02x}{:02x}", r & 0xFF, g & 0xFF, b & 0xFF)
}

fn es_hex_color(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 7 && b[0] == b'#' && b[1..].iter().all(u8::is_ascii_hexdigit)
}

fn group_is_structural(grp: &[V]) -> bool {
    grp.iter().any(|op| {
        matches!(
            op["op"].as_str().unwrap_or(""),
            "rotate" | "remove" | "sort" | "duplicate" | "white" | "insert"
        )
    })
}

/// Orthonormal basis (right, up) in PDF space for the page rotation (0, 90, 180, 270°).
fn base_rotation(rot: c_int) -> ((f64, f64), (f64, f64)) {
    match rot.rem_euclid(4) {
        1 => ((0.0, -1.0), (1.0, 0.0)),
        2 => ((-1.0, 0.0), (0.0, -1.0)),
        3 => ((0.0, 1.0), (-1.0, 0.0)),
        _ => ((1.0, 0.0), (0.0, 1.0)),
    }
}

fn current_user() -> String {
    env::var("USER").unwrap_or_else(|_| "NakarOS".to_string())
}

fn pdf_date_now() -> String {
    let mut t: libc::time_t = 0;
    unsafe { libc::time(&mut t) };
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    unsafe { libc::gmtime_r(&t, &mut tm) };
    format!(
        "D:{:04}{:02}{:02}{:02}{:02}{:02}Z",
        tm.tm_year + 1900,
        tm.tm_mon + 1,
        tm.tm_mday,
        tm.tm_hour,
        tm.tm_min,
        tm.tm_sec
    )
}

/// Parses a PDF date (`D:YYYYMMDDHHmmSS...`) into Unix milliseconds (0 if unrecognized).
fn parse_pdf_date(s: &str) -> i64 {
    let t = s.trim().strip_prefix("D:").unwrap_or(s.trim());
    if t.len() < 8 || !t.as_bytes()[..8].iter().all(u8::is_ascii_digit) {
        return 0;
    }
    let y: i32 = t[0..4].parse().unwrap_or(1970);
    let m: i32 = t[4..6].parse().unwrap_or(1);
    let d: i32 = t[6..8].parse().unwrap_or(1);
    let hh: i32 = t.get(8..10).and_then(|x| x.parse().ok()).unwrap_or(0);
    let mm: i32 = t.get(10..12).and_then(|x| x.parse().ok()).unwrap_or(0);
    let ss: i32 = t.get(12..14).and_then(|x| x.parse().ok()).unwrap_or(0);
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    tm.tm_year = y - 1900;
    tm.tm_mon = m - 1;
    tm.tm_mday = d;
    tm.tm_hour = hh;
    tm.tm_min = mm;
    tm.tm_sec = ss;
    let secs = unsafe { libc::timegm(&mut tm) };
    if secs < 0 {
        0
    } else {
        secs.saturating_mul(1000)
    }
}

fn extract_box(v: &V) -> Option<[f64; 4]> {
    let a = v.as_array()?;
    if a.len() != 4 {
        return None;
    }
    Some([
        a[0].as_f64()?,
        a[1].as_f64()?,
        a[2].as_f64()?,
        a[3].as_f64()?,
    ])
}

impl PdfDoc<'_> {
    fn annot_get_str(&self, annot: Annot, key: &str) -> String {
        let Ok(ck) = CString::new(key) else {
            return String::new();
        };
        let len =
            unsafe { (self.api.annot_get_str)(annot, ck.as_ptr(), ptr::null_mut(), 0) } as usize;
        if !(2..=1_048_576).contains(&len) {
            return String::new();
        }
        let mut buf = vec![0u16; len / 2 + 1];
        unsafe {
            (self.api.annot_get_str)(annot, ck.as_ptr(), buf.as_mut_ptr(), len as c_ulong);
        }
        utf16_a_string(&buf)
    }

    fn annot_set_str(&self, annot: Annot, key: &str, val: &str) {
        if let Ok(ck) = CString::new(key) {
            let u16v = str_a_utf16_nul(val);
            unsafe {
                (self.api.annot_set_str)(annot, ck.as_ptr(), u16v.as_ptr());
            }
        }
    }

    fn field_str(
        &self,
        f: unsafe extern "C" fn(super::pdfium::FormHandle, Annot, *mut u16, c_ulong) -> c_ulong,
        annot: Annot,
    ) -> String {
        if self.form.is_null() {
            return String::new();
        }
        let len = unsafe { f(self.form, annot, ptr::null_mut(), 0) } as usize;
        if !(2..=1_048_576).contains(&len) {
            return String::new();
        }
        let mut buf = vec![0u16; len / 2 + 1];
        unsafe { f(self.form, annot, buf.as_mut_ptr(), len as c_ulong) };
        utf16_a_string(&buf)
    }

    fn read_annot_color(&self, annot: Annot) -> Option<String> {
        let mine = self.annot_get_str(annot, "NakarColor");
        if es_hex_color(&mine) {
            return Some(mine.to_ascii_lowercase());
        }
        let (mut r, mut g, mut b, mut a) = (0u32, 0u32, 0u32, 0u32);
        let has_color = unsafe {
            (self.api.annot_get_color)(annot, 0, &mut r, &mut g, &mut b, &mut a) != 0
                || (self.api.annot_get_color)(annot, 1, &mut r, &mut g, &mut b, &mut a) != 0
        };
        if has_color {
            return Some(color_a_hex(r, g, b));
        }
        let oc = unsafe { (self.api.annot_obj_count)(annot) }.max(0);
        for oi in 0..oc {
            let obj = unsafe { (self.api.annot_obj_get)(annot, oi) };
            if obj.is_null() {
                continue;
            }
            if unsafe { (self.api.obj_get_stroke)(obj, &mut r, &mut g, &mut b, &mut a) } != 0
                && a > 0
            {
                return Some(color_a_hex(r, g, b));
            }
            if unsafe { (self.api.obj_get_fill)(obj, &mut r, &mut g, &mut b, &mut a) } != 0 && a > 0
            {
                return Some(color_a_hex(r, g, b));
            }
        }
        None
    }

    fn next_id(&mut self, prefix: &str) -> String {
        self.op_seq += 1;
        format!("nakar-{prefix}-{}", self.op_seq)
    }

    pub fn marks(&mut self) -> Result<V> {
        let mut notes = Vec::new();
        let mut fields = Vec::new();
        let me = current_user();
        self.annot_pages.clear();

        for pi in 0..self.pages {
            let page = unsafe { (self.api.load_page)(self.doc, pi as c_int) };
            if page.is_null() {
                continue;
            }
            if !self.form.is_null() {
                unsafe { (self.api.form_after_load)(page, self.form) };
            }
            let count = unsafe { (self.api.annot_count)(page) }.max(0);
            for ai in 0..count {
                let annot = unsafe { (self.api.annot_get)(page, ai) };
                if annot.is_null() {
                    continue;
                }
                let sub = unsafe { (self.api.annot_subtype)(annot) };
                if sub == ANNOT_POPUP {
                    unsafe { (self.api.annot_close)(annot) };
                    continue;
                }

                let mut rect = FsRectF::default();
                unsafe { (self.api.annot_get_rect)(annot, &mut rect) };
                let box_n = self.pdf_rect_a_norm(page, rect);

                if sub == ANNOT_WIDGET {
                    if !self.form.is_null() {
                        let ftype = unsafe { (self.api.annot_field_type)(self.form, annot) };
                        let type_str = match ftype {
                            2 => "check",
                            3 => "radio",
                            4 => "combo",
                            5 => "list",
                            6 => "text",
                            7 => "sign",
                            _ => "",
                        };
                        if !type_str.is_empty() {
                            let mut id = self.annot_get_str(annot, "NM");
                            if id.is_empty() {
                                id = format!("nakar-f-{pi}-{ai}");
                                self.annot_set_str(annot, "NM", &id);
                            }
                            self.annot_pages.insert(id.clone(), pi);
                            let name = self.field_str(self.api.annot_field_name, annot);
                            let label = self.field_str(self.api.annot_field_alt, annot);
                            let flags = unsafe { (self.api.annot_field_flags)(self.form, annot) };
                            let read_only = (flags & 1) != 0;
                            let multiline = (flags & (1 << 12)) != 0;
                            let mut max_f = 0.0f32;
                            let max_len = if let Ok(ck) = CString::new("MaxLen")
                                && unsafe {
                                    (self.api.annot_get_num)(annot, ck.as_ptr(), &mut max_f)
                                } != 0
                            {
                                max_f.max(0.0) as i32
                            } else {
                                0
                            };

                            let mut options = Vec::new();
                            if type_str == "combo" || type_str == "list" {
                                let oc =
                                    unsafe { (self.api.annot_opt_count)(self.form, annot) }.max(0);
                                for oi in 0..oc {
                                    let len = unsafe {
                                        (self.api.annot_opt_label)(
                                            self.form,
                                            annot,
                                            oi,
                                            ptr::null_mut(),
                                            0,
                                        )
                                    } as usize;
                                    if (2..4096).contains(&len) {
                                        let mut buf = vec![0u16; len / 2 + 1];
                                        unsafe {
                                            (self.api.annot_opt_label)(
                                                self.form,
                                                annot,
                                                oi,
                                                buf.as_mut_ptr(),
                                                len as c_ulong,
                                            );
                                        }
                                        options.push(utf16_a_string(&buf));
                                    }
                                }
                            }

                            let value = match type_str {
                                "check" | "radio" => {
                                    json!(
                                        unsafe { (self.api.annot_is_checked)(self.form, annot) }
                                            != 0
                                    )
                                }
                                _ => json!(self.field_str(self.api.annot_field_val, annot)),
                            };

                            fields.push(json!({
                                "id": id,
                                "page": pi,
                                "type": type_str,
                                "name": name,
                                "label": label,
                                "box": box_n,
                                "value": value,
                                "options": options,
                                "multiline": multiline,
                                "readOnly": read_only,
                                "max": max_len,
                            }));
                        }
                    }
                    unsafe { (self.api.annot_close)(annot) };
                    continue;
                }

                let mut id = self.annot_get_str(annot, "NM");
                if id.is_empty() {
                    id = format!("nakar-a-{pi}-{ai}");
                    self.annot_set_str(annot, "NM", &id);
                }
                self.annot_pages.insert(id.clone(), pi);
                let subj = self.annot_get_str(annot, "Subj");
                let ntype = match sub {
                    ANNOT_TEXT => "note",
                    ANNOT_LINK => "link",
                    ANNOT_FREETEXT => "text",
                    ANNOT_LINE | ANNOT_SQUARE | ANNOT_CIRCLE | ANNOT_POLYGON | ANNOT_POLYLINE => {
                        "shape"
                    }
                    ANNOT_HIGHLIGHT => "highlight",
                    ANNOT_UNDERLINE => "underline",
                    ANNOT_SQUIGGLY => "squiggly",
                    ANNOT_STRIKEOUT => "strike",
                    ANNOT_INK => "ink",
                    ANNOT_STAMP => match subj.as_str() {
                        "nakar-text" => "text",
                        "nakar-image" => "image",
                        "nakar-shape" => "shape",
                        "nakar-note" => "note",
                        _ => "stamp",
                    },
                    _ => "other",
                };

                let color = self.read_annot_color(annot);

                let text = self.annot_get_str(annot, "Contents");
                let author = self.annot_get_str(annot, "T");
                let date = parse_pdf_date(&self.annot_get_str(annot, "M"));
                let mine = id.starts_with("nakar-") || (!author.is_empty() && author == me);

                let mut item = json!({
                    "id": id,
                    "page": pi,
                    "type": ntype,
                    "box": box_n,
                    "text": text,
                    "author": author,
                    "date": date,
                    "mine": mine,
                });
                if let Some(col) = color {
                    item["color"] = json!(col);
                }

                if matches!(
                    sub,
                    ANNOT_HIGHLIGHT | ANNOT_UNDERLINE | ANNOT_SQUIGGLY | ANNOT_STRIKEOUT
                ) {
                    let qc = unsafe { (self.api.annot_count_quads)(annot) };
                    let mut boxes = Vec::with_capacity(qc);
                    for qi in 0..qc {
                        let mut q = FsQuadPointsF::default();
                        if unsafe { (self.api.annot_get_quad)(annot, qi, &mut q) } != 0 {
                            let qr = FsRectF {
                                left: q.x1.min(q.x2).min(q.x3).min(q.x4),
                                right: q.x1.max(q.x2).max(q.x3).max(q.x4),
                                bottom: q.y1.min(q.y2).min(q.y3).min(q.y4),
                                top: q.y1.max(q.y2).max(q.y3).max(q.y4),
                            };
                            boxes.push(self.pdf_rect_a_norm(page, qr));
                        }
                    }
                    if !boxes.is_empty() {
                        item["boxes"] = json!(boxes);
                    }
                } else if sub == ANNOT_INK {
                    let ic = unsafe { (self.api.annot_ink_count)(annot) };
                    let mut strokes = Vec::new();
                    for ii in 0..ic {
                        let plen =
                            unsafe { (self.api.annot_ink_path)(annot, ii, ptr::null_mut(), 0) };
                        if plen > 0 && plen < 100_000 {
                            let mut pts = vec![FsPointF::default(); plen];
                            unsafe { (self.api.annot_ink_path)(annot, ii, pts.as_mut_ptr(), plen) };
                            let mut flat = Vec::with_capacity(plen * 2);
                            for p in pts {
                                let (nx, ny) =
                                    self.pdf_a_norm(page, f64::from(p.x), f64::from(p.y));
                                flat.push(nx);
                                flat.push(ny);
                            }
                            strokes.push(flat);
                        }
                    }
                    if !strokes.is_empty() {
                        item["strokes"] = json!(strokes);
                    }
                }

                notes.push(item);
                unsafe { (self.api.annot_close)(annot) };
            }
            if !self.form.is_null() {
                unsafe { (self.api.form_before_close)(page, self.form) };
            }
            unsafe { (self.api.close_page)(page) };
        }

        Ok(json!({"notes": notes, "fields": fields}))
    }

    /// Copies `image`/`insert` files into the private session folder so
    /// undo/redo does not fail if the user deletes or changes the original file.
    fn freeze_assets(&mut self, ops: &mut [V]) -> Result<()> {
        for op in ops {
            let kind = op["op"].as_str().unwrap_or("");
            if (kind == "image" || kind == "insert")
                && let Some(p_str) = op["path"].as_str()
            {
                let src = Path::new(p_str);
                if !src.is_file() {
                    continue;
                }
                if let Some(ref td) = self.session_assets
                    && src.starts_with(td.path())
                {
                    continue;
                }
                let dir = match self.session_assets {
                    Some(ref td) => td.path().to_path_buf(),
                    None => {
                        let td = tempfile::tempdir()?;
                        let _ = fs::set_permissions(td.path(), fs::Permissions::from_mode(0o700));
                        let p = td.path().to_path_buf();
                        self.session_assets = Some(td);
                        p
                    }
                };
                let ext = src
                    .extension()
                    .and_then(|e| e.to_str())
                    .filter(|e| !e.is_empty() && e.len() <= 8)
                    .unwrap_or("bin");
                let digest = format!("{:x}", md5::compute(format!("{}:{p_str}", now_ms())));
                let dst = dir.join(format!("asset_{digest}.{ext}"));
                fs::copy(src, &dst)?;
                let _ = fs::set_permissions(&dst, fs::Permissions::from_mode(0o600));
                op["path"] = json!(dst);
            }
        }
        Ok(())
    }

    pub fn change(&mut self, mut ops: Vec<V>) -> Result<V> {
        ensure!(
            self.can_edit,
            failure(
                "perm",
                nakar_language::t("This document does not allow changes")
            )
        );
        self.freeze_assets(&mut ops)?;
        let old_sizes = self.sizes.clone();
        let old_seq = self.op_seq;
        let mut changed = BTreeSet::new();
        let mut structural = false;

        for op in &ops {
            match self.apply_op(op, &mut changed, &mut structural) {
                Ok(()) => {}
                Err(e) => {
                    // All or nothing: restore the previous state by reapplying the confirmed history.
                    self.op_seq = old_seq;
                    let _ = self.reload_and_reapply();
                    return Err(e);
                }
            }
        }

        // If undone below the last save and now branching, the saved point is unreachable.
        if self.saved_at.is_some_and(|s| self.history.len() < s) {
            self.saved_at = None;
        }
        self.history.push(ops);
        self.redo_stack.clear();
        self.save_current_draft();

        self.refresh_sizes();
        let changed_vec: Vec<usize> = changed.into_iter().filter(|&p| p < self.pages).collect();
        let mut resp = json!({
            "changed": changed_vec,
            "undo": self.can_undo(),
            "redo": self.can_redo(),
            "dirty": self.is_dirty(),
            "pages": self.pages,
        });
        if structural || self.sizes != old_sizes {
            resp["sizes"] = json!(self.sizes);
        }
        Ok(resp)
    }

    pub fn undo(&mut self) -> Result<V> {
        let Some(last) = self.history.pop() else {
            return Ok(json!({
                "changed": [],
                "undo": false,
                "redo": self.can_redo(),
                "dirty": self.is_dirty(),
                "pages": self.pages,
            }));
        };
        let old_sizes = self.sizes.clone();
        let structural = group_is_structural(&last);
        self.redo_stack.push(last);
        self.reload_and_reapply()?;
        self.save_current_draft();

        let all_pages: Vec<usize> = (0..self.pages).collect();
        let mut resp = json!({
            "changed": all_pages,
            "undo": self.can_undo(),
            "redo": self.can_redo(),
            "dirty": self.is_dirty(),
            "pages": self.pages,
        });
        if structural || self.sizes != old_sizes {
            resp["sizes"] = json!(self.sizes);
        }
        Ok(resp)
    }

    pub fn redo(&mut self) -> Result<V> {
        let Some(grp) = self.redo_stack.pop() else {
            return Ok(json!({
                "changed": [],
                "undo": self.can_undo(),
                "redo": false,
                "dirty": self.is_dirty(),
                "pages": self.pages,
            }));
        };
        let old_sizes = self.sizes.clone();
        let mut changed = BTreeSet::new();
        let mut structural = group_is_structural(&grp);
        for op in &grp {
            if let Err(e) = self.apply_op(op, &mut changed, &mut structural) {
                self.redo_stack.push(grp);
                let _ = self.reload_and_reapply();
                return Err(e);
            }
        }
        self.history.push(grp);
        self.save_current_draft();
        self.refresh_sizes();

        let changed_vec: Vec<usize> = changed.into_iter().filter(|&p| p < self.pages).collect();
        let mut resp = json!({
            "changed": changed_vec,
            "undo": self.can_undo(),
            "redo": self.can_redo(),
            "dirty": self.is_dirty(),
            "pages": self.pages,
        });
        if structural || self.sizes != old_sizes {
            resp["sizes"] = json!(self.sizes);
        }
        Ok(resp)
    }

    pub(crate) fn reload_and_reapply(&mut self) -> Result<()> {
        let fd_path = format!("/proc/self/fd/{}", self.base_file.as_raw_fd());
        let c_path = CString::new(fd_path)?;
        let c_pw = self.password.as_deref().and_then(|s| CString::new(s).ok());
        let doc = unsafe {
            (self.api.load_doc)(
                c_path.as_ptr(),
                c_pw.as_ref().map_or(ptr::null(), |s| s.as_ptr()),
            )
        };
        ensure!(
            !doc.is_null(),
            failure(
                "damaged",
                nakar_language::t("Could not reopen base document")
            )
        );
        self.replace_doc(doc);
        self.annot_pages.clear();
        self.op_seq = 0;

        let groups = self.history.clone();
        let mut dummy_changed = BTreeSet::new();
        let mut dummy_struct = false;
        for grp in &groups {
            for op in grp {
                self.apply_op(op, &mut dummy_changed, &mut dummy_struct)?;
            }
        }
        self.refresh_sizes();
        Ok(())
    }

    pub fn save_current_draft(&self) {
        if self.office {
            return;
        }
        if !self.is_dirty() {
            draft::delete(&self.source_path);
            return;
        }
        match self.saved_at {
            Some(s) if self.history.len() >= s => {
                // The file on disk already contains 0..s; the draft only stores what came after.
                draft::save(
                    &self.source_path,
                    self.base_size,
                    self.base_mtime,
                    &self.history[s..],
                    &[],
                    None,
                );
            }
            _ => {
                // Undone further back than what is saved on disk: save a copy of the base document.
                draft::save(
                    &self.source_path,
                    self.base_size,
                    self.base_mtime,
                    &self.history,
                    &self.redo_stack,
                    Some(&self.base_file),
                );
            }
        }
    }

    pub fn attempt_recover_draft(&mut self) -> Option<usize> {
        if self.office || !self.can_edit {
            return None;
        }
        let b = draft::load(&self.source_path)?;
        if b.size != self.base_size || b.mtime != self.base_mtime {
            draft::setaside(&self.source_path);
            return None;
        }
        if b.groups.is_empty() && !b.has_base {
            draft::delete(&self.source_path);
            return None;
        }
        if b.has_base {
            let bp = draft::path_base(&self.source_path);
            let Ok(bf) = fs::File::open(&bp) else {
                draft::setaside(&self.source_path);
                return None;
            };
            self.base_file = bf;
            self.saved_at = None;
        }
        let n = b.groups.len().max(usize::from(b.has_base));
        self.history = b.groups;
        self.redo_stack = b.redo;
        if self.reload_and_reapply().is_err() {
            self.history.clear();
            self.redo_stack.clear();
            self.saved_at = Some(0);
            draft::setaside(&self.source_path);
            let _ = self.reload_and_reapply();
            return None;
        }
        Some(n)
    }

    pub fn forget_draft(&mut self) {
        draft::delete(&self.source_path);
        self.saved_at = Some(self.history.len());
    }

    fn search_annot_in_page(&self, pi: usize, id: &str) -> Option<c_int> {
        if pi >= self.pages {
            return None;
        }
        let page = unsafe { (self.api.load_page)(self.doc, pi as c_int) };
        if page.is_null() {
            return None;
        }
        let count = unsafe { (self.api.annot_count)(page) }.max(0);
        for ai in 0..count {
            let annot = unsafe { (self.api.annot_get)(page, ai) };
            if annot.is_null() {
                continue;
            }
            let nm = self.annot_get_str(annot, "NM");
            unsafe { (self.api.annot_close)(annot) };
            if nm == id {
                unsafe { (self.api.close_page)(page) };
                return Some(ai);
            }
        }
        unsafe { (self.api.close_page)(page) };
        None
    }

    fn find_annot(&mut self, id: &str, hint_page: Option<usize>) -> Option<(usize, c_int)> {
        if let Some(hp) = hint_page
            && let Some(ai) = self.search_annot_in_page(hp, id)
        {
            self.annot_pages.insert(id.to_string(), hp);
            return Some((hp, ai));
        }
        if let Some(&mp) = self.annot_pages.get(id)
            && Some(mp) != hint_page
            && let Some(ai) = self.search_annot_in_page(mp, id)
        {
            return Some((mp, ai));
        }
        for pi in 0..self.pages {
            if Some(pi) == hint_page || self.annot_pages.get(id) == Some(&pi) {
                continue;
            }
            if let Some(ai) = self.search_annot_in_page(pi, id) {
                self.annot_pages.insert(id.to_string(), pi);
                return Some((pi, ai));
            }
        }
        None
    }

    fn apply_op(
        &mut self,
        op: &V,
        changed: &mut BTreeSet<usize>,
        structural: &mut bool,
    ) -> Result<()> {
        let kind = op["op"].as_str().unwrap_or("");
        match kind {
            "highlight" => self.op_highlight(op, changed),
            "note" => self.op_note(op, changed),
            "text" => self.op_text(op, changed),
            "stroke" => self.op_stroke(op, changed),
            "image" => self.op_image(op, changed),
            "shape" => self.op_shape(op, changed),
            "relocate" => self.op_relocate(op, changed),
            "edit" => self.op_edit(op, changed),
            "delete" => self.op_delete(op, changed),
            "field" => self.op_field(op, changed),
            "rotate" => self.op_rotate(op, changed, structural),
            "remove" => self.op_remove(op, structural),
            "sort" => self.op_sort(op, structural),
            "duplicate" => self.op_duplicate(op, structural),
            "white" => self.op_white(op, structural),
            "insert" => self.op_insert(op, structural),
            _ => bail!(failure(
                "input",
                nakar_language::tr!("Unknown operation: {kind}", kind = kind)
            )),
        }
    }

    fn op_highlight(&mut self, op: &V, changed: &mut BTreeSet<usize>) -> Result<()> {
        let pi = op["page"].as_u64().unwrap_or(usize::MAX as u64) as usize;
        ensure!(
            pi < self.pages,
            failure("input", nakar_language::t("Page out of range"))
        );
        let boxes_v = op["boxes"]
            .as_array()
            .ok_or_else(|| failure("input", nakar_language::t("Missing highlight bounds")))?;
        ensure!(
            !boxes_v.is_empty(),
            failure("input", nakar_language::t("No highlight bounds"))
        );

        let sub = match op["kind"].as_str().unwrap_or("highlight") {
            "underline" => ANNOT_UNDERLINE,
            "strike" => ANNOT_STRIKEOUT,
            _ => ANNOT_HIGHLIGHT,
        };
        let (r, g, b) = parse_color(op["color"].as_str().unwrap_or("#ffd84a"), (255, 216, 74));
        let alpha = if sub == ANNOT_HIGHLIGHT { 115 } else { 255 };
        let id = self.next_id("hl");

        let page = unsafe { (self.api.load_page)(self.doc, pi as c_int) };
        ensure!(
            !page.is_null(),
            failure("damaged", nakar_language::t("Could not load page"))
        );
        let annot = unsafe { (self.api.annot_create)(page, sub) };
        if annot.is_null() {
            unsafe { (self.api.close_page)(page) };
            bail!(failure(
                "damaged",
                nakar_language::t("Could not create highlight")
            ));
        }

        let mut union = FsRectF {
            left: f32::INFINITY,
            bottom: f32::INFINITY,
            right: f32::NEG_INFINITY,
            top: f32::NEG_INFINITY,
        };
        for bv in boxes_v {
            let Some(bx) = extract_box(bv) else { continue };
            let rect = self.norm_box_a_rect(page, bx);
            union.left = union.left.min(rect.left);
            union.bottom = union.bottom.min(rect.bottom);
            union.right = union.right.max(rect.right);
            union.top = union.top.max(rect.top);
            let q = FsQuadPointsF {
                x1: rect.left,
                y1: rect.top,
                x2: rect.right,
                y2: rect.top,
                x3: rect.left,
                y3: rect.bottom,
                x4: rect.right,
                y4: rect.bottom,
            };
            unsafe { (self.api.annot_append_quad)(annot, &q) };
        }
        unsafe {
            (self.api.annot_set_rect)(annot, &union);
            (self.api.annot_set_color)(annot, 0, u32::from(r), u32::from(g), u32::from(b), alpha);
            (self.api.annot_set_flags)(annot, ANNOT_FLAG_PRINT);
        }
        self.annot_set_str(annot, "NM", &id);
        self.annot_set_str(
            annot,
            "NakarColor",
            &color_a_hex(u32::from(r), u32::from(g), u32::from(b)),
        );
        self.annot_set_str(annot, "T", &current_user());
        self.annot_set_str(annot, "M", &pdf_date_now());

        unsafe {
            (self.api.annot_close)(annot);
            (self.api.close_page)(page);
        }
        self.annot_pages.insert(id, pi);
        changed.insert(pi);
        Ok(())
    }

    fn fill_note_appearance(&self, annot: Annot, rect: FsRectF, rot: c_int, rgb: (u8, u8, u8)) {
        let ((rx, ry), (ux, uy)) = base_rotation(rot);
        let cx = f64::from(rect.left + rect.right) * 0.5;
        let cy = f64::from(rect.bottom + rect.top) * 0.5;
        let half = 8.0f64; // 16x16 pt + 1 pt margin = 18x18 pt fixed
        let rad = 3.0f64;
        let pt = |u: f64, v: f64| -> (f32, f32) {
            ((cx + u * rx + v * ux) as f32, (cy + u * ry + v * uy) as f32)
        };
        let k = 0.552_284_8 * rad;

        // Rounded square filled with the note color and a slightly darker border
        let (x0, y0) = pt(-half + rad, -half);
        let box_path = unsafe { (self.api.obj_new_path)(x0, y0) };
        let (p1x, p1y) = pt(half - rad, -half);
        let (c1x, c1y) = pt(half - rad + k, -half);
        let (c2x, c2y) = pt(half, -half + rad - k);
        let (p2x, p2y) = pt(half, -half + rad);
        let (p3x, p3y) = pt(half, half - rad);
        let (c3x, c3y) = pt(half, half - rad + k);
        let (c4x, c4y) = pt(half - rad + k, half);
        let (p4x, p4y) = pt(half - rad, half);
        let (p5x, p5y) = pt(-half + rad, half);
        let (c5x, c5y) = pt(-half + rad - k, half);
        let (c6x, c6y) = pt(-half, half - rad + k);
        let (p6x, p6y) = pt(-half, half - rad);
        let (p7x, p7y) = pt(-half, -half + rad);
        let (c7x, c7y) = pt(-half, -half + rad - k);
        let (c8x, c8y) = pt(-half + rad - k, -half);

        let br = (u32::from(rgb.0) * 62) / 100;
        let bg = (u32::from(rgb.1) * 62) / 100;
        let bb = (u32::from(rgb.2) * 62) / 100;
        unsafe {
            (self.api.path_line_to)(box_path, p1x, p1y);
            (self.api.path_bezier_to)(box_path, c1x, c1y, c2x, c2y, p2x, p2y);
            (self.api.path_line_to)(box_path, p3x, p3y);
            (self.api.path_bezier_to)(box_path, c3x, c3y, c4x, c4y, p4x, p4y);
            (self.api.path_line_to)(box_path, p5x, p5y);
            (self.api.path_bezier_to)(box_path, c5x, c5y, c6x, c6y, p6x, p6y);
            (self.api.path_line_to)(box_path, p7x, p7y);
            (self.api.path_bezier_to)(box_path, c7x, c7y, c8x, c8y, x0, y0);
            (self.api.path_close)(box_path);
            (self.api.path_draw_mode)(box_path, 2, 1);
            (self.api.obj_set_fill)(
                box_path,
                u32::from(rgb.0),
                u32::from(rgb.1),
                u32::from(rgb.2),
                255,
            );
            (self.api.obj_set_stroke)(box_path, br, bg, bb, 255);
            (self.api.obj_set_stroke_w)(box_path, 1.2);
            (self.api.annot_set_rect)(annot, &rect);
            (self.api.annot_append_obj)(annot, box_path);
        }

        // Two inner horizontal lines (dark or light contrast depending on luminance)
        let lum = 0.299 * f64::from(rgb.0) + 0.587 * f64::from(rgb.1) + 0.114 * f64::from(rgb.2);
        let (lr, lg, lb) = if lum > 130.0 {
            (br, bg, bb)
        } else {
            (245, 245, 245)
        };
        let (l1a_x, l1a_y) = pt(-4.2, 2.2);
        let (l1b_x, l1b_y) = pt(4.2, 2.2);
        let (l2a_x, l2a_y) = pt(-4.2, -2.0);
        let (l2b_x, l2b_y) = pt(2.2, -2.0);
        let lines = unsafe { (self.api.obj_new_path)(l1a_x, l1a_y) };
        unsafe {
            (self.api.path_line_to)(lines, l1b_x, l1b_y);
            (self.api.path_move_to)(lines, l2a_x, l2a_y);
            (self.api.path_line_to)(lines, l2b_x, l2b_y);
            (self.api.path_draw_mode)(lines, 0, 1);
            (self.api.obj_set_stroke)(lines, lr, lg, lb, 235);
            (self.api.obj_set_stroke_w)(lines, 1.3);
            (self.api.annot_append_obj)(annot, lines);
        }
    }

    fn op_note(&mut self, op: &V, changed: &mut BTreeSet<usize>) -> Result<()> {
        let pi = op["page"].as_u64().unwrap_or(usize::MAX as u64) as usize;
        ensure!(
            pi < self.pages,
            failure("input", nakar_language::t("Page out of range"))
        );
        let nx = op["x"].as_f64().unwrap_or(0.1).clamp(0.0, 0.98);
        let ny = op["y"].as_f64().unwrap_or(0.1).clamp(0.0, 0.98);
        let text = op["text"].as_str().unwrap_or("");
        let rgb = parse_color(op["color"].as_str().unwrap_or("#ffd84a"), (255, 216, 74));
        let id = self.next_id("note");

        let page = unsafe { (self.api.load_page)(self.doc, pi as c_int) };
        ensure!(
            !page.is_null(),
            failure("damaged", nakar_language::t("Could not load page"))
        );
        let rot = unsafe { (self.api.page_get_rot)(page) };
        let annot = unsafe { (self.api.annot_create)(page, ANNOT_STAMP) };
        if annot.is_null() {
            unsafe { (self.api.close_page)(page) };
            bail!(failure(
                "damaged",
                nakar_language::t("Could not create note")
            ));
        }
        let (px, py) = self.norm_a_pdf(page, nx, ny);
        let ((rx, ry), (ux, uy)) = base_rotation(rot);
        let sz = 18.0f64;
        // Top-left corner (px, py) + sz right and sz down on screen.
        let x1 = px + sz * rx - sz * ux;
        let y1 = py + sz * ry - sz * uy;
        let rect = FsRectF {
            left: px.min(x1) as c_float,
            right: px.max(x1) as c_float,
            bottom: py.min(y1) as c_float,
            top: py.max(y1) as c_float,
        };
        self.fill_note_appearance(annot, rect, rot, rgb);
        unsafe {
            (self.api.annot_set_flags)(annot, ANNOT_FLAG_PRINT);
        }
        self.annot_set_str(annot, "NM", &id);
        self.annot_set_str(annot, "Subj", "nakar-note");
        self.annot_set_str(annot, "Contents", text);
        self.annot_set_str(
            annot,
            "NakarColor",
            &color_a_hex(u32::from(rgb.0), u32::from(rgb.1), u32::from(rgb.2)),
        );
        self.annot_set_str(annot, "T", &current_user());
        self.annot_set_str(annot, "M", &pdf_date_now());

        unsafe {
            (self.api.annot_close)(annot);
            (self.api.close_page)(page);
        }
        self.annot_pages.insert(id, pi);
        changed.insert(pi);
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn build_text_objects(
        &mut self,
        annot: Annot,
        origin_tl: (f64, f64),
        box_w_pt: f64,
        rot: c_int,
        text: &str,
        size_pt: f32,
        rgb: (u8, u8, u8),
    ) -> Result<()> {
        let Some(font) = self.embedded_font() else {
            bail!(failure(
                "format",
                nakar_language::t("No system TrueType font found")
            ));
        };
        let ((rx, ry), (ux, uy)) = base_rotation(rot);
        let box_w = box_w_pt.max(40.0);
        let line_h = f64::from(size_pt) * 1.25;
        let max_chars = ((box_w / (f64::from(size_pt) * 0.52)).floor() as usize).max(6);

        let mut lines: Vec<String> = Vec::new();
        for raw_line in text.split('\n') {
            if raw_line.is_empty() {
                lines.push(String::new());
                continue;
            }
            let mut cur = String::new();
            for word in raw_line.split_whitespace() {
                if !cur.is_empty() && cur.chars().count() + 1 + word.chars().count() > max_chars {
                    lines.push(std::mem::take(&mut cur));
                }
                if !cur.is_empty() {
                    cur.push(' ');
                }
                cur.push_str(word);
            }
            lines.push(cur);
        }
        if lines.is_empty() {
            lines.push(String::new());
        }

        let total_h = (lines.len() as f64 * line_h).max(line_h) + 6.0;
        let (ox, oy) = origin_tl;
        let corners = [
            (ox, oy),
            (ox + box_w * rx, oy + box_w * ry),
            (ox - total_h * ux, oy - total_h * uy),
            (
                ox + box_w * rx - total_h * ux,
                oy + box_w * ry - total_h * uy,
            ),
        ];
        let mut rect = FsRectF {
            left: corners.iter().map(|c| c.0).fold(f64::INFINITY, f64::min) as f32,
            right: corners
                .iter()
                .map(|c| c.0)
                .fold(f64::NEG_INFINITY, f64::max) as f32,
            bottom: corners.iter().map(|c| c.1).fold(f64::INFINITY, f64::min) as f32,
            top: corners
                .iter()
                .map(|c| c.1)
                .fold(f64::NEG_INFINITY, f64::max) as f32,
        };
        // Set /Rect BEFORE adding objects so /AP /N has a valid BBox.
        unsafe { (self.api.annot_set_rect)(annot, &rect) };

        for (i, line) in lines.iter().enumerate() {
            if line.is_empty() {
                continue;
            }
            let obj = unsafe { (self.api.obj_create_text)(self.doc, font, size_pt) };
            if obj.is_null() {
                continue;
            }
            let u16v = str_a_utf16_nul(line);
            let down = f64::from(size_pt) + (i as f64) * line_h;
            let px = ox + 2.0 * rx - down * ux;
            let py = oy + 2.0 * ry - down * uy;
            unsafe {
                (self.api.obj_set_text)(obj, u16v.as_ptr());
                (self.api.obj_set_fill)(
                    obj,
                    u32::from(rgb.0),
                    u32::from(rgb.1),
                    u32::from(rgb.2),
                    255,
                );
                (self.api.obj_transform)(obj, rx, ry, ux, uy, px, py);
                let (mut l, mut b, mut r, mut t) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
                if (self.api.obj_bounds)(obj, &mut l, &mut b, &mut r, &mut t) != 0 {
                    rect.left = rect.left.min(l - 2.0);
                    rect.bottom = rect.bottom.min(b - 2.0);
                    rect.right = rect.right.max(r + 2.0);
                    rect.top = rect.top.max(t + 2.0);
                }
                (self.api.annot_append_obj)(annot, obj);
            }
        }
        unsafe { (self.api.annot_set_rect)(annot, &rect) };
        Ok(())
    }

    fn op_text(&mut self, op: &V, changed: &mut BTreeSet<usize>) -> Result<()> {
        let pi = op["page"].as_u64().unwrap_or(usize::MAX as u64) as usize;
        ensure!(
            pi < self.pages,
            failure("input", nakar_language::t("Page out of range"))
        );
        let nx = op["x"].as_f64().unwrap_or(0.1).clamp(0.0, 0.98);
        let ny = op["y"].as_f64().unwrap_or(0.1).clamp(0.0, 0.98);
        let nw = op["w"].as_f64().unwrap_or(0.35).clamp(0.04, 1.0 - nx);
        let text = op["text"].as_str().unwrap_or("");
        let size_pt = op["size"].as_f64().unwrap_or(14.0).clamp(6.0, 144.0) as f32;
        let rgb = parse_color(op["color"].as_str().unwrap_or("#111111"), (17, 17, 17));
        let id = self.next_id("text");

        let page = unsafe { (self.api.load_page)(self.doc, pi as c_int) };
        ensure!(
            !page.is_null(),
            failure("damaged", nakar_language::t("Could not load page"))
        );
        let rot = unsafe { (self.api.page_get_rot)(page) };
        let annot = unsafe { (self.api.annot_create)(page, ANNOT_STAMP) };
        if annot.is_null() {
            unsafe { (self.api.close_page)(page) };
            bail!(failure(
                "damaged",
                nakar_language::t("Could not create text annotation")
            ));
        }

        let (x0, y0) = self.norm_a_pdf(page, nx, ny);
        let (x1, y1) = self.norm_a_pdf(page, nx + nw, ny);
        let box_w_pt = ((x1 - x0).hypot(y1 - y0)).max(40.0);
        let res = self.build_text_objects(annot, (x0, y0), box_w_pt, rot, text, size_pt, rgb);
        unsafe {
            (self.api.annot_set_flags)(annot, ANNOT_FLAG_PRINT);
        }
        self.annot_set_str(annot, "NM", &id);
        self.annot_set_str(annot, "Subj", "nakar-text");
        self.annot_set_str(annot, "Contents", text);
        self.annot_set_str(
            annot,
            "NakarColor",
            &color_a_hex(u32::from(rgb.0), u32::from(rgb.1), u32::from(rgb.2)),
        );
        self.annot_set_str(annot, "DA", &format!("{size_pt:.2}"));
        self.annot_set_str(annot, "T", &current_user());
        self.annot_set_str(annot, "M", &pdf_date_now());

        unsafe {
            (self.api.annot_close)(annot);
            (self.api.page_gen_content)(page);
            (self.api.close_page)(page);
        }
        res?;
        self.annot_pages.insert(id, pi);
        changed.insert(pi);
        Ok(())
    }

    fn op_stroke(&mut self, op: &V, changed: &mut BTreeSet<usize>) -> Result<()> {
        let pi = op["page"].as_u64().unwrap_or(usize::MAX as u64) as usize;
        ensure!(
            pi < self.pages,
            failure("input", nakar_language::t("Page out of range"))
        );
        let strokes_v = op["strokes"]
            .as_array()
            .ok_or_else(|| failure("input", nakar_language::t("Missing strokes")))?;
        let width = op["width"].as_f64().unwrap_or(2.0).clamp(0.5, 48.0) as f32;
        let (r, g, b) = parse_color(op["color"].as_str().unwrap_or("#e03131"), (224, 49, 49));
        let opacity = op["opacity"].as_f64().unwrap_or(1.0).clamp(0.05, 1.0);
        let alpha = (opacity * 255.0).round() as u32;
        let id = self.next_id("ink");

        let page = unsafe { (self.api.load_page)(self.doc, pi as c_int) };
        ensure!(
            !page.is_null(),
            failure("damaged", nakar_language::t("Could not load page"))
        );
        let annot = unsafe { (self.api.annot_create)(page, ANNOT_INK) };
        if annot.is_null() {
            unsafe { (self.api.close_page)(page) };
            bail!(failure(
                "damaged",
                nakar_language::t("Could not create stroke")
            ));
        }

        let mut rect = FsRectF {
            left: f32::INFINITY,
            bottom: f32::INFINITY,
            right: f32::NEG_INFINITY,
            top: f32::NEG_INFINITY,
        };
        let mut added = false;
        for st in strokes_v {
            let Some(arr) = st.as_array() else { continue };
            let mut pts = Vec::with_capacity(arr.len() / 2);
            let mut i = 0;
            while i + 1 < arr.len() {
                if let (Some(nx), Some(ny)) = (arr[i].as_f64(), arr[i + 1].as_f64()) {
                    let (px, py) = self.norm_a_pdf(page, nx, ny);
                    let pf = FsPointF {
                        x: px as c_float,
                        y: py as c_float,
                    };
                    rect.left = rect.left.min(pf.x);
                    rect.right = rect.right.max(pf.x);
                    rect.bottom = rect.bottom.min(pf.y);
                    rect.top = rect.top.max(pf.y);
                    pts.push(pf);
                }
                i += 2;
            }
            if pts.len() == 1 {
                pts.push(FsPointF {
                    x: pts[0].x + 0.5,
                    y: pts[0].y + 0.5,
                });
            }
            if pts.len() >= 2 {
                unsafe { (self.api.annot_ink_add)(annot, pts.as_ptr(), pts.len()) };
                added = true;
            }
        }
        if !added {
            unsafe {
                (self.api.annot_close)(annot);
                let cnt = (self.api.annot_count)(page);
                if cnt > 0 {
                    (self.api.annot_remove)(page, cnt - 1);
                }
                (self.api.close_page)(page);
            }
            bail!(failure("input", nakar_language::t("Empty stroke")));
        }
        let pad = width + 2.0;
        rect.left -= pad;
        rect.bottom -= pad;
        rect.right += pad;
        rect.top += pad;

        unsafe {
            (self.api.annot_set_rect)(annot, &rect);
            (self.api.annot_set_border)(annot, 0.0, 0.0, width);
            (self.api.annot_set_color)(annot, 0, u32::from(r), u32::from(g), u32::from(b), alpha);
            (self.api.annot_set_flags)(annot, ANNOT_FLAG_PRINT);
        }
        self.annot_set_str(annot, "NM", &id);
        self.annot_set_str(
            annot,
            "NakarColor",
            &color_a_hex(u32::from(r), u32::from(g), u32::from(b)),
        );
        self.annot_set_str(annot, "T", &current_user());
        self.annot_set_str(annot, "M", &pdf_date_now());

        unsafe {
            (self.api.annot_close)(annot);
            (self.api.close_page)(page);
        }
        self.annot_pages.insert(id, pi);
        changed.insert(pi);
        Ok(())
    }

    fn create_image_obj(&self, img_path: &Path) -> Result<(PageObj, u32, u32)> {
        let dyn_img = image::open(img_path)
            .map_err(|_| failure("format", nakar_language::t("Could not read image")))?;
        let rgba = dyn_img.to_rgba8();
        let (iw, ih) = rgba.dimensions();
        ensure!(
            iw > 0 && ih > 0,
            failure("format", nakar_language::t("Empty image"))
        );

        let mut bgra = vec![0u8; (iw as usize) * (ih as usize) * 4];
        for (src, dst) in rgba
            .as_raw()
            .as_chunks::<4>()
            .0
            .iter()
            .zip(bgra.as_chunks_mut::<4>().0.iter_mut())
        {
            dst[0] = src[2];
            dst[1] = src[1];
            dst[2] = src[0];
            dst[3] = src[3];
        }

        let bmp = unsafe {
            (self.api.bmp_create_ex)(
                iw as c_int,
                ih as c_int,
                FPDF_BITMAP_BGRA,
                bgra.as_mut_ptr().cast(),
                (iw * 4) as c_int,
            )
        };
        ensure!(
            !bmp.is_null(),
            failure("big", nakar_language::t("Could not create bitmap"))
        );

        let obj = unsafe { (self.api.obj_new_image)(self.doc) };
        if obj.is_null() {
            unsafe { (self.api.bmp_destroy)(bmp) };
            bail!(failure(
                "damaged",
                nakar_language::t("Could not create image object")
            ));
        }
        let ok = unsafe { (self.api.img_set_bmp)(ptr::null_mut(), 0, obj, bmp) };
        unsafe { (self.api.bmp_destroy)(bmp) };
        ensure!(
            ok != 0,
            failure("damaged", nakar_language::t("Could not assign image"))
        );
        Ok((obj, iw, ih))
    }

    fn op_image(&mut self, op: &V, changed: &mut BTreeSet<usize>) -> Result<()> {
        let pi = op["page"].as_u64().unwrap_or(usize::MAX as u64) as usize;
        ensure!(
            pi < self.pages,
            failure("input", nakar_language::t("Page out of range"))
        );
        let bx = extract_box(&op["box"])
            .ok_or_else(|| failure("input", nakar_language::t("Missing image bounds")))?;
        let path_s = op["path"].as_str().unwrap_or("");
        ensure!(
            !path_s.is_empty(),
            failure("input", nakar_language::t("Missing image path"))
        );

        let (obj, _, _) = self.create_image_obj(Path::new(path_s))?;
        let id = self.next_id("img");

        let page = unsafe { (self.api.load_page)(self.doc, pi as c_int) };
        ensure!(
            !page.is_null(),
            failure("damaged", nakar_language::t("Could not load page"))
        );
        let annot = unsafe { (self.api.annot_create)(page, ANNOT_STAMP) };
        if annot.is_null() {
            unsafe { (self.api.close_page)(page) };
            bail!(failure(
                "damaged",
                nakar_language::t("Could not create image annotation")
            ));
        }
        let rot = unsafe { (self.api.page_get_rot)(page) };
        let rect = self.norm_box_a_rect(page, bx);
        let (bl_x, bl_y) = self.norm_a_pdf(page, bx[0], bx[1] + bx[3]);
        let (br_x, br_y) = self.norm_a_pdf(page, bx[0] + bx[2], bx[1] + bx[3]);
        let (tl_x, tl_y) = self.norm_a_pdf(page, bx[0], bx[1]);
        let ((rx, ry), (ux, uy)) = base_rotation(rot);
        let sw = (br_x - bl_x).hypot(br_y - bl_y).max(1.0);
        let sh = (tl_x - bl_x).hypot(tl_y - bl_y).max(1.0);

        unsafe {
            (self.api.img_set_mat)(obj, sw * rx, sw * ry, sh * ux, sh * uy, bl_x, bl_y);
            (self.api.annot_set_rect)(annot, &rect);
            (self.api.annot_append_obj)(annot, obj);
            (self.api.annot_set_flags)(annot, ANNOT_FLAG_PRINT);
        }
        self.annot_set_str(annot, "NM", &id);
        self.annot_set_str(annot, "Subj", "nakar-image");
        self.annot_set_str(annot, "T", &current_user());
        self.annot_set_str(annot, "M", &pdf_date_now());

        unsafe {
            (self.api.annot_close)(annot);
            (self.api.close_page)(page);
        }
        self.annot_pages.insert(id, pi);
        changed.insert(pi);
        Ok(())
    }

    fn op_shape(&mut self, op: &V, changed: &mut BTreeSet<usize>) -> Result<()> {
        let pi = op["page"].as_u64().unwrap_or(usize::MAX as u64) as usize;
        ensure!(
            pi < self.pages,
            failure("input", nakar_language::t("Page out of range"))
        );
        let bx = extract_box(&op["box"])
            .ok_or_else(|| failure("input", nakar_language::t("Missing shape bounds")))?;
        let kind = op["kind"].as_str().unwrap_or("rect");
        let width = op["width"].as_f64().unwrap_or(2.0).clamp(0.5, 32.0) as f32;
        let (r, g, b) = parse_color(op["color"].as_str().unwrap_or("#e03131"), (224, 49, 49));
        let fill = op["fill"]
            .as_str()
            .filter(|s| !s.is_empty())
            .map(|s| parse_color(s, (255, 255, 255)));
        let id = self.next_id("shape");

        let page = unsafe { (self.api.load_page)(self.doc, pi as c_int) };
        ensure!(
            !page.is_null(),
            failure("damaged", nakar_language::t("Could not load page"))
        );
        let annot = unsafe { (self.api.annot_create)(page, ANNOT_STAMP) };
        if annot.is_null() {
            unsafe { (self.api.close_page)(page) };
            bail!(failure(
                "damaged",
                nakar_language::t("Could not create shape")
            ));
        }

        let (path_obj, rect): (PageObj, FsRectF) = match kind {
            "line" | "arrow" => {
                // For line/arrow, box is [x0, y0, dx, dy] with dx/dy possibly negative.
                let (x0, y0) = self.norm_a_pdf(page, bx[0], bx[1]);
                let (x1, y1) = self.norm_a_pdf(page, bx[0] + bx[2], bx[1] + bx[3]);
                let (fx0, fy0, fx1, fy1) = (x0 as f32, y0 as f32, x1 as f32, y1 as f32);
                let path_obj = unsafe { (self.api.obj_new_path)(fx0, fy0) };
                unsafe { (self.api.path_line_to)(path_obj, fx1, fy1) };
                let mut extra = width + 2.0;
                if kind == "arrow" {
                    let ang = (fy1 - fy0).atan2(fx1 - fx0);
                    let head = (width * 4.5).clamp(8.0, 28.0);
                    extra = extra.max(head + 2.0);
                    let a1 = ang + 2.6;
                    let a2 = ang - 2.6;
                    unsafe {
                        (self.api.path_move_to)(
                            path_obj,
                            fx1 + head * a1.cos(),
                            fy1 + head * a1.sin(),
                        );
                        (self.api.path_line_to)(path_obj, fx1, fy1);
                        (self.api.path_line_to)(
                            path_obj,
                            fx1 + head * a2.cos(),
                            fy1 + head * a2.sin(),
                        );
                    }
                }
                unsafe { (self.api.path_draw_mode)(path_obj, 0, 1) };
                (
                    path_obj,
                    FsRectF {
                        left: fx0.min(fx1) - extra,
                        right: fx0.max(fx1) + extra,
                        bottom: fy0.min(fy1) - extra,
                        top: fy0.max(fy1) + extra,
                    },
                )
            }
            "ellipse" => {
                let rr = self.norm_box_a_rect(page, bx);
                let cx = (rr.left + rr.right) * 0.5;
                let cy = (rr.bottom + rr.top) * 0.5;
                let rx = ((rr.right - rr.left) * 0.5).max(1.0);
                let ry = ((rr.top - rr.bottom) * 0.5).max(1.0);
                let k = 0.552_284_8f32;
                let kx = rx * k;
                let ky = ry * k;
                let path_obj = unsafe { (self.api.obj_new_path)(cx + rx, cy) };
                unsafe {
                    (self.api.path_bezier_to)(
                        path_obj,
                        cx + rx,
                        cy + ky,
                        cx + kx,
                        cy + ry,
                        cx,
                        cy + ry,
                    );
                    (self.api.path_bezier_to)(
                        path_obj,
                        cx - kx,
                        cy + ry,
                        cx - rx,
                        cy + ky,
                        cx - rx,
                        cy,
                    );
                    (self.api.path_bezier_to)(
                        path_obj,
                        cx - rx,
                        cy - ky,
                        cx - kx,
                        cy - ry,
                        cx,
                        cy - ry,
                    );
                    (self.api.path_bezier_to)(
                        path_obj,
                        cx + kx,
                        cy - ry,
                        cx + rx,
                        cy - ky,
                        cx + rx,
                        cy,
                    );
                    (self.api.path_close)(path_obj);
                    (self.api.path_draw_mode)(path_obj, if fill.is_some() { 2 } else { 0 }, 1);
                }
                let pad = width + 2.0;
                (
                    path_obj,
                    FsRectF {
                        left: rr.left - pad,
                        right: rr.right + pad,
                        bottom: rr.bottom - pad,
                        top: rr.top + pad,
                    },
                )
            }
            _ => {
                let rr = self.norm_box_a_rect(page, bx);
                let path_obj = unsafe { (self.api.obj_new_path)(rr.left, rr.bottom) };
                unsafe {
                    (self.api.path_line_to)(path_obj, rr.right, rr.bottom);
                    (self.api.path_line_to)(path_obj, rr.right, rr.top);
                    (self.api.path_line_to)(path_obj, rr.left, rr.top);
                    (self.api.path_close)(path_obj);
                    (self.api.path_draw_mode)(path_obj, if fill.is_some() { 2 } else { 0 }, 1);
                }
                let pad = width + 2.0;
                (
                    path_obj,
                    FsRectF {
                        left: rr.left - pad,
                        right: rr.right + pad,
                        bottom: rr.bottom - pad,
                        top: rr.top + pad,
                    },
                )
            }
        };

        unsafe {
            (self.api.obj_set_stroke)(path_obj, u32::from(r), u32::from(g), u32::from(b), 255);
            (self.api.obj_set_stroke_w)(path_obj, width);
            if let Some((fr, fg, fb)) = fill {
                (self.api.obj_set_fill)(path_obj, u32::from(fr), u32::from(fg), u32::from(fb), 120);
            }
            (self.api.annot_set_rect)(annot, &rect);
            (self.api.annot_append_obj)(annot, path_obj);
            (self.api.annot_set_color)(annot, 0, u32::from(r), u32::from(g), u32::from(b), 255);
            (self.api.annot_set_flags)(annot, ANNOT_FLAG_PRINT);
        }
        self.annot_set_str(annot, "NM", &id);
        self.annot_set_str(annot, "Subj", "nakar-shape");
        self.annot_set_str(
            annot,
            "NakarColor",
            &color_a_hex(u32::from(r), u32::from(g), u32::from(b)),
        );
        self.annot_set_str(annot, "T", &current_user());
        self.annot_set_str(annot, "M", &pdf_date_now());

        unsafe {
            (self.api.annot_close)(annot);
            (self.api.close_page)(page);
        }
        self.annot_pages.insert(id, pi);
        changed.insert(pi);
        Ok(())
    }

    fn op_relocate(&mut self, op: &V, changed: &mut BTreeSet<usize>) -> Result<()> {
        let id = op["id"].as_str().unwrap_or("");
        let bx = extract_box(&op["box"])
            .ok_or_else(|| failure("input", nakar_language::t("Missing new position")))?;
        let hint = op["page"].as_u64().map(|x| x as usize);
        let (pi, ai) = self
            .find_annot(id, hint)
            .ok_or_else(|| failure("missing", nakar_language::t("Annotation not found")))?;

        let page = unsafe { (self.api.load_page)(self.doc, pi as c_int) };
        ensure!(
            !page.is_null(),
            failure("damaged", nakar_language::t("Could not load page"))
        );
        let annot = unsafe { (self.api.annot_get)(page, ai) };
        if annot.is_null() {
            unsafe { (self.api.close_page)(page) };
            bail!(failure(
                "missing",
                nakar_language::t("Could not open annotation")
            ));
        }

        let mut old_r = FsRectF::default();
        unsafe { (self.api.annot_get_rect)(annot, &mut old_r) };
        let sub = unsafe { (self.api.annot_subtype)(annot) };
        let subj = self.annot_get_str(annot, "Subj");
        let fixed_size = sub == ANNOT_FREETEXT || subj == "nakar-text" || subj == "nakar-note";

        let mut new_r = self.norm_box_a_rect(page, bx);
        let old_w = f64::from(old_r.right - old_r.left).max(1e-3);
        let old_h = f64::from(old_r.top - old_r.bottom).max(1e-3);

        let (sx, sy, tx, ty) = if fixed_size {
            // Text and notes: move only (keeps size at any rotation).
            let (ox, oy) = self.norm_a_pdf(page, bx[0], bx[1]);
            let rot = unsafe { (self.api.page_get_rot)(page) };
            let ((rx, ry), (ux, uy)) = base_rotation(rot);
            let old_sw = (old_w * rx.abs() + old_h * ry.abs()).max(1.0);
            let old_sh = (old_w * ux.abs() + old_h * uy.abs()).max(1.0);
            let x1 = ox + old_sw * rx - old_sh * ux;
            let y1 = oy + old_sw * ry - old_sh * uy;
            new_r = FsRectF {
                left: ox.min(x1) as f32,
                right: ox.max(x1) as f32,
                bottom: oy.min(y1) as f32,
                top: oy.max(y1) as f32,
            };
            (
                1.0,
                1.0,
                f64::from(new_r.left - old_r.left),
                f64::from(new_r.bottom - old_r.bottom),
            )
        } else {
            let new_w = f64::from(new_r.right - new_r.left).max(1.0);
            let new_h = f64::from(new_r.top - new_r.bottom).max(1.0);
            let sx = new_w / old_w;
            let sy = new_h / old_h;
            let tx = f64::from(new_r.left) - f64::from(old_r.left) * sx;
            let ty = f64::from(new_r.bottom) - f64::from(old_r.bottom) * sy;
            (sx, sy, tx, ty)
        };

        // For STAMP, PDFium maps the /BBox of /AP /N to /Rect: updating /Rect is enough without
        // transforming child objects (avoids double transformation and clipping when recoloring later).
        if sub == ANNOT_INK {
            let ic = unsafe { (self.api.annot_ink_count)(annot) };
            let mut all_strokes = Vec::new();
            for ii in 0..ic {
                let plen = unsafe { (self.api.annot_ink_path)(annot, ii, ptr::null_mut(), 0) };
                if plen > 0 {
                    let mut pts = vec![FsPointF::default(); plen];
                    unsafe { (self.api.annot_ink_path)(annot, ii, pts.as_mut_ptr(), plen) };
                    for p in &mut pts {
                        p.x = (f64::from(p.x) * sx + tx) as f32;
                        p.y = (f64::from(p.y) * sy + ty) as f32;
                    }
                    all_strokes.push(pts);
                }
            }
            unsafe { (self.api.annot_ink_clear)(annot) };
            for pts in all_strokes {
                unsafe { (self.api.annot_ink_add)(annot, pts.as_ptr(), pts.len()) };
            }
        }

        // Transform quads if highlight/underline/strikethrough
        let qc = unsafe { (self.api.annot_count_quads)(annot) };
        for qi in 0..qc {
            let mut q = FsQuadPointsF::default();
            if unsafe { (self.api.annot_get_quad)(annot, qi, &mut q) } != 0 {
                let map_pt = |x: f32, y: f32| -> (f32, f32) {
                    (
                        (f64::from(x) * sx + tx) as f32,
                        (f64::from(y) * sy + ty) as f32,
                    )
                };
                let (x1, y1) = map_pt(q.x1, q.y1);
                let (x2, y2) = map_pt(q.x2, q.y2);
                let (x3, y3) = map_pt(q.x3, q.y3);
                let (x4, y4) = map_pt(q.x4, q.y4);
                let nq = FsQuadPointsF {
                    x1,
                    y1,
                    x2,
                    y2,
                    x3,
                    y3,
                    x4,
                    y4,
                };
                unsafe { (self.api.annot_set_quad)(annot, qi, &nq) };
            }
        }

        unsafe { (self.api.annot_set_rect)(annot, &new_r) };
        self.annot_set_str(annot, "M", &pdf_date_now());
        unsafe {
            (self.api.annot_close)(annot);
            (self.api.close_page)(page);
        }
        changed.insert(pi);
        Ok(())
    }

    fn op_edit(&mut self, op: &V, changed: &mut BTreeSet<usize>) -> Result<()> {
        let id = op["id"].as_str().unwrap_or("");
        let hint = op["page"].as_u64().map(|x| x as usize);
        let (pi, ai) = self
            .find_annot(id, hint)
            .ok_or_else(|| failure("missing", nakar_language::t("Annotation not found")))?;

        let page = unsafe { (self.api.load_page)(self.doc, pi as c_int) };
        ensure!(
            !page.is_null(),
            failure("damaged", nakar_language::t("Could not load page"))
        );
        let annot = unsafe { (self.api.annot_get)(page, ai) };
        if annot.is_null() {
            unsafe { (self.api.close_page)(page) };
            bail!(failure(
                "missing",
                nakar_language::t("Could not open annotation")
            ));
        }

        let sub = unsafe { (self.api.annot_subtype)(annot) };
        let subj = self.annot_get_str(annot, "Subj");

        let mut new_rgb = None;
        if let Some(col) = op["color"].as_str() {
            let (r, g, b) = parse_color(col, (255, 216, 74));
            new_rgb = Some((r, g, b));
            let hex = color_a_hex(u32::from(r), u32::from(g), u32::from(b));
            self.annot_set_str(annot, "NakarColor", &hex);
            let alpha = if sub == ANNOT_HIGHLIGHT { 115 } else { 255 };
            unsafe {
                (self.api.annot_set_color)(
                    annot,
                    0,
                    u32::from(r),
                    u32::from(g),
                    u32::from(b),
                    alpha,
                );
            }
            if subj == "nakar-shape" {
                let oc = unsafe { (self.api.annot_obj_count)(annot) }.max(0);
                for oi in 0..oc {
                    let obj = unsafe { (self.api.annot_obj_get)(annot, oi) };
                    if !obj.is_null() {
                        unsafe {
                            (self.api.obj_set_stroke)(
                                obj,
                                u32::from(r),
                                u32::from(g),
                                u32::from(b),
                                255,
                            );
                            (self.api.annot_obj_update)(annot, obj);
                        }
                    }
                }
            }
        }

        if let Some(txt) = op["text"].as_str() {
            self.annot_set_str(annot, "Contents", txt);
        }

        // For our notes and text, recreate the annotation at the same /Rect and with the same /NM
        // so the /BBox of /AP /N matches exactly even after moving it.
        if (subj == "nakar-text" && (op.get("text").is_some() || new_rgb.is_some()))
            || (subj == "nakar-note" && new_rgb.is_some())
        {
            let txt = self.annot_get_str(annot, "Contents");
            let author = self.annot_get_str(annot, "T");
            let size_pt = self
                .annot_get_str(annot, "DA")
                .parse::<f32>()
                .unwrap_or(14.0)
                .clamp(6.0, 144.0);
            let rgb = new_rgb.unwrap_or_else(|| {
                let c = self
                    .read_annot_color(annot)
                    .unwrap_or_else(|| "#111111".to_string());
                parse_color(&c, (17, 17, 17))
            });
            let mut cur_r = FsRectF::default();
            unsafe { (self.api.annot_get_rect)(annot, &mut cur_r) };
            let rot = unsafe { (self.api.page_get_rot)(page) };
            let norm_b = self.pdf_rect_a_norm(page, cur_r);

            unsafe {
                (self.api.annot_close)(annot);
                (self.api.annot_remove)(page, ai);
            }
            let fresh = unsafe { (self.api.annot_create)(page, ANNOT_STAMP) };
            if !fresh.is_null() {
                if subj == "nakar-note" {
                    self.fill_note_appearance(fresh, cur_r, rot, rgb);
                } else {
                    let (ox, oy) = self.norm_a_pdf(page, norm_b[0], norm_b[1]);
                    let (x1, y1) = self.norm_a_pdf(page, norm_b[0] + norm_b[2], norm_b[1]);
                    let box_w_pt = ((x1 - ox).hypot(y1 - oy)).max(40.0);
                    let _ =
                        self.build_text_objects(fresh, (ox, oy), box_w_pt, rot, &txt, size_pt, rgb);
                    self.annot_set_str(fresh, "DA", &format!("{size_pt:.2}"));
                }
                unsafe { (self.api.annot_set_flags)(fresh, ANNOT_FLAG_PRINT) };
                self.annot_set_str(fresh, "NM", id);
                self.annot_set_str(fresh, "Subj", &subj);
                self.annot_set_str(fresh, "Contents", &txt);
                self.annot_set_str(
                    fresh,
                    "NakarColor",
                    &color_a_hex(u32::from(rgb.0), u32::from(rgb.1), u32::from(rgb.2)),
                );
                self.annot_set_str(fresh, "T", &author);
                self.annot_set_str(fresh, "M", &pdf_date_now());
                unsafe { (self.api.annot_close)(fresh) };
            }
            unsafe {
                (self.api.page_gen_content)(page);
                (self.api.close_page)(page);
            }
            changed.insert(pi);
            return Ok(());
        }

        self.annot_set_str(annot, "M", &pdf_date_now());
        unsafe {
            (self.api.annot_close)(annot);
            (self.api.close_page)(page);
        }
        changed.insert(pi);
        Ok(())
    }

    fn op_delete(&mut self, op: &V, changed: &mut BTreeSet<usize>) -> Result<()> {
        let id = op["id"].as_str().unwrap_or("");
        let hint = op["page"].as_u64().map(|x| x as usize);
        let (pi, ai) = self
            .find_annot(id, hint)
            .ok_or_else(|| failure("missing", nakar_language::t("Annotation not found")))?;

        let page = unsafe { (self.api.load_page)(self.doc, pi as c_int) };
        ensure!(
            !page.is_null(),
            failure("damaged", nakar_language::t("Could not load page"))
        );
        let ok = unsafe { (self.api.annot_remove)(page, ai) };
        unsafe { (self.api.close_page)(page) };
        ensure!(
            ok != 0,
            failure("damaged", nakar_language::t("Could not delete annotation"))
        );
        self.annot_pages.remove(id);
        changed.insert(pi);
        Ok(())
    }

    fn op_field(&mut self, op: &V, changed: &mut BTreeSet<usize>) -> Result<()> {
        ensure!(
            !self.form.is_null(),
            failure(
                "format",
                nakar_language::t("This document has no interactive forms")
            )
        );
        let id = op["id"].as_str().unwrap_or("");
        let hint = op["page"].as_u64().map(|x| x as usize);
        let (pi, ai) = self
            .find_annot(id, hint)
            .ok_or_else(|| failure("missing", nakar_language::t("Form field not found")))?;

        let page = unsafe { (self.api.load_page)(self.doc, pi as c_int) };
        ensure!(
            !page.is_null(),
            failure("damaged", nakar_language::t("Could not load page"))
        );
        unsafe { (self.api.form_after_load)(page, self.form) };

        let annot = unsafe { (self.api.annot_get)(page, ai) };
        if annot.is_null() {
            unsafe {
                (self.api.form_before_close)(page, self.form);
                (self.api.close_page)(page);
            }
            bail!(failure(
                "missing",
                nakar_language::t("Could not open field")
            ));
        }

        let ftype = unsafe { (self.api.annot_field_type)(self.form, annot) };
        let flags = unsafe { (self.api.annot_field_flags)(self.form, annot) };
        if (flags & 1) != 0 {
            unsafe {
                (self.api.annot_close)(annot);
                (self.api.form_before_close)(page, self.form);
                (self.api.close_page)(page);
            }
            bail!(failure(
                "perm",
                nakar_language::t("This field is read-only")
            ));
        }

        match ftype {
            6 => {
                // Text field: respect MaxLen and update via FORM_* to regenerate appearance.
                let mut text = op["value"].as_str().unwrap_or("").to_string();
                let mut max_f = 0.0f32;
                if let Ok(ck) = CString::new("MaxLen")
                    && unsafe { (self.api.annot_get_num)(annot, ck.as_ptr(), &mut max_f) } != 0
                {
                    let max_n = max_f.max(0.0) as usize;
                    if max_n > 0 && text.chars().count() > max_n {
                        text = text.chars().take(max_n).collect();
                    }
                }
                let u16v = str_a_utf16_nul(&text);
                unsafe {
                    (self.api.form_focus_annot)(self.form, annot);
                    (self.api.form_select_all)(self.form, page);
                    (self.api.form_replace_sel)(self.form, page, u16v.as_ptr());
                    (self.api.form_kill_focus)(self.form);
                }
                // If the text still does not match (e.g. field without active FFL), set /V directly.
                if self.field_str(self.api.annot_field_val, annot) != text {
                    self.annot_set_str(annot, "V", &text);
                }
            }
            2 => {
                // Checkbox: direct focus on the widget + space (does not depend on coordinates).
                let want = op["value"].as_bool().unwrap_or(false);
                let cur = unsafe { (self.api.annot_is_checked)(self.form, annot) } != 0;
                if cur != want {
                    unsafe {
                        (self.api.form_focus_annot)(self.form, annot);
                        (self.api.form_on_char)(self.form, page, 0x20, 0);
                        (self.api.form_kill_focus)(self.form);
                    }
                }
            }
            3 => {
                // Radio button: direct focus on the chosen widget + space (PDFium unchecks siblings).
                let want = op["value"].as_bool().unwrap_or(true);
                let cur = unsafe { (self.api.annot_is_checked)(self.form, annot) } != 0;
                if want && !cur {
                    unsafe {
                        (self.api.form_focus_annot)(self.form, annot);
                        (self.api.form_on_char)(self.form, page, 0x20, 0);
                        (self.api.form_kill_focus)(self.form);
                    }
                }
            }
            4 | 5 => {
                // Dropdown or list
                let val = op["value"].as_str().unwrap_or("");
                let oc = unsafe { (self.api.annot_opt_count)(self.form, annot) }.max(0);
                let mut found_idx = None;
                for oi in 0..oc {
                    let len = unsafe {
                        (self.api.annot_opt_label)(self.form, annot, oi, ptr::null_mut(), 0)
                    } as usize;
                    if (2..4096).contains(&len) {
                        let mut buf = vec![0u16; len / 2 + 1];
                        unsafe {
                            (self.api.annot_opt_label)(
                                self.form,
                                annot,
                                oi,
                                buf.as_mut_ptr(),
                                len as c_ulong,
                            );
                        }
                        if utf16_a_string(&buf) == val {
                            found_idx = Some(oi);
                            break;
                        }
                    }
                }
                if let Some(idx) = found_idx {
                    unsafe {
                        (self.api.form_focus_annot)(self.form, annot);
                        (self.api.form_set_idx_sel)(self.form, page, idx, 1);
                        (self.api.form_kill_focus)(self.form);
                    }
                } else {
                    self.annot_set_str(annot, "V", val);
                }
            }
            _ => {}
        }

        unsafe {
            (self.api.annot_close)(annot);
            (self.api.form_before_close)(page, self.form);
            (self.api.close_page)(page);
        }
        changed.insert(pi);
        Ok(())
    }

    fn op_rotate(
        &mut self,
        op: &V,
        changed: &mut BTreeSet<usize>,
        structural: &mut bool,
    ) -> Result<()> {
        let deg = op["deg"].as_i64().unwrap_or(90);
        let steps = (deg / 90).rem_euclid(4) as c_int;
        let pages = op["pages"]
            .as_array()
            .ok_or_else(|| failure("input", nakar_language::t("Missing pages to rotate")))?;
        for pv in pages {
            let pi = pv.as_u64().unwrap_or(usize::MAX as u64) as usize;
            ensure!(
                pi < self.pages,
                failure("input", nakar_language::t("Page out of range"))
            );
            let page = unsafe { (self.api.load_page)(self.doc, pi as c_int) };
            ensure!(
                !page.is_null(),
                failure("damaged", nakar_language::t("Could not load page"))
            );
            let cur = unsafe { (self.api.page_get_rot)(page) };
            unsafe {
                (self.api.page_set_rot)(page, (cur + steps).rem_euclid(4));
                (self.api.close_page)(page);
            }
            changed.insert(pi);
        }
        *structural = true;
        Ok(())
    }

    fn op_remove(&mut self, op: &V, structural: &mut bool) -> Result<()> {
        let mut pages: Vec<usize> = op["pages"]
            .as_array()
            .ok_or_else(|| failure("input", nakar_language::t("Missing pages to remove")))?
            .iter()
            .filter_map(|x| x.as_u64().map(|n| n as usize))
            .collect();
        pages.sort_unstable();
        pages.dedup();
        ensure!(
            !pages.is_empty(),
            failure("input", nakar_language::t("No pages to remove"))
        );
        ensure!(
            pages.iter().all(|&p| p < self.pages),
            failure("input", nakar_language::t("Page out of range"))
        );
        ensure!(
            pages.len() < self.pages,
            failure("input", nakar_language::t("At least one page must remain"))
        );
        for &pi in pages.iter().rev() {
            unsafe { (self.api.page_delete)(self.doc, pi as c_int) };
        }
        self.annot_pages.clear();
        self.refresh_sizes();
        *structural = true;
        Ok(())
    }

    fn op_sort(&mut self, op: &V, structural: &mut bool) -> Result<()> {
        let mut moving: Vec<usize> = op["pages"]
            .as_array()
            .ok_or_else(|| failure("input", nakar_language::t("Missing pages to reorder")))?
            .iter()
            .filter_map(|x| x.as_u64().map(|n| n as usize))
            .collect();
        moving.sort_unstable();
        moving.dedup();
        ensure!(
            !moving.is_empty() && moving.iter().all(|&p| p < self.pages),
            failure("input", nakar_language::t("Pages out of range"))
        );
        let to = op["to"].as_u64().unwrap_or(self.pages as u64) as usize;
        ensure!(
            to <= self.pages,
            failure("input", nakar_language::t("Target position out of range"))
        );

        // FPDF_MovePages expects dest_page_index in the resulting document (after removing `moving`).
        let dest_idx = to.saturating_sub(moving.iter().filter(|&&p| p < to).count());
        let idx: Vec<c_int> = moving.iter().map(|&p| p as c_int).collect();
        let ok = unsafe {
            (self.api.move_pages)(
                self.doc,
                idx.as_ptr(),
                idx.len() as c_ulong,
                dest_idx as c_int,
            )
        };
        ensure!(
            ok != 0,
            failure("damaged", nakar_language::t("Could not reorder pages"))
        );
        self.annot_pages.clear();
        self.refresh_sizes();
        *structural = true;
        Ok(())
    }

    fn op_duplicate(&mut self, op: &V, structural: &mut bool) -> Result<()> {
        let mut dup: Vec<usize> = op["pages"]
            .as_array()
            .ok_or_else(|| failure("input", nakar_language::t("Missing pages to duplicate")))?
            .iter()
            .filter_map(|x| x.as_u64().map(|n| n as usize))
            .collect();
        dup.sort_unstable();
        dup.dedup();
        ensure!(
            !dup.is_empty() && dup.iter().all(|&p| p < self.pages),
            failure("input", nakar_language::t("Pages out of range"))
        );
        // Import from an in-memory copy of the document itself without destroying outline/form/metadata.
        let snap = self.api.save_doc_bytes(self.doc)?;
        let src = unsafe {
            (self.api.load_mem_doc)(snap.as_ptr().cast(), snap.len() as c_int, ptr::null())
        };
        ensure!(
            !src.is_null(),
            failure(
                "damaged",
                nakar_language::t("Could not prepare duplication")
            )
        );
        for &p in dup.iter().rev() {
            let one = p as c_int;
            let ok = unsafe {
                (self.api.import_pages_by_index)(self.doc, src, &one, 1, (p + 1) as c_int)
            };
            if ok == 0 {
                unsafe { (self.api.close_doc)(src) };
                bail!(failure(
                    "damaged",
                    nakar_language::t("Could not duplicate page")
                ));
            }
        }
        unsafe { (self.api.close_doc)(src) };
        self.annot_pages.clear();
        self.refresh_sizes();
        *structural = true;
        Ok(())
    }

    fn op_white(&mut self, op: &V, structural: &mut bool) -> Result<()> {
        let at = (op["at"].as_u64().unwrap_or(self.pages as u64) as usize).min(self.pages);
        let [w, h] = self
            .sizes
            .get(at.saturating_sub(1))
            .or_else(|| self.sizes.first())
            .copied()
            .unwrap_or([595.28, 841.89]);
        let page = unsafe { (self.api.page_new)(self.doc, at as c_int, w, h) };
        ensure!(
            !page.is_null(),
            failure("damaged", nakar_language::t("Could not insert blank page"))
        );
        unsafe { (self.api.close_page)(page) };
        self.annot_pages.clear();
        self.refresh_sizes();
        *structural = true;
        Ok(())
    }

    pub(crate) fn insert_image_as_page(
        &self,
        doc: super::pdfium::Doc,
        at: usize,
        img_path: &Path,
    ) -> Result<()> {
        insert_image_in_doc(self.api, doc, at, img_path)
    }

    fn op_insert(&mut self, op: &V, structural: &mut bool) -> Result<()> {
        let path_s = op["path"].as_str().unwrap_or("");
        ensure!(
            !path_s.is_empty(),
            failure("input", nakar_language::t("Missing path of file to insert"))
        );
        let p = Path::new(path_s);
        ensure!(
            p.is_file(),
            failure("missing", nakar_language::t("File to insert not found"))
        );
        let at = (op["at"].as_u64().unwrap_or(self.pages as u64) as usize).min(self.pages);
        let pw = op["password"].as_str();

        if has_header_pdf(p) {
            let c_path = CString::new(p.as_os_str().as_encoded_bytes())?;
            let c_pw = pw.and_then(|s| CString::new(s).ok());
            let src = unsafe {
                (self.api.load_doc)(
                    c_path.as_ptr(),
                    c_pw.as_ref().map_or(ptr::null(), |s| s.as_ptr()),
                )
            };
            if src.is_null() {
                let err = unsafe { (self.api.last_error)() };
                if err == 4 {
                    bail!(failure(
                        "password",
                        nakar_language::t("The PDF to insert requires a password")
                    ));
                }
                bail!(failure(
                    "damaged",
                    nakar_language::t("Could not open PDF to insert")
                ));
            }
            let cnt = unsafe { (self.api.page_count)(src) }.max(0) as usize;
            let idx: Vec<c_int> = (0..cnt as c_int).collect();
            let ok = unsafe {
                (self.api.import_pages_by_index)(
                    self.doc,
                    src,
                    idx.as_ptr(),
                    idx.len() as c_ulong,
                    at as c_int,
                )
            };
            unsafe { (self.api.close_doc)(src) };
            ensure!(
                ok != 0,
                failure("damaged", nakar_language::t("Could not insert PDF pages"))
            );
        } else {
            self.insert_image_as_page(self.doc, at, p)?;
        }

        self.annot_pages.clear();
        self.refresh_sizes();
        *structural = true;
        Ok(())
    }
}

/// Reads the EXIF Orientation tag (0x0112) from a JPEG (returns 1..=8; 1 if missing).
fn read_jpeg_exif_orientation(bytes: &[u8]) -> u16 {
    if bytes.len() < 12 || bytes[0] != 0xFF || bytes[1] != 0xD8 {
        return 1;
    }
    let mut i = 2usize;
    while i + 4 < bytes.len() && bytes[i] == 0xFF {
        let marker = bytes[i + 1];
        if marker == 0xDA || marker == 0xD9 {
            break;
        }
        let seg_len = u16::from_be_bytes([bytes[i + 2], bytes[i + 3]]) as usize;
        if seg_len < 2 || i + 2 + seg_len > bytes.len() {
            break;
        }
        if marker == 0xE1 && seg_len > 14 && &bytes[i + 4..i + 10] == b"Exif\0\0" {
            let tiff = &bytes[i + 10..i + 2 + seg_len];
            if tiff.len() < 8 {
                return 1;
            }
            let le = &tiff[0..2] == b"II";
            let be = &tiff[0..2] == b"MM";
            if !le && !be {
                return 1;
            }
            let r16 = |o: usize| -> u16 {
                if le {
                    u16::from_le_bytes([tiff[o], tiff[o + 1]])
                } else {
                    u16::from_be_bytes([tiff[o], tiff[o + 1]])
                }
            };
            let r32 = |o: usize| -> u32 {
                if le {
                    u32::from_le_bytes([tiff[o], tiff[o + 1], tiff[o + 2], tiff[o + 3]])
                } else {
                    u32::from_be_bytes([tiff[o], tiff[o + 1], tiff[o + 2], tiff[o + 3]])
                }
            };
            let ifd0 = r32(4) as usize;
            if ifd0 + 2 > tiff.len() {
                return 1;
            }
            let count = r16(ifd0) as usize;
            for k in 0..count {
                let off = ifd0 + 2 + k * 12;
                if off + 12 > tiff.len() {
                    break;
                }
                if r16(off) == 0x0112 {
                    return r16(off + 8);
                }
            }
            return 1;
        }
        i += 2 + seg_len;
    }
    1
}

/// Inserts an image as a new page in `doc`. If it is JPEG, embeds it as-is with
/// `FPDFImageObj_LoadJpegFileInline` (respecting EXIF rotation without recompressing if orientation == 1).
pub(crate) fn insert_image_in_doc(
    api: &super::pdfium::PdfiumApi,
    doc: super::pdfium::Doc,
    at: usize,
    img_path: &Path,
) -> Result<()> {
    let raw = fs::read(img_path)
        .map_err(|_| failure("missing", nakar_language::t("Could not read image")))?;
    let is_jpeg = raw.len() > 3 && raw[0] == 0xFF && raw[1] == 0xD8 && raw[2] == 0xFF;

    if is_jpeg {
        let orient = read_jpeg_exif_orientation(&raw);
        let (jpeg_bytes, iw, ih) = if orient == 1 {
            let (w, h) = image::image_dimensions(img_path).map_err(|_| {
                failure(
                    "format",
                    nakar_language::t("Could not read JPEG dimensions"),
                )
            })?;
            (raw, w, h)
        } else {
            let mut img = image::load_from_memory(&raw)
                .map_err(|_| failure("format", nakar_language::t("Could not decode JPEG")))?;
            img = match orient {
                2 => img.fliph(),
                3 => img.rotate180(),
                4 => img.flipv(),
                5 => img.rotate90().fliph(),
                6 => img.rotate90(),
                7 => img.rotate270().fliph(),
                8 => img.rotate270(),
                _ => img,
            };
            let rgb = img.to_rgb8();
            let (w, h) = rgb.dimensions();
            let mut out = Vec::new();
            let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 90);
            enc.encode_image(&rgb)
                .map_err(|_| failure("format", nakar_language::t("Could not re-encode JPEG")))?;
            (out, w, h)
        };

        ensure!(
            iw > 0 && ih > 0,
            failure("format", nakar_language::t("Empty image"))
        );
        let scale = (842.0 / f64::from(iw.max(ih))).min(0.75);
        let pw = (f64::from(iw) * scale).max(72.0);
        let ph = (f64::from(ih) * scale).max(72.0);
        let page = unsafe { (api.page_new)(doc, at as c_int, pw, ph) };
        ensure!(
            !page.is_null(),
            failure(
                "damaged",
                nakar_language::t("Could not create page for JPEG")
            )
        );
        let obj = unsafe { (api.obj_new_image)(doc) };
        let ok = api.load_jpeg_in_obj(Some(page), obj, &jpeg_bytes);
        if !ok {
            unsafe { (api.close_page)(page) };
            bail!(failure("format", nakar_language::t("Could not embed JPEG")));
        }
        unsafe {
            (api.img_set_mat)(obj, pw, 0.0, 0.0, ph, 0.0, 0.0);
            (api.page_insert_obj)(page, obj);
            (api.page_gen_content)(page);
            (api.close_page)(page);
        }
        return Ok(());
    }

    let dyn_img = image::load_from_memory(&raw)
        .map_err(|_| failure("format", nakar_language::t("Could not read image")))?;
    let rgba = dyn_img.to_rgba8();
    let (iw, ih) = rgba.dimensions();
    ensure!(
        iw > 0 && ih > 0,
        failure("format", nakar_language::t("Empty image"))
    );

    let mut bgra = vec![0u8; (iw as usize) * (ih as usize) * 4];
    for (src, dst) in rgba
        .as_raw()
        .as_chunks::<4>()
        .0
        .iter()
        .zip(bgra.as_chunks_mut::<4>().0.iter_mut())
    {
        dst[0] = src[2];
        dst[1] = src[1];
        dst[2] = src[0];
        dst[3] = src[3];
    }
    let bmp = unsafe {
        (api.bmp_create_ex)(
            iw as c_int,
            ih as c_int,
            FPDF_BITMAP_BGRA,
            bgra.as_mut_ptr().cast(),
            (iw * 4) as c_int,
        )
    };
    ensure!(
        !bmp.is_null(),
        failure("big", nakar_language::t("Could not create bitmap"))
    );

    let scale = (842.0 / f64::from(iw.max(ih))).min(0.75);
    let pw = (f64::from(iw) * scale).max(72.0);
    let ph = (f64::from(ih) * scale).max(72.0);
    let page = unsafe { (api.page_new)(doc, at as c_int, pw, ph) };
    if page.is_null() {
        unsafe { (api.bmp_destroy)(bmp) };
        bail!(failure(
            "damaged",
            nakar_language::t("Could not create page for image")
        ));
    }
    let obj = unsafe { (api.obj_new_image)(doc) };
    unsafe {
        (api.img_set_bmp)(ptr::null_mut(), 0, obj, bmp);
        (api.bmp_destroy)(bmp);
        (api.img_set_mat)(obj, pw, 0.0, 0.0, ph, 0.0, 0.0);
        (api.page_insert_obj)(page, obj);
        (api.page_gen_content)(page);
        (api.close_page)(page);
    }
    Ok(())
}

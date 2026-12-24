//! Spreadsheets (`xlsx`/`xlsm` in pure Rust, `csv`/`tsv`, and `xls`/`ods` via soffice).
//! Supports up to 200,000 rows without blocking, guards against ZIP bombs and XML with entities (`roxmltree`).
use super::*;
use flate2::read::DeflateDecoder;
use std::{
    collections::HashMap,
    fs::File,
    io::{Read, Seek, SeekFrom},
};

const MAX_ROWS: usize = 200_000;
const MAX_COLS: usize = 256;
const MAX_XML_ENTRY: u64 = 128 * 1024 * 1024;
const MAX_BOMB_RATIO: u64 = 150;

#[derive(Clone, Default)]
pub struct Style {
    pub code: Option<String>,
    pub num_fmt_id: u32,
    pub bold: bool,
    pub italic: bool,
    pub color: String,
    pub fill: String,
    pub align: String,
}

#[derive(Clone)]
pub struct Cell {
    pub c: u16,
    pub text: String,
    pub raw: String,
    pub formula: String,
    pub style: u16,
    pub is_num: bool,
    pub num_val: Option<f64>,
}

pub struct Sheet {
    pub name: String,
    pub rows_count: usize,
    pub cols_count: usize,
    pub widths: Vec<f64>,
    pub frozen: [usize; 2],
    pub merges: Vec<[usize; 4]>, // [r0, c0, r1, c1]
    pub rows: HashMap<usize, Vec<Cell>>,
}

pub struct Book {
    pub sheets: Vec<Sheet>,
    pub styles: Vec<Style>,
    pub source: PathBuf,
    pub office: bool,
}

// ---------- Safe ZIP reader (protected against zip bombs) ----------

struct ZipEntryMeta {
    method: u16,
    comp_size: u64,
    uncomp_size: u64,
    lh_offset: u64,
}

struct ZipMini {
    file: File,
    entries: HashMap<String, ZipEntryMeta>,
}

fn u16_le(b: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([b[o], b[o + 1]])
}
fn u32_le(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}
fn u64_le(b: &[u8], o: usize) -> u64 {
    u64::from_le_bytes([
        b[o],
        b[o + 1],
        b[o + 2],
        b[o + 3],
        b[o + 4],
        b[o + 5],
        b[o + 6],
        b[o + 7],
    ])
}

impl ZipMini {
    fn open(path: &Path) -> Result<Self> {
        let mut f = File::open(path)?;
        let len = f.metadata()?.len();
        if len < 22 {
            bail!(failure(
                "damaged",
                nakar_language::t("Spreadsheet file is damaged or incomplete")
            ));
        }
        let tail_len = len.min(65_557) as usize;
        f.seek(SeekFrom::End(-(tail_len as i64)))?;
        let mut tail = vec![0u8; tail_len];
        f.read_exact(&mut tail)?;

        let eocd = (0..=tail.len() - 22)
            .rev()
            .find(|&i| &tail[i..i + 4] == b"PK\x05\x06")
            .ok_or_else(|| failure("damaged", nakar_language::t("Not a valid XLSX file")))?;

        let mut cd_size = u64::from(u32_le(&tail, eocd + 12));
        let mut cd_off = u64::from(u32_le(&tail, eocd + 16));
        if eocd >= 20 && &tail[eocd - 20..eocd - 16] == b"PK\x06\x07" {
            let z64_off = u64_le(&tail, eocd - 12);
            if z64_off + 56 <= len {
                let mut z64 = [0u8; 56];
                f.seek(SeekFrom::Start(z64_off))?;
                f.read_exact(&mut z64)?;
                if &z64[0..4] == b"PK\x06\x06" {
                    cd_size = u64_le(&z64, 40);
                    cd_off = u64_le(&z64, 48);
                }
            }
        }
        if cd_off.saturating_add(cd_size) > len || cd_size > 32 * 1024 * 1024 {
            bail!(failure("damaged", nakar_language::t("Damaged XLSX header")));
        }
        let mut cd = vec![0u8; cd_size as usize];
        f.seek(SeekFrom::Start(cd_off))?;
        f.read_exact(&mut cd)?;

        let mut entries = HashMap::new();
        let mut pos = 0usize;
        while pos + 46 <= cd.len() {
            if &cd[pos..pos + 4] != b"PK\x01\x02" {
                break;
            }
            let method = u16_le(&cd, pos + 10);
            let comp_size = u64::from(u32_le(&cd, pos + 20));
            let uncomp_size = u64::from(u32_le(&cd, pos + 24));
            let nlen = u16_le(&cd, pos + 28) as usize;
            let elen = u16_le(&cd, pos + 30) as usize;
            let clen = u16_le(&cd, pos + 32) as usize;
            let lh_offset = u64::from(u32_le(&cd, pos + 42));
            pos += 46;
            if pos + nlen + elen + clen > cd.len() {
                break;
            }
            let name = String::from_utf8_lossy(&cd[pos..pos + nlen]).into_owned();
            pos += nlen + elen + clen;
            entries.insert(
                name,
                ZipEntryMeta {
                    method,
                    comp_size,
                    uncomp_size,
                    lh_offset,
                },
            );
        }
        Ok(Self { file: f, entries })
    }

    fn read_str(&mut self, name: &str) -> Result<Option<String>> {
        let Some(m) = self.entries.get(name) else {
            return Ok(None);
        };
        if m.uncomp_size > MAX_XML_ENTRY
            || (m.uncomp_size > 16 * 1024 * 1024
                && m.uncomp_size / m.comp_size.max(1) > MAX_BOMB_RATIO)
        {
            bail!(failure(
                "big",
                nakar_language::t("XLSX file is too large or looks like a ZIP bomb")
            ));
        }
        let mut lh = [0u8; 30];
        self.file.seek(SeekFrom::Start(m.lh_offset))?;
        self.file.read_exact(&mut lh)?;
        if &lh[0..4] != b"PK\x03\x04" {
            bail!(failure("damaged", nakar_language::t("Damaged XLSX entry")));
        }
        let skip = u64::from(u16_le(&lh, 26)) + u64::from(u16_le(&lh, 28));
        self.file.seek(SeekFrom::Current(skip as i64))?;

        let mut comp = vec![0u8; m.comp_size as usize];
        self.file.read_exact(&mut comp)?;

        let bytes = match m.method {
            0 => comp,
            8 => {
                // Real decompression limit to stop bombs with lying headers.
                let limit = m
                    .comp_size
                    .saturating_mul(MAX_BOMB_RATIO)
                    .clamp(16 * 1024 * 1024, MAX_XML_ENTRY);
                let mut dec = DeflateDecoder::new(&comp[..]).take(limit + 1);
                let mut out = Vec::with_capacity((m.uncomp_size as usize).min(4 * 1024 * 1024));
                dec.read_to_end(&mut out)?;
                if out.len() as u64 > limit {
                    bail!(failure(
                        "big",
                        nakar_language::t("XLSX file exceeds the safe extraction limit")
                    ));
                }
                out
            }
            _ => bail!(failure(
                "format",
                nakar_language::t("Unsupported ZIP compression in XLSX")
            )),
        };
        Ok(Some(String::from_utf8_lossy(&bytes).into_owned()))
    }
}

// ---------- Spanish-style formatting (like docs.py) ----------

fn es_number(v: f64, decimals: Option<usize>, group: bool) -> String {
    if !v.is_finite() {
        return String::new();
    }
    let clean = if v.abs() < 1e-12 { 0.0 } else { v };
    let raw = match decimals {
        Some(d) => format!("{clean:.d$}"),
        None => {
            let r = (clean * 1e10).round() / 1e10;
            if (r - r.round()).abs() < 1e-10 && r.abs() < 1e15 {
                format!("{:.0}", r.round())
            } else {
                format!("{r}")
            }
        }
    };
    let (neg, rest) = match raw.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, raw.as_str()),
    };
    let (ip, fp) = match rest.split_once('.') {
        Some((a, b)) => (a, Some(b)),
        None => (rest, None),
    };
    let mut out = String::with_capacity(raw.len() + 8);
    if neg {
        out.push('-');
    }
    if group && ip.len() > 3 && ip.bytes().all(|b| b.is_ascii_digit()) {
        let bytes = ip.as_bytes();
        for (i, &b) in bytes.iter().enumerate() {
            if i > 0 && (bytes.len() - i).is_multiple_of(3) {
                out.push('.');
            }
            out.push(b as char);
        }
    } else {
        out.push_str(ip);
    }
    if let Some(f) = fp {
        out.push(',');
        out.push_str(f);
    }
    out
}

fn excel_serial_to_date(v: f64, has_date: bool, has_time: bool, has_sec: bool) -> String {
    if !v.is_finite() || v < -693_594.0 || v > 2_958_465.0 {
        return es_number(v, None, false);
    }
    let days_i = v.floor() as i64;
    let frac = (v - v.floor()).clamp(0.0, 0.999_999);
    let secs_total = (frac * 86_400.0).round() as u32;
    let h = (secs_total / 3600) % 24;
    let m = (secs_total / 60) % 60;
    let s = secs_total % 60;

    // 1899-12-30 in days since 1970-01-01 = -25569
    let z = days_i - 25_569 + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let give = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * give + 2) / 153;
    let day = give - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + i64::from(month <= 2);

    if has_date && has_time {
        format!("{day:02}/{month:02}/{year:04} {h:02}:{m:02}")
    } else if has_time {
        if has_sec {
            format!("{h:02}:{m:02}:{s:02}")
        } else {
            format!("{h:02}:{m:02}")
        }
    } else {
        format!("{day:02}/{month:02}/{year:04}")
    }
}

fn builtin_fmt(id: u32) -> Option<&'static str> {
    match id {
        1 => Some("0"),
        2 => Some("0.00"),
        3 => Some("#,##0"),
        4 => Some("#,##0.00"),
        9 => Some("0%"),
        10 => Some("0.00%"),
        14..=17 => Some("dd/mm/yyyy"),
        18..=21 | 45..=47 => Some("hh:mm"),
        22 => Some("dd/mm/yyyy hh:mm"), // untranslated
        37 | 38 => Some("#,##0"),
        39 | 40 => Some("#,##0.00"),
        _ => None,
    }
}

fn format_number(mut v: f64, sty: &Style) -> (String, bool) {
    let code = sty.code.as_deref().or_else(|| builtin_fmt(sty.num_fmt_id));
    let Some(raw_code) = code else {
        return (es_number(v, None, false), false);
    };
    if raw_code.eq_ignore_ascii_case("general") {
        return (es_number(v, None, false), false);
    }
    let first_sec = raw_code.split(';').next().unwrap_or(raw_code);
    // Strips quoted literals and color/language brackets
    let mut clean = String::new();
    let mut in_q = false;
    let mut in_b = false;
    let mut esc = false;
    for ch in first_sec.chars() {
        if esc {
            esc = false;
            continue;
        }
        if ch == '\\' {
            esc = true;
            continue;
        }
        if ch == '"' {
            in_q = !in_q;
            continue;
        }
        if !in_q && ch == '[' {
            in_b = true;
            continue;
        }
        if in_b {
            if ch == ']' {
                in_b = false;
            }
            continue;
        }
        if !in_q {
            clean.push(ch.to_ascii_lowercase());
        }
    }

    let has_time = clean.contains(':');
    let has_date =
        (clean.contains('d') || clean.contains('y')) || (clean.contains('m') && !has_time);
    if (has_date && !clean.contains('0'))
        || (has_time && (clean.contains('h') || clean.contains('s')))
    {
        return (
            excel_serial_to_date(v, has_date, has_time, clean.contains('s')),
            true,
        );
    }

    let pct = clean.contains('%');
    if pct {
        v *= 100.0;
    }
    let (int_pat, dec_pat) = clean.split_once('.').unwrap_or((&clean, ""));
    let dec = if !dec_pat.is_empty() {
        Some(
            dec_pat
                .chars()
                .take_while(|&c| c == '0' || c == '#')
                .count(),
        )
    } else if int_pat.contains('0') || int_pat.contains('#') {
        Some(0)
    } else {
        None
    };
    let mut s = es_number(v, dec, int_pat.contains(','));
    for cur in ["€", "US$", "$", "£", "¥"] {
        if let Some(pos) = first_sec.find(cur) {
            let zero_pos = first_sec.find('0').unwrap_or(usize::MAX);
            s = if pos < zero_pos {
                format!("{cur} {s}")
            } else {
                format!("{s} {cur}")
            };
            break;
        }
    }
    if pct {
        s.push_str(" %");
    }
    (s, false)
}

fn col_index(cell_ref: &str) -> usize {
    let mut n = 0usize;
    for b in cell_ref.bytes() {
        if b.is_ascii_alphabetic() {
            n = n * 26 + usize::from(b.to_ascii_uppercase() - b'A' + 1);
        } else {
            break;
        }
    }
    n.saturating_sub(1)
}

fn row_index(cell_ref: &str) -> usize {
    let digits = cell_ref.trim_start_matches(|c: char| c.is_ascii_alphabetic());
    digits.parse::<usize>().unwrap_or(1).saturating_sub(1)
}

fn parse_range(r: &str) -> Option<[usize; 4]> {
    let (a, b) = r.split_once(':')?;
    Some([row_index(a), col_index(a), row_index(b), col_index(b)])
}

fn argb_a_hex(rgb: Option<&str>) -> String {
    let Some(s) = rgb else { return String::new() };
    if s.len() == 8 && !s.starts_with("00") {
        format!("#{}", &s[2..])
    } else if s.len() == 6 {
        format!("#{s}")
    } else {
        String::new()
    }
}

impl Book {
    pub fn open_xlsx(path: &Path, source: PathBuf, office: bool) -> Result<Self> {
        let mut z = ZipMini::open(path)?;

        // 1. Shared strings
        let mut shared = Vec::new();
        if let Some(xml) = z.read_str("xl/sharedStrings.xml")? {
            let doc = roxmltree::Document::parse(&xml)
                .map_err(|_| failure("damaged", nakar_language::t("Invalid shared strings XML")))?;
            for si in doc
                .root_element()
                .children()
                .filter(|n| n.has_tag_name("si"))
            {
                let mut s = String::new();
                for t in si.descendants().filter(|n| n.has_tag_name("t")) {
                    if let Some(txt) = t.text() {
                        s.push_str(txt);
                    }
                }
                shared.push(s);
            }
        }

        // 2. Styles
        let mut styles = Vec::new();
        if let Some(xml) = z.read_str("xl/styles.xml")?
            && let Ok(doc) = roxmltree::Document::parse(&xml)
        {
            let mut codes: HashMap<u32, String> = HashMap::new();
            for nf in doc.descendants().filter(|n| n.has_tag_name("numFmt")) {
                if let (Some(id), Some(code)) = (
                    nf.attribute("numFmtId").and_then(|s| s.parse::<u32>().ok()),
                    nf.attribute("formatCode"),
                ) {
                    codes.insert(id, code.to_string());
                }
            }
            let mut fonts = Vec::new();
            if let Some(fnode) = doc.descendants().find(|n| n.has_tag_name("fonts")) {
                for f in fnode.children().filter(|n| n.has_tag_name("font")) {
                    let bold = f
                        .children()
                        .find(|n| n.has_tag_name("b"))
                        .is_some_and(|n| !matches!(n.attribute("val"), Some("0" | "false")));
                    let italic = f
                        .children()
                        .find(|n| n.has_tag_name("i"))
                        .is_some_and(|n| !matches!(n.attribute("val"), Some("0" | "false")));
                    let color = argb_a_hex(
                        f.children()
                            .find(|n| n.has_tag_name("color"))
                            .and_then(|n| n.attribute("rgb")),
                    );
                    fonts.push((bold, italic, color));
                }
            }
            let mut fills = Vec::new();
            if let Some(fnode) = doc.descendants().find(|n| n.has_tag_name("fills")) {
                for f in fnode.children().filter(|n| n.has_tag_name("fill")) {
                    let fill = f
                        .children()
                        .find(|n| n.has_tag_name("patternFill"))
                        .filter(|p| p.attribute("patternType") == Some("solid"))
                        .and_then(|p| p.children().find(|n| n.has_tag_name("fgColor")))
                        .map(|c| argb_a_hex(c.attribute("rgb")))
                        .unwrap_or_default();
                    fills.push(fill);
                }
            }
            if let Some(xfs) = doc.descendants().find(|n| n.has_tag_name("cellXfs")) {
                for xf in xfs.children().filter(|n| n.has_tag_name("xf")) {
                    let nid = xf
                        .attribute("numFmtId")
                        .and_then(|s| s.parse().ok())
                        .unwrap_or(0);
                    let fid = xf
                        .attribute("fontId")
                        .and_then(|s| s.parse::<usize>().ok())
                        .unwrap_or(0);
                    let flid = xf
                        .attribute("fillId")
                        .and_then(|s| s.parse::<usize>().ok())
                        .unwrap_or(0);
                    let (bold, italic, color) = fonts.get(fid).cloned().unwrap_or_default();
                    let fill = fills.get(flid).cloned().unwrap_or_default();
                    let align = xf
                        .children()
                        .find(|n| n.has_tag_name("alignment"))
                        .and_then(|a| a.attribute("horizontal"))
                        .unwrap_or("")
                        .to_string();
                    styles.push(Style {
                        code: codes.get(&nid).cloned(),
                        num_fmt_id: nid,
                        bold,
                        italic,
                        color,
                        fill,
                        align,
                    });
                }
            }
        }
        if styles.is_empty() {
            styles.push(Style::default());
        }

        // 3. Workbook + relaciones
        let wb_xml = z
            .read_str("xl/workbook.xml")?
            .ok_or_else(|| failure("damaged", nakar_language::t("Not a valid spreadsheet")))?;
        let wb_doc = roxmltree::Document::parse(&wb_xml)
            .map_err(|_| failure("damaged", nakar_language::t("Invalid XLSX workbook XML")))?;

        let mut rels: HashMap<String, String> = HashMap::new();
        if let Some(rxml) = z.read_str("xl/_rels/workbook.xml.rels")?
            && let Ok(rdoc) = roxmltree::Document::parse(&rxml)
        {
            for r in rdoc
                .descendants()
                .filter(|n| n.has_tag_name("Relationship"))
            {
                if let (Some(id), Some(tgt)) = (r.attribute("Id"), r.attribute("Target")) {
                    let full = if let Some(s) = tgt.strip_prefix('/') {
                        s.to_string()
                    } else if tgt.starts_with("xl/") {
                        tgt.to_string()
                    } else {
                        format!("xl/{tgt}")
                    };
                    rels.insert(id.to_string(), full);
                }
            }
        }

        let mut sheets = Vec::new();
        for sh in wb_doc.descendants().filter(|n| n.has_tag_name("sheet")) {
            if matches!(sh.attribute("state"), Some("hidden" | "veryHidden")) {
                continue;
            }
            let name = sh
                .attribute("name")
                .unwrap_or(nakar_language::t("Sheet"))
                .to_string();
            let rid = sh
                .attributes()
                .find(|a| a.name() == "id")
                .map(|a| a.value())
                .unwrap_or("");
            let Some(part) = rels.get(rid).cloned() else {
                continue;
            };
            let Some(sxml) = z.read_str(&part)? else {
                continue;
            };
            let sdoc = roxmltree::Document::parse(&sxml)
                .map_err(|_| failure("damaged", nakar_language::t("Invalid XLSX sheet XML")))?;
            sheets.push(parse_xml_sheet(name, &sdoc, &shared, &styles));
        }

        Ok(Self {
            sheets,
            styles,
            source,
            office,
        })
    }

    pub fn open_csv(path: &Path) -> Result<Self> {
        let bytes = fs::read(path)?;
        if bytes.len() > 64 * 1024 * 1024 {
            bail!(failure("big", nakar_language::t("CSV file is too large")));
        }
        let text = if let Some(rest) = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
            String::from_utf8_lossy(rest).into_owned()
        } else if let Ok(s) = std::str::from_utf8(&bytes) {
            s.to_string()
        } else {
            bytes.iter().map(|&b| b as char).collect()
        };

        let is_tsv = path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("tsv"));
        let sep = if is_tsv { '\t' } else { guess_separator(&text) };

        let mut rows: HashMap<usize, Vec<Cell>> = HashMap::new();
        let mut max_col = 0usize;
        let parsed = parse_csv(&text, sep, MAX_ROWS);
        let rows_count = parsed.len();
        for (ri, r) in parsed.into_iter().enumerate() {
            let mut row_cells = Vec::new();
            for (ci, val) in r.into_iter().take(MAX_COLS).enumerate() {
                if val.is_empty() {
                    continue;
                }
                max_col = max_col.max(ci + 1);
                let parsed_num = val
                    .replace(',', ".")
                    .parse::<f64>()
                    .ok()
                    .filter(|v| v.is_finite());
                let is_num = parsed_num.is_some();
                row_cells.push(Cell {
                    c: ci as u16,
                    text: val.clone(),
                    raw: val,
                    formula: String::new(),
                    style: 0,
                    is_num,
                    num_val: parsed_num,
                });
            }
            if !row_cells.is_empty() {
                rows.insert(ri, row_cells);
            }
        }

        let name = path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        Ok(Self {
            sheets: vec![Sheet {
                name,
                rows_count,
                cols_count: max_col,
                widths: vec![14.0; max_col],
                frozen: [0, 0],
                merges: Vec::new(),
                rows,
            }],
            styles: vec![Style::default()],
            source: path.to_path_buf(),
            office: false,
        })
    }

    pub fn info(&self) -> V {
        let (size, modified) = file_size_mtime(&self.source);
        json!({
            "kind": "sheet",
            "pages": self.sheets.len(),
            "sizes": [],
            "sheets": self.sheets_summary(),
            "title": self.source.file_stem().unwrap_or_default().to_string_lossy(),
            "author": "",
            "created": "",
            "modified": modified,
            "size": size,
            "producer": "",
            "pdfVersion": "",
            "encrypted": false,
            "canEdit": false,
            "canCopy": true,
            "hasForm": false,
            "hasOutline": false,
            "source": self.source,
            "office": self.office,
        })
    }

    pub fn summary(
        &self,
        sheet_idx: usize,
        r0: usize,
        c0: usize,
        r1: usize,
        c1: usize,
    ) -> Result<V> {
        let sh = self
            .sheets
            .get(sheet_idx)
            .ok_or_else(|| failure("input", nakar_language::t("Sheet out of range")))?;
        if sh.rows_count == 0 || sh.cols_count == 0 {
            return Ok(
                json!({"count": 0, "numbers": 0, "sum": 0.0, "avg": 0.0, "min": 0.0, "max": 0.0}),
            );
        }
        let r_end = r1.min(sh.rows_count - 1);
        let c_start = c0.min(u16::MAX as usize) as u16;
        let c_end = c1.min(sh.cols_count - 1).min(u16::MAX as usize) as u16;
        let mut count = 0usize;
        let mut numbers = 0usize;
        let mut sum = 0.0f64;
        let mut min_v = f64::INFINITY;
        let mut max_v = f64::NEG_INFINITY;

        for r in r0..=r_end {
            let Some(rc) = sh.rows.get(&r) else { continue };
            for cel in rc {
                if cel.c < c_start || cel.c > c_end {
                    continue;
                }
                if !cel.text.is_empty() {
                    count += 1;
                }
                if let Some(v) = cel.num_val {
                    numbers += 1;
                    sum += v;
                    if v < min_v {
                        min_v = v;
                    }
                    if v > max_v {
                        max_v = v;
                    }
                }
            }
        }
        let (avg, min_o, max_o) = if numbers > 0 {
            (sum / numbers as f64, min_v, max_v)
        } else {
            (0.0, 0.0, 0.0)
        };
        Ok(json!({
            "count": count,
            "numbers": numbers,
            "sum": sum,
            "avg": avg,
            "min": min_o,
            "max": max_o,
        }))
    }

    pub fn copy(&self, sheet_idx: usize, r0: usize, c0: usize, r1: usize, c1: usize) -> Result<V> {
        const MAX_COPY: usize = 5 * 1024 * 1024;
        let sh = self
            .sheets
            .get(sheet_idx)
            .ok_or_else(|| failure("input", nakar_language::t("Sheet out of range")))?;
        if sh.rows_count == 0 || sh.cols_count == 0 || r0 > r1 || c0 > c1 {
            return Ok(json!({"text": ""}));
        }
        let r_end = r1.min(sh.rows_count - 1);
        let c_end = c1.min(sh.cols_count - 1);
        let mut out = String::new();
        let mut row_map: HashMap<u16, &str> = HashMap::new();

        'rows: for r in r0..=r_end {
            if r > r0 {
                if out.len() + 1 > MAX_COPY {
                    break 'rows;
                }
                out.push('\n');
            }
            row_map.clear();
            if let Some(rc) = sh.rows.get(&r) {
                for cel in rc {
                    if usize::from(cel.c) >= c0 && usize::from(cel.c) <= c_end {
                        row_map.insert(cel.c, cel.text.as_str());
                    }
                }
            }
            for c in c0..=c_end {
                if c > c0 {
                    if out.len() + 1 > MAX_COPY {
                        break 'rows;
                    }
                    out.push('\t');
                }
                if let Some(&val) = row_map.get(&(c as u16)) {
                    let need_q = val.contains(['\t', '\n', '\r', '"']);
                    let add_len = if need_q { val.len() + 4 } else { val.len() };
                    if out.len() + add_len > MAX_COPY {
                        break 'rows;
                    }
                    if need_q {
                        out.push('"');
                        for ch in val.chars() {
                            if ch == '"' {
                                out.push('"');
                            }
                            out.push(ch);
                        }
                        out.push('"');
                    } else {
                        out.push_str(val);
                    }
                }
            }
        }
        Ok(json!({"text": out}))
    }

    pub fn sheets_summary(&self) -> Vec<V> {
        self.sheets
            .iter()
            .map(|h| {
                json!({
                    "name": h.name,
                    "rows": h.rows_count,
                    "cols": h.cols_count,
                    "widths": h.widths,
                    "frozen": h.frozen,
                })
            })
            .collect()
    }

    pub fn cells(&self, sheet_idx: usize, row_start: usize, count: usize) -> Result<V> {
        let sh = self
            .sheets
            .get(sheet_idx)
            .ok_or_else(|| failure("input", nakar_language::t("Sheet out of range")))?;
        let end = (row_start + count.min(2000)).min(sh.rows_count);
        let mut cells = Vec::new();
        for r in row_start..end {
            if let Some(rc) = sh.rows.get(&r) {
                for cel in rc {
                    let sty = self
                        .styles
                        .get(usize::from(cel.style))
                        .unwrap_or(&self.styles[0]);
                    let align = if !sty.align.is_empty() {
                        sty.align.as_str()
                    } else if cel.is_num {
                        "right"
                    } else {
                        "left"
                    };
                    cells.push(json!({
                        "r": r,
                        "c": cel.c,
                        "text": cel.text,
                        "raw": cel.raw,
                        "formula": cel.formula,
                        "b": sty.bold,
                        "i": sty.italic,
                        "color": sty.color,
                        "fill": sty.fill,
                        "align": align,
                    }));
                }
            }
        }
        let merges: Vec<[usize; 4]> = sh
            .merges
            .iter()
            .copied()
            .filter(|m| m[2] >= row_start && m[0] < end)
            .collect();
        Ok(json!({
            "sheet": sheet_idx,
            "row": row_start,
            "rows": end.saturating_sub(row_start),
            "cells": cells,
            "merges": merges,
        }))
    }

    pub fn search(
        &self,
        q: &str,
        match_case: bool,
        whole: bool,
        cancel: &AtomicBool,
        req_id: Option<&V>,
    ) -> Result<usize> {
        let needle = pdfium::fold_text(q.trim(), match_case);
        if needle.is_empty() {
            return Ok(0);
        }
        let mut total = 0usize;
        for (si, sh) in self.sheets.iter().enumerate() {
            let mut batch = Vec::new();
            for r in 0..sh.rows_count {
                if r & 1023 == 0 && cancel.load(Ordering::Relaxed) {
                    bail!(failure("cancelled", nakar_language::t("Search cancelled")));
                }
                let Some(rc) = sh.rows.get(&r) else { continue };
                for cel in rc {
                    let has = pdfium::fold_text(&cel.text, match_case);
                    if let Some(pos) = has.find(&needle) {
                        if whole {
                            let ok_l = pos == 0
                                || !has[..pos]
                                    .chars()
                                    .next_back()
                                    .is_some_and(char::is_alphanumeric);
                            let ok_r = pos + needle.len() >= has.len()
                                || !has[pos + needle.len()..]
                                    .chars()
                                    .next()
                                    .is_some_and(char::is_alphanumeric);
                            if !ok_l || !ok_r {
                                continue;
                            }
                        }
                        total += 1;
                        batch.push(json!({
                            "sheet": si,
                            "row": r,
                            "col": cel.c,
                            "before": "",
                            "hit": cel.text,
                            "after": "",
                        }));
                        if batch.len() >= 100 {
                            let mut msg = json!({"chunk": batch});
                            if let Some(id_v) = req_id {
                                msg["id"] = id_v.clone();
                            }
                            emit(msg)?;
                            batch.clear();
                        }
                    }
                }
            }
            if !batch.is_empty() {
                let mut msg = json!({"chunk": batch});
                if let Some(id_v) = req_id {
                    msg["id"] = id_v.clone();
                }
                emit(msg)?;
            }
        }
        Ok(total)
    }
}

fn parse_xml_sheet(
    name: String,
    doc: &roxmltree::Document<'_>,
    shared: &[String],
    styles: &[Style],
) -> Sheet {
    let mut frozen = [0usize, 0usize];
    if let Some(pane) = doc.descendants().find(|n| n.has_tag_name("pane"))
        && pane.attribute("state") == Some("frozen")
    {
        frozen[0] = pane
            .attribute("ySplit")
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);
        frozen[1] = pane
            .attribute("xSplit")
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);
    }

    let mut width_map: HashMap<usize, f64> = HashMap::new();
    for col in doc.descendants().filter(|n| n.has_tag_name("col")) {
        let w: f64 = if matches!(col.attribute("hidden"), Some("1" | "true")) {
            0.0
        } else {
            col.attribute("width")
                .and_then(|s| s.parse().ok())
                .unwrap_or(8.43)
        };
        let min = col
            .attribute("min")
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(1)
            .saturating_sub(1);
        let max = col
            .attribute("max")
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(min + 1)
            .min(MAX_COLS);
        for i in min..max {
            width_map.insert(i, w);
        }
    }

    let mut merges = Vec::new();
    for mc in doc.descendants().filter(|n| n.has_tag_name("mergeCell")) {
        if let Some(r) = mc.attribute("ref").and_then(parse_range) {
            merges.push(r);
        }
    }

    let mut rows: HashMap<usize, Vec<Cell>> = HashMap::new();
    let mut max_row = 0usize;
    let mut max_col = 0usize;

    if let Some(sd) = doc.descendants().find(|n| n.has_tag_name("sheetData")) {
        for (idx, row) in sd.children().filter(|n| n.has_tag_name("row")).enumerate() {
            let ri = row
                .attribute("r")
                .and_then(|s| s.parse::<usize>().ok())
                .map_or(idx, |n| n.saturating_sub(1));
            if ri >= MAX_ROWS {
                break;
            }
            let mut rcells = Vec::new();
            for c in row.children().filter(|n| n.has_tag_name("c")) {
                let ci = c.attribute("r").map_or(rcells.len(), col_index);
                if ci >= MAX_COLS {
                    continue;
                }
                let ty = c.attribute("t").unwrap_or("n");
                let sidx = c
                    .attribute("s")
                    .and_then(|s| s.parse::<usize>().ok())
                    .unwrap_or(0)
                    .min(styles.len().saturating_sub(1));
                let sty = &styles[sidx];
                let val_txt = c
                    .children()
                    .find(|n| n.has_tag_name("v"))
                    .and_then(|n| n.text())
                    .unwrap_or("");
                let formula = c
                    .children()
                    .find(|n| n.has_tag_name("f"))
                    .and_then(|n| n.text())
                    .unwrap_or("")
                    .to_string();

                let mut is_num = false;
                let mut num_val = None;
                let (text, raw) = match ty {
                    "s" => {
                        let i = val_txt.parse::<usize>().unwrap_or(usize::MAX);
                        let s = shared.get(i).cloned().unwrap_or_default();
                        (s.clone(), s)
                    }
                    "inlineStr" => {
                        let mut s = String::new();
                        for t in c.descendants().filter(|n| n.has_tag_name("t")) {
                            if let Some(tx) = t.text() {
                                s.push_str(tx);
                            }
                        }
                        (s.clone(), s)
                    }
                    "b" => {
                        let b = if val_txt == "1" { "VERDADERO" } else { "FALSO" };
                        (b.to_string(), val_txt.to_string())
                    }
                    "str" | "e" => (val_txt.to_string(), val_txt.to_string()),
                    _ if !val_txt.is_empty() => {
                        if let Ok(num) = val_txt.parse::<f64>() {
                            let (fmt_s, is_date) = format_number(num, sty);
                            is_num = !is_date;
                            if !is_date && num.is_finite() {
                                num_val = Some(num);
                            }
                            (fmt_s, val_txt.to_string())
                        } else {
                            (val_txt.to_string(), val_txt.to_string())
                        }
                    }
                    _ => (String::new(), String::new()),
                };

                if text.is_empty() && formula.is_empty() && sty.fill.is_empty() {
                    continue;
                }
                max_row = max_row.max(ri + 1);
                max_col = max_col.max(ci + 1);
                rcells.push(Cell {
                    c: ci as u16,
                    text,
                    raw,
                    formula,
                    style: sidx as u16,
                    is_num,
                    num_val,
                });
            }
            if !rcells.is_empty() {
                rows.insert(ri, rcells);
            }
        }
    }

    let widths: Vec<f64> = (0..max_col)
        .map(|i| *width_map.get(&i).unwrap_or(&10.0))
        .collect();
    Sheet {
        name,
        rows_count: max_row,
        cols_count: max_col,
        widths,
        frozen,
        merges,
        rows,
    }
}

fn guess_separator(text: &str) -> char {
    let sample: Vec<&str> = text
        .lines()
        .take(20)
        .filter(|l| !l.trim().is_empty())
        .collect();
    let mut best = ',';
    let mut best_score = 0usize;
    for sep in [',', ';', '\t', '|'] {
        let counts: Vec<usize> = sample.iter().map(|l| l.matches(sep).count()).collect();
        let non_zero = counts.iter().filter(|&&c| c > 0).count();
        if non_zero == 0 {
            continue;
        }
        let first = counts[0];
        let consistent = counts.iter().filter(|&&c| c == first && c > 0).count();
        let score = consistent * 10 + non_zero;
        if score > best_score {
            best_score = score;
            best = sep;
        }
    }
    best
}

fn parse_csv(text: &str, sep: char, max_rows: usize) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut cell = String::new();
    let mut in_q = false;
    let mut it = text.chars().peekable();
    while let Some(c) = it.next() {
        if in_q {
            if c == '"' {
                if it.peek() == Some(&'"') {
                    it.next();
                    cell.push('"');
                } else {
                    in_q = false;
                }
            } else {
                cell.push(c);
            }
        } else if c == '"' && cell.is_empty() {
            in_q = true;
        } else if c == sep {
            row.push(std::mem::take(&mut cell));
        } else if c == '\r' {
            if it.peek() == Some(&'\n') {
                it.next();
            }
            row.push(std::mem::take(&mut cell));
            rows.push(std::mem::take(&mut row));
            if rows.len() >= max_rows {
                break;
            }
        } else if c == '\n' {
            row.push(std::mem::take(&mut cell));
            rows.push(std::mem::take(&mut row));
            if rows.len() >= max_rows {
                break;
            }
        } else {
            cell.push(c);
        }
    }
    if (!cell.is_empty() || !row.is_empty()) && rows.len() < max_rows {
        row.push(cell);
        rows.push(row);
    }
    rows
}

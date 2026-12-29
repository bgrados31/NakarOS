//! Read-only spreadsheet viewer (`Table.qml` parity): frozen rows & columns, row/column headers,
//! 100-row chunked loading, merged cells, formulas toggle, range selection + summary, and search highlights.
use crate::App;
use crate::model::{CellData, SheetMeta, SheetSummary, format_sheet_num, parse_hex_color, plural};
use nakar_kit::{
    blood,
    parts::font,
    words::{fill, say},
};
use rune::{
    Align, Color, Cursor, El, Key, KeyEvent, Mods, col, el, row, text,
};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};

pub const CHUNK_STEP: usize = 100;

#[derive(Debug, Default)]
pub struct TableState {
    pub sheet: usize,
    pub formulas: bool,
    pub mag: f64,
    pub scroll_x: f32,
    pub scroll_y: f32,
    pub a: (usize, usize), // (row, col)
    pub b: (usize, usize),
    pub chunks: HashMap<usize, HashMap<(usize, usize), CellData>>,
    pub asked: HashSet<usize>,
    pub merges: Vec<[usize; 4]>,
    pub summary: Option<SheetSummary>,
    pub summary_seq: u64,
}

impl TableState {
    pub fn new() -> Self {
        Self { mag: 1.0, ..Self::default() }
    }

    pub fn reset(&mut self, sheet_idx: usize) {
        self.sheet = sheet_idx;
        self.scroll_x = 0.0;
        self.scroll_y = 0.0;
        self.a = (0, 0);
        self.b = (0, 0);
        self.chunks.clear();
        self.asked.clear();
        self.merges.clear();
        self.summary = None;
    }

    pub fn zone(&self) -> (usize, usize, usize, usize) {
        (
            self.a.0.min(self.b.0),
            self.a.1.min(self.b.1),
            self.a.0.max(self.b.0),
            self.a.1.max(self.b.1),
        )
    }

    pub fn several(&self) -> bool {
        let (r0, c0, r1, c1) = self.zone();
        r0 != r1 || c0 != c1
    }

    pub fn place_label(&self) -> String {
        let (r0, c0, r1, c1) = self.zone();
        let start = format!("{}{}", blood::docs_col_letter(c0), r0 + 1);
        if r0 != r1 || c0 != c1 {
            format!("{start}:{}{}", blood::docs_col_letter(c1), r1 + 1)
        } else {
            start
        }
    }

    pub fn stat_text(&self) -> String {
        let Some(st) = self.summary.as_ref() else { return String::new() };
        let vals = plural(st.count as usize, "value", "values");
        if st.numbers > 0 {
            fill(
                "Sum %1   ·   Avg %2   ·   %3",
                &[&format_sheet_num(st.sum), &format_sheet_num(st.avg), &vals],
            )
        } else {
            vals
        }
    }

    pub fn cell(&self, r: usize, c: usize) -> Option<&CellData> {
        self.chunks.get(&(r / CHUNK_STEP))?.get(&(r, c))
    }

    pub fn cell_text(&self, d: Option<&CellData>) -> String {
        let Some(d) = d else { return String::new() };
        if self.formulas && !d.formula.is_empty() {
            format!("={}", d.formula)
        } else {
            d.text.clone()
        }
    }

    pub fn merge_at(&self, r: usize, c: usize) -> Option<[usize; 4]> {
        self.merges
            .iter()
            .copied()
            .find(|m| r >= m[0] && r <= m[2] && c >= m[1] && c <= m[3])
    }

    pub fn row_h(&self) -> f32 {
        (26.0 * self.mag).round() as f32
    }

    pub fn head_h(&self) -> f32 {
        (26.0 * self.mag.max(0.8)).round() as f32
    }

    pub fn head_w(&self, rows: usize) -> f32 {
        let digits = rows.max(1).to_string().len() as f64;
        ((18.0 + 9.0 * digits) * self.mag.max(0.8)).round() as f32
    }

    pub fn col_xs(&self, meta: &SheetMeta) -> Vec<f32> {
        let mut xs = Vec::with_capacity(meta.cols + 1);
        xs.push(0.0);
        for c in 0..meta.cols {
            let w_chars = meta.widths.get(c).copied().unwrap_or(9.0);
            let w = ((w_chars * 7.6 + 10.0).clamp(24.0, 480.0) * self.mag).round() as f32;
            xs.push(xs[c] + w);
        }
        xs
    }

    pub fn col_at(xs: &[f32], x: f32) -> usize {
        if xs.len() <= 1 {
            return 0;
        }
        let cols = xs.len() - 1;
        let mut lo = 0usize;
        let mut hi = cols - 1;
        while lo < hi {
            let mid = (lo + hi + 1) >> 1;
            if xs[mid] <= x {
                lo = mid;
            } else {
                hi = mid - 1;
            }
        }
        lo
    }

    pub fn ingest_chunk(&mut self, chunk_idx: usize, v: &Value) {
        let mut map = HashMap::new();
        if let Some(arr) = v.get("cells").and_then(Value::as_array) {
            for item in arr {
                if let Some(cd) = CellData::from_json(item) {
                    map.insert((cd.r, cd.c), cd);
                }
            }
        }
        self.chunks.insert(chunk_idx, map);
        if let Some(ms) = v.get("merges").and_then(Value::as_array) {
            for m in ms {
                if let Some(a) = m.as_array()
                    && a.len() == 4
                    && let (Some(r0), Some(c0), Some(r1), Some(c1)) = (
                        a[0].as_u64(),
                        a[1].as_u64(),
                        a[2].as_u64(),
                        a[3].as_u64(),
                    )
                {
                    let g = [r0 as usize, c0 as usize, r1 as usize, c1 as usize];
                    if !self.merges.contains(&g) {
                        self.merges.push(g);
                    }
                }
            }
        }
        // Evict distant chunks when > 60 loaded
        if self.chunks.len() > 60 {
            let mut keys: Vec<usize> = self.chunks.keys().copied().collect();
            keys.sort_by_key(|&k| std::cmp::Reverse(k.abs_diff(chunk_idx)));
            for k in keys.into_iter().take(20) {
                self.chunks.remove(&k);
                self.asked.remove(&k);
            }
        }
    }
}

impl App {
    pub fn table_meta(&self) -> Option<&SheetMeta> {
        self.doc_info.as_ref()?.sheets.get(self.table.sheet)
    }

    pub fn table_show(&mut self, idx: usize) {
        let count = self.doc_info.as_ref().map_or(0, |i| i.sheets.len());
        if count == 0 {
            return;
        }
        let clamped = idx.min(count - 1);
        self.table.reset(clamped);
        self.table_fetch_visible();
    }

    pub fn table_fetch_visible(&mut self) {
        let Some(meta) = self.table_meta().cloned() else { return };
        if meta.rows == 0 {
            return;
        }
        let rh = self.table.row_h().max(1.0);
        let first_r = (self.table.scroll_y / rh).floor().max(0.0) as usize;
        let vis_rows = (self.last_h.get() / rh).ceil().max(10.0) as usize;
        let first_chunk = first_r / CHUNK_STEP;
        let last_chunk = ((first_r + vis_rows).min(meta.rows.saturating_sub(1)) / CHUNK_STEP + 1)
            .min(meta.rows.saturating_sub(1) / CHUNK_STEP);
        let mut want = Vec::new();
        if meta.frozen_r > 0 {
            want.push(0);
        }
        for c in first_chunk..=last_chunk {
            if !want.contains(&c) {
                want.push(c);
            }
        }
        let sh = self.table.sheet;
        let ep = self.doc_epoch;
        for c in want {
            if self.table.asked.contains(&c) {
                continue;
            }
            self.table.asked.insert(c);
            if let Some(talk) = self.talk.as_mut() {
                talk.ask(
                    "cells", // untranslated
                    json!({"sheet": sh, "row": c * CHUNK_STEP, "rows": CHUNK_STEP}),
                    move |v, s, _| {
                        if s.doc_epoch != ep || s.table.sheet != sh {
                            return;
                        }
                        if v.get("ok").and_then(Value::as_bool) == Some(true) {
                            s.table.ingest_chunk(c, &v);
                        } else {
                            s.table.asked.remove(&c);
                        }
                    },
                );
            }
        }
    }

    pub fn table_request_summary(&mut self) {
        self.table.summary = None;
        if !self.table.several() {
            return;
        }
        self.table.summary_seq += 1;
        let seq = self.table.summary_seq;
        let sh = self.table.sheet;
        let (r0, c0, r1, c1) = self.table.zone();
        if let Some(talk) = self.talk.as_mut() {
            talk.ask(
                "summary", // untranslated
                json!({"sheet": sh, "r0": r0, "c0": c0, "r1": r1, "c1": c1}),
                move |v, s, _| {
                    if s.table.summary_seq != seq || v.get("ok").and_then(Value::as_bool) != Some(true) {
                        return;
                    }
                    s.table.summary = Some(SheetSummary {
                        count: v.get("count").and_then(Value::as_u64).unwrap_or(0),
                        numbers: v.get("numbers").and_then(Value::as_u64).unwrap_or(0),
                        sum: v.get("sum").and_then(Value::as_f64).unwrap_or(0.0),
                        avg: v.get("avg").and_then(Value::as_f64).unwrap_or(0.0),
                    });
                },
            );
        }
    }

    pub fn table_select_cell(&mut self, r: usize, c: usize, shift: bool) {
        let Some(meta) = self.table_meta() else { return };
        let rr = r.min(meta.rows.saturating_sub(1));
        let cc = c.min(meta.cols.saturating_sub(1));
        let (rr, cc) = if let Some(m) = self.table.merge_at(rr, cc) { (m[0], m[1]) } else { (rr, cc) };
        if !shift {
            self.table.a = (rr, cc);
        }
        self.table.b = (rr, cc);
        self.table_ensure_visible();
        self.table_request_summary();
    }

    pub fn table_go(&mut self, sheet: usize, r: usize, c: usize) {
        if sheet != self.table.sheet {
            self.table_show(sheet);
        }
        self.table.a = (r, c);
        self.table.b = (r, c);
        self.table_ensure_visible();
        self.table_fetch_visible();
    }

    pub fn table_ensure_visible(&mut self) {
        let Some(meta) = self.table_meta().cloned() else { return };
        let rh = self.table.row_h();
        let xs = self.table.col_xs(&meta);
        let frozen_r = meta.frozen_r.min(12).min(meta.rows);
        let frozen_c = meta.frozen_c.min(6).min(meta.cols);
        let fx = xs.get(frozen_c).copied().unwrap_or(0.0);
        let fy = frozen_r as f32 * rh;
        let vw = (self.last_w.get() - self.table.head_w(meta.rows) - fx).max(80.0);
        let vh = (self.last_h.get() - 76.0 - 80.0 - self.table.head_h() - fy).max(80.0);
        let (br, bc) = self.table.b;
        if bc >= frozen_c {
            let cx = xs.get(bc).copied().unwrap_or(0.0);
            let cw = xs.get(bc + 1).copied().unwrap_or(cx) - cx;
            if cx - fx < self.table.scroll_x {
                self.table.scroll_x = (cx - fx).max(0.0);
            } else if cx + cw - fx > self.table.scroll_x + vw {
                self.table.scroll_x = (cx + cw - fx - vw).max(0.0);
            }
        }
        if br >= frozen_r {
            let cy = br as f32 * rh;
            if cy - fy < self.table.scroll_y {
                self.table.scroll_y = (cy - fy).max(0.0);
            } else if cy + rh - fy > self.table.scroll_y + vh {
                self.table.scroll_y = (cy + rh - fy - vh).max(0.0);
            }
        }
    }

    pub fn table_handle_key(&mut self, ev: &KeyEvent) -> bool {
        let Some(meta) = self.table_meta().cloned() else { return false };
        if meta.rows == 0 || meta.cols == 0 {
            return false;
        }
        let sh_count = self.doc_info.as_ref().map_or(0, |i| i.sheets.len());
        if ev.mods.ctrl && matches!(ev.key, Key::PageDown) {
            if self.table.sheet + 1 < sh_count {
                self.table_show(self.table.sheet + 1);
            }
            return true;
        }
        if ev.mods.ctrl && matches!(ev.key, Key::PageUp) {
            if self.table.sheet > 0 {
                self.table_show(self.table.sheet - 1);
            }
            return true;
        }
        let (mut r, mut c) = self.table.b;
        let page = ((self.last_h.get() - 180.0) / self.table.row_h()).floor().max(1.0) as usize;
        match ev.key {
            Key::Down => r = if ev.mods.ctrl { meta.rows - 1 } else { (r + 1).min(meta.rows - 1) },
            Key::Up => r = if ev.mods.ctrl { 0 } else { r.saturating_sub(1) },
            Key::Right => c = if ev.mods.ctrl { meta.cols - 1 } else { (c + 1).min(meta.cols - 1) },
            Key::Left => c = if ev.mods.ctrl { 0 } else { c.saturating_sub(1) },
            Key::PageDown => r = (r + page).min(meta.rows - 1),
            Key::PageUp => r = r.saturating_sub(page),
            Key::Home => {
                c = 0;
                if ev.mods.ctrl { r = 0; }
            }
            Key::End => {
                c = meta.cols - 1;
                if ev.mods.ctrl { r = meta.rows - 1; }
            }
            Key::Tab => {
                if ev.mods.shift { c = c.saturating_sub(1); } else { c = (c + 1).min(meta.cols - 1); }
            }
            Key::Enter => {
                if !self.doc_query.is_empty() {
                    self.next_hit(if ev.mods.shift { -1 } else { 1 });
                    return true;
                }
                r = (r + 1).min(meta.rows - 1);
            }
            _ => return false,
        }
        self.table.b = (r, c);
        if !ev.mods.shift {
            self.table.a = self.table.b;
        }
        self.table_ensure_visible();
        self.table_fetch_visible();
        self.table_request_summary();
        true
    }
}

pub fn render_table(s: &App, w: f32, h: f32, headroom: f32, footroom: f32) -> El {
    let t = &s.theme;
    let body_h = (h - headroom).max(80.0);
    let Some(meta) = s.table_meta() else {
        return el().absolute(0.0, headroom).size(w, body_h).fill(t.nav);
    };
    if meta.rows == 0 || meta.cols == 0 {
        return el()
            .key("sheet-empty")
            .absolute(0.0, headroom)
            .size(w, body_h)
            .fill(t.nav)
            .center()
            .child(text(say("This sheet is empty")).font(font(15.0, 500.0)).color(t.muted));
    }

    let rh = s.table.row_h();
    let head_w = s.table.head_w(meta.rows);
    let head_h = s.table.head_h();
    let xs = s.table.col_xs(meta);
    let total_w = xs.last().copied().unwrap_or(0.0);
    let total_h = meta.rows as f32 * rh;

    let frozen_r = meta.frozen_r.min(12).min(meta.rows);
    let frozen_c = meta.frozen_c.min(6).min(meta.cols);
    let fx = xs.get(frozen_c).copied().unwrap_or(0.0);
    let fy = frozen_r as f32 * rh;

    let body_x = head_w + fx;
    let body_y = head_h + fy;
    let view_w = (w - body_x).max(40.0);
    let view_h = (body_h - body_y).max(40.0);
    let max_sx = (total_w - fx - view_w + 60.0).max(0.0);
    let max_sy = (total_h - fy - view_h + footroom + 20.0).max(0.0);
    let sx = s.table.scroll_x.clamp(0.0, max_sx);
    let sy = s.table.scroll_y.clamp(0.0, max_sy);

    // Search hits on this sheet
    let mut hit_map: HashMap<(usize, usize), usize> = HashMap::new();
    for (hi, hit) in s.doc_hits.iter().enumerate() {
        if hit.sheet == Some(s.table.sheet) {
            hit_map.insert((hit.row, hit.col), hi);
        }
    }

    let (zr0, zc0, zr1, zc1) = s.table.zone();
    let several = s.table.several();

    let render_pane = |px: f32, py: f32, pw: f32, ph: f32, r0: usize, c0: usize, r1: usize, c1: usize, psx: f32, psy: f32, tag: &'static str| -> El {
        let first_r = (r0 + (psy / rh).floor().max(0.0) as usize).min(r1);
        let nr = ((ph / rh).ceil() as usize + 2).min(r1.saturating_sub(first_r));
        let start_x = xs.get(c0).copied().unwrap_or(0.0) + psx;
        let first_c = TableState::col_at(&xs, start_x).max(c0).min(c1);
        let mut last_c = first_c;
        while last_c < c1 && xs[last_c] < start_x + pw {
            last_c += 1;
        }
        let mut pane = el().key(tag).absolute(px, py).size(pw, ph).clip_rounded(0.0);
        let ox = xs.get(c0).copied().unwrap_or(0.0) + psx;
        let oy = r0 as f32 * rh + psy;

        for r in first_r..(first_r + nr) {
            let cy = r as f32 * rh - oy;
            for c in first_c..last_c {
                let cx = xs[c] - ox;
                let cw = xs[c + 1] - xs[c];
                let d = s.table.cell(r, c);
                let txt = s.table.cell_text(d);
                let hit = hit_map.get(&(r, c)).copied();
                let fill_col = if let Some(hi) = hit {
                    if hi as i32 == s.doc_hit {
                        Color::srgba_u8(255, 138, 61, 204)
                    } else {
                        Color::srgba_u8(255, 216, 74, 102)
                    }
                } else if let Some(d) = d && !d.fill.is_empty() {
                    parse_hex_color(&d.fill, Color::TRANSPARENT)
                } else {
                    Color::TRANSPARENT
                };

                let mut cell_el = el()
                    .absolute(cx, cy)
                    .size(cw, rh)
                    .fill(fill_col)
                    .border(0.5, t.ink(0.08))
                    .on_press(move |s: &mut App| s.table_select_cell(r, c, false))
                    .on_press_with(Mods::SHIFT, move |s: &mut App| s.table_select_cell(r, c, true));

                if !txt.is_empty() {
                    let right = d.is_some_and(|x| x.align == "right" || ((x.align.is_empty() || x.align == "general") && x.is_num));
                    let center = d.is_some_and(|x| x.align == "center");
                    let has_fill = d.is_some_and(|x| !x.fill.is_empty()) || hit.is_some();
                    let fg = cell_text_color(t, d, fill_col, has_fill);
                    let fsz = (13.0 * s.table.mag as f32).round().max(8.0);
                    let fw = if d.is_some_and(|x| x.bold) { 700.0 } else { 460.0 };
                    let pad = (6.0 * s.table.mag as f32).round();
                    cell_el = cell_el.child(
                        row()
                            .size(cw, rh)
                            .px(pad)
                            .center_y()
                            .child(
                                text(txt)
                                    .font(rune::tok::TextStyle {
                                        features: "'tnum' 1",
                                        ..font(fsz, fw)
                                    })
                                    .color(fg)
                                    .align(if right { Align::End } else if center { Align::Center } else { Align::Start })
                                    .truncate()
                                    .w((cw - 2.0 * pad).max(4.0)),
                            ),
                    );
                }
                pane = pane.child(cell_el);
            }
        }

        // Merged cells on top
        for &[mr0, mc0, mr1, mc1] in &s.table.merges {
            if mr1 < first_r || mr0 >= first_r + nr || mc1 < first_c || mc0 >= last_c {
                continue;
            }
            let mx = xs.get(mc0).copied().unwrap_or(0.0) - ox;
            let mw = (xs.get(mc1 + 1).copied().unwrap_or(0.0) - xs.get(mc0).copied().unwrap_or(0.0)).max(1.0);
            let my = mr0 as f32 * rh - oy;
            let mh = ((mr1 - mr0 + 1) as f32 * rh).max(1.0);
            let d = s.table.cell(mr0, mc0);
            let txt = s.table.cell_text(d);
            let has_fill = d.is_some_and(|x| !x.fill.is_empty());
            let bg = if let Some(d) = d && !d.fill.is_empty() {
                parse_hex_color(&d.fill, t.nav)
            } else {
                t.nav
            };
            let fg = cell_text_color(t, d, bg, has_fill);
            let fsz = (13.0 * s.table.mag as f32).round().max(8.0);
            let fw = if d.is_some_and(|x| x.bold) { 700.0 } else { 460.0 };
            let center = d.is_some_and(|x| x.align == "center");
            let right = d.is_some_and(|x| x.align == "right");
            pane = pane.child(
                row()
                    .absolute(mx, my)
                    .size(mw - 1.0, mh - 1.0)
                    .px(6.0)
                    .center_y()
                    .fill(bg)
                    .border(0.5, t.ink(0.1))
                    .on_press(move |s: &mut App| s.table_select_cell(mr0, mc0, false))
                    .child(
                        text(txt)
                            .font(font(fsz, fw))
                            .color(fg)
                            .align(if center { Align::Center } else if right { Align::End } else { Align::Start })
                            .truncate()
                            .w((mw - 14.0).max(4.0)),
                    ),
            );
        }

        // Selection box if intersecting this pane
        if zr1 >= r0 && zr0 < r1 && zc1 >= c0 && zc0 < c1 {
            let sr0 = zr0.max(r0);
            let sr1 = zr1.min(r1 - 1);
            let sc0 = zc0.max(c0);
            let sc1 = zc1.min(c1 - 1);
            let bx = xs[sc0] - ox;
            let bw = xs[sc1 + 1] - xs[sc0];
            let by = sr0 as f32 * rh - oy;
            let bh = (sr1 - sr0 + 1) as f32 * rh;
            pane = pane.child(
                el().absolute(bx - 1.0, by - 1.0)
                    .size(bw + 1.0, bh + 1.0)
                    .radius(3.0)
                    .fill(if several { t.accent.alpha(0.14) } else { Color::TRANSPARENT })
                    .border(2.0, t.accent),
            );
        }

        pane
    };

    // Column headers (body + frozen)
    let render_col_heads = |px: f32, pw: f32, c0: usize, c1: usize, psx: f32, tag: &'static str| -> El {
        let ox = xs.get(c0).copied().unwrap_or(0.0) + psx;
        let first_c = TableState::col_at(&xs, ox).max(c0).min(c1);
        let mut last_c = first_c;
        while last_c < c1 && xs[last_c] < ox + pw {
            last_c += 1;
        }
        let mut bar = el().key(tag).absolute(px, 0.0).size(pw, head_h).clip_rounded(0.0);
        for c in first_c..last_c {
            let cx = xs[c] - ox;
            let cw = xs[c + 1] - xs[c];
            let on = c >= zc0 && c <= zc1;
            let rows_n = meta.rows;
            bar = bar.child(
                el().absolute(cx, 0.0)
                    .size(cw, head_h)
                    .fill(if on { t.accent.alpha(0.22) } else { t.panel })
                    .border(0.5, t.ink(0.12))
                    .center()
                    .cursor(Cursor::Pointer)
                    .on_press(move |s: &mut App| {
                        s.table.a = (0, c);
                        s.table.b = (rows_n.saturating_sub(1), c);
                        s.table_request_summary();
                    })
                    .child(
                        text(blood::docs_col_letter(c))
                            .font(font((11.5 * s.table.mag as f32).max(8.0), if on { 680.0 } else { 520.0 }))
                            .color(if on { t.text } else { t.muted }),
                    ),
            );
        }
        bar
    };

    // Row numbers (body + frozen)
    let render_row_heads = |py: f32, ph: f32, r0: usize, r1: usize, psy: f32, tag: &'static str| -> El {
        let oy = r0 as f32 * rh + psy;
        let first_r = (r0 + (psy / rh).floor().max(0.0) as usize).min(r1);
        let nr = ((ph / rh).ceil() as usize + 2).min(r1.saturating_sub(first_r));
        let mut bar = el().key(tag).absolute(0.0, py).size(head_w, ph).clip_rounded(0.0);
        let cols_n = meta.cols;
        for r in first_r..(first_r + nr) {
            let cy = r as f32 * rh - oy;
            let on = r >= zr0 && r <= zr1;
            bar = bar.child(
                el().absolute(0.0, cy)
                    .size(head_w, rh)
                    .fill(if on { t.accent.alpha(0.22) } else { t.panel })
                    .border(0.5, t.ink(0.12))
                    .center()
                    .cursor(Cursor::Pointer)
                    .on_press(move |s: &mut App| {
                        s.table.a = (r, 0);
                        s.table.b = (r, cols_n.saturating_sub(1));
                        s.table_request_summary();
                    })
                    .child(
                        text((r + 1).to_string())
                            .font(font((11.5 * s.table.mag as f32).max(8.0), if on { 680.0 } else { 520.0 }))
                            .color(if on { t.text } else { t.muted }),
                    ),
            );
        }
        bar
    };

    let rows_all = meta.rows;
    let cols_all = meta.cols;

    let mut root = el()
        .key("sheet-field")
        .absolute(0.0, headroom)
        .size(w, body_h)
        .fill(t.nav)
        .on_wheel(move |s: &mut App, ev, _| {
            if ev.mods.ctrl {
                s.zoom_step_action(if ev.dy > 0.0 { 1 } else { -1 });
                return true;
            }
            if ev.mods.shift {
                s.table.scroll_x = (s.table.scroll_x - ev.dy * 48.0).clamp(0.0, max_sx);
            } else {
                s.table.scroll_x = (s.table.scroll_x - ev.dx * 48.0).clamp(0.0, max_sx);
                s.table.scroll_y = (s.table.scroll_y - ev.dy * 48.0).clamp(0.0, max_sy);
            }
            s.table_fetch_visible();
            true
        })
        .on_secondary_press(|s: &mut App, ev, _| s.open_table_menu(ev.x, ev.y))
        .child(render_pane(body_x, body_y, view_w, view_h, frozen_r, frozen_c, meta.rows, meta.cols, sx, sy, "sp-body"));

    if frozen_r > 0 {
        root = root.child(render_pane(body_x, head_h, view_w, fy, 0, frozen_c, frozen_r, meta.cols, sx, 0.0, "sp-top"));
    }
    if frozen_c > 0 {
        root = root.child(render_pane(head_w, body_y, fx, view_h, frozen_r, 0, meta.rows, frozen_c, 0.0, sy, "sp-left"));
    }
    if frozen_r > 0 && frozen_c > 0 {
        root = root.child(render_pane(head_w, head_h, fx, fy, 0, 0, frozen_r, frozen_c, 0.0, 0.0, "sp-corner"));
    }
    if frozen_r > 0 {
        root = root.child(el().absolute(head_w, body_y - 1.0).size(w - head_w, 1.5).fill(t.ink(0.32)));
    }
    if frozen_c > 0 {
        root = root.child(el().absolute(body_x - 1.0, head_h).size(1.5, body_h - head_h).fill(t.ink(0.32)));
    }

    root = root
        .child(render_col_heads(body_x, view_w, frozen_c, meta.cols, sx, "sh-cols"))
        .children((frozen_c > 0).then(|| render_col_heads(head_w, fx, 0, frozen_c, 0.0, "sh-fcols")))
        .child(render_row_heads(body_y, view_h, frozen_r, meta.rows, sy, "sh-rows"))
        .children((frozen_r > 0).then(|| render_row_heads(head_h, fy, 0, frozen_r, 0.0, "sh-frows")))
        .child(
            el().key("sh-all")
                .absolute(0.0, 0.0)
                .size(head_w, head_h)
                .fill(t.panel)
                .border(0.5, t.ink(0.14))
                .cursor(Cursor::Pointer)
                .on_press(move |s: &mut App| {
                    s.table.a = (0, 0);
                    s.table.b = (rows_all.saturating_sub(1), cols_all.saturating_sub(1));
                    s.table_request_summary();
                }),
        );

    // Avoid unused warning for `col`
    let _ = col;
    root
}

fn cell_text_color(t: &nakar_kit::theme::Theme, d: Option<&CellData>, fill: Color, has_fill: bool) -> Color {
    let dark_fill = has_fill && (0.299 * fill.r + 0.587 * fill.g + 0.114 * fill.b) < 0.5;
    if let Some(d) = d && !d.color.is_empty() {
        let own = parse_hex_color(&d.color, t.text);
        let bg_lum = if has_fill {
            if dark_fill { 0.15 } else { 0.92 }
        } else if t.dark {
            0.06
        } else {
            0.96
        };
        let own_lum = 0.299 * own.r + 0.587 * own.g + 0.114 * own.b;
        if (own_lum - bg_lum).abs() > 0.35 {
            return own;
        }
    }
    if has_fill {
        if dark_fill { Color::WHITE } else { Color::srgb_u8(22, 24, 28) }
    } else {
        t.text
    }
}

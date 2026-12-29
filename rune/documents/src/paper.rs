//! PDF & Office viewer (`Paper.qml`, `Leaf.qml`, `Draw.qml`, `FormField.qml`, `Side.qml`,
//! `PageList.qml`, `Show.qml`, `SelIsland.qml` parity).
use crate::App;
use crate::model::{
    FormFieldItem, LinkItem, NoteItem, PageText, SpreadRow, TOOL_COLORS, build_spread_rows,
    decode_bmp_to_pixels, format_when, note_type_icon, note_type_name, parse_hex_color,
};
use nakar_kit::{
    blood,
    parts::{Button, GUTTER, RIM, font, glass, icon, quiet, signs},
    words::{fill, say},
};
use rune::{
    Color, Cursor, Drag, El, Key, KeyEvent, LineCap, Mods, Phase, Pixels, ScrollSpec, Shape,
    SurfaceFit, TextEdit, Tx, col, edit_access_opt, el, row, text, text_input,
};
use serde_json::{Value, json};
use std::{
    collections::{HashMap, HashSet},
    f32::consts::TAU,
    path::Path,
    time::Instant,
};

#[derive(Debug, Clone)]
pub struct InlineTextBox {
    pub page: usize,
    pub x: f64,
    pub y: f64,
    pub old_id: Option<String>,
    pub old_text: String,
    pub edit: TextEdit,
}

#[derive(Debug, Clone)]
pub struct NoteBubble {
    pub page: usize,
    pub x: f64,
    pub y: f64,
    pub old_id: Option<String>,
    pub old_text: String,
    pub color: String,
    pub header: String,
    pub can_edit: bool,
    pub edit: TextEdit,
}

#[derive(Default)]
pub struct PaperState {
    pub fit: String, // "auto" | "width" | "page" | "free"
    pub free: f64,
    pub pairs: bool,
    pub cover: bool,
    pub scroll_x: f32,
    pub scroll_y: f32,
    pub pending_jump: Option<(usize, f64)>,

    pub page_bmps: HashMap<usize, (String, Pixels)>,
    pub paint_jobs: HashMap<usize, (String, u64)>,
    pub thumb_bmps: HashMap<usize, (String, Pixels)>,
    pub thumb_jobs: HashMap<usize, (String, u64)>,

    pub texts: HashMap<usize, PageText>,
    pub texts_asked: HashSet<usize>,
    pub links: HashMap<usize, Vec<LinkItem>>,

    // Text selection: ordered ((a_page, a_char), (b_page, b_char))
    pub sel: Option<((usize, usize), (usize, usize))>,
    pub grip: Option<(usize, usize)>,
    pub click_streak: Option<(usize, f32, f32, u8, Instant)>,

    // Held annotation & dragging
    pub held: Option<String>,
    pub shift_box: Option<[f64; 4]>,
    pub drag_note_start: Option<([f64; 4], f32, f32)>,

    // Live stroke/shape being drawn in page-local pixels
    pub draw_page: Option<usize>,
    pub draw_pts: Vec<[f32; 2]>,

    // Active popups / form field editing
    pub inline_text: Option<InlineTextBox>,
    pub note_bubble: Option<NoteBubble>,
    pub active_field: Option<String>,
    pub field_edit: TextEdit,

    // Page organizer selection
    pub page_sel: Vec<usize>,
    pub page_anchor: usize,
    pub page_cursor: usize,

    // Presentation mode
    pub show_page: usize,
    pub show_black: bool,
    pub show_bmps: HashMap<usize, Pixels>,
    pub show_job: u64,
}

impl PaperState {
    pub fn new() -> Self {
        Self {
            fit: "auto".into(), // untranslated
            free: 1.33,
            ..Self::default()
        }
    }

    pub fn clear_renders(&mut self) {
        self.page_bmps.clear();
        self.paint_jobs.clear();
        self.thumb_bmps.clear();
        self.thumb_jobs.clear();
        self.show_bmps.clear();
        self.show_job = 0;
    }

    pub fn clear_all(&mut self) {
        self.clear_renders();
        self.texts.clear();
        self.texts_asked.clear();
        self.links.clear();
        self.sel = None;
        self.grip = None;
        self.held = None;
        self.shift_box = None;
        self.drag_note_start = None;
        self.draw_page = None;
        self.draw_pts.clear();
        self.inline_text = None;
        self.note_bubble = None;
        self.active_field = None;
        self.page_sel.clear();
        self.page_anchor = 0;
        self.page_cursor = 0;
        self.scroll_x = 0.0;
        self.scroll_y = 0.0;
    }

    pub fn has_sel(&self) -> bool {
        matches!(self.sel, Some((a, b)) if a != b)
    }

    pub fn clear_sel(&mut self) {
        self.sel = None;
        self.grip = None;
    }

    pub fn set_sel_ordered(&mut self, a: (usize, usize), b: (usize, usize)) {
        if b.0 < a.0 || (b.0 == a.0 && b.1 < a.1) {
            self.sel = Some((b, a));
        } else {
            self.sel = Some((a, b));
        }
    }

    pub fn range_on(&self, page: usize) -> Option<(usize, usize)> {
        let (a, b) = self.sel?;
        if a == b || page < a.0 || page > b.0 {
            return None;
        }
        let pt = self.texts.get(&page)?;
        let s = if page == a.0 { a.1 } else { 0 };
        let e = if page == b.0 { b.1 } else { pt.chars.len() };
        (s < e).then_some((s, e))
    }

    pub fn sel_text(&self) -> String {
        let Some((a, b)) = self.sel else { return String::new() };
        if a == b {
            return String::new();
        }
        let mut out = Vec::new();
        for p in a.0..=b.0 {
            if let Some((s, e)) = self.range_on(p)
                && let Some(pt) = self.texts.get(&p)
            {
                out.push(pt.slice_text(s, e));
            }
        }
        out.join("\n").replace("\r\n", "\n").trim().to_string()
    }

    pub fn sel_boxes(&self) -> Vec<(usize, Vec<[f64; 4]>)> {
        let Some((a, b)) = self.sel else { return Vec::new() };
        if a == b {
            return Vec::new();
        }
        let mut out = Vec::new();
        for p in a.0..=b.0 {
            if let Some((s, e)) = self.range_on(p)
                && let Some(pt) = self.texts.get(&p)
            {
                let bs = pt.boxes_of(s, e);
                if !bs.is_empty() {
                    out.push((p, bs));
                }
            }
        }
        out
    }
}

pub struct PaperMetrics {
    pub rows: Vec<SpreadRow>,
    pub scale: f64,
    pub percent: i32,
    pub content_w: f32,
    pub content_h: f32,
    pub axis: f32,
    pub headroom: f32,
    pub footroom: f32,
    pub left_room: f32,
}

impl PaperMetrics {
    pub fn compute(s: &App, w: f32, h: f32, headroom: f32, footroom: f32, left_room: f32) -> Self {
        let sizes = s.doc_info.as_ref().map(|i| i.sizes.as_slice()).unwrap_or(&[]);
        let rows = build_spread_rows(sizes, s.paper.pairs, s.paper.cover);
        let widest = rows.iter().map(|r| r.w).fold(1.0f64, f64::max);
        let tallest = rows.iter().map(|r| r.h).fold(1.0f64, f64::max);
        let pad = if w < 520.0 { 16.0 } else { 40.0 } + if s.paper.pairs { 8.0 } else { 0.0 };
        let room = ((w - left_room - pad) as f64).max(60.0);
        let by_width = room / widest;
        let by_page = by_width.min(((h - headroom - footroom) as f64).max(60.0) / tallest);
        let scale = match s.paper.fit.as_str() {
            "width" => by_width,
            "page" => by_page,
            "free" => s.paper.free,
            _ => by_width.min(1.72),
        }
        .clamp(0.05, 12.0);
        let percent = ((scale / 96.0 * 72.0) * 100.0).round() as i32;
        let gap = 16.0f32;
        let content_h = if let Some(last) = rows.last() {
            headroom + ((last.y + last.h) * scale) as f32 + gap * (rows.len().saturating_sub(1) as f32) + footroom
        } else {
            h
        };
        let content_w = w.max((widest * scale) as f32 + if s.paper.pairs { 8.0 } else { 0.0 } + left_room + 24.0);
        let axis = left_room + (content_w - left_room) * 0.5;
        Self { rows, scale, percent, content_w, content_h, axis, headroom, footroom, left_room }
    }

    pub fn row_top(&self, row_idx: usize) -> f32 {
        let Some(r) = self.rows.get(row_idx) else { return self.headroom };
        self.headroom + (r.y * self.scale) as f32 + 16.0 * row_idx as f32
    }

    pub fn row_at(&self, y: f32) -> usize {
        if self.rows.is_empty() {
            return 0;
        }
        let mut a = 0usize;
        let mut b = self.rows.len() - 1;
        while a < b {
            let m = (a + b + 1) >> 1;
            if self.row_top(m) - 8.0 <= y {
                a = m;
            } else {
                b = m - 1;
            }
        }
        a
    }

    pub fn row_of(&self, page: usize) -> usize {
        if self.rows.is_empty() {
            return 0;
        }
        let mut a = 0usize;
        let mut b = self.rows.len() - 1;
        while a < b {
            let m = (a + b + 1) >> 1;
            if self.rows[m].a <= page {
                a = m;
            } else {
                b = m - 1;
            }
        }
        a
    }

    pub fn rect_of(&self, s: &App, page: usize) -> (f32, f32, f32, f32) {
        let Some(sz) = s.doc_info.as_ref().and_then(|i| i.sizes.get(page)) else {
            return (0.0, 0.0, 0.0, 0.0);
        };
        let ri = self.row_of(page);
        let Some(r) = self.rows.get(ri) else { return (0.0, 0.0, 0.0, 0.0) };
        let pw = (sz[0] * self.scale) as f32;
        let ph = (sz[1] * self.scale) as f32;
        let total = (r.w * self.scale) as f32 + if r.b.is_some() { 8.0 } else { 0.0 };
        let x = self.axis - total * 0.5 + if r.b == Some(page) { total - pw } else { 0.0 };
        let y = self.row_top(ri) + ((r.h * self.scale) as f32 - ph) * 0.5;
        (x, y, pw, ph)
    }

    pub fn current_row(&self, scroll_y: f32, h: f32) -> usize {
        self.row_at(scroll_y + self.headroom + (h - self.headroom) * 0.3)
    }

    pub fn current_page(&self, scroll_y: f32, h: f32) -> usize {
        let ri = self.current_row(scroll_y, h);
        self.rows.get(ri).map_or(0, |r| r.a)
    }
}

impl App {
    pub fn paper_metrics(&self) -> PaperMetrics {
        let w = self.last_w.get();
        let h = self.last_h.get();
        let headroom = if self.full { 12.0 } else { crate::TOP_UNDER };
        let footroom = 68.0 + RIM;
        let left_room = if self.is_sided(w) { 212.0 + RIM } else { 0.0 };
        PaperMetrics::compute(self, w, h, headroom, footroom, left_room)
    }

    pub fn is_sided(&self, w: f32) -> bool {
        self.is_paged() && !self.arranging && !self.prefs.side.is_empty() && !self.full && w >= 700.0
    }

    pub fn current_page(&self) -> usize {
        let m = self.paper_metrics();
        m.current_page(self.paper.scroll_y, self.last_h.get())
    }

    pub fn paper_go_to(&mut self, page: usize, y_frac: f64) {
        let pages = self.doc_info.as_ref().map_or(0, |i| i.pages);
        if pages == 0 {
            return;
        }
        let p = page.min(pages - 1);
        let m = self.paper_metrics();
        let (_, py, _, ph) = m.rect_of(self, p);
        let target = if y_frac > 0.0 {
            py + y_frac as f32 * ph - m.headroom - 40.0
        } else {
            py - m.headroom
        };
        let max_y = (m.content_h - self.last_h.get()).max(0.0);
        self.paper.scroll_y = target.clamp(0.0, max_y);
        self.paper_request_visible();
    }

    pub fn paper_reveal(&mut self, page: usize, rect: [f64; 4]) {
        let m = self.paper_metrics();
        let (_, py, _, ph) = m.rect_of(self, page);
        let box_y = py + rect[1] as f32 * ph;
        let box_b = box_y + rect[3] as f32 * ph;
        let h = self.last_h.get();
        if box_y < self.paper.scroll_y + m.headroom + 10.0
            || box_b > self.paper.scroll_y + h - m.footroom - 10.0
        {
            self.paper_go_to(page, (rect[1] - 0.12).max(0.0001));
        }
    }

    pub fn paper_turn_page(&mut self, dir: i32) {
        let m = self.paper_metrics();
        if m.rows.is_empty() {
            return;
        }
        let cur = m.current_row(self.paper.scroll_y, self.last_h.get()) as i32;
        let next = (cur + dir).clamp(0, m.rows.len() as i32 - 1) as usize;
        self.paper_go_to(m.rows[next].a, 0.0);
    }

    pub fn paper_scroll_by(&mut self, dy: f32) {
        let m = self.paper_metrics();
        let max_y = (m.content_h - self.last_h.get()).max(0.0);
        self.paper.scroll_y = (self.paper.scroll_y + dy).clamp(0.0, max_y);
        self.paper_request_visible();
    }

    pub fn paper_zoom_to(&mut self, scale: f64) {
        let clamped = scale.clamp(0.08, 10.0);
        let m_before = self.paper_metrics();
        let cur_p = m_before.current_page(self.paper.scroll_y, self.last_h.get());
        self.paper.free = clamped;
        self.paper.fit = "free".into(); // untranslated
        self.paper_go_to(cur_p, 0.0);
    }

    pub fn paper_zoom_by(&mut self, dir: i32) {
        let pct = self.paper_metrics().percent;
        if let Some(next_pct) = blood::docs_zoom_step(pct, dir) {
            self.paper_zoom_to((next_pct as f64) / 100.0 * 96.0 / 72.0);
        }
    }

    pub fn page_stamp(&self, page: usize) -> String {
        let st = self.doc_stamps.get(&page).copied().unwrap_or(0);
        format!("{}.{st}{}", self.doc_epoch, if self.prefs.night { "n" } else { "" })
    }

    pub fn paper_request_visible(&mut self) {
        if !self.is_paged() {
            return;
        }
        let pages = self.doc_info.as_ref().map_or(0, |i| i.pages);
        if pages == 0 {
            return;
        }
        let w = self.last_w.get();
        let h = self.last_h.get();

        // Main pages
        if !self.arranging && !self.showing {
            let m = self.paper_metrics();
            let first_row = m.row_at(self.paper.scroll_y).saturating_sub(1);
            let last_row = (m.row_at(self.paper.scroll_y + h) + 1).min(m.rows.len().saturating_sub(1));
            for ri in first_row..=last_row {
                if let Some(r) = m.rows.get(ri) {
                    self.request_page_paint(r.a, &m);
                    self.request_page_text(r.a);
                    if let Some(b) = r.b {
                        self.request_page_paint(b, &m);
                        self.request_page_text(b);
                    }
                }
            }
        }

        // Sidebar / Organizer thumbnails
        if self.arranging {
            for p in 0..pages.min(60) {
                self.request_thumb_paint(p, 220);
            }
        } else if self.is_sided(w) && self.prefs.side == "pages" {
            let cur = self.current_page();
            // Populate top of sidebar plus pages around current page
            for p in 0..pages.min(16) {
                self.request_thumb_paint(p, 180);
            }
            let lo = cur.saturating_sub(4);
            let hi = (cur + 12).min(pages);
            for p in lo..hi {
                self.request_thumb_paint(p, 180);
            }
        }
    }

    fn request_page_paint(&mut self, page: usize, m: &PaperMetrics) {
        let (_, _, pw, _) = m.rect_of(self, page);
        let req_w = (pw.ceil() as u32).clamp(60, 2000);
        // Bucket width to 40px increments to avoid thrashing during resize
        let bucket_w = ((req_w + 39) / 40) * 40;
        let key = format!("{}|{bucket_w}", self.page_stamp(page));
        if self.paper.page_bmps.get(&page).is_some_and(|(k, _)| k == &key) {
            return;
        }
        if self.paper.paint_jobs.get(&page).is_some_and(|(k, _)| k == &key) {
            return;
        }
        if let Some((_, old_id)) = self.paper.paint_jobs.remove(&page)
            && let Some(talk) = self.talk.as_mut()
        {
            talk.cancel(old_id);
        }
        let ep = self.doc_epoch;
        let key_cl = key.clone();
        let night = self.prefs.night;
        if let Some(talk) = self.talk.as_mut() {
            let id = talk.ask(
                "paint", // untranslated
                json!({"page": page, "w": bucket_w, "night": night}),
                move |v, s, _| {
                    if s.doc_epoch != ep { return; }
                    s.paper.paint_jobs.remove(&page);
                    if let Some(f) = v.get("file").and_then(Value::as_str)
                        && let Some(px) = decode_bmp_to_pixels(Path::new(f))
                    {
                        s.paper.page_bmps.insert(page, (key_cl, px));
                    }
                },
            );
            self.paper.paint_jobs.insert(page, (key, id));
        }
    }

    fn request_thumb_paint(&mut self, page: usize, width: u32) {
        let key = format!("{}|{width}", self.page_stamp(page));
        if self.paper.thumb_bmps.get(&page).is_some_and(|(k, _)| k == &key) {
            return;
        }
        if self.paper.thumb_jobs.get(&page).is_some_and(|(k, _)| k == &key) {
            return;
        }
        let ep = self.doc_epoch;
        let key_cl = key.clone();
        let night = self.prefs.night;
        if let Some(talk) = self.talk.as_mut() {
            let id = talk.ask(
                "paint", // untranslated
                json!({"page": page, "w": width, "night": night, "low": true}),
                move |v, s, _| {
                    if s.doc_epoch != ep { return; }
                    s.paper.thumb_jobs.remove(&page);
                    if let Some(f) = v.get("file").and_then(Value::as_str)
                        && let Some(px) = decode_bmp_to_pixels(Path::new(f))
                    {
                        s.paper.thumb_bmps.insert(page, (key_cl, px));
                    }
                },
            );
            self.paper.thumb_jobs.insert(page, (key, id));
        }
    }

    pub fn request_page_text(&mut self, page: usize) {
        if self.paper.texts_asked.contains(&page) {
            return;
        }
        self.paper.texts_asked.insert(page);
        let ep = self.doc_epoch;
        if let Some(talk) = self.talk.as_mut() {
            talk.ask("text", json!({"page": page}), move |v, s, _| { // untranslated
                if s.doc_epoch != ep { return; }
                let txt = v.get("text").and_then(Value::as_str).unwrap_or("");
                let boxes: Vec<i32> = v
                    .get("boxes")
                    .and_then(Value::as_array)
                    .map(|a| a.iter().filter_map(|x| x.as_i64().map(|n| n as i32)).collect())
                    .unwrap_or_default();
                s.paper.texts.insert(page, PageText::build(txt, boxes));
            });
            talk.ask("links", json!({"page": page}), move |v, s, _| { // untranslated
                if s.doc_epoch != ep { return; }
                let list: Vec<LinkItem> = v
                    .get("items")
                    .and_then(Value::as_array)
                    .map(|a| a.iter().filter_map(LinkItem::from_json).collect())
                    .unwrap_or_default();
                s.paper.links.insert(page, list);
            });
        }
    }

    pub fn request_show_paint(&mut self) {
        let Some(info) = self.doc_info.as_ref() else { return };
        if info.pages == 0 {
            return;
        }
        let p = self.paper.show_page.min(info.pages - 1);
        let sz = info.sizes.get(p).copied().unwrap_or([960.0, 540.0]);
        let w = self.last_w.get() as f64;
        let h = self.last_h.get() as f64;
        let k = (w / sz[0]).min(h / sz[1]);
        let req_w = (sz[0] * k).round().clamp(200.0, 2200.0) as u32;
        if let Some(talk) = self.talk.as_mut() {
            if self.paper.show_job > 0 {
                talk.cancel(self.paper.show_job);
            }
            let ep = self.doc_epoch;
            self.paper.show_job = talk.ask(
                "paint", // untranslated
                json!({"page": p, "w": req_w, "night": false}),
                move |v, s, _| {
                    if s.doc_epoch != ep { return; }
                    s.paper.show_job = 0;
                    if let Some(f) = v.get("file").and_then(Value::as_str)
                        && let Some(px) = decode_bmp_to_pixels(Path::new(f))
                    {
                        s.paper.show_bmps.insert(p, px);
                    }
                },
            );
            // Preload next slide
            if p + 1 < info.pages && !self.paper.show_bmps.contains_key(&(p + 1)) {
                let next_p = p + 1;
                talk.ask(
                    "paint", // untranslated
                    json!({"page": next_p, "w": req_w, "night": false, "low": true}),
                    move |v, s, _| {
                        if s.doc_epoch != ep { return; }
                        if let Some(f) = v.get("file").and_then(Value::as_str)
                            && let Some(px) = decode_bmp_to_pixels(Path::new(f))
                        {
                            s.paper.show_bmps.insert(next_p, px);
                        }
                    },
                );
            }
        }
    }

    pub fn note_at(&self, page: usize, x: f64, y: f64) -> Option<NoteItem> {
        let sz = self.doc_info.as_ref().and_then(|i| i.sizes.get(page)).copied().unwrap_or([600.0, 800.0]);
        let mx = 3.0 / sz[0];
        let my = 3.0 / sz[1];
        for n in self.notes.iter().rev() {
            if n.page != page {
                continue;
            }
            let list = if !n.boxes.is_empty() {
                n.boxes.as_slice()
            } else {
                std::slice::from_ref(&n.rect)
            };
            if list.iter().any(|b| x >= b[0] - mx && x <= b[0] + b[2] + mx && y >= b[1] - my && y <= b[1] + b[3] + my) {
                return Some(n.clone());
            }
        }
        None
    }

    pub fn link_at(&self, page: usize, x: f64, y: f64) -> Option<LinkItem> {
        self.paper.links.get(&page)?.iter().find(|l| {
            x >= l.rect[0] && x <= l.rect[0] + l.rect[2] && y >= l.rect[1] && y <= l.rect[1] + l.rect[3]
        }).cloned()
    }

    pub fn on_leaf_drag(&mut self, page: usize, pw: f32, ph: f32, d: &Drag, tx: &mut Tx) {
        self.menu = None;
        let nx = (d.x / pw.max(1.0)).clamp(0.0, 1.0) as f64;
        let ny = (d.y / ph.max(1.0)).clamp(0.0, 1.0) as f64;
        let tname = self.tool.clone();

        match d.phase {
            Phase::Down => {
                self.close_popups_and_commit();
                // Freehand / Shape drawing
                if matches!(tname.as_str(), "pen" | "brush" | "rect" | "ellipse" | "line" | "arrow") {
                    self.paper.draw_page = Some(page);
                    self.paper.draw_pts = vec![[d.x.clamp(0.0, pw), d.y.clamp(0.0, ph)]];
                    return;
                }
                if matches!(tname.as_str(), "note" | "text" | "sign" | "erase" | "image") {
                    return;
                }
                // Check annotation under cursor
                if tname.is_empty()
                    && let Some(n) = self.note_at(page, nx, ny)
                {
                    let was_same = self.paper.held.as_deref() == Some(n.id.as_str());
                    self.paper.held = Some(n.id.clone());
                    self.paper.clear_sel();
                    if n.is_movable() {
                        self.paper.drag_note_start = Some((n.rect, d.x, d.y));
                    }
                    if was_same && matches!(n.kind.as_str(), "note" | "text") {
                        self.open_edit_note(&n, tx);
                    }
                    return;
                }
                self.paper.held = None;
                self.paper.drag_note_start = None;
                if tname.is_empty() && self.link_at(page, nx, ny).is_some() {
                    self.paper.clear_sel();
                    return;
                }
                // Text selection
                self.request_page_text(page);
                if let Some(pt) = self.paper.texts.get(&page)
                    && let Some(ci) = pt.char_at(nx, ny, true)
                {
                    let now = Instant::now();
                    let clicks = match self.paper.click_streak {
                        Some((lp, lx, ly, cnt, at))
                            if lp == page
                                && (lx - d.x).abs() + (ly - d.y).abs() < 8.0
                                && now.duration_since(at).as_millis() < 420 =>
                        {
                            cnt.saturating_add(1).min(3)
                        }
                        _ => 1,
                    };
                    self.paper.click_streak = Some((page, d.x, d.y, clicks, now));
                    if d.press_mods.shift
                        && let Some(grip) = self.paper.grip
                    {
                        self.paper.set_sel_ordered(grip, (page, ci));
                        return;
                    }
                    if clicks == 2 {
                        let (wa, wb) = pt.word_at(ci);
                        self.paper.grip = Some((page, wa));
                        self.paper.set_sel_ordered((page, wa), (page, wb));
                    } else if clicks >= 3 {
                        let (la, lb) = pt.line_at(ci);
                        self.paper.grip = Some((page, la));
                        self.paper.set_sel_ordered((page, la), (page, lb));
                    } else {
                        self.paper.grip = Some((page, ci));
                        self.paper.sel = None;
                    }
                } else {
                    self.paper.clear_sel();
                }
            }
            Phase::Move => {
                if self.paper.draw_page == Some(page) {
                    let px = d.x.clamp(0.0, pw);
                    let py = d.y.clamp(0.0, ph);
                    if matches!(tname.as_str(), "pen" | "brush") {
                        let push = self.paper.draw_pts.last().is_none_or(|l| (l[0] - px).hypot(l[1] - py) >= 1.5);
                        if push {
                            self.paper.draw_pts.push([px, py]);
                        }
                    } else if let Some(&a) = self.paper.draw_pts.first() {
                        let mut q = [px, py];
                        if d.press_mods.shift {
                            let is_line = matches!(tname.as_str(), "line" | "arrow");
                            let (sx, sy) = blood::docs_straight_point(a[0] as f64, a[1] as f64, px as f64, py as f64, is_line);
                            q = [sx.clamp(0.0, pw as f64) as f32, sy.clamp(0.0, ph as f64) as f32];
                        }
                        self.paper.draw_pts = vec![a, q];
                    }
                    return;
                }
                if let Some((orig, gx, gy)) = self.paper.drag_note_start
                    && (d.x - gx).abs() + (d.y - gy).abs() >= 4.0
                {
                    let dx = (d.x - gx) as f64 / pw.max(1.0) as f64;
                    let dy = (d.y - gy) as f64 / ph.max(1.0) as f64;
                    self.paper.shift_box = Some([
                        (orig[0] + dx).clamp(0.0, (1.0 - orig[2]).max(0.0)),
                        (orig[1] + dy).clamp(0.0, (1.0 - orig[3]).max(0.0)),
                        orig[2],
                        orig[3],
                    ]);
                    return;
                }
                if let Some(grip) = self.paper.grip
                    && let Some(pt) = self.paper.texts.get(&page)
                    && let Some(ci) = pt.char_at(nx, ny, true)
                {
                    self.paper.set_sel_ordered(grip, (page, ci));
                }
            }
            Phase::Up => {
                if self.paper.draw_page == Some(page) {
                    let pts = std::mem::take(&mut self.paper.draw_pts);
                    self.paper.draw_page = None;
                    if !d.escaped && pts.len() >= 2 {
                        self.commit_drawing(page, &pts, pw, ph);
                    }
                    return;
                }
                if let Some(shifted) = self.paper.shift_box.take() {
                    self.paper.drag_note_start = None;
                    if !d.escaped && let Some(id) = self.paper.held.clone() {
                        self.doc_change(vec![json!({"op": "relocate", "id": id, "box": shifted})]);
                    }
                    return;
                }
                self.paper.drag_note_start = None;

                if matches!(tname.as_str(), "mark" | "under" | "strike") {
                    if self.paper.has_sel() {
                        self.draw_mark(&tname, None);
                    }
                    return;
                }
                if tname == "erase" {
                    if let Some(n) = self.note_at(page, nx, ny) {
                        self.doc_change(vec![json!({"op": "delete", "id": n.id})]);
                    }
                    return;
                }
                if !tname.is_empty() {
                    self.draw_put(page, nx, ny, tx);
                    return;
                }
                // Click on link or sticky note
                if !self.paper.has_sel() {
                    if let Some(link) = self.link_at(page, nx, ny) {
                        self.follow_link(&link, tx);
                    } else if let Some(n) = self.note_at(page, nx, ny)
                        && n.kind == "note"
                    {
                        self.open_edit_note(&n, tx);
                    }
                }
            }
        }
    }

    pub fn draw_mark(&mut self, name: &str, color_override: Option<String>) {
        let kind = match name {
            "under" => "underline",
            "strike" => "strike",
            _ => "highlight",
        };
        let boxes = self.paper.sel_boxes();
        if boxes.is_empty() {
            return;
        }
        let col = color_override.unwrap_or_else(|| self.prefs.color_of(name));
        let ops: Vec<Value> = boxes
            .into_iter()
            .map(|(page, bs)| {
                let rounded: Vec<[f64; 4]> = bs
                    .into_iter()
                    .map(|b| b.map(|v| (v * 1e5).round() / 1e5))
                    .collect();
                json!({"op": "highlight", "page": page, "boxes": rounded, "color": col, "kind": kind})
            })
            .collect();
        self.paper.clear_sel();
        self.doc_change(ops);
    }

    fn commit_drawing(&mut self, page: usize, pts: &[[f32; 2]], pw: f32, ph: f32) {
        let color = self.prefs.color_of(&self.tool);
        let width = self.prefs.width_of(&self.tool);
        let round5 = |v: f64| (v * 1e5).round() / 1e5;
        let to_norm = |p: [f32; 2]| [round5((p[0] / pw.max(1.0)) as f64), round5((p[1] / ph.max(1.0)) as f64)];
        if matches!(self.tool.as_str(), "pen" | "brush") {
            let mut flat = Vec::with_capacity(pts.len() * 2);
            for &p in pts {
                let n = to_norm(p);
                flat.push(n[0]);
                flat.push(n[1]);
            }
            let op = json!({
                "op": "stroke",
                "page": page,
                "strokes": [flat],
                "width": width,
                "color": color,
                "opacity": if self.tool == "brush" { 0.45 } else { 1.0 }
            });
            self.doc_change(vec![op]);
        } else {
            let a = to_norm(pts[0]);
            let b = to_norm(*pts.last().unwrap());
            let flat = matches!(self.tool.as_str(), "line" | "arrow");
            let rect = if flat {
                [a[0], a[1], round5(b[0] - a[0]), round5(b[1] - a[1])]
            } else {
                [a[0].min(b[0]), a[1].min(b[1]), round5((b[0] - a[0]).abs()), round5((b[1] - a[1]).abs())]
            };
            self.doc_change(vec![json!({
                "op": "shape",
                "page": page,
                "kind": self.tool,
                "box": rect,
                "width": width,
                "color": color
            })]);
        }
    }

    pub fn draw_put(&mut self, page: usize, x: f64, y: f64, tx: &mut Tx) {
        match self.tool.as_str() {
            "note" => {
                self.paper.note_bubble = Some(NoteBubble {
                    page,
                    x,
                    y,
                    old_id: None,
                    old_text: String::new(),
                    color: self.prefs.color_of("note"),
                    header: say("New note"),
                    can_edit: true,
                    edit: TextEdit::new(""),
                });
                tx.focus("note-bubble-edit", false);
            }
            "text" => {
                self.paper.inline_text = Some(InlineTextBox {
                    page,
                    x,
                    y: (y - 0.008).max(0.0),
                    old_id: None,
                    old_text: String::new(),
                    edit: TextEdit::new(""),
                });
                tx.focus("inline-text-edit", false);
            }
            "sign" => {
                let Some(sig) = self.prefs.sign.clone() else {
                    self.open_sign_pad();
                    return;
                };
                let sz = self.doc_info.as_ref().and_then(|i| i.sizes.get(page)).copied().unwrap_or([595.0, 842.0]);
                let w = (170.0 / sz[0]).min(0.32);
                let h = w * sz[0] / sig.aspect.max(0.1) / sz[1];
                let sx = (x - w * 0.5).clamp(0.0, (1.0 - w).max(0.0));
                let sy = (y - h * 0.5).clamp(0.0, (1.0 - h).max(0.0));
                let strokes: Vec<Vec<f64>> = sig
                    .strokes
                    .iter()
                    .map(|l| {
                        l.iter()
                            .enumerate()
                            .map(|(i, &v)| {
                                let p = if i % 2 == 1 { sy + v * h } else { sx + v * w };
                                (p * 1e5).round() / 1e5
                            })
                            .collect()
                    })
                    .collect();
                let color = self.prefs.color_of("sign");
                self.tool.clear();
                self.doc_change(vec![json!({
                    "op": "stroke",
                    "page": page,
                    "strokes": strokes,
                    "width": sig.width * w * sz[0],
                    "color": color,
                    "opacity": 1.0
                })]);
            }
            "image" => {
                self.tool.clear();
                let Some(h) = self.kit.handle.clone() else { return };
                let folder = crate::model::xdg_dir("XDG_PICTURES_DIR", "Pictures"); // untranslated
                let filters = serde_json::to_string(&json!([{"name": say("Pictures"), "globs": ["*.png", "*.jpg", "*.jpeg", "*.webp"]}])).unwrap_or_default();
                crate::bridge::run_chooser(
                    crate::bridge::ChooserReq {
                        mode: "open", // untranslated
                        folder,
                        title: say("Insert an image"),
                        accept: String::new(),
                        name: String::new(),
                        many: false,
                        filters_json: filters,
                    },
                    h,
                    move |paths, s, _| {
                        let Some(img_p) = paths.into_iter().next() else { return };
                        let Some((iw, ih)) = crate::bridge::probe_image_size(&img_p) else {
                            s.notice(say("Could not read image"), true);
                            return;
                        };
                        let sz = s.doc_info.as_ref().and_then(|i| i.sizes.get(page)).copied().unwrap_or([595.0, 842.0]);
                        let w = (iw as f64 * 0.75 / sz[0]).min(0.4);
                        let h = (w * sz[0] * ih as f64 / iw as f64 / sz[1]).min(0.9);
                        let bx = (x - w * 0.5).clamp(0.0, (1.0 - w).max(0.0));
                        let by = (y - h * 0.5).clamp(0.0, (1.0 - h).max(0.0));
                        s.doc_change(vec![json!({"op": "image", "page": page, "box": [bx, by, w, h], "path": img_p})]);
                    },
                );
            }
            _ => {}
        }
    }

    pub fn open_edit_note(&mut self, n: &NoteItem, tx: &mut Tx) {
        self.paper.held = Some(n.id.clone());
        if n.kind == "text" {
            self.paper.inline_text = Some(InlineTextBox {
                page: n.page,
                x: n.rect[0],
                y: n.rect[1],
                old_id: Some(n.id.clone()),
                old_text: n.text.clone(),
                edit: TextEdit::new(&n.text),
            });
            tx.focus("inline-text-edit", false);
        } else {
            let mut parts = Vec::new();
            if !n.author.is_empty() { parts.push(n.author.clone()); }
            if n.date > 0 { parts.push(format_when(n.date)); }
            let header = if parts.is_empty() { say("Note") } else { parts.join("  ·  ") };
            let can_edit = self.can_edit();
            self.paper.note_bubble = Some(NoteBubble {
                page: n.page,
                x: n.rect[0] + if n.kind == "note" { 0.0 } else { n.rect[2] * 0.5 },
                y: n.rect[1] + n.rect[3] * 0.5,
                old_id: Some(n.id.clone()),
                old_text: n.text.clone(),
                color: if n.color.is_empty() { self.prefs.color_of("note") } else { n.color.clone() },
                header,
                can_edit,
                edit: TextEdit::new(&n.text),
            });
            if can_edit {
                tx.focus("note-bubble-edit", false);
            }
        }
    }

    pub fn close_popups_and_commit(&mut self) {
        if let Some(it) = self.paper.inline_text.take() {
            let t = it.edit.text.trim().to_string();
            if let Some(id) = it.old_id {
                if t != it.old_text {
                    if t.is_empty() {
                        self.doc_change(vec![json!({"op": "delete", "id": id})]);
                    } else {
                        self.doc_change(vec![json!({"op": "edit", "id": id, "text": t})]);
                    }
                }
            } else if !t.is_empty() {
                let col = self.prefs.color_of("text");
                self.doc_change(vec![json!({
                    "op": "text",
                    "page": it.page,
                    "x": it.x,
                    "y": it.y,
                    "w": (1.0 - it.x).min(0.45).max(0.15),
                    "text": t,
                    "size": self.prefs.text_size,
                    "color": col
                })]);
            }
        }
        if let Some(nb) = self.paper.note_bubble.take() {
            let t = nb.edit.text.trim().to_string();
            if let Some(id) = nb.old_id {
                if nb.can_edit && t != nb.old_text {
                    self.doc_change(vec![json!({"op": "edit", "id": id, "text": t})]);
                }
            } else if !t.is_empty() {
                self.doc_change(vec![json!({
                    "op": "note",
                    "page": nb.page,
                    "x": nb.x,
                    "y": nb.y,
                    "text": t,
                    "color": nb.color
                })]);
                if self.tool == "note" {
                    self.tool.clear();
                }
            }
        }
        self.commit_active_field();
    }

    pub fn commit_active_field(&mut self) {
        let Some(fid) = self.paper.active_field.take() else { return };
        let Some(f) = self.fields.iter().find(|x| x.id == fid).cloned() else { return };
        let mut val = self.paper.field_edit.text.clone();
        if f.max_len > 0 && val.chars().count() > f.max_len {
            val = val.chars().take(f.max_len).collect();
        }
        if val != f.value_str {
            self.doc_change(vec![json!({"op": "field", "id": fid, "value": val})]);
        }
    }

    pub fn step_form_field(&mut self, dir: i32, tx: &mut Tx) {
        let cur_id = self.paper.active_field.clone();
        self.commit_active_field();
        let text_fields: Vec<FormFieldItem> = self
            .fields
            .iter()
            .filter(|f| f.kind == "text" && !f.read_only)
            .cloned()
            .collect();
        if text_fields.is_empty() {
            return;
        }
        let idx = cur_id
            .as_deref()
            .and_then(|id| text_fields.iter().position(|f| f.id == id))
            .unwrap_or(0) as i32;
        let next = (idx + dir).rem_euclid(text_fields.len() as i32) as usize;
        let f = &text_fields[next];
        self.paper_reveal(f.page, f.rect);
        self.paper.active_field = Some(f.id.clone());
        self.paper.field_edit = TextEdit::new(&f.value_str);
        tx.focus("pdf-form-field", false);
    }

    pub fn page_list_tap(&mut self, p: usize, ctrl: bool, shift: bool, is_board: bool) {
        if shift {
            let a = self.paper.page_anchor.min(p);
            let b = self.paper.page_anchor.max(p);
            self.paper.page_sel = (a..=b).collect();
        } else if ctrl {
            if let Some(pos) = self.paper.page_sel.iter().position(|&x| x == p) {
                self.paper.page_sel.remove(pos);
            } else {
                self.paper.page_sel.push(p);
            }
            self.paper.page_anchor = p;
        } else {
            self.paper.page_sel = if is_board { vec![p] } else { Vec::new() };
            self.paper.page_anchor = p;
            if !is_board {
                self.paper_go_to(p, 0.0);
            }
        }
        self.paper.page_cursor = p;
    }

    pub fn page_list_handle_key(&mut self, ev: &KeyEvent, tx: &mut Tx) -> bool {
        let pages = self.doc_info.as_ref().map_or(0, |i| i.pages);
        if pages == 0 {
            return false;
        }
        let across = (((self.last_w.get() - 32.0) / 180.0).floor() as i32).max(1);
        let delta: Option<i32> = match ev.key {
            Key::Right => Some(1),
            Key::Left => Some(-1),
            Key::Down => Some(across),
            Key::Up => Some(-across),
            Key::PageDown => Some(across * 3),
            Key::PageUp => Some(-across * 3),
            Key::Home => Some(-1_000_000),
            Key::End => Some(1_000_000),
            Key::Enter => {
                let p = self.paper.page_cursor;
                self.arranging = false;
                self.paper_go_to(p, 0.0);
                return true;
            }
            _ => None,
        };
        if let Some(d) = delta {
            if ev.mods.alt && !self.paper.page_sel.is_empty() {
                let to = if d > 0 {
                    let max_p = *self.paper.page_sel.iter().max().unwrap_or(&0) as i32;
                    (max_p + 1 + d).clamp(0, pages as i32) as usize
                } else {
                    let min_p = *self.paper.page_sel.iter().min().unwrap_or(&0) as i32;
                    (min_p + d).max(0) as usize
                };
                self.run_action(&format!("pMove:{to}"), tx);
                return true;
            }
            let to = (self.paper.page_cursor as i32 + d).clamp(0, pages as i32 - 1) as usize;
            self.page_list_tap(to, false, ev.mods.shift, true);
            return true;
        }
        false
    }
}

pub fn render_paper(s: &App, w: f32, h: f32, headroom: f32, footroom: f32, left_room: f32) -> El {
    let t = &s.theme;
    let m = PaperMetrics::compute(s, w, h, headroom, footroom, left_room);
    let max_x = (m.content_w - w).max(0.0);
    let max_y = (m.content_h - h).max(0.0);
    let sx = s.paper.scroll_x.clamp(0.0, max_x);
    let sy = s.paper.scroll_y.clamp(0.0, max_y);

    let first_row = m.row_at(sy).saturating_sub(1);
    let last_row = (m.row_at(sy + h) + 1).min(m.rows.len().saturating_sub(1));

    let stage_h = (h - headroom).max(1.0);
    let sy_stage = sy + headroom;

    let mut stage = el()
        .key("paper-stage")
        .absolute(0.0, headroom)
        .size(w, stage_h)
        .clip_rounded(0.0)
        .on_wheel(move |s: &mut App, ev, _| {
            if ev.mods.ctrl {
                s.paper_zoom_by(if ev.dy > 0.0 { 1 } else { -1 });
                return true;
            }
            s.paper.scroll_x = (s.paper.scroll_x - ev.dx * 48.0).clamp(0.0, max_x);
            s.paper.scroll_y = (s.paper.scroll_y - ev.dy * 64.0).clamp(0.0, max_y);
            s.paper_request_visible();
            true
        })
        .on_press(|s: &mut App| {
            s.close_popups_and_commit();
            s.paper.clear_sel();
            s.paper.held = None;
        });

    if !m.rows.is_empty() {
        for ri in first_row..=last_row {
            let Some(r) = m.rows.get(ri) else { continue };
            stage = stage.child(render_leaf(s, r.a, &m, sx, sy_stage, headroom));
            if let Some(b) = r.b {
                stage = stage.child(render_leaf(s, b, &m, sx, sy_stage, headroom));
            }
        }
    }

    // Floating SelIsland for selected text or held annotation
    if let Some(island) = render_sel_island(s, &m, w, stage_h, sx, sy_stage) {
        stage = stage.child(island);
    }

    // Inline FreeText editor over page
    if let Some(it) = s.paper.inline_text.as_ref() {
        let (lx, ly, lw, lh) = m.rect_of(s, it.page);
        let px = lx - sx + it.x as f32 * lw;
        let py = ly - sy_stage + it.y as f32 * lh;
        let max_w = ((1.0 - it.x as f32) * lw).max(90.0).min(360.0);
        let pt_scale = s
            .doc_info
            .as_ref()
            .and_then(|i| i.sizes.get(it.page))
            .map_or(1.0, |sz| lw / sz[0] as f32);
        let fsz = (s.prefs.text_size as f32 * pt_scale).clamp(10.0, 48.0);
        stage = stage.child(
            el().key("inline-text-box")
                .absolute(px, py)
                .w(max_w)
                .min_h(32.0)
                .px(6.0)
                .py(4.0)
                .radius(6.0)
                .fill(Color::WHITE.alpha(0.95))
                .border(1.5, t.accent)
                .child(
                    text_input(&it.edit, font(fsz, 500.0))
                        .key("inline-text-edit")
                        .label(say("Text"))
                        .w(max_w - 12.0)
                        .color(parse_hex_color(&s.prefs.color_of("text"), Color::BLACK))
                        .caret(t.accent, t.accent.alpha(0.25))
                        .on_submit(|s: &mut App, _| s.close_popups_and_commit())
                        .on_edit_opt(edit_access_opt(|s: &mut App| s.paper.inline_text.as_mut().map(|x| &mut x.edit))),
                ),
        );
    }

    // Floating Note bubble popup
    if let Some(nb) = s.paper.note_bubble.as_ref() {
        let (lx, ly, lw, lh) = m.rect_of(s, nb.page);
        let bx = (lx - sx + nb.x as f32 * lw + 20.0).clamp(8.0, (w - 268.0).max(8.0));
        let by = (ly - sy_stage + nb.y as f32 * lh + 12.0).clamp(4.0, (stage_h - 190.0).max(8.0));
        let dot_col = parse_hex_color(&nb.color, t.accent);
        let mut hdr = row()
            .w(236.0)
            .gap(8.0)
            .center_y()
            .child(el().size(10.0, 10.0).radius(5.0).fill(dot_col))
            .child(text(nb.header.clone()).font(font(12.0, 560.0)).color(t.muted).truncate().grow(1.0));
        if let Some(del_id) = nb.old_id.clone() && nb.can_edit {
            hdr = hdr.child(
                Button::sign("trash", say("Remove")).size(26.0).danger().go(s, "nb-del", move |s, _| {
                    s.paper.note_bubble = None;
                    s.paper.held = None;
                    s.doc_change(vec![json!({"op": "delete", "id": del_id})]);
                }),
            );
        }
        hdr = hdr.child(
            Button::sign("check", say("Done")).size(26.0).go(s, "nb-ok", |s, _| s.close_popups_and_commit()),
        );
        stage = stage.child(
            glass(t, 18.0, 0.96)
                .key("note-bubble")
                .absolute(bx, by)
                .w(260.0)
                .padding(12.0)
                .on_press(|_: &mut App| {})
                .child(
                    col()
                        .w(236.0)
                        .gap(8.0)
                        .child(hdr)
                        .child(
                            el().w(236.0)
                                .min_h(76.0)
                                .padding(8.0)
                                .radius(10.0)
                                .fill(t.ink(0.06))
                                .child(
                                    text_input(&nb.edit, font(13.5, 480.0))
                                        .key("note-bubble-edit")
                                        .label(say("Note"))
                                        .w(220.0)
                                        .min_h(60.0)
                                        .color(t.text)
                                        .placeholder(say("Write here"), t.muted)
                                        .caret(t.accent, t.accent.alpha(0.25))
                                        .on_edit_opt(edit_access_opt(|s: &mut App| {
                                            s.paper.note_bubble.as_mut().filter(|b| b.can_edit).map(|x| &mut x.edit)
                                        })),
                                ),
                        ),
                ),
        );
    }

    stage
}

fn render_leaf(s: &App, page: usize, m: &PaperMetrics, sx: f32, sy: f32, headroom: f32) -> El {
    let t = &s.theme;
    let (px, py, pw, ph) = m.rect_of(s, page);
    let vx = px - sx;
    let vy = py - sy;
    let bg = if s.prefs.night {
        Color::srgb_u8(16, 16, 18)
    } else {
        Color::WHITE
    };
    let cursor = match s.tool.as_str() {
        "erase" => Cursor::Pointer,
        "" | "mark" | "under" | "strike" => Cursor::Text,
        _ => Cursor::Crosshair,
    };

    let mut leaf = el()
        .key(format!("leaf-{page}"))
        .absolute(vx, vy)
        .size(pw, ph)
        .fill(bg)
        .border(1.0, if t.dark { t.ink(if s.prefs.night { 0.16 } else { 0.08 }) } else { Color::srgba_u8(0, 26, 31, 32) })
        .shadow(3.0, 14.0, Color::BLACK.alpha(if t.dark { 0.4 } else { 0.1 }))
        .cursor(cursor)
        .on_drag(move |s: &mut App, d, tx| s.on_leaf_drag(page, pw, ph, &d, tx))
        .on_secondary_press(move |s: &mut App, ev, _| {
            let nx = ((ev.x - vx) / pw.max(1.0)).clamp(0.0, 1.0) as f64;
            let ny = ((ev.y - (vy + headroom)) / ph.max(1.0)).clamp(0.0, 1.0) as f64;
            s.open_page_context_menu(page, nx, ny, ev.x, ev.y);
        });

    if let Some((_, px_img)) = s.paper.page_bmps.get(&page) {
        leaf = leaf.child(el().size(pw, ph).pixels_fit(px_img, SurfaceFit::Fill));
    }

    // Search hit highlights on this page
    for (hi, hit) in s.doc_hits.iter().enumerate() {
        if hit.page != Some(page) {
            continue;
        }
        let active = hi as i32 == s.doc_hit;
        for b in &hit.boxes {
            leaf = leaf.child(
                el().absolute(b[0] as f32 * pw - 1.0, b[1] as f32 * ph - 1.0)
                    .size(b[2] as f32 * pw + 2.0, b[3] as f32 * ph + 2.0)
                    .radius(3.0)
                    .fill(if active {
                        Color::srgba_u8(255, 138, 61, 132)
                    } else {
                        Color::srgba_u8(255, 216, 74, 92)
                    })
                    .border(if active { 2.0 } else { 0.0 }, Color::srgb_u8(232, 89, 12)),
            );
        }
    }

    // Text selection highlights
    if let Some((a, b)) = s.paper.range_on(page)
        && let Some(pt) = s.paper.texts.get(&page)
    {
        for bx in pt.boxes_of(a, b) {
            leaf = leaf.child(
                el().absolute(bx[0] as f32 * pw, bx[1] as f32 * ph)
                    .size(bx[2] as f32 * pw, bx[3] as f32 * ph)
                    .fill(t.accent.alpha(0.32)),
            );
        }
    }

    // Held annotation outline
    if let Some(hid) = s.paper.held.as_deref()
        && let Some(note) = s.notes.iter().find(|n| n.id == hid && n.page == page)
    {
        let b = s.paper.shift_box.unwrap_or(note.rect);
        leaf = leaf.child(
            el().absolute(b[0] as f32 * pw - 3.0, b[1] as f32 * ph - 3.0)
                .size(b[2] as f32 * pw + 6.0, b[3] as f32 * ph + 6.0)
                .radius(4.0)
                .fill(if s.paper.shift_box.is_some() { t.accent.alpha(0.14) } else { Color::TRANSPARENT })
                .border(1.5, t.accent),
        );
    }

    // Live stroke/shape preview while dragging
    if s.paper.draw_page == Some(page) && s.paper.draw_pts.len() >= 2 {
        let mut col = parse_hex_color(&s.prefs.color_of(&s.tool), t.accent);
        if s.tool == "brush" {
            col = col.alpha(0.45);
        }
        let lw = (s.prefs.width_of(&s.tool) * m.scale).max(1.5) as f32;
        let shape = build_preview_shape(&s.tool, &s.paper.draw_pts, lw, col);
        leaf = leaf.child(el().size(pw, ph).shape(shape.view_box(pw, ph)));
    }

    // Interactive PDF form fields when filling
    if s.is_filling() {
        let can_edit = s.can_edit();
        for f in s.fields.iter().filter(|f| f.page == page) {
            let locked = f.read_only || !can_edit;
            let fx = f.rect[0] as f32 * pw;
            let fy = f.rect[1] as f32 * ph;
            let fw = (f.rect[2] as f32 * pw).max(10.0);
            let fh = (f.rect[3] as f32 * ph).max(10.0);
            let active = s.paper.active_field.as_deref() == Some(f.id.as_str());
            let f_cl = f.clone();

            if active && f.kind == "text" {
                let fsz = (12.0 * m.scale as f32).min(if f.multiline { 12.0 * m.scale as f32 } else { fh * 0.68 }).max(8.0);
                let mut inp = text_input(&s.paper.field_edit, font(fsz, 480.0))
                    .key("pdf-form-field")
                    .label(f.label.clone())
                    .w((fw - 4.0).max(8.0))
                    .h((fh - 4.0).max(8.0))
                    .color(if s.prefs.night { Color::srgb_u8(242, 242, 242) } else { Color::srgb_u8(17, 17, 17) })
                    .caret(t.accent, t.accent.alpha(0.25))
                    .on_edit(rune::edit_access(|s: &mut App| &mut s.paper.field_edit));
                if !f.multiline {
                    inp = inp.single_line().on_submit(|s: &mut App, _| s.commit_active_field());
                }
                leaf = leaf.child(
                    el().absolute(fx, fy)
                        .size(fw, fh)
                        .padding(2.0)
                        .fill(if s.prefs.night { Color::srgb_u8(27, 27, 31) } else { Color::WHITE })
                        .border(2.0, t.accent)
                        .on_press(|_: &mut App| {})
                        .child(inp),
                );
            } else if !locked {
                leaf = leaf.child(
                    el().key(format!("ff-{}", f.id))
                        .absolute(fx, fy)
                        .size(fw, fh)
                        .radius(if f.kind == "text" { 0.0 } else { 2.0 })
                        .fill(t.accent.alpha(0.08))
                        .hover(t.accent.alpha(0.18))
                        .border(0.8, t.accent.alpha(0.45))
                        .cursor(if f.kind == "text" { Cursor::Text } else { Cursor::Pointer })
                        .help(f.label.clone())
                        .on_press(move |s: &mut App, tx: &mut Tx| {
                            s.activate_form_field(&f_cl, vx + fx, vy + headroom + fy + fh + 2.0, tx);
                        }),
                );
            }
        }
    }

    leaf
}

fn build_preview_shape(tool: &str, pts: &[[f32; 2]], lw: f32, col: Color) -> Shape {
    let a = pts[0];
    let b = *pts.last().unwrap();
    match tool {
        "pen" | "brush" => Shape::new().stroke_with(pts.to_vec(), false, lw, LineCap::Round, col),
        "rect" => Shape::new().stroke_with(
            vec![a, [b[0], a[1]], b, [a[0], b[1]]],
            true,
            lw,
            LineCap::Round,
            col,
        ),
        "ellipse" => {
            let cx = (a[0] + b[0]) * 0.5;
            let cy = (a[1] + b[1]) * 0.5;
            let rx = ((b[0] - a[0]) * 0.5).abs().max(0.5);
            let ry = ((b[1] - a[1]) * 0.5).abs().max(0.5);
            let ring: Vec<[f32; 2]> = (0..48)
                .map(|i| {
                    let ang = (i as f32 / 48.0) * TAU;
                    [cx + rx * ang.cos(), cy + ry * ang.sin()]
                })
                .collect();
            Shape::new().stroke_with(ring, true, lw, LineCap::Round, col)
        }
        "arrow" => {
            let ang = (b[1] - a[1]).atan2(b[0] - a[0]);
            let head = (lw * 4.0).max(10.0);
            let p1 = [b[0] - head * (ang - 0.45).cos(), b[1] - head * (ang - 0.45).sin()];
            let p2 = [b[0] - head * (ang + 0.45).cos(), b[1] - head * (ang + 0.45).sin()];
            Shape::new()
                .line(a, b, lw, LineCap::Round, col)
                .stroke_with(vec![p1, b, p2], false, lw, LineCap::Round, col)
        }
        _ => Shape::new().line(a, b, lw, LineCap::Round, col),
    }
}

fn render_sel_island(s: &App, m: &PaperMetrics, w: f32, h: f32, sx: f32, sy: f32) -> Option<El> {
    if s.showing || !s.tool.is_empty() || s.paper.inline_text.is_some() || s.paper.note_bubble.is_some() || s.paper.shift_box.is_some() {
        return None;
    }
    let held_note = s.paper.held.as_deref().and_then(|id| s.notes.iter().find(|n| n.id == id));
    let anchor_rect = if let Some(n) = held_note {
        let (lx, ly, lw, lh) = m.rect_of(s, n.page);
        Some((
            lx - sx + n.rect[0] as f32 * lw,
            ly - sy + n.rect[1] as f32 * lh,
            n.rect[2] as f32 * lw,
            n.rect[3] as f32 * lh,
        ))
    } else if s.paper.has_sel() {
        let mut r: Option<(f32, f32, f32, f32)> = None;
        for (page, bs) in s.paper.sel_boxes() {
            let (lx, ly, lw, lh) = m.rect_of(s, page);
            for b in bs {
                let x0 = lx - sx + b[0] as f32 * lw;
                let y0 = ly - sy + b[1] as f32 * lh;
                let x1 = x0 + b[2] as f32 * lw;
                let y1 = y0 + b[3] as f32 * lh;
                if y1 < 0.0 || y0 > h { continue; }
                r = Some(match r {
                    None => (x0, y0, x1, y1),
                    Some((ax0, ay0, ax1, ay1)) => (ax0.min(x0), ay0.min(y0), ax1.max(x1), ay1.max(y1)),
                });
            }
        }
        r.map(|(x0, y0, x1, y1)| (x0, y0, x1 - x0, y1 - y0))
    } else {
        None
    }?;

    let t = &s.theme;
    let can = s.can_edit();
    let mut r = row().h(44.0).px(6.0).gap(2.0).center_y();
    let show_dots = can && held_note.is_none_or(|n| !matches!(n.kind.as_str(), "image" | "stamp"));
    let mut est_w = 12.0f32;
    if show_dots {
        let indices: &[usize] = if held_note.is_some() { &[0, 1, 2, 3, 5] } else { &[0, 1, 2, 3] };
        for &ci in indices {
            let hex = TOOL_COLORS[ci];
            let c = parse_hex_color(hex, t.accent);
            let is_note = held_note.is_some();
            r = r.child(
                el().size(28.0, 36.0)
                    .center()
                    .cursor(Cursor::Pointer)
                    .help(say("Highlight"))
                    .on_press(move |s: &mut App, tx: &mut Tx| {
                        if is_note {
                            s.run_action(&format!("color:{hex}"), tx);
                        } else {
                            s.draw_mark("mark", Some(hex.to_string()));
                        }
                    })
                    .child(el().size(18.0, 18.0).radius(9.0).fill(c).border(1.0, t.ink(0.2))),
            );
            est_w += 30.0;
        }
    }
    if let Some(n) = held_note {
        if can && matches!(n.kind.as_str(), "note" | "text") {
            r = r.child(Button::sign("rename", say("Edit note")).size(34.0).go(s, "si-edit", |s, tx| s.run_action("edit", tx)));
            est_w += 36.0;
        }
        if !n.text.is_empty() {
            r = r.child(Button::sign("copy", say("Copy text")).size(34.0).go(s, "si-copy", |s, tx| s.run_action("copy", tx)));
            est_w += 36.0;
        }
        if can {
            r = r.child(Button::sign("trash", say("Remove  ·  Del")).size(34.0).danger().go(s, "si-del", |s, tx| s.run_action("remove", tx)));
            est_w += 36.0;
        }
    } else {
        if can {
            r = r
                .child(Button::sign("underline", say("Underline")).size(34.0).go(s, "si-u", |s, _| s.draw_mark("under", None)))
                .child(Button::sign("strike", say("Strikethrough")).size(34.0).go(s, "si-s", |s, _| s.draw_mark("strike", None)))
                .child(Button::sign("note", say("Add a note")).size(34.0).go(s, "si-n", |s, tx| s.run_action("noteHere", tx)));
            est_w += 108.0;
        }
        r = r
            .child(Button::sign("copy", say("Copy  ·  Ctrl+C")).size(34.0).go(s, "si-c", |s, tx| s.run_action("copy", tx)))
            .child(Button::sign("search", say("Search online")).size(34.0).go(s, "si-web", |s, tx| s.run_action("search", tx)));
        est_w += 72.0;
    }

    let above = anchor_rect.1 - 56.0 > m.headroom;
    let x = (anchor_rect.0 + anchor_rect.2 * 0.5 - est_w * 0.5).clamp(8.0, (w - est_w - 8.0).max(8.0));
    let y = if above {
        anchor_rect.1 - 54.0
    } else {
        (anchor_rect.1 + anchor_rect.3 + 10.0).min(h - 44.0 - m.footroom)
    };
    Some(glass(t, 22.0, 0.95).key("sel-island").absolute(x, y).h(44.0).on_press(|_: &mut App| {}).child(r))
}

/// Left sidebar (`Side.qml` + `PageList.qml` thumbnail strip).
pub fn render_sidebar(s: &App, h: f32, headroom: f32) -> El {
    let t = &s.theme;
    let sw = 212.0;
    let sh = (h - headroom - RIM).max(140.0);
    let inner_w = sw - 16.0;

    let segs = signs(
        s,
        "side-tabs",
        &s.prefs.side,
        vec![
            ("pages".into(), "docs", say("Pages")),
            ("index".into(), "index", say("Outline")),
            ("notes".into(), "note", say("Notes")),
        ],
        |s, id| {
            s.prefs.side = id.to_string();
            s.prefs.save();
            s.paper_request_visible();
        },
    );

    let body_h = (sh - 56.0).max(60.0);
    let body = match s.prefs.side.as_str() {
        "index" => render_outline_list(s, inner_w, body_h),
        "notes" => render_notes_list(s, inner_w, body_h),
        _ => render_thumb_column(s, inner_w, body_h),
    };

    glass(t, 26.0, 0.90)
        .key("doc-sidebar")
        .absolute(RIM, headroom)
        .size(sw, sh)
        .on_press(|_: &mut App| {})
        .child(
            col()
                .size(sw, sh)
                .px(8.0)
                .py(8.0)
                .gap(8.0)
                .child(row().w(inner_w).justify_center().child(segs))
                .child(body),
        )
}

fn render_thumb_column(s: &App, w: f32, h: f32) -> El {
    let t = &s.theme;
    let pages = s.doc_info.as_ref().map_or(0, |i| i.pages);
    let cur = s.current_page();
    let mut list = col().w(w).shrink_by(0.0).gap(6.0).pb(8.0);
    for p in 0..pages {
        let sz = s.doc_info.as_ref().and_then(|i| i.sizes.get(p)).copied().unwrap_or([1.0, 1.4]);
        let ratio = (sz[1] / sz[0].max(1.0)).clamp(0.4, 1.6) as f32;
        let tw = (w - 32.0).clamp(60.0, 160.0);
        let th = (tw * ratio).round();
        let on = p == cur || s.paper.page_sel.contains(&p);
        let has_note = s.notes.iter().any(|n| n.page == p);
        let has_hit = s.doc_hits.iter().any(|h| h.page == Some(p));
        let mut sheet = el()
            .size(tw, th)
            .fill(if s.prefs.night { Color::srgb_u8(16, 16, 18) } else { Color::WHITE })
            .border(1.0, t.ink(0.14));
        if let Some((_, px)) = s.paper.thumb_bmps.get(&p) {
            sheet = sheet.child(el().size(tw, th).pixels_fit(px, SurfaceFit::Fill));
        }
        let mut box_el = col()
            .key(format!("st-{p}"))
            .w(w)
            .py(8.0)
            .gap(5.0)
            .center()
            .radius(14.0)
            .fill(if on { t.accent.alpha(if t.dark { 0.24 } else { 0.15 }) } else { Color::TRANSPARENT })
            .hover(if on { t.accent.alpha(if t.dark { 0.28 } else { 0.18 }) } else { t.ink(0.06) })
            .cursor(Cursor::Pointer)
            .on_press(move |s: &mut App| s.page_list_tap(p, false, false, false))
            .on_press_with(Mods::CTRL, move |s: &mut App| s.page_list_tap(p, true, false, false))
            .on_press_with(Mods::SHIFT, move |s: &mut App| s.page_list_tap(p, false, true, false))
            .child(sheet)
            .child(text((p + 1).to_string()).font(font(12.0, if on { 700.0 } else { 520.0 })).color(if on { t.text } else { t.muted }));
        if has_note {
            box_el = box_el.child(el().absolute(w - 18.0, 6.0).size(8.0, 8.0).radius(4.0).fill(t.accent));
        }
        if has_hit {
            box_el = box_el.child(el().absolute(10.0, 6.0).size(8.0, 8.0).radius(4.0).fill(Color::srgb_u8(255, 181, 46)));
        }
        list = list.child(box_el);
    }
    col().key("thumb-scroll").size(w, h).scroll(ScrollSpec::default()).child(list)
}

fn render_outline_list(s: &App, w: f32, h: f32) -> El {
    let t = &s.theme;
    if s.outline.is_empty() {
        return el()
            .size(w, h)
            .center()
            .px(12.0)
            .child(text(say("This document has no table of contents")).font(font(13.0, 480.0)).color(t.muted).wrap());
    }
    let cur_p = s.current_page();
    let here = s.outline.iter().enumerate().rev().find(|(_, o)| o.page <= cur_p).map(|(i, _)| i);
    let mut list = col().w(w).shrink_by(0.0).gap(2.0).pb(8.0);
    for (idx, o) in s.outline.iter().enumerate() {
        let on = here == Some(idx);
        let indent = 10.0 + 12.0 * o.depth.min(4) as f32;
        let p = o.page;
        let y = o.y;
        list = list.child(
            row()
                .key(format!("ol-{idx}"))
                .w(w)
                .min_h(34.0)
                .pl(indent)
                .pr(10.0)
                .py(6.0)
                .gap(6.0)
                .radius(12.0)
                .fill(if on { t.accent.alpha(if t.dark { 0.24 } else { 0.15 }) } else { Color::TRANSPARENT })
                .hover(if on { t.accent.alpha(if t.dark { 0.28 } else { 0.18 }) } else { t.ink(0.06) })
                .cursor(Cursor::Pointer)
                .on_press(move |s: &mut App| s.paper_go_to(p, y))
                .child(
                    text(o.title.clone())
                        .font(font(13.0, if o.depth == 0 { 650.0 } else { 480.0 }))
                        .color(t.text)
                        .truncate()
                        .grow(1.0),
                )
                .child(text((o.page + 1).to_string()).font(font(12.0, 500.0)).color(t.muted)),
        );
    }
    col().key("outline-scroll").size(w, h).scroll(ScrollSpec::default()).child(list)
}

fn render_notes_list(s: &App, w: f32, h: f32) -> El {
    let t = &s.theme;
    let mut sorted = s.notes.clone();
    sorted.sort_by(|a, b| a.page.cmp(&b.page).then_with(|| a.rect[1].total_cmp(&b.rect[1])));
    if sorted.is_empty() {
        let msg = if s.can_edit() {
            say("No notes yet. Select text to highlight it, or press A to annotate")
        } else {
            say("No notes")
        };
        return el()
            .size(w, h)
            .center()
            .px(12.0)
            .child(text(msg).font(font(13.0, 480.0)).color(t.muted).wrap());
    }
    let mut list = col().w(w).shrink_by(0.0).gap(2.0).pb(8.0);
    for (idx, n) in sorted.into_iter().enumerate() {
        let on = s.paper.held.as_deref() == Some(n.id.as_str());
        let label = if !n.text.is_empty() { n.text.clone() } else { note_type_name(&n.kind) };
        let sub = if !n.author.is_empty() {
            format!("{}  ·  {}", fill("Page %1", &[&(n.page + 1).to_string()]), n.author)
        } else {
            fill("Page %1", &[&(n.page + 1).to_string()])
        };
        let ic_col = parse_hex_color(&n.color, t.muted);
        let n_click = n.clone();
        let n_menu = n.clone();
        list = list.child(
            row()
                .key(format!("nl-{idx}"))
                .w(w)
                .px(8.0)
                .py(8.0)
                .gap(8.0)
                .radius(12.0)
                .fill(if on { t.accent.alpha(if t.dark { 0.24 } else { 0.15 }) } else { Color::TRANSPARENT })
                .hover(if on { t.accent.alpha(if t.dark { 0.28 } else { 0.18 }) } else { t.ink(0.06) })
                .cursor(Cursor::Pointer)
                .on_press(move |s: &mut App, tx: &mut Tx| {
                    let was = s.paper.held.as_deref() == Some(n_click.id.as_str());
                    s.paper.held = Some(n_click.id.clone());
                    s.paper_reveal(n_click.page, n_click.rect);
                    if was {
                        s.open_edit_note(&n_click, tx);
                    }
                })
                .on_secondary_press(move |s: &mut App, ev, _| {
                    s.paper.held = Some(n_menu.id.clone());
                    s.open_note_context_menu(&n_menu, ev.x, ev.y);
                })
                .child(icon(note_type_icon(&n.kind), 16.0, ic_col))
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(2.0)
                        .child(text(label).font(font(13.0, 500.0)).color(t.text).truncate())
                        .child(quiet(t, sub).truncate()),
                ),
        );
    }
    col().key("notes-scroll").size(w, h).scroll(ScrollSpec::default()).child(list)
}

/// Full-window Page Organizer board (`arranging == true`).
pub fn render_page_board(s: &App, w: f32, h: f32, headroom: f32, footroom: f32) -> El {
    let t = &s.theme;
    let rim = if w < 620.0 { 10.0 } else { RIM };
    let content_w = (w - 2.0 * rim).max(160.0);
    let pages = s.doc_info.as_ref().map_or(0, |i| i.pages);
    let want = (w / 6.0).clamp(150.0, 210.0);
    let (n_cols, cell_w, gap) = blood::files_columns_layout(content_w as f64, want as f64, GUTTER as f64);
    let max_ratio = s
        .doc_info
        .as_ref()
        .map(|i| {
            i.sizes
                .iter()
                .map(|sz| (sz[1] / sz[0].max(1.0)).clamp(0.5, 1.6))
                .fold(0.75f64, f64::max)
        })
        .unwrap_or(1.4) as f32;
    let cell_h = ((cell_w - 24.0).max(60.0) * max_ratio + 42.0).round();

    let mut inner = col().w(content_w).shrink_by(0.0).pt(headroom).pb(footroom).gap(GUTTER);
    let mut p = 0;
    while p < pages {
        let mut r = row().w(content_w).gap(gap);
        for c in 0..n_cols {
            let idx = p + c;
            if idx < pages {
                let sz = s.doc_info.as_ref().and_then(|i| i.sizes.get(idx)).copied().unwrap_or([1.0, 1.4]);
                let aw = (cell_w - 24.0).min((cell_h - 42.0) * (sz[0] / sz[1].max(1.0)) as f32).max(40.0);
                let ah = (aw * (sz[1] / sz[0].max(1.0)) as f32).min(cell_h - 42.0).max(40.0);
                let on = s.paper.page_sel.contains(&idx);
                let mut sheet = el()
                    .size(aw, ah)
                    .fill(if s.prefs.night { Color::srgb_u8(16, 16, 18) } else { Color::WHITE })
                    .border(1.0, t.ink(0.16))
                    .shadow(2.0, 10.0, Color::BLACK.alpha(if t.dark { 0.4 } else { 0.14 }));
                if let Some((_, px)) = s.paper.thumb_bmps.get(&idx) {
                    sheet = sheet.child(el().size(aw, ah).pixels_fit(px, SurfaceFit::Fill));
                }
                r = r.child(
                    col()
                        .key(format!("pb-{idx}"))
                        .size(cell_w, cell_h)
                        .center()
                        .gap(6.0)
                        .radius(16.0)
                        .fill(if on { t.accent.alpha(if t.dark { 0.24 } else { 0.15 }) } else { t.ink(0.03) })
                        .hover(if on { t.accent.alpha(if t.dark { 0.28 } else { 0.18 }) } else { t.ink(0.07) })
                        .border(if on { 1.5 } else { 1.0 }, if on { t.accent.alpha(0.7) } else { t.ink(0.06) })
                        .cursor(Cursor::Pointer)
                        .on_press(move |s: &mut App| s.page_list_tap(idx, false, false, true))
                        .on_press_with(Mods::CTRL, move |s: &mut App| s.page_list_tap(idx, true, false, true))
                        .on_press_with(Mods::SHIFT, move |s: &mut App| s.page_list_tap(idx, false, true, true))
                        .on_secondary_press(move |s: &mut App, ev, _| {
                            if !s.paper.page_sel.contains(&idx) {
                                s.page_list_tap(idx, false, false, true);
                            }
                            s.open_pages_context_menu(ev.x, ev.y);
                        })
                        .child(sheet)
                        .child(text((idx + 1).to_string()).font(font(12.5, if on { 700.0 } else { 540.0 })).color(if on { t.text } else { t.muted })),
                );
            } else {
                r = r.child(el().size(cell_w, 1.0));
            }
        }
        inner = inner.child(r);
        p += n_cols;
    }

    col()
        .key("board-scroll")
        .absolute(0.0, 0.0)
        .size(w, h)
        .px(rim)
        .scroll(ScrollSpec::default())
        .child(inner)
}

/// Presentation mode (`Show.qml` parity).
pub fn render_show(s: &App, w: f32, h: f32) -> El {
    let pages = s.doc_info.as_ref().map_or(0, |i| i.pages);
    let p = s.paper.show_page;
    let mut root = el()
        .key("show-stage")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(Color::BLACK)
        .cursor(Cursor::Pointer)
        .on_press(|s: &mut App, tx: &mut Tx| s.show_step(1, tx))
        .on_secondary_press(|s: &mut App, _, tx| s.show_step(-1, tx))
        .on_wheel(|s: &mut App, ev, tx| {
            s.show_step(if ev.dy < 0.0 { 1 } else { -1 }, tx);
            true
        });

    if !s.paper.show_black
        && let Some(px) = s.paper.show_bmps.get(&p)
    {
        root = root.child(el().size(w, h).pixels_fit(px, SurfaceFit::Fit));
    }

    let tag = fill("%1 of %2   ·   Esc to exit", &[&(p + 1).to_string(), &pages.to_string()]);
    root.child(
        row()
            .pin(Some(0.0), None, Some(0.0), Some(24.0))
            .justify_center()
            .child(
                row()
                    .h(36.0)
                    .px(16.0)
                    .center_y()
                    .radius(18.0)
                    .fill(Color::BLACK.alpha(0.72))
                    .border(1.0, Color::WHITE.alpha(0.22))
                    .child(text(tag).font(font(13.0, 520.0)).color(Color::WHITE)),
            ),
    )
}

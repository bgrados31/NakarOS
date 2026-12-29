//! Text & Markdown editor (`Writer.qml` parity): paper card, undo/redo, Blood word count & line/col,
//! smart list Enter & Tab indent/outdent, accent-folded Find & Replace, crash-safe drafts, and safe Markdown preview.
use crate::App;
use crate::bridge;
use crate::model::{file_ext, plural};
use nakar_kit::{
    blood,
    parts::{RIM, font, title_font},
    words::say,
};
use rune::{
    Cursor, El, Key, KeyEvent, ScrollSpec, TextEdit, Tx, col, edit_access, el, row, text,
    text_input,
    tok::{Family, TextStyle},
};
use std::fs;

#[derive(Debug, Clone)]
pub struct WriterState {
    pub edit: TextEdit,
    pub dirty: bool,
    pub locked: bool,
    pub preview: bool,
    pub replacing: bool,
    pub replace_edit: TextEdit,
    pub query: String,
    pub hits: Vec<(usize, usize)>, // (byte_start, byte_len)
    pub hit: i32,
    pub words: usize,
    pub row: usize,
    pub col_pos: usize,
    pub undo_stack: Vec<String>,
    pub redo_stack: Vec<String>,
    pub last_snapshot: String,
    pub has_draft: bool,
}

impl Default for WriterState {
    fn default() -> Self {
        Self {
            edit: TextEdit::new(""),
            dirty: false,
            locked: false,
            preview: false,
            replacing: false,
            replace_edit: TextEdit::new(""),
            query: String::new(),
            hits: Vec::new(),
            hit: -1,
            words: 0,
            row: 1,
            col_pos: 1,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            last_snapshot: String::new(),
            has_draft: false,
        }
    }
}

impl WriterState {
    pub fn start(&mut self, initial: &str, read_only: bool, cursor_pos: usize, file: &str) -> bool {
        self.preview = false;
        self.replacing = false;
        self.query.clear();
        self.hits.clear();
        self.hit = -1;
        self.locked = read_only;
        self.undo_stack.clear();
        self.redo_stack.clear();

        let dp = bridge::draft_path(file);
        let draft_txt = fs::read_to_string(&dp).ok().filter(|s| !s.is_empty());
        let recovered = if let Some(dt) = draft_txt {
            self.has_draft = true;
            if dt != initial {
                self.edit.text = dt;
                self.dirty = true;
                true
            } else {
                self.edit.text = initial.to_string();
                self.dirty = false;
                false
            }
        } else {
            self.has_draft = false;
            self.edit.text = initial.to_string();
            self.dirty = false;
            false
        };
        let pos = clamp_char_boundary(&self.edit.text, cursor_pos);
        self.edit.focus = pos;
        self.edit.anchor = pos;
        self.last_snapshot = self.edit.text.clone();
        self.recompute_stats();
        recovered
    }

    pub fn on_edited(&mut self, file: &str) {
        if self.locked {
            self.edit.text = self.last_snapshot.clone();
            return;
        }
        if self.edit.text != self.last_snapshot {
            self.undo_stack.push(self.last_snapshot.clone());
            if self.undo_stack.len() > 200 {
                self.undo_stack.remove(0);
            }
            self.redo_stack.clear();
            self.last_snapshot = self.edit.text.clone();
            self.dirty = true;
            self.save_draft(file);
        }
        self.recompute_stats();
        if !self.query.is_empty() {
            let q = self.query.clone();
            self.find(&q);
        }
    }

    pub fn recompute_stats(&mut self) {
        let sel_slice = if self.edit.anchor != self.edit.focus {
            let a = clamp_char_boundary(&self.edit.text, self.edit.anchor.min(self.edit.focus));
            let b = clamp_char_boundary(&self.edit.text, self.edit.anchor.max(self.edit.focus));
            &self.edit.text[a..b]
        } else {
            &self.edit.text
        };
        self.words = if sel_slice.len() < 2_000_000 {
            blood::docs_word_count(sel_slice)
        } else {
            0
        };
        let (r, c) = blood::docs_line_col(&self.edit.text, self.edit.focus);
        self.row = r;
        self.col_pos = c;
    }

    pub fn save_draft(&mut self, file: &str) {
        let dp = bridge::draft_path(file);
        if let Some(par) = dp.parent() {
            let _ = fs::create_dir_all(par);
        }
        if fs::write(&dp, &self.edit.text).is_ok() {
            self.has_draft = true;
        }
    }

    pub fn drop_draft(&mut self, file: &str) {
        if self.has_draft {
            let _ = fs::remove_file(bridge::draft_path(file));
            self.has_draft = false;
        }
    }

    pub fn saved(&mut self, file: &str) {
        self.dirty = false;
        self.drop_draft(file);
    }

    pub fn undo(&mut self, file: &str) {
        let Some(prev) = self.undo_stack.pop() else { return };
        self.redo_stack.push(self.edit.text.clone());
        self.edit.text = prev.clone();
        self.last_snapshot = prev;
        let len = self.edit.text.len();
        self.edit.focus = self.edit.focus.min(len);
        self.edit.anchor = self.edit.focus;
        self.dirty = true;
        self.save_draft(file);
        self.recompute_stats();
    }

    pub fn redo(&mut self, file: &str) {
        let Some(next) = self.redo_stack.pop() else { return };
        self.undo_stack.push(self.edit.text.clone());
        self.edit.text = next.clone();
        self.last_snapshot = next;
        let len = self.edit.text.len();
        self.edit.focus = self.edit.focus.min(len);
        self.edit.anchor = self.edit.focus;
        self.dirty = true;
        self.save_draft(file);
        self.recompute_stats();
    }

    pub fn find(&mut self, q: &str) {
        self.query = q.to_string();
        self.hits.clear();
        self.hit = -1;
        if q.is_empty() {
            return;
        }
        let mut at = 0usize;
        while self.hits.len() < 20_000 {
            let Some((start, len)) = blood::docs_find_folded(&self.edit.text, q, at) else {
                break;
            };
            self.hits.push((start, len));
            at = start + len.max(1);
        }
        if !self.hits.is_empty() {
            let cur = self.edit.focus.min(self.edit.anchor);
            let k = self.hits.iter().position(|&(s, _)| s >= cur).unwrap_or(0);
            self.go_hit(k as i32);
        }
    }

    pub fn go_hit(&mut self, idx: i32) {
        if self.hits.is_empty() {
            return;
        }
        let n = self.hits.len() as i32;
        self.hit = idx.rem_euclid(n);
        let (a, len) = self.hits[self.hit as usize];
        self.edit.anchor = a;
        self.edit.focus = (a + len).min(self.edit.text.len());
        self.recompute_stats();
    }

    pub fn next_hit(&mut self, dir: i32) {
        if self.hits.is_empty() {
            return;
        }
        let next = if self.hit < 0 { 0 } else { self.hit + dir };
        self.go_hit(next);
    }

    pub fn swap_one(&mut self, by: &str, file: &str) {
        if self.locked || self.hit < 0 || (self.hit as usize) >= self.hits.len() {
            return;
        }
        let (at, len) = self.hits[self.hit as usize];
        self.undo_stack.push(self.edit.text.clone());
        self.redo_stack.clear();
        self.edit.text.replace_range(at..(at + len), by);
        let end = at + by.len();
        self.edit.focus = end;
        self.edit.anchor = end;
        self.last_snapshot = self.edit.text.clone();
        self.dirty = true;
        self.save_draft(file);
        let q = self.query.clone();
        self.find(&q);
        if !self.hits.is_empty() {
            let next = self.hits.iter().position(|&(s, _)| s >= end).unwrap_or(0);
            self.go_hit(next as i32);
        }
    }

    pub fn swap_all(&mut self, by: &str, file: &str) -> usize {
        if self.locked || self.hits.is_empty() {
            return 0;
        }
        let n = self.hits.len();
        self.undo_stack.push(self.edit.text.clone());
        self.redo_stack.clear();
        let mut out = String::with_capacity(self.edit.text.len());
        let mut pos = 0usize;
        for &(at, len) in &self.hits {
            if at >= pos && at + len <= self.edit.text.len() {
                out.push_str(&self.edit.text[pos..at]);
                out.push_str(by);
                pos = at + len;
            }
        }
        out.push_str(&self.edit.text[pos..]);
        self.edit.text = out.clone();
        self.last_snapshot = out;
        self.edit.focus = self.edit.focus.min(self.edit.text.len());
        self.edit.anchor = self.edit.focus;
        self.dirty = true;
        self.save_draft(file);
        let q = self.query.clone();
        self.find(&q);
        self.recompute_stats();
        n
    }

    pub fn handle_enter(&mut self, prose: bool, file: &str) -> bool {
        if self.locked {
            return false;
        }
        let a = clamp_char_boundary(&self.edit.text, self.edit.anchor.min(self.edit.focus));
        let b = clamp_char_boundary(&self.edit.text, self.edit.anchor.max(self.edit.focus));
        let line_start = self.edit.text[..a].rfind('\n').map_or(0, |i| i + 1);
        let line = &self.edit.text[line_start..a];
        self.undo_stack.push(self.edit.text.clone());
        self.redo_stack.clear();
        match blood::docs_smart_newline(line, prose) {
            None => {
                // Empty bullet: clear line
                self.edit.text.replace_range(line_start..b, "");
                self.edit.focus = line_start;
                self.edit.anchor = line_start;
            }
            Some(prefix) => {
                let ins = format!("\n{prefix}");
                self.edit.text.replace_range(a..b, &ins);
                let next = a + ins.len();
                self.edit.focus = next;
                self.edit.anchor = next;
            }
        }
        self.last_snapshot = self.edit.text.clone();
        self.dirty = true;
        self.save_draft(file);
        self.recompute_stats();
        true
    }

    pub fn handle_tab(&mut self, back: bool, prose: bool, file: &str) -> bool {
        if self.locked {
            return false;
        }
        let a = clamp_char_boundary(&self.edit.text, self.edit.anchor.min(self.edit.focus));
        let b = clamp_char_boundary(&self.edit.text, self.edit.anchor.max(self.edit.focus));
        let unit = if prose { "\t" } else { "    " };
        self.undo_stack.push(self.edit.text.clone());
        self.redo_stack.clear();
        if a == b && !back {
            self.edit.text.insert_str(a, unit);
            let next = a + unit.len();
            self.edit.focus = next;
            self.edit.anchor = next;
        } else {
            let from = self.edit.text[..a].rfind('\n').map_or(0, |i| i + 1);
            let block = &self.edit.text[from..b];
            let replaced = block
                .split('\n')
                .map(|line| {
                    if back {
                        if let Some(rest) = line.strip_prefix('\t') {
                            rest.to_string()
                        } else {
                            let drop_sp = line.bytes().take(4).take_while(|&c| c == b' ').count();
                            line[drop_sp..].to_string()
                        }
                    } else {
                        format!("{unit}{line}")
                    }
                })
                .collect::<Vec<_>>()
                .join("\n");
            let new_end = from + replaced.len();
            self.edit.text.replace_range(from..b, &replaced);
            self.edit.anchor = from;
            self.edit.focus = new_end;
        }
        self.last_snapshot = self.edit.text.clone();
        self.dirty = true;
        self.save_draft(file);
        self.recompute_stats();
        true
    }
}

pub fn clamp_char_boundary(s: &str, idx: usize) -> usize {
    let mut i = idx.min(s.len());
    while i > 0 && !s.is_char_boundary(i) {
        i -= 1;
    }
    i
}

impl App {
    pub fn is_markdown(&self) -> bool {
        matches!(file_ext(&self.doc_file).as_str(), "md" | "markdown")
    }

    pub fn is_prose(&self) -> bool {
        self.fresh || matches!(file_ext(&self.doc_file).as_str(), "" | "txt" | "md" | "markdown")
    }

    pub fn writer_handle_key(&mut self, ev: &KeyEvent) -> bool {
        if self.writer.preview || self.writer.locked {
            return false;
        }
        let f = self.doc_file.clone();
        let prose = self.is_prose();
        match ev.key {
            Key::Tab if !ev.mods.ctrl && !ev.mods.alt => self.writer.handle_tab(ev.mods.shift, prose, &f),
            Key::Enter if !ev.mods.ctrl && !ev.mods.alt => self.writer.handle_enter(prose, &f),
            _ => false,
        }
    }

    pub fn writer_swap_all(&mut self) {
        let by = self.writer.replace_edit.text.clone();
        let f = self.doc_file.clone();
        let n = self.writer.swap_all(&by, &f);
        if n > 0 {
            self.notice(plural(n, "change made", "changes made"), false);
        }
    }
}

pub fn render_writer(s: &App, w: f32, h: f32, headroom: f32, footroom: f32) -> El {
    let t = &s.theme;
    let letter = s.prefs.letter.clamp(9, 40) as f32;
    let prose = s.is_prose();
    let rim = if w < 620.0 { 10.0 } else { RIM };

    if s.writer.preview {
        return render_markdown_preview(s, w, h, headroom, footroom, letter, rim);
    }

    let max_text_w = if prose { (letter * 48.0).max(480.0) } else { (w - 2.0 * rim - 88.0).max(260.0) };
    let text_w = max_text_w.min((w - 2.0 * rim - 48.0).max(180.0));
    let card_w = (text_w + 72.0).min((w - 2.0 * rim).max(200.0));
    let card_x = ((w - card_w) * 0.5).max(rim);
    let min_card_h = (h - headroom - footroom - 12.0).max(220.0);

    let style = if prose {
        font(letter, 460.0)
    } else {
        TextStyle {
            family: Family::intern("monospace"),
            ..font(letter, 400.0)
        }
    };

    let editor = text_input(&s.writer.edit, style)
        .key("writer-edit")
        .label(say("Text"))
        .w(text_w)
        .min_h((min_card_h - 60.0).max(160.0))
        .color(t.text)
        .placeholder(say("Start typing"), t.muted)
        .caret(t.accent, t.accent.alpha(0.28))
        .on_edit(edit_access(|s: &mut App| {
            let f = s.doc_file.clone();
            s.writer.on_edited(&f);
            &mut s.writer.edit
        }));

    let paper_card = el()
        .key("writer-paper")
        .w(card_w)
        .min_h(min_card_h)
        .px((card_w - text_w) * 0.5)
        .py(28.0)
        .radius(26.0)
        .fill(t.panel.alpha(if t.dark { 0.82 } else { 0.86 }))
        .border(1.0, t.ink(0.08))
        .on_press(|_: &mut App, tx: &mut Tx| tx.focus("writer-edit", false))
        .child(editor);

    col()
        .key("writer-scroll")
        .absolute(0.0, 0.0)
        .size(w, h)
        .scroll(ScrollSpec::default())
        .on_wheel(|s: &mut App, ev, _| {
            if ev.mods.ctrl {
                s.zoom_step_action(if ev.dy > 0.0 { 1 } else { -1 });
                return true;
            }
            false
        })
        .child(
            col()
                .w(w)
                .shrink_by(0.0)
                .pt(headroom + 4.0)
                .pb(footroom + 40.0)
                .pl(card_x)
                .child(paper_card),
        )
}

/// Renders Markdown cleanly into native Rune typography blocks.
/// External images (`![...](http...)` / `<img ...>`) are never fetched, preventing leaks.
fn render_markdown_preview(
    s: &App,
    w: f32,
    h: f32,
    headroom: f32,
    footroom: f32,
    letter: f32,
    rim: f32,
) -> El {
    let t = &s.theme;
    let text_w = (letter * 50.0).max(480.0).min((w - 2.0 * rim - 48.0).max(180.0));
    let card_w = (text_w + 72.0).min((w - 2.0 * rim).max(200.0));
    let card_x = ((w - card_w) * 0.5).max(rim);
    let min_card_h = (h - headroom - footroom - 12.0).max(220.0);

    let mut body = col().w(text_w).gap(8.0);
    let mut in_code = false;
    let mut code_lines: Vec<String> = Vec::new();

    for raw in s.writer.edit.text.lines() {
        let trimmed = raw.trim();
        if trimmed.starts_with("```") {
            if in_code {
                body = body.child(
                    el().w(text_w)
                        .padding(12.0)
                        .radius(12.0)
                        .fill(t.ink(0.06))
                        .child(
                            text(code_lines.join("\n"))
                                .font(TextStyle { family: Family::intern("monospace"), ..font(letter - 1.0, 440.0) })
                                .color(t.text)
                                .w(text_w - 24.0)
                                .wrap(),
                        ),
                );
                code_lines.clear();
                in_code = false;
            } else {
                in_code = true;
            }
            continue;
        }
        if in_code {
            code_lines.push(raw.to_string());
            continue;
        }
        if trimmed.is_empty() {
            body = body.child(el().h(6.0));
            continue;
        }
        // Strip inline HTML <img> tags and external markdown images to prevent leaking requests
        if trimmed.starts_with("<img") || trimmed.starts_with("![") {
            let cleaned = strip_external_img(trimmed);
            if !cleaned.is_empty() {
                body = body.child(text(cleaned).font(font(letter, 460.0)).color(t.muted).w(text_w).wrap());
            }
            continue;
        }
        if let Some(h1) = trimmed.strip_prefix("# ") {
            body = body.child(text(clean_md_inline(h1)).font(title_font(s, letter + 10.0)).color(t.text).w(text_w).wrap());
        } else if let Some(h2) = trimmed.strip_prefix("## ") {
            body = body.child(text(clean_md_inline(h2)).font(title_font(s, letter + 6.0)).color(t.text).w(text_w).wrap());
        } else if let Some(h3) = trimmed.strip_prefix("### ") {
            body = body.child(text(clean_md_inline(h3)).font(title_font(s, letter + 3.0)).color(t.text).w(text_w).wrap());
        } else if let Some(q) = trimmed.strip_prefix("> ") {
            body = body.child(
                row()
                    .w(text_w)
                    .gap(12.0)
                    .padding(10.0)
                    .radius(12.0)
                    .fill(t.ink(0.05))
                    .child(text(clean_md_inline(q)).font(font(letter, 480.0)).color(t.muted).w(text_w - 24.0).wrap()),
            );
        } else if let Some((lbl, url)) = parse_md_link_line(trimmed) {
            let url_open = url.clone();
            body = body.child(
                el().cursor(Cursor::Pointer)
                    .on_press(move |s: &mut App, tx: &mut Tx| s.follow_url(&url_open, tx))
                    .child(text(lbl).font(font(letter, 560.0)).color(t.accent_text).w(text_w).wrap()),
            );
        } else if let Some(item) = trimmed.strip_prefix("- ").or_else(|| trimmed.strip_prefix("* ")) {
            body = body.child(
                row()
                    .w(text_w)
                    .gap(8.0)
                    .child(text("•").font(font(letter, 700.0)).color(t.accent_text))
                    .child(text(clean_md_inline(item)).font(font(letter, 460.0)).color(t.text).w(text_w - 20.0).wrap()),
            );
        } else {
            body = body.child(text(clean_md_inline(trimmed)).font(font(letter, 460.0)).color(t.text).w(text_w).wrap());
        }
    }

    let card = el()
        .key("md-paper")
        .w(card_w)
        .min_h(min_card_h)
        .px((card_w - text_w) * 0.5)
        .py(28.0)
        .radius(26.0)
        .fill(t.panel.alpha(if t.dark { 0.82 } else { 0.86 }))
        .border(1.0, t.ink(0.08))
        .child(body);

    col()
        .key("md-scroll")
        .absolute(0.0, 0.0)
        .size(w, h)
        .scroll(ScrollSpec::default())
        .child(
            col()
                .w(w)
                .shrink_by(0.0)
                .pt(headroom + 4.0)
                .pb(footroom + 40.0)
                .pl(card_x)
                .child(card),
        )
}

fn clean_md_inline(s: &str) -> String {
    let mut out = s.replace("**", "").replace("__", "").replace('`', "");
    // Strip single * around words cleanly without dropping lone asterisks
    if out.matches('*').count() >= 2 {
        out = out.replace('*', "");
    }
    out
}

fn strip_external_img(s: &str) -> String {
    if let Some(rest) = s.strip_prefix("![")
        && let Some((alt, tail)) = rest.split_once("](")
        && let Some((url, _)) = tail.split_once(')')
    {
        if url.contains("://") {
            return format!("[{alt}]({url})");
        }
        return alt.to_string();
    }
    String::new()
}

fn parse_md_link_line(s: &str) -> Option<(String, String)> {
    let rest = s.strip_prefix('[')?;
    let (lbl, tail) = rest.split_once("](")?;
    let url = tail.strip_suffix(')')?;
    if url.starts_with("http://") || url.starts_with("https://") || url.starts_with("mailto:") {
        Some((lbl.to_string(), url.to_string()))
    } else {
        None
    }
}

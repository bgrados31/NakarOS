//! Rendering and interaction for one terminal pane: monospace text runs, gap-free block/box/powerline
//! glyphs, selection & search highlights, cursor, scrollbar, Ctrl+click links, wheel, and file drops.
use crate::{paper::Paper, pty::Pty, *};
use nakar_kit::blood::{ATTR_BOLD, ATTR_DIM, ATTR_HIDDEN, ATTR_ITALIC, ATTR_OVERLINE, ATTR_REVERSE, ATTR_STRIKE, Term, TermSnap};
use nakar_kit::parts::*;
use rune::{
    Color, Cursor, El, LineCap, Phase, PointerEvent, Shape, Tx, WheelEvent, el, row, text,
    tok::{Family, TextStyle},
};
use std::time::Instant;

pub const PAD_X: f32 = 16.0;
pub const PAD_Y: f32 = 12.0;

pub struct Pane {
    pub key: usize,
    pub tab: usize,
    pub term: Term,
    pub pty: Option<Pty>,
    pub snap: TermSnap,
    pub folder: String,
    pub home: String,
    pub running: bool,
    pub command: String,
    pub last: String,
    pub code: i32,
    pub started_at: Option<Instant>,
    pub news: &'static str, // "", "good", "bad"
    /// Temporary cursor shape override set by OSC 50 while running (0=block, 1=underline, 2=line).
    pub cursor_override: Option<u8>,
    pub hover_link: Option<(bool, String, Vec<(u32, u32, u32)>)>,
    pub drag_origin: Option<(i64, u64, u8)>, // (vis_row, col, sel_kind)
    pub drag_moved: bool,
    pub wheel_acc: f32,
    pub drop_over: bool,
    pub cols: u32,
    pub rows: u32,
    pub px_w: f32,
    pub px_h: f32,
    pub scroll_grab: f32,
}

impl Pane {
    pub fn place(&self) -> String {
        if self.folder == self.home {
            "~".into() // untranslated
        } else if let Some(rest) = self.folder.strip_prefix(&format!("{}/", self.home)) {
            format!("~/{rest}") // untranslated
        } else if self.folder.is_empty() {
            "~".into() // untranslated
        } else {
            self.folder.clone()
        }
    }

    pub fn label(&self) -> String {
        if self.running && !self.command.is_empty() {
            self.command.split_whitespace().take(2).collect::<Vec<_>>().join(" ")
        } else {
            let p = self.place();
            if p == "~" {
                "~".into() // untranslated
            } else {
                p.rsplit('/').find(|s| !s.is_empty()).unwrap_or("/").to_owned() // untranslated
            }
        }
    }

    pub fn marked(&self) -> bool {
        self.snap.selection.is_some()
    }

    pub fn refresh(&mut self) {
        self.snap = self.term.snapshot();
    }

    pub fn send_bytes(&self, bytes: &[u8]) {
        if let Some(pty) = &self.pty {
            pty.write(bytes);
        }
    }

    pub fn ensure_size(&mut self, rows: u32, cols: u32, pw: f32, ph: f32) {
        let rows = rows.clamp(2, 300);
        let cols = cols.clamp(4, 500);
        let changed = rows != self.rows || cols != self.cols;
        self.px_w = pw;
        self.px_h = ph;
        if changed {
            self.rows = rows;
            self.cols = cols;
            self.term.resize(rows as u64, cols as u64, pw.round() as u32, ph.round() as u32);
            if let Some(pty) = &self.pty {
                pty.resize(rows as u16, cols as u16, pw.round() as u16, ph.round() as u16);
            }
            self.refresh();
        }
    }

    pub fn resolve_link(&self, vis_row: u64, col: u64) -> Option<(bool, String, Vec<(u32, u32, u32)>)> {
        let hit = self.term.link_at(vis_row, col)?;
        if hit.is_url {
            return Some((true, hit.text, hit.spans));
        }
        // Strip trailing :line:col suffixes and check existence on disk
        let mut s = hit.text.as_str();
        while let Some((head, tail)) = s.rsplit_once(':') {
            if !tail.is_empty() && tail.bytes().all(|b| b.is_ascii_digit()) {
                s = head;
            } else {
                break;
            }
        }
        let expanded = if let Some(rest) = s.strip_prefix("~/") {
            format!("{}/{rest}", self.home)
        } else if s == "~" {
            self.home.clone()
        } else if s.starts_with('/') {
            s.to_owned()
        } else {
            format!("{}/{s}", self.folder.trim_end_matches('/'))
        };
        let path = std::path::Path::new(&expanded);
        if !path.exists() {
            return None;
        }
        let clean = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        Some((false, clean.to_string_lossy().into_owned(), hit.spans))
    }
}

pub fn mono_style(size: f32, weight: f32, line_h: f32, italic: bool) -> TextStyle {
    TextStyle {
        size,
        weight,
        family: Family::Mono,
        line_height: line_h,
        // Disable ligatures so every character stays strictly inside its fixed column
        features: "'calt' 0, 'liga' 0", // untranslated
        italic,
        ..TextStyle::new(size, weight)
    }
}

/// Loads JetBrains Mono and Symbols Nerd Font Mono from FONTS or standard system directories.
pub fn load_mono_fonts() -> Vec<&'static [u8]> {
    let mut dirs = Vec::new();
    if let Ok(d) = std::env::var("FONTS") { dirs.push(std::path::PathBuf::from(d)); }
    dirs.push(nakar_kit::theme::data().join("fonts"));
    // untranslated: from here
    dirs.push(std::path::PathBuf::from("/run/current-system/sw/share/fonts/truetype"));
    dirs.push(std::path::PathBuf::from("/run/current-system/sw/share/fonts"));
    dirs.push(std::path::PathBuf::from("/usr/share/fonts/truetype"));
    let names = [
        "JetBrainsMono-Regular.ttf",
        "JetBrainsMono-Bold.ttf",
        "JetBrainsMono-Italic.ttf",
        "JetBrainsMono-BoldItalic.ttf",
        "SymbolsNerdFontMono-Regular.ttf",
    ];
    // untranslated: to here
    let mut loaded = Vec::new();
    for name in names {
        for dir in &dirs {
            let p = dir.join(name);
            if let Ok(bytes) = std::fs::read(&p) {
                loaded.push(&*Box::leak(bytes.into_boxed_slice()));
                break;
            }
        }
    }
    loaded
}

fn c_rgb(c: [u8; 3]) -> Color {
    Color { r: c[0] as f32 / 255.0, g: c[1] as f32 / 255.0, b: c[2] as f32 / 255.0, a: 1.0 }
}

fn is_geometric(ch: char) -> bool {
    let cp = ch as u32;
    (0x2500..=0x259F).contains(&cp) || cp == 0x276F || cp == 0xE0B4 || cp == 0xE0B6
}

/// Gap-free geometric rendering for block elements, box drawing, prompt chevron, and pill endcaps.
fn draw_geometric(x: f32, y: f32, w: f32, h: f32, ch: char, ink: Color) -> Option<El> {
    let cp = ch as u32;
    let rect = |rx: f32, ry: f32, rw: f32, rh: f32, a: f32| {
        el().absolute(x + rx, y + ry).size(rw.max(0.5), rh.max(0.5)).fill(ink.alpha(ink.a * a))
    };
    let cx = (w * 0.5).round();
    let cy = (h * 0.5).round();
    match cp {
        // Upper half block
        0x2580 => Some(rect(0.0, 0.0, w, cy, 1.0)),
        // Lower 1/8..7/8 and full block
        0x2581..=0x2588 => {
            let frac = if cp == 0x2584 { h - cy } else { (h * (cp - 0x2580) as f32 / 8.0).round() };
            Some(rect(0.0, h - frac, w, frac, 1.0))
        }
        // Left 7/8..1/8 blocks
        0x2589..=0x258F => {
            let frac = if cp == 0x258C { cx } else { (w * (0x2590 - cp) as f32 / 8.0).round() };
            Some(rect(0.0, 0.0, frac, h, 1.0))
        }
        // Right half block
        0x2590 => Some(rect(cx, 0.0, w - cx, h, 1.0)),
        // Shades ░ ▒ ▓
        0x2591..=0x2593 => Some(rect(0.0, 0.0, w, h, (cp - 0x2590) as f32 * 0.25)),
        // Upper 1/8, right 1/8
        0x2594 => Some(rect(0.0, 0.0, w, (h / 8.0).round().max(1.0), 1.0)),
        0x2595 => {
            let rw = (w / 8.0).round().max(1.0);
            Some(rect(w - rw, 0.0, rw, h, 1.0))
        }
        // Quadrant blocks ▖..▟ (bits: 1=TL, 2=TR, 4=BL, 8=BR)
        0x2596..=0x259F => {
            const PARTS: [u8; 10] = [4, 8, 1, 13, 9, 7, 11, 2, 6, 14];
            let q = PARTS[(cp - 0x2596) as usize];
            let mut g = el().absolute(x, y).size(w, h);
            if q & 1 != 0 { g = g.child(el().absolute(0.0, 0.0).size(cx, cy).fill(ink)); }
            if q & 2 != 0 { g = g.child(el().absolute(cx, 0.0).size(w - cx, cy).fill(ink)); }
            if q & 4 != 0 { g = g.child(el().absolute(0.0, cy).size(cx, h - cy).fill(ink)); }
            if q & 8 != 0 { g = g.child(el().absolute(cx, cy).size(w - cx, h - cy).fill(ink)); }
            Some(g)
        }
        // Prompt chevron ❯
        0x276F => {
            let m = h * 0.54;
            let t = h * 0.20;
            let stroke = (h / 10.0).max(1.5);
            let d = format!("M{:.2} {:.2} L{:.2} {:.2} L{:.2} {:.2}", w * 0.22, m - t, w * 0.22 + t, m, w * 0.22, m + t);
            Some(el().absolute(x, y).size(w, h).shape(Shape::new().stroke_svg(&d, stroke, LineCap::Round, ink).view_box(w, h)))
        }
        // Powerline right pill cap 
        0xE0B4 => {
            let d = format!("M0 0 A{w:.2} {:.2} 0 0 1 0 {h:.2} Z", h * 0.5);
            Some(el().absolute(x, y).size(w, h).shape(Shape::new().fill_svg(&d, ink).view_box(w, h)))
        }
        // Powerline left pill cap 
        0xE0B6 => {
            let d = format!("M{w:.2} 0 A{w:.2} {:.2} 0 0 0 {w:.2} {h:.2} Z", h * 0.5);
            Some(el().absolute(x, y).size(w, h).shape(Shape::new().fill_svg(&d, ink).view_box(w, h)))
        }
        // Common box drawing lines (light, heavy, double, rounded)
        0x2500..=0x257F => {
            let (l, r, u, d, thick) = box_bits(cp);
            if !(l || r || u || d) { return None; }
            let sw = if thick { 2.0 } else { 1.0 };
            let mut g = el().absolute(x, y).size(w, h);
            if l { g = g.child(el().absolute(0.0, cy - sw * 0.5).size(cx + sw * 0.5, sw).fill(ink)); }
            if r { g = g.child(el().absolute(cx - sw * 0.5, cy - sw * 0.5).size(w - cx + sw * 0.5, sw).fill(ink)); }
            if u { g = g.child(el().absolute(cx - sw * 0.5, 0.0).size(sw, cy + sw * 0.5).fill(ink)); }
            if d { g = g.child(el().absolute(cx - sw * 0.5, cy - sw * 0.5).size(sw, h - cy + sw * 0.5).fill(ink)); }
            Some(g)
        }
        _ => None,
    }
}

fn box_bits(cp: u32) -> (bool, bool, bool, bool, bool) {
    match cp {
        0x2500 | 0x2504 | 0x2508 | 0x254C | 0x2550 => (true, true, false, false, false),
        0x2501 | 0x2505 | 0x2509 | 0x254D => (true, true, false, false, true),
        0x2502 | 0x2506 | 0x250A | 0x254E | 0x2551 => (false, false, true, true, false),
        0x2503 | 0x2507 | 0x250B | 0x254F => (false, false, true, true, true),
        0x250C | 0x2554 | 0x256D => (false, true, false, true, false),
        0x250F => (false, true, false, true, true),
        0x2510 | 0x2557 | 0x256E => (true, false, false, true, false),
        0x2513 => (true, false, false, true, true),
        0x2514 | 0x255A | 0x2570 => (false, true, true, false, false),
        0x2517 => (false, true, true, false, true),
        0x2518 | 0x255D | 0x256F => (true, false, true, false, false),
        0x251B => (true, false, true, false, true),
        0x251C | 0x2560 => (false, true, true, true, false),
        0x2523 => (false, true, true, true, true),
        0x2524 | 0x2563 => (true, false, true, true, false),
        0x252B => (true, false, true, true, true),
        0x252C | 0x2566 => (true, true, false, true, false),
        0x2533 => (true, true, false, true, true),
        0x2534 | 0x2569 => (true, true, true, false, false),
        0x253B => (true, true, true, false, true),
        0x253C | 0x256C => (true, true, true, true, false),
        0x254B => (true, true, true, true, true),
        0x2574 => (true, false, false, false, false),
        0x2575 => (false, false, true, false, false),
        0x2576 => (false, true, false, false, false),
        0x2577 => (false, false, false, true, false),
        _ => (false, false, false, false, false),
    }
}

fn cell_at(p: &Pane, cw: f32, ch: f32, x: f32, y: f32) -> (i64, u64) {
    let col = ((x - PAD_X) / cw.max(1.0)).floor().max(0.0) as u64;
    let row = ((y - PAD_Y) / ch.max(1.0)).floor().max(0.0) as i64;
    (row.min(p.rows.saturating_sub(1) as i64), col.min(p.cols.saturating_sub(1) as u64))
}

pub fn view(s: &App, p: &Pane, paper: &Paper, front: bool, win_focused: bool, many_panes: bool, rect: [f32; 4]) -> El {
    let t = &s.theme;
    let [px, py, pw, ph] = rect;
    let (cw, ch, fsize) = (s.cell_w, s.cell_h, s.prefs.size as f32);
    let key = p.key;
    let snap = &p.snap;

    // 1. Background spans (SGR non-default backgrounds)
    let mut layer = el().key(format!("pane-grid-{key}")).absolute(PAD_X, PAD_Y).size((pw - 2.0 * PAD_X).max(0.0), (ph - 2.0 * PAD_Y).max(0.0));
    for (r_idx, row_data) in snap.lines.iter().enumerate() {
        let ry = r_idx as f32 * ch;
        for sp in &row_data.bg {
            if let Some(rgb) = sp.rgb {
                layer = layer.child(el().absolute(sp.c0 as f32 * cw, ry).size(((sp.c1 - sp.c0) as f32 * cw).max(1.0), ch).fill(c_rgb(rgb)));
            }
        }
    }

    // 2. Selection highlights
    if let Some(sel) = snap.selection {
        let sel_bg = t.accent.alpha(if paper.dark { 0.36 } else { 0.24 });
        let top = snap.top_abs;
        let vis_end = top + snap.rows;
        let lo_r = sel.r0.max(top);
        let hi_r = sel.r1.min(vis_end.saturating_sub(1));
        if sel.r0 < vis_end && sel.r1 >= top {
            for abs_r in lo_r..=hi_r {
                let vr = abs_r - top;
                let c0 = if abs_r == sel.r0 { sel.c0 } else { 0 };
                let c1 = if abs_r == sel.r1 { sel.c1 + 1 } else { snap.cols };
                if c1 > c0 {
                    layer = layer.child(el().absolute(c0 as f32 * cw, vr as f32 * ch).size((c1 - c0) as f32 * cw, ch).fill(sel_bg));
                }
            }
        }
    }

    // 3. Search match highlights
    for m in &snap.matches {
        if m.c1 > m.c0 {
            let bg = if m.active { t.accent.alpha(0.55) } else { t.teal.alpha(0.28) };
            layer = layer.child(el().absolute(m.c0 as f32 * cw, m.row as f32 * ch).size((m.c1 - m.c0) as f32 * cw, ch).radius(3.0).fill(bg));
        }
    }

    // 4. Text runs and geometric glyphs
    for (r_idx, row_data) in snap.lines.iter().enumerate() {
        let ry = r_idx as f32 * ch;
        for run in &row_data.runs {
            if run.text.is_empty() || run.attrs & ATTR_HIDDEN != 0 { continue; }
            let mut fg = run.fg.map_or(paper.text, c_rgb);
            let mut bg = run.bg.map(c_rgb);
            if run.attrs & ATTR_REVERSE != 0 {
                let orig_fg = fg;
                fg = bg.unwrap_or(paper.background);
                bg = Some(orig_fg);
                layer = layer.child(el().absolute(run.c0 as f32 * cw, ry).size(((run.c1 - run.c0) as f32 * cw).max(1.0), ch).fill(orig_fg));
            }
            if run.attrs & ATTR_DIM != 0 { fg = fg.alpha(0.58); }
            let bold = run.attrs & ATTR_BOLD != 0;
            let italic = run.attrs & ATTR_ITALIC != 0;
            let style = mono_style(fsize, if bold { 700.0 } else { 400.0 }, ch, italic);
            let run_w = (run.c1.saturating_sub(run.c0)) as f32 * cw;
            let rx = run.c0 as f32 * cw;

            // Render geometric block/box/powerline characters gap-free without font seams
            let has_geo = run.text.chars().any(is_geometric);
            if has_geo {
                let mut col_off = run.c0;
                for glyph in run.text.chars() {
                    let gx = col_off as f32 * cw;
                    if let Some(geo) = draw_geometric(gx, ry, cw, ch, glyph, fg) {
                        layer = layer.child(geo);
                    } else if glyph != ' ' {
                        layer = layer.child(text(glyph.to_string()).font(style).color(fg).absolute(gx, ry));
                    }
                    col_off += if glyph > '\u{2E7F}' && !is_geometric(glyph) && !('\u{E000}'..='\u{F8FF}').contains(&glyph) { 2 } else { 1 };
                }
            } else if run.text.bytes().any(|b| b != b' ') {
                let mut te = text(run.text.clone()).font(style).color(fg).absolute(rx, ry);
                if run.attrs & ATTR_STRIKE != 0 { te = te.strike(0, run.text.len(), Some(fg)); }
                if run.attrs & ATTR_OVERLINE != 0 { te = te.overline(0, run.text.len(), Some(fg)); }
                layer = layer.child(te);
            }

            if run.underline > 0 {
                layer = layer.child(el().absolute(rx, ry + ch - 2.0).size(run_w.max(cw), if run.underline == 2 { 2.0 } else { 1.0 }).fill(fg));
            }
        }
    }

    // 5. Hovered Ctrl+link underline
    if let Some((_, _, spans)) = &p.hover_link {
        for &(vr, c0, c1) in spans {
            layer = layer.child(el().absolute(c0 as f32 * cw, (vr + 1) as f32 * ch - 2.0).size((c1.saturating_sub(c0)) as f32 * cw, 1.0).fill(paper.text));
        }
    }

    // 6. Cursor (block/underline/line, hollow when unfocused)
    if snap.cursor_visible && !snap.cursor_scrolled_away && snap.viewport_offset == 0 {
        let shape = if p.running { p.cursor_override } else { None }
            .unwrap_or_else(|| match s.prefs.cursor.as_str() { "block" => 0, "underline" => 1, _ => 2 });
        let cx = snap.cursor_col as f32 * cw;
        let cy = snap.cursor_row as f32 * ch;
        let cur = paper.cursor;
        let cur_el = match shape {
            0 if front && win_focused => el().absolute(cx, cy).size(cw, ch).fill(cur.alpha(0.75)),
            0 => el().absolute(cx, cy).size(cw, ch).border(1.5, cur.alpha(0.7)),
            1 => el().absolute(cx, cy + ch - 2.0).size(cw, 2.0).fill(cur),
            _ => el().absolute(cx, cy).size(2.0, ch).fill(cur),
        };
        layer = layer.child(cur_el);
    }

    // 7. Interactive surface
    let hover_cursor = if p.hover_link.is_some() { Cursor::Pointer } else if snap.mouse_tracking { Cursor::Default } else { Cursor::Text };
    let mut box_el = el().key(format!("pane-{key}")).absolute(px, py).size(pw, ph)
        .opacity(if front || !many_panes { 1.0 } else { 0.62 })
        .cursor(hover_cursor)
        .on_layout(move |s: &mut App, r| {
            let (cw, ch) = (s.cell_w, s.cell_h);
            let cols = ((r[2] - 2.0 * PAD_X).max(40.0) / cw.max(1.0)).floor() as u32;
            let rows = ((r[3] - 2.0 * PAD_Y).max(20.0) / ch.max(1.0)).floor() as u32;
            if let Some(p) = s.panes.iter_mut().find(|p| p.key == key) {
                p.ensure_size(rows, cols, r[2], r[3]);
            }
        })
        .on_pointer_move_local(move |s: &mut App, ev: PointerEvent, tx| {
            let ctrl = tx.mods().ctrl || tx.mods().cmd;
            let (cw, ch) = (s.cell_w, s.cell_h);
            if let Some(p) = s.panes.iter_mut().find(|p| p.key == key) {
                if ctrl {
                    let (r, c) = cell_at(p, cw, ch, ev.x, ev.y);
                    p.hover_link = p.resolve_link(r as u64, c);
                } else if p.hover_link.is_some() {
                    p.hover_link = None;
                }
            }
        })
        .on_hover_change(move |s: &mut App, on, _| {
            if !on && let Some(p) = s.panes.iter_mut().find(|p| p.key == key) { p.hover_link = None; }
        })
        .on_drag(move |s: &mut App, d, tx| {
            let (cw, ch) = (s.cell_w, s.cell_h);
            let mods = d.press_mods;
            let mb = (u8::from(mods.shift)) | (u8::from(mods.alt) << 1) | (u8::from(mods.ctrl) << 2);
            let shift = mods.shift;
            let ctrl = mods.ctrl || mods.cmd;
            s.focus_pane(key);
            match d.phase {
                Phase::Down => {
                    if let Some(p) = s.panes.iter_mut().find(|p| p.key == key) {
                        let (r, c) = cell_at(p, cw, ch, d.x, d.y);
                        p.drag_moved = false;
                        if p.snap.mouse_tracking && !shift {
                            let bytes = p.term.encode_mouse(0, 0, c as u32, r as u32, mb);
                            p.send_bytes(&bytes);
                            return;
                        }
                        if ctrl {
                            p.hover_link = p.resolve_link(r as u64, c);
                            return;
                        }
                        let kind = match d.clicks { 2 => 2u8, 3.. => 3u8, _ => 1u8 };
                        p.drag_origin = Some((r, c, kind));
                        if kind == 1 {
                            p.term.select(0, 0, 0, 0, 0);
                        } else {
                            p.term.select(kind, r, c, r, c);
                        }
                        p.refresh();
                    }
                }
                Phase::Move => {
                    if let Some(p) = s.panes.iter_mut().find(|p| p.key == key) {
                        let (r, c) = cell_at(p, cw, ch, d.x, d.y);
                        if d.dx.abs() > 3.0 || d.dy.abs() > 3.0 { p.drag_moved = true; }
                        if p.snap.mouse_tracking && !shift {
                            let bytes = p.term.encode_mouse(2, 0, c as u32, r as u32, mb);
                            p.send_bytes(&bytes);
                            return;
                        }
                        if let Some((r0, c0, kind)) = p.drag_origin && (p.drag_moved || kind > 1) {
                            p.term.select(kind, r0, c0, r, c);
                            p.refresh();
                        }
                    }
                }
                Phase::Up => {
                    let mut follow = None;
                    if let Some(p) = s.panes.iter_mut().find(|p| p.key == key) {
                        let (r, c) = cell_at(p, cw, ch, d.x, d.y);
                        if p.snap.mouse_tracking && !shift {
                            let bytes = p.term.encode_mouse(1, 0, c as u32, r as u32, mb);
                            p.send_bytes(&bytes);
                        } else if ctrl && !p.drag_moved && let Some((is_url, target, _)) = p.hover_link.take() {
                            follow = Some((is_url, target));
                        }
                        p.drag_origin = None;
                    }
                    let _ = tx;
                    if let Some((is_url, target)) = follow { s.follow_link(is_url, &target); }
                }
            }
        })
        .on_middle_press(move |s: &mut App, tx: &mut Tx| {
            s.focus_pane(key);
            let track = s.panes.iter().find(|p| p.key == key).is_some_and(|p| p.snap.mouse_tracking && !tx.mods().shift);
            if track {
                if let Some(p) = s.panes.iter().find(|p| p.key == key) {
                    let bytes = p.term.encode_mouse(0, 1, 0, 0, 0);
                    p.send_bytes(&bytes);
                }
            } else {
                tx.read_clipboard(move |s: &mut App, content, _| s.paste_into(key, content.text()));
            }
        })
        .on_secondary_press_local(move |s: &mut App, ev: PointerEvent, tx| {
            s.focus_pane(key);
            let (cw, ch) = (s.cell_w, s.cell_h);
            let shift = tx.mods().shift;
            let (track, marked, link) = match s.panes.iter().find(|p| p.key == key) {
                Some(p) => {
                    let (r, c) = cell_at(p, cw, ch, ev.x, ev.y);
                    (p.snap.mouse_tracking && !shift, p.marked(), p.resolve_link(r as u64, c).map(|(u, t, _)| (u, t)))
                }
                None => return,
            };
            if track {
                if let Some(p) = s.panes.iter().find(|p| p.key == key) {
                    let (r, c) = cell_at(p, cw, ch, ev.x, ev.y);
                    let bytes = p.term.encode_mouse(0, 2, c as u32, r as u32, 0);
                    p.send_bytes(&bytes);
                }
                return;
            }
            let items = menus::context_items(marked, link.as_ref());
            let active = menus::first_enabled(&items);
            s.menu = Some(menus::OpenMenu { kind: menus::MenuKind::Context { x: ev.window_x, y: ev.window_y, link }, items, active });
        })
        .on_wheel(move |s: &mut App, ev: WheelEvent, _| {
            if ev.mods.ctrl || ev.mods.cmd {
                if ev.dy != 0.0 { s.zoom(if ev.dy > 0.0 { -1 } else { 1 }); }
                return true;
            }
            let ch = s.cell_h.max(1.0);
            if let Some(p) = s.panes.iter_mut().find(|p| p.key == key) {
                let delta = if let Some(ticks) = ev.ticks { -ticks * 3.0 } else { ev.dy / ch };
                p.wheel_acc += delta;
                let lines = p.wheel_acc.trunc() as i64;
                p.wheel_acc -= lines as f32;
                if lines == 0 { return true; }
                if p.snap.mouse_tracking && !ev.mods.shift {
                    let btn = if lines > 0 { 3 } else { 4 };
                    for _ in 0..((lines.abs() + 2) / 3).max(1) {
                        let bytes = p.term.encode_mouse(0, btn, 0, 0, 0);
                        p.send_bytes(&bytes);
                    }
                } else if p.snap.scrollback_len > 0 && !p.snap.alt_screen {
                    p.term.scroll(0, lines);
                    p.refresh();
                } else if p.running {
                    let arrow = if lines > 0 { 9u8 } else { 10u8 };
                    for _ in 0..lines.abs().min(5) {
                        let bytes = p.term.encode_key(arrow, 0, 0);
                        p.send_bytes(&bytes);
                    }
                }
            }
            true
        })
        .on_drop_hover(move |s: &mut App, over, _| {
            if let Some(p) = s.panes.iter_mut().find(|p| p.key == key) { p.drop_over = over; }
        })
        .on_drop_files(move |s: &mut App, paths, _| {
            s.focus_pane(key);
            let mut out = String::new();
            for path in paths {
                let raw = path.to_string_lossy();
                if raw.bytes().all(|b| b.is_ascii_alphanumeric() || b"@%+=:,./~-_".contains(&b)) {
                    out.push_str(&raw);
                } else {
                    out.push('\'');
                    out.push_str(&raw.replace('\'', "'\\''"));
                    out.push('\'');
                }
                out.push(' ');
            }
            if let Some(p) = s.panes.iter_mut().find(|p| p.key == key) {
                p.drop_over = false;
                p.send_bytes(out.as_bytes());
            }
        })
        .on_drop_text(move |s: &mut App, txt, _| {
            s.focus_pane(key);
            if let Some(p) = s.panes.iter_mut().find(|p| p.key == key) {
                p.drop_over = false;
                p.send_bytes(txt.as_bytes());
            }
        })
        .child(layer);

    if p.drop_over {
        box_el = box_el.child(el().pin(Some(6.0), Some(6.0), Some(6.0), Some(6.0)).radius(14.0).border(2.0, t.accent));
    }

    // 8. Scrollbar track (when scrollback exists)
    if snap.scrollback_len > 0 && !snap.alt_screen {
        let track_h = (ph - 2.0 * PAD_Y).max(40.0);
        let all = (snap.scrollback_len + snap.rows) as f32;
        let thumb_h = (track_h * snap.rows as f32 / all.max(1.0)).max(36.0);
        let top_val = snap.scrollback_len.saturating_sub(snap.viewport_offset) as f32;
        let thumb_y = (track_h - thumb_h) * top_val / snap.scrollback_len.max(1) as f32;
        let sb_len = snap.scrollback_len as i64;
        let scroll_op = if snap.viewport_offset > 0 { 0.38 } else { 0.14 };

        box_el = box_el.child(
            el().key(format!("scroll-{key}")).pin(None, Some(PAD_Y), Some(4.0), Some(PAD_Y)).w(10.0).cursor(Cursor::Pointer)
                .on_drag(move |s: &mut App, d, _| {
                    if let Some(p) = s.panes.iter_mut().find(|p| p.key == key) {
                        if d.phase == Phase::Down {
                            p.scroll_grab = if d.y >= thumb_y && d.y <= thumb_y + thumb_h { d.y - thumb_y } else { thumb_h * 0.5 };
                        }
                        if d.phase != Phase::Up || !d.escaped {
                            let ratio = ((d.y - p.scroll_grab) / (track_h - thumb_h).max(1.0)).clamp(0.0, 1.0);
                            p.term.scroll(5, (ratio * sb_len as f32).round() as i64);
                            p.refresh();
                        }
                    }
                })
                .child(el().absolute(3.0, thumb_y).size(4.0, thumb_h).radius(2.0).fill(paper.text.alpha(scroll_op))),
        );
    }

    // 9. Floating "Go to the end" button when scrolled up more than one page
    if snap.viewport_offset > snap.rows {
        box_el = box_el.child(
            el().key(format!("end-{key}")).pin(None, None, Some(20.0), Some(16.0))
                .child(
                    row().size(36.0, 36.0).radius(18.0).fill(paper.colors[0].alpha(0.92)).center()
                        .child(Button::sign("chev", say("Go to the end")).go(s, format!("to-end-{key}"), move |s, _| {
                            if let Some(p) = s.panes.iter_mut().find(|p| p.key == key) {
                                p.term.scroll(2, 0);
                                p.refresh();
                            }
                        })),
                ),
        );
    }

    box_el
}

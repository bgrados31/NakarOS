//! Capture (`nakar app capture`): screenshot annotation editor in Rune with geometry and hit-testing in Blood.
#![deny(unsafe_code)]

mod canvas;
mod ops;

use canvas::{CanvasInput, Draft, LoadedImage};
use nakar_kit::{
    Kit, blood,
    parts::{Button, blank, font, glass, icon, segments, title_font},
    state::nakar,
    window,
    words::{fill, said, say},
};
use ops::{Crop, DEFAULT_COLOR, Op, PALETTE, RedactMode, STROKES, Tool, hit_test, parse_hex};
use rune::{
    AppSpec, CloseResponse, Cursor, Cx, Drag, El, Key, KeyEvent, Phase, SubtreeCaptureOptions, TextEdit, Tx, el, row, text,
};
use serde_json::{Value, json};
use std::{
    env, fs,
    io::Write,
    ops::{Deref, DerefMut},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{SystemTime, UNIX_EPOCH},
};

struct App {
    kit: Kit<App>,
    file_path: String,
    saved_path: String,
    img: Option<LoadedImage>,
    load_error: String,
    tool: Tool,
    redact_mode: RedactMode,
    active_color: &'static str,
    stroke_width: u32,
    ops: Vec<Op>,
    past: Vec<Vec<Op>>,
    redo_stack: Vec<Vec<Op>>,
    crop: Option<Crop>,
    draft: Option<Draft>,
    drag_start: (f32, f32),
    text_pos: Option<(f32, f32)>,
    inline_edit: TextEdit,
    last_fit_scale: f32,
    busy: bool,
    reading: bool,
}

impl Deref for App {
    type Target = Kit<App>;
    fn deref(&self) -> &Kit<App> { &self.kit }
}
impl DerefMut for App {
    fn deref_mut(&mut self) -> &mut Kit<App> { &mut self.kit }
}

impl App {
    fn new() -> Self {
        Self {
            kit: Kit::default(),
            file_path: String::new(),
            saved_path: String::new(),
            img: None,
            load_error: String::new(),
            tool: Tool::Arrow,
            redact_mode: RedactMode::Solid,
            active_color: DEFAULT_COLOR,
            stroke_width: 4,
            ops: Vec::new(),
            past: Vec::new(),
            redo_stack: Vec::new(),
            crop: None,
            draft: None,
            drag_start: (0.0, 0.0),
            text_pos: None,
            inline_edit: TextEdit::new(""),
            last_fit_scale: 1.0,
            busy: false,
            reading: false,
        }
    }

    fn open_file(&mut self, path: String) {
        self.file_path = path.clone();
        self.saved_path.clear();
        self.ops.clear();
        self.past.clear();
        self.redo_stack.clear();
        self.crop = None;
        self.draft = None;
        self.text_pos = None;
        self.inline_edit.text.clear();
        self.load_error.clear();
        match canvas::load_image(&path) {
            Ok(loaded) => self.img = Some(loaded),
            Err(e) => {
                self.img = None;
                self.load_error = e;
            }
        }
    }

    fn change(&mut self, next: Vec<Op>) {
        self.past.push(std::mem::replace(&mut self.ops, next));
        self.redo_stack.clear();
    }

    fn push_op(&mut self, op: Op) {
        let mut next = self.ops.clone();
        next.push(op);
        self.change(next);
    }

    fn erase_at(&mut self, x: f32, y: f32) {
        let slack = 8.0 / self.last_fit_scale.max(0.01);
        if let Some(i) = hit_test(&self.ops, x, y, slack) {
            let mut next = self.ops.clone();
            next.remove(i);
            self.change(next);
        }
    }

    fn commit_text(&mut self, tx: &mut Tx) {
        let Some((x, y)) = self.text_pos.take() else { return };
        let clean = self.inline_edit.text.trim().to_owned();
        self.inline_edit.text.clear();
        tx.blur();
        if !clean.is_empty() {
            self.push_op(canvas::text_op(x, y, clean, self.active_color, self.stroke_width));
        }
    }

    fn cancel_text(&mut self, tx: &mut Tx) {
        self.text_pos = None;
        self.inline_edit.text.clear();
        tx.blur();
    }

    fn undo(&mut self, tx: &mut Tx) {
        if self.text_pos.is_some() {
            self.cancel_text(tx);
            return;
        }
        if let Some(prev) = self.past.pop() {
            let cur = std::mem::replace(&mut self.ops, prev);
            self.redo_stack.push(cur);
        } else if self.crop.is_some() {
            self.crop = None;
            self.notice(say("Crop cleared"), false);
        }
    }

    fn redo(&mut self) {
        if let Some(next) = self.redo_stack.pop() {
            let cur = std::mem::replace(&mut self.ops, next);
            self.past.push(cur);
        }
    }

    fn another(&mut self, tx: &mut Tx) {
        tx.minimize();
        nakar(&["desktop", "area"]);
    }

    fn read_text(&mut self) {
        if self.file_path.is_empty() || self.reading {
            return;
        }
        self.reading = true;
        let path = self.file_path.clone();
        let Some(handle) = self.handle.clone() else {
            self.reading = false;
            return;
        };
        std::thread::spawn(move || {
            let bin = env::var_os("NAKAR_BIN").unwrap_or_else(|| "nakar".into());
            let out = Command::new(bin).args(["desktop", "capture", "read", &path]).output();
            let parsed = out.ok().and_then(|o| serde_json::from_slice::<Value>(&o.stdout).ok()).unwrap_or_default();
            let ok = parsed["ok"].as_bool().unwrap_or(false);
            let has_text = parsed["text"].as_str().is_some_and(|t| !t.is_empty());
            handle.update(move |s: &mut App, _| {
                s.reading = false;
                let msg = if !ok {
                    say("Couldn't read the text")
                } else if has_text {
                    say("Text copied")
                } else {
                    say("There is no text there")
                };
                s.notice(msg, !ok);
            });
        });
    }

    fn export(&mut self, copy_too: bool, tx: &mut Tx) {
        if self.file_path.is_empty() || self.busy {
            return;
        }
        let Some((iw, ih)) = self.img.as_ref().map(|i| (i.width, i.height)) else { return };
        if self.text_pos.is_some() {
            self.commit_text(tx);
        }
        self.busy = true;
        let target_out = if copy_too {
            if !self.saved_path.is_empty() {
                self.saved_path.clone()
            } else {
                runtime_dir().join(format!("nakar-copy-{}.png", now_ms())).to_string_lossy().into_owned()
            }
        } else if !self.saved_path.is_empty() {
            self.saved_path.clone()
        } else {
            default_output_path(&self.file_path)
        };
        let has_text = self.ops.iter().any(|o| matches!(o, Op::Text { .. }));
        if has_text {
            let overlay = canvas::build_text_overlay(&self.ops, iw, ih, &self.title_font);
            let out_copy = target_out.clone();
            tx.capture_el_with::<App>(overlay, (iw as f32, ih as f32), SubtreeCaptureOptions::new().scale(1.0), move |s, res, _| {
                match res.and_then(|px| {
                    let (pw, ph, data) = px.to_rgba().ok_or_else(|| "no rgba".to_owned())?;
                    let png = rune::encode_png_rgba8(pw, ph, &data).map_err(|e| e.to_string())?;
                    let tmp = runtime_dir().join(format!("nakar-text-{}.png", now_ms()));
                    fs::write(&tmp, png).map_err(|e| e.to_string())?;
                    Ok(tmp.to_string_lossy().into_owned())
                }) {
                    Ok(ov_path) => s.spawn_export(copy_too, out_copy, Some(ov_path)),
                    Err(_) => {
                        s.busy = false;
                        s.notice(say("Couldn't save screenshot"), true);
                    }
                }
            });
        } else {
            self.spawn_export(copy_too, target_out, None);
        }
    }

    fn spawn_export(&mut self, copy_too: bool, target_out: String, overlay_path: Option<String>) {
        let Some(handle) = self.handle.clone() else {
            self.busy = false;
            return;
        };
        let payload = json!({
            "source": self.file_path,
            "output": target_out,
            "crop": self.crop.map(Crop::to_json),
            "ops": self.ops.iter().map(Op::to_json).collect::<Vec<_>>(),
            "text_overlay": overlay_path,
        });
        let body = payload.to_string();
        std::thread::spawn(move || {
            let bin = env::var_os("NAKAR_BIN").unwrap_or_else(|| "nakar".into());
            let mut cmd = Command::new(bin);
            cmd.args(["desktop", "capture", "annotate"]);
            if copy_too {
                cmd.arg("--copy");
            }
            let spawned = cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn();
            let parsed = spawned.ok().and_then(|mut child| {
                if let Some(mut stdin) = child.stdin.take() {
                    let _ = stdin.write_all(body.as_bytes());
                }
                let out = child.wait_with_output().ok()?;
                serde_json::from_slice::<Value>(&out.stdout).ok()
            }).unwrap_or_default();
            if let Some(ref ov) = overlay_path {
                let _ = fs::remove_file(ov);
            }
            let ok = parsed["ok"].as_bool().unwrap_or(false);
            let final_path = parsed["path"].as_str().unwrap_or(&target_out).to_owned();
            let err = parsed["error"].as_str().unwrap_or("").to_owned();
            handle.update(move |s: &mut App, _| {
                s.busy = false;
                if ok {
                    if !copy_too {
                        s.saved_path = final_path.clone();
                    }
                    let msg = if copy_too {
                        say("Copied with annotations")
                    } else {
                        fill("Saved to %1", &[base_name(&final_path)])
                    };
                    s.notice(msg, false);
                } else {
                    let msg = if err.is_empty() { say("Couldn't save screenshot") } else { err };
                    s.notice(msg, true);
                }
            });
        });
    }
}

fn now_ms() -> u128 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis())
}

fn runtime_dir() -> PathBuf {
    env::var_os("XDG_RUNTIME_DIR").map_or_else(|| PathBuf::from("/tmp"), PathBuf::from)
}

fn base_name(path: &str) -> &str {
    Path::new(path).file_name().and_then(|n| n.to_str()).unwrap_or(path)
}

fn default_output_path(file_path: &str) -> String {
    let run = env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/run/".into());
    let run_prefix = format!("{}/", run.trim_end_matches('/'));
    let folder = if file_path.starts_with(&run_prefix) || file_path.starts_with("/run/") {
        let pics = env::var_os("XDG_PICTURES_DIR")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(env::var("HOME").unwrap_or_default()).join("Pictures")); // untranslated
        pics.join("Capturas") // untranslated
    } else {
        Path::new(file_path).parent().unwrap_or_else(|| Path::new(".")).to_path_buf()
    };
    let stamp = chrono::Local::now().format("%Y-%m-%d-%H%M%S");
    folder.join(format!("Captura-{stamp}-anotada.png")).to_string_lossy().into_owned() // untranslated
}

fn action_btn(s: &App, key: &str, sign: &'static str, word: String, tip: String, filled: bool, enabled: bool, act: impl Fn(&mut App, &mut Tx) + 'static) -> El {
    let b = if word.is_empty() {
        Button::sign(sign, tip.clone()).size(36.0)
    } else {
        Button { name: tip.clone(), sign, word, size: 36.0, filled, soft: !filled, on: false, danger: false, faint: false }
    };
    let b = if filled && !b.word.is_empty() { b } else if filled { b.filled() } else { b };
    let el = if enabled {
        b.go(s, key, act).focusable(false)
    } else {
        b.go(s, key, |_, _| {}).focusable(false).opacity(0.38).cursor(Cursor::Default)
    };
    if !tip.is_empty() { el.help(tip) } else { el }
}

fn top_bar(s: &App, w: f32, rim: f32, max: bool) -> El {
    let t = &s.theme;
    let under = 44.0 + 2.0 * rim;
    let has_img = s.img.is_some();
    let can_export = has_img && !s.busy;
    let can_read = has_img && !s.reading;

    let lead = row().h(36.0).gap(8.0).pr(8.0).center_y().min_w(0.0).shrink()
        .child(icon("camera", 21.0, t.accent_text))
        .children((w >= 560.0).then(|| text(say("Screenshot")).key("title").role("heading").font(title_font(s, 18.0)).color(t.text).truncate()));

    let tools = row().gap(4.0).center_y()
        .child(action_btn(s, "btn-new", "shot", if w >= 860.0 { said("New", "screenshot") } else { String::new() }, say("New screenshot (Ctrl+N)"), false, true, |s, tx| s.another(tx)))
        .child(action_btn(s, "btn-ocr", "type", if w >= 980.0 { say("Copy text") } else { String::new() }, say("Copy text (Ctrl+T)"), false, can_read, |s, _| s.read_text()))
        .child(action_btn(s, "btn-copy", "copy", if w >= 760.0 { say("Copy") } else { String::new() }, say("Copy (Ctrl+C)"), false, can_export, |s, tx| s.export(true, tx)))
        .child(action_btn(s, "btn-save", "save", if w >= 660.0 { say("Save") } else { String::new() }, say("Save (Ctrl+S)"), true, can_export, |s, tx| s.export(false, tx)));

    row().key("top").absolute(rim, 0.0).w(w - 2.0 * rim).h(under).gap(8.0).center_y().window_drag()
        .child(lead)
        .child(el().grow(1.0))
        .child(tools)
        .child(window::buttons(s, w < 340.0, max, |_, tx| tx.quit()))
}

fn tool_btn(s: &App, id: Tool, key: &str, sign: &'static str, tip: String) -> El {
    let t = &s.theme;
    let on = s.tool == id;
    let ink = if on { t.accent_text } else { t.text };
    let fill_c = if on { t.soft() } else { t.ink(0.0) };
    let body = match id {
        Tool::Redact => el().size(16.0, 12.0).radius(2.0).fill(ink).a11y_hidden(),
        Tool::Number => row().size(18.0, 18.0).center().radius(9.0).border(1.6, ink).a11y_hidden()
            .child(text("1").font(font(11.0, 700.0)).color(ink)),
        _ => icon(sign, 17.0, ink),
    };
    row().key(key.to_owned()).role("button").label(tip.clone()).help(tip).focusable(false)
        .size(36.0, 36.0).center().radius(18.0).fill(fill_c).hover(t.ink(0.1))
        .cursor(Cursor::Pointer).press_scale(0.95)
        .on_press(move |s: &mut App, tx: &mut Tx| {
            if s.text_pos.is_some() { s.commit_text(tx); }
            s.tool = id;
        })
        .child(body)
}

fn dock_tools_row(s: &App) -> El {
    let t = &s.theme;
    let defs: [(Tool, &str, &str, &str); 10] = [
        (Tool::Arrow, "tool-arrow", "arrowLine", "Arrow (1)"),
        (Tool::Text, "tool-text", "type", "Text (2)"),
        (Tool::Highlight, "tool-highlight", "marker", "Highlight (3)"),
        (Tool::Redact, "tool-redact", "", "Redact (4)"),
        (Tool::Number, "tool-number", "", "Number (5)"),
        (Tool::Rect, "tool-rect", "rect", "Rectangle (6)"),
        (Tool::Ellipse, "tool-ellipse", "ellipse", "Ellipse (9)"),
        (Tool::Line, "tool-line", "pencil", "Freehand (7)"),
        (Tool::Erase, "tool-erase", "erase", "Eraser (0)"),
        (Tool::Crop, "tool-crop", "crop", "Crop (8)"),
    ];
    let can_undo = !s.past.is_empty() || s.crop.is_some() || s.text_pos.is_some();
    let can_redo = !s.redo_stack.is_empty();
    let mut r = row().h(52.0).gap(4.0).center_y().shrink_by(0.0);
    for (tool, key, sign, tip) in defs {
        r = r.child(tool_btn(s, tool, key, sign, say(tip)));
    }
    r = r.child(el().w(1.0).h(24.0).fill(t.ink(0.18)))
        .child(action_btn(s, "btn-undo", "undo", String::new(), say("Undo (Ctrl+Z)"), false, can_undo, |s, tx| s.undo(tx)))
        .child(action_btn(s, "btn-redo", "redo", String::new(), say("Redo (Ctrl+Y)"), false, can_redo, |s, _| s.redo()));
    r
}

fn dock_inks_row(s: &App, tight: bool) -> El {
    let t = &s.theme;
    let sw = if tight { 20.0 } else { 24.0 };
    let dw = if tight { 24.0 } else { 28.0 };
    let mut r = row().h(52.0).gap(6.0).center_y().shrink_by(0.0);
    for hex in PALETTE {
        let on = s.active_color == hex;
        r = r.child(
            el().key(format!("color-{hex}")).role("button").label(hex.to_owned()).focusable(false)
                .size(sw, sw).radius(sw * 0.5).fill(parse_hex(hex, 255))
                .border(if on { 3.0 } else { 1.0 }, if on { t.accent } else { t.ink(0.32) })
                .cursor(Cursor::Pointer)
                .on_press(move |s: &mut App, _: &mut Tx| s.active_color = hex),
        );
    }
    r = r.child(el().w(1.0).h(24.0).fill(t.ink(0.18)));
    for st in STROKES {
        let on = s.stroke_width == st;
        let dot = (st + 4) as f32;
        r = r.child(
            row().key(format!("stroke-{st}")).role("button").label(format!("{st} px")).focusable(false)
                .size(dw, dw).center().radius(dw * 0.5)
                .fill(if on { t.accent.alpha(0.24) } else { t.ink(0.0) })
                .hover(t.ink(0.08))
                .cursor(Cursor::Pointer)
                .on_press(move |s: &mut App, _: &mut Tx| s.stroke_width = st)
                .child(el().size(dot, dot).radius(dot * 0.5).fill(t.text).a11y_hidden()),
        );
    }
    r
}

fn strip_island(s: &App, key: &str, width: f32, content: El) -> El {
    glass(&s.theme, 26.0, 0.92).key(key.to_owned()).size(width, 52.0).px(8.0)
        .child(row().size((width - 16.0).max(0.0), 52.0).center_y().scroll_x().child(content))
}

fn ctx_pill(s: &App, rim: f32, bottom_y: f32) -> Option<El> {
    let show_redact = s.tool == Tool::Redact;
    let crop = s.crop;
    if !show_redact && crop.is_none() {
        return None;
    }
    let t = &s.theme;
    let mut r = row().h(42.0).px(8.0).gap(8.0).center_y();
    if show_redact {
        let opts = vec![
            ("solid".to_owned(), say("Solid block")),
            ("pixelate".to_owned(), say("Pixelate")),
        ];
        r = r.child(segments(s, "redact-mode", s.redact_mode.as_str(), opts, |s, id| {
            s.redact_mode = if id == "pixelate" { RedactMode::Pixelate } else { RedactMode::Solid };
        }));
    }
    if let Some(c) = crop {
        if show_redact {
            r = r.child(el().w(1.0).h(20.0).fill(t.ink(0.18)));
        }
        r = r.child(text(format!("{} × {}", c.w, c.h)).font(font(12.5, 600.0)).color(t.muted).px(6.0))
            .child(Button::word(say("Clear crop")).size(30.0).go(s, "btn-clear-crop", |s, _| s.crop = None).focusable(false));
    }
    Some(
        row().key("ctx-bar").pin(Some(rim), None, Some(rim), Some(bottom_y)).justify_center()
            .child(glass(t, 21.0, 0.94).child(r)),
    )
}

fn view(s: &App, cx: &mut Cx<App>) -> El {
    let (w, h) = cx.window_size();
    cx.keyboard_focus_only();
    let t = &s.theme;
    let rim = if w < 620.0 { 10.0 } else { 16.0 };
    let tight = w < 360.0;
    let under = 44.0 + 2.0 * rim;

    let tools_nat = 10.0 * 36.0 + 1.0 + 2.0 * 36.0 + 12.0 * 4.0 + 16.0; // 497
    let sw = if tight { 20.0 } else { 24.0 };
    let dw = if tight { 24.0 } else { 28.0 };
    let inks_nat = 7.0 * sw + 1.0 + 3.0 * dw + 10.0 * 6.0 + 16.0;
    let avail = (w - 2.0 * rim).max(120.0);
    let fits = tools_nat + inks_nat + rim <= avail;
    let single = fits || h < 420.0;

    let (tools_w, inks_w, dock_h) = if single {
        let max_half = ((avail - rim) * 0.5).max(80.0);
        let tw = if fits { tools_nat } else { tools_nat.min(max_half) };
        let iw = if fits { inks_nat } else { inks_nat.min(max_half) };
        (tw, iw, 52.0)
    } else {
        (tools_nat.min(avail), inks_nat.min(avail), 104.0 + rim)
    };
    let dock_y = (h - dock_h - rim).max(under + 24.0);
    let canvas_w = avail;
    let canvas_h = (dock_y - rim - under).max(48.0);

    let dock = if single {
        let total = tools_w + rim + inks_w;
        let x0 = ((w - total) * 0.5).round().max(rim);
        el().key("dock").pin(Some(0.0), Some(dock_y), Some(0.0), None).h(52.0)
            .child(strip_island(s, "tools-island", tools_w, dock_tools_row(s)).absolute(x0, 0.0))
            .child(strip_island(s, "inks-island", inks_w, dock_inks_row(s, tight)).absolute(x0 + tools_w + rim, 0.0))
    } else {
        let tx = ((w - tools_w) * 0.5).round().max(rim);
        let ix = ((w - inks_w) * 0.5).round().max(rim);
        el().key("dock").pin(Some(0.0), Some(dock_y), Some(0.0), None).h(dock_h)
            .child(strip_island(s, "tools-island", tools_w, dock_tools_row(s)).absolute(tx, 0.0))
            .child(strip_island(s, "inks-island", inks_w, dock_inks_row(s, tight)).absolute(ix, 52.0 + rim))
    };

    let stage_content = if let Some(img) = &s.img {
        let inner_w = (canvas_w - 2.0).max(16.0);
        let inner_h = (canvas_h - 2.0).max(16.0);
        canvas::render_canvas(
            CanvasInput {
                img,
                box_w: inner_w,
                box_h: inner_h,
                tool: s.tool,
                active_color: s.active_color,
                ops: &s.ops,
                draft: s.draft.as_ref(),
                crop: s.crop,
                text_pos: s.text_pos,
                inline_edit: &s.inline_edit,
                title_family: &s.title_font,
            },
            move |s: &mut App, d: &mut Drag, tx: &mut Tx| {
                let Some(img) = &s.img else { return };
                let pad = if inner_h < 200.0 { 8.0 } else { 16.0 };
                let (fit, ..) = blood::cap_fit(inner_w, inner_h, img.width, img.height, pad, 2.5);
                s.last_fit_scale = fit;
                let (iw, ih) = (img.width, img.height);
                match d.phase {
                    Phase::Down => {
                        if s.text_pos.is_some() {
                            s.commit_text(tx);
                        }
                        let (sx, sy, immediate, draft, tpos, do_erase) = canvas::begin_drag(
                            d, iw, ih, fit, s.tool, s.active_color, s.stroke_width, s.redact_mode, &s.ops,
                        );
                        s.drag_start = (sx, sy);
                        if let Some(op) = immediate {
                            s.push_op(op);
                        } else if let Some((px, py)) = tpos {
                            s.inline_edit.text.clear();
                            s.text_pos = Some((px, py));
                            tx.focus("inline-text", true);
                        } else if do_erase {
                            s.erase_at(sx, sy);
                        } else {
                            s.draft = draft;
                        }
                    }
                    Phase::Move => {
                        let start = s.drag_start;
                        if let Some(ref mut dr) = s.draft {
                            canvas::move_drag(dr, start, d, iw, ih, fit);
                        }
                    }
                    Phase::Up => {
                        let Some(dr) = s.draft.take() else { return };
                        if !canvas::commit_phase(d) {
                            return;
                        }
                        match dr {
                            Draft::Crop(c) => {
                                if let Some(clamped) = blood::cap_clamp_crop(c[0], c[1], c[2], c[3], iw, ih) {
                                    s.crop = Some(Crop { x: clamped[0], y: clamped[1], w: clamped[2], h: clamped[3] });
                                    s.tool = Tool::Arrow;
                                    s.notice(fill("Crop ready (%1 × %2)", &[&clamped[2].to_string(), &clamped[3].to_string()]), false);
                                }
                            }
                            Draft::Op(op) => {
                                let valid = match &op {
                                    Op::Rect { w, h, .. } | Op::Ellipse { w, h, .. } => *w >= 4.0 && *h >= 4.0,
                                    Op::Redact { w, h, .. } => *w >= 4 && *h >= 4,
                                    Op::Arrow { x1, y1, x2, y2, .. } => (x2 - x1).hypot(y2 - y1) >= 4.0,
                                    Op::Highlight { points, .. } | Op::Line { points, .. } => points.len() >= 2,
                                    Op::Number { .. } | Op::Text { .. } => true,
                                };
                                if valid {
                                    s.push_op(op);
                                }
                            }
                        }
                    }
                }
            },
            |s: &mut App| &mut s.inline_edit,
            |s: &mut App, tx: &mut Tx| s.commit_text(tx),
            |s: &mut App, tx: &mut Tx| s.cancel_text(tx),
        )
    } else {
        let msg = if s.load_error.is_empty() { say("Annotate screenshot") } else { say("Screenshot not found") };
        let sub = if s.load_error.is_empty() { String::new() } else { s.load_error.clone() };
        let btn = Button::word(say("New screenshot (Ctrl+N)")).filled().go(s, "btn-empty-new", |s, tx| s.another(tx)).focusable(false);
        row().size(canvas_w, canvas_h).center().px(24.0).child(blank(s, "camera", msg, sub, Some(btn)))
    };

    let stage = el().key("stage-card").absolute(rim, under).size(canvas_w, canvas_h)
        .radius(20.0).fill(t.glass()).border(1.0, t.ink(0.08)).clip_rounded(20.0)
        .child(stage_content);

    let ctx = ctx_pill(s, rim, dock_h + rim + 8.0);
    let toast_bottom = dock_h + rim + if ctx.is_some() { 58.0 } else { 12.0 };
    let toast = s.toast.as_ref().map(|(what, bad)| {
        row().key("toast-place").pin(Some(rim), None, Some(rim), Some(toast_bottom)).justify_center()
            .child(glass(t, 22.0, 0.94).key("toast").role("status").label(what.clone())
                .child(row().h(42.0).px(18.0).center_y().child(text(what.clone()).font(font(13.0, 600.0)).color(if *bad { t.danger } else { t.text }))))
    });

    window::edges(
        window::ground(s)
            .child(top_bar(s, w, rim, cx.is_maximized()))
            .child(stage)
            .child(dock)
            .children(ctx)
            .children(toast),
    )
}

fn keys(s: &mut App, e: &KeyEvent, tx: &mut Tx) -> bool {
    if s.text_pos.is_some() {
        return false;
    }
    match &e.key {
        Key::Command('z') if e.mods.shift => s.redo(),
        Key::Command('z') => s.undo(tx),
        Key::Command('y') => s.redo(),
        Key::Command('s') => s.export(false, tx),
        Key::Command('c') => s.export(true, tx),
        Key::Command('n') => s.another(tx),
        Key::Command('t') => s.read_text(),
        Key::Text(ch) if !e.mods.ctrl && !e.mods.alt => match ch.as_str() {
            "1" => s.tool = Tool::Arrow,
            "2" => s.tool = Tool::Text,
            "3" => s.tool = Tool::Highlight,
            "4" => s.tool = Tool::Redact,
            "5" => s.tool = Tool::Number,
            "6" => s.tool = Tool::Rect,
            "7" => s.tool = Tool::Line,
            "8" => s.tool = Tool::Crop,
            "9" => s.tool = Tool::Ellipse,
            "0" => s.tool = Tool::Erase,
            _ => return false,
        },
        Key::Function(11) => tx.toggle_maximized(),
        Key::Escape => tx.quit(),
        _ => return false,
    }
    true
}

fn initial_file() -> Option<String> {
    if let Some(arg) = env::args().nth(1) && Path::new(&arg).is_file() {
        return Some(arg);
    }
    env::var("NAKAR_FILE").ok().filter(|p| !p.is_empty())
}

pub fn main() {
    let spec = AppSpec::<App> {
        min_size: Some((300.0, 260.0)),
        on_key: Some(keys),
        ..AppSpec::new(say("Annotate screenshot"), (1120.0, 740.0), App::new, view)
    };
    window::run(
        "org.nakar.capture",
        spec,
        |handle| {
            let mut s = App::new();
            s.handle = Some(handle);
            if let Some(path) = initial_file() {
                s.open_file(path);
            }
            s
        },
        |_, _| CloseResponse::Close,
    );
}

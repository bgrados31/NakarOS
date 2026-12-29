//! Interactive annotation canvas: image loading, live vector + redaction rendering, text overlay export, and pointer gestures.
use crate::ops::{Crop, DEFAULT_HIGHLIGHT, DEFAULT_REDACT, DEFAULT_TEXT_BG, Op, RedactMode, Tool, next_number, parse_argb, parse_hex};
use nakar_kit::{blood, parts::font};
use rune::{
    Color, Cursor, Drag, El, ImageLimits, Key, KeyEvent, LineCap, Phase, Pixels, Shape, SurfaceFit, TextEdit, Tx, el, row, text, text_input,
    tok::{Family, TextStyle},
};
use std::f32::consts::TAU;

pub struct LoadedImage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    pub pixels: Pixels,
}

pub fn load_image(path: &str) -> Result<LoadedImage, String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let lim = ImageLimits::new();
    let info = rune::probe_raster(&bytes, lim).map_err(|e| e.to_string())?;
    let [iw, ih] = info.upright_size.unwrap_or(info.encoded_size);
    let (w, h, rgba) = rune::raster_rgba_contain(&bytes, iw.max(1), ih.max(1), lim).map_err(|e| e.to_string())?;
    let pixels = Pixels::from_rgba(w, h, rgba.clone());
    Ok(LoadedImage { width: w, height: h, rgba, pixels })
}

/// Builds a detached 1:1 transparent element containing all text labels so Rune rasterizes them with system fonts.
pub fn build_text_overlay(ops: &[Op], img_w: u32, img_h: u32, family: &str) -> El {
    let mut root = el().size(img_w as f32, img_h as f32).fill(Color::TRANSPARENT);
    let fam = Family::intern(family);
    for op in ops {
        let Op::Text { x, y, text: txt, color, bg, size } = op else { continue };
        let style = TextStyle { family: fam, ..TextStyle::new(size.round().max(10.0), 700.0) };
        root = root.child(
            row()
                .absolute(*x, *y)
                .px(9.0)
                .py(5.0)
                .radius(8.0)
                .fill(parse_argb(bg, 204))
                .child(text(txt.clone()).font(style).color(parse_hex(color, 255))),
        );
    }
    root
}

fn circle_pts(cx: f32, cy: f32, rx: f32, ry: f32, steps: usize) -> Vec<[f32; 2]> {
    (0..steps)
        .map(|i| {
            let a = (i as f32 / steps as f32) * TAU;
            [cx + rx * a.cos(), cy + ry * a.sin()]
        })
        .collect()
}

/// Draws live pixelation preview by averaging real pixels from the loaded RGBA buffer (matching `annotate.rs`).
fn push_pixelate_preview(shape: Shape, rgba: &[u8], iw: u32, ih: u32, rx: i32, ry: i32, rw: u32, rh: u32, block: u32, sx: f32, sy: f32) -> Shape {
    if rw == 0 || rh == 0 || iw == 0 || ih == 0 {
        return shape;
    }
    let x0 = rx.clamp(0, iw as i32) as u32;
    let y0 = ry.clamp(0, ih as i32) as u32;
    let x1 = rx.saturating_add_unsigned(rw).clamp(0, iw as i32) as u32;
    let y1 = ry.saturating_add_unsigned(rh).clamp(0, ih as i32) as u32;
    if x0 >= x1 || y0 >= y1 {
        return shape;
    }
    let step = block.max(16).max((rh / 3).min(64)).clamp(16, 64);
    let mut s = shape;
    let mut by = y0;
    while by < y1 {
        let by1 = (by + step).min(y1);
        let mut bx = x0;
        while bx < x1 {
            let bx1 = (bx + step).min(x1);
            let mut sum = [0u64; 3];
            let mut n = 0u64;
            for py in by..by1 {
                let row_off = (py as usize) * (iw as usize) * 4;
                for px in bx..bx1 {
                    let off = row_off + (px as usize) * 4;
                    if off + 3 < rgba.len() {
                        sum[0] += rgba[off] as u64;
                        sum[1] += rgba[off + 1] as u64;
                        sum[2] += rgba[off + 2] as u64;
                        n += 1;
                    }
                }
            }
            if n > 0 {
                let c = Color::srgb_u8((sum[0] / n) as u8, (sum[1] / n) as u8, (sum[2] / n) as u8);
                s = s.rect([bx as f32 * sx, by as f32 * sy, (bx1 - bx) as f32 * sx, (by1 - by) as f32 * sy], c);
            }
            bx = bx1;
        }
        by = by1;
    }
    let border = Color::WHITE.alpha(0.45);
    let (dx, dy, dw, dh) = (x0 as f32 * sx, y0 as f32 * sy, (x1 - x0) as f32 * sx, (y1 - y0) as f32 * sy);
    s.stroke_with([[dx, dy], [dx + dw, dy], [dx + dw, dy + dh], [dx, dy + dh]], true, 1.0, LineCap::Butt, border)
}

fn push_op(mut shape: Shape, op: &Op, img: &LoadedImage, sx: f32, sy: f32) -> Shape {
    match op {
        Op::Redact { x, y, w, h, mode, block, color } => match mode {
            RedactMode::Solid => shape.rect([*x as f32 * sx, *y as f32 * sy, *w as f32 * sx, *h as f32 * sy], parse_hex(color, 255)),
            RedactMode::Pixelate => push_pixelate_preview(shape, &img.rgba, img.width, img.height, *x, *y, *w, *h, *block, sx, sy),
        },
        Op::Highlight { points, color, width } => {
            if points.len() >= 2 {
                let scaled: Vec<[f32; 2]> = points.iter().map(|p| [p[0] * sx, p[1] * sy]).collect();
                shape = shape.stroke_with(scaled, false, (*width * sx).max(2.0), LineCap::Round, parse_hex(color, 112));
            }
            shape
        }
        Op::Line { points, color, width } => {
            if points.len() >= 2 {
                let scaled: Vec<[f32; 2]> = points.iter().map(|p| [p[0] * sx, p[1] * sy]).collect();
                shape = shape.stroke_with(scaled, false, (*width * sx).max(1.5), LineCap::Round, parse_hex(color, 255));
            }
            shape
        }
        Op::Arrow { x1, y1, x2, y2, color, width } => {
            let (ax1, ay1, ax2, ay2) = (*x1 * sx, *y1 * sy, *x2 * sx, *y2 * sy);
            let lw = (*width * sx).max(2.0);
            if let Some((shaft, tri)) = blood::cap_arrow_geom(ax1, ay1, ax2, ay2, lw) {
                let c = parse_hex(color, 255);
                shape = shape.line([ax1, ay1], shaft, lw, LineCap::Round, c).fill(tri.to_vec(), c);
            }
            shape
        }
        Op::Rect { x, y, w, h, color, width } => {
            let (dx, dy, dw, dh) = (*x * sx, *y * sy, *w * sx, *h * sy);
            let lw = (*width * sx).max(1.5);
            shape.stroke_with([[dx, dy], [dx + dw, dy], [dx + dw, dy + dh], [dx, dy + dh]], true, lw, LineCap::Round, parse_hex(color, 255))
        }
        Op::Ellipse { x, y, w, h, color, width } => {
            let rx = (*w * sx * 0.5).max(0.5);
            let ry = (*h * sy * 0.5).max(0.5);
            let cx = *x * sx + rx;
            let cy = *y * sy + ry;
            let lw = (*width * sx).max(1.5);
            shape.stroke_with(circle_pts(cx, cy, rx, ry, 48), true, lw, LineCap::Round, parse_hex(color, 255))
        }
        Op::Number { x, y, color, size, .. } => {
            let cx = *x * sx;
            let cy = *y * sy;
            let r = (*size * 0.5 * sx).clamp(11.0, 48.0);
            let ring = circle_pts(cx, cy, r, r, 32);
            shape
                .fill(ring.clone(), parse_hex(color, 255))
                .stroke_with(ring, true, 2.0, LineCap::Round, Color::WHITE)
        }
        Op::Text { .. } => shape,
    }
}

fn push_crop_mask(shape: Shape, draw_w: f32, draw_h: f32, crop: [f32; 4], sx: f32, sy: f32, border: Color, alpha: f32) -> Shape {
    let x = (crop[0] * sx).clamp(0.0, draw_w);
    let y = (crop[1] * sy).clamp(0.0, draw_h);
    let w = (crop[2] * sx).clamp(0.0, draw_w - x);
    let h = (crop[3] * sy).clamp(0.0, draw_h - y);
    let shade = Color::BLACK.alpha(alpha);
    shape
        .rect([0.0, 0.0, draw_w, y], shade)
        .rect([0.0, y + h, draw_w, (draw_h - y - h).max(0.0)], shade)
        .rect([0.0, y, x, h], shade)
        .rect([x + w, y, (draw_w - x - w).max(0.0), h], shade)
        .stroke_with([[x, y], [x + w, y], [x + w, y + h], [x, y + h]], true, 2.0, LineCap::Butt, border)
}

#[derive(Clone, Debug)]
pub enum Draft {
    Op(Op),
    Crop([f32; 4]),
}

pub struct CanvasInput<'a> {
    pub img: &'a LoadedImage,
    pub box_w: f32,
    pub box_h: f32,
    pub tool: Tool,
    pub active_color: &'a str,
    pub ops: &'a [Op],
    pub draft: Option<&'a Draft>,
    pub crop: Option<Crop>,
    pub text_pos: Option<(f32, f32)>,
    pub inline_edit: &'a TextEdit,
    pub title_family: &'a str,
}

pub fn render_canvas<S: 'static>(
    inp: CanvasInput<'_>,
    on_drag: impl Fn(&mut S, &mut Drag, &mut Tx) + 'static,
    on_edit: impl for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static,
    on_submit: impl Fn(&mut S, &mut Tx) + 'static,
    on_cancel: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    let pad = if inp.box_h < 200.0 { 8.0 } else { 16.0 };
    let (fit_scale, draw_x, draw_y, draw_w, draw_h) = blood::cap_fit(inp.box_w, inp.box_h, inp.img.width, inp.img.height, pad, 2.5);
    let sx = draw_w / inp.img.width.max(1) as f32;
    let sy = draw_h / inp.img.height.max(1) as f32;

    let mut shape = Shape::new();
    for op in inp.ops {
        shape = push_op(shape, op, inp.img, sx, sy);
    }
    let mut draft_is_crop = false;
    if let Some(d) = inp.draft {
        match d {
            Draft::Op(op) => shape = push_op(shape, op, inp.img, sx, sy),
            Draft::Crop(c) => {
                draft_is_crop = true;
                shape = push_crop_mask(shape, draw_w, draw_h, *c, sx, sy, parse_hex("#ff6b4a", 255), 0.48);
            }
        }
    }
    if let Some(c) = inp.crop && !draft_is_crop {
        shape = push_crop_mask(shape, draw_w, draw_h, [c.x as f32, c.y as f32, c.w as f32, c.h as f32], sx, sy, Color::WHITE, 0.52);
    }

    let cursor = match inp.tool {
        Tool::Text => Cursor::Text,
        Tool::Erase => Cursor::Pointer,
        _ => Cursor::Crosshair,
    };

    let mut stage = el().key("canvas-stage").size(inp.box_w, inp.box_h)
        .child(
            el().key("img-frame")
                .absolute(draw_x - 1.0, draw_y - 1.0)
                .size(draw_w + 2.0, draw_h + 2.0)
                .fill(Color::BLACK)
                .border(1.0, Color::WHITE.alpha(0.18)),
        )
        .child(
            el().key("base-img")
                .absolute(draw_x, draw_y)
                .size(draw_w, draw_h)
                .pixels_fit(&inp.img.pixels, SurfaceFit::Stretch),
        )
        .child(
            el().key("vec-overlay")
                .absolute(draw_x, draw_y)
                .size(draw_w, draw_h)
                .shape(shape),
        );

    let fam = Family::intern(inp.title_family);
    for (i, op) in inp.ops.iter().enumerate() {
        match op {
            Op::Number { x, y, n, size, .. } => {
                let r = (*size * 0.5 * sx).clamp(11.0, 48.0);
                stage = stage.child(
                    row()
                        .key(format!("num-{i}"))
                        .absolute(draw_x + *x * sx - r, draw_y + *y * sy - r)
                        .size(r * 2.0, r * 2.0)
                        .center()
                        .a11y_hidden()
                        .child(text(n.to_string()).font(TextStyle { family: fam, ..TextStyle::new((r * 1.15).round(), 700.0) }).color(Color::WHITE)),
                );
            }
            Op::Text { x, y, text: txt, color, bg, size } => {
                let px = (*size * fit_scale).round().max(10.0);
                stage = stage.child(
                    row()
                        .key(format!("txt-{i}"))
                        .absolute(draw_x + *x * sx, draw_y + *y * sy)
                        .px(7.0)
                        .py(4.0)
                        .radius(6.0)
                        .fill(parse_argb(bg, 204))
                        .a11y_hidden()
                        .child(text(txt.clone()).font(TextStyle { family: fam, ..TextStyle::new(px, 700.0) }).color(parse_hex(color, 255))),
                );
            }
            _ => {}
        }
    }

    // Transparent hit surface over the image to receive drawing drags cleanly.
    stage = stage.child(
        el().key("canvas-hit")
            .absolute(draw_x, draw_y)
            .size(draw_w, draw_h)
            .fill(Color::TRANSPARENT)
            .cursor(cursor)
            .on_drag(on_drag),
    );

    if let Some((tx_img, ty_img)) = inp.text_pos {
        let ew = 220.0f32.min((draw_w - 8.0).max(80.0));
        let eh = 38.0;
        let lx = (draw_x + tx_img * fit_scale).clamp(draw_x + 4.0, (draw_x + draw_w - ew - 4.0).max(draw_x + 4.0));
        let ly = (draw_y + ty_img * fit_scale).clamp(draw_y + 4.0, (draw_y + draw_h - eh - 4.0).max(draw_y + 4.0));
        let field = text_input(inp.inline_edit, font(14.0, 700.0))
            .key("inline-text")
            .autofocus()
            .single_line()
            .grow(1.0)
            .min_w(0.0)
            .color(Color::WHITE)
            .caret(parse_hex(inp.active_color, 255), parse_hex("#ff4d4f", 100))
            .on_edit(on_edit)
            .on_submit(move |s: &mut S, tx: &mut Tx| on_submit(s, tx))
            .on_input_key(move |s: &mut S, e: &KeyEvent, tx: &mut Tx| {
                if e.key == Key::Escape {
                    on_cancel(s, tx);
                    return true;
                }
                false
            });
        stage = stage.child(
            row().key("inline-box")
                .absolute(lx, ly)
                .size(ew, eh)
                .px(10.0)
                .center_y()
                .radius(10.0)
                .fill(parse_argb("#ee14181e", 238))
                .border(2.0, parse_hex(inp.active_color, 255))
                .child(field),
        );
    }

    stage
}

pub fn begin_drag(
    d: &Drag,
    img_w: u32,
    img_h: u32,
    fit_scale: f32,
    tool: Tool,
    color: &str,
    stroke: u32,
    redact_mode: RedactMode,
    ops: &[Op],
) -> (f32, f32, Option<Op>, Option<Draft>, Option<(f32, f32)>, bool) {
    let inv = 1.0 / fit_scale.max(0.01);
    let ix = (d.x * inv).clamp(0.0, img_w as f32);
    let iy = (d.y * inv).clamp(0.0, img_h as f32);
    match tool {
        Tool::Number => {
            let op = Op::Number { x: ix, y: iy, n: next_number(ops), color: color.to_owned(), size: (stroke * 7).max(26) as f32 };
            (ix, iy, Some(op), None, None, false)
        }
        Tool::Text => (ix, iy, None, None, Some((ix, iy)), false),
        Tool::Erase => (ix, iy, None, None, None, true),
        Tool::Arrow => (ix, iy, None, Some(Draft::Op(Op::Arrow { x1: ix, y1: iy, x2: ix, y2: iy, color: color.to_owned(), width: stroke as f32 })), None, false),
        Tool::Rect => (ix, iy, None, Some(Draft::Op(Op::Rect { x: ix, y: iy, w: 0.0, h: 0.0, color: color.to_owned(), width: stroke as f32 })), None, false),
        Tool::Ellipse => (ix, iy, None, Some(Draft::Op(Op::Ellipse { x: ix, y: iy, w: 0.0, h: 0.0, color: color.to_owned(), width: stroke as f32 })), None, false),
        Tool::Redact => (ix, iy, None, Some(Draft::Op(Op::Redact { x: ix.round() as i32, y: iy.round() as i32, w: 0, h: 0, mode: redact_mode, block: 16, color: DEFAULT_REDACT.to_owned() })), None, false),
        Tool::Highlight => {
            let c = if color == "#ff4d4f" { DEFAULT_HIGHLIGHT } else { color };
            (ix, iy, None, Some(Draft::Op(Op::Highlight { points: vec![[ix, iy]], color: c.to_owned(), width: (stroke * 5).max(18) as f32 })), None, false)
        }
        Tool::Line => (ix, iy, None, Some(Draft::Op(Op::Line { points: vec![[ix, iy]], color: color.to_owned(), width: stroke as f32 })), None, false),
        Tool::Crop => (ix, iy, None, Some(Draft::Crop([ix, iy, 0.0, 0.0])), None, false),
    }
}

pub fn move_drag(draft: &mut Draft, start: (f32, f32), d: &Drag, img_w: u32, img_h: u32, fit_scale: f32) {
    let inv = 1.0 / fit_scale.max(0.01);
    let ix = (d.x * inv).clamp(0.0, img_w as f32);
    let iy = (d.y * inv).clamp(0.0, img_h as f32);
    let (sx, sy) = start;
    match draft {
        Draft::Op(Op::Arrow { x2, y2, .. }) => {
            *x2 = ix;
            *y2 = iy;
        }
        Draft::Op(Op::Rect { x, y, w, h, .. }) | Draft::Op(Op::Ellipse { x, y, w, h, .. }) => {
            let r = blood::cap_constrain(sx, sy, ix, iy, img_w, img_h, d.press_mods.shift);
            (*x, *y, *w, *h) = (r[0], r[1], r[2], r[3]);
        }
        Draft::Op(Op::Redact { x, y, w, h, .. }) => {
            let r = blood::cap_constrain(sx, sy, ix, iy, img_w, img_h, false);
            *x = r[0].round() as i32;
            *y = r[1].round() as i32;
            *w = r[2].round() as u32;
            *h = r[3].round() as u32;
        }
        Draft::Op(Op::Highlight { points, .. } | Op::Line { points, .. }) => {
            if points.last().is_none_or(|p| (p[0] - ix).hypot(p[1] - iy) >= 1.0) {
                points.push([ix, iy]);
            }
        }
        Draft::Crop(c) => {
            *c = blood::cap_constrain(sx, sy, ix, iy, img_w, img_h, false);
        }
        _ => {}
    }
}

pub fn text_op(x: f32, y: f32, text: String, color: &str, stroke: u32) -> Op {
    Op::Text { x, y, text, color: color.to_owned(), bg: DEFAULT_TEXT_BG.to_owned(), size: (stroke * 5).max(18) as f32 }
}

pub fn commit_phase(d: &Drag) -> bool {
    d.phase == Phase::Up && !d.escaped
}

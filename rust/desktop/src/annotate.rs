//! Screenshot annotation in Rust (`tiny-skia` + `image`): arrows, highlight, shapes,
//! numbering, text, crop, and **irreversible** redaction (real pixelation or solid block).
use anyhow::{Context, Result, bail, ensure};
use image::{Rgba, RgbaImage, imageops};
use serde::Deserialize;
use std::path::Path;
use tiny_skia::{
    BlendMode, Color, FillRule, LineCap, LineJoin, Paint, PathBuilder, Pixmap, Stroke, Transform,
};

#[derive(Debug, Deserialize)]
pub struct Crop {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Operation {
    Redact {
        x: i32,
        y: i32,
        w: u32,
        h: u32,
        #[serde(default = "mode_pixel")]
        mode: String,
        #[serde(default = "default_block")]
        block: u32,
        #[serde(default = "color_black")]
        color: String,
    },
    Highlight {
        points: Vec<[f32; 2]>,
        #[serde(default = "color_yellow")]
        color: String,
        #[serde(default = "width_highlight")]
        width: f32,
    },
    Arrow {
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        #[serde(default = "color_accent")]
        color: String,
        #[serde(default = "stroke_width")]
        width: f32,
    },
    Rect {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        #[serde(default = "color_accent")]
        color: String,
        #[serde(default = "stroke_width")]
        width: f32,
    },
    Ellipse {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        #[serde(default = "color_accent")]
        color: String,
        #[serde(default = "stroke_width")]
        width: f32,
    },
    Line {
        points: Vec<[f32; 2]>,
        #[serde(default = "color_accent")]
        color: String,
        #[serde(default = "stroke_width")]
        width: f32,
    },
    Number {
        x: f32,
        y: f32,
        n: u32,
        #[serde(default = "color_accent")]
        color: String,
        #[serde(default = "number_size")]
        size: f32,
    },
    Text {
        text: String,
    },
}

fn mode_pixel() -> String {
    "solid".into()
}
fn default_block() -> u32 {
    16
}
fn color_black() -> String {
    "#0f1115".into()
}
fn color_yellow() -> String {
    "#ffe042".into()
}
fn color_accent() -> String {
    "#ff4d4f".into()
}
fn width_highlight() -> f32 {
    24.0
}
fn stroke_width() -> f32 {
    4.0
}
fn number_size() -> f32 {
    30.0
}

#[derive(Debug, Deserialize)]
pub struct RequestAnnotate {
    pub source: String,
    pub output: String,
    #[serde(default)]
    pub crop: Option<Crop>,
    #[serde(default)]
    pub ops: Vec<Operation>,
    #[serde(default)]
    pub text_overlay: Option<String>,
}

fn parse_color(hex: &str, default_alpha: u8) -> [u8; 4] {
    let s = hex.trim().trim_start_matches('#');
    let parsed = match s.len() {
        6 => u32::from_str_radix(s, 16).ok().map(|v| {
            [
                ((v >> 16) & 0xff) as u8,
                ((v >> 8) & 0xff) as u8,
                (v & 0xff) as u8,
                default_alpha,
            ]
        }),
        8 => u32::from_str_radix(s, 16).ok().map(|v| {
            [
                ((v >> 16) & 0xff) as u8,
                ((v >> 8) & 0xff) as u8,
                (v & 0xff) as u8,
                ((v >> 24) & 0xff) as u8,
            ]
        }),
        _ => None,
    };
    parsed.unwrap_or([255, 77, 79, default_alpha])
}

fn skia_color(rgba: [u8; 4]) -> Color {
    Color::from_rgba8(rgba[0], rgba[1], rgba[2], rgba[3])
}

/// Irreversibly destroys the pixels of a region using large-block pixelation or solid fill.
pub fn cover_irreversible(
    img: &mut RgbaImage,
    bbox: (i32, i32, u32, u32),
    mode: &str,
    block: u32,
    color: &str,
) {
    let (x, y, w, h) = bbox;
    if w == 0 || h == 0 {
        return;
    }
    let iw = img.width() as i32;
    let ih = img.height() as i32;
    let x0 = x.clamp(0, iw) as u32;
    let y0 = y.clamp(0, ih) as u32;
    let x1 = x.saturating_add_unsigned(w).clamp(0, iw) as u32;
    let y1 = y.saturating_add_unsigned(h).clamp(0, ih) as u32;
    if x0 >= x1 || y0 >= y1 {
        return;
    }
    if mode == "solid" {
        let mut rgba = parse_color(color, 255);
        rgba[3] = 255;
        let px = Rgba(rgba);
        for py in y0..y1 {
            for px_x in x0..x1 {
                img.put_pixel(px_x, py, px);
            }
        }
        return;
    }
    // Destructive pixelation: block size scales with the redacted height, with a minimum of 16 px.
    let step = block.max(16).max((h / 3).min(64)).clamp(16, 64);
    let mut by = y0;
    while by < y1 {
        let by1 = (by + step).min(y1);
        let mut bx = x0;
        while bx < x1 {
            let bx1 = (bx + step).min(x1);
            let mut sum = [0u64; 3];
            let mut n = 0u64;
            for py in by..by1 {
                for px_x in bx..bx1 {
                    let p = img.get_pixel(px_x, py).0;
                    sum[0] += p[0] as u64;
                    sum[1] += p[1] as u64;
                    sum[2] += p[2] as u64;
                    n += 1;
                }
            }
            if let (Some(r), Some(g), Some(b)) = (
                sum[0].checked_div(n),
                sum[1].checked_div(n),
                sum[2].checked_div(n),
            ) {
                let avg = Rgba([r as u8, g as u8, b as u8, 255]);
                for py in by..by1 {
                    for px_x in bx..bx1 {
                        img.put_pixel(px_x, py, avg);
                    }
                }
            }
            bx = bx1;
        }
        by = by1;
    }
}

fn rgba_to_pixmap(img: &RgbaImage) -> Result<Pixmap> {
    let mut data = img.as_raw().clone();
    // tiny-skia usa RGBA premultiplicado.
    for px in data.as_chunks_mut::<4>().0 {
        let a = px[3] as u16;
        if a < 255 {
            px[0] = ((px[0] as u16 * a + 127) / 255) as u8;
            px[1] = ((px[1] as u16 * a + 127) / 255) as u8;
            px[2] = ((px[2] as u16 * a + 127) / 255) as u8;
        }
    }
    Pixmap::from_vec(
        data,
        tiny_skia::IntSize::from_wh(img.width(), img.height())
            .context(nakar_language::t("Invalid size"))?,
    )
    .context(nakar_language::t("Couldn't prepare the canvas"))
}

fn pixmap_to_rgba(pm: &Pixmap) -> RgbaImage {
    let mut out = pm.data().to_vec();
    for px in out.as_chunks_mut::<4>().0 {
        let a = px[3];
        if a > 0 && a < 255 {
            let a16 = a as u16;
            px[0] = ((px[0] as u16 * 255 + a16 / 2) / a16).min(255) as u8;
            px[1] = ((px[1] as u16 * 255 + a16 / 2) / a16).min(255) as u8;
            px[2] = ((px[2] as u16 * 255 + a16 / 2) / a16).min(255) as u8;
        }
    }
    RgbaImage::from_raw(pm.width(), pm.height(), out).expect("valid size")
}

fn stroke_opts(width: f32) -> Stroke {
    Stroke {
        width: width.max(1.0),
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Default::default()
    }
}

/// Draws a clean vector digit (0-9) inside the box `[x, y, w, h]`.
fn draw_digit(pm: &mut Pixmap, d: u8, bbox: [f32; 4], paint: &Paint<'_>, thickness: f32) {
    let [x, y, w, h] = bbox;
    let mut pb = PathBuilder::new();
    let m = |fx: f32, fy: f32| (x + fx * w, y + fy * h);
    let mut seg = |pts: &[(f32, f32)]| {
        if let Some(&(px, py)) = pts.first() {
            let (ax, ay) = m(px, py);
            pb.move_to(ax, ay);
            for &(qx, qy) in &pts[1..] {
                let (bx, by) = m(qx, qy);
                pb.line_to(bx, by);
            }
        }
    };
    match d {
        0 => seg(&[
            (0.2, 0.0),
            (0.8, 0.0),
            (1.0, 0.2),
            (1.0, 0.8),
            (0.8, 1.0),
            (0.2, 1.0),
            (0.0, 0.8),
            (0.0, 0.2),
            (0.2, 0.0),
        ]),
        1 => {
            seg(&[(0.25, 0.2), (0.55, 0.0), (0.55, 1.0)]);
            seg(&[(0.2, 1.0), (0.9, 1.0)]);
        }
        2 => seg(&[
            (0.05, 0.22),
            (0.25, 0.0),
            (0.8, 0.0),
            (1.0, 0.2),
            (1.0, 0.38),
            (0.0, 1.0),
            (1.0, 1.0),
        ]),
        3 => seg(&[
            (0.05, 0.15),
            (0.25, 0.0),
            (0.8, 0.0),
            (1.0, 0.2),
            (0.8, 0.48),
            (0.4, 0.48),
            (0.85, 0.52),
            (1.0, 0.78),
            (0.8, 1.0),
            (0.2, 1.0),
            (0.0, 0.85),
        ]),
        4 => {
            seg(&[(0.78, 1.0), (0.78, 0.0), (0.0, 0.68), (1.0, 0.68)]);
        }
        5 => seg(&[
            (0.95, 0.0),
            (0.1, 0.0),
            (0.05, 0.45),
            (0.78, 0.45),
            (1.0, 0.65),
            (0.82, 1.0),
            (0.2, 1.0),
            (0.0, 0.85),
        ]),
        6 => seg(&[
            (0.88, 0.08),
            (0.7, 0.0),
            (0.25, 0.0),
            (0.0, 0.32),
            (0.0, 0.82),
            (0.25, 1.0),
            (0.8, 1.0),
            (1.0, 0.78),
            (0.8, 0.5),
            (0.1, 0.5),
        ]),
        7 => seg(&[(0.0, 0.0), (1.0, 0.0), (0.35, 1.0)]),
        8 => {
            seg(&[
                (0.25, 0.48),
                (0.05, 0.3),
                (0.25, 0.0),
                (0.75, 0.0),
                (0.95, 0.3),
                (0.75, 0.48),
                (0.25, 0.48),
            ]);
            seg(&[
                (0.25, 0.48),
                (0.0, 0.72),
                (0.22, 1.0),
                (0.78, 1.0),
                (1.0, 0.72),
                (0.75, 0.48),
            ]);
        }
        9 => seg(&[
            (0.12, 0.92),
            (0.3, 1.0),
            (0.75, 1.0),
            (1.0, 0.68),
            (1.0, 0.18),
            (0.75, 0.0),
            (0.2, 0.0),
            (0.0, 0.22),
            (0.2, 0.5),
            (0.9, 0.5),
        ]),
        _ => return,
    }
    if let Some(path) = pb.finish() {
        pm.stroke_path(
            &path,
            paint,
            &stroke_opts(thickness),
            Transform::identity(),
            None,
        );
    }
}

pub fn apply(req: &RequestAnnotate) -> Result<(u32, u32)> {
    let src_path = Path::new(&req.source);
    ensure!(
        src_path.is_file(),
        nakar_language::t("Original screenshot not found")
    );
    let mut img = image::open(src_path)
        .context(nakar_language::t("Couldn't open image"))?
        .to_rgba8();

    // 1. First, irreversible redaction directly on the base pixels.
    for op in &req.ops {
        if let Operation::Redact {
            x,
            y,
            w,
            h,
            mode,
            block,
            color,
        } = op
        {
            cover_irreversible(&mut img, (*x, *y, *w, *h), mode, *block, color);
        }
    }

    // 2. Crisp vector annotations with tiny-skia.
    let mut pm = rgba_to_pixmap(&img)?;

    for op in &req.ops {
        match op {
            Operation::Redact { .. } => {}
            Operation::Highlight {
                points,
                color,
                width,
            } => {
                if points.len() < 2 {
                    continue;
                }
                let mut pb = PathBuilder::new();
                pb.move_to(points[0][0], points[0][1]);
                for pt in &points[1..] {
                    pb.line_to(pt[0], pt[1]);
                }
                if let Some(path) = pb.finish() {
                    let mut paint = Paint {
                        anti_alias: true,
                        blend_mode: BlendMode::Multiply,
                        ..Default::default()
                    };
                    paint.set_color(skia_color(parse_color(color, 115)));
                    pm.stroke_path(
                        &path,
                        &paint,
                        &stroke_opts(*width),
                        Transform::identity(),
                        None,
                    );
                }
            }
            Operation::Line {
                points,
                color,
                width,
            } => {
                if points.len() < 2 {
                    continue;
                }
                let mut pb = PathBuilder::new();
                pb.move_to(points[0][0], points[0][1]);
                for pt in &points[1..] {
                    pb.line_to(pt[0], pt[1]);
                }
                if let Some(path) = pb.finish() {
                    let mut paint = Paint {
                        anti_alias: true,
                        ..Default::default()
                    };
                    paint.set_color(skia_color(parse_color(color, 255)));
                    pm.stroke_path(
                        &path,
                        &paint,
                        &stroke_opts(*width),
                        Transform::identity(),
                        None,
                    );
                }
            }
            Operation::Arrow {
                x1,
                y1,
                x2,
                y2,
                color,
                width,
            } => {
                let dx = x2 - x1;
                let dy = y2 - y1;
                let len = (dx * dx + dy * dy).sqrt();
                if len < 2.0 {
                    continue;
                }
                let ux = dx / len;
                let uy = dy / len;
                let head = (width * 4.2).clamp(14.0, 36.0).min(len * 0.65);
                let wing = head * 0.56;
                let bx = x2 - ux * head;
                let by = y2 - uy * head;
                let mut paint = Paint {
                    anti_alias: true,
                    ..Default::default()
                };
                paint.set_color(skia_color(parse_color(color, 255)));

                // Cuerpo
                let mut pb = PathBuilder::new();
                pb.move_to(*x1, *y1);
                pb.line_to(bx + ux * (head * 0.25), by + uy * (head * 0.25));
                if let Some(path) = pb.finish() {
                    pm.stroke_path(
                        &path,
                        &paint,
                        &stroke_opts(*width),
                        Transform::identity(),
                        None,
                    );
                }
                // Punta rellena
                let mut head_pb = PathBuilder::new();
                head_pb.move_to(*x2, *y2);
                head_pb.line_to(bx - uy * wing, by + ux * wing);
                head_pb.line_to(bx + uy * wing, by - ux * wing);
                head_pb.close();
                if let Some(path) = head_pb.finish() {
                    pm.fill_path(
                        &path,
                        &paint,
                        FillRule::Winding,
                        Transform::identity(),
                        None,
                    );
                }
            }
            Operation::Rect {
                x,
                y,
                w,
                h,
                color,
                width,
            } => {
                if let Some(r) =
                    tiny_skia::Rect::from_xywh(*x, *y, w.abs().max(1.0), h.abs().max(1.0))
                {
                    let path = PathBuilder::from_rect(r);
                    let mut paint = Paint {
                        anti_alias: true,
                        ..Default::default()
                    };
                    paint.set_color(skia_color(parse_color(color, 255)));
                    pm.stroke_path(
                        &path,
                        &paint,
                        &stroke_opts(*width),
                        Transform::identity(),
                        None,
                    );
                }
            }
            Operation::Ellipse {
                x,
                y,
                w,
                h,
                color,
                width,
            } => {
                if let Some(r) =
                    tiny_skia::Rect::from_xywh(*x, *y, w.abs().max(1.0), h.abs().max(1.0))
                    && let Some(path) = PathBuilder::from_oval(r)
                {
                    let mut paint = Paint {
                        anti_alias: true,
                        ..Default::default()
                    };
                    paint.set_color(skia_color(parse_color(color, 255)));
                    pm.stroke_path(
                        &path,
                        &paint,
                        &stroke_opts(*width),
                        Transform::identity(),
                        None,
                    );
                }
            }
            Operation::Number {
                x,
                y,
                n,
                color,
                size,
            } => {
                let rad = (size * 0.5).clamp(11.0, 48.0);
                if let Some(circle) = PathBuilder::from_circle(*x, *y, rad) {
                    let mut fill = Paint {
                        anti_alias: true,
                        ..Default::default()
                    };
                    fill.set_color(skia_color(parse_color(color, 255)));
                    pm.fill_path(
                        &circle,
                        &fill,
                        FillRule::Winding,
                        Transform::identity(),
                        None,
                    );
                    let mut border = Paint {
                        anti_alias: true,
                        ..Default::default()
                    };
                    border.set_color(Color::WHITE);
                    pm.stroke_path(
                        &circle,
                        &border,
                        &stroke_opts(2.2),
                        Transform::identity(),
                        None,
                    );
                    let txt = n.to_string();
                    let digits: Vec<u8> = txt.bytes().map(|b| b.saturating_sub(b'0')).collect();
                    let dh = rad * 0.95;
                    let dw = if digits.len() > 1 {
                        rad * 0.44
                    } else {
                        rad * 0.54
                    };
                    let gap = rad * 0.16;
                    let total_w =
                        dw * digits.len() as f32 + gap * (digits.len().saturating_sub(1)) as f32;
                    let start_x = x - total_w * 0.5;
                    let start_y = y - dh * 0.5;
                    for (i, &dig) in digits.iter().enumerate() {
                        draw_digit(
                            &mut pm,
                            dig,
                            [start_x + i as f32 * (dw + gap), start_y, dw, dh],
                            &border,
                            (rad * 0.17).clamp(2.0, 4.5),
                        );
                    }
                }
            }
            Operation::Text { .. } => {}
        }
    }

    let mut result = pixmap_to_rgba(&pm);

    // 3. Overlay the text layer rendered with system fonts from the UI.
    // If there are text operations and the layer is missing or cannot be opened, fail with a clear error.
    let has_texts = req
        .ops
        .iter()
        .any(|op| matches!(op, Operation::Text { text, .. } if !text.trim().is_empty()));
    if let Some(ov_path) = req.text_overlay.as_deref().filter(|p| !p.is_empty()) {
        ensure!(
            Path::new(ov_path).is_file(),
            nakar_language::t("Text layer not found to save annotations")
        );
        let ov = image::open(ov_path)
            .context(nakar_language::t(
                "Couldn't open text layer to save annotations",
            ))?
            .to_rgba8();
        imageops::overlay(&mut result, &ov, 0, 0);
    } else if has_texts {
        bail!(
            "{}",
            nakar_language::t("Missing rendered text layer to save annotations")
        );
    }

    // 4. Final crop if requested.
    if let Some(c) = &req.crop {
        let rx = c.x.min(result.width().saturating_sub(1));
        let ry = c.y.min(result.height().saturating_sub(1));
        let rw = c.w.min(result.width().saturating_sub(rx));
        let rh = c.h.min(result.height().saturating_sub(ry));
        ensure!(rw > 0 && rh > 0, nakar_language::t("Crop area is empty"));
        result = imageops::crop_imm(&result, rx, ry, rw, rh).to_image();
    }

    let out_path = Path::new(&req.output);
    if out_path.as_os_str().is_empty() {
        bail!("{}", nakar_language::t("Missing output file"));
    }
    super::screenshot2::write_png(&result, out_path)?;
    Ok((result.width(), result.height()))
}

#[test]
fn irreversible_redaction_and_annotations() {
    let dir = tempfile::tempdir().unwrap();
    let src = dir.path().join("src.png");
    let out = dir.path().join("out.png");
    // Image with a secret alternating high-contrast pixel pattern
    let mut base = RgbaImage::new(120, 80);
    for y in 0..80 {
        for x in 0..120 {
            let v = if (x + y) % 2 == 0 { 255 } else { 0 };
            base.put_pixel(x, y, Rgba([v, 255 - v, (x * 2) as u8, 255]));
        }
    }
    super::screenshot2::write_png(&base, &src).unwrap();

    let req = RequestAnnotate {
        source: src.to_string_lossy().into(),
        output: out.to_string_lossy().into(),
        crop: Some(Crop {
            x: 10,
            y: 10,
            w: 100,
            h: 60,
        }),
        text_overlay: None,
        ops: vec![
            Operation::Redact {
                x: 20,
                y: 20,
                w: 32,
                h: 32,
                mode: "pixelate".into(),
                block: 16,
                color: "#000000".into(),
            },
            Operation::Redact {
                x: 60,
                y: 20,
                w: 20,
                h: 20,
                mode: "solid".into(),
                block: 16,
                color: "#000000".into(),
            },
            Operation::Arrow {
                x1: 15.0,
                y1: 15.0,
                x2: 85.0,
                y2: 55.0,
                color: "#ff4655".into(),
                width: 4.0,
            },
            Operation::Number {
                x: 90.0,
                y: 30.0,
                n: 1,
                color: "#ff6b4a".into(),
                size: 26.0,
            },
            Operation::Highlight {
                points: vec![[15.0, 50.0], [95.0, 50.0]],
                color: "#ffe042".into(),
                width: 14.0,
            },
        ],
    };
    let (w, h) = apply(&req).unwrap();
    assert_eq!((w, h), (100, 60));
    let saved = image::open(&out).unwrap().to_rgba8();
    // Inside the pixelated area (10..26, away from the diagonal arrow), all pixels in the block are identical
    let p0 = *saved.get_pixel(11, 22);
    let p1 = *saved.get_pixel(12, 22);
    let p2 = *saved.get_pixel(11, 23);
    assert_eq!(p0, p1);
    assert_eq!(p0, p2);
    // Inside the solid area (50..70 in cropped coordinates) it is pure black
    assert_eq!(saved.get_pixel(55, 15).0, [0, 0, 0, 255]);

    // Text without text_overlay must return a clear error instead of saving silently
    let bad_req = RequestAnnotate {
        source: src.to_string_lossy().into(),
        output: out.to_string_lossy().into(),
        crop: None,
        text_overlay: None,
        ops: vec![Operation::Text {
            text: "Hola".into(),
        }],
    };
    assert!(apply(&bad_req).is_err());
}

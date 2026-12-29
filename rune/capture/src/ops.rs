//! Annotation operations, palette, color parsing, JSON encoding, and Blood hit-testing.
use nakar_kit::blood;
use rune::Color;
use serde_json::{Value, json};

pub const PALETTE: [&str; 7] = ["#ff4d4f", "#ff8a3d", "#ffe042", "#2ecc71", "#3b82f6", "#ffffff", "#111318"];
pub const STROKES: [u32; 3] = [2, 4, 8];
pub const DEFAULT_COLOR: &str = "#ff4d4f";
pub const DEFAULT_HIGHLIGHT: &str = "#ffe042";
pub const DEFAULT_REDACT: &str = "#0f1115";
pub const DEFAULT_TEXT_BG: &str = "#cc101418";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Arrow,
    Text,
    Highlight,
    Redact,
    Number,
    Rect,
    Ellipse,
    Line,
    Erase,
    Crop,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RedactMode {
    Solid,
    Pixelate,
}

impl RedactMode {
    pub fn as_str(self) -> &'static str {
        match self {
            RedactMode::Solid => "solid",
            RedactMode::Pixelate => "pixelate",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Crop {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

impl Crop {
    pub fn to_json(self) -> Value {
        json!({ "x": self.x, "y": self.y, "w": self.w, "h": self.h })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Op {
    Arrow { x1: f32, y1: f32, x2: f32, y2: f32, color: String, width: f32 },
    Highlight { points: Vec<[f32; 2]>, color: String, width: f32 },
    Line { points: Vec<[f32; 2]>, color: String, width: f32 },
    Number { x: f32, y: f32, n: u32, color: String, size: f32 },
    Text { x: f32, y: f32, text: String, color: String, bg: String, size: f32 },
    Redact { x: i32, y: i32, w: u32, h: u32, mode: RedactMode, block: u32, color: String },
    Rect { x: f32, y: f32, w: f32, h: f32, color: String, width: f32 },
    Ellipse { x: f32, y: f32, w: f32, h: f32, color: String, width: f32 },
}

impl Op {
    pub fn to_json(&self) -> Value {
        match self {
            Op::Arrow { x1, y1, x2, y2, color, width } => json!({
                "kind": "arrow", "x1": x1, "y1": y1, "x2": x2, "y2": y2, "color": color, "width": width,
            }),
            Op::Highlight { points, color, width } => json!({
                "kind": "highlight", "points": points, "color": color, "width": width,
            }),
            Op::Line { points, color, width } => json!({
                "kind": "line", "points": points, "color": color, "width": width,
            }),
            Op::Number { x, y, n, color, size } => json!({
                "kind": "number", "x": x, "y": y, "n": n, "color": color, "size": size,
            }),
            Op::Text { x, y, text, color, bg, size } => json!({
                "kind": "text", "x": x, "y": y, "text": text, "color": color, "bg": bg, "size": size,
            }),
            Op::Redact { x, y, w, h, mode, block, color } => json!({
                "kind": "redact", "x": x, "y": y, "w": w, "h": h, "mode": mode.as_str(), "block": block, "color": color,
            }),
            Op::Rect { x, y, w, h, color, width } => json!({
                "kind": "rect", "x": x, "y": y, "w": w, "h": h, "color": color, "width": width,
            }),
            Op::Ellipse { x, y, w, h, color, width } => json!({
                "kind": "ellipse", "x": x, "y": y, "w": w, "h": h, "color": color, "width": width,
            }),
        }
    }
}

pub fn parse_hex(hex: &str, default_alpha: u8) -> Color {
    let s = hex.trim().trim_start_matches('#');
    let [r, g, b, a] = match s.len() {
        6 => u32::from_str_radix(s, 16).ok().map_or([255, 77, 79, default_alpha], |v| {
            [((v >> 16) & 0xff) as u8, ((v >> 8) & 0xff) as u8, (v & 0xff) as u8, default_alpha]
        }),
        8 => u32::from_str_radix(s, 16).ok().map_or([255, 77, 79, default_alpha], |v| {
            [((v >> 24) & 0xff) as u8, ((v >> 16) & 0xff) as u8, ((v >> 8) & 0xff) as u8, (v & 0xff) as u8]
        }),
        _ => [255, 77, 79, default_alpha],
    };
    Color::srgba_u8(r, g, b, a)
}

pub fn parse_argb(hex: &str, default_alpha: u8) -> Color {
    let s = hex.trim().trim_start_matches('#');
    if s.len() == 8 && let Ok(v) = u32::from_str_radix(s, 16) {
        let [a, r, g, b] = [((v >> 24) & 0xff) as u8, ((v >> 16) & 0xff) as u8, ((v >> 8) & 0xff) as u8, (v & 0xff) as u8];
        return Color::srgba_u8(r, g, b, a);
    }
    parse_hex(hex, default_alpha)
}

pub fn next_number(ops: &[Op]) -> u32 {
    ops.iter().filter_map(|o| match o { Op::Number { n, .. } => Some(*n), _ => None }).max().unwrap_or(0) + 1
}

pub fn hit_test(ops: &[Op], x: f32, y: f32, slack: f32) -> Option<usize> {
    let mut kinds = Vec::with_capacity(ops.len());
    let mut meta = Vec::with_capacity(ops.len() * 5);
    let mut pts = Vec::new();
    let mut spans = Vec::with_capacity(ops.len() * 2);
    for op in ops {
        match op {
            Op::Arrow { x1, y1, x2, y2, width, .. } => {
                kinds.push(1);
                meta.extend([*x1 as f64, *y1 as f64, *x2 as f64, *y2 as f64, *width as f64]);
                spans.extend([0u32, 0u32]);
            }
            Op::Highlight { points, width, .. } => {
                let start = (pts.len() / 2) as u32;
                for p in points { pts.extend([p[0] as f64, p[1] as f64]); }
                kinds.push(2);
                meta.extend([*width as f64, 0.0, 0.0, 0.0, 0.0]);
                spans.extend([start, points.len() as u32]);
            }
            Op::Line { points, width, .. } => {
                let start = (pts.len() / 2) as u32;
                for p in points { pts.extend([p[0] as f64, p[1] as f64]); }
                kinds.push(3);
                meta.extend([*width as f64, 0.0, 0.0, 0.0, 0.0]);
                spans.extend([start, points.len() as u32]);
            }
            Op::Number { x, y, size, .. } => {
                kinds.push(4);
                meta.extend([*x as f64, *y as f64, *size as f64, 0.0, 0.0]);
                spans.extend([0u32, 0u32]);
            }
            Op::Text { x, y, text, size, .. } => {
                kinds.push(5);
                meta.extend([*x as f64, *y as f64, text.chars().count() as f64, *size as f64, 0.0]);
                spans.extend([0u32, 0u32]);
            }
            Op::Redact { x, y, w, h, .. } => {
                kinds.push(6);
                meta.extend([*x as f64, *y as f64, *w as f64, *h as f64, 0.0]);
                spans.extend([0u32, 0u32]);
            }
            Op::Rect { x, y, w, h, width, .. } => {
                kinds.push(7);
                meta.extend([*x as f64, *y as f64, *w as f64, *h as f64, *width as f64]);
                spans.extend([0u32, 0u32]);
            }
            Op::Ellipse { x, y, w, h, width, .. } => {
                kinds.push(8);
                meta.extend([*x as f64, *y as f64, *w as f64, *h as f64, *width as f64]);
                spans.extend([0u32, 0u32]);
            }
        }
    }
    blood::cap_hit_test(x, y, slack, &kinds, &meta, &pts, &spans)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_matching_annotate_schema() {
        let arrow = Op::Arrow { x1: 1.0, y1: 2.0, x2: 50.0, y2: 60.0, color: "#ff4d4f".into(), width: 4.0 }.to_json();
        assert_eq!(arrow["kind"], "arrow");
        assert_eq!(arrow["x2"], 50.0);
        let redact = Op::Redact { x: 10, y: 20, w: 30, h: 40, mode: RedactMode::Pixelate, block: 16, color: DEFAULT_REDACT.into() }.to_json();
        assert_eq!((redact["kind"].as_str(), redact["mode"].as_str(), redact["block"].as_u64()), (Some("redact"), Some("pixelate"), Some(16)));
        let crop = Crop { x: 5, y: 6, w: 100, h: 80 }.to_json();
        assert_eq!((crop["x"].as_u64(), crop["h"].as_u64()), (Some(5), Some(80)));
    }

    #[test]
    fn hit_test_and_numbers() {
        let ops = vec![
            Op::Number { x: 50.0, y: 50.0, n: 1, color: DEFAULT_COLOR.into(), size: 28.0 },
            Op::Ellipse { x: 100.0, y: 100.0, w: 80.0, h: 60.0, color: DEFAULT_COLOR.into(), width: 4.0 },
            Op::Number { x: 240.0, y: 50.0, n: 3, color: DEFAULT_COLOR.into(), size: 28.0 },
        ];
        assert_eq!(next_number(&ops), 4);
        assert_eq!(hit_test(&ops, 52.0, 52.0, 6.0), Some(0));
        assert_eq!(hit_test(&ops, 140.0, 130.0, 6.0), Some(1));
        assert_eq!(hit_test(&ops, 300.0, 300.0, 6.0), None);
    }
}

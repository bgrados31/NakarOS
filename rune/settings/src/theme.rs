//! The colors, the font and the background, from the theme in use (theme.json), as components/Nakar/Parts/Theme.qml reads them.
use rune::{Color, Pixels, hex};
use serde_json::Value;
use std::{env, fs, path::PathBuf};

#[derive(Clone)]
pub struct Theme {
    pub dark: bool,
    pub nav: Color,
    pub panel: Color,
    pub text: Color,
    pub muted: Color,
    pub accent: Color,
    pub on_accent: Color,
    pub accent_text: Color,
    pub teal: Color,
    pub danger: Color,
    pub nacre: Pixels,
    folder: PathBuf,
    raw: Value,
}

fn state() -> PathBuf {
    env::var_os("XDG_STATE_HOME").map_or_else(
        || PathBuf::from(env::var_os("HOME").unwrap_or_default()).join(".local/state"),
        PathBuf::from,
    ).join("nakar")
}
fn data() -> PathBuf {
    env::var_os("NAKAR_DATA").map_or_else(|| PathBuf::from("/run/current-system/sw/share/nakar"), PathBuf::from)
}

impl Theme {
    pub fn read() -> Theme {
        let chosen = env::var("NAKAR_THEME").ok()
            .or_else(|| fs::read_to_string(state().join("theme")).ok())
            .map(|t| t.trim().to_owned()).filter(|t| !t.is_empty()).unwrap_or_else(|| "tide".into());
        let folder = if chosen.contains('/') { PathBuf::from(chosen) } else { data().join("themes").join(chosen) };
        let raw: Value = fs::read(folder.join("theme.json")).ok()
            .and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        let mode = env::var("NAKAR_MODE").ok().or_else(|| fs::read_to_string(state().join("mode-now")).ok());
        let night = mode.is_some_and(|m| m.trim() == "dark");
        let pick = |own: &str, general: &str, or: Color| -> Color {
            let of = |v: &Value| {
                v["apps"]["colors"][own].as_str().or_else(|| v["colors"][general].as_str()).and_then(hex)
            };
            night.then(|| of(&raw["dark"])).flatten().or_else(|| of(&raw)).unwrap_or(or)
        };
        let c = |s: &str| hex(s).unwrap_or(Color::BLACK);
        let nav = pick("nav", "surface", c("#f3f3f3"));
        let text = pick("cream", "text", c("#1b1b1b"));
        let accent = pick("red", "accent", c("#0067c0"));
        let dark = nav.r * 0.3 + nav.g * 0.59 + nav.b * 0.11 < 0.2;
        let gleam = [
            pick("gleamA", "", nav.mix(accent, 0.5)),
            pick("gleamB", "", nav.mix(c("#2fb9b5"), 0.6)),
            pick("gleamC", "", nav.mix(c("#c7b5ff"), 0.7)),
        ];
        Theme {
            dark, nav, text, accent,
            panel: pick("panel", "raised", Color::WHITE),
            muted: pick("muted", "muted", c("#5f5f5f")),
            on_accent: pick("onRed", "onAccent", Color::WHITE),
            accent_text: pick("accentText", "", accent.mix(if dark { Color::WHITE } else { Color::BLACK }, 0.3)),
            teal: pick("teal", "", accent),
            danger: pick("danger", "", c("#c42b1c")),
            nacre: nacre(nav, gleam, if dark { 0.55 } else { 0.6 }),
            folder, raw,
        }
    }

    /// The font files the theme brings. They live as long as the window.
    pub fn fonts(&self) -> &'static [&'static [u8]] {
        let all: Vec<&'static [u8]> = self.raw["fonts"].as_array().into_iter().flatten()
            .filter_map(|f| fs::read(self.folder.join(f.as_str()?)).ok())
            .map(|b| &*Box::leak(b.into_boxed_slice())).collect();
        Box::leak(all.into_boxed_slice())
    }
    pub fn family(&self) -> &'static str {
        Box::leak(self.raw["font"].as_str().unwrap_or("Inter").to_owned().into_boxed_str())
    }
    pub fn title_family(&self) -> String {
        self.raw["apps"]["fontTitle"].as_str().or(self.raw["font"].as_str()).unwrap_or("Inter").to_owned()
    }
    /// Thin lines and quiet fills.
    pub fn ink(&self, a: f32) -> Color { self.text.alpha(a) }
    pub fn soft(&self) -> Color { self.accent.alpha(if self.dark { 0.24 } else { 0.15 }) }
    pub fn glass(&self) -> Color { self.panel.alpha(0.62) }
}

/// The same reflections as Nacre/shaders/nacre.frag, painted once on a small picture: the window stretches it and never paints it again.
fn nacre(base: Color, gleam: [Color; 3], strength: f32) -> Pixels {
    const W: u32 = 320;
    const H: u32 = 210;
    let to = |c: Color| { let h = c.hex(); let n = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap_or(0) as f32; [n(1), n(3), n(5)] };
    let step = |a: f32, b: f32, x: f32| { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) };
    let (base, one, two, three) = (to(base), to(gleam[0]), to(gleam[1]), to(gleam[2]));
    let mut out = Vec::with_capacity((W * H * 4) as usize);
    for y in 0..H {
        for x in 0..W {
            let (u, v) = (x as f32 / W as f32, y as f32 / H as f32);
            let (px, py) = (u * 1.38, v * 0.91);
            let a = px * 1.1 + py * 1.7 + 0.35 * (px * 2.1 - py * 1.3 + 0.8).sin();
            let b = px * 0.8 - py * 1.2 + 0.45 * (a * 1.6 + 1.1).sin();
            let c = (a * 1.7 + 0.6 * (b * 2.2).sin()).sin();
            let d = (b * 2.3 + 1.7 + 0.5 * c).sin();
            let k = strength * (1.0 - 0.55 * step(0.0, 1.0, v));
            let mut p = base;
            for (tone, f) in [(one, k * step(0.15, 1.0, c)), (two, k * step(0.05, 1.0, -c)), (three, 0.8 * k * step(0.2, 1.0, d))] {
                for i in 0..3 { p[i] += (tone[i] - p[i]) * f; }
            }
            out.extend(p.map(|n| n.round() as u8));
            out.push(255);
        }
    }
    Pixels::from_rgba(W, H, out)
}

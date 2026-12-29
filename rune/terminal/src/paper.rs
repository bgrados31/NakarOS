//! Terminal color palettes (matching apps/terminal/Paper.js) and the background nacre rings SVG.
use nakar_kit::theme::Theme;
use rune::{Color, hex};

#[derive(Clone)]
pub struct Paper {
    pub background: Color,
    pub text: Color,
    pub cursor: Color,
    pub colors: [Color; 16],
    pub dark: bool,
    pub image: String,
    pub image_strength: f32,
}

fn c(s: &str) -> Color { hex(s).unwrap_or(Color::BLACK) }
pub fn rgb(col: Color) -> [u8; 3] {
    [(col.r.clamp(0.0, 1.0) * 255.0).round() as u8, (col.g.clamp(0.0, 1.0) * 255.0).round() as u8, (col.b.clamp(0.0, 1.0) * 255.0).round() as u8]
}

impl Paper {
    pub fn dark() -> Paper {
        Paper {
            background: c("#0b1013"),
            text: c("#e8ecee"),
            cursor: c("#ffb199"),
            colors: [
                c("#2b3338"), c("#f07167"), c("#6fcf97"), c("#ecbe6a"),
                c("#6ea8f0"), c("#c494e8"), c("#5cc9c4"), c("#d6dcdf"),
                c("#7c8890"), c("#ff9286"), c("#92e4b2"), c("#fad48c"),
                c("#96c3ff"), c("#dab2f8"), c("#82e0da"), c("#ffffff"),
            ],
            dark: true,
            image: String::new(),
            image_strength: 0.3,
        }
    }

    pub fn light() -> Paper {
        Paper {
            background: c("#fbfdfc"),
            text: c("#12303a"),
            cursor: c("#d9502f"),
            colors: [
                c("#dfe8e8"), c("#c0362c"), c("#1a7f4b"), c("#946200"),
                c("#1f66c1"), c("#8240b8"), c("#0c7f7a"), c("#4a626b"),
                c("#6d8089"), c("#d9483c"), c("#22915a"), c("#a87212"),
                c("#2f78d8"), c("#9653cc"), c("#128f89"), c("#07262f"),
            ],
            dark: false,
            image: String::new(),
            image_strength: 0.3,
        }
    }

    pub fn resolve(theme: &Theme, mode: &str) -> Paper {
        let night = mode == "dark" || (mode == "auto" && theme.dark);
        if mode != "light" && let Some(own) = theme.terminal() {
            let mut colors = if night { Paper::dark().colors } else { Paper::light().colors };
            if let Some(arr) = own["colors"].as_array() {
                for (i, v) in arr.iter().take(16).enumerate() {
                    if let Some(parsed) = v.as_str().and_then(hex) { colors[i] = parsed; }
                }
            }
            let bg = own["background"].as_str().and_then(hex).unwrap_or_else(|| if night { c("#0b1013") } else { c("#fbfdfc") });
            let text = own["text"].as_str().and_then(hex).unwrap_or_else(|| if night { c("#e8ecee") } else { c("#12303a") });
            let cursor = own["cursor"].as_str().and_then(hex).unwrap_or(text);
            let lum = bg.r * 0.3 + bg.g * 0.59 + bg.b * 0.11;
            let image = own["image"].as_str().filter(|s| !s.is_empty()).map(|s| {
                if s.starts_with('/') { s.to_owned() } else { theme.folder().join(s).to_string_lossy().into_owned() }
            }).unwrap_or_default();
            let image_strength = own["strength"].as_f64().unwrap_or(0.3).clamp(0.0, 1.0) as f32;
            return Paper { background: bg, text, cursor, colors, dark: lum < 0.25, image, image_strength };
        }
        if night { Paper::dark() } else { Paper::light() }
    }

    pub fn apply_to(&self, term: &nakar_kit::blood::Term) {
        let ansi: [[u8; 3]; 16] = std::array::from_fn(|i| rgb(self.colors[i]));
        term.set_palette(rgb(self.background), rgb(self.text), ansi, rgb(self.cursor), self.dark);
    }
}

/// The rings of the logo coming out of the bottom-right corner, matching apps/terminal/nacre/Paper.qml.
pub fn rings_svg(night: bool) -> String {
    let glow = if night { 0.17 } else { 0.13 };
    let stroke = if night { 0.13 } else { 0.20 };
    // untranslated: from here
    let mut s = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 900 640\"><defs>\
<radialGradient id=\"g\" gradientUnits=\"userSpaceOnUse\" cx=\"900\" cy=\"690\" r=\"620\">\
<stop offset=\"0\" stop-color=\"#ff6b4a\" stop-opacity=\"{glow}\"/>\
<stop offset=\".45\" stop-color=\"#b8a6f2\" stop-opacity=\"{:.3}\"/>\
<stop offset=\"1\" stop-color=\"#2fb9b5\" stop-opacity=\"0\"/></radialGradient>\
<linearGradient id=\"l\" gradientUnits=\"userSpaceOnUse\" x1=\"900\" y1=\"640\" x2=\"420\" y2=\"200\">\
<stop offset=\"0\" stop-color=\"#ff6b4a\"/>\
<stop offset=\".5\" stop-color=\"#b8a6f2\"/>\
<stop offset=\"1\" stop-color=\"#2fb9b5\" stop-opacity=\"0\"/></linearGradient></defs>\
<rect width=\"900\" height=\"640\" fill=\"url(#g)\"/><g fill=\"none\" stroke=\"url(#l)\" stroke-width=\"1.4\">",
        glow * 0.45
    );
    for i in 0..9 {
        let op = stroke * (1.0 - i as f32 / 11.0);
        s += &format!(
            "<ellipse cx=\"925\" cy=\"690\" rx=\"{}\" ry=\"{}\" transform=\"rotate(38 925 690)\" stroke-opacity=\"{op:.3}\"/>",
            130 + 70 * i, 70 + 62 * i
        );
    }
    s += "</g></svg>";
    // untranslated: to here
    s
}

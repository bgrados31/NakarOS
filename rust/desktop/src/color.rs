//! From one color to all colors of a theme: light and dark, always readable. Works in OKLCH, where changing lightness or
//! chroma does not shift the hue.
use serde_json::{Value as V, json};

type Rgb = [f64; 3];

pub fn read(h: &str) -> Option<Rgb> {
    let h = h.strip_prefix('#')?;
    if h.len() != 6 || !h.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let n = |i| f64::from(u8::from_str_radix(&h[i..i + 2], 16).unwrap_or(0)) / 255.0;
    Some([n(0), n(2), n(4)])
}
fn hex(c: Rgb) -> String {
    let n = |x: f64| (x.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{:02x}{:02x}{:02x}", n(c[0]), n(c[1]), n(c[2]))
}
fn lineal(x: f64) -> f64 {
    if x <= 0.04045 {
        x / 12.92
    } else {
        ((x + 0.055) / 1.055).powf(2.4)
    }
}
fn curve(x: f64) -> f64 {
    if x <= 0.003_130_8 {
        x * 12.92
    } else {
        1.055 * x.powf(1.0 / 2.4) - 0.055
    }
}
/// Lightness (0 to 1), chroma (0 to 0.37), and hue (radians)
pub fn lch(c: Rgb) -> [f64; 3] {
    let [r, g, b] = c.map(lineal);
    let l = (0.412_221_470_8 * r + 0.536_332_536_3 * g + 0.051_445_994_9 * b).cbrt();
    let m = (0.211_903_498_2 * r + 0.680_699_545_1 * g + 0.107_396_956_6 * b).cbrt();
    let s = (0.088_302_461_9 * r + 0.281_718_837_6 * g + 0.629_978_700_5 * b).cbrt();
    let a = 1.977_998_495_1 * l - 2.428_592_205 * m + 0.450_593_709_9 * s;
    let bb = 0.025_904_037_1 * l + 0.782_771_766_2 * m - 0.808_675_766 * s;
    [
        0.210_454_255_3 * l + 0.793_617_785 * m - 0.004_072_046_8 * s,
        a.hypot(bb),
        bb.atan2(a),
    ]
}
fn de_lch(l: f64, c: f64, h: f64) -> Rgb {
    // If it does not fit the gamut, reduce chroma until it does
    let mut c = c;
    loop {
        let (a, b) = (c * h.cos(), c * h.sin());
        let l_ = (l + 0.396_337_777_4 * a + 0.215_803_757_3 * b).powi(3);
        let m = (l - 0.105_561_345_8 * a - 0.063_854_172_8 * b).powi(3);
        let s = (l - 0.089_484_177_5 * a - 1.291_485_548 * b).powi(3);
        let r = [
            4.076_741_662_1 * l_ - 3.307_711_591_3 * m + 0.230_969_929_2 * s,
            -1.268_438_004_6 * l_ + 2.609_757_401_1 * m - 0.341_319_396_5 * s,
            -0.004_196_086_3 * l_ - 0.703_418_614_7 * m + 1.707_614_701 * s,
        ];
        if c < 0.002 || r.iter().all(|x| (-0.001..=1.001).contains(x)) {
            return r.map(|x| curve(x.clamp(0.0, 1.0)));
        }
        c *= 0.96;
    }
}
fn brightness(c: Rgb) -> f64 {
    let [r, g, b] = c.map(lineal);
    0.2126 * r + 0.7152 * g + 0.0722 * b
}
pub fn contrast(a: Rgb, b: Rgb) -> f64 {
    let (x, y) = (brightness(a), brightness(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

/// The same hue, darker or lighter, until it is readable on all those backgrounds.
fn legible(c: Rgb, wallpapers: &[Rgb], minimum: f64) -> Rgb {
    let [mut l, v, h] = lch(c);
    let lighten = brightness(wallpapers[0]) < 0.18;
    let mut x = c;
    while wallpapers.iter().any(|f| contrast(x, *f) < minimum) && (0.0..=1.0).contains(&l) {
        l += if lighten { 0.01 } else { -0.01 };
        x = de_lch(l.clamp(0.0, 1.0), v, h);
    }
    x
}
/// Ink for writing on top of a color: near-black or near-white, with a hint of its hue.
fn atop(c: Rgb) -> Rgb {
    let h = lch(c)[2];
    let (n, b) = (de_lch(0.17, 0.03, h), de_lch(0.985, 0.008, h));
    if contrast(c, n) >= contrast(c, b) {
        n
    } else {
        b
    }
}

/// The seven theme colors and the ones apps derive from the accent.
fn game(accent: Rgb, night: bool) -> (V, V) {
    let [l, v, h] = lch(accent);
    // A gray stays gray: the background is only tinted if the color is vivid
    let tint = (v * 0.09).min(0.014);
    let (surface, high, text, off, line) = if night {
        (
            [0.0; 3],
            de_lch(0.225, tint * 0.6, h),
            de_lch(0.965, tint * 0.5, h),
            de_lch(0.72, tint * 1.5, h),
            de_lch(0.36, tint * 1.5, h),
        )
    } else {
        (
            de_lch(0.968, tint, h),
            [1.0; 3],
            de_lch(0.25, 0.03_f64.min(v * 0.3), h),
            de_lch(0.48, 0.03_f64.min(v * 0.3), h),
            [1.0; 3],
        )
    };
    // Buttons must stand out from the background
    let mark = if night && l < 0.6 {
        de_lch(0.72, v, h)
    } else if !night && l > 0.9 {
        de_lch(0.85, v, h)
    } else {
        accent
    };
    let mark = legible(mark, &[surface], if night { 2.2 } else { 1.3 });
    let mut written = legible(mark, &[surface, high], 4.6);
    if night && lch(written)[0] < 0.75 {
        written = legible(de_lch(0.75, v, h), &[surface, high], 4.6);
    }
    let off = legible(off, &[surface, high], 4.6);
    let reflection = |turns: f64| {
        let (l, v) = if night {
            (0.21, 0.016)
        } else {
            (0.89, (v * 0.45).min(0.07))
        };
        hex(de_lch(l, v, h + turns))
    };
    (
        json!({"surface": hex(surface), "raised": hex(high), "text": hex(text), "muted": hex(off),
               "accent": hex(mark), "onAccent": hex(atop(mark)), "line": hex(line)}),
        json!({"accentText": hex(written), "gleamA": reflection(0.0), "gleamB": reflection(2.3), "gleamC": reflection(-1.3)}),
    )
}

pub fn palette(accent: &str) -> Option<V> {
    let a = read(accent)?;
    let ((day, day_apps), (night, night_apps)) = (game(a, false), game(a, true));
    Some(json!({
        "colors": day, "apps": {"colors": day_apps},
        "dark": {"colors": night, "apps": {"colors": night_apps}},
    }))
}

/// The most prominent colors in a photo, as suggestions: vivid ones weigh more than grays.
pub fn from_a_photo(path: &std::path::Path) -> anyhow::Result<Vec<String>> {
    let f = image::ImageReader::open(path)?
        .with_guessed_format()?
        .decode()?;
    let f = f.thumbnail(96, 96).to_rgb8();
    // Twelve hue sectors; in each one, the average of what falls inside
    let mut s = [[0.0f64; 4]; 12];
    for p in f.pixels() {
        let [l, v, h] = lch(p.0.map(|x| f64::from(x) / 255.0));
        if !(0.2..0.95).contains(&l) || v < 0.03 {
            continue;
        }
        let i = ((h / std::f64::consts::TAU + 1.0).fract() * 12.0) as usize % 12;
        let weight = v * v;
        for (a, b) in s[i].iter_mut().zip([l, v, h, 1.0]) {
            *a += b * weight;
        }
    }
    let mut s: Vec<_> = s.into_iter().filter(|x| x[3] > 0.0).collect();
    s.sort_by(|a, b| b[3].total_cmp(&a[3]));
    Ok(s.iter()
        .take(5)
        .map(|x| {
            let [l, v, h] = [x[0] / x[3], x[1] / x[3], x[2] / x[3]];
            hex(de_lch(l.clamp(0.5, 0.75), (v * 1.25).max(0.09), h))
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        for c in ["#ff6b4a", "#0067c0", "#808080", "#ffffff", "#000000"] {
            let [l, v, h] = lch(read(c).unwrap());
            assert_eq!(hex(de_lch(l, v, h)), c);
        }
        assert!(read("red").is_none() && read("#12345").is_none());
    }

    #[test]
    fn always_readable() {
        for c in [
            "#ff6b4a", "#0067c0", "#ffff00", "#111111", "#ffffff", "#7f7f7f", "#00ff66", "#ff4655",
            "#2b0057", "#f8c8dc",
        ] {
            let p = palette(c).unwrap();
            for (at, n) in [(&p, "light"), (&p["dark"], "dark")] {
                let k = |x: &str| read(at["colors"][x].as_str().unwrap()).unwrap();
                let par = |a: Rgb, b: Rgb, min: f64, q: &str| {
                    assert!(contrast(a, b) >= min, "{c} {n} {q}: {}", contrast(a, b));
                };
                par(k("text"), k("surface"), 7.0, "text");
                par(k("text"), k("raised"), 7.0, "text on card");
                par(k("muted"), k("surface"), 4.5, "off");
                par(k("onAccent"), k("accent"), 4.5, "button");
                par(k("accent"), k("surface"), 1.29, "accent");
                let e = read(at["apps"]["colors"]["accentText"].as_str().unwrap()).unwrap();
                par(e, k("raised"), 4.5, "accent text");
            }
        }
    }
}

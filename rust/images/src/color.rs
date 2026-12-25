//! Primary color of an icon (`nakar image color ICON`): a picture, an `.svg` or the name of one of the icon theme.
//!
//! Reproduces `icon-color.py`:
//! - Exact Pillow bicubic resize to 48x48 (premultiplied RGBA, 22-bit fixed-point
//!   coefficients and truncated un-premultiplication).
//! - RGB->HSV conversion identical to `colorsys.rgb_to_hsv`.
//! - Tie-breaking of `max(buckets, key=score)` by first-insertion order.

use std::path::Path;

use image::RgbaImage;

const PRECISION_BITS: u32 = 22;
const DESTINATION: u32 = 48;

pub fn main(args: &[String]) -> i32 {
    let result = args
        .first()
        .and_then(|p| {
            let path = Path::new(p);
            if path.is_file() {
                calculate_color(path)
            } else {
                calculate_color(&crate::card::search_icon(p)?)
            }
        })
        .unwrap_or_default();
    println!("{result}");
    0
}

pub(crate) fn calculate_color(path: &Path) -> Option<String> {
    let drawn = path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("svg") || e.eq_ignore_ascii_case("svgz"));
    let img = if drawn {
        let (px, w, h) = crate::card::render_svg(path, 64)?;
        RgbaImage::from_raw(w as u32, h as u32, px)?
    } else {
        crate::open_image(path, false)?.to_rgba8()
    };
    if img.width() == 0 || img.height() == 0 {
        return None;
    }
    let small = resize_pillow_bicubic_rgba(&img, DESTINATION, DESTINATION);

    let mut buckets: [Option<[f64; 4]>; 24] = [None; 24];
    let mut order: Vec<usize> = Vec::with_capacity(24);

    for p in small.pixels() {
        let [r, g, b, a] = p.0;
        if a < 140 {
            continue;
        }
        let (h, s, v) = rgb_to_hsv(
            f64::from(r) / 255.0,
            f64::from(g) / 255.0,
            f64::from(b) / 255.0,
        );
        if s < 0.28 || v < 0.22 {
            continue;
        }
        let k = ((h * 24.0) as i32).rem_euclid(24) as usize;
        let w = s * v;
        if let Some(acc) = &mut buckets[k] {
            acc[0] += f64::from(r) * w;
            acc[1] += f64::from(g) * w;
            acc[2] += f64::from(b) * w;
            acc[3] += w;
        } else {
            order.push(k);
            buckets[k] = Some([f64::from(r) * w, f64::from(g) * w, f64::from(b) * w, w]);
        }
    }

    if order.is_empty() {
        return None;
    }

    let score = |k: usize| -> f64 {
        let mut sum = 0.0;
        for d in [-1isize, 0, 1] {
            let idx = (k as isize + d).rem_euclid(24) as usize;
            if let Some(acc) = buckets[idx] {
                sum += acc[3];
            }
        }
        sum
    };

    // On ties the first inserted bucket wins, same as `max(dict, key=...)` in Python.
    let mut best = order[0];
    let mut best_score = score(best);
    for &k in &order[1..] {
        let sc = score(k);
        if sc > best_score {
            best = k;
            best_score = sc;
        }
    }

    let (mut r, mut g, mut b, mut w) = (0.0, 0.0, 0.0, 0.0);
    for d in [-1isize, 0, 1] {
        let idx = (best as isize + d).rem_euclid(24) as usize;
        if let Some(acc) = buckets[idx] {
            r += acc[0];
            g += acc[1];
            b += acc[2];
            w += acc[3];
        }
    }
    if w < 4.0 {
        return None;
    }

    let rr = (r / w).round_ties_even().clamp(0.0, 255.0) as u8;
    let gg = (g / w).round_ties_even().clamp(0.0, 255.0) as u8;
    let bb = (b / w).round_ties_even().clamp(0.0, 255.0) as u8;
    Some(format!("#{rr:02x}{gg:02x}{bb:02x}"))
}

fn rgb_to_hsv(r: f64, g: f64, b: f64) -> (f64, f64, f64) {
    let maxc = r.max(g).max(b);
    let minc = r.min(g).min(b);
    let v = maxc;
    if minc == maxc {
        return (0.0, 0.0, v);
    }
    let delta = maxc - minc;
    let s = delta / maxc;
    let rc = (maxc - r) / delta;
    let gc = (maxc - g) / delta;
    let bc = (maxc - b) / delta;
    let mut h = if r == maxc {
        bc - gc
    } else if g == maxc {
        2.0 + rc - bc
    } else {
        4.0 + gc - rc
    };
    h = (h / 6.0).rem_euclid(1.0);
    (h, s, v)
}

#[inline]
fn bicubic_filter(x: f64) -> f64 {
    let x = x.abs();
    if x < 1.0 {
        // ((a + 2) * x - (a + 3)) * x^2 + 1 with a = -0.5
        ((1.5 * x - 2.5) * x) * x + 1.0
    } else if x < 2.0 {
        // ((a * x - 5a) * x + 8a) * x - 4a with a = -0.5
        ((-0.5 * x + 2.5) * x - 4.0) * x + 2.0
    } else {
        0.0
    }
}

struct Coefs {
    bounds: Vec<(usize, usize)>,
    ksize: usize,
    kk: Vec<i32>,
}

/// Same as `precompute_coeffs` + `normalize_coeffs_8bpc` in Pillow (`Resample.c`).
fn precompute_coefs(in_size: usize, out_size: usize) -> Coefs {
    let scale = in_size as f64 / out_size as f64;
    let filterscale = scale.max(1.0);
    let support = 2.0 * filterscale;
    let ksize = support.ceil() as usize * 2 + 1;

    let mut bounds = Vec::with_capacity(out_size);
    let mut kk_f = vec![0.0f64; out_size * ksize];
    let ss = 1.0 / filterscale;

    for xx in 0..out_size {
        let center = (xx as f64 + 0.5) * scale;
        let xmin = ((center - support + 0.5) as isize).max(0) as usize;
        let xmax = ((center + support + 0.5) as isize).min(in_size as isize) as usize;
        let count = xmax.saturating_sub(xmin);
        bounds.push((xmin, count));

        let k_slice = &mut kk_f[xx * ksize..xx * ksize + count];
        let mut ww = 0.0;
        for (x, slot) in k_slice.iter_mut().enumerate() {
            let w = bicubic_filter(((x + xmin) as f64 - center + 0.5) * ss);
            *slot = w;
            ww += w;
        }
        if ww != 0.0 {
            for slot in k_slice.iter_mut() {
                *slot /= ww;
            }
        }
    }

    let scale_fp = f64::from(1u32 << PRECISION_BITS);
    let mut kk = vec![0i32; out_size * ksize];
    for (dst, &val) in kk.iter_mut().zip(&kk_f) {
        *dst = if val < 0.0 {
            (val * scale_fp - 0.5) as i32
        } else {
            (val * scale_fp + 0.5) as i32
        };
    }

    Coefs { bounds, ksize, kk }
}

#[inline]
fn clip8(v: i64) -> u8 {
    let shifted = v >> PRECISION_BITS;
    if shifted <= 0 {
        0
    } else if shifted >= 255 {
        255
    } else {
        shifted as u8
    }
}

#[inline]
fn premult(c: u8, a: u8) -> u8 {
    let tmp = u32::from(c) * u32::from(a) + 128;
    ((tmp + (tmp >> 8)) >> 8) as u8
}

fn premultiply(img: &RgbaImage) -> Vec<[u8; 4]> {
    img.pixels()
        .map(|p| {
            let [r, g, b, a] = p.0;
            if a == 0 {
                [0, 0, 0, 0]
            } else if a == 255 {
                [r, g, b, 255]
            } else {
                [premult(r, a), premult(g, a), premult(b, a), a]
            }
        })
        .collect()
}

fn un_premultiply(px: &[[u8; 4]], w: u32, h: u32) -> RgbaImage {
    let mut out = RgbaImage::new(w, h);
    for (dst, &[r, g, b, a]) in out.pixels_mut().zip(px) {
        dst.0 = if a == 0 {
            [0, 0, 0, 0]
        } else if a == 255 {
            [r, g, b, 255]
        } else {
            let a32 = u32::from(a);
            [
                ((u32::from(r) * 255) / a32).min(255) as u8,
                ((u32::from(g) * 255) / a32).min(255) as u8,
                ((u32::from(b) * 255) / a32).min(255) as u8,
                a,
            ]
        };
    }
    out
}

pub(crate) fn resize_pillow_bicubic_rgba(img: &RgbaImage, out_w: u32, out_h: u32) -> RgbaImage {
    let in_w = img.width() as usize;
    let in_h = img.height() as usize;
    let ow = out_w as usize;
    let oh = out_h as usize;

    if in_w == ow && in_h == oh {
        return img.clone();
    }

    let mut buf = premultiply(img);
    let mut cur_w = in_w;
    let mut cur_h = in_h;

    if cur_w != ow {
        let coefs = precompute_coefs(cur_w, ow);
        let mut next = vec![[0u8; 4]; cur_h * ow];
        let init = 1i64 << (PRECISION_BITS - 1);
        for y in 0..cur_h {
            let row_in = &buf[y * cur_w..(y + 1) * cur_w];
            let row_out = &mut next[y * ow..(y + 1) * ow];
            for (xx, dst) in row_out.iter_mut().enumerate() {
                let (xmin, count) = coefs.bounds[xx];
                let k = &coefs.kk[xx * coefs.ksize..xx * coefs.ksize + count];
                let (mut s0, mut s1, mut s2, mut s3) = (init, init, init, init);
                for (i, &w) in k.iter().enumerate() {
                    let p = row_in[xmin + i];
                    let wi = i64::from(w);
                    s0 += i64::from(p[0]) * wi;
                    s1 += i64::from(p[1]) * wi;
                    s2 += i64::from(p[2]) * wi;
                    s3 += i64::from(p[3]) * wi;
                }
                *dst = [clip8(s0), clip8(s1), clip8(s2), clip8(s3)];
            }
        }
        buf = next;
        cur_w = ow;
    }

    if cur_h != oh {
        let coefs = precompute_coefs(cur_h, oh);
        let mut next = vec![[0u8; 4]; oh * cur_w];
        let init = 1i64 << (PRECISION_BITS - 1);
        for yy in 0..oh {
            let (ymin, count) = coefs.bounds[yy];
            let k = &coefs.kk[yy * coefs.ksize..yy * coefs.ksize + count];
            let row_out = &mut next[yy * cur_w..(yy + 1) * cur_w];
            for (x, dst) in row_out.iter_mut().enumerate() {
                let (mut s0, mut s1, mut s2, mut s3) = (init, init, init, init);
                for (i, &w) in k.iter().enumerate() {
                    let p = buf[(ymin + i) * cur_w + x];
                    let wi = i64::from(w);
                    s0 += i64::from(p[0]) * wi;
                    s1 += i64::from(p[1]) * wi;
                    s2 += i64::from(p[2]) * wi;
                    s3 += i64::from(p[3]) * wi;
                }
                *dst = [clip8(s0), clip8(s1), clip8(s2), clip8(s3)];
            }
        }
        buf = next;
        cur_h = oh;
    }

    un_premultiply(&buf, cur_w as u32, cur_h as u32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    #[test]
    fn resize_2_x_2_to_1_x_1_matches_pillow() {
        let mut im = RgbaImage::new(2, 2);
        im.put_pixel(0, 0, Rgba([200, 100, 50, 128]));
        im.put_pixel(1, 0, Rgba([10, 20, 30, 0]));
        im.put_pixel(0, 1, Rgba([255, 0, 128, 255]));
        im.put_pixel(1, 1, Rgba([0, 255, 0, 64]));
        let r = resize_pillow_bicubic_rgba(&im, 1, 1);
        assert_eq!(r.get_pixel(0, 0).0, [202, 66, 88, 112]);
    }
}

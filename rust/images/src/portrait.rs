//! Square portrait for the player card (`nakar image portrait CARD OUTPUT.png [x,y,side]`).
//!
//! Reproduces the OpenCV path in `card-avatar.py`:
//! - If `[x,y,side]` is given, crops that manual frame.
//! - Otherwise, computes the saliency map (spectral residual via 2D FFT + color
//!   contrast in CIE Lab) weighted by the portrait prior, dilates the top 10 %
//!   (5x5), picks the strongest connected component, and crops a full-width
//!   square scaled to 256x256 with `INTER_AREA`.
//! - If no clear region exists, crops a centered square; if the image cannot be
//!   read, returns exit code 1 without creating an output file.

use std::f64::consts::PI;
use std::fs;
use std::path::Path;

use image::RgbImage;

use crate::ops;

const SIZE: usize = 256;

pub fn main(args: &[String]) -> i32 {
    let (Some(src_s), Some(out_s)) = (args.first(), args.get(1)) else {
        eprintln!("Usage: nakar image portrait CARD OUTPUT.png [x,y,side]");
        return 1;
    };
    let src = Path::new(src_s);
    let out = Path::new(out_s);

    let frame = match args.get(2).filter(|s| !s.is_empty()) {
        Some(s) => match parse_frame(s) {
            Some(f) => Some(f),
            None => return 1,
        },
        None => None,
    };

    if is_up_to_date(src, out) {
        return 0;
    }

    let Some(img) = crate::open_image(src, true) else {
        return 1;
    };
    let rgb = img.to_rgb8();
    let w = rgb.width() as usize;
    let h = rgb.height() as usize;
    if w == 0 || h == 0 {
        return 1;
    }

    let (x0, y0, side) = if let Some([fx, fy, fside]) = frame {
        let side_f = (w as f64).min(h as f64).min(fside * w as f64);
        let x0 = (fx * w as f64).max(0.0).min(w as f64 - side_f) as usize;
        let y0 = (fy * w as f64).max(0.0).min(h as f64 - side_f) as usize;
        let s = (side_f as usize).max(1).min(w - x0).min(h - y0);
        (x0, y0, s)
    } else {
        calculate_salience_crop(rgb.as_raw(), w, h)
    };

    let mut crop = vec![0u8; side * side * 3];
    for row in 0..side {
        let src_off = ((y0 + row) * w + x0) * 3;
        let dst_off = row * side * 3;
        crop[dst_off..dst_off + side * 3]
            .copy_from_slice(&rgb.as_raw()[src_off..src_off + side * 3]);
    }

    let scaled = ops::resize_area::<3>(&crop, side, side, SIZE, SIZE);
    if save_atomic_png(out, &scaled, SIZE as u32, SIZE as u32).is_err() {
        return 1;
    }
    0
}

fn parse_frame(s: &str) -> Option<[f64; 3]> {
    let parts: Vec<f64> = s
        .split(',')
        .map(|p| p.trim().parse::<f64>().ok())
        .collect::<Option<_>>()?;
    if parts.len() < 3 || parts.iter().any(|v| !v.is_finite()) {
        return None;
    }
    Some([parts[0], parts[1], parts[2]])
}

fn is_up_to_date(src: &Path, out: &Path) -> bool {
    let Ok(m_out) = fs::metadata(out).and_then(|m| m.modified()) else {
        return false;
    };
    let Ok(m_src) = fs::metadata(src).and_then(|m| m.modified()) else {
        return false;
    };
    m_out >= m_src
}

fn save_atomic_png(out: &Path, rgb: &[u8], w: u32, h: u32) -> Result<(), String> {
    if let Some(parent) = out.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let tmp = out.with_file_name(format!(
        "{}.tmp.png",
        out.file_name().unwrap_or_default().to_string_lossy()
    ));
    let img = RgbImage::from_raw(w, h, rgb.to_vec()).ok_or("invalid RGB buffer")?; // untranslated
    img.save_with_format(&tmp, image::ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    fs::rename(&tmp, out).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        e.to_string()
    })
}

pub(crate) fn calculate_salience_crop(rgb: &[u8], w: usize, h: usize) -> (usize, usize, usize) {
    let sw = 128usize;
    let sh = ((h as u64 * sw as u64) / w as u64).max(1) as usize;
    let small = ops::resize_linear::<3>(rgb, w, h, sw, sh);

    // 1. Spectral saliency (residual of the log amplitude spectrum).
    let mut gray = vec![0.0f64; sw * sh];
    for i in 0..sw * sh {
        gray[i] = f64::from(ops::rgb_to_gray(
            small[i * 3],
            small[i * 3 + 1],
            small[i * 3 + 2],
        ));
    }
    let mut spec = fft2_real(&gray, sw, sh);
    let mut amp = vec![0.0f64; sw * sh];
    let mut phase = vec![0.0f64; sw * sh];
    for i in 0..sw * sh {
        let (re, im) = spec[i];
        amp[i] = (re.hypot(im) + 1e-9).ln();
        phase[i] = im.atan2(re);
    }
    let amp_blur = ops::box_blur_3x3(&amp, sw, sh);
    for i in 0..sw * sh {
        let mag = (amp[i] - amp_blur[i]).exp();
        let (without_p, cos_p) = phase[i].sin_cos();
        spec[i] = (mag * cos_p, mag * without_p);
    }
    let inv = ifft2(&spec, sw, sh);
    let salt_raw: Vec<f64> = inv.iter().map(|&(re, im)| re * re + im * im).collect();
    let salt = ops::gaussian_blur(&salt_raw, sw, sh, 3.0);

    // 2. Color contrast relative to the CIE Lab mean.
    let mut labs = Vec::with_capacity(sw * sh);
    let (mut ml, mut ma, mut mb) = (0.0, 0.0, 0.0);
    for i in 0..sw * sh {
        let l = ops::rgb_a_lab_opencv(small[i * 3], small[i * 3 + 1], small[i * 3 + 2]);
        ml += l[0];
        ma += l[1];
        mb += l[2];
        labs.push(l);
    }
    let n_px = (sw * sh) as f64;
    ml /= n_px;
    ma /= n_px;
    mb /= n_px;
    let dist: Vec<f64> = labs
        .iter()
        .map(|l| ((l[0] - ml).powi(2) + (l[1] - ma).powi(2) + (l[2] - mb).powi(2)).sqrt())
        .collect();
    let pop = ops::gaussian_blur(&dist, sw, sh, 4.0);

    // 3. Combination with portrait prior.
    let salt_max = salt.iter().copied().fold(0.0f64, f64::max);
    let salt_div = if salt_max == 0.0 { 1.0 } else { salt_max };
    let pop_max = pop.iter().copied().fold(0.0f64, f64::max);
    let pop_div = if pop_max == 0.0 { 1.0 } else { pop_max };

    let mut s = vec![0.0f64; sw * sh];
    for y in 0..sh {
        let dy = y as f64 / sh as f64 - 0.4;
        let py = -(dy * dy) / (2.0 * 0.25 * 0.25);
        for x in 0..sw {
            let dx = x as f64 / sw as f64 - 0.5;
            let prior = (-(dx * dx) / (2.0 * 0.18 * 0.18) + py).exp();
            let idx = y * sw + x;
            s[idx] = (salt[idx] / salt_div + pop[idx] / pop_div) * prior;
        }
    }

    // 4. Quantile 0.90, 5x5 dilation, and connected components (8-connected).
    let q90 = quantile(&s, 0.90);
    let mask_raw: Vec<bool> = s.iter().map(|&v| v >= q90).collect();
    let mask = dilate_5_x_5(&mask_raw, sw, sh);
    let (labels, stats) = connected_components_8(&mask, sw, sh);

    let side = w.min(h);
    if stats.is_empty() {
        // No clear region: reasonable centered crop.
        return ((w - side) / 2, (h - side) / 2, side);
    }

    let mut sums = vec![0.0f64; stats.len()];
    for (idx, &lab) in labels.iter().enumerate() {
        if lab > 0 {
            sums[lab - 1] += s[idx];
        }
    }
    let mut best = 0usize;
    for i in 1..sums.len() {
        if sums[i] > sums[best] {
            best = i;
        }
    }
    let target = best + 1;
    let (mut sum_xs, mut sum_s) = (0.0, 0.0);
    for y in 0..sh {
        for x in 0..sw {
            let idx = y * sw + x;
            if labels[idx] == target {
                sum_xs += x as f64 * s[idx];
                sum_s += s[idx];
            }
        }
    }
    if sum_s <= 0.0 {
        return ((w - side) / 2, (h - side) / 2, side);
    }

    let (top, bbox_h) = stats[best];
    let cx = (sum_xs / sum_s) * (w as f64) / (sw as f64);
    let cy = (top as f64 + bbox_h as f64 * 0.4) * (h as f64) / (sh as f64);

    let x0 = (cx - side as f64 / 2.0).max(0.0).min((w - side) as f64) as usize;
    let y0 = (cy - side as f64 / 2.0).max(0.0).min((h - side) as f64) as usize;
    (x0, y0, side)
}

fn quantile(data: &[f64], q: f64) -> f64 {
    if data.is_empty() {
        return 0.0;
    }
    let mut ord = data.to_vec();
    ord.sort_by(f64::total_cmp);
    let pos = q * (ord.len() - 1) as f64;
    let lo = pos.floor() as usize;
    let hi = (lo + 1).min(ord.len() - 1);
    let frac = pos - lo as f64;
    ord[lo] * (1.0 - frac) + ord[hi] * frac
}

fn dilate_5_x_5(mask: &[bool], w: usize, h: usize) -> Vec<bool> {
    let mut out = vec![false; w * h];
    for y in 0..h {
        let y0 = y.saturating_sub(2);
        let y1 = (y + 2).min(h - 1);
        for x in 0..w {
            let x0 = x.saturating_sub(2);
            let x1 = (x + 2).min(w - 1);
            'search: for yy in y0..=y1 {
                for xx in x0..=x1 {
                    if mask[yy * w + xx] {
                        out[y * w + x] = true;
                        break 'search;
                    }
                }
            }
        }
    }
    out
}

/// 8-connected components. Returns `(labels_1_based, [(top, height)])`.
fn connected_components_8(mask: &[bool], w: usize, h: usize) -> (Vec<usize>, Vec<(usize, usize)>) {
    let mut labels = vec![0usize; w * h];
    let mut stats = Vec::new();
    let mut stack = Vec::new();

    for y in 0..h {
        for x in 0..w {
            let idx = y * w + x;
            if !mask[idx] || labels[idx] != 0 {
                continue;
            }
            let id = stats.len() + 1;
            labels[idx] = id;
            stack.push((x, y));
            let (mut min_y, mut max_y) = (y, y);

            while let Some((cx, cy)) = stack.pop() {
                if cy < min_y {
                    min_y = cy;
                }
                if cy > max_y {
                    max_y = cy;
                }
                let y0 = cy.saturating_sub(1);
                let y1 = (cy + 1).min(h - 1);
                let x0 = cx.saturating_sub(1);
                let x1 = (cx + 1).min(w - 1);
                for ny in y0..=y1 {
                    for nx in x0..=x1 {
                        let ni = ny * w + nx;
                        if mask[ni] && labels[ni] == 0 {
                            labels[ni] = id;
                            stack.push((nx, ny));
                        }
                    }
                }
            }
            stats.push((min_y, max_y - min_y + 1));
        }
    }
    (labels, stats)
}

// ---- Exact 1D/2D FFT (radix-2 Cooley-Tukey + Bluestein for arbitrary sizes) ----

fn fft_radix2(buf: &mut [(f64, f64)], inverse: bool) {
    let n = buf.len();
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            buf.swap(i, j);
        }
    }
    let sign = if inverse { 1.0 } else { -1.0 };
    let mut len = 2usize;
    while len <= n {
        let ang = sign * 2.0 * PI / len as f64;
        let (wlen_i, wlen_r) = ang.sin_cos();
        for start in (0..n).step_by(len) {
            let (mut wr, mut wi) = (1.0, 0.0);
            let half = len / 2;
            for k in 0..half {
                let u = buf[start + k];
                let v = buf[start + k + half];
                let vr = v.0 * wr - v.1 * wi;
                let vi = v.0 * wi + v.1 * wr;
                buf[start + k] = (u.0 + vr, u.1 + vi);
                buf[start + k + half] = (u.0 - vr, u.1 - vi);
                let nwr = wr * wlen_r - wi * wlen_i;
                wi = wr * wlen_i + wi * wlen_r;
                wr = nwr;
            }
        }
        len <<= 1;
    }
    if inverse {
        let inv_n = 1.0 / n as f64;
        for c in buf.iter_mut() {
            c.0 *= inv_n;
            c.1 *= inv_n;
        }
    }
}

fn fft_1d(input: &[(f64, f64)], inverse: bool) -> Vec<(f64, f64)> {
    let n = input.len();
    if n <= 1 {
        return input.to_vec();
    }
    if n.is_power_of_two() {
        let mut out = input.to_vec();
        fft_radix2(&mut out, inverse);
        return out;
    }

    // Bluestein algorithm: reduces any N to a power-of-2 convolution.
    let m = (2 * n - 1).next_power_of_two();
    let sign = if inverse { 1.0 } else { -1.0 };
    let mut chirp = Vec::with_capacity(n);
    for k in 0..n {
        let ang = sign * PI * ((k * k) % (2 * n)) as f64 / n as f64;
        let (si, co) = ang.sin_cos();
        chirp.push((co, si));
    }

    let mut a = vec![(0.0, 0.0); m];
    let mut b = vec![(0.0, 0.0); m];
    for k in 0..n {
        let (xr, xi) = input[k];
        let (cr, ci) = chirp[k];
        a[k] = (xr * cr - xi * ci, xr * ci + xi * cr);
        b[k] = (cr, -ci);
        if k > 0 {
            b[m - k] = (cr, -ci);
        }
    }

    fft_radix2(&mut a, false);
    fft_radix2(&mut b, false);
    for i in 0..m {
        let (ar, ai) = a[i];
        let (br, bi) = b[i];
        a[i] = (ar * br - ai * bi, ar * bi + ai * br);
    }
    fft_radix2(&mut a, true);

    let norm = if inverse { 1.0 / n as f64 } else { 1.0 };
    let mut out = Vec::with_capacity(n);
    for k in 0..n {
        let (ar, ai) = a[k];
        let (cr, ci) = chirp[k];
        out.push(((ar * cr - ai * ci) * norm, (ar * ci + ai * cr) * norm));
    }
    out
}

fn fft2_real(data: &[f64], w: usize, h: usize) -> Vec<(f64, f64)> {
    let mut tmp = vec![(0.0, 0.0); w * h];
    let mut row = vec![(0.0, 0.0); w];
    for y in 0..h {
        for x in 0..w {
            row[x] = (data[y * w + x], 0.0);
        }
        let res = fft_1d(&row, false);
        tmp[y * w..(y + 1) * w].copy_from_slice(&res);
    }
    let mut out = vec![(0.0, 0.0); w * h];
    let mut col = vec![(0.0, 0.0); h];
    for x in 0..w {
        for y in 0..h {
            col[y] = tmp[y * w + x];
        }
        let res = fft_1d(&col, false);
        for y in 0..h {
            out[y * w + x] = res[y];
        }
    }
    out
}

fn ifft2(data: &[(f64, f64)], w: usize, h: usize) -> Vec<(f64, f64)> {
    let mut tmp = vec![(0.0, 0.0); w * h];
    for y in 0..h {
        let res = fft_1d(&data[y * w..(y + 1) * w], true);
        tmp[y * w..(y + 1) * w].copy_from_slice(&res);
    }
    let mut out = vec![(0.0, 0.0); w * h];
    let mut col = vec![(0.0, 0.0); h];
    for x in 0..w {
        for y in 0..h {
            col[y] = tmp[y * w + x];
        }
        let res = fft_1d(&col, true);
        for y in 0..h {
            out[y * w + x] = res[y];
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fft_1_d_non_power_of_two_is_invertible() {
        let orig: Vec<(f64, f64)> = (0..13).map(|i| (i as f64 * 0.5, 0.0)).collect();
        let f = fft_1d(&orig, false);
        let inv = fft_1d(&f, true);
        for (a, b) in orig.iter().zip(&inv) {
            assert!((a.0 - b.0).abs() < 1e-9);
            assert!((a.1 - b.1).abs() < 1e-9);
        }
    }
}

//! Shared image operations faithful to OpenCV semantics (`INTER_AREA`,
//! `INTER_LINEAR`, `INTER_CUBIC`, `BORDER_REFLECT_101` blurs, Lab, and HSV).

/// Converts an RGB pixel to integer luminance like `cv2.COLOR_BGR2GRAY`.
#[inline]
pub(crate) fn rgb_to_gray(r: u8, g: u8, b: u8) -> u8 {
    // Standard OpenCV coefficients (BT.601): 0.299 R + 0.587 G + 0.114 B.
    ((4899 * u32::from(r) + 9617 * u32::from(g) + 1868 * u32::from(b) + 8192) >> 14).min(255) as u8
}

/// Reflected index equivalent to OpenCV `BORDER_REFLECT_101` (`dcb|abcd|cba`).
#[inline]
pub(crate) fn reflect101(mut i: isize, n: usize) -> usize {
    if n <= 1 {
        return 0;
    }
    let last = n as isize - 1;
    while i < 0 || i > last {
        if i < 0 {
            i = -i;
        }
        if i > last {
            i = 2 * last - i;
        }
    }
    i as usize
}

/// Resizes a multi-channel image (`C` bytes per pixel) with `INTER_AREA`
/// (exact area-weighted average, equivalent to `cv2.INTER_AREA` when downscaling).
/// If any dimension grows, uses bilinear interpolation like OpenCV.
pub(crate) fn resize_area<const C: usize>(
    src: &[u8],
    sw: usize,
    sh: usize,
    dw: usize,
    dh: usize,
) -> Vec<u8> {
    if sw == dw && sh == dh {
        return src.to_vec();
    }
    if dw > sw || dh > sh {
        return resize_linear::<C>(src, sw, sh, dw, dh);
    }

    let scale_x = sw as f64 / dw as f64;
    let scale_y = sh as f64 / dh as f64;

    // Precompute horizontal intervals and weights.
    let mut x_tabs: Vec<Vec<(usize, f64)>> = Vec::with_capacity(dw);
    for dx in 0..dw {
        let fx0 = dx as f64 * scale_x;
        let fx1 = (dx + 1) as f64 * scale_x;
        let ix0 = fx0.floor() as usize;
        let ix1 = (fx1.ceil() as usize).min(sw);
        let mut row = Vec::with_capacity(ix1.saturating_sub(ix0));
        for sx in ix0..ix1 {
            let lo = (sx as f64).max(fx0);
            let hi = ((sx + 1) as f64).min(fx1);
            let w = (hi - lo) / scale_x;
            if w > 0.0 {
                row.push((sx, w));
            }
        }
        x_tabs.push(row);
    }

    // Horizontal pass in f64 for exact precision.
    let mut tmp = vec![0.0f64; sh * dw * C];
    for sy in 0..sh {
        let row_in = &src[sy * sw * C..(sy + 1) * sw * C];
        let row_out = &mut tmp[sy * dw * C..(sy + 1) * dw * C];
        for (dx, tab) in x_tabs.iter().enumerate() {
            let mut acc = [0.0f64; C];
            for &(sx, w) in tab {
                let p = &row_in[sx * C..(sx + 1) * C];
                for c in 0..C {
                    acc[c] += f64::from(p[c]) * w;
                }
            }
            for c in 0..C {
                row_out[dx * C + c] = acc[c];
            }
        }
    }

    // Pasada vertical.
    let mut out = vec![0u8; dh * dw * C];
    for dy in 0..dh {
        let fy0 = dy as f64 * scale_y;
        let fy1 = (dy + 1) as f64 * scale_y;
        let iy0 = fy0.floor() as usize;
        let iy1 = (fy1.ceil() as usize).min(sh);
        let row_out = &mut out[dy * dw * C..(dy + 1) * dw * C];
        for dx in 0..dw {
            let mut acc = [0.0f64; C];
            for sy in iy0..iy1 {
                let lo = (sy as f64).max(fy0);
                let hi = ((sy + 1) as f64).min(fy1);
                let w = (hi - lo) / scale_y;
                if w > 0.0 {
                    let p = &tmp[(sy * dw + dx) * C..(sy * dw + dx + 1) * C];
                    for c in 0..C {
                        acc[c] += p[c] * w;
                    }
                }
            }
            for c in 0..C {
                row_out[dx * C + c] = acc[c].round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    out
}

/// Resizes with bilinear interpolation (`cv2.INTER_LINEAR`).
pub(crate) fn resize_linear<const C: usize>(
    src: &[u8],
    sw: usize,
    sh: usize,
    dw: usize,
    dh: usize,
) -> Vec<u8> {
    if sw == dw && sh == dh {
        return src.to_vec();
    }
    let scale_x = sw as f64 / dw as f64;
    let scale_y = sh as f64 / dh as f64;
    let mut out = vec![0u8; dw * dh * C];

    for dy in 0..dh {
        let fy = (dy as f64 + 0.5) * scale_y - 0.5;
        let y0 = (fy.floor() as isize).clamp(0, sh as isize - 1) as usize;
        let y1 = (y0 + 1).min(sh - 1);
        let wy = (fy - fy.floor()).clamp(0.0, 1.0);
        let wy = if fy < 0.0 { 0.0 } else { wy };

        for dx in 0..dw {
            let fx = (dx as f64 + 0.5) * scale_x - 0.5;
            let x0 = (fx.floor() as isize).clamp(0, sw as isize - 1) as usize;
            let x1 = (x0 + 1).min(sw - 1);
            let wx = if fx < 0.0 {
                0.0
            } else {
                (fx - fx.floor()).clamp(0.0, 1.0)
            };

            let p00 = &src[(y0 * sw + x0) * C..];
            let p10 = &src[(y0 * sw + x1) * C..];
            let p01 = &src[(y1 * sw + x0) * C..];
            let p11 = &src[(y1 * sw + x1) * C..];
            let dst = &mut out[(dy * dw + dx) * C..];
            for c in 0..C {
                let top = f64::from(p00[c]) * (1.0 - wx) + f64::from(p10[c]) * wx;
                let bot = f64::from(p01[c]) * (1.0 - wx) + f64::from(p11[c]) * wx;
                dst[c] = (top * (1.0 - wy) + bot * wy).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    out
}

/// Resizes with OpenCV bicubic interpolation (`cv2.INTER_CUBIC`, `a = -0.75`).
pub(crate) fn resize_cubic<const C: usize>(
    src: &[u8],
    sw: usize,
    sh: usize,
    dw: usize,
    dh: usize,
) -> Vec<u8> {
    if sw == dw && sh == dh {
        return src.to_vec();
    }
    #[inline]
    fn coefs_cubic(x: f64) -> [f64; 4] {
        const A: f64 = -0.75;
        let c0 = ((A * (x + 1.0) - 5.0 * A) * (x + 1.0) + 8.0 * A) * (x + 1.0) - 4.0 * A;
        let c1 = ((A + 2.0) * x - (A + 3.0)) * x * x + 1.0;
        let c2 = ((A + 2.0) * (1.0 - x) - (A + 3.0)) * (1.0 - x) * (1.0 - x) + 1.0;
        let c3 = 1.0 - c0 - c1 - c2;
        [c0, c1, c2, c3]
    }

    let scale_x = sw as f64 / dw as f64;
    let scale_y = sh as f64 / dh as f64;

    // Pasada horizontal.
    let mut tmp = vec![0.0f64; sh * dw * C];
    let mut x_info = Vec::with_capacity(dw);
    for dx in 0..dw {
        let fx = (dx as f64 + 0.5) * scale_x - 0.5;
        let ix = fx.floor() as isize;
        let frac = fx - ix as f64;
        let idx = [
            (ix - 1).clamp(0, sw as isize - 1) as usize,
            ix.clamp(0, sw as isize - 1) as usize,
            (ix + 1).clamp(0, sw as isize - 1) as usize,
            (ix + 2).clamp(0, sw as isize - 1) as usize,
        ];
        x_info.push((idx, coefs_cubic(frac)));
    }
    for sy in 0..sh {
        let row_in = &src[sy * sw * C..(sy + 1) * sw * C];
        let row_out = &mut tmp[sy * dw * C..(sy + 1) * dw * C];
        for (dx, (idx, w)) in x_info.iter().enumerate() {
            for c in 0..C {
                row_out[dx * C + c] = f64::from(row_in[idx[0] * C + c]) * w[0]
                    + f64::from(row_in[idx[1] * C + c]) * w[1]
                    + f64::from(row_in[idx[2] * C + c]) * w[2]
                    + f64::from(row_in[idx[3] * C + c]) * w[3];
            }
        }
    }

    // Pasada vertical.
    let mut out = vec![0u8; dh * dw * C];
    for dy in 0..dh {
        let fy = (dy as f64 + 0.5) * scale_y - 0.5;
        let iy = fy.floor() as isize;
        let frac = fy - iy as f64;
        let idx = [
            (iy - 1).clamp(0, sh as isize - 1) as usize,
            iy.clamp(0, sh as isize - 1) as usize,
            (iy + 1).clamp(0, sh as isize - 1) as usize,
            (iy + 2).clamp(0, sh as isize - 1) as usize,
        ];
        let w = coefs_cubic(frac);
        let row_out = &mut out[dy * dw * C..(dy + 1) * dw * C];
        for dx in 0..dw {
            for c in 0..C {
                let v = tmp[(idx[0] * dw + dx) * C + c] * w[0]
                    + tmp[(idx[1] * dw + dx) * C + c] * w[1]
                    + tmp[(idx[2] * dw + dx) * C + c] * w[2]
                    + tmp[(idx[3] * dw + dx) * C + c] * w[3];
                row_out[dx * C + c] = v.round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    out
}

/// 3x3 box blur with `BORDER_REFLECT_101` (`cv2.blur(src, (3, 3))`).
pub(crate) fn box_blur_3x3(src: &[f64], w: usize, h: usize) -> Vec<f64> {
    let mut tmp = vec![0.0f64; w * h];
    for y in 0..h {
        let row = &src[y * w..(y + 1) * w];
        let dst = &mut tmp[y * w..(y + 1) * w];
        for x in 0..w {
            let xm = reflect101(x as isize - 1, w);
            let xp = reflect101(x as isize + 1, w);
            dst[x] = (row[xm] + row[x] + row[xp]) / 3.0;
        }
    }
    let mut out = vec![0.0f64; w * h];
    for y in 0..h {
        let ym = reflect101(y as isize - 1, h);
        let yp = reflect101(y as isize + 1, h);
        for x in 0..w {
            out[y * w + x] = (tmp[ym * w + x] + tmp[y * w + x] + tmp[yp * w + x]) / 3.0;
        }
    }
    out
}

/// Separable Gaussian blur with `BORDER_REFLECT_101`, matching `cv2.GaussianBlur(src, (0, 0), sigma)`.
pub(crate) fn gaussian_blur(src: &[f64], w: usize, h: usize, sigma: f64) -> Vec<f64> {
    // OpenCV: for float/double uses `cvRound(sigma * 4 * 2 + 1) | 1`.
    let ksize = ((sigma * 8.0 + 1.0).round() as usize) | 1;
    let half = (ksize / 2) as isize;
    let mut kernel = Vec::with_capacity(ksize);
    let mut sum = 0.0;
    for i in -half..=half {
        let v = (-(i * i) as f64 / (2.0 * sigma * sigma)).exp();
        kernel.push(v);
        sum += v;
    }
    for v in &mut kernel {
        *v /= sum;
    }

    let mut tmp = vec![0.0f64; w * h];
    for y in 0..h {
        let row = &src[y * w..(y + 1) * w];
        let dst = &mut tmp[y * w..(y + 1) * w];
        for (x, slot) in dst.iter_mut().enumerate() {
            let mut acc = 0.0;
            for (ki, &kv) in kernel.iter().enumerate() {
                let sx = reflect101(x as isize + ki as isize - half, w);
                acc += row[sx] * kv;
            }
            *slot = acc;
        }
    }

    let mut out = vec![0.0f64; w * h];
    for y in 0..h {
        for x in 0..w {
            let mut acc = 0.0;
            for (ki, &kv) in kernel.iter().enumerate() {
                let sy = reflect101(y as isize + ki as isize - half, h);
                acc += tmp[sy * w + x] * kv;
            }
            out[y * w + x] = acc;
        }
    }
    out
}

/// sRGB (8-bit) -> CIE Lab conversion encoded as OpenCV `CV_8UC3` (`COLOR_BGR2LAB`).
pub(crate) fn rgb_a_lab_opencv(r: u8, g: u8, b: u8) -> [f64; 3] {
    #[inline]
    fn inv_gamma(c: u8) -> f64 {
        let v = f64::from(c) / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    }
    #[inline]
    fn f_lab(t: f64) -> f64 {
        if t > 0.008856 {
            t.cbrt()
        } else {
            7.787 * t + 16.0 / 116.0
        }
    }

    let rl = inv_gamma(r);
    let gl = inv_gamma(g);
    let bl = inv_gamma(b);

    // OpenCV sRGB -> XYZ D65 matrix (normalized by Xn=0.950456, Yn=1.0, Zn=1.088754).
    let x = (0.412453 * rl + 0.357580 * gl + 0.180423 * bl) / 0.950456;
    let y = 0.212671 * rl + 0.715160 * gl + 0.072169 * bl;
    let z = (0.019334 * rl + 0.119193 * gl + 0.950227 * bl) / 1.088754;

    let fx = f_lab(x);
    let fy = f_lab(y);
    let fz = f_lab(z);

    let l = if y > 0.008856 {
        116.0 * fy - 16.0
    } else {
        903.3 * y
    };
    let a = 500.0 * (fx - fy);
    let bb = 200.0 * (fy - fz);

    // OpenCV 8-bit quantization (`CV_8UC3`) before `.astype(np.float32)`.
    let l8 = (l * 255.0 / 100.0).round().clamp(0.0, 255.0);
    let a8 = (a + 128.0).round().clamp(0.0, 255.0);
    let b8 = (bb + 128.0).round().clamp(0.0, 255.0);
    [l8, a8, b8]
}

/// BGR (`f32` in `0..1`) -> OpenCV HSV conversion (`H` in `0..360`, `S` and `V` in `0..1`).
pub(crate) fn bgr_a_hsv_f32(bgr: [f32; 3]) -> [f32; 3] {
    let (b, g, r) = (bgr[0], bgr[1], bgr[2]);
    let vmax = r.max(g).max(b);
    let vmin = r.min(g).min(b);
    let diff = vmax - vmin;
    let s = if vmax != 0.0 { diff / vmax } else { 0.0 };
    let mut h = if diff == 0.0 {
        0.0
    } else if vmax == r {
        60.0 * (g - b) / diff
    } else if vmax == g {
        120.0 + 60.0 * (b - r) / diff
    } else {
        240.0 + 60.0 * (r - g) / diff
    };
    if h < 0.0 {
        h += 360.0;
    }
    [h, s, vmax]
}

/// OpenCV HSV (`H` in `0..360`, `S` and `V` in `0..1`) -> BGR (`f32` in `0..1`).
pub(crate) fn hsv_a_bgr_f32(hsv: [f32; 3]) -> [f32; 3] {
    let h = hsv[0].rem_euclid(360.0);
    let s = hsv[1];
    let v = hsv[2];
    let c = v * s;
    let h60 = h / 60.0;
    let x = c * (1.0 - (h60 % 2.0 - 1.0).abs());
    let m = v - c;
    let (r, g, b) = match h60.floor() as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    [b + m, g + m, r + m]
}

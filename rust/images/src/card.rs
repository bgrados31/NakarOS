//! Player card for an application (`nakar image card ICON OUTPUT [SCENE|all] --scenes DIR`).
//!
//! Reproduces `app-card.py` single-threaded with no external processes:
//! - Theme icon lookup (`qt6ct.conf`, then `[Icons] Theme=` in `kdeglobals`),
//!   inheritance in `index.theme`, user roots + `/usr/share/icons` + `$XDG_DATA_DIRS/icons`
//!   and `pixmaps`.
//! - SVG/SVGZ rendering with `resvg` 0.50 (no system fonts).
//! - Deterministic sampling equivalent to `np.random.default_rng(0).choice(..., replace=False)`
//!   and OpenCV `k-means++` (3 attempts, `RNG(0xffffffff)`).
//! - Gradient map over gray scenes and atomic write (`.tmp.png` + `rename`).

use std::collections::{HashSet, VecDeque};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use image::RgbImage;

use crate::ops;

const W: usize = 464;
const H: usize = 1136;
const ICON_SIZE: usize = 512;

pub fn main(args: &[String]) -> i32 {
    let mut pos: Vec<&str> = Vec::new();
    let mut dir_scenes: Option<PathBuf> = None;

    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        if a == "--scenes" {
            let Some(val) = args.get(i + 1) else {
                return 1;
            };
            dir_scenes = Some(PathBuf::from(val));
            i += 2;
        } else if let Some(val) = a.strip_prefix("--scenes=") {
            dir_scenes = Some(PathBuf::from(val));
            i += 1;
        } else {
            pos.push(a);
            i += 1;
        }
    }

    let (Some(icon_arg), Some(output_arg)) = (pos.first().copied(), pos.get(1).copied()) else {
        eprintln!("Usage: nakar image card ICON OUTPUT [SCENE|all] --scenes FOLDER");
        return 1;
    };
    let Some(scenes_folder) = dir_scenes else {
        eprintln!("Missing --scenes FOLDER");
        return 1;
    };

    let Some(src) = search_icon(icon_arg) else {
        return 2;
    };

    let scenes = list_scenes(&scenes_folder);
    if scenes.is_empty() {
        return 1;
    }

    let arg_scene = pos.get(2).copied();
    let jobs: Vec<(usize, PathBuf)> = match arg_scene {
        Some("all") => (0..scenes.len())
            .map(|n| {
                (
                    n,
                    PathBuf::from(output_arg.replacen("%d", &n.to_string(), 1)),
                )
            })
            .collect(),
        Some(s) => match s.parse::<usize>() {
            Ok(n) => vec![(n, PathBuf::from(output_arg))],
            Err(_) => return 1,
        },
        None => {
            let base = Path::new(icon_arg)
                .file_name()
                .map(|n| n.as_encoded_bytes())
                .unwrap_or_else(|| icon_arg.as_bytes());
            vec![(crc32_ieee(base) as usize, PathBuf::from(output_arg))]
        }
    };

    let pendings: Vec<(usize, PathBuf)> = jobs
        .into_iter()
        .filter(|(n, out)| !is_up_to_date(out, &src, &scenes[*n % scenes.len()]))
        .collect();
    if pendings.is_empty() {
        return 0;
    }

    if let Some(parent) = pendings[0].1.parent()
        && !parent.as_os_str().is_empty()
        && fs::create_dir_all(parent).is_err()
    {
        return 1;
    }

    let Some(icon_bgra) = load_icon(&src, ICON_SIZE) else {
        return 1;
    };
    let accent = palette(&icon_bgra);
    let lut = build_lut(accent);

    for (n, out) in pendings {
        if let Some(parent) = out.parent()
            && !parent.as_os_str().is_empty()
            && fs::create_dir_all(parent).is_err()
        {
            return 1;
        }
        let scene = &scenes[n % scenes.len()];
        if generate_card(scene, &lut, &out).is_err() {
            return 1;
        }
    }
    0
}

fn is_up_to_date(out: &Path, icon: &Path, scene: &Path) -> bool {
    let Ok(m_out) = fs::metadata(out).and_then(|m| m.modified()) else {
        return false;
    };
    let Ok(m_ico) = fs::metadata(icon).and_then(|m| m.modified()) else {
        return false;
    };
    let Ok(m_esc) = fs::metadata(scene).and_then(|m| m.modified()) else {
        return false;
    };
    m_out >= m_ico && m_out >= m_esc
}

fn list_scenes(folder: &Path) -> Vec<PathBuf> {
    let Ok(inputs) = fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut out: Vec<PathBuf> = inputs
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.is_file()
                && p.extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| e.eq_ignore_ascii_case("jpg"))
        })
        .collect();
    out.sort();
    out
}

// ---- Icon lookup (original order + $XDG_DATA_DIRS/icons and pixmaps) ----

pub(crate) fn search_icon(name: &str) -> Option<PathBuf> {
    let direct = Path::new(name);
    if direct.is_file() {
        return Some(direct.to_path_buf());
    }

    let theme = detect_icons_theme();
    let roots = icons_roots();
    let string = resolve_theme_chain(&theme, &roots);

    for t in &string {
        for r in &roots {
            let base = r.join(t);
            if !base.is_dir() {
                continue;
            }
            let mut hits = Vec::new();
            search_recursive(&base, name, &mut hits);
            if !hits.is_empty() {
                hits.sort();
                return hits.into_iter().max_by_key(|p| icon_range(p));
            }
        }
    }

    let mut pixmaps = vec![PathBuf::from("/usr/share/pixmaps")];
    for dir in xdg_data_dirs() {
        let p = dir.join("pixmaps");
        if !pixmaps.contains(&p) {
            pixmaps.push(p);
        }
    }
    for dir in pixmaps {
        for ext in ["svg", "png"] {
            let cand = dir.join(format!("{name}.{ext}"));
            if cand.exists() {
                return Some(cand);
            }
        }
    }
    None
}

fn dir_config() -> Option<PathBuf> {
    if let Some(xdg) = env::var_os("XDG_CONFIG_HOME").filter(|v| !v.is_empty()) {
        return Some(PathBuf::from(xdg));
    }
    env::var_os("HOME")
        .filter(|v| !v.is_empty())
        .map(|h| PathBuf::from(h).join(".config"))
}

fn detect_icons_theme() -> String {
    if let Some(cfg) = dir_config() {
        if let Ok(text) = fs::read_to_string(cfg.join("qt6ct/qt6ct.conf")) {
            let mut theme = None;
            for line in text.lines() {
                if let Some(val) = line.strip_prefix("icon_theme=") {
                    let v = val.trim();
                    if !v.is_empty() {
                        theme = Some(v.to_string());
                    }
                }
            }
            if let Some(t) = theme {
                return t;
            }
        }
        if let Ok(text) = fs::read_to_string(cfg.join("kdeglobals")) {
            let mut en_icons = false;
            for line in text.lines() {
                let l = line.trim();
                if l.starts_with('[') && l.ends_with(']') {
                    en_icons = l == "[Icons]";
                    continue;
                }
                if en_icons
                    && let Some(val) = l.strip_prefix("Theme=")
                    && !val.trim().is_empty()
                {
                    return val.trim().to_string();
                }
            }
        }
    }
    "hicolor".to_string()
}

fn xdg_data_dirs() -> Vec<PathBuf> {
    let raw = env::var("XDG_DATA_DIRS").unwrap_or_default();
    raw.split(':')
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .collect()
}

fn icons_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Some(home) = env::var_os("HOME").filter(|v| !v.is_empty()) {
        roots.push(PathBuf::from(home).join(".local/share/icons"));
    }
    roots.push(PathBuf::from("/usr/share/icons"));
    for dir in xdg_data_dirs() {
        let p = dir.join("icons");
        if !roots.contains(&p) {
            roots.push(p);
        }
    }
    roots
}

fn resolve_theme_chain(theme: &str, roots: &[PathBuf]) -> Vec<String> {
    let mut chain = Vec::new();
    let mut all = VecDeque::new();
    all.push_back(theme.to_string());

    while let Some(t) = all.pop_front() {
        if chain.contains(&t) {
            continue;
        }
        chain.push(t.clone());
        for r in roots {
            let idx = r.join(&t).join("index.theme");
            if let Ok(text) = fs::read_to_string(&idx) {
                for parent in read_inherits(&text) {
                    all.push_back(parent);
                }
                break;
            }
        }
    }
    if !chain.iter().any(|t| t == "hicolor") {
        chain.push("hicolor".to_string());
    }
    chain
}

fn read_inherits(text: &str) -> Vec<String> {
    let mut in_theme = false;
    for line in text.lines() {
        let l = line.trim();
        if l.starts_with('[') && l.ends_with(']') {
            in_theme = l == "[Icon Theme]"; // untranslated
            continue;
        }
        if in_theme && let Some(val) = l.strip_prefix("Inherits=") {
            return val
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
        }
    }
    Vec::new()
}

fn search_recursive(dir: &Path, name: &str, out: &mut Vec<PathBuf>) {
    let Ok(inputs) = fs::read_dir(dir) else {
        return;
    };
    let svg = format!("{name}.svg");
    let png = format!("{name}.png");
    for input in inputs.flatten() {
        let path = input.path();
        if path.is_dir() {
            search_recursive(&path, name, out);
            continue;
        }
        let fname = input.file_name().to_string_lossy().into_owned();
        if (fname == svg || fname == png) && !path.to_string_lossy().contains("symbolic") {
            out.push(path);
        }
    }
}

fn icon_range(path: &Path) -> u32 {
    let s = path.to_string_lossy();
    if s.ends_with(".svg") {
        return 10_000;
    }
    for comp in s.split('/') {
        if let Some((a, _)) = comp.split_once('x')
            && let Ok(n) = a.parse::<u32>()
        {
            return n;
        }
        if let Ok(n) = comp.parse::<u32>() {
            return n;
        }
    }
    1
}

// ---- Icon loading (resvg 0.50 for SVG/SVGZ, image 0.25 for raster) ----

fn load_icon(path: &Path, size: usize) -> Option<Vec<[f32; 4]>> {
    let s_path = path.to_string_lossy().to_ascii_lowercase();
    let (rgba, w, h) = if s_path.ends_with(".svg") || s_path.ends_with(".svgz") {
        render_svg(path, size as u32)?
    } else {
        let img = crate::open_image(path, false)?.to_rgba8();
        let w = img.width() as usize;
        let h = img.height() as usize;
        (img.into_raw(), w, h)
    };
    if w == 0 || h == 0 {
        return None;
    }

    // Convert RGBA -> BGRA and center in an `s x s` square.
    let s = w.max(h);
    let mut sq = vec![0u8; s * s * 4];
    let ox = (s - w) / 2;
    let oy = (s - h) / 2;
    for y in 0..h {
        for x in 0..w {
            let si = (y * w + x) * 4;
            let di = ((oy + y) * s + (ox + x)) * 4;
            sq[di] = rgba[si + 2];
            sq[di + 1] = rgba[si + 1];
            sq[di + 2] = rgba[si];
            sq[di + 3] = rgba[si + 3];
        }
    }

    let scaled = if s > size {
        ops::resize_area::<4>(&sq, s, s, size, size)
    } else {
        ops::resize_cubic::<4>(&sq, s, s, size, size)
    };

    let mut out = Vec::with_capacity(size * size);
    for c in scaled.as_chunks::<4>().0 {
        out.push([
            f32::from(c[0]) / 255.0,
            f32::from(c[1]) / 255.0,
            f32::from(c[2]) / 255.0,
            f32::from(c[3]) / 255.0,
        ]);
    }
    Some(out)
}

pub(crate) fn render_svg(path: &Path, size: u32) -> Option<(Vec<u8>, usize, usize)> {
    let data = fs::read(path).ok()?;
    let opt = resvg::usvg::Options::default();
    let tree = resvg::usvg::Tree::from_data(&data, &opt).ok()?;
    let orig = tree.size();
    if orig.width() <= 0.0 || orig.height() <= 0.0 {
        return None;
    }
    let mut pixmap = resvg::tiny_skia::Pixmap::new(size, size)?;
    let sx = size as f32 / orig.width();
    let sy = size as f32 / orig.height();
    let tr = resvg::tiny_skia::Transform::from_scale(sx, sy);
    resvg::render(&tree, tr, &mut pixmap.as_mut());

    // tiny_skia outputs premultiplied RGBA; convert to straight RGBA like the resvg CLI PNG.
    let mut rgba = Vec::with_capacity((size * size * 4) as usize);
    for p in pixmap.data().as_chunks::<4>().0 {
        let a = p[3];
        if a == 0 {
            rgba.extend_from_slice(&[0, 0, 0, 0]);
        } else if a == 255 {
            rgba.extend_from_slice(p);
        } else {
            let a32 = u32::from(a);
            let r = ((u32::from(p[0]) * 255 + a32 / 2) / a32).min(255) as u8;
            let g = ((u32::from(p[1]) * 255 + a32 / 2) / a32).min(255) as u8;
            let b = ((u32::from(p[2]) * 255 + a32 / 2) / a32).min(255) as u8;
            rgba.extend_from_slice(&[r, g, b, a]);
        }
    }
    Some((rgba, size as usize, size as usize))
}

// ---- Palette: NumPy default_rng(0) sampling + OpenCV k-means++ ----

fn palette(icon: &[[f32; 4]]) -> [f32; 3] {
    let opaque: Vec<[f32; 3]> = icon
        .iter()
        .filter(|p| p[3] > 0.6)
        .map(|p| [p[0], p[1], p[2]])
        .collect();
    if opaque.len() < 20 {
        return [0.33, 0.27, 1.0];
    }

    let n_sample = opaque.len().min(4000);
    let indexes = numpy_choice_without_replacement(opaque.len(), n_sample);
    let px: Vec<[f32; 3]> = indexes.into_iter().map(|i| opaque[i]).collect();

    let k = px.len().min(4);
    let (labels, centers) = opencv_kmeans_pp(&px, k, 30, 0.01, 3);

    let mut counts = vec![0usize; k];
    for &l in &labels {
        counts[l] += 1;
    }

    let mut best_idx = 0usize;
    let mut best_score = f64::NEG_INFINITY;
    let mut best_sat = 0.0f32;
    for i in 0..k {
        let hsv = ops::bgr_a_hsv_f32(centers[i]);
        let score =
            (f64::from(hsv[1]) + 0.15) * (0.35 + f64::from(hsv[2])) * (counts[i] as f64).sqrt();
        if score > best_score {
            best_score = score;
            best_idx = i;
            best_sat = hsv[1];
        }
    }

    if best_sat < 0.12 {
        [0.55, 0.45, 0.35]
    } else {
        centers[best_idx]
    }
}

/// PCG64 (`PCG-XSL-RR-128/64`) seeded with the exact state of `np.random.default_rng(0)`
/// with the 32-bit buffer (`low` first, `high` second) used by `Generator.choice`.
struct NumpyPcg64 {
    state: u128,
    inc: u128,
    has_u_32: bool,
    u32_extra: u32,
}

impl NumpyPcg64 {
    fn zero_seed() -> Self {
        Self {
            state: 0x1aa1_b534_5996_452d_0958_5eb7_a695_61e3,
            inc: 0x418d_dadb_3af7_1a82_5881_33bc_4478_73a9,
            has_u_32: false,
            u32_extra: 0,
        }
    }

    #[inline]
    fn next_u64(&mut self) -> u64 {
        const MULT: u128 = 0x2360_ed05_1fc6_5da4_4385_df64_9fcc_f645;
        self.state = self.state.wrapping_mul(MULT).wrapping_add(self.inc);
        let xored = ((self.state >> 64) as u64) ^ (self.state as u64);
        let rot = (self.state >> 122) as u32;
        xored.rotate_right(rot)
    }

    #[inline]
    fn next_u32(&mut self) -> u32 {
        if self.has_u_32 {
            self.has_u_32 = false;
            return self.u32_extra;
        }
        let v = self.next_u64();
        self.has_u_32 = true;
        self.u32_extra = (v >> 32) as u32;
        v as u32
    }

    /// NumPy `random_bounded_uint32` (Lemire's method, returns in `0..=off`).
    #[inline]
    fn bounded_u32(&mut self, off: u32) -> u32 {
        if off == 0 {
            return 0;
        }
        let rng = u64::from(off) + 1;
        let mut m = u64::from(self.next_u32()) * rng;
        let mut l = m as u32;
        if u64::from(l) < rng {
            let t = (rng.wrapping_neg() as u32) % (rng as u32);
            while l < t {
                m = u64::from(self.next_u32()) * rng;
                l = m as u32;
            }
        }
        (m >> 32) as u32
    }
}

/// Reproduce `np.random.default_rng(0).choice(pop_size, size, replace=False)`.
pub(crate) fn numpy_choice_without_replacement(pop_size: usize, size: usize) -> Vec<usize> {
    let mut rng = NumpyPcg64::zero_seed();
    // In NumPy `_generator.pyx`: if `size > pop_size / 50`, partial Fisher-Yates;
    // otherwise, Floyd's algorithm + final shuffle.
    if size > pop_size / 50 {
        let mut idx: Vec<usize> = (0..pop_size).collect();
        for i in ((pop_size - size)..pop_size).rev() {
            let j = rng.bounded_u32(i as u32) as usize;
            idx.swap(i, j);
        }
        idx[(pop_size - size)..].to_vec()
    } else {
        let mut seen = HashSet::with_capacity(size * 2);
        let mut out = Vec::with_capacity(size);
        for j in (pop_size - size)..pop_size {
            let mut v = rng.bounded_u32(j as u32) as usize;
            if !seen.insert(v) {
                v = j;
                seen.insert(v);
            }
            out.push(v);
        }
        for i in (1..out.len()).rev() {
            let j = rng.bounded_u32(i as u32) as usize;
            out.swap(i, j);
        }
        out
    }
}

/// OpenCV `cv::RNG` (MWC64) with default seed `0xffffffff`.
struct OpenCvRng {
    state: u64,
}

impl OpenCvRng {
    fn default() -> Self {
        Self { state: 0xffff_ffff }
    }

    #[inline]
    fn next_u32(&mut self) -> u32 {
        self.state = (self.state as u32) as u64 * 4_164_903_690u64 + (self.state >> 32);
        self.state as u32
    }

    #[inline]
    fn uniform_usize(&mut self, n: usize) -> usize {
        (self.next_u32() as usize) % n
    }

    #[inline]
    fn uniform_f64(&mut self) -> f64 {
        f64::from(self.next_u32()) * 2.328_306_436_538_696_3e-10
    }
}

#[inline]
fn dist2(a: [f32; 3], b: [f32; 3]) -> f32 {
    let d0 = a[0] - b[0];
    let d1 = a[1] - b[1];
    let d2 = a[2] - b[2];
    d0 * d0 + d1 * d1 + d2 * d2
}

/// Reproduces `cv2.kmeans` with `KMEANS_PP_CENTERS` (3 trials per center) and `attempts`.
fn opencv_kmeans_pp(
    data: &[[f32; 3]],
    k: usize,
    max_iter: usize,
    eps: f64,
    attempts: usize,
) -> (Vec<usize>, Vec<[f32; 3]>) {
    let n = data.len();
    let eps2 = (eps * eps) as f32;
    let mut rng = OpenCvRng::default();

    let mut best_compactness = f64::MAX;
    let mut best_labels = vec![0usize; n];
    let mut best_centers = vec![[0.0f32; 3]; k];

    for _ in 0..attempts {
        let mut centers = generate_pp_centers(data, k, &mut rng);
        let mut labels = vec![0usize; n];
        let mut old_centers = vec![[0.0f32; 3]; k];
        let mut counters = vec![0usize; k];
        let mut compactness = 0.0f64;

        for iter in 0..max_iter {
            let mut max_center_shift = f32::MAX;
            if iter > 0 {
                old_centers.copy_from_slice(&centers);
                centers.fill([0.0; 3]);
                counters.fill(0);
                for i in 0..n {
                    let l = labels[i];
                    centers[l][0] += data[i][0];
                    centers[l][1] += data[i][1];
                    centers[l][2] += data[i][2];
                    counters[l] += 1;
                }

                // If any cluster ended up empty, split the largest one (same as OpenCV).
                for c in 0..k {
                    if counters[c] != 0 {
                        continue;
                    }
                    let biggest = (0..k).max_by_key(|&j| counters[j]).unwrap_or(0);
                    let cnt = counters[biggest].max(1) as f32;
                    let mean_big = [
                        centers[biggest][0] / cnt,
                        centers[biggest][1] / cnt,
                        centers[biggest][2] / cnt,
                    ];
                    let mut farthest = 0usize;
                    let mut max_d = -1.0f32;
                    for i in 0..n {
                        if labels[i] == biggest {
                            let d = dist2(data[i], mean_big);
                            if d > max_d {
                                max_d = d;
                                farthest = i;
                            }
                        }
                    }
                    counters[biggest] -= 1;
                    counters[c] += 1;
                    labels[farthest] = c;
                    for ch in 0..3 {
                        centers[biggest][ch] -= data[farthest][ch];
                        centers[c][ch] += data[farthest][ch];
                    }
                }

                max_center_shift = 0.0;
                for c in 0..k {
                    let inv = 1.0 / counters[c].max(1) as f32;
                    centers[c][0] *= inv;
                    centers[c][1] *= inv;
                    centers[c][2] *= inv;
                    let shift = dist2(centers[c], old_centers[c]);
                    if shift > max_center_shift {
                        max_center_shift = shift;
                    }
                }
            }

            let is_last = iter == max_iter - 1 || max_center_shift <= eps2;
            compactness = 0.0;
            for i in 0..n {
                let mut best_c = 0usize;
                let mut best_d = dist2(data[i], centers[0]);
                for (c, center) in centers.iter().enumerate().take(k).skip(1) {
                    let d = dist2(data[i], *center);
                    if d < best_d {
                        best_d = d;
                        best_c = c;
                    }
                }
                labels[i] = best_c;
                compactness += f64::from(best_d);
            }
            if is_last {
                break;
            }
        }

        if compactness < best_compactness {
            best_compactness = compactness;
            best_labels = labels;
            best_centers = centers;
        }
    }

    (best_labels, best_centers)
}

fn generate_pp_centers(data: &[[f32; 3]], k: usize, rng: &mut OpenCvRng) -> Vec<[f32; 3]> {
    const TRIALS: usize = 3;
    let n = data.len();
    let mut centers = Vec::with_capacity(k);
    let first = rng.uniform_usize(n);
    centers.push(data[first]);

    let mut dist: Vec<f32> = data.iter().map(|&p| dist2(p, centers[0])).collect();
    let mut sum: f64 = dist.iter().map(|&d| f64::from(d)).sum();
    let mut dist2_buf = vec![0.0f32; n];
    let mut best_dist2 = vec![0.0f32; n];

    for _ in 1..k {
        let mut best_sum = f64::MAX;
        let mut best_idx = 0usize;

        for _ in 0..TRIALS {
            let mut p = rng.uniform_f64() * sum;
            let mut chosen = n - 1;
            for (j, &dj) in dist.iter().enumerate().take(n - 1) {
                p -= f64::from(dj);
                if p <= 0.0 {
                    chosen = j;
                    break;
                }
            }
            let cand = data[chosen];
            let mut s = 0.0f64;
            for i in 0..n {
                let d = dist[i].min(dist2(data[i], cand));
                dist2_buf[i] = d;
                s += f64::from(d);
            }
            if s < best_sum {
                best_sum = s;
                best_idx = chosen;
                best_dist2.copy_from_slice(&dist2_buf);
            }
        }
        centers.push(data[best_idx]);
        dist.copy_from_slice(&best_dist2);
        sum = best_sum;
    }
    centers
}

// ---- Gradient map and card generation ----

fn build_lut(accent: [f32; 3]) -> [[u8; 3]; 256] {
    let mut hsv = ops::bgr_a_hsv_f32(accent);
    if hsv[1] >= 0.12 {
        hsv[1] = hsv[1].max(0.62);
    }
    hsv[2] = 1.0;
    let vivid = ops::hsv_a_bgr_f32(hsv);
    let navy = [0.137f32, 0.098, 0.059]; // #0f1923 in BGR

    let stops: [(f32, [f32; 3]); 5] = [
        (0.0, [navy[0] * 0.35, navy[1] * 0.35, navy[2] * 0.35]),
        (
            0.22,
            [
                navy[0] * 0.6 + vivid[0] * 0.12,
                navy[1] * 0.6 + vivid[1] * 0.12,
                navy[2] * 0.6 + vivid[2] * 0.12,
            ],
        ),
        (
            0.5,
            [
                vivid[0] * 0.5 + navy[0] * 0.25,
                vivid[1] * 0.5 + navy[1] * 0.25,
                vivid[2] * 0.5 + navy[2] * 0.25,
            ],
        ),
        (0.78, [vivid[0] * 0.92, vivid[1] * 0.92, vivid[2] * 0.92]),
        (
            1.0,
            [
                vivid[0] * 0.35 + 0.65,
                vivid[1] * 0.35 + 0.65,
                vivid[2] * 0.35 + 0.65,
            ],
        ),
    ];

    let mut lut = [[0u8; 3]; 256];
    for (idx, slot) in lut.iter_mut().enumerate() {
        let x = idx as f32 / 255.0;
        let mut bgr = stops[4].1;
        for w in stops.windows(2) {
            let (x0, c0) = w[0];
            let (x1, c1) = w[1];
            if x <= x1 {
                let t = if x1 > x0 { (x - x0) / (x1 - x0) } else { 0.0 };
                bgr = [
                    c0[0] + (c1[0] - c0[0]) * t,
                    c0[1] + (c1[1] - c0[1]) * t,
                    c0[2] + (c1[2] - c0[2]) * t,
                ];
                break;
            }
        }
        // In `app-card.py`: `np.clip(card * 255, 0, 255).astype(np.uint8)` (truncated) in RGB.
        *slot = [
            (bgr[2] * 255.0).clamp(0.0, 255.0) as u8,
            (bgr[1] * 255.0).clamp(0.0, 255.0) as u8,
            (bgr[0] * 255.0).clamp(0.0, 255.0) as u8,
        ];
    }
    lut
}

fn generate_card(scene: &Path, lut: &[[u8; 3]; 256], out: &Path) -> Result<(), String> {
    let img = crate::open_image(scene, false).ok_or("escena ilegible")?; // untranslated
    let rgb = img.to_rgb8();
    let sw = rgb.width() as usize;
    let sh = rgb.height() as usize;
    if sw == 0 || sh == 0 {
        return Err("empty scene".to_string()); // untranslated
    }

    let cw = sw.min(((sh as f64 * W as f64) / H as f64).round_ties_even() as usize);
    let x0 = (sw - cw) / 2;
    let mut gray = vec![0u8; cw * sh];
    let raw = rgb.as_raw();
    for y in 0..sh {
        for x in 0..cw {
            let i = (y * sw + (x0 + x)) * 3;
            gray[y * cw + x] = ops::rgb_to_gray(raw[i], raw[i + 1], raw[i + 2]);
        }
    }

    let lum = ops::resize_area::<1>(&gray, cw, sh, W, H);
    let mut card = vec![0u8; W * H * 3];
    for (i, &l) in lum.iter().enumerate() {
        let c = lut[usize::from(l)];
        card[i * 3] = c[0];
        card[i * 3 + 1] = c[1];
        card[i * 3 + 2] = c[2];
    }

    let tmp = out.with_file_name(format!(
        "{}.tmp.png",
        out.file_name().unwrap_or_default().to_string_lossy()
    ));
    let out_img = RgbImage::from_raw(W as u32, H as u32, card).ok_or("invalid buffer")?; // untranslated
    out_img
        .save_with_format(&tmp, image::ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    fs::rename(&tmp, out).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        e.to_string()
    })
}

fn crc32_ieee(bytes: &[u8]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for &b in bytes {
        crc ^= u32::from(b);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xedb8_8320 & mask);
        }
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choice_without_replacement_matches_numpy_default_rng_0() {
        let res = numpy_choice_without_replacement(100_000, 4000);
        assert_eq!(res.len(), 4000);
        assert_eq!(
            &res[..10],
            &[
                30869, 23005, 7832, 43161, 53963, 37116, 93039, 75438, 3219, 28114
            ]
        );
        let mut s = numpy_choice_without_replacement(5000, 10);
        s.sort_unstable();
        let mut want = vec![4245, 4066, 3179, 2552, 1347, 204, 82, 1537, 876, 375];
        want.sort_unstable();
        assert_eq!(s, want);
    }

    #[test]
    fn crc_32_matches_zlib() {
        assert_eq!(crc32_ieee(b"firefox"), 0x25fa_7559);
    }
}

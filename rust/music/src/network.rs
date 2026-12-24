//! Lightweight HTTP client (`curl`), per-service rate limiter, offline detection,
//! bounded response cache, and bounded cover art cache with dominant color palette.

use crate::model::{Failure, failure, md5_hex, now_ms};
use anyhow::Result;
use image::codecs::jpeg::JpegEncoder;
use nakar_language::{t, tr};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::env;
use std::fs;
use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

const USER_AGENT: &str = "nakar";
const MAX_CACHE_RESP_BYTES: u64 = 30 * 1024 * 1024;
const MAX_CACHE_COVER_BYTES: u64 = 100 * 1024 * 1024;
const COVER_MAX_SIDE: u32 = 600;

pub fn dir_cache_music() -> PathBuf {
    let base = env::var_os("XDG_CACHE_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(glib::user_cache_dir);
    base.join("nakar").join("music")
}

pub fn dir_state_music() -> PathBuf {
    let base = env::var_os("XDG_STATE_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            env::var_os("HOME")
                .filter(|v| !v.is_empty())
                .map(PathBuf::from)
                .unwrap_or_else(glib::home_dir)
                .join(".local/state")
        });
    base.join("nakar").join("music")
}

pub fn dir_runtime_music() -> PathBuf {
    let base = env::var_os("XDG_RUNTIME_DIR")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            env::temp_dir().join(format!("nakar-music-{}", unsafe { libc::geteuid() }))
        });
    base.join("nakar")
}

pub fn save_atomic(destination: &Path, data: &[u8]) -> std::io::Result<()> {
    if let Some(p) = destination.parent()
        && !p.as_os_str().is_empty()
    {
        fs::create_dir_all(p)?;
    }
    let dir = destination.parent().unwrap_or_else(|| Path::new("."));
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    tmp.write_all(data)?;
    tmp.flush()?;
    tmp.persist(destination).map_err(|e| e.error)?;
    Ok(())
}

/// LRU eviction by modification time when a cache directory exceeds `max_bytes`.
pub fn prune_cache(dir: &Path, max_bytes: u64) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    let mut inputs: Vec<(SystemTime, u64, PathBuf)> = Vec::new();
    let mut total = 0u64;
    for e in rd.flatten() {
        let p = e.path();
        if let Ok(m) = fs::metadata(&p)
            && m.is_file()
        {
            let sz = m.len();
            total = total.saturating_add(sz);
            let ts = m.modified().unwrap_or(SystemTime::UNIX_EPOCH);
            inputs.push((ts, sz, p));
        }
    }
    if total <= max_bytes {
        return;
    }
    inputs.sort_by_key(|(ts, _, _)| *ts);
    let target = max_bytes * 8 / 10;
    for (_, sz, p) in inputs {
        if total <= target {
            break;
        }
        if fs::remove_file(&p).is_ok() {
            total = total.saturating_sub(sz);
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CacheRespEntry {
    saved_ms: i64,
    ttl_ms: i64,
    body: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InfoArtwork {
    pub file: String,
    pub colors: Vec<String>,
}

/// Shared network state: per-service rate limiting, offline mode, and caches.
pub struct NetworkManager {
    dir_resp: PathBuf,
    dir_artworks: PathBuf,
    last: Mutex<HashMap<String, Instant>>,
    offline_forced: AtomicBool,
    offline_detected: AtomicBool,
    palettes: Mutex<HashMap<String, Vec<String>>>,
}

impl NetworkManager {
    pub fn new() -> Arc<Self> {
        let base = dir_cache_music();
        let dir_resp = base.join("responses");
        let dir_artworks = base.join("artworks");
        let _ = fs::create_dir_all(&dir_resp);
        let _ = fs::create_dir_all(&dir_artworks);
        let forced = env::var("NAKAR_MUSIC_OFFLINE")
            .ok()
            .is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("true"));
        Arc::new(Self {
            dir_resp,
            dir_artworks,
            last: Mutex::new(HashMap::new()),
            offline_forced: AtomicBool::new(forced),
            offline_detected: AtomicBool::new(forced),
            palettes: Mutex::new(HashMap::new()),
        })
    }

    pub fn is_offline(&self) -> bool {
        self.offline_forced.load(Ordering::Relaxed) || self.offline_detected.load(Ordering::Relaxed)
    }

    pub fn is_forced_offline(&self) -> bool {
        self.offline_forced.load(Ordering::Relaxed)
    }

    pub fn pin_offline(&self, v: bool) {
        self.offline_forced.store(v, Ordering::Relaxed);
        self.offline_detected.store(v, Ordering::Relaxed);
    }

    pub fn mark_network_ok(&self) {
        if !self.offline_forced.load(Ordering::Relaxed) {
            self.offline_detected.store(false, Ordering::Relaxed);
        }
    }

    pub fn mark_without_network(&self) {
        self.offline_detected.store(true, Ordering::Relaxed);
    }

    /// Spaces out requests to the same service to respect its limits.
    pub fn wait_turn(
        &self,
        service: &str,
        pause_min: Duration,
        cancel: Option<&AtomicBool>,
    ) -> Result<()> {
        let delay = {
            let mut g = self.last.lock().unwrap();
            let now = Instant::now();
            let prox = match g.get(service) {
                Some(&prev) if now < prev + pause_min => prev + pause_min,
                _ => now,
            };
            g.insert(service.to_string(), prox);
            prox.saturating_duration_since(now)
        };
        sleep_cancelable(delay, cancel)
    }

    /// Reads from cache if valid; with `allow_expired`, serves stale cache when offline.
    fn read_cache_resp(&self, key: &str, allow_expired: bool) -> Option<String> {
        let path = self
            .dir_resp
            .join(format!("{}.json", md5_hex(key.as_bytes())));
        let bytes = fs::read(&path).ok()?;
        let ent: CacheRespEntry = serde_json::from_slice(&bytes).ok()?;
        if allow_expired || now_ms().saturating_sub(ent.saved_ms) <= ent.ttl_ms {
            Some(ent.body)
        } else {
            None
        }
    }

    fn save_cache_resp(&self, key: &str, body: &str, ttl: Duration) {
        let path = self
            .dir_resp
            .join(format!("{}.json", md5_hex(key.as_bytes())));
        let ent = CacheRespEntry {
            saved_ms: now_ms(),
            ttl_ms: ttl.as_millis() as i64,
            body: body.to_string(),
        };
        if let Ok(bytes) = serde_json::to_vec(&ent) {
            let _ = save_atomic(&path, &bytes);
            prune_cache(&self.dir_resp, MAX_CACHE_RESP_BYTES);
        }
    }

    /// HTTP/HTTPS GET with bounded cache, retries with backoff, and cancellation support.
    /// Never sends personal data; always uses `User-Agent: nakar`.
    pub fn get_text(
        &self,
        service: &str,
        url: &str,
        ttl: Duration,
        pause_min: Duration,
        timeout_secs: u64,
        cancel: Option<&AtomicBool>,
    ) -> Result<String> {
        if ttl > Duration::ZERO
            && let Some(hit) = self.read_cache_resp(url, false)
        {
            return Ok(hit);
        }
        if self.offline_forced.load(Ordering::Relaxed) {
            if let Some(old) = self.read_cache_resp(url, true) {
                return Ok(old);
            }
            return Err(failure("offline", t("No internet connection")));
        }

        let mut last_err: Option<anyhow::Error> = None;
        for attempt in 0..3u32 {
            if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
                return Err(failure("cancelled", t("Request cancelled")));
            }
            self.wait_turn(service, pause_min, cancel)?;
            match run_curl_bytes(url, timeout_secs, cancel) {
                Ok((status, bytes)) if (200..300).contains(&status) => {
                    self.mark_network_ok();
                    let text = String::from_utf8_lossy(&bytes).into_owned();
                    if ttl > Duration::ZERO {
                        self.save_cache_resp(url, &text, ttl);
                    }
                    return Ok(text);
                }
                Ok((404, _)) => {
                    self.mark_network_ok();
                    return Err(failure("missing", t("Requested resource not found")));
                }
                Ok((429, _)) => {
                    last_err = Some(failure(
                        "rate_limit",
                        t("Service asked to wait before retrying"),
                    ));
                    let delay = Duration::from_millis(600 * (1u64 << attempt));
                    sleep_cancelable(delay, cancel)?;
                }
                Ok((status, _)) if status >= 500 => {
                    last_err = Some(failure(
                        "source",
                        tr!("Service responded with error {status}", status = status),
                    ));
                    let delay = Duration::from_millis(350 * (1u64 << attempt));
                    sleep_cancelable(delay, cancel)?;
                }
                Ok((status, _)) => {
                    return Err(failure(
                        "source",
                        tr!(
                            "Service rejected the request (code {status})",
                            status = status
                        ),
                    ));
                }
                Err(e) => {
                    let es_cancel = e
                        .downcast_ref::<Failure>()
                        .is_some_and(|f| f.0 == "cancelled");
                    if es_cancel {
                        return Err(e);
                    }
                    let is_network = e
                        .downcast_ref::<Failure>()
                        .is_some_and(|f| f.0 == "offline");
                    if is_network {
                        self.mark_without_network();
                        if let Some(old) = self.read_cache_resp(url, true) {
                            return Ok(old);
                        }
                        if attempt == 0 {
                            sleep_cancelable(Duration::from_millis(250), cancel)?;
                            last_err = Some(e);
                            continue;
                        }
                        return Err(e);
                    }
                    last_err = Some(e);
                    let delay = Duration::from_millis(300 * (1u64 << attempt));
                    sleep_cancelable(delay, cancel)?;
                }
            }
        }
        if let Some(old) = self.read_cache_resp(url, true) {
            return Ok(old);
        }
        Err(last_err.unwrap_or_else(|| failure("source", t("Could not reach service"))))
    }

    /// Returns local cached path and a 3-color dominant palette for cover art (local or URL).
    pub fn obtain_artwork(&self, origin: &str) -> InfoArtwork {
        if origin.is_empty() {
            return InfoArtwork {
                file: String::new(),
                colors: Vec::new(),
            };
        }
        // Existing local path
        let sin_file = origin.strip_prefix("file://").unwrap_or(origin);
        if !origin.starts_with("http://") && !origin.starts_with("https://") {
            let p = Path::new(sin_file);
            if p.is_file() {
                let colors = self.file_colors(p);
                return InfoArtwork {
                    file: p.to_string_lossy().into_owned(),
                    colors,
                };
            }
            return InfoArtwork {
                file: String::new(),
                colors: Vec::new(),
            };
        }

        // Remote URL: check bounded cache first
        let key = md5_hex(origin.as_bytes());
        let destination = self.dir_artworks.join(format!("{key}.jpg"));
        if destination.is_file() && destination.metadata().is_ok_and(|m| m.len() > 0) {
            let colors = self.file_colors(&destination);
            return InfoArtwork {
                file: destination.to_string_lossy().into_owned(),
                colors,
            };
        }
        if self.offline_forced.load(Ordering::Relaxed) {
            return InfoArtwork {
                file: String::new(),
                colors: Vec::new(),
            };
        }

        if let Ok((status, bytes)) = run_curl_bytes(origin, 10, None)
            && (200..300).contains(&status)
            && !bytes.is_empty()
            && let Ok(img) = image::ImageReader::new(Cursor::new(&bytes))
                .with_guessed_format()
                .and_then(|r| r.decode().map_err(|e| std::io::Error::other(e.to_string())))
        {
            let scaled = side_scale(img, COVER_MAX_SIDE).to_rgb8();
            let colors = extract_colors_rgb(&scaled);
            let mut out = Vec::new();
            let mut enc = JpegEncoder::new_with_quality(&mut out, 85);
            if enc.encode_image(&scaled).is_ok() && save_atomic(&destination, &out).is_ok() {
                prune_cache(&self.dir_artworks, MAX_CACHE_COVER_BYTES);
                if let Ok(mut g) = self.palettes.lock() {
                    g.insert(destination.to_string_lossy().into_owned(), colors.clone());
                }
                return InfoArtwork {
                    file: destination.to_string_lossy().into_owned(),
                    colors,
                };
            }
        }
        InfoArtwork {
            file: String::new(),
            colors: Vec::new(),
        }
    }

    pub fn file_colors(&self, path: &Path) -> Vec<String> {
        let key = path.to_string_lossy().into_owned();
        if let Ok(g) = self.palettes.lock()
            && let Some(c) = g.get(&key)
        {
            return c.clone();
        }
        let cols = fs::read(path)
            .ok()
            .and_then(|b| {
                image::ImageReader::new(Cursor::new(&b))
                    .with_guessed_format()
                    .ok()?
                    .decode()
                    .ok()
            })
            .map(|img| extract_colors_rgb(&img.to_rgb8()))
            .unwrap_or_default();
        if let Ok(mut g) = self.palettes.lock() {
            if g.len() > 256 {
                g.clear();
            }
            g.insert(key, cols.clone());
        }
        cols
    }
}

pub fn sleep_cancelable(dur: Duration, cancel: Option<&AtomicBool>) -> Result<()> {
    if dur.is_zero() {
        return Ok(());
    }
    let start = Instant::now();
    while start.elapsed() < dur {
        if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
            return Err(failure("cancelled", t("Operation cancelled")));
        }
        let remains = dur.saturating_sub(start.elapsed());
        std::thread::sleep(remains.min(Duration::from_millis(40)));
    }
    Ok(())
}

/// Runs `curl` in a cancelable child process returning `(http_status, body_bytes)`.
pub fn run_curl_bytes(
    url: &str,
    timeout_secs: u64,
    cancel: Option<&AtomicBool>,
) -> Result<(u16, Vec<u8>)> {
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        return Err(failure(
            "input",
            "La dirección debe empezar por http:// o https://",
        ));
    }
    let tmp = tempfile::NamedTempFile::new()?;
    let tmp_path = tmp.path().to_path_buf();
    let mut child = Command::new("curl")
        .args([
            "-sS",
            "-L",
            "--compressed",
            "--connect-timeout",
            &timeout_secs.min(8).to_string(),
            "--max-time",
            &timeout_secs.to_string(),
            "-A",
            USER_AGENT,
            "-w",
            "%{http_code}",
            "-o",
        ])
        .arg(&tmp_path)
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|_| failure("unavailable", t("curl not found for network access")))?;

    loop {
        if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(failure("cancelled", t("Request cancelled")));
        }
        if let Some(_st) = child.try_wait()? {
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }

    let out = child.wait_with_output()?;
    if !out.status.success() {
        let code = out.status.code().unwrap_or(1);
        // curl network/DNS/connection/timeout codes: 6, 7, 28, 35, 52, 56
        if matches!(code, 6 | 7 | 28 | 52 | 56) {
            return Err(failure(
                "offline",
                t("Could not connect to service (offline or timed out)"),
            ));
        }
        return Err(failure("source", t("Could not download service response")));
    }
    let status: u16 = String::from_utf8_lossy(&out.stdout)
        .trim()
        .parse()
        .unwrap_or(0);
    let body = fs::read(&tmp_path).unwrap_or_default();
    Ok((status, body))
}

fn side_scale(img: image::DynamicImage, max_side: u32) -> image::DynamicImage {
    let w = img.width();
    let h = img.height();
    if w <= max_side && h <= max_side {
        return img;
    }
    img.resize(max_side, max_side, image::imageops::FilterType::Triangle)
}

/// Extracts 3 harmonious dominant colors in `#rrggbb` format from the cover art.
pub fn extract_colors_rgb(img: &image::RgbImage) -> Vec<String> {
    let mini = image::imageops::resize(img, 32, 32, image::imageops::FilterType::Nearest);
    // 12 hue sectors (30 degrees each) + neutral fallback
    let mut buckets: [(u64, u64, u64, u64, f64); 12] = [(0, 0, 0, 0, 0.0); 12];
    let mut sum_r = 0u64;
    let mut sum_g = 0u64;
    let mut sum_b = 0u64;
    let mut cnt = 0u64;

    for p in mini.pixels() {
        let [r, g, b] = p.0;
        sum_r += u64::from(r);
        sum_g += u64::from(g);
        sum_b += u64::from(b);
        cnt += 1;

        let (h, s, l) = rgb_a_hsl(r, g, b);
        if s > 0.18 && l > 0.12 && l < 0.90 {
            let idx = ((h / 30.0) as usize) % 12;
            let weight = s * (1.0 - (l - 0.5).abs() * 1.4).max(0.2);
            buckets[idx].0 += u64::from(r);
            buckets[idx].1 += u64::from(g);
            buckets[idx].2 += u64::from(b);
            buckets[idx].3 += 1;
            buckets[idx].4 += weight;
        }
    }

    let mut actives: Vec<(usize, f64, (u8, u8, u8))> = buckets
        .iter()
        .enumerate()
        .filter(|(_, c)| c.3 > 0)
        .map(|(i, c)| {
            (
                i,
                c.4,
                ((c.0 / c.3) as u8, (c.1 / c.3) as u8, (c.2 / c.3) as u8),
            )
        })
        .collect();
    actives.sort_by(|a, b| b.1.total_cmp(&a.1));

    let mut chosen: Vec<(u8, u8, u8)> = Vec::new();
    let mut sectors: Vec<usize> = Vec::new();
    for (sec, _, rgb) in &actives {
        if sectors.iter().all(|&s| {
            let d = sec.abs_diff(s);
            d.min(12 - d) >= 2
        }) {
            chosen.push(*rgb);
            sectors.push(*sec);
            if chosen.len() == 3 {
                break;
            }
        }
    }
    for (_, _, rgb) in &actives {
        if chosen.len() >= 3 {
            break;
        }
        if !chosen.contains(rgb) {
            chosen.push(*rgb);
        }
    }
    if chosen.is_empty() && cnt > 0 {
        let base = (
            (sum_r / cnt) as u8,
            (sum_g / cnt) as u8,
            (sum_b / cnt) as u8,
        );
        chosen.push(base);
    }
    while chosen.len() < 3 && !chosen.is_empty() {
        let (r, g, b) = chosen[chosen.len() - 1];
        chosen.push((
            r.saturating_add(18),
            g.saturating_add(10),
            b.saturating_add(24),
        ));
    }
    chosen
        .into_iter()
        .map(|(r, g, b)| format!("#{r:02x}{g:02x}{b:02x}"))
        .collect()
}

fn rgb_a_hsl(r: u8, g: u8, b: u8) -> (f64, f64, f64) {
    let rf = f64::from(r) / 255.0;
    let gf = f64::from(g) / 255.0;
    let bf = f64::from(b) / 255.0;
    let max = rf.max(gf).max(bf);
    let min = rf.min(gf).min(bf);
    let l = (max + min) / 2.0;
    let d = max - min;
    if d < 1e-6 {
        return (0.0, 0.0, l);
    }
    let s = if l > 0.5 {
        d / (2.0 - max - min)
    } else {
        d / (max + min)
    };
    let mut h = if (max - rf).abs() < 1e-6 {
        (gf - bf) / d + if gf < bf { 6.0 } else { 0.0 }
    } else if (max - gf).abs() < 1e-6 {
        (bf - rf) / d + 2.0
    } else {
        (rf - gf) / d + 4.0
    };
    h *= 60.0;
    (h, s, l)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atomic_save_and_cache_prune_work() {
        let tmp = tempfile::tempdir().unwrap();
        let dest = tmp.path().join("sub/data.json");
        save_atomic(&dest, b"{\"ok\":true}").unwrap();
        assert_eq!(fs::read(&dest).unwrap(), b"{\"ok\":true}");

        let cdir = tmp.path().join("cache");
        fs::create_dir_all(&cdir).unwrap();
        for i in 0..5 {
            let p = cdir.join(format!("f{i}.bin"));
            fs::write(&p, vec![b'a'; 1024]).unwrap();
            std::thread::sleep(Duration::from_millis(5));
        }
        prune_cache(&cdir, 2500);
        let total: u64 = fs::read_dir(&cdir)
            .unwrap()
            .flatten()
            .filter_map(|e| e.metadata().ok().map(|m| m.len()))
            .sum();
        assert!(total <= 2500);
    }

    #[test]
    fn extracts_three_hex_colors_from_artwork() {
        let mut img = image::RgbImage::new(32, 32);
        for (x, _, p) in img.enumerate_pixels_mut() {
            *p = if x < 16 {
                image::Rgb([220, 60, 80])
            } else {
                image::Rgb([40, 140, 210])
            };
        }
        let cols = extract_colors_rgb(&img);
        assert_eq!(cols.len(), 3);
        for c in &cols {
            assert!(c.starts_with('#') && c.len() == 7);
        }
    }
}

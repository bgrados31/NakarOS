//! What a theme shows before its own desktop exists: turning the computer on (`moments.boot`) and off (`moments.off`).
//!
//! That is drawn by Plymouth, as root, so a theme never gives it code: it describes layers (pictures, where and when), and from that a script
//! is written here. The person's side gathers the pictures in its runtime folder; the system's side (`nakar-screens@.service`) trusts none of
//! it: it reads again the description, decodes every picture and saves it anew. The startup files are never touched: until the disk is open,
//! the screen is always ours, and if anything is missing it stays ours.
use anyhow::{Context, Result, bail, ensure};
use image::{DynamicImage, ImageFormat, imageops::FilterType};
use serde_json::{Value as V, json};
use std::{
    fmt::Write as _,
    fs,
    io::{Cursor, Read},
    os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

const KINDS: [&str; 2] = ["boot", "off"];
const MOST_LAYERS: usize = 40;
const MOST_IMAGES: usize = 90;
/// Of one picture, and of all of them together
const MOST_BYTES: u64 = 12 << 20;
const MOST_TOTAL: u64 = 80 << 20;
const MOST_SIDE: u32 = 4096;
/// Seconds the desktop can wait for the screen to finish
const MOST_HOLD: f64 = 4.0;
/// Pictures needed before this many seconds are loaded before anything is seen
const FIRST_INSTANT: f64 = 0.02;
/// A layer that is still empty
const NOTHING: &str = "nothing";
const PLACE: &str = "/var/lib/nakar/screens";

#[derive(Clone, Copy, Debug, PartialEq)]
enum Many {
    /// One of them at random, the same position in every layer that picks
    Pick,
    /// One after another
    Frames,
}
#[derive(Clone, Debug)]
struct Layer {
    images: Vec<String>,
    many: Many,
    cover: bool,
    x: f64,
    y: f64,
    at: f64,
    until: f64,
    fade: f64,
    play: f64,
    repeat: bool,
    zoom: f64,
    /// It is what the `leave` moment was showing when it finished; until there is one, its own picture or nothing
    left: bool,
}
#[derive(Clone, Debug)]
struct Scene {
    color: [u8; 3],
    hold: f64,
    layers: Vec<Layer>,
}

fn number(v: &V, key: &str, default: f64, from: f64, to: f64) -> Result<f64> {
    let Some(x) = v.get(key) else {
        return Ok(default);
    };
    x.as_f64()
        .filter(|n| (from..=to).contains(n))
        .with_context(|| format!("`{key}`: {from}..{to}"))
}

fn known(v: &V, keys: &[&str]) -> Result<()> {
    for k in v.as_object().context("{}")?.keys() {
        ensure!(keys.contains(&k.as_str()), "`{k}`?");
    }
    Ok(())
}

impl Scene {
    fn read(kind: &str, v: &V) -> Result<Self> {
        known(v, &["color", "hold", "layers"])?;
        let c = v["color"].as_str().unwrap_or("#000000");
        let hex = c.strip_prefix('#').filter(|h| h.len() == 6 && h.is_ascii());
        let n = hex
            .and_then(|h| u32::from_str_radix(h, 16).ok())
            .context("`color`: #rrggbb")?;
        let layers = v["layers"].as_array().context("`layers`")?;
        ensure!(
            (1..=MOST_LAYERS).contains(&layers.len()),
            "`layers`: 1..{MOST_LAYERS}"
        );
        let layers = layers.iter().map(Layer::read).collect::<Result<Vec<_>>>()?;
        ensure!(
            layers.iter().filter(|l| l.left).count() <= usize::from(kind == "off"),
            "`from`"
        );
        let mut picks = layers
            .iter()
            .filter(|l| l.many == Many::Pick && l.images.len() > 1)
            .map(|l| l.images.len());
        if let Some(first) = picks.next() {
            ensure!(
                picks.all(|n| n == first),
                nakar_language::t("Every `pick` list needs the same number of pictures")
            );
        }
        ensure!(
            layers.iter().map(|l| l.images.len()).sum::<usize>() <= MOST_IMAGES,
            nakar_language::tr!("{most} pictures at most", most = MOST_IMAGES)
        );
        Ok(Self {
            color: [(n >> 16) as u8, (n >> 8) as u8, n as u8],
            hold: number(v, "hold", 0.0, 0.0, MOST_HOLD)?,
            layers,
        })
    }
}
impl Layer {
    fn read(v: &V) -> Result<Self> {
        known(
            v,
            &[
                "image", "pick", "frames", "fit", "x", "y", "at", "until", "fade", "play",
                "repeat", "zoom", "from",
            ],
        )?;
        let left = match v.get("from") {
            None => false,
            Some(f) if f == "leave" => true,
            _ => bail!("`from`: leave"), // untranslated
        };
        let (many, what) = if v["frames"].is_array() {
            (Many::Frames, &v["frames"])
        } else if v["pick"].is_array() {
            (Many::Pick, &v["pick"])
        } else {
            (Many::Pick, &v["image"])
        };
        ensure!(
            !left || v["frames"].is_null() && v["pick"].is_null(),
            "`from`"
        );
        let images: Vec<String> = match what {
            V::String(s) => vec![s.clone()],
            V::Null if left => vec![NOTHING.into()],
            V::Array(a) => a
                .iter()
                .map(|x| x.as_str().map(str::to_owned).context("a picture"))
                .collect::<Result<_>>()?,
            _ => bail!(nakar_language::t(
                "A layer has no `image`, `pick`, or `frames`"
            )),
        };
        ensure!(
            !images.is_empty(),
            nakar_language::t("A layer has no `image`, `pick`, or `frames`")
        );
        for i in &images {
            ensure!(path_ok(i), "{i}");
        }
        let fit = v["fit"].as_str().unwrap_or("none");
        ensure!(["none", "cover"].contains(&fit), "fit");
        Ok(Self {
            images,
            many,
            cover: fit == "cover",
            x: number(v, "x", 0.5, -1.0, 2.0)?,
            y: number(v, "y", 0.5, -1.0, 2.0)?,
            at: number(v, "at", 0.0, 0.0, 60.0)?,
            until: number(v, "until", 0.0, 0.0, 3600.0)?,
            fade: number(v, "fade", 0.0, 0.0, 10.0)?,
            play: number(v, "play", 1.0, 0.02, 60.0)?,
            repeat: v["repeat"] == true,
            zoom: number(v, "zoom", 1.0, 0.2, 4.0)?,
            left,
        })
    }
    fn plain(&self, first: usize) -> V {
        let list: Vec<_> = (first..first + self.images.len())
            .map(|n| format!("{n}.img"))
            .collect();
        let what = match self.many {
            Many::Frames => "frames",
            Many::Pick if self.left => "image",
            Many::Pick => "pick",
        };
        let mut v = json!({what: list, "fit": if self.cover { "cover" } else { "none" },
            "x": self.x, "y": self.y, "at": self.at, "until": self.until, "fade": self.fade, "play": self.play,
            "repeat": self.repeat, "zoom": self.zoom});
        if self.left {
            v["image"] = v["image"][0].take();
            v["from"] = "leave".into();
        }
        v
    }
}

/// `boot/title.png`: inside the theme and with a plain name.
fn path_ok(p: &str) -> bool {
    !p.is_empty()
        && p.len() < 200
        && p.split('/').all(|s| {
            !s.is_empty()
                && !s.starts_with('.')
                && s.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
        })
}

/// What is wrong with the screens of this theme, if anything.
pub(super) fn check(raw: &V, dir: &Path) -> Result<()> {
    for kind in KINDS {
        let v = &raw["moments"][kind];
        if v.is_null() {
            continue;
        }
        let s = Scene::read(kind, v).with_context(|| format!("moments.{kind}"))?;
        for i in s.layers.iter().flat_map(|l| &l.images) {
            ensure!(i == NOTHING || dir.join(i).is_file(), "moments.{kind}: {i}");
        }
    }
    Ok(())
}

// ── the person's side ──

fn waiting_room() -> Result<PathBuf> {
    let run = std::env::var_os("XDG_RUNTIME_DIR").context("XDG_RUNTIME_DIR")?;
    Ok(PathBuf::from(run).join("nakar-screens"))
}

fn installed() -> PathBuf {
    std::env::var_os("NAKAR_SCREENS_DIR").map_or_else(|| PLACE.into(), PathBuf::from)
}

/// Same theme, same pictures, same choice: nothing to do.
fn mark(scenes: &[(&str, Scene)], dir: &Path) -> String {
    let mut all = String::from("1");
    for (kind, s) in scenes {
        let _ = write!(all, "|{kind}{s:?}");
        for i in s.layers.iter().flat_map(|l| &l.images) {
            if let Ok(m) = fs::metadata(dir.join(i)) {
                let _ = write!(all, "|{}.{}.{}", m.len(), m.mtime(), m.mtime_nsec());
            }
        }
    }
    let _ = write!(all, "|{}", dir.display());
    // FNV-1a: only to notice that something changed
    let n = all.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)
    });
    format!("{n:016x}")
}

/// `nakar desktop themes screens`: those of the theme in use, minus what the person turned off.
pub(super) fn offer(dir: &Path, raw: &V, off: &[String]) -> Result<V> {
    let mut scenes = Vec::new();
    for kind in KINDS {
        // Turning off is one thing for the person: what the desktop draws and what remains after it
        let switch = if kind == "off" { "leave" } else { kind };
        let v = &raw["moments"][kind];
        if !v.is_null() && !off.iter().any(|o| o == switch) {
            scenes.push((
                kind,
                Scene::read(kind, v).with_context(|| format!("moments.{kind}"))?,
            ));
        }
    }
    let there = fs::read_to_string(installed().join("mark")).unwrap_or_default();
    let new = if scenes.is_empty() {
        String::new()
    } else {
        mark(&scenes, dir)
    };
    if new == there.trim() {
        return Ok(json!({"ok": true, "changed": false}));
    }
    let room = clean_room()?;
    let mut all = json!({"mark": new, "scenes": {}});
    let mut n = 0;
    for (kind, s) in &scenes {
        let mut layers = Vec::new();
        for l in &s.layers {
            layers.push(l.plain(n));
            for i in &l.images {
                let to = room.join(format!("{n}.img"));
                if i == NOTHING {
                    DynamicImage::new_rgba8(1, 1).save_with_format(&to, ImageFormat::Png)?;
                } else {
                    fs::copy(dir.join(i), &to).with_context(|| i.to_string())?;
                }
                n += 1;
            }
        }
        let c = s.color;
        all["scenes"][*kind] = json!({"color": format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2]), "hold": s.hold, "layers": layers});
    }
    fs::write(room.join("scenes.json"), serde_json::to_vec(&all)?)?;
    hand_over(&room)?;
    Ok(json!({"ok": true, "changed": true, "on": scenes.iter().map(|s| s.0).collect::<Vec<_>>()}))
}

fn clean_room() -> Result<PathBuf> {
    let room = waiting_room()?;
    let _ = fs::remove_dir_all(&room);
    fs::create_dir(&room)?;
    fs::set_permissions(&room, fs::Permissions::from_mode(0o700))?;
    Ok(room)
}

fn hand_over(room: &Path) -> Result<()> {
    let who = std::env::var("USER").context("USER")?;
    let done = Command::new("systemctl")
        .args(["start", "--no-ask-password"])
        .arg(format!("nakar-screens@{who}.service"))
        .stdout(Stdio::null())
        .output()?;
    let _ = fs::remove_dir_all(room);
    ensure!(
        done.status.success(),
        nakar_language::t("Couldn't prepare the startup screen")
    );
    Ok(())
}

/// `nakar desktop themes screens-left PICTURE`: what the `leave` moment left on screen goes on while the computer turns off.
pub(super) fn left(picture: &Path) -> Result<V> {
    if !installed().join("left").is_file() {
        return Ok(json!({"ok": true, "changed": false}));
    }
    let room = clean_room()?;
    fs::copy(picture, room.join("left.img"))?;
    hand_over(&room)?;
    Ok(json!({"ok": true, "changed": true}))
}

// ── the system's side ──

/// A file from someone else's folder: a real one, theirs and of a reasonable size.
pub(super) fn theirs(p: &Path, uid: u32, most: u64) -> Result<Vec<u8>> {
    let f = fs::OpenOptions::new()
        .read(true)
        .custom_flags((rustix::fs::OFlags::NOFOLLOW | rustix::fs::OFlags::NONBLOCK).bits() as i32)
        .open(p)?;
    let m = f.metadata()?;
    ensure!(
        m.is_file() && m.uid() == uid && m.len() <= most,
        "{}",
        p.display()
    );
    let mut b = Vec::new();
    f.take(most).read_to_end(&mut b)?;
    Ok(b)
}

/// Decoded and saved again: what Plymouth opens was written by us. Returns its size.
fn redraw(b: &[u8], cover: bool, to: &Path) -> Result<(u32, u32)> {
    let mut r = image::ImageReader::new(Cursor::new(b)).with_guessed_format()?;
    ensure!(
        matches!(
            r.format(),
            Some(ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::WebP)
        ),
        "PNG|JPEG|WebP"
    );
    let mut l = image::Limits::default();
    l.max_image_width = Some(MOST_SIDE);
    l.max_image_height = Some(MOST_SIDE);
    l.max_alloc = Some(256 << 20);
    r.limits(l);
    let mut i = r.decode()?;
    if cover && i.height() > 1080 {
        let w = (f64::from(i.width()) * 1080.0 / f64::from(i.height())).round() as u32;
        i = i.resize_exact(w.max(1), 1080, FilterType::Lanczos3);
    }
    // Plymouth reads 8 bits per channel
    let i = if i.color().has_alpha() {
        DynamicImage::ImageRgba8(i.into_rgba8())
    } else {
        DynamicImage::ImageRgb8(i.into_rgb8())
    };
    i.save_with_format(to, ImageFormat::Png)?;
    Ok((i.width(), i.height()))
}

const COMMON: &str = include_str!("screens.script");
const PLYMOUTH_THEME: &str = concat!(
    "[Plymouth Theme]\n",
    "Name=NakarOS\n",
    "ModuleName=script\n\n[script]\n"
);
const PLYMOUTH_DAEMON: &str = "[Daemon]\nShowDelay=0\nDeviceTimeout=8\nTheme=nakaros-theme\n";

/// Our words in Plymouth's language: only numbers leave the description.
///
/// Decoding every picture before showing any would leave the screen black for seconds on a slow computer: those of the first instant go
/// first, and the rest arrive one by one, in the order they are needed, with the scene already in sight.
fn script(kind: &str, s: &Scene) -> String {
    let mut o = String::new();
    let k = kind;
    let picks = s
        .layers
        .iter()
        .find(|l| l.many == Many::Pick && l.images.len() > 1)
        .map_or(1, |l| l.images.len());
    let c = s.color.map(|c| f64::from(c) / 255.0);
    let _ = writeln!(o, "fun nk_{k}_load() {{");
    let _ = writeln!(
        o,
        "  Window.SetBackgroundTopColor({0:.4}, {1:.4}, {2:.4}); Window.SetBackgroundBottomColor({0:.4}, {1:.4}, {2:.4});",
        c[0], c[1], c[2]
    );
    let _ = writeln!(o, "  global.nk_picked = nk_pick({picks});");
    // When each picture is needed, and how it is loaded
    let mut queue: Vec<(f64, String)> = Vec::new();
    let mut n = 0;
    for (i, l) in s.layers.iter().enumerate() {
        let frames = if l.many == Many::Frames {
            l.images.len()
        } else {
            1
        };
        let _ = writeln!(
            o,
            "  l.cover = {}; l.x = {:.4}; l.y = {:.4}; l.at = {:.3}; l.until = {:.3}; l.fade = {:.3}; l.play = {:.3}; l.repeat = {}; l.zoom = {:.3}; l.count = {frames}; l.z = {}; global.nk_layer[{i}] = nk_ready(l); l = NULL;",
            u8::from(l.cover),
            l.x,
            l.y,
            l.at,
            l.until,
            l.fade,
            l.play,
            u8::from(l.repeat),
            l.zoom,
            100 + i
        );
        if l.many == Many::Pick && l.images.len() > 1 {
            let mut one = String::new();
            for j in 0..l.images.len() {
                let _ = write!(
                    one,
                    "if (global.nk_picked == {j}) nk_put({i}, 0, \"{kind}-{}.png\"); ",
                    n + j
                );
            }
            queue.push((l.at, one));
        } else {
            for j in 0..l.images.len() {
                queue.push((
                    l.at + l.play * j as f64 / frames as f64,
                    format!("nk_put({i}, {j}, \"{kind}-{}.png\"); ", n + j),
                ));
            }
        }
        n += l.images.len();
    }
    queue.sort_by(|a, b| a.0.total_cmp(&b.0));
    let first = queue.iter().filter(|q| q.0 < FIRST_INSTANT).count();
    let _ = writeln!(
        o,
        "  global.nk_count = {}; global.nk_images = {}; global.nk_loaded = 0;\n  while (global.nk_loaded < {first}) {{ nk_{k}_image(global.nk_loaded); global.nk_loaded++; }}\n}}",
        s.layers.len(),
        queue.len()
    );
    let _ = writeln!(o, "fun nk_{k}_image(n) {{");
    for (q, (_, load)) in queue.iter().enumerate() {
        let _ = writeln!(o, "  if (n == {q}) {{ {load}return; }}");
    }
    o.push_str("}\n");
    o
}

pub(super) fn uid_of(who: &str) -> Result<u32> {
    ensure!(
        !who.is_empty()
            && !who.starts_with('-')
            && who
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b)),
        "PERSON"
    );
    let all = fs::read_to_string("/etc/passwd")?;
    all.lines()
        .map(|l| l.split(':').collect::<Vec<_>>())
        .find(|f| f[0] == who)
        .and_then(|f| f.get(2)?.parse().ok())
        .context("PERSON")
}
/// `nakar desktop themes screens-keep PERSON`, as root.
pub(super) fn keep(who: &str) -> Result<()> {
    let uid = uid_of(who)?;
    let ours = std::env::var_os("NAKAR_BOOT_THEME").context("NAKAR_BOOT_THEME")?;
    keep_from(
        &Path::new("/run/user")
            .join(uid.to_string())
            .join("nakar-screens"),
        uid,
        Path::new(&ours),
        &installed(),
    )
}

fn keep_from(room: &Path, uid: u32, ours: &Path, place: &Path) -> Result<()> {
    let d = fs::symlink_metadata(room)?;
    ensure!(d.is_dir() && d.uid() == uid, "{}", room.display());
    // Only the last picture of the desktop, over the one that was there
    if !room.join("scenes.json").exists() {
        let b = theirs(&room.join("left.img"), uid, MOST_BYTES)?;
        let to = place.join("theme/nakaros-theme");
        let name = fs::read_to_string(place.join("left"))?;
        ensure!(path_ok(&name) && !name.contains('/'), "left");
        redraw(&b, true, &to.join("left.new"))?;
        fs::rename(to.join("left.new"), to.join(name))?;
        return Ok(());
    }
    let all: V = serde_json::from_slice(&theirs(&room.join("scenes.json"), uid, 1 << 20)?)?;
    let mut scenes = Vec::new();
    for kind in KINDS {
        if !all["scenes"][kind].is_null() {
            scenes.push((kind, Scene::read(kind, &all["scenes"][kind])?));
        }
    }
    fs::create_dir_all(place)?;
    let conf = place.join("plymouthd.conf");
    if scenes.is_empty() {
        // First the one that points to the rest
        for f in [&conf, &place.join("mark"), &place.join("left")] {
            if f.exists() {
                fs::remove_file(f)?;
            }
        }
        for d in ["theme", ".new"] {
            let _ = fs::remove_dir_all(place.join(d));
        }
        return Ok(());
    }
    let mark = all["mark"]
        .as_str()
        .filter(|m| m.len() == 16 && m.bytes().all(|b| b.is_ascii_hexdigit()))
        .context("mark")?;
    let new = place.join(".new");
    let _ = fs::remove_dir_all(&new);
    let to = new.join("nakaros-theme");
    fs::create_dir_all(&to)?;
    // Ours goes first: the password of the disk, and what is seen when a scene is missing
    let mut text = String::new();
    for e in fs::read_dir(ours)?.flatten() {
        let n = e.file_name();
        if n == "nakaros.script" {
            text = fs::read_to_string(e.path())?;
        } else if n != "nakaros.plymouth" {
            fs::write(to.join(&n), fs::read(e.path())?)?;
        }
    }
    ensure!(!text.is_empty(), "nakaros.script");
    text.push_str("\n\n");
    let mut total = 0;
    let mut left = None;
    for (kind, s) in &scenes {
        let mut n = 0;
        for l in &s.layers {
            for i in &l.images {
                ensure!(!i.contains('/'), "{i}");
                let b = theirs(&room.join(i), uid, MOST_BYTES)?;
                total += b.len() as u64;
                ensure!(total <= MOST_TOTAL, "> {} MB", MOST_TOTAL >> 20);
                redraw(&b, l.cover, &to.join(format!("{kind}-{n}.png")))?;
                if l.left {
                    left = Some(format!("{kind}-{n}.png"));
                }
                n += 1;
            }
        }
        text.push_str(&script(kind, s));
    }
    for kind in KINDS {
        let has = u8::from(scenes.iter().any(|s| s.0 == kind));
        let _ = writeln!(text, "nk_has_{kind} = {has};");
        if has == 0 {
            let _ = writeln!(
                text,
                "fun nk_{kind}_load() {{ }}\nfun nk_{kind}_image(n) {{ }}"
            );
        }
    }
    text.push_str(COMMON);
    fs::write(to.join("nakaros-theme.script"), text)?;
    let theme = place.join("theme/nakaros-theme");
    fs::write(
        to.join("nakaros-theme.plymouth"),
        format!(
            "{PLYMOUTH_THEME}ImageDir={0}\nScriptFile={0}/nakaros-theme.script\n",
            theme.display()
        ),
    )?;
    let hold = scenes
        .iter()
        .find(|s| s.0 == "boot")
        .map_or(0.0, |s| s.1.hold);
    // While it changes, ours is the one in use
    if conf.exists() {
        fs::remove_file(&conf)?;
    }
    let _ = fs::remove_dir_all(place.join("theme"));
    fs::rename(&new, place.join("theme"))?;
    fs::write(place.join("hold"), format!("{hold}\n"))?;
    match left {
        Some(name) => fs::write(place.join("left"), name)?,
        None if place.join("left").exists() => fs::remove_file(place.join("left"))?,
        None => {}
    }
    super::themes::write_atomic(&place.join("mark"), mark.as_bytes())?;
    super::themes::write_atomic(
        &conf,
        format!(
            "{PLYMOUTH_DAEMON}ThemeDir={}\n",
            place.join("theme").display()
        )
        .as_bytes(),
    )?;
    for f in [conf, place.join("mark")] {
        fs::set_permissions(f, fs::Permissions::from_mode(0o644))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(p: &Path, w: u32, h: u32) {
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        DynamicImage::new_rgba8(w, h)
            .save_with_format(p, ImageFormat::Png)
            .unwrap();
    }
    fn me() -> u32 {
        rustix::process::getuid().as_raw()
    }

    #[test]
    fn says_what_is_wrong_and_never_leaves_the_theme() {
        for (bad, why) in [
            (json!({"layers": []}), "layers"),
            (json!({"layers": [{}]}), "image"),
            (json!({"layers": [{"image": "../x.png"}]}), "../x.png"),
            (json!({"layers": [{"image": "/etc/x"}]}), "/etc/x"),
            (json!({"layers": [{"image": "a\".png"}]}), "a\""),
            (json!({"layers": [{"image": "a.png", "x": 9}]}), "x"),
            (json!({"layers": [{"image": "a.png", "run": 1}]}), "run"),
            (json!({"layers": [{"from": "leave"}]}), "from"),
            (json!({"layers": [{"from": "/etc/x"}]}), "from"),
            (
                json!({"color": "red", "layers": [{"image": "a.png"}]}),
                "color",
            ),
            (
                json!({"layers": [{"pick": ["a.png", "b.png"]}, {"pick": ["a.png", "b.png", "c.png"]}]}),
                "pick",
            ),
        ] {
            let e = format!("{:#}", Scene::read("boot", &bad).unwrap_err());
            assert!(e.contains(why), "{bad}: {e}");
        }
        assert!(
            Scene::read(
                "boot",
                &json!({"layers": [{"image": "boot/a-1.png", "fade": 0.3}]})
            )
            .is_ok()
        );
        assert!(
            Scene::read(
                "off",
                &json!({"layers": [{"from": "leave", "fit": "cover"}]})
            )
            .is_ok()
        );
    }

    #[test]
    fn writes_the_screens_and_takes_them_away() {
        let t = tempfile::tempdir().unwrap();
        let (room, ours, place) = (t.path().join("r"), t.path().join("o"), t.path().join("p"));
        for (n, w, h) in [(0, 1650, 1100), (1, 40, 40), (2, 40, 40), (3, 9, 9)] {
            picture(&room.join(format!("{n}.img")), w, h);
        }
        picture(&ours.join("symbol.png"), 4, 4);
        fs::write(ours.join("nakaros.script"), "# ours\n").unwrap();
        fs::write(ours.join("nakaros.plymouth"), "x").unwrap();
        let boot = json!({"color": "#102030", "hold": 2, "layers": [{"image": "0.img", "fit": "cover"}, {"pick": ["1.img", "2.img"], "at": 1.5}]});
        let all = json!({"mark": "0123456789abcdef", "scenes": {"boot": boot, "off": {"layers": [{"frames": ["3.img"]}]}}});
        fs::write(room.join("scenes.json"), all.to_string()).unwrap();
        keep_from(&room, me(), &ours, &place).unwrap();
        let d = place.join("theme/nakaros-theme");
        assert_eq!(
            image::image_dimensions(d.join("boot-0.png")).unwrap(),
            (1620, 1080)
        );
        assert!(
            d.join("boot-2.png").is_file()
                && d.join("off-0.png").is_file()
                && d.join("symbol.png").is_file()
        );
        let s = fs::read_to_string(d.join("nakaros-theme.script")).unwrap();
        assert!(
            s.starts_with("# ours") && s.contains("nk_pick(2)") && s.contains("nk_has_off = 1")
        );
        // What is seen first is loaded first; the rest, with the scene already in sight
        assert!(s.contains("while (global.nk_loaded < 1)"));
        assert!(s.contains("if (n == 0) { nk_put(0, 0, \"boot-0.png\"); return; }"));
        assert!(s.contains(
            "if (n == 1) { if (global.nk_picked == 0) nk_put(1, 0, \"boot-1.png\"); if (global.nk_picked == 1) nk_put(1, 0, \"boot-2.png\"); return; }"
        ));
        assert!(
            fs::read_to_string(place.join("plymouthd.conf"))
                .unwrap()
                .contains("Theme=nakaros-theme")
        );
        assert_eq!(fs::read_to_string(place.join("hold")).unwrap(), "2\n");

        // A link instead of a picture, or something that is not one: nothing changes
        fs::remove_file(room.join("3.img")).unwrap();
        std::os::unix::fs::symlink("/etc/passwd", room.join("3.img")).unwrap();
        assert!(keep_from(&room, me(), &ours, &place).is_err());
        fs::remove_file(room.join("3.img")).unwrap();
        fs::write(room.join("3.img"), "#!/bin/sh").unwrap();
        assert!(keep_from(&room, me(), &ours, &place).is_err());
        assert!(place.join("plymouthd.conf").is_file());

        // The picture that the desktop leaves takes its place, and nothing else changes
        picture(&room.join("3.img"), 9, 9);
        let s = Scene::read(
            "off",
            &json!({"layers": [{"image": "x.png"}, {"from": "leave", "fit": "cover"}]}),
        )
        .unwrap();
        let layers = json!([s.layers[0].plain(2), s.layers[1].plain(3)]);
        let all = json!({"mark": "0123456789abcdef", "scenes": {"off": {"layers": layers}}});
        fs::write(room.join("scenes.json"), all.to_string()).unwrap();
        keep_from(&room, me(), &ours, &place).unwrap();
        fs::remove_file(room.join("scenes.json")).unwrap();
        picture(&room.join("left.img"), 320, 180);
        keep_from(&room, me(), &ours, &place).unwrap();
        let of = |n| image::image_dimensions(d.join(format!("off-{n}.png"))).unwrap();
        assert_eq!((of(0), of(1)), ((40, 40), (320, 180)));

        fs::write(room.join("scenes.json"), r#"{"mark":"","scenes":{}}"#).unwrap();
        keep_from(&room, me(), &ours, &place).unwrap();
        assert!(
            !place.join("plymouthd.conf").exists()
                && !place.join("theme").exists()
                && !place.join("mark").exists()
                && !place.join("left").exists()
        );
    }
}

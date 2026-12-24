//! The files handed to Nako: `nakar errand look FILE…` says what can be done with them and `nakar errand make WHAT FILE…`
//! does it. The result goes next to the original, which is never touched. Videos report progress: `{"progress": 0.4}`.
use crate::*;
use anyhow::{bail, ensure};
use image::{DynamicImage, ImageDecoder, ImageReader};
use std::{
    io::{BufRead, BufReader, BufWriter, Read},
    os::unix::process::CommandExt,
    process::{Command, Stdio},
    time::Duration,
};

/// The longest side of a shrunken photo or video: plenty for sharing or posting on the web.
const SIDE: u32 = 1920;
const SIDE_VIDEO: u32 = 1280;

// untranslated: from here
const IMAGES: &[&str] = &[
    "jpg", "jpeg", "png", "webp", "bmp", "gif", "tif", "tiff", "heic", "heif", "avif", "jxl",
];
const VIDEOS: &[&str] = &[
    "mp4", "mkv", "webm", "mov", "avi", "m4v", "wmv", "flv", "mpg", "mpeg", "ts", "3gp",
];
const AUDIOS: &[&str] = &[
    "mp3", "flac", "ogg", "opus", "m4a", "wav", "aac", "wma", "aiff",
];
const OFFICE: &[&str] = &[
    "doc", "docx", "odt", "rtf", "xls", "xlsx", "ods", "ppt", "pptx", "odp",
];
// untranslated: to here

fn family(p: &Path) -> &'static str {
    if p.is_dir() {
        return "folder";
    }
    let e = extension(p);
    let es = |l: &[&str]| l.contains(&e.as_str());
    if es(IMAGES) {
        "image"
    } else if es(VIDEOS) {
        "video"
    } else if es(AUDIOS) {
        "audio"
    } else if e == "pdf" {
        "pdf"
    } else if es(OFFICE) {
        "office"
    } else {
        "other"
    }
}

fn has(program: &str) -> bool {
    env::var_os("PATH").is_some_and(|p| env::split_paths(&p).any(|d| d.join(program).is_file()))
}

fn look(l: &[PathBuf]) -> Result<V> {
    ensure!(!l.is_empty(), t("You haven't given me anything"));
    for p in l {
        ensure!(p.exists(), t("That's not there any more"));
    }
    let families: Vec<&str> = l.iter().map(|p| family(p)).collect();
    let all = |c: &str| families.iter().all(|x| *x == c);
    let e = extension(&l[0]);
    let mut can: Vec<&str> = vec![];
    if all("image") {
        can.push("shrink");
        if l.len() == 1 && !matches!(e.as_str(), "jpg" | "jpeg") {
            can.push("jpg");
        }
        if l.len() == 1 && e != "png" {
            can.push("png");
        }
        can.push("pdf");
    } else if all("pdf") && l.len() == 1 {
        can.extend(["shrink", "images"]);
    } else if families.iter().all(|c| matches!(*c, "pdf" | "image")) {
        can.push("pdf");
    } else if all("video") && l.len() == 1 {
        can.extend(["shrink", "sound", "gif"]);
    } else if all("audio") && l.len() == 1 {
        can.push(if e == "mp3" { "wav" } else { "mp3" });
    } else if all("office") && l.len() == 1 && (has("soffice") || has("libreoffice")) {
        can.push("pdf");
    }
    if !(l.len() == 1 && matches!(e.as_str(), "zip" | "7z" | "rar" | "gz" | "xz" | "zst")) {
        can.push("zip");
    }
    if l.len() == 1 && families[0] == "image" {
        can.push("bottle");
    }
    let family = if families.iter().all(|c| *c == families[0]) {
        families[0]
    } else {
        "several"
    };
    Ok(
        json!({"family": family, "howmany": l.len(), "name": name(&l[0]), "size": l.iter().map(|p| size(p)).sum::<u64>(), "can": can}),
    )
}

fn name(p: &Path) -> String {
    p.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}
fn size(p: &Path) -> u64 {
    fs::metadata(p).map_or(0, |m| if m.is_file() { m.len() } else { 0 })
}

/// Where work happens: if cut short, nothing is left visible. Old leftovers are cleaned at startup.
fn taller() -> Result<tempfile::TempDir> {
    let d = folder("XDG_CACHE_HOME", ".cache")?.join("errands");
    fs::create_dir_all(&d)?;
    for e in fs::read_dir(&d)?.flatten() {
        let old = e
            .metadata()
            .and_then(|m| m.modified())
            .is_ok_and(|m| m.elapsed().is_ok_and(|e| e > Duration::from_secs(86_400)));
        if old {
            let _ = fs::remove_dir_all(e.path());
        }
    }
    Ok(tempfile::tempdir_in(d)?)
}

/// Next to the original; if that cannot be written (a write-protected USB), in the home folder.
fn output(near: &Path, name: &str) -> Result<PathBuf> {
    let dir = near.parent().context(t("Couldn't save"))?;
    let c = std::ffi::CString::new(dir.as_os_str().as_encoded_bytes())?;
    // SAFETY: the path ends in null and we only check whether it is writable
    let can = unsafe { libc::access(c.as_ptr(), libc::W_OK) } == 0;
    Ok(free(
        &if can { dir.to_path_buf() } else { house()? }.join(name),
    ))
}
fn delivery(de: &Path, a: PathBuf) -> Result<PathBuf> {
    let a = free(&a);
    if fs::rename(de, &a).is_err() {
        fs::copy(de, &a).with_context(|| t("The result couldn't be saved").to_string())?;
    }
    Ok(a)
}
fn trunk(p: &Path) -> String {
    p.file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

/// A program that exits with us if we are closed.
fn program(which: &str) -> Command {
    let mut c = Command::new(which);
    // SAFETY: only asks to die with whoever launches it
    unsafe {
        c.pre_exec(|| {
            libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL);
            Ok(())
        });
    }
    c.stdin(Stdio::null());
    c
}

fn ffmpeg(args: &[&std::ffi::OsStr], lasts: f64) -> Result<()> {
    let mut child = program("ffmpeg")
        .args([
            "-nostdin",
            "-v",
            "error",
            "-y",
            "-progress",
            "pipe:1",
            "-nostats",
        ])
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context(t("A tool is missing for that"))?;
    let output = child.stdout.take().context("ffmpeg")?;
    let mut before = 0.0;
    for l in BufReader::new(output).lines().map_while(Result::ok) {
        let Some(us) = l
            .strip_prefix("out_time_us=")
            .and_then(|n| n.parse::<f64>().ok())
        else {
            continue;
        };
        let va = (us / 1e6 / lasts.max(0.01)).clamp(0.0, 1.0);
        if lasts > 0.0 && va - before >= 0.02 {
            before = va;
            println!("{}", json!({"progress": (va * 100.0).round() / 100.0}));
        }
    }
    let mut bad = String::new();
    if let Some(mut e) = child.stderr.take() {
        let _ = e.read_to_string(&mut bad);
    }
    if !child.wait()?.success() {
        eprintln!("{bad}");
        bail!(t("I couldn't manage that file"));
    }
    Ok(())
}
fn lasts(p: &Path) -> f64 {
    program("ffprobe")
        .args([
            "-v",
            "error",
            "-show_entries",
            "format=duration",
            "-of",
            "csv=p=0",
        ])
        .arg(p)
        .output()
        .ok()
        .and_then(|o| String::from_utf8_lossy(&o.stdout).trim().parse().ok())
        .unwrap_or(0.0)
}

/// The photo, upright. What cannot be decoded here (HEIC, AVIF…) is converted by ffmpeg.
fn photo(p: &Path, taller: &Path) -> Result<DynamicImage> {
    let opens = |p: &Path| -> Result<DynamicImage> {
        let mut d = ImageReader::open(p)?
            .with_guessed_format()?
            .into_decoder()?;
        let turns = d.orientation()?;
        let mut i = DynamicImage::from_decoder(d)?;
        i.apply_orientation(turns);
        Ok(i)
    };
    opens(p).or_else(|_| {
        let png = taller.join("open.png");
        ffmpeg(
            &[
                "-i".as_ref(),
                p.as_os_str(),
                "-frames:v".as_ref(),
                "1".as_ref(),
                png.as_os_str(),
            ],
            0.0,
        )?;
        opens(&png)
    })
}
fn transparent(i: &DynamicImage) -> bool {
    i.color().has_alpha() && i.to_rgba8().pixels().any(|p| p[3] < 250)
}
/// On white if anything is transparent: JPG cannot be.
fn saves_jpg(i: &DynamicImage, a: &Path, quality: u8) -> Result<()> {
    let rgb = if transparent(i) {
        let mut background =
            image::RgbaImage::from_pixel(i.width(), i.height(), image::Rgba([255; 4]));
        image::imageops::overlay(&mut background, &i.to_rgba8(), 0, 0);
        DynamicImage::ImageRgba8(background).to_rgb8()
    } else {
        i.to_rgb8()
    };
    let mut f = BufWriter::new(fs::File::create(a)?);
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut f, quality).encode_image(&rgb)?;
    Ok(f.flush()?)
}
/// A JPG photo, upright, without location metadata and with longest side at most `side`.
pub fn small_photo(p: &Path, a: &Path, side: u32) -> Result<()> {
    let taller = taller()?;
    let i = photo(p, taller.path())?;
    let i = if i.width().max(i.height()) > side {
        i.resize(side, side, image::imageops::FilterType::CatmullRom)
    } else {
        i
    };
    saves_jpg(&i, a, 82)
}

fn shrink_photo(p: &Path, d: &Path) -> Result<PathBuf> {
    let i = photo(p, d)?;
    let i = if i.width().max(i.height()) > SIDE {
        i.resize(SIDE, SIDE, image::imageops::FilterType::CatmullRom)
    } else {
        i
    };
    let h;
    if transparent(&i) {
        let png = d.join("with-background-light.png");
        i.save(&png)?;
        h = d.join("done.webp");
        ffmpeg(
            &[
                "-i".as_ref(),
                png.as_os_str(),
                "-c:v".as_ref(),
                "libwebp".as_ref(),
                "-quality".as_ref(),
                "82".as_ref(),
                h.as_os_str(),
            ],
            0.0,
        )?;
    } else {
        h = d.join("done.jpg");
        saves_jpg(&i, &h, 80)?;
    }
    Ok(h)
}

/// Documents already knows about PDF: ask it, in another process.
fn documents(what: &str, de: &Path, a: &Path) -> Result<()> {
    let r = program(&nakar()?)
        .args(["documents", "make", what])
        .arg(de)
        .arg(a)
        .output()?;
    said(&r.stdout)
}
fn nakar() -> Result<String> {
    Ok(match env::var("NAKAR_BIN") {
        Ok(b) if !b.is_empty() => b,
        _ => env::current_exe()?.to_string_lossy().into_owned(),
    })
}
fn said(output: &[u8]) -> Result<()> {
    let v: V = serde_json::from_slice(output).unwrap_or_default();
    ensure!(
        v["ok"] == true,
        "{}",
        v["error"]
            .as_str()
            .unwrap_or(t("I couldn't manage that file"))
    );
    Ok(())
}

fn make(what: &str, l: &[PathBuf]) -> Result<V> {
    ensure!(!l.is_empty(), t("You haven't given me anything"));
    let l: Vec<PathBuf> = l
        .iter()
        .map(std::path::absolute)
        .collect::<std::io::Result<_>>()?;
    for p in &l {
        ensure!(p.exists(), t("That's not there any more"));
    }
    let taller = taller()?;
    let d = taller.path();
    let p = &l[0];
    let o = |s: &'static str| std::ffi::OsStr::new(s);
    let mut done: Vec<PathBuf> = vec![];
    let mut equal = 0;
    match (what, family(p)) {
        ("shrink", "image") => {
            for (i, p) in l.iter().enumerate() {
                let h = shrink_photo(p, d)?;
                if size(&h) * 100 > size(p) * 92 {
                    equal += 1; // no need to bother: the original stays
                    continue;
                }
                done.push(delivery(
                    &h,
                    output(
                        p,
                        &format!("{} {}.{}", trunk(p), t("(smaller)"), extension(&h)),
                    )?,
                )?);
                if l.len() > 1 {
                    println!("{}", json!({"progress": (i + 1) as f64 / l.len() as f64}));
                }
            }
            ensure!(
                !done.is_empty(),
                "{}",
                if l.len() == 1 {
                    t("It's already tiny: it can't shrink more without it showing")
                } else {
                    t("They're already tiny: they can't shrink more without it showing")
                }
            );
        }
        ("jpg", "image") => {
            let h = d.join("h.jpg");
            saves_jpg(&photo(p, d)?, &h, 92)?;
            done.push(delivery(&h, output(p, &format!("{}.jpg", trunk(p)))?)?);
        }
        ("png", "image") => {
            let h = d.join("h.png");
            photo(p, d)?.save(&h)?;
            done.push(delivery(&h, output(p, &format!("{}.png", trunk(p)))?)?);
        }
        ("pdf", "image" | "pdf") => {
            // photos upright and at a reasonable size, so the PDF does not get huge
            let mut sheets = vec![];
            for (i, p) in l.iter().enumerate() {
                if family(p) == "image" {
                    let h = d.join(format!("{i:04}.jpg"));
                    small_photo(p, &h, 2600)?;
                    sheets.push(h);
                } else {
                    sheets.push(p.clone());
                }
            }
            let h = d.join("h.pdf");
            let mut c = program(&nakar()?);
            let mut c = c
                .args(["documents", "join"])
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()?;
            writeln!(
                c.stdin.take().context("stdin")?, // untranslated
                "{}",
                json!({"files": sheets, "to": h, "alone": true})
            )?;
            said(&c.wait_with_output()?.stdout)?;
            let n = if l.len() == 1 {
                format!("{}.pdf", trunk(p))
            } else {
                format!("{}.pdf", t("All together"))
            };
            done.push(delivery(&h, output(p, &n)?)?);
        }
        ("shrink", "pdf") => {
            let h = d.join("h.pdf");
            documents("light", p, &h)?;
            ensure!(
                size(&h) * 100 <= size(p) * 95,
                t("It's already tiny: it can't shrink more without it showing")
            );
            done.push(delivery(
                &h,
                output(p, &format!("{} {}.pdf", trunk(p), t("(small)")))?,
            )?);
        }
        ("images", "pdf") => {
            let h = d.join("sheets");
            documents("images", p, &h)?;
            let mut sheets: Vec<PathBuf> = fs::read_dir(&h)?.flatten().map(|e| e.path()).collect();
            sheets.sort();
            ensure!(!sheets.is_empty(), t("I couldn't manage that file"));
            if sheets.len() == 1 {
                done.push(delivery(
                    &sheets[0],
                    output(p, &format!("{}.jpg", trunk(p)))?,
                )?);
            } else {
                let en = output(p, &trunk(p))?;
                fs::create_dir(&en)?;
                for x in &sheets {
                    delivery(x, en.join(name(x)))?;
                }
                done.push(en);
            }
        }
        ("pdf", "office") => {
            let h = d.join("h.pdf");
            documents("pdf", p, &h)?;
            done.push(delivery(&h, output(p, &format!("{}.pdf", trunk(p)))?)?);
        }
        ("shrink", "video") => {
            let h = d.join("h.mp4");
            let scale = format!(
                "scale='if(gt(iw,ih),min({SIDE_VIDEO},iw),-2)':'if(gt(iw,ih),-2,min({SIDE_VIDEO},ih))',scale=trunc(iw/2)*2:trunc(ih/2)*2"
            );
            ffmpeg(
                &[
                    o("-i"),
                    p.as_os_str(),
                    o("-map"),
                    o("0:v:0"),
                    o("-map"),
                    o("0:a:0?"),
                    o("-vf"),
                    scale.as_ref(),
                    o("-c:v"),
                    o("libx264"),
                    o("-preset"),
                    o("veryfast"),
                    o("-crf"),
                    o("27"),
                    o("-pix_fmt"),
                    o("yuv420p"),
                    o("-c:a"),
                    o("aac"),
                    o("-b:a"),
                    o("128k"),
                    o("-movflags"),
                    o("+faststart"),
                    h.as_os_str(),
                ],
                lasts(p),
            )?;
            ensure!(
                size(&h) * 100 <= size(p) * 92,
                t("It's already tiny: it can't shrink more without it showing")
            );
            done.push(delivery(
                &h,
                output(p, &format!("{} {}.mp4", trunk(p), t("(small)")))?,
            )?);
        }
        ("sound", "video") | ("mp3", "audio") => {
            let h = d.join("h.mp3");
            ffmpeg(
                &[
                    o("-i"),
                    p.as_os_str(),
                    o("-map"),
                    o("0:a:0"),
                    o("-vn"),
                    o("-c:a"),
                    o("libmp3lame"),
                    o("-q:a"),
                    o("2"),
                    h.as_os_str(),
                ],
                lasts(p),
            )
            .with_context(|| t("There's no sound in there to extract").to_string())?;
            done.push(delivery(&h, output(p, &format!("{}.mp3", trunk(p)))?)?);
        }
        ("wav", "audio") => {
            let h = d.join("h.wav");
            ffmpeg(&[o("-i"), p.as_os_str(), o("-vn"), h.as_os_str()], lasts(p))?;
            done.push(delivery(&h, output(p, &format!("{}.wav", trunk(p)))?)?);
        }
        ("gif", "video") => {
            let h = d.join("h.gif");
            // first ten seconds: beyond that, a GIF is larger than the video
            ffmpeg(
                &[
                    o("-t"),
                    o("10"),
                    o("-i"),
                    p.as_os_str(),
                    o("-vf"),
                    o(
                        "fps=12,scale='min(480,iw)':-2:flags=lanczos,split[a][b];[a]palettegen=max_colors=128[c];[b][c]paletteuse=dither=bayer:bayer_scale=4",
                    ),
                    h.as_os_str(),
                ],
                lasts(p).min(10.0),
            )?;
            done.push(delivery(&h, output(p, &format!("{}.gif", trunk(p)))?)?);
        }
        ("zip", _) => {
            let h = d.join("h.zip");
            let mut c = program("bsdtar");
            c.args(["--format", "zip", "-cf"]).arg(&h);
            for p in &l {
                // with `./` in front, a name starting with a dash or at-sign is not treated as an option
                c.arg("-C")
                    .arg(p.parent().context(t("Couldn't save"))?)
                    .arg(Path::new(".").join(name(p)));
            }
            ensure!(
                c.stdout(Stdio::null()).status()?.success(),
                t("I couldn't compress it")
            );
            let n = if l.len() == 1 {
                if p.is_dir() { name(p) } else { trunk(p) }
            } else {
                t("Compressed").to_string()
            };
            done.push(delivery(&h, output(p, &format!("{n}.zip"))?)?);
        }
        _ => bail!(t("I can't do that with that file")),
    }
    Ok(
        json!({"files": done, "before": l.iter().map(|p| size(p)).sum::<u64>(), "now": done.iter().map(|p| size(p)).sum::<u64>(), "equal": equal}),
    )
}

pub fn main(args: &[String]) -> i32 {
    let l = |v: &[String]| v.iter().map(PathBuf::from).collect::<Vec<_>>();
    answers(match args {
        [q, r @ ..] if q == "look" => look(&l(r)),
        [q, what, r @ ..] if q == "make" => make(what, &l(r)),
        _ => (|| bail!("Usage: nakar errand look FILE… | make WHAT FILE…"))(), // untranslated
    })
}

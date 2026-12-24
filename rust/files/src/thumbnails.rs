use super::*;
use std::sync::Mutex;
static OFFICE: Mutex<()> = Mutex::new(());
fn video(e: &str) -> bool {
    matches!(
        e,
        "mp4"
            | "mkv"
            | "webm"
            | "mov"
            | "avi"
            | "m4v"
            | "wmv"
            | "flv"
            | "mpg"
            | "mpeg"
            | "ogv"
            | "3gp"
            | "ts"
    )
}
fn generate(p: &Path, d: &Path) -> Result<()> {
    let e = ext(p);
    if e == "pdf" {
        return glance::pdf(p, d, "256").map(drop);
    }
    let mut src = p.to_owned();
    if matches!(
        e.as_str(),
        "doc" | "docx" | "odt" | "ods" | "odp" | "xls" | "xlsx" | "ppt" | "pptx" | "rtf"
    ) {
        if Command::new("gsf-office-thumbnailer")
            .arg("-i")
            .arg(p)
            .arg("-o")
            .arg(d)
            .args(["-s", "256"])
            .output()
            .is_ok_and(|r| r.status.success() && d.is_file())
        {
            return Ok(());
        }
        let _guard = OFFICE.lock().unwrap();
        let prof = glib::user_cache_dir().join("nakar/lo-profile");
        let r = Command::new("soffice")
            .arg(format!("-env:UserInstallation={}", uri(&prof, false)))
            .args([
                "--headless",
                "--norestore",
                "--convert-to",
                "png",
                "--outdir",
            ])
            .arg(parent(d))
            .arg(p)
            .output()?;
        ensure!(r.status.success(), "{}", t("no preview"));
        src = parent(d).join(p.file_name().unwrap()).with_extension("png")
    }
    for jump in [true, false] {
        if jump && !video(&e) {
            continue;
        }
        let mut c = Command::new("ffmpeg");
        c.args(["-v", "error", "-nostdin", "-y"]);
        if jump {
            c.args(["-ss", "4"]);
        }
        let r = c
            .arg("-i")
            .arg(&src)
            .args([
                "-frames:v",
                "1",
                "-vf",
                "scale=256:256:force_original_aspect_ratio=decrease",
                "-threads",
                "1",
                "-update",
                "1",
            ])
            .arg(d)
            .output()?;
        if r.status.success() && d.metadata().is_ok_and(|m| m.len() > 0) {
            return Ok(());
        }
    }
    bail!("{}", t("no preview"))
}
fn png(mut data: Vec<u8>, u: &str, mt: i64) -> Result<Vec<u8>> {
    ensure!(
        data.starts_with(b"\x89PNG\r\n\x1a\n") && data.len() > 33,
        "{}",
        t("Invalid PNG")
    );
    let mut fields = vec![];
    for (k, v) in [
        ("Thumb::URI", u),
        ("Thumb::MTime", &mt.to_string()),
        ("Software", "Colección"), // untranslated
    ] {
        let mut field = format!("tEXt{k}\0").into_bytes();
        field.extend(v.chars().map(|c| c as u8));
        fields.extend(((field.len() - 4) as u32).to_be_bytes());
        fields.extend(&field);
        fields.extend(crc32fast::hash(&field).to_be_bytes())
    }
    data.splice(33..33, fields);
    Ok(data)
}
fn thumbnail(p: &Path) -> Result<(PathBuf, bool)> {
    let m = p.metadata()?;
    ensure!(m.is_file(), "{}", t("not a file"));
    let u = uri(p, true);
    let key = format!("{:x}.png", md5::compute(&u));
    let dir = glib::user_cache_dir().join("thumbnails");
    for sub in ["x-large", "large", "normal", "fail/nakar"] {
        let d = dir.join(sub).join(&key);
        if d.metadata().is_ok_and(|x| {
            x.is_file() && date(&x) >= date(&m) && (x.len() > 0 || sub == "fail/nakar")
        }) {
            ensure!(sub != "fail/nakar", "{}", t("no preview"));
            return Ok((d, false));
        }
    }
    let t_dir = tempfile::tempdir()?;
    let raw = t_dir.path().join("preview.png");
    if generate(&std::path::absolute(p)?, &raw).is_err() {
        save(&dir.join("fail/nakar").join(key), &[])?;
        bail!("{}", t("no preview"))
    }
    let d = dir.join("large").join(key);
    save(&d, &png(fs::read(raw)?, &u, m.mtime())?)?;
    Ok((d, true))
}
fn reduce(p: &Path, cancel: &AtomicBool, step: impl Fn(f64)) -> Result<(PathBuf, u64)> {
    let m = p.metadata()?;
    let e = ext(p);
    let vid = video(&e);
    ensure!(
        vid || matches!(
            e.as_str(),
            "jpg" | "jpeg" | "webp" | "png" | "avif" | "bmp" | "tif" | "tiff"
        ),
        "{}",
        t("unsupported format")
    );
    let mut n = p.file_stem().context(t("invalid name"))?.to_owned();
    n.push(".min.");
    n.push(p.extension().unwrap());
    let d = transfer::single(&p.with_file_name(n));
    let tmp = tempfile::Builder::new()
        .suffix(&format!(".{e}"))
        .tempfile_in(parent(p))?;
    let mut cmd = Command::new("ffmpeg");
    cmd.args(["-v", "error", "-nostdin", "-y", "-i"])
        .arg(std::path::absolute(p)?);
    if vid {
        let container = match e.as_str() {
            "mkv" => "matroska",
            "mov" => "mov",
            "avi" => "avi",
            "ts" => "mpegts",
            "flv" => "flv",
            "3gp" => "3gp",
            _ => "mp4",
        };
        cmd.args(["-vf","scale='min(1920,iw)':'min(1080,ih)':force_original_aspect_ratio=decrease:force_divisible_by=2","-c:v","libx264","-crf","26","-pix_fmt","yuv420p","-c:a","aac","-f",container]);
    } else {
        cmd.args([
            "-frames:v",
            "1",
            "-vf",
            "scale='min(2560,iw)':'min(2560,ih)':force_original_aspect_ratio=decrease",
            "-q:v",
            "3",
            "-update",
            "1",
        ]);
    }
    let duration = if vid {
        Command::new("ffprobe")
            .args([
                "-v",
                "error",
                "-show_entries",
                "format=duration",
                "-of",
                "csv=p=0",
            ])
            .arg(std::path::absolute(p)?)
            .output()
            .ok()
            .and_then(|r| {
                String::from_utf8_lossy(&r.stdout)
                    .trim()
                    .parse::<f64>()
                    .ok()
            })
            .filter(|x| *x > 0.)
    } else {
        None
    };
    let mut child = cmd
        .args(["-progress", "pipe:1", "-nostats"])
        .arg(tmp.path())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let (tx, rx) = std::sync::mpsc::channel();
    let pipe = child.stdout.take().context(t("no progress"))?;
    std::thread::spawn(move || {
        use std::io::BufRead;
        for line in io::BufReader::new(pipe).lines().map_while(io::Result::ok) {
            if let Some(t) = line
                .strip_prefix("out_time_us=")
                .and_then(|x| x.parse::<f64>().ok())
            {
                let _ = tx.send(t);
            }
        }
    });
    loop {
        if let Some(s) = duration
            && let Some(t) = rx.try_iter().last()
        {
            step((t / 1e6 / s).clamp(0., 0.999))
        }
        if cancel.load(Ordering::Relaxed) {
            let _ = child.kill();
            let _ = child.wait();
            bail!("{}", t("cancelled"))
        }
        if let Some(r) = child.try_wait()? {
            ensure!(r.success(), "{}", t("could not shrink"));
            break;
        }
        std::thread::sleep(Duration::from_millis(40))
    }
    let size = tmp.as_file().metadata()?.len();
    ensure!(
        size > 0 && size < m.len(),
        "{}",
        t("the copy is not smaller")
    );
    tmp.as_file().set_modified(m.modified()?)?;
    tmp.persist_noclobber(&d)?;
    Ok((d, m.len() - size))
}
pub fn order(op: &str, a: &[String]) -> Result<V> {
    if op == "shrink" {
        let flag = cancel()?;
        let mut made = vec![];
        let mut saved = 0;
        let mut bad = vec![];
        for (i, t) in a.iter().enumerate() {
            let p = Path::new(t);
            let n = name(p);
            let say = |j: usize| eprintln!("{}", json!({"p":j as f64/a.len() as f64,"f":n}));
            say(i);
            match reduce(p, &flag, |x| {
                eprintln!("{}", json!({"p":(i as f64+x)/a.len() as f64,"f":n}))
            }) {
                Ok((d, b)) => {
                    made.push(d);
                    saved += b
                }
                Err(e) => bad.push(format!("{n}: {}", error(&e))),
            }
            if flag.load(Ordering::Relaxed) {
                break;
            }
            say(i + 1)
        }
        return Ok(resp(
            bad.is_empty(),
            bad.join("; "),
            json!({"made":made,"saved":saved,"cancelled":flag.load(Ordering::Relaxed)}),
        ));
    }
    let queue = Mutex::new(a.iter());
    let results = Mutex::new(vec![]);
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                loop {
                    let Some(p) = queue.lock().unwrap().next() else {
                        break;
                    };
                    if let Ok((d, fresh)) = thumbnail(Path::new(p)) {
                        if fresh {
                            eprintln!("{}", json!({"thumb":p,"file":d}))
                        }
                        results.lock().unwrap().push((p, d, fresh))
                    }
                }
            });
        }
    });
    let mut made = vec![];
    let mut files = vec![];
    for (p, d, fresh) in results.into_inner().unwrap() {
        if fresh {
            made.push(p)
        }
        files.push((p, d))
    }
    Ok(ok(json!({"made":made,"files":files})))
}

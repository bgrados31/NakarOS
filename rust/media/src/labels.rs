use super::*;
use anyhow::{Context, bail};
use nakar_language::{t, tr};
use serde_json::{Value, json};
use std::collections::HashMap;
const FIELDS: [&str; 6] = ["title", "artist", "album", "date", "track", "genre"];
fn fails() -> &'static str {
    t("the new file didn't turn out right; nothing was changed")
}

pub fn artwork(p: &Path, out: &Path) {
    if out.metadata().is_ok_and(|m| m.len() > 0) || cache(p, out, false).is_ok() {
        println!("{}", path(out));
        return;
    }
    if let Ok(dir) = fs::read_dir(folder(p)) {
        for e in dir.flatten() {
            let f = e.path();
            let base = f
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .to_ascii_lowercase();
            if matches!(
                base.as_str(),
                "cover" | "folder" | "front" | "album" | "albumart"
            ) && matches!(extension(&f).as_str(), "jpg" | "jpeg" | "png" | "webp")
                && e.file_type().is_ok_and(|t| t.is_file())
            {
                println!("{}", path(&f));
                break;
            }
        }
    }
}
struct Info {
    tags: HashMap<String, String>,
    image: Option<String>,
    format: String,
    duration: f64,
    tracks: Vec<String>,
}
impl Info {
    fn read(p: &Path) -> Result<Self> {
        let output = Command::new("ffprobe")
            .args([
                "-v",
                "error",
                "-print_format",
                "json",
                "-show_format",
                "-show_streams",
            ])
            .arg(p)
            .output()?;
        ensure!(output.status.success(), "ffprobe");
        let data: Value = serde_json::from_slice(&output.stdout)?;
        let mut tags = HashMap::new();
        let mut image = None;
        let mut tracks = vec![];
        let mut add = |v: &Value| {
            if let Some(obj) = v["tags"].as_object() {
                for (k, val) in obj {
                    if let Some(s) = val.as_str() {
                        tags.entry(k.to_lowercase()).or_insert_with(|| s.to_owned());
                    }
                }
            }
        };
        add(&data["format"]);
        for s in data["streams"].as_array().context(t("No audio tracks"))? {
            let codec = s["codec_name"].as_str().unwrap_or("").to_owned();
            if s["codec_type"] == "audio" {
                add(s);
                tracks.push(codec);
            } else if s["codec_type"] == "video" && image.is_none() {
                image = Some(codec)
            }
        }
        if !tags.contains_key("track")
            && let Some(t) = tags.get("tracknumber")
        {
            tags.insert("track".into(), t.clone());
        }
        Ok(Self {
            tags,
            image,
            tracks,
            format: data["format"]["format_name"].as_str().unwrap_or("").into(),
            duration: data["format"]["duration"]
                .as_str()
                .and_then(|s| s.parse().ok())
                .unwrap_or(0.),
        })
    }
    fn cover(&self) -> bool {
        self.image.is_some() || self.tags.contains_key("metadata_block_picture")
    }
    fn field(&self, k: &str) -> &str {
        self.tags.get(k).map_or("", String::as_str)
    }
}

fn block(p: &Path) -> Result<String> {
    let bytes = fs::read(p)?;
    let mime = if bytes.starts_with(b"\x89PNG") {
        "image/png"
    } else {
        "image/jpeg"
    };
    let (w, h) = image::ImageReader::new(std::io::Cursor::new(&bytes))
        .with_guessed_format()?
        .into_dimensions()?;
    let mut block = vec![];
    block.extend(3u32.to_be_bytes());
    block.extend((mime.len() as u32).to_be_bytes());
    block.extend(mime.as_bytes());
    for n in [0, w, h, 24, 0, bytes.len() as u32] {
        block.extend(n.to_be_bytes());
    }
    block.extend(bytes);
    Ok(glib::base64_encode(&block).to_string())
}
fn save(p: &Path, info: &Info, ext: &str, want: &Value) -> Result<Value> {
    let cover = want["cover"].as_str().unwrap_or("");
    let add = !cover.is_empty() && cover != "-";
    let comment = matches!(ext, "ogg" | "oga" | "opus");
    if add && !supports(ext) {
        bail!(
            "{}",
            tr!(
                "{ext} files don't support cover art",
                ext = ext.to_uppercase()
            )
        )
    }
    let tmp = tempfile::Builder::new()
        .prefix(".labels-")
        .tempdir_in(folder(p))
        .context(t("can't write to this folder"))?;
    let jpg = tmp.path().join("cover.jpg");
    if add {
        frame(Path::new(cover), &jpg, 1000, false)
            .context(t("that image can't be used as cover art"))?;
    }
    let hold = cover.is_empty() && info.image.is_some();
    if comment && hold {
        let r = ffmpeg()
            .arg("-i")
            .arg(p)
            .args([
                "-map",
                "0:v:0",
                "-c",
                "copy",
                "-frames:v",
                "1",
                "-f",
                "image2",
                "-update",
                "1",
            ])
            .arg(&jpg)
            .output()?;
        ensure!(
            r.status.success() && jpg.metadata().is_ok_and(|m| m.len() > 0),
            t("couldn't keep the cover art; nothing was changed")
        );
    }
    let fresh = tmp.path().join(format!("fresh.{ext}"));
    let mut cmd = ffmpeg();
    cmd.arg("-i").arg(p);
    if add && !comment {
        cmd.arg("-i").arg(&jpg);
    }
    cmd.args(["-map", "0:a"]);
    if hold && !comment {
        cmd.args(["-map", "0:v"]);
    }
    if add && !comment {
        cmd.args(["-map", "1:v", "-disposition:v:0", "attached_pic"]);
    }
    cmd.args(["-map_metadata", "0", "-c", "copy"]);
    if comment {
        cmd.args(["-map_metadata:s:a:0", "0:s:a:0"]);
    }
    let mut changes = vec![];
    for k in FIELDS {
        let Some(value) = want.get(k) else { continue };
        let v = value
            .as_str()
            .map(str::to_owned)
            .unwrap_or_else(|| value.to_string())
            .trim()
            .to_owned();
        cmd.arg("-metadata").arg(format!("{k}={v}"));
        if comment {
            let field = if k == "track" { "tracknumber" } else { k };
            cmd.arg("-metadata:s:a:0").arg(format!("{field}={v}"));
        }
        changes.push((k, v));
    }
    if comment && (!cover.is_empty() || hold) {
        // One Linux argument cannot hold large base64 cover art.
        let meta = tmp.path().join("cover");
        let b = if cover == "-" {
            String::new()
        } else {
            block(&jpg)?
        };
        fs::write(&meta, format!("METADATA_BLOCK_PICTURE={b}"))?;
        cmd.arg("-/metadata:s:a:0").arg(meta);
    }
    if ext == "mp3" {
        cmd.args(["-id3v2_version", "3", "-write_id3v1", "1"]);
    }
    let output = cmd.arg(&fresh).output()?;
    ensure!(
        output.status.success(),
        "{}",
        nakar_language::tr!(
            "ffmpeg couldn't write it: {why}",
            why = String::from_utf8_lossy(&output.stderr)
                .trim()
                .lines()
                .next_back()
                .unwrap_or("?")
        )
    );
    let got = Info::read(&fresh).context(fails())?;
    ensure!(
        (got.duration - info.duration).abs() <= 1.
            && !got.tracks.is_empty()
            && got.tracks == info.tracks
            && got.cover() == (add || cover.is_empty() && info.cover()),
        "{}",
        fails()
    );
    let bad: Vec<_> = changes
        .iter()
        .filter(|(k, v)| got.field(k) != v)
        .map(|(k, _)| *k)
        .collect();
    ensure!(
        bad.is_empty(),
        "{}",
        tr!(
            "couldn't save: {list}; nothing was changed",
            list = bad.join(", ")
        )
    );
    trash::substitute(p, &fresh, None).context(t(
        "couldn't move the previous version to Trash; nothing was changed",
    ))?;
    Ok(
        json!({"ok":true,"msg":t("tags saved · previous version moved to Trash"),"cover":got.cover()}),
    )
}
fn supports(ext: &str) -> bool {
    !matches!(ext, "wav" | "aiff" | "aif")
}
fn execute(args: &[String]) -> Result<Value> {
    let [op, f, rest @ ..] = args else {
        bail!("usage: nakar audio tags read <file> | write <file> <json>") // untranslated
    };
    let p = Path::new(f);
    ensure!(p.is_file(), "{}", t("file doesn't exist"));
    let ext = extension(p);
    ensure!(op == "read" || op == "write", "{}", t("unknown operation"));
    let want: Value = if op == "write" {
        serde_json::from_str(rest.first().map_or("{}", String::as_str))
            .context(t("invalid data"))?
    } else {
        Value::Null
    };
    let info = Info::read(p).context(t("can't read file"))?;
    if op == "write" {
        return save(p, &info, &ext, &want);
    }
    let mut val = json!({"ok":true,"msg":"","format":info.format,"cover":info.cover(),"coverOk":supports(&ext)});
    for k in FIELDS {
        val[k] = json!(info.field(k));
    }
    Ok(val)
}
pub fn process(args: &[String]) -> Value {
    execute(args).unwrap_or_else(|e| json!({"ok":false,"msg":e.to_string()}))
}

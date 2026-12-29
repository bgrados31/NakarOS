//! Gallery and Player operations.
mod adjust;
mod data;
mod labels;
mod lists;
mod lyrics;
mod mpris;
mod photos;
mod play;
mod trash;
mod video;
use anyhow::{Result, ensure};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

fn extension(p: &Path) -> String {
    p.extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase()
}
fn folder(p: &Path) -> &Path {
    p.parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
}
// One path per line. Only quote those that would break the reader's fields.
fn path(p: &Path) -> String {
    let s = p.to_string_lossy();
    if s.contains(['\t', '\n', '\r']) || s.starts_with('"') {
        serde_json::json!(s).to_string()
    } else {
        s.into_owned()
    }
}
fn ffmpeg() -> Command {
    let mut c = Command::new("ffmpeg");
    c.args(["-v", "error", "-nostdin", "-y"])
        .stdin(Stdio::null());
    c
}
fn frame(origin: &Path, output: &Path, width: u32, second: bool) -> Result<()> {
    let mut c = ffmpeg();
    if second {
        c.args(["-ss", "2"]);
    }
    let scale = if width == 480 {
        "scale=480:-2".into()
    } else {
        format!("scale='min({width},iw)':-2")
    };
    c.arg("-i")
        .arg(origin)
        .args(["-map", "0:v:0", "-an", "-frames:v", "1", "-vf", &scale]);
    if width == 480 {
        c.args(["-q:v", "4"]);
    }
    let r = c.args(["-update", "1"]).arg(output).output()?;
    ensure!(
        r.status.success() && output.metadata()?.len() > 0,
        nakar_language::t("Couldn't extract image")
    );
    Ok(())
}
fn cache(origin: &Path, output: &Path, video: bool) -> Result<()> {
    let dir = folder(output);
    fs::create_dir_all(dir)?;
    let t = tempfile::Builder::new().suffix(".jpg").tempfile_in(dir)?;
    let width = if video { 480 } else { 800 };
    if !video || frame(origin, t.path(), width, true).is_err() {
        t.as_file().set_len(0)?;
        frame(origin, t.path(), width, false)?;
    }
    t.persist(output)?;
    Ok(())
}
pub fn photo(args: &[String]) -> i32 {
    let Some((op, rest)) = args.split_first() else {
        return 2;
    };
    match (op.as_str(), rest) {
        ("data", [p]) => println!("{}", data::read(Path::new(p))),
        ("folders", dirs) => lists::folders(dirs),
        ("list", dirs) => lists::list(dirs, false),
        ("state", files) => lists::state(files),
        ("thumbnails", dirs) => lists::thumbnails(dirs),
        ("rotate", [p, ops @ ..]) => return photos::rotate(Path::new(p), ops),
        ("edit", [p]) => return photos::edit(Path::new(p)),
        ("adjust", rest) => return adjust::main(rest),
        ("video", rest) => return video::main(rest),
        _ => return 2,
    }
    0
}
pub fn audio(args: &[String]) -> i32 {
    let Some((op, rest)) = args.split_first() else {
        return 2;
    };
    match (op.as_str(), rest) {
        ("list", dirs) => lists::list(dirs, true),
        ("labels", args) => println!("{}", labels::process(args)),
        ("artwork", [p, out]) => labels::artwork(Path::new(p), Path::new(out)),
        ("mpris", rest) => return mpris::main(rest),
        ("lyrics", [p]) => return lyrics::main(Path::new(p)),
        ("play", rest) => return play::main(rest),
        _ => return 2,
    }
    0
}
pub fn trash(args: &[String]) -> i32 {
    trash::order(args)
}
pub fn move_to_trash(p: &Path) -> Result<PathBuf> {
    trash::throw(p)
}
pub use lyrics::{LyricsLine, LyricsResult, parse_lrc_or_text, read_file_embedded_lyrics};

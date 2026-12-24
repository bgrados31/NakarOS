use super::*;
use std::{collections::HashSet, os::unix::fs::MetadataExt, sync::Mutex, thread};
// untranslated: from here
const PHOTO: &str = "jpg jpeg png webp gif bmp avif heic heif svg tif tiff jxl";
const VIDEO: &str = "mp4 webm mkv mov avi m4v wmv flv mpg mpeg ogv 3gp ts";
const AUDIO: &str = "mp3 flac ogg oga opus wav m4a aac wma aiff aif ape wv mka weba";
// untranslated: to here
fn includes(list: &str, ext: &str) -> bool {
    list.split_whitespace().any(|e| e == ext)
}
fn middle(ext: &str) -> bool {
    includes(PHOTO, ext) || includes(VIDEO, ext)
}
fn traverse(dir: &Path, level: u8, gallery: bool, visit: &mut impl FnMut(&Path, Vec<PathBuf>)) {
    if gallery && dir.join(".git").symlink_metadata().is_ok() {
        return;
    }
    let Ok(inputs) = fs::read_dir(dir) else {
        return;
    };
    let mut files = vec![];
    for e in inputs.flatten() {
        let Ok(kind) = e.file_type() else { continue };
        let name = e.file_name();
        if gallery && name.as_encoded_bytes().starts_with(b".") {
            continue;
        }
        if kind.is_dir() {
            if level > 0 && !(gallery && (name == "node_modules" || name == "__pycache__")) {
                traverse(&e.path(), level - 1, gallery, visit);
            }
        } else if kind.is_file() || (gallery && kind.is_symlink() && e.path().is_file()) {
            files.push(e.path())
        }
    }
    visit(dir, files);
}
pub fn folders(pinned: &[String]) {
    use glib::UserDirectory::*;
    let mut previews: HashSet<_> = pinned
        .iter()
        .filter_map(|p| fs::canonicalize(p).ok())
        .collect();
    let house = glib::home_dir();
    let mut rows = vec![];
    for (key, name, level) in [
        (Pictures, "Pictures", 99),
        (Videos, "Videos", 99),
        (Downloads, "Downloads", 3),
        (Documents, "Documents", 3),
        (Desktop, "Desktop", 3),
    ] {
        let dir = glib::user_special_dir(key)
            .filter(|p| p != &house)
            .unwrap_or_else(|| house.join(name));
        traverse(&dir, level, true, &mut |d, files| {
            let mut dates = files
                .iter()
                .filter(|p| middle(&extension(p)))
                .filter_map(|p| p.metadata().ok()?.modified().ok())
                .peekable();
            if dates.peek().is_none()
                || !previews.insert(d.canonicalize().unwrap_or_else(|_| d.to_owned()))
            {
                return;
            }
            let mut n = 0;
            if let Some(date) = dates.inspect(|_| n += 1).max() {
                rows.push((date, n, d.to_owned()));
            }
        });
    }
    rows.sort_unstable();
    for (date, n, d) in rows.into_iter().rev() {
        let t = date
            .duration_since(std::time::UNIX_EPOCH)
            .map_or_else(|e| -e.duration().as_secs_f64(), |v| v.as_secs_f64());
        println!("{n}\t{t:.0}\t{}", path(&d));
    }
}
pub fn list(dirs: &[String], audio: bool) {
    let mut rows = vec![];
    for dir in dirs {
        traverse(
            Path::new(dir),
            if audio { 3 } else { 0 },
            false,
            &mut |_, files| {
                for p in files {
                    let ext = extension(&p);
                    if !(if audio {
                        includes(AUDIO, &ext)
                    } else {
                        middle(&ext)
                    }) {
                        continue;
                    }
                    if let Ok(m) = p.metadata() {
                        rows.push((
                            m.mtime(),
                            m.mtime_nsec(),
                            format!("{}\t{}", m.len(), path(&p)),
                        ));
                    }
                }
            },
        );
    }
    rows.sort_unstable();
    for (s, ns, rest) in rows
        .into_iter()
        .rev()
        .take(if audio { 200 } else { usize::MAX })
    {
        println!("{s}.{ns:09}0\t{rest}");
    }
}
pub fn state(files: &[String]) {
    for f in files {
        let p = Path::new(f);
        if p.is_file()
            && let Ok(m) = p.symlink_metadata()
        {
            println!("{}\t{}\t{}", m.mtime(), m.len(), path(p));
        }
    }
}
pub fn thumbnails(dirs: &[String]) {
    let dir = glib::user_cache_dir().join("valorant-ui/wall-thumbs");
    let mut pendings = vec![];
    for d in dirs {
        traverse(Path::new(d), 0, false, &mut |_, files| {
            for p in files {
                let ext = extension(&p);
                if ext != "gif" && !includes(VIDEO, &ext) {
                    continue;
                }
                let out = dir.join(format!(
                    "{:x}.jpg",
                    md5::compute(p.as_os_str().as_encoded_bytes())
                ));
                if out.is_file()
                    && out.metadata().and_then(|m| m.modified()).ok()
                        > p.metadata().and_then(|m| m.modified()).ok()
                {
                    continue;
                }
                pendings.push((p, out));
            }
        });
    }
    let jobs = Mutex::new(pendings.into_iter());
    thread::scope(|s| {
        for _ in 0..2 {
            s.spawn(|| {
                loop {
                    let Some((p, out)) = jobs.lock().unwrap().next() else {
                        break;
                    };
                    let _ = cache(&p, &out, true);
                    println!("{}", path(&p));
                }
            });
        }
    });
}

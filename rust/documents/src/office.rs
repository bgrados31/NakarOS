//! Office/ODF document conversion with `soffice` (own profile, 14-day cache, cancellable).
use super::*;
use std::{
    os::unix::{fs::MetadataExt, process::CommandExt},
    process::{Command, Stdio},
    time::{Duration, SystemTime},
};

const CACHE_TTL_SECS: u64 = 14 * 86_400;

pub fn cache_root() -> PathBuf {
    let base = env::var_os("XDG_CACHE_HOME")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".cache"));
    base.join("nakar/documents")
}

pub fn clean_cache_old() {
    let root = cache_root();
    let Ok(rd) = fs::read_dir(&root) else { return };
    let now = SystemTime::now();
    for e in rd.flatten() {
        let p = e.path();
        if e.file_name() == "lo-profile" || !p.is_dir() {
            continue;
        }
        let Ok(m) = fs::metadata(&p) else { continue };
        let Ok(mod_t) = m.modified() else { continue };
        if now
            .duration_since(mod_t)
            .is_ok_and(|d| d.as_secs() > CACHE_TTL_SECS)
        {
            let _ = fs::remove_dir_all(&p);
        }
    }
}

fn search_soffice() -> Option<PathBuf> {
    if let Ok(p) = env::var("NAKAR_SOFFICE")
        && !p.is_empty()
        && Path::new(&p).is_file()
    {
        return Some(PathBuf::from(p));
    }
    let path_var = env::var_os("PATH").unwrap_or_default();
    for name in ["soffice", "libreoffice"] {
        for dir in env::split_paths(&path_var) {
            let cand = dir.join(name);
            if cand.is_file() {
                return Some(cand);
            }
        }
    }
    None
}

pub fn convert(src: &Path, fmt: &str, cancel: &AtomicBool) -> Result<PathBuf> {
    let real = fs::canonicalize(src).unwrap_or_else(|_| src.to_path_buf());
    let meta = fs::metadata(&real)?;
    let key = format!(
        "{:x}",
        md5::compute(format!(
            "{}:{}:{}:{}",
            real.display(),
            meta.len(),
            meta.mtime(),
            fmt
        ))
    );
    let dest_dir = cache_root().join(&key);
    fs::create_dir_all(&dest_dir)?;

    let stem = src
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let out_ext = fmt.split(':').next().unwrap_or(fmt);
    let target = dest_dir.join(format!("{stem}.{out_ext}"));
    if target.is_file() && fs::metadata(&target).is_ok_and(|m| m.len() > 0) {
        // Updates cache folder mtime for the 14-day TTL.
        let _ = fs::File::create(dest_dir.join(".used"));
        return Ok(target);
    }

    let exe = search_soffice().ok_or_else(|| {
        failure(
            "office",
            nakar_language::t("LibreOffice is required to open this document"),
        )
    })?;
    let _ = emit(json!({"event": "converting"}));

    let profile = format!("file://{}", cache_root().join("lo-profile").display());
    let mut cmd = Command::new(exe);
    cmd.args([
        format!("-env:UserInstallation={profile}"),
        "--headless".into(),
        "--norestore".into(),
        "--convert-to".into(),
        fmt.into(),
        "--outdir".into(),
        dest_dir.to_string_lossy().into_owned(),
        real.to_string_lossy().into_owned(),
    ])
    .stdin(Stdio::null())
    .stdout(Stdio::null())
    .stderr(Stdio::piped());
    unsafe {
        cmd.pre_exec(|| {
            libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL);
            Ok(())
        });
    }

    let mut child = cmd
        .spawn()
        .map_err(|_| failure("office", nakar_language::t("Could not start LibreOffice")))?;
    loop {
        if cancel.load(Ordering::Relaxed) {
            let _ = child.kill();
            let _ = child.wait();
            let _ = fs::remove_file(&target);
            bail!(failure(
                "cancelled",
                nakar_language::t("Conversion canceled")
            ));
        }
        if let Some(st) = child.try_wait()? {
            if st.success() && target.is_file() {
                return Ok(target);
            }
            bail!(failure(
                "damaged",
                nakar_language::t("LibreOffice could not convert the document")
            ));
        }
        std::thread::sleep(Duration::from_millis(30));
    }
}

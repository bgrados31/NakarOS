//! 7-Zip engine (`7zz`/`7z`/`7za`): passwords on stdin only, `-spd --` always, and `PR_SET_PDEATHSIG`.
use super::*;
use std::os::unix::process::CommandExt;

pub fn binary() -> Option<PathBuf> {
    if let Ok(p) = env::var("NAKAR_7Z")
        && !p.is_empty()
        && Path::new(&p).is_file()
    {
        return Some(PathBuf::from(p));
    }
    let path_var = env::var_os("PATH").unwrap_or_default();
    for name in ["7zz", "7z", "7za"] {
        for dir in env::split_paths(&path_var) {
            let cand = dir.join(name);
            if cand.is_file() {
                return Some(cand);
            }
        }
    }
    None
}

fn spawn_7z(
    bin: &Path,
    args: &[String],
    cwd: Option<&Path>,
    pw: Option<&str>,
) -> Result<std::process::Child> {
    let mut cmd = Command::new(bin);
    cmd.args(args)
        .stdin(if pw.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(d) = cwd {
        cmd.current_dir(d);
    }
    // New session (without /dev/tty) and guaranteed death if the parent process dies.
    unsafe {
        cmd.pre_exec(|| {
            if libc::setsid() < 0 {
                return Err(io::Error::last_os_error());
            }
            libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL);
            Ok(())
        });
    }
    let mut child = cmd
        .spawn()
        .context(nakar_language::t("Could not start 7z"))?;
    if let Some(secret) = pw
        && let Some(mut sin) = child.stdin.take()
    {
        let _ = sin.write_all(secret.as_bytes());
    }
    Ok(child)
}

fn wait_with_cancel(
    mut child: std::process::Child,
    t: &mut Job,
    report: bool,
) -> Result<(i32, String, String)> {
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();

    let (tx, rx) = mpsc::channel::<u64>();
    let h_out = std::thread::spawn(move || -> String {
        let mut all = String::new();
        if let Some(mut out) = stdout {
            let mut buf = [0u8; 4096];
            let mut cur = String::new();
            while let Ok(n) = out.read(&mut buf) {
                if n == 0 {
                    break;
                }
                let s = String::from_utf8_lossy(&buf[..n]);
                all.push_str(&s);
                if report {
                    cur.push_str(&s);
                    for part in cur.split(['\r', '\n']) {
                        let trimmed = part.trim();
                        if let Some(pct_str) = trimmed.strip_suffix('%')
                            && let Ok(pct) = pct_str.trim().parse::<u64>()
                        {
                            let _ = tx.send(pct.min(100));
                        }
                    }
                    if let Some(last) = cur.rfind(['\r', '\n']) {
                        cur.drain(..=last);
                    }
                }
            }
        }
        all
    });
    let h_err = std::thread::spawn(move || -> String {
        let mut all = String::new();
        if let Some(mut err) = stderr {
            let _ = err.read_to_string(&mut all);
        }
        all
    });

    let status = loop {
        if t.cancel.load(Ordering::Relaxed) {
            let _ = child.kill();
            let _ = child.wait();
            bail!(failure(
                "cancelled",
                nakar_language::t("Operation cancelled")
            ));
        }
        while let Ok(pct) = rx.try_recv() {
            if t.total > 0 {
                let target_done = t.total.saturating_mul(pct) / 100;
                if target_done > t.done {
                    let delta = target_done - t.done;
                    let _ = t.progress(delta, "");
                }
            }
        }
        if let Some(st) = child.try_wait()? {
            break st;
        }
        std::thread::sleep(Duration::from_millis(25));
    };

    let out = h_out.join().unwrap_or_default();
    let err = h_err.join().unwrap_or_default();
    Ok((status.code().unwrap_or(1), out, err))
}

fn classify_error_7_z(text: &str) -> anyhow::Error {
    let low = text.to_ascii_lowercase();
    // untranslated: from here
    let is_password = [
        "wrong password",
        "headers error",
        "encrypted archive",
        "can not open encrypted",
        "enter password",
    ]
    .iter()
    .any(|k| low.contains(k));
    let without_space = low.contains("no space") || low.contains("disk full");
    let forbidden = low.contains("permission denied");
    // untranslated: to here
    if is_password {
        return password();
    }
    if without_space {
        return failure("space", nakar_language::t("Not enough disk space"));
    }
    if forbidden {
        return denied();
    }
    broken()
}

fn safe_path_arg(p: &Path) -> String {
    let abs = std::path::absolute(p).unwrap_or_else(|_| p.to_path_buf());
    abs.to_string_lossy().into_owned()
}

fn safe_input_arg(s: &str) -> String {
    if s.starts_with('-') || s.starts_with('@') {
        format!("./{s}")
    } else {
        s.to_string()
    }
}

pub struct SevenList {
    pub solid: bool,
    pub comment: String,
    pub entries: Vec<Input>,
}

pub fn encrypted_headers(path: &Path, t: &mut Job) -> bool {
    let Some(bin) = binary() else {
        return false;
    };
    let args = vec![
        "l".into(),
        "-slt".into(),
        "-p".into(),
        "-spd".into(),
        "--".into(),
        safe_path_arg(path),
    ];
    let Ok(child) = spawn_7z(&bin, &args, None, None) else {
        return false;
    };
    let Ok((code, out, err)) = wait_with_cancel(child, t, false) else {
        return false;
    };
    let combined = format!("{out}\n{err}");
    // untranslated: from here
    code != 0
        && (combined.contains("Headers Error")
            || combined.contains("Wrong password")
            || combined.contains("Can not open encrypted"))
    // untranslated: to here
}

pub fn list(path: &Path, pw: &str, t: &mut Job) -> Result<SevenList> {
    let bin = binary().ok_or_else(|| {
        failure(
            "format",
            nakar_language::t("The 7z tool is needed for this format"),
        )
    })?;
    let mut args = vec!["l".into(), "-slt".into(), "-spd".into()];
    let stdin_pw = if pw.is_empty() {
        args.push("-p".into());
        None
    } else {
        Some(format!("{pw}\n"))
    };
    args.push("--".into());
    args.push(safe_path_arg(path));

    let child = spawn_7z(&bin, &args, None, stdin_pw.as_deref())?;
    let (code, out, err) = wait_with_cancel(child, t, false)?;
    let combined = format!("{out}\n{err}");
    // untranslated: from here
    if code != 0 || combined.contains("Headers Error") || combined.contains("Wrong password") {
        bail!(classify_error_7_z(&combined));
    }
    // untranslated: to here

    let mut solid = false;
    let mut comment = String::new();
    let mut entries = Vec::new();
    let mut in_entries = false;
    let mut cur: Option<Input> = None;

    for line in out.lines() {
        let l = line.trim_end();
        if l == "----------" {
            in_entries = true;
            continue;
        }
        if !in_entries {
            if let Some(v) = l.strip_prefix("Solid = ") {
                solid = v.trim() == "+";
            } else if let Some(v) = l.strip_prefix("Comment = ") {
                comment = v.trim().to_string();
            }
            continue;
        }
        if l.is_empty() {
            if let Some(e) = cur.take()
                && !e.path.is_empty()
            {
                entries.push(e);
            }
            continue;
        }
        let e = cur.get_or_insert_with(Input::default);
        // untranslated: from here
        if let Some(v) = l.strip_prefix("Path = ") {
            e.path = v.to_string();
        } else if let Some(v) = l.strip_prefix("Size = ") {
            e.size = v.trim().parse().unwrap_or(0);
        } else if let Some(v) = l.strip_prefix("Packed Size = ") {
            e.packed = v.trim().parse().unwrap_or(0);
        } else if let Some(v) = l.strip_prefix("Folder = ") {
            e.dir = v.trim() == "+";
        } else if let Some(v) = l.strip_prefix("Encrypted = ") {
            e.encrypted = v.trim() == "+";
        } else if let Some(v) = l.strip_prefix("Symbolic Link = ") {
            e.link = v.trim().to_string();
        } else if let Some(v) = l.strip_prefix("Attributes = ") {
            if v.starts_with('D') {
                e.dir = true;
            }
        } else if let Some(v) = l.strip_prefix("Modified = ") {
            e.mtime = parse_7z_date_local(v.trim());
        }
        // untranslated: to here
    }
    if let Some(e) = cur
        && !e.path.is_empty()
    {
        entries.push(e);
    }
    Ok(SevenList {
        solid,
        comment,
        entries,
    })
}

fn parse_7z_date_local(s: &str) -> i64 {
    let mut parts = s.split_whitespace();
    let Some(d) = parts.next() else { return 0 };
    let Some(t) = parts.next() else { return 0 };
    let mut di = d.split('-');
    let mut ti = t.split(':');
    let (Some(y), Some(mo), Some(da)) = (
        di.next().and_then(|x| x.parse::<i32>().ok()),
        di.next().and_then(|x| x.parse::<u32>().ok()),
        di.next().and_then(|x| x.parse::<u32>().ok()),
    ) else {
        return 0;
    };
    let (Some(h), Some(mi), Some(se)) = (
        ti.next().and_then(|x| x.parse::<i32>().ok()),
        ti.next().and_then(|x| x.parse::<i32>().ok()),
        ti.next()
            .and_then(|x| x.split('.').next()?.parse::<i32>().ok()),
    ) else {
        return 0;
    };
    local_to_ms(y, mo, da, h, mi, se)
}

pub fn extract_a(path: &Path, pw: &str, dest: &Path, only: &[String], t: &mut Job) -> Result<()> {
    let bin = binary().ok_or_else(|| {
        failure(
            "format",
            nakar_language::t("The 7z tool is needed for this format"),
        )
    })?;
    let mut args = vec![
        "x".into(),
        "-y".into(),
        "-spd".into(),
        "-bsp1".into(),
        "-bso0".into(),
        format!("-o{}", dest.display()),
    ];
    let stdin_pw = if pw.is_empty() {
        args.push("-p".into());
        None
    } else {
        Some(format!("{pw}\n"))
    };
    args.push("--".into());
    args.push(safe_path_arg(path));
    for item in only {
        args.push(item.clone());
    }
    let child = spawn_7z(&bin, &args, None, stdin_pw.as_deref())?;
    let (code, out, err) = wait_with_cancel(child, t, true)?;
    if code != 0 {
        bail!(classify_error_7_z(&format!("{out}\n{err}")));
    }
    Ok(())
}

pub fn test(path: &Path, pw: &str, t: &mut Job) -> Result<()> {
    let bin = binary().ok_or_else(|| {
        failure(
            "format",
            nakar_language::t("The 7z tool is needed for this format"),
        )
    })?;
    let mut args = vec!["t".into(), "-y".into(), "-spd".into(), "-bsp1".into()];
    let stdin_pw = if pw.is_empty() {
        args.push("-p".into());
        None
    } else {
        Some(format!("{pw}\n"))
    };
    args.push("--".into());
    args.push(safe_path_arg(path));
    let child = spawn_7z(&bin, &args, None, stdin_pw.as_deref())?;
    let (code, out, err) = wait_with_cancel(child, t, true)?;
    if code != 0 {
        // untranslated: from here
        for line in out.lines().chain(err.lines()) {
            if let Some(rest) = line.strip_prefix("ERROR: Data Error : ") {
                t.failures.push(rest.trim().to_string());
            } else if let Some(rest) = line.strip_prefix("CRC Failed : ") {
                t.failures.push(rest.trim().to_string());
            }
        }
        // untranslated: to here
        bail!(classify_error_7_z(&format!("{out}\n{err}")));
    }
    Ok(())
}

/// Whether the password opens that entry.
pub fn key_valid(path: &Path, pw: &str, input: &str, t: &mut Job) -> Result<bool> {
    let bin = binary().ok_or_else(|| {
        failure(
            "format",
            nakar_language::t("The 7z tool is needed for this format"),
        )
    })?;
    let args = vec![
        "t".into(),
        "-y".into(),
        "-spd".into(),
        // without `-p`: when reading, 7-Zip treats it as an empty password and does not prompt
        "--".into(),
        safe_path_arg(path),
        input.to_string(),
    ];
    let child = spawn_7z(&bin, &args, None, Some(&format!("{pw}\n")))?;
    Ok(wait_with_cancel(child, t, false)?.0 == 0)
}

#[allow(clippy::too_many_arguments)]
pub fn create(
    t: &mut Job,
    dest: &Path,
    fmt: &str,
    level: u8,
    pw: &str,
    encrypt_names: bool,
    solid: bool,
    volume_mb: u64,
    stage: &Path,
    rel_items: &[String],
) -> Result<()> {
    let bin = binary().ok_or_else(|| {
        failure(
            "format",
            nakar_language::t("The 7z tool is needed to create this format"),
        )
    })?;
    let mx = match level {
        1 => 1,
        2 => 3,
        3 => 5,
        4 => 7,
        _ => 9,
    };
    let mut args = vec![
        "a".into(),
        format!("-t{fmt}"),
        format!("-mx={mx}"),
        "-mmt=on".into(),
        "-snl".into(),
        "-spd".into(),
        "-y".into(),
        "-bsp1".into(),
        "-bso0".into(),
    ];
    if fmt == "7z" {
        args.push(if solid {
            "-ms=on".into()
        } else {
            "-ms=off".into()
        });
        if encrypt_names && !pw.is_empty() {
            args.push("-mhe=on".into());
        }
    } else if fmt == "zip" && !pw.is_empty() {
        args.push("-mem=AES256".into());
    }
    if volume_mb > 0 {
        args.push(format!("-v{volume_mb}m"));
    }
    let stdin_pw = if !pw.is_empty() {
        args.push("-p".into());
        Some(format!("{pw}\n{pw}\n"))
    } else {
        None
    };
    args.push("--".into());
    args.push(safe_path_arg(dest));
    for r in rel_items {
        args.push(safe_input_arg(r));
    }

    let child = spawn_7z(&bin, &args, Some(stage), stdin_pw.as_deref())?;
    let (code, out, err) = wait_with_cancel(child, t, true)?;
    if code != 0 {
        bail!(classify_error_7_z(&format!("{out}\n{err}")));
    }
    Ok(())
}

/// Direct editing without recompressing the whole archive (`7z d`, `7z rn`, `7z a -snl`) on a copy.
pub fn edit_in_copy(
    t: &mut Job,
    copy: &Path,
    pw: &str,
    delete: &[String],
    rename: &[(String, String)],
    add_stage: Option<(&Path, &[String])>,
) -> Result<()> {
    let bin = binary().ok_or_else(|| {
        failure(
            "format",
            nakar_language::t("The 7z tool is needed to edit this archive"),
        )
    })?;

    if !delete.is_empty() {
        let mut args = vec!["d".into(), "-y".into(), "-spd".into(), "-bso0".into()];
        let stdin_pw = if pw.is_empty() {
            None
        } else {
            args.push("-p".into());
            Some(format!("{pw}\n{pw}\n"))
        };
        args.push("--".into());
        args.push(safe_path_arg(copy));
        for d in delete {
            args.push(d.clone());
        }
        let child = spawn_7z(&bin, &args, None, stdin_pw.as_deref())?;
        let (code, out, err) = wait_with_cancel(child, t, false)?;
        if code != 0 {
            bail!(classify_error_7_z(&format!("{out}\n{err}")));
        }
    }

    if !rename.is_empty() {
        let mut args = vec!["rn".into(), "-y".into(), "-spd".into(), "-bso0".into()];
        let stdin_pw = if pw.is_empty() {
            None
        } else {
            args.push("-p".into());
            Some(format!("{pw}\n{pw}\n"))
        };
        args.push("--".into());
        args.push(safe_path_arg(copy));
        for (old, new) in rename {
            args.push(old.clone());
            args.push(new.clone());
        }
        let child = spawn_7z(&bin, &args, None, stdin_pw.as_deref())?;
        let (code, out, err) = wait_with_cancel(child, t, false)?;
        if code != 0 {
            bail!(classify_error_7_z(&format!("{out}\n{err}")));
        }
    }

    if let Some((stage, rels)) = add_stage
        && !rels.is_empty()
    {
        let mut args = vec![
            "a".into(),
            "-snl".into(),
            "-mmt=on".into(),
            "-y".into(),
            "-spd".into(),
            "-bsp1".into(),
            "-bso0".into(),
        ];
        let stdin_pw = if pw.is_empty() {
            None
        } else {
            args.push("-p".into());
            Some(format!("{pw}\n{pw}\n"))
        };
        args.push("--".into());
        args.push(safe_path_arg(copy));
        for r in rels {
            args.push(safe_input_arg(r));
        }
        let child = spawn_7z(&bin, &args, Some(stage), stdin_pw.as_deref())?;
        let (code, out, err) = wait_with_cancel(child, t, true)?;
        if code != 0 {
            bail!(classify_error_7_z(&format!("{out}\n{err}")));
        }
    }
    Ok(())
}

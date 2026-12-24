//! User-scope Flatpak integration (`--user`, no admin): install, remove
//! (moving data to trash if requested), update, roll back, repair, and remotes.
use crate::{
    catalog::Catalog,
    model::{AppInstalled, RemoteInfo, UpdateItem, failure, home_dir, now_secs},
    state::{DiskState, evaluate_unused},
};
use anyhow::Result;
use nakar_language::t;
use serde::Serialize;
use std::{
    io::Read,
    os::unix::process::CommandExt,
    path::Path,
    process::{Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

const FLATHUB: &str = "https://dl.flathub.org/repo/flathub.flatpakrepo";

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommitVersion {
    pub commit: String,
    pub date: String,
    pub subject: String,
}

#[derive(Clone, Debug, Default)]
pub struct ProgressFlatpak {
    pub phase: String,
    pub progress: f64,
    pub speed: u64,
    pub remaining: u64,
}

/// `flatpak` in English: its messages are read here and relayed in our own words.
fn order() -> Command {
    let mut c = Command::new("flatpak");
    c.env("LC_ALL", "C.UTF-8");
    c
}

pub fn detect_flatpak() -> bool {
    order()
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

/// Parses human-readable sizes like `125,4 MB`, `1.2 GB`, `450 kB`, `1024 B`.
pub fn parse_size(s: &str) -> u64 {
    let t = s.trim().replace('\u{a0}', " ");
    if t.is_empty() || t == "-" || t == "?" {
        return 0;
    }
    let mut num_s = String::new();
    let mut unit_s = String::new();
    for ch in t.chars() {
        if ch.is_ascii_digit() || ch == '.' || ch == ',' {
            if unit_s.is_empty() {
                num_s.push(if ch == ',' { '.' } else { ch });
            }
        } else if !ch.is_whitespace() {
            unit_s.push(ch);
        }
    }
    let Ok(val) = num_s.parse::<f64>() else {
        return 0;
    };
    let mult: f64 = match unit_s.to_ascii_lowercase().as_str() {
        "b" | "" => 1.0,
        // flatpak counts in powers of 1000
        "kb" | "k" => 1e3,
        "mb" | "m" => 1e6,
        "gb" | "g" => 1e9,
        "tb" | "t" => 1e12,
        "kib" => 1024.0,
        "mib" => 1024.0 * 1024.0,
        "gib" => 1024.0 * 1024.0 * 1024.0,
        _ => 1.0,
    };
    (val * mult).max(0.0) as u64
}

/// Lists configured remotes (user and system).
pub fn list_remotes() -> Vec<RemoteInfo> {
    let mut output = Vec::new();
    for (flag, scope) in [("--user", "user"), ("--system", "system")] {
        let Ok(out) = order()
            .args([
                "remotes",
                flag,
                "--show-disabled",
                "--columns=name,title,url,options",
            ])
            .output()
        else {
            continue;
        };
        if !out.status.success() {
            continue;
        }
        for line in String::from_utf8_lossy(&out.stdout).lines() {
            let cols: Vec<&str> = line.split('\t').collect();
            let name = cols.first().copied().unwrap_or("").trim();
            if name.is_empty() {
                continue;
            }
            let title = cols.get(1).copied().unwrap_or(name).trim();
            let url = cols.get(2).copied().unwrap_or("").trim();
            let opts = cols.get(3).copied().unwrap_or("").to_ascii_lowercase();
            let disabled = opts.contains("disabled");
            let official = name == "flathub" || url.contains("dl.flathub.org");
            output.push(RemoteInfo {
                name: name.into(),
                title: if title.is_empty() {
                    name.into()
                } else {
                    title.into()
                },
                url: url.into(),
                scope: scope.into(),
                disabled,
                official,
            });
        }
    }
    output
}

pub fn add_remote(name: &str, url: &str) -> Result<()> {
    let n = name.trim();
    let u = url.trim();
    if !n.starts_with(|c: char| c.is_ascii_alphanumeric())
        || !n
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
    {
        return Err(failure(
            "input",
            t("Source name can only contain letters, numbers, hyphens, and dots"),
        ));
    }
    if !u.starts_with("https://") && !u.starts_with("file://") {
        return Err(failure(
            "input",
            t("The source URL must start with https://"),
        ));
    }
    let out = order()
        .args(["remote-add", "--user", "--if-not-exists", n, u])
        .output()
        .map_err(|_| failure("flatpak_missing", t("Flatpak was not found on this device")))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(failure(
            if is_network_error(&err) {
                "network"
            } else {
                "failed"
            },
            translate_error_flatpak(&err, t("Could not add the source")),
        ));
    }
    Ok(())
}

pub fn remove_remote(name: &str) -> Result<()> {
    let n = name.trim();
    if n.is_empty() {
        return Err(failure("input", t("Source name is missing")));
    }
    let out = order()
        .args(["remote-delete", "--user", "--force", n])
        .output()
        .map_err(|_| failure("flatpak_missing", t("Flatpak was not found on this device")))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(failure(
            "failed",
            translate_error_flatpak(&err, t("Could not remove the source")),
        ));
    }
    Ok(())
}

pub fn activate_remote(name: &str, active: bool) -> Result<()> {
    let flag = if active { "--enable" } else { "--disable" };
    let out = order()
        .args(["remote-modify", "--user", flag, name.trim()])
        .output()
        .map_err(|_| failure("flatpak_missing", t("Flatpak was not found on this device")))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(failure(
            "failed",
            translate_error_flatpak(&err, t("Could not change the source state")),
        ));
    }
    Ok(())
}

/// Lists installed Flatpak apps, enriched with catalog metadata and usage.
pub fn list_installed(catalog: &Catalog, state: &DiskState) -> Vec<AppInstalled> {
    let Ok(out) = order()
        .args([
            "list",
            "--app",
            "--columns=application,name,version,branch,origin,installation,size",
        ])
        .output()
    else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    let now = now_secs();
    let mut output = Vec::new();
    for line in String::from_utf8_lossy(&out.stdout).lines() {
        let cols: Vec<&str> = line.split('\t').collect();
        let id = cols.first().copied().unwrap_or("").trim();
        if id.is_empty() {
            continue;
        }
        let name_fp = cols.get(1).copied().unwrap_or(id).trim();
        let version = cols.get(2).copied().unwrap_or("").trim();
        let origin_raw = cols.get(4).copied().unwrap_or("flathub").trim();
        let inst_raw = cols.get(5).copied().unwrap_or("user").trim();
        let size_raw = cols.get(6).copied().unwrap_or("");
        let size = parse_size(size_raw);

        let cat = catalog.obtain(id);
        let scope = if inst_raw.eq_ignore_ascii_case("system") {
            "system"
        } else {
            "user"
        };
        let installed_in = state.installed_in.get(id).copied().unwrap_or(0);
        let last = state.last_usage.get(id).copied().unwrap_or(0);
        let (unused, days) = evaluate_unused(last, installed_in, now);
        let icon = cat
            .map(|c| {
                if !c.icon_local.is_empty() {
                    c.icon_local.clone()
                } else {
                    c.icon.clone()
                }
            })
            .unwrap_or_default();

        output.push(AppInstalled {
            id: id.into(),
            name: cat.map_or_else(
                || {
                    if name_fp.is_empty() {
                        id.into()
                    } else {
                        name_fp.into()
                    }
                },
                |c| c.name.clone(),
            ),
            summary: cat.map_or_else(String::new, |c| c.summary.clone()),
            origin: if origin_raw.is_empty() {
                "flathub".into()
            } else {
                origin_raw.into()
            },
            remote: if origin_raw.is_empty() {
                "flathub".into()
            } else {
                origin_raw.into()
            },
            scope: scope.into(),
            version: version.into(),
            icon,
            category: cat.map_or_else(String::new, |c| c.category.clone()),
            size,
            installed_in,
            last_usage: last,
            unused,
            days_unused: days,
            guarded: scope == "system",
            system_label: if scope == "system" {
                t("Installed system-wide").into()
            } else {
                String::new()
            },
            desktop: String::new(),
            file_path: String::new(),
            verified: cat.is_some_and(|c| c.verified),
        });
    }
    output
}

/// Asks remotes what is new. Uses the internet: may take a while.
pub fn request_updates() -> String {
    order()
        .args([
            "remote-ls",
            "--user",
            "--updates",
            "--app",
            "--columns=application,version,download-size,origin",
        ])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default()
}

/// What can be updated, with its name, icon, and release notes from the catalog.
pub fn list_updates(text: &str, catalog: &Catalog, installed: &[AppInstalled]) -> Vec<UpdateItem> {
    let mut output = Vec::new();
    for line in text.lines() {
        let cols: Vec<&str> = line.split('\t').collect();
        let id = cols.first().copied().unwrap_or("").trim();
        if id.is_empty() {
            continue;
        }
        let show_fresh = cols.get(1).copied().unwrap_or("").trim();
        let download = parse_size(cols.get(2).copied().unwrap_or(""));
        let remote = cols.get(3).copied().unwrap_or("flathub").trim();
        let inst = installed.iter().find(|a| a.id == id);
        let cat = catalog.obtain(id);
        let (news, fresh_date) = cat
            .map(|c| {
                let extra = catalog.read_detail_extra(c);
                extra
                    .versions
                    .first()
                    .map(|v| (v.notes.clone(), v.date))
                    .unwrap_or_default()
            })
            .unwrap_or_default();
        let icon = cat
            .map(|c| {
                if !c.icon_local.is_empty() {
                    c.icon_local.clone()
                } else {
                    c.icon.clone()
                }
            })
            .unwrap_or_default();

        output.push(UpdateItem {
            id: id.into(),
            name: cat
                .map(|c| c.name.clone())
                .or_else(|| inst.map(|a| a.name.clone()))
                .unwrap_or_else(|| id.into()),
            origin: if remote.is_empty() {
                "flathub".into()
            } else {
                remote.into()
            },
            remote: if remote.is_empty() {
                "flathub".into()
            } else {
                remote.into()
            },
            icon,
            current_version: inst.map_or_else(String::new, |a| a.version.clone()),
            fresh_version: if show_fresh.is_empty() {
                cat.map_or_else(String::new, |c| c.version.clone())
            } else {
                show_fresh.into()
            },
            download,
            news,
            fresh_date,
        });
    }
    output
}

/// Lists previous commits of an app to allow rolling back to an earlier version.
pub fn list_versions(id: &str, remote: &str) -> Result<Vec<CommitVersion>> {
    let rem = if remote.is_empty() { "flathub" } else { remote };
    let out = order()
        .args(["remote-info", "--user", "--log", rem, id])
        .output()
        .map_err(|_| failure("flatpak_missing", t("Flatpak was not found on this device")))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(failure(
            if is_network_error(&err) {
                "network"
            } else {
                "failed"
            },
            translate_error_flatpak(&err, t("Could not check version history")),
        ));
    }
    let mut commits = Vec::new();
    let mut cur_commit = String::new();
    let mut cur_subject = String::new();
    let mut cur_date = String::new();
    for raw in String::from_utf8_lossy(&out.stdout).lines() {
        let l = raw.trim();
        if let Some(v) = l.strip_prefix("Commit:") {
            if !cur_commit.is_empty() {
                commits.push(CommitVersion {
                    commit: std::mem::take(&mut cur_commit),
                    date: std::mem::take(&mut cur_date),
                    subject: std::mem::take(&mut cur_subject),
                });
            }
            cur_commit = v.trim().to_string();
        } else if let Some(v) = l.strip_prefix("Subject:") {
            cur_subject = v.trim().to_string();
        } else if let Some(v) = l.strip_prefix("Date:") {
            cur_date = v.trim().to_string();
        }
    }
    if !cur_commit.is_empty() {
        commits.push(CommitVersion {
            commit: cur_commit,
            date: cur_date,
            subject: cur_subject,
        });
    }
    commits.truncate(12);
    Ok(commits)
}

fn is_network_error(err: &str) -> bool {
    let l = err.to_ascii_lowercase();
    // untranslated: from here
    l.contains("could not resolve")
        || l.contains("network is unreachable")
        || l.contains("connection reset")
        || l.contains("timed out")
        || l.contains("timeout")
        || l.contains("temporary failure")
        || l.contains("no route to host")
        || l.contains("unable to connect")
        || l.contains("server returned status")
        || l.contains("sin red")
        || l.contains("error de red")
    // untranslated: to here
}

fn is_space_error(err: &str) -> bool {
    let l = err.to_ascii_lowercase();
    // untranslated: from here
    l.contains("no space left")
        || l.contains("enospc")
        || l.contains("sin espacio")
        || l.contains("not enough disk space")
    // untranslated: to here
}

fn translate_error_flatpak(err: &str, default: &str) -> String {
    if is_space_error(err) {
        return t("Not enough space left on disk").into();
    }
    if is_network_error(err) {
        return t("Internet connection lost. Check your network and try again").into();
    }
    let l = err.to_ascii_lowercase();
    // untranslated: from here
    if l.contains("already installed") {
        // untranslated: to here
        return t("This app is already installed").into();
    }
    // untranslated: from here
    if l.contains("not installed") {
        // untranslated: to here
        return t("This app is not installed").into();
    }
    // untranslated: from here
    if l.contains("no remote refs found") || l.contains("nothing matches") {
        // untranslated: to here
        return t("That app was not found in the selected source").into();
    }
    let last = err
        .lines()
        .rev()
        .map(str::trim)
        .find(|s| !s.is_empty())
        .unwrap_or("");
    if last.is_empty() {
        default.into()
    } else {
        last.into()
    }
}

/// Which item out of how many: the "2/3" in "Installing 2/3…".
fn piece(line: &str) -> Option<(u32, u32)> {
    let (n, de) = line.split_whitespace().nth(1)?.split_once('/')?;
    let de: u32 = de
        .trim_end_matches(|c: char| !c.is_ascii_digit())
        .parse()
        .ok()?;
    let n: u32 = n.parse().ok()?;
    (n >= 1 && n <= de).then_some((n, de))
}

/// Parses a `\r` line or chunk from flatpak, extracting percentage, speed, and ETA if present.
pub fn parse_progress_line(line: &str, prev: &ProgressFlatpak) -> Option<ProgressFlatpak> {
    let txt = line.trim();
    if txt.is_empty() {
        return None;
    }
    let mut out = prev.clone();
    let mut change = false;

    // Percentage: first number followed by '%'
    let bytes = txt.as_bytes();
    for i in 0..bytes.len() {
        if bytes[i] == b'%' && i > 0 {
            let mut j = i;
            while j > 0 && bytes[j - 1].is_ascii_digit() {
                j -= 1;
            }
            if j < i
                && let Ok(p) = txt[j..i].parse::<u32>()
                && p <= 100
            {
                // "Installing 2/3… 40%": progress through the total, not the single piece
                let (n, de) = piece(txt).unwrap_or((1, 1));
                out.progress = (f64::from(n - 1) * 100.0 + f64::from(p)) / f64::from(de);
                change = true;
                break;
            }
        }
    }

    // Speed: e.g. "12.4 MB/s" or "450 kB/s"
    if let Some(pos) = txt.find("/s") {
        let before = &txt[..pos];
        let mut toks = before.split_whitespace().rev();
        if let Some(u) = toks.next() {
            let speed_txt = if u.chars().any(|c| c.is_ascii_digit()) {
                u.to_string()
            } else if let Some(n) = toks.next() {
                format!("{n} {u}")
            } else {
                String::new()
            };
            let v = parse_size(&speed_txt);
            if v > 0 {
                out.speed = v;
                change = true;
            }
        }
    }

    // ETA: e.g. "00:15" or "15s"
    for tok in txt.split_whitespace() {
        let clean = tok.trim_matches(|c: char| matches!(c, '(' | ')' | ',' | ';'));
        if let Some((m, s)) = clean.split_once(':')
            && m.len() <= 2
            && s.len() == 2
            && let (Ok(mm), Ok(ss)) = (m.parse::<u64>(), s.parse::<u64>())
        {
            out.remaining = mm * 60 + ss;
            change = true;
        } else if let Some(sec_s) = clean.strip_suffix('s')
            && !sec_s.is_empty()
            && sec_s.bytes().all(|b| b.is_ascii_digit())
            && let Ok(sec) = sec_s.parse::<u64>()
        {
            out.remaining = sec;
            change = true;
        }
    }

    // Fase legible
    let low = txt.to_ascii_lowercase();
    let fresh_phase = if low.contains("downloading") || low.contains("downloading") {
        Some(t("Downloading…"))
    } else if low.contains("installing") || low.contains("installing") {
        Some(t("Installing…"))
    } else if low.contains("updating") || low.contains("actualizando") {
        Some(t("Updating…"))
    } else if low.contains("uninstalling") || low.contains("uninstalling") {
        Some(t("Uninstalling…"))
    } else if low.contains("repair") || low.contains("repairing") || low.contains("checking") {
        Some(t("Checking and repairing…"))
    } else {
        None
    };
    if let Some(f) = fresh_phase {
        out.phase = f.into();
        change = true;
    }

    change.then_some(out)
}

/// Runs a `flatpak` subcommand in its own process group for clean cancellation,
/// reading live output to emit real progress, speed, and remaining time.
pub fn run_with_progress(
    args: &[&str],
    initial_phase: &str,
    cancel: &Arc<AtomicBool>,
    mut on_progress: impl FnMut(&ProgressFlatpak),
) -> Result<()> {
    let mut cmd = order();
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    unsafe {
        cmd.pre_exec(|| {
            libc::setpgid(0, 0);
            Ok(())
        });
    }
    let mut child = cmd
        .spawn()
        .map_err(|_| failure("flatpak_missing", t("Flatpak was not found on this device")))?;
    let pid = child.id() as libc::pid_t;
    let mut stdout = child.stdout.take();
    let mut stderr = child.stderr.take();

    let (tx, rx) = std::sync::mpsc::channel::<(bool, String)>();
    let tx_out = tx.clone();
    let t_out = std::thread::spawn(move || {
        if let Some(mut r) = stdout.take() {
            read_chunks(&mut r, false, tx_out);
        }
    });
    let t_err = std::thread::spawn(move || {
        if let Some(mut r) = stderr.take() {
            read_chunks(&mut r, true, tx);
        }
    });

    let mut step_progress = ProgressFlatpak {
        phase: initial_phase.into(),
        progress: -1.0,
        speed: 0,
        remaining: 0,
    };
    on_progress(&step_progress);
    let mut last_emit = Instant::now();
    let mut stderr_lines: Vec<String> = Vec::new();
    let mut cancelled = false;

    loop {
        if cancel.load(Ordering::Relaxed) && !cancelled {
            cancelled = true;
            unsafe {
                libc::kill(-pid, libc::SIGTERM);
            }
            let lim = Instant::now() + Duration::from_secs(2);
            while Instant::now() < lim {
                if child.try_wait()?.is_some() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(40));
            }
            if child.try_wait()?.is_none() {
                unsafe {
                    libc::kill(-pid, libc::SIGKILL);
                }
                let _ = child.wait();
            }
            break;
        }

        match rx.recv_timeout(Duration::from_millis(60)) {
            Ok((is_err, line)) => {
                if is_err && !line.trim().is_empty() {
                    stderr_lines.push(line.clone());
                    if stderr_lines.len() > 40 {
                        stderr_lines.remove(0);
                    }
                }
                if let Some(fresh) = parse_progress_line(&line, &step_progress) {
                    step_progress = fresh;
                    if last_emit.elapsed() >= Duration::from_millis(80)
                        || step_progress.progress >= 100.0
                    {
                        last_emit = Instant::now();
                        on_progress(&step_progress);
                    }
                }
            }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                if child.try_wait()?.is_some() {
                    // Drain whatever remains in the channel
                    while let Ok((is_err, line)) = rx.try_recv() {
                        if is_err && !line.trim().is_empty() {
                            stderr_lines.push(line);
                        }
                    }
                    break;
                }
            }
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                break;
            }
        }
    }

    let status = child.wait()?;
    let _ = t_out.join();
    let _ = t_err.join();

    if cancelled {
        return Err(failure("cancelled", t("Operation cancelled")));
    }
    if status.success() {
        step_progress.progress = 100.0;
        on_progress(&step_progress);
        return Ok(());
    }
    let err_txt = stderr_lines.join("\n");
    let code = if is_space_error(&err_txt) {
        "space"
    } else if is_network_error(&err_txt) {
        "network"
    // untranslated: from here
    } else if err_txt.to_ascii_lowercase().contains("already installed") {
        // untranslated: to here
        "already_installed"
    } else {
        "failed"
    };
    Err(failure(
        code,
        translate_error_flatpak(&err_txt, t("The Flatpak operation failed")),
    ))
}

fn read_chunks(r: &mut impl Read, is_err: bool, tx: std::sync::mpsc::Sender<(bool, String)>) {
    let mut chunk = [0u8; 512];
    let mut cur = Vec::with_capacity(256);
    while let Ok(n) = r.read(&mut chunk) {
        if n == 0 {
            break;
        }
        for &b in &chunk[..n] {
            if b == b'\n' || b == b'\r' {
                if !cur.is_empty() {
                    let s = String::from_utf8_lossy(&cur).into_owned();
                    let _ = tx.send((is_err, s));
                    cur.clear();
                }
            } else if cur.len() < 2048 {
                cur.push(b);
            }
        }
    }
    if !cur.is_empty() {
        let _ = tx.send((is_err, String::from_utf8_lossy(&cur).into_owned()));
    }
}

pub fn install(
    id: &str,
    remote: &str,
    cancel: &Arc<AtomicBool>,
    on_progress: impl FnMut(&ProgressFlatpak),
) -> Result<()> {
    let rem = if remote.is_empty() { "flathub" } else { remote };
    // on a brand-new computer Flathub is not set up yet
    if rem == "flathub"
        && !list_remotes()
            .iter()
            .any(|r| r.name == rem && r.scope == "user")
    {
        add_remote(rem, FLATHUB)?;
    }
    run_with_progress(
        &["install", "--user", "-y", rem, id],
        t("Preparing installation…"),
        cancel,
        on_progress,
    )
}

pub fn install_file_flatpak(
    path: &Path,
    cancel: &Arc<AtomicBool>,
    on_progress: impl FnMut(&ProgressFlatpak),
) -> Result<()> {
    let s = path.to_string_lossy();
    run_with_progress(
        &["install", "--user", "-y", s.as_ref()],
        t("Installing Flatpak file…"),
        cancel,
        on_progress,
    )
}

/// Uninstalls a user Flatpak. If `delete_data` is true, moves `~/.var/app/<id>` to trash if possible.
pub fn remove(
    id: &str,
    delete_data: bool,
    cancel: &Arc<AtomicBool>,
    on_progress: impl FnMut(&ProgressFlatpak),
) -> Result<()> {
    run_with_progress(
        &["uninstall", "--user", "-y", id],
        t("Uninstalling…"),
        cancel,
        on_progress,
    )?;
    if delete_data {
        let data_app = home_dir().join(".var/app").join(id);
        if data_app.exists() {
            // To trash, in case they change their mind. If that fails, leave them where they are.
            nakar_files::throw(&data_app).map_err(|_| {
                failure(
                    "failed",
                    t("The app was removed, but its data remains in your home folder"),
                )
            })?;
        }
    }
    Ok(())
}

pub fn update(
    id: Option<&str>,
    cancel: &Arc<AtomicBool>,
    on_progress: impl FnMut(&ProgressFlatpak),
) -> Result<()> {
    match id {
        Some(aid) if !aid.is_empty() && aid != "all" => run_with_progress(
            &["update", "--user", "-y", aid],
            t("Updating…"),
            cancel,
            on_progress,
        ),
        _ => run_with_progress(
            &["update", "--user", "-y"],
            t("Updating all apps…"),
            cancel,
            on_progress,
        ),
    }
}

pub fn back_version(
    id: &str,
    commit: &str,
    cancel: &Arc<AtomicBool>,
    on_progress: impl FnMut(&ProgressFlatpak),
) -> Result<()> {
    let c = commit.trim();
    if c.len() < 8 || !c.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(failure("input", t("Invalid version identifier")));
    }
    let flag = format!("--commit={c}");
    run_with_progress(
        &["update", "--user", "-y", &flag, id],
        t("Rolling back to previous version…"),
        cancel,
        on_progress,
    )
}

pub fn repair(cancel: &Arc<AtomicBool>, on_progress: impl FnMut(&ProgressFlatpak)) -> Result<()> {
    run_with_progress(
        &["repair", "--user"],
        t("Checking and repairing Flatpak…"),
        cancel,
        on_progress,
    )
}

pub fn open(id: &str) -> Result<()> {
    order()
        .args(["run", id])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| failure("flatpak_missing", t("Could not open the app")))?;
    Ok(())
}

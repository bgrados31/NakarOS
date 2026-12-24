//! Safe extraction (no chained-symlink escape, O_NOFOLLOW, mtime restoration, `base`), `ver`, and `clean`.
use super::*;
use file::{Engine, normalize_input};
use std::{
    fs::OpenOptions,
    os::unix::fs::{OpenOptionsExt, symlink},
};

const BOMB_MIN_BYTES: u64 = 64 * 1024 * 1024;
const BOMB_RATIO: u64 = 100;

pub fn free_space(p: &Path) -> u64 {
    if let Ok(s) = env::var("NAKAR_SPACE_FREE")
        && let Ok(v) = s.trim().parse::<u64>()
    {
        return v;
    }
    let mut cur = p;
    while !cur.exists() {
        let Some(par) = cur.parent() else { break };
        if par == cur {
            break;
        }
        cur = par;
    }
    space(cur).map_or(u64::MAX, |(free, _)| free)
}

/// Strict rule against chained-symlink escape:
/// - No absolute paths or `\0`.
/// - `..` is only allowed AT THE START of the target and never more than the parent's depth.
/// - No `..` after a normal component.
pub fn safe_link(entry_rel: &Path, target: &str) -> bool {
    if target.is_empty() || target.starts_with('/') || target.contains('\0') {
        return false;
    }
    let depth = entry_rel
        .parent()
        .map(|p| p.components().count())
        .unwrap_or(0);
    let mut leading_ups = 0usize;
    let mut seen_normal = false;
    for part in target.replace('\\', "/").split('/') {
        match part {
            "" | "." => {}
            ".." => {
                if seen_normal {
                    return false;
                }
                leading_ups += 1;
                if leading_ups > depth {
                    return false;
                }
            }
            _ => seen_normal = true,
        }
    }
    true
}

fn check_without_links_in_parents(root: &Path, rel: &Path) -> Result<()> {
    let mut cur = root.to_path_buf();
    if let Some(parent) = rel.parent() {
        for comp in parent.components() {
            cur.push(comp);
            if let Ok(m) = fs::symlink_metadata(&cur)
                && m.file_type().is_symlink()
            {
                bail!(failure(
                    "format",
                    nakar_language::t("Archive attempts to write through a link")
                ));
            }
        }
    }
    Ok(())
}

fn apply_base(norm: &str, base: &str) -> Option<String> {
    if base.is_empty() {
        return Some(norm.to_string());
    }
    if norm == base {
        return None;
    }
    let pref = format!("{base}/");
    norm.strip_prefix(&pref).map(ToString::to_string)
}

fn matches_only(norm: &str, only: &[String]) -> bool {
    if only.is_empty() {
        return true;
    }
    only.iter().any(|o| {
        let o = normalize_input(o);
        norm == o || norm.starts_with(&format!("{o}/"))
    })
}

fn check_security_and_size(
    entries: &[Input],
    only: &[String],
    base: &str,
    arc: &Bundle,
    dest: &Path,
    t: &mut Job,
) -> Result<(u64, Vec<String>, bool)> {
    let mut total = 0u64;
    let mut tops: HashSet<String> = HashSet::new();
    for e in entries {
        t.check()?;
        let norm = normalize_input(&e.path);
        if norm.is_empty() || !matches_only(&norm, only) {
            continue;
        }
        let Some(mapped) = apply_base(&norm, base) else {
            continue;
        };
        let _ = safe(&mapped)?;
        if let Some(top) = mapped.split('/').next()
            && !top.is_empty()
        {
            tops.insert(top.to_string());
        }
        if !e.dir {
            total = total.saturating_add(e.size);
        }
    }

    let free = free_space(dest);
    let mut bomb_ok = false;
    let ratio = total / arc.packed.max(1);
    if total >= BOMB_MIN_BYTES && ratio >= BOMB_RATIO {
        let resp = t.ask(json!({
            "ask": "bomb",
            "size": total,
            "packed": arc.packed,
            "free": free,
        }))?;
        if resp["continue"] != true {
            bail!(failure(
                "cancelled",
                nakar_language::t("Extraction canceled due to excessive size")
            ));
        }
        bomb_ok = true;
    }
    if total > free {
        bail!(failure("space", nakar_language::t("Not enough disk space")));
    }

    let mut top_list: Vec<String> = tops.into_iter().collect();
    top_list.sort();
    Ok((total, top_list, bomb_ok))
}

/// Extracts into `stage` returning the list of skipped paths (invalid or special links).
pub fn extract_to_folder(
    t: &mut Job,
    arc: &Bundle,
    stage: &Path,
    only: &[String],
    base: &str,
    bomb_ok: bool,
) -> Result<Vec<String>> {
    let pw = text(&t.opt["password"]).to_string();
    let max_bytes = if bomb_ok {
        u64::MAX
    } else {
        t.total
            .saturating_mul(2)
            .max(arc.packed.saturating_mul(BOMB_RATIO))
            .max(BOMB_MIN_BYTES)
    };

    if arc.engine == Engine::Seven {
        let tmp_7z = if base.is_empty() {
            None
        } else {
            let td = TempDir::new_in(parent(stage))?;
            let _ = fs::set_permissions(td.path(), fs::Permissions::from_mode(0o700));
            Some(td)
        };
        let extract_dir = tmp_7z.as_ref().map_or(stage, |td| td.path());
        seven::extract_a(&arc.path, &pw, extract_dir, only, t)?;
        let mut skipped = Vec::new();
        sanitize_tree(extract_dir, extract_dir, &mut skipped)?;
        if let Some(td) = tmp_7z {
            let sub = td.path().join(safe(base)?);
            if sub.is_dir() {
                for e in fs::read_dir(&sub)? {
                    let e = e?;
                    relocate_or_copy(&e.path(), &stage.join(e.file_name()))?;
                }
            }
        }
        return Ok(skipped);
    }

    let raw = arc.engine == Engine::Raw;
    let mut l = native::Reader::open(&arc.path, &pw, raw)?;
    let mut buf = vec![0u8; 131_072];
    let mut written_total = 0u64;
    let mut skipped: Vec<String> = Vec::new();
    let mut pending_links: Vec<(PathBuf, String, i64, String)> = Vec::new();
    let mut pending_hardlinks: Vec<(PathBuf, PathBuf, i64, String)> = Vec::new();
    let mut dir_mtimes: Vec<(PathBuf, i64)> = Vec::new();
    let mut seen: HashSet<PathBuf> = HashSet::new();

    while let Some(e) = l.next()? {
        t.check()?;
        let norm = if raw {
            arc.stem.clone()
        } else {
            normalize_input(&e.path)
        };
        if norm.is_empty() || !matches_only(&norm, only) {
            continue;
        }
        let Some(mapped) = apply_base(&norm, base) else {
            continue;
        };
        let rel = safe(&mapped)?;

        if e.dir {
            check_without_links_in_parents(stage, &rel)?;
            let out_path = stage.join(&rel);
            fs::create_dir_all(&out_path)?;
            dir_mtimes.push((out_path, e.mtime));
            continue;
        }

        let family = e.mode & libc::S_IFMT;
        if family == libc::S_IFLNK || (!e.link.is_empty() && family != libc::S_IFREG) {
            if e.link == "(special)" || e.link.is_empty() || !safe_link(&rel, &e.link) {
                skipped.push(norm);
                continue;
            }
            pending_links.push((rel, e.link, e.mtime, norm));
            continue;
        }

        if !e.link.is_empty() && family == libc::S_IFREG {
            let link_norm = normalize_input(&e.link);
            if !safe_link(&rel, &e.link) {
                skipped.push(norm);
                continue;
            }
            let Some(link_mapped) = apply_base(&link_norm, base) else {
                skipped.push(norm);
                continue;
            };
            let Ok(target_rel) = safe(&link_mapped) else {
                skipped.push(norm);
                continue;
            };
            pending_hardlinks.push((rel, target_rel, e.mtime, norm));
            continue;
        }

        check_without_links_in_parents(stage, &rel)?;
        let mut out_path = stage.join(&rel);
        if let Some(parent) = out_path.parent() {
            fs::create_dir_all(parent)?;
        }
        if !seen.insert(out_path.clone()) || exists(&out_path) {
            out_path = single(&out_path);
            seen.insert(out_path.clone());
        }

        let mut f = OpenOptions::new()
            .write(true)
            .create_new(true)
            .custom_flags(libc::O_NOFOLLOW)
            .open(&out_path)?;
        loop {
            t.check()?;
            let n = l.read(&mut buf)?;
            if n == 0 {
                break;
            }
            written_total = written_total.saturating_add(n as u64);
            if written_total > max_bytes {
                bail!(failure(
                    "damaged",
                    nakar_language::t("Archive exceeds its declared size")
                ));
            }
            f.write_all(&buf[..n])?;
            t.progress(n as u64, &norm)?;
        }
        drop(f);
        // No setuid/setgid/sticky: only normal rwx permissions.
        let safe_mode = (e.mode & 0o777) | 0o600;
        let _ = fs::set_permissions(&out_path, fs::Permissions::from_mode(safe_mode));
        put_mtime(&out_path, e.mtime);
    }

    // Safe hardlinks after all regular files.
    for (rel, target_rel, mtime, norm) in pending_hardlinks {
        if check_without_links_in_parents(stage, &rel).is_err() {
            skipped.push(norm);
            continue;
        }
        let target_path = stage.join(&target_rel);
        if !target_path.is_file() {
            skipped.push(norm);
            continue;
        }
        let mut out_path = stage.join(&rel);
        if let Some(parent) = out_path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if exists(&out_path) {
            out_path = single(&out_path);
        }
        if fs::copy(&target_path, &out_path).is_ok() {
            put_mtime(&out_path, mtime);
        } else {
            skipped.push(norm);
        }
    }

    // ALL symlinks AT THE END, once all files and folders are in place.
    for (rel, target, mtime, norm) in pending_links {
        if check_without_links_in_parents(stage, &rel).is_err() {
            skipped.push(norm);
            continue;
        }
        let mut out_path = stage.join(&rel);
        if let Some(parent) = out_path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if exists(&out_path) {
            out_path = single(&out_path);
        }
        if symlink(&target, &out_path).is_ok() {
            put_mtime(&out_path, mtime);
        } else {
            skipped.push(norm);
        }
    }

    // Restore folder timestamps at the end, from the inside out.
    dir_mtimes.sort_by_key(|a| std::cmp::Reverse(a.0.components().count()));
    for (dir_path, mtime) in dir_mtimes {
        put_mtime(&dir_path, mtime);
    }

    Ok(skipped)
}

fn sanitize_tree(root: &Path, dir: &Path, skipped: &mut Vec<String>) -> Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let p = entry.path();
        let meta = fs::symlink_metadata(&p)?;
        let rel = p.strip_prefix(root).unwrap_or(Path::new(""));
        if meta.file_type().is_symlink() {
            let target = fs::read_link(&p)?;
            if !safe_link(rel, &target.to_string_lossy()) {
                let _ = fs::remove_file(&p);
                skipped.push(rel.to_string_lossy().into_owned());
            }
        } else if meta.is_dir() {
            let _ = fs::set_permissions(
                &p,
                fs::Permissions::from_mode((meta.mode() & 0o777) | 0o700),
            );
            sanitize_tree(root, &p, skipped)?;
        } else if meta.is_file() {
            let _ = fs::set_permissions(&p, fs::Permissions::from_mode(meta.mode() & 0o777));
        } else {
            let _ = fs::remove_file(&p);
            skipped.push(rel.to_string_lossy().into_owned());
        }
    }
    Ok(())
}

fn resolve_rule(
    t: &mut Job,
    rule_base: &str,
    pins: &mut Option<String>,
    dst: &Path,
) -> Result<String> {
    if let Some(r) = pins.as_ref() {
        return Ok(r.clone());
    }
    if rule_base != "ask" {
        return Ok(rule_base.to_string());
    }
    let resp = t.ask(json!({
        "ask": "exists",
        "path": dst,
    }))?;
    let r = text(&resp["rule"]);
    let chosen = match r {
        "skip" | "replace" | "both" => r.to_string(),
        _ => "skip".to_string(),
    };
    if resp["all"] == true {
        *pins = Some(chosen.clone());
    }
    Ok(chosen)
}

fn relocate_tree(
    t: &mut Job,
    src_dir: &Path,
    dst_dir: &Path,
    rule_base: &str,
    pins: &mut Option<String>,
    root: bool,
) -> Result<Vec<PathBuf>> {
    fs::create_dir_all(dst_dir)?;
    let mut placed = Vec::new();
    for entry in fs::read_dir(src_dir)? {
        t.check()?;
        let entry = entry?;
        let src = entry.path();
        let dst = dst_dir.join(entry.file_name());
        let sm = fs::symlink_metadata(&src)?;

        if sm.is_dir() {
            if exists(&dst) {
                let dm = fs::symlink_metadata(&dst)?;
                if root && rule_base == "both" {
                    // With rule:"both" at top level, the whole folder goes to "name (2)".
                    let alt = single(&dst);
                    move_whole_dir(&src, &alt)?;
                    placed.push(alt);
                    continue;
                }
                if dm.is_dir() {
                    let src_mtime = sm
                        .mtime()
                        .saturating_mul(1000)
                        .saturating_add(sm.mtime_nsec() / 1_000_000);
                    relocate_tree(t, &src, &dst, rule_base, pins, false)?;
                    put_mtime(&dst, src_mtime);
                    placed.push(dst);
                    continue;
                }
                let rule = resolve_rule(t, rule_base, pins, &dst)?;
                match rule.as_str() {
                    "skip" => continue,
                    "both" => {
                        let alt = single(&dst);
                        move_whole_dir(&src, &alt)?;
                        placed.push(alt);
                    }
                    "replace" => {
                        fs::remove_file(&dst)?;
                        move_whole_dir(&src, &dst)?;
                        placed.push(dst);
                    }
                    _ => continue,
                }
            } else {
                move_whole_dir(&src, &dst)?;
                placed.push(dst);
            }
            continue;
        }

        if exists(&dst) {
            let rule = resolve_rule(t, rule_base, pins, &dst)?;
            match rule.as_str() {
                "skip" => continue,
                "both" => {
                    let alt = single(&dst);
                    relocate_or_copy(&src, &alt)?;
                    placed.push(alt);
                }
                "replace" => {
                    if let Ok(dm) = fs::symlink_metadata(&dst) {
                        if dm.is_dir() {
                            // A whole folder is not deleted: it goes to the trash.
                            throw(&dst)?;
                        } else {
                            fs::remove_file(&dst)?;
                        }
                    }
                    relocate_or_copy(&src, &dst)?;
                    placed.push(dst);
                }
                _ => continue,
            }
        } else {
            relocate_or_copy(&src, &dst)?;
            placed.push(dst);
        }
    }
    Ok(placed)
}

fn move_whole_dir(src: &Path, dst: &Path) -> Result<()> {
    if fs::rename(src, dst).is_ok() {
        return Ok(());
    }
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let s = entry.path();
        let d = dst.join(entry.file_name());
        if fs::symlink_metadata(&s)?.is_dir() {
            move_whole_dir(&s, &d)?;
        } else {
            relocate_or_copy(&s, &d)?;
        }
    }
    copy_mtime(src, dst);
    Ok(())
}

pub fn relocate_or_copy(src: &Path, dst: &Path) -> Result<()> {
    if fs::rename(src, dst).is_ok() {
        return Ok(());
    }
    let sm = fs::symlink_metadata(src)?;
    if sm.file_type().is_symlink() {
        let target = fs::read_link(src)?;
        symlink(target, dst)?;
    } else {
        fs::copy(src, dst)?;
        let _ = fs::set_permissions(dst, fs::Permissions::from_mode(sm.mode() & 0o777));
    }
    copy_mtime(src, dst);
    Ok(())
}

pub fn extract(t: &mut Job, arc: &Bundle, dest: &Path) -> Result<V> {
    fs::create_dir_all(dest).map_err(|_| denied())?;
    let only: Vec<String> = strings(&t.opt["only"]).map(ToString::to_string).collect();
    let base = normalize_input(text(&t.opt["base"]));
    let smart = t.opt["smart"].as_bool().unwrap_or(false);
    let rule = match text(&t.opt["rule"]) {
        "skip" | "replace" | "both" | "ask" => text(&t.opt["rule"]).to_string(),
        _ => "ask".to_string(),
    };
    let trash = t.opt["trash"].as_bool().unwrap_or(false);

    let (entries, _, _) = arc.inputs(t)?;
    let (total, tops, bomb_ok) = check_security_and_size(&entries, &only, &base, arc, dest, t)?;
    t.total = total;

    // Private temp folder next to the target: if cancelled or failed, nothing is left behind.
    let stage = TempDir::new_in(dest).map_err(|_| denied())?;
    let _ = fs::set_permissions(stage.path(), fs::Permissions::from_mode(0o700));

    let skipped = extract_to_folder(t, arc, stage.path(), &only, &base, bomb_ok)?;
    t.check()?;

    let final_root = if smart && tops.len() > 1 {
        let cand = dest.join(&arc.stem);
        if exists(&cand) && rule == "both" {
            single(&cand)
        } else {
            cand
        }
    } else {
        dest.to_path_buf()
    };

    let mut pins = None;
    let placed = relocate_tree(t, stage.path(), &final_root, &rule, &mut pins, true)?;

    if trash {
        for part in &arc.parts {
            let _ = throw(part);
        }
    }

    // Actual final path: if a single top-level item remained, return its exact path.
    let out_path = if placed.len() == 1 && !(smart && tops.len() > 1) {
        placed[0].clone()
    } else {
        final_root
    };
    Ok(json!({"ok": true, "path": out_path, "skipped": skipped}))
}

fn folder_show() -> PathBuf {
    let base = env::var_os("XDG_CACHE_HOME")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env::var_os("HOME").unwrap_or_default()).join(".cache"));
    base.join("nakar/packages-view")
}

pub fn show(t: &mut Job, arc: &Bundle, input: &str) -> Result<V> {
    let norm = normalize_input(input);
    let rel = safe(&norm)?;
    let root = folder_show();
    fs::create_dir_all(&root)?;
    let _ = fs::set_permissions(&root, fs::Permissions::from_mode(0o700));

    // Kept as TempDir until success is confirmed: on failure, it is deleted automatically.
    let sub = tempfile::Builder::new().prefix("v-").tempdir_in(&root)?;
    let _ = fs::set_permissions(sub.path(), fs::Permissions::from_mode(0o700));

    let only = vec![norm.clone()];
    let _ = extract_to_folder(t, arc, sub.path(), &only, "", false)?;
    let extracted = sub.path().join(&rel);
    if !exists(&extracted) {
        bail!(failure(
            "format",
            nakar_language::t("Entry not found in archive")
        ));
    }
    // No execute permission on preview files.
    if extracted.is_file() {
        let _ = fs::set_permissions(&extracted, fs::Permissions::from_mode(0o600));
    }
    let kept = sub.keep();
    Ok(json!({"ok": true, "path": kept.join(rel)}))
}

/// Deletes what was extracted for preview or undo; with `days`, only items older than that.
pub fn clean(days: u64) -> Result<V> {
    let limit = Duration::from_secs(days * 86_400);
    for e in fs::read_dir(folder_show()).into_iter().flatten().flatten() {
        let old = e
            .metadata()
            .and_then(|m| m.modified())
            .is_ok_and(|t| t.elapsed().unwrap_or_default() >= limit);
        if !old {
            continue;
        }
        if e.file_type().is_ok_and(|t| t.is_dir()) {
            let _ = fs::remove_dir_all(e.path());
        } else {
            let _ = fs::remove_file(e.path());
        }
    }
    Ok(json!({"ok": true}))
}

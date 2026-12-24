//! Estimation, creation, and atomic modification (`create`, `estimate`, `change`) preserving symlinks and dates.
use super::*;
use file::normalize_input;
use std::os::unix::fs::symlink;

type Sources = Vec<(PathBuf, String)>;

fn is_rubbish(name: &str) -> bool {
    matches!(name, ".DS_Store" | "Thumbs.db" | "desktop.ini" | "__MACOSX")
        || name.ends_with(".tmp")
        || name.ends_with('~')
}

fn collect_sources(
    paths: &[PathBuf],
    exclude_hidden: bool,
    exclude_junk: bool,
    t: &Job,
) -> Result<(Sources, u64, u64, u64)> {
    let mut out = Vec::new();
    let mut size = 0u64;
    let mut files = 0u64;
    let mut folders = 0u64;
    let mut visited: HashSet<(u64, u64)> = HashSet::new();

    for p in paths {
        t.check()?;
        let abs = std::path::absolute(p)?;
        let meta = fs::symlink_metadata(&abs).map_err(|_| {
            failure(
                "format",
                nakar_language::tr!("Couldn't find “{name}”", name = name(&abs)),
            )
        })?;
        let base_name = name(&abs);
        if exclude_hidden && base_name.starts_with('.') {
            continue;
        }
        if exclude_junk && is_rubbish(&base_name) {
            continue;
        }
        if meta.file_type().is_symlink() {
            files += 1;
            out.push((abs, base_name));
        } else if meta.is_file() {
            size = size.saturating_add(meta.len());
            files += 1;
            out.push((abs, base_name));
        } else if meta.is_dir() {
            folders += 1;
            out.push((abs.clone(), base_name.clone()));
            visited.insert((meta.dev(), meta.ino()));
            walk_dir(
                &abs,
                &base_name,
                exclude_hidden,
                exclude_junk,
                t,
                &mut visited,
                &mut out,
                &mut size,
                &mut files,
                &mut folders,
            )?;
        }
    }
    Ok((out, size, files, folders))
}

#[allow(clippy::too_many_arguments)]
fn walk_dir(
    dir: &Path,
    rel_prefix: &str,
    exclude_hidden: bool,
    exclude_junk: bool,
    t: &Job,
    visited: &mut HashSet<(u64, u64)>,
    out: &mut Sources,
    size: &mut u64,
    files: &mut u64,
    folders: &mut u64,
) -> Result<()> {
    let mut items: Vec<_> = fs::read_dir(dir)?.flatten().collect();
    items.sort_by_key(|e| e.file_name());
    for entry in items {
        t.check()?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if exclude_hidden && name.starts_with('.') {
            continue;
        }
        if exclude_junk && is_rubbish(&name) {
            continue;
        }
        let full = entry.path();
        let meta = fs::symlink_metadata(&full)?;
        let rel = format!("{rel_prefix}/{name}");
        if meta.file_type().is_symlink() {
            *files += 1;
            out.push((full, rel));
        } else if meta.is_dir() {
            if !visited.insert((meta.dev(), meta.ino())) {
                continue;
            }
            *folders += 1;
            out.push((full.clone(), rel.clone()));
            walk_dir(
                &full,
                &rel,
                exclude_hidden,
                exclude_junk,
                t,
                visited,
                out,
                size,
                files,
                folders,
            )?;
        } else if meta.is_file() {
            *files += 1;
            *size = size.saturating_add(meta.len());
            out.push((full, rel));
        }
    }
    Ok(())
}

fn collect_root_folder(
    root: &Path,
    exclude_hidden: bool,
    exclude_junk: bool,
    t: &Job,
) -> Result<(Sources, u64)> {
    let mut out = Vec::new();
    let mut size = 0u64;
    let mut files = 0u64;
    let mut folders = 0u64;
    let mut visited = HashSet::new();
    let mut top: Vec<_> = fs::read_dir(root)?.flatten().collect();
    top.sort_by_key(|e| e.file_name());
    for entry in top {
        let name = entry.file_name().to_string_lossy().into_owned();
        if exclude_hidden && name.starts_with('.') {
            continue;
        }
        if exclude_junk && is_rubbish(&name) {
            continue;
        }
        let full = entry.path();
        let meta = fs::symlink_metadata(&full)?;
        if meta.file_type().is_symlink() {
            files += 1;
            out.push((full, name));
        } else if meta.is_dir() {
            visited.insert((meta.dev(), meta.ino()));
            folders += 1;
            out.push((full.clone(), name.clone()));
            walk_dir(
                &full,
                &name,
                exclude_hidden,
                exclude_junk,
                t,
                &mut visited,
                &mut out,
                &mut size,
                &mut files,
                &mut folders,
            )?;
        } else if meta.is_file() {
            files += 1;
            size = size.saturating_add(meta.len());
            out.push((full, name));
        }
    }
    Ok((out, size))
}

fn format_from_destination(dest: &Path, given: &str) -> Result<String> {
    let f = if !given.is_empty() {
        given.to_ascii_lowercase()
    } else {
        let low = name(dest).to_ascii_lowercase();
        if low.ends_with(".tar.gz") || low.ends_with(".tgz") {
            "tar.gz".into()
        } else if low.ends_with(".tar.xz") || low.ends_with(".txz") {
            "tar.xz".into()
        } else if low.ends_with(".tar.zst") || low.ends_with(".tzst") {
            "tar.zst".into()
        } else if low.ends_with(".tar.bz2") || low.ends_with(".tbz2") {
            "tar.bz2".into()
        } else if low.ends_with(".tar") {
            "tar".into()
        } else if low.ends_with(".7z") {
            "7z".into()
        } else {
            "zip".into()
        }
    };
    ensure!(
        matches!(
            f.as_str(),
            "zip" | "7z" | "tar" | "tar.gz" | "tar.xz" | "tar.zst" | "tar.bz2"
        ),
        failure("format", nakar_language::t("Unsupported output format"))
    );
    Ok(f)
}

fn level_libarchive(fmt: &str, level: u8) -> u8 {
    let l = level.clamp(1, 5);
    if fmt == "tar.zst" {
        match l {
            1 => 1,
            2 => 3,
            3 => 6,
            4 => 12,
            _ => 19,
        }
    } else {
        match l {
            1 => 1,
            2 => 3,
            3 => 6,
            4 => 8,
            _ => 9,
        }
    }
}

pub fn estimate(t: &mut Job) -> Result<V> {
    let paths: Vec<PathBuf> = strings(&t.opt["paths"]).map(PathBuf::from).collect();
    ensure!(
        !paths.is_empty(),
        failure("format", nakar_language::t("No files to compress"))
    );
    let exclude_hidden = t.opt["excludeHidden"].as_bool().unwrap_or(false);
    let exclude_junk = t.opt["excludeJunk"].as_bool().unwrap_or(false);
    let (_, size, files, folders) = collect_sources(&paths, exclude_hidden, exclude_junk, t)?;
    let ref_dir = paths.first().map(|p| parent(p)).unwrap_or(Path::new("."));
    let free = extract::free_space(ref_dir);
    Ok(json!({
        "ok": true,
        "size": size,
        "files": files,
        "folders": folders,
        "free": free,
    }))
}

fn copy_recursive(src: &Path, dst: &Path) -> Result<()> {
    let meta = fs::symlink_metadata(src)?;
    if meta.file_type().is_symlink() {
        if let Some(par) = dst.parent() {
            fs::create_dir_all(par)?;
        }
        let target = fs::read_link(src)?;
        symlink(target, dst)?;
        copy_mtime(src, dst);
    } else if meta.is_dir() {
        fs::create_dir_all(dst)?;
        for entry in fs::read_dir(src)? {
            let entry = entry?;
            copy_recursive(&entry.path(), &dst.join(entry.file_name()))?;
        }
        let _ = fs::set_permissions(
            dst,
            fs::Permissions::from_mode((meta.mode() & 0o777) | 0o700),
        );
        copy_mtime(src, dst);
    } else if meta.is_file() {
        if let Some(par) = dst.parent() {
            fs::create_dir_all(par)?;
        }
        fs::copy(src, dst)?;
        let _ = fs::set_permissions(dst, fs::Permissions::from_mode(meta.mode() & 0o777));
        copy_mtime(src, dst);
    }
    Ok(())
}

fn prepare_stage_7_z(out_dir: &Path, sources: &Sources) -> Result<(TempDir, Vec<String>)> {
    let ps = TempDir::new_in(out_dir).map_err(|_| denied())?;
    let _ = fs::set_permissions(ps.path(), fs::Permissions::from_mode(0o700));
    let mut top_rels = Vec::new();
    let mut dir_mtimes: Vec<(PathBuf, PathBuf)> = Vec::new();

    for (src, rel) in sources {
        let dst = ps.path().join(rel);
        let meta = fs::symlink_metadata(src)?;
        if meta.file_type().is_symlink() {
            if let Some(par) = dst.parent() {
                fs::create_dir_all(par)?;
            }
            let target = fs::read_link(src)?;
            symlink(target, &dst)?;
            copy_mtime(src, &dst);
        } else if meta.is_dir() {
            fs::create_dir_all(&dst)?;
            dir_mtimes.push((src.clone(), dst));
        } else {
            if let Some(par) = dst.parent() {
                fs::create_dir_all(par)?;
            }
            if fs::hard_link(src, &dst).is_err() {
                fs::copy(src, &dst)?;
                copy_mtime(src, &dst);
            }
        }
        if let Some(first) = rel.split('/').next()
            && !top_rels.iter().any(|x| x == first)
        {
            top_rels.push(first.to_string());
        }
    }
    dir_mtimes.sort_by_key(|a| std::cmp::Reverse(a.1.components().count()));
    for (src, dst) in dir_mtimes {
        copy_mtime(&src, &dst);
    }
    Ok((ps, top_rels))
}

fn replace_atomic(src: &Path, dst: &Path, orig_mode: Option<u32>, overwrite: bool) -> Result<u64> {
    if !overwrite && exists(dst) {
        bail!(busy(dst));
    }
    if let Some(mode) = orig_mode {
        let _ = fs::set_permissions(src, fs::Permissions::from_mode(mode));
    }
    // Ensures durability on disk before replacing the target.
    if let Ok(f) = File::open(src) {
        let _ = f.sync_all();
    }
    let len = fs::metadata(src)?.len();
    fs::rename(src, dst)?;
    Ok(len)
}

/// Saves the archive as it was for undo: a hard link if possible; otherwise a copy if not huge.
fn save_previous(t: &Job, dest: &Path) -> bool {
    let keep = Path::new(text(&t.opt["keep"]));
    if !keep.is_absolute() {
        return false;
    }
    let _ = fs::create_dir_all(parent(keep));
    let _ = fs::remove_file(keep);
    if fs::hard_link(dest, keep).is_err() {
        let little = fs::metadata(dest).is_ok_and(|m| m.len() <= 300 * 1024 * 1024);
        if !little || fs::copy(dest, keep).is_err() {
            let _ = fs::remove_file(keep);
            return false;
        }
        copy_mtime(dest, keep);
    }
    true
}

/// Swaps the archive with the saved one and leaves the current one in its place: calling it again redoes it.
pub fn back(dest: &Path, before: &Path) -> Result<V> {
    ensure!(
        dest.is_file() && before.is_file(),
        failure(
            "format",
            nakar_language::t("Previous file no longer exists")
        )
    );
    let c = |p: &Path| std::ffi::CString::new(p.as_os_str().as_encoded_bytes());
    let (a, b) = (c(dest)?, c(before)?);
    let done = unsafe {
        libc::renameat2(
            libc::AT_FDCWD,
            a.as_ptr(),
            libc::AT_FDCWD,
            b.as_ptr(),
            libc::RENAME_EXCHANGE,
        )
    } == 0;
    if !done {
        // On another disk: both are copied and each is put in place at once.
        let fresh = tempfile::NamedTempFile::new_in(parent(dest))?;
        fs::copy(before, fresh.path())?;
        copy_mtime(before, fresh.path());
        let current = tempfile::NamedTempFile::new_in(parent(before))?;
        fs::copy(dest, current.path())?;
        copy_mtime(dest, current.path());
        fresh.as_file().sync_all()?;
        fresh.persist(dest)?;
        current.persist(before)?;
    }
    Ok(json!({"ok": true, "path": dest}))
}

pub fn create(t: &mut Job, dest: &Path, origin: Option<&Bundle>) -> Result<V> {
    let is_change = origin.is_some();
    let target = if is_change && !text(&t.opt["target"]).is_empty() {
        absolute(text(&t.opt["target"]))?
    } else {
        dest.to_path_buf()
    };

    let overwrite = t.opt["overwrite"].as_bool().unwrap_or(is_change);
    if !overwrite && exists(&target) {
        bail!(busy(&target));
    }
    let orig_mode = if is_change {
        fs::metadata(dest).ok().map(|m| m.mode() & 0o777)
    } else {
        None
    };
    let out_dir = parent(&target);
    fs::create_dir_all(out_dir).map_err(|_| denied())?;

    let fmt_opt = text(&t.opt["format"]).to_string();
    let fmt = if !fmt_opt.is_empty() {
        format_from_destination(&target, &fmt_opt)?
    } else if let Some(arc) = origin {
        format_from_destination(&target, &arc.format)?
    } else {
        format_from_destination(&target, "")?
    };

    let level = t.opt["level"].as_u64().unwrap_or(3).clamp(1, 5) as u8;
    let pw = if is_change {
        if t.opt.get("newPassword").is_some() {
            text(&t.opt["newPassword"]).to_string()
        } else {
            text(&t.opt["password"]).to_string()
        }
    } else {
        text(&t.opt["password"]).to_string()
    };
    let encrypt_names = t.opt["encryptNames"]
        .as_bool()
        .unwrap_or_else(|| origin.is_some_and(|a| a.headers_encrypted));
    let solid = t.opt["solid"].as_bool().unwrap_or(false);
    let volume_mb = t.opt["volumeMB"].as_u64().unwrap_or(0);
    let exclude_hidden = t.opt["excludeHidden"].as_bool().unwrap_or(false);
    let exclude_junk = t.opt["excludeJunk"].as_bool().unwrap_or(false);
    let verify = t.opt["verify"].as_bool().unwrap_or(false);

    // `into`: the inner folder where new entries land.
    let into = normalize_input(text(&t.opt["into"]));
    if !into.is_empty() {
        safe(&into)?;
    }

    // Fast path without recompressing for `change` on zip/7z with 7zz/7z on an atomic copy.
    if let Some(arc) = origin {
        let same_fmt = fmt == arc.format && matches!(fmt.as_str(), "zip" | "7z");
        let sin_recomp = t.opt.get("newPassword").is_none()
            && t.opt.get("level").is_none()
            && t.opt.get("solid").is_none()
            && t.opt.get("volumeMB").is_none()
            && t.opt.get("encryptNames").is_none();
        if arc.can_edit() && same_fmt && sin_recomp && seven::binary().is_some() {
            let add_paths: Vec<PathBuf> = strings(&t.opt["add"]).map(PathBuf::from).collect();
            let (mut add_sources, add_size, _, _) = if add_paths.is_empty() {
                (Vec::new(), 0, 0, 0)
            } else {
                collect_sources(&add_paths, exclude_hidden, exclude_junk, t)?
            };
            if !into.is_empty() {
                for (_, rel) in &mut add_sources {
                    *rel = format!("{into}/{rel}");
                }
            }
            let mkdirs: Vec<PathBuf> = strings(&t.opt["mkdir"])
                .map(|m| safe(&normalize_input(m)))
                .collect::<Result<_>>()?;
            let (entries, _, _) = arc.inputs(t)?;
            // New entries are encrypted like the rest: without the right password nothing is added.
            if !add_sources.is_empty()
                && let Some(e) = entries
                    .iter()
                    .filter(|e| e.encrypted && !e.dir)
                    .min_by_key(|e| e.size)
                && (pw.is_empty() || !seven::key_valid(&arc.path, &pw, &e.path, t)?)
            {
                bail!(password());
            }
            let free = extract::free_space(out_dir);
            if arc.packed.saturating_add(add_size) > free {
                bail!(failure("space", nakar_language::t("Not enough disk space")));
            }
            let out_stage = TempDir::new_in(out_dir).map_err(|_| denied())?;
            let _ = fs::set_permissions(out_stage.path(), fs::Permissions::from_mode(0o700));
            let copy = out_stage.path().join(name(&target));
            fs::copy(&arc.path, &copy)?;

            let deletes: Vec<String> = strings(&t.opt["delete"])
                .map(normalize_input)
                .filter(|s| !s.is_empty())
                .collect();
            let mut renames = Vec::new();
            if let Some(map) = t.opt["rename"].as_object() {
                for (old, fresh) in map {
                    if let Some(ns) = fresh.as_str() {
                        let v = normalize_input(old);
                        let n = normalize_input(ns);
                        let _ = safe(&v)?;
                        let _ = safe(&n)?;
                        renames.push((v, n));
                    }
                }
            }
            for (v, n) in &renames {
                // A name already taken by another entry that stays (itself or something inside).
                let inside = |p: &str, dir: &str| p == dir || p.starts_with(&format!("{dir}/"));
                for e in &entries {
                    let p = normalize_input(&e.path);
                    if inside(&p, n)
                        && !inside(&p, v)
                        && !deletes.iter().any(|d| inside(&p, d))
                        && !renames.iter().any(|(other, _)| inside(&p, other))
                    {
                        bail!(busy(Path::new(n)));
                    }
                }
            }
            let _add_stage;
            let add_arg = if add_sources.is_empty() && mkdirs.is_empty() {
                None
            } else {
                let (ps, mut rels) = prepare_stage_7_z(out_dir, &add_sources)?;
                for m in &mkdirs {
                    fs::create_dir_all(ps.path().join(m))?;
                    let top = m
                        .iter()
                        .next()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned();
                    if !rels.contains(&top) {
                        rels.push(top);
                    }
                }
                _add_stage = Some((ps, rels));
                _add_stage.as_ref().map(|(ps, r)| (ps.path(), r.as_slice()))
            };
            t.total = add_size;
            seven::edit_in_copy(t, &copy, &pw, &deletes, &renames, add_arg)?;
            t.check()?;
            let kept = save_previous(t, dest);
            let packed = replace_atomic(&copy, &target, orig_mode, overwrite)?;
            return Ok(json!({
                "ok": true,
                "kept": kept,
                "path": target,
                "parts": [name(&target)],
                "size": packed,
            }));
        }
    }

    // Full path (create or change with recompression / format or password change).
    let _edit_stage: Option<TempDir>;
    let (sources, total_size, stage_root_for_7z) = if let Some(arc) = origin {
        ensure!(
            arc.can_edit() || !text(&t.opt["target"]).is_empty(),
            failure(
                "format",
                nakar_language::t("This archive format can't be edited directly")
            )
        );
        let (entries, _, _) = arc.inputs(t)?;
        let uncomp: u64 = entries.iter().filter(|e| !e.dir).map(|e| e.size).sum();
        let free = extract::free_space(out_dir);
        // Checks space for both the extracted contents and the final archive.
        if uncomp.saturating_add(arc.packed) > free {
            bail!(failure("space", nakar_language::t("Not enough disk space")));
        }

        let st = TempDir::new_in(out_dir).map_err(|_| denied())?;
        let _ = fs::set_permissions(st.path(), fs::Permissions::from_mode(0o700));

        // 1. Extracts current contents to the temp copy; if anything cannot be preserved, aborts.
        let skipped = extract::extract_to_folder(t, arc, st.path(), &[], "", true)?;
        if !skipped.is_empty() {
            bail!(failure(
                "format",
                nakar_language::t("Archive contains special entries that can't be preserved")
            ));
        }
        t.check()?;

        // 2. Delete entries
        for of in strings(&t.opt["delete"]) {
            let norm = normalize_input(of);
            let rel = safe(&norm)?;
            let p = st.path().join(rel);
            if let Ok(m) = fs::symlink_metadata(&p) {
                if m.is_dir() {
                    fs::remove_dir_all(&p)?;
                } else {
                    fs::remove_file(&p)?;
                }
            }
        }

        // 3. Renombrar entradas
        if let Some(map) = t.opt["rename"].as_object() {
            for (old, fresh) in map {
                let Some(fresh_s) = fresh.as_str() else {
                    continue;
                };
                let src_n = normalize_input(old);
                let dst_n = normalize_input(fresh_s);
                let src_rel = safe(&src_n)?;
                let dst_rel = safe(&dst_n)?;
                let src_p = st.path().join(src_rel);
                let dst_p = st.path().join(&dst_rel);
                if exists(&src_p) {
                    if exists(&dst_p) {
                        bail!(busy(&dst_rel));
                    }
                    if let Some(par) = dst_p.parent() {
                        fs::create_dir_all(par)?;
                    }
                    fs::rename(&src_p, &dst_p)?;
                }
            }
        }

        // 4. Create empty folders
        for mk in strings(&t.opt["mkdir"]) {
            let norm = normalize_input(mk);
            let rel = safe(&norm)?;
            fs::create_dir_all(st.path().join(rel))?;
        }

        // 5. Add new files/folders (preserving symlinks and dates)
        for add in strings(&t.opt["add"]) {
            let src = absolute(add)?;
            let dst = st.path().join(&into).join(name(&src));
            copy_recursive(&src, &dst)?;
        }

        let (f, sz) = collect_root_folder(st.path(), exclude_hidden, exclude_junk, t)?;
        let sp = st.path().to_path_buf();
        _edit_stage = Some(st);
        (f, sz, Some(sp))
    } else {
        let paths: Vec<PathBuf> = strings(&t.opt["paths"]).map(PathBuf::from).collect();
        ensure!(
            !paths.is_empty(),
            failure("format", nakar_language::t("No files to compress"))
        );
        let (f, sz, _, _) = collect_sources(&paths, exclude_hidden, exclude_junk, t)?;
        _edit_stage = None;
        (f, sz, None)
    };

    let free = extract::free_space(out_dir);
    if total_size > free && total_size > 0 {
        bail!(failure("space", nakar_language::t("Not enough disk space")));
    }
    t.total = total_size;

    let out_stage = TempDir::new_in(out_dir).map_err(|_| denied())?;
    let _ = fs::set_permissions(out_stage.path(), fs::Permissions::from_mode(0o700));
    let tmp_out = out_stage.path().join(name(&target));

    let use_7_z = fmt == "7z" || volume_mb > 0 || (encrypt_names && !pw.is_empty());
    if use_7_z {
        if seven::binary().is_some() {
            let _pack_stage: Option<TempDir>;
            let (base_dir, rels) = if let Some(ref sp) = stage_root_for_7z {
                let mut r: Vec<String> = fs::read_dir(sp)?
                    .flatten()
                    .map(|e| e.file_name().to_string_lossy().into_owned())
                    .collect();
                r.sort();
                _pack_stage = None;
                (sp.clone(), r)
            } else {
                let (ps, rels) = prepare_stage_7_z(out_dir, &sources)?;
                let p = ps.path().to_path_buf();
                _pack_stage = Some(ps);
                (p, rels)
            };
            seven::create(
                t,
                &tmp_out,
                &fmt,
                level,
                &pw,
                encrypt_names,
                solid,
                volume_mb,
                &base_dir,
                &rels,
            )?;
        } else if fmt == "7z" && pw.is_empty() && volume_mb == 0 {
            native::write(
                t,
                &tmp_out,
                "7z",
                level_libarchive("7z", level),
                "",
                &sources,
            )?;
        } else {
            bail!(failure(
                "format",
                nakar_language::t("The 7z tool is needed for these options")
            ));
        }
    } else {
        native::write(
            t,
            &tmp_out,
            &fmt,
            level_libarchive(&fmt, level),
            &pw,
            &sources,
        )?;
    }

    t.check()?;

    let mut produced: Vec<PathBuf> = fs::read_dir(out_stage.path())?
        .flatten()
        .map(|e| e.path())
        .collect();
    produced.sort();
    ensure!(!produced.is_empty(), broken());

    if verify {
        let mut check_work = Job {
            opt: json!({"password": pw}),
            cancel: t.cancel.clone(),
            rx: mpsc::channel().1,
            start: Instant::now(),
            last: None,
            total: 0,
            done: 0,
            failures: vec![],
        };
        let arc_check = Bundle::open(&produced[0], &mut check_work)?;
        arc_check.test(&mut check_work)?;
    }

    let kept = is_change && target == dest && save_previous(t, dest);
    let mut final_parts = Vec::new();
    let mut packed_total = 0u64;
    for src in produced {
        let dst = out_dir.join(name(&src));
        let len = replace_atomic(&src, &dst, orig_mode, overwrite)?;
        packed_total = packed_total.saturating_add(len);
        final_parts.push(dst);
    }

    let primary = final_parts.first().cloned().unwrap_or(target);
    Ok(json!({
        "ok": true,
        "kept": kept,
        "path": primary,
        "parts": final_parts.iter().map(|p| name(p)).collect::<Vec<_>>(),
        "size": packed_total,
    }))
}

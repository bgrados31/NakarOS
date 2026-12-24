//! Installing downloaded files: `.flatpakref`, `.flatpak`, `.AppImage` (never executed),
//! and guidance with catalog alternatives for `.exe`, `.msi`, `.deb`, and `.rpm`.
use crate::{
    catalog::Catalog,
    equivalences, flatpak,
    model::{
        AppIndex, AppInstalled, FileInspection, clean_slug, data_dir, failure, home_dir, now_secs,
        write_atomic, xdg_data_home,
    },
    state::{DiskState, evaluate_unused},
};
use anyhow::{Context, Result};
use nakar_language::{t, tr};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    fs::{self, File},
    io::Read,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppLogFile {
    pub id: String,
    pub name: String,
    pub version: String,
    pub summary: String,
    pub path_bin: String,
    pub path_desktop: String,
    pub icon_path: String,
    pub size: u64,
    pub installed_in: i64,
}

#[derive(Default, Serialize, Deserialize)]
struct FilesManifest {
    apps: Vec<AppLogFile>,
}

fn manifest_path() -> PathBuf {
    data_dir().join("files.json")
}

fn dir_icons() -> PathBuf {
    data_dir().join("icons")
}

fn dir_appimages() -> PathBuf {
    home_dir().join("Applications")
}

fn dir_applications() -> PathBuf {
    xdg_data_home().join("applications")
}

fn load_manifest() -> Vec<AppLogFile> {
    fs::read_to_string(manifest_path())
        .ok()
        .and_then(|s| serde_json::from_str::<FilesManifest>(&s).ok())
        .map_or_else(Vec::new, |m| m.apps)
}

fn save_manifest(apps: &[AppLogFile]) -> Result<()> {
    let m = FilesManifest {
        apps: apps.to_vec(),
    };
    let bytes = serde_json::to_vec_pretty(&m)?;
    write_atomic(&manifest_path(), &bytes)?;
    Ok(())
}

fn inside_of_home(p: &Path) -> bool {
    let real = fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    for root in [home_dir(), xdg_data_home()] {
        let base = fs::canonicalize(&root).unwrap_or(root);
        if real.starts_with(&base) && real != base {
            return true;
        }
    }
    false
}

pub fn list_installed(state: &DiskState) -> Vec<AppInstalled> {
    let now = now_secs();
    load_manifest()
        .into_iter()
        .filter(|a| Path::new(&a.path_bin).exists())
        .map(|a| {
            let id = format!("file:{}", a.id);
            let last = state.last_usage.get(&id).copied().unwrap_or(0);
            let (unused, days) = evaluate_unused(last, a.installed_in, now);
            AppInstalled {
                id,
                name: a.name,
                summary: if a.summary.is_empty() {
                    t("Installed from a file").into()
                } else {
                    a.summary
                },
                origin: "file".into(),
                remote: "file".into(),
                scope: "file".into(),
                version: a.version,
                icon: a.icon_path,
                category: "Utility".into(), // untranslated
                size: a.size,
                installed_in: a.installed_in,
                last_usage: last,
                unused,
                days_unused: days,
                guarded: false,
                system_label: String::new(),
                desktop: a.path_desktop,
                file_path: a.path_bin,
                verified: false,
            }
        })
        .collect()
}

/// Computes the squashfs offset at the end of the ELF headers of a type-2 AppImage.
/// Never executes the binary.
pub fn offset_appimage(path: &Path) -> Option<u64> {
    let mut f = File::open(path).ok()?;
    let mut head = [0u8; 64];
    if f.read_exact(&mut head).is_err() {
        return None;
    }
    if &head[0..4] != b"\x7fELF" {
        return None;
    }
    let es_ai2 = &head[8..11] == b"AI\x02";
    let little = head[5] == 1;
    let off = if head[4] == 2 {
        let shoff = if little {
            u64::from_le_bytes(head[0x28..0x30].try_into().ok()?)
        } else {
            u64::from_be_bytes(head[0x28..0x30].try_into().ok()?)
        };
        let shentsize = if little {
            u16::from_le_bytes(head[0x3a..0x3c].try_into().ok()?)
        } else {
            u16::from_be_bytes(head[0x3a..0x3c].try_into().ok()?)
        };
        let shnum = if little {
            u16::from_le_bytes(head[0x3c..0x3e].try_into().ok()?)
        } else {
            u16::from_be_bytes(head[0x3c..0x3e].try_into().ok()?)
        };
        shoff.checked_add(u64::from(shentsize).checked_mul(u64::from(shnum))?)?
    } else {
        let shoff = if little {
            u32::from_le_bytes(head[0x20..0x24].try_into().ok()?)
        } else {
            u32::from_be_bytes(head[0x20..0x24].try_into().ok()?)
        };
        let shentsize = if little {
            u16::from_le_bytes(head[0x2e..0x30].try_into().ok()?)
        } else {
            u16::from_be_bytes(head[0x2e..0x30].try_into().ok()?)
        };
        let shnum = if little {
            u16::from_le_bytes(head[0x30..0x32].try_into().ok()?)
        } else {
            u16::from_be_bytes(head[0x30..0x32].try_into().ok()?)
        };
        u64::from(shoff).checked_add(u64::from(shentsize).checked_mul(u64::from(shnum))?)?
    };

    if es_ai2 {
        return Some(off);
    }
    // Secondary check: see if a SquashFS header (`hsqs`) starts right at `off`
    use std::io::{Seek, SeekFrom};
    if f.seek(SeekFrom::Start(off)).is_ok() {
        let mut magic = [0u8; 4];
        if f.read_exact(&mut magic).is_ok() && (&magic == b"hsqs" || &magic == b"sqsh") {
            return Some(off);
        }
    }
    None
}

fn clean_file_name(path: &Path) -> String {
    let base = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(t("App"));
    let mut parts = Vec::new();
    for p in base.split(['-', '_', ' ']) {
        let low = p.to_ascii_lowercase();
        if low.is_empty()
            || matches!(
                low.as_str(),
                "x86" | "64" | "x86_64" | "amd64" | "linux" | "appimage" | "aarch64" | "arm64"
            )
        {
            break;
        }
        if p.chars().next().is_some_and(|c| c.is_ascii_digit())
            || (low.starts_with('v') && low[1..].chars().next().is_some_and(|c| c.is_ascii_digit()))
        {
            break;
        }
        parts.push(p);
    }
    let out = parts.join(" ");
    if out.is_empty() {
        base.into()
    } else {
        let mut ch = out.chars();
        match ch.next() {
            Some(c) => c.to_uppercase().collect::<String>() + ch.as_str(),
            None => out,
        }
    }
}

#[derive(Default)]
struct DesktopAppImage {
    name: String,
    summary: String,
    name_icon: String,
    version: String,
    categories: String,
    mime: String,
    field_exec: String,
}

fn read_desktop_text(txt: &str) -> DesktopAppImage {
    let mut en_entry = false;
    let mut map: HashMap<String, String> = HashMap::new();
    for raw in txt.lines() {
        let l = raw.trim();
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        if l.starts_with('[') && l.ends_with(']') {
            en_entry = l == "[Desktop Entry]"; // untranslated
            continue;
        }
        if en_entry && let Some((k, v)) = l.split_once('=') {
            map.insert(k.trim().to_string(), v.trim().to_string());
        }
    }
    let lang = crate::catalog::user_locale();
    let pick = |k: &str| -> String {
        map.get(&format!("{k}[{lang}]"))
            .or_else(|| map.get(k))
            .cloned()
            .unwrap_or_default()
    };
    let exec_raw = map.get("Exec").cloned().unwrap_or_default();
    let field_exec = ["%U", "%u", "%F", "%f"]
        .into_iter()
        .find(|f| exec_raw.contains(f))
        .unwrap_or("")
        .to_string();
    let clean_list = |v: &str| -> String {
        let items: Vec<&str> = v
            .split(';')
            .map(str::trim)
            .filter(|s| {
                !s.is_empty()
                    && s.len() <= 100
                    && s.bytes().all(|b| {
                        b.is_ascii_alphanumeric() || matches!(b, b'-' | b'/' | b'.' | b'+' | b'_')
                    })
            })
            .collect();
        if items.is_empty() {
            String::new()
        } else {
            format!("{};", items.join(";"))
        }
    };
    DesktopAppImage {
        name: pick("Name"),
        summary: pick("Comment"),
        name_icon: map.get("Icon").cloned().unwrap_or_default(),
        version: map.get("X-AppImage-Version").cloned().unwrap_or_default(),
        categories: clean_list(map.get("Categories").map_or("", String::as_str)),
        mime: clean_list(map.get("MimeType").map_or("", String::as_str)),
        field_exec,
    }
}

/// Extracts only the `.desktop` and icon of an AppImage using `unsquashfs -o` without executing it.
fn inspect_appimage_content(
    path: &Path,
    off: u64,
    tmp: &Path,
) -> Result<(DesktopAppImage, Option<PathBuf>)> {
    let list_out = Command::new("unsquashfs")
        .args([
            "-o",
            &off.to_string(),
            "-n",
            "-no-xattrs",
            "-lc",
            "-max-depth",
            "1",
        ])
        .arg(path)
        .output()
        .map_err(|_| {
            failure(
                "failed",
                t("The unsquashfs tool is required to read AppImage files"),
            )
        })?;
    if !list_out.status.success() {
        return Err(failure(
            "corrupt",
            t("Could not read the contents of this AppImage"),
        ));
    }
    let names: Vec<String> = String::from_utf8_lossy(&list_out.stdout)
        .lines()
        .filter_map(|l| l.strip_prefix("squashfs-root/"))
        .map(str::to_string)
        .collect();

    let dest = tmp.join("app");
    let extract_one = |name: &str| -> Option<PathBuf> {
        let ok = Command::new("unsquashfs")
            .args([
                "-o",
                &off.to_string(),
                "-n",
                "-no-xattrs",
                "-q",
                "-f",
                "-L",
                "-d",
            ])
            .arg(&dest)
            .arg(path)
            .arg(name)
            .status()
            .is_ok_and(|s| s.success());
        if !ok {
            return None;
        }
        let base_real = fs::canonicalize(&dest).ok()?;
        let p = fs::canonicalize(dest.join(name)).ok()?;
        (p.starts_with(&base_real) && p.is_file()).then_some(p)
    };

    let desk_name = names.iter().find(|n| n.ends_with(".desktop"));
    let desk = desk_name
        .and_then(|n| extract_one(n))
        .and_then(|p| fs::read_to_string(p).ok())
        .map(|t| read_desktop_text(&t))
        .unwrap_or_default();

    let icon_name = names
        .iter()
        .find(|n| {
            let low = n.to_ascii_lowercase();
            (low.ends_with(".png") || low.ends_with(".svg") || low.ends_with(".xpm"))
                && !desk.name_icon.is_empty()
                && Path::new(n)
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .is_some_and(|st| st == desk.name_icon)
        })
        .or_else(|| names.iter().find(|n| n.as_str() == ".DirIcon"))
        .or_else(|| {
            names.iter().find(|n| {
                let low = n.to_ascii_lowercase();
                low.ends_with(".png") || low.ends_with(".svg")
            })
        });
    let icon = icon_name.and_then(|n| extract_one(n));
    Ok((desk, icon))
}

fn detect_unsupported_type(path: &Path) -> Option<(&'static str, &'static str)> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let mut magic = [0u8; 24];
    let n = File::open(path)
        .and_then(|mut f| f.read(&mut magic))
        .unwrap_or(0);
    let head = &magic[..n];

    if ext == "exe" || head.starts_with(b"MZ") {
        return Some((
            "exe",
            t(
                ".exe files are Windows installers and don't run directly on NakarOS. Here you install apps safely from the Store without standalone installers.",
            ),
        ));
    }
    if ext == "msi" || head.starts_with(&[0xd0, 0xcf, 0x11, 0xe0, 0xa1, 0xb1, 0x1a, 0xe1]) {
        return Some((
            "msi",
            t(
                ".msi files are Windows installer packages. On NakarOS you don't need them: install the safe alternative directly from the Store.",
            ),
        ));
    }
    if ext == "deb" || head.starts_with(b"!<arch>\ndebian-binary") {
        return Some((
            "deb",
            t(
                ".deb packages are for Debian and Ubuntu and can't be installed on NakarOS (based on NixOS). Use the Flathub or Nix version instead—it updates cleanly without breaking the system.",
            ),
        ));
    }
    if ext == "rpm" || head.starts_with(&[0xed, 0xab, 0xee, 0xdb]) {
        return Some((
            "rpm",
            t(
                ".rpm packages are for Fedora and Red Hat and don't work on NakarOS. Install the app from Flathub or Nix to keep it clean and up to date.",
            ),
        ));
    }
    None
}

fn read_flatpakref(path: &Path) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let Ok(txt) = fs::read_to_string(path) else {
        return map;
    };
    for raw in txt.lines() {
        let l = raw.trim();
        if l.is_empty() || l.starts_with('#') || l.starts_with('[') {
            continue;
        }
        if let Some((k, v)) = l.split_once('=') {
            map.insert(k.trim().to_string(), v.trim().to_string());
        }
    }
    map
}

/// Inspects any downloaded file (without executing it) and returns metadata or explanation + alternatives.
pub fn inspect(path: &Path, catalog: &Catalog, nix_apps: &[AppIndex]) -> Result<FileInspection> {
    if !path.is_file() {
        return Err(failure("not_found", t("The selected file was not found")));
    }
    let size = fs::metadata(path).map_or(0, |m| m.len());
    let path_s = path.to_string_lossy().into_owned();
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    // 1. Unsupported formats on NakarOS (.exe, .msi, .deb, .rpm) -> explain and offer alternatives
    if let Some((kind, reason)) = detect_unsupported_type(path) {
        let query = equivalences::extract_file_query(&path_s);
        let res = if !query.is_empty() {
            equivalences::search(&catalog.apps, nix_apps, &query, "all", false, 8)
        } else {
            equivalences::search(&catalog.apps, nix_apps, "", "all", false, 0)
        };
        return Ok(FileInspection {
            path: path_s,
            kind: kind.into(),
            supported: false,
            reason: reason.into(),
            name: clean_file_name(path),
            id: String::new(),
            version: String::new(),
            summary: String::new(),
            icon: String::new(),
            size,
            name_remote: String::new(),
            remote_url: String::new(),
            fresh_remote: false,
            suggested_query: query,
            equivalence_note: res.equivalence.map(|e| e.explanation).unwrap_or_default(),
            alternatives: res.items,
        });
    }

    // 2. .flatpakref
    if ext == "flatpakref" {
        let refm = read_flatpakref(path);
        let id = refm.get("Name").cloned().unwrap_or_default();
        let title = refm
            .get("Title")
            .cloned()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| {
                catalog
                    .obtain(&id)
                    .map_or_else(|| clean_file_name(path), |c| c.name.clone())
            });
        let url = refm.get("Url").cloned().unwrap_or_default();
        let rem_nom = refm.get("SuggestRemoteName").cloned().unwrap_or_else(|| {
            if url.contains("flathub") {
                "flathub".into()
            } else {
                "origin-file".into()
            }
        });
        let remotes = flatpak::list_remotes();
        let fresh_remote = !url.is_empty()
            && !remotes
                .iter()
                .any(|r| r.name == rem_nom || (!r.url.is_empty() && r.url == url));
        return Ok(FileInspection {
            path: path_s,
            kind: "flatpakref".into(),
            supported: !id.is_empty(),
            reason: if id.is_empty() {
                t("The .flatpakref file is incomplete or damaged").into()
            } else {
                String::new()
            },
            name: title,
            id,
            version: refm
                .get("Branch")
                .cloned()
                .unwrap_or_else(|| "stable".into()),
            summary: refm
                .get("Comment")
                .cloned()
                .unwrap_or_else(|| t("Flatpak installation reference").into()),
            icon: refm.get("Icon").cloned().unwrap_or_default(),
            size,
            name_remote: rem_nom,
            remote_url: url,
            fresh_remote,
            suggested_query: String::new(),
            equivalence_note: String::new(),
            alternatives: Vec::new(),
        });
    }

    // 3. .flatpak (bundle)
    if ext == "flatpak" {
        return Ok(FileInspection {
            path: path_s,
            kind: "flatpak".into(),
            supported: true,
            reason: String::new(),
            name: clean_file_name(path),
            id: String::new(),
            version: String::new(),
            summary: t("Flatpak package ready to install for your user").into(),
            icon: String::new(),
            size,
            name_remote: String::new(),
            remote_url: String::new(),
            fresh_remote: false,
            suggested_query: String::new(),
            equivalence_note: String::new(),
            alternatives: Vec::new(),
        });
    }

    // 4. .AppImage (never executed)
    if let Some(off) = offset_appimage(path) {
        let tmp = tempfile::tempdir()?;
        let (desk, icon_tmp) = inspect_appimage_content(path, off, tmp.path())?;
        let name = if desk.name.is_empty() {
            clean_file_name(path)
        } else {
            desk.name
        };
        let mut icon_preview = String::new();
        if let Some(ic) = icon_tmp {
            let prev_dir = crate::model::cache_dir().join("previews");
            let _ = fs::create_dir_all(&prev_dir);
            let ext_ic = ic.extension().and_then(|e| e.to_str()).unwrap_or("png");
            let dst = prev_dir.join(format!("{}.{ext_ic}", clean_slug(&name)));
            if fs::copy(&ic, &dst).is_ok() {
                icon_preview = dst.to_string_lossy().into_owned();
            }
        }
        return Ok(FileInspection {
            path: path_s,
            kind: "appimage".into(),
            supported: true,
            reason: String::new(),
            id: format!("file:{}", clean_slug(&name)),
            name,
            version: desk.version,
            summary: if desk.summary.is_empty() {
                t("It will be saved in your home folder and appear with your other apps").into()
            } else {
                desk.summary
            },
            icon: icon_preview,
            size,
            name_remote: String::new(),
            remote_url: String::new(),
            fresh_remote: false,
            suggested_query: String::new(),
            equivalence_note: String::new(),
            alternatives: Vec::new(),
        });
    }

    Err(failure(
        "unsupported_file",
        t("This file type is not a supported installer (.flatpakref, .flatpak, or .AppImage)"),
    ))
}

/// Escapes a path for `Exec=` in `.desktop` per the Freedesktop spec.
fn escape_exec_desktop(path: &Path) -> String {
    let s = path.to_string_lossy();
    let mut quoted = String::with_capacity(s.len() + 8);
    quoted.push('"');
    for ch in s.chars() {
        match ch {
            '\\' => quoted.push_str("\\\\\\\\"),
            '"' => quoted.push_str("\\\""),
            '$' => quoted.push_str("\\$"),
            '`' => quoted.push_str("\\`"),
            '%' => quoted.push_str("%%"),
            _ => quoted.push(ch),
        }
    }
    quoted.push('"');
    quoted
}

/// Integrates an AppImage into `~/Applications/`, extracts its icon, and creates its `.desktop` in the launcher.
pub fn install_appimage(path: &Path, chosen_name: Option<&str>) -> Result<AppLogFile> {
    let Some(off) = offset_appimage(path) else {
        return Err(failure(
            "unsupported_file",
            t("The file is not a valid AppImage"),
        ));
    };
    let tmp = tempfile::tempdir()?;
    let (desk, icon_tmp) = inspect_appimage_content(path, off, tmp.path())?;
    let name = chosen_name
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .or_else(|| (!desk.name.is_empty()).then_some(desk.name.clone()))
        .unwrap_or_else(|| clean_file_name(path));
    // the name can come from the file: a newline would inject commands into the shortcut
    let name: String = name.chars().filter(|c| !c.is_control()).collect();
    let slug = clean_slug(&name);

    let mut list = load_manifest();
    if list.iter().any(|a| a.id == slug) {
        return Err(failure(
            "already_installed",
            tr!("\"{name}\" is already installed from a file", name = name),
        ));
    }

    let app_dir = dir_appimages();
    fs::create_dir_all(&app_dir)?;
    let bin_dst = app_dir.join(format!("{slug}.AppImage"));
    if bin_dst.exists() {
        return Err(failure(
            "already_installed",
            tr!("A file already exists at {p}", p = bin_dst.display()),
        ));
    }
    // Copied under another name: if interrupted, no half-baked program looks installed.
    let part = tempfile::Builder::new()
        .prefix(".nakar-")
        .tempfile_in(&app_dir)?
        .into_temp_path();
    fs::copy(path, &part).context(t("Could not copy the app"))?;
    fs::set_permissions(&part, fs::Permissions::from_mode(0o755))?;

    let mut icon_path = String::new();
    if let Some(ic) = icon_tmp {
        let ic_dir = dir_icons();
        fs::create_dir_all(&ic_dir)?;
        let ext_ic = ic.extension().and_then(|e| e.to_str()).unwrap_or("png");
        let ic_dst = ic_dir.join(format!("{slug}.{ext_ic}"));
        fs::copy(&ic, &ic_dst)?;
        icon_path = ic_dst.to_string_lossy().into_owned();
    }

    let apps_dir = dir_applications();
    fs::create_dir_all(&apps_dir)?;
    let desk_dst = apps_dir.join(format!("nakar-file-{slug}.desktop"));
    let exec_line = if desk.field_exec.is_empty() {
        escape_exec_desktop(&bin_dst)
    } else {
        format!("{} {}", escape_exec_desktop(&bin_dst), desk.field_exec)
    };
    let cats = if desk.categories.is_empty() {
        "Utility;".to_string()
    } else {
        desk.categories
    };
    let mut desktop_txt = format!(
        // untranslated
        "[Desktop Entry]\nType=Application\nName={name}\nComment={}\nExec={exec_line}\nIcon={}\nTerminal=false\nCategories={cats}\n",
        if desk.summary.is_empty() {
            t("AppImage app").to_string()
        } else {
            desk.summary.clone()
        },
        if icon_path.is_empty() {
            "application-x-executable"
        } else {
            &icon_path
        },
    );
    if !desk.mime.is_empty() {
        desktop_txt.push_str(&format!("MimeType={}\n", desk.mime));
    }
    part.persist_noclobber(&bin_dst)
        .context(t("Could not save the app"))?;
    write_atomic(&desk_dst, desktop_txt.as_bytes())?;

    let reg = AppLogFile {
        id: slug,
        name,
        version: desk.version,
        summary: desk.summary,
        path_bin: bin_dst.to_string_lossy().into_owned(),
        path_desktop: desk_dst.to_string_lossy().into_owned(),
        icon_path,
        size: fs::metadata(&bin_dst).map_or(0, |m| m.len()),
        installed_in: now_secs(),
    };
    list.push(reg.clone());
    save_manifest(&list)?;
    Ok(reg)
}

/// Removes an integrated AppImage by deleting only paths from the manifest inside $HOME (AppImage to trash).
pub fn remove_appimage(id: &str) -> Result<()> {
    let key = id.strip_prefix("file:").unwrap_or(id);
    let mut list = load_manifest();
    let Some(pos) = list.iter().position(|a| a.id == key) else {
        return Err(failure("not_found", t("That app is no longer installed")));
    };
    let reg = list.remove(pos);

    let bin_p = Path::new(&reg.path_bin);
    if bin_p.exists() && inside_of_home(bin_p) {
        nakar_files::throw(bin_p)
            .map_err(|_| failure("failed", t("Could not move the app to trash")))?;
    }
    for extra in [&reg.path_desktop, &reg.icon_path] {
        if extra.is_empty() {
            continue;
        }
        let p = Path::new(extra);
        if p.exists() && inside_of_home(p) {
            let _ = fs::remove_file(p);
        }
    }
    save_manifest(&list)?;
    Ok(())
}

pub fn open_appimage(id: &str) -> Result<()> {
    let key = id.strip_prefix("file:").unwrap_or(id);
    let list = load_manifest();
    let Some(reg) = list.iter().find(|a| a.id == key) else {
        return Err(failure("not_found", t("That app was not found")));
    };
    Command::new(&reg.path_bin)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|_| failure("failed", t("Could not open the AppImage")))?;
    Ok(())
}

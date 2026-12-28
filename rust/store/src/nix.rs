//! Nix programs in the user profile (`nix profile`): local index without evaluating nixpkgs
//! on every search, non-admin install/uninstall, and clear unfree/insecure warnings.
use crate::{
    model::{AppDetailExtra, AppIndex, AppInstalled, cache_dir, failure, fold, now_secs},
    state::{DiskState, evaluate_unused},
};
use anyhow::Result;
use nakar_language::{t, tr};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    env, fs,
    io::Read,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

pub fn note_nix() -> &'static str {
    t(
        "Nix package (user profile): installs without admin privileges and without sandboxing. Ideal for utilities and tools not on Flathub.",
    )
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NixInput {
    pub attr: String,
    pub name: String,
    pub summary: String,
    #[serde(default)]
    pub description: String,
    pub version: String,
    pub category: String,
    pub license: String,
    #[serde(default)]
    pub not_free: bool,
    #[serde(default)]
    pub insecure: bool,
    #[serde(default)]
    pub insecure_notice: String,
    #[serde(default)]
    pub web: String,
    #[serde(default)]
    pub words: Vec<String>,
}

type NixRow = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    bool,
    bool,
    &'static str,
    &'static str,
);

/// Initial local catalog of real Nix utilities (works offline without evaluating nixpkgs).
fn index_base() -> Vec<NixInput> {
    let note = note_nix();
    let data: &[NixRow] = &[
        (
            "ripgrep",
            "ripgrep (rg)", // untranslated
            t("Ultra-fast text search for files and code"),
            "Development",
            "MIT",
            false,
            false,
            "",
            "buscar grep texto codigo terminal", // untranslated
        ),
        (
            "fd",
            "fd",
            t("Fast, simple alternative to find for locating files"),
            "Utility",
            "MIT",
            false,
            false,
            "",
            "archivos buscar find terminal", // untranslated
        ),
        (
            "bat",
            "bat",
            t("Terminal file viewer with syntax highlighting and line numbers"),
            "Utility",
            "MIT",
            false,
            false,
            "",
            "cat texto colores codigo terminal", // untranslated
        ),
        (
            "btop",
            "btop",
            t("Interactive CPU, memory, disk, and network monitor"),
            "System",
            "Apache-2.0",
            false,
            false,
            "",
            "monitor cpu ram tareas rendimiento", // untranslated
        ),
        (
            "htop",
            "htop",
            t("Classic process and system resource monitor"),
            "System",
            "GPL-2.0-only",
            false,
            false,
            "",
            "procesos cpu ram monitor", // untranslated
        ),
        (
            "jq",
            "jq",
            t("Command-line JSON processor"),
            "Development",
            "MIT",
            false,
            false,
            "",
            "json datos terminal", // untranslated
        ),
        (
            "fzf",
            "fzf",
            t("Interactive fuzzy finder for files and history"),
            "Utility",
            "MIT",
            false,
            false,
            "",
            "buscar fuzzy terminal", // untranslated
        ),
        (
            "neovim",
            "Neovim",
            t("Extensible keyboard-focused text editor"),
            "Development",
            "Apache-2.0",
            false,
            false,
            "",
            "vim editor codigo programacion", // untranslated
        ),
        (
            "helix",
            "Helix",
            t("Modern modal editor with built-in highlighting and completion"),
            "Development",
            "MPL-2.0",
            false,
            false,
            "",
            "editor codigo programacion", // untranslated
        ),
        (
            "git",
            "Git",
            t("Distributed version control for code projects"),
            "Development",
            "GPL-2.0-only",
            false,
            false,
            "",
            "versiones repositorio codigo", // untranslated
        ),
        (
            "gh",
            "GitHub CLI", // untranslated
            t("Manage repositories, issues, and pull requests from the terminal"),
            "Development",
            "MIT",
            false,
            false,
            "",
            "github git pull request", // untranslated
        ),
        (
            "tmux",
            "tmux",
            t("Terminal multiplexer for split panes and persistent sessions"),
            "Utility",
            "ISC",
            false,
            false,
            "",
            "terminal sesiones paneles", // untranslated
        ),
        (
            "yt-dlp",
            "yt-dlp",
            t("Video and audio downloader from hundreds of websites"),
            "AudioVideo",
            "Unlicense",
            false,
            false,
            "",
            "youtube descargar video musica", // untranslated
        ),
        (
            "ffmpeg",
            "FFmpeg",
            t("Complete video and audio converter and processor"),
            "AudioVideo",
            "GPL-3.0-or-later",
            false,
            false,
            "",
            "video audio convertir mp4 mp3", // untranslated
        ),
        (
            "imagemagick",
            "ImageMagick",
            t("Batch tool to convert, crop, and transform images"),
            "Graphics",
            "ImageMagick",
            false,
            false,
            "",
            "imagenes convertir fotos lotes", // untranslated
        ),
        (
            "pandoc",
            "Pandoc",
            t("Converts documents between Markdown, Word, PDF, HTML, and LaTeX"),
            "Office",
            "GPL-2.0-or-later",
            false,
            false,
            "",
            "documentos markdown word pdf convertir", // untranslated
        ),
        (
            "rclone",
            "rclone",
            t("Syncs files with Google Drive, Nextcloud, S3, and other services"),
            "Network",
            "MIT",
            false,
            false,
            "",
            "nube drive sincronizar copia", // untranslated
        ),
        (
            "restic",
            "restic",
            t("Fast, verifiable encrypted backups"),
            "Utility",
            "BSD-2-Clause",
            false,
            false,
            "",
            "backup copia seguridad cifrado", // untranslated
        ),
        (
            "syncthing",
            "Syncthing",
            t("Private folder sync between your devices without third-party clouds"),
            "Network",
            "MPL-2.0",
            false,
            false,
            "",
            "sincronizar carpetas privado p2p", // untranslated
        ),
        (
            "tailscale",
            "Tailscale",
            t("Simple private network over WireGuard to connect your devices"),
            "Network",
            "BSD-3-Clause",
            false,
            false,
            "",
            "vpn red wireguard remoto", // untranslated
        ),
        (
            "hugo",
            "Hugo",
            t("Ultra-fast static website generator"),
            "Development",
            "Apache-2.0",
            false,
            false,
            "",
            "web blog estatico html", // untranslated
        ),
        (
            "nodejs",
            "Node.js",
            t("JavaScript runtime for web development and utilities"),
            "Development",
            "MIT",
            false,
            false,
            "",
            "javascript npm desarrollo web", // untranslated
        ),
        (
            "python3",
            "Python 3",
            t("Python interpreter for automation, science, and programming"),
            "Development",
            "PSF-2.0",
            false,
            false,
            "",
            "python programar ciencia datos", // untranslated
        ),
        (
            "rustc",
            "Rust",
            t("Rust language compiler for fast, safe programs"),
            "Development",
            "MIT OR Apache-2.0", // untranslated
            false,
            false,
            "",
            "rust cargo compilar desarrollo", // untranslated
        ),
        (
            "go",
            "Go",
            t("Fast, simple programming language for services and tools"),
            "Development",
            "BSD-3-Clause",
            false,
            false,
            "",
            "golang desarrollo programar", // untranslated
        ),
        (
            "sqlite",
            "SQLite",
            t("Lightweight single-file database with terminal client"),
            "Development",
            "blessing",
            false,
            false,
            "",
            "sql base datos", // untranslated
        ),
        (
            "ncdu",
            "ncdu",
            t("Visual terminal disk usage analyzer"),
            "System",
            "MIT",
            false,
            false,
            "",
            "disco espacio limpieza", // untranslated
        ),
        (
            "fastfetch",
            "Fastfetch",
            t("Displays hardware and system info in the terminal"),
            "System",
            "MIT",
            false,
            false,
            "",
            "sistema informacion hardware neofetch", // untranslated
        ),
        (
            "tldr",
            "tealdeer (tldr)", // untranslated
            t("Short, clear examples for terminal commands"),
            "Education",
            "MIT",
            false,
            false,
            "",
            "ayuda manual ejemplos terminal", // untranslated
        ),
        (
            "unrar",
            "UnRAR",
            t("Official RAR archive extractor (proprietary RARLAB license)"),
            "Utility",
            "Unfree",
            true,
            false,
            "",
            "rar winrar descomprimir", // untranslated
        ),
        (
            "discord-ptb",
            "Discord PTB", // untranslated
            t("Desktop testing build of Discord (proprietary software)"),
            "Network",
            "Unfree",
            true,
            false,
            "",
            "chat voz discord juegos", // untranslated
        ),
        (
            "vscode",
            "Visual Studio Code", // untranslated
            t("Microsoft code editor (official proprietary build)"),
            "Development",
            "Unfree",
            true,
            false,
            "",
            "codigo editor microsoft vsc", // untranslated
        ),
        (
            "openssl_1_1",
            t("OpenSSL 1.1 (legacy)"),
            t("Legacy cryptographic library without security support"),
            "System",
            "OpenSSL",
            false,
            true,
            t(
                "Unsupported since 2023 with unpatched vulnerabilities. Use only if a legacy app requires it.",
            ),
            "ssl crypto legado", // untranslated
        ),
    ];
    data.iter()
        .map(
            |(attr, name, summary, cat, lic, not_free, insecure, notice, pals)| NixInput {
                attr: (*attr).into(),
                name: (*name).into(),
                summary: (*summary).into(),
                description: format!("{summary}.\n\n{note}"),
                version: String::new(), // known once installed
                category: (*cat).into(),
                license: (*lic).into(),
                not_free: *not_free,
                insecure: *insecure,
                insecure_notice: (*notice).into(),
                web: String::new(),
                words: pals.split_whitespace().map(str::to_string).collect(),
            },
        )
        .collect()
}

pub fn index_path_nix() -> PathBuf {
    if let Ok(p) = env::var("NAKAR_STORE_NIX_INDEX")
        && !p.is_empty()
    {
        return PathBuf::from(p);
    }
    cache_dir().join("nix-index.json")
}

/// `nix` with profiles enabled, even if the system does not ship them that way.
fn order() -> Command {
    let mut c = Command::new("nix");
    c.env(
        "NIX_CONFIG",
        "extra-experimental-features = nix-command flakes", // untranslated
    );
    c
}

pub fn detect_nix() -> bool {
    order()
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

/// Loads the local Nix index (never runs `nix search` or evaluates nixpkgs during search).
pub fn load_index() -> (Vec<AppIndex>, Vec<NixInput>) {
    let p = index_path_nix();
    let inputs: Vec<NixInput> = if let Ok(txt) = fs::read_to_string(&p)
        && let Ok(v) = serde_json::from_str::<Vec<NixInput>>(&txt)
        && !v.is_empty()
    {
        v
    } else {
        index_base()
    };

    let apps = inputs
        .iter()
        .map(|e| {
            let id = format!("nix:{}", e.attr);
            let mut kw = e.words.iter().map(|s| fold(s)).collect::<Vec<_>>();
            kw.push(fold(&e.attr));
            kw.push("nix".into());
            AppIndex {
                p_name: fold(&e.name),
                p_summary: fold(&e.summary),
                p_kw: kw.join(" "),
                id,
                name: e.name.clone(),
                summary: e.summary.clone(),
                origin: "nix".into(),
                remote: "nixpkgs".into(),
                category: e.category.clone(),
                categories: vec![e.category.clone()],
                icon: String::new(),
                icon_local: String::new(),
                cover_capture: String::new(),
                developer: "Nixpkgs".into(),
                license: e.license.clone(),
                free_license: !e.not_free,
                verified: false,
                verified_by: String::new(),
                version: e.version.clone(),
                version_date: 0,
                age: None,
                download: 0,
                installed_bytes: 0,
                popularity: 0,
                branch: "nixpkgs".into(),
                runtime: String::new(),
                not_free: e.not_free,
                insecure: e.insecure,
                insecure_notice: e.insecure_notice.clone(),
                detail_off: 0,
                detail_len: 0,
            }
        })
        .collect();
    (apps, inputs)
}

pub fn nix_extra_detail(inputs: &[NixInput], id: &str) -> AppDetailExtra {
    let note = note_nix();
    let attr = id.strip_prefix("nix:").unwrap_or(id);
    if let Some(e) = inputs.iter().find(|x| x.attr == attr) {
        let mut desc = if e.description.is_empty() {
            format!("{}\n\n{note}", e.summary)
        } else {
            e.description.clone()
        };
        if e.not_free {
            desc.push_str("\n\n");
            desc.push_str(t("License notice: this app is not free software."));
        }
        if e.insecure {
            desc.push_str("\n\n");
            desc.push_str(&tr!(
                "Security warning: {msg}",
                msg = if e.insecure_notice.is_empty() {
                    t("This package is marked as insecure in nixpkgs.")
                } else {
                    &e.insecure_notice
                }
            ));
        }
        AppDetailExtra {
            id: id.to_string(),
            description: desc,
            captures: Vec::new(),
            versions: Vec::new(),
            web: e.web.clone(),
            bugs_url: String::new(),
            donate_url: String::new(),
        }
    } else {
        AppDetailExtra {
            id: id.to_string(),
            description: note.into(),
            ..Default::default()
        }
    }
}

/// Lists programs installed in the user profile with `nix profile list --json`.
pub fn installed(inputs: &[NixInput], state: &DiskState) -> Vec<AppInstalled> {
    let Ok(out) = order().args(["profile", "list", "--json"]).output() else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    let Ok(v) = serde_json::from_slice::<Value>(&out.stdout) else {
        return Vec::new();
    };
    let Some(elems) = v.get("elements").and_then(Value::as_object) else {
        return Vec::new();
    };
    let now = now_secs();
    let mut output = Vec::new();
    for (key, info) in elems {
        if info.get("active").and_then(Value::as_bool) == Some(false) {
            continue;
        }
        let attr_raw = info.get("attrPath").and_then(Value::as_str).unwrap_or(key);
        let attr = attr_raw.rsplit('.').next().unwrap_or(key).to_string();
        let id = format!("nix:{attr}");
        let meta = inputs.iter().find(|e| e.attr == attr || e.attr == *key);
        let store_path = info
            .get("storePaths")
            .and_then(Value::as_array)
            .and_then(|a| a.first())
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let version = store_path
            .rsplit_once('-')
            .map(|(_, ver)| ver.to_string())
            .filter(|s| s.chars().next().is_some_and(|c| c.is_ascii_digit()))
            .or_else(|| meta.map(|m| m.version.clone()))
            .unwrap_or_default();
        let installed_in = state.installed_in.get(&id).copied().unwrap_or(0);
        let last = state.last_usage.get(&id).copied().unwrap_or(0);
        let (unused, days) = evaluate_unused(last, installed_in, now);
        output.push(AppInstalled {
            id,
            name: meta.map_or_else(|| attr.clone(), |m| m.name.clone()),
            summary: meta.map_or_else(|| note_nix().into(), |m| m.summary.clone()),
            origin: "nix".into(),
            remote: "nixpkgs".into(),
            scope: "user".into(),
            version,
            icon: String::new(),
            category: meta.map_or_else(|| "Utility".into(), |m| m.category.clone()),
            size: 0,
            installed_in,
            last_usage: last,
            unused,
            days_unused: days,
            guarded: false,
            system_label: String::new(),
            desktop: String::new(),
            file_path: store_path,
            verified: false,
        });
    }
    output
}

/// Checks whether installing a Nix package requires explicit confirmation (unfree or insecure).
pub fn check_policy(
    inputs: &[NixInput],
    id: &str,
    allow_unfree: bool,
    allow_insecure: bool,
) -> Result<()> {
    let attr = id.strip_prefix("nix:").unwrap_or(id);
    if let Some(e) = inputs.iter().find(|x| x.attr == attr) {
        if e.insecure && !allow_insecure {
            let msg = if e.insecure_notice.is_empty() {
                tr!(
                    "\"{name}\" is marked as insecure in Nix. Confirm only if you know why you need it.",
                    name = e.name
                )
            } else {
                tr!(
                    "\"{name}\" is marked as insecure: {notice}",
                    name = e.name,
                    notice = e.insecure_notice
                )
            };
            return Err(failure("insecure", msg));
        }
        if e.not_free && !allow_unfree {
            return Err(failure(
                "unfree",
                tr!(
                    "\"{name}\" has a non-free license ({lic}). Confirm if you want to install it in your Nix profile anyway.",
                    name = e.name,
                    lic = e.license
                ),
            ));
        }
    }
    Ok(())
}

pub fn install(
    id: &str,
    allow_unfree: bool,
    allow_insecure: bool,
    cancel: &Arc<AtomicBool>,
    mut progress: impl FnMut(&str, f64),
) -> Result<()> {
    let attr = id.strip_prefix("nix:").unwrap_or(id);
    if attr.is_empty()
        || !attr
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
    {
        return Err(failure("input", t("Invalid Nix package name")));
    }
    progress(t("Preparing package in your Nix profile…"), 10.0);
    let mut cmd = order();
    cmd.args(["profile", "install", &format!("nixpkgs#{attr}")]);
    if allow_unfree {
        cmd.arg("--impure").env("NIXPKGS_ALLOW_UNFREE", "1");
    }
    if allow_insecure {
        cmd.arg("--impure").env("NIXPKGS_ALLOW_INSECURE", "1");
    }
    cmd.stdout(Stdio::null()).stderr(Stdio::piped());
    let mut child = cmd
        .spawn()
        .map_err(|_| failure("nix_missing", t("\"nix\" was not found on this device")))?;
    // keep reading stdout: if the pipe fills up, nix stalls
    let mut mouth = child.stderr.take();
    let ear = std::thread::spawn(move || {
        let mut t = Vec::new();
        if let Some(b) = &mut mouth {
            let _ = b.read_to_end(&mut t);
        }
        String::from_utf8_lossy(&t).trim().to_string()
    });

    loop {
        if cancel.load(Ordering::Relaxed) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(failure("cancelled", t("Operation cancelled")));
        }
        if let Some(st) = child.try_wait()? {
            if st.success() {
                progress(t("Installed in your Nix profile"), 100.0);
                return Ok(());
            }
            let err = ear.join().unwrap_or_default();
            let low = err.to_ascii_lowercase();
            if low.contains("unfree") {
                return Err(failure(
                    "unfree",
                    t("This package has a non-free license and requires your confirmation"),
                ));
            }
            if low.contains("insecure") {
                return Err(failure(
                    "insecure",
                    t("This package is marked as insecure and requires your confirmation"),
                ));
            }
            // untranslated: from here
            if low.contains("could not resolve")
                || low.contains("network")
                || low.contains("unable to download")
            {
                // untranslated: to here
                return Err(failure(
                    "network",
                    t("Offline: cannot download Nix package"),
                ));
            }
            // untranslated: from here
            if low.contains("no space left") {
                // untranslated: to here
                return Err(failure("space", t("Not enough space left on disk")));
            }
            return Err(failure(
                "failed",
                if err.is_empty() {
                    t("Could not install the Nix package").into()
                } else {
                    err.lines().last().unwrap_or(&err).to_string()
                },
            ));
        }
        std::thread::sleep(std::time::Duration::from_millis(80));
    }
}

pub fn remove(id: &str) -> Result<()> {
    let attr = id.strip_prefix("nix:").unwrap_or(id);
    // Find the real element name in `nix profile list --json`
    let mut key_elem = attr.to_string();
    if let Ok(o) = order().args(["profile", "list", "--json"]).output()
        && o.status.success()
        && let Ok(v) = serde_json::from_slice::<Value>(&o.stdout)
        && let Some(elems) = v.get("elements").and_then(Value::as_object)
    {
        for (k, info) in elems {
            let ap = info.get("attrPath").and_then(Value::as_str).unwrap_or("");
            if k == attr || ap.rsplit('.').next() == Some(attr) {
                key_elem = k.clone();
                break;
            }
        }
    }
    let out = order()
        .args(["profile", "remove", &key_elem])
        .output()
        .map_err(|_| failure("nix_missing", t("\"nix\" was not found on this device")))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(failure(
            "failed",
            if err.is_empty() {
                t("Could not remove the app from your Nix profile").into()
            } else {
                err
            },
        ));
    }
    Ok(())
}

/// Opens a Nix program: with its shortcut if it has a window; if terminal-only, in one with its help shown.
pub fn open(inputs: &[NixInput], state: &DiskState, id: &str) -> Result<()> {
    let Some(app) = installed(inputs, state).into_iter().find(|a| a.id == id) else {
        return Err(failure("not_found", t("That app is not installed")));
    };
    let root = Path::new(&app.file_path);
    let inside = |d: &str, ext: Option<&str>| -> Vec<PathBuf> {
        let mut l: Vec<PathBuf> = fs::read_dir(root.join(d))
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().and_then(|e| e.to_str()) == ext || ext.is_none())
            .filter(|p| {
                !p.file_name()
                    .is_some_and(|n| n.as_encoded_bytes()[0] == b'.')
            })
            .collect();
        l.sort();
        l
    };
    let mut c = if let Some(d) = inside("share/applications", Some("desktop")).first() {
        let mut c = Command::new("gio");
        c.arg("launch").arg(d);
        c
    } else {
        let bins = inside("bin", None);
        let attr = id.strip_prefix("nix:").unwrap_or(id);
        let Some(b) = bins
            .iter()
            .find(|b| b.file_name().is_some_and(|n| n == attr))
            .or(bins.first())
        else {
            return Err(failure(
                "failed",
                t("This program doesn't open on its own: it's used by other apps"),
            ));
        };
        let mut c = Command::new(env::var("NAKAR_BIN").unwrap_or_else(|_| "nakar".into()));
        c.args([
            "terminal",
            "-e",
            "sh",
            "-c",
            "\"$0\" --help 2>&1; exec \"${SHELL:-sh}\"",
        ])
        .arg(b);
        c
    };
    c.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| failure("failed", t("Could not open the app")))?;
    Ok(())
}

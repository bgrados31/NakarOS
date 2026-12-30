//! Short desktop commands: open an app, set a wallpaper, and show a file in its folder.
pub(crate) mod annotate;
pub(crate) mod capture;
mod card;
mod color;
mod console;
mod creator;
mod desktop;
pub(crate) mod desktops;
pub(crate) mod emojis;
mod face;
mod gallery;
mod hello;
pub mod lean;
mod mode;
mod pack;
mod photo;
mod projection;
pub use mode::mode;
mod screens;
pub(crate) mod screenshot2;
mod social;
mod terminal_look;
pub(crate) mod themes;
pub(crate) mod widgets;
mod window;
use anyhow::{Context, Result, bail, ensure};
use rustix::{
    fs::{FlockOperation, fcntl_lock},
    io::{FdFlags, fcntl_setfd},
};
use std::{
    env,
    fs::{self, File},
    io::{Read, Write},
    os::unix::process::CommandExt,
    path::{Path, PathBuf, absolute},
    process::Command,
};

const WALLPAPERS: &[&str] = &[
    "jpg", "jpeg", "png", "webp", "gif", "bmp", "avif", "heic", "heif", "svg", "tif", "tiff",
    "jxl", "mp4", "webm", "mkv", "mov", "avi", "m4v", "wmv", "flv", "mpg", "mpeg", "ogv", "3gp",
    "ts",
];

/// A path or a `file://` from another program, as an absolute path. The lists of Files (`recent:`) pass through unchanged.
fn path(text: &str) -> Result<PathBuf> {
    if let "recent:" | "featured:" | "trash:" = text {
        return Ok(text.into());
    }
    let path = match text.strip_prefix("file://") {
        Some(rest) => PathBuf::from(decode_percent(
            rest.strip_prefix("localhost").unwrap_or(rest),
        )?),
        None => PathBuf::from(text),
    };
    Ok(fs::canonicalize(&path).or_else(|_| absolute(&path))?)
}

fn decode_percent(text: &str) -> Result<String> {
    let mut output = Vec::with_capacity(text.len());
    let mut rest = text.as_bytes();
    while let [b, tail @ ..] = rest {
        let pair = tail
            .get(..2)
            .and_then(|h| std::str::from_utf8(h).ok())
            .and_then(|h| u8::from_str_radix(h, 16).ok());
        (rest, _) = match pair {
            Some(value) if *b == b'%' => (&tail[2..], output.push(value)),
            _ => (tail, output.push(*b)),
        };
    }
    String::from_utf8(output).context(nakar_language::t("Invalid address"))
}

fn encode_file_url(path: &Path) -> String {
    let mut output = String::from("file://");
    for &b in path.as_os_str().as_encoded_bytes() {
        match b {
            b'/' | b'-' | b'_' | b'.' | b'~' | b'0'..=b'9' | b'a'..=b'z' | b'A'..=b'Z' => {
                output.push(b as char)
            }
            _ => output.push_str(&format!("%{b:02X}")),
        }
    }
    output
}

fn state() -> Result<PathBuf> {
    let base = env::var_os("XDG_STATE_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| env::home_dir().map(|h| h.join(".local/state")))
        .context(nakar_language::t("Home folder not found"))?;
    Ok(base.join("nakar"))
}

fn set_background(args: &[String]) -> Result<()> {
    let [which] = args else {
        bail!("Usage: nakar background FILE | theme | theme:NAME | set:NAME")
    };
    if which == "theme" {
        return save_background("");
    }
    // one of the ones bundled with the theme: switches automatically between day and night
    if let Some(id) = which.strip_prefix("theme:") {
        ensure!(
            !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'),
            nakar_language::t("That wallpaper is not from this theme")
        );
        return save_background(which);
    }
    // one of the person's own, which can also have a photo for the night
    if let Some(id) = which.strip_prefix("set:") {
        ensure!(
            !id.is_empty()
                && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
                && pack::Kind::Wallpaper
                    .read(&pack::Kind::Wallpaper.dir().join(id))
                    .is_ok(),
            nakar_language::t("That wallpaper is not here")
        );
        return save_background(which);
    }
    let image = path(which)?;
    let kind = image
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_lowercase();
    ensure!(
        WALLPAPERS.contains(&kind.as_str()),
        nakar_language::t("That file type cannot be used as wallpaper")
    );
    ensure!(
        image.is_file(),
        "{}",
        nakar_language::tr!("{path} does not exist", path = image.display())
    );
    save_background(
        image
            .to_str()
            .context(nakar_language::t("Couldn't read the name"))?,
    )
}

/// Empty means "the theme's". It is not deleted: the base watches this file.
fn save_background(text: &str) -> Result<()> {
    let file = state()?.join("wallpaper");
    fs::create_dir_all(file.parent().unwrap())?;
    let fresh = file.with_extension(format!("{}", std::process::id()));
    fs::write(&fresh, text)?;
    Ok(fs::rename(fresh, file)?)
}

/// Opens the file manager with the file selected. Handled by whoever owns the bus name.
fn show(args: &[String]) -> Result<()> {
    let [which] = args else {
        bail!("Usage: nakar show FILE")
    };
    let done = Command::new("busctl")
        .args([
            "--user",
            "--quiet",
            "call",
            "org.freedesktop.FileManager1",
            "/org/freedesktop/FileManager1",
            "org.freedesktop.FileManager1",
            "ShowItems",
            "ass",
            "1",
            &encode_file_url(&path(which)?),
            "",
        ])
        .status()
        .context(nakar_language::t("Couldn't reach the desktop"))?;
    ensure!(
        done.success(),
        nakar_language::t("No file manager responded")
    );
    Ok(())
}

/// Folder with `apps/` and `components/`: the package's or, during development, whatever NAKAR_DATA says.
fn data() -> Result<PathBuf> {
    if let Some(folder) = env::var_os("NAKAR_DATA") {
        return Ok(folder.into());
    }
    let program = env::current_exe()?;
    let folder = program
        .parent()
        .and_then(Path::parent)
        .context(nakar_language::t("Program is outside its package"))?
        .join("share/nakar");
    ensure!(
        folder.join("apps").is_dir(),
        nakar_language::t("NakarOS apps are missing")
    );
    Ok(folder)
}

/// The person's terminal: ours, unless they chose another one in Settings or with $TERMINAL.
fn chosen_terminal() -> Option<String> {
    let own = |name: &str| {
        name.is_empty() || name.contains("nakar") || name.trim_end_matches(".desktop") == "terminal"
    };
    let by_hand = env::var("TERMINAL").unwrap_or_default();
    if !own(&by_hand) {
        return Some(by_hand);
    }
    let text = fs::read_to_string(themes::config_dir().join("kdeglobals")).unwrap_or_default();
    let name = nakar_language::field_at(&text, "General", "TerminalApplication")?; // untranslated
    let name = name.trim();
    let program = name
        .trim_end_matches(".desktop")
        .rsplit('.')
        .next()?
        .to_lowercase();
    (!own(name)).then_some(match program.as_str() {
        "console" => "kgx".into(),
        _ => program,
    })
}

/// Opens the terminal in a folder. With a line after `--`, it runs it there and leaves the terminal open; with `-e`, a program and nothing else, as
/// other terminals do.
fn terminal(args: &[String]) -> Result<()> {
    let at = args.iter().position(|a| a == "-e" || a == "--");
    let (args, rest) = args.split_at(at.unwrap_or(args.len()));
    let order: &[String] = rest.get(1..).unwrap_or_default();
    let line = (rest.first().is_some_and(|a| a == "--") && order.len() == 1).then(|| &order[0]);
    let folder = match args {
        [] => env::current_dir()?,
        [folder] => path(folder)?,
        _ => bail!("Usage: nakar terminal [FOLDER] [-- LINE | -e PROGRAM…]"),
    };
    ensure!(
        folder.is_dir(),
        "{}",
        nakar_language::tr!("{path} does not exist", path = folder.display())
    );
    let others = [
        "xdg-terminal-exec",
        "konsole",
        "foot",
        "kitty",
        "alacritty",
        "ghostty",
        "wezterm",
        "gnome-terminal",
        "xterm",
    ];
    // Almost all of them understand -e; a line stays afterwards, in the person's shell
    let words: Vec<String> = match line {
        Some(line) => {
            let shell = env::var("SHELL").unwrap_or_else(|_| "bash".into());
            let words = [
                "bash",
                "-c",
                "eval \"$1\"; exec \"$2\"",
                "bash",
                line,
                &shell,
            ];
            words.map(str::to_owned).to_vec()
        }
        None => order.to_vec(),
    };
    let run = |name: &str| {
        let mut o = Command::new(name);
        if !words.is_empty() {
            if name != "xdg-terminal-exec" {
                o.arg("-e");
            }
            o.args(&words);
        }
        o.current_dir(&folder).env("PWD", &folder).exec()
    };
    if let Some(name) = chosen_terminal() {
        let failure = run(&name);
        if failure.kind() != std::io::ErrorKind::NotFound {
            return Err(failure).context(nakar_language::tr!("Couldn't open {name}", name = name));
        }
    }
    if rune_window("terminal").is_some()
        || data().is_ok_and(|d| d.join("apps/terminal/shell.qml").is_file())
    {
        let asked = match line {
            Some(line) => serde_json::json!({ "line": line }).to_string(),
            None if !order.is_empty() => serde_json::json!({ "run": order }).to_string(),
            None => String::new(),
        };
        // SAFETY: a short command, with a single thread: it is replaced by the window right away.
        unsafe { env::set_var("NAKAR_ORDER", asked) };
        return open(&["terminal".into(), folder.to_string_lossy().into_owned()]);
    }
    for name in others {
        let failure = run(name);
        if failure.kind() != std::io::ErrorKind::NotFound {
            return Err(failure).context(nakar_language::tr!("Couldn't open {name}", name = name));
        }
    }
    bail!("{}", nakar_language::t("No terminal installed"))
}

/// `nakar desktop notice APP TITLE [TEXT]`: a notice in the name of an app.
fn notice(args: &[String]) -> Result<()> {
    let [app, title, rest @ ..] = args else {
        bail!("Usage: nakar desktop notice APP TITLE [TEXT]");
    };
    let text = rest.first().map_or("", String::as_str);
    let hints = std::collections::HashMap::from([(
        "desktop-entry", // untranslated
        zbus::zvariant::Value::from(app.as_str()),
    )]);
    zbus::blocking::Connection::session()?.call_method(
        Some("org.freedesktop.Notifications"),
        "/org/freedesktop/Notifications",
        Some("org.freedesktop.Notifications"),
        "Notify", // untranslated
        &(
            app.as_str(),
            0u32,
            app.as_str(),
            title.as_str(),
            text,
            Vec::<&str>::new(),
            hints,
            -1i32,
        ),
    )?;
    Ok(())
}

/// Store identifiers and links that are not files on disk.
fn is_store_destination(text: &str) -> bool {
    text.starts_with("appstream:")
        || text.starts_with("flatpak+https:")
        || text.starts_with("flatpak+http:")
        || text.starts_with("search:")
        || text.starts_with("nix:")
        || text.starts_with("system:")
        || text.starts_with("file:")
        || (!text.contains('/') && !text.starts_with("file://") && !Path::new(text).exists())
}

/// Path to a Rune app window binary, unless QML was explicitly requested (`NAKAR_QML=1`).
fn rune_window(name: &str) -> Option<PathBuf> {
    if env::var("NAKAR_QML").is_ok_and(|v| v == "1") {
        return None;
    }
    let bin = format!("nakar-{name}-window");
    if let Some(dir) = env::var_os("NAKAR_RUNE").filter(|v| !v.is_empty()) {
        let p = PathBuf::from(dir).join(&bin);
        if p.is_file() {
            return Some(p);
        }
    }
    if let Ok(exe) = env::current_exe()
        && let Some(dir) = exe.parent()
    {
        let p = dir.join(&bin);
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

fn open(args: &[String]) -> Result<()> {
    let mut list = None;
    let (name, file) = match args {
        [name] => (name, None),
        [name, with, paths @ ..] if with == "--with" && !paths.is_empty() => {
            list = Some(paths);
            (name, None)
        }
        [name, file] if name == "settings" => (name, Some(PathBuf::from(file))),
        // One of its pages; anything else is a file
        [name, page]
            if name == "themes"
                && ["discover", "theme", "wallpaper", "lock", "social"]
                    .contains(&page.as_str()) =>
        {
            (name, Some(PathBuf::from(page)))
        }
        [name, file] if name == "store" && is_store_destination(file) => {
            (name, Some(PathBuf::from(file)))
        }
        [name, file]
            if name == "music" && (file.starts_with("http://") || file.starts_with("https://")) =>
        {
            (name, Some(PathBuf::from(file)))
        }
        [name, file] => (name, Some(path(file)?)),
        [name, paths @ ..] if paths.len() > 1 => {
            list = Some(paths);
            (name, None)
        }
        _ => bail!("Usage: nakar app NAME [FILE… | --with FILE…]"),
    };
    ensure!(
        name.bytes().all(|b| b.is_ascii_lowercase()),
        "{}",
        nakar_language::tr!("There is no {name} app", name = name)
    );
    let file = file
        .as_deref()
        .map(|r| {
            r.to_str()
                .context(nakar_language::t("Couldn't read the name"))
        })
        .transpose()?
        .unwrap_or_default();

    if let Some(window) = rune_window(name) {
        let mut with = PathBuf::new();
        if let Some(paths) = list {
            let resolved = paths
                .iter()
                .map(|r| {
                    if name == "music" && (r.starts_with("http://") || r.starts_with("https://")) {
                        Ok(PathBuf::from(r))
                    } else {
                        path(r)
                    }
                })
                .collect::<Result<Vec<_>>>()?;
            with = PathBuf::from(
                env::var_os("XDG_RUNTIME_DIR").context(nakar_language::t("No active session"))?,
            )
            .join(format!("nakar-{name}-{}.json", std::process::id()));
            fs::write(&with, serde_json::to_vec(&resolved)?)?;
        }
        themes::make_folders();
        let bin = env::var_os("NAKAR_BIN").map_or_else(env::current_exe, |b| Ok(b.into()))?;
        let mut order = Command::new(&window);
        if env::var_os("NAKAR_DATA").is_none()
            && let Ok(d) = data()
        {
            order.env("NAKAR_DATA", d);
        }
        return Err(order
            .env("NAKAR_BIN", bin)
            .env("NAKAR_FILE", file)
            .env("NAKAR_WITH", with)
            .exec())
        .context(nakar_language::t("Couldn't open the app"));
    }

    let data = data()?;
    let folder = data.join("apps").join(name);
    ensure!(
        folder.join("shell.qml").is_file(),
        "{}",
        nakar_language::tr!("There is no {name} app", name = name)
    );
    let mut order = Command::new("quickshell");

    // There is only one player: if it is already open, send it the file.
    if folder.join("single").exists() {
        let mutex =
            env::var_os("XDG_RUNTIME_DIR").context(nakar_language::t("No active session"))?;
        let mut mutex = File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(PathBuf::from(mutex).join(format!("nakar-{name}.lock")))?;
        // A lock of this process and nobody else: the programs an app leaves running (the music service, whatever the store
        // opened) inherit its files, and with `flock` they would keep it locked after its window is closed.
        if fcntl_lock(&mutex, FlockOperation::NonBlockingLockExclusive).is_err() {
            let mut shipment = file.to_string();
            if let Some(paths) = list {
                let resolved = paths
                    .iter()
                    .map(|r| {
                        if r.starts_with("http://") || r.starts_with("https://") {
                            Ok(PathBuf::from(r))
                        } else {
                            path(r)
                        }
                    })
                    .collect::<Result<Vec<_>>>()?;
                let tmp = PathBuf::from(
                    env::var_os("XDG_RUNTIME_DIR")
                        .context(nakar_language::t("No active session"))?,
                )
                .join(format!("nakar-{name}-{}.json", std::process::id()));
                fs::write(&tmp, serde_json::to_vec(&resolved)?)?;
                shipment = format!("with:{}", tmp.display());
            }
            let done = order
                .args(["ipc", "-p"])
                .arg(&folder)
                .args(["call", name, "open", &shipment])
                .stdout(std::process::Stdio::null())
                .status()?;
            ensure!(
                done.success(),
                nakar_language::t("The open app is not responding")
            );
            let mut pid = String::new();
            mutex.read_to_string(&mut pid)?;
            return window::activate(pid.trim().parse()?);
        }
        // The lock lives as long as the app, which keeps this process ID.
        mutex.set_len(0)?;
        write!(mutex, "{}", std::process::id())?;
        fcntl_setfd(&mutex, FdFlags::empty())?;
        std::mem::forget(mutex);
    }

    let mut modules = data.join("components").into_os_string();
    if let Some(others) = env::var_os("QML2_IMPORT_PATH").filter(|v| !v.is_empty()) {
        modules.push(":");
        modules.push(others);
    }
    for spare in [
        "__QUICKSHELL_CRASH_INFO_FD",
        "__QUICKSHELL_CRASH_DUMP_PID",
        "__QUICKSHELL_CRASH_DUMP_FD",
        "__QUICKSHELL_CRASH_LOG_FD",
        "__QUICKSHELL_CRASH_SIGNAL",
    ] {
        order.env_remove(spare);
    }
    // Too many paths do not fit in an env var: they go in a file the app reads and deletes.
    let mut with = PathBuf::new();
    if let Some(paths) = list {
        let paths = paths.iter().map(|r| path(r)).collect::<Result<Vec<_>>>()?;
        with = PathBuf::from(
            env::var_os("XDG_RUNTIME_DIR").context(nakar_language::t("No active session"))?,
        )
        .join(format!("nakar-{name}-{}.json", std::process::id()));
        fs::write(&with, serde_json::to_vec(&paths)?)?;
    }
    nakar_language::turnon(&mut order);
    lean::lean(&mut order);
    themes::make_folders();
    let bin = env::var_os("NAKAR_BIN").map_or_else(env::current_exe, |b| Ok(b.into()))?;
    Err(order
        .arg("-p")
        .arg(&folder)
        .env("QML2_IMPORT_PATH", modules)
        .env("NAKAR_BIN", bin)
        .env("NAKAR_FILE", file)
        .env("NAKAR_WITH", with)
        // Qt caps at 256 MB: with 1 GB, photos around 16000 × 16000 fit
        .env("QT_IMAGEIO_MAXALLOC", "1024")
        .exec())
    .context(nakar_language::t("Couldn't open the app"))
}

fn output(done: Result<()>) -> i32 {
    match done {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("{error:#}");
            1
        }
    }
}

pub fn background(args: &[String]) -> i32 {
    output(set_background(args))
}
pub fn show_file(args: &[String]) -> i32 {
    output(show(args))
}
pub fn terminal_in(args: &[String]) -> i32 {
    output(terminal(args))
}
pub fn hello() -> i32 {
    output(hello::order())
}
pub fn desktop(args: &[String]) -> i32 {
    output(desktop::desktop(args))
}
pub fn app(args: &[String]) -> i32 {
    output(open(args))
}

#[test]
fn addresses() {
    let r = Path::new("/a b/ñ#1 100%?.png");
    assert_eq!(
        encode_file_url(r),
        "file:///a%20b/%C3%B1%231%20100%25%3F.png"
    );
    assert_eq!(path(&encode_file_url(r)).unwrap(), r);
    assert_eq!(decode_percent("100%").unwrap(), "100%");
}

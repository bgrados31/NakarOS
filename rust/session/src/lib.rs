//! Things that must be ready before the NakarOS session starts (`nakar session prepare`, see nix/nakaros.nix).
//! KWin and KDE services claim keys that are ours here (Alt+Tab, volume, brightness, music). They are released once
//! and only if still at factory defaults: whatever the user set in Settings is left untouched.
use anyhow::{Context, Result, bail};
use std::{
    env, fs,
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
};

/// Bump when adding keys to the list: any missing ones are re-checked.
const VERSION: u32 = 2;

/// Section in `kglobalshortcutsrc`, action, factory keys, and the ones set for it ("none": none).
// untranslated: from here (the names under which KDE stores its shortcuts)
const FOREIGN: &[(&str, &str, &str, &str)] = &[
    // Like Windows: Win+↑ maximizes and Win+↓ minimizes. Quarters by dragging to a corner
    ("kwin", "Window Quick Tile Top", "Meta+Up", "none"),
    ("kwin", "Window Quick Tile Bottom", "Meta+Down", "none"),
    (
        "kwin",
        "Window Maximize",
        "Meta+PgUp",
        r"Meta+Up\tMeta+PgUp",
    ),
    (
        "kwin",
        "Window Minimize",
        "Meta+PgDown",
        r"Meta+Down\tMeta+PgDown",
    ),
    ("kwin", "Walk Through Windows", r"Alt+Tab\tMeta+Tab", "none"),
    (
        "kwin",
        "Walk Through Windows (Reverse)",
        r"Alt+Shift+Tab\tMeta+Shift+Tab",
        "none",
    ),
    ("ksmserver", "Log Out", "Ctrl+Alt+Del", "none"),
    ("kmix", "increase_volume", "Volume Up", "none"),
    ("kmix", "decrease_volume", "Volume Down", "none"),
    ("kmix", "mute", "Volume Mute", "none"),
    (
        "kmix",
        "mic_mute",
        r"Microphone Mute\tMeta+Volume Mute",
        "none",
    ),
    ("mediacontrol", "playpausemedia", "Media Play", "none"),
    ("mediacontrol", "pausemedia", "Media Pause", "none"),
    ("mediacontrol", "nextmedia", "Media Next", "none"),
    ("mediacontrol", "previousmedia", "Media Previous", "none"),
    (
        "org_kde_powerdevil",
        "Increase Screen Brightness",
        "Monitor Brightness Up",
        "none",
    ),
    (
        "org_kde_powerdevil",
        "Decrease Screen Brightness",
        "Monitor Brightness Down",
        "none",
    ),
    (
        "services][org.kde.plasma.emojier.desktop",
        "_launch",
        "",
        "none",
    ),
    ("services][org.kde.krunner.desktop", "_launch", "", "none"),
];
// untranslated: to here

pub fn main(args: &[String]) -> i32 {
    match args {
        [order] if order == "prepare" => match prepare() {
            Ok(()) => 0,
            Err(e) => {
                eprintln!("nakar session: {e:#}");
                1
            }
        },
        [order] if order == "graphics" => {
            for (name, value) in graphics() {
                println!("{name}={value}");
            }
            0
        }
        _ => {
            eprintln!("Usage: nakar session prepare | graphics");
            2
        }
    }
}

fn folder(variable: &str, yes_or_no: &str) -> Result<PathBuf> {
    if let Some(d) = env::var_os(variable).map(PathBuf::from)
        && d.is_absolute()
    {
        return Ok(d);
    }
    Ok(PathBuf::from(env::var_os("HOME").context("Falta HOME")?).join(yes_or_no)) // untranslated
}

/// What this session needs in its environment so the powerful card does everything, if that is what was chosen.
/// If the last attempt never reached the desktop, it goes back to the other way on its own: nobody stays outside.
fn graphics() -> Vec<(&'static str, String)> {
    let Ok(config) = folder("XDG_CONFIG_HOME", ".config") else {
        return Vec::new();
    };
    let Ok(state) = folder("XDG_STATE_HOME", ".local/state") else {
        return Vec::new();
    };
    let trying = state.join(nakar_machine::graphics::TRYING);
    if !nakar_machine::graphics::power(Path::new("/"), Some(&config)) {
        return Vec::new();
    }
    if trying.exists() {
        eprintln!("nakar session: the desktop did not start with the powerful card");
        let _ = fs::remove_file(&trying);
        if let Err(e) = save(&config.join("nakar/graphics"), "save\n") {
            eprintln!("nakar session: {e:#}");
        }
        return Vec::new();
    }
    let all = nakar_machine::graphics::session(&nakar_machine::detect(Path::new("/")));
    // Without a place to note it down there would be no way back
    if !all.is_empty() && save(&trying, "").is_err() {
        return Vec::new();
    }
    all
}

fn prepare() -> Result<()> {
    if let Some(data) = env::var_os("NAKAR_GTK").map(PathBuf::from) {
        for v in [3, 4] {
            dress(&data, v).unwrap_or_else(|e| eprintln!("nakar session: {e:#}"));
        }
    }
    nakar_settings::prepare().unwrap_or_else(|e| eprintln!("nakar session: {e:#}"));
    let mark = folder("XDG_STATE_HOME", ".local/state")?.join("nakar/session");
    if fs::read_to_string(&mark).is_ok_and(|v| v.trim().parse() == Ok(VERSION)) {
        return Ok(());
    }
    let shortcuts = folder("XDG_CONFIG_HOME", ".config")?.join("kglobalshortcutsrc");
    // Only "does not exist" is an empty file: any other error would exit losing what it has
    let before = match fs::read_to_string(&shortcuts) {
        Ok(t) => t,
        Err(e) if e.kind() == ErrorKind::NotFound => String::new(),
        Err(e) => bail!("Could not read {}: {e}", shortcuts.display()),
    };
    let after = drop(&before);
    if after != before {
        save(&shortcuts, &after)?;
    }
    save(&mark, &VERSION.to_string())
}

fn save(path: &Path, text: &str) -> Result<()> {
    // If the file is a symlink (config in another folder), write to its target
    let path = fs::canonicalize(path).unwrap_or_else(|_| path.to_owned());
    let folder = path.parent().context("Path without a folder")?; // untranslated
    fs::create_dir_all(folder)?;
    let other = path.with_extension(format!("nakar-{}", std::process::id()));
    let r = fs::File::create(&other)
        .and_then(|mut f| {
            f.write_all(text.as_bytes())?;
            f.sync_all()
        })
        .and_then(|()| fs::rename(&other, &path));
    if r.is_err() {
        let _ = fs::remove_file(&other);
    }
    // untranslated
    r.with_context(|| format!("Could not save {}", path.display()))
}

/// GTK programs read their appearance from a user file: adds a line loading ours, without touching the rest.
fn dress(data: &Path, version: u8) -> Result<()> {
    let sheet = data.join(format!("gtk-{version}.css"));
    let path = folder("XDG_CONFIG_HOME", ".config")?.join(format!("gtk-{version}.0/gtk.css"));
    let before = match fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) if e.kind() == ErrorKind::NotFound => String::new(),
        // untranslated
        Err(e) => bail!("Could not read {}: {e}", path.display()),
    };
    let after = import(
        &before,
        &format!("@import url(\"file://{}\");", sheet.display()),
    );
    if after != before {
        save(&path, &after)?;
    }
    Ok(())
}

/// The `@import` line goes first, after the others: in CSS, an import not at the top does not count.
fn import(text: &str, line: &str) -> String {
    let mut lines: Vec<&str> = text
        .lines()
        .filter(|l| !(l.starts_with("@import") && l.contains("/nakar/gtk/")))
        .collect();
    let i = lines
        .iter()
        .rposition(|l| l.trim_start().starts_with("@import"))
        .map_or(0, |i| i + 1);
    lines.insert(i, line);
    lines.join("\n") + "\n"
}

/// The same file with foreign keys released. Everything else stays the same, line by line.
fn drop(text: &str) -> String {
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    for &(section, action, factory, fresh) in FOREIGN {
        let program = section.starts_with("services][");
        let title = format!("[{section}]");
        let alone = if program {
            format!("{action}={fresh}")
        } else {
            format!("{action}={fresh},{factory},{action}")
        };
        let Some(i) = lines.iter().position(|l| l.trim() == title) else {
            if lines.last().is_some_and(|l| !l.is_empty()) {
                lines.push(String::new());
            }
            lines.extend([title, alone]);
            continue;
        };
        let end = lines[i + 1..]
            .iter()
            .position(|l| l.starts_with('['))
            .map_or(lines.len(), |n| i + 1 + n);
        let key = format!("{action}=");
        match lines[i + 1..end].iter().position(|l| l.starts_with(&key)) {
            None => lines.insert(i + 1, alone),
            // "active,default,name": if different, the user chose them
            Some(n) if !program => {
                let line = &mut lines[i + 1 + n];
                let rest = line[key.len()..].to_owned();
                if let Some((active, others)) = rest.split_once(',')
                    && others
                        .split_once(',')
                        .is_some_and(|(serial, _)| serial == active)
                {
                    *line = format!("{key}{fresh},{others}");
                }
            }
            Some(_) => {}
        }
    }
    lines.join("\n") + "\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_time() {
        let t = drop("");
        assert!(t.starts_with(
            "[kwin]\nWalk Through Windows (Reverse)=none,Alt+Shift+Tab\\tMeta+Shift+Tab,"
        ));
        assert!(
            t.contains("\nWalk Through Windows=none,Alt+Tab\\tMeta+Tab,Walk Through Windows\n")
        );
        assert!(t.contains("\n\n[services][org.kde.krunner.desktop]\n_launch=none\n"));
        assert_eq!(drop(&t), t);
    }

    #[test]
    fn respects_what_was_chosen() {
        let t = "[kmix]\n_k_friendly_name=Volumen\ndecrease_volume=Volume Down,Volume Down,Bajar\nmute=Meta+M,Volume Mute,Silenciar\n\n[kwin]\nWalk Through Windows=Alt+Tab\\tMeta+Tab,Alt+Tab\\tMeta+Tab,Recorrer, las ventanas\nOverview=Meta+W,Meta+W,Vista\n\n[services][org.kde.krunner.desktop]\n_launch=Alt+Space\n";
        let s = drop(t);
        assert!(s.contains("decrease_volume=none,Volume Down,Bajar\n"));
        assert!(s.contains("mute=Meta+M,Volume Mute,Silenciar\n"));
        assert!(s.contains(
            "Walk Through Windows=none,Alt+Tab\\tMeta+Tab,Recorrer, las ventanas\nOverview=Meta+W,Meta+W,Vista\n"
        ));
        assert!(s.contains("_launch=Alt+Space\n"));
        assert_eq!(s.matches("[kwin]").count(), 1);
    }

    #[test]
    fn saves_whole_and_follows_links() {
        let d = tempfile::tempdir().unwrap();
        let real = d.path().join("real");
        let link = d.path().join("other/kglobalshortcutsrc");
        fs::create_dir(d.path().join("other")).unwrap();
        fs::write(&real, "a").unwrap();
        std::os::unix::fs::symlink(&real, &link).unwrap();
        save(&link, "b").unwrap();
        assert_eq!(fs::read_to_string(&real).unwrap(), "b");
        assert!(link.is_symlink());
        save(&d.path().join("fresh/x"), "c").unwrap();
        assert_eq!(fs::read_dir(d.path().join("fresh")).unwrap().count(), 1);
    }

    #[test]
    fn the_gtk_sheet_goes_after_the_imports_and_only_once() {
        let l = "@import url(\"file:///run/current-system/sw/share/nakar/gtk/gtk-3.css\");";
        assert_eq!(import("", l), format!("{l}\n"));
        let mine = "@import 'colors.css';\nentry { color: red; }\n";
        let one = import(mine, l);
        assert_eq!(
            one,
            format!("@import 'colors.css';\n{l}\nentry {{ color: red; }}\n")
        );
        assert_eq!(import(&one, l), one);
    }
}

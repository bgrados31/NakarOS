//! `nakar desktop terminal-look`: the terminal with the colours of the theme (`terminal` in its `theme.json`, on stdin), or with ours again if it says
//! nothing. A scheme with our name in the person's folder replaces the one of the system. A profile does not (Konsole keeps the one of the system), so
//! the one of the theme has its own name and is the default one, unless the person chose another. What the person made stays.
use crate::themes::{config_dir, update_ini_group};
use anyhow::{Context, Result, ensure};
use nakar_language::t;
use serde_json::Value as V;
use std::{
    env,
    fmt::Write as _,
    fs,
    io::Read,
    path::{Path, PathBuf},
};

const MARK: &str = "# From the theme: NakarOS writes it again whenever the theme changes"; // untranslated
const SCHEME: &str = "NakarOS.colorscheme";
const PROFILE: &str = "NakarOS.profile";
const OURS: &str = "NakarOSTheme.profile";
const CURSOR: &str = "[Cursor Options]\n"; // untranslated
const GROUP: &str = "[Desktop Entry]"; // untranslated

fn color(v: &V) -> Option<[u8; 3]> {
    let hex = v
        .as_str()?
        .strip_prefix('#')
        .filter(|h| h.len() == 6 && h.is_ascii())?;
    let part = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).ok();
    Some([part(0)?, part(2)?, part(4)?])
}

fn scheme(look: &V) -> Result<String> {
    let wrong = || t("The look of the terminal is not valid");
    let (back, text) = (
        color(&look["background"]).with_context(wrong)?,
        color(&look["text"]).with_context(wrong)?,
    );
    let sixteen: Vec<_> = look["colors"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(color)
        .collect();
    ensure!(sixteen.len() == 16, wrong());
    let mut out = format!("{MARK}\n");
    let mut put = |name: &str, [r, g, b]: [u8; 3]| {
        let _ = write!(out, "[{name}]\nColor={r},{g},{b}\n\n");
    };
    for (name, c) in [("Background", back), ("Foreground", text)] {
        for end in ["", "Intense", "Faint"] {
            put(&format!("{name}{end}"), c);
        }
    }
    for (i, c) in sixteen.iter().enumerate() {
        put(
            &format!("Color{}{}", i % 8, if i < 8 { "" } else { "Intense" }),
            *c,
        );
    }
    out.push_str("[General]\nDescription=NakarOS\nOpacity=1\nBlur=false\n");
    if let Some(image) = look["image"].as_str().filter(|i| !i.is_empty()) {
        ensure!(
            Path::new(image).is_absolute() && Path::new(image).is_file() && !image.contains('\n'),
            wrong()
        );
        let strength = look["strength"].as_f64().unwrap_or(0.3).clamp(0.0, 1.0);
        let _ = write!(
            out,
            "Wallpaper={image}\nWallpaperOpacity={strength}\nWallpaperFlipType=NoFlip\nFillStyle=Crop\nAnchor=0.5,0.5\n" // untranslated
        );
    }
    Ok(out)
}

/// The profile of the system with what the theme changes: the colour of the cursor.
fn profile(system: &str, look: &V) -> String {
    let base = if system.trim().is_empty() {
        "[Appearance]\nColorScheme=NakarOS\n\n[General]\nName=NakarOS\nParent=FALLBACK/\nTerminalMargin=14\n\n[Cursor Options]\nCursorShape=1\n" // untranslated
    } else {
        system
    };
    let Some([r, g, b]) = color(&look["cursor"]) else {
        return format!("{MARK}\n{base}");
    };
    let own = format!("{CURSOR}UseCustomCursorColor=true\nCustomCursorColor={r},{g},{b}\n"); // untranslated
    let whole = if base.contains(CURSOR) {
        base.replacen(CURSOR, &own, 1)
    } else {
        format!("{base}\n{own}")
    };
    format!(
        "{MARK}\n{}",
        whole.replacen("Name=NakarOS\n", "Name=NakarOS (theme)\n", 1)
    ) // untranslated
}

/// The profile Konsole opens with: ours only if the person did not choose one.
fn choose(rc: &Path, ours: bool) -> Result<()> {
    if rc.is_symlink() {
        return Ok(());
    }
    let text = fs::read_to_string(rc).unwrap_or_default();
    let line = format!("DefaultProfile={OURS}");
    if !ours {
        if text.lines().any(|l| l == line) {
            let rest: Vec<_> = text.lines().filter(|l| *l != line).collect();
            fs::write(rc, rest.join("\n") + "\n")?;
        }
    } else if !text.lines().any(|l| l.starts_with("DefaultProfile")) {
        update_ini_group(rc, GROUP, &[("DefaultProfile".into(), OURS.into())].into())?;
    }
    Ok(())
}

fn set(file: &Path, text: Option<String>) -> Result<()> {
    let there = fs::read_to_string(file).ok();
    if there.as_ref().is_some_and(|x| !x.starts_with(MARK)) || there == text {
        return Ok(());
    }
    let Some(text) = text else {
        return Ok(fs::remove_file(file)?);
    };
    fs::create_dir_all(file.parent().context("")?)?;
    let fresh = file.with_extension("new");
    fs::write(&fresh, text)?;
    Ok(fs::rename(fresh, file)?)
}

pub fn order() -> Result<()> {
    let mut text = String::new();
    std::io::stdin().take(1 << 16).read_to_string(&mut text)?;
    let look: V = serde_json::from_str(&text).unwrap_or_default();
    let home = env::home_dir().context(t("Home folder not found"))?;
    let own = env::var_os("XDG_DATA_HOME")
        .filter(|v| !v.is_empty())
        .map_or_else(|| home.join(".local/share"), PathBuf::from)
        .join("konsole");
    let (mut colours, mut shape) = (None, None);
    if look.is_object() {
        let data =
            env::var_os("XDG_DATA_DIRS").unwrap_or_else(|| "/run/current-system/sw/share".into());
        let system = env::split_paths(&data)
            .find_map(|d| fs::read_to_string(d.join("konsole").join(PROFILE)).ok())
            .unwrap_or_default();
        colours = Some(scheme(&look)?);
        shape = Some(profile(&system, &look));
    }
    set(&own.join(SCHEME), colours)?;
    // Someone with their own «NakarOS» profile opens with that one
    let ours = shape.is_some() && !own.join(PROFILE).exists();
    set(&own.join(OURS), shape)?;
    choose(&config_dir().join("konsolerc"), ours)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn look() -> V {
        json!({"background": "#0b0f14", "text": "#ece8e1", "cursor": "#ff4655", "colors": (0..16).map(|i| format!("#0000{i:02x}")).collect::<Vec<_>>()})
    }

    #[test]
    fn writes_the_colours_and_refuses_half_a_look() {
        let text = scheme(&look()).unwrap();
        assert!(
            text.contains("[Background]\nColor=11,15,20\n")
                && text.contains("[Color7]\nColor=0,0,7\n")
                && text.contains("[Color7Intense]\nColor=0,0,15\n")
        );
        assert!(!text.contains("Wallpaper"));
        for (key, bad) in [
            ("colors", json!(["#000000"])),
            ("text", json!("red")),
            ("image", json!("omen.png")),
        ] {
            let mut half = look();
            half[key] = bad;
            assert!(scheme(&half).is_err(), "{key}");
        }
    }

    #[test]
    fn keeps_the_profile_of_the_system() {
        let text = profile(
            "[General]\nTerminalMargin=14\n\n[Cursor Options]\nCursorShape=1\n",
            &look(),
        );
        assert!(
            text.contains("TerminalMargin=14")
                && text.contains("CustomCursorColor=255,70,85\nCursorShape=1")
        );
        assert!(profile("", &json!({})).contains("ColorScheme=NakarOS"));
    }

    #[test]
    fn leaves_alone_what_the_person_made() {
        let here = tempfile::tempdir().unwrap();
        let file = here.path().join("a/b");
        set(&file, Some(format!("{MARK}\n1"))).unwrap();
        set(&file, Some(format!("{MARK}\n2"))).unwrap();
        assert!(fs::read_to_string(&file).unwrap().ends_with('2'));
        set(&file, None).unwrap();
        assert!(!file.exists());
        fs::write(&file, "mine").unwrap();
        set(&file, Some(format!("{MARK}\n3"))).unwrap();
        set(&file, None).unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), "mine");
    }

    #[test]
    fn chooses_the_profile_only_if_nobody_did() {
        let here = tempfile::tempdir().unwrap();
        let rc = here.path().join("konsolerc");
        let read = || fs::read_to_string(&rc).unwrap_or_default();
        choose(&rc, false).unwrap();
        assert!(!rc.exists());
        choose(&rc, true).unwrap();
        assert!(read().contains("[Desktop Entry]\nDefaultProfile=NakarOSTheme.profile\n"));
        choose(&rc, false).unwrap();
        assert!(!read().contains("DefaultProfile"));
        let mine = "[Desktop Entry]\nDefaultProfile=Mine.profile\n";
        fs::write(&rc, mine).unwrap();
        choose(&rc, true).unwrap();
        choose(&rc, false).unwrap();
        assert_eq!(read(), mine);
    }
}

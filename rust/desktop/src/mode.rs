use super::*;
use serde::{Deserialize, Serialize};
use std::os::unix::fs::PermissionsExt;
use std::process::Stdio;

#[derive(Serialize, Deserialize)]
#[serde(default)]
struct Mode {
    mode: String,
    night: String,
    day: String,
}
impl Default for Mode {
    fn default() -> Self {
        Self {
            mode: "light".into(),
            night: "19:00".into(),
            day: "06:30".into(),
        }
    }
}
fn hour(t: &str) -> bool {
    let b = t.as_bytes();
    b.len() == 5
        && b[2] == b':'
        && b.iter()
            .enumerate()
            .all(|(i, x)| i == 2 || x.is_ascii_digit())
        && &t[..2] < "24"
        && &t[3..] < "60"
}
impl Mode {
    fn now(&self, h: &str) -> &str {
        if self.mode != "auto" {
            return &self.mode;
        }
        let (n, d) = (self.night.as_str(), self.day.as_str());
        let dark = if n > d {
            h >= n || h < d
        } else {
            h >= n && h < d
        };
        if dark { "dark" } else { "light" }
    }
    fn valid(&self) -> bool {
        matches!(self.mode.as_str(), "light" | "dark" | "auto")
            && hour(&self.night)
            && hour(&self.day)
    }
}
fn write(p: &Path, data: &[u8]) -> Result<()> {
    let mut t = tempfile::NamedTempFile::new_in(p.parent().unwrap())?;
    t.write_all(data)?;
    t.persist(p)?;
    Ok(())
}
/// Whether they asked for 12 hours or 24, if they asked for anything (Settings writes it where KDE keeps it)
fn twelve() -> Option<bool> {
    let dir = std::env::var_os("XDG_CONFIG_HOME").map_or_else(
        || PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config"),
        PathBuf::from,
    );
    let text = fs::read_to_string(dir.join("plasma-localerc")).ok()?;
    text.lines()
        .skip_while(|l| l.trim() != "[Formats]")
        .skip(1)
        .take_while(|l| !l.starts_with('['))
        .find_map(|l| l.strip_prefix("use24h="))
        .map(|v| v.trim() == "false")
}
/// The login screen runs before the session and cannot read anyone's folder: this records whether light or dark, and how they read the time.
/// The folder is created by the system (nix/nakaros.nix); if missing or unwritable, nothing happens.
fn notify_input(m: &Mode) {
    let dir = std::env::var_os("NAKAR_INPUT")
        .map_or_else(|| PathBuf::from("/var/lib/nakar/login"), PathBuf::from);
    let Ok(mut said) = serde_json::to_value(m) else {
        return;
    };
    if let Some(t) = twelve() {
        said["twelve"] = t.into();
    }
    if let Some(f) = super::face::choice() {
        said["face"] = f.into();
    }
    if state()
        .ok()
        .and_then(|d| fs::read_to_string(d.join("finger")).ok())
        .is_some_and(|s| s.trim() == "1")
    {
        said["finger"] = true.into();
    }
    let (Some(who), Ok(b)) = (
        glib::user_name().into_string().ok(),
        serde_json::to_vec(&said),
    ) else {
        return;
    };
    let p = dir.join(who);
    if dir.is_dir() && fs::read(&p).ok().as_ref() != Some(&b) && write(&p, &b).is_ok() {
        let _ = fs::set_permissions(&p, fs::Permissions::from_mode(0o644));
    }
}
/// Something else the login screen reads has changed.
pub(super) fn notify() {
    let mode = state()
        .ok()
        .and_then(|d| fs::read(d.join("mode")).ok())
        .and_then(|b| serde_json::from_slice::<Mode>(&b).ok())
        .filter(Mode::valid);
    notify_input(&mode.unwrap_or_default());
}
fn execute(a: &[String]) -> Result<()> {
    let dir = state()?;
    let config = dir.join("mode");
    let current = dir.join("mode-now");
    let read = || {
        fs::read(&config)
            .ok()
            .and_then(|b| serde_json::from_slice::<Mode>(&b).ok())
            .filter(Mode::valid)
            .unwrap_or_default()
    };
    let h = glib::DateTime::now_local()?.format("%H:%M")?;
    let op = a.first().map_or("show", String::as_str);
    if op == "show" && a.len() <= 1 {
        let m = read();
        let mut v = serde_json::to_value(&m)?;
        v["now"] = m.now(&h).into();
        println!("{v}");
        return Ok(());
    }
    fs::create_dir_all(&dir)?;
    let lock = File::open(&dir)?;
    lock.lock()?;
    let mut m = read();
    match (op, a.len()) {
        ("light" | "dark" | "auto", 1) => m.mode = op.into(),
        ("auto", 3) => {
            m.mode = op.into();
            m.night = a[1].clone();
            m.day = a[2].clone();
            ensure!(
                m.valid(),
                nakar_language::t("Use two times in HH:MM format")
            )
        }
        ("toggle", 1) => {
            m.mode = if m.now(&h) == "light" {
                "dark"
            } else {
                "light"
            }
            .into()
        }
        ("apply", 1) => (),
        _ => bail!("Usage: nakar mode light|dark|auto [HH:MM HH:MM]|toggle|apply|show"),
    }
    let b = serde_json::to_vec(&m)?;
    if op != "apply" && fs::read(&config).ok().as_ref() != Some(&b) {
        write(&config, &b)?
    }
    notify_input(&m);
    let now = m.now(&h);
    let previous = fs::read_to_string(&current).ok();
    if previous.as_deref().map(str::trim) == Some(now) {
        return Ok(());
    }
    write(&current, now.as_bytes())?;
    if previous.is_none() && now == "light" {
        return Ok(());
    }
    let dark = now == "dark";
    for (cmd, args) in [
        ("plasma-apply-colorscheme", vec![scheme(dark)]),
        (
            // GTK and Firefox. Uses dconf, which does not need GNOME schemas installed like gsettings
            "dconf",
            vec![
                "write",
                "/org/gnome/desktop/interface/color-scheme",
                if dark {
                    "'prefer-dark'"
                } else {
                    "'prefer-light'"
                },
            ],
        ),
    ] {
        let _ = Command::new(cmd)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
    Ok(())
}
// Colors for KDE and GTK programs: the theme's or, if not installed, Breeze's
fn scheme(dark: bool) -> &'static str {
    let (ours, breeze) = if dark {
        ("NakarDark", "BreezeDark")
    } else {
        ("NakarLight", "BreezeLight")
    };
    let folders = std::env::var("XDG_DATA_DIRS").unwrap_or_default();
    let this = folders.split(':').any(|c| {
        Path::new(c)
            .join(format!("color-schemes/{ours}.colors"))
            .is_file()
    });
    if this { ours } else { breeze }
}
pub fn mode(args: &[String]) -> i32 {
    output(execute(args))
}
#[test]
fn strips() {
    let mut m = Mode {
        mode: "auto".into(),
        ..Default::default()
    };
    assert_eq!(m.now("06:29"), "dark");
    assert_eq!(m.now("06:30"), "light");
    assert_eq!(m.now("19:00"), "dark");
    std::mem::swap(&mut m.day, &mut m.night);
    assert_eq!(m.now("12:00"), "dark");
    assert!(!hour("24:30"));
}

#[test]
fn an_incomplete_file_keeps_what_was_chosen() {
    let m: Mode = serde_json::from_str(r#"{"mode":"dark"}"#).unwrap();
    assert_eq!((m.mode.as_str(), m.night.as_str()), ("dark", "19:00"));
}

//! Starting a program by its name or its command, and how much of the processor each one gets.
use crate::desktop::AppIndex;
use nakar_language::t;
use serde_json::{Value as V, json};
use std::{
    env, fs,
    os::unix::fs::PermissionsExt,
    path::Path,
    process::{Command, Stdio},
    time::{SystemTime, UNIX_EPOCH},
};

fn is_program(name: &str) -> bool {
    let runs = |p: &Path| {
        fs::metadata(p).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
    };
    if name.contains('/') {
        return runs(Path::new(name));
    }
    env::var_os("PATH").is_some_and(|p| env::split_paths(&p).any(|d| runs(&d.join(name))))
}

/// What was written, as something to run: the name of a program from the menu, an address, a folder or a command. And who it is, for its group.
fn understand(line: &str, index: &AppIndex) -> Result<(String, String), String> {
    let line = line.trim();
    let home = env::var("HOME").unwrap_or_default();
    if let Some((id, exec)) = index.by_name(line) {
        return Ok((exec, id));
    }
    let whole = if line == "~" || line.starts_with("~/") {
        format!("{home}{}", &line[1..])
    } else {
        line.to_owned()
    };
    if whole.starts_with("https://") || whole.starts_with("http://") || Path::new(&whole).is_dir() {
        return Ok((
            format!("xdg-open '{}'", whole.replace('\'', r"'\''")),
            "xdg-open".into(),
        ));
    }
    // The first word that is not NAME=value
    let first = whole
        .split_whitespace()
        .find(|w| !w.contains('=') || w.starts_with('/'))
        .unwrap_or("")
        .trim_matches(['"', '\'']);
    if first.is_empty() || !is_program(first) {
        return Err(t("There is no program called “%1”").replace("%1", first));
    }
    let who = first.rsplit('/').next().unwrap_or(first).to_owned();
    Ok((whole, who))
}

/// It starts in its own unit, as from the menu: it goes on when Activity is closed, and it is seen as one more program.
pub fn run(root: &Path, line: &str, index: &AppIndex) -> V {
    let (command, who) = match understand(line, index) {
        Ok(v) => v,
        Err(e) => return json!({"ok": false, "error": e}),
    };
    if root != Path::new("/") {
        return json!({"ok": fs::write(root.join("ran.txt"), &command).is_ok(), "name": who});
    }
    // A command alone takes the place of the shell that starts it, and is seen with its own name
    let simple = !command.contains(['|', '&', ';', '<', '>', '(', ')', '$', '`', '\n']);
    let assigns = command
        .split_whitespace()
        .next()
        .is_some_and(|w| w.contains('=') && !w.starts_with('/'));
    let command = if simple && !assigns {
        format!("exec {command}")
    } else {
        command
    };
    let clean: String = who
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let when = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis());
    let mut c = Command::new("systemd-run");
    c.args([
        "--user",
        "--quiet",
        "--collect",
        &format!("--unit=app-{clean}-{when:x}.service"),
    ]);
    if let Ok(h) = env::var("HOME") {
        c.arg(format!("--working-directory={h}"));
    }
    for v in ["PATH", "WAYLAND_DISPLAY", "DISPLAY", "XAUTHORITY", "LANG"] {
        if env::var_os(v).is_some() {
            c.arg(format!("--setenv={v}"));
        }
    }
    let done = c
        .args(["--", "/bin/sh", "-c", &command])
        .stdin(Stdio::null())
        .output();
    match done {
        Ok(o) if o.status.success() => json!({"ok": true, "name": who}),
        _ => json!({"ok": false, "error": t("Could not start the operation")}),
    }
}

/// `low`, `normal` or `high`, from the weight of its unit.
pub fn level(root: &Path, cgroup: &str) -> &'static str {
    let w = fs::read_to_string(
        root.join("sys/fs/cgroup")
            .join(cgroup.trim_start_matches('/'))
            .join("cpu.weight"),
    )
    .ok()
    .and_then(|v| v.trim().parse::<u32>().ok())
    .unwrap_or(100);
    match w {
        0..60 => "low",
        60..=200 => "normal",
        _ => "high",
    }
}

/// The share each one gets when they do not all fit. With `nice` it could only go down; the units of one's own go down and up.
pub fn set_level(root: &Path, units: &[String], level: &str) -> V {
    let w = match level {
        "low" => 20,
        "normal" => 100,
        "high" => 500,
        _ => return json!({"ok": false, "error": t("Unknown action")}),
    };
    let ok = !units.is_empty()
        && units.iter().all(|cgroup| {
            if root != Path::new("/") {
                let at = root
                    .join("sys/fs/cgroup")
                    .join(cgroup.trim_start_matches('/'))
                    .join("cpu.weight");
                return fs::write(at, w.to_string()).is_ok();
            }
            let unit = cgroup.rsplit('/').next().unwrap_or("");
            Command::new("systemctl")
                .args([
                    "--user",
                    "set-property",
                    "--runtime",
                    "--",
                    unit,
                    &format!("CPUWeight={w}"),
                ])
                .stdin(Stdio::null())
                .output()
                .is_ok_and(|o| o.status.success())
        });
    if ok {
        json!({"ok": true})
    } else {
        json!({"ok": false, "error": t("Could not start the operation")})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_written_is_understood() {
        let td = tempfile::TempDir::new().unwrap();
        fs::write(
            td.path().join("org.kde.konsole.desktop"),
            "[Desktop Entry]\nType=Application\nName=Terminal\nExec=konsole --new %U\n",
        )
        .unwrap();
        let i = AppIndex::from(&[td.path().to_owned()]);
        assert_eq!(
            understand(" terminal ", &i),
            Ok(("konsole --new".into(), "org.kde.konsole".into()))
        );
        assert_eq!(
            understand("A=1 sh -c 'ls | wc'", &i),
            Ok(("A=1 sh -c 'ls | wc'".into(), "sh".into()))
        );
        assert_eq!(
            understand("https://a.b/it's", &i).unwrap().0,
            r"xdg-open 'https://a.b/it'\''s'"
        );
        assert_eq!(understand(&td.path().to_string_lossy(), &i).unwrap().1, "xdg-open");
        assert!(understand("no-such-program-here", &i).is_err());
        assert!(understand("", &i).is_err());
    }

    #[test]
    fn priority_goes_down_and_up() {
        let td = tempfile::TempDir::new().unwrap();
        let c = "/user.slice/app-firefox-1.scope";
        assert_eq!(level(td.path(), c), "normal");
        fs::create_dir_all(td.path().join("sys/fs/cgroup").join(&c[1..])).unwrap();
        for l in ["low", "high", "normal"] {
            assert_eq!(set_level(td.path(), &[c.to_owned()], l)["ok"], true);
            assert_eq!(level(td.path(), c), l);
        }
        assert_eq!(set_level(td.path(), &[], "low")["ok"], false);
        assert_eq!(set_level(td.path(), &[c.to_owned()], "best")["ok"], false);
    }
}

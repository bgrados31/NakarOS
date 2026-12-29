//! What runs by itself, without a window: the services of the system and those of the person, through systemd.
use nakar_language::t;
use serde_json::{Value as V, json};
use std::{collections::HashMap, fs, path::Path, process::Command};

const ASKED: &str = "Id,Description,LoadState,ActiveState,SubState,Type,ControlGroup,CanStart,CanStop,RefuseManualStart,RefuseManualStop";

/// Without these there is no session, or no way back into it.
fn essential(id: &str, own: bool) -> bool {
    let n = id.trim_end_matches(".service");
    let any = |all: &[&str]| all.iter().any(|p| n.starts_with(p));
    any(&["dbus", "nakar"])
        || if own {
            any(&["plasma-", "xdg-desktop-portal", "at-spi"])
        } else {
            any(&[
                "systemd-",
                "user@",
                "user-runtime-dir@",
                "polkit",
                "display-manager",
                "sddm",
                "greetd",
                "getty@",
                "autovt@",
                "rtkit",
                "nix-daemon",
                // Starting these takes the person out of the desktop
                "emergency",
                "rescue",
                "initrd",
                "plymouth",
                "debug-shell",
            ])
        }
}
/// Without these the computer goes on, but it is noticed: they are only started again.
fn delicate(id: &str) -> bool {
    [
        "pipewire",
        "wireplumber",
        "NetworkManager",
        "wpa_supplicant",
        "bluetooth",
        "udisks",
        "upower",
        "fprintd",
        "accounts-daemon",
    ]
    .iter()
    .any(|p| id.starts_with(p))
}

fn read(txt: &str, root: &Path, own: bool) -> Vec<V> {
    let mut out = vec![];
    for block in txt.split("\n\n") {
        let m: HashMap<&str, &str> = block.lines().filter_map(|l| l.split_once('=')).collect();
        let g = |k: &str| m.get(k).copied().unwrap_or("");
        let id = g("Id");
        // Those of the programs that are open are already in their place; a mold without a name is not a service
        if !id.ends_with(".service")
            || id.contains("@.")
            || g("LoadState") != "loaded"
            || own && id.starts_with("app-")
        {
            continue;
        }
        let once = g("Type") == "oneshot";
        let state = match (g("ActiveState"), g("SubState")) {
            ("failed", _) => "failed",
            ("active" | "reloading", "exited") => "done",
            ("active" | "reloading", _) => "running",
            ("activating" | "deactivating", "auto-restart") => "failed",
            ("activating" | "deactivating", _) => "changing",
            _ => "stopped",
        };
        let cgroup = g("ControlGroup").trim_start_matches('/');
        let mem = if cgroup.is_empty() {
            0
        } else {
            fs::read_to_string(
                root.join("sys/fs/cgroup")
                    .join(cgroup)
                    .join("memory.current"),
            )
            .ok()
            .and_then(|v| v.trim().parse::<u64>().ok())
            .unwrap_or(0)
        };
        let (vital, touchy) = (essential(id, own), delicate(id));
        let on = matches!(state, "running" | "done" | "changing");
        let stops = g("CanStop") == "yes" && g("RefuseManualStop") != "yes";
        let starts = g("CanStart") == "yes" && g("RefuseManualStart") != "yes";
        let name = match g("Description") {
            "" => id.trim_end_matches(".service"),
            d => d,
        };
        out.push(json!({
            "id": id, "name": name, "own": own, "state": state, "mem": mem,
            // What prepares something and leaves, and what holds the session: only with "Show system"
            "internal": vital || state == "done" || once && state != "failed",
            "start": !on && starts && !vital,
            "stop": state == "running" && stops && !vital && !touchy,
            "restart": state == "running" && stops && starts && !vital,
            "reason": if vital { t("Essential system service") } else { "" },
        }));
    }
    out
}

pub fn list(root: &Path) -> V {
    let ask = |own: bool| {
        let txt = if root == Path::new("/") {
            let mut c = Command::new("systemctl");
            if own {
                c.arg("--user");
            }
            let r = c
                .args(["show", "*.service", "--all", "--no-pager", "-p", ASKED])
                .env("LC_ALL", "C.UTF-8")
                .output();
            r.ok()
                .filter(|o| o.status.success())
                .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        } else {
            fs::read_to_string(root.join(if own {
                "services-user.txt"
            } else {
                "services.txt"
            }))
            .ok()
        };
        txt.map(|t| read(&t, root, own))
    };
    match (ask(false), ask(true)) {
        (None, None) => {
            json!({"ok": false, "error": t("The services of the system do not answer")})
        }
        (a, b) => {
            json!({"ok": true, "services": a.into_iter().chain(b).flatten().collect::<Vec<_>>()})
        }
    }
}

fn is_name(id: &str) -> bool {
    id.ends_with(".service")
        && !id.starts_with('-')
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "@._:\\-".contains(c))
}

/// `start`, `stop` or `restart`. For those of the system, who asks for the permission is the desktop, in its own window; it may take as long as the person.
pub fn change(root: &Path, id: &str, own: bool, what: &str) -> V {
    let no = |e: &str| json!({"ok": false, "error": e});
    // Not what the window says that it can be done: what can be done now
    let now = list(root);
    let can = now["services"].as_array().is_some_and(|all| {
        all.iter()
            .any(|s| s["id"] == id && s["own"] == own && s[what] == true)
    });
    if !is_name(id) || !matches!(what, "start" | "stop" | "restart") || !can {
        return no(t("Essential system service"));
    }
    if root != Path::new("/") {
        let file = root.join(if own {
            "services-user.txt"
        } else {
            "services.txt"
        });
        // untranslated: from here (what systemd says)
        let to = if what == "stop" {
            "ActiveState=inactive\nSubState=dead"
        } else {
            "ActiveState=active\nSubState=running"
        };
        // untranslated: to here
        let txt = fs::read_to_string(&file).unwrap_or_default();
        let new: Vec<String> = txt
            .split("\n\n")
            .map(|b| {
                if !b.lines().any(|l| l == format!("Id={id}")) {
                    return b.to_owned();
                }
                let rest: Vec<&str> = b
                    .lines()
                    .filter(|l| !l.starts_with("ActiveState=") && !l.starts_with("SubState="))
                    .collect();
                format!("{}\n{to}", rest.join("\n"))
            })
            .collect();
        return json!({"ok": fs::write(file, new.join("\n\n")).is_ok()});
    }
    let mut c = Command::new("systemctl");
    if own {
        c.arg("--user");
    }
    match c
        .args([what, "--", id])
        .env("LC_ALL", "C.UTF-8")
        .stdin(std::process::Stdio::null())
        .output()
    {
        Ok(o) if o.status.success() => json!({"ok": true}),
        Ok(o) => {
            let said = String::from_utf8_lossy(&o.stderr).to_lowercase();
            no(
                // untranslated
                if ["access denied", "authentic", "not authorized", "canceled"]
                    .iter()
                    .any(|w| said.contains(w))
                {
                    t("Administrator permission is required")
                } else {
                    t("Could not start the operation")
                },
            )
        }
        Err(e) => no(&e.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOME: &str = "Id=cups.service\nDescription=CUPS Scheduler\nLoadState=loaded\nActiveState=active\nSubState=running\nType=notify\nControlGroup=/system.slice/cups.service\nCanStart=yes\nCanStop=yes\nRefuseManualStart=no\nRefuseManualStop=no\n\nId=dbus.service\nDescription=D-Bus\nLoadState=loaded\nActiveState=active\nSubState=running\nType=notify\nControlGroup=\nCanStart=yes\nCanStop=yes\n\nId=pipewire.service\nDescription=PipeWire\nLoadState=loaded\nActiveState=active\nSubState=running\nType=simple\nCanStart=yes\nCanStop=yes\n\nId=backup.service\nDescription=\nLoadState=loaded\nActiveState=failed\nSubState=failed\nType=oneshot\nCanStart=yes\nCanStop=yes\n\nId=gone.service\nLoadState=not-found\nActiveState=inactive\nSubState=dead\n";

    #[test]
    fn what_can_be_done_with_each() {
        let td = tempfile::TempDir::new().unwrap();
        let r = td.path();
        fs::create_dir_all(r.join("sys/fs/cgroup/system.slice/cups.service")).unwrap();
        fs::write(
            r.join("sys/fs/cgroup/system.slice/cups.service/memory.current"),
            "4096\n",
        )
        .unwrap();
        fs::write(r.join("services.txt"), SOME).unwrap();
        let v = list(r);
        let of = |v: &V, id: &str| {
            v["services"]
                .as_array()
                .unwrap()
                .iter()
                .find(|s| s["id"] == id)
                .cloned()
        };
        let cups = of(&v, "cups.service").unwrap();
        assert_eq!(
            (
                &cups["mem"],
                &cups["stop"],
                &cups["restart"],
                &cups["start"]
            ),
            (&json!(4096), &json!(true), &json!(true), &json!(false))
        );
        let bus = of(&v, "dbus.service").unwrap();
        assert!(bus["stop"] == false && bus["restart"] == false && bus["internal"] == true);
        let sound = of(&v, "pipewire.service").unwrap();
        assert!(sound["stop"] == false && sound["restart"] == true);
        let backup = of(&v, "backup.service").unwrap();
        assert!(
            backup["state"] == "failed"
                && backup["internal"] == false
                && backup["start"] == true
                && backup["name"] == "backup"
        );
        assert!(of(&v, "gone.service").is_none());

        assert_eq!(change(r, "cups.service", false, "stop")["ok"], true);
        assert_eq!(
            of(&list(r), "cups.service").unwrap()["state"],
            json!("stopped")
        );
        for (id, what) in [
            ("dbus.service", "stop"),
            ("cups.service", "mask"),
            ("--force.service", "stop"),
        ] {
            assert_eq!(change(r, id, false, what)["ok"], false, "{id} {what}");
        }
    }
}

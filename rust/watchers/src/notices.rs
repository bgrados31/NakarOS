//! Watcher `notices` (replaces `notif-watch.py`).
//!
//! Listens for `org.freedesktop.Notifications.Notify` calls on the session
//! bus and prints one JSON line per notification for `Notifs.qml`.
//! Uses D-Bus directly (`BecomeMonitor`) when the bus allows it so it does not
//! leave a `busctl` hanging, and exits with its parent process (`PR_SET_PDEATHSIG`).

use std::collections::HashMap;
use std::env;
use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};

use serde::Serialize;
use serde_json::Value;

const MATCH_RULE: &str =
    "type='method_call',interface='org.freedesktop.Notifications',member='Notify'";

#[derive(Debug, PartialEq, Eq, Serialize)]
pub(crate) struct Notice {
    pub id: u64,
    pub app: String,
    pub icon: String,
    pub desktop: String,
    pub summary: String,
    pub body: String,
    pub urgency: i64,
    pub timeout: i64,
    pub transient: bool,
}

pub fn main(_args: &[String]) -> i32 {
    if !crate::die_with_parent() {
        return 0;
    }

    // Direct test mode from stdin (JSON lines in `busctl --json=short` style).
    if env::var("NAKAR_NOTICES_INPUT").as_deref() == Ok("stdin") {
        let stdin = io::stdin();
        let mut out = io::stdout().lock();
        for line in stdin.lock().lines().map_while(Result::ok) {
            if let Some(notice) = parse_busctl_line(&line)
                && write_notice(&mut out, &notice).is_err()
            {
                return 0;
            }
        }
        return 0;
    }

    // First try monitoring directly via zbus without a child process.
    if env::var("NAKAR_NOTICES_MODE").as_deref() != Ok("busctl") && run_with_zbus().is_ok() {
        return 0;
    }

    // Fallback with `busctl --user monitor`, also tied to the parent's lifetime.
    run_with_busctl()
}

fn run_with_zbus() -> Result<(), Box<dyn std::error::Error>> {
    use zbus::blocking::Connection;
    use zbus::message::Type as MsgType;
    use zbus::zvariant::{OwnedValue, Value as ZVal};

    // Use an internal executor without ObjectServer so zbus does not reply
    // to monitored calls (the bus disconnects a monitor that replies).
    let conn = Connection::session()?;
    conn.call_method(
        Some("org.freedesktop.DBus"),
        "/org/freedesktop/DBus",
        Some("org.freedesktop.DBus.Monitoring"),
        "BecomeMonitor",
        &(&[MATCH_RULE][..], 0u32),
    )?;

    let mut out = io::stdout().lock();
    let iter = zbus::blocking::MessageIterator::from(&conn);
    for msg in iter {
        let Ok(msg) = msg else {
            break;
        };
        let header = msg.header();
        if header.message_type() != MsgType::MethodCall {
            continue;
        }
        let iface_ok = header
            .interface()
            .is_some_and(|i| i.as_str() == "org.freedesktop.Notifications");
        let member_ok = header.member().is_some_and(|m| m.as_str() == "Notify");
        if !iface_ok || !member_ok {
            continue;
        }

        let body = msg.body();
        let Ok((app, _replaces, icon, summary, body_text, _actions, hints, timeout)): Result<
            (
                String,
                u32,
                String,
                String,
                String,
                Vec<String>,
                HashMap<String, OwnedValue>,
                i32,
            ),
            _,
        > = body.deserialize() else {
            continue;
        };

        let id = u64::from(header.primary().serial_num().get());
        let hint_str = |key: &str| -> Option<String> {
            let v: &ZVal<'_> = hints.get(key)?;
            match v {
                ZVal::Str(s) if !s.is_empty() => Some(s.to_string()),
                _ => None,
            }
        };
        let hint_int = |key: &str| -> Option<i64> {
            let v: &ZVal<'_> = hints.get(key)?;
            match v {
                ZVal::U8(n) => Some(i64::from(*n)),
                ZVal::I16(n) => Some(i64::from(*n)),
                ZVal::U16(n) => Some(i64::from(*n)),
                ZVal::I32(n) => Some(i64::from(*n)),
                ZVal::U32(n) => Some(i64::from(*n)),
                ZVal::I64(n) => Some(*n),
                ZVal::U64(n) => i64::try_from(*n).ok(),
                _ => None,
            }
        };
        let hint_bool = |key: &str| -> bool {
            let Some(v): Option<&ZVal<'_>> = hints.get(key).map(|v| &**v) else {
                return false;
            };
            match v {
                ZVal::Bool(b) => *b,
                ZVal::U8(n) => *n != 0,
                ZVal::I32(n) => *n != 0,
                ZVal::U32(n) => *n != 0,
                ZVal::I64(n) => *n != 0,
                ZVal::U64(n) => *n != 0,
                ZVal::Str(s) => !s.is_empty(),
                _ => false,
            }
        };

        let icon_name = if !icon.is_empty() {
            icon
        } else {
            hint_str("image-path")
                .or_else(|| hint_str("image_path"))
                .unwrap_or_default()
        };
        let notice = build_notice(
            id,
            app,
            icon_name,
            hint_str("desktop-entry").unwrap_or_default(),
            summary,
            body_text,
            hint_int("urgency").unwrap_or(1),
            i64::from(timeout),
            hint_bool("transient"),
        );
        if write_notice(&mut out, &notice).is_err() {
            break;
        }
    }
    Ok(())
}

fn run_with_busctl() -> i32 {
    let mut cmd = Command::new("busctl");
    cmd.args([
        "--user",
        "monitor",
        "--json=short",
        &format!("--match={MATCH_RULE}"),
    ])
    .stdout(Stdio::piped())
    .stderr(Stdio::null());

    // SAFETY: pre_exec only calls prctl(PR_SET_PDEATHSIG, SIGTERM).
    unsafe {
        cmd.pre_exec(|| {
            let _ = libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM, 0, 0, 0);
            Ok(())
        });
    }

    let Ok(mut child) = cmd.spawn() else {
        return 1;
    };
    let Some(stdout) = child.stdout.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return 1;
    };

    let mut out = io::stdout().lock();
    for line in BufReader::new(stdout).lines().map_while(Result::ok) {
        if let Some(notice) = parse_busctl_line(&line)
            && write_notice(&mut out, &notice).is_err()
        {
            break;
        }
    }
    let _ = child.kill();
    let _ = child.wait();
    0
}

fn write_notice(out: &mut impl Write, notice: &Notice) -> io::Result<()> {
    serde_json::to_writer(&mut *out, notice)?;
    out.write_all(b"\n")?;
    out.flush()
}

pub(crate) fn parse_busctl_line(line: &str) -> Option<Notice> {
    let msg: Value = serde_json::from_str(line).ok()?;
    let data = msg.get("payload")?.get("data")?.as_array()?;
    if data.len() < 8 {
        return None;
    }

    let id = msg.get("cookie").and_then(Value::as_u64).unwrap_or(0);
    let app = data[0].as_str().unwrap_or_default().to_string();
    let icon = data[2].as_str().unwrap_or_default().to_string();
    let summary = data[3].as_str().unwrap_or_default().to_string();
    let body = data[4].as_str().unwrap_or_default().to_string();
    let hints = data[6].as_object();
    let timeout = data[7].as_i64().unwrap_or(-1);

    let hint = |key: &str| -> Option<&Value> { hints?.get(key)?.get("data") };
    let hint_str = |key: &str| -> Option<String> {
        hint(key)
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .map(ToString::to_string)
    };
    let urgency = hint("urgency").and_then(Value::as_i64).unwrap_or(1);
    let transient = match hint("transient") {
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_i64().unwrap_or(0) != 0,
        Some(Value::String(s)) => !s.is_empty(),
        _ => false,
    };

    let icon_name = if !icon.is_empty() {
        icon
    } else {
        hint_str("image-path")
            .or_else(|| hint_str("image_path"))
            .unwrap_or_default()
    };

    Some(build_notice(
        id,
        app,
        icon_name,
        hint_str("desktop-entry").unwrap_or_default(),
        summary,
        body,
        urgency,
        timeout,
        transient,
    ))
}

#[allow(clippy::too_many_arguments)]
fn build_notice(
    id: u64,
    app: String,
    mut icon: String,
    desktop: String,
    summary: String,
    body: String,
    urgency: i64,
    timeout: i64,
    transient: bool,
) -> Notice {
    let summary_clean = remove_labels(&summary).trim().to_string();
    let body_clean = remove_labels(&body)
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .trim()
        .to_string();

    // Satty: "File saved to '/…/x_edited.png'.", with a temporary thumbnail it deletes immediately.
    if let Some(saved) = extract_saved_image(&body_clean) {
        let expanded = expand_tilde(&saved);
        if Path::new(&expanded).is_file() {
            icon = expanded;
        } else if is_temporary_icon(&icon) {
            icon.clear();
        }
    } else if is_temporary_icon(&icon) {
        icon.clear();
    }

    Notice {
        id,
        app,
        icon,
        desktop,
        summary: summary_clean,
        body: body_clean,
        urgency,
        timeout,
        transient,
    }
}

/// Strips HTML tags `<...>` just like `re.compile(r"<[^>]+>")`.
fn remove_labels(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        if c == '<' {
            let rest = &s[i + 1..];
            if let Some(end) = rest.find('>')
                && end > 0
            {
                let skip_upto = i + 1 + end;
                while let Some(&(pos, _)) = chars.peek() {
                    chars.next();
                    if pos >= skip_upto {
                        break;
                    }
                }
                continue;
            }
        }
        out.push(c);
    }
    out
}

/// Matches `saved to '<path>.(png|jpg|jpeg|webp|avif)'` case-insensitively.
fn extract_saved_image(body: &str) -> Option<String> {
    let lower = body.to_ascii_lowercase();
    let needle = "saved to '"; // untranslated
    let mut from = 0;
    while let Some(rel) = lower[from..].find(needle) {
        let ini = from + rel + needle.len();
        if let Some(end_rel) = body[ini..].find('\'') {
            let path = &body[ini..ini + end_rel];
            let path_low = path.to_ascii_lowercase();
            if [".png", ".jpg", ".jpeg", ".webp", ".avif"]
                .iter()
                .any(|ext| path_low.ends_with(ext))
            {
                return Some(path.to_string());
            }
            from = ini + end_rel + 1;
        } else {
            break;
        }
    }
    None
}

fn expand_tilde(path: &str) -> String {
    if let Some(rest) = path.strip_prefix("~/")
        && let Ok(home) = env::var("HOME")
    {
        return format!("{home}/{rest}");
    }
    if path == "~"
        && let Ok(home) = env::var("HOME")
    {
        return home;
    }
    path.to_string()
}

fn is_temporary_icon(icon: &str) -> bool {
    icon.starts_with("/tmp/.tmp") || icon.starts_with("file:///tmp/.tmp")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_busctl_line_with_tags_and_hints() {
        let line = r#"{"cookie":42,"payload":{"data":["kitty",0,"","<b>Claude</b>","Hola &amp; &lt;mundo&gt; <i>ya</i>",[],{"desktop-entry":{"data":"kitty"},"image-path":{"data":"/tmp/.tmpABC/thumb.png"},"urgency":{"data":2},"transient":{"data":true}},5000]}}"#;
        let notice = parse_busctl_line(line).expect("should parse");
        assert_eq!(notice.id, 42);
        assert_eq!(notice.app, "kitty");
        assert_eq!(notice.desktop, "kitty");
        assert_eq!(notice.summary, "Claude");
        assert_eq!(notice.body, "Hola & <mundo> ya");
        assert_eq!(notice.icon, "");
        assert_eq!(notice.urgency, 2);
        assert_eq!(notice.timeout, 5000);
        assert!(notice.transient);
    }

    #[test]
    fn replaces_temporary_icon_with_satty_saved_file() {
        let tmp = env::temp_dir().join(format!("nakar-satty-{}.png", std::process::id()));
        std::fs::write(&tmp, b"png").expect("create file");
        let body = format!("File saved to '{}'.", tmp.display());
        let notice = build_notice(
            7,
            "Satty".into(),
            "/tmp/.tmpXYZ/thumb.png".into(),
            String::new(),
            "Capture".into(),
            body,
            1,
            -1,
            false,
        );
        assert_eq!(notice.icon, tmp.display().to_string());
        let _ = std::fs::remove_file(tmp);
    }
}

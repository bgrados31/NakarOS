//! Running system commands. Everything they do and say goes to the log, except what is typed into them: that may be a password.
// untranslated: from here, for the log
use anyhow::{Context, Result, bail};
use std::{
    fs::{File, OpenOptions},
    io::{BufRead, BufReader, Write},
    process::{Command, Stdio},
    sync::{LazyLock, Mutex},
    time::Instant,
};

pub const LOG: &str = "/run/nakar/installer.log";
static FILE: Mutex<Option<File>> = Mutex::new(None);
static START: LazyLock<Instant> = LazyLock::new(Instant::now);

/// From here on, everything is written down.
pub fn open_log() -> Result<()> {
    std::fs::create_dir_all("/run/nakar")?;
    let f = OpenOptions::new().create(true).append(true).open(LOG)?;
    *FILE.lock().unwrap() = Some(f);
    LazyLock::force(&START);
    Ok(())
}

pub fn log(line: &str) {
    if let Some(f) = FILE.lock().unwrap().as_mut() {
        // With the seconds since it began, to know later what took long
        let _ = writeln!(f, "{:>5} {}", START.elapsed().as_secs(), line.trim_end());
    }
}

/// The disc's own tools too, whoever started this and with whatever environment.
pub fn path() -> String {
    let own = std::env::var("PATH").unwrap_or_default();
    format!("{own}:/run/wrappers/bin:/run/current-system/sw/bin")
}

fn order(name: &str, args: &[&str]) -> Command {
    let mut c = Command::new(name);
    // Its answers are read: always in the same language
    c.args(args)
        .env("LC_ALL", "C.UTF-8")
        .env("PATH", path())
        .stdin(Stdio::null());
    c
}

/// Runs and returns what it says; if it fails, the error is what it complained about.
pub fn try_said(name: &str, args: &[&str]) -> Result<String> {
    let out = order(name, args)
        .output()
        .with_context(|| format!("could not run {name}"))?;
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    if !out.status.success() {
        bail!(
            "{name}: {}{}",
            text,
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    Ok(text)
}

/// The same, leaving a trace.
pub fn said(name: &str, args: &[&str]) -> Result<String> {
    log(&format!("$ {name} {}", args.join(" ")));
    let r = try_said(name, args);
    match &r {
        Ok(t) => log(t),
        Err(e) => log(&format!("!! {e:#}")),
    }
    r
}

pub fn run(name: &str, args: &[&str]) -> Result<()> {
    said(name, args).map(drop)
}

/// With something typed into it, which is not logged.
pub fn typed(name: &str, args: &[&str], text: &str) -> Result<()> {
    log(&format!("$ {name} {} <…", args.join(" ")));
    let mut child = order(name, args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .with_context(|| format!("could not run {name}"))?;
    child
        .stdin
        .take()
        .context("no input")?
        .write_all(text.as_bytes())?;
    let out = child.wait_with_output()?;
    let err = String::from_utf8_lossy(&out.stderr);
    log(&format!("{}{err}", String::from_utf8_lossy(&out.stdout)));
    if !out.status.success() {
        bail!("{name}: {}", err.trim());
    }
    Ok(())
}

/// A long one: each piece of what it says goes to `each` as it comes. Lines can end in a carriage return, as progress bars do.
/// `each` returns what is worth keeping, for the log and in case it fails.
pub fn follow(
    name: &str,
    args: &[&str],
    mut each: impl FnMut(&str) -> Option<String>,
) -> Result<()> {
    log(&format!("$ {name} {}", args.join(" ")));
    let (read, write) = std::io::pipe()?;
    let mut c = order(name, args);
    c.stdout(write.try_clone()?).stderr(write);
    let mut child = c.spawn().with_context(|| format!("could not run {name}"))?;
    drop(c); // or its end of the pipe would never close
    let mut tail = std::collections::VecDeque::new();
    let mut from = BufReader::new(read);
    let mut piece = Vec::new();
    loop {
        let bytes = from.fill_buf()?;
        if bytes.is_empty() && piece.is_empty() {
            break;
        }
        let end = bytes.iter().position(|b| matches!(b, b'\n' | b'\r'));
        let (n, whole) = end.map_or((bytes.len(), bytes.is_empty()), |i| (i + 1, true));
        piece.extend_from_slice(&bytes[..n]);
        from.consume(n);
        if !whole {
            continue;
        }
        let line = String::from_utf8_lossy(&piece).trim().to_owned();
        piece.clear();
        if !line.is_empty()
            && let Some(kept) = each(&line)
        {
            log(&kept);
            tail.push_back(kept);
            if tail.len() > 25 {
                tail.pop_front();
            }
        }
    }
    if !child.wait()?.success() {
        bail!("{name}: {}", Vec::from(tail).join("\n"));
    }
    Ok(())
}

#[test]
fn follows_and_fails() {
    let mut seen = Vec::new();
    follow("sh", &["-c", "printf 'a\\rb\\nc' >&2"], |l| {
        seen.push(l.to_owned());
        None
    })
    .unwrap();
    assert_eq!(seen, ["a", "b", "c"]);
    let e = follow("sh", &["-c", "echo why; exit 3"], |l| Some(l.to_owned())).unwrap_err();
    assert_eq!(e.to_string(), "sh: why");
    assert!(typed("grep", &["-q", "hello"], "hello").is_ok());
    assert!(typed("grep", &["-q", "hello"], "bye").is_err());
    assert!(try_said("false", &[]).is_err());
}

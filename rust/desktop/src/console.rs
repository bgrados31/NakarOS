//! `nakar desktop console`: the small terminal a theme can draw (`nakar.terminal`). One line at a time, in the folder it is told.
//!
//! `run FOLDER LINE` answers with JSON lines: `{"out": "…"}` for each line written, and at the end `{"code": 0, "folder": "/where/it/ended"}`.
//! What needs a whole screen or a password is not run here: `{"needs": "terminal"}`. SIGINT and SIGTERM stop it with all it started.
//! `complete FOLDER TEXT` answers with the ways to finish the last word: `{"from": 3, "ways": ["…"]}`.
use anyhow::{Context, Result, bail};
use nakar_language::t;
use serde_json::json;
use std::{
    collections::BTreeSet,
    env, fs,
    io::{BufRead, BufReader, Write},
    os::{
        fd::{AsRawFd, FromRawFd, OwnedFd},
        unix::{
            fs::PermissionsExt,
            process::{CommandExt, ExitStatusExt},
        },
    },
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicI32, Ordering},
        mpsc,
    },
    thread,
    time::Duration,
};

/// They draw the whole screen, keep asking, or want a password.
// untranslated: from here
const WHOLE: &str = " sudo su doas run0 pkexec vi vim nvim nano micro emacs helix hx kak less more man top htop btop nvtop yazi ranger lf nnn mc ssh mosh telnet ftp sftp tmux screen zellij \
 fish zsh bash sh nu python python3 ipython node bun deno irb lua ghci sqlite3 psql mysql gdb nmtui bluetoothctl cfdisk fzf lazygit tig watch ncdu cava passwd nix-shell ";
// untranslated: to here
const MOST: usize = 200;

/// Does this line need a real terminal? `python3 script.py` and `vim --version` do not.
fn whole(line: &str) -> bool {
    let words: Vec<&str> = line
        .split_whitespace()
        .skip_while(|w| w.contains('=') && !w.starts_with('='))
        .collect();
    let Some((first, rest)) = words.split_first() else {
        return false;
    };
    let name = first.rsplit('/').next().unwrap_or(first);
    if !WHOLE.contains(&format!(" {name} "))
        || rest
            .iter()
            .any(|a| ["--version", "-V", "--help", "-h"].contains(a))
    {
        return false;
    }
    // An interpreter with something to run ends by itself
    let runs = [
        "fish",
        "zsh",
        "bash",
        "sh",
        "nu",
        "python",
        "python3",
        "node",
        "bun",
        "deno",
        "lua",
        "nix-shell",
    ];
    rest.is_empty() || !runs.contains(&name)
}

/// Without colours, cursor movements or titles.
fn plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text.chars().peekable();
    while let Some(c) = rest.next() {
        match c {
            '\x1b' => match rest.next() {
                Some('[') => while rest.next().is_some_and(|c| !('@'..='~').contains(&c)) {},
                Some(']') => while rest.next().is_some_and(|c| c != '\x07' && c != '\x1b') {},
                _ => {}
            },
            // A line written over itself: only what is left at the end
            '\r' if rest.peek().is_some() => out.clear(),
            '\t' => out.push_str("    "),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out
}

static GROUP: AtomicI32 = AtomicI32::new(0);
static ASKED: AtomicI32 = AtomicI32::new(0);
extern "C" fn stop(_: i32) {
    // The first time it is asked to stop; the second one it has to
    let signal = if ASKED.fetch_add(1, Ordering::SeqCst) == 0 {
        2
    } else {
        9
    };
    let group = GROUP.load(Ordering::SeqCst);
    if group > 0 {
        // SAFETY: kill is safe inside a signal handler, and the group is our own child's.
        unsafe { kill(-group, signal) };
    }
}
unsafe extern "C" {
    fn kill(pid: i32, signal: i32) -> i32;
    fn signal(signal: i32, handler: usize) -> usize;
    fn pipe2(ends: *mut i32, flags: i32) -> i32;
    fn dup2(from: i32, to: i32) -> i32;
}

fn pipe() -> Result<(OwnedFd, OwnedFd)> {
    let mut ends = [0; 2];
    // SAFETY: both ends are new and become ours. 0o2000000 is O_CLOEXEC.
    unsafe {
        if pipe2(ends.as_mut_ptr(), 0o2000000) != 0 {
            return Err(std::io::Error::last_os_error().into());
        }
        Ok((OwnedFd::from_raw_fd(ends[0]), OwnedFd::from_raw_fd(ends[1])))
    }
}

fn tell(what: serde_json::Value) {
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{what}").and_then(|()| out.flush());
}

fn run(folder: &Path, line: &str) -> Result<()> {
    if whole(line) {
        tell(json!({"needs": "terminal"}));
        return Ok(());
    }
    let (read, write) = pipe()?;
    let place = env::temp_dir().join(format!("nakar-console-{}", std::process::id()));
    let folder = if folder.is_dir() {
        folder.to_owned()
    } else {
        env::home_dir().context(t("Home folder not found"))?
    };
    let (out, err) = (write.as_raw_fd(), write.as_raw_fd());
    let mut order = Command::new("bash");
    order
        .args([
            "-c",
            "trap 'pwd >\"$__place\"' EXIT; __place=$1; eval \"$2\"",
            "bash",
        ])
        .arg(&place)
        .arg(line)
        .current_dir(&folder)
        .envs([
            ("TERM", "dumb"),
            ("NO_COLOR", "1"),
            ("PAGER", "cat"),
            ("GIT_PAGER", "cat"),
            ("SYSTEMD_PAGER", "cat"),
            ("COLUMNS", "90"),
        ])
        .stdin(Stdio::null())
        .process_group(0);
    // Both on the same pipe, so that they come in the order they were written
    // SAFETY: only dup2 between fork and exec.
    unsafe {
        order.pre_exec(move || {
            if dup2(out, 1) < 0 || dup2(err, 2) < 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
        signal(2, stop as *const () as usize);
        signal(15, stop as *const () as usize);
    }
    let mut child = order.spawn().context("bash")?;
    GROUP.store(child.id() as i32, Ordering::SeqCst);
    drop(write);
    let (send, take) = mpsc::channel();
    thread::spawn(move || {
        let mut reader = BufReader::new(fs::File::from(read));
        let mut line = Vec::new();
        while reader.read_until(b'\n', &mut line).is_ok_and(|n| n > 0) {
            let text = String::from_utf8_lossy(&line);
            tell(json!({"out": plain(text.trim_end_matches(['\n', '\r']))}));
            line.clear();
        }
        let _ = send.send(());
    });
    let end = child.wait()?;
    // What it left in the background may still hold the pipe: only what was already written is waited for
    let _ = take.recv_timeout(Duration::from_millis(150));
    let ended = fs::read_to_string(&place).unwrap_or_default();
    let _ = fs::remove_file(&place);
    let ended = ended.trim_end_matches('\n');
    let folder = if ended.is_empty() {
        folder.to_string_lossy().into_owned()
    } else {
        ended.to_owned()
    };
    tell(
        json!({"code": end.code().unwrap_or_else(|| 128 + end.signal().unwrap_or(0)), "folder": folder, "stopped": ASKED.load(Ordering::SeqCst) > 0}),
    );
    Ok(())
}

/// Where the last word begins, and what it can be: a command if it is the first one, or a file.
fn complete(folder: &Path, text: &str, path: &str) -> (usize, Vec<String>) {
    let from = text
        .char_indices()
        .rev()
        .find(|(i, c)| c.is_whitespace() && !text[..*i].ends_with('\\'))
        .map_or(0, |(i, c)| i + c.len_utf8());
    let word = text[from..].replace("\\ ", " ");
    let before = text[..from].trim_end();
    let mut ways = BTreeSet::new();
    if (before.is_empty() || before.ends_with(['|', ';', '&'])) && !word.contains('/') {
        // untranslated
        for name in "alias cd echo exit export history pwd type unset"
            .split(' ')
            .filter(|n| n.starts_with(&word))
        {
            ways.insert(name.to_owned());
        }
        for file in env::split_paths(path)
            .filter_map(|d| fs::read_dir(d).ok())
            .flat_map(|d| d.flatten())
        {
            let name = file.file_name().to_string_lossy().into_owned();
            if name.starts_with(&word)
                && !name.starts_with('.')
                && fs::metadata(file.path())
                    .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
            {
                ways.insert(name);
            }
        }
    } else {
        let (inside, start) = word
            .rsplit_once('/')
            .map_or(("", word.as_str()), |(d, s)| (&word[..=d.len()], s));
        let real = match inside.strip_prefix("~/") {
            Some(rest) => env::home_dir().unwrap_or_default().join(rest),
            None => folder.join(inside),
        };
        let names: Vec<(String, bool)> = fs::read_dir(real)
            .into_iter()
            .flatten()
            .flatten()
            .map(|f| {
                (
                    f.file_name().to_string_lossy().into_owned(),
                    f.path().is_dir(),
                )
            })
            .filter(|(name, _)| start.starts_with('.') || !name.starts_with('.'))
            .collect();
        // As it is written; and if nothing begins like that, without minding the capitals
        let same = names.iter().any(|(name, _)| name.starts_with(start));
        let low = start.to_lowercase();
        for (name, dir) in names.iter().filter(|(name, _)| {
            name.starts_with(start) || (!same && name.to_lowercase().starts_with(&low))
        }) {
            let end = if *dir { "/" } else { "" };
            ways.insert(format!("{inside}{name}{end}").replace(' ', "\\ "));
        }
    }
    (from, ways.into_iter().take(MOST).collect())
}

pub fn order(args: &[String]) -> Result<()> {
    match args {
        [what, folder, line] if what == "run" => run(&PathBuf::from(folder), line),
        [what, folder, text] if what == "complete" => {
            let (from, ways) = complete(
                Path::new(folder),
                text,
                &env::var("PATH").unwrap_or_default(),
            );
            // In characters, as the view counts them
            tell(json!({"from": text[..from].encode_utf16().count(), "ways": ways}));
            Ok(())
        }
        _ => bail!("Usage: nakar desktop console run FOLDER LINE | complete FOLDER TEXT"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_what_needs_a_whole_terminal() {
        for line in [
            "sudo ls",
            "vim a.txt",
            "/usr/bin/htop",
            "LANG=C man ls",
            "python3",
            "bash",
        ] {
            assert!(whole(line), "{line}");
        }
        for line in [
            "ls -la",
            "python3 a.py",
            "vim --version",
            "bash -c 'echo a'",
            "",
            "A=1",
            "git log",
        ] {
            assert!(!whole(line), "{line}");
        }
    }

    #[test]
    fn leaves_only_the_words() {
        assert_eq!(plain("\x1b[1;31mred\x1b[0m\tend"), "red    end");
        assert_eq!(plain("\x1b]0;title\x07text"), "text");
        assert_eq!(plain("10%\r50%\r100%"), "100%");
    }

    #[test]
    fn finishes_commands_and_files() {
        let here = tempfile::tempdir().unwrap();
        fs::create_dir(here.path().join("My photos")).unwrap();
        for name in ["music.txt", ".hidden", "Mail"] {
            fs::write(here.path().join(name), "").unwrap();
        }
        let ask = |text| complete(here.path(), text, "/nonexistent");
        assert_eq!(ask("ls M"), (3, vec!["Mail".into(), "My\\ photos/".into()]));
        assert_eq!(ask("ls My\\ ph"), (3, vec!["My\\ photos/".into()]));
        assert_eq!(
            ask("ls ma"),
            (3, vec!["Mail".into()]),
            "without minding the capitals"
        );
        assert_eq!(ask("cat ."), (4, vec![".hidden".into()]));
        assert_eq!(ask("ec"), (0, vec!["echo".into()]));
        assert_eq!(ask("ls | ec"), (5, vec!["echo".into()]));
    }
}

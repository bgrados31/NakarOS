//! NakarOS background programs (`nakar watcher NAME [args...]`).
//!
//! They replace the Valorant theme Python scripts while keeping their
//! arguments and line-by-line output:
//! - `notices`    (`notif-watch.py`)
//! - `usb`       (`usb-watch.py`)
//! - `keys`    (`lock-watch.py`)
//! - `network`       (`net-report.py`)
//! - `protector` (`saver-files.py`)
//! - `discord`   (`discord-voice.py`)
//! - `exits`     (`kills.py`, with windows on stdin)
//! - `texts`    (`app-texts.py`)

#![allow(clippy::type_complexity, clippy::chunks_exact_to_as_chunks)]
mod discord;
mod exits;
mod keys;
mod network;
mod notices;
mod protector;
mod texts;
mod usb;

/// Configures the process to receive `SIGTERM` when its parent dies
/// (`PR_SET_PDEATHSIG`). Returns `false` if the parent had already exited
/// before arming the signal.
pub(crate) fn die_with_parent() -> bool {
    // SAFETY: standard POSIX/Linux calls with no shared memory.
    unsafe {
        let parent = libc::getppid();
        let _ = libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM, 0, 0, 0);
        libc::getppid() == parent
    }
}

/// Ignores `SIGPIPE` to return cleanly if the reader closes the pipe.
pub(crate) fn ignore_sigpipe() {
    // SAFETY: ignoring SIGPIPE is safe in Rust processes.
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_IGN);
    }
}

/// Entry point for `nakar watcher NAME [args...]`.
pub fn main(args: &[String]) -> i32 {
    ignore_sigpipe();
    let rest = args.get(1..).unwrap_or_default();
    match args.first().map(String::as_str) {
        Some("notices") => notices::main(rest),
        Some("usb") => usb::main(rest),
        Some("exits") => exits::main(rest),
        Some("texts") => texts::main(rest),
        Some("keys") => keys::main(rest),
        Some("network") => network::main(rest),
        Some("protector") => protector::main(rest),
        Some("discord") => discord::main(rest),
        _ => {
            eprintln!(
                "Usage: nakar watcher notices | usb | exits | texts | keys | network | protector | discord"
            );
            2
        }
    }
}

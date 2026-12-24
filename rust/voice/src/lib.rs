//! `nakar voice`: Nako's ear and voice, offline. Everything runs on the computer; see `voice/voice.c` and `docs/voice.md`.
mod chat;
mod engine;
mod library;
mod name;
mod packages;
mod service;

use anyhow::{Result, bail};
use std::{io::Read, path::Path};

pub fn main(args: &[String]) -> i32 {
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    let done = match a.as_slice() {
        ["engine"] => engine::engine(),
        ["state"] => {
            println!("{}", packages::state());
            Ok(())
        }
        ["say", o] => engine::say_once(o),
        ["chat", o] => chat::chat(o, None),
        ["chat", o, f] => chat::chat(o, Some(Path::new(f))),
        ["download", id] => packages::lower(id).map(|()| notifies()),
        ["remove", id] => packages::remove(id).map(|()| notifies()),
        ["add", f] => packages::add(Path::new(f)).map(|id| {
            println!("{id}");
            notifies();
        }),
        ["key"] => key(),
        _ => bail_usage(),
    };
    if let Err(e) = done {
        eprintln!("{e:#}");
        return 1;
    }
    0
}

/// Let Nako know what it currently has, if the desktop is open.
fn notifies() {
    let nakar = std::env::var_os("NAKAR_BIN")
        .map(Into::into)
        .or_else(|| std::env::current_exe().ok());
    if let Some(n) = nakar {
        let _ = std::process::Command::new(n)
            .args(["desktop", "voice-ready"])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
    }
}

/// The service key arrives on stdin so it is not left exposed.
fn key() -> Result<()> {
    let mut c = String::new();
    std::io::stdin().take(4096).read_to_string(&mut c)?;
    service::save_key(&c)
}

fn bail_usage() -> Result<()> {
    bail!(
        "Usage: nakar voice state | engine | say JSON | chat JSON [FILE] | download ID | remove ID | add VOICE.onnx | key"
    )
}

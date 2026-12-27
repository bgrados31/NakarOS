//! The installer (`nakar installer`), behind the screens in `apps/installer`. It only works on the NakarOS disc: on an installed
//! system it refuses, so it can never touch the disk of a computer in use.
mod computer;
mod disks;
mod keyboard;
mod orders;
mod own;
mod places;
mod plan;
mod programs;
mod progress;
mod recipe;
mod work;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::{Value as V, json};
use std::{fs, io::Read, os::fd::AsRawFd, path::Path};

// untranslated: from here, for whoever is in a terminal
const USAGE: &str = "Usage: nakar installer places | place | keyboard LAYOUT [VARIANT] | computer | disks | install <answers.json";

pub fn main(args: &[String]) -> i32 {
    let r = match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["places"] => Ok(places::read()),
        ["place"] => Ok(place()),
        ["keyboard", layout] => keyboard::read(layout, ""),
        ["keyboard", layout, variant] => keyboard::read(layout, variant),
        ["disks"] => look(),
        ["computer"] => Ok(computer::read(Path::new("/"))),
        ["install"] => return install(),
        _ => {
            eprintln!("{USAGE}");
            return 2;
        }
    };
    match r {
        Ok(v) => {
            println!("{v}");
            0
        }
        Err(e) => {
            eprintln!("nakar installer: {e:#}");
            1
        }
    }
}

/// Where the computer seems to be, by its connection. Only asked on the disc, and only when the person opens the installer.
fn place() -> V {
    let args = [
        "-fsS",
        "--max-time",
        "6",
        "https://geoip.kde.org/v1/calamares",
    ];
    orders::try_said("curl", &args)
        .ok()
        .and_then(|t| serde_json::from_str::<V>(&t).ok())
        .map_or_else(|| json!({}), |v| json!({"zone": v["time_zone"]}))
}

/// Only root, and only on the disc.
fn guard() -> Result<()> {
    let release = fs::read_to_string("/etc/os-release").unwrap_or_default();
    ensure!(
        release
            .lines()
            .any(|l| l.replace('"', "") == "VARIANT_ID=installer")
            && !Path::new("/etc/nixos/nakaros").exists(),
        "this only works on the NakarOS disc"
    );
    // SAFETY: no arguments, cannot fail
    ensure!(
        unsafe { libc::geteuid() } == 0,
        "administrator permission is needed"
    );
    Ok(())
}

fn look() -> Result<V> {
    guard()?;
    let efi = work::efi();
    let list: Vec<V> = disks::list(true)?
        .iter()
        .map(|d| {
            let mut v = json!(d);
            v["seal"] = json!(d.seal());
            v["ways"] = json!(d.ways(efi));
            v["gaps"] = d
                .gaps()
                .iter()
                .filter(|g| g.1 >= plan::GIB)
                .map(|g| json!({"start": g.0, "size": g.1}))
                .collect();
            v
        })
        .collect();
    Ok(json!({"efi": efi, "tight": plan::LEAST, "disks": list}))
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Answers {
    disk: plan::Choice,
    person: recipe::Person,
    computer: computer::Choice,
    /// By the name Flathub gives them
    programs: Vec<String>,
}

fn install() -> i32 {
    if let Err(e) = guard() {
        eprintln!("nakar installer: {e:#}");
        return 1;
    }
    // If the window closes halfway, the work goes on: a disk half written is worse than one without a screen
    // SAFETY: only ignores signals
    unsafe {
        for s in [libc::SIGHUP, libc::SIGPIPE, libc::SIGTERM, libc::SIGINT] {
            libc::signal(s, libc::SIG_IGN);
        }
    }
    let r = start();
    let code = i32::from(r.is_err());
    if let Err(e) = r {
        eprintln!("nakar installer: {e:#}");
    }
    code
}

fn start() -> Result<()> {
    orders::open_log()?;
    let lock = fs::File::create("/run/nakar/installer.lock")?;
    // SAFETY: the file stays open until the end
    ensure!(
        unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0,
        "it is already installing"
    );
    let mut text = String::new();
    std::io::stdin().read_to_string(&mut text)?;
    let mut p = progress::Progress::new(progress::STATE);
    let r = serde_json::from_str::<Answers>(&text)
        .context("the answers cannot be read")
        .and_then(|a| work::install(&a.disk, &a.person, &a.computer, &a.programs, &mut p));
    if r.is_ok() {
        p.go("finish", 1.0);
    }
    p.put(work::result(&r));
    r.map(drop)
}

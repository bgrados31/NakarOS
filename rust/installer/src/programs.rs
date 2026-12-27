//! The programs the person asked for, from Flathub and into their own account: as if they had installed them from the Store.
//! The system is already whole when this starts, so whatever fails here is only told at the end.
// untranslated: from here, for the log
use crate::{
    orders::{log, run, said},
    progress::Progress,
};
use anyhow::{Context, Result, ensure};
use std::{fs, path::Path};

const FLATHUB: &str = "https://dl.flathub.org/repo/flathub.flatpakrepo";

/// "org.gimp.GIMP": what Flathub uses as a name, and nothing an order could take for something else.
pub fn valid(id: &str) -> bool {
    id.len() < 128
        && id.split('.').count() >= 3
        && id.split('.').all(|w| {
            !w.is_empty()
                && !w.starts_with('-')
                && w.chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
        })
}

/// The numbers the new system gave the person, and their folder: "ana:x:1000:100:Ana:/home/ana:/bin/bash".
pub fn person(passwd: &str, user: &str) -> Option<(String, String)> {
    let row: Vec<&str> = passwd
        .lines()
        .map(|l| l.split(':').collect::<Vec<_>>())
        .find(|r| r.first() == Some(&user) && r.len() >= 6)?;
    Some((format!("{}:{}", row[2], row[3]), row[5].to_owned()))
}

/// Installs them one by one. The answer: the ones that could not be.
pub fn install(target: &str, user: &str, ids: &[String], p: &mut Progress) -> Vec<String> {
    let folder = match prepare(target, user) {
        Ok(f) => f,
        Err(e) => {
            log(&format!("!! programs: {e:#}"));
            return ids.to_vec();
        }
    };
    let mut missing = Vec::new();
    for (i, id) in ids.iter().enumerate() {
        p.go("programs", i as f64 / ids.len() as f64);
        let one = ["install", "--user", "--noninteractive", "-y", "flathub", id];
        if flatpak(&folder.0, &one).is_err() {
            missing.push(id.clone());
        }
    }
    // Written by the administrator: everything goes to its owner
    if let Err(e) = run("chown", &["-R", &folder.1, &folder.2]) {
        log(&format!("!! {e:#}"));
        return ids.to_vec();
    }
    p.go("programs", 1.0);
    missing
}

/// Where the person's programs go, whose they are, and the folder that is handed over.
fn prepare(target: &str, user: &str) -> Result<(String, String, String)> {
    let passwd = fs::read_to_string(Path::new(target).join("etc/passwd"))?;
    let (owner, home) = person(&passwd, user).context("the person is not on the new system")?;
    ensure!(home.starts_with("/home/"), "an unexpected folder: {home}");
    let own = format!("{target}{home}/.local");
    ensure!(
        Path::new(target).join(&home[1..]).is_dir(),
        "the person has no folder yet"
    );
    let folder = format!("{own}/share/flatpak");
    fs::create_dir_all(&folder)?;
    flatpak(
        &folder,
        &[
            "remote-add",
            "--user",
            "--if-not-exists",
            "flathub",
            FLATHUB,
        ],
    )?;
    Ok((folder, owner, own))
}

fn flatpak(folder: &str, args: &[&str]) -> Result<()> {
    let to = format!("FLATPAK_USER_DIR={folder}");
    said("env", &[&[to.as_str(), "flatpak"], args].concat()).map(drop)
}

#[test]
fn names_and_people() {
    for (id, good) in [
        ("org.gimp.GIMP", true),
        ("com.rtosta.zapzap", true),
        ("org.libreoffice.LibreOffice", true),
        ("gimp", false),
        ("--system", false),
        ("a..b", false),
        ("a.-b.c", false),
        ("a.b.c/d", false),
        ("", false),
    ] {
        assert_eq!(valid(id), good, "{id}");
    }
    let passwd = "root:x:0:0:r:/root:/bin/sh\nana:x:1000:100:Ana:/home/ana:/bin/bash\n";
    assert_eq!(
        person(passwd, "ana"),
        Some(("1000:100".into(), "/home/ana".into()))
    );
    assert_eq!(person(passwd, "an"), None);
}

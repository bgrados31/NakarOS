//! What the person chose for themselves: the color of their Nako, and a picture drawn with it.
//! It is not worth stopping an installation for this: what fails is only written down.
// untranslated: from here, for the log
use crate::{orders::log, programs, recipe::Person};
use anyhow::{Context, Result, ensure};
use serde_json::json;
use std::{
    fs,
    os::unix::fs::{PermissionsExt, chown},
    path::Path,
};

/// The same ones as `components/Nakar/Nako/Colors.js`.
const COLORS: &[&str] = &["coral", "pearl", "mint", "lilac", "honey"];

pub fn keep(target: &Path, person: &Person) {
    for r in [color(target, person), photo(target, person)] {
        if let Err(e) = r {
            log(&format!("!! {e:#}"));
        }
    }
}

/// The numbers of the person and their folder, inside the new system.
fn home(target: &Path, user: &str) -> Result<(u32, u32, std::path::PathBuf)> {
    let passwd = fs::read_to_string(target.join("etc/passwd"))?;
    let (owner, home) =
        programs::person(&passwd, user).context("the person is not on the new system")?;
    let (uid, gid) = owner.split_once(':').context("numbers")?;
    let at = target.join(home.trim_start_matches('/'));
    ensure!(
        home.starts_with("/home/") && at.is_dir(),
        "the person has no folder yet"
    );
    Ok((uid.parse()?, gid.parse()?, at))
}

fn color(target: &Path, person: &Person) -> Result<()> {
    if !COLORS.contains(&person.color.as_str()) {
        return Ok(());
    }
    let (uid, gid, home) = home(target, &person.user)?;
    // Each folder that did not exist is theirs too
    let mut at = home;
    for f in [".config", "nakar"] {
        at.push(f);
        if !at.exists() {
            fs::create_dir(&at)?;
            chown(&at, Some(uid), Some(gid))?;
        }
    }
    at.push("mascot.json");
    fs::write(&at, json!({"color": person.color}).to_string())?;
    chown(&at, Some(uid), Some(gid)).context("mascot.json")
}

fn photo(target: &Path, person: &Person) -> Result<()> {
    if person.photo.is_empty() {
        return Ok(());
    }
    let image = fs::read(&person.photo)?;
    ensure!(
        image.starts_with(b"\x89PNG") && image.len() < 4 << 20,
        "not a picture"
    );
    let (uid, gid, home) = home(target, &person.user)?;
    let face = home.join(".face");
    fs::write(&face, &image)?;
    chown(&face, Some(uid), Some(gid))?;
    // Where the sign-in screen and Settings look for it
    let accounts = target.join("var/lib/AccountsService");
    let icon = accounts.join("icons").join(&person.user);
    fs::create_dir_all(accounts.join("icons"))?;
    fs::create_dir_all(accounts.join("users"))?;
    fs::set_permissions(accounts.join("users"), fs::Permissions::from_mode(0o700))?;
    fs::write(&icon, &image)?;
    let inside = format!("/var/lib/AccountsService/icons/{}", person.user);
    let user = accounts.join("users").join(&person.user);
    fs::write(
        &user,
        format!("[User]\nIcon={inside}\nSystemAccount=false\n"),
    )?;
    fs::set_permissions(user, fs::Permissions::from_mode(0o600)).context("AccountsService")
}

#[test]
fn it_is_left_in_its_place() {
    let t = tempfile::tempdir().unwrap();
    // SAFETY: no arguments, cannot fail
    let (uid, gid) = unsafe { (libc::geteuid(), libc::getegid()) };
    fs::create_dir_all(t.path().join("etc")).unwrap();
    fs::create_dir_all(t.path().join("home/ana")).unwrap();
    fs::write(
        t.path().join("etc/passwd"),
        format!("ana:x:{uid}:{gid}:Ana:/home/ana:/bin/sh\n"),
    )
    .unwrap();
    let picture = t.path().join("p.png");
    fs::write(&picture, b"\x89PNG...").unwrap();
    let mut ana = Person {
        user: "ana".into(),
        color: "mint".into(),
        photo: picture.to_string_lossy().into(),
        ..Person::default()
    };
    keep(t.path(), &ana);
    let read = |p: &str| fs::read_to_string(t.path().join(p));
    assert_eq!(
        read("home/ana/.config/nakar/mascot.json").unwrap(),
        r#"{"color":"mint"}"#
    );
    assert!(
        read("var/lib/AccountsService/users/ana")
            .unwrap()
            .contains("Icon=/var/lib/AccountsService/icons/ana")
    );
    assert!(t.path().join("home/ana/.face").exists());
    // Another color is nobody's, and what is not a picture stays out
    fs::remove_file(t.path().join("home/ana/.face")).unwrap();
    fs::write(&picture, "text").unwrap();
    ana.color = "../x".into();
    keep(t.path(), &ana);
    assert!(!t.path().join("home/ana/.face").exists());
    assert_eq!(
        read("home/ana/.config/nakar/mascot.json").unwrap(),
        r#"{"color":"mint"}"#
    );
}

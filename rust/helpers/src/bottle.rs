//! Letters in a bottle. `nakar bottle people | send < JSON | collect | list | read ID | discard ID | open FILE`.
//!
//! There are three ways to send one: to another person on this computer, to yourself for later, or in a `.bottle` file that you can send
//! however you like and open on another NakarOS. None go over the internet.
//!
//! Between people on a computer they are left in `/var/lib/nakar/bottles/PERSON`: anyone can drop one there (random name, you cannot
//! see what is inside), but only the owner can read it. Who owns it is determined by the filesystem, not the letter.
use crate::*;
use anyhow::{bail, ensure};
use base64::{Engine, engine::general_purpose::STANDARD as B64};
use std::{
    io::Read,
    os::unix::fs::{MetadataExt, OpenOptionsExt},
};

const MAX_CHARS: usize = 4000;
const WEIGHT: u64 = 6 * 1024 * 1024;
/// Available papers; falls back to the first if an unknown one arrives. Rendered by `Paper.qml`.
const PAPERS: &[&str] = &["sand", "sea", "night", "coral"];

struct Person {
    user: String,
    name: String,
    uid: u32,
}
fn people() -> Vec<Person> {
    let t = env::var("NAKAR_PASSWD").unwrap_or_else(|_| "/etc/passwd".into());
    fs::read_to_string(t)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| {
            let c: Vec<&str> = l.split(':').collect();
            let uid = c.get(2)?.parse().ok()?;
            let its = c.get(4)?.split(',').next().unwrap_or("").trim();
            Some(Person {
                user: c[0].into(),
                name: if its.is_empty() { c[0] } else { its }.into(),
                uid,
            })
        })
        .collect()
}
fn me() -> u32 {
    // SAFETY: never fails
    unsafe { libc::getuid() }
}

fn shore() -> PathBuf {
    env::var_os("NAKAR_BOTTLES").map_or_else(|| "/var/lib/nakar/bottles".into(), PathBuf::from)
}
fn mine() -> Result<PathBuf> {
    Ok(data()?.join("bottles"))
}

fn chance() -> Result<String> {
    let mut b = [0u8; 16];
    fs::File::open("/dev/urandom")?.read_exact(&mut b)?;
    Ok(b.iter().map(|x| format!("{x:02x}")).collect())
}
fn id_good(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|b| b.is_ascii_hexdigit())
}

/// What comes from outside: only keep what is expected, sized to its limit.
fn clean(v: &V) -> Result<V> {
    ensure!(v["bottle"] == 1, t("That's not a message in a bottle"));
    let short = |k: &str, n: usize| {
        v[k].as_str()
            .unwrap_or_default()
            .chars()
            .filter(|c| !c.is_control() || *c == '\n')
            .take(n)
            .collect::<String>()
    };
    let text = short("text", MAX_CHARS);
    let photo = v["photo"].as_str().unwrap_or_default();
    if !photo.is_empty() {
        let b = B64
            .decode(photo)
            .with_context(|| t("The letter is damaged").to_string())?;
        ensure!(
            image::guess_format(&b).is_ok_and(|f| f == image::ImageFormat::Jpeg),
            t("The letter is damaged")
        );
    }
    ensure!(
        !text.trim().is_empty() || !photo.is_empty(),
        t("The letter is empty")
    );
    let paper = v["paper"].as_str().unwrap_or_default();
    Ok(json!({
        "bottle": 1,
        "id": v["id"].as_str().filter(|i| id_good(i)).map_or_else(chance, |i| Ok(i.to_lowercase()))?,
        "from": short("from", 60).replace('\n', " "),
        "text": text,
        "paper": if PAPERS.contains(&paper) { paper } else { PAPERS[0] },
        "date": v["date"].as_u64().unwrap_or_else(now),
        "opens": v["opens"].as_u64().unwrap_or(0),
        "photo": photo,
        "surprise": v["surprise"] == true, // when it opens is not disclosed
    }))
}

fn reads(p: &Path) -> Result<V> {
    // no symlinks or pipes: only a real file, and no larger than a letter can be
    let f = fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(p)?;
    let m = f.metadata()?;
    ensure!(
        m.is_file() && m.len() <= WEIGHT + 100_000,
        t("That's not a message in a bottle")
    );
    let mut b = vec![];
    f.take(WEIGHT + 100_000).read_to_end(&mut b)?;
    clean(
        &serde_json::from_slice(&b)
            .with_context(|| t("That's not a message in a bottle").to_string())?,
    )
}

fn saves(mut c: V, de_uid: Option<u32>, read: bool) -> Result<V> {
    if let Some(u) = de_uid {
        // who left it, not who they claim to be
        let p = people().into_iter().find(|p| p.uid == u);
        c["from"] = json!(p.as_ref().map_or("", |p| p.name.as_str()));
        c["user"] = json!(p.map_or(String::new(), |p| p.user));
        c["mine"] = json!(u == me());
    }
    c["read"] = json!(read);
    let path = mine()?.join(format!("{}.json", c["id"].as_str().unwrap_or_default()));
    if path.exists() {
        return Ok(c); // the same one twice
    }
    writes(&path, &serde_json::to_vec(&c)?)?;
    Ok(c)
}

/// The folder where hers are left: created by each user on login, and only valid if it belongs to who it says.
fn mailbox(p: &Person) -> Option<PathBuf> {
    let d = shore().join(&p.user);
    d.symlink_metadata()
        .is_ok_and(|m| m.is_dir() && m.uid() == p.uid)
        .then_some(d)
}
fn my_mailbox() -> Option<PathBuf> {
    let yo = people().into_iter().find(|p| p.uid == me())?;
    let d = shore().join(&yo.user);
    if !d.exists() && fs::create_dir(&d).is_ok() {
        let _ = fs::set_permissions(&d, fs::Permissions::from_mode(0o1733));
    }
    mailbox(&yo)
}

fn list_people() -> Result<V> {
    let _ = my_mailbox();
    fs::create_dir_all(mine()?)?; // the desktop watches them: both must exist
    let l: Vec<V> = people()
        .iter()
        .filter(|p| p.uid != me() && (1000..60000).contains(&p.uid) && mailbox(p).is_some())
        .map(|p| json!({"user": p.user, "name": p.name}))
        .collect();
    let mi = people().into_iter().find(|p| p.uid == me());
    Ok(json!({"people": l, "me": mi.map_or(String::new(), |p| p.name)}))
}

/// `{to: "me" | "file" | PERSON, text, paper, photo: path, opens: ms}`
fn toss() -> Result<V> {
    let mut s = String::new();
    std::io::stdin().take(200_000).read_to_string(&mut s)?;
    let o: V = serde_json::from_str(&s)?;
    let photo = match o["photo"].as_str().filter(|f| !f.is_empty()) {
        Some(f) => {
            let d = tempfile::tempdir()?;
            let j = d.path().join("f.jpg");
            errand::small_photo(Path::new(f), &j, 1600)
                .with_context(|| t("I can't fit that photo in the bottle").to_string())?;
            B64.encode(fs::read(j)?)
        }
        None => String::new(),
    };
    let mi = people().into_iter().find(|p| p.uid == me());
    let c = clean(&json!({
        "bottle": 1, "from": o["signature"].as_str().filter(|f| !f.trim().is_empty()).map(str::to_string).or(mi.map(|p| p.name)).unwrap_or_default(),
        "text": o["text"], "paper": o["paper"], "opens": o["opens"], "photo": photo, "surprise": o["surprise"],
    }))?;
    let bytes = serde_json::to_vec(&c)?;
    ensure!(
        bytes.len() as u64 <= WEIGHT,
        t("That photo is too big for the bottle")
    );
    match o["to"].as_str().unwrap_or_default() {
        "me" => {
            saves(c, Some(me()), false)?;
            Ok(json!({"a": "me"}))
        }
        "file" => {
            let d = std::process::Command::new("xdg-user-dir")
                .arg("DESKTOP")
                .output()
                .ok()
                .map(|r| PathBuf::from(String::from_utf8_lossy(&r.stdout).trim()))
                .filter(|d| d.is_dir())
                .map_or_else(house, Ok)?;
            let a = free(&d.join(format!("{}.bottle", t("Letter"))));
            fs::write(&a, bytes)?;
            Ok(json!({"a": "file", "file": a}))
        }
        u => {
            let p = people()
                .into_iter()
                .find(|p| p.user == u)
                .context(t("I don't know that person on this computer"))?;
            let d = mailbox(&p).context(t(
                "They can't get bottles yet: they need to sign in to NakarOS once",
            ))?;
            let a = d.join(format!("{}.bottle", chance()?));
            let mut f = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(&a)
                .with_context(|| t("I couldn't throw it into the sea").to_string())?;
            f.write_all(&bytes)?;
            // complete, and then she can read it
            f.set_permissions(fs::Permissions::from_mode(0o644))?;
            Ok(json!({"a": p.name}))
        }
    }
}

/// Collects whatever has washed ashore and reports what is still unopened.
fn collect() -> Result<V> {
    if let Some(d) = my_mailbox() {
        for e in fs::read_dir(&d)?.flatten() {
            let p = e.path();
            let Ok(m) = p.symlink_metadata() else {
                continue;
            };
            if m.mode() & 0o004 == 0 && m.uid() != me() {
                continue; // still being written
            }
            if let Ok(c) = reads(&p) {
                saves(c, Some(m.uid()), false)?;
            }
            let _ = fs::remove_file(&p);
        }
    }
    let l = all()?;
    let today = now();
    let summary = |c: &V| json!({"id": c["id"], "from": c["from"], "mine": c["mine"] == true, "opens": c["opens"], "date": c["date"]});
    Ok(json!({
        "fresh": l.iter().filter(|c| c["read"] != true && c["opens"].as_u64().unwrap_or(0) <= today).map(summary).collect::<Vec<_>>(),
        "next": l.iter().filter(|c| c["read"] != true).filter_map(|c| c["opens"].as_u64()).filter(|a| *a > today).min(),
    }))
}

fn all() -> Result<Vec<V>> {
    let mut v: Vec<V> = fs::read_dir(mine()?)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "json"))
        .filter_map(|e| serde_json::from_slice(&fs::read(e.path()).ok()?).ok())
        .collect();
    v.sort_by_key(|c| std::cmp::Reverse(c["opens"].as_u64().max(c["date"].as_u64())));
    Ok(v)
}

/// The photo is placed loose beside it so it can be shown.
fn with_photo(mut c: V) -> Result<V> {
    let f = c["photo"].as_str().unwrap_or_default().to_string();
    c["photo"] = json!("");
    if !f.is_empty() {
        let a = mine()?.join(format!("{}.jpg", c["id"].as_str().unwrap_or_default()));
        if !a.exists() {
            writes(&a, &B64.decode(f)?)?;
        }
        c["photo"] = json!(a);
    }
    Ok(c)
}

fn path(id: &str) -> Result<PathBuf> {
    ensure!(id_good(id), t("That letter is gone"));
    let p = mine()?.join(format!("{id}.json"));
    ensure!(p.is_file(), t("That letter is gone"));
    Ok(p)
}

pub fn main(args: &[String]) -> i32 {
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    answers((|| match a.as_slice() {
        ["people"] => list_people(),
        ["send"] => toss(),
        ["collect"] => collect(),
        ["list"] => {
            let today = now();
            let l: Vec<V> = all()?
                .into_iter()
                .map(|c| {
                    let closed = c["opens"].as_u64().unwrap_or(0) > today;
                    // for one that is not due yet, only when it arrives and whether it is from herself is disclosed
                    let text: String = if closed { String::new() } else { c["text"].as_str().unwrap_or_default().chars().take(90).collect() };
                    json!({"id": c["id"], "from": c["from"], "mine": c["mine"] == true, "paper": c["paper"], "date": c["date"], "opens": if c["surprise"] == true { json!(0) } else { c["opens"].clone() }, "surprise": c["surprise"] == true, "read": c["read"] == true, "closed": closed, "text": text, "photo": c["photo"].as_str().is_some_and(|f| !f.is_empty())})
                })
                .filter(|c| c["closed"] != true || c["mine"] == true)
                .collect();
            Ok(json!({"letters": l}))
        }
        ["read", id] => {
            let p = path(id)?;
            let mut c: V = serde_json::from_slice(&fs::read(&p)?)?;
            ensure!(
                c["opens"].as_u64().unwrap_or(0) <= now(),
                t("It can't be opened yet")
            );
            if c["read"] != true {
                c["read"] = json!(true);
                writes(&p, &serde_json::to_vec(&c)?)?;
            }
            Ok(json!({"letter": with_photo(c)?}))
        }
        ["discard", id] => {
            let p = path(id)?;
            fs::remove_file(&p)?;
            let _ = fs::remove_file(p.with_extension("jpg"));
            Ok(json!({}))
        }
        ["open", file] => {
            let file = file.strip_prefix("file://").unwrap_or(file);
            let c = saves(reads(Path::new(file))?, None, false)?;
            Ok(json!({"id": c["id"]}))
        }
        _ => bail!(
            "Usage: nakar bottle people | send <JSON | collect | list | read ID | discard ID | open FILE"
        ), // untranslated
    })())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_outside_only_the_expected_gets_in() {
        let c = clean(&json!({"bottle": 1, "id": "../../etc", "from": "Ana\nLuis", "text": "hello\u{7}\nadiós", "paper": "odd", "spare": 1})).unwrap();
        assert!(id_good(c["id"].as_str().unwrap()));
        assert_eq!(
            (c["from"].as_str(), c["text"].as_str(), c["paper"].as_str()),
            (Some("Ana Luis"), Some("hello\nadiós"), Some("sand"))
        );
        assert!(c.get("spare").is_none());
        for bad in [
            json!({"text": "hello"}),
            json!({"bottle": 1, "text": "  "}),
            json!({"bottle": 1, "text": "x", "photo": "AAAA"}),
            json!({"bottle": 1, "text": "x", "photo": "%%"}),
        ] {
            assert!(clean(&bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn no_links_nor_huge_files() {
        let d = tempfile::tempdir().unwrap();
        let p = |n: &str| d.path().join(n);
        fs::write(p("ok"), r#"{"bottle":1,"text":"hello"}"#).unwrap();
        assert!(reads(&p("ok")).is_ok());
        std::os::unix::fs::symlink(p("ok"), p("link")).unwrap();
        assert!(reads(&p("link")).is_err());
        fs::write(p("bad"), "hello").unwrap();
        assert!(reads(&p("bad")).is_err());
        fs::File::create(p("huge"))
            .unwrap()
            .set_len(WEIGHT * 2)
            .unwrap();
        assert!(reads(&p("huge")).is_err());
    }
}

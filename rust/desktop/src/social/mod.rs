//! Social: what is done with friends. Today, sharing what the desktop wears: `nakar desktop social list|join|invite|share|get|listen|…`.
//!
//! Everything goes through a small cloud (`cloud/social`), so it works even if the other computer is off, but it leaves this one already shut:
//! the cloud keeps pieces and letters it can't read. One comes in with
//! Google or GitHub and a PIN (`door`), and somebody who is already in accepts them.
//! `keys` says who one is, `cloud` is the way there, `pieces` cuts the themes and `listen` is what stays on for what arrives.
mod cloud;
mod door;
mod keys;
mod listen;
mod pieces;

use crate::{
    creator::id_valid,
    gallery::{self, described, mine, photos},
    pack::{self, Kind},
    themes::{config_dir, read_theme, write_atomic},
};
use anyhow::{Context, Result, anyhow, bail, ensure};
use cloud::{Cloud, No};
use keys::{Content, Invitation, Me, from64, hex, short, to64};
use nakar_language::{t, tr};
use serde::{Deserialize, Serialize};
use serde_json::{Value as V, json};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    fs,
    io::{Read, Seek, SeekFrom, Write},
    os::unix::fs::{DirBuilderExt, PermissionsExt},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
};

/// Past this it does not fit in what the cloud gives to each one
const MOST: u64 = 600 << 20;
/// How many pieces travel at once
const AT_ONCE: usize = 4;

pub(super) fn valid_person(n: &str) -> Result<String> {
    let n = n.trim();
    ensure!(
        (1..=40).contains(&n.chars().count()) && !n.chars().any(char::is_control),
        t("Write a name of up to 40 characters")
    );
    Ok(n.to_string())
}
fn home() -> PathBuf {
    config_dir().join("nakar/social")
}
fn kept(id: &str) -> PathBuf {
    gallery::cache("social").join(id)
}

// ── what this computer remembers ──

/// How far things have gone with somebody.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
enum Bond {
    /// They came with my code and wait for my yes
    Asks,
    /// I came with their code and wait for theirs
    Waiting,
    Friend,
    /// They took me out
    Gone,
}
#[derive(Serialize, Deserialize, Clone)]
struct Friend {
    name: String,
    /// The one others look for: `@ana`
    #[serde(default)]
    user: String,
    bond: Bond,
    /// Their new versions come in on their own
    #[serde(default)]
    auto: bool,
}
#[derive(Serialize, Deserialize, Clone)]
struct Share {
    post: String,
    key: String,
    kind: String,
    id: String,
    version: u64,
    sum: String,
    to: Vec<String>,
}
#[derive(Serialize, Deserialize, Default, Clone)]
struct State {
    name: String,
    #[serde(default)]
    user: String,
    #[serde(default)]
    friends: BTreeMap<String, Friend>,
    #[serde(default)]
    shares: Vec<Share>,
    /// The tickets of the invitations that have not been used, until when
    #[serde(default)]
    invites: Vec<(String, u64)>,
}
impl State {
    fn read() -> Self {
        fs::read(home().join("state.json"))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }
    /// From how it is called in this computer to who it is.
    fn who(&self, id: &str) -> Result<(String, Friend)> {
        self.friends
            .iter()
            .find(|(w, _)| short(w) == id)
            .map(|(w, f)| (w.clone(), f.clone()))
            .context(t("That friend is no longer here"))
    }
}
fn private(p: &Path, b: &[u8]) -> Result<()> {
    write_atomic(p, b)?;
    Ok(fs::set_permissions(p, fs::Permissions::from_mode(0o600))?)
}
fn make_home() -> Result<()> {
    if !home().is_dir() {
        fs::create_dir_all(config_dir().join("nakar"))?;
        fs::DirBuilder::new().mode(0o700).create(home())?;
    }
    Ok(())
}
/// Changes what is remembered. The app and what listens can do it at the same time, one after the other.
fn change<T>(with: impl FnOnce(&mut State) -> T) -> Result<T> {
    make_home()?;
    let lock = fs::File::create(home().join("lock"))?;
    rustix::fs::flock(&lock, rustix::fs::FlockOperation::LockExclusive)?;
    let mut s = State::read();
    let r = with(&mut s);
    private(
        &home().join("state.json"),
        serde_json::to_string(&s)?.as_bytes(),
    )?;
    Ok(r)
}
/// A copy of what is remembered, shut for oneself: with the twelve words, another computer picks up where this one left off.
fn back_up(me: &Me, cloud: &Cloud) {
    let save = || -> Result<()> {
        let b = keys::shut(&me.own(), "vault", &serde_json::to_vec(&State::read())?)?;
        cloud.ask("PUT", "vault", Some(&json!({"body": to64(&b)})))?;
        Ok(())
    };
    // The next change takes it again
    let _ = save();
}
fn me() -> Option<Arc<Me>> {
    let b = fs::read(home().join("key")).ok()?;
    Some(Arc::new(Me::new(b.try_into().ok()?)))
}
fn inside() -> Result<(Arc<Me>, Cloud)> {
    let me = me().context(t("First, sign in"))?;
    let cloud = Cloud::new(me.clone());
    Ok((me, cloud))
}
/// What listens starts on its own when signing in; the first time, now.
fn wake() {
    let _ = Command::new("systemctl")
        .args(["--user", "--no-block", "restart", "nakar-social.service"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}
/// Tells the open window that something has changed.
fn ring() {
    let _ = fs::create_dir_all(gallery::cache("social"));
    let _ = write_atomic(
        &gallery::cache("social").join("news"),
        format!("{:?}", std::time::SystemTime::now()).as_bytes(),
    );
}

// ── coming in, inviting and leaving ──

/// Which of one's computers this is.
fn seat() -> String {
    fs::read_to_string(home().join("seat")).unwrap_or_default()
}
/// From now on it is this one.
fn sit(me: &Me) -> Result<()> {
    make_home()?;
    private(&home().join("seat"), hex(&keys::random::<32>()?).as_bytes())?;
    Cloud::new(Arc::new(Me::new(*me.entropy()))).ask("PUT", "seat", Some(&json!({})))?;
    Ok(())
}

fn begin(me: &Me, state: State) -> Result<()> {
    make_home()?;
    change(|s| *s = state)?;
    sit(me)?;
    private(&home().join("key"), me.entropy())?;
    back_up(me, &Cloud::new(Arc::new(Me::new(*me.entropy()))));
    wake();
    // The window looks at this file from the moment one is in
    ring();
    Ok(())
}
/// Who starts the circle, with nobody to accept them.
fn found(root: &str) -> Result<V> {
    inside()?
        .1
        .ask_with("POST", "found", &[("nakar-root", root)], Some(&json!({})))?;
    Ok(json!({"ok": true}))
}
fn proof(token: &[u8], who: &str) -> String {
    hex(&keys::sha(&[token, who.as_bytes()].concat()))
}
/// Asks somebody to be friends: by their username, or with the code they sent.
fn join(whom: &str) -> Result<V> {
    let (me, cloud) = inside()?;
    let whom = whom.trim();
    let state = State::read();
    let mut hello = json!({"name": state.name, "user": state.user});
    let (who, token, friend) = if whom.starts_with(keys::CODE) {
        let it = Invitation::read(whom)?;
        hello["proof"] = json!(proof(&it.token, &me.id()));
        let token = json!(hex(&keys::sha(&it.token)));
        (it.who, token, (it.name, String::new()))
    } else {
        let user = whom.trim_start_matches('@').to_lowercase();
        let fine = !user.is_empty() && user.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
        ensure!(fine, No::Said("nobody".into()));
        let v = cloud.ask("GET", &format!("people/{user}"), None)?;
        let who = v["id"].as_str().filter(|w| keys::person(w).is_some());
        let who = who.context(No::Said("nobody".into()))?.to_string();
        (who, V::Null, (user.clone(), user))
    };
    ensure!(me.id() != who, t("That’s you. Ask your friend for theirs"));
    let old = state.friends.get(&who).map(|f| f.bond);
    ensure!(old != Some(Bond::Friend), t("You’re already friends"));
    if old == Some(Bond::Asks) {
        // They had already asked: both want to
        return welcome(&short(&who));
    }
    let hello = keys::shut(&me.with(&who)?, "knock", hello.to_string().as_bytes())?;
    cloud.ask(
        "POST",
        &format!("knock/{who}"),
        Some(&json!({"token": token, "hello": to64(&hello)})),
    )?;
    let name = friend.0.clone();
    change(|s| {
        s.friends.insert(
            who,
            Friend {
                name: friend.0,
                user: friend.1,
                bond: Bond::Waiting,
                auto: false,
            },
        );
    })?;
    back_up(&me, &cloud);
    Ok(json!({"ok": true, "name": name}))
}
/// The same person on another computer.
fn restored(me: Arc<Me>, user: Option<&str>) -> Result<V> {
    let v = match Cloud::new(me.clone()).ask("GET", "vault", None) {
        Err(No::Said(s)) if s == "unknown" => bail!(t("There is nobody with those words")),
        // The place is still of the computer before: it is taken first
        Err(No::Said(s)) if s == "seat" => {
            sit(&me)?;
            Cloud::new(me.clone()).ask("GET", "vault", None)?
        }
        r => r?,
    };
    let state = match v["body"].as_str() {
        Some(b) => from64(b)
            .and_then(|b| keys::open(&me.own(), "vault", &b).ok())
            .and_then(|b| serde_json::from_slice::<State>(&b).ok())
            .context(t("It couldn’t be done. Try again"))?,
        // They came in and never got to keep anything
        None => State {
            name: user.unwrap_or("NakarOS").into(),
            user: user.unwrap_or("").into(),
            ..State::default()
        },
    };
    let name = state.name.clone();
    begin(&me, state)?;
    Ok(json!({"ok": true, "name": name}))
}
/// Deletes the account from the cloud, with everything in it, and leaves. What each one already got stays with them.
fn erase() -> Result<V> {
    let (_, cloud) = inside()?;
    for (who, f) in State::read().friends {
        if f.bond == Bond::Friend {
            // So they find out; without it they do too, the next time they look
            let _ = cloud.say(&who, "bye", &json!({}));
        }
    }
    cloud.ask("DELETE", "account", None)?;
    leave()
}
/// Lets what a friend shares come in on its own, or not. If something of theirs includes code, only with `code`, as when getting it.
fn auto(id: &str, on: bool, code: bool) -> Result<V> {
    let who = State::read().who(id)?.0;
    ensure!(
        !on || code || !items(id).iter().any(|x| x["code"] == true),
        t("Something they share includes code. Turn it on from Themes › Social")
    );
    change(|s| {
        if let Some(f) = s.friends.get_mut(&who) {
            f.auto = on;
        }
    })?;
    Ok(json!({"ok": true}))
}
/// What is known of what a friend shares.
fn items(id: &str) -> Vec<V> {
    crate::widgets::read_json(&kept(id).join("items.json"))
        .and_then(|v| v["items"].as_array().cloned())
        .unwrap_or_default()
}
/// Leaves this computer. What was got stays; the friends too, for when one comes in again.
fn leave() -> Result<V> {
    let _ = Command::new("systemctl")
        .args(["--user", "stop", "nakar-social.service"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    for d in [home(), gallery::cache("social")] {
        if d.is_dir() {
            fs::remove_dir_all(d)?;
        }
    }
    Ok(json!({"ok": true}))
}
fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}
fn invite() -> Result<V> {
    let (me, cloud) = inside()?;
    let token: [u8; 16] = keys::random()?;
    cloud.ask(
        "PUT",
        "invites",
        Some(&json!({"token": hex(&keys::sha(&token))})),
    )?;
    let name = change(|s| {
        s.invites.retain(|i| i.1 > now());
        s.invites.push((to64(&token), now() + 86_400));
        s.name.clone()
    })?;
    let code = Invitation {
        who: me.id(),
        token,
        name,
    }
    .code()?;
    Ok(json!({"ok": true, "code": code}))
}
fn welcome(id: &str) -> Result<V> {
    let (me, cloud) = inside()?;
    let (who, f) = State::read().who(id)?;
    ensure!(f.bond == Bond::Asks, t("You’re already friends"));
    cloud.ask("PUT", &format!("friends/{who}"), Some(&json!({})))?;
    cloud.say(
        &who,
        "welcome",
        &json!({"name": State::read().name, "user": State::read().user}),
    )?;
    change(|s| {
        if let Some(f) = s.friends.get_mut(&who) {
            f.bond = Bond::Friend;
        }
    })?;
    back_up(&me, &cloud);
    Ok(json!({"ok": true, "name": f.name}))
}
/// Takes somebody out: they stop seeing what is mine and I stop seeing what is theirs.
fn remove(id: &str) -> Result<V> {
    let (me, cloud) = inside()?;
    let (who, f) = State::read().who(id)?;
    if f.bond == Bond::Friend {
        // Letting them know is a courtesy; closing the door is not
        let _ = cloud.say(&who, "bye", &json!({}));
    }
    cloud.ask("DELETE", &format!("friends/{who}"), None)?;
    change(|s| {
        s.friends.remove(&who);
        for x in &mut s.shares {
            x.to.retain(|t| *t != who);
        }
    })?;
    let _ = fs::remove_dir_all(kept(id));
    back_up(&me, &cloud);
    Ok(json!({"ok": true}))
}

/// What the mascot of a friend can be asked to do.
const GESTURES: &[&str] = &["greet", "heart", "party", "trick"];
/// Asks the mascot of a friend to do something: it comes out there and says who sends it.
fn play(id: &str, gesture: &str) -> Result<V> {
    let (_, cloud) = inside()?;
    let (who, f) = State::read().who(id)?;
    ensure!(
        f.bond == Bond::Friend,
        tr!("{name} has to accept you first", name = f.name)
    );
    cloud.say(&who, "play", &json!({"gesture": gesture}))?;
    Ok(json!({"ok": true, "name": f.name}))
}

// ── what they share with me ──

/// One version of something as whoever shared it tells it, if it makes sense.
fn told(content: &Content, body: &str) -> Option<V> {
    let raw = keys::open(&content.letter(), "post", &from64(body)?).ok()?;
    let mut x: V = serde_json::from_slice(&raw).ok()?;
    let name = |v: &V| {
        v.as_str()
            .filter(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
            .map(String::from)
    };
    let day = name(&x["preview"])?;
    x["preview"] = json!(format!("{day}.jpg"));
    x["previewNight"] = name(&x["previewNight"]).map_or(V::Null, |n| json!(format!("{n}.jpg")));
    let fine = x["api"] == 1
        && described(&x)
        && x["size"].as_u64() <= Some(MOST)
        && x["pieces"].as_array().is_some_and(|l| {
            !l.is_empty() && l.len() <= 5000 && l.iter().all(|p| name(p).is_some())
        });
    fine.then_some(x)
}
fn versions(content: &Content, post: &V) -> Vec<V> {
    let l = post["versions"].as_array().into_iter().flatten();
    l.filter_map(|v| {
        let mut x = told(content, v["body"].as_str()?)?;
        x["time"] = v["time"].clone();
        Some(x)
    })
    .collect()
}
/// Everything that friend shares with me: for each thing, its key and its versions, the latest first.
fn shared(me: &Me, cloud: &Cloud, who: &str) -> Result<Vec<(Content, Vec<V>)>, No> {
    let v = cloud.ask("GET", &format!("posts/{who}"), None)?;
    let between = me.with(who).map_err(|_| No::Said("shape".into()))?;
    let l = v["posts"].as_array().into_iter().flatten();
    Ok(l.filter_map(|p| {
        let key = keys::open(&between, "key", &from64(p["key"].as_str()?)?).ok()?;
        let content = Content::new(key.try_into().ok()?);
        let versions = versions(&content, p);
        (!versions.is_empty()).then_some((content, versions))
    })
    .collect())
}
/// Brings up to date what is known of a friend.
fn refresh(me: &Me, cloud: &Cloud, who: &str) -> Result<(), No> {
    note(cloud, &short(who), &shared(me, cloud, who)?)
}
/// Leaves written what somebody shares, with its photos, to show it without asking again.
fn note(cloud: &Cloud, id: &str, all: &[(Content, Vec<V>)]) -> Result<(), No> {
    let save = || -> Result<()> {
        let at = kept(id);
        let dir = at.join("previews");
        fs::create_dir_all(&dir)?;
        let (mut l, mut keep) = (vec![], HashSet::new());
        for (content, versions) in all.iter().take(300) {
            let mut x = versions[0].clone();
            for (_, from, to) in photos(&x, &dir) {
                let name = from.trim_end_matches(".jpg");
                // One that does not arrive does not take the others with it
                if !to.is_file()
                    && let Ok(b) = piece(cloud, content, name)
                {
                    write_atomic(&to, &b)?;
                }
                keep.insert(to);
            }
            if let Some(o) = x.as_object_mut() {
                o.remove("pieces");
            }
            x["versions"] = versions
                .iter()
                .map(|v| json!({"version": v["version"], "notes": v["notes"], "time": v["time"], "code": v["code"]}))
                .collect();
            l.push(x);
        }
        for e in fs::read_dir(&dir)?.flatten() {
            if !keep.contains(&e.path()) {
                let _ = fs::remove_file(e.path());
            }
        }
        write_atomic(
            &at.join("items.json"),
            json!({"items": l}).to_string().as_bytes(),
        )
    };
    save().map_err(|_| No::Said("try".into()))
}
fn piece(cloud: &Cloud, content: &Content, name: &str) -> Result<Vec<u8>> {
    content.open(&unhex(name)?, &cloud.piece(name)?, pieces::MOST)
}
fn unhex(s: &str) -> Result<[u8; 32]> {
    let mut b = [0; 32];
    ensure!(s.len() == 64 && s.is_ascii(), "name");
    for (i, x) in b.iter_mut().enumerate() {
        *x = u8::from_str_radix(&s[2 * i..2 * i + 2], 16)?;
    }
    Ok(b)
}
/// Says how it is going, one line at a time, for the window to show.
struct Going {
    done: AtomicU64,
    all: u64,
    last: Mutex<u64>,
}
impl Going {
    fn new(all: usize) -> Self {
        Self {
            done: AtomicU64::new(0),
            all: all as u64,
            last: Mutex::new(0),
        }
    }
    fn one(&self) {
        let n = (self.done.fetch_add(1, Ordering::Relaxed) + 1) * 100 / self.all.max(1);
        if let Ok(mut last) = self.last.lock()
            && n > *last
        {
            *last = n;
            println!("{}", json!({"progress": n}));
        }
    }
}
/// Does `with` with each one, several at once. The first one that fails stops the rest.
fn together<T: Send>(
    l: impl Iterator<Item = T> + Send,
    with: impl Fn(T) -> Result<()> + Sync,
) -> Result<()> {
    let (l, failed) = (Mutex::new(l), Mutex::new(None));
    std::thread::scope(|s| {
        for _ in 0..AT_ONCE {
            s.spawn(|| {
                loop {
                    if failed.lock().is_ok_and(|f| f.is_some()) {
                        return;
                    }
                    let Some(x) = l.lock().ok().and_then(|mut l| l.next()) else {
                        return;
                    };
                    if let Err(e) = with(x)
                        && let Ok(mut f) = failed.lock()
                    {
                        f.get_or_insert(e);
                        return;
                    }
                }
            });
        }
    });
    failed.into_inner().ok().flatten().map_or(Ok(()), Err)
}
/// Brings one version, the latest unless said. If it includes code and what is here does not, only with `code`: somebody has to have said yes to that,
/// whoever asks for it. What did not include it can't start to in silence.
fn get(id: &str, kind: Kind, what: &str, version: Option<u64>, code: bool) -> Result<V> {
    let (me, cloud) = inside()?;
    let (who, _) = State::read().who(id)?;
    let all = shared(&me, &cloud, &who)?;
    let (content, x) = all
        .iter()
        .find_map(|(c, l)| {
            let x = l
                .iter()
                .find(|x| version.is_none_or(|v| x["version"].as_u64() == Some(v)))?;
            (x["kind"] == kind.name() && x["id"] == what).then_some((c, x))
        })
        .context(t("Your friend no longer shares it"))?;
    let had = mine(Some(id))
        .into_iter()
        .find(|h| h.0 == kind && h.1 == what);
    ensure!(
        code || x["code"] != true || had.as_ref().is_some_and(|h| h.4),
        t("It includes code. Get it from Themes › Social, where you can look at it first")
    );
    let have = had.map(|h| h.3);
    let done = bring(&cloud, content, x, kind, have.as_deref(), |f| {
        gallery::receive(kind, x, f, Some(id))
    })?;
    let using = kind == Kind::Theme
        && have.as_ref().is_some_and(|h| {
            crate::gallery::theme_folder().is_some_and(|f| f == kind.dir().join(h))
        });
    if using {
        wear(&done);
    }
    ring();
    Ok(done)
}
/// Brings the pieces of one version and puts them together in a file, for `then` to open it.
fn bring(
    cloud: &Cloud,
    content: &Content,
    x: &V,
    kind: Kind,
    have: Option<&str>,
    then: impl FnOnce(&Path) -> Result<V>,
) -> Result<V> {
    let size = x["size"].as_u64().unwrap_or(0);
    let names: Vec<&str> = x["pieces"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(V::as_str)
        .collect();
    let base = gallery::cache("social");
    fs::create_dir_all(&base)?;
    let work = tempfile::Builder::new().prefix(".get-").tempdir_in(&base)?;

    // What the version I have already brings is not brought again
    let mut here: HashMap<String, (u64, usize)> = HashMap::new();
    let before = work.path().join("before");
    if let Some(h) = have {
        let what = x["id"].as_str().unwrap_or("");
        pieces::whole(kind, &gallery::own_dir(kind, h)?, what, &before)?;
        pieces::cut(&before, |p, at| {
            here.insert(hex(&content.name(&p)?), (at, p.len()));
            Ok(())
        })?;
    }
    // What arrives stays until everything does: if it is cut off, it goes on from there
    let part = base.join("part");
    fs::create_dir_all(&part)?;
    forgotten(&part);
    let missing: HashSet<&str> = names
        .iter()
        .copied()
        .filter(|n| !here.contains_key(*n))
        .collect();
    let going = Going::new(missing.len());
    let whole = || -> Result<V> {
        // Shut, a piece only grows by a little: past this, it is not the size it says
        let (most, brought) = (size + 100 * missing.len() as u64, AtomicU64::new(0));
        let wrong = || anyhow!(t("It’s larger than your friend says, so it wasn’t opened"));
        together(missing.iter(), |n| {
            let at = part.join(n);
            let long = if at.is_file() {
                fs::metadata(&at)?.len()
            } else {
                let b = cloud.piece(n)?;
                ensure!(
                    brought.load(Ordering::Relaxed) + b.len() as u64 <= most,
                    wrong()
                );
                write_atomic(&at, &b)?;
                b.len() as u64
            };
            ensure!(
                brought.fetch_add(long, Ordering::Relaxed) + long <= most,
                wrong()
            );
            going.one();
            Ok(())
        })?;
        let file = work.path().join("it.tar");
        let mut out = fs::File::create(&file)?;
        let mut old = have
            .is_some()
            .then(|| fs::File::open(&before))
            .transpose()?;
        let mut left = size;
        for n in &names {
            if let (Some((at, long)), Some(old)) = (here.get(*n), old.as_mut()) {
                left = left.checked_sub(*long as u64).ok_or_else(wrong)?;
                old.seek(SeekFrom::Start(*at))?;
                std::io::copy(&mut old.take(*long as u64), &mut out)?;
            } else {
                let b = content.open(&unhex(n)?, &fs::read(part.join(n))?, pieces::MOST)?;
                left = left.checked_sub(b.len() as u64).ok_or_else(wrong)?;
                out.write_all(&b)?;
            }
        }
        out.flush()?;
        drop(old);
        then(&file)
    };
    let done = whole();
    // Only what a bad connection cut off waits for the next time
    if !matches!(&done, Err(e) if e.is::<No>()) {
        for n in &missing {
            let _ = fs::remove_file(part.join(n));
        }
    }
    done
}

// ── what I share and is not on this computer: after reinstalling, or on another one ──

/// Where what I share is noted, next to what each friend does.
const OWN: &str = "own";
/// What I share, as it is in the cloud: for each thing, its key and its versions, the latest first.
fn given(me: &Me, cloud: &Cloud) -> Result<Vec<(Content, Vec<V>)>, No> {
    let v = cloud.ask("GET", &format!("posts/{}", me.id()), None)?;
    let shares = State::read().shares;
    let l = v["posts"].as_array().into_iter().flatten();
    Ok(l.filter_map(|p| {
        let s = shares.iter().find(|s| p["post"] == s.post.as_str())?;
        let key = from64(&s.key)?;
        let content = Content::new(key.try_into().ok()?);
        let versions = versions(&content, p);
        (!versions.is_empty()).then_some((content, versions))
    })
    .collect())
}
fn is_here(kind: &str, id: &str) -> bool {
    Kind::of(kind).is_some_and(|k| gallery::own_dir(k, id).is_ok())
}
/// What I share and is not here, with what is known of it.
fn lost() -> Vec<V> {
    let shares = State::read().shares;
    let mut l = items(OWN);
    l.retain(|x| {
        let (k, id) = (x["kind"].as_str().unwrap_or(""), &x["id"]);
        shares.iter().any(|s| s.kind == k && *id == s.id.as_str())
            && !is_here(k, id.as_str().unwrap_or(""))
    });
    gallery::dress(&mut l, &kept(OWN).join("previews"), &[]);
    l
}
/// Brings back something I share, the latest version unless said. It is mine as before, with the same name: sharing it again is not a new version.
fn recover(kind: Kind, what: &str, version: Option<u64>) -> Result<V> {
    let (me, cloud) = inside()?;
    ensure!(
        !kind.dir().join(what).exists(),
        t("It’s already on this computer")
    );
    let all = given(&me, &cloud)?;
    let (content, x) = all
        .iter()
        .find_map(|(c, l)| {
            let x = l
                .iter()
                .find(|x| version.is_none_or(|v| x["version"].as_u64() == Some(v)))?;
            (x["kind"] == kind.name() && x["id"] == what).then_some((c, x))
        })
        .context(t("You no longer share it"))?;
    let done = bring(&cloud, content, x, kind, None, |f| {
        gallery::back(kind, x, f)
    })?;
    ring();
    Ok(done)
}
/// What was left halfway and nobody came back for in a week.
fn forgotten(part: &Path) {
    for e in fs::read_dir(part).into_iter().flatten().flatten() {
        let old = e.metadata().and_then(|m| m.modified()).is_ok_and(|m| {
            m.elapsed()
                .is_ok_and(|e| e > std::time::Duration::from_secs(7 * 86_400))
        });
        if old {
            let _ = fs::remove_file(e.path());
        }
    }
}
/// The theme in use has just changed underneath: the desktop puts it on again.
fn wear(it: &V) {
    if let (Some(p), Ok(bin)) = (
        it["path"].as_str(),
        std::env::var_os("NAKAR_BIN").map_or_else(std::env::current_exe, |b| Ok(b.into())),
    ) {
        let _ = Command::new(bin)
            .args(["desktop", "themes", "apply", p])
            .stdout(Stdio::null())
            .status();
    }
}

// ── what I share ──

/// A photo small enough to travel with what is told.
fn small(f: &Path) -> Option<Vec<u8>> {
    let i = image::open(f).ok()?.thumbnail(1280, 1280).to_rgb8();
    let mut out = std::io::Cursor::new(vec![]);
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 82)
        .encode_image(&i)
        .ok()?;
    Some(out.into_inner())
}
/// What something of mine says of itself, and its photos by day and by night.
fn card(kind: Kind, d: &Path, v: &V) -> Result<(V, [Option<Vec<u8>>; 2])> {
    let local = |s: &str| Some(PathBuf::from(s.strip_prefix("file://")?));
    let own = |k: &str| v[k].as_str().map(|f| d.join(f));
    let (mut x, day, night) = match kind {
        Kind::Theme => {
            let t = read_theme(d).context(t("Couldn't read theme.json"))?;
            let mut x = json!({});
            for k in ["angular", "radius", "hasDark", "lightColors", "darkColors"] {
                x[k] = t[k].clone();
            }
            let photo = |k: &str| t[k].as_str().and_then(local);
            let night = photo("wallpaperNight").filter(|n| Some(n) != photo("wallpaper").as_ref());
            (x, photo("wallpaper"), night)
        }
        Kind::Wallpaper => (json!({}), own("day"), own("night")),
        Kind::Lock => (
            json!({"style": {"clock": v["clock"], "veil": v["veil"], "card": v["card"]}}),
            own("day"),
            own("night"),
        ),
    };
    for k in ["name", "author", "about"] {
        x[k] = json!(v[k].as_str().unwrap_or(""));
    }
    // A lock screen without its own photo is seen over the wallpaper of NakarOS
    let plain = crate::data()?.join("themes/tide/wallpapers/silk.jpg");
    let day = day
        .as_deref()
        .and_then(small)
        .or_else(|| small(&plain))
        .context(t("That image can’t be opened"))?;
    Ok((x, [Some(day), night.as_deref().and_then(small)]))
}
/// Shares something with those friends and with nobody else; with none, it stays up there ready for when there is somebody. If it has changed since the last time, it is a new version and they are told.
fn share(kind: Kind, id: &str, to: &[&str], notes: &str) -> Result<V> {
    let (me, cloud) = inside()?;
    let state = State::read();
    let to: Vec<String> = to
        .iter()
        .map(|t| state.who(t).map(|w| w.0))
        .collect::<Result<_>>()?;
    let old = state
        .shares
        .iter()
        .find(|s| s.kind == kind.name() && s.id == id)
        .cloned();
    let d = gallery::own_dir(kind, id)?;
    let v = kind.read(&d)?;
    ensure!(
        v["gallery"]["id"].is_null(),
        t("It’s someone else’s. Tell your friends where you got it")
    );
    ensure!(
        notes.chars().count() <= 500,
        t("Describe what’s new in up to 500 characters")
    );
    gallery::bare(kind, &d)?;
    let base = gallery::cache("social");
    fs::create_dir_all(&base)?;
    let work = tempfile::Builder::new()
        .prefix(".share-")
        .tempdir_in(&base)?;
    let f = work.path().join("it.tar");
    pieces::whole(kind, &d, id, &f)?;
    let (size, sum) = (fs::metadata(&f)?.len(), pack::sum(&f)?);
    ensure!(size <= MOST, t("The theme is too big"));
    let key: [u8; 32] = match &old {
        Some(o) => from64(&o.key).context("key")?.as_slice().try_into()?,
        None => keys::random()?,
    };
    let post = match &old {
        Some(o) => o.post.clone(),
        None => hex(&keys::random::<16>()?),
    };
    let content = Content::new(key);
    let fresh = old.as_ref().is_none_or(|o| o.sum != sum);
    let version = old.as_ref().map_or(0, |o| o.version) + u64::from(fresh);

    let mut names = vec![];
    pieces::cut(&f, |p, _| {
        names.push(hex(&content.name(&p)?));
        Ok(())
    })?;
    let code = pack::unpack(&f)?.code;
    let (mut x, faces) = card(kind, &d, &v)?;
    let mut all = names.clone();
    let mut photos = vec![];
    for (k, b) in ["preview", "previewNight"].iter().zip(faces) {
        if let Some(b) = b {
            let n = hex(&content.name(&b)?);
            x[*k] = json!(n);
            all.push(n.clone());
            photos.push((n, b));
        }
    }
    all.sort();
    all.dedup();
    let r = cloud.ask("POST", "missing", Some(&json!({"chunks": all})))?;
    let missing: HashSet<String> = r["missing"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|n| n.as_str().map(String::from))
        .collect();
    let going = Going::new(missing.len());
    let up = |n: &str, b: &[u8]| -> Result<()> {
        cloud.put_piece(&post, n, &content.shut(&unhex(n)?, b)?)?;
        going.one();
        Ok(())
    };
    for (n, b) in photos.iter().filter(|p| missing.contains(&p.0)) {
        up(n, b)?;
    }
    // One reads and several send: never more than a few pieces in memory
    let (give, take) = std::sync::mpsc::sync_channel::<(String, Vec<u8>)>(AT_ONCE);
    std::thread::scope(|s| -> Result<()> {
        let (f, missing, names) = (&f, &missing, &names);
        let reader = s.spawn(move || {
            let (mut i, mut sent) = (0, HashSet::new());
            pieces::cut(f, |p, _| {
                let n = &names[i];
                i += 1;
                if missing.contains(n) && sent.insert(n.clone()) {
                    // Nobody takes any more: whoever failed says why
                    give.send((n.clone(), p)).map_err(|_| anyhow!("stopped"))?;
                }
                Ok(())
            })
        });
        let sent = together(take.into_iter(), |(n, b)| up(&n, &b));
        let read = reader.join().map_err(|_| anyhow!("reader"))?;
        sent.and(read)
    })?;

    for (k, v) in [
        ("api", json!(1)),
        ("kind", json!(kind.name())),
        ("id", json!(id)),
        ("version", json!(version)),
        ("notes", json!(notes.trim())),
        ("size", json!(told_size(size))),
        ("sha256", json!(sum)),
        ("code", json!(code)),
        ("pieces", json!(names)),
    ] {
        x[k] = v;
    }
    let body = keys::shut(&content.letter(), "post", x.to_string().as_bytes())?;
    let news = json!({"kind": kind.name(), "id": id, "name": v["name"], "version": version, "notes": notes.trim()});
    let to_each = to
        .iter()
        .map(|w| {
            let between = me.with(w)?;
            // Whoever already had this version is not told again
            let told = !fresh && old.as_ref().is_some_and(|o| o.to.contains(w));
            let news = if told {
                String::new()
            } else {
                to64(&keys::shut(&between, "post", news.to_string().as_bytes())?)
            };
            Ok(json!({"who": w, "key": to64(&keys::shut(&between, "key", &key)?), "news": news}))
        })
        .collect::<Result<Vec<_>>>()?;
    cloud.ask(
        "PUT",
        &format!("posts/{post}"),
        Some(&json!({"version": version, "body": to64(&body), "chunks": all, "to": to_each})),
    )?;
    change(|s| {
        s.shares.retain(|o| !(o.kind == kind.name() && o.id == id));
        s.shares.push(Share {
            post,
            key: to64(&key),
            kind: kind.name().into(),
            id: id.into(),
            version,
            sum,
            to,
        });
    })?;
    back_up(&me, &cloud);
    Ok(json!({"ok": true, "name": v["name"], "version": version, "fresh": fresh}))
}
/// The tests also need somebody who lies.
fn told_size(size: u64) -> u64 {
    if cfg!(debug_assertions) && std::env::var_os("NAKAR_SOCIAL_LIE").is_some() {
        return size / 2;
    }
    size
}
fn unshare(kind: Kind, id: &str) -> Result<V> {
    let (me, cloud) = inside()?;
    let l = State::read().shares;
    if let Some(o) = l.iter().find(|s| s.kind == kind.name() && s.id == id) {
        cloud.ask("DELETE", &format!("posts/{}", o.post), None)?;
        change(|s| s.shares.retain(|x| x.post != o.post))?;
        back_up(&me, &cloud);
    }
    Ok(json!({"ok": true}))
}

// ── what the app shows ──

/// Everything that is known without asking anybody. `trouble` says what happened with each one the last time.
fn list(trouble: &V) -> V {
    let s = State::read();
    let (mut items, mut people) = (vec![], vec![]);
    for (who, f) in &s.friends {
        let id = short(who);
        let mut l = self::items(&id);
        gallery::dress(&mut l, &kept(&id).join("previews"), &mine(Some(&id)));
        for x in &mut l {
            x["friend"] = json!(id);
            x["friendName"] = json!(f.name);
        }
        people.push(json!({"id": id, "name": f.name, "user": f.user, "bond": f.bond, "auto": f.auto, "count": l.len(), "trouble": trouble[&id].as_str().unwrap_or("")}));
        items.extend(l);
    }
    people.sort_by_key(|p| p["name"].as_str().unwrap_or("").to_lowercase());
    let shares: Vec<_> = s
        .shares
        .iter()
        .map(|x| json!({"kind": x.kind, "id": x.id, "version": x.version, "to": x.to.iter().map(|w| short(w)).collect::<Vec<_>>()}))
        .collect();
    let me = me().map(|_| json!({"name": s.name, "user": s.user}));
    json!({"ok": true, "me": me, "friends": people, "items": items, "shares": shares, "lost": lost(), "space": trouble["space"], "away": trouble["away"] == true, "offline": trouble["offline"] == true})
}
fn look() -> V {
    let mut trouble = json!({});
    if let Ok((me, cloud)) = inside() {
        for (who, f) in State::read().friends {
            if f.bond != Bond::Friend {
                continue;
            }
            match refresh(&me, &cloud, &who) {
                Ok(()) => {}
                Err(No::Said(s)) if s == "friend" => {
                    let _ = change(|s| {
                        if let Some(f) = s.friends.get_mut(&who) {
                            f.bond = Bond::Gone;
                        }
                    });
                }
                Err(No::Said(s)) if s == "seat" => trouble["away"] = json!(true),
                Err(_) => trouble[short(&who)] = json!("offline"),
            }
        }
        // Only if something is missing: what is here needs no photo
        if State::read()
            .shares
            .iter()
            .any(|s| !is_here(&s.kind, &s.id))
        {
            let _ = given(&me, &cloud).and_then(|all| note(&cloud, OWN, &all));
        }
        match cloud.ask("GET", "space", None) {
            Ok(v) => trouble["space"] = v,
            Err(No::Said(s)) if s == "seat" => trouble["away"] = json!(true),
            Err(_) => trouble["offline"] = json!(true),
        }
    }
    list(&trouble)
}

pub(super) fn order(args: &[String]) -> Result<()> {
    // `--code`: the person has read that it includes code and wants it. Only the app sends it, after asking
    let code = args.iter().any(|a| a == "--code");
    let r: Vec<&str> = args
        .iter()
        .map(String::as_str)
        .filter(|a| *a != "--code")
        .collect();
    let kind = |k: &str| Kind::of(k).context("theme|wallpaper|lock");
    // What is private arrives on stdin: the arguments of a program can be seen by the others
    let answers = gallery::answers;
    let text = |v: &V, k: &str| v[k].as_str().unwrap_or("").to_string();
    let answer = match r.as_slice() {
        ["list"] => list(&V::Null),
        ["look"] => look(),
        ["found"] => {
            let a = answers()?;
            found(&text(&a, "root"))?
        }
        ["enter"] => door::enter()?,
        ["link"] => door::link()?,
        ["create"] => {
            let a = answers()?;
            door::create(
                &text(&a, "name"),
                &text(&a, "user"),
                &text(&a, "pin"),
                a["again"] == true,
            )?
        }
        ["open"] => door::open(&text(&answers()?, "pin"))?,
        ["pin"] => door::change_pin(&text(&answers()?, "pin"))?,
        ["rename"] => door::rename(&text(&answers()?, "name"))?,
        // Coming back to this computer after having been in on another
        ["here"] => restored(inside()?.0, None)?,
        ["leave"] => leave()?,
        ["erase"] => erase()?,
        ["join"] => join(&text(&answers()?, "whom"))?,
        ["restore"] => {
            ensure!(me().is_none(), t("You’re already in"));
            restored(Arc::new(Me::from_words(&text(&answers()?, "words"))?), None)?
        }
        ["words"] => json!({"ok": true, "words": inside()?.0.words()?}),
        ["invite"] => invite()?,
        ["welcome", id] => welcome(id)?,
        ["remove", id] => remove(id)?,
        ["play", id, what] if GESTURES.contains(what) => play(id, what)?,
        ["auto", id, how @ ("on" | "off")] => auto(id, *how == "on", code)?,
        ["get", who, k, id] if id_valid(id) => get(who, kind(k)?, id, None, code)?,
        ["get", who, k, id, v] if id_valid(id) => get(who, kind(k)?, id, Some(v.parse()?), code)?,
        ["share", k, id] => {
            let a = answers()?;
            let to: Vec<&str> = a["to"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(V::as_str)
                .collect();
            share(kind(k)?, id, &to, &text(&a, "notes"))?
        }
        ["unshare", k, id] => unshare(kind(k)?, id)?,
        ["recover", k, id] if id_valid(id) => recover(kind(k)?, id, None)?,
        ["recover", k, id, v] if id_valid(id) => recover(kind(k)?, id, Some(v.parse()?))?,
        ["listen"] => return listen::stay(),
        _ => bail!(
            "Usage: nakar desktop social list|look|enter|link|create|open|restore|words|pin|rename|here|leave|erase|join|invite|welcome FRIEND|remove FRIEND|play FRIEND greet|heart|party|trick|auto FRIEND on|off [--code]|get FRIEND KIND ID [VERSION] [--code]|share KIND ID|unshare KIND ID|recover KIND ID [VERSION]|listen"
        ),
    };
    println!("{answer}");
    Ok(())
}

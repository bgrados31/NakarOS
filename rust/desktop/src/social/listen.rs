//! What stays on for what friends send: picks it up from the mailbox as it arrives, keeps the list up to date and lets the person know.
use super::{
    Bond, Friend, State, back_up, change, cloud::Cloud, cloud::No, from64, inside, keys, keys::Me,
    proof, refresh, ring, short, valid_person,
};
use crate::{gallery::mine, pack::Kind};
use anyhow::{Result, bail, ensure};
use nakar_language::{t, tr};
use serde_json::{Value as V, json};
use std::{
    collections::HashMap,
    env,
    io::ErrorKind,
    process::{Command, Stdio},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tungstenite::Message;
use zbus::{blocking::Connection, zvariant::Value};

const NOTIFS: &str = "org.freedesktop.Notifications";

/// What the buttons of a notification do: arguments for `nakar`.
type Buttons = Arc<Mutex<HashMap<(u32, String), Vec<String>>>>;
struct Bell {
    bus: Option<Connection>,
    buttons: Buttons,
}
impl Bell {
    fn new() -> Self {
        let bus = Connection::session().ok();
        let buttons = Buttons::default();
        if let Some(bus) = bus.clone() {
            let buttons = buttons.clone();
            std::thread::spawn(move || {
                let Ok(p) = zbus::blocking::Proxy::new(
                    &bus,
                    NOTIFS,
                    "/org/freedesktop/Notifications",
                    NOTIFS,
                ) else {
                    return;
                };
                let Ok(l) = p.receive_signal("ActionInvoked") else {
                    return;
                };
                for m in l {
                    let Ok((id, which)) = m.body().deserialize::<(u32, String)>() else {
                        continue;
                    };
                    let order = buttons.lock().ok().and_then(|b| {
                        // Touching the notification does the same as its first button
                        b.get(&(id, which)).cloned()
                    });
                    if let Some(order) = order {
                        nakar(&order);
                    }
                }
            });
        }
        Self { bus, buttons }
    }
    /// `what`: the buttons, with what each one does. The first is also what touching it does.
    fn ring(&self, title: &str, body: &str, what: &[(&str, &[&str])]) {
        let Some(bus) = &self.bus else { return };
        let mut actions = vec![];
        for (i, (label, _)) in what.iter().enumerate() {
            actions.push(if i == 0 {
                "default".to_string()
            } else {
                i.to_string()
            });
            actions.push((*label).to_string());
        }
        // The daemons that draw buttons do not draw the default one: it also goes with a name of its own
        if let Some((label, _)) = what.first() {
            actions.push("first".into());
            actions.push((*label).to_string());
        }
        let hints: HashMap<&str, Value> = HashMap::from([
            ("desktop-entry", Value::from("org.nakar.themes")),
            ("x-nakar-kind", Value::from("social")),
        ]);
        let (bus, title, body, buttons) = (
            bus.clone(),
            title.to_string(),
            body.to_string(),
            self.buttons.clone(),
        );
        let orders: Vec<Vec<String>> = what
            .iter()
            .map(|(_, o)| o.iter().map(|s| (*s).to_string()).collect())
            .collect();
        // Apart: if nobody shows notifications yet, what arrived does not wait for it
        std::thread::spawn(move || {
            let id = bus
                .call_method(
                    Some(NOTIFS),
                    "/org/freedesktop/Notifications",
                    Some(NOTIFS),
                    "Notify",
                    &(
                        "NakarOS",
                        0u32,
                        "org.nakar.themes",
                        title,
                        body,
                        actions,
                        hints,
                        -1i32,
                    ),
                )
                .ok()
                .and_then(|m| m.body().deserialize::<u32>().ok());
            if let (Some(id), Ok(mut b)) = (id, buttons.lock()) {
                for (i, order) in orders.into_iter().enumerate() {
                    if i == 0 {
                        b.insert((id, "default".into()), order.clone());
                        b.insert((id, "first".into()), order);
                    } else {
                        b.insert((id, i.to_string()), order);
                    }
                }
            }
        });
    }
}
/// Another order of ours, apart: this one goes on listening.
fn nakar(order: &[String]) {
    let Ok(bin) = env::var_os("NAKAR_BIN").map_or_else(env::current_exe, |b| Ok(b.into())) else {
        return;
    };
    let order = order.to_vec();
    std::thread::spawn(move || {
        let _ = Command::new(bin)
            .args(order)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .status();
    });
}
const SEE: &[&str] = &["app", "themes", "social"];
/// How long a gesture is worth, and how often one can come out
const FRESH: u64 = 10 * 60;
const APART: Duration = Duration::from_secs(20);
fn turn() -> bool {
    static LAST: Mutex<Option<Instant>> = Mutex::new(None);
    let Ok(mut last) = LAST.lock() else {
        return false;
    };
    if last.is_some_and(|l| l.elapsed() < APART) {
        return false;
    }
    *last = Some(Instant::now());
    true
}

/// One letter from the mailbox. An error means it could not be dealt with now and has to come again.
fn letter(me: &Me, cloud: &Cloud, bell: &Bell, m: &V) -> Result<()> {
    let (who, kind) = (
        m["who"].as_str().unwrap_or(""),
        m["kind"].as_str().unwrap_or(""),
    );
    // What does not open is not from who it says, or is not whole: it is dropped
    let opened = || -> Option<V> {
        let b = keys::open(&me.with(who).ok()?, kind, &from64(m["body"].as_str()?)?).ok()?;
        serde_json::from_slice(&b).ok()
    };
    let Some(said) = opened() else { return Ok(()) };
    let bond = |s: &State| s.friends.get(who).map(|f| f.bond);
    match kind {
        "knock" => {
            let Ok(name) = valid_person(said["name"].as_str().unwrap_or("")) else {
                return Ok(());
            };
            let user = said["user"].as_str().unwrap_or("");
            // Whoever comes with a code shows that they had it, which the cloud never sees; whoever comes by name has to be the one of that name
            let coded = said["proof"].is_string();
            let named = !user.is_empty()
                && user.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
                && match cloud.ask("GET", &format!("people/{user}"), None) {
                    Ok(v) => v["id"] == who,
                    Err(No::Offline) => bail!("offline"),
                    Err(_) => false,
                };
            if !named && !coded {
                return Ok(());
            }
            let known = change(|s| {
                if coded {
                    let at = s.invites.iter().position(|(k, _)| {
                        from64(k).is_some_and(|k| said["proof"] == proof(&k, who).as_str())
                    })?;
                    s.invites.remove(at);
                }
                if s.friends
                    .get(who)
                    .is_some_and(|f| matches!(f.bond, Bond::Friend | Bond::Asks))
                {
                    return None;
                }
                s.friends.insert(
                    who.into(),
                    Friend {
                        name: name.clone(),
                        user: if named { user.into() } else { String::new() },
                        bond: Bond::Asks,
                        auto: false,
                    },
                );
                Some(())
            })?;
            if known.is_some() {
                back_up(me, cloud);
                bell.ring(
                    &tr!("{name} wants to join you", name = name),
                    t("Accept them in Themes › Social to share with each other"),
                    &[(t("See it"), SEE)],
                );
            }
        }
        "welcome" => {
            let first = change(|s| {
                let f = s
                    .friends
                    .get_mut(who)
                    .filter(|f| matches!(f.bond, Bond::Waiting | Bond::Gone))?;
                f.bond = Bond::Friend;
                if let Ok(n) = valid_person(said["name"].as_str().unwrap_or("")) {
                    f.name = n;
                }
                Some(f.name.clone())
            })?;
            if let Some(name) = first {
                back_up(me, cloud);
                let _ = refresh(me, cloud, who);
                bell.ring(
                    &tr!("You and {name} are now friends", name = name),
                    t("What you share with each other is in Themes › Social"),
                    &[(t("See it"), SEE)],
                );
            }
        }
        "name" => {
            if let Ok(n) = valid_person(said["name"].as_str().unwrap_or("")) {
                change(|s| {
                    if let Some(f) = s.friends.get_mut(who) {
                        f.name = n;
                    }
                })?;
                back_up(me, cloud);
            }
        }
        "bye" => {
            change(|s| {
                if let Some(f) = s.friends.get_mut(who) {
                    f.bond = Bond::Gone;
                }
                for x in &mut s.shares {
                    x.to.retain(|t| t != who);
                }
            })?;
            back_up(me, cloud);
        }
        "post" => {
            let s = State::read();
            let Some(f) = s
                .friends
                .get(who)
                .filter(|_| bond(&s) == Some(Bond::Friend))
            else {
                return Ok(());
            };
            refresh(me, cloud, who)?;
            let (Some(kind), Some(what)) = (
                said["kind"].as_str().and_then(Kind::of),
                said["id"].as_str().filter(|i| crate::creator::id_valid(i)),
            ) else {
                return Ok(());
            };
            let (id, name) = (short(who), said["name"].as_str().unwrap_or(what));
            let notes = said["notes"].as_str().unwrap_or("");
            let have = mine(Some(&id))
                .into_iter()
                .find(|h| h.0 == kind && h.1 == what);
            let get = ["desktop", "social", "get", &id, kind.name(), what];
            // What did not include code and now does never comes in from here: it has to be looked at
            let code = super::items(&id)
                .iter()
                .any(|x| x["kind"] == kind.name() && x["id"] == what && x["code"] == true);
            match have {
                Some(h) if said["version"].as_u64() > Some(h.2) => {
                    if code && !h.4 {
                        bell.ring(
                            &tr!("There’s a new version of “{name}”", name = name),
                            t("Now it includes code. Look at it before getting it"),
                            &[(t("See it"), SEE)],
                        );
                    } else if f.auto {
                        super::get(&id, kind, what, None, false)?;
                        bell.ring(
                            &tr!("“{name}” has been updated", name = name),
                            notes,
                            &[(t("See it"), SEE)],
                        );
                    } else {
                        let body = if notes.is_empty() {
                            tr!("{name} has updated it", name = f.name)
                        } else {
                            notes.to_string()
                        };
                        bell.ring(
                            &tr!("There’s a new version of “{name}”", name = name),
                            &body,
                            &[(t("Update"), &get), (t("See it"), SEE)],
                        );
                    }
                }
                Some(_) => {}
                None => bell.ring(
                    &tr!("{who} shares “{name}” with you", who = f.name, name = name),
                    said["notes"].as_str().unwrap_or(""),
                    &[(t("See it"), SEE)],
                ),
            }
        }
        "play" => {
            let s = State::read();
            let (Some(f), Some(what)) = (
                s.friends.get(who).filter(|f| f.bond == Bond::Friend),
                said["gesture"]
                    .as_str()
                    .filter(|g| super::GESTURES.contains(g)),
            ) else {
                return Ok(());
            };
            // A gesture is of the moment: the ones from while this was off do not come out all together, nor can anybody make it a nuisance
            let late = m["time"]
                .as_u64()
                .is_none_or(|t| super::now().abs_diff(t / 1000) > FRESH);
            if late || !turn() {
                return Ok(());
            }
            let ask = json!({"name": f.name, "gesture": what}).to_string();
            if crate::desktop::call(&["mascot", "friend", &ask]).is_ok_and(|r| r == "true") {
                return Ok(());
            }
            let title = match what {
                "heart" => tr!("{name} sends you a hug", name = f.name),
                "party" => tr!("{name} is celebrating with you", name = f.name),
                _ => tr!("{name} says hello", name = f.name),
            };
            bell.ring(&title, "", &[(t("See it"), SEE)]);
        }
        // From a later version: here there is nothing to do with it
        _ => {}
    }
    Ok(())
}

pub(super) fn stay() -> Result<()> {
    let lock = super::home().join("listening");
    ensure!(super::home().is_dir(), t("First, sign in"));
    let lock = std::fs::File::create(lock)?;
    // Only one: two would tell everything twice
    if rustix::fs::flock(&lock, rustix::fs::FlockOperation::NonBlockingLockExclusive).is_err() {
        return Ok(());
    }
    let (me, cloud) = inside()?;
    let bell = Bell::new();
    let mut wait = 2;
    loop {
        let line = cloud.listen();
        // One came in on another computer: this one keeps quiet until one comes back
        if matches!(&line, Err(No::Said(s)) if s == "seat") {
            return Ok(());
        }
        if let Ok(mut line) = line {
            wait = 2;
            loop {
                match line.read() {
                    Ok(Message::Text(m)) => {
                        if m.as_str() == "pong" {
                            continue;
                        }
                        let Ok(v) = serde_json::from_str::<V>(&m) else {
                            continue;
                        };
                        // What could not be dealt with stays in the mailbox and comes again with the next line
                        if letter(&me, &cloud, &bell, &v).is_ok()
                            && line
                                .send(Message::text(json!({"got": v["n"]}).to_string()))
                                .is_err()
                        {
                            break;
                        }
                        ring();
                    }
                    Ok(Message::Close(_)) => break,
                    Ok(_) => {}
                    // Quiet for a while: a word keeps the line open
                    Err(tungstenite::Error::Io(e))
                        if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) =>
                    {
                        if line.send(Message::text("ping")).is_err() {
                            break;
                        }
                    }
                    Err(_) => break,
                }
            }
        }
        std::thread::sleep(Duration::from_secs(wait));
        wait = (wait * 2).min(300);
    }
}

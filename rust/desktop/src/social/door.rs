//! Coming in: with Google or GitHub, through the sign-in of Clerk, and with a PIN that only the person knows.
//!
//! Google and GitHub say whose account it is; they can't open anything. The key of the person (`keys::Me`) is kept in the cloud shut with the PIN, so
//! signing in on another computer brings everything back. The PIN never leaves here: the cloud only gets what shows that one has it, limits the tries, and puts half of the lock itself, so what it
//! keeps is of no use to whoever copied it.
use super::{
    State, back_up, begin, change, cloud::Cloud, cloud::No, home, inside, keys, keys::Me, me,
    private, restored, valid_person,
};
use anyhow::{Context, Result, bail, ensure};
use nakar_language::t;
use serde_json::{Value as V, json};
use std::{
    fs,
    sync::Arc,
    time::{Duration, Instant},
};

fn valid_user(u: &str) -> Result<String> {
    let u = u.trim().trim_start_matches('@').to_lowercase();
    ensure!(
        (3..=20).contains(&u.len())
            && u.starts_with(|c: char| c.is_ascii_lowercase())
            && u.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_'),
        t("The username goes with 3 to 20 letters, numbers or _, and starts with a letter")
    );
    Ok(u)
}
fn valid_pin(p: &str) -> Result<&str> {
    let p = p.trim();
    ensure!(
        (6..=64).contains(&p.chars().count()),
        t("The PIN needs at least 6 characters")
    );
    ensure!(
        p.chars().skip(1).any(|c| !p.starts_with(c)) && !"0123456789876543210".contains(p),
        t("That PIN is too easy to guess")
    );
    Ok(p)
}
/// The key of the person shut with the PIN, as it is kept in the cloud.
fn boxed(me: &Me, cloud: &Cloud, pin: &str) -> Result<V> {
    let pin = valid_pin(pin)?;
    let v = cloud.ask("POST", "half", Some(&json!({})))?;
    let (salt, half) = (
        v["salt"].as_str().unwrap_or(""),
        v["half"].as_str().unwrap_or(""),
    );
    ensure!(salt.len() == 32 && half.len() == 64, No::Said("try".into()));
    shut(me, pin, salt, half)
}
fn shut(me: &Me, pin: &str, salt: &str, half: &str) -> Result<V> {
    let (proof, lock) = keys::pin(pin, salt.as_bytes())?;
    let b = keys::shut(&keys::joined(&lock, half), "person", me.entropy())?;
    Ok(json!({"box": keys::to64(&b), "salt": salt, "proof": keys::hex(&proof)}))
}

/// What Clerk gave at the end of the sign-in. It is only for finishing coming in: then it is thrown away.
fn ticket() -> Result<String> {
    let at = home().join("ticket");
    let fresh = fs::metadata(&at)
        .and_then(|m| m.modified())
        .is_ok_and(|m| m.elapsed().is_ok_and(|e| e < Duration::from_secs(3600)));
    ensure!(fresh, t("It took too long. Sign in again"));
    Ok(fs::read_to_string(at)?)
}
fn tear() {
    let _ = fs::remove_file(home().join("ticket"));
}
/// From now on, whoever is in signs in with another account; everything else stays as it is.
pub(super) fn link() -> Result<V> {
    let (_, cloud) = inside()?;
    let (_, _, token) = sign_in(&cloud)?;
    cloud.ask("PUT", "link", Some(&json!({"token": token})))?;
    Ok(json!({"ok": true}))
}
/// Asks who it is: gives the code and the page where it is confirmed, and waits for it. Says if that account was already in.
pub(super) fn enter() -> Result<V> {
    ensure!(me().is_none(), t("You’re already in"));
    let cloud = Cloud::new(Arc::new(Me::new(keys::random()?)));
    let (issuer, who, token) = sign_in(&cloud)?;
    super::make_home()?;
    private(&home().join("ticket"), token.as_bytes())?;
    // The name they already use, to start with; it can be changed
    let name = cloud
        .bearer(&format!("{issuer}/oauth/userinfo"), &token)
        .ok()
        .and_then(|v| {
            ["given_name", "name", "username"]
                .iter()
                .find_map(|k| valid_person(v[*k].as_str()?).ok())
        })
        .unwrap_or_default();
    Ok(json!({"ok": true, "user": who["user"], "name": name}))
}
/// The page the cloud says for confirming the code, only if it is one of NakarOS: any other is not opened.
fn ours(page: &str, code: &str) -> Option<String> {
    let (host, path) = page.strip_prefix("https://")?.split_once('/')?;
    // With nothing else in it, there is a single way of reading the address: no user, port, query or escapes
    let plain = |s: &str, more: &str| {
        s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || more.as_bytes().contains(&b))
    };
    let known = host == "nakaros.app" || host.ends_with(".nakaros.app");
    (known && plain(host, ".") && plain(path, "/_") && !code.is_empty() && plain(code, ""))
        .then(|| format!("{page}?user_code={code}"))
}
/// The page of Clerk, until it answers: where it is, whose account it is for the cloud, and what shows it.
fn sign_in(cloud: &Cloud) -> Result<(String, V, String)> {
    let door = cloud.ask("GET", "door", None)?;
    let (issuer, client) = (
        door["issuer"].as_str().unwrap_or(""),
        door["client"].as_str().unwrap_or(""),
    );
    let form =
        |path: &str, with: &[(&str, &str)]| cloud.form(&format!("{issuer}/oauth/{path}"), with);
    let scope = "openid profile"; // untranslated
    let (_, asked) = form(
        "device_authorization",
        &[("client_id", client), ("scope", scope)],
    )?;
    let code = asked["user_code"].as_str().unwrap_or("");
    // Where the code is confirmed: the page the cloud says, or else the one of Clerk
    let link = &ours(door["page"].as_str().unwrap_or(""), code).unwrap_or_else(|| {
        asked["verification_uri_complete"]
            .as_str()
            .unwrap_or("")
            .to_string()
    });
    let known = asked["device_code"].as_str().unwrap_or("");
    // The window opens this link: nothing but a page
    ensure!(
        !known.is_empty()
            && (link.starts_with("https://") || link.starts_with("http://127.0.0.1:")),
        No::Said("try".into())
    );
    println!("{}", json!({"code": code, "link": link}));
    let until =
        Instant::now() + Duration::from_secs(asked["expires_in"].as_u64().unwrap_or(600).min(1800));
    let mut wait = asked["interval"].as_u64().unwrap_or(5).clamp(1, 60);
    let token = loop {
        ensure!(Instant::now() < until, t("It took too long. Sign in again"));
        std::thread::sleep(Duration::from_secs(wait));
        let got = form(
            "token",
            &[
                ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
                ("device_code", known),
                ("client_id", client),
            ],
        );
        // Without internet for a moment, it goes on waiting
        let Ok((status, v)) = got else { continue };
        if let Some(t) = v["access_token"].as_str().filter(|_| status == 200) {
            break t.to_string();
        }
        match v["error"].as_str() {
            Some("slow_down") => wait += 5,
            Some("access_denied") => bail!(t("You didn’t give permission. Sign in again")),
            Some("expired_token") => bail!(t("It took too long. Sign in again")),
            Some("authorization_pending") => {}
            _ if status >= 500 || status == 429 => wait += 5,
            _ => bail!(No::Said("try".into())),
        }
    };
    let who = cloud.ask("POST", "account", Some(&json!({"token": token})))?;
    Ok((issuer.to_string(), who, token))
}
/// The first time: a name, a username that others look for and a PIN. `again` starts over with an account whose PIN was forgotten.
pub(super) fn create(name: &str, user: &str, pin: &str, again: bool) -> Result<V> {
    ensure!(me().is_none(), t("You’re already in"));
    let (name, user, token) = (valid_person(name)?, valid_user(user)?, ticket()?);
    let me = Arc::new(Me::new(keys::random()?));
    let cloud = Cloud::new(me.clone());
    let mut b = boxed(&me, &cloud, pin)?;
    for (k, v) in [
        ("token", json!(token)),
        ("user", json!(user)),
        ("again", json!(again)),
    ] {
        b[k] = v;
    }
    cloud.ask("PUT", "account", Some(&b))?;
    begin(
        &me,
        State {
            name,
            user,
            ..State::default()
        },
    )?;
    tear();
    Ok(json!({"ok": true, "words": me.words()?}))
}
/// Any other time: with the PIN everything comes back.
pub(super) fn open(pin: &str) -> Result<V> {
    ensure!(me().is_none(), t("You’re already in"));
    let token = ticket()?;
    let cloud = Cloud::new(Arc::new(Me::new(keys::random()?)));
    let who = cloud.ask("POST", "account", Some(&json!({"token": token})))?;
    let salt = who["salt"]
        .as_str()
        .context(t("It couldn’t be done. Try again"))?;
    let (proof, lock) = keys::pin(pin.trim(), salt.as_bytes())?;
    let got = cloud.ask(
        "POST",
        "open",
        Some(&json!({"token": token, "proof": keys::hex(&proof)})),
    )?;
    let key = got["box"]
        .as_str()
        .and_then(keys::from64)
        .context(t("It couldn’t be done. Try again"))?;
    let lock = keys::joined(&lock, got["half"].as_str().unwrap_or(""));
    let key = keys::open(&lock, "person", &key)?;
    let me = Me::new(key.as_slice().try_into()?);
    let r = restored(Arc::new(me), who["user"].as_str())?;
    tear();
    Ok(r)
}
/// Another PIN, from inside.
pub(super) fn change_pin(pin: &str) -> Result<V> {
    let (me, cloud) = inside()?;
    cloud.ask("PUT", "pin", Some(&boxed(&me, &cloud, pin)?))?;
    Ok(json!({"ok": true}))
}
/// The name friends see.
pub(super) fn rename(name: &str) -> Result<V> {
    let (me, cloud) = inside()?;
    let name = valid_person(name)?;
    change(|s| s.name.clone_from(&name))?;
    back_up(&me, &cloud);
    for (who, f) in State::read().friends {
        if f.bond == super::Bond::Friend {
            // Whoever does not find out now will with the next thing that is shared
            let _ = cloud.say(&who, "name", &json!({"name": name}));
        }
    }
    Ok(json!({"ok": true, "name": name}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_opens_pages_of_its_own() {
        let code = "ABCD-EFGH";
        for good in [
            "https://nakaros.app/signin/",
            "https://accounts.nakaros.app/device",
        ] {
            assert_eq!(ours(good, code), Some(format!("{good}?user_code={code}")));
        }
        for bad in [
            "",
            "https://nakaros.app",
            "http://nakaros.app/signin/",
            "HTTPS://nakaros.app/signin/",
            "https://example.com/signin/",
            "https://nakaros.app.example.com/signin/",
            "https://nakaros.app@example.com/signin/",
            "https://example.com/@nakaros.app/",
            "https://example.com\\.nakaros.app/",
            "https://example.com#.nakaros.app/",
            "https://example.com?.nakaros.app/",
            "https://notnakaros.app/signin/",
            "https://nakaros.app:8443/signin/",
            "https://nakaros.app/signin/?to=https://example.com",
            "https://nakaros.app/%2e%2e/",
            "javascript:alert(1)//nakaros.app/",
        ] {
            assert_eq!(ours(bad, code), None, "{bad}");
        }
        assert_eq!(ours("https://nakaros.app/signin/", "A&b=c"), None);
        assert_eq!(ours("https://nakaros.app/signin/", ""), None);
    }
    #[test]
    fn names_and_pins() {
        assert_eq!(valid_user(" @Ana_7 ").unwrap(), "ana_7");
        for bad in ["ab", "7ab", "a b c", "ñandu", "a-b-c", &"a".repeat(21)] {
            assert!(valid_user(bad).is_err(), "{bad}");
        }
        for bad in ["12345", "123456", "987654", "777777", ""] {
            assert!(valid_pin(bad).is_err(), "{bad}");
        }
        assert!(valid_pin("mi pin 4").is_ok() && valid_pin("402918").is_ok());
    }
    #[test]
    fn only_the_pin_opens_the_person() {
        let a = Me::new([4; 16]);
        let (salt, half) = ("5a".repeat(16), "7".repeat(64));
        let b = shut(&a, "402918", &salt, &half).unwrap();
        let of = |k: &str| keys::from64(b[k].as_str().unwrap()).unwrap();
        let (proof, only) = keys::pin("402918", salt.as_bytes()).unwrap();
        let lock = keys::joined(&only, &half);
        assert!(keys::open(&only, "person", &of("box")).is_err());
        assert_eq!(keys::hex(&proof), b["proof"]);
        assert_eq!(
            keys::open(&lock, "person", &of("box")).unwrap(),
            a.entropy()
        );
        let (other, wrong) = keys::pin("402919", salt.as_bytes()).unwrap();
        let wrong = keys::joined(&wrong, &half);
        assert!(proof != other && keys::open(&wrong, "person", &of("box")).is_err());
        // What the cloud gets to check the PIN does not open the box
        assert!(keys::open(&proof, "person", &of("box")).is_err());
    }
}

use super::*;
use futures_lite::{StreamExt, future};
use std::{collections::HashMap, time::Instant};
use zbus::zvariant::{ObjectPath, OwnedObjectPath as Path, OwnedValue, Value};
const NM: &str = "org.freedesktop.NetworkManager";
const ROOT: &str = "/org/freedesktop/NetworkManager";
const DEV: &str = "org.freedesktop.NetworkManager.Device";
const WIFI: &str = "org.freedesktop.NetworkManager.Device.Wireless";
const PROFILE: &str = "org.freedesktop.NetworkManager.Settings.Connection";
const W: &str = "802-11-wireless";
type Props = HashMap<String, OwnedValue>;
fn manager(b: &Connection) -> zbus::Result<Proxy<'_>> {
    Proxy::new(b, NM, ROOT, NM)
}
fn devices(b: &Connection) -> Result<Vec<(Path, u32)>> {
    let paths: Vec<Path> = manager(b)?.call("GetDevices", &())?;
    Ok(paths
        .into_iter()
        .filter_map(|p| {
            let ty = Proxy::new(b, NM, p.clone(), DEV)
                .ok()?
                .get_property("DeviceType")
                .ok()?;
            Some((p, ty))
        })
        .collect())
}
fn profiles(b: &Connection) -> Result<Vec<(Path, Vec<u8>)>> {
    let p = Proxy::new(
        b,
        NM,
        "/org/freedesktop/NetworkManager/Settings",
        "org.freedesktop.NetworkManager.Settings",
    )?;
    let paths: Vec<Path> = p.call("ListConnections", &())?;
    Ok(paths
        .into_iter()
        .filter_map(|path| {
            let mut settings: HashMap<String, Props> = Proxy::new(b, NM, path.clone(), PROFILE)
                .ok()?
                .call("GetSettings", &())
                .ok()?;
            let ssid = Vec::try_from(settings.get_mut(W)?.remove("ssid")?).ok()?;
            Some((path, ssid))
        })
        .collect())
}
fn empty() -> Json {
    json!({"wifi":{"present":false,"enabled":false,"connectivity":"Disconnected","ssid":"","strength":0},"wired":{"present":false,"connectivity":"Disconnected"},"accessPoints":[]})
}
fn access(b: &Connection, path: &Path) -> Result<Props> {
    Ok(
        Proxy::new(b, NM, path.clone(), "org.freedesktop.DBus.Properties")?
            .call("GetAll", &("org.freedesktop.NetworkManager.AccessPoint",))?,
    )
}
fn read(b: &Connection) -> Result<Json> {
    let mut state = empty();
    for (path, ty) in devices(b)? {
        let key = match ty {
            1 => "wired",
            2 => "wifi",
            _ => continue,
        };
        state[key]["present"] = json!(true);
        if Proxy::new(b, NM, path.clone(), DEV)?
            .get_property::<u32>("State")
            .ok()
            == Some(100)
        {
            state[key]["connectivity"] = json!("Connected")
        }
        if ty != 2 {
            continue;
        }
        let p = Proxy::new(b, NM, path, WIFI)?;
        state[key]["enabled"] = json!(
            manager(b)?
                .get_property::<bool>("WirelessEnabled")
                .unwrap_or(false)
        );
        let active = p.get_property::<Path>("ActiveAccessPoint").ok();
        let saved = profiles(b).unwrap_or_default();
        for ap in p
            .get_property::<Vec<Path>>("AccessPoints")
            .unwrap_or_default()
        {
            let Ok(mut a) = access(b, &ap) else { continue };
            let Some(raw) = a.remove("Ssid").and_then(|s| Vec::<u8>::try_from(s).ok()) else {
                continue;
            };
            let ssid = String::from_utf8_lossy(&raw);
            let strength = a
                .remove("Strength")
                .and_then(|s| u8::try_from(s).ok())
                .unwrap_or_default();
            let bssid = a
                .remove("HwAddress")
                .and_then(|s| String::try_from(s).ok())
                .unwrap_or_default();
            let prop = |k: &str| {
                a.get(k)
                    .and_then(|v| u32::try_from(v).ok())
                    .unwrap_or_default()
            };
            let band = match prop("Frequency") {
                0..=2999 => 2.4,
                3000..=5924 => 5.,
                _ => 6.,
            };
            let rsn = prop("RsnFlags");
            let security = if rsn & 0x400 != 0 {
                "WPA3"
            } else if rsn != 0 {
                "WPA2"
            } else if prop("WpaFlags") != 0 {
                "WPA"
            } else if prop("Flags") & 1 != 0 {
                "WEP"
            } else {
                "open"
            };
            let connected = active.as_ref() == Some(&ap);
            if connected {
                state[key]["ssid"] = json!(ssid);
                state[key]["strength"] = json!(strength)
            }
            state["accessPoints"].as_array_mut().unwrap().push(json!({"ssid":ssid,"bssid":bssid,"strength":strength,"band":band,"security":security,"active":connected,"saved":saved.iter().any(|(_,s)|s==&raw)}));
        }
    }
    Ok(state)
}
pub(super) fn start(bus: Option<&Connection>, t: Topic) {
    t.publish(empty());
    let Some(b) = bus else { return };
    let (tx, rx) = std::sync::mpsc::sync_channel(1);
    for rule in [
        "type='signal',path_namespace='/org/freedesktop/NetworkManager'",
        "type='signal',sender='org.freedesktop.DBus',member='NameOwnerChanged',arg0='org.freedesktop.NetworkManager'",
    ] {
        let tx = tx.clone();
        let _ = signals(b, rule, move |_| {
            let _ = tx.try_send(());
        });
    }
    let b = b.clone();
    t.publish(read(&b).unwrap_or_else(|_| empty()));
    thread::spawn(move || {
        while rx.recv().is_ok() {
            t.publish(read(&b).unwrap_or_else(|_| empty()));
        }
    });
}
pub(super) fn call(b: &Connection, name: &str, a: &Json) -> Result<()> {
    let deadline = Instant::now() + Duration::from_secs(36);
    let nm = manager(b)?;
    if name == "network.wifiSetEnabled" {
        nm.set_property("WirelessEnabled", a["enabled"].as_bool().ok_or("state")?)?;
        return Ok(());
    }
    let ssid = || {
        a["ssid"]
            .as_str()
            .filter(|s| !s.is_empty() && s.len() <= 32)
            .ok_or("red")
    };
    if name == "network.wifiForget" {
        let s = ssid()?;
        let mut deleted = false;
        let mut failed = false;
        for (path, _) in profiles(b)?.into_iter().filter(|(_, v)| v == s.as_bytes()) {
            deleted = true;
            failed |= Proxy::new(b, NM, path, PROFILE)?
                .call::<_, _, ()>("Delete", &())
                .is_err();
        }
        return if deleted && !failed {
            Ok(())
        } else {
            Err("profile".into())
        };
    }
    let (dev, _) = devices(b)?
        .into_iter()
        .find(|(_, ty)| *ty == 2)
        .ok_or("device")?;
    let wifi = Proxy::new(b, NM, dev.clone(), WIFI)?;
    match name {
        "network.wifiDisconnect" => {
            Proxy::new(b, NM, dev, DEV)?.call::<_, _, ()>("Disconnect", &())?
        }
        "network.wifiScan" => {
            wifi.call::<_, _, ()>("RequestScan", &(HashMap::<String, Value>::new(),))?
        }
        "network.wifiConnect" => {
            let s = ssid()?;
            let password = a["password"].as_str().unwrap_or("");
            let bssid = a["bssid"].as_str().unwrap_or("");
            let mut ap = Path::from(ObjectPath::from_static_str_unchecked("/"));
            let mut key = "wpa-psk";
            for path in wifi.get_property::<Vec<Path>>("AccessPoints")? {
                let Ok(mut props) = access(b, &path) else {
                    continue;
                };
                if props
                    .remove("Ssid")
                    .and_then(|v| Vec::<u8>::try_from(v).ok())
                    .as_deref()
                    != Some(s.as_bytes())
                {
                    continue;
                }
                if !bssid.is_empty()
                    && !props
                        .remove("HwAddress")
                        .and_then(|v| String::try_from(v).ok())
                        .is_some_and(|v| v.eq_ignore_ascii_case(bssid))
                {
                    continue;
                }
                let rsn = props
                    .remove("RsnFlags")
                    .and_then(|v| u32::try_from(v).ok())
                    .unwrap_or(0);
                if rsn & (0x400 | 0x100) == 0x400 {
                    key = "sae"
                }
                // Without a requested antenna, NetworkManager chooses the best one
                if !bssid.is_empty() {
                    ap = path
                }
                break;
            }
            if !bssid.is_empty() && ap.as_str() == "/" {
                return Err(Failure::Range.into());
            }
            let saved = profiles(b)?.into_iter().find(|(_, v)| v == s.as_bytes());
            let existing = saved.is_some();
            let mut config: HashMap<String, Props> = HashMap::new();
            if let Some((path, _)) = &saved {
                if !password.is_empty() {
                    config = Proxy::new(b, NM, path.clone(), PROFILE)?.call("GetSettings", &())?;
                }
            } else {
                config.insert(
                    "connection".into(),
                    HashMap::from([
                        ("id".into(), Value::from(s).try_into()?),
                        ("type".into(), Value::from(W).try_into()?),
                    ]),
                );
                config.insert(
                    W.into(),
                    HashMap::from([
                        (
                            "ssid".into(),
                            Value::from(s.as_bytes().to_vec()).try_into()?,
                        ),
                        ("hidden".into(), OwnedValue::from(a["hidden"] == true)),
                    ]),
                );
            }
            if !password.is_empty() {
                let sec = config.entry("802-11-wireless-security".into()).or_default();
                sec.insert("key-mgmt".into(), Value::from(key).try_into()?);
                sec.insert("psk".into(), Value::from(password).try_into()?);
                sec.insert("psk-flags".into(), OwnedValue::from(0u32));
            }
            // Listen before activating so an immediate reply is not lost.
            let events=MessageIterator::for_match_rule("type='signal',sender='org.freedesktop.NetworkManager',interface='org.freedesktop.NetworkManager.Connection.Active',member='StateChanged'",b,Some(64))?.into_inner();
            if Instant::now() >= deadline {
                return Err(Failure::Timeout.into());
            }
            let (profile, active) = if let Some((path, _)) = saved {
                if !password.is_empty() {
                    Proxy::new(b, NM, path.clone(), PROFILE)?
                        .call::<_, _, ()>("Update", &(config,))?;
                }
                let active: Path = nm.call("ActivateConnection", &(&path, dev, ap))?;
                (path, active)
            } else {
                // The new profile is written to disk only after authenticating.
                let opts = HashMap::from([("persist", Value::from("memory"))]);
                let (path, active, _): (Path, Path, Props) =
                    nm.call("AddAndActivateConnection2", &(config, dev, ap, opts))?;
                (path, active)
            };
            let outcome = wait_active(b, events, active, deadline);
            if !existing {
                let p = Proxy::new(b, NM, profile, PROFILE)?;
                if outcome.is_ok() {
                    p.call::<_, _, ()>("Save", &())?;
                } else {
                    let _ = p.call::<_, _, ()>("Delete", &());
                }
            }
            outcome?;
        }
        _ => return Err("método".into()), // untranslated
    }
    Ok(())
}

#[derive(Debug)]
pub(super) enum Failure {
    Password,
    Range,
    Timeout,
}
impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Password => nakar_language::t("Incorrect password"),
            Self::Range => nakar_language::t("Out of range"),
            Self::Timeout => nakar_language::t("No response"),
        })
    }
}
impl std::error::Error for Failure {}
fn wait_active(
    b: &Connection,
    mut events: zbus::MessageStream,
    active: Path,
    deadline: Instant,
) -> Result<()> {
    future::block_on(future::or(
        async {
            let proxy = zbus::Proxy::new(
                b.inner(),
                NM,
                active.clone(),
                "org.freedesktop.NetworkManager.Connection.Active",
            )
            .await?;
            if proxy.get_property::<u32>("State").await.ok() == Some(2) {
                return Ok(());
            }
            while let Some(Ok(msg)) = events.next().await {
                if msg.header().path().map(|p| p.as_str()) != Some(active.as_str()) {
                    continue;
                }
                match msg.body().deserialize::<(u32, u32)>()? {
                    (2, _) => return Ok(()),
                    (4, 9 | 10) => return Err(Failure::Password.into()),
                    (4, 3 | 14) => return Err(Failure::Range.into()),
                    (4, _) => break,
                    _ => (),
                }
            }
            Err(Failure::Timeout.into())
        },
        async {
            async_io::Timer::at(deadline).await;
            Err(Failure::Timeout.into())
        },
    ))
}

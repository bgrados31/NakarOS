//! Bluetooth via D-Bus `org.bluez` (`ObjectManager`, `Adapter1`, `Device1`, `Battery1`).
//! If the computer has no Bluetooth adapter, returns `present: false` to hide it in the UI.
use super::*;
use std::collections::HashMap;
use zbus::{
    blocking::{Connection, Proxy},
    zvariant::{OwnedObjectPath, OwnedValue},
};

type ManagedObjects = HashMap<OwnedObjectPath, HashMap<String, HashMap<String, OwnedValue>>>;

fn str_prop(map: &HashMap<String, OwnedValue>, key: &str) -> String {
    map.get(key)
        .and_then(|v| String::try_from(v.clone()).ok())
        .unwrap_or_default()
}

fn bool_prop(map: &HashMap<String, OwnedValue>, key: &str) -> bool {
    map.get(key)
        .and_then(|v| bool::try_from(v.clone()).ok())
        .unwrap_or(false)
}

fn i16_prop(map: &HashMap<String, OwnedValue>, key: &str) -> Option<i16> {
    map.get(key).and_then(|v| i16::try_from(v.clone()).ok())
}

fn u8_prop(map: &HashMap<String, OwnedValue>, key: &str) -> Option<u8> {
    map.get(key).and_then(|v| u8::try_from(v.clone()).ok())
}

fn objects_bluez(bus: &Connection) -> Option<ManagedObjects> {
    let p = Proxy::new(bus, "org.bluez", "/", "org.freedesktop.DBus.ObjectManager").ok()?;
    p.call("GetManagedObjects", &()).ok()
}

fn first_adapter(objs: &ManagedObjects) -> Option<(String, &HashMap<String, OwnedValue>)> {
    let mut adapters: Vec<_> = objs
        .iter()
        .filter_map(|(path, ifaces)| {
            ifaces
                .get("org.bluez.Adapter1")
                .map(|props| (path.as_str().to_string(), props))
        })
        .collect();
    adapters.sort_by(|a, b| a.0.cmp(&b.0));
    adapters.into_iter().next()
}

fn device_kind(icon: &str) -> &'static str {
    match icon {
        "audio-headphones" | "audio-headset" => "headset",
        "audio-card" | "audio-speakers" => "speaker",
        "input-mouse" => "mouse",
        "input-keyboard" => "keyboard",
        "input-gaming" => "gamepad",
        "phone" => "phone",
        "computer" => "desktop",
        _ => "bluetooth",
    }
}

pub fn read(system: Option<&Connection>) -> Result<V> {
    let Some(bus) = system else {
        return Ok(json!({
            "present": false,
            "powered": false,
            "discoverable": false,
            "discovering": false,
            "devices": [],
            "modified": [],
        }));
    };
    let Some(objs) = objects_bluez(bus) else {
        return Ok(json!({
            "present": false,
            "powered": false,
            "discoverable": false,
            "discovering": false,
            "devices": [],
            "modified": [],
        }));
    };
    let Some((adapter_path, aprops)) = first_adapter(&objs) else {
        return Ok(json!({
            "present": false,
            "powered": false,
            "discoverable": false,
            "discovering": false,
            "devices": [],
            "modified": [],
        }));
    };

    let powered = bool_prop(aprops, "Powered");
    let discoverable = bool_prop(aprops, "Discoverable");
    let discovering = bool_prop(aprops, "Discovering");
    let alias = str_prop(aprops, "Alias");
    let address = str_prop(aprops, "Address");

    let mut devices = Vec::new();
    for (path, ifaces) in &objs {
        let Some(dev) = ifaces.get("org.bluez.Device1") else {
            continue;
        };
        let p_str = path.as_str();
        if !p_str.starts_with(&adapter_path) {
            continue;
        }
        let name = {
            let a = str_prop(dev, "Alias");
            if !a.is_empty() {
                a
            } else {
                let n = str_prop(dev, "Name");
                if !n.is_empty() {
                    n
                } else {
                    str_prop(dev, "Address")
                }
            }
        };
        let icon = str_prop(dev, "Icon");
        let battery = ifaces
            .get("org.bluez.Battery1")
            .and_then(|b| u8_prop(b, "Percentage"));
        devices.push(json!({
            "id": p_str,
            "name": name,
            "address": str_prop(dev, "Address"),
            "icon": device_kind(&icon),
            "rawIcon": icon,
            "connected": bool_prop(dev, "Connected"),
            "paired": bool_prop(dev, "Paired"),
            "trusted": bool_prop(dev, "Trusted"),
            "rssi": i16_prop(dev, "RSSI"),
            "battery": battery,
        }));
    }
    devices.sort_by(|a, b| {
        let ord = |d: &V| {
            (
                !d["connected"].as_bool().unwrap_or(false),
                !d["paired"].as_bool().unwrap_or(false),
                d["name"].as_str().unwrap_or("").to_lowercase(),
            )
        };
        ord(a).cmp(&ord(b))
    });

    let mut modified = Vec::new();
    if discoverable {
        modified.push("discoverable");
    }

    Ok(json!({
        "present": true,
        "adapter": adapter_path,
        "alias": alias,
        "address": address,
        "powered": powered,
        "discoverable": discoverable,
        "discovering": discovering,
        "devices": devices,
        "modified": modified,
    }))
}

fn require_adapter(system: Option<&Connection>) -> Result<(Connection, String)> {
    let bus = system.ok_or_else(|| failure("tool", t("Bluetooth service is not available")))?;
    let objs = objects_bluez(bus)
        .ok_or_else(|| failure("tool", t("Bluetooth service (BlueZ) is not responding")))?;
    let (path, _) =
        first_adapter(&objs).ok_or_else(|| failure("tool", t("No Bluetooth adapter")))?;
    Ok((bus.clone(), path))
}

pub fn activate(opt: &V, system: Option<&Connection>) -> Result<V> {
    let enabled = opt["enabled"]
        .as_bool()
        .ok_or_else(|| failure("input", t("Specify whether to turn Bluetooth on or off")))?;
    let (bus, path) = require_adapter(system)?;
    let p = Proxy::new(&bus, "org.bluez", path.as_str(), "org.bluez.Adapter1")?;
    p.set_property("Powered", enabled)
        .map_err(|_| failure("perm", t("Could not change Bluetooth state")))?;
    let mut data = read(Some(&bus))?;
    data["ok"] = json!(true);
    Ok(data)
}

pub fn visible(opt: &V, system: Option<&Connection>) -> Result<V> {
    let on = opt["enabled"].as_bool().ok_or_else(|| {
        failure(
            "input",
            t("Specify whether the device should be discoverable"),
        )
    })?;
    let (bus, path) = require_adapter(system)?;
    let p = Proxy::new(&bus, "org.bluez", path.as_str(), "org.bluez.Adapter1")?;
    p.set_property("Discoverable", on)
        .map_err(|_| failure("perm", t("Could not change Bluetooth discoverability")))?;
    let mut data = read(Some(&bus))?;
    data["ok"] = json!(true);
    Ok(data)
}

pub fn search(opt: &V, system: Option<&Connection>) -> Result<V> {
    let on = opt["enabled"].as_bool().unwrap_or(true);
    let (bus, path) = require_adapter(system)?;
    let p = Proxy::new(&bus, "org.bluez", path.as_str(), "org.bluez.Adapter1")?;
    let method = if on {
        "StartDiscovery"
    } else {
        "StopDiscovery"
    };
    let _ = p.call::<_, _, ()>(method, &());
    let mut data = read(Some(&bus))?;
    data["ok"] = json!(true);
    Ok(data)
}

pub fn connect(opt: &V, system: Option<&Connection>) -> Result<V> {
    let id = opt["id"]
        .as_str()
        .filter(|s| s.starts_with('/'))
        .ok_or_else(|| failure("input", t("Missing Bluetooth device")))?;
    let bus = system.ok_or_else(|| failure("tool", t("Bluetooth service is not available")))?;
    let dev = Proxy::new(bus, "org.bluez", id, "org.bluez.Device1")?;
    let paired = dev.get_property::<bool>("Paired").unwrap_or(false);
    if !paired {
        dev.call::<_, _, ()>("Pair", &()).map_err(|_| {
            failure(
                "apply",
                t("Could not pair device. Make sure it is in pairing mode."),
            )
        })?;
    }
    let _ = dev.set_property("Trusted", true);
    dev.call::<_, _, ()>("Connect", &()).map_err(|_| {
        failure(
            "apply",
            t("Could not connect to device. Make sure it is powered on and nearby."),
        )
    })?;
    let mut data = read(Some(bus))?;
    data["ok"] = json!(true);
    Ok(data)
}

pub fn disconnect(opt: &V, system: Option<&Connection>) -> Result<V> {
    let id = opt["id"]
        .as_str()
        .filter(|s| s.starts_with('/'))
        .ok_or_else(|| failure("input", t("Missing Bluetooth device")))?;
    let bus = system.ok_or_else(|| failure("tool", t("Bluetooth service is not available")))?;
    let dev = Proxy::new(bus, "org.bluez", id, "org.bluez.Device1")?;
    dev.call::<_, _, ()>("Disconnect", &())
        .map_err(|_| failure("apply", t("Could not disconnect device")))?;
    let mut data = read(Some(bus))?;
    data["ok"] = json!(true);
    Ok(data)
}

pub fn forget(opt: &V, system: Option<&Connection>) -> Result<V> {
    let id = opt["id"]
        .as_str()
        .filter(|s| s.starts_with('/'))
        .ok_or_else(|| failure("input", t("Missing Bluetooth device")))?;
    let (bus, adapter_path) = require_adapter(system)?;
    let adapter = Proxy::new(
        &bus,
        "org.bluez",
        adapter_path.as_str(),
        "org.bluez.Adapter1",
    )?;
    let obj = OwnedObjectPath::try_from(id.to_string())
        .map_err(|_| failure("input", t("Invalid device ID")))?;
    adapter
        .call::<_, _, ()>("RemoveDevice", &(obj,))
        .map_err(|_| failure("apply", t("Could not forget device")))?;
    let mut data = read(Some(&bus))?;
    data["ok"] = json!(true);
    Ok(data)
}

pub fn restore(system: Option<&Connection>) -> Result<V> {
    if let Ok((bus, path)) = require_adapter(system)
        && let Ok(p) = Proxy::new(&bus, "org.bluez", path.as_str(), "org.bluez.Adapter1")
    {
        let _ = p.set_property("Discoverable", false);
        let _ = p.call::<_, _, ()>("StopDiscovery", &());
    }
    let mut data = read(system)?;
    data["ok"] = json!(true);
    Ok(data)
}

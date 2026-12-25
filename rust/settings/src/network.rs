//! Network via D-Bus `org.freedesktop.NetworkManager`: Wi-Fi (connect, hidden, forget, QR share,
//! metered connection, priority), wired, VPN (WireGuard/OpenVPN), DNS, proxy, airplane mode, and diagnostics.
use super::*;
use std::{
    collections::HashMap,
    net::{Ipv4Addr, ToSocketAddrs},
    time::Duration,
};
use zbus::{
    blocking::{Connection, Proxy},
    zvariant::{OwnedObjectPath, OwnedValue, Value},
};

type SettingsMap = HashMap<String, HashMap<String, OwnedValue>>;

const NM_DEST: &str = "org.freedesktop.NetworkManager";
const NM_PATH: &str = "/org/freedesktop/NetworkManager";
const NM_SETTINGS_PATH: &str = "/org/freedesktop/NetworkManager/Settings";

fn nm_proxy(bus: &Connection) -> Result<Proxy<'_>> {
    Ok(Proxy::new(bus, NM_DEST, NM_PATH, NM_DEST)?)
}

fn str_v(m: &HashMap<String, OwnedValue>, k: &str) -> String {
    m.get(k)
        .and_then(|v| String::try_from(v.clone()).ok())
        .unwrap_or_default()
}

fn bytes_to_string(v: &OwnedValue) -> String {
    if let Ok(b) = Vec::<u8>::try_from(v.clone()) {
        return String::from_utf8_lossy(&b)
            .trim_end_matches('\0')
            .to_string();
    }
    String::try_from(v.clone()).unwrap_or_default()
}

fn u32_v(m: &HashMap<String, OwnedValue>, k: &str) -> Option<u32> {
    m.get(k).and_then(|v| u32::try_from(v.clone()).ok())
}

fn i32_v(m: &HashMap<String, OwnedValue>, k: &str) -> Option<i32> {
    m.get(k).and_then(|v| i32::try_from(v.clone()).ok())
}

fn bool_v(m: &HashMap<String, OwnedValue>, k: &str) -> bool {
    m.get(k)
        .and_then(|v| bool::try_from(v.clone()).ok())
        .unwrap_or(false)
}

fn u32_a_ip4(n: u32) -> String {
    // NetworkManager encodes IPv4 in network byte order (little-endian on x86_64)
    let b = n.to_ne_bytes();
    Ipv4Addr::new(b[0], b[1], b[2], b[3]).to_string()
}

fn ip4_a_u32(ip: &str) -> Option<u32> {
    let addr: Ipv4Addr = ip.trim().parse().ok()?;
    Some(u32::from_ne_bytes(addr.octets()))
}

fn read_ip_4_config(bus: &Connection, path: &str) -> V {
    if path.is_empty() || path == "/" {
        return json!({});
    }
    let Ok(p) = Proxy::new(
        bus,
        NM_DEST,
        path,
        "org.freedesktop.NetworkManager.IP4Config",
    ) else {
        return json!({});
    };
    let gateway = p.get_property::<String>("Gateway").unwrap_or_default();
    let mut address = String::new();
    let mut prefix = 0u32;
    if let Ok(arr) = p.get_property::<Vec<HashMap<String, OwnedValue>>>("AddressData")
        && let Some(first) = arr.first()
    {
        address = str_v(first, "address");
        prefix = u32_v(first, "prefix").unwrap_or(24);
    }
    let mut dns: Vec<String> = Vec::new();
    if let Ok(ns) = p.get_property::<Vec<HashMap<String, OwnedValue>>>("NameserverData") {
        for item in ns {
            let a = str_v(&item, "address");
            if !a.is_empty() {
                dns.push(a);
            }
        }
    }
    if dns.is_empty()
        && let Ok(nums) = p.get_property::<Vec<u32>>("Nameservers")
    {
        dns = nums.into_iter().map(u32_a_ip4).collect();
    }
    json!({
        "address": address,
        "prefix": prefix,
        "gateway": gateway,
        "dns": dns,
    })
}

fn read_ip_6_config(bus: &Connection, path: &str) -> String {
    if path.is_empty() || path == "/" {
        return String::new();
    }
    let Ok(p) = Proxy::new(
        bus,
        NM_DEST,
        path,
        "org.freedesktop.NetworkManager.IP6Config",
    ) else {
        return String::new();
    };
    if let Ok(arr) = p.get_property::<Vec<HashMap<String, OwnedValue>>>("AddressData")
        && let Some(first) = arr.first()
    {
        return str_v(first, "address");
    }
    String::new()
}

fn list_profiles(bus: &Connection) -> Vec<(String, SettingsMap)> {
    let Ok(settings) = Proxy::new(
        bus,
        NM_DEST,
        NM_SETTINGS_PATH,
        "org.freedesktop.NetworkManager.Settings",
    ) else {
        return Vec::new();
    };
    let Ok(paths) = settings.call::<_, _, Vec<OwnedObjectPath>>("ListConnections", &()) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for path in paths {
        if let Ok(cp) = Proxy::new(
            bus,
            NM_DEST,
            path.as_str(),
            "org.freedesktop.NetworkManager.Settings.Connection",
        ) && let Ok(map) = cp.call::<_, _, SettingsMap>("GetSettings", &())
        {
            out.push((path.as_str().to_string(), map));
        }
    }
    out
}

fn security_ap(flags: u32, wpa: u32, rsn: u32) -> &'static str {
    if rsn != 0 {
        if (rsn & 0x200) != 0 { "wpa3" } else { "wpa2" }
    } else if wpa != 0 {
        "wpa"
    } else if (flags & 0x1) != 0 {
        "wep"
    } else {
        "open"
    }
}

fn band_freq(freq: u32) -> &'static str {
    if freq >= 5900 {
        "6 GHz"
    } else if freq >= 4900 {
        "5 GHz"
    } else if freq > 0 {
        "2.4 GHz"
    } else {
        ""
    }
}

fn proxy_json_path() -> PathBuf {
    config::config_dir().join("nakar/proxy.json")
}

pub fn read_proxy() -> V {
    if let Ok(txt) = fs::read_to_string(proxy_json_path())
        && let Ok(v) = serde_json::from_str::<V>(&txt)
        && v.is_object()
    {
        return v;
    }
    let kio = config::config_dir().join("kioslaverc");
    // untranslated: from here
    let ptype = match config::ini_get(&kio, "Proxy Settings", "ProxyType").as_deref() {
        Some("1") => "manual",
        Some("2") => "auto",
        _ => "none",
    };
    // untranslated: to here
    json!({
        "mode": ptype,
        "http": config::ini_get(&kio, "Proxy Settings", "httpProxy").unwrap_or_default(), // untranslated
        "https": config::ini_get(&kio, "Proxy Settings", "httpsProxy").unwrap_or_default(), // untranslated
        "socks": config::ini_get(&kio, "Proxy Settings", "socksProxy").unwrap_or_default(), // untranslated
        "pacUrl": config::ini_get(&kio, "Proxy Settings", "Proxy Config Script").unwrap_or_default(), // untranslated
        "noProxy": config::ini_get(&kio, "Proxy Settings", "NoProxyFor").unwrap_or_else(|| "localhost,127.0.0.1".into()), // untranslated
    })
}

fn airplane_prev_path() -> PathBuf {
    config::state_dir().join("nakar/airplane-prev.json")
}

pub fn read(system: Option<&Connection>) -> Result<V> {
    let proxy = read_proxy();
    let Some(bus) = system else {
        return Ok(json!({
            "present": false,
            "airplane": false,
            "connectivity": "unknown",
            "wifi": {"present": false, "enabled": false, "networks": []},
            "wired": {"present": false, "connected": false},
            "vpns": [],
            "dns": {"mode": "auto", "servers": []},
            "proxy": proxy,
            "modified": [],
        }));
    };
    let Ok(nm) = nm_proxy(bus) else {
        return Ok(json!({
            "present": false,
            "airplane": false,
            "connectivity": "unknown",
            "wifi": {"present": false, "enabled": false, "networks": []},
            "wired": {"present": false, "connected": false},
            "vpns": [],
            "dns": {"mode": "auto", "servers": []},
            "proxy": proxy,
            "modified": [],
        }));
    };
    let Ok(wifi_enabled) = nm.get_property::<bool>("WirelessEnabled") else {
        return Ok(json!({
            "present": false,
            "airplane": false,
            "connectivity": "unknown",
            "wifi": {"present": false, "enabled": false, "networks": []},
            "wired": {"present": false, "connected": false},
            "vpns": [],
            "dns": {"mode": "auto", "servers": []},
            "proxy": proxy,
            "modified": [],
        }));
    };
    let wifi_hw = nm
        .get_property::<bool>("WirelessHardwareEnabled")
        .unwrap_or(true);
    let conn_num = nm.get_property::<u32>("Connectivity").unwrap_or(0);
    let connectivity = match conn_num {
        4 => "full",
        3 => "limited",
        2 => "portal",
        1 => "none",
        _ => "unknown",
    };

    // Conexiones activas: path -> (conn_path, uuid, type, state)
    let active_paths = nm
        .get_property::<Vec<OwnedObjectPath>>("ActiveConnections")
        .unwrap_or_default();
    let mut active_conns: HashMap<String, (String, String, u32)> = HashMap::new();
    let mut primary_conn_path = String::new();
    let mut settling = String::new();
    let primary_active = nm
        .get_property::<OwnedObjectPath>("PrimaryConnection")
        .ok()
        .map(|p| p.as_str().to_string())
        .unwrap_or_default();

    for ap in &active_paths {
        if let Ok(ac) = Proxy::new(
            bus,
            NM_DEST,
            ap.as_str(),
            "org.freedesktop.NetworkManager.Connection.Active",
        ) {
            let conn = ac
                .get_property::<OwnedObjectPath>("Connection")
                .map(|p| p.as_str().to_string())
                .unwrap_or_default();
            let ctype = ac.get_property::<String>("Type").unwrap_or_default();
            let state = ac.get_property::<u32>("State").unwrap_or(0);
            if ap.as_str() == primary_active {
                primary_conn_path = conn.clone();
            }
            // 1 and 2: connecting and connected. 0x80: brought up by another program, not ours to change
            if settling.is_empty()
                && matches!(state, 1 | 2)
                && matches!(ctype.as_str(), "802-3-ethernet" | "802-11-wireless")
                && ac.get_property::<u32>("StateFlags").unwrap_or(0) & 0x80 == 0
            {
                settling.clone_from(&conn);
            }
            active_conns.insert(conn, (ap.as_str().to_string(), ctype, state));
        }
    }

    // For a couple of seconds after any change no connection is the main one, though the network goes on
    if primary_conn_path.is_empty() {
        primary_conn_path = settling;
    }

    let profiles = list_profiles(bus);
    let mut saved_wifi: HashMap<String, (String, i32, u32, bool, Vec<String>)> = HashMap::new();
    let mut vpns = Vec::new();
    let mut dns_mode = "auto".to_string();
    let mut dns_servers: Vec<String> = Vec::new();

    for (cpath, map) in &profiles {
        let Some(conn) = map.get("connection") else {
            continue;
        };
        let ctype = str_v(conn, "type");
        let cname = str_v(conn, "id");
        let uuid = str_v(conn, "uuid");
        let priority = i32_v(conn, "autoconnect-priority").unwrap_or(0);
        let metered = u32_v(conn, "metered").unwrap_or(0);
        let ignore_auto_dns = map
            .get("ipv4")
            .is_some_and(|i| bool_v(i, "ignore-auto-dns"));
        // The modern spelling, or the one profiles from before still carry
        let custom_dns: Vec<String> = map.get("ipv4").map_or_else(Vec::new, |ip4| {
            let modern = ip4
                .get("dns-data")
                .and_then(|v| Vec::<String>::try_from(v.clone()).ok())
                .filter(|l| !l.is_empty());
            modern.unwrap_or_else(|| {
                ip4.get("dns")
                    .and_then(|v| Vec::<u32>::try_from(v.clone()).ok())
                    .map_or_else(Vec::new, |l| l.into_iter().map(u32_a_ip4).collect())
            })
        });
        if cpath == &primary_conn_path && ignore_auto_dns && !custom_dns.is_empty() {
            dns_mode = "manual".into();
            dns_servers = custom_dns.clone();
        }
        if ctype == "802-11-wireless" {
            let ssid = map
                .get("802-11-wireless")
                .and_then(|w| w.get("ssid"))
                .map(bytes_to_string)
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| cname.clone());
            saved_wifi.insert(
                ssid,
                (
                    cpath.clone(),
                    priority,
                    metered,
                    ignore_auto_dns,
                    custom_dns,
                ),
            );
        } else if ctype == "vpn" || ctype == "wireguard" {
            let active_info = active_conns.get(cpath);
            let active = active_info.is_some_and(|(_, _, st)| *st == 2 || *st == 1);
            let service = if ctype == "wireguard" {
                "WireGuard".to_string()
            } else {
                map.get("vpn")
                    .map(|v| str_v(v, "service-type"))
                    .unwrap_or_else(|| "VPN".into())
            };
            vpns.push(json!({
                "id": cpath,
                "uuid": uuid,
                "name": cname,
                "kind": if ctype == "wireguard" { "wireguard" } else { "openvpn" },
                "service": service,
                "active": active,
                "activePath": active_info.map(|(p, _, _)| p.clone()).unwrap_or_default(),
            }));
        }
    }

    // Devices (Wi-Fi and Ethernet)
    let dev_paths = nm
        .call::<_, _, Vec<OwnedObjectPath>>("GetDevices", &())
        .unwrap_or_default();
    let mut wifi_present = false;
    let mut wifi_iface = String::new();
    let mut wifi_mac = String::new();
    let mut wifi_connected = false;
    let mut wifi_ssid = String::new();
    let mut wifi_strength = 0u8;
    let mut wifi_ip4 = json!({});
    let mut wifi_ip6 = String::new();
    let mut wifi_networks: Vec<V> = Vec::new();
    let mut wifi_dev_path = String::new();

    let mut wired_present = false;
    let mut wired_connected = false;
    let mut wired_iface = String::new();
    let mut wired_mac = String::new();
    let mut wired_speed = 0u32;
    let mut wired_ip4 = json!({});
    let mut wired_ip6 = String::new();

    for dp in dev_paths {
        let Ok(dev) = Proxy::new(
            bus,
            NM_DEST,
            dp.as_str(),
            "org.freedesktop.NetworkManager.Device",
        ) else {
            continue;
        };
        let dtype = dev.get_property::<u32>("DeviceType").unwrap_or(0);
        let state = dev.get_property::<u32>("State").unwrap_or(0);
        let iface = dev.get_property::<String>("Interface").unwrap_or_default();
        let ip4_p = dev
            .get_property::<OwnedObjectPath>("Ip4Config")
            .map(|p| p.as_str().to_string())
            .unwrap_or_default();
        let ip6_p = dev
            .get_property::<OwnedObjectPath>("Ip6Config")
            .map(|p| p.as_str().to_string())
            .unwrap_or_default();

        if dtype == 2 && !wifi_present {
            wifi_present = true;
            wifi_dev_path = dp.as_str().to_string();
            wifi_iface = iface;
            wifi_connected = state == 100;
            if wifi_connected {
                wifi_ip4 = read_ip_4_config(bus, &ip4_p);
                wifi_ip6 = read_ip_6_config(bus, &ip6_p);
            }
            if let Ok(wdev) = Proxy::new(
                bus,
                NM_DEST,
                dp.as_str(),
                "org.freedesktop.NetworkManager.Device.Wireless",
            ) {
                wifi_mac = wdev.get_property::<String>("HwAddress").unwrap_or_default();
                let active_ap = wdev
                    .get_property::<OwnedObjectPath>("ActiveAccessPoint")
                    .map(|p| p.as_str().to_string())
                    .unwrap_or_default();
                let aps = wdev
                    .call::<_, _, Vec<OwnedObjectPath>>("GetAllAccessPoints", &())
                    .or_else(|_| wdev.get_property::<Vec<OwnedObjectPath>>("AccessPoints"))
                    .unwrap_or_default();

                let mut by_ssid: HashMap<String, V> = HashMap::new();
                for ap_path in aps {
                    let Ok(ap) = Proxy::new(
                        bus,
                        NM_DEST,
                        ap_path.as_str(),
                        "org.freedesktop.NetworkManager.AccessPoint",
                    ) else {
                        continue;
                    };
                    let raw_ssid = ap.get_property::<Vec<u8>>("Ssid").unwrap_or_default();
                    let ssid = String::from_utf8_lossy(&raw_ssid).trim().to_string();
                    if ssid.is_empty() {
                        continue;
                    }
                    let strength = ap.get_property::<u8>("Strength").unwrap_or(0);
                    let freq = ap.get_property::<u32>("Frequency").unwrap_or(0);
                    let flags = ap.get_property::<u32>("Flags").unwrap_or(0);
                    let wpa = ap.get_property::<u32>("WpaFlags").unwrap_or(0);
                    let rsn = ap.get_property::<u32>("RsnFlags").unwrap_or(0);
                    let sec = security_ap(flags, wpa, rsn);
                    let is_active = ap_path.as_str() == active_ap && wifi_connected;
                    if is_active {
                        wifi_ssid = ssid.clone();
                        wifi_strength = strength;
                    }
                    let saved = saved_wifi.get(&ssid);
                    let entry = json!({
                        "ssid": ssid,
                        "apPath": ap_path.as_str(),
                        "strength": strength,
                        "band": band_freq(freq),
                        "security": sec,
                        "secure": sec != "open",
                        "connected": is_active,
                        "saved": saved.is_some(),
                        "connPath": saved.map(|s| s.0.clone()).unwrap_or_default(),
                        "priority": saved.map_or(0, |s| s.1),
                        "metered": saved.is_some_and(|s| s.2 == 1),
                    });
                    let replace = match by_ssid.get(&ssid) {
                        None => true,
                        Some(old) => {
                            is_active
                                || (!old["connected"].as_bool().unwrap_or(false)
                                    && strength > old["strength"].as_u64().unwrap_or(0) as u8)
                        }
                    };
                    if replace {
                        by_ssid.insert(ssid, entry);
                    }
                }
                wifi_networks = by_ssid.into_values().collect();
                wifi_networks.sort_by(|a, b| {
                    (
                        !a["connected"].as_bool().unwrap_or(false),
                        !a["saved"].as_bool().unwrap_or(false),
                        std::cmp::Reverse(a["strength"].as_u64().unwrap_or(0)),
                        a["ssid"].as_str().unwrap_or("").to_lowercase(),
                    )
                        .cmp(&(
                            !b["connected"].as_bool().unwrap_or(false),
                            !b["saved"].as_bool().unwrap_or(false),
                            std::cmp::Reverse(b["strength"].as_u64().unwrap_or(0)),
                            b["ssid"].as_str().unwrap_or("").to_lowercase(),
                        ))
                });
            }
        } else if dtype == 1 && !wired_present {
            wired_present = true;
            wired_iface = iface;
            wired_connected = state == 100;
            if let Ok(edev) = Proxy::new(
                bus,
                NM_DEST,
                dp.as_str(),
                "org.freedesktop.NetworkManager.Device.Wired",
            ) {
                wired_mac = edev.get_property::<String>("HwAddress").unwrap_or_default();
                wired_speed = edev.get_property::<u32>("Speed").unwrap_or(0);
            }
            if wired_connected {
                wired_ip4 = read_ip_4_config(bus, &ip4_p);
                wired_ip6 = read_ip_6_config(bus, &ip6_p);
            }
        }
    }

    if dns_servers.is_empty() {
        let src = if wired_connected {
            &wired_ip4
        } else {
            &wifi_ip4
        };
        if let Some(arr) = src["dns"].as_array() {
            dns_servers = arr
                .iter()
                .filter_map(V::as_str)
                .map(ToString::to_string)
                .collect();
        }
    }

    let bt_on = bluetooth::read(system)
        .ok()
        .is_some_and(|b| b["powered"].as_bool().unwrap_or(false));
    let airplane = wifi_present && !wifi_enabled && !bt_on;

    let mut modified = Vec::new();
    if airplane {
        modified.push("airplane");
    }
    if dns_mode != "auto" {
        modified.push("dns");
    }
    if proxy["mode"].as_str().unwrap_or("none") != "none" {
        modified.push("proxy");
    }

    Ok(json!({
        "present": true,
        "airplane": airplane,
        "connectivity": connectivity,
        "primaryConnection": primary_conn_path,
        "wifi": {
            "present": wifi_present,
            "devicePath": wifi_dev_path,
            "enabled": wifi_enabled,
            "hardwareEnabled": wifi_hw,
            "interface": wifi_iface,
            "mac": wifi_mac,
            "connected": wifi_connected,
            "ssid": wifi_ssid,
            "strength": wifi_strength,
            "ip4": wifi_ip4,
            "ip6": wifi_ip6,
            "networks": wifi_networks,
        },
        "wired": {
            "present": wired_present,
            "connected": wired_connected,
            "interface": wired_iface,
            "mac": wired_mac,
            "speedMbps": wired_speed,
            "ip4": wired_ip4,
            "ip6": wired_ip6,
        },
        "vpns": vpns,
        "dns": {
            "mode": dns_mode,
            "preset": preset_of(&dns_mode, &dns_servers),
            "servers": dns_servers,
        },
        "proxy": proxy,
        "modified": modified,
    }))
}

pub fn wifi_activate(opt: &V, system: Option<&Connection>) -> Result<V> {
    let enabled = opt["enabled"]
        .as_bool()
        .ok_or_else(|| failure("input", t("Specify whether to turn Wi-Fi on or off")))?;
    let bus = system.ok_or_else(|| failure("tool", t("NetworkManager is not available")))?;
    let nm = nm_proxy(bus)?;
    nm.set_property("WirelessEnabled", enabled)
        .map_err(|_| failure("perm", t("Could not change Wi-Fi state")))?;
    let mut data = read(Some(bus))?;
    data["ok"] = json!(true);
    Ok(data)
}

pub fn wifi_scan(system: Option<&Connection>) -> Result<V> {
    let bus = system.ok_or_else(|| failure("tool", t("NetworkManager is not available")))?;
    let cur = read(Some(bus))?;
    let dev_path = cur["wifi"]["devicePath"].as_str().unwrap_or("");
    if !dev_path.is_empty()
        && let Ok(wdev) = Proxy::new(
            bus,
            NM_DEST,
            dev_path,
            "org.freedesktop.NetworkManager.Device.Wireless",
        )
    {
        let opts: HashMap<&str, Value<'_>> = HashMap::new();
        let _ = wdev.call::<_, _, ()>("RequestScan", &(opts,));
    }
    let mut data = read(Some(bus))?;
    data["ok"] = json!(true);
    Ok(data)
}

pub fn wifi_connect(opt: &V, system: Option<&Connection>) -> Result<V> {
    let ssid = opt["ssid"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| failure("input", t("Enter the Wi-Fi network name")))?;
    let password = opt["password"].as_str().unwrap_or("");
    let hidden = opt["hidden"].as_bool().unwrap_or(false);
    let bus = system.ok_or_else(|| failure("tool", t("NetworkManager is not available")))?;
    let cur = read(Some(bus))?;
    let dev_path_str = cur["wifi"]["devicePath"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| failure("tool", t("No Wi-Fi adapter available")))?;
    let nm = nm_proxy(bus)?;
    let dev_obj = OwnedObjectPath::try_from(dev_path_str.to_string())?;

    // If a saved profile already exists and no new password was requested, activate the existing profile.
    let existing = cur["wifi"]["networks"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|n| n["ssid"].as_str() == Some(ssid));
    let conn_path = existing
        .and_then(|n| n["connPath"].as_str())
        .filter(|s| !s.is_empty());
    let ap_path_str = existing
        .and_then(|n| n["apPath"].as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("/");
    let ap_obj = OwnedObjectPath::try_from(ap_path_str.to_string())?;

    if let Some(cp) = conn_path
        && password.is_empty()
    {
        let conn_obj = OwnedObjectPath::try_from(cp.to_string())?;
        nm.call::<_, _, OwnedObjectPath>("ActivateConnection", &(conn_obj, dev_obj, ap_obj))
            .map_err(|_| failure("apply", t("Could not connect to Wi-Fi network")))?;
    } else {
        let mut conn_sec: HashMap<&str, Value<'_>> = HashMap::new();
        conn_sec.insert("id", Value::from(ssid));
        conn_sec.insert("type", Value::from("802-11-wireless"));
        conn_sec.insert("autoconnect", Value::from(true));

        let mut wifi_sec: HashMap<&str, Value<'_>> = HashMap::new();
        wifi_sec.insert("ssid", Value::from(ssid.as_bytes().to_vec()));
        wifi_sec.insert("mode", Value::from("infrastructure"));
        if hidden {
            wifi_sec.insert("hidden", Value::from(true));
        }

        let mut settings: HashMap<&str, HashMap<&str, Value<'_>>> = HashMap::new();
        settings.insert("connection", conn_sec);
        settings.insert("802-11-wireless", wifi_sec);

        if !password.is_empty() {
            let mut sec: HashMap<&str, Value<'_>> = HashMap::new();
            sec.insert("key-mgmt", Value::from("wpa-psk"));
            sec.insert("psk", Value::from(password));
            settings.insert("802-11-wireless-security", sec);
        }

        nm.call::<_, _, (OwnedObjectPath, OwnedObjectPath)>(
            "AddAndActivateConnection",
            &(settings, dev_obj, ap_obj),
        )
        .map_err(|_| {
            failure(
                "apply",
                t("Could not connect to Wi-Fi. Check the password or signal range."),
            )
        })?;
    }

    let mut data = read(Some(bus))?;
    data["ok"] = json!(true);
    Ok(data)
}

pub fn wifi_disconnect(system: Option<&Connection>) -> Result<V> {
    let bus = system.ok_or_else(|| failure("tool", t("NetworkManager is not available")))?;
    let cur = read(Some(bus))?;
    let dev_path = cur["wifi"]["devicePath"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| failure("tool", t("No Wi-Fi adapter")))?;
    let dev = Proxy::new(
        bus,
        NM_DEST,
        dev_path,
        "org.freedesktop.NetworkManager.Device",
    )?;
    dev.call::<_, _, ()>("Disconnect", &())
        .map_err(|_| failure("apply", t("Could not disconnect from Wi-Fi")))?;
    let mut data = read(Some(bus))?;
    data["ok"] = json!(true);
    Ok(data)
}

pub fn wifi_forget(opt: &V, system: Option<&Connection>) -> Result<V> {
    let ssid = opt["ssid"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| failure("input", t("Specify which Wi-Fi network to forget")))?;
    let bus = system.ok_or_else(|| failure("tool", t("NetworkManager is not available")))?;
    let profiles = list_profiles(bus);
    let mut deleted = false;
    for (cpath, map) in profiles {
        let is_wifi = map
            .get("connection")
            .is_some_and(|c| str_v(c, "type") == "802-11-wireless");
        if !is_wifi {
            continue;
        }
        let p_ssid = map
            .get("802-11-wireless")
            .and_then(|w| w.get("ssid"))
            .map(bytes_to_string)
            .unwrap_or_default();
        if p_ssid == ssid
            && let Ok(cp) = Proxy::new(
                bus,
                NM_DEST,
                cpath.as_str(),
                "org.freedesktop.NetworkManager.Settings.Connection",
            )
            && cp.call::<_, _, ()>("Delete", &()).is_ok()
        {
            deleted = true;
        }
    }
    ensure!(deleted, failure("format", t("That network was not saved")));
    let mut data = read(Some(bus))?;
    data["ok"] = json!(true);
    Ok(data)
}

fn update_profile(
    bus: &Connection,
    cpath: &str,
    mutator: impl FnOnce(&mut HashMap<String, HashMap<String, OwnedValue>>),
) -> Result<()> {
    let cp = Proxy::new(
        bus,
        NM_DEST,
        cpath,
        "org.freedesktop.NetworkManager.Settings.Connection",
    )?;
    let mut map: SettingsMap = cp
        .call("GetSettings", &())
        .map_err(|_| failure("perm", t("Could not read network profile")))?;
    mutator(&mut map);
    cp.call::<_, _, ()>("Update", &(map,))
        .map_err(|_| failure("perm", t("Could not save network profile")))?;
    Ok(())
}

pub fn wifi_options(opt: &V, system: Option<&Connection>) -> Result<V> {
    let ssid = opt["ssid"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| failure("input", t("Missing network name")))?;
    let bus = system.ok_or_else(|| failure("tool", t("NetworkManager is not available")))?;
    let profiles = list_profiles(bus);
    let cpath = profiles
        .iter()
        .find(|(_, map)| {
            map.get("802-11-wireless")
                .and_then(|w| w.get("ssid"))
                .map(bytes_to_string)
                .as_deref()
                == Some(ssid)
        })
        .map(|(p, _)| p.clone())
        .ok_or_else(|| failure("format", t("That network has no saved profile")))?;

    update_profile(bus, &cpath, |map| {
        let conn = map.entry("connection".into()).or_default();
        if let Some(metered) = opt["metered"].as_bool() {
            let v: u32 = if metered { 1 } else { 2 };
            conn.insert("metered".into(), OwnedValue::from(v));
        }
        if let Some(prio) = opt["priority"].as_i64() {
            let v = prio.clamp(-999, 999) as i32;
            conn.insert("autoconnect-priority".into(), OwnedValue::from(v));
        }
    })?;

    let mut data = read(Some(bus))?;
    data["ok"] = json!(true);
    Ok(data)
}

pub fn wifi_qr(opt: &V, system: Option<&Connection>) -> Result<V> {
    let ssid = opt["ssid"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| failure("input", t("Specify the Wi-Fi network to share")))?;
    let mut psk = opt["password"].as_str().unwrap_or("").to_string();
    let mut sec = "wpa2".to_string();
    let mut hidden = false;

    if let Some(bus) = system {
        let profiles = list_profiles(bus);
        if let Some((cpath, map)) = profiles.iter().find(|(_, map)| {
            map.get("802-11-wireless")
                .and_then(|w| w.get("ssid"))
                .map(bytes_to_string)
                .as_deref()
                == Some(ssid)
        }) {
            hidden = map
                .get("802-11-wireless")
                .is_some_and(|w| bool_v(w, "hidden"));
            if !map.contains_key("802-11-wireless-security") {
                sec = "open".into();
            } else if psk.is_empty()
                && let Ok(cp) = Proxy::new(
                    bus,
                    NM_DEST,
                    cpath.as_str(),
                    "org.freedesktop.NetworkManager.Settings.Connection",
                )
                && let Ok(secrets) =
                    cp.call::<_, _, SettingsMap>("GetSecrets", &("802-11-wireless-security",))
                && let Some(s) = secrets.get("802-11-wireless-security")
            {
                psk = str_v(s, "psk");
            }
        }
    }

    let mut qr = qr::wifi_qr_json(ssid, &psk, &sec, hidden)
        .ok_or_else(|| failure("input", t("Network details are too long for a QR code")))?;
    qr["ok"] = json!(true);
    qr["ssid"] = json!(ssid);
    qr["security"] = json!(sec);
    Ok(qr)
}

/// The well-known ones, with their addresses on both networks.
const RESOLVERS: &[(&str, [&str; 2], [&str; 2])] = &[
    (
        "cloudflare",
        ["1.1.1.1", "1.0.0.1"],
        ["2606:4700:4700::1111", "2606:4700:4700::1001"],
    ),
    (
        "quad9",
        ["9.9.9.9", "149.112.112.112"],
        ["2620:fe::fe", "2620:fe::9"],
    ),
    (
        "google",
        ["8.8.8.8", "8.8.4.4"],
        ["2001:4860:4860::8888", "2001:4860:4860::8844"],
    ),
];

fn preset_of(mode: &str, servers: &[String]) -> &'static str {
    if mode != "manual" {
        return "auto";
    }
    RESOLVERS
        .iter()
        .find(|(_, four, _)| servers.iter().eq(four.iter()))
        .map_or("custom", |r| r.0)
}

/// The connections already on take the change without being cut.
fn reapply(bus: &Connection, cpath: &str) {
    let Ok(nm) = nm_proxy(bus) else { return };
    let actives = nm
        .get_property::<Vec<OwnedObjectPath>>("ActiveConnections")
        .unwrap_or_default();
    for active in actives {
        let Ok(p) = Proxy::new(
            bus,
            NM_DEST,
            active.as_str(),
            "org.freedesktop.NetworkManager.Connection.Active",
        ) else {
            continue;
        };
        if p.get_property::<OwnedObjectPath>("Connection")
            .is_ok_and(|c| c.as_str() == cpath)
        {
            for device in p
                .get_property::<Vec<OwnedObjectPath>>("Devices")
                .unwrap_or_default()
            {
                if let Ok(d) = Proxy::new(
                    bus,
                    NM_DEST,
                    device.as_str(),
                    "org.freedesktop.NetworkManager.Device",
                ) {
                    let _ = d.call::<_, _, ()>("Reapply", &(SettingsMap::new(), 0u64, 0u32));
                }
            }
        }
    }
}

pub fn dns_apply(opt: &V, system: Option<&Connection>) -> Result<V> {
    let known = opt["preset"]
        .as_str()
        .and_then(|p| RESOLVERS.iter().find(|r| r.0 == p));
    let mode = match opt["preset"].as_str() {
        Some("auto") => "auto",
        Some(_) => "manual",
        None => opt["mode"].as_str().unwrap_or("auto"),
    };
    let six: Vec<String> =
        known.map_or_else(Vec::new, |r| r.2.iter().map(ToString::to_string).collect());
    let chosen = known.map_or_else(|| opt["servers"].clone(), |r| json!(r.1));
    let servers: Vec<String> = chosen
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(V::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .collect();
    if mode == "manual" {
        ensure!(
            !servers.is_empty(),
            failure(
                "input",
                t("Enter at least one valid DNS address (e.g. 1.1.1.1)")
            )
        );
        for s in &servers {
            ip4_a_u32(s).ok_or_else(|| {
                failure(
                    "input",
                    nakar_language::tr!("Invalid DNS address: {address}", address = s),
                )
            })?;
        }
    }

    let bus = system.ok_or_else(|| failure("tool", t("NetworkManager is not available")))?;
    let cur = read(Some(bus))?;
    let cpath = opt["connPath"]
        .as_str()
        .filter(|s| !s.is_empty())
        .or_else(|| cur["primaryConnection"].as_str().filter(|s| !s.is_empty()))
        .ok_or_else(|| failure("apply", t("No active connection to change DNS on")))?;

    update_profile(bus, cpath, |map| {
        for (which, list) in [("ipv4", &servers), ("ipv6", &six)] {
            let ip = map.entry(which.into()).or_default();
            // NetworkManager says it twice, in two ways: the old one must not stay behind contradicting the new one
            ip.remove("dns");
            ip.remove("dns-data");
            // Without its own addresses, the router's would slip in through the other network
            ip.insert("ignore-auto-dns".into(), OwnedValue::from(mode == "manual"));
            if mode == "manual"
                && !list.is_empty()
                && let Ok(ov) = OwnedValue::try_from(Value::from(list.clone()))
            {
                ip.insert("dns-data".into(), ov);
            }
        }
    })?;
    reapply(bus, cpath);

    let mut data = read(Some(bus))?;
    data["ok"] = json!(true);
    Ok(data)
}

/// KDE's programs and Chromium read the file above. Firefox, GTK programs and Flatpak ones ask here.
fn tell_the_rest(proxy: &V) {
    let word = |v: &str| format!("'{}'", v.replace(['\\', '\''], ""));
    let write = |key: &str, value: String| {
        let _ = std::process::Command::new("dconf") // untranslated
            .args(["write", &format!("/system/proxy/{key}"), &value])
            .stderr(std::process::Stdio::null())
            .status();
    };
    let text = |key: &str| proxy[key].as_str().unwrap_or("");
    for (kind, key) in [("http", "http"), ("https", "https"), ("socks", "socks")] {
        let whole = text(key);
        let bare = whole.split_once("://").map_or(whole, |(_, r)| r);
        let (host, port) = bare
            .trim_end_matches('/')
            .rsplit_once(':')
            .unwrap_or((bare, "8080"));
        write(&format!("{kind}/host"), word(host));
        write(
            &format!("{kind}/port"),
            port.parse::<u16>().unwrap_or(8080).to_string(),
        );
    }
    write("autoconfig-url", word(text("pacUrl")));
    let away: Vec<String> = text("noProxy")
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(word)
        .collect();
    write("ignore-hosts", format!("[{}]", away.join(", ")));
    // The last one: when it changes, everything else is already in place
    write("mode", word(text("mode")));
}

pub fn proxy_apply(opt: &V, system: Option<&Connection>) -> Result<V> {
    let mode = opt["mode"].as_str().unwrap_or("none");
    ensure!(
        matches!(mode, "none" | "manual" | "auto"),
        failure("input", t("Invalid proxy mode"))
    );
    let http = opt["http"].as_str().unwrap_or("").trim().to_string();
    let https = opt["https"].as_str().unwrap_or("").trim().to_string();
    let socks = opt["socks"].as_str().unwrap_or("").trim().to_string();
    let pac = opt["pacUrl"].as_str().unwrap_or("").trim().to_string();
    let no_proxy = opt["noProxy"]
        .as_str()
        .unwrap_or("localhost,127.0.0.1")
        .trim()
        .to_string();

    if mode == "auto" {
        ensure!(
            !pac.is_empty(),
            failure("input", t("Specify the automatic PAC file URL"))
        );
    }
    // One address is for everything, unless told otherwise
    let https = if https.is_empty() {
        http.clone()
    } else {
        https
    };

    let obj = json!({
        "mode": mode,
        "http": http,
        "https": https,
        "socks": socks,
        "pacUrl": pac,
        "noProxy": no_proxy,
    });
    config::write_atomic(
        &proxy_json_path(),
        serde_json::to_string_pretty(&obj)?.as_bytes(),
    )?;

    let ptype = match mode {
        "manual" => "1",
        "auto" => "2",
        _ => "0",
    };
    let kio = config::config_dir().join("kioslaverc");
    config::ini_patch(
        &kio,
        &[
            ("Proxy Settings", "ProxyType", Some(ptype.into())), // untranslated
            ("Proxy Settings", "httpProxy", Some(http)),         // untranslated
            ("Proxy Settings", "httpsProxy", Some(https)),       // untranslated
            ("Proxy Settings", "socksProxy", Some(socks)),       // untranslated
            ("Proxy Settings", "Proxy Config Script", Some(pac)), // untranslated
            ("Proxy Settings", "NoProxyFor", Some(no_proxy.clone())), // untranslated
        ],
    )?;
    tell_the_rest(&obj);

    let mut data = read(system)?;
    data["ok"] = json!(true);
    Ok(data)
}

pub fn airplane(opt: &V, system: Option<&Connection>) -> Result<V> {
    let on = opt["enabled"].as_bool().ok_or_else(|| {
        failure(
            "input",
            t("Specify whether to turn airplane mode on or off"),
        )
    })?;
    let bus = system.ok_or_else(|| failure("tool", t("NetworkManager is not available")))?;
    let nm = nm_proxy(bus)?;

    if on {
        let prev_wifi = nm.get_property::<bool>("WirelessEnabled").unwrap_or(true);
        let prev_bt = bluetooth::read(Some(bus))
            .ok()
            .is_some_and(|b| b["powered"].as_bool().unwrap_or(false));
        let prev = json!({"wifi": prev_wifi, "bluetooth": prev_bt});
        let _ = config::write_atomic(&airplane_prev_path(), prev.to_string().as_bytes());
        let _ = nm.set_property("WirelessEnabled", false);
        let _ = bluetooth::activate(&json!({"enabled": false}), Some(bus));
    } else {
        let prev: V = fs::read_to_string(airplane_prev_path())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_else(|| json!({"wifi": true, "bluetooth": false}));
        let _ = nm.set_property("WirelessEnabled", prev["wifi"].as_bool().unwrap_or(true));
        if prev["bluetooth"].as_bool().unwrap_or(false) {
            let _ = bluetooth::activate(&json!({"enabled": true}), Some(bus));
        }
    }

    let mut data = read(Some(bus))?;
    data["ok"] = json!(true);
    Ok(data)
}

/// Parses a WireGuard `.conf` or OpenVPN `.ovpn` file and imports the VPN into NetworkManager.
pub fn vpn_import(opt: &V, system: Option<&Connection>) -> Result<V> {
    let path_str = opt["path"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            failure(
                "input",
                t("Choose a .conf (WireGuard) or .ovpn (OpenVPN) file"),
            )
        })?;
    let path = Path::new(path_str);
    ensure!(path.is_file(), failure("format", t("VPN file not found")));
    let text =
        fs::read_to_string(path).map_err(|_| failure("format", t("Could not read VPN file")))?;
    let name = opt["name"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .unwrap_or_else(|| {
            path.file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| "VPN".into())
        });

    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let es_wg = ext == "conf" || (text.contains("[Interface]") && text.contains("PrivateKey"));
    let es_ovpn =
        !es_wg && (ext == "ovpn" || text.lines().any(|l| l.trim().starts_with("remote ")));
    ensure!(
        es_wg || es_ovpn,
        failure(
            "format",
            t("This file does not look like a valid WireGuard (.conf) or OpenVPN (.ovpn) config")
        )
    );

    let bus = system.ok_or_else(|| failure("tool", t("NetworkManager is not available")))?;
    let settings_proxy = Proxy::new(
        bus,
        NM_DEST,
        NM_SETTINGS_PATH,
        "org.freedesktop.NetworkManager.Settings",
    )?;

    let mut settings: HashMap<String, HashMap<String, Value<'_>>> = HashMap::new();
    let mut conn = HashMap::new();
    conn.insert("id".into(), Value::from(name.clone()));
    conn.insert("autoconnect".into(), Value::from(false));

    if es_wg {
        let mut priv_key = String::new();
        let mut address = String::new();
        let mut endpoint = String::new();
        let mut pub_key = String::new();
        for raw in text.lines() {
            let l = raw.split('#').next().unwrap_or("").trim();
            if let Some((k, v)) = l.split_once('=') {
                match k.trim().to_ascii_lowercase().as_str() {
                    "privatekey" => priv_key = v.trim().to_string(),
                    "address" => address = v.trim().to_string(),
                    "endpoint" => endpoint = v.trim().to_string(),
                    "publickey" => pub_key = v.trim().to_string(),
                    _ => {}
                }
            }
        }
        ensure!(
            !priv_key.is_empty() && !pub_key.is_empty(),
            failure(
                "format",
                t("Missing PrivateKey or PublicKey in WireGuard file")
            )
        );
        conn.insert("type".into(), Value::from("wireguard"));
        conn.insert(
            "interface-name".into(),
            Value::from(
                name.chars()
                    .filter(|c| c.is_ascii_alphanumeric())
                    .take(12)
                    .collect::<String>(),
            ),
        );
        let mut wg = HashMap::new();
        wg.insert("private-key".into(), Value::from(priv_key));
        if !endpoint.is_empty() {
            wg.insert("peer-endpoint".into(), Value::from(endpoint));
        }
        wg.insert("peer-public-key".into(), Value::from(pub_key));
        if !address.is_empty() {
            wg.insert("address".into(), Value::from(address));
        }
        settings.insert("connection".into(), conn);
        settings.insert("wireguard".into(), wg);
    } else {
        let mut remote = String::new();
        let mut port = "1194".to_string();
        let mut proto = "udp".to_string();
        for raw in text.lines() {
            let l = raw.trim();
            if l.starts_with('#') || l.starts_with(';') {
                continue;
            }
            let parts: Vec<&str> = l.split_whitespace().collect();
            match parts.as_slice() {
                ["remote", host, p, ..] => {
                    remote = (*host).to_string();
                    port = (*p).to_string();
                }
                ["remote", host] => remote = (*host).to_string(),
                ["port", p] => port = (*p).to_string(),
                ["proto", pr] => proto = pr.to_ascii_lowercase(),
                _ => {}
            }
        }
        ensure!(
            !remote.is_empty(),
            failure("format", t("Missing “remote” server in OpenVPN file"))
        );
        conn.insert("type".into(), Value::from("vpn"));
        let mut vpn = HashMap::new();
        vpn.insert(
            "service-type".into(),
            Value::from("org.freedesktop.NetworkManager.openvpn"),
        );
        let mut data_map: HashMap<String, String> = HashMap::new();
        data_map.insert("remote".into(), remote);
        data_map.insert("port".into(), port);
        data_map.insert(
            "proto-tcp".into(),
            if proto.starts_with("tcp") {
                "yes"
            } else {
                "no"
            }
            .into(),
        );
        data_map.insert("source-file".into(), path_str.to_string());
        vpn.insert("data".into(), Value::from(data_map));
        settings.insert("connection".into(), conn);
        settings.insert("vpn".into(), vpn);
    }

    settings_proxy
        .call::<_, _, OwnedObjectPath>("AddConnection", &(settings,))
        .map_err(|_| failure("apply", t("NetworkManager could not save the VPN profile")))?;

    let mut data = read(Some(bus))?;
    data["ok"] = json!(true);
    data["imported"] = json!(name);
    Ok(data)
}

pub fn vpn_connect(opt: &V, system: Option<&Connection>) -> Result<V> {
    let id = opt["id"]
        .as_str()
        .filter(|s| s.starts_with('/'))
        .ok_or_else(|| failure("input", t("Missing VPN")))?;
    let active = opt["active"].as_bool().unwrap_or(true);
    let bus = system.ok_or_else(|| failure("tool", t("NetworkManager is not available")))?;
    let nm = nm_proxy(bus)?;

    if active {
        let conn_obj = OwnedObjectPath::try_from(id.to_string())?;
        let root = OwnedObjectPath::try_from("/".to_string())?;
        nm.call::<_, _, OwnedObjectPath>("ActivateConnection", &(conn_obj, root.clone(), root))
            .map_err(|_| failure("apply", t("Could not activate VPN")))?;
    } else {
        let cur = read(Some(bus))?;
        let active_path = cur["vpns"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|v| v["id"].as_str() == Some(id))
            .and_then(|v| v["activePath"].as_str())
            .filter(|s| s.starts_with('/'));
        if let Some(ap) = active_path {
            let obj = OwnedObjectPath::try_from(ap.to_string())?;
            nm.call::<_, _, ()>("DeactivateConnection", &(obj,))
                .map_err(|_| failure("apply", t("Could not disconnect VPN")))?;
        }
    }

    let mut data = read(Some(bus))?;
    data["ok"] = json!(true);
    Ok(data)
}

pub fn vpn_forget(opt: &V, system: Option<&Connection>) -> Result<V> {
    let id = opt["id"]
        .as_str()
        .filter(|s| s.starts_with('/'))
        .ok_or_else(|| failure("input", t("Missing VPN")))?;
    let bus = system.ok_or_else(|| failure("tool", t("NetworkManager is not available")))?;
    let cp = Proxy::new(
        bus,
        NM_DEST,
        id,
        "org.freedesktop.NetworkManager.Settings.Connection",
    )?;
    cp.call::<_, _, ()>("Delete", &())
        .map_err(|_| failure("apply", t("Could not delete VPN profile")))?;
    let mut data = read(Some(bus))?;
    data["ok"] = json!(true);
    Ok(data)
}

/// Step-by-step "Why don't I have internet" diagnostics.
pub fn diagnostic(system: Option<&Connection>) -> Result<V> {
    let state = read(system)?;
    let mock: Option<V> = env::var("NAKAR_NET_DIAG_MOCK")
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok());

    let mut steps = Vec::new();
    let mut problem: Option<(&str, &str)> = None;

    // Step 1: Service and airplane mode
    if !state["present"].as_bool().unwrap_or(false) {
        steps.push(json!({
            "id": "service", "title": t("Network service"), "status": "fail",
            "detail": t("NetworkManager is not responding on this computer."),
            "fix": t("Make sure the network service is running.")
        }));
        return Ok(json!({
            "ok": true, "healthy": false,
            "summary": t("The network service is not responding."),
            "steps": steps,
        }));
    }
    let airplane = state["airplane"].as_bool().unwrap_or(false);
    let wifi_en = state["wifi"]["enabled"].as_bool().unwrap_or(false);
    let wired_on = state["wired"]["connected"].as_bool().unwrap_or(false);
    if airplane && !wired_on {
        steps.push(json!({
            "id": "airplane", "title": t("Airplane mode & adapters"), "status": "fail",
            "detail": t("Airplane mode is on and blocking wireless connections."),
            "fix": t("Turn off airplane mode to reconnect."),
            "action": "airplane_off"
        }));
        problem.get_or_insert((
            t("Airplane mode is on."),
            t("Turn it off to restore Wi-Fi."),
        ));
    } else if !wifi_en && !wired_on {
        steps.push(json!({
            "id": "airplane", "title": t("Wi-Fi adapter or cable"), "status": "fail",
            "detail": t("Wi-Fi is off and no Ethernet cable is plugged in."),
            "fix": t("Turn on Wi-Fi or plug in an Ethernet cable."),
            "action": "wifi_on"
        }));
        problem.get_or_insert((
            t("Wi-Fi is off and no cable is connected."),
            t("Turn on Wi-Fi to choose your network."),
        ));
    } else {
        steps.push(json!({
            "id": "airplane", "title": t("Network adapters"), "status": "ok",
            "detail": if wired_on { t("Ethernet cable detected.") } else { t("Wi-Fi adapter is on.") }
        }));
    }

    // Step 2: Local link
    let wifi_on = state["wifi"]["connected"].as_bool().unwrap_or(false);
    let linked = wired_on || wifi_on;
    if !linked {
        steps.push(json!({
            "id": "link", "title": t("Router connection"), "status": if problem.is_some() { "skip" } else { "fail" },
            "detail": t("You are not connected to any Wi-Fi or wired network."),
            "fix": t("Pick a Wi-Fi network from the list or check your Ethernet cable.")
        }));
        problem.get_or_insert((
            t("Not connected to any network."),
            t("Connect to a Wi-Fi network or check your cable."),
        ));
    } else {
        let desc = if wired_on {
            nakar_language::tr!(
                "Connected by cable ({name}).",
                name = state["wired"]["interface"].as_str().unwrap_or("eth")
            )
        } else {
            nakar_language::tr!(
                "Connected to “{name}” ({signal}%).",
                name = state["wifi"]["ssid"].as_str().unwrap_or("Wi-Fi"),
                signal = state["wifi"]["strength"].as_u64().unwrap_or(0)
            )
        };
        steps.push(
            json!({"id": "link", "title": t("Router connection"), "status": "ok", "detail": desc}),
        );
    }

    // Step 3: Local IP address
    let ip4 = if wired_on {
        &state["wired"]["ip4"]
    } else {
        &state["wifi"]["ip4"]
    };
    let ip_addr = ip4["address"].as_str().unwrap_or("");
    let gw = ip4["gateway"].as_str().unwrap_or("");
    if !linked {
        steps.push(json!({"id": "ip", "title": t("Local IP address"), "status": "skip", "detail": t("No active connection.")}));
    } else if ip_addr.is_empty() {
        steps.push(json!({
            "id": "ip", "title": t("Local IP address"), "status": "fail",
            "detail": t("The router has not assigned an IP address."),
            "fix": t("Disconnect and reconnect, or restart your router.")
        }));
        problem.get_or_insert((
            t("The router did not assign an IP address."),
            t("Try reconnecting or restarting your router."),
        ));
    } else {
        steps.push(json!({
            "id": "ip", "title": t("Local IP address"), "status": "ok",
            "detail": nakar_language::tr!("Assigned address: {address}.", address = ip_addr)
        }));
    }

    // Step 4: Gateway
    let gw_ok = mock
        .as_ref()
        .and_then(|m| m["gatewayOk"].as_bool())
        .unwrap_or(!gw.is_empty());
    if ip_addr.is_empty() {
        steps.push(json!({"id": "gateway", "title": t("Gateway (router)"), "status": "skip", "detail": t("No local IP.")}));
    } else if !gw_ok || gw.is_empty() {
        steps.push(json!({
            "id": "gateway", "title": t("Gateway (router)"), "status": "fail",
            "detail": t("No response from the router."),
            "fix": t("Make sure the router is powered on and the cable is firmly plugged in.")
        }));
        problem.get_or_insert((
            t("Your computer cannot reach the router."),
            t("Check your router or reconnect the network."),
        ));
    } else {
        steps.push(json!({
            "id": "gateway", "title": t("Gateway (router)"), "status": "ok",
            "detail": nakar_language::tr!("Router available at {address}.", address = gw)
        }));
    }

    // Step 5: DNS resolution
    let dns_list = state["dns"]["servers"].as_array().map_or(0, Vec::len);
    let dns_ok = if let Some(v) = mock.as_ref().and_then(|m| m["dnsOk"].as_bool()) {
        v
    } else if !gw_ok || gw.is_empty() {
        false
    } else if env::var_os("DBUS_SYSTEM_BUS_ADDRESS").is_some() {
        dns_list > 0
    } else {
        ("example.com", 80)
            .to_socket_addrs()
            .is_ok_and(|mut it| it.next().is_some())
    };
    if !gw_ok || gw.is_empty() {
        steps.push(json!({"id": "dns", "title": t("Name resolution (DNS)"), "status": "skip", "detail": t("No access to router.")}));
    } else if !dns_ok {
        steps.push(json!({
            "id": "dns", "title": t("Name resolution (DNS)"), "status": "fail",
            "detail": t("Cannot resolve website names."),
            "fix": t("Try switching DNS to automatic or Cloudflare (1.1.1.1)."),
            "action": "dns_auto"
        }));
        problem.get_or_insert((
            t("DNS server is failing."),
            t("Switch DNS to automatic or 1.1.1.1."),
        ));
    } else {
        steps.push(json!({
            "id": "dns", "title": t("Name resolution (DNS)"), "status": "ok",
            "detail": t("Website names resolve properly.")
        }));
    }

    // Step 6: Internet access / captive portal
    let conn = mock
        .as_ref()
        .and_then(|m| m["connectivity"].as_str())
        .unwrap_or_else(|| state["connectivity"].as_str().unwrap_or("unknown"));
    if !dns_ok {
        steps.push(json!({"id": "internet", "title": t("Internet connection"), "status": "skip", "detail": t("Waiting for DNS to work.")}));
    } else if conn == "portal" {
        steps.push(json!({
            "id": "internet", "title": t("Internet connection"), "status": "warn",
            "detail": t("This network requires signing in through a web page (captive portal)."),
            "fix": t("Open your browser to accept the network terms.")
        }));
        problem.get_or_insert((
            t("This network requires signing in."),
            t("Open your browser to complete sign-in."),
        ));
    } else if conn == "limited" || conn == "none" {
        steps.push(json!({
            "id": "internet", "title": t("Internet connection"), "status": "fail",
            "detail": t("Connected to the router, but the router has no internet access."),
            "fix": t("Restart your router or contact your internet provider.")
        }));
        problem.get_or_insert((
            t("Your router has no internet access."),
            t("Restart your router or check the line with your provider."),
        ));
    } else {
        let proxy_note = if state["proxy"]["mode"].as_str().unwrap_or("none") != "none" {
            t(" A proxy is active: if a page fails to load, try turning it off.")
        } else {
            ""
        };
        steps.push(json!({
            "id": "internet", "title": t("Internet connection"), "status": "ok",
            "detail": t("You have full internet access.").to_owned() + proxy_note
        }));
    }

    let _ = Duration::from_secs(0);
    let (healthy, summary) = match problem {
        None => (
            true,
            t("Everything is working: you have internet access.").to_string(),
        ),
        Some((s, tip)) => (false, format!("{s} {tip}")),
    };

    Ok(json!({
        "ok": true,
        "healthy": healthy,
        "summary": summary,
        "steps": steps,
    }))
}

pub fn restore(system: Option<&Connection>) -> Result<V> {
    let _ = proxy_apply(&json!({"mode": "none"}), system);
    let _ = airplane(&json!({"enabled": false}), system);
    let _ = dns_apply(&json!({"mode": "auto"}), system);
    let mut data = read(system)?;
    data["ok"] = json!(true);
    Ok(data)
}

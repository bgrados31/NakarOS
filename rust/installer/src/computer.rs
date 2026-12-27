//! What computer this is and what suits it: its processor, its memory, and above all its graphics cards.
use nakar_machine::{FamilyGpu, detect, graphics};
use nakar_update::graphics as driver;
use serde::Deserialize;
use serde_json::{Value as V, json};
use std::{fs, path::Path};

/// What the person chose. Without an answer, what suits most computers: the free driver and leaving KWin to choose.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Choice {
    /// The maker's own driver, for NVIDIA.
    pub nvidia: bool,
    /// The powerful card for everything.
    pub power: bool,
    /// The powerful card stays off: only the everyday one.
    pub calm: bool,
}

/// NVIDIA asleep for good. It is still seen, so Settings can put its driver later: that replaces this file.
pub const CALM: &str = include_str!("calm.nix");

pub fn read(root: &Path) -> V {
    let report = detect(root);
    let cards = driver::cards(&root.join("sys/bus/pci/devices"));
    let shown: Vec<V> = cards
        .iter()
        .map(|c| {
            let known = report.gpus.iter().find(|g| g.ids == c.ids());
            let maker = match c.ids().0 {
                0x8086 => "Intel",
                0x1002 | 0x1022 => "AMD",
                0x10de => "NVIDIA",
                _ => "",
            };
            let name = graphics::name(root, c.ids().0, c.ids().1);
            json!({
                "name": name.unwrap_or_else(|| maker.into()),
                "maker": maker,
                "strong": known.map_or(maker == "NVIDIA", |g| g.family == FamilyGpu::Dedicated),
                "virtual": known.is_some_and(|g| g.family == FamilyGpu::Virtual),
            })
        })
        .collect();
    json!({
        "name": model(root),
        "processor": processor(root),
        "memory": report.ram_mb,
        "laptop": report.battery,
        "cards": shown,
        "parts": parts(root),
        // Its maker's driver exists and still supports it
        "nvidia": driver::recipe(&cards).is_some(),
        "two": graphics::strong(&report).is_some(),
        // The powerful one can be left off
        "calm": graphics::strong(&report).is_some() && cards.iter().any(|c| c.ids().0 == 0x10de),
    })
}

/// The rest of what needs a driver, and whether it already has one: { kind, ready, name }. One for each kind of thing.
fn parts(root: &Path) -> Vec<V> {
    // Each thing on the board: its class, and whether a driver took it
    let mut found: Vec<(&str, bool, String)> = fs::read_dir(root.join("sys/bus/pci/devices"))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let number = |n: &str| {
                let t = fs::read_to_string(e.path().join(n)).ok()?;
                u32::from_str_radix(t.trim().trim_start_matches("0x"), 16).ok()
            };
            let kind = match number("class")? >> 8 {
                0x0280 => "wifi",
                0x0200 => "cable",
                0x0401 | 0x0403 => "sound",
                _ => return None,
            };
            let (vendor, device) = (number("vendor")? as u16, number("device")? as u16);
            let name = graphics::name(root, vendor, device).unwrap_or_default();
            Some((kind, e.path().join("driver").exists(), name))
        })
        .collect();
    // These hang from a USB port inside, and only show up once their driver works
    for (kind, at) in [
        ("bluetooth", "sys/class/bluetooth"),
        ("camera", "sys/class/video4linux"),
    ] {
        if fs::read_dir(root.join(at)).is_ok_and(|mut d| d.next().is_some()) {
            found.push((kind, true, String::new()));
        }
    }
    ["wifi", "cable", "sound", "bluetooth", "camera"]
        .iter()
        .filter_map(|k| {
            let own: Vec<_> = found.iter().filter(|f| f.0 == *k).collect();
            let without = own.iter().find(|f| !f.1);
            (!own.is_empty()).then(|| {
                json!({"kind": k, "ready": without.is_none(), "name": without.map_or("", |f| f.2.as_str())})
            })
        })
        .collect()
}

/// "HP Victus 16", as its maker wrote it. Many leave the blanks unfilled.
fn model(root: &Path) -> String {
    let reads = |n: &str| {
        fs::read_to_string(root.join("sys/class/dmi/id").join(n))
            .map(|t| t.trim().to_owned())
            .unwrap_or_default()
    };
    // untranslated: from here, what makers write
    let blank = |t: &str| {
        let t = t.to_lowercase();
        t.is_empty()
            || t.contains("o.e.m")
            || t.contains("default string")
            || t.starts_with("system ")
            || t.contains("not applicable")
            || t.contains("standard pc")
    };
    let maker = reads("sys_vendor");
    let maker = maker
        .split([',', ' '])
        .next()
        .unwrap_or_default()
        .to_owned();
    // Lenovo keeps the name people know in another place
    let name = if maker.eq_ignore_ascii_case("lenovo") {
        reads("product_version")
    } else {
        reads("product_name")
    };
    match (blank(&maker), blank(&name)) {
        (_, true) => String::new(),
        (true, false) => name,
        (false, false) if name.to_lowercase().starts_with(&maker.to_lowercase()) => name,
        (false, false) => format!("{maker} {name}"),
    }
}

/// "Intel Core i5-13420H", without its decorations.
fn processor(root: &Path) -> String {
    let text = fs::read_to_string(root.join("proc/cpuinfo")).unwrap_or_default();
    let name = text
        .lines()
        .find(|l| l.starts_with("model name"))
        .and_then(|l| l.split_once(':'))
        .map_or("", |r| r.1);
    let name = name.split(" @ ").next().unwrap_or_default();
    let name = name.split(" with ").next().unwrap_or_default();
    let name = name.replace("(R)", "").replace("(TM)", "");
    name.split_whitespace()
        .filter(|w| {
            !matches!(*w, "CPU" | "Processor" | "Gen")
                && !w.ends_with("-Core")
                && !w.ends_with("th")
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_laptop_with_two_cards() {
        let t = tempfile::tempdir().unwrap();
        let put = |at: &str, text: &str| {
            let p = t.path().join(at);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, text).unwrap();
        };
        for (slot, card, class, vendor, device) in [
            ("0000:00:02.0", "card1", "0x030000", "0x8086", "0xa7a0"),
            ("0000:01:00.0", "card0", "0x030000", "0x10de", "0x28e1"),
        ] {
            for (n, v) in [("class", class), ("vendor", vendor), ("device", device)] {
                put(&format!("sys/bus/pci/devices/{slot}/{n}"), v);
                put(&format!("sys/class/drm/{card}/device/{n}"), v);
            }
            put(
                &format!("sys/class/drm/{card}/device/uevent"),
                &format!("PCI_SLOT_NAME={slot}\n"),
            );
        }
        // A Wi-Fi card with its driver and a sound card nobody took
        for (slot, class) in [("0000:00:14.3", "0x028000"), ("0000:00:1f.3", "0x040100")] {
            for (n, v) in [("class", class), ("vendor", "0x8086"), ("device", "0x51f0")] {
                put(&format!("sys/bus/pci/devices/{slot}/{n}"), v);
            }
        }
        fs::create_dir(t.path().join("sys/bus/pci/devices/0000:00:14.3/driver")).unwrap();
        put("sys/class/dmi/id/sys_vendor", "HP\n");
        put("sys/class/dmi/id/product_name", "Victus 16\n");
        put(
            "proc/cpuinfo",
            "model name\t: 13th Gen Intel(R) Core(TM) i7-13620H\n",
        );
        put(
            "etc/nakar/pci.ids",
            "10de  NVIDIA Corporation\n\t28e1  AD107M [GeForce RTX 4050 Max-Q / Mobile]\n8086  Intel Corporation\n\ta7a0  Raptor Lake-P [Iris Xe Graphics]\n",
        );
        let v = read(t.path());
        assert_eq!(v["name"], "HP Victus 16");
        assert_eq!(v["processor"], "Intel Core i7-13620H");
        assert_eq!(
            v["parts"][0],
            json!({"kind": "wifi", "ready": true, "name": ""})
        );
        assert_eq!(
            (
                v["parts"][1]["kind"].clone(),
                v["parts"][1]["ready"].clone()
            ),
            (json!("sound"), json!(false))
        );
        assert_eq!(v["parts"].as_array().unwrap().len(), 2);
        assert_eq!(v["cards"][0]["name"], "Intel Iris Xe");
        assert_eq!(v["cards"][1]["name"], "NVIDIA GeForce RTX 4050");
        assert!(
            v["cards"][1]["strong"] == true
                && v["nvidia"] == true
                && v["two"] == true
                && v["calm"] == true
        );
    }
}

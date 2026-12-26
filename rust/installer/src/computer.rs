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
        // Its maker's driver exists and still supports it
        "nvidia": driver::recipe(&cards).is_some(),
        "two": graphics::strong(&report).is_some(),
        // The powerful one can be left off
        "calm": graphics::strong(&report).is_some() && cards.iter().any(|c| c.ids().0 == 0x10de),
    })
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

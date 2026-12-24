//! What a computer with two graphics cards does with each: which one draws the desktop, and how to ask the powerful one for a program.
// untranslated: from here, names and settings of other programs
use crate::{FamilyGpu, Gpu, MachineReport};
use std::{fs, path::Path};

/// Where it is chosen for everyone; each person can choose another in `~/.config/nakar/graphics`.
pub const EVERYONE: &str = "var/lib/nakar/graphics";
/// Left when starting with the powerful card and removed once the desktop is there.
pub const TRYING: &str = "nakar/graphics-trying";
const NAMES: &str = "etc/nakar/pci.ids";

/// The powerful card, when there is another one to rest on.
pub fn strong(report: &MachineReport) -> Option<(&Gpu, &Gpu)> {
    let of = |f| report.gpus.iter().find(|g| g.family == f);
    let node = report.games.as_deref()?;
    let strong = report.gpus.iter().find(|g| g.node == node)?;
    (strong.family == FamilyGpu::Dedicated)
        .then(|| of(FamilyGpu::Integrated).map(|calm| (strong, calm)))
        .flatten()
}

/// What a program needs in its environment to draw with the powerful card.
pub fn asking(strong: &Gpu) -> Vec<(&'static str, String)> {
    if strong.controller == "nvidia" {
        vec![
            ("__NV_PRIME_RENDER_OFFLOAD", "1".into()),
            ("__VK_LAYER_NV_optimus", "NVIDIA_only".into()),
            ("__GLX_VENDOR_LIBRARY_NAME", "nvidia".into()),
        ]
    } else if strong.slot.is_empty() {
        Vec::new()
    } else {
        let slot = strong.slot.replace([':', '.'], "_");
        vec![("DRI_PRIME", format!("pci-{slot}"))]
    }
}

/// The chosen one: `power` is the powerful card for everything; anything else leaves it for the programs that ask for it.
pub fn power(root: &Path, config: Option<&Path>) -> bool {
    let reads = |p: &Path| {
        fs::read_to_string(p)
            .ok()
            .map(|t| t.trim().to_owned())
            .filter(|t| !t.is_empty())
    };
    config
        .and_then(|c| reads(&c.join("nakar/graphics")))
        .or_else(|| reads(&root.join(EVERYONE)))
        .is_some_and(|t| t == "power")
}

/// The environment of the whole session when the powerful card does everything: KWin draws with it and still uses the screens of the other.
pub fn session(report: &MachineReport) -> Vec<(&'static str, String)> {
    let Some((strong, calm)) = strong(report) else {
        return Vec::new();
    };
    let mut all = asking(strong);
    all.push((
        "KWIN_DRM_DEVICES",
        format!("/dev/dri/{}:/dev/dri/{}", strong.node, calm.node),
    ));
    all
}

/// "NVIDIA GeForce RTX 4050", from the list of every device there is.
pub fn name(root: &Path, vendor: u16, device: u16) -> Option<String> {
    let list = fs::read(root.join(NAMES)).ok()?;
    let list = String::from_utf8_lossy(&list);
    let (own, id) = (format!("{vendor:04x}  "), format!("\t{device:04x}  "));
    let text = list
        .lines()
        .skip_while(|l| !l.starts_with(&own))
        .skip(1)
        .take_while(|l| l.starts_with('\t') || l.starts_with('#'))
        .find_map(|l| l.strip_prefix(&id))?;
    let maker = match vendor {
        0x8086 => "Intel",
        0x1002 | 0x1022 => "AMD",
        0x10de => "NVIDIA",
        _ => "",
    };
    let short = short(text);
    Some(if maker.is_empty() || short.starts_with(maker) {
        short
    } else {
        format!("{maker} {short}")
    })
}

/// "AD107M [GeForce RTX 4050 Max-Q / Mobile]" → "GeForce RTX 4050". When several models share a number, only what they have in common.
fn short(text: &str) -> String {
    let inside = text
        .split_once('[')
        .and_then(|(_, r)| r.split_once(']'))
        .map_or(text, |r| r.0);
    let number = |t: &str| {
        t.split(|c: char| !c.is_ascii_digit())
            .find(|d| d.len() >= 3)
            .map(str::to_owned)
    };
    let others: Vec<&str> = inside.split('/').map(str::trim).collect();
    let first = others[0]
        .trim_end_matches(" Mobile")
        .trim_end_matches(" Max-Q")
        .trim_end_matches(" Graphics");
    let several: Vec<String> = others.iter().filter_map(|t| number(t)).collect();
    if several.len() < 2 {
        return first.trim_end_matches(" Series").to_owned();
    }
    let at = first.find(several[0].as_str()).unwrap_or(first.len());
    if several.iter().all(|n| *n == several[0]) {
        first[..(at + several[0].len()).min(first.len())].to_owned()
    } else {
        first[..at].trim().to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Environment, detect_with_environment};

    #[test]
    fn names_a_person_recognizes() {
        for (text, says) in [
            (
                "AD107M [GeForce RTX 4050 Max-Q / Mobile]",
                "GeForce RTX 4050",
            ),
            ("GP107M [GeForce GTX 1050 Mobile]", "GeForce GTX 1050"),
            ("GB206 [GeForce RTX 5060 Ti]", "GeForce RTX 5060 Ti"),
            (
                "Navi 31 [Radeon RX 7900 XT/7900 XTX/7900 GRE/7900M]",
                "Radeon RX 7900",
            ),
            ("Phoenix1 [Radeon 740M / 760M / 780M Graphics]", "Radeon"),
            (
                "Renoir [Radeon Vega Series / Radeon Vega Mobile Series]",
                "Radeon Vega",
            ),
            ("Raptor Lake-P [Iris Xe Graphics]", "Iris Xe"),
            ("Kaby Lake-R GT2 [UHD Graphics 620]", "UHD Graphics 620"),
            (
                "Haswell-ULT Integrated Graphics Controller",
                "Haswell-ULT Integrated Graphics Controller",
            ),
        ] {
            assert_eq!(short(text), says);
        }
    }

    fn laptop(driver: &str) -> (tempfile::TempDir, MachineReport) {
        let t = tempfile::tempdir().unwrap();
        for (card, text) in [
            (
                "card0",
                format!("DRIVER={driver}\nPCI_ID=10DE:28E1\nPCI_SLOT_NAME=0000:01:00.0\n"),
            ),
            (
                "card1",
                "DRIVER=i915\nPCI_ID=8086:A7A0\nPCI_SLOT_NAME=0000:00:02.0\n".into(),
            ),
        ] {
            let d = t.path().join("sys/class/drm").join(card).join("device");
            fs::create_dir_all(&d).unwrap();
            fs::write(d.join("uevent"), text).unwrap();
        }
        let r = detect_with_environment(t.path(), &Environment::default());
        (t, r)
    }

    #[test]
    fn the_powerful_one_can_do_everything() {
        let (_t, r) = laptop("nvidia");
        let all = session(&r);
        assert!(all.contains(&("KWIN_DRM_DEVICES", "/dev/dri/card0:/dev/dri/card1".into())));
        assert!(all.contains(&("__GLX_VENDOR_LIBRARY_NAME", "nvidia".into())));
        let (_t, r) = laptop("nouveau");
        assert!(session(&r).contains(&("DRI_PRIME", "pci-0000_01_00_0".into())));
        let alone = MachineReport {
            gpus: vec![r.gpus[0].clone()],
            ..r
        };
        assert!(session(&alone).is_empty());
    }

    #[test]
    fn each_person_can_choose_another() {
        let t = tempfile::tempdir().unwrap();
        let own = t.path().join("own");
        assert!(!power(t.path(), Some(&own)));
        fs::create_dir_all(t.path().join("var/lib/nakar")).unwrap();
        fs::write(t.path().join(EVERYONE), "power\n").unwrap();
        assert!(power(t.path(), Some(&own)) && power(t.path(), None));
        fs::create_dir_all(own.join("nakar")).unwrap();
        fs::write(own.join("nakar/graphics"), "save").unwrap();
        assert!(!power(t.path(), Some(&own)));
    }
}

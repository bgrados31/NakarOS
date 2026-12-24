//! NVIDIA driver: which card is present and which Nix config it needs. On a dual-GPU laptop the desktop stays on the
//! integrated GPU, which uses less power, and NVIDIA powers on only for apps that ask for it.
// untranslated: from here
use std::{fs, path::Path};

const HEADER: &str = "# Written by NakarOS (Settings › Displays): based on this machine hardware. For custom config, use configuration.nix\n";
pub const EMPTY: &str = "{ ... }: { }\n";
const NVIDIA: u16 = 0x10de;
const INTEL: u16 = 0x8086;
const AMD: u16 = 0x1002;

#[derive(Debug, PartialEq)]
pub struct Card {
    /// As Nix expects it: "PCI:1:0:0", in decimal.
    bus: String,
    mark: u16,
    model: u16,
}

impl Card {
    /// Its maker and its model.
    pub fn ids(&self) -> (u16, u16) {
        (self.mark, self.model)
    }
}

/// Graphics cards from `/sys/bus/pci/devices`.
pub fn cards(root: &Path) -> Vec<Card> {
    let mut v: Vec<Card> = fs::read_dir(root)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let reads = |n: &str| {
                let t = fs::read_to_string(e.path().join(n)).ok()?;
                u32::from_str_radix(t.trim().strip_prefix("0x")?, 16).ok()
            };
            // 0x03: display, 3D, or VGA-compatible
            (reads("class")? >> 16 == 0x03).then_some(())?;
            Some(Card {
                bus: bus(e.file_name().to_str()?)?,
                mark: reads("vendor")? as u16,
                model: reads("device")? as u16,
            })
        })
        .collect();
    v.sort_by(|a, b| a.bus.cmp(&b.bus));
    v
}

/// `0000:01:00.0` → `PCI:1:0:0`; with another domain, `PCI:1@2:0:0`.
fn bus(name: &str) -> Option<String> {
    let (domain, rest) = name.split_once(':')?;
    let (bus, rest) = rest.split_once(':')?;
    let (gap, function) = rest.split_once('.')?;
    let n = |t: &str| u32::from_str_radix(t, 16).ok();
    let domain = match n(domain)? {
        0 => String::new(),
        d => format!("@{d}"),
    };
    Some(format!(
        "PCI:{}{domain}:{}:{}",
        n(bus)?,
        n(gap)?,
        n(function)?
    ))
}

/// Config for the NVIDIA card, if present and its driver is still supported.
pub fn recipe(cards: &[Card]) -> Option<String> {
    let nvidia = cards.iter().find(|t| t.mark == NVIDIA)?;
    let (package, open) = match nvidia.model {
        0x1e00.. => ("stable", true),      // Turing (GTX 16, RTX 20) and newer
        0x1340.. => ("legacy_580", false), // Maxwell, Pascal, and Volta: last branch that supports them
        _ => return None,
    };
    let par = cards.iter().find_map(|t| {
        let key = match t.mark {
            INTEL => "intelBusId",
            AMD => "amdgpuBusId",
            _ => return None,
        };
        Some(format!(
            "    prime = {{ offload.enable = true; offload.enableOffloadCmd = true; {key} = \"{}\"; nvidiaBusId = \"{}\"; }};\n",
            t.bus, nvidia.bus
        ))
    });
    // Fully powering it off when idle only works well on modern laptops
    let thin = par.is_some() && open;
    Some(format!(
        r#"{HEADER}{{ config, lib, ... }}: {{
  nixpkgs.config.allowUnfreePredicate = p: lib.hasPrefix "nvidia-" (lib.getName p);
  services.xserver.videoDrivers = [ "nvidia" ];
  hardware.nvidia = {{
    package = config.boot.kernelPackages.nvidiaPackages.{package};
    open = {open};
    modesetting.enable = true;
    powerManagement = {{ enable = true; finegrained = {thin}; }};
{}  }};
}}
"#,
        par.unwrap_or_default()
    ))
}
// untranslated: to here

#[cfg(test)]
mod tests {
    use super::*;

    fn puts(root: &Path, place: &str, family: &str, mark: &str, model: &str) {
        let d = root.join(place);
        fs::create_dir(&d).unwrap();
        for (n, v) in [("class", family), ("vendor", mark), ("device", model)] {
            fs::write(d.join(n), format!("{v}\n")).unwrap();
        }
    }

    #[test]
    fn a_laptop_with_two_uses_the_integrated_one_for_the_desktop() {
        let t = tempfile::tempdir().unwrap();
        puts(t.path(), "0000:00:02.0", "0x030000", "0x8086", "0xa7a0");
        puts(t.path(), "0000:01:00.0", "0x030200", "0x10de", "0x28e1");
        puts(t.path(), "0000:01:00.1", "0x040300", "0x10de", "0x22be");
        let v = cards(t.path());
        assert_eq!(v.len(), 2);
        let r = recipe(&v).unwrap();
        assert!(
            r.contains(r#"intelBusId = "PCI:0:2:0"; nvidiaBusId = "PCI:1:0:0""#),
            "{r}"
        );
        assert!(r.contains("nvidiaPackages.stable") && r.contains("finegrained = true"));
    }

    #[test]
    fn the_old_ones_use_their_branch_and_the_very_old_the_free_driver() {
        let one = |model| {
            recipe(&[Card {
                bus: "PCI:1:0:0".into(),
                mark: NVIDIA,
                model,
            }])
        };
        let r = one(0x1c03).unwrap();
        assert!(r.contains("legacy_580") && r.contains("open = false") && !r.contains("prime"));
        assert_eq!(one(0x0fc6), None);
        assert_eq!(
            recipe(&[Card {
                bus: "PCI:0:2:0".into(),
                mark: INTEL,
                model: 1
            }]),
            None
        );
    }

    #[test]
    fn the_card_slot_is_decimal() {
        assert_eq!(bus("0000:0a:1f.7").as_deref(), Some("PCI:10:31:7"));
        assert_eq!(bus("0001:01:00.0").as_deref(), Some("PCI:1@1:0:0"));
        assert_eq!(bus("odd"), None);
    }
}

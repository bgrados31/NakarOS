//! The configuration of the new computer: `/etc/nixos/configuration.nix`.
use serde::Deserialize;
use std::fmt::Write;

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Person {
    pub name: String,
    pub user: String,
    /// What the computer is called on the network. Empty, "nakaros".
    pub host: String,
    pub password: String,
    /// Signs in without asking.
    pub enter: bool,
    /// Their own color, one of Nako's; and the picture drawn with it until they put another.
    pub color: String,
    pub photo: String,
    /// "America/Lima"
    pub zone: String,
    /// "es_PE.UTF-8": the language, and how dates and numbers are written.
    pub locale: String,
    pub formats: String,
    /// XKB layout and variant.
    pub layout: String,
    pub variant: String,
}

/// What the disk needs from the configuration.
#[derive(Debug, Default)]
pub struct Ground {
    /// Without UEFI, the disk that carries the menu.
    pub bios: Option<String>,
    pub windows: bool,
    /// The name the encrypted disk opens with.
    pub vault: Option<String>,
}

/// Written by NakarOS from Settings, for example the NVIDIA driver. Empty until then.
pub const MACHINE: &str = "# Written by NakarOS for this computer's hardware (for example, the NVIDIA driver). Put your own changes in configuration.nix
{ ... }: { }
";

/// A Nix string: nothing the person writes can leave it.
fn quoted(s: &str) -> String {
    let mut out = String::from('"');
    for c in s.chars() {
        match c {
            '"' | '\\' | '$' => {
                out.push('\\');
                out.push(c);
            }
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Names that already mean something on the system.
const TAKEN: &[&str] = &[
    "root",
    "nixos",
    "nobody",
    "wheel",
    "users",
    "sddm",
    "messagebus",
    "polkituser",
    "avahi",
    "rtkit",
    "colord",
    "geoclue",
    "flatpak",
    "nscd",
    "lp",
    "audio",
    "video",
    "input",
    "disk",
    "kvm",
    "render",
    "shadow",
    "tty",
    "systemd-network",
];

pub fn valid_user(u: &str) -> bool {
    u.len() <= 31
        && u.starts_with(|c: char| c.is_ascii_lowercase() || c == '_')
        && u.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '_' | '-'))
        && !TAKEN.contains(&u)
}

/// Letters, numbers, and dashes in the middle: what a network accepts as a name.
pub fn valid_host(h: &str) -> bool {
    (1..=63).contains(&h.len())
        && !h.starts_with('-')
        && !h.ends_with('-')
        && h.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

/// Language, zone, and keyboard codes: letters and little more, so they cannot carry anything else.
fn code(s: &str) -> bool {
    s.len() < 64
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || "_-./@+".contains(c))
}

/// What is wrong with the answers, if anything.
pub fn wrong(p: &Person) -> Option<&'static str> {
    if !valid_user(&p.user) {
        return Some("user");
    }
    if !p.host.is_empty() && !valid_host(&p.host) {
        return Some("host");
    }
    if p.password.is_empty() || p.password.contains(['\n', '\r', '\0']) {
        return Some("password");
    }
    let codes = [&p.zone, &p.locale, &p.formats, &p.layout, &p.variant];
    (!codes.iter().all(|c| code(c))
        || p.zone.is_empty()
        || p.locale.is_empty()
        || p.layout.is_empty())
    .then_some("answers")
}

/// What was found on this computer, without the helpers of two virtual machines: the disc does not carry them, and without
/// a connection they would stop the installation.
pub fn here(found: &str) -> String {
    const APART: [&str; 2] = ["virtualbox.guest", "hypervGuest"];
    let stays = |l: &&str| !APART.iter().any(|a| l.contains(a));
    found
        .lines()
        .filter(stays)
        .map(|l| format!("{l}\n"))
        .collect()
}

/// The console keymap closest to a layout, from systemd's own list (`kbd-model-map`).
pub fn console(list: &str, layout: &str, variant: &str) -> Option<String> {
    let rows: Vec<Vec<&str>> = list
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split_whitespace().collect::<Vec<_>>())
        .filter(|r| r.len() >= 4 && r[1].split(',').next() == Some(layout))
        .collect();
    let wants = if variant.is_empty() { "-" } else { variant };
    rows.iter()
        .find(|r| r[3].split(',').next() == Some(wants))
        .or_else(|| rows.first())
        .map(|r| r[0].to_owned())
}

pub fn configuration(p: &Person, g: &Ground, keymap: Option<&str>, version: &str) -> String {
    let mut c = String::from(
        "# This computer. NakarOS lives in ./nakaros and is updated from Settings; what you add here stays.
# Options: https://search.nixos.org/options · Apply changes with: sudo nixos-rebuild switch
{ config, pkgs, ... }:

{
  imports = [
    ./hardware-configuration.nix # what was found on this computer
    ./nakaros/nix/nakaros.nix
    ./nakaros-machine.nix
  ];

  # The boot menu: nakaros/nix/boot.nix
",
    );
    if let Some(disk) = &g.bios {
        let _ = writeln!(
            c,
            "  boot.loader.grub = {{ enable = true; device = {}; }};",
            quoted(disk)
        );
    } else {
        c.push_str("  boot.loader.grub = { enable = true; efiSupport = true; device = \"nodev\"; };\n  boot.loader.efi = { canTouchEfiVariables = true; efiSysMountPoint = \"/boot/efi\"; };\n");
    }
    if let Some(name) = &g.vault {
        // The boot partition is small: fewer earlier versions
        let _ = writeln!(
            c,
            "  boot.loader.grub.configurationLimit = 6;\n  # The encrypted disk also tells the drive what is free: it lasts longer\n  boot.initrd.luks.devices.{}.allowDiscards = true;",
            quoted(name)
        );
    }
    let host = if p.host.is_empty() {
        "nakaros"
    } else {
        &p.host
    };
    let _ = writeln!(c, "\n  networking.hostName = {};", quoted(host));
    let _ = writeln!(c, "  time.timeZone = {};", quoted(&p.zone));
    if g.windows {
        c.push_str("  # Windows keeps local time in the clock: this way neither one gets the hour wrong\n  time.hardwareClockInLocalTime = true;\n");
    }
    let _ = writeln!(c, "\n  i18n.defaultLocale = {};", quoted(&p.locale));
    if p.formats != p.locale && !p.formats.is_empty() {
        c.push_str("  i18n.extraLocaleSettings = {\n");
        for k in [
            "ADDRESS",
            "IDENTIFICATION",
            "MEASUREMENT",
            "MONETARY",
            "NAME",
            "NUMERIC",
            "PAPER",
            "TELEPHONE",
            "TIME",
        ] {
            let _ = writeln!(c, "    LC_{k} = {};", quoted(&p.formats));
        }
        c.push_str("  };\n");
    }
    let _ = writeln!(
        c,
        "  services.xserver.xkb = {{ layout = {}; variant = {}; }};",
        quoted(&p.layout),
        quoted(&p.variant)
    );
    if let Some(k) = keymap.filter(|k| code(k)) {
        let _ = writeln!(c, "  console.keyMap = {};", quoted(k));
    }
    let _ = writeln!(
        c,
        "\n  users.users.{} = {{\n    isNormalUser = true;\n    description = {};\n    extraGroups = [ \"networkmanager\" \"wheel\" ];\n  }};",
        quoted(&p.user),
        quoted(p.name.trim())
    );
    if p.enter {
        let _ = writeln!(
            c,
            "  services.displayManager.autoLogin = {{ enable = true; user = {}; }};",
            quoted(&p.user)
        );
    }
    let _ = write!(
        c,
        "\n  # Programs for everyone on this computer. The Store installs yours without touching this file.\n  environment.systemPackages = with pkgs; [\n  ];\n\n  # The version this computer was installed with. It is not the current one and must not be changed.\n  system.stateVersion = {};\n}}\n",
        quoted(version)
    );
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ana() -> Person {
        Person {
            name: "Ana \"la\" ${x} \\ Ñandú".into(),
            user: "ana".into(),
            password: "clave".into(),
            zone: "America/Lima".into(),
            locale: "es_PE.UTF-8".into(),
            formats: "es_PE.UTF-8".into(),
            layout: "latam".into(),
            ..Person::default()
        }
    }

    #[test]
    fn answers() {
        assert_eq!(wrong(&ana()), None);
        for u in [
            "",
            "root",
            "Ana",
            "ana b",
            "1ana",
            "aña",
            "ana;",
            &"a".repeat(40),
        ] {
            assert_eq!(
                wrong(&Person {
                    user: u.into(),
                    ..ana()
                }),
                Some("user"),
                "{u}"
            );
        }
        assert_eq!(
            wrong(&Person {
                password: String::new(),
                ..ana()
            }),
            Some("password")
        );
        assert_eq!(
            wrong(&Person {
                password: "a\nb".into(),
                ..ana()
            }),
            Some("password")
        );
        assert_eq!(
            wrong(&Person {
                zone: "x\"; evil".into(),
                ..ana()
            }),
            Some("answers")
        );
    }

    #[test]
    fn the_computers_name() {
        for (h, good) in [
            ("nakaros", true),
            ("Ana-PC2", true),
            ("", false),
            ("-a", false),
            ("a-", false),
            ("a b", false),
            ("ñ", false),
            ("a\";", false),
        ] {
            assert_eq!(valid_host(h), good, "{h}");
        }
        let named = |h: &str| {
            configuration(
                &Person {
                    host: h.into(),
                    ..ana()
                },
                &Ground::default(),
                None,
                "26.11",
            )
        };
        assert!(named("ana-pc").contains(r#"networking.hostName = "ana-pc";"#));
        assert!(named("").contains(r#"networking.hostName = "nakaros";"#));
        assert_eq!(
            wrong(&Person {
                host: "a b".into(),
                ..ana()
            }),
            Some("host")
        );
    }

    #[test]
    fn without_a_connection_only_what_the_disc_has() {
        let c = here(
            "{\n  boot.kernelModules = [ ];\n  virtualisation.virtualbox.guest.enable = true;\n}\n",
        );
        assert_eq!(c, "{\n  boot.kernelModules = [ ];\n}\n");
    }

    #[test]
    fn keymaps() {
        let list = "# comment\nde de pc105 - x\nla-latin1 latam pc105 - x\nus us pc105+inet - x\nus-acentos us pc105 intl x\nmk-utf mk,us pc105 - x\n";
        let k = |l, v| console(list, l, v);
        assert_eq!(k("latam", "").as_deref(), Some("la-latin1"));
        assert_eq!(k("us", "intl").as_deref(), Some("us-acentos"));
        assert_eq!(k("us", "unknown").as_deref(), Some("us"));
        assert_eq!(k("mk", "").as_deref(), Some("mk-utf"));
        assert_eq!(k("xx", ""), None);
    }

    #[test]
    fn the_file() {
        let c = configuration(
            &ana(),
            &Ground {
                windows: true,
                ..Ground::default()
            },
            Some("la-latin1"),
            "26.11",
        );
        assert!(c.contains(r#"description = "Ana \"la\" \${x} \\ Ñandú";"#));
        assert!(c.contains("efiSupport = true") && c.contains("hardwareClockInLocalTime = true"));
        assert!(
            !c.contains("extraLocaleSettings") && !c.contains("autoLogin") && !c.contains("clave")
        );
        let p = Person {
            enter: true,
            locale: "en_US.UTF-8".into(),
            ..ana()
        };
        let g = Ground {
            bios: Some("/dev/disk/by-id/x".into()),
            vault: Some("nakaros".into()),
            windows: false,
        };
        let c = configuration(&p, &g, None, "26.11");
        assert!(c.contains(r#"device = "/dev/disk/by-id/x""#) && !c.contains("efiSupport"));
        assert!(
            c.contains(r#"LC_TIME = "es_PE.UTF-8";"#)
                && c.contains(r#"autoLogin = { enable = true; user = "ana"; }"#)
        );
        assert!(
            c.contains(r#"luks.devices."nakaros".allowDiscards"#) && !c.contains("hardwareClock")
        );
        if let Ok(out) = std::process::Command::new("nix-instantiate")
            .args(["--parse", "-E", &c])
            .output()
        {
            assert!(
                out.status.success(),
                "{}",
                String::from_utf8_lossy(&out.stderr)
            );
        }
    }
}

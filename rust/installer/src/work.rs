//! The installation itself, as root. The disk is only written from `ground` on, and in this order: Windows makes room first
//! (its file system, then its partition), so stopping halfway leaves it whole.
// untranslated: from here, for the log
use crate::{
    computer, disks,
    orders::{self, follow, log, run, said, typed},
    own,
    plan::{self, Choice, Format, Plan, Role},
    programs,
    progress::{Nix, Progress},
    recipe::{self, Ground, Person},
};
use anyhow::{Context, Result, bail, ensure};
use nakar_update::graphics;
use serde_json::json;
use std::{fs, os::unix::fs::PermissionsExt, path::Path};

const TARGET: &str = "/mnt";
const VAULT: &str = "nakaros";
/// The NixOS the disc carries, which is the one it installs
const CHANNEL: &str = "nixpkgs=/nix/var/nix/profiles/per-user/root/channels/nixos";
const STORE: &str = "https://cache.nixos.org/nix-cache-info";
/// The NakarOS sources on the disc: the same ones the installed system is built from.
const SOURCES: &str = "/etc/nakar/sources";
const LINUX: &str = "0FC63DAF-8483-4772-8E79-3D69D8477DE4";
const SWAP: &str = "0657FD6D-A4AB-43C4-84E5-0933C84B4F4F";
const ESP: &str = "C12A7328-F81F-11D2-BA4B-00A0C93EC93B";
/// Without telling the disk to forget all it held: some take minutes over it, and the installed system does it by itself every week
const FORMAT: &[&str] = &["-Fq", "-E", "nodiscard"];
const BIOS: &str = "21686148-6449-6E6F-744E-656564454649";

/// The label of the swap.
const REST: &str = "nakaros-swap";

/// Fails with a word the screen knows how to explain, and the detail for whoever looks at the log.
#[derive(Debug)]
pub struct Stop(pub &'static str, pub String);
impl std::fmt::Display for Stop {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.1)
    }
}
impl std::error::Error for Stop {}

pub fn efi() -> bool {
    Path::new("/sys/firmware/efi").exists()
}

/// What was left for later, because it could not be downloaded: the graphics driver, and which programs.
#[derive(Debug, Default)]
pub struct Later {
    pub driver: bool,
    pub programs: Vec<String>,
}

/// Installs it all.
pub fn install(
    choice: &Choice,
    person: &Person,
    computer: &computer::Choice,
    wanted: &[String],
    p: &mut Progress,
) -> Result<Later> {
    if !wanted.is_empty() {
        p.share = 0.7;
    }
    p.go("start", 0.002);
    if let Some(what) = recipe::wrong(person) {
        bail!(Stop(what, format!("invalid answers: {what}")));
    }
    if let Some(id) = wanted.iter().find(|id| !programs::valid(id)) {
        bail!(Stop("answers", format!("not a program: {id}")));
    }
    ensure!(
        Path::new(SOURCES).join("nix/nakaros.nix").exists(),
        "the NakarOS sources are missing"
    );
    leave();
    let disks = disks::list(true)?;
    let plan = plan::plan(&disks, efi(), choice)
        .map_err(|why| Stop(why, format!("the disk does not allow it: {why}")))?;
    log(&format!("{choice:?}\n{plan:?}"));
    let r = whole(&plan, person, computer, wanted, p);
    if let Err(e) = &r {
        log(&format!("!! {e:#}"));
    }
    let _ = keep_log();
    leave();
    r
}

fn whole(
    plan: &Plan,
    person: &Person,
    computer: &computer::Choice,
    wanted: &[String],
    p: &mut Progress,
) -> Result<Later> {
    let ground = ground(plan, person, p).map_err(|e| known("disk", e))?;
    let online = orders::try_said("curl", &["-fsS", "--max-time", "8", STORE]).is_ok();
    if !online {
        // The programs are left for later: the whole bar is for the system
        p.share = 1.0;
    }
    write_recipe(person, &ground, online, p)?;
    // Its maker does not let the driver travel on the disc: it is downloaded now, or later from Settings
    let driver = (computer.nvidia && !computer.calm)
        .then(|| graphics::recipe(&graphics::cards(Path::new("/sys/bus/pci/devices"))))
        .flatten();
    let machine = Path::new(TARGET).join("etc/nixos/nakaros-machine.nix");
    let mut later = driver.is_some();
    if computer.calm {
        fs::write(&machine, computer::CALM)?;
    }
    if let Some(text) = driver.filter(|_| online) {
        fs::write(&machine, text)?;
        match copy(p, online) {
            Ok(()) => later = false,
            // The computer works without it: better installed without it than not installed
            Err(e) => log(&format!("!! with the NVIDIA driver: {e:#}")),
        }
        if later {
            fs::write(&machine, recipe::MACHINE)?;
        }
    }
    if later || !computer.nvidia || !machine_has_driver(&machine) {
        copy(p, online).map_err(|e| known("copy", e))?;
    }
    menu(p).map_err(|e| known("finish", e))?;
    if computer.power && !computer.calm {
        let at = Path::new(TARGET).join(nakar_machine::graphics::EVERYONE);
        if let Some(folder) = at.parent() {
            fs::create_dir_all(folder)?;
        }
        fs::write(at, "power\n")?;
    }
    p.go("finish", 0.965);
    typed(
        "nixos-enter",
        &["--root", TARGET, "--silent", "-c", "chpasswd"],
        &format!("{}:{}\n", person.user, person.password),
    )
    .map_err(|e| known("finish", e))?;
    networks()?;
    own::keep(Path::new(TARGET), person);
    p.go("finish", 1.0);
    let programs = if online && !wanted.is_empty() {
        programs::install(TARGET, &person.user, wanted, p)
    } else {
        wanted.to_vec()
    };
    Ok(Later {
        driver: later,
        programs,
    })
}

fn machine_has_driver(at: &Path) -> bool {
    fs::read_to_string(at).is_ok_and(|t| t.contains("hardware.nvidia"))
}

fn known(what: &'static str, e: anyhow::Error) -> anyhow::Error {
    if e.is::<Stop>() {
        e
    } else {
        Stop(what, format!("{e:#}")).into()
    }
}

/// Lets go of the target, whatever state it is in.
fn leave() {
    // Only ours: the disc may be using another one
    let swap = Path::new("/dev/disk/by-label").join(REST);
    if swap.exists() {
        let _ = orders::try_said("swapoff", &[&swap.to_string_lossy()]);
    }
    let _ = orders::try_said("umount", &["-R", TARGET]);
    if Path::new("/dev/mapper").join(VAULT).exists() {
        let _ = run("cryptsetup", &["close", VAULT]);
    }
}

/// The system learns the new partitions. While something is still looking at the disk it refuses: a moment later it works.
fn settle(disk: &str) {
    for _ in 0..10 {
        let _ = run("udevadm", &["settle", "--timeout=20"]);
        if run("blockdev", &["--rereadpt", disk]).is_ok() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(500));
    }
    let _ = run("udevadm", &["settle", "--timeout=20"]);
}

fn format(how: Format, label: &str, path: &str) -> Result<()> {
    match how {
        Format::Ext4 => run("mkfs.ext4", &[FORMAT, &["-L", label, path]].concat()),
        Format::Btrfs => run("mkfs.btrfs", &["-q", "-f", "-K", "-L", label, path]),
        Format::Xfs => run("mkfs.xfs", &["-q", "-f", "-K", "-L", label, path]),
    }
}

/// Prepares the disk and leaves it mounted.
fn ground(plan: &Plan, person: &Person, p: &mut Progress) -> Result<Ground> {
    let disk = plan.disk.as_str();
    p.go("disk", 0.005);
    for at in disks::busy(disk)? {
        if at == "[SWAP]" {
            run("swapoff", &["-a"])?;
        } else {
            run("umount", &[&at])?;
        }
    }
    // How it was, in case it is ever needed
    if !plan.wipe {
        said("sfdisk", &["--dump", disk])?;
    }
    if let Some((path, number, size)) = &plan.shrink {
        shrink(disk, path, *number, *size, p)?;
    }
    p.go("disk", 0.055);
    let sector = disks::table(disk).and_then(|t| t["sectorsize"].as_u64());
    let sector = match sector {
        Some(s) => s,
        None => said("blockdev", &["--getss", disk])?.trim().parse()?,
    };
    if plan.wipe {
        for part in disks::table(disk)
            .iter()
            .flat_map(|t| t["partitions"].as_array())
            .flatten()
        {
            if let Some(node) = part["node"].as_str() {
                let _ = run("wipefs", &["-aq", node]);
            }
        }
        run("wipefs", &["-aq", disk])?;
        typed(
            "sfdisk",
            &["--quiet", "--wipe=always", disk],
            "label: gpt\n",
        )?;
    } else if !plan.remove.is_empty() {
        unlist(disk, &plan.remove);
        let mut order: Vec<String> = vec!["--quiet".into(), "--delete".into(), disk.to_string()];
        order.extend(plan.remove.iter().map(u32::to_string));
        run(
            "sfdisk",
            &order.iter().map(String::as_str).collect::<Vec<_>>(),
        )?;
        settle(disk);
    }
    let mut lines = String::new();
    for s in &plan.add {
        let (kind, name) = match s.role {
            Role::Bios => (BIOS, "NakarOS start"),
            Role::Efi => (ESP, "EFI system partition"),
            Role::Boot => (LINUX, "NakarOS boot"),
            Role::Root => (LINUX, "NakarOS"),
            Role::Home => (LINUX, "NakarOS files"),
            Role::Data => (LINUX, "Data"),
            Role::Swap => (SWAP, "NakarOS swap"),
        };
        lines += &format!(
            "start={}, size={}, type={kind}, name=\"{name}\"\n",
            s.start / sector,
            s.size / sector
        );
    }
    log(&lines);
    typed(
        "sfdisk",
        &[
            "--quiet",
            "--append",
            "--wipe=never",
            "--wipe-partitions=always",
            disk,
        ],
        &lines,
    )?;
    settle(disk);
    p.go("disk", 0.06);
    let (mut boot, mut esp, mut root) = (None, plan.esp.clone(), String::new());
    let (mut how, mut others) = (Format::Ext4, vec![]);
    for s in &plan.add {
        let path = disks::starting(disk, s.start)?;
        match s.role {
            Role::Bios => {}
            Role::Efi => {
                run("mkfs.fat", &["-F", "32", "-n", "NAKAROS", &path])?;
                esp = Some(path);
            }
            Role::Boot => {
                run(
                    "mkfs.ext4",
                    &[FORMAT, &["-L", "nakaros-boot", &path]].concat(),
                )?;
                boot = Some(path);
            }
            Role::Root => (root, how) = (path, s.format),
            Role::Home | Role::Data => {
                let (label, at) = if s.role == Role::Home {
                    ("nakaros-home", "home")
                } else {
                    ("data", "data")
                };
                format(s.format, label, &path)?;
                others.push((path, at));
            }
            Role::Swap => {
                run("mkswap", &["-q", "-L", REST, &path])?;
                run("swapon", &[&path])?;
            }
        }
    }
    ensure!(!root.is_empty(), "there is no partition for the system");
    if plan.encrypt {
        let key = ["--batch-mode", "--key-file=-"];
        typed(
            "cryptsetup",
            &[
                &key[..],
                &[
                    "luksFormat",
                    "--type",
                    "luks2",
                    "--label",
                    "nakaros-vault",
                    &root,
                ],
            ]
            .concat(),
            &person.password,
        )?;
        typed(
            "cryptsetup",
            &[&key[..], &["open", &root, VAULT]].concat(),
            &person.password,
        )?;
        root = format!("/dev/mapper/{VAULT}");
    }
    format(how, "nakaros", &root)?;
    let _ = run("udevadm", &["settle", "--timeout=20"]);
    fs::create_dir_all(TARGET)?;
    run("mount", &[&root, TARGET])?;
    fs::set_permissions(TARGET, fs::Permissions::from_mode(0o755))?;
    let below = |p: &str| format!("{TARGET}/{p}");
    if let Some(b) = boot {
        fs::create_dir_all(below("boot"))?;
        run("mount", &[&b, &below("boot")])?;
    }
    if let Some(e) = esp.filter(|_| efi()) {
        fs::create_dir_all(below("boot/efi"))?;
        run("mount", &["-o", "umask=0077", &e, &below("boot/efi")])?;
    }
    // Mounted here, the configuration of the computer finds them by itself
    for (path, at) in &others {
        fs::create_dir_all(below(at))?;
        run("mount", &[path, &below(at)])?;
        if *at == "data" {
            // Like the folder for everybody's temporary files: whoever has an account can keep things in it
            fs::set_permissions(below(at), fs::Permissions::from_mode(0o1777))?;
        }
    }
    if plan.forget {
        forget();
    }
    p.go("disk", 0.07);
    Ok(Ground {
        bios: (!efi()).then(|| steady(disk)),
        windows: plan.windows,
        vault: plan.encrypt.then(|| VAULT.to_owned()),
    })
}

/// Windows gives up room: first a trial run, then its file system, and last the partition that holds it.
fn shrink(disk: &str, path: &str, number: u32, size: u64, p: &mut Progress) -> Result<()> {
    let to = size.to_string();
    let resize = |more: &[&str], p: &mut Progress, from: f64, share: f64| {
        let args = [more, &["--force", "--size", &to, path]].concat();
        follow("ntfsresize", &args, |l| {
            let Some(n) = l.strip_suffix(" percent completed") else {
                return Some(l.to_owned());
            };
            if let Ok(n) = n.trim().parse::<f64>() {
                p.go("shrink", from + share * n / 100.0);
            }
            None
        })
    };
    p.go("shrink", 0.006);
    resize(&["--no-action"], p, 0.006, 0.01).map_err(|e| Stop("shrink", format!("{e:#}")))?;
    resize(&[], p, 0.016, 0.035).map_err(|e| Stop("shrink", format!("{e:#}")))?;
    let sector = disks::table(disk)
        .and_then(|t| t["sectorsize"].as_u64())
        .context("the disk has no table")?;
    typed(
        "sfdisk",
        &[
            "--quiet",
            "-N",
            &number.to_string(),
            "--wipe=never",
            "--wipe-partitions=never",
            disk,
        ],
        &format!("size={}\n", size / sector),
    )?;
    settle(disk);
    // It still opens and fits where it now is
    said(
        "ntfsresize",
        &["--info", "--force", "--no-progress-bar", path],
    )
    .map(drop)
}

/// A name for the disk that does not change if another is plugged in.
fn steady(disk: &str) -> String {
    let mut names: Vec<String> = fs::read_dir("/dev/disk/by-id")
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| fs::canonicalize(e.path()).is_ok_and(|p| p == Path::new(disk)))
        .map(|e| e.path().to_string_lossy().into_owned())
        .collect();
    names.sort_by_key(|n| (n.contains("/wwn-") || n.contains("nvme-eui"), n.clone()));
    names.into_iter().next().unwrap_or_else(|| disk.to_owned())
}

fn write_recipe(person: &Person, ground: &Ground, online: bool, p: &mut Progress) -> Result<()> {
    p.go("recipe", 0.072);
    run("nixos-generate-config", &["--root", TARGET])?;
    let at = Path::new(TARGET).join("etc/nixos");
    if !online {
        let found = at.join("hardware-configuration.nix");
        fs::write(&found, recipe::here(&fs::read_to_string(&found)?))?;
    }
    let sources = at.join("nakaros");
    run("cp", &["-rLT", SOURCES, &sources.to_string_lossy()])?;
    run("chmod", &["-R", "u+w", &sources.to_string_lossy()])?;
    fs::write(at.join("nakaros-machine.nix"), recipe::MACHINE)?;
    let list = fs::read_to_string("/run/current-system/sw/share/systemd/kbd-model-map")
        .unwrap_or_default();
    let keymap = recipe::console(&list, &person.layout, &person.variant);
    let version = fs::read_to_string("/run/current-system/nixos-version")?;
    let version: Vec<&str> = version.trim().split('.').take(2).collect();
    ensure!(version.len() == 2, "unknown system version");
    let text = recipe::configuration(person, ground, keymap.as_deref(), &version.join("."));
    fs::write(at.join("configuration.nix"), text)?;
    Ok(())
}

/// Copies the system from the disc. Bytes set the pace; looking at the configuration before and the boot menu after take the rest.
fn copy(p: &mut Progress, online: bool) -> Result<()> {
    p.go("copy", 0.08);
    let mut nix = Nix::default();
    let mut args = vec![
        "--root",
        TARGET,
        "--no-root-passwd",
        "--no-bootloader",
        "-I",
        CHANNEL,
        "--log-format",
        "internal-json",
        "--option",
        "build-dir",
        "/nix/var/nix/builds",
        // Small pieces are usually made again rather than copied; the disc already has them
        "--option",
        "always-allow-substitutes",
        "true",
    ];
    // Without a connection there is no point in asking for anything: the disc carries it all, and each attempt takes its time
    if !online {
        log("without a connection: only what is on the disc");
        args.extend(["--substituters", ""]);
    }
    follow("nixos-install", &args, |l| {
        let keep = nix.hears(l);
        let (done, all) = nix.bytes();
        // Below that it is only the program list, which goes first
        if all > 1 << 30 {
            p.go("copy", 0.1 + 0.82 * (done as f64 / all as f64).min(1.0));
        }
        keep
    })
}

/// The boot menu, the way `nixos-install` makes it except for one thing: there the new system starts with an empty `/run`,
/// without what is known about each partition, and Windows would not be found. The disc's own is lent to it.
const MENU: &str = r#"set -e; hash -r
[ -e /run/udev ] || ln -s /proc/1/root/run/udev /run/udev
ln -sfn /proc/mounts /etc/mtab
mount --rbind --mkdir / "$0"; mount --make-rslave "$0"
NIXOS_INSTALL_BOOTLOADER=1 /run/current-system/bin/switch-to-configuration boot
umount -R "$0" && { rmdir "$0" 2>/dev/null || true; }"#;

fn menu(p: &mut Progress) -> Result<()> {
    p.go("boot", 0.93);
    let script = MENU.replace("$0", TARGET);
    follow("nixos-enter", &["--root", TARGET, "-c", &script], |l| {
        Some(l.to_owned())
    })
}

/// The Wi-Fi joined while installing keeps working afterwards.
fn networks() -> Result<()> {
    let to = Path::new(TARGET).join("etc/NetworkManager/system-connections");
    for e in fs::read_dir("/etc/NetworkManager/system-connections")
        .into_iter()
        .flatten()
        .flatten()
    {
        let Ok(text) = fs::read_to_string(e.path()) else {
            continue;
        };
        if !text.lines().any(|l| l.trim() == "type=wifi") {
            continue;
        }
        fs::create_dir_all(&to)?;
        fs::set_permissions(&to, fs::Permissions::from_mode(0o700))?;
        let file = to.join(e.file_name());
        // It belonged to the disc's own user, who will not exist
        let text: String = text
            .lines()
            .filter(|l| !l.starts_with("permissions="))
            .map(|l| format!("{l}\n"))
            .collect();
        fs::write(&file, text)?;
        fs::set_permissions(&file, fs::Permissions::from_mode(0o600))?;
        log("one Wi-Fi network kept");
    }
    Ok(())
}

/// What the computer's own list starts from the partitions about to go would lead nowhere.
fn unlist(disk: &str, gone: &[u32]) {
    let ids: Vec<String> = disks::table(disk)
        .iter()
        .flat_map(|t| t["partitions"].as_array())
        .flatten()
        .filter(|p| gone.contains(&disks::number(p["node"].as_str().unwrap_or(""))))
        .filter_map(|p| Some(p["uuid"].as_str()?.to_ascii_lowercase()))
        .collect();
    unlist_with(|l| ids.iter().any(|id| !id.is_empty() && l.contains(id)));
}

fn unlist_with(gone: impl Fn(&str) -> bool) {
    for l in said("efibootmgr", &["--verbose"])
        .unwrap_or_default()
        .lines()
    {
        if let Some(n) = l.strip_prefix("Boot").and_then(|r| r.get(..4))
            && n.bytes().all(|b| b.is_ascii_hexdigit())
            && gone(&l.to_ascii_lowercase())
        {
            let _ = run(
                "efibootmgr",
                &["--quiet", "--bootnum", n, "--delete-bootnum"],
            );
        }
    }
}

/// Windows is gone: neither its start-up files nor its entry in the computer's own list are of any use, and the menu would show it.
fn forget() {
    let all = Path::new(TARGET).join("boot/efi/EFI");
    let old = all.join("Microsoft");
    // Its copy for computers that lose their list goes too, and leaves its place to ours (nix/boot.nix). If it is another system's, it stays
    let spare = all.join("Boot/bootx64.efi");
    if let (Ok(a), Ok(b)) = (fs::read(&spare), fs::read(old.join("Boot/bootmgfw.efi")))
        && a == b
    {
        let _ = fs::remove_file(&spare);
    }
    if old.exists()
        && let Err(e) = fs::remove_dir_all(&old)
    {
        log(&format!("!! {e}"));
    }
    unlist_with(|l| l.contains("windows boot manager"));
}

fn keep_log() -> Result<()> {
    let at = Path::new(TARGET).join("var/log");
    if at.is_dir() {
        let to = at.join("nakar-installer.log");
        fs::copy(orders::LOG, &to)?;
        fs::set_permissions(&to, fs::Permissions::from_mode(0o600))?;
    }
    Ok(())
}

/// What the screen shows at the end, or why it stopped.
pub fn result(r: &Result<Later>) -> serde_json::Value {
    match r {
        Ok(l) => json!({"state": "done", "later": l.driver, "missing": l.programs}),
        Err(e) => {
            let what = e.downcast_ref::<Stop>().map_or("other", |s| s.0);
            json!({"state": "failed", "error": what, "detail": format!("{e:#}")})
        }
    }
}

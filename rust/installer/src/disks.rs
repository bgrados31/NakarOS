//! What disks there are and what is on them. Everything here only reads.
// untranslated: from here, for the log
use crate::{
    orders::{said, try_said},
    plan::{Disk, Kind, Part},
};
use anyhow::{Context, Result};
use serde_json::Value as V;
use std::{
    collections::HashMap,
    fs,
    io::Read,
    path::Path,
    process::{Command, Stdio},
};

/// Where a partition is looked at.
const LOOK: &str = "/run/nakar/look";

fn text(v: &V, key: &str) -> String {
    v[key].as_str().unwrap_or_default().trim().to_owned()
}

/// Everything mounted on a device or on what hangs from it.
fn mounts(v: &V, list: &mut Vec<String>) {
    list.extend(
        v["mountpoints"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(V::as_str)
            .map(str::to_owned),
    );
    for child in v["children"].as_array().into_iter().flatten() {
        mounts(child, list);
    }
}

/// Mounted by the person when browsing, not part of the running system: it can be let go.
fn ours(at: &str) -> bool {
    ["/run/media/", "/media/", "/mnt"]
        .iter()
        .any(|p| at.starts_with(p))
        || at == "[SWAP]"
}

pub fn tree() -> Result<V> {
    let out = said(
        "lsblk",
        &[
            "-Jb",
            "-o",
            "PATH,TYPE,SIZE,MODEL,VENDOR,TRAN,RM,RO,MOUNTPOINTS,FSTYPE,LABEL",
        ],
    )?;
    Ok(serde_json::from_str(&out)?)
}

/// What has to be let go before writing on a disk: mount points and swap.
pub fn busy(disk: &str) -> Result<Vec<String>> {
    let mut list = Vec::new();
    for d in tree()?["blockdevices"].as_array().into_iter().flatten() {
        if d["path"] == disk {
            mounts(d, &mut list);
        }
    }
    Ok(list)
}

/// The disks where NakarOS could go. The one it is running from is never among them.
pub fn list(deep: bool) -> Result<Vec<Disk>> {
    let tree = tree()?;
    let mut disks = Vec::new();
    for d in tree["blockdevices"].as_array().into_iter().flatten() {
        let path = text(d, "path");
        if d["type"] != "disk" || d["ro"] == true || path.starts_with("/dev/zram") {
            continue;
        }
        let mut at = Vec::new();
        mounts(d, &mut at);
        let mut fs = HashMap::new();
        kinds(d, &mut fs);
        if !at.iter().all(|m| ours(m)) || fs.values().any(|f| f.0 == "iso9660") {
            continue;
        }
        let tran = text(d, "tran");
        let mut disk = Disk {
            size: d["size"].as_u64().unwrap_or(0),
            external: tran == "usb" || d["rm"] == true,
            name: name(&text(d, "vendor"), &text(d, "model")),
            table: String::new(),
            first: 0,
            last: d["size"].as_u64().unwrap_or(0),
            parts: Vec::new(),
            path,
        };
        if disk.size < 8 << 30 {
            continue;
        }
        fill(&mut disk, &fs, deep);
        disks.push(disk);
    }
    disks.sort_by(|a, b| (a.external, &a.path).cmp(&(b.external, &b.path)));
    Ok(disks)
}

fn kinds(v: &V, map: &mut HashMap<String, (String, String)>) {
    map.insert(text(v, "path"), (text(v, "fstype"), text(v, "label")));
    for c in v["children"].as_array().into_iter().flatten() {
        kinds(c, map);
    }
}

/// "ATA" and the like are not the brand of anything.
fn name(vendor: &str, model: &str) -> String {
    if vendor.is_empty() || matches!(vendor, "ATA" | "NVMe" | "0x1af4") || model.starts_with(vendor)
    {
        model.to_owned()
    } else {
        format!("{vendor} {model}").trim().to_owned()
    }
}

/// The number at the end: /dev/sda3, /dev/nvme0n1p3.
pub fn number(path: &str) -> u32 {
    let at = path.trim_end_matches(|c: char| c.is_ascii_digit()).len();
    path[at..].parse().unwrap_or(0)
}

/// The table of a disk as sfdisk tells it, or nothing if it has none.
pub fn table(disk: &str) -> Option<V> {
    let out = try_said("sfdisk", &["--json", disk]).ok()?;
    let v: V = serde_json::from_str(&out).ok()?;
    Some(v["partitiontable"].clone())
}

fn fill(disk: &mut Disk, fs: &HashMap<String, (String, String)>, deep: bool) {
    let Some(t) = table(&disk.path) else { return };
    let sector = t["sectorsize"].as_u64().unwrap_or(512);
    disk.table = text(&t, "label");
    if let Some(n) = t["firstlba"].as_u64() {
        disk.first = n * sector;
    }
    if let Some(n) = t["lastlba"].as_u64() {
        disk.last = (n + 1) * sector;
    }
    let mut uses = Vec::new();
    for p in t["partitions"].as_array().into_iter().flatten() {
        let path = text(p, "node");
        let (mut kind, mut label) = fs.get(&path).cloned().unwrap_or_default();
        if kind.is_empty() {
            // Without the system's own list, the partition is asked directly
            let out = try_said("blkid", &["-p", "-o", "export", &path]).unwrap_or_default();
            let of = |k: &str| {
                out.lines()
                    .find_map(|l| l.strip_prefix(k)?.strip_prefix('='))
                    .unwrap_or_default()
                    .to_owned()
            };
            (kind, label) = (of("TYPE"), of("LABEL"));
        }
        let mut part = Part {
            number: number(&path),
            start: p["start"].as_u64().unwrap_or(0) * sector,
            size: p["size"].as_u64().unwrap_or(0) * sector,
            kind: by_type(&text(p, "type"), &kind),
            fs: kind,
            name: label,
            used: None,
            low: None,
            trouble: None,
            mates: Vec::new(),
            path,
        };
        if deep {
            uses.push((part.number, look(&mut part)));
        }
        disk.parts.push(part);
    }
    mates(disk, &uses);
    disk.parts.sort_by_key(|p| p.start);
}

/// Which pieces leave with each Linux: those it starts from and its swap, if nobody else on the disk needs them.
fn mates(disk: &mut Disk, uses: &[(u32, Vec<String>)]) {
    // One that cannot be looked into could be using any of them
    let closed = disk
        .parts
        .iter()
        .any(|p| p.kind == Kind::Linux && p.fs == "crypto_LUKS");
    if closed {
        return;
    }
    let shared = |path: &str| {
        uses.iter()
            .filter(|u| u.1.iter().any(|x| x == path))
            .count()
            > 1
    };
    let mine: Vec<(u32, Vec<u32>)> = uses
        .iter()
        .map(|(n, paths)| {
            let own = disk.parts.iter().filter(|p| {
                p.number != *n
                    && paths.contains(&p.path)
                    && !shared(&p.path)
                    && !matches!(p.kind, Kind::Windows | Kind::Linux)
                    && !(p.kind == Kind::Efi && starts_windows(&p.path))
            });
            (*n, own.map(|p| p.number).collect())
        })
        .collect();
    for (n, own) in mine {
        if let Some(p) = disk.parts.iter_mut().find(|p| p.number == n) {
            p.mates = own;
        }
    }
}

/// Whether Windows starts from this partition. If it cannot be known, it does.
fn starts_windows(path: &str) -> bool {
    if fs::create_dir_all(LOOK).is_err() || try_said("mount", &["-o", "ro", path, LOOK]).is_err() {
        return true;
    }
    let is = Path::new(LOOK).join("EFI/Microsoft").exists();
    let _ = try_said("umount", &[LOOK]);
    is
}

/// What `/etc/fstab` says a system starts from, and its swap: the devices, as they are called here.
fn needs(fstab: &str) -> Vec<String> {
    fstab
        .lines()
        .filter_map(|l| {
            let mut w = l.split_whitespace();
            let (what, at, kind) = (w.next()?, w.next()?, w.next()?);
            let start = at == "/boot" || at == "/efi" || at.starts_with("/boot/");
            if what.starts_with('#') || !(start || kind == "swap") {
                return None;
            }
            let by =
                |place: &str, id: &str| format!("/dev/disk/by-{place}/{}", id.trim_matches('"'));
            Some(match what.split_once('=') {
                Some(("UUID", id)) => by("uuid", id),
                Some(("LABEL", id)) => by("label", id),
                Some(("PARTUUID", id)) => by("partuuid", id),
                Some(("PARTLABEL", id)) => by("partlabel", id),
                _ => what.to_owned(),
            })
        })
        .collect()
}

/// A file of another system as that system sees it: its links start from its own root, not from this one.
fn inside(root: &Path, file: &str) -> Option<String> {
    let mut left: Vec<String> = file.split('/').rev().map(str::to_owned).collect();
    let mut at = root.to_path_buf();
    let mut links = 0;
    while let Some(part) = left.pop() {
        match part.as_str() {
            "" | "." => continue,
            ".." => {
                if at != root {
                    at.pop();
                }
                continue;
            }
            _ => at.push(&part),
        }
        if let Ok(to) = fs::read_link(&at) {
            links += 1;
            if links > 20 {
                return None;
            }
            if to.is_absolute() {
                at = root.to_path_buf();
            } else {
                at.pop();
            }
            left.extend(to.to_str()?.split('/').rev().map(str::to_owned));
        }
    }
    fs::read_to_string(at).ok()
}

fn by_type(kind: &str, fs: &str) -> Kind {
    match kind.to_ascii_uppercase().as_str() {
        "C12A7328-F81F-11D2-BA4B-00A0C93EC93B" | "EF" => Kind::Efi,
        "E3C9E316-0B5C-4DB8-817D-F92DF00215AE" | "21686148-6449-6E6F-744E-656564454649" => {
            Kind::Reserved
        }
        "DE94BBA4-06D1-4D40-A16A-BFD50179D6AC" | "27" => Kind::Recovery,
        _ if fs == "swap" => Kind::Swap,
        _ => Kind::Data,
    }
}

/// Finds out what lives in a partition, and returns the other ones it says it needs.
fn look(p: &mut Part) -> Vec<String> {
    if p.kind != Kind::Data {
        return Vec::new();
    }
    match p.fs.as_str() {
        "BitLocker" => {
            p.kind = Kind::Windows;
            p.name = "Windows".into();
            p.trouble = Some("bitlocker");
        }
        "ntfs" | "ntfs3" => ntfs(p),
        "ext4" | "ext3" | "ext2" | "btrfs" | "xfs" => return linux(p),
        // Whatever is inside cannot be known without its password
        "crypto_LUKS" => {
            p.kind = Kind::Linux;
            p.name = "Linux".into();
        }
        _ => {}
    }
    Vec::new()
}

fn ntfs(p: &mut Part) {
    if try_said("ntfsls", &["-f", "-p", "/Windows/System32/config", &p.path]).is_ok() {
        p.kind = Kind::Windows;
        p.name = "Windows".into();
    }
    if let Ok(out) = try_said("ntfsinfo", &["-f", "-m", &p.path]) {
        p.used = used(&out);
    }
    if asleep(&first_bytes(&p.path, "hiberfil.sys")) {
        p.trouble = Some("hibernated");
        return;
    }
    match try_said("ntfsresize", &["--info", "--no-progress-bar", &p.path]) {
        Ok(out) => {
            p.low = low(&out);
            if p.low.is_none() {
                p.trouble = Some("dirty");
            }
        }
        Err(e) => p.trouble = Some(trouble(&e.to_string())),
    }
}

/// How a file on a Windows disk starts, without mounting it or reading it whole: this one can be as large as the memory.
fn first_bytes(device: &str, file: &str) -> Vec<u8> {
    let mut buf = Vec::new();
    let child = Command::new("ntfscat")
        .env("PATH", crate::orders::path())
        .args(["--force", device, file])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn();
    if let Ok(mut c) = child {
        if let Some(out) = c.stdout.take() {
            let _ = out.take(16).read_to_end(&mut buf);
        }
        let _ = c.kill();
        let _ = c.wait();
    }
    buf
}

/// Windows leaves its session in `hiberfil.sys`, also when "turned off" with fast startup: writing on that disk would break it.
fn asleep(start: &[u8]) -> bool {
    start
        .get(..4)
        .is_some_and(|m| m.eq_ignore_ascii_case(b"hibr") || m == b"HORM")
}

/// From "Cluster Size: 4096", "Volume Size in Clusters: 100" and "Free Clusters: 80 (80.0%)".
fn used(out: &str) -> Option<u64> {
    let of = |key: &str| -> Option<u64> {
        out.lines()
            .find_map(|l| l.trim().strip_prefix(key)?.strip_prefix(':'))?
            .split_whitespace()
            .next()?
            .parse()
            .ok()
    };
    Some((of("Volume Size in Clusters")? - of("Free Clusters")?) * of("Cluster Size")?)
}

fn low(out: &str) -> Option<u64> {
    let rest = out.split("You might resize at ").nth(1)?;
    rest.split_whitespace().next()?.parse().ok()
}

/// Why ntfsresize refuses. "Sleeping" Windows is the usual one: with fast startup, turning it off only half closes it.
fn trouble(error: &str) -> &'static str {
    if error.contains("hibernated") || error.contains("journal file is unclean") {
        "hibernated"
    } else {
        "dirty"
    }
}

/// The name of the system on a Linux partition, looked at without writing even its journal.
fn linux(p: &mut Part) -> Vec<String> {
    let at = LOOK;
    let how = match p.fs.as_str() {
        "xfs" => "ro,norecovery",
        "btrfs" => "ro,rescue=nologreplay",
        _ => "ro,noload",
    };
    if fs::create_dir_all(at).is_err() || try_said("mount", &["-o", how, &p.path, at]).is_err() {
        return Vec::new();
    }
    let root = Path::new(at);
    for place in [
        "etc/os-release",
        "usr/lib/os-release",
        "@/etc/os-release",
        "@/usr/lib/os-release",
        "root/usr/lib/os-release",
    ] {
        if let Ok(t) = fs::read_to_string(root.join(place)) {
            p.kind = Kind::Linux;
            p.name = os_name(&t);
            break;
        }
    }
    // On NixOS that file is a link into its own store
    if p.kind == Kind::Data && root.join("etc/NIXOS").exists() {
        p.kind = Kind::Linux;
        p.name = if root.join("etc/nixos/nakaros").exists() {
            "NakarOS".into()
        } else {
            "NixOS".into()
        };
    }
    if let Ok(out) = try_said("df", &["-B1", "--output=used", at]) {
        p.used = out.lines().nth(1).and_then(|l| l.trim().parse().ok());
    }
    let table = ["etc/fstab", "@/etc/fstab", "root/etc/fstab"]
        .iter()
        .find_map(|f| inside(root, f))
        .filter(|_| p.kind == Kind::Linux);
    let _ = try_said("umount", &[at]);
    needs(&table.unwrap_or_default())
        .iter()
        .filter_map(|d| fs::canonicalize(d).ok()?.to_str().map(str::to_owned))
        .collect()
}

fn os_name(release: &str) -> String {
    release
        .lines()
        .find_map(|l| l.strip_prefix("NAME="))
        .map_or("Linux", |n| n.trim_matches('"'))
        .to_owned()
}

/// The path of the partition that starts at a byte, right after creating it.
pub fn starting(disk: &str, start: u64) -> Result<String> {
    let t = table(disk).context("the disk has no table")?;
    let sector = t["sectorsize"].as_u64().unwrap_or(512);
    t["partitions"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|p| p["start"].as_u64().map(|s| s * sector) == Some(start))
        .map(|p| text(p, "node"))
        .with_context(|| format!("there is no partition at {start}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_numbers() {
        assert_eq!(number("/dev/sda12"), 12);
        assert_eq!(number("/dev/nvme0n1p3"), 3);
        assert_eq!(name("ATA", "Samsung SSD 860"), "Samsung SSD 860");
        assert_eq!(name("Kingston", "DataTraveler"), "Kingston DataTraveler");
        assert_eq!(name("", "WD PC SN740"), "WD PC SN740");
        assert_eq!(os_name("ID=ubuntu\nNAME=\"Ubuntu\"\n"), "Ubuntu");
        assert!(ours("/run/media/ana/USB") && ours("[SWAP]") && !ours("/iso") && !ours("/"));
    }

    #[test]
    fn what_a_system_starts_from() {
        let t = "# comment\nUUID=aa / ext4 defaults 0 1\nUUID=\"BB-1\" /boot vfat umask=0077 0 2\n/dev/sda9 none swap sw 0 0\nLABEL=home /home ext4 defaults 0 2\nPARTUUID=cc /boot/efi vfat x 0 0\n";
        assert_eq!(
            needs(t),
            [
                "/dev/disk/by-uuid/BB-1",
                "/dev/sda9",
                "/dev/disk/by-partuuid/cc"
            ]
        );
    }

    #[test]
    fn links_of_another_system() {
        let root = std::env::temp_dir().join(format!("nakar-inside-{}", std::process::id()));
        fs::create_dir_all(root.join("nix/store/x-etc/etc")).unwrap();
        fs::create_dir_all(root.join("etc")).unwrap();
        fs::write(root.join("nix/store/x-etc/etc/fstab"), "here").unwrap();
        let link = |to: &str, at: &str| std::os::unix::fs::symlink(to, root.join(at)).unwrap();
        link("/nix/store/x-etc/etc", "etc/static");
        link("/etc/static/fstab", "etc/fstab");
        link("loop", "etc/loop");
        link("../../../../../../etc/passwd", "etc/out");
        assert_eq!(inside(&root, "etc/fstab").as_deref(), Some("here"));
        assert_eq!(inside(&root, "etc/loop"), None);
        assert_eq!(inside(&root, "etc/out"), None, "never out of its root");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn what_ntfs_says() {
        let info = "Volume Information \n\tCluster Size: 4096\n\tVolume Size in Clusters: 1000\n\tFree Clusters: 900 (90.0%)\n";
        assert_eq!(used(info), Some(100 * 4096));
        assert_eq!(
            low("Collecting…\nYou might resize at 123456789 bytes or 124 MB (freeing 1 MB).\n"),
            Some(123_456_789)
        );
        assert_eq!(low("nothing"), None);
        assert!(asleep(b"HIBR....") && asleep(b"hibr") && !asleep(b"wake....") && !asleep(b""));
        assert_eq!(trouble("The NTFS partition is hibernated."), "hibernated");
        assert_eq!(trouble("Volume is scheduled for check."), "dirty");
    }
}

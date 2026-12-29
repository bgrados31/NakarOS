//! What will be done to the disk, decided before touching anything. Pure arithmetic: no commands here, so every case can be tested.
use serde::{Deserialize, Serialize};

pub const MIB: u64 = 1 << 20;
pub const GIB: u64 = 1 << 30;
/// The least it accepts: the system, a whole second version beside it while updating, and some room for the person (tests/installer, `tight`).
pub const LEAST: u64 = 20 * GIB;
const ESP: u64 = 512 * MIB;
const BOOT: u64 = GIB;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Efi,
    /// Small pieces Windows keeps for itself.
    Reserved,
    Recovery,
    Windows,
    Linux,
    Swap,
    Data,
}

#[derive(Clone, Debug, Serialize)]
pub struct Part {
    pub path: String,
    pub number: u32,
    pub start: u64,
    pub size: u64,
    pub kind: Kind,
    pub fs: String,
    /// The system that lives there or the label it was given.
    pub name: String,
    pub used: Option<u64>,
    /// The smallest it can become.
    pub low: Option<u64>,
    /// Why it cannot be shrunk: "bitlocker", "hibernated", "dirty".
    pub trouble: Option<&'static str>,
    /// The pieces of this disk only this system uses (its start-up, its swap): they leave with it.
    pub mates: Vec<u32>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Disk {
    pub path: String,
    pub name: String,
    pub size: u64,
    pub external: bool,
    /// "gpt", "dos", or empty for a blank disk.
    pub table: String,
    /// The bytes where partitions fit.
    pub first: u64,
    pub last: u64,
    pub parts: Vec<Part>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Beside {
    /// The partition that gives up room, or "free:START" when there is unused space.
    pub from: String,
    pub least: u64,
    pub most: u64,
}

/// A system whose place can be taken.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Replace {
    pub path: String,
    /// What is left for NakarOS.
    pub size: u64,
    /// The partitions that go away.
    pub remove: Vec<u32>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Ways {
    pub beside: Option<Beside>,
    /// One for each system, in the order they are on the disk.
    pub replace: Vec<Replace>,
    pub erase: bool,
    /// Why there is no "beside": "empty", "small", "old", "room", "bitlocker", "hibernated", "dirty".
    pub reason: &'static str,
}

/// How a space is written.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    #[default]
    Ext4,
    Btrfs,
    Xfs,
}

/// One of the spaces somebody who shares out the disk by hand asks for.
#[derive(Clone, Debug, Deserialize)]
pub struct Want {
    #[serde(rename = "use")]
    pub role: Role,
    pub start: u64,
    pub size: u64,
    #[serde(default)]
    pub format: Format,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Choice {
    pub disk: String,
    /// beside · erase · replace · piece · own
    pub way: String,
    /// With "piece", a partition or "free:START". With "replace", the system that leaves.
    pub piece: String,
    /// With "own", the spaces to make and the partitions that leave. Whatever is not in either stays as it is.
    pub spaces: Vec<Want>,
    pub leave: Vec<String>,
    /// With "beside", how much is for NakarOS.
    pub size: u64,
    pub encrypt: bool,
    /// The disk exactly as the person saw it (`Disk::seal`).
    pub seal: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    #[serde(skip)]
    Bios,
    Efi,
    Boot,
    Root,
    Home,
    Swap,
    Data,
}
impl Role {
    /// The least that makes sense for each one.
    pub fn least(self) -> u64 {
        match self {
            Self::Bios => MIB,
            Self::Efi => 256 * MIB,
            Self::Boot => BOOT,
            Self::Root => LEAST - 2 * GIB,
            Self::Home | Self::Swap | Self::Data => GIB,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Slot {
    pub role: Role,
    pub start: u64,
    pub size: u64,
    pub format: Format,
}

#[derive(Debug, Default, PartialEq)]
pub struct Plan {
    pub disk: String,
    /// A new table: everything on the disk goes away.
    pub wipe: bool,
    /// (path, number, new size)
    pub shrink: Option<(String, u32, u64)>,
    pub remove: Vec<u32>,
    pub add: Vec<Slot>,
    /// A boot partition that already exists and is shared.
    pub esp: Option<String>,
    pub encrypt: bool,
    /// Windows stays on the computer: it keeps local time in the clock.
    pub windows: bool,
    /// Windows leaves and its start-up files have to go with it.
    pub forget: bool,
}

fn up(n: u64) -> u64 {
    n.div_ceil(MIB) * MIB
}
fn down(n: u64) -> u64 {
    n / MIB * MIB
}

impl Disk {
    /// Changes when the layout does: a plan made for another layout is refused.
    pub fn seal(&self) -> String {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        let mut eat = |n: u64| {
            for b in n.to_le_bytes() {
                h = (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3);
            }
        };
        eat(self.size);
        for p in &self.parts {
            eat(u64::from(p.number));
            eat(p.start);
            eat(p.size);
        }
        format!("{h:016x}")
    }

    /// Unused space, aligned and in order: (start, size).
    pub fn gaps(&self) -> Vec<(u64, u64)> {
        let mut list = Vec::new();
        let mut at = up(self.first.max(MIB));
        let ends = self
            .parts
            .iter()
            .map(|p| (p.start, p.start + p.size))
            .chain([(self.last, self.last)]);
        for (start, end) in ends {
            let stop = down(start);
            if stop > at {
                list.push((at, stop - at));
            }
            at = at.max(up(end));
        }
        list
    }

    /// The stretch left where a system was, along with the unused space around it: (start, size, the partitions that go).
    fn place_of(&self, part: &Part) -> Option<(u64, u64, Vec<u32>)> {
        let mut remove = part.mates.clone();
        remove.push(part.number);
        let mut rest = self.clone();
        rest.parts.retain(|p| !remove.contains(&p.number));
        let at = up(part.start);
        let (start, size) = rest
            .gaps()
            .into_iter()
            .find(|g| g.0 <= at && at < g.0 + g.1)?;
        Some((start, size, remove))
    }

    pub fn ways(&self, efi: bool) -> Ways {
        let mut w = Ways {
            erase: self.size >= LEAST,
            reason: "empty",
            ..Ways::default()
        };
        if self.size < LEAST {
            w.reason = "small";
            return w;
        }
        if self.parts.is_empty() {
            return w;
        }
        if !efi || self.table != "gpt" {
            w.reason = "old";
            return w;
        }
        w.replace = self
            .parts
            .iter()
            .filter(|p| matches!(p.kind, Kind::Windows | Kind::Linux) && p.size >= LEAST)
            .filter_map(|p| {
                let (_, size, remove) = self.place_of(p)?;
                Some(Replace {
                    path: p.path.clone(),
                    size,
                    remove,
                })
            })
            .collect();
        let gap = self.gaps().into_iter().max_by_key(|g| g.1);
        let shrinks = self
            .parts
            .iter()
            .filter_map(|p| {
                Some((
                    p,
                    down(
                        p.size
                            .saturating_sub(p.low.filter(|_| p.trouble.is_none())? + cushion(p)),
                    ),
                ))
            })
            .max_by_key(|s| s.1);
        let most = shrinks.as_ref().map_or(0, |s| s.1);
        // Free space is preferred when it is enough: that way nothing of Windows is moved
        if let Some((start, size)) =
            gap.filter(|g| g.1 >= LEAST && (g.1 >= 100 * GIB || g.1 >= most))
        {
            w.beside = Some(Beside {
                from: format!("free:{start}"),
                least: size, // all of it: nobody else is using it
                most: size,
            });
        } else if let Some((p, most)) = shrinks.filter(|s| s.1 >= LEAST) {
            w.beside = Some(Beside {
                from: p.path.clone(),
                least: LEAST,
                most,
            });
        } else {
            w.reason = self
                .parts
                .iter()
                .filter(|p| p.size >= LEAST)
                .find_map(|p| p.trouble)
                .unwrap_or("room");
        }
        w
    }
}

/// What Windows keeps to breathe on top of what it uses: its updates need room.
fn cushion(p: &Part) -> u64 {
    (p.low.unwrap_or(0) / 10).max(15 * GIB)
}

/// Splits a stretch of disk among the pieces NakarOS needs.
fn carve(
    start: u64,
    size: u64,
    first: Option<Role>,
    encrypt: bool,
) -> Result<Vec<Slot>, &'static str> {
    let mut at = up(start);
    let end = down(start + size);
    let mut slots = Vec::new();
    let mut put = |role, size| {
        slots.push(Slot {
            role,
            start: at,
            size,
            format: Format::Ext4,
        });
        at += size;
        at
    };
    let mut from = match first {
        Some(Role::Bios) => put(Role::Bios, MIB),
        Some(role) => put(role, ESP),
        None => up(start),
    };
    if encrypt {
        // The boot menu cannot open an encrypted disk: kernels stay outside
        from = put(Role::Boot, BOOT);
    }
    if end < from + LEAST - 2 * GIB {
        return Err("small");
    }
    put(Role::Root, end - from);
    Ok(slots)
}

/// The plan for a choice, or the reason why not.
pub fn plan(disks: &[Disk], efi: bool, c: &Choice) -> Result<Plan, &'static str> {
    let disk = disks.iter().find(|d| d.path == c.disk).ok_or("gone")?;
    if disk.seal() != c.seal {
        return Err("changed");
    }
    let ways = disk.ways(efi);
    let windows = |but: Option<&str>| {
        disks
            .iter()
            .flat_map(|d| d.parts.iter().map(move |p| (d, p)))
            .any(|(d, p)| {
                p.kind == Kind::Windows
                    && Some(p.path.as_str()) != but
                    && !(c.way == "erase" && d.path == disk.path)
            })
    };
    let mut plan = Plan {
        disk: disk.path.clone(),
        encrypt: c.encrypt,
        windows: windows(None),
        ..Plan::default()
    };
    if c.way == "erase" {
        if !ways.erase {
            return Err("small");
        }
        plan.wipe = true;
        plan.forget = !plan.windows && disk.parts.iter().any(|p| p.kind == Kind::Windows);
        // The end is left alone: the copy of the table goes there
        let role = if efi { Role::Efi } else { Role::Bios };
        plan.add = carve(MIB, down(disk.size) - 2 * MIB, Some(role), c.encrypt)?;
        return Ok(plan);
    }
    if c.way == "own" {
        return own(disks, disk, efi, c);
    }
    if !efi || disk.table != "gpt" {
        return Err("old");
    }
    let (from, share) = match c.way.as_str() {
        "beside" => {
            let b = ways.beside.ok_or(ways.reason)?;
            (b.from, Some(down(c.size.clamp(b.least, b.most))))
        }
        // Which one is always said, unless there is only one
        "replace" => match ways.replace.as_slice() {
            [one] if c.piece.is_empty() => (one.path.clone(), None),
            all => {
                let one = all.iter().find(|r| r.path == c.piece).ok_or("gone")?;
                (one.path.clone(), None)
            }
        },
        "piece" => (c.piece.clone(), None),
        _ => return Err("gone"),
    };
    let place = (c.way == "replace")
        .then(|| disk.parts.iter().find(|p| p.path == from))
        .flatten()
        .and_then(|p| disk.place_of(p));
    let leaves = place.as_ref().map_or(&[][..], |p| p.2.as_slice());
    // The boot partition already there is shared, first the one on this disk
    plan.esp = disk
        .parts
        .iter()
        .filter(|p| !leaves.contains(&p.number))
        .chain(
            disks
                .iter()
                .filter(|d| d.path != disk.path && !d.external)
                .flat_map(|d| &d.parts),
        )
        .find(|p| p.kind == Kind::Efi)
        .map(|p| p.path.clone());
    let first = plan.esp.is_none().then_some(Role::Efi);
    if let Some(at) = from.strip_prefix("free:") {
        let at: u64 = at.parse().map_err(|_| "gone")?;
        let gap = disk
            .gaps()
            .into_iter()
            .find(|g| g.0 == at)
            .ok_or("changed")?;
        plan.add = carve(
            gap.0,
            share.map_or(gap.1, |s| s.min(gap.1)),
            first,
            c.encrypt,
        )?;
        return Ok(plan);
    }
    let part = disk.parts.iter().find(|p| p.path == from).ok_or("gone")?;
    if let Some(mine) = share {
        let keeps = down(part.size - mine);
        plan.shrink = Some((part.path.clone(), part.number, keeps));
        // Aligned from wherever the partition started
        let start = up(part.start + keeps);
        plan.add = carve(start, part.start + part.size - start, first, c.encrypt)?;
    } else {
        if part.kind == Kind::Efi {
            return Err("boot");
        }
        let (start, size, remove) =
            place.unwrap_or_else(|| (part.start, part.size, vec![part.number]));
        plan.remove = remove;
        plan.add = carve(start, size, first, c.encrypt)?;
        plan.windows = windows(Some(&part.path));
        plan.forget = part.kind == Kind::Windows && !plan.windows && plan.esp.is_some();
    }
    Ok(plan)
}

/// The disk as somebody shared it out by hand: every space has to fall on nothing, and the computer has to be able to start.
fn own(disks: &[Disk], disk: &Disk, efi: bool, c: &Choice) -> Result<Plan, &'static str> {
    if !efi {
        return Err("old");
    }
    // Here the password would only protect one of the spaces: it is not offered
    if c.encrypt {
        return Err("vault");
    }
    if c.leave
        .iter()
        .any(|p| !disk.parts.iter().any(|x| x.path == *p))
    {
        return Err("gone");
    }
    let stays = |p: &&Part| !c.leave.contains(&p.path);
    let wipe = disk.parts.iter().filter(stays).count() == 0;
    // Another kind of table can only be left whole
    if !wipe && disk.table != "gpt" {
        return Err("old");
    }
    let mut rest = disk.clone();
    rest.parts.retain(|p| !c.leave.contains(&p.path));
    if wipe {
        // The end is left alone: the copy of the table goes there
        rest.first = MIB;
        rest.last = down(disk.size) - MIB;
    }
    let gaps = rest.gaps();
    let mut add: Vec<Slot> = c
        .spaces
        .iter()
        .map(|w| Slot {
            role: w.role,
            start: w.start,
            size: w.size,
            format: w.format,
        })
        .collect();
    add.sort_by_key(|s| s.start);
    let mut last = 0;
    for s in &add {
        let end = s.start.checked_add(s.size).ok_or("changed")?;
        let inside = gaps.iter().any(|g| g.0 <= s.start && end <= g.0 + g.1);
        if s.start % MIB != 0 || s.size % MIB != 0 || s.start < last || !inside {
            return Err("changed");
        }
        if s.size < s.role.least() {
            return Err("small");
        }
        last = end;
    }
    let count = |r: Role| add.iter().filter(|s| s.role == r).count();
    if [
        Role::Efi,
        Role::Boot,
        Role::Root,
        Role::Home,
        Role::Swap,
        Role::Data,
    ]
    .into_iter()
    .any(|r| count(r) > 1)
        || count(Role::Root) == 0
        || count(Role::Bios) > 0
    {
        return Err("root");
    }
    let every = |d: &Disk, p: &Part| d.path != disk.path || !c.leave.contains(&p.path);
    let esp = if count(Role::Efi) > 0 {
        None
    } else {
        let near = rest.parts.iter();
        let far = disks
            .iter()
            .filter(|d| d.path != disk.path && !d.external)
            .flat_map(|d| &d.parts);
        let it = near.chain(far).find(|p| p.kind == Kind::Efi);
        Some(it.ok_or("start")?.path.clone())
    };
    let windows = disks.iter().any(|d| {
        d.parts
            .iter()
            .any(|p| p.kind == Kind::Windows && every(d, p))
    });
    let had = disk
        .parts
        .iter()
        .any(|p| p.kind == Kind::Windows && c.leave.contains(&p.path));
    Ok(Plan {
        disk: disk.path.clone(),
        wipe,
        remove: if wipe {
            vec![]
        } else {
            let gone = disk.parts.iter().filter(|p| c.leave.contains(&p.path));
            gone.map(|p| p.number).collect()
        },
        forget: had && !windows && (wipe || esp.is_some()),
        add,
        esp,
        windows,
        ..Plan::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn part(number: u32, start: u64, size: u64, kind: Kind) -> Part {
        Part {
            path: format!("/dev/x{number}"),
            number,
            start,
            size,
            kind,
            fs: String::new(),
            name: String::new(),
            used: None,
            low: None,
            trouble: None,
            mates: Vec::new(),
        }
    }

    /// The usual laptop: boot, reserved, Windows with 100 GB used, and recovery at the end.
    fn laptop() -> Disk {
        let mut windows = part(3, 117 * MIB, 470 * GIB, Kind::Windows);
        windows.low = Some(100 * GIB);
        let after = windows.start + windows.size;
        Disk {
            path: "/dev/x".into(),
            name: "Disk".into(),
            size: 476 * GIB,
            external: false,
            table: "gpt".into(),
            first: MIB,
            last: 476 * GIB - 17 * 512,
            parts: vec![
                part(1, MIB, 100 * MIB, Kind::Efi),
                part(2, 101 * MIB, 16 * MIB, Kind::Reserved),
                windows,
                part(4, after, 900 * MIB, Kind::Recovery),
            ],
        }
    }

    fn choose(d: &Disk, way: &str, size: u64) -> Choice {
        Choice {
            disk: d.path.clone(),
            way: way.into(),
            size,
            seal: d.seal(),
            ..Choice::default()
        }
    }

    /// Nothing new may step on what stays or leave the disk.
    fn sound(d: &Disk, p: &Plan) {
        let mut last = 0;
        for s in &p.add {
            assert_eq!(s.start % MIB, 0, "aligned");
            assert_eq!(s.size % MIB, 0);
            assert!(s.start >= last && s.size > 0, "in order");
            last = s.start + s.size;
            assert!(last <= d.last, "inside the disk");
            if p.wipe {
                continue;
            }
            for q in &d.parts {
                let size = match &p.shrink {
                    Some((path, _, size)) if *path == q.path => *size,
                    _ if p.remove.contains(&q.number) => 0,
                    _ => q.size,
                };
                assert!(
                    size == 0 || last <= q.start || s.start >= q.start + size,
                    "{s:?} steps on {q:?}"
                );
            }
        }
        assert_eq!(p.add.iter().filter(|s| s.role == Role::Root).count(), 1);
        // Only by hand does something else go after the system
        let by_hand = |s: &Slot| matches!(s.role, Role::Home | Role::Swap | Role::Data);
        if !p.add.iter().any(by_hand) {
            assert_eq!(p.add.last().unwrap().role, Role::Root);
        }
    }

    #[test]
    fn beside_windows() {
        let d = laptop();
        let w = d.ways(true);
        let b = w.beside.unwrap();
        assert_eq!((b.from.as_str(), b.least), ("/dev/x3", LEAST));
        assert_eq!(b.most, 470 * GIB - 100 * GIB - 15 * GIB);
        for size in [0, 20 * GIB, 100 * GIB + 12345, u64::MAX] {
            let p = plan(std::slice::from_ref(&d), true, &choose(&d, "beside", size)).unwrap();
            sound(&d, &p);
            let (path, number, keeps) = p.shrink.clone().unwrap();
            assert_eq!((path.as_str(), number), ("/dev/x3", 3));
            assert!(keeps >= 115 * GIB, "Windows keeps what it uses and more");
            assert_eq!(p.esp.as_deref(), Some("/dev/x1"));
            assert_eq!(p.add.len(), 1);
            assert!(p.windows && !p.forget && !p.wipe && p.remove.is_empty());
        }
    }

    #[test]
    fn encrypted_keeps_the_kernels_outside() {
        let d = laptop();
        let mut c = choose(&d, "beside", 100 * GIB);
        c.encrypt = true;
        let p = plan(std::slice::from_ref(&d), true, &c).unwrap();
        sound(&d, &p);
        assert_eq!(
            p.add.iter().map(|s| s.role).collect::<Vec<_>>(),
            [Role::Boot, Role::Root]
        );
        let mut c = choose(&d, "erase", 0);
        c.encrypt = true;
        let p = plan(std::slice::from_ref(&d), true, &c).unwrap();
        sound(&d, &p);
        assert_eq!(
            p.add.iter().map(|s| s.role).collect::<Vec<_>>(),
            [Role::Efi, Role::Boot, Role::Root]
        );
    }

    #[test]
    fn erase_everything() {
        let d = laptop();
        let p = plan(std::slice::from_ref(&d), true, &choose(&d, "erase", 0)).unwrap();
        sound(&d, &p);
        assert!(p.wipe && !p.windows && p.esp.is_none());
        assert_eq!(p.add[0].role, Role::Efi);
        // An old computer, without UEFI
        let p = plan(std::slice::from_ref(&d), false, &choose(&d, "erase", 0)).unwrap();
        sound(&d, &p);
        assert_eq!(p.add[0].role, Role::Bios);
    }

    #[test]
    fn replace_windows() {
        let d = laptop();
        let p = plan(std::slice::from_ref(&d), true, &choose(&d, "replace", 0)).unwrap();
        sound(&d, &p);
        assert_eq!(p.remove, [3]);
        assert!(p.forget && !p.windows);
        // With another Windows on a second disk, its start-up files stay
        let mut other = laptop();
        other.path = "/dev/y".into();
        for p in &mut other.parts {
            p.path = p.path.replace('x', "y");
        }
        let p = plan(&[d.clone(), other], true, &choose(&d, "replace", 0)).unwrap();
        assert!(!p.forget && p.windows);
        assert_eq!(p.esp.as_deref(), Some("/dev/x1"));
    }

    /// Windows with its own start-up and, after it, another system with a separate one.
    fn two_systems() -> Disk {
        let mut d = laptop();
        d.parts.truncate(3);
        d.parts[2].size = 330 * GIB;
        let after = d.parts[2].start + d.parts[2].size;
        d.parts.push(part(4, after, GIB, Kind::Efi));
        d.parts
            .push(part(5, after + GIB, 144 * GIB + 333, Kind::Linux));
        d.parts[4].mates = vec![4];
        d
    }

    #[test]
    fn replace_the_other_system() {
        let d = two_systems();
        let w = d.ways(true);
        assert_eq!(
            w.replace
                .iter()
                .map(|r| r.path.as_str())
                .collect::<Vec<_>>(),
            ["/dev/x3", "/dev/x5"]
        );
        assert!(w.replace[1].size >= 145 * GIB);
        let mut c = choose(&d, "replace", 0);
        // With two, it never guesses
        assert_eq!(plan(std::slice::from_ref(&d), true, &c), Err("gone"));
        c.piece = "/dev/x5".into();
        for encrypt in [false, true] {
            c.encrypt = encrypt;
            let p = plan(std::slice::from_ref(&d), true, &c).unwrap();
            sound(&d, &p);
            assert_eq!(p.remove, [4, 5]);
            assert_eq!(p.esp.as_deref(), Some("/dev/x1"), "it shares Windows' own");
            assert!(p.windows && !p.forget && !p.wipe && p.shrink.is_none());
            assert_eq!(
                p.add[0].start, d.parts[3].start,
                "from where its start-up was"
            );
        }
        // Windows leaves: the start-up of the other one stays
        c.piece = "/dev/x3".into();
        let p = plan(std::slice::from_ref(&d), true, &c).unwrap();
        sound(&d, &p);
        assert_eq!(p.remove, [3]);
        // Alone on the disk with everything its own: a new start-up is made
        let mut d = two_systems();
        d.parts.drain(..3);
        d.parts[0].start = MIB;
        d.parts[1].start = MIB + GIB;
        let p = plan(std::slice::from_ref(&d), true, &choose(&d, "replace", 0)).unwrap();
        sound(&d, &p);
        assert!(p.esp.is_none() && p.add[0].role == Role::Efi && !p.windows);
    }

    fn want(role: Role, start: u64, size: u64) -> Want {
        Want {
            role,
            start,
            size,
            format: Format::Ext4,
        }
    }

    #[test]
    fn by_hand_the_whole_disk() {
        let d = laptop();
        let one = std::slice::from_ref(&d);
        let mut c = choose(&d, "own", 0);
        c.leave = d.parts.iter().map(|p| p.path.clone()).collect();
        c.spaces = vec![
            want(Role::Home, 101 * GIB, 300 * GIB),
            want(Role::Efi, MIB, 512 * MIB),
            want(Role::Root, GIB, 100 * GIB),
            want(Role::Swap, 401 * GIB, 16 * GIB),
        ];
        let p = plan(one, true, &c).unwrap();
        sound(&d, &p);
        assert!(p.wipe && p.forget && !p.windows && p.esp.is_none() && p.remove.is_empty());
        assert_eq!(p.add[0].role, Role::Efi, "in the order of the disk");
        // Without something to start from, it does not go on
        c.spaces.remove(1);
        assert_eq!(plan(one, true, &c), Err("start"));
        assert_eq!(plan(one, false, &c), Err("old"));
    }

    #[test]
    fn by_hand_next_to_what_stays() {
        let d = laptop();
        let one = std::slice::from_ref(&d);
        let mut c = choose(&d, "own", 0);
        let at = up(d.parts[2].start);
        c.leave = vec!["/dev/x3".into()];
        c.spaces = vec![
            want(Role::Root, at, 60 * GIB),
            want(Role::Home, at + 60 * GIB, 100 * GIB),
        ];
        let p = plan(one, true, &c).unwrap();
        sound(&d, &p);
        assert_eq!(p.remove, [3]);
        assert_eq!(
            p.esp.as_deref(),
            Some("/dev/x1"),
            "it shares the one there is"
        );
        assert!(p.forget && !p.wipe);
        let good = c.clone();
        let mut fails = |says, with: &dyn Fn(&mut Choice)| {
            let mut c = good.clone();
            with(&mut c);
            assert_eq!(plan(one, true, &c), Err(says));
        };
        fails("changed", &|c| c.leave.clear()); // on top of Windows
        fails("changed", &|c| c.spaces[1].start -= GIB); // on top of each other
        fails("changed", &|c| c.spaces[1].size = 500 * GIB); // out of the disk
        fails("changed", &|c| c.spaces[1].size = u64::MAX - 5);
        fails("changed", &|c| c.spaces[0].start += 512);
        fails("small", &|c| c.spaces[0].size = 5 * GIB);
        fails("root", &|c| c.spaces[0].role = Role::Data);
        fails("root", &|c| c.spaces[1].role = Role::Root);
        fails("gone", &|c| c.leave.push("/dev/sda9".into()));
        fails("vault", &|c| c.encrypt = true);
        fails("start", &|c| c.leave.push("/dev/x1".into()));
        // An old table can only be left whole
        let mut old = laptop();
        old.table = "dos".into();
        assert_eq!(plan(&[old], true, &good), Err("old"));
    }

    #[test]
    fn unused_space_comes_first() {
        let mut d = laptop();
        d.size = 676 * GIB;
        d.last = 676 * GIB - 17 * 512;
        let b = d.ways(true).beside.unwrap();
        assert!(b.from.starts_with("free:"));
        let p = plan(
            std::slice::from_ref(&d),
            true,
            &choose(&d, "beside", 60 * GIB),
        )
        .unwrap();
        sound(&d, &p);
        assert!(p.shrink.is_none() && p.remove.is_empty());
        assert!(p.add[0].size > 190 * GIB);
        // By hand, all of it
        let mut c = choose(&d, "piece", 0);
        c.piece = b.from;
        let p = plan(std::slice::from_ref(&d), true, &c).unwrap();
        sound(&d, &p);
        assert!(p.add[0].size > 190 * GIB);
    }

    #[test]
    fn refusals() {
        let mut d = laptop();
        let old = choose(&d, "beside", 0);
        d.parts[3].size += MIB;
        let one = std::slice::from_ref(&d);
        assert_eq!(plan(one, true, &old), Err("changed"));
        assert_eq!(plan(&[], true, &old), Err("gone"));
        assert_eq!(plan(one, false, &choose(&d, "beside", 0)), Err("old"));
        assert_eq!(plan(one, true, &choose(&d, "", 0)), Err("gone"));
        let mut c = choose(&d, "piece", 0);
        c.piece = "/dev/x1".into();
        assert_eq!(plan(one, true, &c), Err("boot"));
        c.piece = "/dev/x4".into();
        assert_eq!(plan(one, true, &c), Err("small"));
        c.piece = "/dev/other1".into();
        assert_eq!(plan(one, true, &c), Err("gone"));
        for (trouble, says) in [("bitlocker", "bitlocker"), ("hibernated", "hibernated")] {
            let mut d = laptop();
            d.parts[2].trouble = Some(trouble);
            let one = std::slice::from_ref(&d);
            assert_eq!(plan(one, true, &choose(&d, "beside", 0)), Err(says));
        }
        let mut full = laptop();
        full.parts[2].low = Some(440 * GIB);
        assert_eq!(full.ways(true).reason, "room");
        let mut tiny = laptop();
        tiny.size = 16 * GIB;
        assert!(!tiny.ways(true).erase);
        let mut blank = laptop();
        blank.parts.clear();
        blank.table.clear();
        let w = blank.ways(true);
        assert!(w.erase && w.beside.is_none() && w.reason == "empty");
        let p = plan(
            std::slice::from_ref(&blank),
            true,
            &choose(&blank, "erase", 0),
        )
        .unwrap();
        sound(&blank, &p);
    }
}

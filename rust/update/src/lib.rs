//! System versions, as root and from systemd (`nix/update.nix`): look for a new one (`releases.rs`), stage it, roll back to
//! another, and delete old ones. Nothing changes live: the new version applies on reboot, and if anything fails the computer stays as it was.
//! Settings reads progress from `/run/nakar/update.json`; it supplies the text itself, only status and Nix detail go here.
pub mod graphics;
pub mod releases;
// untranslated: from here
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value as V, json};
use std::{
    collections::{HashMap, VecDeque},
    fs,
    io::{BufRead, BufReader},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const USAGE: &str = "Usage: nakar update look | search | version N | clean | graphics nvidia|free | create put|remove";
/// How many versions are always kept and how many days the others last.
const SAVE: usize = 3;
const DAYS: u64 = 30;

pub fn main(args: &[String]) -> i32 {
    let place = Place::from_machine();
    let r = match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["look"] => place.look(),
        ["search"] => place.search(),
        ["version", n] => n.parse().context(USAGE).and_then(|n: u64| place.back(n)),
        ["clean"] => place.clean(),
        ["graphics", which @ ("nvidia" | "free")] => place.graphics(which == "nvidia"),
        ["create", what @ ("put" | "remove")] => place.create(what == "put"),
        _ => {
            eprintln!("{USAGE}");
            return 2;
        }
    };
    let Err(e) = r else { return 0 };
    eprintln!("nakar update: {e:#}");
    place.points(json!({"state": "failed", "error": format!("{e:#}")}));
    1
}

struct Place {
    /// `/nix/var/nix/profiles`: `system` and `system-N-link`.
    profiles: PathBuf,
    /// What Settings watches while working; cleared on shutdown.
    now: PathBuf,
    /// Last known status, for after reboot.
    last: PathBuf,
    channels: PathBuf,
    recipe: PathBuf,
    /// Hardware-dependent part of the config; loaded by `configuration.nix` since installation.
    machine: PathBuf,
    /// The NakarOS sources the system is built from.
    sources: PathBuf,
    /// Where new versions are kept while they are prepared.
    store: PathBuf,
    /// Where they are published.
    address: String,
    /// Folder of Nix commands; empty means PATH. Tests put their own here.
    orders: PathBuf,
}

impl Place {
    fn from_machine() -> Self {
        Self {
            profiles: "/nix/var/nix/profiles".into(),
            now: "/run/nakar/update.json".into(),
            last: "/var/lib/nakar/update.json".into(),
            channels: "/nix/var/nix/profiles/per-user/root/channels/nixos".into(),
            recipe: "/etc/nixos/configuration.nix".into(),
            machine: "/etc/nixos/nakaros-machine.nix".into(),
            sources: "/etc/nixos/nakaros".into(),
            store: "/var/lib/nakar/versions".into(),
            address: releases::address(),
            orders: PathBuf::new(),
        }
    }

    fn order(&self, name: &str) -> Command {
        Command::new(self.orders.join(name))
    }

    fn points(&self, mut state: V) {
        state["when"] = json!(
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_secs())
        );
        // If progress cannot be reported, work continues
        if let Err(e) = save(&self.now, &state) {
            eprintln!("nakar update: {e:#}");
        }
    }

    fn finishes(&self, state: V) {
        self.points(state);
        let r = fs::read(&self.now)
            .map_err(anyhow::Error::from)
            .and_then(|t| Ok(serde_json::from_slice::<V>(&t)?))
            .and_then(|mut v| {
                if v["state"] == "ready" {
                    v["state"] = json!("idle"); // after reboot nothing is "ready" anymore: it was either applied or dropped
                }
                save(&self.last, &v)
            });
        if let Err(e) = r {
            eprintln!("nakar update: {e:#}");
        }
    }

    fn current(&self) -> Result<PathBuf> {
        fs::canonicalize(self.profiles.join("system")).context("Could not find the current version")
    }

    /// Saved versions, newest to oldest, with age in days.
    fn versions(&self) -> Result<Vec<(u64, u64)>> {
        let mut list = Vec::new();
        for e in fs::read_dir(&self.profiles)?.flatten() {
            let name = e.file_name();
            let Some(n) = name.to_str().and_then(|n| {
                n.strip_prefix("system-")?
                    .strip_suffix("-link")?
                    .parse()
                    .ok()
            }) else {
                continue;
            };
            let age = fs::symlink_metadata(e.path())
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.elapsed().ok())
                .map_or(0, |d| d.as_secs() / 86400);
            list.push((n, age));
        }
        list.sort_unstable_by(|a, b| b.cmp(a));
        Ok(list)
    }

    fn number(&self) -> Option<u64> {
        let link = fs::read_link(self.profiles.join("system")).ok()?;
        link.file_name()?
            .to_str()?
            .strip_prefix("system-")?
            .strip_suffix("-link")?
            .parse()
            .ok()
    }

    /// Only one thing at a time touches the system. Without waiting, `None` if something else is at it.
    fn lock(&self, wait: bool) -> Result<Option<Turn>> {
        let at = self.now.with_extension("lock");
        fs::create_dir_all(at.parent().context("Path without a folder")?)?;
        let file = fs::File::create(at)?;
        if wait {
            file.lock()?;
            return Ok(Some(Turn(file)));
        }
        Ok(file.try_lock().is_ok().then_some(Turn(file)))
    }

    /// The newly built version becomes the next boot target; if it is the same, nothing to apply.
    fn put(&self, fresh: &Path, before: &Path, de: &str) -> Result<()> {
        if fresh == before {
            self.finishes(json!({"state": "idle", "to": de, "version": self.number()}));
            return Ok(());
        }
        runs(
            self.order("nix-env")
                .arg("-p")
                .arg(self.profiles.join("system"))
                .arg("--set")
                .arg(fresh),
        )?;
        self.on_restart(de)
    }

    fn graphics(&self, nvidia: bool) -> Result<()> {
        let fresh = if nvidia {
            graphics::recipe(&graphics::cards(Path::new("/sys/bus/pci/devices")))
                .context("There is no NVIDIA card with its own driver in this computer")?
        } else {
            graphics::EMPTY.into()
        };
        self.piece(&with_create(&fresh, self.machine()?.contains(CREATE)))
    }

    /// Tools for creating themes and apps (`nix/create.nix`).
    fn create(&self, si: bool) -> Result<()> {
        self.piece(&with_create(&self.machine()?, si))
    }

    fn machine(&self) -> Result<String> {
        fs::read_to_string(&self.machine)
            .context("In this installation the hardware part is not separate")
    }

    /// Changes the hardware part and builds the version; if it fails, leaves it as it was.
    fn piece(&self, text: &str) -> Result<()> {
        let _lock = self.lock(true)?;
        let old = self.machine()?;
        let before = self.current()?;
        let de = label(&before);
        write(&self.machine, text)?;
        self.build(&de, None)
            .and_then(|n| self.put(&n, &before, &de))
            .inspect_err(|_| {
                if let Err(e) = write(&self.machine, &old) {
                    eprintln!("nakar update: {e:#}");
                }
            })
    }

    /// `made`: the version it goes to and the folder with its programs already made.
    fn build(&self, de: &str, made: Option<(&str, &Path)>) -> Result<PathBuf> {
        let mut progress = Progress::default();
        let mut seen = Instant::now() - Duration::from_secs(9);
        let to = made.map(|m| m.0);
        self.points(json!({"state": "downloading", "from": de, "to": to, "percent": releases::along(None, made.is_some())}));
        let mut order = self.order("nix-build");
        if let Some((_, pieces)) = made {
            // They were checked on arrival: they do not need the signature of the official store
            order.args(["--option", "extra-substituters"]);
            order.arg(format!("file://{}?trusted=true", pieces.display()));
            order.args(["--option", "always-allow-substitutes", "true"]);
        }
        let mut child = order
            .args(["<nixpkgs/nixos>", "-A", "system", "--no-out-link"])
            .args(["--log-format", "internal-json", "-v"])
            .arg("-I")
            .arg(format!("nixpkgs={}", self.channels.display()))
            .arg("-I")
            .arg(format!("nixos-config={}", self.recipe.display()))
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .context("nix-build")?;
        let output = child.stdout.take().context("nix-build")?;
        let reader = std::thread::spawn(move || std::io::read_to_string(output));
        // Bytes, not text: what a program prints while building can contain anything
        let mut failures = BufReader::new(child.stderr.take().context("nix-build")?);
        let mut line = Vec::new();
        while failures.read_until(b'\n', &mut line)? > 0 {
            progress.hears(&String::from_utf8_lossy(&line));
            line.clear();
            if seen.elapsed() > Duration::from_millis(700) {
                seen = Instant::now();
                self.points(json!({
                    "state": if progress.compiles() { "building" } else { "downloading" },
                    "from": de,
                    "to": to,
                    "percent": releases::along(progress.percent(), made.is_some()),
                }));
            }
        }
        let ok = child.wait()?.success();
        let path = reader.join().ok().context("nix-build")??;
        ensure!(ok, "{}", progress.failure());
        let path = PathBuf::from(path.trim());
        ensure!(
            path.join("bin/switch-to-configuration").is_file(),
            "nix-build did not produce a complete system"
        );
        Ok(path)
    }

    /// Sets the boot menu to the version `system` points to, without touching the running session.
    fn on_restart(&self, de: &str) -> Result<()> {
        let fresh = self.current()?;
        runs(Command::new(fresh.join("bin/switch-to-configuration")).arg("boot"))?;
        self.finishes(json!({"state": "ready", "from": de, "to": label(&fresh), "version": self.number(), "percent": 100}));
        Ok(())
    }

    fn back(&self, n: u64) -> Result<()> {
        let _lock = self.lock(true)?;
        ensure!(
            self.profiles.join(format!("system-{n}-link")).exists(),
            "Version {n} is no longer kept"
        );
        let de = label(&self.current()?);
        self.points(json!({"state": "building", "from": de, "percent": null}));
        self.nix_env(&["--switch-generation", &n.to_string()])?;
        self.on_restart(&de)
    }

    fn clean(&self) -> Result<()> {
        let _lock = self.lock(true)?;
        let worn = self.number();
        let excess: Vec<String> = excess(&self.versions()?, worn)
            .iter()
            .map(u64::to_string)
            .collect();
        self.points(json!({"state": "building", "percent": null}));
        if !excess.is_empty() {
            let mut args = vec!["--delete-generations"];
            args.extend(excess.iter().map(String::as_str));
            self.nix_env(&args)?;
        }
        runs(&mut self.order("nix-collect-garbage"))?;
        // The boot menu stops offering the deleted ones
        runs(Command::new(self.current()?.join("bin/switch-to-configuration")).arg("boot"))?;
        self.finishes(json!({"state": "idle", "to": label(&self.current()?), "version": worn}));
        Ok(())
    }

    fn nix_env(&self, args: &[&str]) -> Result<()> {
        runs(
            self.order("nix-env")
                .arg("-p")
                .arg(self.profiles.join("system"))
                .args(args),
        )
    }
}

const CREATE: &str = "  nakar.create.enable = true;\n";

/// Same config with the creation tools enabled, or without them.
fn with_create(recipe: &str, si: bool) -> String {
    let clean = recipe.replace(CREATE, "");
    if !si {
        return clean;
    }
    // Before the closing brace that ends the module
    let Some((body, _)) = clean.trim_end().rsplit_once('}') else {
        return clean;
    };
    let body = body.trim_end_matches(' ');
    let jump = if body.ends_with('\n') { "" } else { "\n" };
    format!("{body}{jump}{CREATE}}}\n")
}

/// Deletable versions: neither current, nor latest, nor recent.
fn excess(versions: &[(u64, u64)], worn: Option<u64>) -> Vec<u64> {
    versions
        .iter()
        .skip(SAVE)
        .filter(|(n, days)| *days > DAYS && Some(*n) != worn)
        .map(|(n, _)| *n)
        .collect()
}

/// The NakarOS version of a system; before there were any, that of what is underneath.
pub fn label(system: &Path) -> String {
    fs::read_to_string(system.join("etc/nakar/version"))
        .or_else(|_| fs::read_to_string(system.join("nixos-version")))
        .map(|t| t.trim().to_owned())
        .unwrap_or_default()
}

fn save(path: &Path, v: &V) -> Result<()> {
    write(path, &v.to_string())
}

fn write(path: &Path, text: &str) -> Result<()> {
    let other = path.with_extension("fresh");
    fs::create_dir_all(path.parent().context("Path without a folder")?)?;
    fs::write(&other, text)?;
    fs::rename(&other, path).with_context(|| path.display().to_string())
}

/// The lock is let go here, not when the file closes: a process that is just starting still holds a copy of it for an instant.
struct Turn(fs::File);
impl Drop for Turn {
    fn drop(&mut self) {
        let _ = self.0.unlock();
    }
}

fn runs(order: &mut Command) -> Result<()> {
    let name = order.get_program().to_string_lossy().into_owned();
    let r = order
        .stdin(Stdio::null())
        .output()
        .with_context(|| name.clone())?;
    eprint!("{}", String::from_utf8_lossy(&r.stderr));
    if r.status.success() {
        return Ok(());
    }
    let said = String::from_utf8_lossy(&r.stderr);
    let end: Vec<&str> = said.lines().rev().take(12).collect();
    bail!(
        "{name}: {}",
        end.into_iter().rev().collect::<Vec<_>>().join("\n")
    )
}

/// What Nix reports with `internal-json`: how much to download and build, and how far along.
#[derive(Default)]
struct Progress {
    families: HashMap<u64, u64>,
    /// By job kind (103 copy, 104 build): done and expected.
    accounts: HashMap<u64, (u64, u64)>,
    last: VecDeque<String>,
}

impl Progress {
    fn hears(&mut self, line: &str) {
        let Some(v) = line
            .trim()
            .strip_prefix("@nix ")
            .and_then(|l| serde_json::from_str::<V>(l).ok())
        else {
            self.said(line);
            return;
        };
        let id = v["id"].as_u64().unwrap_or(0);
        match v["action"].as_str() {
            Some("start") => {
                if let Some(c @ (103 | 104)) = v["type"].as_u64() {
                    self.families.insert(id, c);
                }
            }
            Some("stop") => {
                self.families.remove(&id);
            }
            Some("result") if v["type"] == 105 => {
                if let Some(c) = self.families.get(&id) {
                    let f = |n: usize| v["fields"][n].as_u64().unwrap_or(0);
                    self.accounts.insert(*c, (f(0), f(1)));
                }
            }
            Some("msg") if v["level"].as_u64().unwrap_or(9) <= 1 => {
                self.said(v["raw_msg"].as_str().or(v["msg"].as_str()).unwrap_or(""));
            }
            _ => {}
        }
    }

    fn said(&mut self, text: &str) {
        let clean = sin_color(text.trim_end());
        if clean.trim().is_empty() {
            return;
        }
        if self.last.len() == 30 {
            self.last.pop_front();
        }
        eprintln!("{clean}");
        self.last.push_back(clean);
    }

    fn compiles(&self) -> bool {
        let (lowered, lower) = self.accounts.get(&103).copied().unwrap_or_default();
        lowered >= lower && self.accounts.get(&104).is_some_and(|c| c.1 > 0)
    }

    fn percent(&self) -> Option<u64> {
        let (done, all) = self
            .accounts
            .values()
            .fold((0, 0), |a, c| (a.0 + c.0.min(c.1), a.1 + c.1));
        (all > 0).then(|| done * 100 / all)
    }

    fn failure(&self) -> String {
        if self.last.is_empty() {
            return "nix-build".into();
        }
        self.last.iter().cloned().collect::<Vec<_>>().join("\n")
    }
}

fn sin_color(t: &str) -> String {
    let mut out = String::with_capacity(t.len());
    let mut chars = t.chars();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            for d in chars.by_ref() {
                if d.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}
// untranslated: to here

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    #[test]
    fn progress_adds_what_downloads_and_what_compiles() {
        let mut a = Progress::default();
        assert_eq!(a.percent(), None);
        for l in [
            r#"@nix {"action":"start","id":1,"type":103,"text":""}"#,
            r#"@nix {"action":"start","id":2,"type":104,"text":""}"#,
            r#"@nix {"action":"result","id":1,"type":105,"fields":[30,60,4,0]}"#,
            r#"@nix {"action":"result","id":2,"type":105,"fields":[0,40,1,0]}"#,
            r#"@nix {"action":"result","id":99,"type":105,"fields":[7,7,0,0]}"#,
        ] {
            a.hears(l);
        }
        assert_eq!((a.percent(), a.compiles()), (Some(30), false));
        a.hears(r#"@nix {"action":"result","id":1,"type":105,"fields":[60,60,0,0]}"#);
        assert_eq!((a.percent(), a.compiles()), (Some(60), true));
    }

    #[test]
    fn the_failure_tells_the_last_nix_said_without_colors() {
        let mut a = Progress::default();
        a.hears("@nix esto no es json");
        a.hears("@nix {\"action\":\"msg\",\"level\":0,\"msg\":\"\\u001b[31;1merror:\\u001b[0m no hay red\"}");
        a.hears(r#"@nix {"action":"msg","level":3,"msg":"bajando cosas"}"#);
        assert!(a.failure().ends_with("\nerror: no hay red"));
        assert!(!a.failure().contains("downloading"));
    }

    #[test]
    fn keeps_the_current_the_last_and_the_recent_ones() {
        let v = [(9, 1), (8, 40), (7, 50), (6, 60), (5, 70), (4, 10), (3, 90)];
        assert_eq!(excess(&v, Some(5)), [6, 3]);
        assert!(excess(&v[..3], None).is_empty());
    }

    #[test]
    fn the_versions_come_from_the_links() {
        let t = tempfile::tempdir().unwrap();
        let s = Place {
            profiles: t.path().into(),
            now: t.path().join("run/a.json"),
            last: t.path().join("var/a.json"),
            channels: "/".into(),
            recipe: "/".into(),
            machine: "/".into(),
            sources: "/".into(),
            store: t.path().join("var"),
            address: String::new(),
            orders: t.path().join("bin"),
        };
        fs::create_dir(t.path().join("sis")).unwrap();
        fs::write(t.path().join("sis/nixos-version"), "26.11\n").unwrap();
        for n in [2, 10, 9] {
            symlink("sis", t.path().join(format!("system-{n}-link"))).unwrap();
        }
        symlink("system-10-link", t.path().join("system")).unwrap();
        symlink("x", t.path().join("system-odd-link")).unwrap();
        let n: Vec<u64> = s.versions().unwrap().iter().map(|v| v.0).collect();
        assert_eq!((n, s.number()), (vec![10, 9, 2], Some(10)));
        assert_eq!(label(&s.current().unwrap()), "26.11");
        assert!(s.back(4).is_err());
        s.finishes(json!({"state": "ready", "version": 10}));
        let reads = |r: &Path| serde_json::from_slice::<V>(&fs::read(r).unwrap()).unwrap();
        assert_eq!(reads(&s.now)["state"], "ready");
        assert_eq!(reads(&s.last)["state"], "idle");
    }

    #[test]
    fn create_goes_on_and_off_without_touching_the_graphics() {
        let nothing = with_create(graphics::EMPTY, true);
        assert_eq!(nothing, format!("{{ ... }}: {{\n{CREATE}}}\n"));
        assert_eq!(with_create(&nothing, true), nothing);
        assert_eq!(with_create(&nothing, false), "{ ... }: {\n}\n");
        let nvidia = "{ lib, ... }: {\n  hardware.nvidia = {\n    open = true;\n  };\n}\n";
        let both = with_create(nvidia, true);
        assert!(both.ends_with(&format!("  }};\n{CREATE}}}\n")));
        assert_eq!(with_create(&both, false), nvidia);
    }

    /// A fake computer: Nix commands that only move symlinks inside a folder.
    fn machine(builds: &str) -> (tempfile::TempDir, Place) {
        use std::os::unix::fs::PermissionsExt;
        let t = tempfile::tempdir().unwrap();
        let r = t.path();
        for (n, v) in [("old", "26.11.1"), ("new", "26.11.2")] {
            fs::create_dir_all(r.join(n).join("bin")).unwrap();
            fs::write(r.join(n).join("nixos-version"), v).unwrap();
        }
        fs::create_dir(r.join("bin")).unwrap();
        let puts = |path: &str, body: &str| {
            let path = r.join(path);
            fs::write(&path, format!("#!/bin/sh\ncd '{}'\n{body}\n", r.display())).unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        };
        for n in ["old", "new"] {
            puts(
                &format!("{n}/bin/switch-to-configuration"),
                &format!("echo {n} $1 >>done"),
            );
        }
        puts("bin/nix-channel", "echo channel $1 >>done");
        puts("bin/nix-build", builds);
        puts(
            "bin/nix-env",
            "echo env $3 >>done\n[ $3 = --set ] && ln -s \"$4\" system-2-link && ln -sfn system-2-link system\n[ $3 = --switch-generation ] && ln -sfn system-$4-link system\ntrue",
        );
        symlink(r.join("old"), r.join("system-1-link")).unwrap();
        symlink("system-1-link", r.join("system")).unwrap();
        let s = Place {
            profiles: r.into(),
            now: r.join("run/a.json"),
            last: r.join("var/a.json"),
            channels: "/".into(),
            recipe: "/".into(),
            machine: r.join("machine.nix"),
            sources: r.join("etc/nakaros"),
            store: r.join("var/versions"),
            address: format!("file://{}", r.join("published").display()),
            orders: r.join("bin"),
        };
        (t, s)
    }
    fn done(t: &tempfile::TempDir) -> String {
        fs::read_to_string(t.path().join("done"))
            .unwrap()
            .replace('\n', "; ")
    }
    fn state(s: &Place) -> V {
        serde_json::from_slice(&fs::read(&s.now).unwrap()).unwrap()
    }

    /// Publishes a version: its sources, its pieces, and what it says about itself.
    fn publishes(t: &tempfile::TempDir, version: &str, important: bool) {
        let r = t.path();
        let sh = |text: &str| {
            let o = Command::new("sh")
                .arg("-c")
                .arg(text)
                .current_dir(r)
                .output()
                .unwrap();
            assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
            String::from_utf8(o.stdout).unwrap()
        };
        sh(&format!(
            "mkdir -p published src/nix made etc/nakaros/nix channel; echo {version} >src/VERSION; echo new >src/nix/nakaros.nix; echo old >etc/nakaros/nix/nakaros.nix; \
             echo piece >made/nix-cache-info; tar -C src -czf published/s.tar.gz .; tar -C made -cf published/p.tar ."
        ));
        let sums = sh("sha256sum published/s.tar.gz published/p.tar");
        let sum = |n: usize| sums.lines().nth(n).unwrap()[..64].to_owned();
        let news = json!({
            "version": version,
            "nixpkgs": {"revision": "a".repeat(40), "url": "https://example.org/base.tar.gz"},
            "sources": {"file": "s.tar.gz", "sha256": sum(0)},
            "pieces": {"file": "p.tar", "sha256": sum(1), "size": 10240},
            "history": [{"version": version, "important": false}, {"version": "26.11.2", "important": important}],
        });
        fs::write(r.join("published/release.json"), news.to_string()).unwrap();
        for (n, body) in [
            (
                "curl",
                "while [ $# -gt 1 ]; do [ \"$1\" = -o ] && o=$2; shift; done; cp \"${1#file://}\" \"$o\"",
            ),
            ("tar", "exec tar \"$@\""),
            ("sha256sum", "exec sha256sum \"$@\""),
        ] {
            use std::os::unix::fs::PermissionsExt;
            let at = r.join("bin").join(n);
            fs::write(&at, format!("#!/bin/sh\n{body}\n")).unwrap();
            fs::set_permissions(&at, fs::Permissions::from_mode(0o755)).unwrap();
        }
    }

    #[test]
    fn a_new_version_is_told_without_downloading_it() {
        let (t, s) = machine("exit 1");
        publishes(&t, "26.11.3", true);
        s.look().unwrap();
        let e = state(&s);
        assert_eq!(
            (&e["state"], &e["to"], &e["important"]),
            (&json!("available"), &json!("26.11.3"), &json!(true))
        );
        // It is still known after restarting, and without a connection
        assert_eq!(
            serde_json::from_slice::<V>(&fs::read(&s.last).unwrap()).unwrap()["state"],
            "available"
        );
        fs::remove_dir_all(t.path().join("published")).unwrap();
        s.look().unwrap();
        assert_eq!(
            (&state(&s)["state"], &state(&s)["offline"]),
            (&json!("available"), &json!(true))
        );
        assert!(!t.path().join("done").exists());
    }

    #[test]
    fn the_new_version_is_ready_to_restart_and_can_be_undone() {
        let (t, s) =
            machine("echo \"$@\" >>asked; cat etc/nakaros/nix/nakaros.nix >>asked; echo $PWD/new");
        publishes(&t, "26.11.2", false);
        s.search().unwrap();
        assert_eq!(
            done(&t),
            "channel --list; channel --add; channel --update; env --set; new boot; "
        );
        let asked = fs::read_to_string(t.path().join("asked")).unwrap();
        assert!(asked.contains("versions/next/made?trusted=true") && asked.ends_with("new\n"));
        let e = state(&s);
        assert_eq!(
            (&e["state"], &e["from"], &e["to"], &e["version"]),
            (
                &json!("ready"),
                &json!("26.11.1"),
                &json!("26.11.2"),
                &json!(2)
            )
        );
        assert!(!s.store.join("next").exists());
        // Looking again does not hide that it waits for the restart
        s.look().unwrap();
        assert_eq!(state(&s)["state"], "ready");
        s.back(1).unwrap();
        assert!(done(&t).ends_with("env --switch-generation; old boot; "));
        assert_eq!(state(&s)["to"], "26.11.1");
    }

    #[test]
    fn with_nothing_new_nothing_is_touched() {
        let (t, s) = machine("exit 1");
        publishes(&t, "26.11.1", true);
        s.search().unwrap();
        assert!(!t.path().join("done").exists());
        assert_eq!(state(&s)["state"], "idle");
    }

    #[test]
    fn if_it_fails_everything_stays_as_it_was() {
        let (t, s) = machine("echo 'error: no cabe en el disco' >&2; exit 1");
        publishes(&t, "26.11.2", false);
        assert!(format!("{:#}", s.search().unwrap_err()).contains("no cabe en el disco"));
        assert!(done(&t).ends_with("channel --update; channel --rollback; "));
        assert_eq!(s.number(), Some(1));
        let nix = s.sources.join("nix/nakaros.nix");
        assert_eq!(fs::read_to_string(&nix).unwrap(), "old\n");
        // Something that is not what was published does not even get that far
        fs::write(t.path().join("published/p.tar"), "another thing").unwrap();
        assert!(format!("{:#}", s.search().unwrap_err()).contains("did not arrive whole"));
        assert_eq!(fs::read_to_string(&nix).unwrap(), "old\n");
    }

    #[test]
    fn versions_are_compared_by_their_numbers() {
        use releases::newer;
        assert!(newer("0.10.0", "0.9.9") && newer("1.0.0", "26.11.20261219.278fc09"));
        assert!(!newer("0.1.0", "0.1.0") && !newer("x", "0.1.0") && !newer("0.1", "0.0.1"));
    }

    #[test]
    fn if_the_new_graphics_fail_the_recipe_goes_back_to_the_previous_one() {
        let (t, s) = machine(
            "grep -q nvidia machine.nix && { echo 'error: roto' >&2; exit 1; }; echo $PWD/new",
        );
        fs::write(&s.machine, graphics::EMPTY).unwrap();
        assert!(s.piece("nvidia").is_err());
        assert_eq!(fs::read_to_string(&s.machine).unwrap(), graphics::EMPTY);
        s.piece("otra cosa").unwrap();
        assert_eq!(fs::read_to_string(&s.machine).unwrap(), "otra cosa");
        assert_eq!(done(&t), "env --set; new boot; ");
    }
}

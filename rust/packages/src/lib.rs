//! Packages interface. Input and output are newline-delimited JSON messages.
mod create;
mod extract;
mod file;
mod native;
mod seven;
mod zip;
use anyhow::{Context, Result, bail, ensure};
use file::{Bundle, Input};
use nakar_files::{cancel, exists, name, package_name, parent, single, space, throw};
use nakar_language::tr;
use serde_json::{Value as V, json};
use std::{
    collections::HashSet,
    env,
    fs::{self, File},
    io::{self, IsTerminal, Read, Write},
    os::unix::fs::{MetadataExt, PermissionsExt},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};
use tempfile::TempDir;

#[derive(Debug)]
struct Failure(&'static str, String);
impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(&self.1)
    }
}
impl std::error::Error for Failure {}
fn failure(code: &'static str, s: impl Into<String>) -> anyhow::Error {
    Failure(code, s.into()).into()
}
fn password() -> anyhow::Error {
    failure(
        "password",
        nakar_language::t("The correct password is required"),
    )
}
fn broken() -> anyhow::Error {
    failure(
        "damaged",
        nakar_language::t("Archive is damaged or incomplete"),
    )
}
fn busy(p: &Path) -> anyhow::Error {
    failure("exists", tr!("There is already a \"{n}\"", n = name(p)))
}
fn denied() -> anyhow::Error {
    failure(
        "perm",
        nakar_language::t("Can't read or write in this folder"),
    )
}
fn emit(v: V) -> Result<()> {
    let mut out = io::stdout().lock();
    serde_json::to_writer(&mut out, &v)?;
    out.write_all(b"\n")?;
    out.flush()?;
    Ok(())
}
fn text(v: &V) -> &str {
    v.as_str().unwrap_or_default()
}
fn strings(v: &V) -> impl Iterator<Item = &str> {
    v.as_array().into_iter().flatten().filter_map(V::as_str)
}
fn absolute(p: &str) -> Result<PathBuf> {
    ensure!(!p.is_empty(), "{}", nakar_language::t("Missing path"));
    Ok(std::path::absolute(p)?)
}
fn safe(s: &str) -> Result<PathBuf> {
    ensure!(
        !s.contains('\0'),
        failure(
            "format",
            nakar_language::t("Archive contains an unsafe path")
        )
    );
    let mut out = PathBuf::new();
    for part in s.replace('\\', "/").split('/') {
        match part {
            "" | "." => {}
            ".." => bail!(failure(
                "format",
                nakar_language::t("Archive contains an unsafe path")
            )),
            p => out.push(p),
        }
    }
    ensure!(
        !out.as_os_str().is_empty(),
        failure(
            "format",
            nakar_language::t("Archive contains an unsafe path")
        )
    );
    Ok(out)
}

pub(crate) fn local_to_ms(year: i32, month: u32, day: u32, hour: i32, min: i32, sec: i32) -> i64 {
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    tm.tm_year = year - 1900;
    tm.tm_mon = month.clamp(1, 12) as i32 - 1;
    tm.tm_mday = day.clamp(1, 31) as i32;
    tm.tm_hour = hour.clamp(0, 23);
    tm.tm_min = min.clamp(0, 59);
    tm.tm_sec = sec.clamp(0, 60);
    tm.tm_isdst = -1;
    let t = unsafe { libc::mktime(&mut tm) };
    if t < 0 { 0 } else { t * 1000 }
}

pub(crate) fn put_mtime(path: &Path, mtime_ms: i64) {
    if mtime_ms <= 0 {
        return;
    }
    let Ok(cpath) = std::ffi::CString::new(path.as_os_str().as_encoded_bytes()) else {
        return;
    };
    let sec = mtime_ms / 1000;
    let nsec = (mtime_ms % 1000) * 1_000_000;
    let ts = [
        libc::timespec {
            tv_sec: sec,
            tv_nsec: nsec,
        },
        libc::timespec {
            tv_sec: sec,
            tv_nsec: nsec,
        },
    ];
    unsafe {
        libc::utimensat(
            libc::AT_FDCWD,
            cpath.as_ptr(),
            ts.as_ptr(),
            libc::AT_SYMLINK_NOFOLLOW,
        );
    }
}

pub(crate) fn copy_mtime(src: &Path, dst: &Path) {
    if let Ok(m) = fs::symlink_metadata(src) {
        let ms = m
            .mtime()
            .saturating_mul(1000)
            .saturating_add(m.mtime_nsec() / 1_000_000);
        put_mtime(dst, ms);
    }
}
struct Job {
    opt: V,
    cancel: Arc<AtomicBool>,
    rx: mpsc::Receiver<V>,
    start: Instant,
    last: Option<Instant>,
    total: u64,
    done: u64,
    failures: Vec<String>,
}
impl Job {
    fn start() -> Result<Self> {
        let cancel = cancel()?;
        let c = cancel.clone();
        let (tx, rx) = mpsc::channel();
        let mut first = String::new();
        let mut opt = if io::stdin().is_terminal() {
            json!({})
        } else if io::stdin().read_line(&mut first)? > 0 {
            serde_json::from_str(&first).context(nakar_language::t("Invalid options"))?
        } else {
            json!({})
        };
        if opt.is_array() {
            opt = json!({"paths":opt})
        }
        ensure!(
            opt.is_object(),
            "{}",
            nakar_language::t("Expected a JSON object")
        );
        for k in ["password", "newPassword"] {
            ensure!(
                !text(&opt[k]).contains(['\0', '\n', '\r']),
                "{}",
                nakar_language::t("Password contains an unsupported character")
            )
        }
        std::thread::spawn(move || {
            for l in io::stdin().lines().map_while(io::Result::ok) {
                let Ok(v) = serde_json::from_str::<V>(&l) else {
                    continue;
                };
                if v["cancel"] == true || v == "cancel" {
                    c.store(true, Ordering::Relaxed);
                    break;
                }
                if tx.send(v).is_err() {
                    break;
                }
            }
        });
        Ok(Self {
            opt,
            cancel,
            rx,
            start: Instant::now(),
            last: None,
            total: 0,
            done: 0,
            failures: vec![],
        })
    }
    fn check(&self) -> Result<()> {
        if self.cancel.load(Ordering::Relaxed) {
            bail!(failure(
                "cancelled",
                nakar_language::t("Operation cancelled")
            ))
        }
        Ok(())
    }
    fn ask(&self, v: V) -> Result<V> {
        emit(v)?;
        loop {
            self.check()?;
            match self.rx.recv_timeout(Duration::from_millis(50)) {
                Ok(r) => return Ok(r),
                Err(mpsc::RecvTimeoutError::Timeout) => (),
                Err(_) => {
                    self.check()?;
                    bail!(failure(
                        "cancelled",
                        nakar_language::t("No response received")
                    ))
                }
            }
        }
    }
    fn progress(&mut self, n: u64, f: &str) -> Result<()> {
        self.check()?;
        self.done = self.done.saturating_add(n);
        if self.last.is_none_or(|t| t.elapsed().as_millis() >= 100) {
            self.last = Some(Instant::now());
            let speed = (self.done as f64 / self.start.elapsed().as_secs_f64().max(0.01)) as u64;
            emit(
                json!({"done":self.done,"total":self.total,"file":f,"speed":speed,"left":self.total.saturating_sub(self.done).checked_div(speed).unwrap_or(0)}),
            )?
        }
        Ok(())
    }
    fn execute(&mut self, a: &[String]) -> Result<V> {
        let op = a.first().map_or("", String::as_str);
        if op == "clean" {
            return extract::clean(self.opt["days"].as_u64().unwrap_or(0));
        }
        if op == "estimate" {
            return create::estimate(self);
        }
        let p = absolute(a.get(1).context(nakar_language::t("Missing archive"))?)?;
        if op == "back" {
            return create::back(
                &p,
                &absolute(
                    a.get(2)
                        .context(nakar_language::t("Missing previous file"))?,
                )?,
            );
        }
        if op == "create" {
            return create::create(self, &p, None);
        }
        let arc = Bundle::open(&p, self)?;
        match op {
            "open" => arc.list(self),
            "extract" => extract::extract(
                self,
                &arc,
                &absolute(a.get(2).context(nakar_language::t("Missing destination"))?)?,
            ),
            "show" => extract::show(
                self,
                &arc,
                a.get(2).context(nakar_language::t("Missing entry"))?,
            ),
            "test" => {
                arc.test(self)?;
                Ok(json!({"ok":true,"failed":[]}))
            }
            "change" => create::create(self, &p, Some(&arc)),
            _ => {
                bail!(
                    "Usage: nakar packages open|extract|show|clean|create|estimate|change|back|test"
                )
            }
        }
    }
}
pub fn main(a: &[String]) -> i32 {
    // The CLI process has not spawned any threads yet.
    unsafe {
        libc::setlocale(libc::LC_CTYPE, c"C.UTF-8".as_ptr());
        libc::nice(10);
    }
    let mut failures = vec![];
    let r = Job::start().and_then(|mut t| {
        let r = t.execute(a);
        failures = t.failures;
        r
    });
    match r {
        Ok(v) => {
            let _ = emit(v);
            0
        }
        Err(e) => {
            let (code, msg) = if let Some(f) = e.downcast_ref::<Failure>() {
                (f.0, f.1.clone())
            } else if let Some(err) = e.downcast_ref::<io::Error>() {
                match err.raw_os_error() {
                    Some(28 | 122 | 27) => {
                        ("space", nakar_language::t("Not enough disk space").into())
                    }
                    Some(17) => (
                        "exists",
                        nakar_language::t("Destination already exists").into(),
                    ),
                    Some(2) => (
                        "format",
                        nakar_language::t("Required file or tool not found").into(),
                    ),
                    _ => ("perm", denied().to_string()),
                }
            } else {
                ("format", e.to_string())
            };
            let mut v = json!({"error":msg,"code":code});
            if !failures.is_empty() {
                v["failed"] = json!(failures)
            }
            let _ = emit(v);
            match code {
                "password" => 2,
                "damaged" => 3,
                "space" => 4,
                "perm" => 5,
                "exists" => 7,
                "cancelled" => 8,
                _ => 6,
            }
        }
    }
}

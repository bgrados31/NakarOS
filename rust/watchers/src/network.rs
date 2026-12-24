//! Watcher `network` (replaces `net-report.py`).
//!
//! Measures per-app network traffic for `NetReport.qml` every 1.5 s:
//! - Physical links from `/proc/net/dev` (filtered by `/sys/class/net/<dev>/device`).
//! - Per-app TCP connections from `ss -tinpH`.
//! - Remaining traffic (`other`: UDP, QUIC, DNS, calls).
//!
//! Exits when its parent dies (`PR_SET_PDEATHSIG`) or when stdout closes.

use std::collections::HashMap;
use std::env;
use std::fs;
use std::io::{self, BufRead, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::Value;

const INTERVAL: Duration = Duration::from_millis(1500);
const SKIP_DIRS: &[&str] = &["versions", "bin", "lib", "libexec", "current", "app", "opt"];

#[derive(Debug, Clone, Serialize)]
pub(crate) struct Link {
    pub dev: String,
    pub kind: String,
    pub rx: u64,
    pub tx: u64,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct AppRed {
    pub name: String,
    pub sent: u64,
    pub recv: u64,
    pub conns: u64,
    pub up: u64,
    pub down: u64,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct OtherNetwork {
    pub up: u64,
    pub down: u64,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct ShowsNetwork {
    pub up: u64,
    pub down: u64,
    pub links: Vec<Link>,
    pub apps: Vec<AppRed>,
    pub other: OtherNetwork,
}

#[derive(Default)]
pub(crate) struct NetworkMeter {
    prev_links: HashMap<String, Link>,
    prev_socks: HashMap<(String, String), (String, u64, u64)>,
    rates: HashMap<String, (f64, f64)>,
    other: (f64, f64),
}

impl NetworkMeter {
    pub fn new(
        links: HashMap<String, Link>,
        socks: HashMap<(String, String), (String, u64, u64)>,
    ) -> Self {
        Self {
            prev_links: links,
            prev_socks: socks,
            rates: HashMap::new(),
            other: (0.0, 0.0),
        }
    }

    pub fn step(
        &mut self,
        links: HashMap<String, Link>,
        socks: HashMap<(String, String), (String, u64, u64)>,
        dt: f64,
    ) -> ShowsNetwork {
        let dt = dt.max(0.1);

        let mut up_bytes: u64 = 0;
        let mut down_bytes: u64 = 0;
        for (dev, l) in &links {
            if let Some(prev) = self.prev_links.get(dev) {
                up_bytes = up_bytes.saturating_add(l.tx.saturating_sub(prev.tx));
                down_bytes = down_bytes.saturating_add(l.rx.saturating_sub(prev.rx));
            }
        }
        let up = up_bytes as f64 / dt;
        let down = down_bytes as f64 / dt;

        struct Acum {
            sent: u64,
            recv: u64,
            conns: u64,
            du: u64,
            dd: u64,
        }
        let mut by_app: HashMap<String, Acum> = HashMap::new();
        for (key, (prog, sent, recv)) in &socks {
            let a = by_app.entry(prog.clone()).or_insert(Acum {
                sent: 0,
                recv: 0,
                conns: 0,
                du: 0,
                dd: 0,
            });
            a.sent = a.sent.saturating_add(*sent);
            a.recv = a.recv.saturating_add(*recv);
            a.conns += 1;
            let (ds, dr) = match self.prev_socks.get(key) {
                Some((_, old_s, old_r)) => (
                    if *sent >= *old_s {
                        *sent - *old_s
                    } else {
                        *sent
                    },
                    if *recv >= *old_r {
                        *recv - *old_r
                    } else {
                        *recv
                    },
                ),
                None => (*sent, *recv),
            };
            a.du = a.du.saturating_add(ds);
            a.dd = a.dd.saturating_add(dr);
        }

        let mut tcp_up = 0.0;
        let mut tcp_down = 0.0;
        let mut apps: Vec<AppRed> = Vec::with_capacity(by_app.len());
        for (prog, a) in &by_app {
            let prev_r = self.rates.get(prog).copied().unwrap_or((0.0, 0.0));
            let nu = a.du as f64 / dt;
            let nd = a.dd as f64 / dt;
            let ru = if nu > prev_r.0 {
                nu
            } else {
                0.5 * prev_r.0 + 0.5 * nu
            };
            let rd = if nd > prev_r.1 {
                nd
            } else {
                0.5 * prev_r.1 + 0.5 * nd
            };
            self.rates.insert(prog.clone(), (ru, rd));
            tcp_up += nu;
            tcp_down += nd;
            apps.push(AppRed {
                name: prog.clone(),
                sent: a.sent,
                recv: a.recv,
                conns: a.conns,
                up: round_par(ru),
                down: round_par(rd),
            });
        }
        self.rates.retain(|prog, _| by_app.contains_key(prog));

        apps.sort_by(|a, b| {
            let pa = a.up as f64 + a.down as f64 + (a.sent + a.recv) as f64 / 1e6;
            let pb = b.up as f64 + b.down as f64 + (b.sent + b.recv) as f64 / 1e6;
            pb.total_cmp(&pa).then_with(|| a.name.cmp(&b.name))
        });

        let ou = (up - tcp_up).max(0.0);
        let od = (down - tcp_down).max(0.0);
        self.other = (
            if ou > self.other.0 {
                ou
            } else {
                0.5 * self.other.0 + 0.5 * ou
            },
            if od > self.other.1 {
                od
            } else {
                0.5 * self.other.1 + 0.5 * od
            },
        );

        let mut links_vec: Vec<Link> = links.values().cloned().collect();
        links_vec.sort_by(|a, b| a.dev.cmp(&b.dev));

        self.prev_links = links;
        self.prev_socks = socks;

        ShowsNetwork {
            up: round_par(up),
            down: round_par(down),
            links: links_vec,
            apps,
            other: OtherNetwork {
                up: round_par(self.other.0),
                down: round_par(self.other.1),
            },
        }
    }
}

pub fn main(_args: &[String]) -> i32 {
    if !crate::die_with_parent() {
        return 0;
    }

    // Deterministic mode for comparison tests against net-report.py:
    // reads JSON snapshots from stdin with {dt, net_dev, hard_links, wireless, ss}.
    if env::var("NAKAR_NETWORK_INPUT").as_deref() == Ok("stdin") {
        return run_from_stdin();
    }

    let root = Path::new("/");
    let mut cache_names: HashMap<String, String> = HashMap::new();
    let prev_links = hard_links(root);
    let prev_socks = read_sockets(&mut cache_names);
    let mut calc = NetworkMeter::new(prev_links, prev_socks);
    let mut prev_t = Instant::now();
    let mut out = io::stdout().lock();

    loop {
        thread::sleep(INTERVAL);
        let links = hard_links(root);
        let socks = read_sockets(&mut cache_names);
        let now = Instant::now();
        let dt = now.duration_since(prev_t).as_secs_f64();
        prev_t = now;

        let sample = calc.step(links, socks, dt);
        if serde_json::to_writer(&mut out, &sample).is_err()
            || out.write_all(b"\n").is_err()
            || out.flush().is_err()
        {
            return 0;
        }
    }
}

fn run_from_stdin() -> i32 {
    let stdin = io::stdin();
    let mut out = io::stdout().lock();
    let mut cache = HashMap::new();
    let mut calc: Option<NetworkMeter> = None;

    for line in stdin.lock().lines().map_while(Result::ok) {
        let Ok(v) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        let net_dev = v.get("net_dev").and_then(Value::as_str).unwrap_or("");
        let ss = v.get("ss").and_then(Value::as_str).unwrap_or("");
        let dt = v.get("dt").and_then(Value::as_f64).unwrap_or(1.5);
        let physical: Vec<&str> = v
            .get("physical")
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        let wifi: Vec<&str> = v
            .get("wifi")
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();

        let links = parse_net_dev(net_dev, |dev| {
            if !physical.contains(&dev) {
                return None;
            }
            Some(if wifi.contains(&dev) { "wifi" } else { "cable" })
        });
        let socks = parse_ss(ss, &mut cache);

        if let Some(c) = &mut calc {
            let sample = c.step(links, socks, dt);
            if serde_json::to_writer(&mut out, &sample).is_err()
                || out.write_all(b"\n").is_err()
                || out.flush().is_err()
            {
                return 0;
            }
        } else {
            calc = Some(NetworkMeter::new(links, socks));
        }
    }
    0
}

fn round_par(x: f64) -> u64 {
    if !x.is_finite() || x <= 0.0 {
        return 0;
    }
    x.round_ties_even() as u64
}

fn hard_links(root: &Path) -> HashMap<String, Link> {
    let Ok(text) = fs::read_to_string(root.join("proc/net/dev")) else {
        return HashMap::new();
    };
    parse_net_dev(&text, |dev| {
        let base = root.join("sys/class/net").join(dev);
        if !base.join("device").exists() {
            return None;
        }
        Some(if base.join("wireless").exists() {
            "wifi"
        } else {
            "cable"
        })
    })
}

pub(crate) fn parse_net_dev<F>(text: &str, mut classify: F) -> HashMap<String, Link>
where
    F: FnMut(&str) -> Option<&'static str>,
{
    let mut out = HashMap::new();
    for line in text.lines().skip(2) {
        let Some((name, data)) = line.split_once(':') else {
            continue;
        };
        let dev = name.trim();
        let Some(kind) = classify(dev) else {
            continue;
        };
        let cols: Vec<&str> = data.split_whitespace().collect();
        if cols.len() <= 8 {
            continue;
        }
        let Ok(rx) = cols[0].parse::<u64>() else {
            continue;
        };
        let Ok(tx) = cols[8].parse::<u64>() else {
            continue;
        };
        out.insert(
            dev.to_string(),
            Link {
                dev: dev.to_string(),
                kind: kind.to_string(),
                rx,
                tx,
            },
        );
    }
    out
}

fn read_sockets(
    cache: &mut HashMap<String, String>,
) -> HashMap<(String, String), (String, u64, u64)> {
    let Ok(output) = Command::new("ss")
        .arg("-tinpH")
        .stderr(Stdio::null())
        .output()
    else {
        return HashMap::new();
    };
    let text = String::from_utf8_lossy(&output.stdout);
    parse_ss(&text, cache)
}

pub(crate) fn parse_ss(
    text: &str,
    cache: &mut HashMap<String, String>,
) -> HashMap<(String, String), (String, u64, u64)> {
    let mut out = HashMap::new();
    let mut head: Option<((String, String), String)> = None;

    for line in text.lines() {
        if !line.starts_with(' ') && !line.starts_with('\t') {
            let fields: Vec<&str> = line.split_whitespace().collect();
            if fields.len() < 5 {
                head = None;
                continue;
            }
            let prog = match extract_user(line) {
                Some((name, pid)) => resolve_program(name, pid, cache),
                None => "SISTEMA".to_string(),
            };
            head = Some(((fields[3].to_string(), fields[4].to_string()), prog));
        } else if let Some((key, prog)) = head.take() {
            let sent = extract_counter(line, "bytes_sent:").unwrap_or(0);
            let recv = extract_counter(line, "bytes_received:").unwrap_or(0);
            out.insert(key, (prog, sent, recv));
        }
    }
    out
}

fn extract_user(line: &str) -> Option<(&str, &str)> {
    let ini = line.find("users:((\"")? + "users:((\"".len();
    let rest = &line[ini..];
    let end_nom = rest.find('"')?;
    let name = &rest[..end_nom];
    let after = &rest[end_nom + 1..];
    let pid_ini = after.find(",pid=")? + ",pid=".len();
    let pid_rest = &after[pid_ini..];
    let pid_len = pid_rest.bytes().take_while(|b| b.is_ascii_digit()).count();
    if pid_len == 0 {
        return None;
    }
    Some((name, &pid_rest[..pid_len]))
}

fn extract_counter(line: &str, prefix: &str) -> Option<u64> {
    for token in line.split_whitespace() {
        if let Some(rest) = token.strip_prefix(prefix) {
            let digits = rest.bytes().take_while(|b| b.is_ascii_digit()).count();
            if digits > 0 {
                return rest[..digits].parse::<u64>().ok();
            }
        }
    }
    None
}

fn is_version(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit() || b == b'.')
}

fn resolve_program(name: &str, pid: &str, cache: &mut HashMap<String, String>) -> String {
    if !is_version(name) {
        return name.to_string();
    }
    if let Some(saved) = cache.get(pid) {
        return saved.clone();
    }
    let mut real = name.to_string();
    if let Ok(exe) = fs::read_link(format!("/proc/{pid}/exe")) {
        let exe_s = exe.to_string_lossy();
        let parts: Vec<&str> = exe_s.split('/').collect();
        if parts.len() > 1 {
            for part in parts[..parts.len() - 1].iter().rev() {
                if !part.is_empty()
                    && !is_version(part)
                    && !SKIP_DIRS.contains(&part.to_ascii_lowercase().as_str())
                {
                    real = (*part).to_string();
                    break;
                }
            }
        }
    }
    cache.insert(pid.to_string(), real.clone());
    real
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_rates_and_smoothing() {
        let dev0 = "Inter-|   Receive\n face |bytes packets\n  wlan0: 1000 0 0 0 0 0 0 0 2000 0 0 0 0 0 0 0\n  lo: 999 0 0 0 0 0 0 0 999 0 0 0 0 0 0 0\n";
        let dev1 = "Inter-|   Receive\n face |bytes packets\n  wlan0: 4000 0 0 0 0 0 0 0 5000 0 0 0 0 0 0 0\n  lo: 999 0 0 0 0 0 0 0 999 0 0 0 0 0 0 0\n";
        let ss0 = "ESTAB 0 0 10.0.0.2:44321 1.1.1.1:443 users:((\"firefox\",pid=123,fd=4))\n\t cubic bytes_sent:1000 bytes_received:500\n";
        let ss1 = "ESTAB 0 0 10.0.0.2:44321 1.1.1.1:443 users:((\"firefox\",pid=123,fd=4))\n\t cubic bytes_sent:2500 bytes_received:2000\n";

        let mut cache = HashMap::new();
        let l0 = parse_net_dev(dev0, |d| (d == "wlan0").then_some("wifi"));
        let l1 = parse_net_dev(dev1, |d| (d == "wlan0").then_some("wifi"));
        let s0 = parse_ss(ss0, &mut cache);
        let s1 = parse_ss(ss1, &mut cache);

        let mut calc = NetworkMeter::new(l0, s0);
        let m = calc.step(l1, s1, 1.5);
        assert_eq!(m.up, 2000);
        assert_eq!(m.down, 2000);
        assert_eq!(m.apps.len(), 1);
        assert_eq!(m.apps[0].name, "firefox");
        assert_eq!(m.apps[0].up, 1000);
        assert_eq!(m.apps[0].down, 1000);
        assert_eq!(m.other.up, 1000);
        assert_eq!(m.other.down, 1000);
    }
}

//! What each process takes from the network and from the graphics card. Nobody else counts it for us, and no permission is needed for one's own:
//! the kernel tells the bytes of each TCP connection (sock_diag), and each open graphics card says for how long it was used (`fdinfo`).
//! What goes by UDP (calls, some video) has no count of its own: it is only in the total of the computer.
use std::{
    collections::{HashMap, HashSet},
    fs,
    path::Path,
    time::Instant,
};

#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub struct Used {
    pub net_bps: u64,
    pub gpu: f64,
}

#[derive(Debug, Default)]
pub struct MonitorUsage {
    turn: u32,
    at: Option<Instant>,
    /// Whose each connection is, and which files of each process are a graphics card.
    owner: HashMap<u32, i32>,
    cards: HashMap<i32, Vec<String>>,
    bytes: HashMap<u32, u64>,
    engines: HashMap<(String, String), Engine>,
}

/// An engine of the card: what it has worked, and out of how much if it counts in cycles and not in time.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Engine {
    done: u64,
    of: Option<u64>,
}

/// It is looked again at what each process has open only from time to time, or when there is a connection of nobody.
const EVERY: u32 = 5;

impl MonitorUsage {
    /// By process, and whether the card tells who uses it.
    pub fn sample(&mut self, root: &Path, pids: &[i32]) -> (HashMap<i32, Used>, bool) {
        if root != Path::new("/") {
            return made_up(root);
        }
        let dt = self.at.map_or(0.0, |t| t.elapsed().as_secs_f64().max(0.1));
        self.at = Some(Instant::now());
        let sockets = connections();
        let stranger = sockets.iter().any(|(i, _)| !self.owner.contains_key(i));
        if self.turn.is_multiple_of(EVERY) || stranger {
            self.look(root, pids);
            // Of another person: not to look for it each time
            for (i, _) in &sockets {
                self.owner.entry(*i).or_insert(0);
            }
        }
        self.turn = self.turn.wrapping_add(1);

        let mut out: HashMap<i32, Used> = HashMap::new();
        for (i, total) in &sockets {
            let (Some(&pid), Some(was)) = (self.owner.get(i), self.bytes.get(i)) else {
                continue;
            };
            if pid > 0 && dt > 0.0 {
                out.entry(pid).or_default().net_bps +=
                    (total.saturating_sub(*was) as f64 / dt) as u64;
            }
        }
        self.bytes = sockets.into_iter().collect();

        let mut now = HashMap::new();
        let mut spent: HashMap<(i32, String), f64> = HashMap::new();
        let mut seen = HashSet::new();
        for (&pid, files) in &self.cards {
            for f in files {
                let Ok(txt) = fs::read_to_string(root.join(format!("proc/{pid}/fdinfo/{f}")))
                else {
                    continue;
                };
                let (client, engines) = read_card(&txt);
                // Several files may be the same way in: it is counted once
                if client.is_empty() || !seen.insert(client.clone()) {
                    continue;
                }
                for (name, e) in engines {
                    let key = (client.clone(), name.clone());
                    if let Some(was) = self.engines.get(&key) {
                        *spent.entry((pid, name)).or_default() += part(*was, e, dt);
                    }
                    now.insert(key, e);
                }
            }
        }
        self.engines = now;
        // The one it uses most says how much it uses the card
        for ((pid, _), v) in spent {
            let u = out.entry(pid).or_default();
            u.gpu = u.gpu.max((v.min(100.0) * 10.0).round() / 10.0);
        }
        (out, !self.engines.is_empty())
    }

    fn look(&mut self, root: &Path, pids: &[i32]) {
        self.owner.clear();
        self.cards.clear();
        for &pid in pids {
            let Ok(all) = fs::read_dir(root.join(format!("proc/{pid}/fd"))) else {
                continue;
            };
            for f in all.flatten() {
                let Ok(to) = fs::read_link(f.path()) else {
                    continue;
                };
                let to = to.to_string_lossy();
                if let Some(i) = to
                    .strip_prefix("socket:[")
                    .and_then(|i| i.strip_suffix(']')?.parse().ok())
                {
                    self.owner.insert(i, pid);
                } else if to.starts_with("/dev/dri/") {
                    self.cards
                        .entry(pid)
                        .or_default()
                        .push(f.file_name().to_string_lossy().into_owned());
                }
            }
        }
    }
}

/// How much of an engine was used between two looks, in percent.
fn part(was: Engine, now: Engine, dt: f64) -> f64 {
    let done = now.done.saturating_sub(was.done) as f64;
    match (was.of, now.of) {
        (Some(a), Some(b)) if b > a => done / (b - a) as f64 * 100.0,
        (None, None) if dt > 0.0 => done / (dt * 1e9) * 100.0,
        _ => 0.0,
    }
}

/// Who it is and what each engine has worked, from what the kernel says of an open card.
fn read_card(txt: &str) -> (String, Vec<(String, Engine)>) {
    let mut client = String::new();
    let mut card = String::new();
    let mut out: HashMap<String, Engine> = HashMap::new();
    for l in txt.lines() {
        let Some((k, v)) = l.split_once(':') else {
            continue;
        };
        let v = v.trim();
        let n = || {
            v.split_whitespace()
                .next()
                .and_then(|n| n.parse::<u64>().ok())
        };
        if k == "drm-client-id" {
            client = v.to_owned();
        } else if k == "drm-pdev" {
            card = v.to_owned();
        } else if let Some(name) = k.strip_prefix("drm-total-cycles-") {
            out.entry(name.to_owned()).or_default().of = n();
        } else if let Some(name) = k.strip_prefix("drm-cycles-") {
            out.entry(name.to_owned()).or_default().done = n().unwrap_or(0);
        } else if let Some(name) = k.strip_prefix("drm-engine-")
            && !name.starts_with("capacity-")
        {
            out.entry(name.to_owned()).or_default().done = n().unwrap_or(0);
        }
    }
    if !client.is_empty() {
        client = format!("{card} {client}");
    }
    (client, out.into_iter().collect())
}

/// Each open TCP connection with another computer, and the bytes it has sent and received.
fn connections() -> Vec<(u32, u64)> {
    let mut out = Vec::new();
    // SAFETY: a socket of ours, closed at the end; the kernel writes at most what the buffer holds, and only that is read.
    unsafe {
        let s = libc::socket(
            libc::AF_NETLINK,
            libc::SOCK_RAW | libc::SOCK_CLOEXEC,
            libc::NETLINK_SOCK_DIAG,
        );
        if s < 0 {
            return out;
        }
        let limit = libc::timeval {
            tv_sec: 0,
            tv_usec: 300_000,
        };
        libc::setsockopt(
            s,
            libc::SOL_SOCKET,
            libc::SO_RCVTIMEO,
            (&raw const limit).cast(),
            size_of::<libc::timeval>() as u32,
        );
        for family in [libc::AF_INET, libc::AF_INET6] {
            let mut ask = [0u8; 72];
            ask[0..4].copy_from_slice(&72u32.to_ne_bytes());
            ask[4..6].copy_from_slice(&20u16.to_ne_bytes()); // SOCK_DIAG_BY_FAMILY
            ask[6..8].copy_from_slice(&0x301u16.to_ne_bytes()); // NLM_F_REQUEST | NLM_F_DUMP
            ask[16] = family as u8;
            ask[17] = libc::IPPROTO_TCP as u8;
            ask[18] = 1 << 1; // INET_DIAG_INFO
            ask[20..24].copy_from_slice(&0x0ff2u32.to_ne_bytes()); // all but listening and just asked for
            if libc::send(s, ask.as_ptr().cast(), ask.len(), 0) < 0 {
                continue;
            }
            let mut buf = vec![0u8; 64 * 1024];
            loop {
                let n = libc::recv(s, buf.as_mut_ptr().cast(), buf.len(), 0);
                if n <= 0 || read_answer(&buf[..n as usize], &mut out) {
                    break;
                }
            }
        }
        libc::close(s);
    }
    out
}

fn u32_at(b: &[u8], at: usize) -> u32 {
    b.get(at..at + 4)
        .map_or(0, |v| u32::from_ne_bytes(v.try_into().unwrap()))
}
fn u16_at(b: &[u8], at: usize) -> usize {
    b.get(at..at + 2)
        .map_or(0, |v| u16::from_ne_bytes(v.try_into().unwrap()) as usize)
}
fn u64_at(b: &[u8], at: usize) -> u64 {
    b.get(at..at + 8)
        .map_or(0, |v| u64::from_ne_bytes(v.try_into().unwrap()))
}

/// The messages of one answer. True when it was the last one.
fn read_answer(mut b: &[u8], out: &mut Vec<(u32, u64)>) -> bool {
    while b.len() >= 16 {
        let (long, kind) = (u32_at(b, 0) as usize, u16_at(b, 4));
        if kind == 2 || kind == 3 || long < 16 || long > b.len() {
            return true; // an error, the end, or something that is not understood
        }
        let m = &b[16..long];
        if m.len() >= 72 {
            // inet_diag_msg: family, then the ports (4), where from (16) and where to (16)
            let to = &m[24..40];
            let home = if i32::from(m[0]) == libc::AF_INET {
                to[0] == 127
            } else {
                to[..15].iter().all(|x| *x == 0) && to[15] == 1
                    || to[..12] == [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0xff, 0xff] && to[12] == 127
            };
            let inode = u32_at(m, 68);
            let mut a = &m[72..];
            while !home && inode != 0 && a.len() >= 4 {
                let (n, what) = (u16_at(a, 0), u16_at(a, 2));
                if n < 4 || n > a.len() {
                    break;
                }
                // tcp_info: bytes_acked and bytes_received
                if what == 2 && n >= 4 + 136 {
                    out.push((inode, u64_at(a, 4 + 120).saturating_add(u64_at(a, 4 + 128))));
                }
                a = &a[(n.next_multiple_of(4)).min(a.len())..];
            }
        }
        b = &b[long.next_multiple_of(4).min(b.len())..];
    }
    false
}

/// For the tests: `usage.json`, {"2001": {"net": 1200000, "gpu": 12.5}}.
fn made_up(root: &Path) -> (HashMap<i32, Used>, bool) {
    let all: serde_json::Map<String, serde_json::Value> =
        fs::read_to_string(root.join("usage.json"))
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default();
    let known = !all.is_empty();
    let one = |v: &serde_json::Value| Used {
        net_bps: v["net"].as_u64().unwrap_or(0),
        gpu: v["gpu"].as_f64().unwrap_or(0.0),
    };
    (
        all.iter()
            .filter_map(|(p, v)| Some((p.parse().ok()?, one(v))))
            .collect(),
        known,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};

    #[test]
    fn a_card_in_time_and_in_cycles() {
        let (who, all) = read_card(
            "pos:\t0\ndrm-driver:\tamdgpu\ndrm-pdev:\t0000:05:00.0\ndrm-client-id:\t42\ndrm-engine-gfx:\t1500000000 ns\ndrm-engine-capacity-gfx:\t1\n",
        );
        assert_eq!(who, "0000:05:00.0 42");
        assert_eq!(
            all,
            vec![(
                "gfx".into(),
                Engine {
                    done: 1_500_000_000,
                    of: None
                }
            )]
        );
        let was = Engine {
            done: 500_000_000,
            of: None,
        };
        assert!((part(was, all[0].1, 2.0) - 50.0).abs() < 0.01);
        let (_, xe) =
            read_card("drm-client-id:\t7\ndrm-cycles-rcs:\t300\ndrm-total-cycles-rcs:\t1200\n");
        let was = Engine {
            done: 100,
            of: Some(400),
        };
        assert!((part(was, xe[0].1, 2.0) - 25.0).abs() < 0.01);
        assert!(read_card("pos:\t0\nflags:\t02\n").0.is_empty());
    }

    #[test]
    fn broken_answers_do_not_hang() {
        let mut out = vec![];
        assert!(read_answer(&[0; 40], &mut out));
        let mut b = vec![0u8; 100];
        b[0..4].copy_from_slice(&100u32.to_ne_bytes());
        b[4..6].copy_from_slice(&20u16.to_ne_bytes());
        b[16] = libc::AF_INET as u8;
        b[16 + 68] = 9;
        assert!(!read_answer(&b, &mut out));
        assert!(out.is_empty());
    }

    #[test]
    fn what_stays_at_home_is_not_network() {
        let door = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let mut a = std::net::TcpStream::connect(door.local_addr().unwrap()).unwrap();
        let (mut b, _) = door.accept().unwrap();
        a.write_all(&[1; 5000]).unwrap();
        b.read_exact(&mut [0; 5000]).unwrap();
        use std::os::fd::AsRawFd;
        let to = fs::read_link(format!("/proc/self/fd/{}", a.as_raw_fd())).unwrap();
        assert!(
            !connections()
                .iter()
                .any(|(i, _)| to.to_string_lossy() == format!("socket:[{i}]"))
        );
    }
}

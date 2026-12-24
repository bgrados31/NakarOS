//! Watcher `usb` (replaces `usb-watch.py`).
//!
//! Emits one JSON line per USB drive or SD card event for `Alerts.qml`:
//! `add`, `safe`, `pulled`, `gone`.
//! Listens to udev events directly via a Netlink socket (`NETLINK_KOBJECT_UEVENT`,
//! udev group = 2) and watches `/proc/self/mountinfo` with `poll()` (no `udevadm` in
//! the background), always processing udev before `mountinfo`.

use std::collections::{HashMap, HashSet};
use std::env;
use std::fs::File;
use std::io::{self, BufRead, Read, Seek, SeekFrom, Write};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::path::Path;
use std::process::{Command, Stdio};

use serde::Serialize;
use serde_json::Value;

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub(crate) enum EventUsb {
    Add {
        ev: &'static str,
        dev: String,
        label: String,
    },
    Output {
        ev: &'static str,
        disk: String,
        label: String,
    },
}

#[derive(Default)]
pub(crate) struct StateUsb {
    /// Ordered list `(dev, label)` to preserve the same insertion order as Python.
    pub labels: Vec<(String, String)>,
    pub ever: HashSet<String>,
    pub leaving: HashMap<String, bool>,
}

impl StateUsb {
    pub fn new(initials: Vec<(String, String)>, mounted: &HashSet<String>) -> Self {
        let mut ever = HashSet::new();
        for (d, _) in &initials {
            if mounted.contains(d) {
                ever.insert(d.clone());
            }
        }
        Self {
            labels: initials,
            ever,
            leaving: HashMap::new(),
        }
    }

    pub fn register_mounted(&mut self, mounted: &HashSet<String>) {
        for (d, _) in &self.labels {
            if mounted.contains(d) {
                self.ever.insert(d.clone());
            }
        }
    }

    fn set_label(&mut self, dev: String, label: String) {
        if let Some((_, current)) = self.labels.iter_mut().find(|(d, _)| d == &dev) {
            *current = label;
        } else {
            self.labels.push((dev, label));
        }
    }

    pub fn handle(
        &mut self,
        props: &HashMap<String, String>,
        mounted: &HashSet<String>,
    ) -> Option<EventUsb> {
        let dev = props.get("DEVNAME").map(String::as_str).unwrap_or("");
        let action = props.get("ACTION").map(String::as_str).unwrap_or("");
        if dev.is_empty() || !is_removable(props) {
            return None;
        }

        if action == "add" && props.get("ID_FS_USAGE").map(String::as_str) == Some("filesystem") {
            let label = props
                .get("ID_FS_LABEL_ENC")
                .map(|s| unescape_udev(s))
                .filter(|s| !s.is_empty())
                .or_else(|| props.get("ID_FS_LABEL").filter(|s| !s.is_empty()).cloned())
                .unwrap_or_else(|| basename(dev));
            self.set_label(dev.to_string(), label.clone());
            return Some(EventUsb::Add {
                ev: "add",
                dev: dev.to_string(),
                label,
            });
        }

        if action == "remove" {
            let is_disk = props.get("DEVTYPE").map(String::as_str) == Some("disk");
            let disk = if is_disk {
                dev.to_string()
            } else {
                disk_of(dev)
            };
            let parts: Vec<String> = self
                .labels
                .iter()
                .filter(|(d, _)| disk_of(d) == disk || d == &disk)
                .map(|(d, _)| d.clone())
                .collect();

            if !self.leaving.contains_key(&disk) {
                let some_mounted = parts.iter().any(|d| mounted.contains(d));
                self.leaving.insert(disk.clone(), some_mounted);
            }

            if !is_disk || parts.is_empty() {
                if is_disk {
                    self.leaving.remove(&disk);
                }
                return None;
            }

            let label = self
                .labels
                .iter()
                .find(|(d, _)| d == &parts[0])
                .map(|(_, l)| l.clone())
                .unwrap_or_else(|| basename(&disk));

            let started = self.leaving.remove(&disk).unwrap_or(false);
            let was_mounted = parts.iter().any(|d| self.ever.contains(d));
            let ev = if started {
                "pulled"
            } else if was_mounted {
                "safe"
            } else {
                "gone"
            };

            let set: HashSet<&str> = parts.iter().map(String::as_str).collect();
            self.labels.retain(|(d, _)| !set.contains(d.as_str()));
            for d in &parts {
                self.ever.remove(d);
            }

            return Some(EventUsb::Output { ev, disk, label });
        }

        None
    }
}

pub fn main(_args: &[String]) -> i32 {
    if !crate::die_with_parent() {
        return 0;
    }

    // Deterministic mode for comparison tests: reads JSON lines from stdin:
    // {"kind":"mount","devs":[...]} or {"kind":"ev","props":{...}}
    if env::var("NAKAR_USB_INPUT").as_deref() == Ok("stdin") {
        return run_from_stdin();
    }

    let initials = now_known();
    let mut mi = match File::open("/proc/self/mountinfo") {
        Ok(f) => f,
        Err(_) => return 1,
    };
    let mut now = read_mounted_from(&mut mi);
    let mut state = StateUsb::new(initials, &now);

    let Ok(nl_fd) = open_netlink_udev() else {
        return 1;
    };

    let mut out = io::stdout().lock();
    let mut buf = [0u8; 16384];
    loop {
        let mut pfds = [
            libc::pollfd {
                fd: nl_fd.as_raw_fd(),
                events: libc::POLLIN | libc::POLLHUP,
                revents: 0,
            },
            libc::pollfd {
                fd: mi.as_raw_fd(),
                events: libc::POLLPRI | libc::POLLERR,
                revents: 0,
            },
        ];

        // SAFETY: pfds points to a valid 2-element array.
        let rc = unsafe { libc::poll(pfds.as_mut_ptr(), pfds.len() as libc::nfds_t, -1) };
        if rc < 0 {
            let err = io::Error::last_os_error();
            if err.kind() == io::ErrorKind::Interrupted {
                continue;
            }
            return 0;
        }

        // udev first: its events must see the mount state prior to the change.
        if (pfds[0].revents & (libc::POLLIN | libc::POLLHUP | libc::POLLERR)) != 0 {
            // SAFETY: reading a datagram from the valid Netlink socket.
            let n = unsafe {
                libc::recv(
                    nl_fd.as_raw_fd(),
                    buf.as_mut_ptr().cast::<libc::c_void>(),
                    buf.len(),
                    libc::MSG_DONTWAIT,
                )
            };
            if n == 0 {
                return 0;
            }
            if n > 0
                && let Some(props) = parse_udev_packet(&buf[..n as usize])
                && props.get("SUBSYSTEM").map(String::as_str) == Some("block")
                && let Some(ev) = state.handle(&props, &now)
                && emit(&mut out, &ev).is_err()
            {
                return 0;
            }
        }

        if (pfds[1].revents & (libc::POLLPRI | libc::POLLERR)) != 0 {
            now = read_mounted_from(&mut mi);
            state.register_mounted(&now);
        }
    }
}

fn run_from_stdin() -> i32 {
    let stdin = io::stdin();
    let mut out = io::stdout().lock();
    let mut now: HashSet<String> = HashSet::new();
    let mut state = StateUsb::default();

    for line in stdin.lock().lines().map_while(Result::ok) {
        let Ok(v) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        match v.get("kind").and_then(Value::as_str) {
            Some("init") => {
                if let Some(obj) = v.get("labels").and_then(Value::as_object) {
                    for (k, val) in obj {
                        if let Some(s) = val.as_str() {
                            state.set_label(k.clone(), s.to_string());
                        }
                    }
                }
                if let Some(arr) = v.get("ever").and_then(Value::as_array) {
                    for item in arr {
                        if let Some(s) = item.as_str() {
                            state.ever.insert(s.to_string());
                        }
                    }
                }
            }
            Some("mount") => {
                now.clear();
                if let Some(arr) = v.get("devs").and_then(Value::as_array) {
                    for item in arr {
                        if let Some(s) = item.as_str() {
                            now.insert(s.to_string());
                        }
                    }
                }
                state.register_mounted(&now);
            }
            Some("ev") => {
                let mut props = HashMap::new();
                if let Some(obj) = v.get("props").and_then(Value::as_object) {
                    for (k, val) in obj {
                        if let Some(s) = val.as_str() {
                            props.insert(k.clone(), s.to_string());
                        }
                    }
                }
                if let Some(ev) = state.handle(&props, &now)
                    && emit(&mut out, &ev).is_err()
                {
                    return 0;
                }
            }
            _ => {}
        }
    }
    0
}

fn emit(out: &mut impl Write, ev: &EventUsb) -> io::Result<()> {
    serde_json::to_writer(&mut *out, ev)?;
    out.write_all(b"\n")?;
    out.flush()
}

fn open_netlink_udev() -> io::Result<OwnedFd> {
    // SAFETY: creating and binding a standard Linux Netlink socket (group 2 = udev).
    unsafe {
        let fd = libc::socket(
            libc::AF_NETLINK,
            libc::SOCK_DGRAM | libc::SOCK_CLOEXEC,
            libc::NETLINK_KOBJECT_UEVENT,
        );
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        let owned = OwnedFd::from_raw_fd(fd);
        let mut addr: libc::sockaddr_nl = std::mem::zeroed();
        addr.nl_family = libc::AF_NETLINK as libc::sa_family_t;
        addr.nl_pid = 0;
        addr.nl_groups = 2; // UDEV_MONITOR_UDEV
        let rc = libc::bind(
            owned.as_raw_fd(),
            (&addr as *const libc::sockaddr_nl).cast::<libc::sockaddr>(),
            std::mem::size_of::<libc::sockaddr_nl>() as libc::socklen_t,
        );
        if rc < 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(owned)
    }
}

/// Parses a Netlink udev monitor datagram (`libudev\0` + 40-byte header).
fn parse_udev_packet(data: &[u8]) -> Option<HashMap<String, String>> {
    if data.len() < 40 || !data.starts_with(b"libudev\0") {
        return None;
    }
    let magic = u32::from_be_bytes([data[8], data[9], data[10], data[11]]);
    if magic != 0xfeed_cafe {
        return None;
    }
    let props_off = u32::from_ne_bytes([data[16], data[17], data[18], data[19]]) as usize;
    let props_len = u32::from_ne_bytes([data[20], data[21], data[22], data[23]]) as usize;
    let end = props_off.checked_add(props_len)?.min(data.len());
    if props_off >= end {
        return None;
    }

    let mut props = HashMap::new();
    for item in data[props_off..end].split(|&b| b == 0) {
        if item.is_empty() {
            continue;
        }
        let line = String::from_utf8_lossy(item);
        if let Some((k, v)) = line.split_once('=') {
            props.insert(k.to_string(), v.to_string());
        }
    }
    Some(props)
}

fn read_mounted_from(mi: &mut File) -> HashSet<String> {
    let mut text = String::new();
    if mi.seek(SeekFrom::Start(0)).is_err() || mi.read_to_string(&mut text).is_err() {
        return HashSet::new();
    }
    parse_mountinfo(&text)
}

fn parse_mountinfo(text: &str) -> HashSet<String> {
    let mut out = HashSet::new();
    for line in text.lines() {
        if let Some((_, right)) = line.split_once(" - ")
            && let Some(src) = right.split_whitespace().nth(1)
            && src.starts_with("/dev/")
        {
            out.insert(src.to_string());
        }
    }
    out
}

pub(crate) fn unescape_udev(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if i + 3 < bytes.len()
            && bytes[i] == b'\\'
            && bytes[i + 1] == b'x'
            && let (Some(hi), Some(lo)) = (hex_val(bytes[i + 2]), hex_val(bytes[i + 3]))
        {
            out.push((hi << 4) | lo);
            i += 4;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

pub(crate) fn disk_of(dev: &str) -> String {
    // /dev/mmcblk0p1 -> /dev/mmcblk0
    if let Some(rest) = dev.strip_prefix("/dev/mmcblk") {
        let digits = rest.bytes().take_while(|b| b.is_ascii_digit()).count();
        if digits > 0 {
            let after_num = &rest[digits..];
            if let Some(part) = after_num.strip_prefix('p')
                && !part.is_empty()
                && part.bytes().all(|b| b.is_ascii_digit())
            {
                return format!("/dev/mmcblk{}", &rest[..digits]);
            }
        }
    }
    // /dev/sda1 -> /dev/sda
    if let Some(rest) = dev.strip_prefix("/dev/") {
        let letters = rest.bytes().take_while(|b| b.is_ascii_lowercase()).count();
        if letters > 0 {
            let tail = &rest[letters..];
            if !tail.is_empty() && tail.bytes().all(|b| b.is_ascii_digit()) {
                return format!("/dev/{}", &rest[..letters]);
            }
        }
    }
    dev.to_string()
}

fn is_removable(props: &HashMap<String, String>) -> bool {
    props.get("ID_BUS").map(String::as_str) == Some("usb")
        || props
            .get("DEVNAME")
            .is_some_and(|d| d.starts_with("/dev/mmcblk"))
}

fn basename(path: &str) -> String {
    Path::new(path)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_string())
}

fn now_known() -> Vec<(String, String)> {
    let Ok(output) = Command::new("lsblk")
        .args(["-J", "-p", "-o", "NAME,TRAN,LABEL,FSTYPE,TYPE"])
        .stderr(Stdio::null())
        .output()
    else {
        return Vec::new();
    };
    let Ok(data) = serde_json::from_slice::<Value>(&output.stdout) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    fn traverse(nodes: Option<&Vec<Value>>, usb: bool, out: &mut Vec<(String, String)>) {
        let Some(list) = nodes else {
            return;
        };
        for n in list {
            let name = n.get("name").and_then(Value::as_str).unwrap_or("");
            let tran = n.get("tran").and_then(Value::as_str).unwrap_or("");
            let here = usb || tran == "usb" || name.starts_with("/dev/mmcblk");
            let fstype = n.get("fstype").and_then(Value::as_str).unwrap_or("");
            if here && !fstype.is_empty() && !name.is_empty() {
                let label = n
                    .get("label")
                    .and_then(Value::as_str)
                    .filter(|s| !s.is_empty())
                    .map(ToString::to_string)
                    .unwrap_or_else(|| basename(name));
                out.push((name.to_string(), label));
            }
            traverse(n.get("children").and_then(Value::as_array), here, out);
        }
    }
    traverse(
        data.get("blockdevices").and_then(Value::as_array),
        false,
        &mut out,
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn props(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    #[test]
    fn full_usb_and_sd_sequence() {
        let mut st = StateUsb::default();
        let mut mounted = HashSet::new();

        let add = props(&[
            ("ACTION", "add"),
            ("DEVNAME", "/dev/sda1"),
            ("DEVTYPE", "partition"),
            ("ID_BUS", "usb"),
            ("ID_FS_USAGE", "filesystem"),
            ("ID_FS_LABEL_ENC", "M\\xc3\\xbasica\\x20USB"),
        ]);
        assert_eq!(
            st.handle(&add, &mounted),
            Some(EventUsb::Add {
                ev: "add",
                dev: "/dev/sda1".into(),
                label: "Música USB".into(),
            })
        );

        // Mounted and unplugged even if udisks unmounts it between partition and disk.
        mounted.insert("/dev/sda1".into());
        st.register_mounted(&mounted);
        let rm_p = props(&[
            ("ACTION", "remove"),
            ("DEVNAME", "/dev/sda1"),
            ("DEVTYPE", "partition"),
            ("ID_BUS", "usb"),
        ]);
        let rm_d = props(&[
            ("ACTION", "remove"),
            ("DEVNAME", "/dev/sda"),
            ("DEVTYPE", "disk"),
            ("ID_BUS", "usb"),
        ]);
        assert_eq!(st.handle(&rm_p, &mounted), None);
        mounted.clear();
        st.register_mounted(&mounted);
        assert_eq!(
            st.handle(&rm_d, &mounted),
            Some(EventUsb::Output {
                ev: "pulled",
                disk: "/dev/sda".into(),
                label: "Música USB".into(),
            })
        );

        assert_eq!(disk_of("/dev/sda1"), "/dev/sda");
        assert_eq!(disk_of("/dev/mmcblk0p2"), "/dev/mmcblk0");
        assert_eq!(disk_of("/dev/sdb"), "/dev/sdb");
    }
}

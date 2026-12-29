//! Activity engine (`nakar activity`): grouped processes, computer status, and startup apps.
//!
//! Reads `/proc` and `/sys` directly (or the folder given by `NAKAR_ACTIVITY_ROOT` / `--root DIR`
//! for tests) and speaks line-delimited JSON (`listen`) with `Talk.qml`.
mod desktop;
mod launch;
mod machine;
mod processes;
mod services;
mod usage;

use desktop::AppIndex;
use machine::MonitorMachine;
use nakar_language::t;
use processes::MonitorProcesses;
use serde_json::{Value as V, json};
use std::{
    env,
    io::{self, BufRead, Write},
    path::{Path, PathBuf},
};

struct Engine {
    root: PathBuf,
    is_fake: bool,
    machine: MonitorMachine,
    processes: MonitorProcesses,
}

impl Engine {
    fn new(root: PathBuf) -> Self {
        let is_fake = root != Path::new("/");
        let index = if is_fake && root.join("applications").is_dir() {
            AppIndex::from(&[root.join("applications")])
        } else {
            AppIndex::load()
        };
        let mi_uid = env::var("NAKAR_ACTIVITY_UID")
            .ok()
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or_else(|| unsafe { libc::geteuid() });
        let mi_pid = std::process::id() as i32;
        Self {
            root,
            is_fake,
            machine: MonitorMachine::default(),
            processes: MonitorProcesses::new(index, mi_uid, mi_pid),
        }
    }

    fn sample(&mut self) -> V {
        let (est_machine, delta_cpu, _) = self.machine.sample(&self.root);
        let (groups, total_processes) = self.processes.sample(&self.root, delta_cpu);
        // Cards that do not say how busy they are: what the programs have used of them
        let mut est_machine = est_machine;
        if let Some(g) = &mut est_machine.graphics
            && g.usage.is_none()
            && self.processes.shared_card
        {
            let all: f64 = groups.iter().map(|g| g.gpu).sum();
            g.usage = Some((all.min(100.0) * 10.0).round() / 10.0);
            self.machine.told_graphics(all.min(100.0));
            est_machine.history.graphics = self.machine.graphics_until_now();
        }
        json!({
            "shared_card": self.processes.shared_card,
            "groups": groups,
            "total_processes": total_processes,
            "machine": est_machine,
        })
    }

    fn close(&mut self, pids: &[i32], force: bool) -> V {
        let mut sent = Vec::new();
        let mut locked = Vec::new();
        let mut errors = Vec::new();
        let sig = if force { libc::SIGKILL } else { libc::SIGTERM };

        for &pid in pids {
            if pid <= 1 {
                locked.push(json!({"pid": pid, "reason": t("Part of the system kernel")}));
                continue;
            }
            if let Some(reason) = self.processes.protection_reason_pid(&self.root, pid) {
                locked.push(json!({"pid": pid, "reason": reason}));
                continue;
            }
            // In a fake test root, do not send real signals if the PID does not exist as a test process,
            // unless the test wants to use a real PID (we check whether root == "/").
            if self.is_fake {
                // If the PID exists in our fake root, simulate the signal by deleting its folder if forced or marking it.
                let dir_fake = self.root.join("proc").join(pid.to_string());
                if dir_fake.exists() {
                    if force || !dir_fake.join("ignores_term").exists() {
                        let _ = std::fs::remove_dir_all(&dir_fake);
                        self.processes.clean_term(&[pid]);
                    } else {
                        self.processes.register_term(&[pid]);
                    }
                    sent.push(pid);
                } else {
                    errors.push(json!({"pid": pid, "error": t("Process already exited")}));
                }
                continue;
            }

            let rc = unsafe { libc::kill(pid, sig) };
            if rc == 0 {
                sent.push(pid);
                if force {
                    self.processes.clean_term(&[pid]);
                } else {
                    self.processes.register_term(&[pid]);
                }
            } else {
                let err = io::Error::last_os_error();
                if err.raw_os_error() == Some(libc::ESRCH) {
                    sent.push(pid);
                    self.processes.clean_term(&[pid]);
                } else if err.raw_os_error() == Some(libc::EPERM) {
                    locked.push(json!({"pid": pid, "reason": t("You don't have permission to quit this process")}));
                } else {
                    errors.push(json!({"pid": pid, "error": err.to_string()}));
                }
            }
        }

        let ok = !sent.is_empty() || (locked.is_empty() && errors.is_empty());
        let error = if !ok {
            locked
                .first()
                .and_then(|b| b["reason"].as_str())
                .or_else(|| errors.first().and_then(|e| e["error"].as_str()))
                .unwrap_or("")
                .to_string()
        } else {
            String::new()
        };

        json!({
            "ok": ok,
            "error": if error.is_empty() { V::Null } else { V::String(error) },
            "data": {
                "sent": sent,
                "locked": locked,
                "errors": errors,
                "force": force,
            }
        })
    }

    fn serve(&mut self, req: &V) -> V {
        let id = req.get("id").cloned().unwrap_or(V::Null);
        let action = req["do"].as_str().unwrap_or("");
        match action {
            "sample" => json!({"id": id, "ok": true, "data": self.sample()}),
            "close" => {
                let pids: Vec<i32> = req["pids"]
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .filter_map(|v| v.as_i64().map(|n| n as i32))
                            .collect()
                    })
                    .unwrap_or_default();
                let force = req["force"].as_bool().unwrap_or(false);
                let mut r = self.close(&pids, force);
                r["id"] = id;
                r
            }
            "startup" => match nakar_settings::autostart_read() {
                Ok(data) => json!({"id": id, "ok": true, "data": data}),
                Err(e) => json!({"id": id, "ok": false, "error": e.to_string()}),
            },
            "startup_change" => {
                let mut opt = serde_json::Map::new();
                if let Some(v) = req.get("itemId") {
                    opt.insert("id".into(), v.clone());
                }
                if let Some(v) = req.get("enabled") {
                    opt.insert("enabled".into(), v.clone());
                }
                if let Some(v) = req.get("add") {
                    opt.insert("add".into(), v.clone());
                }
                if let Some(v) = req.get("remove") {
                    opt.insert("remove".into(), v.clone());
                }
                match nakar_settings::autostart_action(&V::Object(opt)) {
                    Ok(data) => json!({"id": id, "ok": true, "data": data}),
                    Err(e) => json!({"id": id, "ok": false, "error": e.to_string()}),
                }
            }
            "priority" => {
                let units = self
                    .processes
                    .units
                    .get(req["group"].as_str().unwrap_or(""))
                    .cloned()
                    .unwrap_or_default();
                let mut r =
                    launch::set_level(&self.root, &units, req["level"].as_str().unwrap_or(""));
                r["id"] = id;
                r
            }
            "run" => {
                let mut r = launch::run(
                    &self.root,
                    req["line"].as_str().unwrap_or(""),
                    &self.processes.index,
                );
                r["id"] = id;
                r
            }
            _ => json!({"id": id, "ok": false, "error": t("Unknown action")}),
        }
    }
}

/// What may take long, because it waits for others or for the person, is done apart: meanwhile the numbers go on.
fn apart(root: &Path, req: &V) -> Option<V> {
    let mut r = match req["do"].as_str()? {
        "services" => {
            let mut r = services::list(root);
            r["data"] = json!({"services": r["services"].take()});
            r
        }
        "service_do" => services::change(
            root,
            req["service"].as_str().unwrap_or(""),
            req["own"] == true,
            req["what"].as_str().unwrap_or(""),
        ),
        _ => return None,
    };
    r["id"] = req.get("id").cloned().unwrap_or(V::Null);
    Some(r)
}

fn say(what: &V) -> bool {
    let mut out = io::stdout().lock();
    writeln!(out, "{what}").is_ok() && out.flush().is_ok()
}

fn resolve_root(args: &[String]) -> PathBuf {
    for w in args.windows(2) {
        if w[0] == "--root" && !w[1].is_empty() {
            return PathBuf::from(&w[1]);
        }
    }
    if let Ok(r) = env::var("NAKAR_ACTIVITY_ROOT")
        && !r.is_empty()
    {
        return PathBuf::from(r);
    }
    PathBuf::from("/")
}

pub fn main(args: &[String]) -> i32 {
    let root = resolve_root(args);
    let sub = args
        .iter()
        .find(|a| !a.starts_with("--") && Some(a.as_str()) != root.to_str())
        .map(String::as_str)
        .unwrap_or("listen");

    let mut engine = Engine::new(root);

    match sub {
        "sample" => {
            let v = engine.sample();
            println!("{}", serde_json::to_string(&v).unwrap_or_default());
            0
        }
        "memory" => {
            let pids: Vec<i32> = args.iter().filter_map(|a| a.parse().ok()).collect();
            let v: serde_json::Map<String, V> = processes::memory(&engine.root, &pids)
                .into_iter()
                .map(|(p, m)| (p.to_string(), json!(m)))
                .collect();
            println!("{}", V::Object(v));
            0
        }
        "services" => {
            println!("{}", services::list(&engine.root));
            0
        }
        "startup" => match nakar_settings::autostart_read() {
            Ok(v) => {
                println!("{}", serde_json::to_string(&v).unwrap_or_default());
                0
            }
            Err(e) => {
                eprintln!("{e}");
                1
            }
        },
        "listen" | "" => {
            let stdin = io::stdin();
            for line in stdin.lock().lines() {
                let Ok(line) = line else { break };
                let t_line = line.trim();
                if t_line.is_empty() {
                    continue;
                }
                let Ok(req) = serde_json::from_str::<V>(t_line) else {
                    continue;
                };
                if req["cancel"] == true {
                    continue;
                }
                if matches!(req["do"].as_str(), Some("services" | "service_do")) {
                    let root = engine.root.clone();
                    std::thread::spawn(move || apart(&root, &req).is_some_and(|r| say(&r)));
                    continue;
                }
                if !say(&engine.serve(&req)) {
                    break;
                }
            }
            0
        }
        _ => {
            eprintln!(
                "Usage: nakar activity [listen|sample|services|startup|memory PID…] [--root FOLDER]"
            );
            2
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    struct ProcFake<'a> {
        pid: i32,
        comm: &'a str,
        state: char,
        ppid: i32,
        uid: u32,
        rss_kb: u64,
        ticks: u64,
        cmdline: &'a str,
    }

    fn create_fake_proc(root: &Path, p: ProcFake<'_>) {
        let d = root.join("proc").join(p.pid.to_string());
        fs::create_dir_all(&d).unwrap();
        let stat = format!(
            "{} ({}) {} {} 1 1 0 -1 0 0 0 0 0 {} 0 0 0 20 0 4 0 100 100000 0",
            p.pid, p.comm, p.state, p.ppid, p.ticks
        );
        fs::write(d.join("stat"), stat).unwrap();
        fs::write(
            d.join("status"),
            format!(
                "Name:\t{}\nUid:\t{}\t{}\t{}\t{}\nVmRSS:\t{} kB\n",
                p.comm, p.uid, p.uid, p.uid, p.uid, p.rss_kb
            ),
        )
        .unwrap();
        fs::write(d.join("cmdline"), p.cmdline.replace(' ', "\0")).unwrap();
        fs::write(d.join("io"), "read_bytes: 4096\nwrite_bytes: 8192\n").unwrap();
    }

    fn create_test_root() -> TempDir {
        let td = TempDir::new().unwrap();
        let r = td.path();
        fs::create_dir_all(r.join("proc/net")).unwrap();
        fs::create_dir_all(r.join("sys/class/power_supply/BAT0")).unwrap();
        fs::create_dir_all(r.join("sys/class/hwmon/hwmon0")).unwrap();
        fs::create_dir_all(r.join("sys/class/drm/card0/device")).unwrap();
        fs::create_dir_all(r.join("applications")).unwrap();

        fs::write(
            r.join("applications/firefox.desktop"),
            "[Desktop Entry]\nType=Application\nName=Firefox\nExec=firefox %u\nIcon=firefox\n",
        )
        .unwrap();
        fs::write(r.join("proc/stat"), "cpu  1000 0 500 8500 0 0 0 0 0 0\n").unwrap();
        fs::write(
            r.join("proc/cpuinfo"),
            "processor\t: 0\nmodel name\t: AMD Ryzen 5 5500U\ncpu MHz\t: 2400.0\n\nprocessor\t: 1\nmodel name\t: AMD Ryzen 5 5500U\n",
        )
        .unwrap();
        fs::write(
            r.join("proc/meminfo"),
            "MemTotal:       16384000 kB\nMemFree:         4000000 kB\nMemAvailable:    8192000 kB\nCached:          2000000 kB\nBuffers:          500000 kB\nSwapTotal:       4096000 kB\nSwapFree:        4000000 kB\n",
        )
        .unwrap();
        fs::write(r.join("proc/uptime"), "3661.5 7000.0\n").unwrap();
        fs::write(r.join("proc/loadavg"), "0.42 0.38 0.30 1/200 1234\n").unwrap();
        fs::write(
            r.join("proc/diskstats"),
            " 259 0 nvme0n1 100 0 2000 0 50 0 1000 0 0 0 0\n 259 1 nvme0n1p1 100 0 2000 0 50 0 1000 0 0 0 0\n",
        )
        .unwrap();
        fs::write(
            r.join("proc/net/dev"),
            "Inter-|\n face |bytes\n  lo: 100 0 0 0 0 0 0 0 100 0 0 0 0 0 0 0\nwlp2s0: 50000 0 0 0 0 0 0 0 10000 0 0 0 0 0 0 0\n",
        )
        .unwrap();
        fs::write(r.join("sys/class/hwmon/hwmon0/name"), "k10temp\n").unwrap();
        fs::write(r.join("sys/class/hwmon/hwmon0/temp1_input"), "54500\n").unwrap();
        fs::write(r.join("sys/class/drm/card0/device/vendor"), "0x1002\n").unwrap();
        fs::write(
            r.join("sys/class/drm/card0/device/gpu_busy_percent"),
            "23\n",
        )
        .unwrap();
        fs::write(r.join("sys/class/power_supply/BAT0/type"), "Battery\n").unwrap();
        fs::write(r.join("sys/class/power_supply/BAT0/capacity"), "82\n").unwrap();
        fs::write(
            r.join("sys/class/power_supply/BAT0/status"),
            "Discharging\n",
        )
        .unwrap();
        fs::write(r.join("sys/class/power_supply/BAT0/power_now"), "8500000\n").unwrap();
        fs::write(
            r.join("sys/class/power_supply/BAT0/energy_now"),
            "34000000\n",
        )
        .unwrap();
        fs::write(
            r.join("sys/class/power_supply/BAT0/energy_full"),
            "42000000\n",
        )
        .unwrap();

        // Two Firefox processes grouped under one row
        create_fake_proc(
            r,
            ProcFake {
                pid: 2001,
                comm: ".firefox-wrappe",
                state: 'S',
                ppid: 1,
                uid: 1000,
                rss_kb: 300_000,
                ticks: 100,
                cmdline: "/nix/store/x/.firefox-wrapped",
            },
        );
        create_fake_proc(
            r,
            ProcFake {
                pid: 2002,
                comm: "Web Content",
                state: 'S',
                ppid: 2001,
                uid: 1000,
                rss_kb: 200_000,
                ticks: 50,
                cmdline: "/nix/store/x/firefox -contentproc",
            },
        );
        // Critical system process (kwin_wayland) and another user's process (root)
        create_fake_proc(
            r,
            ProcFake {
                pid: 1001,
                comm: "kwin_wayland",
                state: 'S',
                ppid: 1,
                uid: 1000,
                rss_kb: 120_000,
                ticks: 40,
                cmdline: "kwin_wayland",
            },
        );
        create_fake_proc(
            r,
            ProcFake {
                pid: 1002,
                comm: "pipewire",
                state: 'S',
                ppid: 1,
                uid: 1000,
                rss_kb: 18_000,
                ticks: 10,
                cmdline: "pipewire",
            },
        );
        create_fake_proc(
            r,
            ProcFake {
                pid: 500,
                comm: "sshd",
                state: 'S',
                ppid: 1,
                uid: 0,
                rss_kb: 8_000,
                ticks: 5,
                cmdline: "/usr/sbin/sshd",
            },
        );
        // Process stuck in D state
        create_fake_proc(
            r,
            ProcFake {
                pid: 3001,
                comm: "hung",
                state: 'D',
                ppid: 1,
                uid: 1000,
                rss_kb: 10_000,
                ticks: 1,
                cmdline: "hung",
            },
        );

        td
    }

    #[test]
    fn groups_firefox_and_protects_critical_ones() {
        let td = create_test_root();
        let mut engine = Engine {
            root: td.path().to_path_buf(),
            is_fake: true,
            machine: MonitorMachine::default(),
            processes: MonitorProcesses::new(
                AppIndex::from(&[td.path().join("applications")]),
                1000,
                99999,
            ),
        };

        // Two samples so D state counts as unresponsive and there is a CPU delta
        let _ = engine.sample();
        fs::write(
            td.path().join("proc/stat"),
            "cpu  1200 0 600 9200 0 0 0 0 0 0\n",
        )
        .unwrap();
        create_fake_proc(
            td.path(),
            ProcFake {
                pid: 2001,
                comm: ".firefox-wrappe",
                state: 'S',
                ppid: 1,
                uid: 1000,
                rss_kb: 300_000,
                ticks: 200,
                cmdline: "/nix/store/x/.firefox-wrapped",
            },
        );
        let m = engine.sample();

        let groups = m["groups"].as_array().unwrap();
        let ff = groups
            .iter()
            .find(|g| g["name"] == "Firefox")
            .expect("Firefox agrupado");
        assert_eq!(ff["amount"], 2);
        assert_eq!(ff["icon"], "firefox");
        assert_eq!(ff["guarded"], false);
        assert_eq!(ff["mem"].as_u64().unwrap(), 500_000 * 1024);
        assert!(ff["cpu"].as_f64().unwrap() > 0.0);

        let kwin = groups.iter().find(|g| g["id"] == "system:windows").unwrap();
        assert_eq!(kwin["guarded"], true);
        assert!(!kwin["reason"].as_str().unwrap().is_empty());

        let pw = groups.iter().find(|g| g["id"] == "system:sound").unwrap();
        assert_eq!(pw["guarded"], true);

        let sshd = groups.iter().find(|g| g["id"] == "bin:sshd").unwrap();
        assert_eq!(sshd["guarded"], true);

        let hung = groups.iter().find(|g| g["id"] == "bin:hung").unwrap();
        assert_eq!(hung["without_response"], true);

        // Machine
        assert_eq!(m["machine"]["cpu"]["cores"], 2);
        assert_eq!(m["machine"]["temperature"]["cpu_c"], 54.5);
        assert_eq!(m["machine"]["graphics"]["usage"], 23.0);
        assert_eq!(m["machine"]["battery"]["level"], 82);
        assert_eq!(m["machine"]["history"]["cpu"].as_array().unwrap().len(), 2);

        // Closing kwin must be blocked
        let res_kwin = engine.close(&[1001], false);
        assert_eq!(res_kwin["ok"], false);
        assert_eq!(res_kwin["data"]["locked"].as_array().unwrap().len(), 1);

        // Closing Firefox (in the fake root) should work
        let res_ff = engine.close(&[2001, 2002], false);
        assert_eq!(res_ff["ok"], true);
        assert_eq!(res_ff["data"]["sent"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn system_things_do_not_mix_with_open_ones() {
        let td = create_test_root();
        let r = td.path();
        let desktop = |id: &str, rest: &str| {
            fs::write(
                r.join(format!("applications/{id}.desktop")),
                format!("[Desktop Entry]\nType=Application\n{rest}\n"),
            )
            .unwrap()
        };
        desktop(
            "org.kde.kwalletd6",
            "Name=Wallets\nExec=ksecretd\nNoDisplay=true",
        );
        desktop("org.nakar.music", "Name=Music\nExec=nakar app music");
        let session = "/user.slice/user-1000.slice/user@1000.service";
        let put = |pid, ppid, comm, cmdline, unit: &str| {
            create_fake_proc(
                r,
                ProcFake {
                    pid,
                    comm,
                    state: 'S',
                    ppid,
                    uid: 1000,
                    rss_kb: 1000,
                    ticks: 1,
                    cmdline,
                },
            );
            let d = r.join(format!("proc/{pid}"));
            fs::write(d.join("cgroup"), format!("0::{session}/{unit}\n")).unwrap();
            fs::write(d.join("comm"), comm).unwrap();
        };
        let nakar = "session.slice/nakar-desktop.service";
        put(
            10,
            1,
            "org_kde_powerde",
            "/x/org_kde_powerdevil",
            "background.slice/plasma-powerdevil.service",
        );
        put(
            11,
            1,
            "ksecretd",
            "/x/ksecretd",
            "app.slice/dbus-:1.2-org.kde.secretd@0.service",
        );
        put(
            12,
            1,
            ".quickshell-wra",
            "quickshell -p /x/base/shell.qml",
            nakar,
        );
        put(13, 12, "nmcli", "nmcli monitor", nakar);
        put(14, 12, "nakar", "nakar service", nakar);
        put(15, 1, "my-game", "/home/ana/my-game", nakar);
        put(16, 1, "nakar", "nakar music engine", nakar);
        put(
            17,
            1,
            "other",
            "/home/ana/other",
            "app.slice/app-other-22.scope",
        );
        put(
            18,
            12,
            "udevadm",
            "udevadm monitor",
            "app.slice/app-org.nakar-9.scope",
        );
        for (dirty, clean) in [
            (".quickshell-wra", "quickshell"),
            ("/x/.firefox-wrapped", "firefox"),
            ("/x/foo-bin", "foo"),
            ("kwin_wayland", "kwin_wayland"),
        ] {
            assert_eq!(desktop::clean_binary(dirty), clean);
        }
        let mut m = MonitorProcesses::new(AppIndex::from(&[r.join("applications")]), 1000, 99999);
        let groups = m.sample(r, 0).0;
        let internal = |pid: i32| {
            groups
                .iter()
                .find(|g| g.processes.iter().any(|p| p.pid == pid))
                .map(|g| (g.internal, g.name.as_str()))
                .unwrap()
        };
        assert_eq!(internal(10), (true, "Org_kde_powerdevil"));
        assert_eq!(internal(11), (true, "Wallets"));
        assert_eq!(internal(12), (true, "Desktop"));
        assert_eq!(internal(13), (true, "Nmcli"));
        assert_eq!(internal(14), (true, "Desktop"));
        assert_eq!(internal(15), (false, "My-game"));
        assert_eq!(internal(16), (false, "Music"));
        assert_eq!(internal(17), (false, "Other"));
        assert_eq!(internal(18), (true, "Udevadm"));
    }

    #[test]
    fn memory_counts_what_a_program_started() {
        let td = create_test_root();
        let fake = |pid, ppid, rss_kb| {
            create_fake_proc(
                td.path(),
                ProcFake {
                    pid,
                    comm: "x",
                    state: 'S',
                    ppid,
                    uid: 1000,
                    rss_kb,
                    ticks: 0,
                    cmdline: "x",
                },
            )
        };
        fake(7001, 1, 100);
        fake(7002, 7001, 20);
        fake(7003, 7002, 3);
        fake(7004, 1, 5000);
        assert_eq!(
            processes::memory(td.path(), &[7001, 7003, 9999, 1]),
            [(7001, 123 * 1024), (7003, 3 * 1024), (9999, 0)]
        );
    }

    #[test]
    fn force_close_when_it_ignores_sigterm() {
        let td = create_test_root();
        fs::write(td.path().join("proc/3001/ignores_term"), "").unwrap();
        let mut engine = Engine {
            root: td.path().to_path_buf(),
            is_fake: true,
            machine: MonitorMachine::default(),
            processes: MonitorProcesses::new(
                AppIndex::from(&[td.path().join("applications")]),
                1000,
                99999,
            ),
        };
        let r1 = engine.serve(&json!({"id": 1, "do": "close", "pids": [3001], "force": false}));
        assert_eq!(r1["ok"], true);
        assert!(td.path().join("proc/3001").exists());
        let r2 = engine.serve(&json!({"id": 2, "do": "close", "pids": [3001], "force": true}));
        assert_eq!(r2["ok"], true);
        assert!(!td.path().join("proc/3001").exists());
    }
}

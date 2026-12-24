#!/usr/bin/env python3
"""Comparative tests for Rust (`nakar watcher`) against the 6 original Python scripts.

Compares output line by line for the same input without touching the author's real
session, real Discord, or the external network.
"""
import contextlib
import importlib.util
import io
import json
import os
import shutil
import signal
import socket
import struct
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

ROOT_REPO = Path(__file__).resolve().parents[2]
VALORANT = Path(__file__).resolve().parents[3] / "Referencia/Ryoku-Valorant/files/.config/quickshell/valorant"
FAKE_DISCORD = Path(__file__).resolve().parent / "fake_discord.py"

WATCHER_CMD = json.loads(os.environ["NAKAR_WATCHER_CMD"])
PYTHON = sys.executable

ok = 0
bad = 0


def check(name, cond, detail=""):
    global ok, bad
    if cond:
        ok += 1
        print(f"  ✔ {name}")
    else:
        bad += 1
        print(f"  ✘ {name}" + (f" -> {detail}" if detail != "" else ""))


def load_module(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def read_pss_kb(pid):
    try:
        for text_line in Path(f"/proc/{pid}/smaps_rollup").read_text().splitlines():
            if text_line.startswith("Pss:"):
                return int(text_line.split()[1])
    except OSError:
        pass
    return 0


def read_tree_pss_kb(pid):
    total = read_pss_kb(pid)
    try:
        children = Path(f"/proc/{pid}/task/{pid}/children").read_text().split()
        for h in children:
            total += read_tree_pss_kb(int(h))
    except OSError:
        pass
    return total


def wait_parent_death(subcmd, extra_env=None):
    """Launches a helper subprocess that starts the watcher and kills the parent with SIGKILL."""
    env = dict(os.environ)
    if extra_env:
        env.update(extra_env)
    with tempfile.TemporaryDirectory() as tmp:
        pidfile = Path(tmp) / "child.pid"
        helper = (
            "import os, subprocess, sys, time\n"
            f"p = subprocess.Popen({WATCHER_CMD + subcmd!r}, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)\n"
            f"open({str(pidfile)!r}, 'w').write(str(p.pid))\n"
            "time.sleep(30)\n"
        )
        parent = subprocess.Popen([PYTHON, "-c", helper], env=env)
        for _ in range(50):
            if pidfile.exists() and pidfile.read_text().strip():
                break
            time.sleep(0.05)
        if not pidfile.exists():
            parent.kill()
            parent.wait()
            return False
        child_pid = int(pidfile.read_text().strip())
        time.sleep(0.25)
        os.kill(parent.pid, signal.SIGKILL)
        parent.wait()
        for _ in range(40):
            try:
                os.kill(child_pid, 0)
            except ProcessLookupError:
                return True
            time.sleep(0.05)
        try:
            os.kill(child_pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
        return False


def dbus_cmd():
    for cfg in (
        "/run/current-system/sw/share/dbus-1/session.conf",
        "/usr/share/dbus-1/session.conf",
    ):
        if Path(cfg).exists():
            return ["dbus-run-session", f"--config-file={cfg}", "--"]
    return ["dbus-run-session", "--"]


def test_notices():
    print("\n== 1. avisos (notif-watch.py) ==")
    with tempfile.TemporaryDirectory(prefix="nakar-notices-") as tmp:
        satty_png = Path(tmp) / "captura_editada.png"
        satty_png.write_bytes(b"PNG")
        py_out = Path(tmp) / "py.jsonl"
        rs_out = Path(tmp) / "rs.jsonl"

        # Run both on the same private dbus-run-session.
        script = f"""
set -eu
{PYTHON} {VALORANT / 'notif-watch.py'} >{py_out} 2>/dev/null &
PY_PID=$!
{' '.join(WATCHER_CMD)} notices >{rs_out} 2>/dev/null &
RS_PID=$!
sleep 0.5
busctl --user call --expect-reply=false --auto-start=false -- org.freedesktop.Notifications /org/freedesktop/Notifications org.freedesktop.Notifications Notify \
  susssasa{{sv}}i "kitty" 0 "" "<b>Claude Code</b>" "Permiso &amp; &lt;bash&gt; <i>ya</i>" 0 \
  4 "desktop-entry" s "kitty" "image-path" s "/usr/share/pixmaps/kitty.png" "urgency" y 2 "transient" b true 5000 >/dev/null 2>&1 || true
busctl --user call --expect-reply=false --auto-start=false -- org.freedesktop.Notifications /org/freedesktop/Notifications org.freedesktop.Notifications Notify \
  susssasa{{sv}}i "Satty" 0 "/tmp/.tmp123/mini.png" "Guardada" "File saved to '{satty_png}'." 0 \
  0 -1 >/dev/null 2>&1 || true
busctl --user call --expect-reply=false --auto-start=false -- org.freedesktop.Notifications /org/freedesktop/Notifications org.freedesktop.Notifications Notify \
  susssasa{{sv}}i "AppTemp" 0 "file:///tmp/.tmp999/x.png" "Temp" "Sin archivo" 0 \
  0 3000 >/dev/null 2>&1 || true
sleep 0.5
kill $PY_PID $RS_PID 2>/dev/null || true
wait $PY_PID $RS_PID 2>/dev/null || true
"""
        subprocess.run(dbus_cmd() + ["bash", "-c", script], timeout=15)
        py_lines = [json.loads(l) for l in py_out.read_text().splitlines() if l.strip()]
        rs_lines = [json.loads(l) for l in rs_out.read_text().splitlines() if l.strip()]
        check("notifications receives the 3 Notify calls on private bus", len(rs_lines) == 3, f"rs={len(rs_lines)} py={len(py_lines)}")
        check("notifications matches notif-watch.py line by line", rs_lines == py_lines, f"\nRS={rs_lines}\nPY={py_lines}")
        check("notifications dies when parent dies", wait_parent_death(["notices"]))


def test_usb():
    print("\n== 2. usb (usb-watch.py) ==")
    usbw = load_module("usbw", VALORANT / "usb-watch.py")

    def ev(action, dev, devtype, **p):
        d = {"ACTION": action, "DEVNAME": dev, "DEVTYPE": devtype, "ID_BUS": "usb"}
        d.update(p)
        return d

    add = ev("add", "/dev/sda1", "partition", ID_FS_USAGE="filesystem", ID_FS_LABEL="USB-LUCIA", ID_FS_LABEL_ENC="USB-LUCIA")
    rm_part = ev("remove", "/dev/sda1", "partition")
    rm_disk = ev("remove", "/dev/sda", "disk")

    stages = [
        ("plug in with label", {}, [], [("ev", add)]),
        ("eject after unmounting", {}, [], [("ev", add), ("mount", ["/dev/sda1"]), ("mount", []), ("ev", rm_part), ("ev", rm_disk)]),
        ("pulled out while mounted", {}, [], [("ev", add), ("mount", ["/dev/sda1"]), ("ev", rm_part), ("ev", rm_disk)]),
        ("unplugged while udisks unmounts between partition and disk", {}, [], [("ev", add), ("mount", ["/dev/sda1"]), ("ev", rm_part), ("mount", []), ("ev", rm_disk)]),
        ("never mounted and unplugged", {}, [], [("ev", add), ("ev", rm_part), ("ev", rm_disk)]),
        ("already plugged in at startup and ejected", {"/dev/sda1": "USB-LUCIA"}, ["/dev/sda1"], [("mount", []), ("ev", rm_part), ("ev", rm_disk)]),
        ("internal NVMe disk ignored", {}, [], [("ev", {"ACTION": "add", "DEVNAME": "/dev/nvme0n1p3", "DEVTYPE": "partition", "ID_BUS": "nvme", "ID_FS_USAGE": "filesystem", "ID_FS_LABEL": "x"})]),
        ("SD card", {}, [], [("ev", {"ACTION": "add", "DEVNAME": "/dev/mmcblk0p1", "DEVTYPE": "partition", "ID_BUS": "mmc", "ID_FS_USAGE": "filesystem", "ID_FS_LABEL": "SD"})]),
        ("label with accent and space", {}, [], [("ev", ev("add", "/dev/sdb1", "partition", ID_FS_USAGE="filesystem", ID_FS_LABEL="M_sica_USB", ID_FS_LABEL_ENC="M\\xc3\\xbasica\\x20USB"))]),
        ("disk without filesystem", {}, [], [("ev", ev("add", "/dev/sda", "disk"))]),
        ("two partitions: single notice on eject", {}, [], [
            ("ev", add),
            ("ev", ev("add", "/dev/sda2", "partition", ID_FS_USAGE="filesystem", ID_FS_LABEL="DATA")),
            ("mount", ["/dev/sda2"]),
            ("mount", []),
            ("ev", rm_part),
            ("ev", ev("remove", "/dev/sda2", "partition")),
            ("ev", rm_disk),
        ]),
    ]

    for name, init_labels, init_ever, steps in stages:
        # Python output
        labels = dict(init_labels)
        now = set()
        ever = set(init_ever)
        leaving = {}
        buf = io.StringIO()
        with contextlib.redirect_stdout(buf):
            for kind, x in steps:
                if kind == "mount":
                    now.clear()
                    now.update(x)
                    ever |= {d for d in labels if d in now}
                else:
                    usbw.handle(x, labels, now, ever, leaving)
        py_res = [json.loads(l) for l in buf.getvalue().splitlines()]

        # Rust output
        lines_in = []
        if init_labels or init_ever:
            lines_in.append(json.dumps({"kind": "init", "labels": init_labels, "ever": init_ever}))
        for kind, x in steps:
            if kind == "mount":
                lines_in.append(json.dumps({"kind": "mount", "devs": x}))
            else:
                lines_in.append(json.dumps({"kind": "ev", "props": x}))
        env = dict(os.environ, NAKAR_USB_INPUT="stdin")
        rs_raw = subprocess.check_output(
            WATCHER_CMD + ["usb"],
            input="\n".join(lines_in) + "\n",
            text=True,
            env=env,
            timeout=5,
        )
        rs_res = [json.loads(l) for l in rs_raw.splitlines() if l.strip()]
        check(f"usb: {name}", rs_res == py_res, f"RS={rs_res} PY={py_res}")

    check("usb dies when parent dies (real Netlink)", wait_parent_death(["usb"]))


def test_keys():
    print("\n== 3. teclas (lock-watch.py) ==")
    with tempfile.TemporaryDirectory(prefix="nakar-keys-") as tmp:
        root = Path(tmp)
        dev_dir = root / "dev"
        leds_dir = root / "leds"
        dev_dir.mkdir()
        (leds_dir / "input0::capslock").mkdir(parents=True)
        (leds_dir / "input0::numlock").mkdir(parents=True)
        (leds_dir / "input0::capslock/brightness").write_text("0\n")
        (leds_dir / "input0::numlock/brightness").write_text("0\n")

        kbd = dev_dir / "event3"
        virt = dev_dir / "event9"
        os.mkfifo(kbd)
        os.mkfifo(virt)
        (dev_dir / "event9.name").write_text("RustDesk UInput Keyboard\n")

        env = dict(os.environ, NAKAR_KEYS_DEV=str(dev_dir), NAKAR_KEYS_LEDS=str(leds_dir))
        p = subprocess.Popen(WATCHER_CMD + ["keys"], env=env, stdout=subprocess.PIPE, text=True)
        w = os.open(kbd, os.O_WRONLY)
        rv = os.open(virt, os.O_RDONLY | os.O_NONBLOCK)
        wv = os.open(virt, os.O_WRONLY)
        time.sleep(0.2)
        scans0 = len((dev_dir / "scans").read_text().splitlines())

        def pack_ev(ev_type, code, value):
            return struct.pack("@llHHi", 0, 0, ev_type, code, value)

        for _ in range(40):
            os.write(w, pack_ev(1, 30, 1) + pack_ev(1, 30, 0))
            time.sleep(0.01)

        # Caps Lock + compositor enciende LED tras 30 ms
        def flip(led, val):
            time.sleep(0.03)
            (leds_dir / f"input0::{led}/brightness").write_text(f"{val}\n")

        threading.Thread(target=flip, args=("capslock", 1), daemon=True).start()
        os.write(w, pack_ev(1, 58, 1) + pack_ev(1, 58, 0))
        time.sleep(0.2)

        threading.Thread(target=flip, args=("numlock", 1), daemon=True).start()
        os.write(w, pack_ev(1, 69, 1))
        # RustDesk virtual keyboard (must be ignored)
        os.write(wv, pack_ev(1, 58, 1))
        time.sleep(0.25)

        scans = len((dev_dir / "scans").read_text().splitlines()) - scans0
        p.terminate()
        out = [l.strip() for l in p.communicate(timeout=5)[0].splitlines() if l.strip()]
        os.close(w)
        os.close(wv)
        os.close(rv)

        check("keys prints exactly caps 1 and num 1", out == ["caps 1", "num 1"], out)
        check("keys ignores RustDesk virtual keyboard and normal keys", len(out) == 2, out)
        check("keys does not rescan while typing (scans <= 1)", scans <= 1, scans)
        check("keys dies when parent dies", wait_parent_death(["keys"], env))


def test_network():
    print("\n== 4. red (net-report.py) ==")
    netm = load_module("netm", VALORANT / "net-report.py")

    dev0 = (
        "Inter-|   Receive\n"
        " face |bytes packets\n"
        "  wlan0: 10000 0 0 0 0 0 0 0 20000 0 0 0 0 0 0 0\n"
        "  lo: 99999 0 0 0 0 0 0 0 99999 0 0 0 0 0 0 0\n"
    )
    dev1 = (
        "Inter-|   Receive\n"
        " face |bytes packets\n"
        "  wlan0: 40000 0 0 0 0 0 0 0 35000 0 0 0 0 0 0 0\n"
        "  lo: 99999 0 0 0 0 0 0 0 99999 0 0 0 0 0 0 0\n"
    )
    dev2 = (
        "Inter-|   Receive\n"
        " face |bytes packets\n"
        "  wlan0: 46000 0 0 0 0 0 0 0 38000 0 0 0 0 0 0 0\n"
        "  lo: 99999 0 0 0 0 0 0 0 99999 0 0 0 0 0 0 0\n"
    )
    ss0 = (
        'ESTAB 0 0 10.0.0.2:44321 1.1.1.1:443 users:(("firefox",pid=123,fd=4))\n'
        "\t cubic bytes_sent:1000 bytes_received:2000\n"
    )
    ss1 = (
        'ESTAB 0 0 10.0.0.2:44321 1.1.1.1:443 users:(("firefox",pid=123,fd=4))\n'
        "\t cubic bytes_sent:10000 bytes_received:20000\n"
        "ESTAB 0 0 10.0.0.2:55555 8.8.8.8:443\n"
        "\t cubic bytes_sent:1500 bytes_received:3000\n"
    )
    ss2 = (
        'ESTAB 0 0 10.0.0.2:44321 1.1.1.1:443 users:(("firefox",pid=123,fd=4))\n'
        "\t cubic bytes_sent:10000 bytes_received:20000\n"
    )

    # Python reference (exact from the net-report.py loop)
    def parse_py(net_txt, ss_txt):
        links = {}
        for line in net_txt.splitlines()[2:]:
            name, data = line.split(":", 1)
            name = name.strip()
            if name != "wlan0":
                continue
            v = data.split()
            links[name] = {"dev": name, "kind": "wifi", "rx": int(v[0]), "tx": int(v[8])}
        socks = {}
        head = None
        for line in ss_txt.splitlines():
            if not line.startswith((" ", "\t")):
                f = line.split()
                m = netm.USERS.search(line)
                prog = netm.program(m.group(1), m.group(2)) if m else "SISTEMA"
                head = ((f[3], f[4]), prog)
            elif head:
                s, r = netm.SENT.search(line), netm.RECV.search(line)
                socks[head[0]] = (head[1], int(s.group(1)) if s else 0, int(r.group(1)) if r else 0)
                head = None
        return links, socks

    snaps = [(dev0, ss0, 1.5), (dev1, ss1, 1.5), (dev2, ss2, 1.5)]
    prev_links, prev_socks = parse_py(dev0, ss0)
    rates, other = {}, [0.0, 0.0]
    py_out = []
    for dtxt, stxt, dt in snaps[1:]:
        links, socks = parse_py(dtxt, stxt)
        up = sum(max(0, l["tx"] - prev_links[d]["tx"]) for d, l in links.items() if d in prev_links) / dt
        down = sum(max(0, l["rx"] - prev_links[d]["rx"]) for d, l in links.items() if d in prev_links) / dt
        apps = {}
        for key, (prog, sent, recv) in socks.items():
            a = apps.setdefault(prog, {"name": prog, "sent": 0, "recv": 0, "conns": 0, "du": 0, "dd": 0})
            a["sent"] += sent
            a["recv"] += recv
            a["conns"] += 1
            old = prev_socks.get(key)
            ds = sent - old[1] if old and sent >= old[1] else sent
            dr = recv - old[2] if old and recv >= old[2] else recv
            a["du"] += ds
            a["dd"] += dr
        tcp_up = tcp_down = 0.0
        for prog, a in apps.items():
            r = rates.get(prog, [0.0, 0.0])
            nu, nd = a.pop("du") / dt, a.pop("dd") / dt
            r = [nu if nu > r[0] else 0.5 * r[0] + 0.5 * nu, nd if nd > r[1] else 0.5 * r[1] + 0.5 * nd]
            rates[prog] = r
            a["up"], a["down"] = round(r[0]), round(r[1])
            tcp_up += nu
            tcp_down += nd
        for prog in list(rates):
            if prog not in apps:
                del rates[prog]
        ou, od = max(0.0, up - tcp_up), max(0.0, down - tcp_down)
        other = [ou if ou > other[0] else 0.5 * other[0] + 0.5 * ou, od if od > other[1] else 0.5 * other[1] + 0.5 * od]
        py_out.append({
            "up": round(up), "down": round(down),
            "links": list(links.values()),
            "apps": sorted(apps.values(), key=lambda a: -(a["up"] + a["down"] + (a["sent"] + a["recv"]) / 1e6)),
            "other": {"up": round(other[0]), "down": round(other[1])},
        })
        prev_links, prev_socks = links, socks

    feed = "\n".join(
        json.dumps({"net_dev": d, "ss": s, "dt": dt, "physical": ["wlan0"], "wifi": ["wlan0"]})
        for d, s, dt in snaps
    ) + "\n"
    rs_raw = subprocess.check_output(
        WATCHER_CMD + ["network"],
        input=feed,
        text=True,
        env=dict(os.environ, NAKAR_NETWORK_INPUT="stdin"),
        timeout=5,
    )
    rs_out = [json.loads(l) for l in rs_raw.splitlines() if l.strip()]
    check("network matches net-report.py exactly on snapshots", rs_out == py_out, f"\nRS={rs_out}\nPY={py_out}")

    # Real 1-sample test (~1.8 s)
    p = subprocess.Popen(WATCHER_CMD + ["network"], stdout=subprocess.PIPE, text=True)
    text_line = p.stdout.readline()
    p.terminate()
    p.wait(timeout=5)
    datum = json.loads(text_line) if text_line.strip() else {}
    check("real network emits valid JSON with links/apps/other", {"up", "down", "links", "apps", "other"} <= set(datum.keys()), datum)
    check("network dies when parent dies", wait_parent_death(["network"]))


def test_protector():
    print("\n== 5. protector (saver-files.py) ==")
    with tempfile.TemporaryDirectory(prefix="nakar-protector-") as tmp:
        folder = Path(tmp) / "vacaciones [2026]"
        folder.mkdir()
        first = folder / 'Árbol #1 "summer".png'
        second = folder / "Barrio antiguo.JPG"
        for f in (first, second, folder / ".hidden.jpg", folder / "mix.gif", folder / "a.mp4"):
            f.touch()
        (folder / "link.jpg").symlink_to(first)
        (folder / "sub.jpg").mkdir()

        def cmp(mode, action, *names, sort=False):
            py_args = [PYTHON, "-I", str(VALORANT / "saver-files.py"), mode, str(folder), action, json.dumps(names)]
            rs_args = WATCHER_CMD + ["protector", mode, str(folder), action, json.dumps(names)]
            py_j = json.loads(subprocess.check_output(py_args, text=True, timeout=10))
            rs_j = json.loads(subprocess.check_output(rs_args, text=True, timeout=10))
            if sort and isinstance(py_j, list):
                py_j, rs_j = sorted(py_j), sorted(rs_j)
            return rs_j == py_j, (rs_j, py_j)

        for label, args, kw in [
            ("images --library", ("images", "--library"), {}),
            ("images --pick with filter, .., symlink, hidden", ("images", "--pick", first.name, "../mix.jpg", "link.jpg", ".hidden.jpg"), {}),
            ("images --sample", ("images", "--sample", first.name), {}),
            ("images --pick carpeta completa", ("images", "--pick"), {"sort": True}),
            ("gif --library", ("gif", "--library"), {}),
            ("video --library (empty url)", ("video", "--library"), {}),
        ]:
            equal, det = cmp(*args, **kw)
            check(f"protector: {label}", equal, det)

        # Real video with ffmpeg if available in PATH
        if shutil.which("ffmpeg"):
            vid = folder / "clip.mp4"
            subprocess.run(
                ["ffmpeg", "-v", "error", "-y", "-f", "lavfi", "-i", "color=c=red:s=64x64:d=0.1", "-frames:v", "1", str(vid)],
                check=True,
                timeout=10,
            )
            py_t = [json.loads(l) for l in subprocess.check_output(
                [PYTHON, "-I", str(VALORANT / "saver-files.py"), "video", str(folder), "--thumbs", json.dumps(["clip.mp4"])],
                text=True, timeout=10
            ).splitlines()]
            rs_t = [json.loads(l) for l in subprocess.check_output(
                WATCHER_CMD + ["protector", "video", str(folder), "--thumbs", json.dumps(["clip.mp4"])],
                text=True, timeout=10
            ).splitlines()]
            check("screensaver: video --thumbs identical to Python", rs_t == py_t and rs_t[0]["url"].startswith("data:image/jpeg;base64,"), f"rs_len={len(rs_t)}")


def free_port():
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


def test_discord():
    print("\n== 6. discord (discord-voice.py, fake Discord only) ==")

    def run_stage(cmd, deny=False):
        with tempfile.TemporaryDirectory(prefix="nakar-discord-") as tmp:
            sock = Path(tmp) / "discord-ipc-0"
            fifo = Path(tmp) / "ctl"
            port = free_port()
            fd_args = [PYTHON, str(FAKE_DISCORD), str(sock), str(fifo), str(port)]
            if deny:
                fd_args.append("--deny")
            srv = subprocess.Popen(fd_args, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            try:
                for _ in range(40):
                    if sock.exists() and fifo.exists():
                        break
                    time.sleep(0.05)
                env = dict(
                    os.environ,
                    VALORANT_DISCORD_IPC=str(sock),
                    VALORANT_DISCORD_TOKEN_URL=f"http://127.0.0.1:{port}/token",
                )
                p = subprocess.Popen(cmd, env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
                if deny:
                    out, _ = p.communicate(timeout=10)
                    log = Path(f"{sock}.log").read_text() if Path(f"{sock}.log").exists() else ""
                    return p.returncode, [json.loads(l) for l in out.splitlines() if l.strip()], log

                def send(order):
                    with open(fifo, "w") as f:
                        f.write(order + "\n")
                    time.sleep(0.15)

                time.sleep(0.4)
                for order in [
                    "speak 2",
                    "speak 3",
                    "speak 1",
                    "stop 2",
                    "join 5 Ana",
                    "leave 3",
                    "move 300",
                    "speak 6",
                    "move none",
                ]:
                    send(order)
                srv.terminate()
                srv.wait(timeout=5)
                out, _ = p.communicate(timeout=10)
                log = Path(f"{sock}.log").read_text() if Path(f"{sock}.log").exists() else ""
                return p.returncode, [json.loads(l) for l in out.splitlines() if l.strip()], log
            finally:
                if srv.poll() is None:
                    srv.kill()
                    srv.wait()

    py_cmd = [PYTHON, "-I", str(VALORANT / "discord-voice.py")]
    rs_cmd = WATCHER_CMD + ["discord"]

    py_rc, py_lines, _ = run_stage(py_cmd, deny=False)
    rs_rc, rs_lines, rs_log = run_stage(rs_cmd, deny=False)
    check("discord full flow matches Python line by line", rs_lines == py_lines and rs_rc == py_rc, f"\nRS({rs_rc})={rs_lines}\nPY({py_rc})={py_lines}")
    check("discord asks for AUTHORIZE with prompt none", '"prompt": "none"' in rs_log, rs_log)

    py_drc, py_dlines, _ = run_stage(py_cmd, deny=True)
    rs_drc, rs_dlines, rs_dlog = run_stage(rs_cmd, deny=True)
    check("discord --deny matches Python and asks only once",
          rs_dlines == py_dlines and rs_drc == py_drc == 0 and rs_dlog.count("AUTHORIZE") == 1,
          f"RS({rs_drc})={rs_dlines} PY({py_drc})={py_dlines}")

    # No socket -> state=off and exit code 1
    env_off = dict(os.environ, VALORANT_DISCORD_IPC="/tmp/nakar-no-exists-discord.sock")
    py_off = subprocess.run(py_cmd, env=env_off, capture_output=True, text=True, timeout=5)
    rs_off = subprocess.run(rs_cmd, env=env_off, capture_output=True, text=True, timeout=5)
    check("discord without socket matches Python",
          py_off.returncode == rs_off.returncode == 1
          and json.loads(py_off.stdout.strip()) == json.loads(rs_off.stdout.strip()),
          f"RS=({rs_off.returncode},{rs_off.stdout}) PY=({py_off.returncode},{py_off.stdout})")


def measure_memory():
    print("\n== 7. Memory (idle PSS: Python vs Rust) ==")
    mediciones = []

    # Measure long-running watchers at idle in a private environment
    with tempfile.TemporaryDirectory(prefix="nakar-mem-") as tmp:
        # 1) notifications on private bus
        for name, py_file, sub in [
            ("notices", "notif-watch.py", ["notices"]),
            ("usb", "usb-watch.py", ["usb"]),
            ("red", "net-report.py", ["network"]),
        ]:
            if name == "notices":
                # Launch in private dbus-run-session
                def measure_bus(cmd):
                    with tempfile.NamedTemporaryFile(dir=tmp, delete=False) as tf:
                        pf = tf.name
                    sh = f"{' '.join(cmd)} >/dev/null 2>&1 & echo $! >{pf}; sleep 1.2; kill $(cat {pf}) 2>/dev/null || true"
                    p = subprocess.Popen(dbus_cmd() + ["bash", "-c", sh])
                    time.sleep(0.7)
                    pss = 0
                    try:
                        pid = int(Path(pf).read_text().strip())
                        pss = read_tree_pss_kb(pid)
                    except (OSError, ValueError):
                        pass
                    p.wait(timeout=5)
                    return pss
                py_kb = measure_bus([PYTHON, "-I", str(VALORANT / py_file)])
                rs_kb = measure_bus(WATCHER_CMD + sub)
            else:
                p_py = subprocess.Popen([PYTHON, "-I", str(VALORANT / py_file)], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
                p_rs = subprocess.Popen(WATCHER_CMD + sub, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
                time.sleep(0.7)
                py_kb = read_tree_pss_kb(p_py.pid)
                rs_kb = read_tree_pss_kb(p_rs.pid)
                p_py.terminate()
                p_rs.terminate()
                p_py.wait(timeout=5)
                p_rs.wait(timeout=5)
            mediciones.append((name, py_kb, rs_kb))
            print(f"  {name:<10} Python: {py_kb/1024:.2f} MB  ->  Rust: {rs_kb/1024:.2f} MB")

        # 4) discord against fake Discord
        sock = Path(tmp) / "dc.sock"
        fifo = Path(tmp) / "dc.ctl"
        port = free_port()
        srv = subprocess.Popen(
            [PYTHON, str(FAKE_DISCORD), str(sock), str(fifo), str(port)],
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        try:
            for _ in range(40):
                if sock.exists():
                    break
                time.sleep(0.05)
            dc_env = dict(
                os.environ,
                VALORANT_DISCORD_IPC=str(sock),
                VALORANT_DISCORD_TOKEN_URL=f"http://127.0.0.1:{port}/token",
            )
            p_py = subprocess.Popen(
                [PYTHON, "-I", str(VALORANT / "discord-voice.py")],
                env=dc_env,
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
            )
            time.sleep(0.6)
            py_kb = read_tree_pss_kb(p_py.pid)
            p_py.terminate()
            p_py.wait(timeout=5)

            p_rs = subprocess.Popen(
                WATCHER_CMD + ["discord"],
                env=dc_env,
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
            )
            time.sleep(0.6)
            rs_kb = read_tree_pss_kb(p_rs.pid)
            p_rs.terminate()
            p_rs.wait(timeout=5)
            print(f"  {'discord':<10} Python: {py_kb/1024:.2f} MB  ->  Rust: {rs_kb/1024:.2f} MB")
        finally:
            srv.terminate()
            srv.wait(timeout=5)

        # 5) keys (with fake dir so /dev/input is not touched)
        dev_dir = Path(tmp) / "tdev"
        dev_dir.mkdir()
        p_rs = subprocess.Popen(
            WATCHER_CMD + ["keys"],
            env=dict(os.environ, NAKAR_KEYS_DEV=str(dev_dir)),
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        time.sleep(0.5)
        rs_kb = read_tree_pss_kb(p_rs.pid)
        p_rs.terminate()
        p_rs.wait(timeout=5)
        print(f"  {'keys':<10} Rust:   {rs_kb/1024:.2f} MB (lock-watch.py needs python-evdev)")


if __name__ == "__main__":
    test_notices()
    test_usb()
    test_keys()
    test_network()
    test_protector()
    test_discord()
    measure_memory()
    print(f"\nWatchers result: {ok} passed, {bad} failed")
    sys.exit(1 if bad else 0)

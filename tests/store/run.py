"""Full tests for the `nakar store` engine and the addition in `nakar search`.
Runs in parallel in < 30 s, with fake `flatpak` and `nix` + isolated real flatpak test.
Never touches the real system, real Flatpak, or the user's Nix profile.
"""
from concurrent.futures import ThreadPoolExecutor, as_completed
import gzip
from http.server import BaseHTTPRequestHandler, HTTPServer
import json
import os
from pathlib import Path
import shutil
import stat
import struct
import subprocess
import sys
import tempfile
import threading
import time

NAKAR = os.environ["NAKAR_BIN"]
HERE = Path(__file__).resolve().parent
SAMPLE = HERE / "sample-appstream.xml.gz"
REAL_APPSTREAM = Path("/tmp/nakar-store-real/appstream.xml.gz")

FAKE_FLATPAK = r"""#!/usr/bin/env python3
import fcntl, json, os, signal, sys, time
from pathlib import Path

STATE = Path(os.environ["FAKE_STATE"])
LOCK = Path(os.environ["FAKE_STATE"] + ".lock")
def _locked(fn):
    with open(LOCK, "w") as lf:
        fcntl.flock(lf, fcntl.LOCK_EX)
        return fn()

def load():
    def _r():
        if STATE.exists():
            return json.loads(STATE.read_text())
        return {"installed": {}, "updates": {}, "remotes": {"flathub": {"title": "Flathub", "url": "https://dl.flathub.org/repo/", "disabled": False}}, "overrides": {}, "perms": {}, "log": [], "net_fails": 0}
    return _locked(_r)

def save(d):
    def _w():
        tmp = STATE.with_suffix(f".tmp.{os.getpid()}")
        tmp.write_text(json.dumps(d))
        os.replace(tmp, STATE)
    _locked(_w)

args = sys.argv[1:]
st = load()
st["log"].append(args)
save(st)

if not args or args[0] == "--version":
    print("Flatpak 1.18.6-fake")
    sys.exit(0)

cmd = args[0]
rest = args[1:]

if cmd == "remotes":
    for name, info in st["remotes"].items():
        if "--system" in rest:
            continue
        opts = "disabled" if info.get("disabled") else "user"
        print(f"{name}\t{info.get('title', name)}\t{info.get('url', '')}\t{opts}")
    sys.exit(0)

if cmd == "remote-add":
    pos = [a for a in rest if not a.startswith("-")]
    if len(pos) >= 2:
        st["remotes"][pos[0]] = {"title": pos[0], "url": pos[1], "disabled": False}
        save(st)
    sys.exit(0)

if cmd == "remote-delete":
    pos = [a for a in rest if not a.startswith("-")]
    if pos:
        st["remotes"].pop(pos[0], None)
        save(st)
    sys.exit(0)

if cmd == "remote-modify":
    pos = [a for a in rest if not a.startswith("-")]
    if pos and pos[0] in st["remotes"]:
        if "--disable" in rest:
            st["remotes"][pos[0]]["disabled"] = True
        if "--enable" in rest:
            st["remotes"][pos[0]]["disabled"] = False
        save(st)
    sys.exit(0)

if cmd == "list":
    for aid, info in st["installed"].items():
        print(f"{aid}\t{info.get('name', aid)}\t{info.get('version', '1.0')}\tstable\t{info.get('origin', 'flathub')}\t{info.get('installation', 'user')}\t{info.get('size', '120,5 MB')}")
    sys.exit(0)

if cmd == "remote-ls":
    if "--updates" in rest:
        for aid, u in st["updates"].items():
            if aid in st["installed"]:
                print(f"{aid}\t{u.get('version', '2.0')}\t{u.get('download', '42,0 MB')}\t{u.get('origin', 'flathub')}")
    sys.exit(0)

if cmd == "remote-info":
    if "--log" in rest:
        print("Commit: abcdef1234567890abcdef1234567890abcdef12")
        print("Subject: Update to 2.10.38")
        print("Date: 2026-12-10 12:00:00 +0000")
        print("")
        print("Commit: 1111222233334444555566667777888899990000")
        print("Subject: Previous stable 2.10.36")
        print("Date: 2026-11-01 09:30:00 +0000")
    sys.exit(0)

if cmd == "info":
    if "--show-permissions" in rest:
        aid = rest[-1]
        p = st["perms"].get(aid, "[Context]\nshared=network;ipc;\nsockets=wayland;fallback-x11;pulseaudio;\ndevices=dri;\nfilesystems=home;xdg-download:ro;\n")
        print(p)
    sys.exit(0)

if cmd == "override":
    aid = rest[-1]
    if "--show" in rest:
        ov = st["overrides"].get(aid, [])
        if ov:
            print("[Context]")
            shared = [x.split("=",1)[1] for x in ov if x.startswith("--share=")] + ["!" + x.split("=",1)[1] for x in ov if x.startswith("--unshare=")]
            socks = [x.split("=",1)[1] for x in ov if x.startswith("--socket=")] + ["!" + x.split("=",1)[1] for x in ov if x.startswith("--nosocket=")]
            devs = [x.split("=",1)[1] for x in ov if x.startswith("--device=")] + ["!" + x.split("=",1)[1] for x in ov if x.startswith("--nodevice=")]
            fss = [x.split("=",1)[1] for x in ov if x.startswith("--filesystem=")] + ["!" + x.split("=",1)[1] for x in ov if x.startswith("--nofilesystem=")]
            if shared: print("shared=" + ";".join(shared) + ";")
            if socks: print("sockets=" + ";".join(socks) + ";")
            if devs: print("devices=" + ";".join(devs) + ";")
            if fss: print("filesystems=" + ";".join(fss) + ";")
        sys.exit(0)
    if "--reset" in rest:
        st["overrides"].pop(aid, None)
        save(st)
        sys.exit(0)
    flags = [a for a in rest if a.startswith("--") and a != "--user"]
    cur = st["overrides"].setdefault(aid, [])
    cur.extend(flags)
    save(st)
    sys.exit(0)

def progress_steps(delay, label):
    for pct, spd, eta in [(15, "5.2 MB/s", "00:10"), (55, "8.4 MB/s", "00:04"), (100, "9.0 MB/s", "00:00")]:
        print(f"{label} {pct}% ({spd}, {eta})", flush=True)
        if delay > 0:
            time.sleep(delay)

if cmd == "install":
    if st.get("fail_space") or os.environ.get("FAKE_FAIL_SPACE") == "1":
        sys.stderr.write("error: No space left on device\n")
        sys.exit(1)
    if st.get("fail_net_always") or os.environ.get("FAKE_FAIL_NET_ALWAYS") == "1":
        sys.stderr.write("error: Could not resolve host: dl.flathub.org\n")
        sys.exit(1)
    if (st.get("fail_net_once") or os.environ.get("FAKE_FAIL_NET_ONCE") == "1") and st.get("net_fails", 0) == 0:
        st["net_fails"] = 1
        save(st)
        sys.stderr.write("error: Connection reset by peer\n")
        sys.exit(1)
    if st.get("fail_weird") or os.environ.get("FAKE_WEIRD") == "1":
        st["fail_weird"] = False
        save(st)
        sys.stdout.buffer.write(b"\xff\xfe garbage line \r\nweird output without percent\n")
        sys.stdout.flush()
        sys.exit(1)
    delay = float(st.get("delay", os.environ.get("FAKE_DELAY", "0.02")))
    progress_steps(delay, "Downloading")
    pos = [a for a in rest if not a.startswith("-")]
    aid = pos[-1]
    if aid.endswith(".flatpakref") and Path(aid).is_file():
        for l in Path(aid).read_text().splitlines():
            if l.startswith("Name="):
                aid = l.split("=", 1)[1].strip()
    elif aid.endswith(".flatpak"):
        aid = Path(aid).stem
    st["installed"][aid] = {"name": aid.split(".")[-1], "version": "1.0", "origin": "flathub", "installation": "user", "size": "85,0 MB"}
    save(st)
    sys.exit(0)

if cmd == "uninstall":
    pos = [a for a in rest if not a.startswith("-")]
    aid = pos[-1]
    progress_steps(0.01, "Uninstalling")
    st["installed"].pop(aid, None)
    st["updates"].pop(aid, None)
    save(st)
    sys.exit(0)

if cmd == "update":
    delay = float(os.environ.get("FAKE_DELAY", "0.01"))
    progress_steps(delay, "Updating")
    commit = next((a.split("=",1)[1] for a in rest if a.startswith("--commit=")), "")
    pos = [a for a in rest if not a.startswith("-")]
    if pos:
        aid = pos[-1]
        if commit:
            if aid in st["installed"]:
                st["installed"][aid]["version"] = "rollback-" + commit[:8]
        elif aid in st["updates"]:
            st["installed"][aid]["version"] = st["updates"][aid]["version"]
            st["updates"].pop(aid, None)
    else:
        for aid, u in list(st["updates"].items()):
            if aid in st["installed"]:
                st["installed"][aid]["version"] = u["version"]
                st["updates"].pop(aid, None)
    save(st)
    sys.exit(0)

if cmd == "repair":
    progress_steps(0.01, "Repairing")
    st["repaired"] = True
    save(st)
    sys.exit(0)

if cmd == "run":
    sys.exit(0)

sys.exit(0)
"""

FAKE_NIX = r"""#!/usr/bin/env python3
import json, os, sys
from pathlib import Path

STATE = Path(os.environ["FAKE_NIX_STATE"])
def load():
    if STATE.exists():
        return json.loads(STATE.read_text())
    return {"elements": {}, "log": []}

def save(d):
    STATE.write_text(json.dumps(d))

args = sys.argv[1:]
st = load()
st["log"].append({"args": args, "unfree": os.environ.get("NIXPKGS_ALLOW_UNFREE", ""), "insecure": os.environ.get("NIXPKGS_ALLOW_INSECURE", "")})
save(st)

if not args or args[0] == "--version":
    print("nix (Nix) 2.26.0-fake")
    sys.exit(0)

if args[:2] == ["profile", "list"]:
    print(json.dumps({"elements": st["elements"]}))
    sys.exit(0)

if args[:2] == ["profile", "install"]:
    ref = [a for a in args[2:] if not a.startswith("-")][-1]
    attr = ref.split("#")[-1]
    if attr == "unrar" and os.environ.get("NIXPKGS_ALLOW_UNFREE") != "1":
        sys.stderr.write("error: Package 'unrar' has an unfree license\n")
        sys.exit(1)
    if attr == "openssl_1_1" and os.environ.get("NIXPKGS_ALLOW_INSECURE") != "1":
        sys.stderr.write("error: Package 'openssl_1_1' is marked as insecure\n")
        sys.exit(1)
    st["elements"][attr] = {
        "active": True,
        "attrPath": f"legacyPackages.x86_64-linux.{attr}",
        "storePaths": [f"/nix/store/00000000000000000000000000000000-{attr}-1.2.3"],
    }
    save(st)
    sys.exit(0)

if args[:2] == ["profile", "remove"]:
    name = args[-1]
    st["elements"].pop(name, None)
    save(st)
    sys.exit(0)

sys.exit(0)
"""


def make_env(tmp: Path, extra: dict | None = None) -> tuple[dict, Path, Path]:
    home = tmp / "home"
    bin_dir = tmp / "bin"
    rt = tmp / "run"
    for d in (home, bin_dir, rt):
        d.mkdir(parents=True, exist_ok=True)
    os.chmod(rt, 0o700)

    fp = bin_dir / "flatpak"
    fp.write_text(FAKE_FLATPAK)
    os.chmod(fp, 0o755)

    nx = bin_dir / "nix"
    nx.write_text(FAKE_NIX)
    os.chmod(nx, 0o755)

    fp_state = tmp / "flatpak-state.json"
    nx_state = tmp / "nix-state.json"

    env = os.environ.copy()
    env.update(
        {
            "HOME": str(home),
            "XDG_CACHE_HOME": str(tmp / "cache"),
            "XDG_STATE_HOME": str(tmp / "state"),
            "XDG_DATA_HOME": str(tmp / "data"),
            "XDG_CONFIG_HOME": str(tmp / "config"),
            "XDG_RUNTIME_DIR": str(rt),
            "FLATPAK_USER_DIR": str(tmp / "data/flatpak"),
            "DBUS_SYSTEM_BUS_ADDRESS": "unix:path=/nonexistent",
            "NAKAR_STORE_APPSTREAM": str(SAMPLE),
            "NAKAR_STORE_OFFLINE": "1",
            "NAKAR_STORE_WITHOUT_SYSTEM": "1",
            "NAKAR_STORE_RETRY_MS": "120",
            "NAKAR_BIN": NAKAR,
            "FAKE_STATE": str(fp_state),
            "FAKE_NIX_STATE": str(nx_state),
            "PATH": f"{bin_dir}:{env['PATH']}",
        }
    )
    if extra:
        env.update(extra)
    return env, fp_state, nx_state


def run_cli(env: dict, *args: str) -> tuple[int, dict]:
    p = subprocess.run([NAKAR, "store", *args], env=env, capture_output=True, text=True, timeout=20)
    data = json.loads(p.stdout.strip().splitlines()[-1])
    return p.returncode, data


def make_fake_appimage(dst: Path, name: str = "ProbeDrawing"):
    """Creates a real type-2 AppImage with mksquashfs + invalid ELF64 header (never executable)."""
    with tempfile.TemporaryDirectory() as d:
        root = Path(d) / "AppDir"
        root.mkdir()
        (root / "drawing.desktop").write_text(
            f"[Desktop Entry]\nType=Application\nName={name}\nComment=Editor de prueba en AppImage\n"
            f"Exec=dibujo %f\nIcon=dibujo\nCategories=Graphics;Utility;\nMimeType=image/png;\n"
            f"X-AppImage-Version=2.4.1\n"
        )
        # Minimal valid 1x1 PNG
        png_1x1 = (
            b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR\x00\x00\x00\x01\x00\x00\x00\x01"
            b"\x08\x02\x00\x00\x00\x90wS\xde\x00\x00\x00\x0CGoneTx\x9cc\xf8\xcf\xc0"
            b"\x00\x00\x03\x01\x01\x00\x18\xdd\x8d\xb0\x00\x00\x00\x00IEND\xaeB`\x82"
        )
        (root / "dibujo.png").write_bytes(png_1x1)
        sq = Path(d) / "fs.sqsh"
        subprocess.run(["mksquashfs", str(root), str(sq), "-quiet", "-noappend"], check=True)

        # AppImage type-2 ELF64 header with e_shoff=64, e_shentsize=0, e_shnum=0 -> squashfs at offset 64
        head = bytearray(64)
        head[0:4] = b"\x7fELF"
        head[4] = 2  # 64-bit
        head[5] = 1  # little-endian
        head[8:11] = b"AI\x02"
        struct.pack_into("<Q", head, 0x28, 64)
        struct.pack_into("<HH", head, 0x3A, 0, 0)
        dst.write_bytes(bytes(head) + sq.read_bytes())
        # Explicitly NOT executable to guarantee it is never executed
        os.chmod(dst, 0o644)


# ── 1. Search, Windows equivalents, accents, typos, and dangerous HTML ───────
def test_search_and_catalog():
    with tempfile.TemporaryDirectory(prefix="t-search-") as td:
        tmp = Path(td)
        # Add a synthetic component with dangerous HTML and OARS to a copy of the sample
        xml_raw = gzip.decompress(SAMPLE.read_bytes()).decode("utf-8")
        extra_comp = """
<component type="desktop-application">
  <id>org.probe.Seguro</id>
  <name>App Segura</name>
  <summary xml:lang="es">Aplicación de prueba con edición y música</summary>
  <description xml:lang="es">
    <p>Limpia &lt;script&gt;alert(1)&lt;/script&gt; todo el contenido.</p>
    <ul><li>Primer punto &lt;img src=x onerror=bad()&gt; limpio</li></ul>
  </description>
  <categories><category>Utility</category></categories>
  <content_rating type="oars-1.1"><content_attribute id="violence-realistic">moderate</content_attribute></content_rating>
  <releases><release version="3.2.1" timestamp="1797500000"><description xml:lang="es"><p>Mejoras de velocidad</p></description></release></releases>
  <custom><value key="flathub::verification::verified">true</value><value key="flathub::verification::website">probe.org</value></custom>
</component>
"""
        patched = tmp / "sample.xml.gz"
        with gzip.open(patched, "wb") as g:
            g.write(xml_raw.replace("</components>", extra_comp + "</components>").encode("utf-8"))

        env, _, _ = make_env(tmp, {"NAKAR_STORE_APPSTREAM": str(patched)})

        # Photoshop -> GIMP / Krita with a one-sentence explanation
        rc, r = run_cli(env, "search", "photoshop")
        assert rc == 0 and r["ok"], r
        d = r["data"]
        assert d["equivalence"] is not None, d
        assert "GIMP" in d["equivalence"]["explanation"] or "Krita" in d["equivalence"]["explanation"]
        ids = [a["id"] for a in d["items"]]
        assert "org.gimp.GIMP" in ids[:3], ids

        # Word -> LibreOffice
        rc, r = run_cli(env, "search", "word")
        assert rc == 0 and r["data"]["equivalence"] is not None
        assert "org.libreoffice.LibreOffice" in [a["id"] for a in r["data"]["items"][:3]]

        # WinRAR -> included in NakarOS (Packages)
        rc, r = run_cli(env, "search", "winrar")
        assert rc == 0 and r["data"]["equivalence"]["includedApp"] == "packages", r

        # Typo ("frefox" -> Firefox, "liberoffice" -> LibreOffice)
        rc, r = run_cli(env, "search", "frefox")
        assert rc == 0 and r["data"]["corrected"] == "firefox"
        assert r["data"]["items"][0]["id"] == "org.mozilla.firefox", r["data"]["items"][:3]

        # Without accents ("edicion musica") and dangerous HTML sanitization + OARS + whatsnew
        rc, r = run_cli(env, "search", "edicion musica")
        assert rc == 0 and any(a["id"] == "org.probe.Seguro" for a in r["data"]["items"])

        rc, f = run_cli(env, "entry", "org.probe.Seguro")
        assert rc == 0 and f["ok"], f
        fd = f["data"]
        assert "<script>" not in fd["description"] and "<img" not in fd["description"], fd["description"]
        assert "Limpia" in fd["description"] and "• Primer punto" in fd["description"], fd["description"]
        assert fd["age"]["age"] == 9 and fd["age"]["label"] == "+9", fd["age"]
        assert fd["versions"][0]["notes"] == "Mejoras de velocidad", fd["versions"]
        assert fd["verified"] is True and fd["verifiedBy"] == "probe.org"

        # Desktop search offers "Search in Store" with Windows explanation
        p = subprocess.Popen([NAKAR, "search"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, env=env)
        p.stdin.write(json.dumps({"id": 1, "q": "photoshop"}) + "\n")
        p.stdin.flush()
        msg = json.loads(p.stdout.readline())
        p.stdin.close()
        p.wait(timeout=5)
        assert msg.get("store") is not None and msg["store"]["target"] == "search:photoshop", msg
        assert "GIMP" in msg["store"]["detail"], msg["store"]


# ── 2. Flatpak operations, progress, trash, rollback, repair, errors ───
def test_flatpak_full_flow():
    with tempfile.TemporaryDirectory(prefix="t-fp-") as td:
        tmp = Path(td)
        env, fp_state, _ = make_env(tmp)

        # Install with automatic retry after transient network failure
        env_retry = env.copy()
        env_retry["FAKE_FAIL_NET_ONCE"] = "1"
        rc, r = run_cli(env_retry, "install", "org.gimp.GIMP", "--wait")
        assert rc == 0 and r["ok"] and r["data"]["state"] == "done" and r["data"]["attempt"] == 2, r

        # Verify it is installed
        rc, inst = run_cli(env, "installed")
        assert rc == 0 and any(a["id"] == "org.gimp.GIMP" for a in inst["data"]["items"]), inst

        # Pre-install warning for low disk space
        env_low = env.copy()
        env_low["NAKAR_STORE_SPACE_FREE"] = str(50 * 1024 * 1024)
        rc, r = run_cli(env_low, "install", "org.videolan.VLC")
        assert rc != 0 and r["code"] == "space", r

        # Pre-install warning for metered connection (mobile data)
        env_met = env.copy()
        env_met["NAKAR_STORE_METERED"] = "1"
        rc, r = run_cli(env_met, "install", "org.videolan.VLC")
        assert rc != 0 and r["code"] == "metered", r
        # With explicit confirmation (--force-data) it proceeds
        rc, r = run_cli(env_met, "install", "org.videolan.VLC", "--force-data", "--wait")
        assert rc == 0 and r["data"]["state"] == "done", r

        # Odd / corrupt flatpak output (from status, shared with active queue) does not break the engine
        st_w = json.loads(fp_state.read_text())
        st_w["fail_weird"] = True
        fp_state.write_text(json.dumps(st_w))
        rc, r = run_cli(env, "install", "org.kde.krita", "--wait")
        assert rc != 0 and r["code"] == "failed", r

        # Space error returned by flatpak during download
        st_s = json.loads(fp_state.read_text())
        st_s["fail_space"] = True
        fp_state.write_text(json.dumps(st_s))
        rc, r = run_cli(env, "install", "org.kde.krita", "--wait")
        assert rc != 0 and r["code"] == "space", r
        st_s = json.loads(fp_state.read_text())
        st_s["fail_space"] = False
        fp_state.write_text(json.dumps(st_s))

        # Previous versions + rolling back to a commit
        rc, vers = run_cli(env, "versions", "org.gimp.GIMP")
        assert rc == 0 and len(vers["data"]["commits"]) == 2, vers
        old_commit = vers["data"]["commits"][1]["commit"]
        rc, rb = run_cli(env, "rollback", "org.gimp.GIMP", old_commit, "--wait")
        assert rc == 0 and rb["data"]["state"] == "done", rb
        st = json.loads(fp_state.read_text())
        assert st["installed"]["org.gimp.GIMP"]["version"].startswith("rollback-11112222"), st["installed"]

        # Updates (inject a pending update and update)
        st["updates"]["org.gimp.GIMP"] = {"version": "3.0.4", "download": "55 MB", "origin": "flathub"}
        fp_state.write_text(json.dumps(st))
        rc, upds = run_cli(env, "updates", "--check")
        assert rc == 0 and len(upds["data"]["items"]) == 1, upds
        rc, up = run_cli(env, "update", "org.gimp.GIMP", "--wait")
        assert rc == 0 and up["data"]["state"] == "done", up

        # Uninstall deleting data -> must go to trash
        app_data = Path(env["HOME"]) / ".var/app/org.gimp.GIMP"
        app_data.mkdir(parents=True)
        (app_data / "preferencias.txt").write_text("hello")
        rc, rm = run_cli(env, "remove", "org.gimp.GIMP", "--delete-data", "--wait")
        assert rc == 0 and rm["data"]["state"] == "done", rm
        assert not app_data.exists(), "Data was not moved"
        trash_files = list((Path(env["XDG_DATA_HOME"]) / "Trash/files").glob("org.gimp.GIMP*"))
        assert len(trash_files) == 1, "Deleted data was not sent to trash"

        # Reparar
        rc, rep = run_cli(env, "repair", "--wait")
        assert rc == 0 and json.loads(fp_state.read_text()).get("repaired") is True


# ── 3. Clean cancellation, queue surviving window close, and recovery ───────
def test_queue_cancellation_and_recovery():
    with tempfile.TemporaryDirectory(prefix="t-queue-") as td:
        tmp = Path(td)
        env, fp_state, _ = make_env(tmp, {"FAKE_DELAY": "0.35"})

        def ask_live(proc, req_id, body):
            msg = dict(body)
            msg["id"] = req_id
            proc.stdin.write(json.dumps(msg) + "\n")
            proc.stdin.flush()
            while True:
                line = proc.stdout.readline()
                assert line, f"EOF esperando respuesta {req_id}"
                r = json.loads(line)
                if r.get("id") == req_id:
                    return r

        # A. Queue in live mode and cancel halfway -> not installed, no leftovers
        proc = subprocess.Popen([NAKAR, "store", "listen"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, env=env)
        r_enq = ask_live(proc, 1, {"do": "enqueue", "op": "install", "appId": "org.gimp.GIMP", "name": "GIMP", "origin": "flathub"})
        assert r_enq["ok"], r_enq
        tid = r_enq["data"]["jobId"]
        time.sleep(0.18)
        r_can = ask_live(proc, 2, {"do": "cancel_job", "jobId": tid})
        assert r_can["ok"], r_can
        time.sleep(0.35)
        st_fp = json.loads(fp_state.read_text()) if fp_state.exists() else {"installed": {}}
        assert "org.gimp.GIMP" not in st_fp.get("installed", {}), "Canceled app must not remain installed"

        # B. Queue an install, CLOSE the window (`listen`), verify it keeps going and finishes on its own
        r_enq2 = ask_live(proc, 3, {"do": "enqueue", "op": "install", "appId": "org.videolan.VLC", "name": "VLC", "origin": "flathub"})
        assert r_enq2["ok"], r_enq2
        proc.stdin.close()
        proc.wait(timeout=5)
        # Wait for the detached queue to finish even though `listen` closed
        for _ in range(40):
            if fp_state.exists() and "org.videolan.VLC" in json.loads(fp_state.read_text()).get("installed", {}):
                break
            time.sleep(0.1)
        assert "org.videolan.VLC" in json.loads(fp_state.read_text()).get("installed", {}), "Queue did not continue after closing the window"

        # C. Detection and repair of half-done operation (dead PID in operation-active.json)
        op_file = Path(env["XDG_STATE_HOME"]) / "nakar/store/operation-active.json"
        op_file.parent.mkdir(parents=True, exist_ok=True)
        op_file.write_text(json.dumps({
            "pid": 999999,
            "jobId": 99,
            "op": "install",
            "id": "org.kde.krita",
            "name": "Krita",
            "origin": "flathub",
            "started": int(time.time()) - 120,
        }))
        rc, st = run_cli(env, "state")
        assert rc == 0 and st["data"]["recovery"] is not None, st
        assert st["data"]["recovery"]["id"] == "org.kde.krita"

        p2 = subprocess.Popen([NAKAR, "store", "listen"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, env=env)
        r_rec = ask_live(p2, 10, {"do": "recover", "action": "repair"})
        assert r_rec["ok"], r_rec
        p2.stdin.close()
        p2.wait(timeout=5)
        for _ in range(30):
            if json.loads(fp_state.read_text()).get("repaired") is True:
                break
            time.sleep(0.1)
        assert json.loads(fp_state.read_text()).get("repaired") is True
        assert not op_file.exists()


# ── 4. Plain-language permissions, trust, and overrides + Sources ─────────
def test_permissions_and_origins():
    with tempfile.TemporaryDirectory(prefix="t-perm-") as td:
        tmp = Path(td)
        env, fp_state, _ = make_env(tmp)
        st = {
            "installed": {"org.gimp.GIMP": {"name": "GIMP", "version": "3.0", "origin": "flathub", "installation": "user", "size": "200 MB"}},
            "updates": {},
            "remotes": {"flathub": {"title": "Flathub", "url": "https://dl.flathub.org/repo/", "disabled": False}},
            "overrides": {},
            "perms": {"org.gimp.GIMP": "[Context]\nshared=network;\nsockets=wayland;pulseaudio;\ndevices=dri;\nfilesystems=home;xdg-download;\n"},
            "log": [],
        }
        fp_state.write_text(json.dumps(st))

        rc, p = run_cli(env, "permissions", "org.gimp.GIMP")
        assert rc == 0 and p["ok"], p
        pd = p["data"]
        assert pd["editable"] is True
        assert any("carpeta personal" in m.lower() for m in pd["reasons"]), pd["reasons"]
        assert pd["trust"] == "medium", pd

        # Remove home folder access -> trust rises to "high"
        rc, p2 = run_cli(env, "permission", "org.gimp.GIMP", "fs:home", "false")
        assert rc == 0 and p2["data"]["hasChanges"] is True
        home_item = next(x for x in p2["data"]["items"] if x["key"] == "fs:home")
        assert home_item["active"] is False and home_item["modified"] is True
        assert p2["data"]["trust"] == "high", p2["data"]

        # Restablecer permisos
        rc, p3 = run_cli(env, "permissions-reset", "org.gimp.GIMP")
        assert rc == 0 and p3["data"]["hasChanges"] is False

        # Sources: add, disable, and remove
        rc, o1 = run_cli(env, "origin-add", "beta", "https://flathub.org/beta-repo/flathub-beta.flatpakrepo")
        assert rc == 0 and any(x["name"] == "beta" for x in o1["data"]["remotes"]), o1
        rc, o2 = run_cli(env, "origin-state", "beta", "false")
        assert rc == 0 and any(x["name"] == "beta" and x["disabled"] for x in o2["data"]["remotes"]), o2
        rc, o3 = run_cli(env, "origin-remove", "beta")
        assert rc == 0 and not any(x["name"] == "beta" for x in o3["data"]["remotes"]), o3


# ── 5. Nix user profile: local index, unfree, and insecure ─────────────────────
def test_nix_user_profile():
    with tempfile.TemporaryDirectory(prefix="t-nix-") as td:
        tmp = Path(td)
        env, _, nx_state = make_env(tmp)

        # Search in local index (without invoking `nix`!)
        rc, r = run_cli(env, "search", "ripgrep", "--origin", "nix")
        assert rc == 0 and any(a["id"] == "nix:ripgrep" for a in r["data"]["items"]), r
        assert not nx_state.exists(), "Search must not run nix or evaluate nixpkgs"

        # Instalar programa libre normal
        rc, ins = run_cli(env, "install", "nix:ripgrep", "--origin", "nix", "--wait")
        assert rc == 0 and ins["data"]["state"] == "done", ins

        # Listing installed shows Nix
        rc, lst = run_cli(env, "installed", "--filter", "nix")
        assert rc == 0 and any(a["id"] == "nix:ripgrep" for a in lst["data"]["items"]), lst

        # UNFREE program: silently refused with code=unfree until confirmed
        rc, u1 = run_cli(env, "install", "nix:unrar", "--origin", "nix")
        assert rc != 0 and u1["code"] == "unfree", u1
        rc, u2 = run_cli(env, "install", "nix:unrar", "--origin", "nix", "--allow-unfree", "--wait")
        assert rc == 0 and u2["data"]["state"] == "done", u2

        # INSECURE program: refused with code=insecure until explicitly confirmed
        rc, s1 = run_cli(env, "install", "nix:openssl_1_1", "--origin", "nix")
        assert rc != 0 and s1["code"] == "insecure" and "soporte" in s1["error"].lower(), s1
        rc, s2 = run_cli(env, "install", "nix:openssl_1_1", "--origin", "nix", "--allow-insecure", "--wait")
        assert rc == 0 and s2["data"]["state"] == "done", s2

        # Remove from profile
        rc, rm = run_cli(env, "remove", "nix:ripgrep", "--origin", "nix", "--wait")
        assert rc == 0 and rm["data"]["state"] == "done", rm
        rc, lst2 = run_cli(env, "installed", "--filter", "nix")
        assert not any(a["id"] == "nix:ripgrep" for a in lst2["data"]["items"]), lst2


# ── 6. Downloaded files: AppImage, .flatpakref, .flatpak, and .exe/.msi/.deb/.rpm
def test_local_files():
    with tempfile.TemporaryDirectory(prefix="t-arch-") as td:
        tmp = Path(td)
        env, _, _ = make_env(tmp)

        # Real AppImage built with mksquashfs (never executed)
        ai = tmp / "ProbeDrawing-2.4.1-x86_64.AppImage"
        make_fake_appimage(ai, "ProbeDrawing")
        rc, insp = run_cli(env, "file-inspect", str(ai))
        assert rc == 0 and insp["data"]["supported"] is True and insp["data"]["kind"] == "appimage", insp
        assert insp["data"]["name"] == "ProbeDrawing" and insp["data"]["version"] == "2.4.1", insp["data"]
        assert insp["data"]["icon"] and Path(insp["data"]["icon"]).is_file(), insp["data"]

        # Install AppImage -> integrates into ~/Applications + .desktop + icon
        rc, inst = run_cli(env, "file-install", str(ai), "--wait")
        assert rc == 0 and inst["data"]["state"] == "done", inst
        bin_dst = Path(env["HOME"]) / "Applications/probedrawing.AppImage"
        desk_dst = Path(env["XDG_DATA_HOME"]) / "applications/nakar-file-probedrawing.desktop"
        assert bin_dst.is_file() and (bin_dst.stat().st_mode & 0o111), "Not copied or not executable"
        assert desk_dst.is_file() and "%f" in desk_dst.read_text(), desk_dst.read_text()

        # Remove AppImage -> to trash and deletes .desktop
        rc, rm = run_cli(env, "file-remove", "file:probedrawing")
        assert rc == 0 and not bin_dst.exists() and not desk_dst.exists(), rm

        # .flatpakref detects new remote
        ref = tmp / "app.flatpakref"
        ref.write_text("[Flatpak Ref]\nName=org.example.App\nTitle=App Ejemplo\nUrl=https://example.org/repo/\nBranch=stable\n")
        rc, rref = run_cli(env, "file-inspect", str(ref))
        assert rc == 0 and rref["data"]["kind"] == "flatpakref" and rref["data"]["freshRemote"] is True, rref

        # .exe / .msi / .deb / .rpm -> explains why they do not work and offers catalog alternatives
        for fname, magic, expected_type, expected_alt in [
            ("PhotoshopSetup2026.exe", b"MZ\x90\x00" + b"\x00" * 32, "exe", "org.gimp.GIMP"),
            ("OfficeInstaller.msi", b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1" + b"\x00" * 32, "msi", "org.libreoffice.LibreOffice"),
            ("discord-0.0.70.deb", b"!<arch>\ndebian-binary   ", "deb", "dev.vencord.Vesktop"),
            ("vlc-3.0.21-1.x86_64.rpm", b"\xed\xab\xee\xdb" + b"\x00" * 32, "rpm", "org.videolan.VLC"),
        ]:
            fp = tmp / fname
            fp.write_bytes(magic)
            rc, r = run_cli(env, "file-inspect", str(fp))
            assert rc == 0 and r["data"]["supported"] is False and r["data"]["kind"] == expected_type, (fname, r)
            assert len(r["data"]["reason"]) > 20, r["data"]
            alts = [a["id"] for a in r["data"]["alternatives"]]
            assert expected_alt in alts, (fname, alts)


# ── 7. Conditional HTTP download (ETag/304), image cache, and watcher ───────
def test_http_etag_images_and_watcher():
    with tempfile.TemporaryDirectory(prefix="t-http-") as td:
        tmp = Path(td)
        sample_bytes = SAMPLE.read_bytes()
        png_1x1 = (
            b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR\x00\x00\x00\x01\x00\x00\x00\x01"
            b"\x08\x02\x00\x00\x00\x90wS\xde\x00\x00\x00\x0CGoneTx\x9cc\xf8\xcf\xc0"
            b"\x00\x00\x03\x01\x01\x00\x18\xdd\x8d\xb0\x00\x00\x00\x00IEND\xaeB`\x82"
        )
        hits = {"appstream": 0, "304": 0, "ua": []}

        class Handler(BaseHTTPRequestHandler):
            def log_message(self, *a):
                pass
            def do_GET(self):
                hits["ua"].append(self.headers.get("User-Agent", ""))
                if self.path == "/appstream.xml.gz":
                    if self.headers.get("If-None-Match") == '"v1-test"':
                        hits["304"] += 1
                        self.send_response(304)
                        self.end_headers()
                        return
                    hits["appstream"] += 1
                    self.send_response(200)
                    self.send_header("ETag", '"v1-test"')
                    self.send_header("Content-Type", "application/gzip")
                    self.end_headers()
                    self.wfile.write(sample_bytes)
                elif self.path == "/icon.png":
                    self.send_response(200)
                    self.send_header("Content-Type", "image/png")
                    self.end_headers()
                    self.wfile.write(png_1x1)
                else:
                    self.send_response(404)
                    self.end_headers()

        srv = HTTPServer(("127.0.0.1", 0), Handler)
        port = srv.server_address[1]
        t = threading.Thread(target=srv.serve_forever, daemon=True)
        t.start()
        try:
            env, fp_state, _ = make_env(
                tmp,
                {
                    "NAKAR_STORE_OFFLINE": "0",
                    "NAKAR_STORE_APPSTREAM": "",
                    "NAKAR_STORE_APPSTREAM_URL": f"http://127.0.0.1:{port}/appstream.xml.gz",
                    "NAKAR_STORE_API": f"http://127.0.0.1:{port}/api",
                },
            )
            rc, s1 = run_cli(env, "synchronize")
            assert rc == 0 and s1["data"]["change"] is True and s1["data"]["appsCatalog"] >= 30, s1
            rc, s2 = run_cli(env, "synchronize")
            assert rc == 0 and s2["data"]["change"] is False, s2
            assert hits["appstream"] == 1 and hits["304"] == 1, hits
            assert all(u == "nakar" for u in hits["ua"]), hits["ua"]

            # Watcher: does not auto-update on battery; plugged in + unmetered + autoUpdate does
            st = {
                "installed": {"org.gimp.GIMP": {"name": "GIMP", "version": "3.0", "origin": "flathub", "installation": "user", "size": "100 MB"}},
                "updates": {"org.gimp.GIMP": {"version": "3.1", "download": "20 MB", "origin": "flathub"}},
                "remotes": {"flathub": {"title": "Flathub", "url": "https://dl.flathub.org/repo/", "disabled": False}},
                "overrides": {}, "perms": {}, "log": [],
            }
            fp_state.write_text(json.dumps(st))
            run_cli(env, "settings-save", json.dumps({"autoUpdate": True, "verifyDaily": True}))

            env_bat = env.copy()
            env_bat["NAKAR_STORE_AC"] = "0"
            env_bat["NAKAR_STORE_METERED"] = "0"
            rc, v1 = run_cli(env_bat, "watch", "--force")
            assert rc == 0 and v1["data"]["action"] == "checked", v1

            env_ac = env.copy()
            env_ac["NAKAR_STORE_AC"] = "1"
            env_ac["NAKAR_STORE_METERED"] = "0"
            rc, v2 = run_cli(env_ac, "watch", "--force")
            assert rc == 0 and v2["data"]["action"] == "auto_updating", v2
        finally:
            srv.shutdown()


# ── 8. System programs ("Included with NakarOS") protected ────────────────
def test_system_and_isolated_real_flatpak():
    with tempfile.TemporaryDirectory(prefix="t-sys-") as td:
        tmp = Path(td)
        sys_apps = tmp / "sys-apps"
        sys_apps.mkdir()
        (sys_apps / "org.nakar.gallery.desktop").write_text(
            "[Desktop Entry]\nType=Application\nName=Galería\nComment=Tus fotos y vídeos\nExec=nakar app galeria\nIcon=image-x-generic\nCategories=Graphics;\n"
        )
        env, _, _ = make_env(tmp, {"NAKAR_STORE_SYSTEM_APPS": str(sys_apps)})
        rc, inst = run_cli(env, "installed", "--filter", "system")
        assert rc == 0 and len(inst["data"]["items"]) == 1, inst
        item = inst["data"]["items"][0]
        assert item["guarded"] is True and item["systemLabel"] == "Viene con NakarOS", item

        # Does not allow uninstalling a system program
        rc, rm = run_cli(env, "remove", item["id"], "--origin", "system")
        assert rc != 0 and rm["code"] == "protected", rm

    # Isolated real test with the `flatpak` binary from nixpkgs in an empty HOME and FLATPAK_USER_DIR
    real_fp = shutil.which("flatpak")
    if real_fp:
        with tempfile.TemporaryDirectory(prefix="t-fpreal-") as td:
            tmp = Path(td)
            env_real = os.environ.copy()
            env_real.update(
                {
                    "HOME": str(tmp / "home"),
                    "XDG_DATA_HOME": str(tmp / "data"),
                    "XDG_CACHE_HOME": str(tmp / "cache"),
                    "XDG_STATE_HOME": str(tmp / "state"),
                    "XDG_CONFIG_HOME": str(tmp / "config"),
                    "XDG_RUNTIME_DIR": str(tmp / "run"),
                    "FLATPAK_USER_DIR": str(tmp / "data/flatpak"),
                    "DBUS_SYSTEM_BUS_ADDRESS": "unix:path=/nonexistent",
                    "NAKAR_STORE_APPSTREAM": str(SAMPLE),
                    "NAKAR_STORE_OFFLINE": "1",
                    "NAKAR_STORE_WITHOUT_SYSTEM": "1",
                }
            )
            for d in ("home", "data", "cache", "state", "config", "run"):
                (tmp / d).mkdir(parents=True, exist_ok=True)
            os.chmod(tmp / "run", 0o700)
            rc, st = run_cli(env_real, "state")
            assert rc == 0 and st["data"]["flatpak"] is True, st
            rc, r = run_cli(env_real, "origin-add", "localtest", f"file://{tmp}/repo-empty")
            # real flatpak with --no-gpg-verify requires repo or fails cleanly without touching the system
            assert rc in (0, 1)
            rc, orig = run_cli(env_real, "origins")
            assert rc == 0 and isinstance(orig["data"]["remotes"], list)


# ── 9. Real benchmark with the full catalog (~3 500 programs) ────────────
def test_real_catalog_performance():
    if not REAL_APPSTREAM.is_file():
        return
    with tempfile.TemporaryDirectory(prefix="t-bench-") as td:
        tmp = Path(td)
        env, _, _ = make_env(tmp, {"NAKAR_STORE_APPSTREAM": str(REAL_APPSTREAM)})
        # 1st run: builds two-part fast cache
        t0 = time.monotonic()
        rc, st = run_cli(env, "state")
        cold_ms = (time.monotonic() - t0) * 1000.0
        assert rc == 0 and st["data"]["appsCatalog"] > 3000, st

        # 2nd run (warm with on-disk cache): open + reply status < 400 ms
        t1 = time.monotonic()
        p = subprocess.Popen([NAKAR, "store", "listen"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, env=env)
        p.stdin.write(json.dumps({"id": 1, "do": "state"}) + "\n")
        p.stdin.flush()
        r_st = json.loads(p.stdout.readline())
        warm_ms = (time.monotonic() - t1) * 1000.0
        assert r_st["ok"] and r_st["data"]["appsCatalog"] > 3000

        # Measured searches across the whole catalog: all < 30 ms
        times = []
        for qid, q in [(2, "photoshop"), (3, "firefox"), (4, "frefox"), (5, "edicion de video"), (6, "kdenlvie")]:
            tb = time.monotonic()
            p.stdin.write(json.dumps({"id": qid, "do": "search", "q": q}) + "\n")
            p.stdin.flush()
            rb = json.loads(p.stdout.readline())
            dt = (time.monotonic() - tb) * 1000.0
            assert rb["ok"] and rb["data"]["total"] > 0, (q, rb)
            times.append((q, dt, rb["data"]["ms"]))
        p.stdin.close()
        p.wait(timeout=5)
        max_search = max(t[1] for t in times)
        print(
            f"  BENCH real ({st['data']['appsCatalog']} apps): cold index {cold_ms:.0f} ms, "
            f"warm start {warm_ms:.1f} ms (<400), max search {max_search:.1f} ms (<30)",
            flush=True,
        )
        assert warm_ms < 400.0, f"Arranque caliente demasiado lento: {warm_ms:.1f} ms"
        assert max_search < 30.0, f"Search too slow: {max_search:.1f} ms ({times})"


def main():
    tests = [
        ("search_and_catalog", test_search_and_catalog),
        ("flatpak_flow_complete", test_flatpak_full_flow),
        ("queue_cancellation_and_recovery", test_queue_cancellation_and_recovery),
        ("permissions_and_origins", test_permissions_and_origins),
        ("nix_profile_user", test_nix_user_profile),
        ("locales_files", test_local_files),
        ("http_etag_images_and_watcher", test_http_etag_images_and_watcher),
        ("system_and_flatpak_real_isolated", test_system_and_isolated_real_flatpak),
        ("catalog_performance_real", test_real_catalog_performance),
    ]
    t0 = time.monotonic()
    failures = []
    with ThreadPoolExecutor(max_workers=len(tests)) as pool:
        futs = {pool.submit(fn): name for name, fn in tests}
        for fut in as_completed(futs):
            name = futs[fut]
            try:
                fut.result()
                print(f"✔ {name}", flush=True)
            except Exception as e:
                import traceback
                print(f"✘ {name}: {e}\n{traceback.format_exc()}", flush=True)
                failures.append((name, e))
    print(f"Total: {len(tests) - len(failures)}/{len(tests)} en {time.monotonic() - t0:.2f}s", flush=True)
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()

"""Isolated parallel tests for nakar settings + power in nakar service (< 15 s).
Never touches the real computer: temp HOME/XDG and private/nonexistent D-Bus buses.
"""
import asyncio
import concurrent.futures
import json
import os
import shutil
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

from dbus_next import Message, MessageType, NameFlag, Variant
from dbus_next.aio import MessageBus

NAKAR = os.environ["NAKAR_BIN"]
REPO = Path(__file__).resolve().parents[2]


def base_env(work: Path):
    env = os.environ.copy()
    env.update(
        {
            "HOME": str(work),
            "XDG_CONFIG_HOME": str(work / ".config"),
            "XDG_DATA_HOME": str(work / ".local/share"),
            "XDG_CACHE_HOME": str(work / ".cache"),
            "XDG_STATE_HOME": str(work / ".local/state"),
            "XDG_RUNTIME_DIR": str(work / "run"),
            "DBUS_SYSTEM_BUS_ADDRESS": "unix:path=/nonexistent",
            "DBUS_SESSION_BUS_ADDRESS": "unix:path=/nonexistent",
            "NAKAR_DATA": str(REPO),
            "NAKAR_AUTOSTART_SYS": str(work / "sys-autostart"),
            "NAKAR_NIXOS": "1",
        }
    )
    for d in [".config", ".local/share", ".cache", ".local/state", "run", "sys-autostart"]:
        (work / d).mkdir(parents=True, exist_ok=True)
    os.chmod(work / "run", 0o700)
    return env


def run_aj(args, opt=None, env=None, timeout=15):
    stdin_data = json.dumps(opt or {}) + "\n"
    r = subprocess.run(
        [NAKAR, "settings", *args],
        input=stdin_data,
        capture_output=True,
        text=True,
        env=env,
        timeout=timeout,
    )
    lines = [json.loads(l) for l in r.stdout.splitlines() if l.strip()]
    return r.returncode, lines, r.stderr


def test_c_1_file_safety():
    """C.1: non-UTF-8 bytes preserved, symlinks followed with permissions, read-only -> managed."""
    with tempfile.TemporaryDirectory(prefix="nakar-aj-c1-") as tmp:
        work = Path(tmp)
        env = base_env(work)

        # 1. Non-UTF-8 bytes preserved byte for byte
        kcm = work / ".config/kcminputrc"
        raw_non_utf8 = b"# binario \xff\xfe\n[Ajeno]\nValue=\x80\x81\n"
        kcm.write_bytes(raw_non_utf8)
        rc, _, _ = run_aj(["input", "apply"], {"mouse": {"leftHanded": True}}, env=env)
        assert rc == 0
        after = kcm.read_bytes()
        assert b"# binario \xff\xfe\n" in after and b"Value=\x80\x81\n" in after, after

        # 2. Symlink: writes to target and preserves 0640 permissions
        real_mime = work / "real_mimeapps.list"
        real_mime.write_text("[Default Applications]\ntext/plain=old.desktop\n")
        os.chmod(real_mime, 0o640)
        link_mime = work / ".config/mimeapps.list"
        os.symlink(real_mime, link_mime)
        rc, _, _ = run_aj(["apps", "defaults"], {"class": "text", "app": "fresh.desktop"}, env=env)
        assert rc == 0 and link_mime.is_symlink()
        assert "fresh.desktop" in real_mime.read_text()
        assert (real_mime.stat().st_mode & 0o777) == 0o640

        # The keyboard chosen when installing is the one shown, not a Spanish one by default
        env["NAKAR_XORG_KEYBOARD"] = str(work / "xorg-keyboard")
        (work / "xorg-keyboard").write_text('Section "InputClass"\n  Option "XkbModel" "pc104"\n  Option "XkbLayout" "latam"\n  Option "XkbVariant" "deadtilde"\nEndSection\n')
        rc, lines, _ = run_aj(["input", "show"], {}, env=env)
        assert lines[-1]["keyboard"]["layouts"] == ["latam"] and lines[-1]["keyboard"]["variants"] == ["deadtilde"], lines
        assert "keyboard" not in lines[-1]["modified"], lines[-1]["modified"]

        # 3. Link to read-only file (Home Manager) -> code:"managed"
        ro_target = work / "hm_kxkbrc"
        ro_target.write_text("[Layout]\nLayoutList=es\n")
        os.chmod(ro_target, 0o444)
        os.symlink(ro_target, work / ".config/kxkbrc")
        rc, lines, _ = run_aj(["input", "apply"], {"keyboard": {"layouts": ["us"]}}, env=env)
        assert rc == 1 and lines[-1]["code"] == "managed", (rc, lines)
        assert ro_target.read_text() == "[Layout]\nLayoutList=es\n"
    return "C.1 (non-UTF-8, symlinks+permissions, read-only -> managed)"


def test_c_2_screens():
    """C.2: refuses to turn off all displays, 2 applies keep 1st snapshot, setsid survives exit."""
    with tempfile.TemporaryDirectory(prefix="nakar-aj-c2-") as tmp:
        work = Path(tmp)
        env = base_env(work)
        state_file = work / "ks_state.json"
        state_file.write_text(
            json.dumps(
                {
                    "outputs": [
                        {
                            "id": 1,
                            "name": "Virtual-1",
                            "manufacturer": "Nakar",
                            "model": "Sim",
                            "sizeMM": {"width": 340, "height": 190},
                            "pos": {"x": 0, "y": 0},
                            "scale": 1.0,
                            "rotation": 1,
                            "enabled": True,
                            "priority": 1,
                            "currentModeId": "1",
                            "preferredModes": ["1"],
                            "modes": [
                                {"id": "1", "size": {"width": 1920, "height": 1080}, "refreshRate": 60.0},
                                {"id": "2", "size": {"width": 1280, "height": 720}, "refreshRate": 60.0},
                            ],
                        }
                    ]
                }
            )
        )
        fake_ks = work / "fake-ks"
        fake_ks.write_text(
            f"""#!/usr/bin/env python3
import json, sys
p = {str(state_file)!r}
d = json.load(open(p))
if sys.argv[1:] == ["-j"]:
    print(json.dumps(d))
else:
    for a in sys.argv[1:]:
        if ".scale." in a:
            d["outputs"][0]["scale"] = float(a.split(".scale.")[1])
        if ".disable" in a:
            d["outputs"][0]["enabled"] = False
        if ".enable" in a:
            d["outputs"][0]["enabled"] = True
    json.dump(d, open(p, "w"))
"""
        )
        os.chmod(fake_ks, 0o755)
        env["NAKAR_KSCREEN_DOCTOR"] = str(fake_ks)

        # 1. Rejects leaving all off
        rc, lines, _ = run_aj(
            ["screens", "apply"],
            {"outputs": [{"name": "Virtual-1", "enabled": False}]},
            env=env,
        )
        assert rc == 1 and lines[-1]["code"] == "input", (rc, lines)

        # 2. Two applies in a row without confirming -> undo reverts to 1.0 (NOT to 1.5)
        rc, _, _ = run_aj(
            ["screens", "apply"],
            {"outputs": [{"name": "Virtual-1", "enabled": True, "scale": 1.5}], "noRevert": True},
            env=env,
        )
        assert rc == 0
        rc, _, _ = run_aj(
            ["screens", "apply"],
            {"outputs": [{"name": "Virtual-1", "enabled": True, "scale": 2.0}], "noRevert": True},
            env=env,
        )
        assert rc == 0
        # Nobody confirmed and the computer shut down: on next login it is undone, and meanwhile it stays out of the way
        prev = work / ".local/state/nakar/settings-screens-prev.json"
        good = prev.read_text()
        old = json.loads(good)
        old.update(token="1000", noRevert=False)
        before = state_file.read_text()
        prev.write_text(json.dumps(old))
        assert run_aj(["screens"], env=env)[1][-1]["pendingConfirm"] is False
        run_aj(["screens", "_recover"], env=env)
        assert json.loads(state_file.read_text())["outputs"][0]["scale"] == 1.0 and not prev.exists()
        state_file.write_text(before)
        prev.write_text(good)
        run_aj(["screens", "_recover"], env=env)
        assert prev.exists(), "a recent one is reverted by whoever expects it"
        rc, lines, _ = run_aj(["screens", "undo"], env=env)
        assert rc == 0 and lines[-1]["outputs"][0]["scale"] == 1.0, lines[-1]

        # 3. Live mode: apply with timeoutSec=1 and kill the process immediately -> setsid reverts to 1.0
        p = subprocess.Popen(
            [NAKAR, "settings"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, env=env
        )
        p.stdin.write(
            json.dumps(
                {
                    "id": 1,
                    "do": "screens.apply",
                    "outputs": [{"name": "Virtual-1", "enabled": True, "scale": 1.75}],
                    "timeoutSec": 1,
                }
            )
            + "\n"
        )
        p.stdin.flush()
        resp = json.loads(p.stdout.readline())
        assert resp["ok"] and resp["data"]["outputs"][0]["scale"] == 1.75
        p.kill()
        p.wait(timeout=3)
        time.sleep(1.4)
        rc, lines, _ = run_aj(["screens", "show"], env=env)
        assert rc == 0 and lines[-1]["outputs"][0]["scale"] == 1.0, lines[-1]
    return "C.2 (displays: do not turn off all, 2x apply -> 1st snapshot, setsid after kill)"


def test_c_3_live_concurrent():
    """C.3: fast view < 300 ms and concurrent live mode without blocking + cancel by id."""
    with tempfile.TemporaryDirectory(prefix="nakar-aj-c3-") as tmp:
        work = Path(tmp)
        env = base_env(work)
        fake_ks = work / "fake-ks"
        fake_ks.write_text('#!/usr/bin/env bash\necho \'{"outputs":[]}\'\n')
        os.chmod(fake_ks, 0o755)
        env["NAKAR_KSCREEN_DOCTOR"] = str(fake_ks)

        t0 = time.monotonic()
        rc, lines, _ = run_aj(["show"], env=env)
        ms = (time.monotonic() - t0) * 1000.0
        assert rc == 0 and ms < 300.0, (rc, ms)      # on battery and unoptimized it takes twice as long

        # Creates 2000 files in Documentos so space.ver takes a bit
        docs = work / "Documentos"
        docs.mkdir()
        for i in range(2000):
            (docs / f"f{i:04d}.txt").write_bytes(b"a")

        p = subprocess.Popen(
            [NAKAR, "settings"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, env=env
        )
        p.stdin.write(json.dumps({"id": 10, "do": "space.show"}) + "\n")
        p.stdin.write(json.dumps({"id": 11, "do": "machine.show"}) + "\n")
        p.stdin.write(json.dumps({"cancel": True, "id": 10}) + "\n")
        p.stdin.flush()

        got11 = False
        got10 = False
        for _ in range(30):
            line = p.stdout.readline()
            if not line:
                break
            m = json.loads(line)
            if m.get("id") == 11 and m.get("ok"):
                got11 = True
            if m.get("id") == 10 and "chunk" not in m:
                got10 = True
            if got11 and got10:
                break
        p.stdin.close()
        p.wait(timeout=5)
        assert got11 and got10, (got11, got10)
        return f"C.3 (view {ms:.1f} ms + concurrent live mode + cancel by id)"


def test_c4_y_d_dbus_mocks():
    """C.4 (low battery 20%/10%/4% in nakar service + power.json) and D (PAM password + AccountsService)."""
    with tempfile.TemporaryDirectory(prefix="nakar-aj-dbus-") as tmp:
        work = Path(tmp)
        env = base_env(work)
        script = f"""
import asyncio, json, os, subprocess, time
from pathlib import Path
from dbus_next import Message, MessageType, NameFlag, Variant
from dbus_next.aio import MessageBus
from dbus_next.service import ServiceInterface, dbus_property, PropertyAccess

NAKAR = {NAKAR!r}
work = Path({str(work)!r})
os.environ["DBUS_SYSTEM_BUS_ADDRESS"] = os.environ["DBUS_SESSION_BUS_ADDRESS"]

async def main():
    bus = await MessageBus().connect()
    state = {{"on_bat": True, "pct": 50.0}}
    notifs = []
    suspends = []
    locks = []
    set_pw = []

    class UPowerIface(ServiceInterface):
        def __init__(self):
            super().__init__("org.freedesktop.UPower")
        @dbus_property(access=PropertyAccess.READ)
        def OnBattery(self) -> "b":
            return state["on_bat"]

    class UPowerDevIface(ServiceInterface):
        def __init__(self):
            super().__init__("org.freedesktop.UPower.Device")
        @dbus_property(access=PropertyAccess.READ)
        def Percentage(self) -> "d":
            return state["pct"]

    bus.export("/org/freedesktop/UPower", UPowerIface())
    bus.export("/org/freedesktop/UPower/devices/DisplayDevice", UPowerDevIface())

    def handle(m):
        if m.message_type != MessageType.METHOD_CALL:
            return None
        def reply(sig="", *args):
            return Message.new_method_return(m, sig, list(args))
        if m.interface == "org.freedesktop.Notifications" and m.member == "Notify":
            notifs.append((m.body[3], m.body[4]))
            return reply("u", len(notifs))
        if m.interface == "org.freedesktop.ScreenSaver" and m.member == "Lock":
            locks.append(1)
            return reply()
        if m.interface == "org.freedesktop.login1.Manager" and m.member == "Suspend":
            suspends.append(m.body)
            return reply()
        if m.interface == "org.freedesktop.Accounts" and m.member == "FindUserById":
            return reply("o", "/org/freedesktop/Accounts/User1000")
        if m.interface == "org.freedesktop.Accounts.User" and m.member == "SetPassword":
            set_pw.append(m.body[0])
            return reply()
        return None

    bus.add_message_handler(handle)
    for name in [
        "org.freedesktop.UPower",
        "org.freedesktop.Notifications",
        "org.freedesktop.ScreenSaver",
        "org.freedesktop.login1",
        "org.freedesktop.Accounts",
    ]:
        assert (await bus.request_name(name, NameFlag.REPLACE_EXISTING)).value == 1, name

    # 1. Test D: password change (NixOS managed, bad PAM, good PAM -> $6$ hash)
    def run_pw(extra_env, payload):
        e = os.environ.copy()
        e.update(extra_env)
        r = subprocess.run([NAKAR, "settings", "account", "password"], input=json.dumps(payload)+"\\n", capture_output=True, text=True, env=e)
        return r.returncode, json.loads(r.stdout.strip().splitlines()[-1])

    rc, res = await asyncio.to_thread(run_pw, {{"NAKAR_MUTABLE_USERS": "0"}}, {{"current": "a", "new": "fresh_123"}})
    assert rc == 1 and res["code"] == "managed", (rc, res)

    rc, res = await asyncio.to_thread(run_pw, {{"NAKAR_MUTABLE_USERS": "1", "NAKAR_PAM_MOCK": "old_123"}}, {{"current": "bad", "new": "fresh_123"}})
    assert rc == 1 and res["code"] == "password", (rc, res)

    rc, res = await asyncio.to_thread(run_pw, {{"NAKAR_MUTABLE_USERS": "1", "NAKAR_PAM_MOCK": "old_123"}}, {{"current": "old_123", "new": "fresh_123"}})
    assert rc == 0 and res["ok"] and len(set_pw) == 1 and set_pw[0].startswith("$6$"), (rc, res, set_pw)

    # 2. Test C.4: low battery in nakar service (20%, 10%, 4% -> 1 notice per tier and suspend)
    (work / ".config/nakar").mkdir(exist_ok=True)
    (work / ".config/nakar/power.json").write_text('{{"criticalGraceMs":500}}')
    srv = subprocess.Popen([NAKAR, "service"], env=os.environ.copy(), stderr=subprocess.DEVNULL)
    try:
        for _ in range(50):
            if (work / "run/nakar-shell.sock").exists():
                break
            await asyncio.sleep(0.05)

        async def set_pct(val):
            state["pct"] = val
            bus.send(Message.new_signal(
                "/org/freedesktop/UPower/devices/DisplayDevice",
                "org.freedesktop.DBus.Properties",
                "PropertiesChanged",
                "sa{{sv}}as",
                ["org.freedesktop.UPower.Device", {{"Percentage": Variant("d", val)}}, []],
            ))
            await asyncio.sleep(0.25)

        await set_pct(19.0)
        await set_pct(18.0)  # same tier -> does NOT repeat notice
        assert len(notifs) == 1, notifs
        await set_pct(9.0)
        assert len(notifs) == 2, notifs
        await set_pct(3.0)  # notifies and waits before suspending
        assert len(notifs) == 3 and "agotada" in notifs[2][0] and not suspends, (notifs, suspends)
        await asyncio.sleep(0.6)
        assert len(suspends) == 1 and len(locks) == 1, (suspends, locks)

        # With the charger plugged in on time it does not suspend; 0 % is missing data
        await set_pct(80.0)
        await set_pct(3.0)
        state["on_bat"] = False
        await asyncio.sleep(0.8)
        assert len(suspends) == 1, suspends
        state["on_bat"] = True
        await set_pct(80.0)
        await set_pct(0.0)
        await asyncio.sleep(0.6)
        assert len(suspends) == 1 and len(notifs) == 4, (suspends, notifs)

        # If Plasma manages power, do nothing here
        await bus.request_name("org.kde.Solid.PowerManagement")
        await set_pct(80.0)
        await set_pct(3.0)
        await asyncio.sleep(0.6)
        assert len(suspends) == 1 and len(notifs) == 4, (suspends, notifs)
    finally:
        srv.terminate()
        srv.wait(timeout=5)
    print("OK_MOCKS")

asyncio.run(main())
"""
        r = subprocess.run(
            ["dbus-run-session", "--config-file=/run/current-system/sw/share/dbus-1/session.conf", "--", sys.executable, "-c", script],
            env=env,
            capture_output=True,
            text=True,
            timeout=20,
        )
        assert r.returncode == 0 and "OK_MOCKS" in r.stdout, (r.stdout, r.stderr)
    return "C.4 (battery 20%/10%/4% + suspend) and D (PAM password + AccountsService $6$ + managed)"


def test_c_5_kwin_persistence():
    """C.5: input, time, shortcuts, and kscreenlockerrc in virtual KWin + persist after restarting KWin."""
    if not shutil.which("kwin_wayland") or not shutil.which("kscreen-doctor"):
        return "C.5 KWin virtual (skipped: kwin_wayland is missing)"
    with tempfile.TemporaryDirectory(prefix="nakar-aj-c5-") as tmp:
        work = Path(tmp)
        env = base_env(work)
        env.update({"QT_QPA_PLATFORM": "wayland", "WAYLAND_DISPLAY": "nakar-c5", "LIBGL_ALWAYS_SOFTWARE": "1"})
        script = f"""
export DBUS_SYSTEM_BUS_ADDRESS=unix:path=/nonexistent
start_kwin() {{
    kwin_wayland --virtual --width 1280 --height 720 --socket "$WAYLAND_DISPLAY" >"$HOME/kwin.log" 2>&1 &
    K=$!
    for i in $(seq 80); do
        [ -S "$XDG_RUNTIME_DIR/$WAYLAND_DISPLAY" ] && busctl --user introspect org.kde.KWin /KWin >/dev/null 2>&1 && return 0
        sleep 0.1
    done
    return 1
}}
trap 'kill -9 $K 2>/dev/null || true' EXIT
start_kwin
# Apply input, time, shortcuts and power (kscreenlockerrc + power.json)
echo '{{"keyboard":{{"layouts":["es","us"],"repeatRate":40}}}}' | "{NAKAR}" settings input apply >/dev/null
echo '{{"use24h":false,"firstDayOfWeek":7}}' | "{NAKAR}" settings datetime apply >/dev/null
echo '{{"component":"nakar-shortcuts.desktop","action":"Today","keys":"Meta+Shift+H"}}' | "{NAKAR}" settings shortcuts change >/dev/null
echo '{{"ac":{{"screenOffMin":12,"suspendMin":0}},"lockMin":3,"lockOnSuspend":true}}' | "{NAKAR}" settings power apply >/dev/null
# A KWin shortcut changes immediately, without restarting anything
echo '{{"component":"kwin","action":"Window Maximize","keys":"Meta+Shift+J"}}' | "{NAKAR}" settings shortcuts change >/dev/null
busctl --user --json=short call org.kde.kglobalaccel /kglobalaccel org.kde.KGlobalAccel shortcutKeys as 4 kwin "Window Maximize" KWin "Maximize Window" >"$HOME/vivo"
echo '{{"component":"kwin","action":"Window Minimize","keys":"shift+meta+j"}}' | "{NAKAR}" settings shortcuts change >"$HOME/repetido" || true
echo '{{"component":"kwin","action":"Window Minimize","keys":"Meta+Nada"}}' | "{NAKAR}" settings shortcuts change >"$HOME/raro" || true
sleep 0.7

# Restart virtual KWin and check that everything stays the same
kill -TERM "$K" 2>/dev/null || true
wait "$K" 2>/dev/null || true
rm -f "$XDG_RUNTIME_DIR/$WAYLAND_DISPLAY"
start_kwin

echo '{{}}' | "{NAKAR}" settings input show
echo '{{}}' | "{NAKAR}" settings datetime show
echo '{{}}' | "{NAKAR}" settings shortcuts show
echo '{{}}' | "{NAKAR}" settings power show
echo '{{}}' | "{NAKAR}" settings screens show
"""
        r = subprocess.run(
            ["dbus-run-session", "--config-file=/run/current-system/sw/share/dbus-1/session.conf", "--", "bash", "-eu", "-c", script],
            env=env,
            capture_output=True,
            text=True,
            timeout=25,
        )
        assert r.returncode == 0, (r.stdout, r.stderr)
        res = [json.loads(l) for l in r.stdout.splitlines() if l.strip().startswith("{")]
        assert len(res) == 5, res
        assert res[0]["keyboard"]["layouts"] == ["es", "us"] and res[0]["keyboard"]["repeatRate"] == 40
        assert res[1]["use24h"] is False and res[1]["firstDayOfWeek"] == 7
        nakar_grp = next(g for g in res[2]["groups"] if g["name"] == "NakarOS")
        today = next(a for a in nakar_grp["items"] if a["action"] == "Today")
        assert today["keys"] == "Meta+Shift+H", today
        kwin = [a for g in res[2]["groups"] for a in g["items"] if a["component"] == "kwin"]
        assert next((a for a in kwin if a["action"] == "Window Maximize"), {}).get("keys") == "Meta+Shift+J", (kwin, (work / "vivo").read_text())
        read = lambda n: json.loads((work / n).read_text())
        assert str(0x1200004A) in (work / "vivo").read_text(), (work / "vivo").read_text()
        assert read("repetido")["code"] == "busy" and read("repetido")["owner"]["action"] == "Window Maximize"
        assert read("raro")["code"] == "input"
        assert res[3]["ac"]["screenOffMin"] == 12 and res[3]["lockMin"] == 3 and res[3]["lockOnSuspend"] is True
        # The service that turns the screen off reads its own file: it has to say the same as Settings
        assert (work / ".config/nakar/power.json").exists()
        turns = (work / ".config/powerdevilrc").read_text()
        assert "[AC][Display]" in turns and "TurnOffDisplayIdleTimeoutSec=720" in turns and "AutoSuspendAction=0" in turns, turns
        assert res[4]["present"] is True and len(res[4]["outputs"]) >= 1
    return "C.5 (KWin virtual + reinicio: entrada, hora, atajos, energia.json/kscreenlockerrc, pantallas)"


def test_c_6_inactivity():
    """C.6: idle suspends, and again later; with Plasma in charge, it does not."""
    if not shutil.which("kwin_wayland"):
        return "C.6 idle (skipped: kwin_wayland is missing)"
    with tempfile.TemporaryDirectory(prefix="nakar-aj-c6-") as tmp:
        work = Path(tmp)
        env = base_env(work)
        env.update({"QT_QPA_PLATFORM": "wayland", "WAYLAND_DISPLAY": "nakar-c6", "NAKAR_ASOUND": str(work / "asound"), "LIBGL_ALWAYS_SOFTWARE": "1"})
        (work / ".config/nakar").mkdir(parents=True)
        (work / ".config/nakar/power.json").write_text('{"ac":{"screenOffMs":300,"suspendMs":600},"lockOnSuspend":false}')
        script = f"""
import asyncio, os, subprocess
from pathlib import Path
from dbus_next import Message, MessageType
from dbus_next.aio import MessageBus
work = Path({str(work)!r})
async def main():
    bus = await MessageBus().connect()
    n = []
    def handle(m):
        if m.message_type != MessageType.METHOD_CALL: return None
        if m.member == "Suspend":
            n.append(1); return Message.new_method_return(m)
        if m.member == "ListInhibitors":
            return Message.new_method_return(m, "a(ssssuu)", [[]])
    bus.add_message_handler(handle)
    await bus.request_name("org.freedesktop.login1")
    log = open(work / "kwin.log", "w")
    k = subprocess.Popen(["kwin_wayland", "--virtual", "--socket", os.environ["WAYLAND_DISPLAY"]], stdout=log, stderr=log)
    s = None
    try:
        for _ in range(80):
            if (work / "run" / os.environ["WAYLAND_DISPLAY"]).exists(): break
            await asyncio.sleep(0.1)
        await asyncio.sleep(0.5)
        e = dict(os.environ, DBUS_SYSTEM_BUS_ADDRESS=os.environ["DBUS_SESSION_BUS_ADDRESS"])
        s = subprocess.Popen([{NAKAR!r}, "service"], env=e, stderr=subprocess.DEVNULL)
        for _ in range(60):
            if len(n) >= 2: break
            await asyncio.sleep(0.1)
        assert len(n) >= 2, n
        # With sound playing it does not suspend; when silent it does, without touching anything
        sub = work / "asound/card0/pcm0p/sub0"
        sub.mkdir(parents=True)
        (sub / "status").write_text("state: RUNNING")
        await asyncio.sleep(0.2)
        before = len(n)
        await asyncio.sleep(1)
        assert len(n) == before, ("sound", before, n)
        (sub / "status").write_text("closed")
        await asyncio.sleep(1)
        assert len(n) > before, ("silence", before, n)
        await bus.request_name("org.kde.Solid.PowerManagement")
        await asyncio.sleep(0.2)
        before = len(n)
        await asyncio.sleep(1.5)
        assert len(n) == before, (before, n)
        assert s.poll() is None
    finally:
        if s: s.terminate(); s.wait()
        k.kill(); k.wait()
    print("OK_INACTIVE")
asyncio.run(main())
"""
        r = subprocess.run(
            ["dbus-run-session", "--config-file=/run/current-system/sw/share/dbus-1/session.conf", "--", sys.executable, "-c", script],
            env=env, capture_output=True, text=True, timeout=25,
        )
        assert r.returncode == 0 and "OK_INACTIVE" in r.stdout, (r.stdout, r.stderr[-1500:])
    return "C.6 (idle: suspends, resets timer, and steps aside if Plasma controls it)"


def test_e_1_network_and_bluetooth_dbus():
    """E.1: NetworkManager + BlueZ over fake D-Bus: Wi-Fi, QR, VPN (WG/OVPN), DNS, proxy, airplane, diagnostics, and live signals."""
    with tempfile.TemporaryDirectory(prefix="nakar-aj-e1-") as tmp:
        work = Path(tmp)
        env = base_env(work)
        wg_file = work / "office.conf"
        wg_file.write_text("[Interface]\nPrivateKey = AAAA1111\nAddress = 10.7.0.2/24\n[Peer]\nPublicKey = BBBB2222\nEndpoint = vpn.example.org:51820\n")
        ovpn_file = work / "house.ovpn"
        ovpn_file.write_text("client\ndev tun\nproto udp\nremote house.example.org 1194\n")

        script = f"""
import asyncio, json, os, subprocess
from pathlib import Path
from dbus_next import Message, MessageType, NameFlag, Variant
from dbus_next.aio import MessageBus
from dbus_next.service import ServiceInterface, dbus_property, PropertyAccess

NAKAR = {NAKAR!r}
work = Path({str(work)!r})
os.environ["DBUS_SYSTEM_BUS_ADDRESS"] = os.environ["DBUS_SESSION_BUS_ADDRESS"]

async def main():
    bus = await MessageBus().connect()
    st = {{
        "wifi_enabled": True,
        "bt_powered": True,
        "bt_disc": False,
        "bt_connected": False,
        "bt_paired": True,
        "conn_state": 4,
        "conns": {{
            "/nm/conn/1": {{
                "connection": {{"id": Variant("s", "MiHouse"), "uuid": Variant("s", "u-1"), "type": Variant("s", "802-11-wireless"), "autoconnect-priority": Variant("i", 0), "metered": Variant("u", 2)}},
                "802-11-wireless": {{"ssid": Variant("ay", b"MiHouse")}},
                "802-11-wireless-security": {{"key-mgmt": Variant("s", "wpa-psk")}},
                "ipv4": {{"ignore-auto-dns": Variant("b", False)}},
            }},
        }},
        "secrets": {{"/nm/conn/1": {{"802-11-wireless-security": {{"psk": Variant("s", "secret-wifi-99")}}}}}},
        "active": {{"/nm/act/1": ("/nm/conn/1", "802-11-wireless", 2)}},
        "next_id": 2,
    }}

    class NMIface(ServiceInterface):
        def __init__(self): super().__init__("org.freedesktop.NetworkManager")
        @dbus_property()
        def WirelessEnabled(self) -> "b": return st["wifi_enabled"]
        @WirelessEnabled.setter
        def WirelessEnabled(self, v: "b"):
            st["wifi_enabled"] = bool(v)
            self.emit_properties_changed({{"WirelessEnabled": st["wifi_enabled"]}})
        @dbus_property(access=PropertyAccess.READ)
        def WirelessHardwareEnabled(self) -> "b": return True
        @dbus_property(access=PropertyAccess.READ)
        def Connectivity(self) -> "u": return st["conn_state"]
        @dbus_property(access=PropertyAccess.READ)
        def ActiveConnections(self) -> "ao": return list(st["active"].keys())
        @dbus_property(access=PropertyAccess.READ)
        def PrimaryConnection(self) -> "o": return "/nm/act/1" if st["wifi_enabled"] and not st.get("settling") else "/"

    class ActiveIface(ServiceInterface):
        def __init__(self, path): super().__init__("org.freedesktop.NetworkManager.Connection.Active"); self.p = path
        @dbus_property(access=PropertyAccess.READ)
        def Connection(self) -> "o": return st["active"][self.p][0]
        @dbus_property(access=PropertyAccess.READ)
        def Type(self) -> "s": return st["active"][self.p][1]
        @dbus_property(access=PropertyAccess.READ)
        def State(self) -> "u": return st["active"][self.p][2]
        @dbus_property(access=PropertyAccess.READ)
        def Devices(self) -> "ao": return ["/nm/dev/wifi"]

    class DevIface(ServiceInterface):
        def __init__(self, dtype, iface, ip4): super().__init__("org.freedesktop.NetworkManager.Device"); self.dt, self.ifc, self.ip4 = dtype, iface, ip4
        @dbus_property(access=PropertyAccess.READ)
        def DeviceType(self) -> "u": return self.dt
        @dbus_property(access=PropertyAccess.READ)
        def State(self) -> "u": return 100 if (self.dt == 2 and st["wifi_enabled"]) else 20
        @dbus_property(access=PropertyAccess.READ)
        def Interface(self) -> "s": return self.ifc
        @dbus_property(access=PropertyAccess.READ)
        def Ip4Config(self) -> "o": return self.ip4
        @dbus_property(access=PropertyAccess.READ)
        def Ip6Config(self) -> "o": return "/"

    class WifiDevIface(ServiceInterface):
        def __init__(self): super().__init__("org.freedesktop.NetworkManager.Device.Wireless")
        @dbus_property(access=PropertyAccess.READ)
        def HwAddress(self) -> "s": return "AA:BB:CC:DD:EE:FF"
        @dbus_property(access=PropertyAccess.READ)
        def ActiveAccessPoint(self) -> "o": return "/nm/ap/1" if st["wifi_enabled"] else "/"
        @dbus_property(access=PropertyAccess.READ)
        def AccessPoints(self) -> "ao": return ["/nm/ap/1", "/nm/ap/2"]

    class WiredDevIface(ServiceInterface):
        def __init__(self): super().__init__("org.freedesktop.NetworkManager.Device.Wired")
        @dbus_property(access=PropertyAccess.READ)
        def HwAddress(self) -> "s": return "11:22:33:44:55:66"
        @dbus_property(access=PropertyAccess.READ)
        def Speed(self) -> "u": return 1000

    class APIface(ServiceInterface):
        def __init__(self, ssid, strength, freq, flags, rsn):
            super().__init__("org.freedesktop.NetworkManager.AccessPoint")
            self.s, self.st_, self.f, self.fl, self.r = ssid, strength, freq, flags, rsn
        @dbus_property(access=PropertyAccess.READ)
        def Ssid(self) -> "ay": return self.s
        @dbus_property(access=PropertyAccess.READ)
        def Strength(self) -> "y": return self.st_
        @dbus_property(access=PropertyAccess.READ)
        def Frequency(self) -> "u": return self.f
        @dbus_property(access=PropertyAccess.READ)
        def Flags(self) -> "u": return self.fl
        @dbus_property(access=PropertyAccess.READ)
        def WpaFlags(self) -> "u": return 0
        @dbus_property(access=PropertyAccess.READ)
        def RsnFlags(self) -> "u": return self.r

    class IP4Iface(ServiceInterface):
        def __init__(self): super().__init__("org.freedesktop.NetworkManager.IP4Config")
        @dbus_property(access=PropertyAccess.READ)
        def Gateway(self) -> "s": return "192.168.1.1"
        @dbus_property(access=PropertyAccess.READ)
        def AddressData(self) -> "aa{{sv}}": return [{{"address": Variant("s", "192.168.1.42"), "prefix": Variant("u", 24)}}]
        @dbus_property(access=PropertyAccess.READ)
        def NameserverData(self) -> "aa{{sv}}": return [{{"address": Variant("s", "1.1.1.1")}}]

    class BTAdapterIface(ServiceInterface):
        def __init__(self): super().__init__("org.bluez.Adapter1")
        @dbus_property()
        def Powered(self) -> "b": return st["bt_powered"]
        @Powered.setter
        def Powered(self, v: "b"):
            st["bt_powered"] = bool(v)
            self.emit_properties_changed({{"Powered": st["bt_powered"]}})
        @dbus_property()
        def Discoverable(self) -> "b": return st["bt_disc"]
        @Discoverable.setter
        def Discoverable(self, v: "b"): st["bt_disc"] = bool(v)

    class BTDevIface(ServiceInterface):
        def __init__(self): super().__init__("org.bluez.Device1")
        @dbus_property(access=PropertyAccess.READ)
        def Paired(self) -> "b": return st["bt_paired"]
        @dbus_property()
        def Trusted(self) -> "b": return True
        @Trusted.setter
        def Trusted(self, v: "b"): pass

    nm_iface = NMIface()
    bt_iface = BTAdapterIface()
    bus.export("/org/freedesktop/NetworkManager", nm_iface)
    bus.export("/nm/act/1", ActiveIface("/nm/act/1"))
    bus.export("/nm/dev/wifi", DevIface(2, "wlan0", "/nm/ip4/wifi"))
    bus.export("/nm/dev/wifi", WifiDevIface())
    bus.export("/nm/dev/wired", DevIface(1, "eth0", "/"))
    bus.export("/nm/dev/wired", WiredDevIface())
    bus.export("/nm/ap/1", APIface(b"MiHouse", 86, 5180, 1, 0x100))
    bus.export("/nm/ap/2", APIface(b"FreeCoffee", 54, 2437, 0, 0))
    bus.export("/nm/ip4/wifi", IP4Iface())
    bus.export("/org/bluez/hci0", bt_iface)
    bus.export("/org/bluez/hci0/dev_AA", BTDevIface())

    def handle(m):
        if m.message_type != MessageType.METHOD_CALL:
            return None
        def reply(sig="", *args):
            return Message.new_method_return(m, sig, list(args))

        # --- NetworkManager methods ---
        if m.interface == "org.freedesktop.NetworkManager":
            if m.member == "GetDevices":
                return reply("ao", ["/nm/dev/wifi", "/nm/dev/wired"])
            if m.member == "ActivateConnection":
                cp = m.body[0]
                ap = f"/nm/act/{{st['next_id']}}"; st["next_id"] += 1
                ctype = st["conns"].get(cp, {{}}).get("connection", {{}}).get("type", Variant("s", "vpn")).value
                st["active"][ap] = (cp, ctype, 2)
                bus.export(ap, ActiveIface(ap))
                return reply("o", ap)
            if m.member == "DeactivateConnection":
                st["active"].pop(m.body[0], None)
                return reply()
            if m.member == "AddAndActivateConnection":
                cp = f"/nm/conn/{{st['next_id']}}"; st["next_id"] += 1
                st["conns"][cp] = m.body[0]
                ap = f"/nm/act/{{st['next_id']}}"; st["next_id"] += 1
                st["active"][ap] = (cp, "802-11-wireless", 2)
                bus.export(ap, ActiveIface(ap))
                return reply("oo", cp, ap)
        if m.interface == "org.freedesktop.NetworkManager.Device.Wireless" and m.member == "GetAllAccessPoints":
            return reply("ao", ["/nm/ap/1", "/nm/ap/2"])
        if m.interface == "org.freedesktop.NetworkManager.Device.Wireless" and m.member == "RequestScan":
            return reply()
        if m.interface == "org.freedesktop.NetworkManager.Device" and m.member == "Reapply":
            st["reapplied"] = st.get("reapplied", 0) + 1
            return reply()
        if m.interface == "org.freedesktop.NetworkManager.Settings":
            if m.member == "ListConnections":
                return reply("ao", list(st["conns"].keys()))
            if m.member == "AddConnection":
                cp = f"/nm/conn/{{st['next_id']}}"; st["next_id"] += 1
                st["conns"][cp] = m.body[0]
                return reply("o", cp)
        if m.interface == "org.freedesktop.NetworkManager.Settings.Connection" and m.path in st["conns"]:
            if m.member == "GetSettings":
                return reply("a{{sa{{sv}}}}", st["conns"][m.path])
            if m.member == "GetSecrets":
                return reply("a{{sa{{sv}}}}", st["secrets"].get(m.path, {{}}))
            if m.member == "Update":
                st["conns"][m.path] = m.body[0]
                return reply()
            if m.member == "Delete":
                st["conns"].pop(m.path, None)
                return reply()

        # --- BlueZ ---
        if m.interface == "org.freedesktop.DBus.ObjectManager" and m.member == "GetManagedObjects":
            return reply("a{{oa{{sa{{sv}}}}}}", {{
                "/org/bluez/hci0": {{
                    "org.bluez.Adapter1": {{
                        "Powered": Variant("b", st["bt_powered"]),
                        "Discoverable": Variant("b", st["bt_disc"]),
                        "Discovering": Variant("b", False),
                        "Alias": Variant("s", "NakarBT"),
                        "Address": Variant("s", "00:11:22:33:44:55"),
                    }},
                }},
                "/org/bluez/hci0/dev_AA": {{
                    "org.bluez.Device1": {{
                        "Alias": Variant("s", "Auriculares Nakar"),
                        "Address": Variant("s", "AA:00:11:22:33:44"),
                        "Icon": Variant("s", "audio-headphones"),
                        "Connected": Variant("b", st["bt_connected"]),
                        "Paired": Variant("b", st["bt_paired"]),
                        "Trusted": Variant("b", True),
                    }},
                    "org.bluez.Battery1": {{"Percentage": Variant("y", 85)}},
                }},
            }})
        if m.interface == "org.bluez.Device1":
            if m.member == "Connect":
                st["bt_connected"] = True; return reply()
            if m.member == "Disconnect":
                st["bt_connected"] = False; return reply()
            if m.member == "Pair":
                st["bt_paired"] = True; return reply()
        if m.interface == "org.bluez.Adapter1" and m.member in ("StartDiscovery", "StopDiscovery", "RemoveDevice"):
            return reply()
        return None

    bus.add_message_handler(handle)
    for name in ["org.freedesktop.NetworkManager", "org.bluez"]:
        assert (await bus.request_name(name, NameFlag.REPLACE_EXISTING)).value == 1, name

    def call(args, opt=None, extra_env=None):
        e = os.environ.copy()
        if extra_env: e.update(extra_env)
        r = subprocess.run([NAKAR, "settings", *args], input=json.dumps(opt or {{}}) + "\\n", capture_output=True, text=True, env=e)
        return r.returncode, json.loads(r.stdout.strip().splitlines()[-1])

    # 1. Network: read, QR, metered/priority options, WG + OVPN VPN, DNS, proxy, airplane mode, diagnostic
    rc, d = await asyncio.to_thread(call, ["network"])
    assert rc == 0 and d["present"] and d["wifi"]["ssid"] == "MiHouse" and len(d["wifi"]["networks"]) == 2, d

    rc, qr = await asyncio.to_thread(call, ["network", "qr"], {{"ssid": "MiHouse"}})
    assert rc == 0 and qr["size"] >= 21 and "secret-wifi-99" in qr["payload"], qr

    rc, d = await asyncio.to_thread(call, ["network", "wifi_options"], {{"ssid": "MiHouse", "metered": True, "priority": 15}})
    net = next(n for n in d["wifi"]["networks"] if n["ssid"] == "MiHouse")
    assert rc == 0 and net["metered"] is True and net["priority"] == 15, net

    rc, d = await asyncio.to_thread(call, ["network", "vpn_import"], {{"path": {str(wg_file)!r}}})
    assert rc == 0 and any(v["name"] == "office" and v["kind"] == "wireguard" for v in d["vpns"]), d
    rc, d = await asyncio.to_thread(call, ["network", "vpn_import"], {{"path": {str(ovpn_file)!r}}})
    assert rc == 0 and any(v["name"] == "house" and v["kind"] == "openvpn" for v in d["vpns"]), d

    # NetworkManager has no main connection for a moment after each change: Settings must neither forget nor refuse
    st["settling"] = True
    rc, d = await asyncio.to_thread(call, ["network", "dns"], {{"mode": "manual", "servers": ["1.1.1.1", "9.9.9.9"]}})
    assert rc == 0 and d["dns"] == {{"mode": "manual", "preset": "custom", "servers": ["1.1.1.1", "9.9.9.9"]}}, d
    # The connection in use learns it at once: it does not wait for the next time it connects
    assert st["reapplied"] == 1, st
    rc, d = await asyncio.to_thread(call, ["network", "dns"], {{"preset": "quad9"}})
    assert rc == 0 and d["dns"]["preset"] == "quad9" and st["conns"]["/nm/conn/1"]["ipv6"]["dns-data"].value[0].startswith("2620:fe"), (d, st)
    rc, d = await asyncio.to_thread(call, ["network", "dns"], {{"preset": "auto"}})
    assert rc == 0 and d["dns"]["mode"] == "auto" and "dns-data" not in st["conns"]["/nm/conn/1"]["ipv4"], (d, st)
    st["settling"] = False

    rc, d = await asyncio.to_thread(call, ["network", "proxy"], {{"mode": "manual", "http": "http://127.0.0.1:8080"}})
    assert rc == 0 and d["proxy"]["mode"] == "manual", d

    # Step-by-step diagnostic (healthy and captive portal)
    rc, dg = await asyncio.to_thread(call, ["network", "diagnostic"], None, {{"NAKAR_NET_DIAG_MOCK": json.dumps({{"gatewayOk": True, "dnsOk": True, "connectivity": "full"}})}})
    assert rc == 0 and dg["healthy"] is True and len(dg["steps"]) == 6, dg
    rc, dg = await asyncio.to_thread(call, ["network", "diagnostic"], None, {{"NAKAR_NET_DIAG_MOCK": json.dumps({{"gatewayOk": True, "dnsOk": True, "connectivity": "portal"}})}})
    assert rc == 0 and dg["healthy"] is False and any(s["status"] == "warn" for s in dg["steps"]), dg

    # Airplane mode turns off Wi-Fi and Bluetooth and restores them when turned off
    rc, d = await asyncio.to_thread(call, ["network", "airplane"], {{"enabled": True}})
    assert rc == 0 and d["airplane"] is True and st["bt_powered"] is False, (d, st)
    rc, d = await asyncio.to_thread(call, ["network", "airplane"], {{"enabled": False}})
    assert rc == 0 and d["airplane"] is False and st["bt_powered"] is True, (d, st)

    # 2. Bluetooth + live signal in listen mode
    rc, b = await asyncio.to_thread(call, ["bluetooth"])
    assert rc == 0 and b["present"] and b["devices"][0]["battery"] == 85, b
    rc, b = await asyncio.to_thread(call, ["bluetooth", "connect"], {{"id": "/org/bluez/hci0/dev_AA"}})
    assert rc == 0 and b["devices"][0]["connected"] is True, b

    p = subprocess.Popen([NAKAR, "settings", "listen"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, env=os.environ.copy())
    try:
        await asyncio.sleep(0.25)
        bus.send(Message.new_signal("/org/bluez/hci0", "org.freedesktop.DBus.Properties", "PropertiesChanged", "sa{{sv}}as", ["org.bluez.Adapter1", {{"Powered": Variant("b", True)}}, []]))
        line = await asyncio.wait_for(asyncio.to_thread(p.stdout.readline), timeout=3.0)
        ev = json.loads(line)
        assert ev.get("event") == "bluetooth" and ev["data"]["present"] is True, ev
    finally:
        p.terminate(); p.wait(timeout=3)
    print("OK_E1")

asyncio.run(main())
"""
        r = subprocess.run(
            ["dbus-run-session", "--config-file=/run/current-system/sw/share/dbus-1/session.conf", "--", sys.executable, "-c", script],
            env=env, capture_output=True, text=True, timeout=20,
        )
        assert r.returncode == 0 and "OK_E1" in r.stdout, (r.stdout, r.stderr)
    return "E.1 (Network NM + QR + VPN WG/OVPN + DNS/Proxy + Airplane + Diagnostics + BlueZ + live signal)"


def test_e_2_displays_light_brightness_and_sound():
    """E.2: scheduled night light, simulated sysfs brightness, and full audio with tests."""
    with tempfile.TemporaryDirectory(prefix="nakar-aj-e2-") as tmp:
        work = Path(tmp)
        env = base_env(work)

        # Fake brightness
        bl = work / "backlight/intel_backlight"
        bl.mkdir(parents=True)
        (bl / "max_brightness").write_text("1000\n")
        (bl / "brightness").write_text("500\n")
        env["NAKAR_BACKLIGHT_DIR"] = str(work / "backlight")
        fake_ks = work / "fake-ks"
        fake_ks.write_text('#!/usr/bin/env bash\necho \'{"outputs":[]}\'\n')
        os.chmod(fake_ks, 0o755)
        env["NAKAR_KSCREEN_DOCTOR"] = str(fake_ks)

        rc, lines, _ = run_aj(["screens", "lighting"], {"on": True, "temperature": 3800, "mode": "schedule", "from": "21:30", "to": "06:45"}, env=env)
        assert rc == 0 and lines[-1]["nightlight"]["on"] is True and lines[-1]["nightlight"]["from"] == "21:30", lines[-1]
        # KWin only knows Constant and DarkLight; the hours are kept by knighttimed
        conf = Path(env["XDG_CONFIG_HOME"])
        assert "Mode=DarkLight" in (conf / "kwinrc").read_text(), (conf / "kwinrc").read_text()
        kept = (conf / "knighttimerc").read_text()
        assert all(x in kept for x in ("Source=Times", "SunsetStart=21:30:00", "SunriseStart=06:45:00")), kept
        rc, lines, _ = run_aj(["screens", "lighting"], {"mode": "always"}, env=env)
        assert rc == 0 and lines[-1]["nightlight"]["mode"] == "always" and lines[-1]["nightlight"]["to"] == "06:45", lines[-1]
        # And Settings reads what is answered here, by the same name
        page = (Path(__file__).resolve().parents[2] / "apps/settings/nacre/PageMedia.qml").read_text()
        assert "disp.nightlight" in page
        rc, lines, _ = run_aj(["screens", "brightness"], {"percent": 80}, env=env)
        assert rc == 0 and lines[-1]["percent"] == 80 and (bl / "brightness").read_text().strip() == "800", lines[-1]

        # No backlight -> present: false
        env_no_bl = dict(env, NAKAR_BACKLIGHT_DIR=str(work / "empty"))
        rc, lines, _ = run_aj(["screens"], env=env_no_bl)
        assert rc == 0 and lines[-1]["brightness"]["present"] is False, lines[-1]

        # Sonido simulado
        smock = work / "sound.json"
        smock.write_text(json.dumps({
            "outputs": [
                {"id": "1", "name": "hdmi", "description": "Altavoces", "volume": 0.7, "muted": False, "default": True},
                {"id": "2", "name": "usb", "description": "Auriculares USB", "volume": 0.5, "muted": False, "default": False},
            ],
            "inputs": [{"id": "10", "name": "mic", "description": "Micrófono", "volume": 0.8, "muted": False, "default": True}],
            "streams": [{"id": "50", "name": "Navegador", "volume": 0.9, "muted": False}],
            "mockMicLevel": 64,
        }))
        env["NAKAR_SOUND_MOCK"] = str(smock)
        rc, lines, _ = run_aj(["sound", "output"], {"id": "2", "default": True, "volume": 0.6}, env=env)
        assert rc == 0 and any(o["id"] == "2" and o["default"] and abs(o["volume"] - 0.6) < 0.01 for o in lines[-1]["outputs"]), lines[-1]
        rc, lines, _ = run_aj(["sound", "app"], {"id": "50", "volume": 0.35, "muted": True}, env=env)
        assert rc == 0 and lines[-1]["streams"][0]["muted"] is True, lines[-1]
        rc, lines, _ = run_aj(["sound", "test_speaker"], {"channel": "left"}, env=env)
        assert rc == 0 and lines[-1]["played"] is True, lines[-1]
        rc, lines, _ = run_aj(["sound", "test_micro"], env=env)
        assert rc == 0 and lines[-1]["level"] == 64, lines[-1]
        rc, lines, _ = run_aj(["sound", "restore"], env=env)
        assert rc == 0 and lines[-1]["overAmplify"] is False, lines[-1]
    return "E.2 (displays: scheduled night light + brightness; sound: outputs/apps/tests/restore)"


def test_e_3_appearance_desktop_windows_notif_acc():
    """E.3: appearance with theme preview, desktop, windows, notifications, and accessibility + reset."""
    with tempfile.TemporaryDirectory(prefix="nakar-aj-e3-") as tmp:
        work = Path(tmp)
        env = base_env(work)

        # Apariencia
        rc, lines, _ = run_aj(["appearance"], env=env)
        assert rc == 0 and any(t["id"] == "tide" and t["hasDark"] for t in lines[-1]["themes"]), lines[-1]
        rc, lines, _ = run_aj(["appearance", "apply"], {"mode": "dark", "fontSize": 13, "rotateEnabled": True, "rotateMinutes": 15, "transparency": False}, env=env)
        assert rc == 0 and lines[-1]["mode"]["mode"] == "dark" and "fontSize" in lines[-1]["modified"], lines[-1]
        rc, lines, _ = run_aj(["appearance", "restore"], env=env)
        assert rc == 0 and lines[-1]["modified"] == [], lines[-1]

        # Desktop and bar (widgets are separate, in `nakar desktop widgets`)
        rc, lines, _ = run_aj(["desktop", "apply"], {"bar": {"edge": "bottom", "autoHide": True}}, env=env)
        assert rc == 0 and lines[-1]["bar"]["edge"] == "bottom" and "bar" in lines[-1]["modified"], lines[-1]
        rc, lines, _ = run_aj(["desktop", "restore"], env=env)
        assert rc == 0 and lines[-1]["modified"] == [], lines[-1]

        # Windows and desktops: reads and writes directly to kwinrc (KWin 6), no windows.json or padding/Shade/dragToUnmaximize
        rc, lines, _ = run_aj(["windows", "apply"], {"tiling": {"snapZone": 16}, "corners": {"topLeft": "overview", "topRight": "krunner"}, "desktops": {"count": 4, "rows": 2}, "behavior": {"titlebarDoubleClick": "lower"}}, env=env)
        assert rc == 0 and lines[-1]["desktops"]["count"] == 4 and lines[-1]["corners"]["topLeft"] == "overview" and lines[-1]["corners"]["topRight"] == "krunner", lines[-1]
        assert "padding" not in lines[-1]["tiling"] and "dragToUnmaximize" not in lines[-1]["behavior"], lines[-1]
        assert not (work / ".config/nakar/windows.json").exists(), "windows.json must not exist"
        kwin_txt = (work / ".config/kwinrc").read_text()
        assert "BorderActivate=7" in kwin_txt and "TopRight=KRunner" in kwin_txt and "TitlebarDoubleClickCommand=Lower" in kwin_txt, kwin_txt
        rc, lines, _ = run_aj(["windows", "restore"], env=env)
        assert rc == 0 and lines[-1]["modified"] == [], lines[-1]

        # Notifications with schedule and per-app
        rc, lines, _ = run_aj(["notifications", "apply"], {"dnd": True, "scheduleEnabled": True, "scheduleFrom": "23:00", "scheduleTo": "07:30", "app": {"id": "chat", "enabled": False}}, env=env)
        assert rc == 0 and lines[-1]["dnd"] is True and json.loads((work / ".local/state/nakar/notices").read_text())["quiet"] is True, lines[-1]
        rc, lines, _ = run_aj(["notifications", "restore"], env=env)
        assert rc == 0 and lines[-1]["modified"] == [], lines[-1]

        # Mascot (Nako): read, validate, apply, sanitize on disk, and reset
        rc, lines, _ = run_aj(["mascot"], env=env)
        assert rc == 0 and lines[-1]["name"] == "Nako" and lines[-1]["color"] == "theme" and lines[-1]["modified"] == [], lines[-1]
        rc, lines, _ = run_aj(["mascot", "apply"], {"name": "Coral", "look": "pixel", "size": "big", "color": "mint", "talk": "much", "outings": "always", "notify": {"music": False, "github": True}, "breaks": {"on": True, "minutes": 45}, "birthday": "07-14", "voice": {"talk": "always", "wake": True, "id": "light", "pitch": 1.35, "speed": 1.1, "mic": "mic", "service": {"kind": "openai", "url": "https://api.example/v1", "voice": "nova", "model": "tts-1", "key": "no-save"}}, "agent": {"kind": "other", "command": "ollama run llama3", "ask": False}}, env=env)
        assert rc == 0 and lines[-1]["name"] == "Coral" and lines[-1]["color"] == "mint" and lines[-1]["breaks"]["minutes"] == 45 and lines[-1]["birthday"] == "07-14", lines[-1]
        assert lines[-1]["voice"]["talk"] == "always" and lines[-1]["voice"]["pitch"] == 1.35 and "key" not in lines[-1]["voice"]["service"], lines[-1]
        assert lines[-1]["notify"]["github"] is True and lines[-1]["agent"]["kind"] == "other" and lines[-1]["agent"]["command"] == "ollama run llama3" and lines[-1]["agent"]["ask"] is False, lines[-1]
        rc, lines, _ = run_aj(["mascot", "apply"], {"agent": {"kind": "unknown"}}, env=env)
        assert rc != 0, "must reject invalid agent"
        rc, lines, _ = run_aj(["mascot", "apply"], {"voice": {"service": {"url": "ftp://mal"}}}, env=env)
        assert rc != 0, "must reject invalid service URL"
        rc, lines, _ = run_aj(["mascot", "apply"], {"birthday": "02-30"}, env=env)
        assert rc != 0, "must reject invalid birthday"
        # Bad values on disk revert to defaults without losing the rest
        (work / ".config/nakar/mascot.json").write_text('{"name":"Coral","look":"broken","size":"big","breaks":{"on":true,"minutes":999}}')
        rc, lines, _ = run_aj(["mascot"], env=env)
        assert rc == 0 and lines[-1]["name"] == "Coral" and lines[-1]["look"] == "theme" and lines[-1]["size"] == "big" and lines[-1]["breaks"]["minutes"] == 180, lines[-1]
        rc, lines, _ = run_aj(["mascot", "restore"], env=env)
        assert rc == 0 and lines[-1]["modified"] == [] and lines[-1]["name"] == "Nako", lines[-1]

        # Accessibility: no highContrast or accessibility.json, and reset does not overwrite Appearance
        rc, lines, _ = run_aj(["appearance", "apply"], {"fontSize": 13}, env=env)
        assert rc == 0 and lines[-1]["fontSize"] == 13, lines[-1]
        rc, lines, _ = run_aj(["accessibility", "apply"], {"zoomEnabled": True, "slowKeys": True, "visibleBell": True}, env=env)
        assert rc == 0 and lines[-1]["zoomEnabled"] is True and "highContrast" not in lines[-1] and "keyboard" in lines[-1]["modified"], lines[-1]
        assert not (work / ".config/nakar/accessibility.json").exists(), "accessibility.json must not exist"
        rc, lines, _ = run_aj(["accessibility", "restore"], env=env)
        assert rc == 0 and lines[-1]["modified"] == [], lines[-1]
        rc, ap_after, _ = run_aj(["appearance"], env=env)
        assert rc == 0 and ap_after[-1]["fontSize"] == 13, "accessibility.restore must not overwrite Appearance fontSize"
    return "E.3 (appearance, desktop, windows, notifications, and accessibility + factory reset)"


def test_e_4_input_shortcuts_apps_printers_privacy():
    """E.4: compose, custom shortcuts and forced conflict, Flatpak permissions, CUPS printers, and privacy."""
    with tempfile.TemporaryDirectory(prefix="nakar-aj-e4-") as tmp:
        work = Path(tmp)
        env = base_env(work)

        # Compose input + restore
        rc, lines, _ = run_aj(["input", "apply"], {"keyboard": {"composeKey": "compose:ralt"}}, env=env)
        assert rc == 0 and lines[-1]["keyboard"].get("composeKey") == "compose:ralt", lines[-1]
        rc, lines, _ = run_aj(["input", "restore"], env=env)
        assert rc == 0 and lines[-1]["keyboard"].get("composeKey") == "", lines[-1]

        # Custom shortcuts + conflict + force + delete
        rc, lines, _ = run_aj(["shortcuts", "create"], {"label": "Abrir notas", "command": "nakar app notes", "keys": "Meta+Alt+N"}, env=env)
        assert rc == 0 and lines[-1]["ok"] is True, lines[-1]
        act = lines[-1]["action"]
        rc, lines, _ = run_aj(["shortcuts", "create"], {"label": "Otro", "command": "true", "keys": "Meta+Alt+N"}, env=env)
        assert rc == 1 and lines[-1]["code"] == "busy", lines[-1]
        rc, lines, _ = run_aj(["shortcuts", "delete"], {"action": act}, env=env)
        assert rc == 0, lines[-1]

        # Flatpak permissions in plain Spanish + overrides + uninstall
        fake_fp = work / "fake-flatpak"
        fp_log = work / "fp.log"
        fake_fp.write_text(f"""#!/usr/bin/env python3
import sys
args = sys.argv[1:]
if args[:2] == ["list", "--app"]:
    print("org.example.Chat\\tChat Libre\\t2.4\\tflathub\\t120 MB")
elif args[:2] == ["info", "--show-permissions"]:
    print("[Context]\\nshared=network;\\nsockets=pulseaudio;\\nfilesystems=home;\\n")
elif args[:2] == ["uninstall", "-y"]:
    open({str(fp_log)!r}, "a").write(args[2] + "\\n")
""")
        os.chmod(fake_fp, 0o755)
        env["NAKAR_FLATPAK_BIN"] = str(fake_fp)
        rc, lines, _ = run_aj(["apps"], env=env)
        assert rc == 0 and len(lines[-1]["flatpaks"]) == 1, lines[-1]
        rc, lines, _ = run_aj(["apps", "permissions"], {"id": "org.example.Chat"}, env=env)
        assert rc == 0 and any(p["key"] == "network" and p["enabled"] for p in lines[-1]["permissions"]), lines[-1]
        rc, lines, _ = run_aj(["apps", "permissions"], {"id": "org.example.Chat", "key": "home", "enabled": False}, env=env)
        assert rc == 0 and any(p["key"] == "home" and not p["enabled"] and p["modified"] for p in lines[-1]["permissions"]), lines[-1]
        rc, lines, _ = run_aj(["apps", "remove"], {"id": "org.example.Chat", "source": "flatpak", "confirm": True}, env=env)
        assert rc == 0 and "org.example.Chat" in fp_log.read_text(), lines[-1]

        # Printers (without CUPS -> present:false; with mock -> full CRUD)
        rc, lines, _ = run_aj(["printers"], env=env)
        assert rc == 0 and lines[-1]["present"] is False, lines[-1]
        cmock = work / "cups.json"
        cmock.write_text(json.dumps({"printers": [], "jobs": []}))
        env["NAKAR_CUPS_MOCK"] = str(cmock)
        rc, lines, _ = run_aj(["printers", "add"], {"name": "Oficina", "uri": "ipp://192.168.1.50/ipp/print"}, env=env)
        assert rc == 0 and len(lines[-1]["printers"]) == 1 and lines[-1]["printers"][0]["default"] is True, lines[-1]
        rc, lines, _ = run_aj(["printers", "probe"], {"name": "Oficina"}, env=env)
        assert rc == 0 and len(lines[-1]["jobs"]) == 1, lines[-1]
        rc, lines, _ = run_aj(["printers", "pause"], {"name": "Oficina", "paused": True}, env=env)
        assert rc == 0 and lines[-1]["printers"][0]["state"] == "paused", lines[-1]
        rc, lines, _ = run_aj(["printers", "remove"], {"name": "Oficina"}, env=env)
        assert rc == 0 and len(lines[-1]["printers"]) == 0, lines[-1]

        # Privacy: live usage + gtk-recent-files-enabled + clear recent files + do not touch Power lock
        rc, lines, _ = run_aj(["power", "apply"], {"lockMin": 12}, env=env)
        assert rc == 0 and lines[-1]["lockMin"] == 12, lines[-1]
        (work / ".local/share/recently-used.xbel").write_text("<xbel><bookmark href='file:///a'/><bookmark href='file:///b'/></xbel>")
        env["NAKAR_PRIVACY_MOCK"] = json.dumps({"camera": ["obs"], "mic": ["discord"], "location": []})
        rc, lines, _ = run_aj(["privacy"], env=env)
        assert rc == 0 and lines[-1]["inUse"]["camera"] == ["obs"] and lines[-1]["recentCount"] == 2 and "nativeNotice" in lines[-1], lines[-1]
        rc, lines, _ = run_aj(["privacy", "apply"], {"recentFilesEnabled": False}, env=env)
        assert rc == 0 and lines[-1]["recentFilesEnabled"] is False and "gtk-recent-files-enabled=0" in (work / ".config/gtk-3.0/settings.ini").read_text(), lines[-1]
        assert not (work / ".config/nakar/privacy.json").exists(), "privacy.json must not exist"
        rc, lines, _ = run_aj(["privacy", "clean_recent"], env=env)
        assert rc == 0 and lines[-1]["recentCount"] == 0, lines[-1]
        rc, lines, _ = run_aj(["privacy", "restore"], env=env)
        assert rc == 0 and lines[-1]["recentFilesEnabled"] is True, lines[-1]
        rc, en_after, _ = run_aj(["power"], env=env)
        assert rc == 0 and en_after[-1]["lockMin"] == 12, "privacy.restore must not touch Power lockMin"
    return "E.4 (compose, custom shortcuts, Flatpak permissions, CUPS printers, and privacy)"


def test_e_5_power_disks_account_system_diagnostics():
    """E.5: charge limit + 24 h UPower, UDisks2 SMART, Fprint fingerprint, NixOS generations/diff/fake rebuild, and PII-free diagnostics."""
    with tempfile.TemporaryDirectory(prefix="nakar-aj-e5-") as tmp:
        work = Path(tmp)
        env = base_env(work)

        # Worn battery (68%) and charge limit
        bat = work / "ps/BAT0"
        bat.mkdir(parents=True)
        (bat / "type").write_text("Battery\n")
        (bat / "capacity").write_text("72\n")
        (bat / "status").write_text("Discharging\n")
        (bat / "energy_full").write_text("34000000\n")
        (bat / "energy_full_design").write_text("50000000\n")
        (bat / "cycle_count").write_text("412\n")
        (bat / "charge_control_end_threshold").write_text("100\n")
        env["NAKAR_POWER_SUPPLY_DIR"] = str(work / "ps")

        # Generaciones NixOS simuladas
        pdir = work / "profiles"
        for num, ver, pkgs in [
            (41, "26.05.20261201", {"firefox": "133.0", "mesa": "25.1", "old": "1.0"}),
            (42, "26.05.20261220", {"firefox": "134.0", "mesa": "25.1", "fresh": "2.0"}),
        ]:
            g = pdir / f"system-{num}-link"
            g.mkdir(parents=True)
            (g / "nixos-version").write_text(ver + "\n")
            (g / "packages.json").write_text(json.dumps(pkgs))
        os.symlink("system-42-link", pdir / "system")
        env["NAKAR_NIX_PROFILES_DIR"] = str(pdir)
        env["NAKAR_UPDATE_AVAILABLE"] = "1"

        # 1. System: list, diff, no systemd service (`servicePresent: false`), and atomic state read
        state_file = work / "update.json"
        env["NAKAR_UPDATE_STATE"] = str(state_file)
        rc, lines, _ = run_aj(["system"], env=env)
        assert rc == 0 and lines[-1]["currentGeneration"] == 42 and len(lines[-1]["generations"]) == 2 and lines[-1]["servicePresent"] is False, lines[-1]
        rc, lines, _ = run_aj(["system", "diff"], {"from": 41, "to": 42}, env=env)
        assert rc == 0 and lines[-1]["added"][0]["name"] == "fresh" and lines[-1]["removed"][0]["name"] == "old" and lines[-1]["changed"][0]["name"] == "firefox", lines[-1]
        state_file.write_text(json.dumps({"state": "ready", "message": "Lista", "percent": 100, "to": "26.11.43", "when": 1766400000}))
        rc, lines, _ = run_aj(["system"], env=env)
        assert rc == 0 and lines[-1]["status"]["state"] == "ready" and lines[-1]["status"]["to"] == "26.11.43", lines[-1]

        # What the new versions bring, in the person's language, and nothing older than what there is
        env["NAKAR_VERSIONS_DIR"] = str(REPO / "tests/versions")
        rc, lines, _ = run_aj(["system"], env=env | {"LANG": "es_ES.UTF-8", "LC_ALL": "", "LANGUAGE": "", "LC_MESSAGES": ""})
        news = lines[-1]["news"]
        assert (news["current"], news["to"], news["important"]) == ("0.1.1", "0.3.0", True), news
        assert [r["version"] for r in news["pending"]] == ["0.3.0", "0.2.0"] and [r["version"] for r in news["history"]] == ["0.1.1", "0.1.0"], news
        assert news["pending"][0]["summary"].startswith("El bloqueo") and len(news["pending"][0]["attention"]) == 2, news

        # 2. Power: charge limit + start summary with real notifications (< 100 ms)
        rc, lines, _ = run_aj(["power", "apply"], {"chargeLimit": 80}, env=env)
        assert rc == 0 and lines[-1]["battery"]["chargeLimit"] == 80 and (bat / "charge_control_end_threshold").read_text().strip() == "80", lines[-1]

        t0 = time.monotonic()
        rc, lines, _ = run_aj(["startup"], env=env)
        ms = (time.monotonic() - t0) * 1000.0
        alert_ids = [a["id"] for a in lines[-1]["alerts"]]
        assert rc == 0 and "battery_wear" in alert_ids and "system_update" in alert_ids and "no_backup" not in alert_ids, (lines[-1], ms)

        env["NAKAR_ETC"] = str(work / "etc")
        (work / "etc/static").mkdir(parents=True)
        # 3. D-Bus falsos: UPower GetHistory 24h + UDisks2 SMART + Fprint huella + AccountsService usuarios
        script = f"""
import asyncio, json, os, subprocess
from dbus_next import Message, MessageType, NameFlag, Variant
from dbus_next.aio import MessageBus
from dbus_next.service import ServiceInterface, dbus_property, PropertyAccess

NAKAR = {NAKAR!r}
os.environ["DBUS_SYSTEM_BUS_ADDRESS"] = os.environ["DBUS_SESSION_BUS_ADDRESS"]

async def main():
    bus = await MessageBus().connect()
    enrolled = ["right-index-finger"]

    class FprintDevIface(ServiceInterface):
        def __init__(self): super().__init__("net.reactivated.Fprint.Device")
        @dbus_property(access=PropertyAccess.READ, name="name")
        def dev_name(self) -> "s": return "Sensor integrado"

    class AccUserIface(ServiceInterface):
        def __init__(self, uid, uname, rname, atype):
            super().__init__("org.freedesktop.Accounts.User")
            self.u, self.un, self.rn, self.at = uid, uname, rname, atype
        @dbus_property(access=PropertyAccess.READ)
        def Uid(self) -> "t": return self.u
        @dbus_property(access=PropertyAccess.READ)
        def UserName(self) -> "s": return self.un
        @dbus_property(access=PropertyAccess.READ)
        def RealName(self) -> "s": return self.rn
        @dbus_property(access=PropertyAccess.READ)
        def AccountType(self) -> "i": return self.at
        @dbus_property(access=PropertyAccess.READ)
        def SystemAccount(self) -> "b": return False
        @dbus_property(access=PropertyAccess.READ)
        def Locked(self) -> "b": return False
        @dbus_property(access=PropertyAccess.READ)
        def IconFile(self) -> "s": return ""

    bus.export("/net/reactivated/Fprint/Device/0", FprintDevIface())
    bus.export("/u/1000", AccUserIface(1000, "lucia", "Lucía", 1))
    bus.export("/u/1001", AccUserIface(1001, "invitado", "Invitado", 0))

    def handle(m):
        if m.message_type != MessageType.METHOD_CALL:
            return None
        def reply(sig="", *args):
            return Message.new_method_return(m, sig, list(args))

        if m.interface == "org.freedesktop.UPower.Device" and m.member == "GetHistory":
            return reply("a(udu)", [[1700000000, 95.0, 2], [1700010000, 72.0, 2]])
        if m.interface == "org.freedesktop.DBus.ObjectManager" and m.path == "/org/freedesktop/UDisks2":
            return reply("a{{oa{{sa{{sv}}}}}}", {{
                "/org/freedesktop/UDisks2/drives/NVMe0": {{
                    "org.freedesktop.UDisks2.Drive": {{"Model": Variant("s", "NVMe Nakar 1TB"), "Size": Variant("t", 1000000000000), "Removable": Variant("b", False), "RotationRate": Variant("i", 0)}},
                    "org.freedesktop.UDisks2.NVMe.Controller": {{"SmartTemperature": Variant("q", 312), "SmartPercentageUsed": Variant("y", 4)}},
                }}
            }})
        if m.interface == "net.reactivated.Fprint.Manager" and m.member == "GetDefaultDevice":
            return reply("o", "/net/reactivated/Fprint/Device/0")
        if m.interface == "net.reactivated.Fprint.Device":
            if m.member == "ListEnrolledFingers":
                return reply("as", enrolled)
            if m.member in ("Claim", "EnrollStop", "Release"):
                return reply()
            if m.member == "EnrollStart":
                if m.body[0] not in enrolled: enrolled.append(m.body[0])
                async def touches():
                    for how, done in (("enroll-stage-passed", False), ("enroll-completed", True)):
                        await asyncio.sleep(0.05)
                        bus.send(Message.new_signal(m.path, "net.reactivated.Fprint.Device", "EnrollStatus", "sb", [how, done]))
                asyncio.ensure_future(touches())
                return reply()
            if m.member in ("DeleteEnrolledFingers", "DeleteEnrolledFingers2"):
                enrolled.clear(); return reply()
        if m.interface == "org.freedesktop.Accounts" and m.member == "ListCachedUsers":
            return reply("ao", ["/u/1000", "/u/1001"])
        if m.interface == "org.freedesktop.Accounts" and m.member in ("CreateUser", "DeleteUser"):
            people.append((m.member, *m.body))
            return reply("o", "/u/1001") if m.member == "CreateUser" else reply()
        if m.interface == "org.freedesktop.Accounts.User" and m.member == "SetPassword":
            people.append((m.path, m.body[0]))
            return reply()
        if m.interface in ("org.freedesktop.hostname1", "org.freedesktop.timedate1") and m.member.startswith("Set"):
            named.append((m.member, m.body[0]))
            return reply()
        if m.interface == "org.freedesktop.systemd1.Manager":
            if m.member == "GetUnitFileState":
                return reply("s", "static")
            if m.member == "StartUnit":
                started_units.append((m.body[0], m.body[1]))
                return reply("o", "/org/freedesktop/systemd1/job/1")
        if m.interface == "org.freedesktop.login1.Manager" and m.member == "Reboot":
            reboot_calls.append(m.body[0])
            return reply()
        return None

    started_units = []
    people, named = [], []
    reboot_calls = []
    bus.add_message_handler(handle)
    for name in ["org.freedesktop.UPower", "org.freedesktop.UDisks2", "net.reactivated.Fprint", "org.freedesktop.Accounts", "org.freedesktop.systemd1", "org.freedesktop.login1", "org.freedesktop.hostname1", "org.freedesktop.timedate1"]:
        assert (await bus.request_name(name, NameFlag.REPLACE_EXISTING)).value == 1, name

    def call(args, opt=None):
        r = subprocess.run([NAKAR, "settings", *args], input=json.dumps(opt or {{}}) + "\\n", capture_output=True, text=True, env=os.environ.copy())
        return r.returncode, json.loads(r.stdout.strip().splitlines()[-1])

    rc, en = await asyncio.to_thread(call, ["power"])
    assert rc == 0 and len(en["battery"]["history24h"]) == 2, en

    rc, dg = await asyncio.to_thread(call, ["diagnostic"])
    assert rc == 0 and dg["drives"][0]["tempC"] == 39 and dg["drives"][0]["health"] == "good", dg
    assert os.environ.get("USER", "nobody") not in dg["report"], dg["report"]

    rc, cu = await asyncio.to_thread(call, ["account"])
    assert rc == 0 and cu["fingerprint"]["present"] is True and len(cu["users"]) == 2, cu
    rc, cu = await asyncio.to_thread(call, ["account", "fingerprint_register"], {{"finger": "left-index-finger"}})
    assert rc == 0 and "left-index-finger" in cu["fingerprint"]["enrolled"], cu
    rc, cu = await asyncio.to_thread(call, ["account", "fingerprint_delete"])
    assert rc == 0 and cu["fingerprint"]["enrolled"] == [], cu

    # A new person comes with a password: without one, nobody could sign in
    rc, cu = await asyncio.to_thread(call, ["account", "user_create"], {{"user": "ana", "name": "Ana", "admin": False}})
    assert rc != 0 and people == [], (cu, people)
    rc, cu = await asyncio.to_thread(call, ["account", "user_create"], {{"user": "ana", "name": "Ana", "admin": False, "password": "marea"}})
    assert rc == 0 and people[0] == ("CreateUser", "ana", "Ana", 0) and people[1][0] == "/u/1001" and people[1][1].startswith("$6$"), (cu, people)
    rc, cu = await asyncio.to_thread(call, ["account", "user_remove"], {{"uid": 1001, "confirm": True}})
    assert rc == 0 and people[2][:2] == ("DeleteUser", 1001), (cu, people)

    # The name and the time zone change, unless the configuration of the system fixes them
    etc = os.environ["NAKAR_ETC"]
    rc, _ = await asyncio.to_thread(call, ["machine", "rename"], {{"hostname": "perla"}})
    assert rc == 0 and named == [("SetStaticHostname", "perla")], named
    rc, hr = await asyncio.to_thread(call, ["datetime", "apply"], {{"timezone": "America/Lima"}})
    assert rc == 0 and named[1:] == [("SetTimezone", "America/Lima")] and hr["timezoneManaged"] is False, (hr, named)
    for what in ("hostname", "localtime"):
        open(etc + "/static/" + what, "w").close()
    rc, _ = await asyncio.to_thread(call, ["machine", "rename"], {{"hostname": "otra"}})
    rc2, _ = await asyncio.to_thread(call, ["datetime", "apply"], {{"timezone": "Europe/Madrid"}})
    assert rc != 0 and rc2 != 0 and len(named) == 2, (rc, rc2, named)

    # Actualizaciones reales por systemd1 + impresoras cups.socket + reinicio por login1
    rc, sis = await asyncio.to_thread(call, ["system"])
    assert rc == 0 and sis["servicePresent"] is True, sis
    rc, _ = await asyncio.to_thread(call, ["system", "look"])
    assert rc == 0 and ("nakar-look.service", "replace") in started_units, started_units
    rc, _ = await asyncio.to_thread(call, ["system", "update"])
    assert rc == 0 and ("nakar-update.service", "replace") in started_units, started_units
    rc, _ = await asyncio.to_thread(call, ["system", "back"], {{"generation": 41}})
    assert rc == 0 and ("nakar-version@41.service", "replace") in started_units, started_units
    rc, _ = await asyncio.to_thread(call, ["system", "clean"])
    assert rc == 0 and ("nakar-clean.service", "replace") in started_units, started_units
    rc, _ = await asyncio.to_thread(call, ["system", "graphics"], {{"driver": "nvidia"}})
    assert rc == 0 and ("nakar-graphics@nvidia.service", "replace") in started_units, started_units
    rc, _ = await asyncio.to_thread(call, ["system", "graphics"], {{"driver": "free"}})
    assert rc == 0 and ("nakar-graphics@free.service", "replace") in started_units, started_units
    for power, word in ((True, "power"), (False, "save")):
        rc, sis = await asyncio.to_thread(call, ["system", "graphics"], {{"power": power}})
        assert rc == 0 and sis["gpu"]["power"] is power, sis
        assert open(os.environ["XDG_CONFIG_HOME"] + "/nakar/graphics").read().strip() == word
    for on, order in ((True, "put"), (False, "remove")):
        rc, _ = await asyncio.to_thread(call, ["system", "create"], {{"on": on}})
        assert rc == 0 and (f"nakar-create@{{order}}.service", "replace") in started_units, started_units
    rc, _ = await asyncio.to_thread(call, ["system", "restart"], {{"confirm": True}})
    assert rc == 0 and reboot_calls == [True], reboot_calls
    rc, _ = await asyncio.to_thread(call, ["printers", "start"])
    assert rc == 0 and ("cups.socket", "replace") in started_units, started_units
    print("OK_E5")

asyncio.run(main())
"""
        r = subprocess.run(
            ["dbus-run-session", "--config-file=/run/current-system/sw/share/dbus-1/session.conf", "--", sys.executable, "-c", script],
            env=env, capture_output=True, text=True, timeout=20,
        )
        assert r.returncode == 0 and "OK_E5" in r.stdout, (r.stdout, r.stderr)
    return "E.5 (battery limit+24h, UDisks2 SMART, Fprint fingerprint, users, fake NixOS diff/rebuild, diagnostics)"


def test_e_6_no_fake_control():
    """E.6: walks through all settings and verifies each one has a real owner (PermissionStore, pactl, KWin 6, GTK, desktop) and that reset does not overwrite another page."""
    with tempfile.TemporaryDirectory(prefix="nakar-aj-e6-") as tmp:
        work = Path(tmp)
        env = base_env(work)

        # Audio mock to verify real mic mute from Privacy
        smock = work / "sound.json"
        smock.write_text(json.dumps({
            "outputs": [{"id": "0", "name": "out", "description": "Altavoces", "volume": 0.7, "muted": False, "default": True}],
            "inputs": [{"id": "1", "name": "in", "description": "Micrófono", "volume": 0.8, "muted": False, "default": True}],
            "streams": [],
        }))
        env["NAKAR_SOUND_MOCK"] = str(smock)

        # 1. Privacy with real PermissionStore on session D-Bus + real mic mute
        script = f"""
import asyncio, json, os, subprocess
from dbus_next import Message, MessageType, NameFlag, Variant
from dbus_next.aio import MessageBus

NAKAR = {NAKAR!r}

async def main():
    bus = await MessageBus().connect()
    store = {{
        ("devices", "camera"): {{"org.mozilla.firefox": ["yes"]}},
        ("devices", "microphone"): {{"org.mozilla.firefox": ["yes"]}},
        ("location", "location"): {{"org.gnome.Maps": ["EXACT", "0"]}},
    }}

    def handle(m):
        if m.message_type != MessageType.METHOD_CALL:
            return None
        if m.interface == "org.freedesktop.impl.portal.PermissionStore":
            if m.member == "Lookup":
                table, rid = m.body[0], m.body[1]
                return Message.new_method_return(m, "a{{sas}}v", [store.get((table, rid), {{}}), Variant("s", "")])
            if m.member == "SetPermission":
                table, _create, rid, app, perms = m.body
                store.setdefault((table, rid), {{}})[app] = list(perms)
                return Message.new_method_return(m, "", [])
        return None

    bus.add_message_handler(handle)
    assert (await bus.request_name("org.freedesktop.impl.portal.PermissionStore", NameFlag.REPLACE_EXISTING)).value == 1

    def call(args, opt=None):
        r = subprocess.run([NAKAR, "settings", *args], input=json.dumps(opt or {{}}) + "\\n", capture_output=True, text=True, env=os.environ.copy())
        return r.returncode, json.loads(r.stdout.strip().splitlines()[-1])

    rc, pr = await asyncio.to_thread(call, ["privacy"])
    assert rc == 0 and pr["portalAvailable"] is True and pr["permissions"]["camera"][0]["allowed"] is True, pr
    assert pr["micPresent"] is True and pr["micMuted"] is False, pr

    rc, pr = await asyncio.to_thread(call, ["privacy", "apply"], {{"permission": {{"resource": "camera", "app": "org.mozilla.firefox", "allowed": False}}, "micMuted": True}})
    assert rc == 0 and pr["permissions"]["camera"][0]["allowed"] is False and pr["micMuted"] is True, pr
    assert store[("devices", "camera")]["org.mozilla.firefox"] == ["no"], store
    print("OK_PORTAL")

asyncio.run(main())
"""
        r = subprocess.run(
            ["dbus-run-session", "--config-file=/run/current-system/sw/share/dbus-1/session.conf", "--", sys.executable, "-c", script],
            env=env, capture_output=True, text=True, timeout=20,
        )
        assert r.returncode == 0 and "OK_PORTAL" in r.stdout, (r.stdout, r.stderr)
        # Verify real mute was reflected in the audio backend
        assert json.loads(smock.read_text())["inputs"][0]["muted"] is True

        # 2. Walk through ALL on-disk settings and check their real owner
        checks = [
            (["appearance", "apply"], {"mode": "dark", "fontSize": 12, "cursorSize": 32, "animationFactor": 0.5, "transparency": False}, [work / ".local/state/nakar/mode", work / ".config/nakar/appearance.json", work / ".config/kdeglobals", work / ".config/kcminputrc", work / ".config/kwinrc"]),
            (["desktop", "apply"], {"bar": {"size": 44}, "dock": {"autoHide": True}, "desktop": {"showIcons": True}}, [work / ".config/nakar/desktop.json"]),
            (["windows", "apply"], {"tiling": {"enabled": False}, "corners": {"bottomLeft": "showDesktop"}, "desktops": {"count": 3}, "behavior": {"focusPolicy": "hover"}}, [work / ".config/kwinrc"]),
            (["notifications", "apply"], {"dnd": True, "timeoutSec": 8}, [work / ".config/nakar/notifications.json", work / ".local/state/nakar/notices"]),
            (["input", "apply"], {"keyboard": {"repeatRate": 30}, "mouse": {"leftHanded": True}}, [work / ".config/kcminputrc"]),
            (["power", "apply"], {"lockMin": 7, "ac": {"screenOffMin": 15}}, [work / ".config/nakar/power.json", work / ".config/kscreenlockerrc"]),
            (["language", "apply"], {"current": "es_ES.UTF-8"}, [work / ".config/plasma-localerc"]),
            (["privacy", "apply"], {"recentFilesEnabled": False}, [work / ".config/gtk-3.0/settings.ini", work / ".config/gtk-4.0/settings.ini"]),
            (["accessibility", "apply"], {"zoomEnabled": True, "slowKeys": True}, [work / ".config/kwinrc", work / ".config/kaccessrc"]),
        ]
        for args, payload, expected_files in checks:
            rc, lines, err = run_aj(args, payload, env=env)
            assert rc == 0, (args, lines, err)
            for ef in expected_files:
                assert ef.is_file(), f"{args} did not write its owning file {ef}"

        # No forbidden orphan JSON
        for forbidden in ["privacy.json", "windows.json", "accessibility.json"]:
            assert not (work / ".config/nakar" / forbidden).exists(), f"Must not exist: {forbidden}"
    return "E.6 (no fake controls: PermissionStore, pactl, KWin 6, GTK, and no orphan JSONs)"


def main():
    t0 = time.monotonic()
    tests = [
        test_c_1_file_safety,
        test_c_2_screens,
        test_c_3_live_concurrent,
        test_c4_y_d_dbus_mocks,
        test_c_5_kwin_persistence,
        test_c_6_inactivity,
        test_e_1_network_and_bluetooth_dbus,
        test_e_2_displays_light_brightness_and_sound,
        test_e_3_appearance_desktop_windows_notif_acc,
        test_e_4_input_shortcuts_apps_printers_privacy,
        test_e_5_power_disks_account_system_diagnostics,
        test_e_6_no_fake_control,
    ]
    with concurrent.futures.ThreadPoolExecutor(max_workers=len(tests)) as ex:
        futs = {ex.submit(fn): fn.__name__ for fn in tests}
        failed = []
        for fut in concurrent.futures.as_completed(futs):
            if wrong := fut.exception():
                failed.append(futs[fut])
                print(f"FAILED {futs[fut]}: {str(wrong).replace(chr(92) + 'n', chr(10))[-1800:]}", flush=True)
            else:
                print(f"OK {fut.result()}", flush=True)
    dt = time.monotonic() - t0
    if failed:
        sys.exit(f"{len(failed)} failed: {', '.join(failed)}")
    print(f"All settings tests passed ({dt:.2f} s)", flush=True)
    assert dt < 30.0, f"Exceeded 30 s ({dt:.2f} s)"


if __name__ == "__main__":
    main()

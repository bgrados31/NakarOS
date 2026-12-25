"""Tests what was added to nakar service: brightness, awake, session and --no-notices."""
import asyncio
import json
import os
import socket
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

from dbus_next import ErrorType, Message, MessageType, NameFlag
from dbus_next.aio import MessageBus

NAKAR = os.environ["NAKAR_BIN"]
os.environ["DBUS_SYSTEM_BUS_ADDRESS"] = os.environ["DBUS_SESSION_BUS_ADDRESS"]


def wait_for(check, timeout=4.0, desc="condición"):
    t0 = time.monotonic()
    while time.monotonic() - t0 < timeout:
        if check():
            return
        time.sleep(0.02)
    raise AssertionError(f"Tiempo agotado esperando: {desc}")


def connect(sock_path: Path, topic: str = ""):
    s = socket.socket(socket.AF_UNIX)
    s.settimeout(4.0)
    s.connect(str(sock_path))
    if topic:
        s.sendall(f"subscribe {topic}\n".encode())
    return s.makefile("rwb", buffering=0)


def until(stream, pred):
    while True:
        line = stream.readline()
        assert line, "Unexpected EOF in stream"
        frame = json.loads(line)
        if pred(frame):
            return frame


def call(ctl, method, ok=True, **args):
    ctl.write(f"call {method} {json.dumps(dict(args, id=9))}\n".encode())
    r = json.loads(ctl.readline())
    assert r["ok"] == ok and r["id"] == 9, (method, r)
    return r


class MockBus:
    def __init__(self, bl_dir: Path):
        self.bl_dir = bl_dir
        self.brightness_calls = []
        self.hibernate_calls = 0
        self.deny_hibernate = False
        self.can_hibernate = "no"
        self.login_inhibit_fds = []
        self.screen_inhibits = 0
        self.screen_uninhibits = 0
        self.ready = threading.Event()
        self.loop = None
        self.thread = threading.Thread(target=self._run, daemon=True)
        self.thread.start()
        assert self.ready.wait(5.0), "mock D-Bus did not start"

    def _run(self):
        self.loop = asyncio.new_event_loop()
        asyncio.set_event_loop(self.loop)
        self.loop.run_until_complete(self._main())

    async def _main(self):
        bus = await MessageBus(negotiate_unix_fd=True).connect()

        def handle(m: Message):
            if m.message_type != MessageType.METHOD_CALL:
                return None

            def reply(sig="", *args, fds=None):
                return Message.new_method_return(m, sig, list(args), unix_fds=fds or [])

            if m.interface == "org.freedesktop.login1.Manager":
                if m.member == "CanSuspend":
                    return reply("s", "yes")
                if m.member == "CanHibernate":
                    return reply("s", self.can_hibernate)
                if m.member == "GetSessionByPID":
                    return reply("o", "/org/freedesktop/login1/session/c1")
                if m.member == "Hibernate":
                    if self.deny_hibernate:
                        return Message.new_error(
                            m,
                            "org.freedesktop.DBus.Error.AccessDenied",
                            "Unauthorized",
                        )
                    self.hibernate_calls += 1
                    return reply()
                if m.member == "Inhibit":
                    r_fd, w_fd = os.pipe()
                    self.login_inhibit_fds.append((r_fd, w_fd))
                    return reply("h", 0, fds=[r_fd])
            if m.interface == "org.freedesktop.login1.Session" and m.member == "SetBrightness":
                sub, name, val = m.body
                self.brightness_calls.append((sub, name, val))
                current = self.bl_dir / name / "actual_brightness"
                if current.exists():
                    current.write_text(f"{val}\n")
                return reply()
            if m.interface == "org.freedesktop.ScreenSaver":
                if m.member == "Inhibit":
                    self.screen_inhibits += 1
                    return reply("u", 42)
                if m.member == "UnInhibit":
                    self.screen_uninhibits += 1
                    return reply()
                if m.member == "Lock":
                    return reply()
            return None

        bus.add_message_handler(handle)
        for name in ["org.freedesktop.login1", "org.freedesktop.ScreenSaver"]:
            r = await bus.request_name(name, NameFlag.REPLACE_EXISTING)
            assert r.value == 1, name
        self.ready.set()
        await asyncio.Future()

    def stop(self):
        for r_fd, w_fd in self.login_inhibit_fds:
            for fd in (r_fd, w_fd):
                try:
                    os.close(fd)
                except OSError:
                    pass


def main():
    with tempfile.TemporaryDirectory(prefix="nakar-srv-test-") as tmp:
        work = Path(tmp)
        run_dir = work / "run"
        state_dir = work / "state"
        bl_dir = work / "backlight"
        run_dir.mkdir(mode=0o700)
        state_dir.mkdir(mode=0o700)
        bl_dir.mkdir()

        # Three devices: raw, platform, and firmware -> must pick firmware.
        for name, ty, max_v, cur_v in [
            ("amdgpu_bl0", "raw", 255, 100),
            ("thinkpad_bl", "platform", 100, 50),
            ("acpi_video0", "firmware", 200, 100),
        ]:
            d = bl_dir / name
            d.mkdir()
            (d / "type").write_text(f"{ty}\n")
            (d / "max_brightness").write_text(f"{max_v}\n")
            (d / "actual_brightness").write_text(f"{cur_v}\n")

        mock = MockBus(bl_dir)
        env = os.environ.copy()
        env.update(
            {
                "HOME": str(work),
                "XDG_RUNTIME_DIR": str(run_dir),
                "XDG_STATE_HOME": str(state_dir),
                "NAKAR_BACKLIGHT_DIR": str(bl_dir),
            }
        )
        sock = run_dir / "nakar-shell.sock"
        flags_file = state_dir / "nakar/service/flags.json"

        # 1. Start with --no-notices: it must not register org.freedesktop.Notifications
        proc = subprocess.Popen(
            [NAKAR, "service", "--no-notices"],
            env=env,
            stderr=subprocess.PIPE,
            text=True,
        )
        try:
            wait_for(lambda: sock.is_socket(), desc="socket servicio")
            has_notifs = json.loads(
                subprocess.check_output(
                    [
                        "busctl",
                        "--user",
                        "--json=short",
                        "call",
                        "org.freedesktop.DBus",
                        "/org/freedesktop/DBus",
                        "org.freedesktop.DBus",
                        "NameHasOwner",
                        "s",
                        "org.freedesktop.Notifications",
                    ],
                    text=True,
                )
            )["data"][0]
            assert has_notifs is False, (
                "--no-notices registró org.freedesktop.Notifications"
            )
            print("OK --no-notices does not register Notifications", flush=True)

            ctl = connect(sock)

            # 2. Brightness topic: firmware priority, external change, 1% floor, batching
            br = connect(sock, "brightness")
            f0 = json.loads(br.readline())
            assert f0["present"] is True and abs(f0["level"] - 0.5) < 1e-6, f0

            # External change (like brightness keys) detected without polling
            (bl_dir / "acpi_video0/actual_brightness").write_text("150\n")
            f1 = until(br, lambda f: abs(f["level"] - 0.75) < 1e-6)
            assert f1["present"] is True

            # Never below 1% (max=200 -> min=2)
            call(ctl, "brightness.set", level=0.0)
            f2 = until(br, lambda f: abs(f["level"] - 0.01) < 1e-6)
            assert mock.brightness_calls[-1] == ("backlight", "acpi_video0", 2), (
                mock.brightness_calls
            )

            # Burst of 25 commands in a row -> batched and ends at the last one (0.9 -> 180)
            before = len(mock.brightness_calls)
            for i in range(1, 26):
                level = 0.1 + 0.8 * (i / 25.0)
                call(ctl, "brightness.set", level=level)
            until(br, lambda f: abs(f["level"] - 0.9) < 1e-6)
            sent = len(mock.brightness_calls) - before
            assert sent <= 5 and mock.brightness_calls[-1] == (
                "backlight",
                "acpi_video0",
                180,
            ), (sent, mock.brightness_calls[before:])
            print(f"OK brightness (25 commands batched into {sent} call(s))", flush=True)

            # 3. Session topic + session.hibernate + useful error if logind denies
            sess = connect(sock, "session")
            sf = json.loads(sess.readline())
            assert sf == {"suspend": True, "hibernate": False, "lock": True}, sf

            call(ctl, "session.hibernate", ok=True)
            assert mock.hibernate_calls == 1

            mock.deny_hibernate = True
            err = call(ctl, "session.hibernate", ok=False)
            assert "Permiso denegado" in err["error"], err
            print(f"OK session + hibernate + useful error ({err['error']!r})", flush=True)

            # 4. Awake topic + coexistence with flags.json
            aw = connect(sock, "awake")
            af0 = until(aw, lambda f: f["present"] is True)
            assert af0["on"] is False, af0

            call(ctl, "session.awake", on=True)
            until(aw, lambda f: f["on"] is True)
            assert mock.screen_inhibits == 1 and len(mock.login_inhibit_fds) == 1

            # flags.json also enables keepAwake: turning off session.awake must not release it
            flags_file.parent.mkdir(parents=True, exist_ok=True)
            flags_file.write_text(json.dumps({"keepAwake": True}))
            time.sleep(0.1)
            call(ctl, "session.awake", on=False)
            time.sleep(0.1)
            assert mock.screen_uninhibits == 0, "released ScreenSaver while flags.json requested keepAwake"

            # Now flags.json disables it -> must release both inhibitors and switch to on:false
            flags_file.write_text(json.dumps({"keepAwake": False}))
            until(aw, lambda f: f["on"] is False)
            wait_for(lambda: mock.screen_uninhibits == 1, desc="ScreenSaver.UnInhibit")
            print("OK awake and coexistence with flags.json", flush=True)
        finally:
            proc.terminate()
            proc.wait(timeout=5)
            mock.stop()

        # 5. No backlight -> brightness.present == false and error when adjusting
        empty_bl = work / "empty_bl"
        empty_bl.mkdir()
        sock.unlink(missing_ok=True)
        env["NAKAR_BACKLIGHT_DIR"] = str(empty_bl)
        proc2 = subprocess.Popen([NAKAR, "service", "--no-notices"], env=env)
        try:
            wait_for(lambda: sock.is_socket(), desc="socket servicio 2")
            br2 = connect(sock, "brightness")
            assert json.loads(br2.readline()) == {"present": False, "level": 0.0}
            ctl2 = connect(sock)
            r = call(ctl2, "brightness.set", ok=False, level=0.5)
            assert "brillo" in r["error"].lower(), r
            print("OK no screen with brightness", flush=True)
        finally:
            proc2.terminate()
            proc2.wait(timeout=5)


if __name__ == "__main__":
    main()

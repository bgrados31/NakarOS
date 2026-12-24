"""Run only from run.sh, inside the private KWin."""
import json
import os
from pathlib import Path
import select
import socket
import struct
import subprocess as sp
import sys
import time

house = Path.home()
assert os.environ["XDG_RUNTIME_DIR"] == str(house / "run")
assert os.environ["WAYLAND_DISPLAY"] == "nakar"
cmd = [sys.argv[1], "paste"]
qt = house / "qt.log"
bus = ["busctl", "--user", "call", "org.kde.keyboard", "/Layouts", "org.kde.KeyboardLayouts"]


def wait(condition):
    for _ in range(400):
        if condition():
            return
        time.sleep(.025)
    raise AssertionError(condition)


def keyboard(i):
    assert sp.check_output(bus + ["setLayout", "u", str(i)]).strip() == b"b true"
    assert sp.check_output(bus + ["getLayout"]).strip() == f"u {i}".encode()


def open(name, log):
    return sp.Popen(["quickshell", "-p", f"tests/paste/{name}.qml"],
                    stdout=log.open("w"), stderr=sp.STDOUT)


def text(s):
    return "TEXT " + json.dumps(s, ensure_ascii=False) in qt.read_text()


def interrupt():
    # Put a test socket in between and deliver to KWin only up to the V press.
    # That way SIGKILL hits before it can receive any release from the client.
    with socket.socket(socket.AF_UNIX) as server, socket.socket(socket.AF_UNIX) as kwin:
        server.bind(str(house / "run/interrupt"))
        server.listen()
        kwin.connect(str(house / "run/nakar"))
        p = sp.Popen(cmd, env=dict(os.environ, WAYLAND_DISPLAY="interrupt"))
        with server.accept()[0] as client:
            while True:
                ready = select.select([kwin, client], [], [], 3)[0]
                assert ready
                if kwin in ready:
                    data = kwin.recv(65536)
                    assert data
                    client.sendall(data)
                if client in ready:
                    header = client.recv(8, socket.MSG_WAITALL)
                    _, op, length = struct.unpack("=IHH", header)
                    data = client.recv(length - 8, socket.MSG_WAITALL)
                    kwin.sendall(header + data)
                    if op == 10 and data == struct.pack("=II", 47, 1):
                        wait(lambda: text(accumulated + "end"))
                        p.kill()
                        assert p.wait(timeout=2) == -9
                        return


sp.run(cmd, capture_output=True, timeout=20)  # the first attempt waits for KWin to finish starting
empty = sp.run(cmd, capture_output=True, timeout=3)
assert empty.returncode == 1 and b"ventana activa" in empty.stderr
print("No active window, exit code 1")
print(sp.check_output(bus + ["getLayoutsList"], text=True).strip())
field = open("field", qt)
wait(lambda: "FOCUS" in qt.read_text())
accumulated = ""
for i, language in enumerate(["latam", "es", "us"]):
    keyboard(i)
    value = f"{language} ñ👩🏽‍💻\nsegunda línea"
    sp.run(cmd + [value], check=True, timeout=3)
    assert sp.check_output(["wl-paste", "-n"]) == value.encode()
    accumulated += value
    wait(lambda: text(accumulated))
    sp.run(cmd, check=True, timeout=3)
    accumulated += value
    wait(lambda: text(accumulated))
    print(language, "Qt, persistent selection, and Ctrl+V")
assert qt.read_text().count("PRESSES 86 67108864") == 6

sp.run(["wl-copy", "--type", "text/plain"], input=b"end", check=True)
panel = open("panel", house / "panel.log")
wait(lambda: "PANEL" in (house / "panel.log").read_text())
p = sp.Popen(cmd)
time.sleep(.1)
assert p.poll() is None
panel.terminate()
panel.wait(timeout=3)
assert p.wait(timeout=3) == 0
accumulated += "end"
wait(lambda: text(accumulated))
print("Focus restored after closing the panel")

interrupt()
wait(lambda: qt.read_text().count("LOOSE 16777249 0") == 8 and qt.read_text().count("LOOSE 86 ") == 8)
sp.run(cmd, check=True, timeout=3)
wait(lambda: text(accumulated + "endend"))
print("SIGKILL, Ctrl and V released, next paste OK")
field.terminate()
field.wait(timeout=3)

output = house / "terminal"
terminal = sp.Popen(["konsole", "--separate", "--nofork", "-e", "bash", "-c",
                     'stty raw -echo; cat >"$HOME/terminal"'],
                    stdout=(house / "konsole.log").open("w"), stderr=sp.STDOUT)
wait(output.exists)
expected = b""
for i, language in enumerate(["latam", "es", "us"]):
    keyboard(i)
    value = f"{language} ñ👩🏽‍💻"
    sp.run(cmd + [value], check=True, timeout=3)
    expected += value.encode()
    wait(lambda: output.read_bytes() == expected)
    print(language, "Konsole Ctrl+Shift+V")
terminal.terminate()

"""Save in real Satty with Ctrl+S inside the test KWin."""
from pathlib import Path
import os
import socket
import struct
import subprocess as sp
import sys
import time

from PIL import Image

home = Path.home()
assert os.environ["XDG_RUNTIME_DIR"] == str(home / "run")
assert os.environ["WAYLAND_DISPLAY"] == "media"
d = home / "álbum %Y"
d.mkdir()
p = d / "foto #%.png"
Image.new("RGB", (600, 400), "tomato").save(p)
original = p.read_bytes()
date = p.stat().st_mtime_ns


def send(obj, op, data):
    sock.sendall(struct.pack("=IHH", obj, op, 8 + len(data)) + data)


def string(s):
    return struct.pack("=I", len(s)+1) + s + bytes(4-len(s)%4)


with socket.socket(socket.AF_UNIX) as sock:
    sock.settimeout(3)
    sock.connect(str(home / "run/media"))
    send(1, 1, struct.pack("=I", 2))  # wl_display.get_registry
    iface = b"org_kde_kwin_fake_input"
    while True:
        obj, op, long = struct.unpack("=IHH", sock.recv(8, socket.MSG_WAITALL))
        data = sock.recv(long-8, socket.MSG_WAITALL)
        if obj == 2 and op == 0 and data[4:].startswith(string(iface)):
            send(2, 0, data[:4] + string(iface) + struct.pack("=II", 5, 3))
            break
    send(3, 0, string(b"Prueba") + string(b"Guardar"))
    proc = sp.Popen([sys.argv[1], "photo", "edit", p])
    for _ in range(12):
        try:
            proc.wait(timeout=.4)
            break
        except sp.TimeoutExpired:
            for key, state in [(29, 1), (31, 1), (31, 0), (29, 0)]:
                send(3, 10, struct.pack("=II", key, state))
    assert proc.wait(timeout=2) == 0
assert Image.open(p).size == (600, 400)
assert p.stat().st_mtime_ns == date
assert (home / "data/Trash/files" / p.name).read_bytes() == original
print("Real Satty in virtual KWin, Ctrl+S, and path with %Y")

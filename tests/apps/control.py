"""Real keys and mouse for tests: control.py key 29+46 105 (HOLD=1, held that long) · control.py click X Y · control.py move X Y ·
control.py drag X Y X2 Y2 [KEY…] (with those keys held down; HOLD=0.5, that long before moving) · BUTTON=right|middle for another button.
control.py wheel X Y STEPS (negative, up)
control.py hold: leaves the keyboard and mouse plugged in for the whole session. Without it each order plugs them in and
out, and on a busy computer a window learns about them too late and misses the click."""
import os
import socket
import struct
import sys
import time


def send(obj, op, data=b""):
    sock.sendall(struct.pack("=IHH", obj, op, 8 + len(data)) + data)


def string(s):
    return struct.pack("=I", len(s) + 1) + s + bytes(4 - len(s) % 4)


def wait():
    """A round trip: when it returns, KWin has already handled everything before it."""
    global last
    last += 1
    send(1, 0, struct.pack("=I", last))
    while read()[0] != last:
        pass


def read():
    obj, op, long = struct.unpack("=IHH", sock.recv(8, socket.MSG_WAITALL))
    return obj, op, sock.recv(long - 8, socket.MSG_WAITALL) if long > 8 else b""


def mouse(x, y):
    send(3, 9, struct.pack("=ii", int(float(x) * 256), int(float(y) * 256)))
    wait()


def button(down):
    code = {"right": 0x111, "middle": 0x112}.get(os.environ.get("BUTTON"), 0x110)
    send(3, 2, struct.pack("=II", code, down))
    wait()


def key(code, down):
    send(3, 10, struct.pack("=II", int(code), down))


with socket.socket(socket.AF_UNIX) as sock:
    sock.settimeout(5)
    sock.connect(f"{os.environ['XDG_RUNTIME_DIR']}/{os.environ['WAYLAND_DISPLAY']}")
    last = 3
    send(1, 1, struct.pack("=I", 2))
    control = string(b"org_kde_kwin_fake_input")
    while True:
        obj, op, data = read()
        if obj == 2 and op == 0 and data[4:].startswith(control):
            send(2, 0, data[:4] + control + struct.pack("=II", 5, 3))
            break
    send(3, 0, string(b"Pruebas") + string(b"Teclas y clics"))
    wait()
    order, *rest = sys.argv[1:]
    if order == "hold":
        print("plugged in", flush=True)
        sock.settimeout(None)
        while sock.recv(4096):    # until KWin closes
            pass
    elif order == "key":
        for combination in rest:
            codes = combination.split("+")
            for c in codes:
                key(c, 1)
            if "HOLD" in os.environ:    # held down, as a finger does
                wait()
                time.sleep(float(os.environ["HOLD"]))
            for c in reversed(codes):
                key(c, 0)
            wait()
            time.sleep(0.05)
    elif order == "wheel":
        mouse(*rest[:2])
        time.sleep(0.1)
        for _ in range(abs(int(rest[2]))):
            send(3, 3, struct.pack("=Ii", 0, 15 * 256 * (1 if int(rest[2]) > 0 else -1)))
            wait()
            time.sleep(0.03)
    elif order == "drag":
        x, y, x2, y2 = map(float, rest[:4])
        mouse(x, y)
        for c in rest[4:]:
            key(c, 1)
        time.sleep(0.1)
        button(1)
        time.sleep(float(os.environ.get("HOLD", "0")))
        for i in range(1, 13):
            mouse(x + (x2 - x) * i / 12, y + (y2 - y) * i / 12)
            time.sleep(0.03)
        time.sleep(float(os.environ.get("DELAY", "0.2")))
        button(0)
        time.sleep(0.1)
        for c in rest[4:]:
            key(c, 0)
    else:
        mouse(*rest)
        time.sleep(0.1)
        for _ in range({"click": 1, "double": 2, "triple": 3}.get(order, 0)):
            button(1)
            button(0)
            time.sleep(0.03)
    time.sleep(0.05)

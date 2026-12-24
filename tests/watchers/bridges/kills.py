"""Lets the original theme test (tests/kills/qa_watch.py) inspect `nakar watcher exits`: pretends to be Hyprland
for KWin, as compat/ will, and feeds each event into the watcher's input."""
import json, os, socket, subprocess, sys

base = os.path.join(os.environ["XDG_RUNTIME_DIR"], "hypr", os.environ["HYPRLAND_INSTANCE_SIGNATURE"])


def ask(what):
    s = socket.socket(socket.AF_UNIX)
    s.connect(os.path.join(base, ".socket.sock"))
    s.sendall(what.encode())
    out = b"".join(iter(lambda: s.recv(65536), b""))
    s.close()
    return json.loads(out)


events = socket.socket(socket.AF_UNIX)
events.connect(os.path.join(base, ".socket2.sock"))
w = subprocess.Popen([os.environ["NAKAR_BIN"], "watcher", "exits"], stdin=subprocess.PIPE)


def send(**d):
    w.stdin.write(json.dumps(d).encode() + b"\n")
    w.stdin.flush()


send(ev="start", clients=ask("j/clients"))
for line in events.makefile(encoding="utf-8", errors="replace"):
    name, _, data = line.rstrip("\n").partition(">>")
    extra = {"clients": ask("j/clients")} if name == "openwindow" else {"monitors": ask("j/monitors")} if name == "closewindow" else {}
    send(ev=name, data=data, **extra)
w.stdin.close()
sys.exit(1 if w.wait(3) == 0 else 9)      # Hyprland went away: kills.py exited with 1

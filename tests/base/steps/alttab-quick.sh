# Fast Alt+Tab (< 40 ms, 20 times in a row) and multi-Tab with Shift: always switches and never gets stuck open.
konsole --separate --nofork -e sleep 55 >/dev/null 2>&1 &
kwrite >/dev/null 2>&1 &
konsole --separate --nofork -e sleep 55 >/dev/null 2>&1 &
check "opens three windows" 'kwrite' ipc windows list
sleep .8

# 1. Twenty quick presses (< 40 ms): simulates Alt+Tab where Alt was released before receiving focus
wrong_fast=0
for i in $(seq 1 20); do
    BEFORE=$(ipc windows list | jq -r '.[] | select(.active) | .uuid')
    ipc switcher nextAlt
    sleep .14
    OPEN=$(ipc switcher status | jq -r '.open')
    AFTER=$(ipc windows list | jq -r '.[] | select(.active) | .uuid')
    if [ "$OPEN" != "false" ] || [ -z "$AFTER" ] || [ "$AFTER" = "$BEFORE" ]; then
        wrong_fast=$((wrong_fast + 1))
    fi
done
[ "$wrong_fast" -eq 0 ] && ok "20 fast Alt+Tab always switch to the previous window and close" || ko "20 fast Alt+Tab always switch to the previous window and close" "failures=$wrong_fast"

# 2. Two Tabs in a row with Alt held and release Alt -> closes and switches
python3 - <<'PY'
import os, socket, struct, time
sock = socket.socket(socket.AF_UNIX)
sock.settimeout(5)
sock.connect(f"{os.environ['XDG_RUNTIME_DIR']}/{os.environ['WAYLAND_DISPLAY']}")
u = 3
def send(o, op, d=b""): sock.sendall(struct.pack("=IHH", o, op, 8+len(d)) + d)
def s(b): return struct.pack("=I", len(b)+1) + b + bytes(4 - len(b)%4)
def read(): o, op, l = struct.unpack("=IHH", sock.recv(8, socket.MSG_WAITALL)); return o, op, sock.recv(l-8, socket.MSG_WAITALL) if l>8 else b""
def sync():
    global u; u += 1; send(1, 0, struct.pack("=I", u))
    while read()[0] != u: pass
send(1, 1, struct.pack("=I", 2))
m = s(b"org_kde_kwin_fake_input")
while True:
    o, op, d = read()
    if o == 2 and op == 0 and d[4:].startswith(m):
        send(2, 0, d[:4] + m + struct.pack("=II", 5, 3)); break
send(3, 0, s(b"AltTab") + s(b"Prueba")); sync()
def key(k, down): send(3, 10, struct.pack("=II", k, down)); sync()
# Mantener Alt (56), 2x Tab (15), soltar Alt
key(56, 1)
time.sleep(0.08)
PY
ipc switcher nextAlt; sleep .08; ipc switcher nextAlt; sleep .08
python3 - <<'PY'
import os, socket, struct, time
sock = socket.socket(socket.AF_UNIX)
sock.settimeout(5)
sock.connect(f"{os.environ['XDG_RUNTIME_DIR']}/{os.environ['WAYLAND_DISPLAY']}")
u = 3
def send(o, op, d=b""): sock.sendall(struct.pack("=IHH", o, op, 8+len(d)) + d)
def s(b): return struct.pack("=I", len(b)+1) + b + bytes(4 - len(b)%4)
def read(): o, op, l = struct.unpack("=IHH", sock.recv(8, socket.MSG_WAITALL)); return o, op, sock.recv(l-8, socket.MSG_WAITALL) if l>8 else b""
def sync():
    global u; u += 1; send(1, 0, struct.pack("=I", u))
    while read()[0] != u: pass
send(1, 1, struct.pack("=I", 2))
m = s(b"org_kde_kwin_fake_input")
while True:
    o, op, d = read()
    if o == 2 and op == 0 and d[4:].startswith(m):
        send(2, 0, d[:4] + m + struct.pack("=II", 5, 3)); break
send(3, 0, s(b"AltTab") + s(b"Prueba")); sync()
send(3, 10, struct.pack("=II", 56, 0)); sync()
PY
check "after two Tabs and releasing Alt the switcher is closed" '"open":false' ipc switcher status

# 3. Fast Shift+Tab (backward) also switches and closes
BEFORE_REV=$(ipc windows list | jq -r '.[] | select(.active) | .uuid')
ipc switcher prevAlt
check "fast Alt+Shift+Tab closes on its own" '"open":false' ipc switcher status
AFTER_REV=$(ipc windows list | jq -r '.[] | select(.active) | .uuid')
[ -n "$AFTER_REV" ] && [ "$AFTER_REV" != "$BEFORE_REV" ] && ok "fast Alt+Shift+Tab switches window" || ko "fast Alt+Shift+Tab switches window" "$BEFORE_REV -> $AFTER_REV"

# 4. Its number goes straight to a window
ipc switcher next; THIRD=$(ipc switcher status | jq -r '.titles[2]')
key 4; check "its number closes the switcher" '"open":false' ipc switcher status
AT=$(ipc windows list | jq -r '.[] | select(.active) | .title'); [ -n "$THIRD" ] && [ "$AT" = "$THIRD" ] && ok "and goes to that window" || ko "and goes to that window" "$AT, not $THIRD"
ipc switcher next; key 10; check "one that is not there does nothing" '"open":true' ipc switcher status; ipc switcher cancel

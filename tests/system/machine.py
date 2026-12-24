#!/usr/bin/env python3
"""Drives a scripts/vm.sh machine through its QMP socket: keys, mouse and captures. To try the installer disk by hand or with a script.
Usage: machine.py CONTROL.sock COMMAND…      Commands, in a row:
  key:ctrl-alt-del  write:text  press:x,y  photo:path.png  wait:seconds  off"""
import json, os, socket, struct, sys, tempfile, time

ES = {" ": "spc", "\n": "ret", "-": "slash", ".": "dot", ",": "comma", "'": "minus", "ñ": "semicolon"}      # Spanish layout
os.chdir(os.path.dirname(os.path.abspath(sys.argv[1])))      # a socket path cannot exceed 108 characters
s = socket.socket(socket.AF_UNIX); s.connect(os.path.basename(sys.argv[1])); f = s.makefile("rw")
json.loads(f.readline())


def asks(order, **args):
    f.write(json.dumps({"execute": order, "arguments": args}) + "\n"); f.flush()
    while True:
        r = json.loads(f.readline())
        if "return" in r: return r["return"]
        if "error" in r: sys.exit(f"{order}: {r['error']['desc']}")


def key(combo):
    asks("send-key", keys=[{"type": "qcode", "data": k} for k in combo.split("-")])
    time.sleep(.08)


asks("qmp_capabilities")
for order in sys.argv[2:]:
    what, _, v = order.partition(":")
    if what == "key": key(v)
    elif what == "write":
        for c in v: key(("shift-" if c.isupper() else "") + ES.get(c, c.lower()))
    elif what == "press":
        # USB tablet: 0 to 32767 across the screen, measured from a screenshot
        x, y = (float(n) for n in v.split(","))
        with tempfile.NamedTemporaryFile(suffix=".png") as t:
            asks("screendump", filename=t.name, format="png")
            width, height = struct.unpack(">II", open(t.name, "rb").read(24)[16:])
        asks("input-send-event", events=[{"type": "abs", "data": {"axis": a, "value": int(n / t * 32767)}} for a, n, t in (("x", x, width), ("y", y, height))])
        time.sleep(.15)
        for down in (True, False):
            asks("input-send-event", events=[{"type": "btn", "data": {"down": down, "button": "left"}}]); time.sleep(.08)
    elif what == "photo": asks("screendump", filename=v, format="png")
    elif what == "wait": time.sleep(float(v))
    elif what == "off": asks("quit")
    else: sys.exit(__doc__)

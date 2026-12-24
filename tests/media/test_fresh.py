#!/usr/bin/env python3
"""Fast parallel tests for `audio mpris`, `audio letra`, and `foto ajustar`."""
import concurrent.futures
import json
import os
import struct
import subprocess
import sys
import tempfile
import time
from pathlib import Path

import numpy as np
from PIL import Image

BIN = sys.argv[1]


def dbus_prefix():
    for cfg in (
        "/run/current-system/sw/share/dbus-1/session.conf",
        "/usr/share/dbus-1/session.conf",
    ):
        if Path(cfg).exists():
            return ["dbus-run-session", f"--config-file={cfg}", "--"]
    return ["dbus-run-session", "--"]


def test_mpris():
    failures = []
    ok = 0

    def chk(name, cond, det=""):
        nonlocal ok
        if cond:
            ok += 1
        else:
            failures.append(f"mpris · {name}" + (f" ({det})" if det != "" else ""))

    # 1. Without session bus: exits with normal message and code 1
    env_sin = dict(os.environ)
    env_sin.pop("DBUS_SESSION_BUS_ADDRESS", None)
    env_sin["XDG_RUNTIME_DIR"] = "/tmp/nakar-no-bus-dir"
    r0 = subprocess.run([BIN, "audio", "mpris", "Nakar", "nakar-music"], env=env_sin, capture_output=True, text=True)
    chk("exits with a normal message without a session bus", r0.returncode == 1 and bool(r0.stderr.strip()), (r0.returncode, r0.stderr))

    # 2. On a private session bus: properties, second instance, commands, Seeked, EOF
    with tempfile.TemporaryDirectory(prefix="nakar-mpris-") as td:
        script = f"""
import json, subprocess, sys, time
BIN = {BIN!r}
ok = []
fail = []
def c(n, cond, d=""):
    if cond: ok.append(n)
    else: fail.append((n, d))

p1 = subprocess.Popen([BIN, "audio", "mpris", "Música Nakar", "nakar-music"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
time.sleep(0.35)
# Second instance must take .instancePID
p2 = subprocess.Popen([BIN, "audio", "mpris", "Música 2", "nakar-music"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
time.sleep(0.35)
names = subprocess.check_output(["busctl", "--user", "list", "--no-legend"], text=True)
c("registers the main name", "org.mpris.MediaPlayer2.nakar " in names)
c("segunda instancia usa .instancePID", f"org.mpris.MediaPlayer2.nakar.instance{{p2.pid}}" in names)
p2.stdin.close()
p2.wait(timeout=5)

# Monitor PropertiesChanged and Seeked signals
mon = subprocess.Popen(
    ["busctl", "--user", "monitor", "--json=short", "--match=type='signal',path='/org/mpris/MediaPlayer2'"],
    stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True,
)
time.sleep(0.2)

# Send initial state
p1.stdin.write(json.dumps({{
    "state": "playing", "title": "Tema 1", "artist": "Artista", "album": "Disco",
    "cover": "/tmp/cover test.jpg", "path": "/tmp/tema 1.mp3",
    "dur": 120000, "pos": 10000, "rate": 2.0, "volume": 0.7,
    "shuffle": True, "loop": "list", "next": True, "prev": False,
}}) + "\\n")
p1.stdin.flush()
time.sleep(0.35)

def getp(iface, prop):
    return subprocess.check_output(
        ["busctl", "--user", "--json=short", "get-property", "org.mpris.MediaPlayer2.nakar", "/org/mpris/MediaPlayer2", iface, prop],
        text=True,
    ).strip()

c("Identity and DesktopEntry", json.loads(getp("org.mpris.MediaPlayer2", "Identity"))["data"] == "Música Nakar" and json.loads(getp("org.mpris.MediaPlayer2", "DesktopEntry"))["data"] == "nakar-music")
c("PlaybackStatus Playing", json.loads(getp("org.mpris.MediaPlayer2.Player", "PlaybackStatus"))["data"] == "Playing")
c("LoopStatus Playlist", json.loads(getp("org.mpris.MediaPlayer2.Player", "LoopStatus"))["data"] == "Playlist")
c("Shuffle true", json.loads(getp("org.mpris.MediaPlayer2.Player", "Shuffle"))["data"] is True)
c("CanGoNext/Previous", json.loads(getp("org.mpris.MediaPlayer2.Player", "CanGoNext"))["data"] is True and json.loads(getp("org.mpris.MediaPlayer2.Player", "CanGoPrevious"))["data"] is False)
meta = json.loads(getp("org.mpris.MediaPlayer2.Player", "Metadata"))["data"]
c("complete Metadata with file://", meta["xesam:title"]["data"] == "Tema 1" and meta["mpris:artUrl"]["data"] == "file:///tmp/cover%20test.jpg" and meta["mpris:length"]["data"] == 120000000, meta)

# Position advances with clock and rate=2.0 (~350 ms -> ~700 ms -> > 10.4 s)
pos1 = json.loads(getp("org.mpris.MediaPlayer2.Player", "Position"))["data"]
time.sleep(0.25)
pos2 = json.loads(getp("org.mpris.MediaPlayer2.Player", "Position"))["data"]
c("Position advances with clock and rate", pos2 > pos1 + 300_000, (pos1, pos2))

# Partial patch: volume alone keeps title; position jump > 1s emits Seeked
p1.stdin.write(json.dumps({{"volume": 0.4}}) + "\\n")
p1.stdin.write(json.dumps({{"pos": 50000}}) + "\\n")
p1.stdin.flush()
time.sleep(0.25)
c("parche parcial conserva title", json.loads(getp("org.mpris.MediaPlayer2.Player", "Metadata"))["data"]["xesam:title"]["data"] == "Tema 1")

# Call each command and writable property
def call(iface, method, *args):
    subprocess.run(["busctl", "--user", "call", "--", "org.mpris.MediaPlayer2.nakar", "/org/mpris/MediaPlayer2", iface, method, *args], check=True)
def setp(iface, prop, sig, val):
    subprocess.run(["busctl", "--user", "set-property", "org.mpris.MediaPlayer2.nakar", "/org/mpris/MediaPlayer2", iface, prop, sig, val], check=True)

call("org.mpris.MediaPlayer2.Player", "Play")
call("org.mpris.MediaPlayer2.Player", "Pause")
call("org.mpris.MediaPlayer2.Player", "PlayPause")
call("org.mpris.MediaPlayer2.Player", "Stop")
call("org.mpris.MediaPlayer2.Player", "Next")
call("org.mpris.MediaPlayer2.Player", "Previous")
call("org.mpris.MediaPlayer2.Player", "Seek", "x", "-5000000")
call("org.mpris.MediaPlayer2.Player", "SetPosition", "ox", "/org/nakar/track/other", "12000000")
call("org.mpris.MediaPlayer2.Player", "SetPosition", "ox", meta["mpris:trackid"]["data"], "30000000")
call("org.mpris.MediaPlayer2.Player", "OpenUri", "s", "file:///tmp/mi%20cancion.mp3")
call("org.mpris.MediaPlayer2", "Raise")
call("org.mpris.MediaPlayer2", "Quit")
setp("org.mpris.MediaPlayer2.Player", "Volume", "d", "0.55")
setp("org.mpris.MediaPlayer2.Player", "Rate", "d", "1.5")
setp("org.mpris.MediaPlayer2.Player", "Shuffle", "b", "false")
setp("org.mpris.MediaPlayer2.Player", "LoopStatus", "s", "Track")

expected = [
    {{"do": "play"}}, {{"do": "pause"}}, {{"do": "toggle"}}, {{"do": "stop"}},
    {{"do": "next"}}, {{"do": "prev"}}, {{"do": "by", "ms": -5000}},
    {{"do": "seek", "pos": 30000}}, {{"do": "open", "path": "/tmp/mi cancion.mp3"}},
    {{"do": "raise"}}, {{"do": "quit"}}, {{"do": "volume", "v": 0.55}},
    {{"do": "rate", "v": 1.5}}, {{"do": "shuffle", "v": False}}, {{"do": "loop", "v": "track"}},
]
received = [json.loads(p1.stdout.readline()) for _ in expected]
c("all MPRIS commands match", received == expected, received)
c("set_rate does not change Rate by itself", json.loads(getp("org.mpris.MediaPlayer2.Player", "Rate"))["data"] == 2.0)

# Closing stdin must terminate the process cleanly
p1.stdin.close()
rc = p1.wait(timeout=5)
c("ends when stdin closes", rc == 0, rc)

mon.terminate()
mon_out = mon.communicate(timeout=5)[0]
c("emitted Seeked with 50000000 us", '"member":"Seeked"' in mon_out and "50000000" in mon_out)
c("emitted PropertiesChanged only for changes (Volume)", '"Volume"' in mon_out)

print(json.dumps({{"ok": len(ok), "fail": fail}}))
"""
        r = subprocess.run(dbus_prefix() + [sys.executable, "-c", script], capture_output=True, text=True, timeout=25)
        if r.returncode != 0:
            failures.append(f"mpris private session failed: {r.stderr}")
        else:
            res = json.loads(r.stdout.strip().splitlines()[-1])
            ok += res["ok"]
            for n, d in res["fail"]:
                failures.append(f"mpris · {n} ({d})")
    return ("mpris", ok, failures)


def create_mp_3_sylt(path: Path):
    """Generates a minimal MP3 with an ID3v2.3 SYLT (ms) frame and a silent frame."""
    def synchsafe(n):
        return bytes([(n >> 21) & 0x7f, (n >> 14) & 0x7f, (n >> 7) & 0x7f, n & 0x7f])

    # enc=3 (UTF-8), lang="spa", ts_fmt=2 (ms), content=1 (lyrics), desc=""\0
    body = bytearray(b"\x03spa\x02\x01\x00")
    for txt, ms in [("Primera línea", 1200), ("Segunda línea", 4500)]:
        body += txt.encode("utf-8") + b"\x00" + struct.pack(">I", ms)
    frame = b"SYLT" + struct.pack(">I", len(body)) + b"\x00\x00" + body
    header = b"ID3\x03\x00\x00" + synchsafe(len(frame))
    path.write_bytes(header + frame + b"\xff\xfb\x90\x00" + b"\x00" * 128)


def test_lyrics():
    failures = []
    ok = 0

    def chk(name, cond, det=""):
        nonlocal ok
        if cond:
            ok += 1
        else:
            failures.append(f"letra · {name}" + (f" ({det})" if det != "" else ""))

    def request(p: Path):
        r = subprocess.run([BIN, "audio", "lyrics", str(p)], capture_output=True, text=True, check=True)
        return json.loads(r.stdout)

    with tempfile.TemporaryDirectory(prefix="nakar-lyrics-") as td:
        d = Path(td)

        # 1. UTF-8 .lrc with BOM, multiple timestamps, [offset:], [ar:] stripped, <00:01.20> removed
        c1 = d / "tema1.mp3"
        c1.write_bytes(b"")
        (d / "tema1.lrc").write_bytes(
            b"\xef\xbb\xbf[ar:Artista]\n[ti:Tema]\n[offset:500]\n"
            b"[00:01.00][00:10.50]<00:01.00>Hola <00:01.40>mundo\n"
            b"[00:05.25]Segunda l\xc3\xadnea\n"
        )
        r1 = request(c1)
        chk("LRC UTF-8 BOM + offset + multiple timestamps + word",
            r1 == {"sync": True, "lines": [
                {"t": 1500, "text": "Hola mundo"},
                {"t": 5750, "text": "Segunda línea"},
                {"t": 11000, "text": "Hola mundo"},
            ]}, r1)

        # 2. Latin-1 .lrc
        c2 = d / "latin.mp3"
        c2.write_bytes(b"")
        (d / "latin.lrc").write_bytes("[00:02.00]Canción en español\n".encode("latin-1"))
        r2 = request(c2)
        chk("LRC in Latin-1", r2 == {"sync": True, "lines": [{"t": 2000, "text": "Canción en español"}]}, r2)

        # 3. ID3v2 SYLT
        c3 = d / "sylt.mp3"
        create_mp_3_sylt(c3)
        r3 = request(c3)
        chk("ID3v2 SYLT sincronizado",
            r3 == {"sync": True, "lines": [{"t": 1200, "text": "Primera línea"}, {"t": 4500, "text": "Segunda línea"}]}, r3)

        # 4. Real USLT (ID3v2.3) with embedded LRC -> sync: true
        c4 = d / "uslt_lrc.mp3"
        body_uslt = b"\x03spa\x00" + "[00:03.00]Verso LRC en USLT".encode("utf-8")
        frame_uslt = b"USLT" + struct.pack(">I", len(body_uslt)) + b"\x00\x00" + body_uslt
        n_u = len(frame_uslt)
        hdr_u = b"ID3\x03\x00\x00" + bytes([(n_u >> 21) & 0x7f, (n_u >> 14) & 0x7f, (n_u >> 7) & 0x7f, n_u & 0x7f])
        c4.write_bytes(hdr_u + frame_uslt + b"\xff\xfb\x90\x00" + b"\x00" * 128)
        r4 = request(c4)
        chk("USLT with embedded LRC returns sync=true",
            r4 == {"sync": True, "lines": [{"t": 3000, "text": "Verso LRC en USLT"}]}, r4)

        # 5. Vorbis LYRICS / UNSYNCEDLYRICS (FLAC)
        c5 = d / "vorbis.flac"
        subprocess.run([
            "ffmpeg", "-nostdin", "-v", "error", "-y", "-f", "lavfi", "-i", "sine=f=440:d=0.5",
            "-metadata", "UNSYNCEDLYRICS=Línea uno\nLínea dos", str(c5),
        ], stdin=subprocess.DEVNULL, check=True)
        r5 = request(c5)
        chk("Vorbis UNSYNCEDLYRICS",
            r5 == {"sync": False, "lines": [{"t": 0, "text": "Línea uno"}, {"t": 0, "text": "Línea dos"}]}, r5)

        # 6. MP4 ©lyr (.m4a)
        c6 = d / "mp4.m4a"
        subprocess.run([
            "ffmpeg", "-nostdin", "-v", "error", "-y", "-f", "lavfi", "-i", "sine=f=440:d=0.5",
            "-metadata", "lyrics=Letra en MP4", str(c6),
        ], stdin=subprocess.DEVNULL, check=True)
        r6 = request(c6)
        chk("MP4 ©lyr", r6 == {"sync": False, "lines": [{"t": 0, "text": "Letra en MP4"}]}, r6)

        # 7. No lyrics -> empty lines and exit code 0
        c7 = d / "vacia.flac"
        subprocess.run([
            "ffmpeg", "-nostdin", "-v", "error", "-y", "-f", "lavfi", "-i", "sine=f=440:d=0.5", str(c7),
        ], stdin=subprocess.DEVNULL, check=True)
        r7 = request(c7)
        chk("no lyrics returns empty lines", r7 == {"sync": False, "lines": []}, r7)

    return ("lyrics", ok, failures)


def adjust_py(arr_rgb: np.ndarray, p: dict) -> np.ndarray:
    """Reference implementation of `adjust.frag` in Python/numpy."""
    c = arr_rgb.astype(np.float32) / 255.0
    light = p.get("light", 0.0)
    warm = p.get("warm", 0.0)
    tint = p.get("tint", 0.0)
    shade = p.get("shade", 0.0)
    high = p.get("high", 0.0)
    contrast = p.get("contrast", 0.0)
    sat = p.get("sat", 0.0)
    fade = p.get("fade", 0.0)
    vig = p.get("vig", 0.0)

    c = c * (2.0 ** light)
    c = c * np.array([1.0 + 0.22 * warm, 1.0 - 0.12 * tint, 1.0 - 0.22 * warm], dtype=np.float32)
    l = np.clip(c[..., 0] * 0.2126 + c[..., 1] * 0.7152 + c[..., 2] * 0.0722, 0.0, 1.0)[..., None]
    c = c * (1.0 + 0.8 * shade * (1.0 - l) ** 2)
    c = c + 0.35 * high * (l ** 2)
    c = (c - 0.5) * (1.0 + 0.6 * contrast) + 0.5
    l2 = (c[..., 0] * 0.2126 + c[..., 1] * 0.7152 + c[..., 2] * 0.0722)[..., None]
    c = l2 + (c - l2) * (1.0 + sat)
    c = c * (1.0 - 0.25 * fade) + 0.16 * fade
    if vig > 0.0:
        h, w = c.shape[:2]
        yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
        u = (xx + 0.5) / w
        v = (yy + 0.5) / h
        d = np.hypot(u - 0.5, v - 0.5) * 1.41421356
        t = np.clip((d - 0.35) / 0.65, 0.0, 1.0)
        ss = t * t * (3.0 - 2.0 * t)
        c = c * (1.0 - 0.75 * vig * ss)[..., None]
    return np.round(np.clip(c, 0.0, 1.0) * 255.0).astype(np.uint8)


def test_adjust():
    failures = []
    ok = 0

    def chk(name, cond, det=""):
        nonlocal ok
        if cond:
            ok += 1
        else:
            failures.append(f"adjust · {name}" + (f" ({det})" if det != "" else ""))

    with tempfile.TemporaryDirectory(prefix="nakar-adjust-") as td:
        d = Path(td)
        # Gradiente rico 120x90 PNG
        yy, xx = np.mgrid[0:90, 0:120]
        base = np.stack([
            (xx * 255 // 119).astype(np.uint8),
            (yy * 255 // 89).astype(np.uint8),
            (((xx + yy) * 255) // 208).astype(np.uint8),
        ], axis=-1)
        src = d / "grad.png"
        Image.fromarray(base, "RGB").save(src)

        # 1. Each individual parameter + combination against Python/numpy (<= 2/255)
        tests = [
            ("light", {"light": 0.45}),
            ("contrast", {"contrast": 0.6}),
            ("high", {"high": -0.5}),
            ("shade", {"shade": 0.7}),
            ("sat", {"sat": -0.6}),
            ("warm", {"warm": 0.5}),
            ("tint", {"tint": -0.4}),
            ("fade", {"fade": 0.4}),
            ("vig", {"vig": 0.8}),
            ("combo", {"light": 0.2, "contrast": 0.3, "high": 0.25, "shade": -0.2, "sat": 0.3, "warm": -0.25, "tint": 0.15, "fade": 0.2, "vig": 0.5}),
        ]
        max_global = 0
        for name, params in tests:
            copy = d / f"p_{name}.png"
            Image.fromarray(base, "RGB").save(copy)
            r = subprocess.run([BIN, "photo", "adjust", str(copy), json.dumps(params)], capture_output=True, text=True)
            if r.returncode != 0:
                chk(f"param {name}", False, f"rc={r.returncode} {r.stderr}")
                continue
            got = np.asarray(Image.open(copy).convert("RGB"))
            want = adjust_py(base, params)
            mx = int(np.abs(got.astype(np.int16) - want.astype(np.int16)).max())
            max_global = max(max_global, mx)
            chk(f"param {name} (max={mx}<=2)", mx <= 2, f"max={mx}")

        # 2. Rotations (turn), fh/fv, crop + vignette over the crop
        geo = d / "geo.png"
        Image.fromarray(base, "RGB").save(geo)
        r = subprocess.run([BIN, "photo", "adjust", str(geo), json.dumps({"turn": 1, "fh": True, "crop": [0.1, 0.2, 0.5, 0.5], "vig": 0.6})], capture_output=True, text=True)
        got_geo = np.asarray(Image.open(geo).convert("RGB"))
        # Reference: turn=1 (90° CW), fh, crop [0.1, 0.2, 0.5, 0.5] on (90x120), vig=0.6
        ref = np.fliplr(np.rot90(base, k=-1))
        h, w = ref.shape[:2]
        x0, y0, cw, ch = round(0.1 * w), round(0.2 * h), round(0.5 * w), round(0.5 * h)
        want_geo = adjust_py(ref[y0:y0 + ch, x0:x0 + cw], {"vig": 0.6})
        mx_geo = int(np.abs(got_geo.astype(np.int16) - want_geo.astype(np.int16)).max())
        chk(f"turn + fh + crop + vig on crop (max={mx_geo}<=2)", r.returncode == 0 and got_geo.shape == want_geo.shape and mx_geo <= 2, (got_geo.shape, want_geo.shape, mx_geo))

        # 3. Angle (-15°) without empty corners (whole output keeps gradient color)
        ang = d / "ang.png"
        Image.fromarray(np.full((80, 120, 3), [180, 90, 40], dtype=np.uint8), "RGB").save(ang)
        r_ang = subprocess.run([BIN, "photo", "adjust", str(ang), json.dumps({"angle": 15.0})], capture_output=True, text=True)
        got_ang = np.asarray(Image.open(ang).convert("RGB"))
        chk("angle=15° with no empty corners", r_ang.returncode == 0 and got_ang.shape == (80, 120, 3) and int(got_ang.min()) >= 40)

        # 4. EXIF rotated (Orientation=6 in JPEG -> rotated dimensions, orientation=1, keeps EXIF and mtime)
        ej = d / "exif6.jpg"
        im_e = Image.new("RGB", (160, 100), (60, 140, 200))
        ex = im_e.getexif()
        ex[0x0112] = 6
        ex[0x010F] = "Canon"
        im_e.save(ej, format="JPEG", exif=ex.tobytes())
        mtime0 = int(ej.stat().st_mtime)
        r_ex = subprocess.run([BIN, "photo", "adjust", str(ej), json.dumps({"light": 0.1})], capture_output=True, text=True)
        im_after = Image.open(ej)
        ex_after = im_after.getexif()
        chk("JPEG EXIF orientation 6 -> rotated, orient=1, preserves Make and mtime",
            r_ex.returncode == 0 and im_after.size == (100, 160)
            and ex_after.get(0x0112, 1) == 1 and ex_after.get(0x010F) == "Canon"
            and abs(int(ej.stat().st_mtime) - mtime0) <= 1,
            (im_after.size, dict(ex_after)))

        # 5. PNG with alpha intact
        pa = d / "alfa.png"
        rgba = np.zeros((40, 50, 4), dtype=np.uint8)
        rgba[:, :, :3] = [100, 150, 200]
        rgba[:, :25, 3] = 80
        rgba[:, 25:, 3] = 255
        Image.fromarray(rgba, "RGBA").save(pa)
        subprocess.run([BIN, "photo", "adjust", str(pa), json.dumps({"warm": 0.4})], check=True, stdout=subprocess.DEVNULL)
        got_a = np.asarray(Image.open(pa))
        chk("PNG with alpha preserves alpha channel intact", got_a.shape == (40, 50, 4) and np.array_equal(got_a[:, :, 3], rgba[:, :, 3]))

        # 6. --copy twice without overwriting or touching original
        orig_bytes = src.read_bytes()
        r_c1 = subprocess.run([BIN, "photo", "adjust", str(src), json.dumps({"sat": -1.0}), "--copy"], capture_output=True, text=True)
        r_c2 = subprocess.run([BIN, "photo", "adjust", str(src), json.dumps({"sat": -0.5}), "--copy"], capture_output=True, text=True)
        c1_p = Path(r_c1.stdout.strip())
        c2_p = Path(r_c2.stdout.strip())
        chk("--copy twice creates (editada) and (editada 2) without touching original",
            r_c1.returncode == 0 and r_c2.returncode == 0
            and c1_p.name == "grad (editada).png" and c2_p.name == "grad (editada 2).png"
            and c1_p.is_file() and c2_p.is_file() and src.read_bytes() == orig_bytes,
            (c1_p.name, c2_p.name))

        # 7. Broken photo and read-only folder
        broken = d / "rota.jpg"
        broken.write_bytes(b"corrupt")
        r_rot = subprocess.run([BIN, "photo", "adjust", str(broken), "{}"], capture_output=True)
        chk("broken photo returns code 2", r_rot.returncode == 2, r_rot.returncode)

        ro = d / "read_only"
        ro.mkdir()
        ro_f = ro / "f.png"
        Image.fromarray(base, "RGB").save(ro_f)
        os.chmod(ro, 0o555)
        try:
            r_ro = subprocess.run([BIN, "photo", "adjust", str(ro_f), json.dumps({"light": 0.1})], capture_output=True)
            chk("unwritable folder returns code 4", r_ro.returncode == 4, r_ro.returncode)
        finally:
            os.chmod(ro, 0o755)

        # 8. Rendimiento 24 MP (< 3 s)
        big = d / "24mp.jpg"
        Image.new("RGB", (6000, 4000), (110, 140, 170)).save(big, format="JPEG", quality=85)
        t0 = time.perf_counter()
        r_big = subprocess.run(
            [BIN, "photo", "adjust", str(big), json.dumps({"light": 0.2, "contrast": 0.2, "sat": 0.2, "vig": 0.4}), "--copy"],
            capture_output=True, text=True,
        )
        dt = time.perf_counter() - t0
        chk(f"24 MP in {dt:.2f} s (< 3.0 s)", r_big.returncode == 0 and dt < 3.0, f"{dt:.2f} s")

    return ("adjust", ok, failures)


def main():
    t0 = time.perf_counter()
    with concurrent.futures.ThreadPoolExecutor(max_workers=3) as ex:
        futs = [ex.submit(fn) for fn in (test_mpris, test_lyrics, test_adjust)]
        results = [f.result() for f in futs]

    total_ok = 0
    total_fail = 0
    for name, ok, failures in results:
        total_ok += ok
        total_fail += len(failures)
        print(f"== {name}: {ok} passed, {len(failures)} failed ==")
        for f in failures:
            print(f"  ✘ {f}")
    print(f"Total new tests: {total_ok} passed, {total_fail} failed ({time.perf_counter() - t0:.2f} s)")
    sys.exit(1 if total_fail else 0)


if __name__ == "__main__":
    main()

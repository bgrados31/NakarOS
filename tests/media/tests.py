"""Comparison with the original engines. Only in the temp home of run.sh."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import signal
import subprocess as sp
import sys
import time
from urllib.parse import unquote

from PIL import Image, ImageCms, ImageOps, PngImagePlugin

nakar = sys.argv[1]
home = Path.home()
assert str(home / "run") == os.environ["XDG_RUNTIME_DIR"] and home.parent == Path("/tmp")
ref = Path("../Referencia/Ryoku-Valorant/files/.config/quickshell").resolve()
gal = ref / "valorant-media"
audio = ref / "valorant-audio"
trash = home / "data/Trash"
os.chdir(home)


def execute(*args, code=0, env=None):
    r = sp.run(args, capture_output=True, text=True, env=env, timeout=10)
    assert r.returncode == code, (args, r.returncode, r.stderr, r.stdout)
    return r.stdout


def nak(*args, **kw):
    return execute(nakar, *args, **kw)


def path(s):
    return Path(json.loads(s) if s.startswith('"') else s)


def photo(*args, **kw):
    return nak("photo", *args, **kw)


def ff(*args):
    execute("ffmpeg", "-nostdin", "-v", "error", "-y", *args)


def equal(a, b):
    assert a == b, (repr(a)[:600], repr(b)[:600])


def files():
    pinned = home / "Pictures/Fija"
    for name in ["Pictures/Fija", "Pictures/Fija/hija", "Pictures/.hidden", "Pictures/proyecto/.git",
                   "Pictures/node_modules", "Downloads/a/b/c", "Downloads/a/b/c/d", "Videos", "Desktop"]:
        d = home / name
        d.mkdir(parents=True)
        (d / "á #%.JpG").touch()
    (home / "Pictures/proyecto/x.png").touch()
    equal(photo("folders", pinned), execute("python3", gal / "folders.py", pinned))
    d = home / "Videos"
    (d / "uno.mp4").touch()
    (d / "dos.gif").touch()
    (d / "nada.txt").touch()
    (d / "sub").mkdir()
    (d / "sub/otro.png").touch()
    def list(kind, level, pattern):
        out = execute("find", d, "-maxdepth", str(level), "-type", "f", "-iregex",
                       pattern, "-printf", "%T@\\t%s\\t%p\\n")
        rows = sorted(out.splitlines(True), key=lambda x: (x.split("\t")[0], x), reverse=True)
        equal(nak(kind, "list", d), "".join(rows[:200]))
    list("photo", 1, r".*\.\(jpg\|gif\|mp4\)")
    for i in range(205):
        (d / f"{i}.MP3").touch()
    deep = d / "a/b/c/d"
    deep.mkdir(parents=True)
    (deep / "fuera.mp3").touch()
    (deep.parent / "dentro.mp3").touch()
    list("audio", 4, r".*\.mp3")
    a, b = d / "dos.gif", d / "uno.mp4"
    equal(photo("state", a, d / "no existe", b), execute("stat", "-c", "%Y\t%s\t%n", a, b))
    odd = d / "árbol #100%\tuno\ndos.png"
    odd.touch()
    for lines in [photo("state", odd), photo("list", d)]:
        assert odd in [path(l.split("\t", 2)[2]) for l in lines.splitlines()]
    print("Folders, playlists, limit of 200, state, and special paths")


def rubbish():
    p = home / "á#%\t\nsí.txt"
    for datum in ["first", "second"]:
        p.write_text(datum)
        f = path(nak("trash", "put", p).strip())
        assert f.read_text() == datum and not p.exists()
        info = (trash / "info" / (f.name + ".trashinfo")).read_text()
        assert unquote(info.splitlines()[1]) == f"Path={p}"
    p.write_text("other")
    nak("trash", "undo", p, code=4)
    assert p.read_text() == "other"
    for datum in ["second", "first"]:
        p.unlink()
        nak("trash", "undo", p)
        equal(p.read_text(), datum)
    # The root of the second volume exists only inside the test mount namespace.
    (home / "mnt").mkdir()
    execute("unshare", "-Ur", "-m", "bash", "-ec", """
        mount -t tmpfs tmpfs mnt
        for trash in .Trash-0 .Trash/0; do
            if [[ $trash == .Trash/0 ]]; then mkdir mnt/.Trash; chmod 1777 mnt/.Trash; fi
            echo one >mnt/a
            test "$("$1" trash put "$PWD/mnt/a")" = "$PWD/mnt/$trash/files/a"
            grep -qx Path=a "mnt/$trash/info/a.trashinfo"
            "$1" trash undo "$PWD/mnt/a"
            grep -qx one mnt/a
        done
    """, "bash", nakar)
    print("Home trash, two volume variants, restore in order without overwriting")


def exif():
    f = home / "cámara #%.jpg"
    base.save(f)
    fields = ["Image.Make NIKON CORPORATION", "Image.Model NIKON D7200", "Photo.LensModel 18-55 mm f/3.5-5.6",
              "Photo.DateTimeOriginal 2025:07:26 10:00:05", "Photo.ExposureTime Rational 1/250",
              "Photo.FNumber Rational 28/10", "Photo.ISOSpeedRatings 200", "Photo.FocalLength Rational 50/1",
              "Photo.Flash 1", "GPSInfo.GPSLatitudeRef N", "GPSInfo.GPSLatitude 4/1 36/1 3588/100",
              "GPSInfo.GPSLongitudeRef W", "GPSInfo.GPSLongitude 74/1 4/1 5412/100", "Image.Artist Ana"]
    execute("exiv2", "-q", *["-Mset Exif." + s for s in fields], f)
    for p in [f, cover, home / "ausente"]:
        equal(json.loads(photo("data", p)), json.loads(execute("python3", gal / "exif.py", p)))
    print("Full EXIF, GPS, photo without data, and missing file")


def turns():
    profile = ImageCms.ImageCmsProfile(ImageCms.createProfile("sRGB")).tobytes()
    for n in range(1, 9):
        ex = Image.Exif()
        ex[274], ex[315] = n, "Ana"
        for ext in ["jpg", "png", "webp"]:
            f = home / f"á #100%\t\n{n}.{ext}"
            im = base.copy()
            if ext != "jpg":
                im.putalpha(130)
            text = PngImagePlugin.PngInfo()
            text.add_text("Title", "Un título")
            im.save(f, exif=ex, lossless=True, icc_profile=profile, pnginfo=text, subsampling=0)
            prior = f.read_bytes()
            date = f.stat().st_mtime_ns
            expected = ImageOps.exif_transpose(Image.open(f)).transpose(Image.Transpose.ROTATE_270)
            if ext == "jpg":
                other = home / f"script{n}.jpg"
                shutil.copy2(f, other)
                execute("bash", gal / "turn.sh", other, "r")
                equal(Image.open(other).tobytes(), expected.tobytes())
            photo("rotate", f, "r")
            current = Image.open(f)
            assert current.size == expected.size and current.tobytes() == expected.tobytes(), (n, ext)
            assert current.getexif()[274] == 1 and current.getexif()[315] == "Ana"
            assert current.info["icc_profile"] == profile and f.stat().st_mtime_ns == date
            if ext == "png":
                assert current.info["Title"] == "Un título"
            assert (trash / "files" / f.name).read_bytes() == prior
    print("8 orientations × JPEG, PNG and WebP, pixels, EXIF, ICC, alpha, and date")
    for ext in ["bmp", "png"]:
        p = home / ("espejo." + ext)
        base.save(p)
        photo("rotate", p, "h", "v", "l")
        equal(Image.open(p).tobytes(), base.transpose(Image.Transpose.ROTATE_270).tobytes())
    palette = home / "paleta.png"
    base.resize((47, 21)).quantize(colors=4).save(palette, bits=2)
    expected = Image.open(palette).transpose(Image.Transpose.ROTATE_270)
    photo("rotate", palette, "r")
    equal(Image.open(palette).convert("RGB").tobytes(), expected.convert("RGB").tobytes())
    anim = home / "anim.png"
    base.save(anim, save_all=True, append_images=[ImageOps.mirror(base)])
    odd = home / "impar.jpg"
    base.resize((13, 19)).save(odd)
    for p in [anim, odd]:
        prior = p.read_bytes()
        photo("rotate", p, "r", code=6)
        assert p.read_bytes() == prior
    photo("rotate", cover, "z", code=2)
    print("Combined operations, animation, imperfect JPEG, and invalid operation")


base = Image.new("RGB", (64, 32), "white")
base.paste("red", (0, 0, 16, 16))
base.paste("blue", (32, 16, 64, 32))
cover = home / "cover.png"
base.save(cover)
files()
rubbish()
exif()
turns()


def compare_tags(p, other, changes=None):
    order = "read" if changes is None else "write"
    args = [] if changes is None else [json.dumps(changes, ensure_ascii=False)]
    previous = json.loads(execute("python3", audio / "tags.py", order, other, *args))
    current = json.loads(nak("audio", "labels", order, p, *args))
    equal(current, previous)
    return current


def labels():
    for ext in ["mp3", "flac", "m4a", "ogg", "opus", "wav"]:
        p = home / f"música #50%\t\n.{ext}"
        other = home / f"script.{ext}"
        ff("-f", "lavfi", "-i", "sine=frequency=440:duration=1", "-metadata", "artist=Ana", p)
        shutil.copy2(p, other)
        compare_tags(p, other)
        before = p.read_bytes()
        changes = {"title": "Título con ñ", "artist": "Agente", "album": "Disco", "date": "2024",
                   "genre": "Rock", "track": "2", "cover": str(cover)}
        res = compare_tags(p, other, changes)
        if ext == "wav":
            assert not res["ok"] and p.read_bytes() == before
            assert compare_tags(p, other, {"title": "Cambio"})["ok"]
            continue
        assert res["ok"] and res["cover"], res
        equal((trash / "files" / p.name).read_bytes(), before)
        compare_tags(p, other)
        out = home / f"cache/{ext}.jpg"
        equal(nak("audio", "artwork", p, out), str(out) + "\n")
        jpg = out.read_bytes()
        out.unlink()
        equal(execute("bash", audio / "cover.sh", p, out), str(out) + "\n")
        equal(out.read_bytes(), jpg)
        assert compare_tags(p, other, {"title": "otro título"})["cover"]
        assert not compare_tags(p, other, {"cover": "-"})["cover"]
        compare_tags(p, other)
    p = home / "script.mp3"
    out = home / "inexistente.jpg"
    shutil.copyfile(cover, home / "FrOnT.PNG")
    equal(nak("audio", "artwork", p, out), execute("bash", audio / "cover.sh", p, out))
    equal(json.loads(nak("audio", "labels", "write", p, "{")), {"ok": False, "msg": "datos no válidos"})
    print("MP3, FLAC, M4A, Ogg, Opus, WAV tags, embedded and folder cover art")


def thumbnails():
    d = home / "pared"
    d.mkdir()
    p = d / "árbol #%.mp4"
    ff("-f", "lavfi", "-i", "testsrc2=s=128x96:d=3", p)
    output = execute("bash", ref / "valorant/wall-thumbs.sh", d)
    cache = home / "cache/valorant-ui/wall-thumbs"
    file = cache / (hashlib.md5(os.fsencode(p)).hexdigest() + ".jpg")
    prior = file.read_bytes()
    file.unlink()
    equal(photo("thumbnails", d), output)
    equal(file.read_bytes(), prior)
    assert not photo("thumbnails", d)
    for i in range(3):
        base.save(d / f"short\n{i}.gif")
    assert len(photo("thumbnails", d).splitlines()) == 3
    assert len(list(cache.glob("*.jpg"))) == 4
    for f in cache.iterdir():
        assert Image.open(f).width == 480
    print("Thumbnails, MD5 path, cache, and first frame on short GIFs")


def program(name, body):
    d = home / "bin"
    d.mkdir(exist_ok=True)
    f = d / name
    f.write_text("#!/bin/bash\nset -eu\n" + body)
    f.chmod(0o700)
    return dict(os.environ, PATH=f"{d}:{os.environ['PATH']}")


def edition():
    env = dict(os.environ, PATH=str(home / "empty"))
    assert not photo("edit", cover, code=3, env=env)
    second = home / "cambio.png"
    ImageOps.mirror(base).save(second)
    env = program("satty", 'cp "$HOME/cambio.png" "$4"\n')
    p = home / "edit.png"
    shutil.copy2(cover, p)
    date = p.stat().st_mtime_ns
    photo("edit", p, env=env)
    equal(p.read_bytes(), second.read_bytes())
    assert p.stat().st_mtime_ns == date
    photo("edit", p, env=env, code=1)
    jpg = home / "edit.jpg"
    base.save(jpg)
    photo("edit", jpg, env=env, code=1)
    equal((home / "edit_editada.png").read_bytes(), second.read_bytes())
    d = home / "read-only"
    d.mkdir()
    f = d / "x.png"
    shutil.copy2(cover, f)
    d.chmod(0o500)
    try:
        photo("rotate", f, "r", code=4)
        photo("edit", f, code=4, env=env)
    finally:
        d.chmod(0o700)
    sin = home / "lock"
    sin.touch()
    env["XDG_DATA_HOME"] = str(sin)
    for op in ["edit", "rotate"]:
        p = home / f"fails-{op}.png"
        shutil.copy2(cover, p)
        photo(op, p, *(["r"] if op == "rotate" else []), code=5, env=env)
        equal((home / f"fails-{op}_anterior.png").read_bytes(), cover.read_bytes())
    p = home / "script.mp3"
    original = p.read_bytes()
    res = nak("audio", "labels", "write", p, '{"title":"no"}', env=env)
    assert not json.loads(res)["ok"] and p.read_bytes() == original
    print("Mock Satty, missing, folder without permission, and failed trash")


def interrupt():
    for binary, file, args in [
        ("jpegtran", home / "cámara #%.jpg", ["photo", "rotate", home / "cámara #%.jpg", "r"]),
        ("ffmpeg", home / "script.mp3", ["audio", "labels", "write", home / "script.mp3", '{"title":"fresh"}']),
    ]:
        # Stop the helper once the temp file is written, without letting the engine publish the change.
        mark = home / binary
        env = program(binary, f'"{shutil.which(binary)}" "$@"\ntouch "{mark}"\nkill -STOP $$\n')
        original = file.read_bytes()
        proc = sp.Popen([nakar, *args], env=env, start_new_session=True)
        try:
            for _ in range(500):
                if mark.exists():
                    break
                time.sleep(.01)
            assert mark.exists() and proc.poll() is None
            proc.kill()
            assert proc.wait(timeout=2) == -signal.SIGKILL
            assert file.read_bytes() == original
        finally:
            os.killpg(proc.pid, signal.SIGKILL)
    print("SIGKILL during rotation and tag writing, two originals intact")


labels()
thumbnails()
edition()
interrupt()

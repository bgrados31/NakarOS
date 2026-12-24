"""Parallel tests for nakar packages (< 15 s)."""
import concurrent.futures
import gzip
import io
import json
import os
import shutil
import stat
import struct
import subprocess
import tarfile
import tempfile
import threading
import time
import zipfile
import zlib
from pathlib import Path

NAKAR = os.environ["NAKAR_BIN"]


def run_cmd(args, opt=None, extra_lines=None, env_extra=None, timeout=30):
    env = os.environ.copy()
    if env_extra:
        env.update(env_extra)
    stdin_data = json.dumps(opt or {}) + "\n"
    if extra_lines:
        for l in extra_lines:
            stdin_data += json.dumps(l) + "\n"
    r = subprocess.run(
        [NAKAR, "packages", *args],
        input=stdin_data,
        capture_output=True,
        text=True,
        env=env,
        timeout=timeout,
    )
    lines = [json.loads(l) for l in r.stdout.splitlines() if l.strip()]
    return r.returncode, lines, r.stderr


def test_round_trip():
    with tempfile.TemporaryDirectory(prefix="nakar-pk-rt-") as tmp:
        root = Path(tmp)
        src = root / "fuente"
        src.mkdir()
        f1 = src / "hola.txt"
        f1.write_text("¡Hola NakarOS!\n")
        os.chmod(f1, 0o755)
        old_ts = 1_700_000_000
        os.utime(f1, (old_ts, old_ts))
        (src / "sub").mkdir()
        (src / "sub/datos con espacios y ñ 🐚.bin").write_bytes(b"ABCD" * 2048)
        os.symlink("hola.txt", src / "enlace_hola")
        (src / ".hidden").write_text("x")
        (src / "Thumbs.db").write_text("rubbish")

        # Estimate excluding hidden and junk
        rc, lines, _ = run_cmd(
            ["estimate"],
            {"paths": [str(src)], "excludeHidden": True, "excludeJunk": True},
        )
        assert rc == 0 and lines[-1]["ok"] and lines[-1]["files"] == 3, (rc, lines)

        for fmt in ["zip", "7z", "tar", "tar.gz", "tar.xz", "tar.zst", "tar.bz2"]:
            arc = root / f"probe.{fmt}"
            rc, lines, err = run_cmd(
                ["create", str(arc)],
                {
                    "paths": [str(src)],
                    "format": fmt,
                    "level": 2,
                    "excludeHidden": True,
                    "excludeJunk": True,
                    "verify": True,
                },
            )
            assert rc == 0 and lines[-1]["ok"] and arc.exists(), (fmt, rc, lines, err)

            rc, lines, _ = run_cmd(["open", str(arc)])
            assert rc == 0 and lines[-1]["ok"], (fmt, rc, lines)
            head = lines[0]
            assert head["format"] == fmt and head["files"] == 3, (fmt, head)

            out = root / f"out_{fmt}"
            rc, lines, _ = run_cmd(["extract", str(arc), str(out)], {"rule": "replace"})
            assert rc == 0 and lines[-1]["ok"], (fmt, rc, lines)
            assert (out / "fuente/hola.txt").read_text() == "¡Hola NakarOS!\n"
            # Preserves mtime (±2 s due to DOS rounding in ZIP)
            assert abs((out / "fuente/hola.txt").stat().st_mtime - old_ts) <= 2, fmt
            # Preserves symlink
            assert (out / "fuente/enlace_hola").is_symlink(), fmt
            assert os.readlink(out / "fuente/enlace_hola") == "hola.txt", fmt

        # Content detection (no extension and fake extension)
        sin_ext = root / "download"
        shutil.copy(root / "probe.tar.gz", sin_ext)
        rc, lines, _ = run_cmd(["open", str(sin_ext)])
        assert rc == 0 and lines[0]["format"] == "tar.gz", (rc, lines)

        lie = root / "mentira.zip"
        shutil.copy(root / "probe.7z", lie)
        rc, lines, _ = run_cmd(["open", str(lie)])
        assert rc == 0 and lines[0]["format"] == "7z", (rc, lines)

        # Comprimido suelto .gz
        gz_path = root / "suelto.txt.gz"
        with gzip.open(gz_path, "wb") as f:
            f.write(b"contenido suelto gz")
        rc, lines, _ = run_cmd(["open", str(gz_path)])
        assert rc == 0 and lines[0]["format"] == "gz" and lines[0]["size"] == 19, (rc, lines)
        out_gz = root / "out_gz"
        rc, lines, _ = run_cmd(["extract", str(gz_path), str(out_gz)], {"rule": "replace"})
        assert rc == 0 and (out_gz / "suelto.txt").read_bytes() == b"contenido suelto gz"

        # View (without +x and deletes folder if it fails) and clean up
        cache = root / "cache"
        rc, lines, _ = run_cmd(
            ["show", str(root / "probe.zip"), "fuente/hola.txt"],
            env_extra={"XDG_CACHE_HOME": str(cache)},
        )
        assert rc == 0 and lines[-1]["ok"], (rc, lines)
        ver_path = Path(lines[-1]["path"])
        assert ver_path.read_text() == "¡Hola NakarOS!\n"
        assert (ver_path.stat().st_mode & 0o111) == 0, "ver left execute permission"
        assert (ver_path.parent.parent.stat().st_mode & 0o777) == 0o700

        # View missing -> fails and leaves no extra temp folder
        before_dirs = list((cache / "nakar/packages-view").iterdir())
        rc, _, _ = run_cmd(
            ["show", str(root / "probe.zip"), "no_existe.txt"],
            env_extra={"XDG_CACHE_HOME": str(cache)},
        )
        assert rc != 0 and list((cache / "nakar/packages-view").iterdir()) == before_dirs

        rc, lines, _ = run_cmd(["clean"], {"days": 1}, env_extra={"XDG_CACHE_HOME": str(cache)})
        assert rc == 0 and any((cache / "nakar/packages-view").iterdir()), "today's files stay"
        rc, lines, _ = run_cmd(["clean"], env_extra={"XDG_CACHE_HOME": str(cache)})
        assert rc == 0 and not any((cache / "nakar/packages-view").iterdir())
    return "round_trip (7 formatos + enlaces + mtime + magia + gz + ver/limpiar)"


def test_passwords_y_cmdline():
    with tempfile.TemporaryDirectory(prefix="nakar-pk-pw-") as tmp:
        root = Path(tmp)
        f = root / "secreto.txt"
        f.write_text("top secret 42")
        secret = "Cl4veUltraSecreta_98765"
        leaked = []
        stop = threading.Event()

        def watch_proc():
            while not stop.is_set():
                for pid in os.listdir("/proc"):
                    if not pid.isdigit():
                        continue
                    try:
                        cmd = Path(f"/proc/{pid}/cmdline").read_bytes()
                        if secret.encode() in cmd:
                            leaked.append((pid, cmd))
                    except OSError:
                        pass
                time.sleep(0.005)

        th = threading.Thread(target=watch_proc, daemon=True)
        th.start()
        try:
            # ZIP AES-256
            zp = root / "enc.zip"
            rc, lines, err = run_cmd(
                ["create", str(zp)],
                {"paths": [str(f)], "format": "zip", "password": secret},
            )
            assert rc == 0 and lines[-1]["ok"], (rc, lines, err)
            rc, lines, _ = run_cmd(["extract", str(zp), str(root / "bad_zip")], {"password": "bad"})
            assert rc == 2 and lines[-1]["code"] == "password", (rc, lines)
            rc, lines, _ = run_cmd(
                ["extract", str(zp), str(root / "ok_zip")],
                {"password": secret, "rule": "replace"},
            )
            assert rc == 0 and (root / "ok_zip/secreto.txt").read_text() == "top secret 42"

            # 7z with encrypted headers (encryptNames) and odd name `-pX.7z` (-spd --)
            for name_arc in ["enc.7z", "-pX.7z", "@list[1].7z"]:
                s7 = root / name_arc
                rc, lines, err = run_cmd(
                    ["create", str(s7)],
                    {"paths": [str(f)], "format": "7z", "password": secret, "encryptNames": True, "solid": True},
                )
                assert rc == 0 and lines[-1]["ok"], (name_arc, rc, lines, err)
                rc, lines, _ = run_cmd(["open", str(s7)], {"password": "bad"})
                assert rc == 2 and lines[-1]["code"] == "password", (name_arc, rc, lines)
                rc, lines, _ = run_cmd(["open", str(s7)], {"password": secret})
                assert rc == 0 and lines[0]["encrypted"] and lines[0]["headersEncrypted"] is True, (name_arc, rc, lines)

            # Also test with classic p7zip (7z) forcing NAKAR_7Z
            p7z = "/nix/store/bcxzr5qlc3qsbq4vfd53mplw68najz4p-p7zip-17.06/bin/7z"
            if os.path.exists(p7z):
                rc, lines, _ = run_cmd(
                    ["extract", str(root / "enc.7z"), str(root / "ok_p7z")],
                    {"password": secret, "rule": "replace"},
                    env_extra={"NAKAR_7Z": p7z},
                )
                assert rc == 0 and (root / "ok_p7z/secreto.txt").read_text() == "top secret 42"
        finally:
            stop.set()
            th.join()

        assert not leaked, f"Password leaked in /proc/*/cmdline: {leaked}"
    return "passwords (zip AES-256 + 7zz/7z mhe + -pX/@lista, 0 cmdline leaks)"


def test_parts_and_change():
    with tempfile.TemporaryDirectory(prefix="nakar-pk-part-") as tmp:
        root = Path(tmp)
        big = root / "grande.bin"
        big.write_bytes(os.urandom(2_200_000))
        arc = root / "div.7z"
        rc, lines, err = run_cmd(
            ["create", str(arc)],
            {"paths": [str(big)], "format": "7z", "volumeMB": 1, "level": 1},
        )
        assert rc == 0 and len(lines[-1]["parts"]) >= 2, (rc, lines, err)
        first = root / lines[-1]["parts"][0]
        rc, lines, _ = run_cmd(["open", str(first)])
        assert rc == 0 and len(lines[0]["parts"]) >= 2, (rc, lines)
        out = root / "out_part"
        rc, lines, _ = run_cmd(["extract", str(first), str(out)], {"rule": "replace"})
        assert rc == 0 and (out / "grande.bin").read_bytes() == big.read_bytes()

        # Missing middle part (.001 and .003 without .002) -> damaged "Missing part 2"
        (root / "roto.7z.001").write_bytes(b"a")
        (root / "roto.7z.003").write_bytes(b"c")
        rc, lines, _ = run_cmd(["open", str(root / "roto.7z.001")])
        assert rc == 3 and lines[-1]["code"] == "damaged" and "parte 2" in lines[-1]["error"].lower(), (rc, lines)

        # Short multibyte name (detect_parts must not panic)
        jp = root / "x日本.zip"
        with zipfile.ZipFile(jp, "w") as zf:
            zf.writestr("a.txt", b"ok")
        rc, lines, _ = run_cmd(["open", str(jp)])
        assert rc == 0 and lines[0]["files"] == 1, (rc, lines)

        # Modify (fast path without recompressing and full path with mkdir) + 0640 permissions preserved
        a = root / "a.txt"
        b = root / "b.txt"
        c = root / "c.txt"
        a.write_text("one")
        b.write_text("two")
        c.write_text("three")
        zp = root / "edit.zip"
        rc, _, _ = run_cmd(["create", str(zp)], {"paths": [str(a), str(b)], "format": "zip"})
        assert rc == 0
        os.chmod(zp, 0o640)
        # Fast path (7zz a/d/rn without mkdir)
        rc, lines, err = run_cmd(
            ["change", str(zp)],
            {"delete": ["b.txt"], "rename": {"a.txt": "carpeta/renombrado.txt"}, "add": [str(c)]},
        )
        assert rc == 0 and lines[-1]["ok"], (rc, lines, err)
        assert (zp.stat().st_mode & 0o777) == 0o640, oct(zp.stat().st_mode)
        # Full path with mkdir
        rc, lines, err = run_cmd(["change", str(zp)], {"mkdir": ["empty"]})
        assert rc == 0 and lines[-1]["ok"], (rc, lines, err)
        assert (zp.stat().st_mode & 0o777) == 0o640, oct(zp.stat().st_mode)
        rc, lines, _ = run_cmd(["open", str(zp)])
        items = {it["path"] for l in lines[1:-1] if "items" in l for it in l["items"]}
        assert "carpeta/renombrado.txt" in items and "c.txt" in items and "empty" in items and "b.txt" not in items, items

        # Add inside a folder, with and without fast path; nothing is overwritten when renaming
        def inside(p, pw=None):
            _, ls, _ = run_cmd(["open", str(p)], {"password": pw} if pw else {})
            return {it["path"].rstrip("/") for l in ls if "items" in l for it in l["items"]}

        for fmt in ["zip", "7z", "tar.gz"]:
            q = root / f"into.{fmt}"
            run_cmd(["create", str(q)], {"paths": [str(a), str(b)], "format": fmt})
            rc, lines, err = run_cmd(["change", str(q)], {"add": [str(c)], "into": "x/y", "mkdir": ["v/w"]})
            assert rc == 0, (fmt, lines, err)
            assert {"x/y/c.txt", "v/w", "a.txt", "b.txt"} <= inside(q), (fmt, inside(q))
            before = q.read_bytes()
            rc, lines, _ = run_cmd(["change", str(q)], {"rename": {"a.txt": "b.txt"}})
            assert rc == 7 and q.read_bytes() == before, (fmt, lines)
            rc, lines, _ = run_cmd(["change", str(q)], {"rename": {"x": "z"}})
            assert rc == 0 and "z/y/c.txt" in inside(q), (fmt, lines, inside(q))
            rc, lines, _ = run_cmd(["change", str(q)], {"rename": {"a.txt": "b.txt", "b.txt": "a.txt"}}) if fmt == "zip" else (0, [], "")
            assert rc == 0 and {"a.txt", "b.txt"} <= inside(q), (fmt, lines)

        # Undo a change and redo it; on another disk too
        for keep in [root / "before/uno", Path("/dev/shm") / f"nakar-before-{os.getpid()}"]:
            q = root / "into.zip"
            before = q.read_bytes()
            rc, lines, _ = run_cmd(["change", str(q)], {"delete": ["a.txt"], "keep": str(keep)})
            assert rc == 0 and lines[-1]["kept"] and "a.txt" not in inside(q), lines
            fresh = q.read_bytes()
            for delay in [before, fresh, before]:
                rc, lines, _ = run_cmd(["back", str(q), str(keep)])
                assert rc == 0 and q.read_bytes() == delay, lines
            keep.unlink()

        # Nothing is added to a password-protected archive without the right password
        for fmt in ["zip", "7z"]:
            q = root / f"password.{fmt}"
            run_cmd(["create", str(q)], {"paths": [str(a)], "format": fmt, "password": "good"})
            before = q.read_bytes()
            for bad in [{}, {"password": "bad"}]:
                rc, lines, _ = run_cmd(["change", str(q)], {"add": [str(c)], **bad})
                assert rc == 2 and q.read_bytes() == before, (fmt, bad, lines)
            rc, lines, _ = run_cmd(["change", str(q)], {"add": [str(c)], "password": "good"})
            assert rc == 0, (fmt, lines)
            rc, lines, _ = run_cmd(["test", str(q)], {"password": "good"})
            assert rc == 0, (fmt, lines)
    return "parts (.001, missing, x日本) and modify (fast, mkdir, into, permissions, taken names, password)"


def test_safety_and_legacy():
    with tempfile.TemporaryDirectory(prefix="nakar-pk-sec-") as tmp:
        root = Path(tmp)

        # 1. Path traversal ../ in tar -> error
        bad_tar = root / "traversal.tar"
        with tarfile.open(bad_tar, "w") as tf:
            ti = tarfile.TarInfo("../escape.txt")
            ti.size = 4
            tf.addfile(ti, io.BytesIO(b"malo"))
        rc, lines, _ = run_cmd(["extract", str(bad_tar), str(root / "out1")], {"rule": "replace"})
        assert rc != 0 and not (root / "escape.txt").exists(), (rc, lines)

        # 2. Escape via chained symlinks + absolute link + duplicate link+file
        chain_tar = root / "chain.tar"
        with tarfile.open(chain_tar, "w") as tf:
            # Valid file
            ok_ti = tarfile.TarInfo("bueno.txt")
            ok_ti.size = 2
            tf.addfile(ok_ti, io.BytesIO(b"ok"))
            # Chained symlink: a/b/up -> ../.. (valid, depth 2), c -> a/b/up/../../.. (invalid!)
            t1 = tarfile.TarInfo("a/b/up")
            t1.type = tarfile.SYMTYPE
            t1.linkname = "../.."
            tf.addfile(t1)
            t2 = tarfile.TarInfo("c")
            t2.type = tarfile.SYMTYPE
            t2.linkname = "a/b/up/../../.."
            tf.addfile(t2)
            t3 = tarfile.TarInfo("c/evil.txt")
            t3.size = 4
            tf.addfile(t3, io.BytesIO(b"evil"))
            # Enlace absoluto
            t4 = tarfile.TarInfo("abs_link")
            t4.type = tarfile.SYMTYPE
            t4.linkname = "/etc/passwd"
            tf.addfile(t4)
            # Duplicate link + file with same name
            t5 = tarfile.TarInfo("dup")
            t5.type = tarfile.SYMTYPE
            t5.linkname = "bueno.txt"
            tf.addfile(t5)
            t6 = tarfile.TarInfo("dup")
            t6.size = 3
            tf.addfile(t6, io.BytesIO(b"xyz"))

        out2 = root / "out2"
        rc, lines, _ = run_cmd(["extract", str(chain_tar), str(out2)], {"rule": "replace"})
        assert rc == 0 and lines[-1]["ok"], (rc, lines)
        skipped = lines[-1]["skipped"]
        assert "c" in skipped and "abs_link" in skipped, skipped
        assert (out2 / "bueno.txt").read_text() == "ok"
        assert not (root / "evil.txt").exists() and not (out2 / "abs_link").exists()
        assert (out2 / "dup").is_file() and (out2 / "dup").read_text() == "xyz"

        # 3. Legitimate names (`1: intro.txt`, `a//b`, `a/./b`, `/usr/x` tar -P) + no setuid
        legit_tar = root / "legit.tar"
        with tarfile.open(legit_tar, "w") as tf:
            for nm, mode in [("1: intro.txt", 0o644), ("a//b.txt", 0o644), ("a/./c.txt", 0o644), ("/usr/x.txt", 0o4755)]:
                ti = tarfile.TarInfo(nm)
                ti.mode = mode
                ti.size = 3
                tf.addfile(ti, io.BytesIO(b"abc"))
        out3 = root / "out3"
        rc, lines, _ = run_cmd(["extract", str(legit_tar), str(out3)], {"rule": "replace"})
        assert rc == 0, (rc, lines)
        assert (out3 / "1: intro.txt").exists() and (out3 / "a/b.txt").exists() and (out3 / "a/c.txt").exists()
        assert (out3 / "usr/x.txt").exists() and ((out3 / "usr/x.txt").stat().st_mode & stat.S_ISUID) == 0

        # 4. Bomb (80 MB of zeros in ZIP -> ask:bomb -> cancel)
        bomb = root / "bomba.zip"
        with zipfile.ZipFile(bomb, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=9) as zf:
            zf.writestr("ceros.bin", b"\0" * (80 * 1024 * 1024))
        out4 = root / "out4"
        rc, lines, _ = run_cmd(
            ["extract", str(bomb), str(out4)],
            {"rule": "replace"},
            extra_lines=[{"continue": False}],
        )
        assert rc == 8 and any(l.get("ask") == "bomb" for l in lines) and not (out4 / "ceros.bin").exists(), (rc, lines)

        # 5. Out of space (simulated with NAKAR_SPACE_FREE)
        small = root / "small.zip"
        with zipfile.ZipFile(small, "w") as zf:
            zf.writestr("a.txt", b"x" * 1000)
        rc, lines, _ = run_cmd(
            ["extract", str(small), str(root / "out5")],
            {"rule": "replace"},
            env_extra={"NAKAR_SPACE_FREE": "10"},
        )
        assert rc == 4 and lines[-1]["code"] == "space", (rc, lines)

        # 6. Conflicts: rule:"both" on top-level folder -> "carpeta (2)" and exact path; + base:"a/b"
        nested = root / "nested.zip"
        with zipfile.ZipFile(nested, "w") as zf:
            zf.writestr("proj/sub/c.txt", b"fresh")
        out6 = root / "out6"
        (out6 / "proj").mkdir(parents=True)
        (out6 / "proj/viejo.txt").write_text("queda intacto")
        rc, lines, _ = run_cmd(["extract", str(nested), str(out6)], {"rule": "both", "smart": True})
        assert rc == 0, (rc, lines)
        final_dir = Path(lines[-1]["path"])
        assert final_dir.name == "proj (copia)" and (final_dir / "sub/c.txt").read_text() == "fresh", lines[-1]
        assert not (out6 / "proj/sub").exists()

        out_base = root / "out_base"
        rc, lines, _ = run_cmd(
            ["extract", str(nested), str(out_base)],
            {"only": ["proj/sub/c.txt"], "base": "proj/sub", "rule": "replace"},
        )
        assert rc == 0 and Path(lines[-1]["path"]) == out_base / "c.txt" and (out_base / "c.txt").read_text() == "fresh", lines[-1]

        # 7. Legacy CP850 and Shift-JIS names (real Kanji with glib) + duplicates -> name (2)
        legacy = root / "legacy.zip"
        cp850_name = "canci\xa2n_\xa4.txt".encode("latin-1")
        sjis_name = "日本語.txt".encode("shift_jis")
        write_zip_raw(legacy, [(cp850_name, b"hola"), (sjis_name, b"kanji"), (b"dup.txt", b"1"), (b"dup.txt", b"2")])
        rc, lines, _ = run_cmd(["open", str(legacy)])
        assert rc == 0
        items = [it["name"] for l in lines[1:-1] if "items" in l for it in l["items"]]
        assert "canción_ñ.txt" in items and "日本語.txt" in items, items
        out_dup = root / "out_dup"
        rc, lines, _ = run_cmd(["extract", str(legacy), str(out_dup)], {"rule": "replace"})
        assert rc == 0 and (out_dup / "dup.txt").read_text() == "1" and (out_dup / "dup (copia).txt").read_text() == "2"
    return "seguridad (enlaces encadenados, skipped, 1:intro, base, both carpeta, CP850+SJIS Kanji, dup)"


def test_formats_extra():
    with tempfile.TemporaryDirectory(prefix="nakar-pk-extra-") as tmp:
        root = Path(tmp)
        src = root / "src"
        src.mkdir()
        (src / "hola.txt").write_text("contenido extra")

        tested = []

        # ISO with xorriso
        if shutil.which("xorriso"):
            iso = root / "disco.iso"
            subprocess.run(
                ["xorriso", "-as", "mkisofs", "-R", "-J", "-o", str(iso), str(src)],
                check=True,
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
            )
            rc, lines, _ = run_cmd(["open", str(iso)])
            assert rc == 0 and lines[0]["format"] == "iso" and lines[0]["files"] >= 1, (rc, lines)
            out_iso = root / "out_iso"
            rc, _, _ = run_cmd(["extract", str(iso), str(out_iso)], {"rule": "replace"})
            assert rc == 0 and (out_iso / "hola.txt").read_text() == "contenido extra"
            tested.append("iso")

        # DEB (ar + debian-binary + control.tar.gz + data.tar.gz)
        if shutil.which("ar"):
            deb_dir = root / "deb_build"
            deb_dir.mkdir()
            (deb_dir / "debian-binary").write_text("2.0\n")
            with tarfile.open(deb_dir / "control.tar.gz", "w:gz") as tf:
                ti = tarfile.TarInfo("control")
                data = b"Package: prueba\nVersion: 1.0\nArchitecture: all\n"
                ti.size = len(data)
                tf.addfile(ti, io.BytesIO(data))
            with tarfile.open(deb_dir / "data.tar.gz", "w:gz") as tf:
                tf.add(src / "hola.txt", arcname="usr/share/probe/hola.txt")
            deb = root / "paq.deb"
            subprocess.run(
                ["ar", "r", str(deb), "debian-binary", "control.tar.gz", "data.tar.gz"],
                cwd=deb_dir,
                check=True,
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
            )
            rc, lines, _ = run_cmd(["open", str(deb)])
            assert rc == 0 and lines[0]["format"] == "deb" and lines[0]["files"] == 3, (rc, lines)
            tested.append("deb")

        # CAB with gcab
        if shutil.which("gcab"):
            cab = root / "file.cab"
            subprocess.run(
                ["gcab", "-c", str(cab), "hola.txt"],
                cwd=src,
                check=True,
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
            )
            rc, lines, _ = run_cmd(["open", str(cab)])
            assert rc == 0 and lines[0]["format"] == "cab" and lines[0]["files"] == 1, (rc, lines)
            out_cab = root / "out_cab"
            rc, _, _ = run_cmd(["extract", str(cab), str(out_cab)], {"rule": "replace"})
            assert rc == 0 and (out_cab / "hola.txt").read_text() == "contenido extra"
            tested.append("cab")

        assert len(tested) == 3, tested
    return f"formatos extra ({', '.join(tested)})"


def test_cancel():
    with tempfile.TemporaryDirectory(prefix="nakar-pk-cancel-") as tmp:
        root = Path(tmp)
        big = root / "datos.bin"
        big.write_bytes(os.urandom(12_000_000))

        # Cancel create
        arc = root / "cancel.tar.xz"
        p = subprocess.Popen(
            [NAKAR, "packages", "create", str(arc)],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            text=True,
        )
        p.stdin.write(json.dumps({"paths": [str(big)], "format": "tar.xz", "level": 5}) + "\n")
        p.stdin.flush()
        time.sleep(0.15)
        p.stdin.write(json.dumps({"cancel": True}) + "\n")
        p.stdin.flush()
        out, _ = p.communicate(timeout=10)
        lines = [json.loads(l) for l in out.splitlines() if l.strip()]
        assert p.returncode == 8 and lines[-1]["code"] == "cancelled" and not arc.exists(), (p.returncode, lines)

        # Cancel change
        zp = root / "base.zip"
        rc, _, _ = run_cmd(["create", str(zp)], {"paths": [str(big)], "format": "zip", "level": 1})
        assert rc == 0
        orig_bytes = zp.read_bytes()
        p2 = subprocess.Popen(
            [NAKAR, "packages", "change", str(zp)],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            text=True,
        )
        p2.stdin.write(json.dumps({"format": "tar.xz", "level": 5, "mkdir": ["fresh"]}) + "\n")
        p2.stdin.flush()
        time.sleep(0.15)
        p2.stdin.write(json.dumps({"cancel": True}) + "\n")
        p2.stdin.flush()
        out2, _ = p2.communicate(timeout=10)
        lines2 = [json.loads(l) for l in out2.splitlines() if l.strip()]
        assert p2.returncode == 8 and lines2[-1]["code"] == "cancelled" and zp.read_bytes() == orig_bytes, (p2.returncode, lines2)

        # Cancelar extraer
        big_xz = root / "big.tar.xz"
        rc, _, _ = run_cmd(["create", str(big_xz)], {"paths": [str(big)], "format": "tar.xz", "level": 1})
        assert rc == 0
        out_dir = root / "cancel_out"
        p3 = subprocess.Popen(
            [NAKAR, "packages", "extract", str(big_xz), str(out_dir)],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            text=True,
        )
        p3.stdin.write(json.dumps({"rule": "replace"}) + "\n")
        p3.stdin.flush()
        first_line = p3.stdout.readline()
        try:
            p3.stdin.write(json.dumps({"cancel": True}) + "\n")
            p3.stdin.flush()
        except BrokenPipeError:
            pass
        rest_out, _ = p3.communicate(timeout=10)
        lines3 = [json.loads(l) for l in (first_line + rest_out).splitlines() if l.strip()]
        assert p3.returncode == 8 and lines3[-1]["code"] == "cancelled" and not (out_dir / "datos.bin").exists(), (p3.returncode, lines3)
    return "cancel (create, modify, and extract)"


def test_100k():
    with tempfile.TemporaryDirectory(prefix="nakar-pk-100k-") as tmp:
        zp = Path(tmp) / "cienmil.zip"
        t_gen = time.monotonic()
        inputs = [(f"d{i // 1000:03d}/f{i:06d}.txt".encode("ascii"), b"") for i in range(100_000)]
        write_zip_raw(zp, inputs)
        gen_s = time.monotonic() - t_gen

        t0 = time.monotonic()
        p = subprocess.Popen(
            [NAKAR, "packages", "open", str(zp)],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            text=True,
        )
        p.stdin.write("{}\n")
        p.stdin.close()

        peak_kb = 0
        def poll_rss():
            nonlocal peak_kb
            st = Path(f"/proc/{p.pid}/status")
            while p.poll() is None:
                try:
                    for line in st.read_text().splitlines():
                        if line.startswith("VmHWM:"):
                            peak_kb = max(peak_kb, int(line.split()[1]))
                except OSError:
                    break
                time.sleep(0.01)

        th = threading.Thread(target=poll_rss, daemon=True)
        th.start()
        count = 0
        batches = 0
        head = None
        last = None
        for raw in p.stdout:
            msg = json.loads(raw)
            if head is None:
                head = msg
            elif "items" in msg:
                batches += 1
                count += len(msg["items"])
            else:
                last = msg
        p.wait(timeout=15)
        th.join()
        elapsed_ms = (time.monotonic() - t0) * 1000.0
        assert p.returncode == 0 and head["files"] == 100_000 and count == 100_000 and last["ok"], (head, count, last)
        assert batches >= 100, batches
        assert peak_kb < 120_000, f"Memoria pico excesiva: {peak_kb} kB"
        return f"100k entradas (gen {gen_s:.2f}s, abrir {elapsed_ms:.0f} ms, {batches} tandas, pico {peak_kb / 1024:.1f} MB)"


def write_zip_raw(path: Path, items):
    cd = bytearray()
    offset = 0
    with open(path, "wb") as f:
        for name_b, data in items:
            crc = zlib.crc32(data) & 0xFFFFFFFF
            sz = len(data)
            nlen = len(name_b)
            lh = struct.pack("<4sHHHHHIIIHH", b"PK\x03\x04", 20, 0, 0, 0, 0, crc, sz, sz, nlen, 0)
            f.write(lh)
            f.write(name_b)
            if sz:
                f.write(data)
            cd += struct.pack(
                "<4sHHHHHHIIIHHHHHII",
                b"PK\x01\x02", 20, 20, 0, 0, 0, 0, crc, sz, sz, nlen, 0, 0, 0, 0, 0, offset,
            )
            cd += name_b
            offset += len(lh) + nlen + sz
        cd_offset = offset
        f.write(cd)
        n_items = len(items)
        if n_items >= 0xFFFF or cd_offset >= 0xFFFFFFFF:
            z64_off = cd_offset + len(cd)
            f.write(struct.pack("<4sQHHIIQQQQ", b"PK\x06\x06", 44, 45, 45, 0, 0, n_items, n_items, len(cd), cd_offset))
            f.write(struct.pack("<4sIQI", b"PK\x06\x07", 0, z64_off, 1))
            f.write(struct.pack("<4sHHHHIIH", b"PK\x05\x06", 0, 0, 0xFFFF, 0xFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0))
        else:
            f.write(struct.pack("<4sHHHHIIH", b"PK\x05\x06", 0, 0, n_items, n_items, len(cd), cd_offset, 0))


def main():
    t0 = time.monotonic()
    tests = [
        test_round_trip,
        test_passwords_y_cmdline,
        test_parts_and_change,
        test_safety_and_legacy,
        test_formats_extra,
        test_cancel,
        test_100k,
    ]
    with concurrent.futures.ThreadPoolExecutor(max_workers=len(tests)) as ex:
        futs = {ex.submit(fn): fn.__name__ for fn in tests}
        for fut in concurrent.futures.as_completed(futs):
            res = fut.result()
            print(f"OK {res}", flush=True)
    dt = time.monotonic() - t0
    print(f"All packages tests passed ({dt:.2f} s)", flush=True)
    assert dt < 15.0, f"Exceeded 15 s ({dt:.2f} s)"


if __name__ == "__main__":
    main()

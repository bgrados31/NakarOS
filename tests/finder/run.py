"""Tests for nakar search: files, scoring, exclusions, 600 cache, math, conversions, dates, and 200 000 files."""
import json
import os
import subprocess
import tempfile
import time
from pathlib import Path

NAKAR = os.environ["NAKAR_BIN"]


def ask(proc, qid: int, q: str, wait_done: bool = True):
    proc.stdin.write(json.dumps({"id": qid, "q": q}) + "\n")
    proc.stdin.flush()
    last = None
    while True:
        line = proc.stdout.readline()
        assert line, f"EOF waiting for response for id={qid} ({q!r})"
        msg = json.loads(line)
        if msg["id"] != qid:
            continue
        last = msg
        if not wait_done or msg["done"]:
            return last


def test_functional():
    with tempfile.TemporaryDirectory(prefix="nakar-finder-") as tmp:
        root = Path(tmp)
        home = root / "home"
        cache = root / "cache"
        data = root / "data"
        home.mkdir()
        cache.mkdir()
        data.mkdir()

        # Test tree with accents, folders, exclusions, and symlink loop
        (home / "Canción Épica.mp3").write_bytes(b"mp3")
        (home / "Documentos").mkdir()
        (home / "Documentos/informe_final.pdf").write_bytes(b"pdf")
        (home / "Documentos/sub/profundo").mkdir(parents=True)
        (home / "Documentos/sub/profundo/informe_extra.txt").write_bytes(b"txt")
        (home / "Documentos/reciente_informe.md").write_bytes(b"md")
        (home / "Proyectos").mkdir()
        (home / "Proyectos/node_modules").mkdir()
        (home / "Proyectos/node_modules/informe_oculto.js").write_bytes(b"js")
        (home / "Proyectos/target").mkdir()
        (home / "Proyectos/target/informe_build.rs").write_bytes(b"rs")
        (home / "Proyectos/.git").mkdir()
        (home / "Proyectos/.git/informe_git").write_bytes(b"git")
        (home / ".secreto_informe.txt").write_bytes(b"sec")
        (home / "Cache").mkdir()
        (home / "Cache/informe_cache.dat").write_bytes(b"c")
        os.symlink(home, home / "Proyectos/bucle")

        # Recent file in recently-used.xbel
        rec_path = home / "Documentos/reciente_informe.md"
        (data / "recently-used.xbel").write_text(
            f'<?xml version="1.0" encoding="UTF-8"?>\n'
            f'<xbel version="1.0"><bookmark href="file://{rec_path}"/></xbel>\n'
        )

        env = os.environ.copy()
        env.update(
            {
                "HOME": str(home),
                "XDG_CACHE_HOME": str(cache),
                "XDG_DATA_HOME": str(data),
                "NAKAR_TODAY": "2026-12-22",
            }
        )

        proc = subprocess.Popen(
            [NAKAR, "search"],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            text=True,
            env=env,
        )
        try:
            # 1. Accents, case, and tokens in any order
            r = ask(proc, 1, "epica cancion")
            names = [f["name"] for f in r["files"]]
            assert names == ["Canción Épica.mp3"], r
            assert r["files"][0]["kind"] == "audio"
            assert r["calc"] is None

            # 2. Exclusions and scoring (recent + starts with + near HOME)
            r = ask(proc, 2, "informe")
            names = [f["name"] for f in r["files"]]
            assert "informe_final.pdf" in names and "reciente_informe.md" in names, names
            assert all("hidden" not in n and "build" not in n and "git" not in n and "secret" not in n and "cache" not in n for n in names), names
            assert names.index("informe_final.pdf") < names.index("informe_extra.txt"), names

            # 3. Math calculations + Spanish format + discarding non-calculations
            cases_calc = [
                ("100 / 8", "12,5", "12.5"),
                ("15 % de 240", "36", "36"),
                ("240 + 15 %", "276", "276"),
                ("2^10", "1\u202f024", "1024"),
                ("raíz(81) + sqrt(16)", "13", "13"),
                ("(3,5 + 1,5) × 4 ÷ 2", "10", "10"),
                ("10 % 3", "1", "1"),
                ("log(1000)", "3", "3"),
                ("ln(e)", "1", "1"),
                ("cos(0) + sin(0) + tan(0)", "1", "1"),
            ]
            qid = 10
            for expr, exp_text, exp_copy in cases_calc:
                r = ask(proc, qid, expr)
                assert r["calc"] is not None, (expr, r)
                assert r["calc"]["text"] == exp_text and r["calc"]["copy"] == exp_copy, (expr, r["calc"])
                qid += 1

            for no_calc in ["2024", "photo-1", "report", "10 eur en usd"]:
                r = ask(proc, qid, no_calc)
                assert r["calc"] is None, (no_calc, r["calc"])
                qid += 1

            # 4. Conversions (length, weight, temp, volume, area, speed, data KB/KiB, time)
            cases_conv = [
                ("10 km en millas", "6.213712", "6,21 millas"),
                ("123 m en millas", "0.076429", "0,07643 millas"),
                ("70 kg a lb", "154.323584", "154,32 libras"),
                ("30 c en f", "86", "86 °F"),
                ("500 ml en l", "0.5", "0,5 litros"),
                ("2 ha en m2", "20000", "20\u202f000 m²"),
                ("100 km/h en mph", "62.137119", "62,14 mph"),
                ("1 KB en B", "1000", "1\u202f000 bytes"),
                ("1 KiB en B", "1024", "1\u202f024 bytes"),
                ("2 h en minutos", "120", "120 minutos"),
            ]
            for expr, exp_copy_prefix, exp_text in cases_conv:
                r = ask(proc, qid, expr)
                assert r["calc"] is not None, (expr, r)
                assert r["calc"]["copy"].startswith(exp_copy_prefix[:6]), (expr, r["calc"])
                assert r["calc"]["text"] == exp_text, (expr, r["calc"])
                qid += 1

            # 5. Fechas sencillas (NAKAR_TODAY=2026-12-22)
            r = ask(proc, qid, "días hasta 25 dic")
            assert r["calc"]["text"] == "3 días" and r["calc"]["copy"] == "3", r["calc"]
            qid += 1
            r = ask(proc, qid, "hoy + 45 días")
            assert r["calc"]["copy"] == "2027-02-05" and "feb 2027" in r["calc"]["text"], r["calc"]
            qid += 1

            # 6. Fast cancellation: send 10 in a row and check the last one responds properly
            for i in range(100, 110):
                proc.stdin.write(json.dumps({"id": i, "q": f"10 + {i}"}) + "\n")
            proc.stdin.flush()
            last = None
            while True:
                msg = json.loads(proc.stdout.readline())
                if msg["id"] == 109 and msg["done"]:
                    last = msg
                    break
            assert last["calc"]["copy"] == "119", last

            # 7. 600 permissions for the on-disk index
            idx_file = cache / "nakar/finder/index.bin"
            assert idx_file.exists(), "indice.bin was not saved"
            assert (idx_file.stat().st_mode & 0o777) == 0o600, oct(idx_file.stat().st_mode)
        finally:
            proc.stdin.close()
            rc = proc.wait(timeout=5)
            assert rc == 0, rc

    print("OK functional tests for nakar search", flush=True)


def test_200k():
    with tempfile.TemporaryDirectory(prefix="nakar-finder-200k-") as tmp:
        root = Path(tmp)
        home = root / "home"
        cache = root / "cache"
        home.mkdir()
        cache.mkdir()

        t_gen = time.monotonic()
        # 200 folders × 1000 files = 200 000 real files in /tmp
        for d in range(200):
            sub = home / f"d{d:03d}"
            sub.mkdir()
            for f in range(1000):
                os.close(os.open(sub / f"file_{d:03d}_{f:04d}.txt", os.O_CREAT | os.O_WRONLY, 0o644))
        os.close(os.open(home / "d123/objetivo_especial_999.pdf", os.O_CREAT | os.O_WRONLY, 0o644))
        gen_s = time.monotonic() - t_gen

        env = os.environ.copy()
        env.update({"HOME": str(home), "XDG_CACHE_HOME": str(cache)})

        # First run: builds and saves the 200 000-file index
        p1 = subprocess.Popen(
            [NAKAR, "search"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, env=env
        )
        t_idx = time.monotonic()
        r = ask(p1, 1, "objetivo especial", wait_done=True)
        idx_s = time.monotonic() - t_idx
        assert any(f["name"] == "objetivo_especial_999.pdf" for f in r["files"]), r
        p1.stdin.close()
        p1.wait(timeout=5)

        # Second run (with on-disk index): first reply < 50 ms
        p2 = subprocess.Popen(
            [NAKAR, "search"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, env=env
        )
        # Wait until it loads the index into memory and is ready reading stdin
        # Measure from sending the first query (warming up stdin)
        t0 = time.monotonic()
        r1 = ask(p2, 1, "objetivo especial", wait_done=False)
        first_ms = (time.monotonic() - t0) * 1000.0
        assert any(f["name"] == "objetivo_especial_999.pdf" for f in r1["files"]), r1

        t1 = time.monotonic()
        r2 = ask(p2, 2, "file 042", wait_done=False)
        second_ms = (time.monotonic() - t1) * 1000.0
        assert len(r2["files"]) == 30, len(r2["files"])

        p2.stdin.close()
        p2.wait(timeout=5)

        print(
            f"OK 200k files (creation {gen_s:.2f}s, indexing {idx_s:.2f}s, "
            f"first response {first_ms:.1f} ms, second query {second_ms:.1f} ms)",
            flush=True,
        )
        assert first_ms < 50.0, f"First response took {first_ms:.1f} ms (>= 50 ms)"
        assert second_ms < 50.0, f"Second query took {second_ms:.1f} ms (>= 50 ms)"


if __name__ == "__main__":
    test_functional()
    test_200k()

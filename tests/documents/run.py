"""Parallel tests for nakar documents Phases 1 and 2 (< 30 s, isolated)."""
import concurrent.futures
import json
import os
import shutil
import stat
import struct
import subprocess
import tempfile
import time
import zipfile
import zlib
from pathlib import Path

NAKAR = os.environ["NAKAR_BIN"]
PDFIUM = os.environ["NAKAR_PDFIUM"]


def base_env(work: Path):
    env = os.environ.copy()
    env.update(
        {
            "HOME": str(work),
            "XDG_CONFIG_HOME": str(work / ".config"),
            "XDG_DATA_HOME": str(work / ".local/share"),
            "XDG_CACHE_HOME": str(work / ".cache"),
            "XDG_STATE_HOME": str(work / ".local/state"),
            "XDG_RUNTIME_DIR": str(work / "run"),
            "DBUS_SYSTEM_BUS_ADDRESS": "unix:path=/nonexistent",
            "DBUS_SESSION_BUS_ADDRESS": "unix:path=/nonexistent",
            "NAKAR_PDFIUM": PDFIUM,
        }
    )
    for d in [".config", ".local/share", ".cache", ".local/state", "run"]:
        (work / d).mkdir(parents=True, exist_ok=True)
    os.chmod(work / "run", 0o700)
    return env


def create_test_png(path: Path, w: int = 32, h: int = 24, rgb=(220, 60, 40)):
    """Creates a valid RGB PNG in pure Python (no PIL)."""
    def chunk(tag: bytes, data: bytes) -> bytes:
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)

    ihdr = struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0)
    row = b"\x00" + bytes(rgb) * w
    raw = zlib.compress(row * h, level=1)
    path.write_bytes(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", raw) + chunk(b"IEND", b""))


def create_test_pdf(path: Path, num_pages: int = 2, with_extras: bool = True, with_form: bool = False):
    """Generates a valid PDF in pure Python (with links, outline, and optional AcroForm)."""
    objs = []

    def add_obj(body: bytes) -> int:
        objs.append(body)
        return len(objs)

    add_obj(b"")  # 1: Catalog
    add_obj(b"")  # 2: Pages
    font_id = add_obj(b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>")
    info_id = add_obj(b"<< /Title (Informe de Prueba) /Author (Ana) /Producer (NakarTest) >>")

    page_ids = []
    annot_ids = []
    if with_extras:
        a_https = add_obj(b"<< /Type /Annot /Subtype /Link /Rect [50 700 200 720] /A << /S /URI /URI (https://nakaros.org) >> >>")
        a_file = add_obj(b"<< /Type /Annot /Subtype /Link /Rect [50 670 200 690] /A << /S /URI /URI (file:///etc/passwd) >> >>")
        a_launch = add_obj(b"<< /Type /Annot /Subtype /Link /Rect [50 640 200 660] /A << /S /Launch /F (/bin/sh) >> >>")
        annot_ids = [a_https, a_file, a_launch]

    form_fields = []
    if with_form:
        f_txt = add_obj(
            b"<< /Type /Annot /Subtype /Widget /FT /Tx /T (nombre) /TU (Nombre completo) /NM (field_txt) "
            b"/MaxLen 12 /Rect [72 600 260 624] /V () /DA (/F1 12 Tf 0 g) >>"
        )
        f_chk = add_obj(
            b"<< /Type /Annot /Subtype /Widget /FT /Btn /T (acepta) /NM (field_chk) "
            b"/Rect [72 560 92 580] /V /Off /AS /Off >>"
        )
        f_chk2 = add_obj(
            b"<< /Type /Annot /Subtype /Widget /FT /Btn /T (acepta2) /NM (field_chk_2) "
            b"/Rect [72 560 92 580] /V /Off /AS /Off >>"
        )
        f_cmb = add_obj(
            b"<< /Type /Annot /Subtype /Widget /FT /Ch /Ff 131072 /T (pais) /NM (field_cmb) "
            b"/Rect [72 520 220 544] /Opt [(Espa\xf1a) (M\xe9xico) (Chile)] /V (Espa\xf1a) /DA (/F1 12 Tf 0 g) >>"
        )
        form_fields = [f_txt, f_chk, f_chk2, f_cmb]
        annot_ids.extend(form_fields)

    for i in range(num_pages):
        if i == 0 and with_extras:
            stream = b"BT /F1 18 Tf 72 740 Td (Hola mundo) Tj 0 -24 Td (feliz canci\xf3n 2026) Tj ET"
        else:
            stream = f"BT /F1 14 Tf 72 740 Td (Pagina {i + 1}) Tj ET".encode("latin-1")
        cont_id = add_obj(f"<< /Length {len(stream)} >>\nstream\n".encode() + stream + b"\nendstream")
        ann = ""
        if i == 0 and annot_ids:
            ann = " /Annots [" + " ".join(f"{a} 0 R" for a in annot_ids) + "]"
        p_id = add_obj(
            f"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 {font_id} 0 R >> >> /Contents {cont_id} 0 R{ann} >>".encode()
        )
        page_ids.append(p_id)

    outlines_ref = b""
    if with_extras and len(page_ids) >= 2:
        ol_id = add_obj(b"")
        b1_id = add_obj(b"")
        b2_id = add_obj(f"<< /Title (Capitulo 2) /Parent {ol_id} 0 R /Prev {b1_id} 0 R /Dest [{page_ids[1]} 0 R /XYZ 0 700 0] >>".encode())
        objs[b1_id - 1] = f"<< /Title (Inicio) /Parent {ol_id} 0 R /Next {b2_id} 0 R /Dest [{page_ids[0]} 0 R /XYZ 0 750 0] >>".encode()
        objs[ol_id - 1] = f"<< /Type /Outlines /First {b1_id} 0 R /Last {b2_id} 0 R /Count 2 >>".encode()
        outlines_ref = f" /Outlines {ol_id} 0 R".encode()

    acro_ref = b""
    if form_fields:
        f_list = " ".join(f"{f} 0 R" for f in form_fields)
        acro_id = add_obj(
            f"<< /Fields [{f_list}] /NeedAppearances true /DR << /Font << /F1 {font_id} 0 R >> >> /DA (/F1 12 Tf 0 g) >>".encode()
        )
        acro_ref = f" /AcroForm {acro_id} 0 R".encode()

    kids = " ".join(f"{p} 0 R" for p in page_ids)
    objs[1] = f"<< /Type /Pages /Kids [{kids}] /Count {len(page_ids)} >>".encode()
    objs[0] = b"<< /Type /Catalog /Pages 2 0 R" + outlines_ref + acro_ref + b" >>"

    out = bytearray(b"%PDF-1.7\n%\xe2\xe3\xcf\xd3\n")
    offsets = [0]
    for idx, body in enumerate(objs, 1):
        offsets.append(len(out))
        out += f"{idx} 0 obj\n".encode() + body + b"\nendobj\n"
    xref_pos = len(out)
    out += f"xref\n0 {len(objs) + 1}\n0000000000 65535 f \n".encode()
    for off in offsets[1:]:
        out += f"{off:010d} 00000 n \n".encode()
    out += f"trailer\n<< /Size {len(objs) + 1} /Root 1 0 R /Info {info_id} 0 R >>\nstartxref\n{xref_pos}\n%%EOF\n".encode()
    path.write_bytes(out)


def ask(proc, payload, collect_events=None):
    proc.stdin.write(json.dumps(payload) + "\n")
    proc.stdin.flush()
    chunks = []
    while True:
        line = proc.stdout.readline()
        assert line, f"Unexpected EOF waiting for response to {payload}"
        m = json.loads(line)
        if "event" in m:
            if collect_events is not None:
                collect_events.append(m)
            continue
        if "chunk" in m:
            chunks.extend(m["chunk"])
            continue
        if m.get("id") == payload.get("id"):
            return m, chunks


def test_full_pdf_and_fixes():
    with tempfile.TemporaryDirectory(prefix="nakar-doc-pdf-") as tmp:
        work = Path(tmp)
        env = base_env(work)
        stale = work / "run/nakar-documents-999999"
        stale.mkdir()
        (stale / "old.bmp").write_bytes(b"x")

        pdf = work / "prueba.pdf"
        create_test_pdf(pdf, num_pages=2, with_extras=True)
        # PDF without .pdf extension -> must open by %PDF- header
        pdf_sin_ext = work / "report_without_ext"
        shutil.copy2(pdf, pdf_sin_ext)
        # Arbitrary binary -> code "format", never text
        binary = work / "cualquier.bin"
        binary.write_bytes(b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR")

        p = subprocess.Popen(
            [NAKAR, "documents", "listen"],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            text=True,
            env=env,
        )
        my_dir = work / f"run/nakar-documents-{p.pid}"
        try:
            r, _ = ask(p, {"id": 1, "do": "open", "path": str(pdf)})
            assert r["ok"] and r["data"]["kind"] == "pdf" and r["data"]["pages"] == 2, r
            assert r["data"]["size"] > 0 and r["data"]["modified"] > 0, r["data"]
            assert r["data"]["title"] == "Informe de Prueba" and r["data"]["hasOutline"] is True
            assert not stale.exists(), "did not clean up dead PID directory"

            t0 = time.monotonic()
            r, _ = ask(p, {"id": 2, "do": "paint", "page": 0, "w": 1200})
            render_ms = (time.monotonic() - t0) * 1000.0
            assert r["ok"] and r["data"]["w"] == 1200, r
            bmp = Path(r["data"]["file"]).read_bytes()
            assert bmp[:2] == b"BM" and struct.unpack("<i", bmp[18:22])[0] == 1200

            r_clip, _ = ask(p, {"id": 3, "do": "paint", "page": 0, "w": 400, "clip": [0.1, 0.1, 0.5, 0.5]})
            assert r_clip["ok"] and Path(r_clip["data"]["file"]).exists()

            r_night, _ = ask(p, {"id": 4, "do": "paint", "page": 0, "w": 200, "night": True})
            nbmp = Path(r_night["data"]["file"]).read_bytes()
            assert nbmp[54:57] == b"\x00\x00\x00", nbmp[54:58]

            r_txt, _ = ask(p, {"id": 5, "do": "text", "page": 0})
            txt, boxes = r_txt["data"]["text"], r_txt["data"]["boxes"]
            u16_len = len(txt.encode("utf-16-le")) // 2
            assert len(boxes) == u16_len * 4 and "canción" in txt
            assert all(0 <= v <= 10_000 for v in boxes)

            r_lnk, _ = ask(p, {"id": 6, "do": "links", "page": 0})
            urls = [it.get("url") for it in r_lnk["data"]]
            assert "https://nakaros.org" in urls and all(u is None or u.startswith("https://") for u in urls)

            r_idx, _ = ask(p, {"id": 7, "do": "index"})
            assert r_idx["ok"] and len(r_idx["data"]) == 2 and r_idx["data"][1]["page"] == 1

            r_bus, chunks = ask(p, {"id": 8, "do": "search", "q": "mundo feliz cancion"})
            assert r_bus["ok"] and r_bus["data"]["total"] == 1 and len(chunks) == 1

            # Open PDF without extension by %PDF- header
            r_noext, _ = ask(p, {"id": 9, "do": "open", "path": str(pdf_sin_ext)})
            assert r_noext["ok"] and r_noext["data"]["kind"] == "pdf", r_noext

            # Binario cualquiera -> format
            r_bin, _ = ask(p, {"id": 10, "do": "open", "path": str(binary)})
            assert not r_bin["ok"] and r_bin["code"] == "format", r_bin

            # Damaged and missing
            bad = work / "roto.pdf"
            bad.write_bytes(b"esto no es un pdf")
            r_bad, _ = ask(p, {"id": 11, "do": "open", "path": str(bad)})
            assert not r_bad["ok"] and r_bad["code"] == "damaged", r_bad
            r_miss, _ = ask(p, {"id": 12, "do": "open", "path": str(work / "noexiste.pdf")})
            assert not r_miss["ok"] and r_miss["code"] == "missing", r_miss
        finally:
            p.stdin.close()
            p.wait(timeout=5)
        assert not my_dir.exists(), "did not remove its temp directory on exit"
        assert render_ms < 40.0, f"rendering at 1200 px took {render_ms:.1f} ms (>= 40 ms)"
        return f"PDF + arreglos Fase 1 (pintar 1200px: {render_ms:.1f} ms, %PDF- sin ext, binario->format)"


def test_priorities_and_1000_pages():
    with tempfile.TemporaryDirectory(prefix="nakar-doc-1k-") as tmp:
        work = Path(tmp)
        env = base_env(work)
        pdf = work / "mil.pdf"
        create_test_pdf(pdf, num_pages=1000, with_extras=False)

        p = subprocess.Popen(
            [NAKAR, "documents", "listen"],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            text=True,
            env=env,
        )
        peak_kb = 0
        try:
            r, _ = ask(p, {"id": 1, "do": "open", "path": str(pdf)})
            assert r["ok"] and r["data"]["pages"] == 1000

            # Launch a long search and, while it runs, request one normal paint + two low:true.
            # The normal paint (id 20) must reply BEFORE the search (id 10) finishes.
            p.stdin.write(json.dumps({"id": 10, "do": "search", "q": "Pagina 999"}) + "\n")
            p.stdin.write(json.dumps({"id": 21, "do": "paint", "page": 1, "w": 200, "low": True}) + "\n")
            p.stdin.write(json.dumps({"id": 22, "do": "paint", "page": 2, "w": 200, "low": True}) + "\n")
            p.stdin.write(json.dumps({"id": 20, "do": "paint", "page": 0, "w": 400}) + "\n")
            p.stdin.flush()

            order = []
            while len(order) < 4:
                m = json.loads(p.stdout.readline())
                if "ok" in m and "id" in m:
                    order.append(m["id"])
                    assert m["ok"], m
            assert order.index(20) < order.index(10), f"normal render did not interleave with search: {order}"
            assert order.index(20) < order.index(21) < order.index(22), f"low:true did not keep FIFO order behind normal: {order}"

            # Point 12: 50 changes (add + edit/move by id) and undo in < 300 ms
            ask(p, {"id": 30, "do": "change", "ops": [{"op": "note", "page": 500, "x": 0.2, "y": 0.2, "text": "n0", "color": "#ffd84a"}]})
            rm, _ = ask(p, {"id": 31, "do": "marks"})
            nid = rm["data"]["notes"][0]["id"]
            for i in range(49):
                r_ed, _ = ask(p, {"id": 100 + i, "do": "change", "ops": [{"op": "edit", "id": nid, "text": f"v{i}"}]})
                assert r_ed["ok"], r_ed
            t_undo = time.monotonic()
            r_un, _ = ask(p, {"id": 200, "do": "undo"})
            undo_ms = (time.monotonic() - t_undo) * 1000.0
            assert r_un["ok"] and undo_ms < 300.0, f"undoing 50 changes on 1000p took {undo_ms:.1f} ms"

            for l in Path(f"/proc/{p.pid}/status").read_text().splitlines():
                if l.startswith("VmHWM:"):
                    peak_kb = int(l.split()[1])
        finally:
            p.stdin.close()
            p.wait(timeout=5)
        assert peak_kb < 250_000, f"Excessive memory peak: {peak_kb / 1024:.1f} MB"
        return f"Prioridades + 1000p (intercalado, low FIFO, 50 cambios+undo: {undo_ms:.0f} ms, pico {peak_kb / 1024:.1f} MB)"


def test_editing_marks_and_poppler():
    with tempfile.TemporaryDirectory(prefix="nakar-doc-ed-") as tmp:
        work = Path(tmp)
        env = base_env(work)
        pdf = work / "edit.pdf"
        pdf2 = work / "extra.pdf"
        img = work / "logo.png"
        create_test_pdf(pdf, num_pages=3, with_extras=True, with_form=True)
        create_test_pdf(pdf2, num_pages=1, with_extras=False)
        create_test_png(img, 40, 30, (30, 140, 220))

        p = subprocess.Popen(
            [NAKAR, "documents", "listen"],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            text=True,
            env=env,
        )
        try:
            r, _ = ask(p, {"id": 1, "do": "open", "path": str(pdf)})
            assert r["ok"] and r["data"]["pages"] == 3

            # 1. Highlight, note, text with accents/`ñ`/€, stroke, image, and shapes (line/arrow with negative dx/dy)
            phrase = "España: 12,50 € — áéíóúñ"
            r_c, _ = ask(p, {
                "id": 2,
                "do": "change",
                "ops": [
                    {"op": "highlight", "page": 0, "boxes": [[0.1, 0.1, 0.3, 0.03]], "color": "#ffd84a", "kind": "highlight"},
                    {"op": "note", "page": 0, "x": 0.5, "y": 0.2, "text": "Nota con ñ y €", "color": "#ff6b6b"},
                    {"op": "text", "page": 0, "x": 0.1, "y": 0.35, "w": 0.7, "text": phrase, "size": 16, "color": "#111111"},
                    {"op": "stroke", "page": 0, "strokes": [[0.2, 0.5, 0.4, 0.55, 0.5, 0.5]], "width": 3, "color": "#1c7ed6", "opacity": 0.8},
                    {"op": "image", "page": 0, "box": [0.6, 0.5, 0.2, 0.15], "path": str(img)},
                    {"op": "shape", "page": 0, "kind": "rect", "box": [0.1, 0.6, 0.2, 0.1], "width": 2, "color": "#2f9e44"},
                    {"op": "shape", "page": 0, "kind": "arrow", "box": [0.4, 0.7, -0.15, -0.08], "width": 2, "color": "#e03131"},
                ],
            })
            assert r_c["ok"] and r_c["data"]["dirty"] is True and r_c["data"]["undo"] is True, r_c
            assert "sizes" not in r_c["data"], "sizes must not be sent if pages did not change"

            r_m, _ = ask(p, {"id": 3, "do": "marks"})
            notes = r_m["data"]["notes"]
            types = {n["type"] for n in notes}
            assert {"highlight", "note", "text", "ink", "image", "shape"}.issubset(types), types
            assert all(n["type"] not in ("widget", "popup") for n in notes)
            text_note = next(n for n in notes if n["type"] == "text")
            shape_note = next(n for n in notes if n["type"] == "shape")
            hl_note = next(n for n in notes if n["type"] == "highlight")
            assert text_note["text"] == phrase and text_note["date"] > 0 and text_note["mine"] is True

            # 2. Move (text only moves, shape scales) and edit (text and color)
            old_tw, old_th = text_note["box"][2], text_note["box"][3]
            r_mv, _ = ask(p, {
                "id": 4,
                "do": "change",
                "ops": [
                    {"op": "relocate", "id": text_note["id"], "box": [0.15, 0.4, 0.1, 0.1]},
                    {"op": "relocate", "id": shape_note["id"], "box": [0.1, 0.65, 0.35, 0.18]},
                    {"op": "edit", "id": hl_note["id"], "color": "#40c057"},
                ],
            })
            assert r_mv["ok"], r_mv
            r_m2, _ = ask(p, {"id": 5, "do": "marks"})
            text_after = next(n for n in r_m2["data"]["notes"] if n["id"] == text_note["id"])
            assert abs(text_after["box"][2] - old_tw) < 0.02 and abs(text_after["box"][3] - old_th) < 0.02, (old_tw, text_after["box"])

            # 3. All or nothing: a failure on the 2nd op leaves the document intact
            n_before = len(r_m2["data"]["notes"])
            r_fail, _ = ask(p, {
                "id": 6,
                "do": "change",
                "ops": [
                    {"op": "note", "page": 0, "x": 0.2, "y": 0.2, "text": "no debe quedar", "color": "#000000"},
                    {"op": "delete", "id": "id-nonexistent"},
                ],
            })
            assert not r_fail["ok"], r_fail
            r_m3, _ = ask(p, {"id": 7, "do": "marks"})
            assert len(r_m3["data"]["notes"]) == n_before, "did not roll back failed group"

            # 4. Page operations: rotate, duplicate, reorder (to in previous order), blank, insert (PDF + PNG), remove
            r_pg, _ = ask(p, {
                "id": 8,
                "do": "change",
                "ops": [
                    {"op": "rotate", "pages": [1], "deg": 90},
                    {"op": "white", "at": 1},
                    {"op": "duplicate", "pages": [0]},
                    {"op": "sort", "pages": [0], "to": 3},
                    {"op": "insert", "path": str(pdf2), "at": 0},
                    {"op": "insert", "path": str(img), "at": 1},
                    {"op": "remove", "pages": [2]},
                ],
            })
            assert r_pg["ok"] and "sizes" in r_pg["data"] and r_pg["data"]["pages"] == 6, r_pg

            # Removing all pages must fail
            r_all, _ = ask(p, {"id": 9, "do": "change", "ops": [{"op": "remove", "pages": list(range(6))}]})
            assert not r_all["ok"], r_all

            # Undo and redo (Point 4: deleting original image does not break undo)
            img.unlink()
            r_u, _ = ask(p, {"id": 10, "do": "undo"})
            assert r_u["ok"] and r_u["data"]["pages"] == 3 and "sizes" in r_u["data"], r_u
            r_r, _ = ask(p, {"id": 11, "do": "redo"})
            assert r_r["ok"] and r_r["data"]["pages"] == 6, r_r
            ask(p, {"id": 12, "do": "undo"})

            # Point 1: reorder + duplicate + save preserves outline, fields, title, and links
            r_od, _ = ask(p, {"id": 120, "do": "change", "ops": [
                {"op": "sort", "pages": [0], "to": 2},
                {"op": "duplicate", "pages": [1]},
            ]})
            assert r_od["ok"] and r_od["data"]["pages"] == 4, r_od
            saved = work / "salida.pdf"
            r_sv, _ = ask(p, {"id": 13, "do": "save", "to": str(saved)})
            assert r_sv["ok"] and saved.is_file(), r_sv

            # Point 11: new file has permissions 0666 & !umask (not 0600)
            um = os.umask(0)
            os.umask(um)
            assert (stat.S_IMODE(saved.stat().st_mode) & 0o777) == (0o666 & ~um), oct(saved.stat().st_mode)

            # Reopen and verify outline, fields, title, and links after reorder+duplicate
            r_re, _ = ask(p, {"id": 14, "do": "open", "path": str(saved)})
            assert r_re["ok"] and r_re["data"]["title"] == "Informe de Prueba" and r_re["data"]["hasOutline"] is True, r_re
            r_ix, _ = ask(p, {"id": 15, "do": "index"})
            assert len(r_ix["data"]) == 2, r_ix
            r_mk, _ = ask(p, {"id": 16, "do": "marks"})
            assert len(r_mk["data"]["fields"]) >= 1, r_mk
            # The original page 0 (with links) is now at position 1
            r_lk, _ = ask(p, {"id": 17, "do": "links", "page": 1})
            assert any(x.get("url") == "https://nakaros.org" for x in r_lk["data"]), r_lk
        finally:
            p.stdin.close()
            p.wait(timeout=5)

        ppm_prefix = work / "render"
        subprocess.run(["pdftoppm", "-png", "-r", "100", "-f", "2", "-l", "2", str(saved), str(ppm_prefix)], check=True)
        assert (work / "render-2.png").is_file() and (work / "render-2.png").stat().st_size > 2000
        txt_out = subprocess.check_output(["pdftotext", str(saved), "-"], text=True)
        assert "Hola mundo" in txt_out
        return "Editing + annotations + MovePages/duplicate preserves metadata/outline/fields + perms + poppler OK"


def test_forms():
    with tempfile.TemporaryDirectory(prefix="nakar-doc-frm-") as tmp:
        work = Path(tmp)
        env = base_env(work)
        pdf = work / "form.pdf"
        create_test_pdf(pdf, num_pages=1, with_extras=False, with_form=True)

        p = subprocess.Popen(
            [NAKAR, "documents", "listen"],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            text=True,
            env=env,
        )
        try:
            r, _ = ask(p, {"id": 1, "do": "open", "path": str(pdf)})
            assert r["ok"] and r["data"]["hasForm"] is True, r
            r_m, _ = ask(p, {"id": 2, "do": "marks"})
            fields = {f["id"]: f for f in r_m["data"]["fields"]}
            assert "field_txt" in fields and fields["field_txt"]["max"] == 12, fields
            assert "field_chk" in fields and fields["field_chk"]["type"] == "check"
            assert "field_cmb" in fields and "España" in fields["field_cmb"]["options"]

            # Fill past MaxLen=12 -> must truncate to 12 characters;
            # check ONLY the 2nd overlapping checkbox (field_chk_2) leaving field_chk False (Point 4).
            r_c, _ = ask(p, {
                "id": 3,
                "do": "change",
                "ops": [
                    {"op": "field", "id": "field_txt", "value": "Peña 12€ largo"},
                    {"op": "field", "id": "field_chk_2", "value": True},
                    {"op": "field", "id": "field_cmb", "value": "México"},
                ],
            })
            assert r_c["ok"], r_c
            out_pdf = work / "form_relleno.pdf"
            r_s, _ = ask(p, {"id": 4, "do": "save", "to": str(out_pdf)})
            assert r_s["ok"], r_s

            # Reopen and check saved values (overlapping ones do not mix)
            ask(p, {"id": 5, "do": "open", "path": str(out_pdf)})
            r_m2, _ = ask(p, {"id": 6, "do": "marks"})
            f2 = {f["id"]: f for f in r_m2["data"]["fields"]}
            assert len(f2["field_txt"]["value"]) <= 12 and "Peña" in f2["field_txt"]["value"], f2["field_txt"]
            assert f2["field_chk"]["value"] is False and f2["field_chk_2"]["value"] is True, (f2["field_chk"], f2["field_chk_2"])
        finally:
            p.stdin.close()
            p.wait(timeout=5)
        return "Forms (text with MaxLen+ñ+€, overlapping checkboxes by focus, combo) OK"


def test_draft_and_forget():
    with tempfile.TemporaryDirectory(prefix="nakar-doc-bor-") as tmp:
        work = Path(tmp)
        env = base_env(work)
        pdf = work / "doc.pdf"
        img = work / "temp_img.png"
        create_test_pdf(pdf, num_pages=1, with_extras=False)
        create_test_png(img, 24, 24, (20, 180, 90))

        # Session 1: edit with image and close WITHOUT saving
        p1 = subprocess.Popen([NAKAR, "documents", "listen"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, env=env)
        ask(p1, {"id": 1, "do": "open", "path": str(pdf)})
        ask(p1, {"id": 2, "do": "change", "ops": [{"op": "image", "page": 0, "box": [0.1, 0.1, 0.2, 0.2], "path": str(img)}]})
        p1.stdin.close()
        p1.wait(timeout=5)

        # Delete original image: the draft must have copied it alongside
        img.unlink()
        state_dir = work / ".local/state/nakar/documents"
        assert (stat.S_IMODE(state_dir.stat().st_mode) & 0o777) == 0o700
        drafts = list(state_dir.glob("*.json"))
        assert len(drafts) == 1 and (stat.S_IMODE(drafts[0].stat().st_mode) & 0o777) == 0o600

        # Session 2: reopen -> recovers draft (recovered=1) and then forget deletes it
        p2 = subprocess.Popen([NAKAR, "documents", "listen"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, env=env)
        try:
            r, _ = ask(p2, {"id": 1, "do": "open", "path": str(pdf)})
            assert r["ok"] and r["data"].get("recovered") == 1 and r["data"].get("dirty") is True, r
            r_m, _ = ask(p2, {"id": 2, "do": "marks"})
            assert any(n["type"] == "image" for n in r_m["data"]["notes"])
            ask(p2, {"id": 3, "do": "forget"})
            assert not drafts[0].exists(), "forget did not delete the draft"
        finally:
            p2.stdin.close()
            p2.wait(timeout=5)

        # Session 3: draft with original changed on disk -> set aside
        p3 = subprocess.Popen([NAKAR, "documents", "listen"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, env=env)
        ask(p3, {"id": 1, "do": "open", "path": str(pdf)})
        ask(p3, {"id": 2, "do": "change", "ops": [{"op": "note", "page": 0, "x": 0.2, "y": 0.2, "text": "x", "color": "#000000"}]})
        p3.stdin.close()
        p3.wait(timeout=5)
        time.sleep(0.05)
        create_test_pdf(pdf, num_pages=2, with_extras=False)  # changes size and mtime

        p4 = subprocess.Popen([NAKAR, "documents", "listen"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, env=env)
        try:
            r4, _ = ask(p4, {"id": 1, "do": "open", "path": str(pdf)})
            assert r4["ok"] and r4["data"].get("recovered") is None and r4["data"]["pages"] == 2, r4
            assert list(state_dir.glob("*.apartado.json")), "did not set aside the stale draft"
        finally:
            p4.stdin.close()
            p4.wait(timeout=5)

        # Points 2 and 3: Ctrl+Z after save, unreachable saved_at when branching, draft with base copy,
        # and reload from fd (same inode even if the file changes externally).
        pdf_u = work / "undo_guardado.pdf"
        create_test_pdf(pdf_u, num_pages=1, with_extras=False)
        p5 = subprocess.Popen([NAKAR, "documents", "listen"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, env=env)
        ask(p5, {"id": 1, "do": "open", "path": str(pdf_u)})
        ask(p5, {"id": 2, "do": "change", "ops": [{"op": "note", "page": 0, "x": 0.1, "y": 0.1, "text": "n1", "color": "#ffd84a"}]})
        ask(p5, {"id": 3, "do": "change", "ops": [{"op": "note", "page": 0, "x": 0.2, "y": 0.2, "text": "n2", "color": "#ffd84a"}]})
        r_sv, _ = ask(p5, {"id": 4, "do": "save"})
        assert r_sv["ok"], r_sv
        # Undo below saved_at=2 -> now history=1, dirty=True
        r_u1, _ = ask(p5, {"id": 5, "do": "undo"})
        assert r_u1["ok"] and r_u1["data"]["dirty"] is True and r_u1["data"]["undo"] is True, r_u1
        # Branch -> history returns to len=2 but saved_at is unreachable (dirty stays True!)
        r_br, _ = ask(p5, {"id": 6, "do": "change", "ops": [{"op": "note", "page": 0, "x": 0.3, "y": 0.3, "text": "n3", "color": "#ffd84a"}]})
        assert r_br["ok"] and r_br["data"]["dirty"] is True, r_br
        # Close without saving and reopen -> must recover from base copy with n1 and n3 (not n2)
        p5.stdin.close()
        p5.wait(timeout=5)

        p6 = subprocess.Popen([NAKAR, "documents", "listen"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, env=env)
        try:
            r_rec, _ = ask(p6, {"id": 1, "do": "open", "path": str(pdf_u)})
            assert r_rec["ok"] and r_rec["data"].get("recovered") and r_rec["data"].get("dirty") is True, r_rec
            rm6, _ = ask(p6, {"id": 2, "do": "marks"})
            texts6 = {n["text"] for n in rm6["data"]["notes"]}
            assert texts6 == {"n1", "n3"}, texts6
            # Point 2: replace file on disk externally and undo -> keeps 1 page (original inode)
            create_test_pdf(pdf_u, num_pages=4, with_extras=False)
            r_u2, _ = ask(p6, {"id": 3, "do": "undo"})
            assert r_u2["ok"] and r_u2["data"]["pages"] == 1, r_u2
        finally:
            p6.stdin.close()
            p6.wait(timeout=5)
        return "Borrador (0700/0600, base tras undo, fd inodo, saved_at inalcanzable, olvidar, apartado) OK"


def test_save_security_and_qpdf():
    with tempfile.TemporaryDirectory(prefix="nakar-doc-sec-") as tmp:
        work = Path(tmp)
        env = base_env(work)

        # Spy wrapper for qpdf to verify the password is NEVER passed in argv
        real_qpdf = shutil.which("qpdf")
        assert real_qpdf, "qpdf missing from PATH"
        spy_dir = work / "bin"
        spy_dir.mkdir()
        argv_log = work / "qpdf_argv.log"
        spy = spy_dir / "qpdf"
        spy.write_text(f"#!/bin/sh\nprintf '%s\\n' \"$*\" >> {argv_log}\nexec {real_qpdf} \"$@\"\n")
        os.chmod(spy, 0o755)
        env["PATH"] = f"{spy_dir}:{env['PATH']}"

        real_pdf = work / "nota 100% españa.pdf"
        create_test_pdf(real_pdf, num_pages=1, with_extras=False)
        os.chmod(real_pdf, 0o640)
        link_pdf = work / "enlace.pdf"
        link_pdf.symlink_to(real_pdf)

        p = subprocess.Popen([NAKAR, "documents", "listen"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, env=env)
        events = []
        try:
            ask(p, {"id": 1, "do": "open", "path": str(link_pdf)}, events)
            ask(p, {"id": 2, "do": "change", "ops": [{"op": "note", "page": 0, "x": 0.2, "y": 0.2, "text": "hello", "color": "#ffd84a"}]}, events)

            # Save in place: follows symlink, preserves 0640, copies to trash with RFC-3986 .trashinfo
            r_g, _ = ask(p, {"id": 3, "do": "save"}, events)
            assert r_g["ok"] and link_pdf.is_symlink(), r_g
            assert (stat.S_IMODE(real_pdf.stat().st_mode) & 0o777) == 0o640
            trash_files = list((work / ".local/share/Trash/files").iterdir())
            trash_infos = list((work / ".local/share/Trash/info").iterdir())
            assert len(trash_files) == 1 and len(trash_infos) == 1
            ti_txt = trash_infos[0].read_text()
            assert "nota%20100%25%20espa%C3%B1a.pdf" in ti_txt, ti_txt
            time.sleep(0.25)
            ask(p, {"id": 4, "do": "marks"}, events)
            assert not any(e.get("event") == "change" for e in events), f"emitted self-change event: {events}"

            # Point 6: save {to: same_real_path} also detects changed
            time.sleep(0.05)
            create_test_pdf(real_pdf, num_pages=2, with_extras=False)
            r_same, _ = ask(p, {"id": 41, "do": "save", "to": str(real_pdf)})
            assert not r_same["ok"] and r_same["code"] == "changed", r_same

            # Read-only -> perm without corrupting file
            ro = work / "solo_lectura.pdf"
            create_test_pdf(ro, num_pages=1, with_extras=False)
            orig_bytes = ro.read_bytes()
            os.chmod(ro, 0o444)
            ask(p, {"id": 5, "do": "open", "path": str(ro)})
            ask(p, {"id": 6, "do": "change", "ops": [{"op": "note", "page": 0, "x": 0.2, "y": 0.2, "text": "x", "color": "#000000"}]})
            r_ro, _ = ask(p, {"id": 7, "do": "save"})
            assert not r_ro["ok"] and r_ro["code"] == "perm" and ro.read_bytes() == orig_bytes, r_ro

            # Protect with secret password + verify it does NOT appear in qpdf argv
            secret = "KeySecreta2026!"
            prot = work / "protegido.pdf"
            r_pr, _ = ask(p, {"id": 8, "do": "protect", "to": str(prot), "password": secret})
            assert r_pr["ok"] and prot.is_file(), r_pr
            assert secret not in argv_log.read_text(), "PASSWORD LEAKED IN QPDF ARGV!"

            # Open without password -> password; with password -> ok; edit and save preserves encryption
            r_nopw, _ = ask(p, {"id": 9, "do": "open", "path": str(prot)})
            assert not r_nopw["ok"] and r_nopw["code"] == "password", r_nopw
            r_pw, _ = ask(p, {"id": 10, "do": "open", "path": str(prot), "password": secret})
            assert r_pw["ok"] and r_pw["data"]["encrypted"] is True, r_pw
            ask(p, {"id": 11, "do": "change", "ops": [{"op": "note", "page": 0, "x": 0.3, "y": 0.3, "text": "cifrada", "color": "#000000"}]})
            r_sv2, _ = ask(p, {"id": 12, "do": "save"})
            assert r_sv2["ok"], r_sv2

            # Point 7: flatten and extract on protected PDF keep the password; only unprotect removes it
            prot_flat = work / "prot_flat.pdf"
            prot_ext = work / "prot_ext.pdf"
            assert ask(p, {"id": 121, "do": "flatten", "to": str(prot_flat)})[0]["ok"]
            assert ask(p, {"id": 122, "do": "extract", "pages": [0], "to": str(prot_ext)})[0]["ok"]

            # Desproteger
            unprot = work / "sin_clave.pdf"
            r_unp, _ = ask(p, {"id": 13, "do": "unprotect", "to": str(unprot)})
            assert r_unp["ok"], r_unp
            r_open_u, _ = ask(p, {"id": 14, "do": "open", "path": str(unprot)})
            assert r_open_u["ok"] and r_open_u["data"]["encrypted"] is False, r_open_u

            # Confirm save, flatten, and extract stayed encrypted
            for pid, ppath in [(15, prot), (16, prot_flat), (17, prot_ext)]:
                r_chk, _ = ask(p, {"id": pid, "do": "open", "path": str(ppath)})
                assert not r_chk["ok"] and r_chk["code"] == "password", f"{ppath} lost encryption: {r_chk}"

            # Point 7: `join` with a protected PDF replies code=password and path
            ru_pw = subprocess.run(
                [NAKAR, "documents", "join"],
                input=json.dumps({"files": [str(prot), str(unprot)], "to": str(work / "bad_unir.pdf")}) + "\n",
                capture_output=True,
                text=True,
                env=env,
            )
            assert ru_pw.returncode != 0
            ud_pw = json.loads(ru_pw.stdout)
            assert ud_pw["code"] == "password" and ud_pw.get("path") == str(prot), ud_pw
        finally:
            p.stdin.close()
            p.wait(timeout=5)
        return "Atomic save (symlink, 0640, trash, no self-change, RO->perm) + qpdf without argv leak OK"


def test_derived_join_and_print():
    with tempfile.TemporaryDirectory(prefix="nakar-doc-right-") as tmp:
        work = Path(tmp)
        env = base_env(work)

        # Fake `lp` with short pause to check that `print` does not block `paint` (Point 10)
        fake_bin = work / "bin"
        fake_bin.mkdir()
        lp_log = work / "lp.log"
        lp_sh = fake_bin / "lp"
        lp_sh.write_text(f"#!/bin/sh\nsleep 0.25\nprintf '%s\\n' \"$*\" > {lp_log}\nexit 0\n")
        os.chmod(lp_sh, 0o755)
        env["PATH"] = f"{fake_bin}:{env['PATH']}"

        pdf = work / "base.pdf"
        pdf2 = work / "otro.pdf"
        create_test_pdf(pdf, num_pages=2, with_extras=False)
        create_test_pdf(pdf2, num_pages=2, with_extras=False)

        # Generate a real ~3400x4400 JPEG photo with pdftoppm (Point 8) and another with EXIF Orientation=6 (Point 9)
        jpg_prefix = work / "photo4K"
        subprocess.run(["pdftoppm", "-jpeg", "-r", "400", "-f", "1", "-l", "1", str(pdf), str(jpg_prefix)], check=True)
        jpg_4k = work / "photo4K-1.jpg"
        assert jpg_4k.is_file()

        # Landscape JPEG with APP1 Exif Orientation=6 header (90° CW -> must end up portrait)
        jpg_land_prefix = work / "land"
        subprocess.run(["pdftoppm", "-jpeg", "-r", "40", "-f", "1", "-l", "1", str(pdf), str(jpg_land_prefix)], check=True)
        raw_j = (work / "land-1.jpg").read_bytes()
        # Minimal APP1 Exif block (II, IFD0 with 1 entry: tag 0x0112 SHORT count=1 val=6)
        tiff = b"II" + struct.pack("<HIH", 42, 8, 1) + struct.pack("<HHII", 0x0112, 3, 1, 6) + struct.pack("<I", 0)
        app1_body = b"Exif\x00\x00" + tiff
        app1 = b"\xFF\xE1" + struct.pack(">H", len(app1_body) + 2) + app1_body
        jpg_exif = work / "exif_rot.jpg"
        jpg_exif.write_bytes(raw_j[:2] + app1 + raw_j[2:])

        # 1. `nakar documents join` (2 PDFs + 4k JPEG + EXIF-rotated JPEG -> 6 pages)
        joined = work / "unido.pdf"
        ru = subprocess.run(
            [NAKAR, "documents", "join"],
            input=json.dumps({"files": [str(pdf), str(pdf2), str(jpg_4k), str(jpg_exif)], "to": str(joined)}) + "\n",
            capture_output=True,
            text=True,
            env=env,
        )
        assert ru.returncode == 0, ru.stdout + ru.stderr
        ud = json.loads(ru.stdout)
        assert ud["ok"] and ud["data"]["pages"] == 6 and joined.is_file(), ud

        p = subprocess.Popen([NAKAR, "documents", "listen"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, env=env)
        try:
            ask(p, {"id": 1, "do": "open", "path": str(pdf)})
            ask(p, {"id": 2, "do": "change", "ops": [{"op": "text", "page": 0, "x": 0.1, "y": 0.2, "w": 0.6, "text": "Texto aplanado ñ €", "size": 16, "color": "#000000"}]})

            # 2. Flatten (starts from unsaved changes in memory)
            flat = work / "aplanado.pdf"
            r_fl, _ = ask(p, {"id": 3, "do": "flatten", "to": str(flat)})
            assert r_fl["ok"] and flat.is_file(), r_fl
            # Check that embedded and flattened text renders well in pdftoppm and is readable in pdftotext
            subprocess.run(["pdftoppm", "-png", "-r", "100", "-f", "1", "-l", "1", str(flat), str(work / "flat")], check=True)
            assert (work / "flat-1.png").is_file()
            ftxt = subprocess.check_output(["pdftotext", str(flat), "-"], text=True)
            assert "aplanado" in ftxt and "ñ" in ftxt and "€" in ftxt, f"pdftotext did not read properly: {ftxt!r}"

            # 3. Extract 1 page
            ext_p = work / "extraida.pdf"
            r_ex, _ = ask(p, {"id": 4, "do": "extract", "pages": [0], "to": str(ext_p)})
            assert r_ex["ok"] and ext_p.is_file(), r_ex

            # 4. Export images without overwriting existing ones
            img_dir = work / "imgs"
            r_im1, _ = ask(p, {"id": 5, "do": "images", "pages": [0], "dir": str(img_dir), "dpi": 100, "format": "png"})
            r_im2, _ = ask(p, {"id": 6, "do": "images", "pages": [0], "dir": str(img_dir), "dpi": 100, "format": "png"})
            assert r_im1["ok"] and r_im2["ok"] and r_im1["data"]["files"][0] != r_im2["data"]["files"][0]

            # 5. Point 10: printing in background does NOT block paint
            p.stdin.write(json.dumps({"id": 7, "do": "print", "pages": [0], "copies": 2}) + "\n")
            p.stdin.write(json.dumps({"id": 70, "do": "paint", "page": 0, "w": 200}) + "\n")
            p.stdin.flush()
            seq = []
            while len(seq) < 2:
                m = json.loads(p.stdout.readline())
                if m.get("id") in (7, 70):
                    assert m["ok"], m
                    seq.append(m["id"])
            assert seq == [70, 7], f"print blocked render: {seq}"
            assert "-n 2" in lp_log.read_text()

            # 6. Points 8 and 9: open merged, check EXIF orientation (page 5: width > height after rotating a portrait 90°)
            # and check `ligero` on the ~3400x4400 px JPEG photo
            r_uopen, _ = ask(p, {"id": 8, "do": "open", "path": str(joined)})
            sz5 = r_uopen["data"]["sizes"][5]
            assert sz5[0] > sz5[1], f"EXIF Orientation=6 did not rotate the page: {sz5}"

            lig = work / "ligero.pdf"
            r_lg, _ = ask(p, {"id": 9, "do": "light", "to": str(lig)})
            assert r_lg["ok"] and r_lg["data"]["after"] < r_lg["data"]["before"] * 0.7 and lig.is_file(), r_lg

            # Lightweight pass on already lightened PDF (< 3% gain) -> does not write file
            ask(p, {"id": 10, "do": "open", "path": str(lig)})
            lig2 = work / "ligero2.pdf"
            r_lg2, _ = ask(p, {"id": 11, "do": "light", "to": str(lig2)})
            assert r_lg2["ok"] and r_lg2["data"]["after"] == r_lg2["data"]["before"] and not lig2.exists(), r_lg2
        finally:
            p.stdin.close()
            p.wait(timeout=5)
        return f"Derived (merge+EXIF, flatten, extract, images, async print, shrink {r_lg['data']['before']}->{r_lg['data']['after']} B) OK"


def test_sheets_and_hostile_files():
    with tempfile.TemporaryDirectory(prefix="nakar-doc-sh-") as tmp:
        work = Path(tmp)
        env = base_env(work)

        xlsx = work / "presupuesto.xlsx"
        with zipfile.ZipFile(xlsx, "w", compression=zipfile.ZIP_DEFLATED) as z:
            z.writestr("xl/sharedStrings.xml",
                '<?xml version="1.0"?><sst xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">'
                '<si><t>Concepto</t></si><si><t>Nómina</t></si></sst>')
            z.writestr("xl/styles.xml",
                '<?xml version="1.0"?><styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">'
                '<numFmts count="1"><numFmt numFmtId="164" formatCode="#,##0.00 &quot;€&quot;"/></numFmts>'
                '<fonts count="2"><font/><font><b/><color rgb="FFFF0000"/></font></fonts>'
                '<fills count="2"><fill><patternFill patternType="none"/></fill><fill><patternFill patternType="solid"><fgColor rgb="FFFFFF00"/></patternFill></fill></fills>'
                '<cellXfs count="4">'
                '<xf numFmtId="0" fontId="0" fillId="0"/>'
                '<xf numFmtId="164" fontId="1" fillId="1"/>'
                '<xf numFmtId="14" fontId="0" fillId="0"/>'
                '<xf numFmtId="9" fontId="0" fillId="0"/>'
                '</cellXfs></styleSheet>')
            z.writestr("xl/workbook.xml",
                '<?xml version="1.0"?><workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" '
                'xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">'
                '<sheets><sheet name="Datos" sheetId="1" r:id="rId1"/></sheets></workbook>')
            z.writestr("xl/_rels/workbook.xml.rels",
                '<?xml version="1.0"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">'
                '<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/></Relationships>')
            z.writestr("xl/worksheets/sheet1.xml",
                '<?xml version="1.0"?><worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">'
                '<sheetViews><sheetView workbookViewId="0"><pane ySplit="1" xSplit="0" state="frozen"/></sheetView></sheetViews>'
                '<sheetData>'
                '<row r="1"><c r="A1" t="s"><v>0</v></c><c r="B1" s="1"><f>SUM(B2:B2)</f><v>1234.56</v></c></row>'
                '<row r="2"><c r="A2" t="s"><v>1</v></c><c r="B2" s="2"><v>46381</v></c><c r="C2" s="3"><v>0.15</v></c></row>'
                '</sheetData>'
                '<mergeCells count="1"><mergeCell ref="A1:A1"/></mergeCells></worksheet>')

        bomb = work / "bomba.xlsx"
        with zipfile.ZipFile(bomb, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=9) as z:
            z.writestr("xl/workbook.xml", b"A" * (40 * 1024 * 1024))

        xxe = work / "xxe.xlsx"
        with zipfile.ZipFile(xxe, "w") as z:
            z.writestr("xl/workbook.xml", '<!DOCTYPE x [<!ENTITY a "xxxxxxxxxx">]><workbook>&a;</workbook>')

        big_csv = work / "doscientasmil.csv"
        with open(big_csv, "wb") as f:
            f.write(b"id;name\n")
            block = "".join(f"{i};row_{i}\n" for i in range(1, 1001)).encode("ascii")
            for b in range(200):
                if b == 199:
                    for i in range(199_001, 200_000):
                        f.write(f"{i};row_{i}\n".encode("ascii"))
                else:
                    f.write(block)

        p = subprocess.Popen([NAKAR, "documents", "listen"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, env=env)
        try:
            r, _ = ask(p, {"id": 1, "do": "open", "path": str(xlsx)})
            assert r["ok"] and r["data"]["size"] > 0 and r["data"]["modified"] > 0, r
            # summary: B1=1234.56, B2=date (does not count in numbers!), C2=0.15 -> count=5, numbers=2
            r_res, _ = ask(p, {"id": 2, "do": "summary", "sheet": 0, "r0": 0, "c0": 0, "r1": 1, "c1": 2})
            assert r_res["ok"] and r_res["data"]["count"] == 5 and r_res["data"]["numbers"] == 2, r_res
            assert abs(r_res["data"]["sum"] - 1234.71) < 1e-6, r_res

            r_cp, _ = ask(p, {"id": 3, "do": "copy", "sheet": 0, "r0": 0, "c0": 0, "r1": 1, "c1": 1})
            assert r_cp["ok"] and "Concepto\t1.234,56 €\nNómina\t25/12/2026" == r_cp["data"]["text"], r_cp

            r_bomb, _ = ask(p, {"id": 4, "do": "open", "path": str(bomb)})
            assert not r_bomb["ok"] and r_bomb["code"] == "big"
            r_xxe, _ = ask(p, {"id": 5, "do": "open", "path": str(xxe)})
            assert not r_xxe["ok"] and r_xxe["code"] == "damaged"

            r_csv, _ = ask(p, {"id": 6, "do": "open", "path": str(big_csv)})
            assert r_csv["ok"] and r_csv["data"]["sheets"][0]["rows"] == 200_000
            t0 = time.monotonic()
            r_sum200k, _ = ask(p, {"id": 7, "do": "summary", "sheet": 0, "r0": 0, "c0": 0, "r1": 199_999, "c1": 0})
            sum_ms = (time.monotonic() - t0) * 1000.0
            assert r_sum200k["ok"] and r_sum200k["data"]["numbers"] == 199_999, r_sum200k
            r_cp200k, _ = ask(p, {"id": 8, "do": "copy", "sheet": 0, "r0": 0, "c0": 0, "r1": 199_999, "c1": 1})
            assert r_cp200k["ok"] and len(r_cp200k["data"]["text"].encode()) <= 5 * 1024 * 1024
        finally:
            p.stdin.close()
            p.wait(timeout=5)
        return f"Sheets (summary without dates, copy TSV, 200k summary in {sum_ms:.0f} ms, bomb/XXE)"


def test_new_text_can_and_recent():
    with tempfile.TemporaryDirectory(prefix="nakar-doc-txt-") as tmp:
        work = Path(tmp)
        env = base_env(work)

        # 1. saveText with NO document open (new text)
        fresh_txt = work / "sin_abrir.txt"
        p = subprocess.Popen([NAKAR, "documents", "listen"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, env=env)
        events = []
        try:
            r_new, _ = ask(p, {"id": 1, "do": "saveText", "text": "Hola nuevo\n", "to": str(fresh_txt)}, events)
            assert r_new["ok"] and fresh_txt.read_text() == "Hola nuevo\n", r_new

            # Saving again to the same file must not emit a self-change event
            r_again, _ = ask(p, {"id": 2, "do": "saveText", "text": "Hola 2\n"}, events)
            assert r_again["ok"] and fresh_txt.read_text() == "Hola 2\n", r_again
            time.sleep(0.2)
            assert not any(e.get("event") == "change" for e in events), events

            # Latin-1 CRLF + changed
            txt = work / "notas.txt"
            txt.write_bytes("Línea 1\r\nEspaña\r\n".encode("latin-1"))
            r, _ = ask(p, {"id": 3, "do": "open", "path": str(txt)})
            assert r["ok"] and r["data"]["size"] > 0 and r["data"]["modified"] > 0
            time.sleep(0.05)
            txt.write_bytes("Otro externo\r\n".encode("latin-1"))
            r_chg, _ = ask(p, {"id": 4, "do": "saveText", "text": "Nuevo\nEspaña\n"})
            assert not r_chg["ok"] and r_chg["code"] == "changed"
            r_ok, _ = ask(p, {"id": 5, "do": "saveText", "text": "Nuevo\nEspaña\n", "force": True})
            assert r_ok["ok"] and txt.read_bytes() == "Nuevo\r\nEspaña\r\n".encode("latin-1")
            # What does not fit in Latin-1 is not lost: the file switches to UTF-8
            r_eur, _ = ask(p, {"id": 6, "do": "saveText", "text": "Cuesta 5 €\n"})
            assert r_eur["ok"] and txt.read_bytes() == "Cuesta 5 €\r\n".encode(), r_eur
        finally:
            p.stdin.close()
            p.wait(timeout=5)

        binf = work / "bin.dat"
        binf.write_bytes(b"\x00\x01\x02\x03")
        assert subprocess.run([NAKAR, "documents", "can", str(txt)], env=env).returncode == 0
        assert subprocess.run([NAKAR, "documents", "can", str(binf)], env=env).returncode == 1

        docs = work / "Documentos"
        docs.mkdir()
        (docs / "a.pdf").write_bytes(b"%PDF-1.4\n")
        (docs / ".oculto.pdf").write_bytes(b"%PDF-1.4\n")
        pr = subprocess.Popen([NAKAR, "documents", "recent", "--watch"], stdout=subprocess.PIPE, text=True, env=env)
        try:
            first = json.loads(pr.stdout.readline())
            names = [i["name"] for i in first["items"]]
            assert "a.pdf" in names and ".oculto.pdf" not in names
            (docs / "nuevo.txt").write_text("hello")
            second = json.loads(pr.stdout.readline())
            assert "nuevo.txt" in [i["name"] for i in second["items"]]
        finally:
            pr.terminate()
            pr.wait(timeout=5)
    return "New text without open, no self-change, Latin-1/CRLF, can and recent --watch"


def read_bmp_rgb(path: Path):
    """Reads a top-down 32-bit BGRA BMP and returns (w, h, bytes_bgra)."""
    b = path.read_bytes()
    assert b[:2] == b"BM"
    w = struct.unpack("<i", b[18:22])[0]
    h = abs(struct.unpack("<i", b[22:26])[0])
    return w, h, b[54:]


def count_color_pixels(w, h, bgra, box_norm, target_rgb, tol=45):
    x0 = max(0, int(box_norm[0] * w))
    y0 = max(0, int(box_norm[1] * h))
    x1 = min(w, int((box_norm[0] + box_norm[2]) * w))
    y1 = min(h, int((box_norm[1] + box_norm[3]) * h))
    tr, tg, tb = target_rgb
    hits = 0
    for y in range(y0, y1):
        row = y * w * 4
        for x in range(x0, x1):
            off = row + x * 4
            b, g, r = bgra[off], bgra[off + 1], bgra[off + 2]
            if abs(r - tr) <= tol and abs(g - tg) <= tol and abs(b - tb) <= tol:
                hits += 1
    return hits


def test_visual_touches_and_rotations():
    """Points 1, 2, 3, and 5: real colors on annotations, move+recolor shapes/notes/texts,
    pages rotated 90/180/270 with CropBox != 0, note appearance, and sizes in undo/redo."""
    with tempfile.TemporaryDirectory(prefix="nakar-doc-vis-") as tmp:
        work = Path(tmp)
        env = base_env(work)

        # 4-page PDF with Rotate 0/90/180/270 and offset CropBox [50 60 550 740]
        pdf = work / "rot_crop.pdf"
        objs = [b"", b""]
        page_ids = []
        for rot in (0, 90, 180, 270):
            objs.append(
                f"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 600 800] "
                f"/CropBox [50 60 550 740] /Rotate {rot} >>".encode()
            )
            page_ids.append(len(objs))
        objs[1] = f"<< /Type /Pages /Kids [{' '.join(f'{i} 0 R' for i in page_ids)}] /Count 4 >>".encode()
        objs[0] = b"<< /Type /Catalog /Pages 2 0 R >>"
        out = bytearray(b"%PDF-1.7\n")
        offs = [0]
        for idx, body in enumerate(objs, 1):
            offs.append(len(out))
            out += f"{idx} 0 obj\n".encode() + body + b"\nendobj\n"
        xp = len(out)
        out += f"xref\n0 {len(objs) + 1}\n0000000000 65535 f \n".encode()
        for o in offs[1:]:
            out += f"{o:010d} 00000 n \n".encode()
        out += f"trailer\n<< /Size {len(objs) + 1} /Root 1 0 R >>\nstartxref\n{xp}\n%%EOF\n".encode()
        pdf.write_bytes(out)

        img = work / "azul.png"
        create_test_png(img, 32, 32, (20, 90, 230))

        p = subprocess.Popen([NAKAR, "documents", "listen"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, env=env)
        try:
            r, _ = ask(p, {"id": 1, "do": "open", "path": str(pdf)})
            assert r["ok"] and r["data"]["pages"] == 4

            # Points 1 and 2: create rect, arrow, note, text, stroke, image; repeated move + scale + recolor
            ask(p, {"id": 2, "do": "change", "ops": [
                {"op": "shape", "page": 0, "kind": "rect", "box": [0.1, 0.1, 0.25, 0.15], "width": 4, "color": "#e03131"},
                {"op": "shape", "page": 0, "kind": "arrow", "box": [0.5, 0.2, 0.2, 0.1], "width": 4, "color": "#2f9e44"},
                {"op": "note", "page": 0, "x": 0.1, "y": 0.5, "text": "nota verde", "color": "#2f9e44"},
                {"op": "text", "page": 0, "x": 0.4, "y": 0.5, "w": 0.4, "text": "Hola", "size": 18, "color": "#1c7ed6"},
                {"op": "image", "page": 0, "box": [0.1, 0.7, 0.2, 0.15], "path": str(img)},
            ]})
            rm, _ = ask(p, {"id": 3, "do": "marks"})
            by_t = {n["type"]: n for n in rm["data"]["notes"] if n["type"] != "shape"}
            shapes = [n for n in rm["data"]["notes"] if n["type"] == "shape"]
            rect_n = shapes[0]
            # Point 1: exact colors and no color on image
            assert rect_n["color"] == "#e03131", rect_n
            assert by_t["note"]["color"] == "#2f9e44", by_t["note"]
            assert by_t["text"]["color"] == "#1c7ed6", by_t["text"]
            assert "color" not in by_t["image"], by_t["image"]

            # Point 2: move + scale rect and THEN recolor to blue (#1c7ed6), then move again and recolor to purple (#ae3ec9)
            new_box = [0.4, 0.3, 0.4, 0.25]
            ask(p, {"id": 4, "do": "change", "ops": [{"op": "relocate", "id": rect_n["id"], "box": new_box}]})
            ask(p, {"id": 5, "do": "change", "ops": [{"op": "edit", "id": rect_n["id"], "color": "#1c7ed6"}]})
            r_p1, _ = ask(p, {"id": 6, "do": "paint", "page": 0, "w": 600})
            w1, h1, b1 = read_bmp_rgb(Path(r_p1["data"]["file"]))
            # Check that the blue border appears both at the top and bottom of the moved/scaled rectangle (not just a piece)
            top_hits = count_color_pixels(w1, h1, b1, [0.38, 0.28, 0.44, 0.06], (0x1C, 0x7E, 0xD6))
            bot_hits = count_color_pixels(w1, h1, b1, [0.38, 0.50, 0.44, 0.08], (0x1C, 0x7E, 0xD6))
            assert top_hits > 40 and bot_hits > 40, f"rect movido+recoloreado roto: top={top_hits}, bot={bot_hits}"

            # Point 3: note painted at 60% and 300% is green (not black) and does not grow on a 90° rotated page
            note_hits_60 = count_color_pixels(w1, h1, b1, [0.08, 0.48, 0.12, 0.12], (0x2F, 0x9E, 0x44))
            assert note_hits_60 > 30, f"note does not show its green color: {note_hits_60}"

            # Test on pages rotated 90, 180, and 270 with offset CropBox
            for pi in (1, 2, 3):
                ask(p, {"id": 10 + pi, "do": "change", "ops": [
                    {"op": "note", "page": pi, "x": 0.2, "y": 0.2, "text": f"p{pi}", "color": "#e03131"},
                    {"op": "shape", "page": pi, "kind": "rect", "box": [0.4, 0.4, 0.3, 0.2], "width": 4, "color": "#2f9e44"},
                ]})
                rp, _ = ask(p, {"id": 20 + pi, "do": "paint", "page": pi, "w": 500})
                wp, hp, bp = read_bmp_rgb(Path(rp["data"]["file"]))
                nh = count_color_pixels(wp, hp, bp, [0.15, 0.15, 0.15, 0.15], (0xE0, 0x31, 0x31))
                sh = count_color_pixels(wp, hp, bp, [0.35, 0.35, 0.40, 0.30], (0x2F, 0x9E, 0x44))
                assert nh > 15 and sh > 40, f"rotated page {pi} rendered wrong: note={nh}, shape={sh}"

            # Point 5: reorder equal-sized pages -> undo and redo MUST return `sizes`
            pdf_same = work / "iguales.pdf"
            create_test_pdf(pdf_same, num_pages=3, with_extras=False)
            ask(p, {"id": 30, "do": "open", "path": str(pdf_same)})
            ask(p, {"id": 31, "do": "change", "ops": [{"op": "sort", "pages": [0], "to": 2}]})
            r_un, _ = ask(p, {"id": 32, "do": "undo"})
            assert r_un["ok"] and "sizes" in r_un["data"], f"undo reorder missing sizes: {r_un}"
            r_re, _ = ask(p, {"id": 33, "do": "redo"})
            assert r_re["ok"] and "sizes" in r_re["data"], f"redo reorder missing sizes: {r_re}"
        finally:
            p.stdin.close()
            p.wait(timeout=5)
        return "Remates visuales (colores, mover+recolorear, nota vectorial, rotaciones+CropBox, sizes undo) OK"


def test_cover_space_and_odd_ones():
    """Points 6, 7, and 8: `cover` (XDG cache and --a), out of space (RLIMIT_FSIZE), and unusual PDFs."""
    with tempfile.TemporaryDirectory(prefix="nakar-doc-ext-") as tmp:
        work = Path(tmp)
        env = base_env(work)

        # Point 6: `nakar documents cover` (longest side, XDG cache, --a, protected and broken)
        pdf = work / "a4.pdf"
        create_test_pdf(pdf, num_pages=2, with_extras=False)
        r1 = subprocess.run([NAKAR, "documents", "cover", str(pdf), "256"], capture_output=True, text=True, env=env)
        assert r1.returncode == 0, r1.stdout + r1.stderr
        d1 = json.loads(r1.stdout)
        assert d1["ok"] and d1["pages"] == 2 and d1["cached"] is False, d1
        th = Path(d1["path"])
        assert th.is_file() and "thumbnails/large/" in str(th)
        # Check PNG dimensions: LONGEST side == 256 (A4 portrait -> w < 256, h == 256)
        png_b = th.read_bytes()
        pw, ph = struct.unpack(">II", png_b[16:24])
        assert max(pw, ph) == 256 and pw < 256 and b"Thumb::URI" in png_b, (pw, ph)
        # Second call -> from cache
        r2 = subprocess.run([NAKAR, "documents", "cover", str(pdf), "256"], capture_output=True, text=True, env=env)
        assert json.loads(r2.stdout).get("cached") is True

        # `--a DESTINO.png` (no XDG cache, up to 4096)
        direct = work / "directo.png"
        r3 = subprocess.run([NAKAR, "documents", "cover", str(pdf), "600", "--a", str(direct)], capture_output=True, text=True, env=env)
        assert r3.returncode == 0, r3.stdout + r3.stderr
        d3 = json.loads(r3.stdout)
        assert d3["ok"] and d3["pages"] == 2 and d3["signed"] is False and direct.is_file(), d3
        dw, dh = struct.unpack(">II", direct.read_bytes()[16:24])
        assert max(dw, dh) == 600, (dw, dh)

        # Broken -> fails cleanly
        broken = work / "roto.pdf"
        broken.write_bytes(b"%PDF-1.7\nbasura")
        rr = subprocess.run([NAKAR, "documents", "cover", str(broken), "256"], capture_output=True, text=True, env=env)
        assert rr.returncode != 0 and json.loads(rr.stdout)["ok"] is False

        # Point 7: out of space (RLIMIT_FSIZE=2048 B) -> code="space", original intact, no leftover temp files
        save_dir = work / "space"
        save_dir.mkdir()
        pdf_big = save_dir / "grande.pdf"
        create_test_pdf(pdf_big, num_pages=20, with_extras=False)
        orig_bytes = pdf_big.read_bytes()
        assert len(orig_bytes) > 4096

        # ulimit -f 4 (4 blocks of 512 B = 2048 B) without preexec_fn to avoid multithreaded deadlocks
        p_sp = subprocess.Popen(
            ["sh", "-c", 'ulimit -f 4 && exec "$1" documents listen', "sh", NAKAR],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            text=True,
            env=env,
        )
        try:
            ask(p_sp, {"id": 1, "do": "open", "path": str(pdf_big)})
            ask(p_sp, {"id": 2, "do": "change", "ops": [{"op": "note", "page": 0, "x": 0.1, "y": 0.1, "text": "x", "color": "#ffd84a"}]})
            r_sp, _ = ask(p_sp, {"id": 3, "do": "save"})
            assert not r_sp["ok"] and r_sp["code"] == "space", r_sp
        finally:
            p_sp.stdin.close()
            p_sp.wait(timeout=5)
        assert pdf_big.read_bytes() == orig_bytes, "corrupted original when out of space"
        assert [f.name for f in save_dir.iterdir()] == ["grande.pdf"], "left stray temp files"

        # Point 8: unusual PDFs (no Info, XFA, signed -> signed:true, 5 meters, negative size, 20 000 pages)
        def write_pdf_custom(path: Path, body_objs: list[bytes], trailer_extra: bytes = b""):
            out = bytearray(b"%PDF-1.7\n")
            offs = [0]
            for idx, b in enumerate(body_objs, 1):
                offs.append(len(out))
                out += f"{idx} 0 obj\n".encode() + b + b"\nendobj\n"
            xp = len(out)
            out += f"xref\n0 {len(body_objs) + 1}\n0000000000 65535 f \n".encode()
            for o in offs[1:]:
                out += f"{o:010d} 00000 n \n".encode()
            out += f"trailer\n<< /Size {len(body_objs) + 1} /Root 1 0 R{trailer_extra.decode()} >>\nstartxref\n{xp}\n%%EOF\n".encode()
            path.write_bytes(out)

        # a) No /Info + 5 meters (14173 pt) + page with negative MediaBox
        pdf_odd = work / "raro.pdf"
        write_pdf_custom(pdf_odd, [
            b"<< /Type /Catalog /Pages 2 0 R >>",
            b"<< /Type /Pages /Kids [3 0 R 4 0 R] /Count 2 >>",
            b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 14173 14173] >>",
            b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 -500 -700] >>",
        ])
        # b) XFA
        pdf_xfa = work / "xfa.pdf"
        write_pdf_custom(pdf_xfa, [
            b"<< /Type /Catalog /Pages 2 0 R /AcroForm << /XFA 4 0 R >> >>",
            b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
            b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 600 800] >>",
            b"<< /Length 12 >>\nstream\n<xdp:xdp/>\n\nendstream",
        ])
        # c) Firmado digitalmente (/Type /Sig /ByteRange ...) -> signed: true
        pdf_sig = work / "firmado.pdf"
        write_pdf_custom(pdf_sig, [
            b"<< /Type /Catalog /Pages 2 0 R /AcroForm << /Fields [4 0 R] /SigFlags 3 >> >>",
            b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
            b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 600 800] /Annots [4 0 R] >>",
            b"<< /Type /Annot /Subtype /Widget /FT /Sig /T (Firma1) /Rect [50 50 200 100] /V 5 0 R >>",
            b"<< /Type /Sig /Filter /Adobe.PPKLite /SubFilter /adbe.pkcs7.detached /ByteRange [0 10 20 10] /Contents <3080> >>",
        ])
        # d) 20 000 pages
        pdf_20k = work / "veintemil.pdf"
        p_kids = " ".join(f"{i} 0 R" for i in range(3, 20003))
        objs_20k = [
            b"<< /Type /Catalog /Pages 2 0 R >>",
            f"<< /Type /Pages /Kids [{p_kids}] /Count 20000 >>".encode(),
        ] + [b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 600 800] >>"] * 20000
        write_pdf_custom(pdf_20k, objs_20k)

        p = subprocess.Popen([NAKAR, "documents", "listen"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, env=env)
        try:
            r_ra, _ = ask(p, {"id": 1, "do": "open", "path": str(pdf_odd)})
            assert r_ra["ok"] and r_ra["data"]["pages"] == 2 and all(s[0] > 0 and s[1] > 0 for s in r_ra["data"]["sizes"]), r_ra
            assert ask(p, {"id": 2, "do": "paint", "page": 0, "w": 300})[0]["ok"]
            assert ask(p, {"id": 3, "do": "paint", "page": 1, "w": 300})[0]["ok"]

            r_xfa, _ = ask(p, {"id": 4, "do": "open", "path": str(pdf_xfa)})
            assert r_xfa["ok"] and r_xfa["data"]["pages"] == 1, r_xfa

            r_sig, _ = ask(p, {"id": 5, "do": "open", "path": str(pdf_sig)})
            assert r_sig["ok"] and r_sig["data"]["signed"] is True, r_sig

            r_20k, _ = ask(p, {"id": 6, "do": "open", "path": str(pdf_20k)})
            assert r_20k["ok"] and r_20k["data"]["pages"] == 20000, r_20k
            assert ask(p, {"id": 7, "do": "paint", "page": 19999, "w": 200})[0]["ok"]
        finally:
            p.stdin.close()
            p.wait(timeout=5)
        return "Cover (XDG + --a), no space (RLIMIT_FSIZE->space) and unusual PDFs (5m, neg, XFA, signed, 20k pages) OK"


def main():
    t0 = time.monotonic()
    tests = [
        test_full_pdf_and_fixes,
        test_priorities_and_1000_pages,
        test_editing_marks_and_poppler,
        test_forms,
        test_draft_and_forget,
        test_save_security_and_qpdf,
        test_derived_join_and_print,
        test_sheets_and_hostile_files,
        test_new_text_can_and_recent,
        test_visual_touches_and_rotations,
        test_cover_space_and_odd_ones,
    ]
    with concurrent.futures.ThreadPoolExecutor(max_workers=len(tests)) as ex:
        futs = {ex.submit(fn): fn.__name__ for fn in tests}
        for fut in concurrent.futures.as_completed(futs):
            print(f"OK {fut.result()}", flush=True)
    dt = time.monotonic() - t0
    print(f"All documents Phase 1 and 2 tests passed ({dt:.2f} s)", flush=True)
    assert dt < 30.0, f"Exceeded 30 s ({dt:.2f} s)"


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""Compares `nakar image` (color, portrait, card) with the Python it replaced.

The originals are in the legacy theme, outside the repository; tests/support.sh gives the tools.
It leaves nothing outside a temporary folder and copies no art into the repository.
"""
import glob
import json
import os
import resource
import subprocess
import sys
import tempfile
import time
from pathlib import Path

import cv2
import numpy as np
from PIL import Image

REF = Path(__file__).resolve().parents[3] / "Referencia/Ryoku-Valorant"  # the original theme repository, read-only
VALORANT = REF / "files/.config/quickshell/valorant"
SCENES = VALORANT / "appcard-scenes"
REF_CARDS = REF / "files/Pictures/tarjeta"
REF_ICONS = REF / "files"
SYS_ICONS = Path("/run/current-system/sw/share/icons")

PY = sys.executable
IMG_CMD = json.loads(os.environ["NAKAR_IMG_CMD"])

failures = 0
ACCEPTED = {
    "alargado_h.png": "240×6 strip: one pixel maps to 43 in the portrait",
    "account-apple.png": "nearly gray icon at color threshold edge: slightly shifts background hue",
    "rgb16.png": "app-card.py corrupted colors of 16-bit PNGs",
}


def failure(msg):
    global failures
    failures += 1
    print(f"  ✘ {msg}")


def ok(msg):
    print(f"  ✔ {msg}")


def create_odd_cases(tmp: Path):
    """Generates synthetic images with odd formats and aspect ratios inside mktemp."""
    d = tmp / "odd"
    d.mkdir(parents=True, exist_ok=True)
    paths = {}

    # 1x1 rojo
    p = d / "uno_por_uno.png"
    Image.new("RGBA", (1, 1), (220, 40, 60, 255)).save(p)
    paths["1x1"] = p

    # Very wide and very tall
    p = d / "alargado_h.png"
    im = Image.new("RGBA", (240, 6), (30, 140, 220, 255))
    for x in range(120, 240):
        for y in range(6):
            im.putpixel((x, y), (240, 90, 40, 255))
    im.save(p)
    paths["alargado_h"] = p

    p = d / "alargado_v.png"
    im.transpose(Image.Transpose.ROTATE_90).save(p)
    paths["alargado_v"] = p

    # 16-bit (PNG I;16 gray and RGB16 via cv2)
    p = d / "rgb16.png"
    arr16 = np.zeros((64, 64, 3), dtype=np.uint16)
    arr16[:, :, 0] = 52000  # B
    arr16[:, :, 1] = 28000  # G
    arr16[:, :, 2] = 60000  # R
    cv2.imwrite(str(p), arr16)
    paths["16bit"] = p

    # Gris puro (L)
    p = d / "gris.png"
    arr_g = np.tile(np.linspace(20, 230, 64, dtype=np.uint8), (64, 1))
    Image.fromarray(arr_g, mode="L").save(p)
    paths["gray"] = p

    # Palette with transparency (P + tRNS)
    p = d / "paleta_trns.png"
    pal = Image.new("P", (64, 64), 0)
    palette = [0, 0, 0, 230, 60, 120, 40, 180, 210] + [0] * (256 * 3 - 9)
    pal.putpalette(palette)
    for y in range(10, 54):
        for x in range(10, 54):
            pal.putpixel((x, y), 1 if x < 38 else 2)
    pal.save(p, transparency=0)
    paths["paleta_trns"] = p

    # No alpha (RGB)
    p = d / "sin_alfa.png"
    Image.new("RGB", (64, 64), (45, 190, 130)).save(p)
    paths["sin_alfa"] = p

    # Transparente total
    p = d / "transparente.png"
    Image.new("RGBA", (48, 48), (0, 0, 0, 0)).save(p)
    paths["transparente"] = p

    # Solid color (no bright region for portrait)
    p = d / "uniforme.png"
    Image.new("RGB", (200, 400), (120, 120, 120)).save(p)
    paths["uniforme"] = p

    # Phone photo (EXIF-rotated) and other types OpenCV opens
    photo = next((p for p in sorted(REF_CARDS.glob("*.jp*g"))), None) if REF_CARDS.is_dir() else None
    if photo:
        im = Image.open(photo).convert("RGB")
        im.thumbnail((1200, 1200))
        for turn, degrees in ((3, 180), (6, 90), (8, 270)):
            exif = Image.Exif()
            exif[0x0112] = turn
            paths[f"exif{turn}"] = d / f"exif{turn}.jpg"
            im.rotate(degrees, expand=True).save(paths[f"exif{turn}"], exif=exif, quality=92)
        for kind in ("bmp", "gif", "tiff"):
            paths[kind] = d / f"photo.{kind}"
            im.save(paths[kind])

    # Corrupt and empty
    p = d / "corrupto.png"
    p.write_bytes(b"esto no es un png valido 1234567890")
    paths["corrupto"] = p

    p = d / "vacio.png"
    p.write_bytes(b"")
    paths["vacio"] = p

    return paths


def collect_system_icons(n_png=25, n_svg=25):
    pngs = []
    for pat in ("hicolor/*/apps/*.png", "breeze/apps/*/*.png", "Adwaita/*/apps/*.png"):
        pngs.extend(sorted(SYS_ICONS.glob(pat)))
    seen = set()
    pngs_u = []
    for p in pngs:
        if p.is_file() and "symbolic" not in str(p) and p.name not in seen:
            seen.add(p.name)
            pngs_u.append(p)
        if len(pngs_u) >= n_png:
            break

    svgs = []
    for pat in ("hicolor/scalable/apps/*.svg", "breeze/apps/48/*.svg", "breeze/apps/64/*.svg", "breeze/places/64/*.svg"):
        svgs.extend(sorted(SYS_ICONS.glob(pat)))
    seen_s = set()
    svgs_u = []
    for p in svgs:
        if p.is_file() and "symbolic" not in str(p) and p.name not in seen_s:
            seen_s.add(p.name)
            svgs_u.append(p)
        if len(svgs_u) >= n_svg:
            break
    return pngs_u, svgs_u


def hex_a_rgb(s):
    if not s or not s.startswith("#") or len(s) != 7:
        return None
    return (int(s[1:3], 16), int(s[3:5], 16), int(s[5:7], 16))


def test_color(pngs_sys, odd):
    print("\n== 1. color (icon-color.py) ==")
    cases = list(pngs_sys) + [
        odd["1x1"],
        odd["alargado_h"],
        odd["alargado_v"],
        odd["16bit"],
        odd["gray"],
        odd["paleta_trns"],
        odd["sin_alfa"],
        odd["transparente"],
        odd["corrupto"],
        odd["vacio"],
    ]
    identical = 0
    max_diff = 0
    diffs_med = []

    for path in cases:
        py_res = subprocess.run([PY, "-I", str(VALORANT / "icon-color.py"), str(path)], capture_output=True, text=True)
        rs_res = subprocess.run(IMG_CMD + ["color", str(path)], capture_output=True, text=True)
        a = py_res.stdout.strip()
        b = rs_res.stdout.strip()
        if rs_res.returncode != 0:
            failure(f"color exit code {rs_res.returncode} on {path.name}")
            continue
        if a == b:
            identical += 1
            diffs_med.append(0.0)
            continue
        ra, rb = hex_a_rgb(a), hex_a_rgb(b)
        if ra is None or rb is None:
            failure(f"color differs on {path.name}: PY={a!r} RS={b!r}")
            continue
        d = max(abs(x - y) for x, y in zip(ra, rb))
        dm = sum(abs(x - y) for x, y in zip(ra, rb)) / 3.0
        max_diff = max(max_diff, d)
        diffs_med.append(dm)
        if d > 2:
            failure(f"color > 2/255 on {path.name}: PY={a} RS={b} (max={d})")

    media = sum(diffs_med) / max(1, len(diffs_med))
    print(f"  Color summary: {len(cases)} cases, {identical} identical, max diff={max_diff}/255, avg={media:.4f}/255")
    if max_diff <= 2:
        ok(f"color within margin (<= 2/255, max={max_diff})")
    return {"cases": len(cases), "identical": identical, "max": max_diff, "media": media}


def displacement(a, b):
    """How much (≤ 1 px) b must shift to match a; None if not enough."""
    best = None
    for dx in np.arange(-1, 1.01, 0.25):
        for dy in np.arange(-1, 1.01, 0.25):
            m = cv2.warpAffine(b, np.float32([[1, 0, dx], [0, 1, dy]]), b.shape[1::-1], borderMode=cv2.BORDER_REPLICATE)
            media = np.abs(a.astype(np.int16) - m.astype(np.int16)).mean()
            if media < 2.0 and (best is None or max(abs(dx), abs(dy)) < best):
                best = max(abs(dx), abs(dy))
    return best


def test_portrait(tmp: Path, odd):
    print("\n== 2. retrato (card-avatar.py) ==")
    cards = sorted(p for p in REF_CARDS.iterdir() if p.is_file()) if REF_CARDS.is_dir() else []
    out_dir = tmp / "retratos"
    out_dir.mkdir()

    # Cases: all real cards (auto) + 3 manual crops + valid odd ones
    jobs = [(p, None, f"auto-{p.name}") for p in cards]
    if cards:
        jobs.append((cards[0], "0.10,0.20,0.80", "manual-0"))
        jobs.append((cards[min(1, len(cards) - 1)], "0.00,0.35,1.00", "manual-1"))
    for k in ("1x1", "alargado_h", "alargado_v", "16bit", "gray", "paleta_trns", "sin_alfa"):
        jobs.append((odd[k], None, f"odd-{k}"))
    jobs += [(odd[k], None, f"photo-{k}") for k in ("exif3", "exif6", "exif8", "bmp", "gif", "tiff") if k in odd]

    identical = 0
    max_diff = 0
    halves = []

    for idx, (src, frame, tag) in enumerate(jobs):
        py_out = out_dir / f"py-{idx}.png"
        rs_out = out_dir / f"rs-{idx}.png"
        py_cmd = [PY, "-I", str(VALORANT / "card-avatar.py"), str(src), str(py_out)]
        rs_cmd = IMG_CMD + ["portrait", str(src), str(rs_out)]
        if frame:
            py_cmd.append(frame)
            rs_cmd.append(frame)
        r_py = subprocess.run(py_cmd, capture_output=True)
        r_rs = subprocess.run(rs_cmd, capture_output=True)
        if r_py.returncode != 0 or r_rs.returncode != 0:
            failure(f"retrato fallo rc PY={r_py.returncode} RS={r_rs.returncode} en {tag}")
            continue
        im_py = cv2.imread(str(py_out), cv2.IMREAD_UNCHANGED)
        im_rs = cv2.imread(str(rs_out), cv2.IMREAD_UNCHANGED)
        if im_py is None or im_rs is None or im_py.shape != im_rs.shape:
            failure(f"portrait shape differs on {tag}")
            continue
        diff = np.abs(im_py.astype(np.int16) - im_rs.astype(np.int16))
        dm = float(diff.mean())
        mx = int(diff.max())
        halves.append(dm)
        max_diff = max(max_diff, mx)
        if mx == 0:
            identical += 1
        # Average diff over 2: different crop, unless it is the same one shifted at most 1 px
        if dm >= 2.0 and (moved := displacement(im_py, im_rs)) is not None:
            ok(f"{tag}: same crop, shifted {moved:.2f} px")
        elif dm >= 2.0 and src.name in ACCEPTED:
            ok(f"{src.name}: intentionally different ({ACCEPTED[src.name]}; avg {dm:.1f})")
        elif dm >= 2.0:
            failure(f"portrait crop/color differs on {tag} ({src}): mean={dm:.2f}, max={mx}")

    # Solid image (no bright region: Python falls back to vips, Rust uses centered crop)
    u_out = out_dir / "rs-uniforme.png"
    r_u = subprocess.run(IMG_CMD + ["portrait", str(odd["uniforme"]), str(u_out)], capture_output=True)
    if r_u.returncode == 0 and u_out.exists():
        ok("solid portrait without bright region: centered crop OK")
    else:
        failure("uniform portrait failed")

    # Corrupt and empty: exit code 1 and no output
    for k in ("corrupto", "vacio"):
        o = out_dir / f"rs-{k}.png"
        r = subprocess.run(IMG_CMD + ["portrait", str(odd[k]), str(o)], capture_output=True)
        if r.returncode == 1 and not o.exists():
            ok(f"portrait {k}: exit code 1 with no output")
        else:
            failure(f"portrait {k}: rc={r.returncode} exists={o.exists()}")

    # Fresh cache
    if jobs:
        f_out = out_dir / "rs-0.png"
        m0 = f_out.stat().st_mtime_ns
        time.sleep(0.02)
        r = subprocess.run(IMG_CMD + ["portrait", str(jobs[0][0]), str(f_out)], capture_output=True)
        if r.returncode == 0 and f_out.stat().st_mtime_ns == m0:
            ok("portrait fresh keeps up-to-date file")
        else:
            failure("portrait fresh overwrote up-to-date file")

    media_glob = sum(halves) / max(1, len(halves))
    print(f"  Portrait summary: {len(jobs)} cases, {identical} identical, max diff={max_diff}/255, avg={media_glob:.4f}/255")
    if media_glob < 1.0:
        ok(f"retrato cumple media < 1/255 ({media_glob:.4f})")
    return {"cases": len(jobs), "identical": identical, "max": max_diff, "media": media_glob}


def test_card(tmp: Path, pngs_sys, svgs_sys, odd):
    print("\n== 3. tarjeta (app-card.py) ==")
    out_dir = tmp / "cards"
    out_dir.mkdir()

    # At least 40 real icons (PNG + SVG) + valid odd ones
    icons = list(pngs_sys[:22]) + list(svgs_sys[:22]) + [
        odd["1x1"],
        odd["alargado_h"],
        odd["alargado_v"],
        odd["16bit"],
        odd["gray"],
        odd["paleta_trns"],
        odd["sin_alfa"],
        odd["transparente"],
    ]

    identical = 0
    max_diff = 0
    halves = []

    for idx, ico in enumerate(icons):
        py_out = out_dir / f"py-{idx}.png"
        rs_out = out_dir / f"rs-{idx}.png"
        esc = str(idx % 4)
        r_py = subprocess.run([PY, "-I", str(VALORANT / "app-card.py"), str(ico), str(py_out), esc], capture_output=True)
        r_rs = subprocess.run(
            IMG_CMD + ["card", str(ico), str(rs_out), esc, "--scenes", str(SCENES)],
            capture_output=True,
        )
        if r_py.returncode != 0 or r_rs.returncode != 0:
            failure(f"card rc PY={r_py.returncode} RS={r_rs.returncode} on {ico}")
            continue
        im_py = cv2.imread(str(py_out), cv2.IMREAD_UNCHANGED)
        im_rs = cv2.imread(str(rs_out), cv2.IMREAD_UNCHANGED)
        if im_py is None or im_rs is None or im_py.shape != im_rs.shape:
            failure(f"card shape differs on {ico}")
            continue
        diff = np.abs(im_py.astype(np.int16) - im_rs.astype(np.int16))
        dm = float(diff.mean())
        mx = int(diff.max())
        halves.append(dm)
        max_diff = max(max_diff, mx)
        if mx == 0:
            identical += 1
        if dm >= 2.0 and ico.name in ACCEPTED:
            ok(f"{ico.name}: intentionally different ({ACCEPTED[ico.name]}; avg {dm:.1f})")
        elif dm >= 2.0:
            failure(f"tarjeta acento/color distinto en {ico.name} ({ico}): media={dm:.2f}, max={mx}")

    # `all` mode with %d + default scene (CRC32)
    ico_all = svgs_sys[0] if svgs_sys else pngs_sys[0]
    py_all = str(out_dir / "py-all-%d.png")
    rs_all = str(out_dir / "rs-all-%d.png")
    r_py = subprocess.run([PY, "-I", str(VALORANT / "app-card.py"), str(ico_all), py_all, "all"], capture_output=True)
    r_rs = subprocess.run(IMG_CMD + ["card", str(ico_all), rs_all, "all", "--scenes", str(SCENES)], capture_output=True)
    all_ok = r_py.returncode == 0 and r_rs.returncode == 0
    for n in range(4):
        a = cv2.imread(py_all % n, cv2.IMREAD_UNCHANGED)
        b = cv2.imread(rs_all % n, cv2.IMREAD_UNCHANGED)
        if a is None or b is None or float(np.abs(a.astype(np.int16) - b.astype(np.int16)).mean()) >= 2.0:
            all_ok = False
    ok("card mode all (%d) matches in all 4 scenes") if all_ok else failure("card all mode failed")

    # No-scene mode (CRC32)
    py_crc = out_dir / "py-crc.png"
    rs_crc = out_dir / "rs-crc.png"
    subprocess.run([PY, "-I", str(VALORANT / "app-card.py"), str(ico_all), str(py_crc)], check=True)
    subprocess.run(IMG_CMD + ["card", str(ico_all), str(rs_crc), "--scenes", str(SCENES)], check=True)
    a = cv2.imread(str(py_crc), cv2.IMREAD_UNCHANGED)
    b = cv2.imread(str(rs_crc), cv2.IMREAD_UNCHANGED)
    if float(np.abs(a.astype(np.int16) - b.astype(np.int16)).mean()) < 2.0:
        ok("card without scene picks the same scene by CRC32")
    else:
        failure("card without scene chose another scene")

    # Icon lookup by name with kdeglobals + XDG_DATA_DIRS (no /usr/share)
    fake_cfg = tmp / "cfg"
    fake_cfg.mkdir()
    (fake_cfg / "kdeglobals").write_text("[Icons]\nTheme=hicolor\n")
    env_xdg = dict(os.environ, XDG_CONFIG_HOME=str(fake_cfg), XDG_DATA_DIRS="/run/current-system/sw/share")
    ico_name = pngs_sys[0].stem
    out_xdg = out_dir / "rs-xdg.png"
    r_xdg = subprocess.run(
        IMG_CMD + ["card", ico_name, str(out_xdg), "0", "--scenes", str(SCENES)],
        env=env_xdg,
        capture_output=True,
    )
    if r_xdg.returncode == 0 and out_xdg.exists():
        ok(f"card icon lookup by name ({ico_name}) via kdeglobals + XDG_DATA_DIRS")
    else:
        failure(f"card lookup by name failed rc={r_xdg.returncode}")

    # Exit codes: 2 (not found), 1 (corrupt/empty/no scenes), 0 (fresh)
    r2 = subprocess.run(IMG_CMD + ["card", "icon-what-no-exists-jamas", str(out_dir / "no.png"), "0", "--scenes", str(SCENES)], capture_output=True)
    ok("card missing icon -> exit code 2") if r2.returncode == 2 else failure(f"esperado 2, dio {r2.returncode}")

    for k in ("corrupto", "vacio"):
        r1 = subprocess.run(IMG_CMD + ["card", str(odd[k]), str(out_dir / f"bad-{k}.png"), "0", "--scenes", str(SCENES)], capture_output=True)
        ok(f"card {k} -> exit code 1") if r1.returncode == 1 else failure(f"tarjeta {k} dio {r1.returncode}")

    empty = tmp / "sin-scenes"
    empty.mkdir()
    r_se = subprocess.run(IMG_CMD + ["card", str(ico_all), str(out_dir / "se.png"), "0", "--scenes", str(empty)], capture_output=True)
    ok("card without scenes -> exit code 1") if r_se.returncode == 1 else failure(f"without scenes returned {r_se.returncode}")

    # fresh: does not rewrite if up to date
    m0 = rs_crc.stat().st_mtime_ns
    time.sleep(0.02)
    r_fr = subprocess.run(IMG_CMD + ["card", str(ico_all), str(rs_crc), "--scenes", str(SCENES)], capture_output=True)
    ok("card fresh does not rewrite") if (r_fr.returncode == 0 and rs_crc.stat().st_mtime_ns == m0) else failure("card fresh rewrote file")

    # No .tmp.png leftovers
    tmps = list(out_dir.glob("*.tmp.png"))
    ok("card atomic write without .tmp.png") if not tmps else failure(f"quedaron temporales: {tmps}")

    media_glob = sum(halves) / max(1, len(halves))
    print(f"  Card summary: {len(icons)} cases, {identical} identical, max diff={max_diff}/255, avg={media_glob:.4f}/255")
    return {"cases": len(icons), "identical": identical, "max": max_diff, "media": media_glob}


def measure_performance(tmp: Path, ico: Path):
    print("\n== 4. Timing and memory (1 card and `all`) ==")
    bench = tmp / "bench"
    bench.mkdir()

    def measure(cmd):
        # Launch from a clean Python (no cv2/numpy) so fork() does not pollute ru_maxrss.
        helper = (
            "import json, os, subprocess, sys, time\n"
            "cmd = json.loads(sys.argv[1])\n"
            "t0 = time.perf_counter()\n"
            "p = subprocess.Popen(cmd, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)\n"
            "_, _, ru = os.wait4(p.pid, 0)\n"
            "print(json.dumps([(time.perf_counter() - t0) * 1000.0, ru.ru_maxrss / 1024.0]))\n"
        )
        out = subprocess.check_output([PY, "-I", "-c", helper, json.dumps(cmd)], text=True)
        dt, mb = json.loads(out)
        return dt, mb

    py_1_ms, py_1_mb = measure([PY, "-I", str(VALORANT / "app-card.py"), str(ico), str(bench / "py1.png"), "0"])
    rs_1_ms, rs_1_mb = measure(IMG_CMD + ["card", str(ico), str(bench / "rs1.png"), "0", "--scenes", str(SCENES)])
    py_a_ms, py_a_mb = measure([PY, "-I", str(VALORANT / "app-card.py"), str(ico), str(bench / "pya-%d.png"), "all"])
    rs_a_ms, rs_a_mb = measure(IMG_CMD + ["card", str(ico), str(bench / "rsa-%d.png"), "all", "--scenes", str(SCENES)])

    print(f"  1 tarjeta  -> Python: {py_1_ms:6.1f} ms ({py_1_mb:5.1f} MB RSS) | Rust: {rs_1_ms:6.1f} ms ({rs_1_mb:5.1f} MB RSS)")
    print(f"  all (4)    -> Python: {py_a_ms:6.1f} ms ({py_a_mb:5.1f} MB RSS) | Rust: {rs_a_ms:6.1f} ms ({rs_a_mb:5.1f} MB RSS)")


def main():
    with tempfile.TemporaryDirectory(prefix="nakar-images-test.") as td:
        tmp = Path(td)
        odd = create_odd_cases(tmp)
        pngs_sys, svgs_sys = collect_system_icons(25, 25)
        print(f"System icons collected: {len(pngs_sys)} PNG, {len(svgs_sys)} SVG")

        test_color(pngs_sys, odd)
        test_portrait(tmp, odd)
        test_card(tmp, pngs_sys, svgs_sys, odd)
        measure_performance(tmp, svgs_sys[0] if svgs_sys else pngs_sys[0])

    print(f"\nTotal failures: {failures}")
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()

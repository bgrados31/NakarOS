#!/usr/bin/env python3
"""End-to-end tests for `nakar library` (photos, thumbnails, music, playlists).

Runs entirely in an isolated temp HOME and finishes in under a minute.
"""
import json
import os
import shutil
import signal
import struct
import subprocess
import sys
import tempfile
import time
from pathlib import Path

from PIL import Image

BIN = sys.argv[1]
ok = 0
bad = 0


def check(name, cond, detail=""):
    global ok, bad
    if cond:
        ok += 1
        print(f"  ✔ {name}")
    else:
        bad += 1
        print(f"  ✘ {name}" + (f" -> {detail}" if detail != "" else ""))


def make_jpeg_with_exif(path: Path, w: int, h: int, orient=1, dt_orig=None, offset=None, make=None, model=None):
    """Creates a JPEG with a valid minimal EXIF header using Pillow."""
    im = Image.new("RGB", (w, h), (40, 140, 210))
    exif = im.getexif()
    if orient != 1:
        exif[0x0112] = orient  # Orientation
    if make:
        exif[0x010F] = make
    if model:
        exif[0x0110] = model
    if dt_orig or offset:
        # Sub-IFD Exif (0x8769)
        ifd = exif.get_ifd(0x8769)
        if dt_orig:
            ifd[0x9003] = dt_orig  # DateTimeOriginal
        if offset:
            ifd[0x9011] = offset   # OffsetTimeOriginal
    im.save(path, format="JPEG", exif=exif.tobytes())


def make_video(path: Path):
    subprocess.run(
        [
            "ffmpeg", "-v", "error", "-y",
            "-f", "lavfi", "-i", "color=c=teal:s=160x120:d=1.2",
            "-c:v", "libx264", "-pix_fmt", "yuv420p", str(path),
        ],
        check=True,
        timeout=15,
    )


def make_mp_3(path: Path, cover_jpg: Path | None, tags: dict[str, str]):
    cmd = ["ffmpeg", "-v", "error", "-y", "-f", "lavfi", "-i", "sine=frequency=440:duration=1.0"]
    if cover_jpg:
        cmd += ["-i", str(cover_jpg), "-map", "0:a", "-map", "1:v", "-disposition:v:0", "attached_pic"]
    for k, v in tags.items():
        cmd += ["-metadata", f"{k}={v}"]
    cmd += ["-id3v2_version", "3", str(path)]
    subprocess.run(cmd, check=True, timeout=15)


def env_fake(tmp: Path):
    home = tmp / "home"
    cfg = home / ".config"
    cache = home / ".cache"
    data = home / ".local/share"
    for p in (
        home / "Pictures",
        home / "Pictures/Screenshots",
        home / "Videos",
        home / "Downloads",
        home / "Documents",
        home / "Desktop",
        home / "Música",
        cfg,
        cache,
        data,
    ):
        p.mkdir(parents=True, exist_ok=True)
    # Configure user-dirs.dirs so glib uses the exact fake HOME
    (cfg / "user-dirs.dirs").write_text(
        f'XDG_PICTURES_DIR="{home}/Pictures"\n'
        f'XDG_VIDEOS_DIR="{home}/Videos"\n'
        f'XDG_DOWNLOAD_DIR="{home}/Downloads"\n'
        f'XDG_DOCUMENTS_DIR="{home}/Documents"\n'
        f'XDG_DESKTOP_DIR="{home}/Desktop"\n'
        f'XDG_MUSIC_DIR="{home}/Música"\n'
    )
    env = dict(os.environ)
    env.update(
        HOME=str(home),
        XDG_CONFIG_HOME=str(cfg),
        XDG_CACHE_HOME=str(cache),
        XDG_DATA_HOME=str(data),
        TZ="UTC",
    )
    return home, env


def test_photos(home: Path, env: dict):
    print("\n== 1. photos (dates, EXIF, broken, odd, exclusions, loops, cache, --watch) ==")
    pics = home / "Pictures"

    # 1. Date formats in filename
    for nom in [
        "IMG_20240131_101112.jpg",
        "2024-01-31 10.11.12.png",
        "2024_01_31_10_11_12_screenshot.png",
        "PXL_20240131_101112999.jpg",
        "Screenshot_20240131_101112.png",
        "IMG-20240131-WA0001.jpg",
    ]:
        Image.new("RGB", (64, 48), (120, 80, 200)).save(pics / nom)

    # 2. EXIF rotated (200x100 with Orientation=6 -> must come out w=100, h=200) + timezone + camera
    make_jpeg_with_exif(
        pics / "exif_girada.jpg", 200, 100, orient=6,
        dt_orig="2025:06:15 12:00:00", offset="-05:00", make="FUJIFILM", model="X-T5"
    )
    # EXIF without timezone (local time = UTC in this test)
    make_jpeg_with_exif(
        pics / "exif_local.jpg", 120, 80, orient=1,
        dt_orig="2025:06:15 17:00:00", make="Sony", model="Sony A7"
    )

    # 3. Broken photo (must come out with w=0, h=0)
    (pics / "rota.jpg").write_bytes(b"no es una imagen")

    # 4. Name with spaces, accents, emoji, and newline
    odd = pics / "foto café 🌊\nlínea.png"
    Image.new("RGBA", (80, 60), (200, 50, 90, 180)).save(odd)

    # 5. Screenshot in Screenshots folder
    Image.new("RGB", (100, 100), (10, 20, 30)).save(pics / "Screenshots/normal.png")

    # 6. Video
    make_video(home / "Videos/clip.mp4")

    # 7. Exclusions: hidden, .git, node_modules
    (pics / ".hidden").mkdir()
    Image.new("RGB", (20, 20), (1, 2, 3)).save(pics / ".hidden/x.jpg")
    (pics / "proy").mkdir()
    (pics / "proy/.git").mkdir()
    Image.new("RGB", (20, 20), (1, 2, 3)).save(pics / "proy/x.jpg")
    (pics / "node_modules").mkdir()
    Image.new("RGB", (20, 20), (1, 2, 3)).save(pics / "node_modules/x.jpg")

    # 8. Folder without permission
    sin_perm = pics / "forbidden"
    sin_perm.mkdir()
    Image.new("RGB", (20, 20), (1, 2, 3)).save(sin_perm / "x.jpg")
    os.chmod(sin_perm, 0o000)

    # 9. Symlinks with loop and duplicate
    (pics / "cycle").symlink_to(pics)
    (pics / "duplicado.jpg").symlink_to(pics / "exif_girada.jpg")

    try:
        out = subprocess.check_output([BIN, "library", "photos"], env=env, text=True, timeout=15)
        lines = [json.loads(l) for l in out.splitlines() if l.strip()]
        check("first run (no cache) emits only final=true", len(lines) == 1 and lines[0]["final"] is True, len(lines))
        items = {it["name"]: it for it in lines[-1]["items"]}

        # Verify exclusions and no duplication
        check("excludes .hidden, .git, and node_modules", "x.jpg" not in items, list(items.keys()))
        check("does not repeat file via symlink and survives the loop", "duplicado.jpg" not in items and "exif_girada.jpg" in items)

        # Verify EXIF rotation, timezone, and camera
        eg = items["exif_girada.jpg"]
        el = items["exif_local.jpg"]
        check("EXIF orientation 6 swaps w/h (200x100 -> 100x200)", eg["w"] == 100 and eg["h"] == 200, (eg["w"], eg["h"]))
        check("EXIF with timezone -05:00 equals 17:00 UTC", eg["taken"] == el["taken"], (eg["taken"], el["taken"]))
        check("EXIF clean camera without duplicating make", eg["camera"] == "Fujifilm X-T5" and el["camera"] == "Sony A7", (eg["camera"], el["camera"]))

        # Verify all date formats in filename
        expected_hm = 1706695872000  # 2024-01-31 10:11:12 UTC
        expected_d = 1706659200000   # 2024-01-31 00:00:00 UTC
        dates_ok = all(
            items[n]["taken"] == expected_hm
            for n in [
                "IMG_20240131_101112.jpg",
                "2024-01-31 10.11.12.png",
                "2024_01_31_10_11_12_screenshot.png",
                "PXL_20240131_101112999.jpg",
                "Screenshot_20240131_101112.png",
            ]
        ) and items["IMG-20240131-WA0001.jpg"]["taken"] == expected_d
        check("all date formats in filename match", dates_ok)

        # Verify shot, broken photo, odd name, and video
        check("detects shot by name and by Screenshots folder",
              items["2024_01_31_10_11_12_screenshot.png"]["shot"]
              and items["Screenshot_20240131_101112.png"]["shot"]
              and items["normal.png"]["shot"]
              and not eg["shot"])
        check("broken photo comes out with w=0 and h=0", items["rota.jpg"]["w"] == 0 and items["rota.jpg"]["h"] == 0)
        check("name with spaces, accents, emoji, and newline", odd.name in items)
        vid = items["clip.mp4"]
        check("video has video=true, dimensions, and dur > 0", vid["video"] and vid["w"] == 160 and vid["h"] == 120 and 500 < vid["dur"] < 5000, vid)

        # Verify descending order by taken
        takens = [it["taken"] for it in lines[-1]["items"]]
        check("sorted by taken descending", takens == sorted(takens, reverse=True))

        # Reused cache + invalidation
        out2 = subprocess.check_output([BIN, "library", "photos"], env=env, text=True, timeout=15)
        lines2 = [json.loads(l) for l in out2.splitlines() if l.strip()]
        check("second run emits final=false from cache and then final=true",
              len(lines2) == 2 and lines2[0]["final"] is False and lines2[1]["final"] is True)

        # Invalidate cache by replacing rota.jpg with a real image
        Image.new("RGB", (50, 70), (20, 30, 40)).save(pics / "rota.jpg")
        out3 = subprocess.check_output([BIN, "library", "photos"], env=env, text=True, timeout=15)
        lines3 = [json.loads(l) for l in out3.splitlines() if l.strip()]
        it_broken = {it["name"]: it for it in lines3[-1]["items"]}["rota.jpg"]
        check("cache invalidates when file changes", it_broken["w"] == 50 and it_broken["h"] == 70, it_broken)

        # --watch: added, changed, moved, and deleted
        p = subprocess.Popen([BIN, "library", "photos", "--watch"], env=env, stdout=subprocess.PIPE, text=True)
        assert p.stdout is not None
        # Initial read (false + true)
        _ = json.loads(p.stdout.readline())
        init_true = json.loads(p.stdout.readline())
        n0 = len(init_true["items"])

        fresh = pics / "vig_nuevo.png"
        Image.new("RGB", (32, 32), (9, 9, 9)).save(fresh)
        l_add = json.loads(p.stdout.readline())
        check("--watch detects added file", len(l_add["items"]) == n0 + 1)

        Image.new("RGB", (64, 64), (9, 9, 9)).save(fresh)
        l_mod = json.loads(p.stdout.readline())
        mod_it = {it["name"]: it for it in l_mod["items"]}["vig_nuevo.png"]
        check("--watch detecta archivo cambiado", mod_it["w"] == 64)

        moved = pics / "vig_movido.png"
        fresh.rename(moved)
        l_mov = json.loads(p.stdout.readline())
        mov_names = {it["name"] for it in l_mov["items"]}
        check("--watch detecta archivo movido", "vig_movido.png" in mov_names and "vig_nuevo.png" not in mov_names)

        moved.unlink()
        l_of = json.loads(p.stdout.readline())
        check("--watch detecta archivo borrado", len(l_of["items"]) == n0)

        # a folder that arrives already full, and another inside it
        full = pics / "Viaje" / "Día 1"
        full.mkdir(parents=True)
        for i in range(5):
            Image.new("RGB", (20, 20), (i, 9, 9)).save(full / f"v{i}.png")
        howmany = n0
        while howmany < n0 + 5:
            howmany = len(json.loads(p.stdout.readline())["items"])
        check("--watch sees a new folder with everything inside", howmany == n0 + 5, howmany)

        p.stdout.close()
        p.wait(timeout=5)
        check("--watch exits when stdout closes", p.returncode == 0 or p.returncode == -signal.SIGPIPE)
    finally:
        os.chmod(sin_perm, 0o700)


def test_10_k(tmp: Path, env: dict):
    print("\n== 2. Performance with 10 000 already-seen files (< 300 ms) ==")
    dir10k = tmp / "diezmil"
    dir10k.mkdir()
    # Create 10 000 empty .jpg files (enough to measure walk + cache + JSON)
    for i in range(10_000):
        (dir10k / f"f{i:05d}.jpg").touch()
    # First pass builds cache
    subprocess.run([BIN, "library", "photos", str(dir10k)], env=env, stdout=subprocess.DEVNULL, check=True, timeout=30)
    # Second pass: 10 000 already seen
    t0 = time.perf_counter()
    out = subprocess.check_output([BIN, "library", "photos", str(dir10k)], env=env, text=True, timeout=15)
    ms = (time.perf_counter() - t0) * 1000.0
    lines = [json.loads(l) for l in out.splitlines() if l.strip()]
    count = len(lines[-1]["items"])
    check(f"10 000 already-seen photos in {ms:.1f} ms (< 300 ms, items={count})", count >= 10_000 and ms < 300.0, f"{ms:.1f} ms")


def test_thumbnails(home: Path, env: dict):
    print("\n== 3. thumbnails (EXIF, alpha, video, SVG, broken, cache, LIFO queue + null) ==")
    pics = home / "Pictures"
    svg = pics / "icono.svg"
    svg.write_text('<svg xmlns="http://www.w3.org/2000/svg" width="100" height="100"><circle cx="50" cy="50" r="40" fill="#2fb9b5"/></svg>')
    broken = pics / "rota_mini.jpg"
    broken.write_bytes(b"corrupt")
    big = pics / "grande_exif.jpg"
    make_jpeg_with_exif(big, 1000, 600, orient=6)
    alpha = pics / "foto café 🌊\nlínea.png"
    vid = home / "Videos/clip.mp4"

    p = subprocess.Popen(
        [BIN, "library", "thumbnails"],
        env=env,
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        text=True,
    )
    assert p.stdin and p.stdout

    requested = [str(big), str(alpha), str(svg), str(vid), str(broken)]
    for r in requested:
        p.stdin.write(json.dumps(r) + "\n")
    p.stdin.flush()

    res = {}
    for _ in requested:
        d = json.loads(p.stdout.readline())
        res[d["path"]] = d["thumb"]

    im_g = Image.open(res[str(big)])
    check("EXIF-rotated thumbnail with longest side 512 px (.jpg)",
          res[str(big)].endswith(".jpg") and im_g.size == (307, 512), im_g.size)
    check("thumbnail with alpha preserves transparency (.png) and odd name",
          res[str(alpha)].endswith(".png") and Image.open(res[str(alpha)]).mode == "RGBA")
    check("SVG thumbnail generated with resvg", bool(res[str(svg)]) and Path(res[str(svg)]).is_file())
    check("video thumbnail generated with ffmpeg", bool(res[str(vid)]) and Path(res[str(vid)]).is_file())
    check("broken photo thumbnail returns empty string", res[str(broken)] == "")

    # Second request from cache: immediate
    t0 = time.perf_counter()
    p.stdin.write(json.dumps(str(big)) + "\n")
    p.stdin.flush()
    d2 = json.loads(p.stdout.readline())
    dt = (time.perf_counter() - t0) * 1000.0
    check(f"cached thumbnail responds immediately ({dt:.1f} ms)", d2["thumb"] == res[str(big)] and dt < 50.0)

    # Queue + null: send 40 new paths + null + 1 final path; cleared queue does not block and the final one arrives
    queue_dir = pics / "queue"
    queue_dir.mkdir()
    extras = []
    for i in range(25):
        f = queue_dir / f"c{i}.jpg"
        Image.new("RGB", (600, 400), (i * 9 % 255, 80, 120)).save(f)
        extras.append(str(f))
    final_f = queue_dir / "ultima.jpg"
    Image.new("RGB", (600, 400), (255, 100, 50)).save(final_f)
    for r in extras:
        p.stdin.write(json.dumps(r) + "\n")
    p.stdin.write("null\n")
    p.stdin.write(json.dumps(str(final_f)) + "\n")
    p.stdin.flush()
    p.stdin.close()

    queue_responses = [json.loads(l)["path"] for l in p.stdout.readlines() if l.strip()]
    p.wait(timeout=10)
    check("null clears the thumbnail queue and processes the next one",
          str(final_f) in queue_responses and len(queue_responses) < len(extras) + 1,
          f"procesadas={len(queue_responses)}/{len(extras) + 1}")


def test_music_and_lists(home: Path, env: dict):
    print("\n== 4. musica and playlists (.m3u8, trash, ../ security) ==")
    mus = home / "Música"
    alb1 = mus / "AlbumA"
    alb2 = mus / "WithoutLabels"
    alb1.mkdir(parents=True)
    alb2.mkdir(parents=True)

    cover_emb = home / "tmp_cover.jpg"
    Image.new("RGB", (700, 700), (230, 90, 60)).save(cover_emb)
    p1 = alb1 / "pista1.mp3"
    p2 = alb1 / "pista2.mp3"
    make_mp_3(p1, cover_emb, {"title": "Tema Uno", "artist": "Artista A", "album": "Disco A", "album_artist": "Artista A", "track": "1", "disc": "1", "date": "2024", "genre": "Electronic"})
    make_mp_3(p2, cover_emb, {"title": "Tema Dos", "artist": "Artista A", "album": "Disco A", "album_artist": "Artista A", "track": "2", "disc": "1", "date": "2024", "genre": "Electronic"})

    # No tags + cover.jpg in folder
    Image.new("RGB", (300, 300), (50, 180, 170)).save(alb2 / "cover.jpg")
    p3 = alb2 / "01 - Banda X - Canción Sin Tags.mp3"
    make_mp_3(p3, None, {})

    out = subprocess.check_output([BIN, "library", "music"], env=env, text=True, timeout=15)
    lines = [json.loads(l) for l in out.splitlines() if l.strip()]
    items = {it["name"]: it for it in lines[-1]["items"]}

    i1, i2, i3 = items["pista1.mp3"], items["pista2.mp3"], items[p3.name]
    check("musica reads tags and duration",
          i1["title"] == "Tema Uno" and i1["artist"] == "Artista A" and i1["track"] == 1 and i1["year"] == 2024 and 500 < i1["dur"] < 60000,
          i1)
    check("embedded cover art deduplicated by content (same file in album, <=512px)",
          bool(i1["cover"]) and i1["cover"] == i2["cover"] and max(Image.open(i1["cover"]).size) <= 512,
          (i1["cover"], i2["cover"]))
    check("without tags splits \"01 - Artista - Título\" and uses folder cover.jpg",
          i3["artist"] == "Banda X" and i3["title"] == "Canción Sin Tags" and i3["cover"].endswith("cover.jpg"),
          i3)

    # .m3u8 playlists
    subprocess.run([BIN, "library", "list-save", "Favoritas", str(p1), str(p3), str(mus / "not-found.mp3")], env=env, check=True)
    m3u_txt = (mus / "Listas/Favoritas.m3u8").read_text()
    check("list-save uses relative paths when possible", "../AlbumA/pista1.mp3" in m3u_txt, m3u_txt)

    ls = json.loads(subprocess.check_output([BIN, "library", "lists"], env=env, text=True))
    check("listas returns Favoritas with count=3", len(ls["lists"]) == 1 and ls["lists"][0]["count"] == 3, ls)

    det = json.loads(subprocess.check_output([BIN, "library", "list", "Favoritas"], env=env, text=True))
    check("lista returns existing and missing=1", len(det["items"]) == 2 and det["missing"] == 1, det)

    # Rename without overwriting another
    subprocess.run([BIN, "library", "list-save", "Otra", str(p2)], env=env, check=True)
    r_steps = subprocess.run([BIN, "library", "list-name", "Favoritas", "Otra"], env=env, capture_output=True)
    check("list-name does not overwrite another existing playlist", r_steps.returncode != 0)
    subprocess.run([BIN, "library", "list-name", "Favoritas", "Top"], env=env, check=True)
    check("list-name renombra correctamente", (mus / "Listas/Top.m3u8").is_file() and not (mus / "Listas/Favoritas.m3u8").exists())

    # Delete to trash
    subprocess.run([BIN, "library", "list-delete", "Top"], env=env, check=True)
    trash_files = list((Path(env["XDG_DATA_HOME"]) / "Trash/files").glob("Top.m3u8*"))
    check("list-delete sends to trash", not (mus / "Listas/Top.m3u8").exists() and len(trash_files) == 1)

    # Dangerous names never leave Listas
    for bad in ("../x", "a/b", "..", "."):
        r = subprocess.run([BIN, "library", "list-save", bad, str(p1)], env=env, capture_output=True)
        check(f"list-save rechaza nombre peligroso {bad!r}", r.returncode != 0 and not (mus / "x.m3u8").exists())


def main():
    with tempfile.TemporaryDirectory(prefix="nakar-library-test.") as td:
        tmp = Path(td)
        home, env = env_fake(tmp)
        test_photos(home, env)
        test_10_k(tmp, env)
        test_thumbnails(home, env)
        test_music_and_lists(home, env)
    print(f"\nLibrary result: {ok} passed, {bad} failed")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()

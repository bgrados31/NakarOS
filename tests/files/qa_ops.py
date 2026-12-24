#!/usr/bin/env python3
"""QA of Colección's engine (ops.py): copy / move / clashes / into itself, trash (and a disk without one),
delete, rename and new folder with bad names, extract (good, damaged, password), compress (names that look
like options, several items), duplicate, folder info, drives (escaped mount names), apps / open with, and
odd names everywhere, and "undo" (what each write reports, unmove, untrash). Builds its own data in a
temp folder and removes it. Runs on a private D-Bus with its own XDG_DATA_HOME, so its trash is a temp one
too (before 2026-10-09 the tests left files in her real trash).
Run: python3 tests/arsenal/qa_ops.py"""
import json, os, subprocess, sys, tempfile, shutil, atexit
if os.environ.get("ARSENAL_QA_BUS") != "1":
    data = tempfile.mkdtemp(prefix="arsenal-qa-data-", dir=os.path.expanduser("~/.cache"))
    try:
        # set before the bus starts: the trash daemon (gvfsd) it activates must see the temp data dir too
        r = subprocess.run(["dbus-run-session", "--", sys.executable, os.path.abspath(__file__)], stderr=subprocess.PIPE, text=True,
                           env=dict(os.environ, ARSENAL_QA_BUS="1", XDG_DATA_HOME=data, XDG_CACHE_HOME=data + "/cache"))
        sys.stderr.write("".join(l + "\n" for l in r.stderr.splitlines() if "dbus-daemon" not in l and "fusermount" not in l
                                 and "connection to the bus" not in l))
    finally:
        shutil.rmtree(data, ignore_errors=True)
    sys.exit(r.returncode)
OPS = os.environ.get("ARSENAL_OPS", os.path.expanduser("~/.config/quickshell/valorant-arsenal/ops.py"))
WORK = tempfile.mkdtemp(prefix="arsenal-qa-", dir=os.path.expanduser("~/.cache"))   # a disk with a trash
atexit.register(shutil.rmtree, WORK, True)
os.chdir(WORK)
fails = []


def call(*a, cwd="/"):
    r = subprocess.run(([os.environ["NAKAR"], "files"] if "NAKAR" in os.environ else ["python3", "-I", OPS]) + list(a), capture_output=True, text=True, cwd=cwd, timeout=60)
    lines = [l for l in r.stdout.splitlines() if l.strip()]
    try:
        return json.loads(lines[-1])
    except (IndexError, ValueError):
        return {"ok": False, "msg": "no JSON: " + (r.stdout + r.stderr)[-300:]}


def check(name, cond, info=""):
    print(("OK  " if cond else "FAIL") + "  " + name + ("" if cond else "  → " + str(info)[:300]))
    if not cond:
        fails.append(name)


def mk(path, text="hola\n"):
    os.makedirs(os.path.dirname(path) or ".", exist_ok=True)
    with open(path, "w") as f:
        f.write(text)


ODD = ["a b.txt", "ñandú canción.txt", "#hash.txt", "100% real.txt", "-x script.txt", "--help", ".hidden",
       "comilla's \"doble\".txt", "emoji 🎮.txt", "doble.tar.gz"]
for n in ODD:
    mk("src/" + n)
mk("src/folder/dentro.txt")
os.makedirs("dst")

# copy / move / clashes
r = call("copy", WORK + "/dst", *[WORK + "/src/" + n for n in ODD])
check("copiar nombres raros", r["ok"] and all(os.path.exists("dst/" + n) for n in ODD), r)
r = call("copy", WORK + "/dst", WORK + "/src/a b.txt")
check("copy clash → \"(copy)\"", r["ok"] and os.path.exists("dst/a b (copia).txt"), r)
r = call("copy", WORK + "/dst", WORK + "/src/doble.tar.gz")
check("clash with .tar.gz → \"doble (copy).tar.gz\"", os.path.exists("dst/doble (copia).tar.gz"), os.listdir("dst"))
r = call("copy", WORK + "/src/folder", WORK + "/src/folder")
check("copy folder into itself: blocked", not r["ok"] and "sí misma" in r["msg"], r)
r = call("move", WORK + "/src", WORK + "/src/a b.txt")
check("move to the same folder: does nothing", r["ok"] and os.path.exists("src/a b.txt"), r)
r = call("move", WORK + "/dst", WORK + "/src/folder")
check("mover carpeta", r["ok"] and os.path.isdir("dst/folder") and not os.path.exists("src/folder"), r)
r = call("copy", WORK + "/not-found", WORK + "/src/a b.txt")
check("destino inexistente: error claro", not r["ok"] and "destination" in r["msg"], r)
r = call("copy", WORK + "/dst", WORK + "/src/not-found.txt")
check("missing source: error, does not hang", not r["ok"], r)

# rename / mkdir with bad names
mk("ren/uno.txt"); mk("ren/dos.txt")
for bad in ["", "   ", "a/b", ".", ".."]:
    r = call("rename", WORK + "/ren/uno.txt", bad)
    check(f"renombrar a {bad!r}: rechazado", not r["ok"] and os.path.exists("ren/uno.txt"), r)
r = call("rename", WORK + "/ren/uno.txt", "dos.txt")
check("rename over existing item: rejected", not r["ok"] and open("ren/dos.txt").read() == "hola\n", r)
r = call("rename", WORK + "/ren/uno.txt", "  tres ñ.txt  ")
check("renombrar (recorta espacios)", r["ok"] and os.path.exists("ren/tres ñ.txt"), r)
r = call("mkdir", WORK + "/ren")
r2 = call("mkdir", WORK + "/ren")
check("new unnamed folder ×2 → \"New folder 2\"", r["ok"] and r2["ok"] and os.path.isdir("ren/Nueva carpeta 2"), (r, r2))
for bad in ["a/b", ".", ".."]:
    r = call("mkdir", WORK + "/ren", bad)
    check(f"new folder {bad!r}: rejected with Spanish message", not r["ok"] and r["msg"] and "Errno" not in r["msg"], r)
r = call("mkdir", WORK + "/ren", "-rf")
check("new folder \"-rf\" (looks like an option)", r["ok"] and os.path.isdir("ren/-rf"), r)

# duplicate
r = call("duplicate", WORK + "/ren/dos.txt", WORK + "/ren/-rf")
check("duplicate file and folder", r["ok"] and os.path.exists("ren/dos (copia).txt") and os.path.isdir("ren/-rf (copia)"), r)

# compress: names that look like options, several items, a single one
mk("zipme/-x guion.txt"); mk("zipme/--help"); mk("zipme/normal.txt")
r = call("compress", WORK + "/zipme", WORK + "/zipme/-x script.txt", WORK + "/zipme/--help", WORK + "/zipme/normal.txt")
ok = r["ok"] and os.path.exists("zipme/Archivo.zip")
names = subprocess.run(["bsdtar", "-tf", "zipme/Archivo.zip"], capture_output=True, text=True).stdout.split() if ok else []
check("compress names that look like options", ok and len([n for n in names if n.endswith(("script.txt", "help", "normal.txt"))]) == 3, (r, names))
r = call("compress", WORK + "/zipme", WORK + "/zipme/normal.txt")
check("compress one → \"normal.zip\"", r["ok"] and os.path.exists("zipme/normal.zip"), r)

# extract: good (here / folder), damaged, password
os.makedirs("ex")
subprocess.run(["bsdtar", "-a", "-cf", WORK + "/ex/bueno.zip", "-C", WORK + "/src", "a b.txt", "#hash.txt"], check=True)
subprocess.run(["bsdtar", "-a", "-cf", WORK + "/ex/uno.zip", "-C", WORK + "/src", "a b.txt"], check=True)
r = call("extract", WORK + "/ex/bueno.zip", "folder")
check("extract into folder", r["ok"] and os.path.exists("ex/bueno/a b.txt"), r)
r = call("extract", WORK + "/ex/bueno.zip", "here")
check("extract here with 2 items → own folder (like Nautilus)", r["ok"] and os.path.isdir(r.get("path", "")), r)
r = call("extract", WORK + "/ex/uno.zip", "here")
check("extract here with 1 item → loose (with \"(copy)\" on clash)", r["ok"] and os.path.isfile(r.get("path", "")), r)
mk("ex/roto.zip", "esto no es un zip")
r = call("extract", WORK + "/ex/roto.zip", "folder")
check("damaged zip: error and no leftovers", not r["ok"] and not any(n.startswith(".broken") for n in os.listdir("ex")), (r, os.listdir("ex")))
if shutil.which("7z"):
    subprocess.run(["7z", "a", "-p", "-mhe=on", WORK + "/ex/pw.7z", WORK + "/src/a b.txt"], input=b"key\nclave\n", capture_output=True, check=True)
    r = call("extract", WORK + "/ex/pw.7z", "folder")
    check("with password: does not hang and says to use Packages", not r["ok"] and "contraseña" in r["msg"].lower(), r)

# trash / restore / delete (and a disk without a trash: /dev/shm or /tmp)
mk("tr/se va.txt")
r = call("trash", WORK + "/tr/se va.txt")
check("to the trash", r["ok"] and not os.path.exists("tr/se va.txt"), r)
shm = tempfile.mkdtemp(dir="/dev/shm" if os.path.isdir("/dev/shm") else "/tmp")
atexit.register(shutil.rmtree, shm, True)
mk(shm + "/sin papelera.txt")
r = call("trash", shm + "/sin papelera.txt")
check("disk without trash: reports it (nosupport) and does not delete", not r["ok"] and r.get("nosupport") and os.path.exists(shm + "/sin papelera.txt"), r)
r = call("delete", shm + "/sin papelera.txt")
check("borrar definitivamente", r["ok"] and not os.path.exists(shm + "/sin papelera.txt"), r)

# info / isdir / drives / apps
r = call("info", WORK + "/src")
check("folder size", r["ok"] and r["count"] >= len(ODD), r)
r = call("isdir", "~")
check("isdir ~", r["ok"] and r["path"] == os.path.expanduser("~"), r)
r = call("isdir", "dst", WORK)
check("isdir relative to the open folder", r["ok"] and r["path"] == WORK + "/dst", r)
r = call("isdir", WORK + "/src/a b.txt")
check("isdir of a file: not a folder, but reports it is a file", not r["ok"] and r.get("file"), r)
r = call("drives")
check("drives: Home and System", r["ok"] and [d["label"] for d in r["drives"]][:2] == ["Inicio", "Sistema"], r)
sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(OPS))
import importlib.util
spec = importlib.util.spec_from_file_location("ops", OPS); ops = importlib.util.module_from_spec(spec); spec.loader.exec_module(ops)
if hasattr(ops, "unescape_mount"):
    check("USB name with accents in /proc/mounts", ops.unescape_mount("/run/media/t/M\\303\\272sica\\040USB") == "/run/media/t/Música USB",
          ops.unescape_mount("/run/media/t/M\\303\\272sica\\040USB"))
else:
    check("USB name with accents in /proc/mounts", False, "falta unescape_mount")
r = call("apps", WORK + "/src/a b.txt")
check("open with: lists apps for .txt", r["ok"] and len(r["apps"]) > 0, r)
r = call("access", WORK + "/src")
check("access: carpeta legible", r.get("ok") and r.get("readable"), r)
os.makedirs("cerrada"); os.chmod("cerrada", 0)
r = call("access", WORK + "/cerrada")
os.chmod("cerrada", 0o755)
check("access: folder without permission", r.get("ok") and r.get("exists") and not r.get("readable"), r)
r = call("access", WORK + "/borrada/sub")
check("access: deleted folder → highest existing parent", r.get("ok") and not r.get("exists") and r.get("parent") == WORK, r)

# "undo": each write says what it did, and the inverse ops put it back
os.makedirs("un/a"); os.makedirs("un/b"); mk("un/a/uno.txt"); mk("un/a/ñandú 100%.txt")
r = call("copy", WORK + "/un/b", WORK + "/un/a/uno.txt")
check("copy reports what it created", r.get("made") == [WORK + "/un/b/uno.txt"], r)
r = call("copy", WORK + "/un/b", WORK + "/un/a/uno.txt")
check("… also on clash (\"(copy)\")", r.get("made") == [WORK + "/un/b/uno (copia).txt"], r)
r = call("move", WORK + "/un/b", WORK + "/un/a/ñandú 100%.txt")
check("move reports where from and to", r.get("pairs") == [[WORK + "/un/b/ñandú 100%.txt", WORK + "/un/a/ñandú 100%.txt"]], r)
r = call("unmove", *r["pairs"][0])
check("undo move: returns to its place", r["ok"] and os.path.exists("un/a/ñandú 100%.txt") and not os.path.exists("un/b/ñandú 100%.txt"), r)
r = call("unmove", WORK + "/un/b/missing.txt", WORK + "/un/a/missing.txt")
check("undo move of missing item: reports it", not r["ok"] and "ya no está" in r["msg"], r)
r = call("unmove", WORK + "/un/b/uno.txt", WORK + "/un/a/uno.txt")
check("undo move with destination occupied: does not overwrite", not r["ok"] and "ya hay otro" in r["msg"] and os.path.exists("un/b/uno.txt"), r)
r = call("unmove", WORK + "/un/b/uno.txt")
check("unmove with incomplete pairs: error", not r["ok"], r)
os.makedirs("un/c"); mk("un/c/x.txt")
r = call("move", WORK + "/un/b", WORK + "/un/c")
r2 = call("unmove", WORK + "/un/b/c", WORK + "/gone/c")
check("undo move if its folder no longer exists: reports it", not r2["ok"] and "folder" in r2["msg"], r2)
r = call("unmove", *r["pairs"][0])
check("undo move of a folder", r["ok"] and os.path.isfile("un/c/x.txt"), r)
r = call("duplicate", WORK + "/un/a/uno.txt")
check("duplicate reports what it created", r.get("made") == [WORK + "/un/a/uno (copia).txt"], r)
mk("un/a/se va 2.txt", "two\n"); mk("un/a/también.txt")
r = call("trash", WORK + "/un/a/se va 2.txt", WORK + "/un/a/también.txt")
check("trash reports what it sent", r["ok"] and r.get("trashed") == [WORK + "/un/a/se va 2.txt", WORK + "/un/a/también.txt"], r)
r = call("untrash", WORK + "/un/a/se va 2.txt", WORK + "/un/a/también.txt")
check("undo trash: returns to its place", r["ok"] and open("un/a/se va 2.txt").read() == "two\n" and os.path.exists("un/a/también.txt"), r)
mk("un/a/barra\\ 🎮 \"x\".txt")
r = call("trash", WORK + "/un/a/barra\\ 🎮 \"x\".txt"); r = call("untrash", WORK + "/un/a/barra\\ 🎮 \"x\".txt")
check("undo trash with \\, emoji, and quotes in name", r["ok"] and os.path.exists("un/a/barra\\ 🎮 \"x\".txt"), r)
mk("un/a/dos veces.txt", "first\n"); call("trash", WORK + "/un/a/dos veces.txt")
import time; time.sleep(1.1)
mk("un/a/dos veces.txt", "segunda\n"); call("trash", WORK + "/un/a/dos veces.txt")
r = call("untrash", WORK + "/un/a/dos veces.txt")
check("in trash twice: restores the newest", r["ok"] and open("un/a/dos veces.txt").read() == "segunda\n", r)
r = call("untrash", WORK + "/un/a/dos veces.txt")
check("undo trash with destination occupied: does not overwrite", not r["ok"] and "ya hay otro" in r["msg"], r)
r = call("untrash", WORK + "/un/a/nunca.txt")
check("undo trash of missing item: reports it", not r["ok"] and "ya no está" in r["msg"], r)
# "quick look": peek
os.makedirs("pk/dir"); mk("pk/dir/a"); mk("pk/dir/.b"); mk("pk/texto ñ.txt", "hola ñandú\n"); mk("pk/vacio.txt", "")
open("pk/grande.log", "w").write("x" * 100000); open("pk/bin.dat", "wb").write(b"\x00\x01" * 50)
from PIL import Image
Image.new("RGB", (200, 260), "white").save(WORK + "/pk/doc #1.pdf", save_all=True, append_images=[Image.new("RGB", (200, 260), "white")] * 2)
subprocess.run(["bsdtar", "-a", "-cf", WORK + "/pk/c.zip", "-C", WORK + "/pk", "dir"])
r = call("peek", WORK + "/pk/dir", "dir"); check("peek folder: count and hidden", r.get("kind") == "dir" and r["count"] == 2 and r["hidden"] == 1, r)
r = call("peek", WORK + "/pk/texto ñ.txt", "doc"); check("peek text (with ñ)", r.get("kind") == "text" and r["text"] == "hola ñandú\n" and not r["truncated"], r)
r = call("peek", WORK + "/pk/vacio.txt", "doc"); check("peek empty", r.get("kind") == "text" and r["text"] == "", r)
r = call("peek", WORK + "/pk/grande.log", "doc"); check("peek large: 64 KB and truncated", r.get("kind") == "text" and len(r["text"]) == 65536 and r["truncated"], len(r.get("text", "")))
r = call("peek", WORK + "/pk/bin.dat", "other"); check("peek binario: none", r.get("kind") == "none", r)
r = call("peek", WORK + "/pk/doc #1.pdf", "doc"); check("peek PDF: first page and 3 pages", r.get("kind") == "pdf" and r["pages"] == 3 and os.path.isfile(r["image"]), r)
r2 = call("peek", WORK + "/pk/doc #1.pdf", "doc"); check("peek PDF: second time, from cache", r2.get("image") == r.get("image"), r2)
mk("pk/falso.pdf", "no soy un pdf"); r = call("peek", WORK + "/pk/falso.pdf", "doc"); check("peek PDF roto: error claro", not r["ok"] and "PDF" in r["msg"], r)
r = call("peek", WORK + "/pk/c.zip", "archive"); check("peek archive: what it contains", r.get("kind") == "archive" and r["count"] >= 3, r)
r = call("peek", WORK + "/src/../not-found", "doc"); check("peek of missing item: error", not r["ok"], r)
subprocess.run(["7z", "a", "-p", "-mhe=on", WORK + "/pk/s.7z", WORK + "/pk/vacio.txt"], input=b"key\nclave\n", capture_output=True)
r = call("peek", WORK + "/pk/s.7z", "archive"); check("peek 7z with encrypted names: reports it", r.get("locked"), r)

# a drop ("auto"): moves on the same disk, copies to another (/dev/shm is another)
os.makedirs("au/dst"); mk("au/uno.txt"); mk("au/dos.txt")
r = call("auto", WORK + "/au/dst", WORK + "/au/uno.txt")
check("drop on same disk: moves", r["ok"] and r["pairs"] and not r["made"] and os.path.exists("au/dst/uno.txt") and not os.path.exists("au/uno.txt"), r)
shm2 = tempfile.mkdtemp(dir="/dev/shm" if os.path.isdir("/dev/shm") else "/tmp"); atexit.register(shutil.rmtree, shm2, True)
r = call("auto", shm2, WORK + "/au/dos.txt")
check("drop on another disk: copies (original stays)", r["ok"] and r["made"] and not r["pairs"] and os.path.exists("au/dos.txt") and os.path.exists(shm2 + "/dos.txt"), r)
mk(shm2 + "/de fuera.txt"); mk("au/tres.txt")
r = call("auto", WORK + "/au/dst", shm2 + "/de fuera.txt", WORK + "/au/tres.txt")
check("drop from two disks at once: one copies and one moves", r["ok"] and len(r["made"]) == 1 and len(r["pairs"]) == 1 and "moved" in r["msg"] and "copied" in r["msg"], r)

# broken links, which Qt's model leaves out
os.makedirs("br"); os.symlink("/no/existe", WORK + "/br/roto ñ"); os.symlink(WORK + "/br", WORK + "/br/bueno"); mk("br/normal.txt")
r = call("broken", WORK + "/br"); check("broken: only broken ones, with their target", [(i["name"], i["target"]) for i in r["items"]] == [("roto ñ", "/no/existe")], r)
r = call("broken", WORK + "/not-found"); check("broken of a missing folder: empty", r["ok"] and r["items"] == [], r)

# "Properties": props and chmod
mk("pr/uno ñ.txt"); os.chmod("pr/uno ñ.txt", 0o644); os.symlink("/no/existe", WORK + "/pr/roto")
r = call("props", WORK + "/pr/uno ñ.txt")
check("props: owner, permissions, type, dates", r["ok"] and r["mode"] == 0o644 and r["canChmod"] and r["ctype"] == "text/plain" and r["mtime"] > 0 and r["owner"], r)
r = call("chmod", WORK + "/pr/uno ñ.txt", "750"); check("chmod 750", r["ok"] and r["mode"] == 0o750 and (os.stat("pr/uno ñ.txt").st_mode & 0o777) == 0o750, r)
r = call("chmod", WORK + "/pr/uno ñ.txt", "9z"); check("chmod with odd mode: error, does not touch", not r["ok"] and (os.stat("pr/uno ñ.txt").st_mode & 0o777) == 0o750, r)
r = call("props", WORK + "/pr/roto"); check("props of broken link: where it points, without changing permissions", r["ok"] and r["link"] and r["broken"] and r["target"] == "/no/existe" and not r["canChmod"], r)
r = call("props", os.environ["QA_ROOT_FILE"]); check("props of another user: cannot change", r["ok"] and not r["canChmod"] and r["owner"] == __import__("pwd").getpwuid(os.stat(os.environ["QA_ROOT_FILE"]).st_uid).pw_name, r)
r = call("chmod", os.environ["QA_ROOT_FILE"], "777"); check("chmod of another user: error, without touching it", not r["ok"] and (os.stat(os.environ["QA_ROOT_FILE"]).st_mode & 0o777) != 0o777, r)
r = call("props", WORK + "/pr/not-found"); check("props of missing item: error", not r["ok"], r)

# the search in subfolders: find
os.makedirs("fd/a/b/c"); os.makedirs("fd/.hidden"); os.makedirs("fd/node_modules/x")
mk("fd/Canción.txt"); mk("fd/a/canción 2.txt"); mk("fd/a/b/c/CANCION 3.txt"); mk("fd/.hidden/cancion 4.txt"); mk("fd/node_modules/x/cancion 5.txt")
os.symlink(WORK + "/fd/a", WORK + "/fd/enlace")
r = call("find", WORK + "/fd", "canción")
names = [os.path.basename(i["path"]) for i in r.get("items", [])]
check("find: accent- and case-insensitive, subfolders only, nearest first", names == ["canción 2.txt", "CANCION 3.txt"], names)
check("find: skips links, hidden, and node_modules", not r.get("more"), r)
r = call("find", WORK + "/fd", "cancion", "1")
check("find with hidden: also includes the hidden folder", "cancion 4.txt" in [os.path.basename(i["path"]) for i in r["items"]], r)
r = call("find", WORK + "/fd", "b")
check("find: also folders, marked as such", any(i["path"].endswith("/a/b") and i["dir"] for i in r["items"]), r)
os.makedirs("fd/muchos")
for i in range(400):
    open(f"fd/muchos/x{i}.txt", "w").close()
os.makedirs("fd/muchos/sub"); mk("fd/muchos/sub/x-final.txt")
r = call("find", WORK + "/fd", "x")
check("find: at most 300 and warns there are more", len(r["items"]) == 300 and r["more"], (len(r.get("items", [])), r.get("more")))
r = call("find", WORK + "/not-found", "x"); check("find in a missing folder: empty, no error", r["ok"] and r["items"] == [], r)

real = os.path.expanduser("~/.local/share/Trash/info")
check("QA does not touch the real trash", not any(WORK in open(os.path.join(real, f), errors="replace").read()
                                                 for f in (os.listdir(real) if os.path.isdir(real) else [])), "leftovers remain")

print(f"\n{len(fails)} fallos" if fails else "\ntodo OK")
sys.exit(1 if fails else 0)

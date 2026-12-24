# Isolated environment for Store UI tests: fake flatpak and nix, local sample catalog,
# a system program ("Comes with NakarOS") and local files in Downloads. Never touches the real computer.
mkdir -p "$HOME/bin" "$HOME/Descargas" "$HOME/sys-apps" "$HOME/.local/share/flatpak"
cp -a "$F/descargas/"* "$HOME/Descargas/"

cat >"$HOME/sys-apps/org.nakar.gallery.desktop" <<'D'
[Desktop Entry]
Type=Application
Name=Galería
Comment=Tus photos y vídeos en NakarOS
Exec=nakar app gallery
Icon=image-x-generic
Categories=Graphics;
D

export FAKE_STATE="$HOME/fake-flatpak.json"
export FAKE_NIX_STATE="$HOME/fake-nix.json"
cat >"$FAKE_STATE" <<'J'
{
  "installed": {
    "org.gimp.GIMP": {"name": "GIMP", "version": "3.0.0", "origin": "flathub", "installation": "user", "size": "240,5 MB"},
    "org.videolan.VLC": {"name": "VLC", "version": "3.0.21", "origin": "flathub", "installation": "user", "size": "118,0 MB"}
  },
  "updates": {
    "org.gimp.GIMP": {"version": "3.0.4", "download": "52,4 MB", "origin": "flathub"}
  },
  "remotes": {
    "flathub": {"title": "Flathub", "url": "https://dl.flathub.org/repo/", "disabled": false}
  },
  "overrides": {},
  "perms": {
    "org.gimp.GIMP": "[Context]\nshared=network;ipc;\nsockets=wayland;fallback-x11;pulseaudio;\ndevices=dri;\nfilesystems=home;xdg-download:ro;\n"
  },
  "log": [],
  "delay": 0.04
}
J

cat >"$FAKE_NIX_STATE" <<'J'
{
  "elements": {
    "ripgrep": {"active": true, "attrPath": "legacyPackages.x86_64-linux.ripgrep", "storePaths": ["/nix/store/00000000000000000000000000000000-ripgrep-14.1.1"]}
  },
  "log": []
}
J

cat >"$HOME/bin/flatpak" <<'PY'
#!/usr/bin/env python3
import fcntl, json, os, sys, time
from pathlib import Path
STATE = Path(os.environ["FAKE_STATE"])
LOCK = Path(os.environ["FAKE_STATE"] + ".lock")
def locked(fn):
    with open(LOCK, "w") as lf:
        fcntl.flock(lf, fcntl.LOCK_EX)
        return fn()
def load():
    return locked(lambda: json.loads(STATE.read_text()))
def save(d):
    def _w():
        t = STATE.with_suffix(f".tmp.{os.getpid()}")
        t.write_text(json.dumps(d)); os.replace(t, STATE)
    locked(_w)

args = sys.argv[1:]
st = load()
if not args or args[0] == "--version": print("Flatpak 1.18.6-fake"); sys.exit(0)
cmd, rest = args[0], args[1:]
if cmd == "remotes":
    if "--system" not in rest:
        for n, i in st["remotes"].items():
            print(f"{n}\t{i.get('title', n)}\t{i.get('url', '')}\t{'disabled' if i.get('disabled') else 'user'}")
elif cmd == "remote-add":
    pos = [a for a in rest if not a.startswith("-")]
    if len(pos) >= 2: st["remotes"][pos[0]] = {"title": pos[0], "url": pos[1], "disabled": False}; save(st)
elif cmd == "remote-delete":
    pos = [a for a in rest if not a.startswith("-")]
    if pos: st["remotes"].pop(pos[0], None); save(st)
elif cmd == "remote-modify":
    pos = [a for a in rest if not a.startswith("-")]
    if pos and pos[0] in st["remotes"]:
        if "--disable" in rest: st["remotes"][pos[0]]["disabled"] = True
        if "--enable" in rest: st["remotes"][pos[0]]["disabled"] = False
        save(st)
elif cmd == "list":
    for aid, i in st["installed"].items():
        print(f"{aid}\t{i['name']}\t{i['version']}\tstable\t{i['origin']}\t{i['installation']}\t{i['size']}")
elif cmd == "remote-ls" and "--updates" in rest:
    for aid, u in st["updates"].items():
        if aid in st["installed"]: print(f"{aid}\t{u['version']}\t{u['download']}\t{u['origin']}")
elif cmd == "remote-info" and "--log" in rest:
    print("Commit: abcdef1234567890abcdef1234567890abcdef12\nSubject: Versión 3.0.4\nDate: 2026-12-10 12:00:00 +0000\n")
    print("Commit: 1111222233334444555566667777888899990000\nSubject: Versión anterior 3.0.0\nDate: 2026-11-01 09:30:00 +0000")
elif cmd == "info" and "--show-permissions" in rest:
    print(st["perms"].get(rest[-1], "[Context]\nshared=network;\nsockets=wayland;pulseaudio;\ndevices=dri;\n"))
elif cmd == "override":
    aid = rest[-1]
    if "--show" in rest:
        ov = st["overrides"].get(aid, [])
        if ov:
            print("[Context]")
            fss = [x.split("=",1)[1] for x in ov if x.startswith("--filesystem=")] + ["!" + x.split("=",1)[1] for x in ov if x.startswith("--nofilesystem=")]
            sh = [x.split("=",1)[1] for x in ov if x.startswith("--share=")] + ["!" + x.split("=",1)[1] for x in ov if x.startswith("--unshare=")]
            if sh: print("shared=" + ";".join(sh) + ";")
            if fss: print("filesystems=" + ";".join(fss) + ";")
    elif "--reset" in rest:
        st["overrides"].pop(aid, None); save(st)
    else:
        st["overrides"].setdefault(aid, []).extend([a for a in rest if a.startswith("--") and a != "--user"]); save(st)
elif cmd in ("install", "update", "uninstall", "repair"):
    d = float(st.get("delay", 0.04))
    for p, spd in [(25, "6.4 MB/s"), (70, "9.1 MB/s"), (100, "9.5 MB/s")]:
        print(f"Downloading {p}% ({spd}, 00:03)", flush=True); time.sleep(d)
    pos = [a for a in rest if not a.startswith("-")]
    if cmd == "install" and pos:
        aid = pos[-1]
        st["installed"][aid] = {"name": aid.split(".")[-1], "version": "1.0", "origin": "flathub", "installation": "user", "size": "92,0 MB"}
    elif cmd == "uninstall" and pos:
        st["installed"].pop(pos[-1], None); st["updates"].pop(pos[-1], None)
    elif cmd == "update":
        if pos and pos[-1] in st["updates"]:
            st["installed"][pos[-1]]["version"] = st["updates"].pop(pos[-1])["version"]
        elif not pos:
            for k, u in list(st["updates"].items()):
                if k in st["installed"]: st["installed"][k]["version"] = u["version"]; st["updates"].pop(k, None)
    save(st)
PY
chmod +x "$HOME/bin/flatpak"

cat >"$HOME/bin/nix" <<'PY'
#!/usr/bin/env python3
import json, os, sys
from pathlib import Path
STATE = Path(os.environ["FAKE_NIX_STATE"])
st = json.loads(STATE.read_text())
args = sys.argv[1:]
if not args or args[0] == "--version": print("nix 2.26-fake"); sys.exit(0)
if args[:2] == ["profile", "list"]: print(json.dumps({"elements": st["elements"]})); sys.exit(0)
if args[:2] == ["profile", "install"]:
    attr = [a for a in args[2:] if not a.startswith("-")][-1].split("#")[-1]
    if attr == "unrar" and os.environ.get("NIXPKGS_ALLOW_UNFREE") != "1":
        sys.stderr.write("error: unfree\n"); sys.exit(1)
    st["elements"][attr] = {"active": True, "attrPath": f"legacyPackages.x86_64-linux.{attr}", "storePaths": [f"/nix/store/000-{attr}-1.0"]}
    STATE.write_text(json.dumps(st))
elif args[:2] == ["profile", "remove"]:
    st["elements"].pop(args[-1], None); STATE.write_text(json.dumps(st))
PY
chmod +x "$HOME/bin/nix"

export PATH="$HOME/bin:$PATH"
export FLATPAK_USER_DIR="$HOME/.local/share/flatpak"
export NAKAR_STORE_APPSTREAM="$F/appstream.xml.gz"
export NAKAR_STORE_OFFLINE=1
export NAKAR_STORE_WITHOUT_SYSTEM=1
export NAKAR_STORE_SYSTEM_APPS="$HOME/sys-apps"
export NAKAR_STORE_AC=1
export NAKAR_STORE_METERED=0
ESC=1 ENTER=28 RIGHT=106 LEFT=105

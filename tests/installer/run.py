#!/usr/bin/env python3
"""Installs NakarOS on pretend computers and starts them afterwards. Usage: run.py LIVE OUTPUT CASE…   (see run.sh)
  look       what the installer sees on each kind of disk, and what it refuses
  beside     next to Windows, which keeps its files
  erase      the whole disk, encrypted
  replace    in place of Windows, keeping the other partitions, from the screens, with the keyboard and the mouse
  other      in place of another Linux that has its own start-up, with Windows on the same disk, which is not touched
  own        the disk shared out by hand: Windows leaves, its neighbours stay, and the system, the files, the reserve and /data have
             each their space, in every format
  tight      in the least room it accepts, 20 GB, and what is left of it
  old        the whole disk of a computer without UEFI
  update     what is installed learns of a newer version, puts it on without compiling anything, and goes back. It needs
             internet and RELEASE, the folder of an invented version (tests/versions/invented.sh)"""
import json, os, subprocess, sys, time
from computer import Computer, tool

G = 1 << 30
ANA = {"name": "Ana Ñandú", "user": "ana", "password": "clave-9", "zone": "America/Lima", "locale": "es_PE.UTF-8", "formats": "es_PE.UTF-8", "layout": "latam", "variant": "", "enter": False}
live, output, cases = sys.argv[1], os.path.abspath(sys.argv[2]), sys.argv[3:]
bad = 0
NAKAR = os.environ.get("ENGINE", "/run/current-system/sw/bin/nakar")      # another one from the store: to try a change without building the disc again


def check(name, ok, more=""):
    global bad; bad += not ok
    print(f"  {'✔' if ok else '✘'} {name}" + (f" — {more}" if not ok and more else ""), flush=True)


def blank(path, size=60):
    subprocess.run([tool("qemu-utils", "bin/qemu-img"), "create", "-q", "-f", "qcow2", path, f"{size}G"], check=True)


# A disk as Windows leaves it: boot, reserved, Windows with files, and recovery at the end
WINDOWS = """set -e
printf 'label: gpt\\nsize=100MiB, type=C12A7328-F81F-11D2-BA4B-00A0C93EC93B, name="EFI system partition"\\nsize=16MiB, type=E3C9E316-0B5C-4DB8-817D-F92DF00215AE\\nsize=%s, type=EBD0A0A2-B9E5-4433-87C0-68B6B72699C7, name="Basic data partition"\\nsize=900MiB, type=DE94BBA4-06D1-4D40-A16A-BFD50179D6AC\\n%s' | sfdisk -q /dev/vdb
udevadm settle; mkfs.fat -F32 /dev/vdb1 >/dev/null; mkntfs -Q -q -L Windows /dev/vdb3; mkntfs -Q -q -L Recovery /dev/vdb4
mkdir -p /tmp/w; ntfs-3g /dev/vdb3 /tmp/w; mkdir -p /tmp/w/Windows/System32/config /tmp/w/Users/Eva
head -c 200M /dev/urandom >/tmp/w/Users/Eva/fotos.bin; echo SYSTEM >/tmp/w/Windows/System32/config/SYSTEM; (cd /tmp/w && sha256sum Users/Eva/fotos.bin) >/root/sum; cat /root/sum
umount /tmp/w; mount /dev/vdb1 /tmp/w; mkdir -p /tmp/w/EFI/Microsoft/Boot /tmp/w/EFI/Boot; cp /run/current-system/sw/lib/systemd/boot/efi/systemd-bootx64.efi /tmp/w/EFI/Microsoft/Boot/bootmgfw.efi; cp /tmp/w/EFI/Microsoft/Boot/bootmgfw.efi /tmp/w/EFI/Boot/bootx64.efi; echo BCD >/tmp/w/EFI/Microsoft/Boot/BCD; umount /tmp/w; udevadm trigger --settle /dev/vdb*"""


def disks(pc): return json.loads(pc.says(f"{NAKAR} installer disks", 90))["disks"]


def install(pc, disk, person=ANA, programs=(), **choice):
    """Runs the engine the way the screens do, following its progress, and returns how it ended."""
    answers = json.dumps({"disk": {"disk": disk["path"], "seal": disk["seal"], **choice}, "person": person, "programs": list(programs)})
    t = time.monotonic()
    pc.says(f"cat >/run/answers.json <<'X'\n{answers}\nX\n(systemd-run --quiet --collect --unit=installing -p StandardInput=file:/run/answers.json {NAKAR} installer install) 2>&1")
    seen, last = [], 0
    while True:
        time.sleep(2); code, said = pc.tries("cat /run/nakar/installer.json")
        if code: continue
        v = json.loads(said)
        if v["done"] < last: check("the progress never goes back", False, f"{last} → {v['done']}")
        last = v["done"]
        if not seen or seen[-1][0] != v["stage"]: seen.append((v["stage"], round(time.monotonic() - t), v["done"]))
        if v["state"] != "working" or time.monotonic() - t > 900: break
    print("    " + " · ".join(f"{s} {at}s {d:.0%}" for s, at, d in seen) + f" · {v['state']} at {time.monotonic() - t:.0f} s")
    with open(f"{pc.folder}/install.log", "w") as f: f.write(pc.tries("cat /run/nakar/installer.log")[1])
    if v["state"] != "done": print("    " + str(v.get("detail", ""))[-1500:])
    check("it installs", v["state"] == "done", v.get("error", "")); return v


class Screens:
    """The installer as it opens on the disc, moved with the keyboard; it is only asked how it is."""

    def __init__(self, pc):
        self.pc = pc; pc.until("pgrep -u nixos -f apps/installer", 90); self.until("disks", 1, 60); time.sleep(2)

    def call(self, *words):
        return self.pc.says("P=$(pgrep -u nixos -f apps/installer | tail -1); E=$(tr '\\0' '\\n' </proc/$P/environ | grep -E '^(XDG_RUNTIME_DIR|WAYLAND_DISPLAY|HOME)='); "
            f"su nixos -s /bin/sh -c \"env $(echo $E) $(readlink -f /proc/$P/exe) ipc --pid $P call installer {' '.join(words)}\"")

    def now(self): return json.loads(self.call("status"))

    def until(self, what, value, limit=15):
        end = time.monotonic() + limit; v = {}
        while time.monotonic() < end:
            try: v = self.now()
            except (RuntimeError, ValueError) as e: v = {"it does not answer": str(e)[-300:]}
            if v.get(what) == value: return v
            time.sleep(.5)
        self.pc.photo("stuck"); raise RuntimeError(f"{what} is not {value}: {v}")

    def turn(self, page): self.pc.key("alt-right"); self.until("page", page); time.sleep(.7); self.pc.photo(page)


def by_hand(pc):
    """Every question answered as a person would, until it restarts on its own."""
    s = Screens(pc); time.sleep(2); pc.photo("language"); v = s.now(); check("it opens on its own, in English", v["page"] == "language" and v["tongue"] == "en", str(v))
    pc.key("down"); s.until("tongue", "es"); check("the wheel changes the language", True)
    s.turn("place"); pc.press(190, 145); time.sleep(1); pc.write("lima"); time.sleep(1); pc.photo("city"); pc.key("ret"); s.until("zone", ANA["zone"]); check("the city is found by writing it", True)
    s.turn("keyboard"); s.until("layout", "latam"); time.sleep(1.5); pc.key("shift-3", "semicolon", "alt_r-q"); time.sleep(.6); v = s.now()["tried"]; pc.photo("tried"); check("Shift+3 writes # as it is printed", v == "#ñ@", v)
    s.turn("connection"); s.turn("computer"); s.turn("programs"); s.turn("disk"); s.call("put", "way", "replace")
    s.turn("you"); pc.write("Ana Ñandú".replace("ú", "u")); pc.key("ret"); pc.write(ANA["password"]); pc.key("ret"); pc.write(ANA["password"]); time.sleep(.5); s.call("put", "color", "mint"); time.sleep(.6); pc.photo("you")
    v = s.now(); check("the chosen keyboard already writes", v["user"] == ANA["user"] and not v["problem"], str(v))
    s.turn("summary"); pc.key("alt-right"); time.sleep(1); pc.photo("ask"); check("it asks before erasing", s.now()["page"] == "summary"); t = time.monotonic(); pc.key("ret"); s.until("page", "install")
    while (v := s.now())["page"] == "install" and time.monotonic() - t < 700:
        time.sleep(3)
        if .3 < v["progress"] < .5: pc.photo("install")
    with open(f"{pc.folder}/install.log", "w") as f: f.write(pc.tries("cat /run/nakar/installer.log")[1])
    pc.photo(v["page"]); check("it installs", v["page"] == "done", str(v)); print(f"    done at {time.monotonic() - t:.0f} s"); return v["page"] == "done"


def started(pc, folder, person=ANA, name=None, host="nakaros", color=None):
    """The installed system, up and running."""
    pc.connect(150)
    pc.until("systemctl is-active display-manager", 90)
    check("the disk's own system", pc.says("hostname").strip() == host and "NakarOS" in pc.says("grep ^NAME /etc/os-release"))
    check("time, language, and keyboard", all(x in pc.says("readlink /etc/localtime; cat /etc/locale.conf /etc/vconsole.conf; grep Layout /etc/X11/xorg.conf.d/00-keyboard.conf") for x in ("America/Lima", "es_PE.UTF-8", "la-latin1", "latam")))
    check("her password", "uid=" in pc.tries(f"(sleep 2; echo {person['password']}; sleep 2) | su nobody -s /bin/sh -c \"script -qec '/run/wrappers/bin/su {person['user']} -c id' /dev/null\"")[1] and "wheel" in pc.says(f"id {person['user']}"))
    check("her name", (name or person["name"]) in pc.says(f"getent passwd {person['user']}"))
    if color: check("her color and her picture", color in pc.says(f"cat /home/{person['user']}/.config/nakar/mascot.json") and person["user"] in pc.says(f"stat -c %U /home/{person['user']}/.config/nakar /home/{person['user']}/.config/nakar/mascot.json"))
    if pc.tries("test -d /boot/efi/EFI")[0] == 0:
        there = pc.tries("test -e /boot/efi/EFI/Microsoft/Boot/bootmgfw.efi")[0] == 0; ours, windows = (pc.tries(f"cmp /boot/efi/EFI/Boot/bootx64.efi /boot/efi/EFI/{x}")[0] == 0 for x in ("NakarOS-boot-efi/grubx64.efi", "Microsoft/Boot/bootmgfw.efi"))
        check("and it starts even if the computer loses its list" if not there else "the spare start-up of Windows stays", windows if there else ours)
    check("nothing failed", pc.tries("systemctl --failed --no-legend --plain | grep .")[0] == 1, pc.tries("systemctl --failed --no-legend --plain")[1])
    check("it can update itself", pc.tries("test -f /etc/nixos/nakaros/nix/nakaros.nix && test -w /etc/nixos/configuration.nix && nix-instantiate '<nixpkgs/nixos>' -A system", 180)[0] == 0)


def look():
    d = f"{output}/look.qcow2"; blank(d, 100)
    with Computer(d, f"{output}/look", live) as pc:
        pc.connect(); one = disks(pc)
        check("only the disk for the person", [x["path"] for x in one] == ["/dev/vdb"], str(one)); check("a blank one", one[0]["ways"]["erase"] and one[0]["ways"]["reason"] == "empty")
        pc.says(WINDOWS % ("80GiB", ""), 90); w = disks(pc)[0]; k = [p["kind"] for p in w["parts"]]
        check("Windows and its pieces", k == ["efi", "reserved", "windows", "recovery"], str(k)); win = w["parts"][2]
        check("how much it uses", 200e6 < win["used"] < 2e9 and win["low"] < 2e9, str(win)); check("there is room", w["ways"]["beside"]["from"] == "/dev/vdb3" and [r["path"] for r in w["ways"]["replace"]] == ["/dev/vdb3"], str(w["ways"]))
        # Windows turned off halfway, as it does by default
        pc.says("ntfs-3g /dev/vdb3 /tmp/w; printf hibr >/tmp/w/hiberfil.sys; head -c 1M /dev/zero >>/tmp/w/hiberfil.sys; umount /tmp/w"); w = disks(pc)[0]
        check("a sleeping Windows is left alone", w["ways"]["beside"] is None and w["ways"]["reason"] == "hibernated" and w["ways"]["erase"], str(w["ways"]))
        pc.says("ntfs-3g -o remove_hiberfile /dev/vdb3 /tmp/w; umount /tmp/w; ntfsfix -n /dev/vdb3; dd if=/dev/zero of=/dev/vdb3 bs=1M count=1 conv=notrunc 2>/dev/null; printf '\\xeb\\x58\\x90-FVE-FS-' | dd of=/dev/vdb3 conv=notrunc 2>/dev/null; udevadm trigger --settle /dev/vdb3"); w = disks(pc)[0]
        check("a locked one too", w["ways"]["reason"] in ("bitlocker", "room") and w["ways"]["beside"] is None, str((w["ways"], w["parts"][2])))
        # Another Linux and unused space
        pc.says("sfdisk -q --delete /dev/vdb 3; udevadm settle; echo 'size=20GiB' | sfdisk -q -a /dev/vdb; udevadm settle; blockdev --rereadpt /dev/vdb; udevadm settle; mkfs.ext4 -Fq /dev/vdb3; mount -t ext4 /dev/vdb3 /tmp/w; mkdir -p /tmp/w/etc; echo 'NAME=\"Ubuntu\"' >/tmp/w/etc/os-release; umount /tmp/w; udevadm trigger --settle /dev/vdb*"); w = disks(pc)[0]
        check("another Linux by its name", any(p["kind"] == "linux" and p["name"] == "Ubuntu" for p in w["parts"]), str(w["parts"])); check("the unused space is enough", str(w["ways"]["beside"]["from"]).startswith("free:"), str(w["ways"]))
        pc.says("mkdir -p /run/media/x; mount /dev/vdb3 /run/media/x"); check("a disk open in Files still counts", len(disks(pc)) == 1); pc.says("umount /run/media/x")
        for name, answers, says in (("another disk layout", {"disk": {"disk": "/dev/vdb", "way": "erase", "seal": "old"}, "person": ANA}, "changed"), ("a name that is taken", {"disk": {}, "person": ANA | {"user": "root"}}, "user"), ("something that is not an answer", "hello", "other")):
            pc.tries(f"cat >/run/a.json <<'X'\n{json.dumps(answers)}\nX\n{NAKAR} installer install </run/a.json"); v = json.loads(pc.says("cat /run/nakar/installer.json")); check(f"refuses {name}", v["state"] == "failed" and v["error"] == says, str(v))
        check("and the disk is as it was", disks(pc)[0]["seal"] == w["seal"])
        check("no password anywhere", pc.tries(f"grep -rl '{ANA['password']}' /run/nakar /tmp")[0] == 1); check("not without permission", "administrator" in pc.tries(f"su nixos -c '{NAKAR} installer disks'")[1])


def beside():
    d = f"{output}/beside.qcow2"; blank(d, 80)
    with Computer(d, f"{output}/beside", live) as pc:
        pc.connect(); before = pc.says(WINDOWS % ("78GiB", ""), 90); w = disks(pc)[0]; b = w["ways"]["beside"]
        if install(pc, w, way="beside", size=45 * G)["state"] != "done": return
        after = disks(pc)[0]["parts"]; check("Windows made room", len(after) == 5 and 32 * G < after[2]["size"] < 34 * G and after[2]["kind"] == "windows", str(after))
        check("its files are the same", pc.says("ntfs-3g -o ro /dev/vdb3 /tmp/w; cd /tmp/w && sha256sum Users/Eva/fotos.bin; cd /; umount -l /tmp/w", 90) == before)
        check("its start-up too", pc.says("mount -o ro /dev/vdb1 /tmp/w; cat /tmp/w/EFI/Microsoft/Boot/BCD; umount -l /tmp/w") == "BCD")
        check("nothing left open", pc.tries("mountpoint -q /mnt")[0] != 0)
    with Computer(d, f"{output}/beside") as pc:
        started(pc, "beside"); menu = pc.says("grep -E '^(menuentry|submenu)' /boot/grub/grub.cfg"); check("the menu offers both", "Windows" in menu and "NakarOS" in menu, menu)
        check("the clock is shared with Windows", "RTC in local TZ: yes" in pc.says("timedatectl")); pc.photo("login")
        pc.write(ANA["password"] + "\n"); pc.until("pgrep -u ana quickshell", 60); check("she logs in on the screen", True); time.sleep(6); pc.photo("desktop")


def permission(pc):
    """What needs an administrator is asked in our own window, and only the password opens it."""
    ana = "su ana -s /bin/sh -c 'XDG_RUNTIME_DIR=/run/user/$(id -u) {}'"
    check("KDE's window for the password stays out", pc.tries("pgrep -u ana -f polkit-kde")[0] != 0)
    pc.key("esc"); pc.says("systemctl stop systemd-timesyncd"); pc.says(ana.format("systemd-run --user --quiet --unit=asks -p RemainAfterExit=yes systemctl start systemd-timesyncd")); time.sleep(4); pc.photo("asks")
    pc.write("nope\n"); time.sleep(4); pc.photo("asks-wrong"); check("a wrong password does nothing", pc.tries("systemctl is-active systemd-timesyncd")[0] != 0)
    pc.write(ANA["password"] + "\n"); time.sleep(.35); pc.photo("asks-opens")
    try: pc.until("systemctl is-active systemd-timesyncd", 10); done = True
    except RuntimeError: done = False
    time.sleep(1); pc.photo("asks-after"); check("the right one does what was asked", done, pc.tries(ana.format("systemctl --user status asks"))[1])


def erase():
    d = f"{output}/erase.qcow2"; blank(d, 60)
    with Computer(d, f"{output}/erase", live) as pc:
        pc.connect(); pc.says(WINDOWS % ("50GiB", ""), 90)
        if install(pc, disks(pc)[0], way="erase", encrypt=True, programs=["org.gimp.GIMP"], person=ANA | {"enter": True, "host": "perla", "color": "lilac"})["state"] != "done": return
        check("without a connection it says which programs are missing", json.loads(pc.says("cat /run/nakar/installer.json"))["missing"] == ["org.gimp.GIMP"])
        check("nothing readable outside", "crypto_LUKS" in pc.says("blkid /dev/vdb3")); check("nothing left open", pc.tries("test -e /dev/mapper/nakaros")[0] != 0)
    with Computer(d, f"{output}/erase") as pc:
        time.sleep(22); pc.photo("password"); pc.write(ANA["password"] + "\n"); started(pc, "erase", host="perla", color="lilac"); check("it opened with her password", "/dev/mapper/nakaros" in pc.says("findmnt -no SOURCE /"))
        pc.until("pgrep -u ana quickshell", 60); check("straight to the desktop", True); time.sleep(5); pc.photo("desktop"); permission(pc)
        # the header of a PNG: its width and its height. The screen of these machines is 1280x800
        check("what is seen while it opens has the shape of the screen", pc.says("od -An -tu1 -j16 -N8 /boot/background.png").split() == ["0", "0", "7", "128", "0", "0", "4", "176"], pc.says("od -An -tu1 -j16 -N8 /boot/background.png; cat /sys/class/drm/card*-*/modes | head -3"))
        check("Windows is gone from the menu", "Windows" not in pc.says("grep -E '^(menuentry|submenu)' /boot/grub/grub.cfg"))


def replace():
    d = f"{output}/replace.qcow2"; blank(d, 60)
    with Computer(d, f"{output}/replace", live) as pc:
        pc.connect(); pc.says(WINDOWS % ("40GiB", "size=2GiB, type=EBD0A0A2-B9E5-4433-87C0-68B6B72699C7, name=\"Fotos\"\\n"), 90); pc.says("mkntfs -Q -q -L Fotos /dev/vdb5; ntfs-3g /dev/vdb5 /tmp/w; echo playa >/tmp/w/verano.txt; umount /tmp/w; udevadm trigger --settle /dev/vdb*"); w = disks(pc)[0]
        if not by_hand(pc): return
        check("the other partition stays", pc.says("ntfs-3g -o ro /dev/vdb5 /tmp/w; cat /tmp/w/verano.txt; umount -l /tmp/w") == "playa")
        pc.says("echo >/run/before"); pc.key("alt-right"); time.sleep(8); pc.shell.close(); pc.connect(150); check("and it restarts", pc.tries("test -e /run/before")[0] != 0)
    with Computer(d, f"{output}/replace") as pc:
        started(pc, "replace", name="Ana Ñandu", color="mint"); check("and her picture where the sign-in looks for it", "PNG" in pc.says("head -c 4 /var/lib/AccountsService/icons/ana | tail -c 3; stat -c %s /home/ana/.face")); check("Windows is gone from the menu", "Windows" not in pc.says("grep -E '^(menuentry|submenu)' /boot/grub/grub.cfg") and pc.tries("test -e /boot/efi/EFI/Microsoft")[0] != 0)


# After Windows, another system as NixOS leaves it: its own start-up, and its list of disks behind links into its store
OTHER = """set -e
sfdisk -q --delete /dev/vdb 4; udevadm settle; printf 'size=1GiB, type=C12A7328-F81F-11D2-BA4B-00A0C93EC93B\\ntype=0FC63DAF-8483-4772-8E79-3D69D8477DE4\\n' | sfdisk -q -a /dev/vdb; udevadm settle
mkfs.fat -F32 -n OLDBOOT /dev/vdb4 >/dev/null; mkfs.ext4 -Fq /dev/vdb5; udevadm trigger -s block; udevadm settle; mount /dev/vdb5 /tmp/w; E=/nix/store/abc-etc/etc
mkdir -p /tmp/w$E /tmp/w/etc; echo >/tmp/w/etc/NIXOS; ln -s $E /tmp/w/etc/static; ln -s /etc/static/fstab /tmp/w/etc/fstab; echo mine >/tmp/w/old.txt
printf '/dev/disk/by-uuid/%s / ext4 defaults 0 1\\n/dev/disk/by-uuid/%s /boot vfat umask=0077 0 2\\n' $(blkid -s UUID -o value /dev/vdb5) $(blkid -s UUID -o value /dev/vdb4) >/tmp/w$E/fstab; umount /tmp/w
mount /dev/vdb4 /tmp/w; mkdir -p /tmp/w/EFI/systemd; cp /run/current-system/sw/lib/systemd/boot/efi/systemd-bootx64.efi /tmp/w/EFI/systemd/; umount /tmp/w
efibootmgr -q -c -d /dev/vdb -p 1 -L 'Windows Boot Manager' -l '\\EFI\\Microsoft\\Boot\\bootmgfw.efi'; efibootmgr -q -c -d /dev/vdb -p 4 -L 'Old Linux' -l '\\EFI\\systemd\\systemd-bootx64.efi'"""


def other():
    d = f"{output}/other.qcow2"; blank(d, 90)
    # All Windows has written, without reading the empty part
    whole = "ntfsclone --quiet --save-image --output - /dev/vdb3 2>/dev/null | sha256sum; sha256sum /dev/vdb2 | cut -c1-64"
    with Computer(d, f"{output}/other", live) as pc:
        pc.connect(); pc.says(WINDOWS % ("30GiB", ""), 90); pc.says(OTHER, 90); w = disks(pc)[0]; r = w["ways"]["replace"]
        check("both systems are offered", [x["path"] for x in r] == ["/dev/vdb3", "/dev/vdb5"], str(w["ways"])); check("the other one with its start-up", r[-1]["remove"] == [4, 5] and [p["name"] for p in w["parts"]][-1] == "NixOS", str(w["parts"]))
        listed = pc.says("efibootmgr"); check("both are in the computer's list", "Old Linux" in listed and "Windows Boot Manager" in listed, listed)
        before = pc.says(whole, 200)
        if install(pc, w, way="replace", piece="/dev/vdb5")["state"] != "done": return
        after = disks(pc)[0]["parts"]; check("one piece where there were two", [p["number"] for p in after] == [1, 2, 3, 4] and after[3]["start"] == w["parts"][3]["start"] and after[3]["size"] > 57 * G, str(after))
        pc.says("sync; blockdev --flushbufs /dev/vdb"); check("Windows is the same, byte by byte", pc.says(whole, 200) == before)
        check("its start-up too", pc.says("mount -o ro /dev/vdb1 /tmp/w; cat /tmp/w/EFI/Microsoft/Boot/BCD; umount -l /tmp/w") == "BCD")
        listed = pc.says("efibootmgr"); check("the old one is out of the computer's list", "Old Linux" not in listed and "Windows Boot Manager" in listed and "NakarOS" in listed, listed)
    with Computer(d, f"{output}/other") as pc:
        started(pc, "other"); menu = pc.says("grep -E '^(menuentry|submenu)' /boot/grub/grub.cfg"); check("the menu offers both, and nothing else", "Windows" in menu and "NakarOS" in menu and "NixOS" not in menu, menu)


def own():
    d = f"{output}/own.qcow2"; blank(d, 90)
    with Computer(d, f"{output}/own", live) as pc:
        pc.connect(); pc.says(WINDOWS % ("70GiB", ""), 90); w = disks(pc)[0]; win = w["parts"][2]; at = win["start"]; spaces = []
        recovery = pc.says("sha256sum /dev/vdb4 | cut -c1-64", 90)
        for use, size, form in (("root", 40, "btrfs"), ("home", 12, "xfs"), ("swap", 4, "ext4"), ("data", 10, "ext4")): spaces.append({"use": use, "start": at, "size": size * G, "format": form}); at += size * G
        if install(pc, w, way="own", leave=[win["path"]], spaces=spaces)["state"] != "done": return
        after = disks(pc)[0]["parts"]; new = [p for p in after if p["start"] >= win["start"] and p["start"] < at]
        check("each space where it was put", [(p["start"], p["size"]) for p in new] == [(s["start"], s["size"]) for s in spaces], str(after))
        pc.says("sync; blockdev --flushbufs /dev/vdb"); check("the neighbour stays, byte by byte", pc.says("sha256sum /dev/vdb4 | cut -c1-64", 90) == recovery); check("nothing left open", pc.tries("mountpoint -q /mnt")[0] != 0 and pc.tries("grep -q /dev/vd /proc/swaps")[0] != 0)
    with Computer(d, f"{output}/own") as pc:
        started(pc, "own"); on = lambda x: pc.says(f"findmnt -no FSTYPE {x}").strip()
        check("the formats that were asked for", (on("/"), on("/home"), on("/data")) == ("btrfs", "xfs", "ext4"), str((on("/"), on("/home"), on("/data"))))
        check("the memory reserve is on", pc.tries("grep -qE '^/dev/vd[a-z][0-9]+ +partition' /proc/swaps")[0] == 0, pc.says("cat /proc/swaps")); check("she can write in /data", pc.tries("su ana -s /bin/sh -c 'touch /data/hello'")[0] == 0)
        check("Windows is gone from the menu", "Windows" not in pc.says("grep -E '^(menuentry|submenu)' /boot/grub/grub.cfg")); pc.write(ANA["password"] + "\n"); pc.until("pgrep -u ana quickshell", 60); check("the desktop opens", True)


def tight():
    d = f"{output}/tight.qcow2"; blank(d, 60)
    with Computer(d, f"{output}/tight", live) as pc:
        pc.connect(); pc.says(WINDOWS % ("30GiB", ""), 90)
        pc.says("printf 'size=20GiB, type=0FC63DAF-8483-4772-8E79-3D69D8477DE4\\n' | sfdisk -q -a /dev/vdb; udevadm settle; mkfs.ext4 -Fq /dev/vdb5; udevadm trigger --settle /dev/vdb*"); w = disks(pc)[0]
        check("a piece of 20 GB", w["parts"][-1]["size"] == 20 * G, str(w))
        if install(pc, w, way="own", leave=["/dev/vdb5"], spaces=[{"use": "root", "start": w["parts"][-1]["start"], "size": 20 * G}])["state"] != "done": return
    with Computer(d, f"{output}/tight") as pc:
        started(pc, "tight"); size, used, free = map(int, pc.says("df -B1 --output=size,used,avail / | tail -1").split()); print(f"    {used / 1e9:.1f} GB used and {free / 1e9:.1f} free of {size / 1e9:.1f}")
        check("another whole version fits beside it", free > used, f"{free} {used}")
        pc.write(ANA["password"] + "\n"); pc.until("pgrep -u ana quickshell", 60); check("the desktop opens", True)


def old():
    d = f"{output}/old.qcow2"; blank(d, 60)
    with Computer(d, f"{output}/old", live, efi=False) as pc:
        pc.connect(); pc.says("mount -t tmpfs none /sys/firmware/efi 2>/dev/null; umount /sys/firmware/efi/efivars 2>/dev/null; true"); install(pc, disks(pc)[0], way="erase")
    with Computer(d, f"{output}/old", efi=False) as pc: started(pc, "old")


def update():
    d = f"{output}/update.qcow2"; blank(d, 60); release = os.environ["RELEASE"]; news = json.load(open(f"{release}/release.json")); to = news["version"]
    with Computer(d, f"{output}/update", live) as pc:
        pc.connect(); install(pc, disks(pc)[0], way="erase", person=ANA | {"enter": True})
    with Computer(d, f"{output}/update", internet=True, share=release) as pc:
        started(pc, "update"); state = lambda: json.loads(pc.says("cat /run/nakar/update.json")); now = pc.says("cat /etc/nakar/version")
        pc.until("pgrep -u ana quickshell", 60)
        # Nothing published where it looks: it says so quietly
        pc.says("systemctl set-environment NAKAR_RELEASES=file:///nowhere; systemctl start nakar-look"); check("without anywhere to look, nothing breaks", state()["state"] == "idle" and state()["offline"], str(state()))
        pc.says("modprobe 9pnet_virtio; mkdir -p /run/share; mount -t 9p -o trans=virtio,ro,msize=1048576 share /run/share; systemctl set-environment NAKAR_RELEASES=file:///run/share; systemctl start nakar-look")
        v = state(); check("it learns there is a newer one", (v["state"], v["from"], v["to"]) == ("available", now, to), str(v)); time.sleep(12); pc.photo("nako")
        said = json.loads(pc.says("su ana -s /bin/sh -c 'LANG=es_PE.UTF-8 nakar settings system </dev/null'").splitlines()[-1]); check("Settings says what it brings", said["news"]["to"] == to and said["news"]["pending"][0]["summary"], str(said.get("news")))
        own = pc.says("cat /etc/nixos/*.nix | sha256sum"); t = time.monotonic(); before = set(pc.says("ls /nix/store").split()); pc.says("systemctl start --no-block nakar-update"); seen = []
        while time.monotonic() - t < 800:
            time.sleep(2); v = state()
            if not seen or seen[-1][0] != v["state"]: seen.append((v["state"], round(time.monotonic() - t), v.get("percent")))
            if v["state"] in ("ready", "failed", "idle"): break
        print("    " + " · ".join(f"{s} {at}s {p}%" for s, at, p in seen)); check("it gets ready", v["state"] == "ready" and v["to"] == to, str(v)[-1500:])
        new = [x for x in pc.says("ls /nix/store").split() if x not in before]; print(f"    {len(new)} new pieces in the store")
        made = [x for x in new if not x.endswith(".drv")]; check("without compiling", not [x for x in made if "rustc" in x or "cargo" in x or "gcc-1" in x], str(made)[:600]); check("nothing changes until it restarts", pc.says("cat /etc/nakar/version") == now)
        check("the person's configuration stays", pc.says("cat /etc/nixos/*.nix | sha256sum") == own)
        time.sleep(3); pc.photo("ready"); again(pc); check("after the restart, the new one", pc.says("cat /etc/nakar/version") == to); check("nothing failed", pc.tries("systemctl --failed --no-legend --plain | grep .")[0] == 1)
        pc.until("pgrep -u ana quickshell", 60); time.sleep(14); pc.photo("updated")
        # And back
        pc.says("systemctl start nakar-version@1", 120); again(pc); check("and it can go back", pc.says("cat /etc/nakar/version") == now); pc.photo("back")
        # Another system underneath, brought the way an update does
        url = news["nixpkgs"]["url"]; pc.says(f"nix-channel --add {url} nixos && nix-channel --update nixos", 300); check("the base can move too", pc.tries("nix-instantiate '<nixpkgs/nixos>' -A system", 180)[0] == 0)


def again(pc):
    pc.says("echo >/run/before; systemd-run --quiet --on-active=1 systemctl reboot"); time.sleep(8); pc.shell.close()
    for i in range(6): time.sleep(1.2); pc.photo(f"start-{i}")
    pc.connect(150); check("it restarts", pc.tries("test -e /run/before")[0] != 0)
    pc.until("systemctl is-active display-manager", 90)


for c in cases:
    print(f"── {c}"); t = time.monotonic()
    try: {"look": look, "beside": beside, "erase": erase, "replace": replace, "other": other, "own": own, "tight": tight, "old": old, "update": update}[c]()
    except Exception as e: check(c, False, f"{type(e).__name__}: {e}")
    print(f"   {time.monotonic() - t:.0f} s")
sys.exit(bool(bad))

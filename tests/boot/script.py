import re
import time


def titles():
    return re.findall(r"^(?:menuentry|submenu) ['\"]([^'\"]+)", machine.succeed("cat /boot/grub/grub.cfg"), re.M)


start_all()
machine.wait_for_unit("multi-user.target")
with subtest("Alone on the computer: no Windows and no waiting"):
    machine.succeed("/run/current-system/bin/switch-to-configuration boot >&2")
    print("ONLY", titles())
    assert titles()[0] == "NakarOS" and not [t for t in titles() if "Windows" in t]
    machine.succeed("grep -q 'set timeout=3$' /boot/grub/grub.cfg")
with subtest("With another system: appears under its name, right after NakarOS"):
    machine.succeed(
        "parted -s /dev/vdb mklabel gpt mkpart EFI fat32 1MiB 120MiB set 1 esp on", "udevadm settle", "mkfs.vfat -F32 /dev/vdb1",
        "mkdir -p /w && mount /dev/vdb1 /w && mkdir -p /w/EFI/Microsoft/Boot && cp -L /etc/windows.efi /w/EFI/Microsoft/Boot/bootmgfw.efi && touch /w/EFI/Microsoft/Boot/BCD && umount /w",
        "/run/current-system/bin/switch-to-configuration boot >&2",
    )
    print("TOGETHER", titles())
    t = titles()
    assert t[:2] == ["NakarOS", "Windows"], "Windows is not in the right place"
    assert t[-1].startswith("Ajustes de la placa"), "Firmware settings must be last"
    machine.succeed("grep -q 'set timeout=8$' /boot/grub/grub.cfg")
with subtest("The menu is visible and opens Windows"):
    machine.succeed("sync")
    machine.shutdown()
    machine.start(allow_reboot=True)
    time.sleep(5)
    machine.screenshot("menu")
    machine.send_key("down")
    time.sleep(1)
    machine.screenshot("windows-chosen")
    machine.send_key("ret")
    time.sleep(6)
    machine.screenshot("windows-open")
with subtest("And without touching anything, it boots into NakarOS"):
    machine.crash()
    machine.start(allow_reboot=True)
    machine.wait_for_unit("multi-user.target")
with subtest("The startup screen draws the symbol, the light, and the passphrase prompt"):
    splash.wait_for_unit("multi-user.target")
    splash.succeed("systemctl stop getty@tty1 || true; (plymouthd --no-daemon --mode=boot --tty=/dev/tty1 --ignore-serial-consoles </dev/null >/dev/null 2>&1 &); sleep 1; plymouth show-splash; sleep 3")
    splash.screenshot("splash")
    splash.succeed("(plymouth ask-for-password --prompt='Please enter passphrase for disk NakarOS (nakaros):' --command=false --number-of-tries=2 >/dev/null 2>&1 &) ; sleep 2")
    splash.send_chars("abc")
    time.sleep(1)
    splash.screenshot("splash-passphrase")
    splash.send_key("ret")
    time.sleep(1)
    splash.screenshot("splash-wrong")
    # The fallback screen is a flat color with three dots: a couple of kilobytes
    assert min((splash.out_dir / f"{n}.png").stat().st_size for n in ("splash", "splash-passphrase")) > 9000, "The startup screen is the fallback one"

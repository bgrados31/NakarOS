import time

from PIL import Image

PLACE = "/var/lib/nakar/screens"
BACK, ONE, TWO, BYE, LEFT = (200, 30, 120), (30, 200, 80), (30, 80, 200), (30, 180, 200), (200, 180, 30)


def near(a, b):
    return all(abs(x - y) < 24 for x, y in zip(a, b))


def watch(name, seconds, until=None):
    """What is on screen: at a corner and in the middle."""
    seen, end, n = [], time.time() + seconds, 0
    while time.time() < end:
        try:
            machine.screenshot(f"{name}-{n:02}")
        except Exception as e:
            print("no more pictures:", e)
            break
        i = Image.open(machine.out_dir / f"{name}-{n:02}.png").convert("RGB")
        seen.append((i.getpixel((40, 40)), i.getpixel((i.width // 2, i.height // 2))))
        n += 1
        if until and until(seen):
            break
        time.sleep(0.15)
    print(name, seen)
    return seen


def ask(what):
    machine.succeed("rm -f /tmp/said")
    machine.send_chars(f"{what} >/tmp/said 2>&1; echo end >>/tmp/said\n")
    machine.wait_until_succeeds("grep -q end /tmp/said", timeout=60)
    said = machine.succeed("cat /tmp/said")
    print(said)
    return said


machine.start(allow_reboot=True)
machine.wait_for_unit("multi-user.target")
machine.wait_until_succeeds("loginctl list-sessions | grep -q ana")
with subtest("Without a theme that brings them, the screen is ours"):
    machine.succeed("plymouthd --help >/dev/null; test ! -e /etc/plymouth/plymouthd.conf; grep -q nakaros$ /etc/plymouth/plymouthd.defaults")
with subtest("The person's theme leaves them prepared, without a password"):
    machine.succeed("mkdir -p /home/ana/.local/share/nakar/themes /home/ana/.local/state/nakar; cp -rL --no-preserve=mode /etc/probe /home/ana/.local/share/nakar/themes/probe; echo -n /home/ana/.local/share/nakar/themes/probe >/home/ana/.local/state/nakar/theme; chown -R ana /home/ana")
    time.sleep(2)
    assert '"changed":true' in ask("nakar desktop themes screens"), machine.succeed("journalctl -u 'nakar-screens@*' | tail -20")
    print(machine.succeed(f"ls -lR {PLACE}; cat {PLACE}/plymouthd.conf"))
    assert '"changed":false' in ask("nakar desktop themes screens"), "the second time there is nothing to do"
    machine.fail("test -e /run/user/1000/nakar-screens")
with subtest("The last picture of the desktop is kept over the theme's"):
    machine.succeed(f"cat {PLACE}/left | grep -qx off-1.png")
    assert '"changed":true' in ask("nakar desktop themes screens-left /etc/probe/left.png"), machine.succeed("journalctl -u 'nakar-screens@*' | tail -20")
with subtest("Turning off shows what the desktop was showing"):
    # A moment later: asked for directly, the answer comes back when it is already off
    machine.succeed("systemd-run --on-active=1 systemctl poweroff")
    seen = watch("off", 12, lambda s: sum(near(a, LEFT) for a, _ in s) > 2)
    assert any(near(a, LEFT) for a, _ in seen)
    machine.wait_for_shutdown()
with subtest("And turning on"):
    machine.start(allow_reboot=True)
    seen = watch("on", 25, lambda s: any(near(m, TWO) for _, m in s))
    assert any(near(a, BACK) and near(m, ONE) for a, m in seen), "the first picture"
    assert any(near(a, BACK) and near(m, TWO) for a, m in seen), "and the second"
    machine.wait_for_unit("multi-user.target")
    print(machine.succeed("systemctl status nakar-screen plymouth-quit --no-pager; systemd-analyze blame | head -8"))
with subtest("Turned off in Settings, ours comes back"):
    machine.wait_until_succeeds("loginctl list-sessions | grep -q ana")
    time.sleep(2)
    ask("for m in boot leave; do nakar desktop themes moment probe $m off; done")
    assert '"changed":true' in ask("nakar desktop themes screens")
    machine.succeed(f"test ! -e {PLACE}/plymouthd.conf && test ! -e {PLACE}/theme")

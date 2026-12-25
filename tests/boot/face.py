import time

PLACE = "/var/lib/nakar/faces"
THEME = "/home/ana/.local/share/nakar/themes/drawn"


def order(what):
    machine.succeed("rm -f /tmp/said")
    machine.send_chars(f"nakar desktop login-face {what} >/tmp/said; echo end >>/tmp/said\n")


def said():
    machine.wait_until_succeeds("grep -q end /tmp/said", timeout=60)
    text = machine.succeed("cat /tmp/said")
    print(text)
    return text


machine.wait_for_unit("multi-user.target")
machine.wait_until_succeeds("loginctl list-sessions | grep -q ana")
machine.succeed(f"mkdir -p {THEME} /home/ana/.local/state/nakar /var/lib/nakar/login; chmod 1777 /var/lib/nakar/login; cp -rL --no-preserve=mode /etc/probe/. {THEME}; echo -n {THEME} >/home/ana/.local/state/nakar/theme; chown -R ana /home/ana")
time.sleep(2)
with subtest("Nobody asked: there is nothing"):
    order("show")
    assert '"can":true' in said() and '"on":false' in machine.succeed("cat /tmp/said")
    machine.succeed(f"test -z \"$(ls -A {PLACE})\"")
with subtest("Without the password it does not get there"):
    order("on")
    machine.wait_until_tty_matches("1", "Password:")
    time.sleep(0.5)
    machine.send_chars("wrong\n")
    said()
    machine.succeed(f"test -z \"$(ls -A {PLACE})\"; test ! -e /run/user/1000/nakar-face")
    machine.fail("test -e /home/ana/.config/nakar/login-face")
with subtest("With it, what the theme declares and nothing else"):
    machine.send_chars("clear\n")
    time.sleep(1)
    order("on")
    machine.wait_until_tty_matches("1", "Password:")
    time.sleep(0.5)
    machine.send_chars("secret\n")
    assert '"on":true' in said(), machine.succeed("journalctl -u 'nakar-face@*' | tail -20")
    print(machine.succeed(f"ls -lR {PLACE}; cat {PLACE}/ana/face.json /var/lib/nakar/login/ana"))
    machine.succeed(f"cmp {THEME}/Lock.qml {PLACE}/ana/Lock.qml; cmp {THEME}/lock/Hue.qml {PLACE}/ana/lock/Hue.qml; test ! -e {PLACE}/ana/theme.json")
    machine.succeed("grep -q '\"face\":\"plain\"' /var/lib/nakar/login/ana")
    machine.succeed(f"test -z \"$(find {PLACE} ! -user root)\"; su nobody -s /bin/sh -c 'cat {PLACE}/ana/Lock.qml' | grep -q lock")
with subtest("Changing the theme does not change what was accepted"):
    machine.succeed(f"echo '// other' >>{THEME}/Lock.qml")
    machine.fail(f"grep -q '// other' {PLACE}/ana/Lock.qml")
    machine.fail(f"su ana -c 'echo x >{PLACE}/ana/Lock.qml'")
with subtest("And it can be taken off without a password"):
    order("off")
    assert '"on":false' in said()
    machine.fail("grep -q face /var/lib/nakar/login/ana")

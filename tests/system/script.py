import base64
import json
import shlex
import struct
import time

# Ana's screen is not always wayland-0: the login screen takes one too
ENVIRONMENT = "export XDG_RUNTIME_DIR=/run/user/1000 DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/1000/bus QT_QPA_PLATFORM=wayland; export $(systemctl --user show-environment | grep ^WAYLAND_DISPLAY=); "


def ana(order, fails=False):
    """A command in Ana's session; returns whatever it prints."""
    code, said = machine.execute(f"su - ana -c {shlex.quote(ENVIRONMENT + order)}", timeout=20)
    if code and not fails:
        raise Exception(f"{order}: {said}")
    return said


def ana_until(order, text, limit=15):
    """The same order until its answer says `text`: some services take a moment after the session is up."""
    end = time.monotonic() + limit
    while text not in (said := ana(order, True)) and time.monotonic() < end: time.sleep(.3)
    return said


def frame():
    with machine._managed_screenshot() as path:
        return path.read_bytes()[::89]


def moved(a, b, share=.004):
    """Has the picture changed by more than a blinking cursor or a breathing mascot?"""
    return len(a) != len(b) or sum(x != y for x, y in zip(a, b)) > share * len(a)


last = b""


def photo(name, limit=6, steady=False):
    """A picture once the screen has answered and settled, at most `limit` seconds later. Nothing waits a fixed time:
    `steady` is for when nothing should happen, and then the whole time is needed to know it."""
    global last
    end = time.monotonic() + limit; before = frame(); still = 0
    while time.monotonic() < end:
        time.sleep(.25); now = frame()
        still = 0 if moved(now, before) else still + 1; before = now
        if not steady and still > 1 and moved(now, last): break
    last = before
    machine.screenshot(name)


def key(t, delay=.3):
    machine.send_key(t)
    time.sleep(delay)


def greeter_ready(since="today"):
    """Its process shows up long before the login screen does: what counts is that it has already talked to the system."""
    machine.wait_until_succeeds(f"journalctl -b --since '{since}' --no-pager | grep -q 'greeter.*daemon: HostName'", timeout=60)


def log_in():
    """The box may not be listening yet when it shows up, so it insists, replacing what may have stayed half written."""
    for _ in range(8):
        machine.send_key("ctrl-a"); machine.send_chars("ana\n")
        for _ in range(12):
            time.sleep(.3)
            if not machine.execute("pgrep -u ana kwin_wayland")[0]: return
    raise Exception("The session does not open")


def nako_ready():
    """The entry of the session is over and Nako has begun to show the desktop around: until then, and until it is closed, the keyboard is theirs."""
    machine.wait_until_succeeds("su - ana -c 'XDG_RUNTIME_DIR=/run/user/1000 systemctl --user show nakar-welcome -p Result -p ExecMainStatus -p ExecMainExitTimestampMonotonic' | grep -v '=0$' | grep Monotonic", timeout=30)
    # The greeting covers it all until it clears, and a key would only close that
    said = ana_until("p=$(pgrep -u ana -f base/shell.qml | head -1); $(readlink /proc/$p/exe) ipc --pid $p call moments status", '"now":""')
    assert '"now":""' in said, f"The greeting does not end: {said}"


# Three machines share the work: `keys` and `life` at the same time, and then `settings`. All must get in and end without a crash.
start_all()
with subtest("The login screen"):
    last = frame(); greeter_ready(); photo("01-input", 8)
    if PART == "keys": machine.send_chars("bad\n"); photo("02-input-bad", 3, True)      # checking a wrong password takes its time, and meanwhile it does not listen
    log_in()
with subtest("The desktop"):
    machine.wait_until_succeeds("pgrep -u ana kwin_wayland", timeout=60)
    machine.wait_until_succeeds("su - ana -c 'XDG_RUNTIME_DIR=/run/user/1000 systemctl --user is-active nakar-desktop'", timeout=60)
    photo("03-desktop", 6)
    machine.fail("pgrep -f bin/plasmashell")
    assert not ana("systemctl --user --failed --no-legend").strip(), "There are failed session services"
    # The window border is ours, not KDE's
    assert "Plugin: org.nakar.window" in ana_until("busctl --user call org.kde.KWin /KWin org.kde.KWin supportInformation", "Plugin: org.nakar.window"), "KWin is not using our window decoration"
    print("FALLAN:", machine.succeed("systemctl --failed --no-legend"))
if PART == "keys":
    with subtest("Nako introduces itself once"):
        # The first time Nako shows the desktop around; once declined, it does not come back
        nako_ready(); photo("03b-presentation", 5)
        machine.fail("pgrep -f [a]pps.welcome"); machine.send_key("esc"); photo("03c-skipped", 4)
        ana("systemctl --user start nakar-welcome"); photo("03d-no-returns", 2, True)
    with subtest("What is chosen in the first session is seen at once"):
        # The folder of the settings did not exist when the desktop started, and it has to hear of what is written there all the same
        ana("nakar settings mascot apply <<<'{\"color\":\"honey\"}'")
        shell = "p=$(pgrep -u ana -f base/[s]hell.qml | head -1); $(readlink /proc/$p/exe) ipc --pid $p call "
        assert '"color":"honey"' in ana_until(shell + "mascot status", '"color":"honey"'), "The mascot does not change its colour"
        ana("nakar settings mascot apply <<<'{\"color\":\"theme\"}'")
    with subtest("The keys are ours"):
        print("SHORTCUTS\n" + ana("cat ~/.config/kglobalshortcutsrc"))
        key("meta_l"); photo("04-start", 3)
        machine.send_chars("cole"); photo("05-search", 2)
        key("ret"); photo("06-collection", 4)
        # One window of each kind: ours, one with the system bar, and one that brings its own
        ana("systemd-run --user -q firefox"); photo("07-firefox", 9)
        ana("systemd-run --user -q nakar terminal"); photo("08-console", 7)
        key("meta_l-left"); photo("09-half", 2); key("esc")
        key("meta_l-up"); photo("10-full", 2); key("meta_l-up")
        ana("nakar mode dark"); photo("10b-dark", 4); assert "NakarDark" in ana("grep ColorScheme= ~/.config/kdeglobals"), "KDE apps do not pick up dark mode"; ana("nakar mode light"); time.sleep(2)
        machine.send_key("alt-tab"); photo("11-changer", 1)
        key("meta_l-tab"); photo("12-windows", 3); key("esc")
        key("print"); photo("13-capture", 3); key("esc")
    with subtest("All applications"):
        key("meta_l")
        print("PROGRAMS\n" + ana("grep -L 'NoDisplay=true' /run/current-system/sw/share/applications/*.desktop"))
        key("esc")
        # The calculator key opens it
        machine.send_key("calculator"); machine.wait_until_succeeds("pgrep -f [a]pps.calculator", timeout=15); photo("13b-calculator", 3)
        ana("pkill -f [a]pps.calculator")
        # Ctrl+Shift+Esc, like on Windows
        machine.send_key("ctrl-shift-esc"); machine.wait_until_succeeds("pgrep -f [a]pps.activity", timeout=15); photo("13b2-activity", 6)
        groups = json.loads(ana("nakar activity sample")); groups = groups.get("data", groups)["groups"]
        preview = {g["name"] for g in groups if not g["internal"]}; print("VISIBLE", sorted(preview), "DETRÁS", sorted(g["name"] for g in groups if g["internal"]))
        assert "Firefox" in preview and not {n for n in preview if "powerdevil" in n.lower() or "sd-pam" in n or n in ("Nakar", "Escritorio", "Servicios", "Udevadm", "Findmnt")}, "Activity mixes system processes with open apps"
        ana("pkill -f [a]pps.activity")
if PART == "life":
    with subtest("A timer rings without Clock open"):
        ana("""mkdir -p ~/.config/nakar; f=~/.config/nakar/clock.json; n=$(date +%s%3N); echo '{"timerList":[{"id":"t","name":"Pasta","total":3000,"end":'$((n+3000))'}]}' >$f""")
        machine.wait_until_succeeds("pgrep -f '[p]w-play.*timer.ogg'", timeout=15); photo("13c-plays", 1)
        # It reaches the audio service, not just attempted
        machine.wait_until_succeeds(f"su - ana -c {shlex.quote(ENVIRONMENT + 'pw-dump | grep -q timer.ogg')}", timeout=10)
        ana("echo '{}' >~/.config/nakar/clock.json")
    with subtest("A letter in a bottle between two users on the computer"):
        machine.succeed("useradd -m -u 1001 -g users -c Luna luna")
        moon = lambda o: machine.succeed(f"su - luna -c {shlex.quote('export LANG=es_ES.UTF-8; ' + o)}")
        machine.wait_until_succeeds("test -d /var/lib/nakar/bottles/ana", timeout=15)      # her shore appears once her session is up
        who = moon("nakar bottle people"); assert '"Ana"' in who, f"Luna cannot see Ana: {who}"
        print("BOTTLE", moon("""echo '{"to":"ana","text":"Hola desde la otra cuenta","paper":"coral"}' | nakar bottle send"""))
        machine.fail("su - luna -c 'ls /var/lib/nakar/bottles/ana'")      # drop yes, peek no
        for _ in range(20):
            letter = ana("nakar bottle list")
            if "otra cuenta" in letter: break
            time.sleep(.5)
        assert '"from":"Luna"' in letter.replace(" ", ""), f"The bottle did not arrive, or does not say who it is from: {letter}"
        photo("13b-bottle", 9)
    with subtest("A song opens in Music and plays"):
        # twenty seconds of silence: what we check is that it reaches the speaker
        n = 20 * 88200
        wav = base64.b64encode(struct.pack("<4sI4s4sIHHIIHH4sI", b"RIFF", n + 36, b"WAVE", b"fmt ", 16, 1, 1, 44100, 88200, 2, 16, b"data", n)).decode()
        ana(f"mkdir -p ~/Música; (echo {wav} | base64 -d; head -c {n} /dev/zero) >~/Música/Marea.wav")
        assert "org.nakar.music" in ana("xdg-mime query default $(xdg-mime query filetype ~/Música/Marea.wav)"), "Songs do not open in Music"
        ana("nakar app music ~/Música/Marea.wav >/dev/null 2>&1 &")
        # Measured from inside: the channel to the machine stalls for several seconds when a large window opens.
        # Five seconds later it must be at the fifth: an output that swallows it all at once also says "Playing"
        measure = """e() { busctl --user get-property org.mpris.MediaPlayer2.nakar.music /org/mpris/MediaPlayer2 org.mpris.MediaPlayer2.Player PlaybackStatus Position 2>/dev/null | paste -sd' '; }
        for i in $(seq 60); do case "$(e)" in *Playing*) break;; esac; sleep .5; done; a=$(e); sleep 5; b=$(e); echo "$a / $b / $(pw-dump | grep -c Stream/Output/Audio)" """
        said = machine.succeed(f"su - ana -c {shlex.quote(ENVIRONMENT + measure)}", timeout=100).strip()
        print("SONG", said); before, later, outputs = said.split(" / ")
        assert "Playing" in later and 4e6 < int(later.split()[-1]) - int(before.split()[-1]) < 7e6 and int(outputs), f"The song is not playing at the right speed: {said}"
        photo("13d-music", 0)
        machine.execute("pkill -u ana -f [a]pps.music")
    with subtest("Lock and return"):
        machine.succeed("loginctl lock-sessions")
        machine.wait_until_succeeds("pgrep -f [k]screenlocker_greet", timeout=20)
        photo("14-lock", 5)
        machine.send_chars("bad\n")
        photo("14b-lock-bad", 3)
        machine.succeed("pgrep -f [k]screenlocker_greet")
        # After a wrong password PAM makes you wait a random while, and what is typed meanwhile is lost: like a person, try again
        for _ in range(4):
            machine.send_chars("ana\n")
            if machine.execute("timeout 6 sh -c 'while pgrep -f [k]screenlocker_greet; do sleep .2; done'")[0] == 0: break
        machine.fail("pgrep -f [k]screenlocker_greet")
        photo("15-back", 2)
    with subtest("If the desktop crashes, it comes back"):
        ana("systemctl --user kill -s KILL nakar-desktop"); time.sleep(4)
        assert ana("systemctl --user is-active nakar-desktop").strip() == "active"
        machine.fail("pgrep -f bin/plasmashell")
    with subtest("The login screen shows each user's setting"):
        # The opposite of what applies at this hour: that way we know the chosen setting wins, not the clock
        at_night = not 7 <= int(machine.succeed("date +%H")) < 19; chosen = "light" if at_night else "dark"
        ana(f"nakar mode {chosen}"); time.sleep(1); assert chosen in machine.succeed("cat /var/lib/nakar/login/ana"), "Login screen does not know the chosen mode"
        since = machine.succeed("date '+%F %T'").strip(); machine.succeed("loginctl terminate-user ana"); machine.succeed("systemctl restart display-manager")
        greeter_ready(since); photo("16-input-chosen", 6)
        print("INPUT", machine.succeed("cat /var/lib/nakar/login/ana; ls -l /var/lib/nakar/login"))
if PART == "settings":
    # What the person changes in Settings happens for real, with nobody asking for a password that is not needed, and is still there after restarting
    def settings(area, action, **what):
        """An order of Settings, from a program opened in Ana's session like Settings is."""
        said = ana(f"echo {shlex.quote(json.dumps(what))} | systemd-run --user -q --wait --pipe nakar settings {area} {action}", True)
        answer = json.loads(said.strip().splitlines()[-1]) if said.strip() else {}
        assert answer.get("ok") is not False and "error" not in answer and answer, f"{area} {action} {what}: {said}"
        return answer
    effect = lambda name: "true" in ana(f"busctl --user call org.kde.KWin /Effects org.kde.kwin.Effects isEffectLoaded s {name}")
    with subtest("The time zone and the name of the computer"):
        assert settings("datetime", "apply", timezone="Europe/Madrid")["timezoneManaged"] is False
        assert "Madrid" in machine.succeed("readlink /etc/localtime; timedatectl"), "The time zone did not change"
        settings("machine", "rename", hostname="perla"); assert machine.succeed("hostname").strip() == "perla"
        settings("datetime", "apply", use24h=False); photo("20-twelve", 3)
        settings("language", "apply", current="en_US.UTF-8")
    with subtest("Looking for updates does not ask for a password"):
        settings("system", "look"); machine.wait_until_succeeds("journalctl -b --no-pager | grep 'systemd.*Look for a new'", timeout=10)
    with subtest("Another person, with a password"):
        order = "echo '" + json.dumps({"user": "luna", "name": "Luna", "admin": False, "password": "marea"}) + "' | systemd-run --user -q --wait --pipe nakar settings account user_create >/tmp/luna 2>&1 &"
        nako_ready(); photo("20b-desktop", 5); key("esc", 2); ana(order)
        photo("21-asks", 5)      # our own window asks for the password
        for _ in range(3):
            machine.send_chars("ana\n")
            if not machine.execute("timeout 6 sh -c 'until id luna; do sleep .3; done'")[0]: break
        print("LUNA", machine.succeed("cat /tmp/luna")); machine.succeed("id luna")
        # For real, on another console: name and password
        here = machine.succeed("cat /sys/class/tty/tty0/active").strip().removeprefix("tty")
        machine.succeed("chvt 6"); machine.wait_until_succeeds("pgrep -f '[a]getty.*tty6'", timeout=10); time.sleep(1)
        machine.send_chars("luna\n"); time.sleep(1.5); machine.send_chars("marea\n")
        machine.wait_until_succeeds("pgrep -u luna bash", timeout=15); machine.send_chars("exit\n"); machine.succeed(f"chvt {here}"); time.sleep(1)
    with subtest("The network asks where it is told"):
        print("NETWORK", ana("nmcli device; nmcli connection show --active"))
        if settings("network", "show").get("primaryConnection"):
            assert settings("network", "dns", preset="quad9")["dns"]["preset"] == "quad9"
            time.sleep(1); assert settings("network", "show")["dns"]["preset"] == "quad9", "Settings forgets the DNS"
            machine.wait_until_succeeds("grep 9.9.9.9 /etc/resolv.conf", timeout=10)
            assert settings("network", "dns", preset="auto")["dns"]["mode"] == "auto"
            machine.wait_until_fails("grep 9.9.9.9 /etc/resolv.conf", timeout=10)
    with subtest("Accessibility, at once"):
        for name, key_ in (("zoom", "zoomEnabled"),):
            settings("accessibility", "apply", **{key_: True}); time.sleep(1); assert effect(name), f"{name} does not turn on"
            settings("accessibility", "apply", **{key_: False}); time.sleep(1); assert not effect(name), f"{name} does not turn off"
        # A key held down: slow to repeat, it writes one letter; quick, many
        letters = {}
        for how, wait in (("slow", 2000), ("quick", 200)):
            settings("input", "apply", keyboard={"repeatDelay": wait, "repeatRate": 40}); time.sleep(.5)
            ana(f"systemd-run --user -q konsole -e sh -c 'read x; echo \"$x\" >/tmp/held-{how}'"); photo(f"22-held-{how}", 6)
            held = 900 if how == "slow" else 1800      # always less than the slow wait: on a slow computer the window falls behind
            machine.send_monitor_command(f"sendkey j {held}"); time.sleep(held / 1000 + .5); machine.send_key("ret")
            machine.wait_until_succeeds(f"test -s /tmp/held-{how}", timeout=10); letters[how] = len(machine.succeed(f"cat /tmp/held-{how}").strip())
        print("HELD", letters); assert letters["slow"] == 1 and letters["quick"] > 5, f"The keyboard does not repeat as asked: {letters}"
    with subtest("The screen turns off by itself"):
        dark = lambda: len(set(frame())) < 8
        settings("power", "apply", ac={"screenOffMs": 10000, "suspendMin": 0}, lockMin=0); time.sleep(2)
        machine.send_key("shift"); assert not dark(), "The screen was already off"
        end = time.monotonic() + 40
        while not dark() and time.monotonic() < end: time.sleep(1)
        assert dark(), "The screen stays on: " + ana("cat ~/.config/powerdevilrc", True)
        machine.send_key("shift"); time.sleep(2); assert not dark(), "The screen does not come back"
        settings("power", "apply", ac={"screenOffMin": 0, "suspendMin": 0})
    with subtest("And after restarting"):
        machine.shutdown(); machine.start(); greeter_ready(); photo("23-greeter", 6)
        assert '"twelve":true' in machine.succeed("cat /var/lib/nakar/login/ana"), "The login screen does not know how Ana reads the time"
        assert machine.succeed("hostname").strip() == "perla", "The name is lost when restarting"
        assert "Madrid" in machine.succeed("readlink -f /etc/localtime"), "The time zone is lost when restarting"
        log_in(); machine.wait_until_succeeds("su - ana -c 'XDG_RUNTIME_DIR=/run/user/1000 systemctl --user is-active nakar-desktop'", timeout=60); photo("24-english", 9, True)
        assert "LANG=en_US" in ana("systemctl --user show-environment"), "The language does not change when signing in again"
if PART == "finger":
    READER = "/run/fprintd/reader"
    def reader(order): machine.succeed(f"printf '%s' '{order}' | socat -t1 - UNIX-CONNECT:{READER}")
    def settings_finger(action, out, **what):
        ana(f"echo {shlex.quote(json.dumps(what))} | systemd-run --user -q --wait --pipe nakar settings account {action} >/tmp/{out} 2>&1 &")
    ready = lambda: '"ready":true' in ana("systemd-run --user -q --wait --pipe nakar settings account finger {}")
    with subtest("A computer with a reader and no finger yet"):
        nako_ready(); key("esc", 2); assert not ready(); photo("30-desktop", 1)
        shown = ana("systemd-run --user -q --wait --pipe nakar settings account show {}"); assert '"present":true' in shown, shown
        # Without fingers nothing changes: an empty password is a wrong one, and it says so at once
        began = time.monotonic(); machine.fail("su - ana -c 'echo | sudo -S -k true'"); assert time.monotonic() - began < 8, "sudo waits for a finger nobody has"
    with subtest("It learns a finger, with the password first"):
        settings_finger("fingerprint_register", "learn", finger="right-index-finger"); time.sleep(4); photo("31-password", 1)
        machine.send_chars("ana\n"); machine.wait_until_succeeds("grep -q ready /tmp/learn", timeout=20)
        reader("RETRY 3"); time.sleep(.5)
        for _ in range(12):
            if "enroll-completed" in machine.succeed("cat /tmp/learn"): break
            reader("SCAN mine"); time.sleep(.6)
        machine.wait_until_succeeds("grep -q 'enrolled.*right-index-finger' /tmp/learn", timeout=10); print("LEARN", machine.succeed("cat /tmp/learn")[:1500]); assert ready()
    with subtest("Permission, with the finger"):
        ana("systemd-run --user -q sh -c 'pkcheck -u -p $$$$ -a org.freedesktop.policykit.exec && touch /tmp/allowed'"); time.sleep(4); photo("32-asks", 1)
        reader("SCAN other"); time.sleep(1); photo("33-not-known", 0); machine.fail("test -e /tmp/allowed"); time.sleep(1)
        reader("SCAN mine"); machine.wait_until_succeeds("test -e /tmp/allowed", timeout=10); time.sleep(1); photo("34-allowed", 1)
        # Whoever writes goes to the password, and does not wait for any finger, right or wrong
        ana("systemd-run --user -q sh -c 'pkcheck -u -p $$$$ -a org.freedesktop.policykit.exec && touch /tmp/allowed-too'"); time.sleep(4)
        machine.send_chars("bad\n"); time.sleep(5); photo("35-wrong", 1); began = time.monotonic(); machine.send_chars("ana\n"); machine.wait_until_succeeds("test -e /tmp/allowed-too", timeout=10)
        print("WRITES", time.monotonic() - began); assert time.monotonic() - began < 6
        # and closing the window leaves the reader free at once
        ana("systemd-run --user -q sh -c 'pkcheck -u -p $$$$ -a org.freedesktop.policykit.exec'"); time.sleep(4); machine.send_key("esc"); time.sleep(1.5); machine.fail("pgrep -f fprintd-verif[y]")
    with subtest("sudo, with the finger"):
        # From inside her session, as a terminal does: whoever is not sitting at the computer is not offered the reader
        sudo = lambda what, keys: ana(f"""systemd-run --user -q sh -c "({keys}) | script -qec '/run/wrappers/bin/sudo -k touch /tmp/{what}' /dev/null >/tmp/says-{what} 2>&1" """)
        sudo("by-finger", "sleep 12"); time.sleep(3); reader("SCAN mine"); machine.wait_until_succeeds("test -e /tmp/by-finger", timeout=10); print("SUDO", machine.succeed("cat /tmp/says-by-finger"))
        sudo("by-hand", "sleep 3; echo; sleep 2; echo ana; sleep 3"); machine.wait_until_succeeds("test -e /tmp/by-hand", timeout=12); print("SUDO", machine.succeed("cat /tmp/says-by-hand"))
    with subtest("The lock screen opens with the finger"):
        machine.succeed("loginctl lock-sessions"); machine.wait_until_succeeds("pgrep -f [k]screenlocker_greet", timeout=20); machine.wait_until_succeeds("journalctl -b --no-pager | grep -q 'Authenticator changed'", timeout=15); time.sleep(2); photo("36-lock", 1); time.sleep(2)
        reader("SCAN other"); time.sleep(.7); photo("37-not-known", 0); machine.succeed("pgrep -f [k]screenlocker_greet"); time.sleep(2)
        reader("SCAN mine"); machine.wait_until_fails("pgrep -f [k]screenlocker_greet", timeout=15); photo("38-back", 2)
        # and the password is still good
        machine.succeed("loginctl lock-sessions"); machine.wait_until_succeeds("pgrep -f [k]screenlocker_greet", timeout=20); time.sleep(4)
        for _ in range(3):
            machine.send_chars("ana\n")
            if machine.execute("timeout 6 sh -c 'while pgrep -f [k]screenlocker_greet; do sleep .2; done'")[0] == 0: break
        machine.fail("pgrep -f [k]screenlocker_greet")
    with subtest("And it forgets it"):
        settings_finger("fingerprint_delete", "forget", finger="right-index-finger"); time.sleep(4); machine.send_chars("ana\n"); time.sleep(3)
        print("FORGET", machine.succeed("cat /tmp/forget")[-600:]); assert not ready()
print("MEMORY\n" + machine.succeed("free -m; ps -eo rss,comm --sort=-rss | head -20"))
print("NOTICES\n" + ana("journalctl --user -b -p warning --no-pager -o cat | sort | uniq -c | sort -rn | cut -c1-240 | head -60"))
with subtest("Nothing crashed"):
    # The permissions are written in JavaScript: a mistake there leaves everyone without them, and says so only here
    machine.fail("journalctl -b --no-pager | grep 'Error evaluating admin rules'")
    print("CRASHES\n" + machine.execute("coredumpctl list --no-pager")[1])
    assert "SIG" not in machine.execute("coredumpctl list --no-pager")[1], "Some program crashed"

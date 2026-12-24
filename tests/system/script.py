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


# Two machines share the work and run at the same time: `keys` and `life`. Both must get in and end without a crash.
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
        machine.wait_until_succeeds("su - ana -c 'XDG_RUNTIME_DIR=/run/user/1000 systemctl --user show nakar-welcome -p Result -p ExecMainStatus -p ExecMainExitTimestampMonotonic' | grep -v '=0$' | grep Monotonic", timeout=30); photo("03b-presentation", 5)
        machine.fail("pgrep -f [a]pps.welcome"); machine.send_key("esc"); photo("03c-saltada", 4)
        ana("systemctl --user start nakar-welcome"); photo("03d-no-returns", 2, True)
    with subtest("The keys are ours"):
        print("SHORTCUTS\n" + ana("cat ~/.config/kglobalshortcutsrc"))
        key("meta_l"); photo("04-start", 3)
        machine.send_chars("cole"); photo("05-search", 2)
        key("ret"); photo("06-collection", 4)
        # One window of each kind: ours, one with the system bar, and one that brings its own
        ana("systemd-run --user -q firefox"); photo("07-firefox", 9)
        ana("systemd-run --user -q konsole"); photo("08-console", 4)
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
else:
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
print("MEMORY\n" + machine.succeed("free -m; ps -eo rss,comm --sort=-rss | head -20"))
print("NOTICES\n" + ana("journalctl --user -b -p warning --no-pager -o cat | sort | uniq -c | sort -rn | cut -c1-240 | head -60"))
with subtest("Nothing crashed"):
    print("CRASHES\n" + machine.execute("coredumpctl list --no-pager")[1])
    assert "SIG" not in machine.execute("coredumpctl list --no-pager")[1], "Some program crashed"

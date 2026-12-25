# NEEDS: THEME=drawn LIMIT=110
# The lock and the sign-in screen drawn by a theme: in KDE's and SDDM's own programs, in test mode. Nothing real is ever locked.
rc() { sed -n "s/^$1=//p" "$HOME/.config/kscreenlockerrc"; }
colour() { photo "$1"; python3 -c 'import sys; from PIL import Image; print("#%02x%02x%02x" % Image.open(sys.argv[1]).convert("RGB").getpixel((9, 420)))' "$OUT/$1.png"; }
SYSTEM=/run/current-system/sw; SHELLS="$HOME/.local/share/plasma/shells"; LOCK="$SHELLS/org.nakar.lock/contents/lockscreen"
export QT_FORCE_STDERR_LOGGING=1 QML2_IMPORT_PATH="${NAKAR_LANGUAGES:+${NAKAR_LANGUAGE_QT:-}/lib/qt-6/qml:}$SYSTEM/lib/qt-6/qml"
mkdir -p "$SHELLS"; cp -r --no-preserve=mode "$REPO/lock/org.nakar.lock" "$SHELLS/"; mkdir -p "$LOCK/fonts"; cp "$REPO"/themes/tide/fonts/Figtree-{Regular,Bold}.ttf "$LOCK/fonts/"
GREET=$(command -v kscreenlocker_greet || echo $SYSTEM/libexec/kscreenlocker_greet)
lock() { PLASMA_DEFAULT_SHELL=org.nakar.lock XDG_DATA_DIRS="$HOME/.local/share:$SYSTEM/share" "$GREET" --testing --shell org.nakar.lock >"$OUT/$1.log" 2>&1 & G=$!; sleep 2.5; }
stop() { kill $G; wait $G 2>/dev/null; }

check "says who draws the lock" '/Lock.qml$' rc view
check "and with its first style" '^plain$' rc choice
lock plain; check "the theme's lock is the one seen" '#0000ff' colour plain
check "with its texts, in the person's language" '"place":"lock","choice":"plain","hello":"HOLA"' cat "$OUT/plain.log"
key 30; key 31; check "it knows how much is typed, not what" '"typed":2' grep DRAWN "$OUT/plain.log"
key 28; check "and that it was wrong" 'DRAWN refused false' cat "$OUT/plain.log"; stop

nakar desktop gallery lock theme:warm >/dev/null; check "another style of the theme" '^warm$' rc choice
lock warm; check "is seen" '#ff8000' colour warm; stop
nakar desktop gallery lock theme:lost >/dev/null; check "one that says it failed" '^lost$' rc choice
lock lost; no "leaves the place to ours" '#0000ff' colour lost; check "which works" 'on the lock' echo "$(kill -0 $G && echo on the lock)"; stop
echo 'Item { this is not a view }' >"$HOME/Broken.qml"; sed -i "s|^view=.*|view=$HOME/Broken.qml|" "$HOME/.config/kscreenlockerrc"
lock broken; check "one that does not load, too" "the theme's view does not load; ours is used" cat "$OUT/broken.log"; kill -0 $G && ok "and the lock stays" || ko "and the lock stays" "it went away"; stop

# ── the fingerprint reader, a made-up one: it only says what the real service would ──
if python3 -c 'import dbus' 2>/dev/null; then
    cat >"$HOME/reader.py" <<'E'
import ctypes, re, time, dbus, dbus.service, dbus.lowlevel as low
from dbus.mainloop.glib import DBusGMainLoop
DBusGMainLoop(set_as_default=True)
glib = ctypes.CDLL(re.search(r"/\S*libglib-2\.0\S*", open("/proc/self/maps").read())[0])
bus = dbus.SessionBus(); mine = dbus.service.BusName("net.reactivated.Fprint", bus); path = "/net/reactivated/Fprint/Device/3"
class Manager(dbus.service.Object):
    @dbus.service.method("net.reactivated.Fprint.Manager", out_signature="o")
    def GetDefaultDevice(self): return dbus.ObjectPath(path)
manager = Manager(bus, "/net/reactivated/Fprint/Manager")
def rest(seconds):
    end = time.time() + seconds
    while time.time() < end: glib.g_main_context_iteration(None, 0); time.sleep(.01)
def say(iface, name, kinds, *what):
    m = low.SignalMessage(path, iface, name); m.append(*what, signature=kinds); bus.send_message(m); bus.flush()
def finger(on): say("org.freedesktop.DBus.Properties", "PropertiesChanged", "sa{sv}as", "net.reactivated.Fprint.Device", {"finger-present": on}, [])
rest(4); finger(True); rest(.6); finger(False); say("net.reactivated.Fprint.Device", "VerifyStatus", "sb", "verify-no-match", False); rest(.5)
E
    nakar desktop gallery lock theme:plain >/dev/null; sed -i 's|^        finger: .*|        finger: true|; s|if (kind !== 0) {.*|if (kind !== 0) return|' "$LOCK/LockScreen.qml"
    python3 "$HOME/reader.py" & R=$!; DBUS_SYSTEM_BUS_ADDRESS=$DBUS_SESSION_BUS_ADDRESS lock finger; wait $R
    check "a finger on the reader is told, and that it is not known" 'touching true.*touching false.*refused true' bash -c 'grep -o "DRAWN [tr].*" "$1" | tr "\n" " "' - "$OUT/finger.log"; stop
else echo "  · no way to make up a fingerprint reader here: it was not tried"; fi

nakar desktop gallery lock nakar:poster >/dev/null; no "choosing one of NakarOS puts the theme aside" . rc view

# ── signing in ──
login() { "$SDDM" --test-mode --theme "$HOME/login" >"$OUT/$1.log" 2>&1 & G=$!; sleep 2.5; }
export NAKAR_FACES_DIR="$HOME/faces" NAKAR_PEOPLE_DIR="$HOME/people" QML_XHR_ALLOW_FILE_READ=1 ME=$(id -un)
nakar desktop gallery lock theme:warm >/dev/null
check "for signing in, the theme has to be asked for" '"can":true,"ok":true,"on":false' nakar desktop login-face show
# What `login-face on` leaves in the room. Copying it is the system's part, and here nobody is an administrator
room="$NAKAR_PEOPLE_DIR/$(id -u)/nakar-face"; mkdir -p "$room" -m 700
echo '{"view":"Lock.qml","theme":"drawn","words":{"HELLO":"HOLA"},"files":["Lock.qml","lock/Hue.qml"]}' >"$room/face.json"; cp "$REPO/tests/base/drawn/Lock.qml" "$room/0"; cp "$REPO/tests/base/drawn/lock/Hue.qml" "$room/1"
nakar desktop login-face keep "$ME" >/dev/null; mkdir -p "$HOME/.config/nakar" "$HOME/modes"; : >"$HOME/.config/nakar/login-face"
check "and once kept, it is on" '"on":true' nakar desktop login-face show
SDDM=${SDDM_GREETER:-$(command -v sddm-greeter-qt6 || ls /nix/store/*-sddm-unwrapped-*/bin/sddm-greeter-qt6 2>/dev/null | tail -1)}
if [[ -z $SDDM ]]; then echo "  · SDDM is not here: signing in was not tried"; else
    mkdir -p "$HOME/login"; cp -r --no-preserve=mode "$REPO"/login/. "$HOME/login/"; cp "$REPO/components/Nakar/Parts/Strokes.js" "$REPO/lock/org.nakar.lock/contents/lockscreen/Facts.qml" "$HOME/login/"; cp -r "$REPO/themes/tide/fonts" "$REPO/themes/tide/wallpapers" "$HOME/login/"
    sed -i "s|^modes=.*|modes=$HOME/modes|; s|^faces=.*|faces=$NAKAR_FACES_DIR|" "$HOME/login/theme.conf"
    sed -i 's|^    property int who: .*|    property int who: { for (let i = 0; i < people; i++) if (faces.itemAt(i)?.login === "'"$ME"'") return i; return 0 }|' "$HOME/login/Main.qml"
    echo '{"mode":"dark"}' >"$HOME/modes/$ME"
    login ours; no "our screen loads" 'embedded theme' cat "$OUT/ours.log"; no "nobody asked: ours" '#ff8000' colour ours; no "and the theme is not even read" DRAWN cat "$OUT/ours.log"; stop
    echo '{"mode":"dark","face":"warm"}' >"$HOME/modes/$ME"
    login face; check "asked for: the theme's" '#ff8000' colour face; check "with what it needs" '"place":"login","choice":"warm","hello":"HOLA","person":true' grep DRAWN "$OUT/face.log"
    key 30; key 31; key 32; check "and the password goes to it" '"typed":3' grep DRAWN "$OUT/face.log"; key 28; check "which is sent" '"checking":true' grep DRAWN "$OUT/face.log"; stop
    echo 'nothing { good' >"$NAKAR_FACES_DIR/$ME/Lock.qml"
    login torn; check "if it does not load, ours" "the theme's view does not load; ours is used" grep Login: "$OUT/torn.log"; no "is what is seen" '#ff8000' colour torn; stop
fi
nakar desktop login-face off >/dev/null; check "and it can be taken off" '"on":false' nakar desktop login-face show
grep -hE 'TypeError|ReferenceError|is not a type|Unable to assign|Cannot assign|Binding loop' "$OUT"/{plain,warm,lost,ours,face}.log 2>/dev/null | grep -v 'org.kde' | sort -u | head -5 | sed 's/^/  ✘ /'

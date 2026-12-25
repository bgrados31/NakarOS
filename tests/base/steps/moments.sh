# NEEDS: ENTERS=1
# What a theme shows when signing in, when the desktop loads and when leaving.
now() { ipc moments status; }
check "signing in, it says hello" '"last":"enter"' now
no "and it goes away by itself" '"now":"enter"' now
check "the bar and the dock waited for it, not for the clock" '"late":false' now
[ -s "$XDG_RUNTIME_DIR/nakar-entered" ] && ok "only once per session" || ko "only once per session" "no mark"

# Loading: the theme that arrives covers the change
cp -r --no-preserve=mode "$NAKAR_DATA/themes/tide" "$HOME/other"
python3 - "$HOME/other/theme.json" <<'P'
import json, sys
t = json.load(open(sys.argv[1])); t["moments"] = {"reload": "Moment.qml"}; t["name"] = "Other"; json.dump(t, open(sys.argv[1], "w"))
P
ipc theme set "$HOME/other" >/dev/null; check "another theme covers the change" '"now":"reload"' now
sleep .8; photo reload; no "and uncovers it when it is ready" '"now":"reload"' now
check "the new theme is there" '"theme":"other","has":\["reload"\]' now

# Off, one by one and only in that theme
check "it can be turned off" '"off":\["reload"\]' nakar desktop themes moment other reload off
check "the desktop finds out" '"has":\[\]' now
ipc theme set tide >/dev/null; check "in the other theme it is still on" '"theme":"tide","has":\["enter","reload","leave"\]' now
no "the desktop is back" '"now":"reload"' now
ipc theme set "$HOME/other" >/dev/null; check "without it, it changes at once" '"theme":"other"' now; no "and nothing covers it" '"now":"reload"' now
ipc theme set tide >/dev/null; check "back" '"now":"reload"' now; key Escape; no "any key skips it" '"now":"reload"' now
nakar desktop moment enter; check "it can be seen from Settings" '"now":"enter".*"trying":true' now; sleep .8; photo enter; no "and it goes" '"now":"enter"' now

# A view that covers by itself: the theme waits until it says nothing is seen, and it is told when to open
cp -r --no-preserve=mode "$HOME/other" "$HOME/door"; cat >"$HOME/door/Moment.qml" <<'Q'
import QtQuick
Item {
    id: root
    property var nakar
    property string kind; property string what; property bool ready
    readonly property bool curtain: true
    property bool covered: false
    property bool closing: false
    readonly property int fade: 900
    signal done()
    Timer { running: true; interval: 700; onTriggered: { console.log("door: shut over", nakar.theme.name); root.covered = true } }
    Timer { running: root.covered && root.ready; interval: 300; onTriggered: root.done() }
    onClosingChanged: console.log("door: opens over", nakar.theme.name)
    Rectangle { width: parent.width; height: parent.height * (root.covered && !root.closing ? 1 : .5); color: "#204080" }
}
Q
sed -i 's/"name": "Other"/"name": "Door"/' "$HOME/door/theme.json"
said() { cat "$OUT/shell.log"; }
ipc theme set "$HOME/door" >/dev/null; sleep .45; photo door-half; check "a curtain covers it by itself" '"now":"reload"' now
check "the theme waits for it" 'door: shut over [Tt]ide' said; check "it is told when to open" 'door: opens over [Dd]oor' said
check "it stays while it opens" '"now":"reload".*"over":true' now; no "and then it goes" '"now":"reload"' now
ipc theme set tide >/dev/null; sleep 1.5

# Leaving: whoever asks, the theme says goodbye first
ask() { python3 -c 'import os,socket,sys; s=socket.socket(socket.AF_UNIX); s.connect(os.environ["XDG_RUNTIME_DIR"]+"/nakar-shell.sock"); s.sendall(b"call "+sys.argv[1].encode()+b" {\"id\":1}\n"); print(s.recv(4096).decode())' "$1"; }
check "asking to leave is answered" '"ok":true' ask session.logout
check "the theme says goodbye" '"now":"leave","what":"logout","over":false' now
sleep .8; photo leave
check "and then it leaves" '"over":true' now
check "for real" 'session logout' st

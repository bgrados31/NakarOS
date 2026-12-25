# NEEDS: LIMIT=70
# A theme draws another figure in the place of Nako: it is told what happens, the person chooses which, and Nako comes back if it fails.
T=$HOME/.local/share/nakar/themes/probe; mkdir -p "$(dirname "$T")"; cp -r "$NAKAR_DATA/themes/tide" "$T"
sets() { jq "$1" "$T/theme.json" >"$T/t" && cp "$T/t" "$T/theme.json"; ipc theme set "$T"; }
cat >"$T/Pet.qml" <<'X'
import QtQuick
Rectangle {
    required property var nakar
    required property var rig
    readonly property bool signs: true
    property string log: ""
    color: rig.figure === "owl" ? "#8844cc" : "#cc8844"; radius: 12; scale: rig.held ? 1.2 : 1
    Connections { target: rig; function onBegan(g) { log += g + " " } function onSigned(s) { log += "[" + s + "] " } }
    onLogChanged: console.log("PET", rig.figure, log)
}
X
sets 'del(.moments)|.mascot={view:"Pet.qml",figures:[{id:"cat",name:"Cat"},{id:"owl",name:"Owl"}],without:["wave","burrow"],phrases:{call:["Meow?"]}}'; sleep .8
check "the theme brings two figures" '"view":true,"figure":"cat","name":"Cat"' ipc mascot status
ipc mascot call; sleep 1.5; check "it goes out drawn by the theme" '"drawn":true' ipc mascot status; check "with its phrases" 'Meow' ipc mascot status; photo cat
ipc mascot quiet; ipc mascot prank tracks; sleep 1; for _ in {1..30}; do [[ $(ipc mascot status) == *'"landed":true'* ]] && break; sleep .2; done; dug=; for _ in {1..8}; do ipc mascot prank tracks; sleep .5; [[ $(ipc mascot status) == *'"landed":false'* ]] && dug=1; done; check "asked not to, it never burrows: it walks" '^$' echo "$dug"
ipc mascot figure owl >/dev/null; check "the person chooses the other" '"figure":"owl","name":"Owl"' ipc mascot status
check "and it is remembered" 'owl' cat "$XDG_STATE_HOME/nakar/themes/probe.json"
check "one that does not exist, no" 'false' ipc mascot figure dog; sleep .6; photo owl
echo '{"look":"soft"}' >"$XDG_CONFIG_HOME/nakar/mascot.json"; check "with another style, Nako" '"look":"soft",.*"view":false' ipc mascot status
echo '{"enabled":true}' >"$XDG_CONFIG_HOME/nakar/mascot.json"; ipc mascot home; sleep 3
echo 'Rectangle { broken' >"$T/Pet.qml"; ipc theme set "$T"; sleep .8; ipc mascot call; sleep 1.5; check "a figure that fails leaves its place to Nako" '"drawn":false' ipc mascot status; photo nako
sets '.mascot.view="../Pet.qml"'; check "an invalid view is rejected" '"error":"[^"]' ipc theme status

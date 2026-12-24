# The widgets of each theme: placing them, moving them with the mouse, stretching them, adjusting them, hiding them and using those from another theme.
W=$XDG_CONFIG_HOME/nakar/widgets.json
T=$XDG_DATA_HOME/nakar/themes; mkdir -p "$T"
cp -r --no-preserve=mode "$NAKAR_DATA/base/template" "$T/one"; cp -r "$T/one" "$T/two"
jq '.name="Dos" | .widgets=[]' "$T/one/theme.json" >"$T/two/theme.json"
w() { ipc widgets status; }
which_one() { w | jq -c --arg u "$1" '.list[] | select(.use==$u)'; }

ipc theme set "$T/one"; check "a theme brings its own" 'theme:one/Welcome' w; check "and NakarOS's" 'nakar:Clock' w
check "its own was loaded" '"up":true' which_one theme:one/Welcome; check "and the clock" '"up":true' which_one nakar:Clock; sleep .6
nakar desktop widgets put one nakar:Clock '{"above":true}' >/dev/null; check "the first external change arrives live" '"above":true' which_one nakar:Clock; nakar desktop widgets remove one nakar:Clock >/dev/null; sleep .3
right 1200 60; sleep .5; photo menu; click 1240 90; check "the menu opens its card" '"selected":"theme:one/Welcome"' w; sleep .7; photo edit
drag 1200 60 700 440; sleep .3; check "dragged to center, snaps to center" '"x":"center","y":"center"' which_one theme:one/Welcome; photo moved
check "is saved for this theme" 'theme:one/Welcome' cat "$W"
key 1; sleep .2; click 100 80; sleep .4; check "picks another" '"selected":"nakar:Clock"' w; sleep .4; photo options
drag 444 154 604 204; check "stretches from the corner" '"width":5[0-9][0-9]' which_one nakar:Clock
key 111; check "Del hides it" '"on":false' which_one nakar:Clock; check "and the editor stays" '"editing":true' w; sleep .5; photo hidden
key 1; check "Esc termina" '"editing":false' w

ipc theme set "$T/two"; check "the other theme does not notice" '"list":\[\]' w
nakar desktop widgets put two theme:one/Welcome '{"x":"left","y":"bottom"}' | jq -c '.themes[]|select(.id=="two").widgets' >"$OUT/dos.txt"
check "uses the first one's" '"up":true' which_one theme:one/Welcome; sleep .6; photo shared
nakar desktop widgets put two nakar:Clock '{"options":{"format":"HH:mm","date":false},"x":"center"}' >/dev/null; check "options arrive live" '"format":"HH:mm"' which_one nakar:Clock
mkdir -p "$T/two/faces"; printf 'import QtQuick\nRectangle { required property var w; color: "#c8325a"; Text { anchors.centerIn: parent; text: w.hour; color: "white"; font.pixelSize: 60 } }' >"$T/two/faces/Clock.qml"
jq '.faces={"nakar:Clock":"faces/Clock.qml"}' "$T/two/theme.json" >"$HOME/n" && mv "$HOME/n" "$T/two/theme.json"; ipc theme set "$T/two"; sleep 1; photo face
printf 'import QtQuick\nItem { roto' >"$T/two/faces/Clock.qml"; ipc theme set "$T/two"; sleep .8; check "with a broken face the widget's is shown" '"up":true' which_one nakar:Clock; photo face-broken
nakar desktop widgets put two nakar:Clock '{"x":"up"}' >/dev/null 2>&1 && ko "rejects what is invalid" "" || ok "rejects what is invalid"
nakar desktop widgets restore two >/dev/null; check "restoring leaves the theme as it came" '"list":\[\]' w
ipc theme set "$NAKAR_DATA/themes/tide"; check "Tide stays the same" '"name":"Tide"' ipc theme status

# NEEDS: SIZE=960x600
# The widgets and the scene of a theme drawn for one screen width.
mkdir -p "$HOME/drawn/widgets/Plate"
for v in Bar:ff0000 Dock:0000ff; do printf 'import QtQuick\nRectangle { required property var nakar; color: "#%s" }\n' "${v#*:}" >"$HOME/drawn/${v%:*}.qml"; done
printf 'import QtQuick\nItem { required property var nakar; Rectangle { x: 300; y: 300; width: 60; height: 40; color: "#ff00ff" } }\n' >"$HOME/drawn/Scene.qml"
# They are placed and sized in pixels of the drawing, and one with gaps lets the clicks of the gap go to the wallpaper
cat >"$HOME/drawn/widgets/Plate/Plate.qml" <<'Q'
import QtQuick
import Quickshell
Item {
    id: plate
    required property var nakar
    property var options: ({})
    property point corner
    onCornerChanged: console.info("corner", corner.x, corner.y)
    property Region hit: Region { width: plate.width * plate.nakar.theme.scaling(plate.QsWindow.window?.screen) / 2; height: 999 }
    Rectangle { width: parent.width; height: parent.height; color: "#00ff00" }
    MouseArea { width: parent.width; height: 20; acceptedButtons: Qt.RightButton; onClicked: plate.nakar.toggleLauncher() }
}
Q
echo '{"api":1,"name":"Plate","icon":"grid","width":200,"height":100}' >"$HOME/drawn/widgets/Plate/widget.json"
printf '{"api":1,"name":"Placed","design":1920,"layout":{"bar":{"edge":"top","size":50},"dock":{"edge":"right","size":60}},"views":{"bar":"Bar.qml","dock":"Dock.qml","scene":"Scene.qml"},"widgets":[{"use":"widgets/Plate.qml","width":200,"height":100,"x":"right","y":"top","margin":0,"dx":100,"dy":40}]}' >"$HOME/drawn/theme.json"
ipc theme set "$HOME/drawn" >/dev/null; check "a theme with a widget and a scene" '"name":"Placed","error":""' ipc theme status; sleep 1; photo placed
where() { python3 -c 'import sys; from PIL import Image
i = Image.open(sys.argv[1]).convert("RGB"); c = tuple(bytes.fromhex(sys.argv[2])); w, h = i.size
p = [(x, y) for y in range(h) for x in range(w) if all(abs(a - b) < 9 for a, b in zip(i.getpixel((x, y)), c))]
print(*(min(a), max(a) + 1) if (a := [q[0] for q in p]) else (0, 0), *(min(b), max(b) + 1) if (b := [q[1] for q in p]) else (0, 0))' "$OUT/$1.png" "$2"; }
# on half the width: 960 - 30 of the dock - 50 of its place - 100 wide
check "the widget is half as big, and at half the distance" '^780 880 45 95$' where placed 00ff00
check "and it knows where it is on the screen" 'corner 780 45$' grep -a "corner 780" "$OUT/shell.log"
check "the scene is drawn over the wallpaper" '^300 360 300 340$' where placed ff00ff
right 800 50; check "the widget uses the right button if it wants to" '^open$' ipc launcher status; ipc launcher toggle; sleep .3
right 800 85; sleep .5; click 840 115; check "and otherwise its menu opens" '"editing":true,"selected":"theme:drawn/Plate"' ipc widgets status
drag 830 70 430 270; sleep .3; check "dragged in the pixels of the drawing" '"dx":[0-9-]*,"dy":[0-9-]*,"width":200,"height":100' ipc widgets status; ipc widgets done; sleep .5; photo dragged
check "it lands where it was left" '^380 480 24[56] 29[56]$' where dragged 00ff00
right 460 270; sleep .5; photo gap; click 540 266; check "its gap is for the wallpaper, with the menu of the desktop" '"panel":"background"' ipc panel status
# What its widgets are called comes from the languages of the theme, too
mkdir -p "$HOME/drawn/languages" "$HOME/.local/share/nakar/themes"; echo '{"Plate":"Placa"}' >"$HOME/drawn/languages/${LANG%%[_.]*}.json"; ln -s "$HOME/drawn" "$HOME/.local/share/nakar/themes/drawn"
check "its name, in the language of the person" '"name": *"\(Placa\)"' nakar desktop widgets list

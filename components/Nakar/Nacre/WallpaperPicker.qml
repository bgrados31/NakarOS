import QtQuick
import Quickshell
import Quickshell.Io
import Nakar.Parts

// The theme's wallpapers and, if present, the user's image. `list`: [{ id, name, day, night }] with full URLs.
// Ones with a circle switch automatically in dark mode. Picking one fires picked("theme:ID") or picked(path).
Item {
    id: root
    property var list: []
    property string chosen: ""           // "theme:ID", a path, or nothing (the first one)
    property string own: ""              // the last custom image: path
    property string ownStill: ""         // if it is a video, its still frame
    property real want: 200
    property real tall: Math.round(cols.w * 0.58)
    property bool loose: true            // no panel around it: its edges match the window's
    signal picked(string id)
    readonly property var all: list.map(w => ({ id: "theme:" + w.id, name: w.name, a: w.day, b: w.night || "", film: film(w.day) || !!w.video }))
        .concat(own ? [{ id: own, name: qsTr("Your picture"), a: ownStill || (film(own) ? first : url(own)), b: "", film: film(own) }] : [])
    // The first picture of one's own video, where the desktop also keeps it (base/Scenery.qml)
    property string first: ""
    readonly property string kept: (Quickshell.env("XDG_CACHE_HOME") || Quickshell.env("HOME") + "/.cache") + "/nakar/background-" + Qt.md5(own) + ".jpg"
    function url(p) { return "file://" + p.split("/").map(encodeURIComponent).join("/"); }
    onOwnChanged: look()
    Component.onCompleted: look()
    function look() { first = ""; frame.running = false; frame.running = own !== "" && !ownStill && film(own); }
    Process {
        id: frame
        command: ["sh", "-c", 'mkdir -p "${2%/*}"; [ -s "$2" ] || ffmpeg -v error -y -i "$1" -frames:v 1 "$2"', "sh", root.own, root.kept]
        onExited: code => { if (code === 0) root.first = root.url(root.kept); }
    }
    function film(u) { return /\.(mp4|webm|mkv|mov|avi|m4v|wmv|flv|mpe?g|ogv|3gp|ts|gif)$/i.test(u); }
    function still(u) { return film(u) ? u.replace(/\.\w+$/, ".jpg") : u; }
    width: parent ? parent.width : 0
    height: implicitHeight
    implicitHeight: cols.tall(all.length, tall + 32)
    Columns { id: cols; width: root.width; want: root.want; least: 2; count: root.all.length }
    Repeater {
        model: root.all
        Item {
            id: one
            required property var modelData
            required property int index
            readonly property bool on: root.chosen === modelData.id || !root.chosen && index === 0
            x: cols.cellX(index); y: cols.cellY(index, root.tall + 32)
            width: cols.w; height: root.tall + 32
            objectName: root.loose ? "edge" : ""
            activeFocusOnTab: true
            Accessible.role: Accessible.RadioButton; Accessible.name: modelData.name; Accessible.checked: on
            Keys.onSpacePressed: root.picked(modelData.id)
            Keys.onReturnPressed: root.picked(modelData.id)
            RoundImage { id: day; width: parent.width; height: root.tall; radius: Theme.r(18); pixels: 480; seed: one.modelData.name; source: root.still(one.modelData.a) }
            Rectangle { anchors.fill: day; radius: Theme.r(18); color: "transparent"; border { width: one.on || one.activeFocus ? 3 : 1; color: one.on || one.activeFocus ? Theme.red : Theme.creamA(mouse.containsMouse ? 0.3 : 0.08) } }
            Item {
                visible: one.modelData.b !== "" && one.modelData.b !== one.modelData.a
                anchors { right: day.right; bottom: day.bottom; margins: 10 } width: 40; height: 40
                RoundImage { anchors.fill: parent; radius: Theme.r(20); pixels: 160; source: parent.visible ? root.still(one.modelData.b) : "" }
                Rectangle { anchors.fill: parent; radius: Theme.r(20); color: "transparent"; border { width: 2; color: "#ccffffff" } }
            }
            Rectangle { visible: one.modelData.film; x: 10; y: 10; width: 26; height: 26; radius: Theme.r(13); color: "#73000000"; VIcon { anchors.centerIn: parent; name: "play"; size: 14; color: "#ffffff" } }
            Rectangle { visible: one.on; anchors { right: day.right; top: day.top; margins: 10 } width: 26; height: 26; radius: Theme.r(13); color: Theme.red; VIcon { anchors.centerIn: parent; name: "check"; size: 15; color: Theme.redText } }
            Say { y: root.tall + 8; width: parent.width; size: 13.5; strong: one.on ? 680 : 560; text: one.modelData.name }
            MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.picked(one.modelData.id) }
        }
    }
}

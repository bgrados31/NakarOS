// How something openable looks: the app icon, the photo itself, or a stroke over its kind's color.
import QtQuick
import org.kde.kirigami as Kirigami
import Nakar.Parts
import Nakar.Nacre

Item {
    id: root
    property string icon: ""       // from the icon theme (apps)
    property string stroke: ""       // from ours (commands, calculations, internet)
    property string file: ""     // path or name (files)
    property bool folder: false
    property real size: 32
    readonly property string family: folder ? "dir" : Kinds.of(file.split(".").pop().toLowerCase())
    readonly property bool photo: file.startsWith("/") && /\.(png|jpe?g|webp|gif|bmp)$/i.test(file)
    width: size; height: size
    Kirigami.Icon { anchors.fill: parent; visible: root.icon !== ""; source: root.icon; fallback: "application-x-executable" }
    Rectangle {
        visible: root.icon === "" && !mini.list
        anchors.fill: parent; radius: width * .3
        readonly property color tone: root.stroke ? Theme.cream : Kinds.tint(root.family, "")
        color: Theme.fade(tone, root.stroke ? .09 : Theme.dark ? .22 : .34)
        VIcon { anchors.centerIn: parent; size: root.size * .58; name: root.stroke || Kinds.glyph(root.family); color: root.stroke || !Theme.dark ? Theme.cream : Qt.lighter(parent.tone, 1.2) }
    }
    RoundImage {
        id: mini
        readonly property bool list: root.photo && mini.ready
        anchors.fill: parent; visible: list; radius: width * .3
        source: root.photo ? "file://" + root.file.split("/").map(encodeURIComponent).join("/") : ""; pixels: root.size * 2
    }
}

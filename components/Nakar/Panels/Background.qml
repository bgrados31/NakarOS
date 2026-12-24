// Pick the wallpaper: the theme's, with its night version, and the last custom one.
import QtQuick
import Quickshell
import Nakar.Parts
import Nakar.Nacre

Column {
    id: root
    required property var nakar
    readonly property var f: nakar.wallpaper
    spacing: 12
    Item {
        width: parent.width; height: 38
        Say { anchors.verticalCenter: parent.verticalCenter; title: true; size: 20; text: qsTr("Wallpaper") }
        RoundButton { anchors { right: parent.right; verticalCenter: parent.verticalCenter } size: 36; soft: true; icon: "photos"; label: qsTr("From my photos"); onClicked: { root.nakar.panel = ""; Quickshell.execDetached([root.nakar.bin, "app", "gallery"]) } }
    }
    WallpaperPicker {
        list: root.f.list
        chosen: root.f.chosen
        own: root.f.lastOwn
        ownStill: root.f.path ? root.f.still : ""
        onPicked: id => root.f.set(id)
    }
    Say { width: parent.width; horizontalAlignment: Text.AlignHCenter; quiet: true; size: 13; text: qsTr("Those with a circle switch automatically in dark mode") }
    ThemeGallery {
        width: parent.width
        bin: root.nakar.bin
    }
}

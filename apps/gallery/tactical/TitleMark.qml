import QtQuick
import Nakar.Parts
import "../Media.js" as Media

// The file's name as the theme's title (a screenshot: "SCREENSHOT dd/mm · hh:mm", by its time), with its tier
// triangle (pink for photos, orange for videos) and the kind and extension under it.
Item {
    id: title
    required property var win
    required property var look            // the face: its dimensions
    readonly property var cur: win.cur
    height: 64
    TierMark { y: 5; tint: title.look.tier }
    Title {
        x: 37; y: Theme.angular ? -3 : 2; width: parent.width - 37
        elide: Text.ElideMiddle
        text: !title.cur ? qsTr("No files").toUpperCase() : title.cur.shot ? Media.shotTitle(title.cur.path, title.cur.time) : title.cur.name.replace(/\.\w+$/, "").toUpperCase()
        size: title.win.compact ? 32 : 40
    }
    Row {
        x: 38; y: 36
        spacing: 8
        Text {
            text: !title.cur ? "" : (title.cur.video ? qsTr("Video").toUpperCase() : title.cur.shot ? qsTr("Screenshot").toUpperCase() : qsTr("Photo").toUpperCase()) + (Format.ext(title.cur.path) ? "  ·  " + Format.ext(title.cur.path).toUpperCase() : "")
            color: Theme.creamA(0.6); font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.Medium; font.letterSpacing: 0.5
        }
        // a favourite says so (a click takes the mark off, D too)
        Text {
            visible: !!title.cur && title.win.isFav(title.cur.path)
            text: "★ " + qsTr("Favorite").toUpperCase()
            color: favMouse.containsMouse ? Theme.white : Theme.gold
            font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.Bold; font.letterSpacing: 1
            MouseArea { id: favMouse; anchors.fill: parent; anchors.margins: -4; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: title.win.toggleFav() }
        }
    }
}

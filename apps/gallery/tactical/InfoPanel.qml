import QtQuick
import Nakar.Parts
import ".."

// DATOS DE LA FOTO (I, or the eye diamond): a dark card on the right with what the picture's metadata
// says (nakar photo data: camera, lens, when it was taken, exposure, flash, program, author, place) and, always,
// the file's own size and date. The place opens on a map (OpenStreetMap, in the browser) with a click.
// It stays open from one file to the next; Esc or the × close it. A video shows only the file's rows.
Rectangle {
    id: panel
    required property var win
    required property var look            // the face: its dimensions
    property bool open: false
    readonly property var cur: win.cur
    readonly property alias rows: data.rows
    readonly property alias fileRows: data.fileRows
    readonly property alias reading: data.reading
    readonly property alias mapUrl: data.mapUrl
    function toggle() { open = !open; }
    PhotoData { id: data; win: panel.win; active: panel.open }

    property real maxH: look.height - y - 24     // down to the price box, where there is one beside it
    visible: open && !!cur && !win.showing
    width: Math.min(330, look.width - 2 * panel.look.margin)
    height: Math.min(col.implicitHeight + 36, maxH)
    color: Theme.navA(0.92)
    border.width: 1; border.color: Theme.lineA(0.14)
    clip: true
    Rectangle { width: parent.width; height: 3; color: panel.look.tier }

    // swallow clicks: they are for the panel, not the picture under it (the Flickable takes the wheel)
    MouseArea { anchors.fill: parent; acceptedButtons: Qt.AllButtons }

    // a low window: the rows scroll
    Flickable {
        anchors.fill: parent
        contentHeight: col.implicitHeight + 36
        boundsBehavior: Flickable.StopAtBounds
        clip: true
        Column {
            id: col
            x: 18; y: 18; width: panel.width - 36
            spacing: 6
            Item {
                width: parent.width; height: 30
                Title { text: panel.cur && panel.cur.video ? qsTr("Video info") : qsTr("Photo info"); size: 28 }
                BarButton { anchors.right: parent.right; anchors.verticalCenter: parent.verticalCenter; icon: "close"; tip: qsTr("Close  ·  I"); onActivated: panel.open = false }
            }
            Text {
                visible: !panel.reading && panel.rows.length === 0 && !!panel.cur && !panel.cur.video
                width: parent.width; wrapMode: Text.WordWrap
                text: qsTr("This photo has no camera data").toUpperCase()
                color: Theme.creamA(0.55); font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.DemiBold; font.letterSpacing: 1
            }
            Repeater {
                model: panel.rows.concat(panel.fileRows)
                delegate: DataRow {
                    id: row
                    required property var modelData
                    readonly property bool place: modelData[0] === qsTr("PLACE") && panel.mapUrl !== ""
                    width: col.width; stacked: true; line: false; maxLines: 3
                    name: modelData[0]; value: modelData[1] + (place ? "  ·  " + qsTr("View on map") : "")
                    valueColor: place ? (placeMouse.containsMouse ? Theme.white : Theme.teal) : Theme.cream
                    MouseArea { id: placeMouse; anchors.fill: parent; enabled: row.place; hoverEnabled: true; cursorShape: row.place ? Qt.PointingHandCursor : Qt.ArrowCursor; onClicked: Qt.openUrlExternally(panel.mapUrl) }
                }
            }
        }
    }
}

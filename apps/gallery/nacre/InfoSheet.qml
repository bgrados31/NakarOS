import QtQuick
import Nakar.Parts
import Nakar.Nacre
import ".."

// Photo metadata in a right-hand sheet.
Item {
    id: sheet
    required property var win
    required property var lib
    property Item behind: null
    property bool open: false
    property real maxH: 500
    readonly property alias rows: data.rows
    readonly property alias fileRows: data.fileRows
    readonly property alias mapUrl: data.mapUrl
    readonly property var cur: win.cur
    signal rename()
    function toggle() { open = !open; }
    width: Math.min(320, win.width - 2 * Theme.rim); height: Math.min(col.implicitHeight + 40, maxH)
    opacity: open && !win.showing ? 1 : 0
    visible: opacity > 0
    Behavior on opacity { NumberAnimation { duration: 160 } }
    PhotoData { id: data; win: sheet.win; active: sheet.open }
    MouseArea { anchors.fill: parent; acceptedButtons: Qt.AllButtons; onWheel: w => w.accepted = true }
    Glass { anchors.fill: parent; behind: sheet.behind; radius: 26; tint: Theme.dark ? 0.8 : 0.78 }
    Flickable {
        anchors.fill: parent; anchors.margins: 20
        contentHeight: col.implicitHeight; clip: true; boundsBehavior: Flickable.StopAtBounds
        Column {
            id: col
            width: parent.width; spacing: 4
            Say { width: parent.width; title: true; size: 19; wrapMode: Text.Wrap; maximumLineCount: 2; text: sheet.cur && sheet.cur.time ? sheet.lib.dayName(sheet.lib.when(sheet.cur)) : qsTr("No date") }
            Say { width: parent.width; quiet: true; size: 13; text: sheet.cur && sheet.cur.time ? Qt.formatDateTime(new Date(sheet.lib.when(sheet.cur)), "HH:mm") : "" }
            Item { width: 1; height: 8 }
            Item {
                width: parent.width; height: name.implicitHeight + 20
                Rectangle { anchors.fill: parent; radius: 14; color: Theme.creamA(nm.containsMouse ? 0.10 : 0.05) }
                Say { id: name; x: 14; y: 10; width: parent.width - 50; wrapMode: Text.WrapAnywhere; maximumLineCount: 3; text: sheet.cur ? sheet.cur.name : ""; strong: 600 }
                VIcon { anchors.right: parent.right; anchors.rightMargin: 12; anchors.verticalCenter: parent.verticalCenter; name: "pencil"; size: 17; color: Theme.muted }
                MouseArea { id: nm; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: sheet.rename() }
            }
            Item { width: 1; height: 6 }
            Repeater {
                model: data.fileRows.concat(data.rows).concat(sheet.cur ? [[qsTr("FOLDER"), Format.pretty(Format.dirName(sheet.cur.path), sheet.win.homeDir)]] : [])
                Item {
                    id: row
                    required property var modelData
                    readonly property bool place: modelData[0] === qsTr("PLACE") && data.mapUrl !== ""
                    width: col.width; height: val.implicitHeight + 14
                    Say { y: 7; width: 104; quiet: true; size: 13; text: Theme.phrase(row.modelData[0]) }
                    Say { id: val; x: 108; y: 7; width: parent.width - x; size: 13; wrapMode: Text.WrapAtWordBoundaryOrAnywhere; maximumLineCount: 4; color: row.place ? Theme.accentText : Theme.cream; text: row.place ? qsTr("%1\nView on map").arg(row.modelData[1]) : row.modelData[1] }
                    MouseArea { anchors.fill: parent; enabled: row.place; cursorShape: row.place ? Qt.PointingHandCursor : Qt.ArrowCursor; onClicked: Qt.openUrlExternally(data.mapUrl) }
                }
            }
        }
    }
}

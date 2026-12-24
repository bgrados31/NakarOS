import QtQuick
import Nakar.Parts
import Nakar.Nacre

// List headers, at the top of its panel; when scrolling they stay under the bar, like an island. Click to sort by that column;
// click again to reverse. Placed above `files`, a FilesNacre, with the same corner.
Item {
    id: head
    required property var app
    required property var files
    property Item behind: null
    readonly property real rest: files.headroom + files.aboveH - files.view.contentY
    readonly property bool stuck: rest < files.headroom
    property real originX: 0
    visible: files.listed
    x: originX + Theme.rim; y: Math.max(rest, files.headroom); width: files.most; height: 44
    MouseArea { anchors.fill: parent }
    Glass { visible: head.stuck; anchors.fill: parent; behind: head.behind }
    Rectangle { visible: !head.stuck; anchors.bottom: parent.bottom; x: 18; width: parent.width - 36; height: 1; color: Theme.creamA(0.08) }
    Repeater {
        model: [{ k: "name", label: qsTr("Name"), at: "nameX", w: "nameW" }, { k: "date", label: head.app.inTrash ? qsTr("Deleted") : qsTr("Modified"), at: "dateX", w: "dateW" },
                { k: "type", label: qsTr("Type"), at: "typeX", w: "typeW" }, { k: "size", label: qsTr("Size"), at: "sizeX", w: "sizeW" }]
        Item {
            id: col
            required property var modelData
            readonly property bool on: head.app.sort.replace("-desc", "") === modelData.k
            visible: modelData.k === "name" || head.files.cols[modelData.k]
            x: 8 + head.files.cols[modelData.at]; width: head.files.cols[modelData.w]; height: head.height
            Row {
                anchors.verticalCenter: parent.verticalCenter; spacing: 5; x: col.modelData.k === "size" ? col.width - width : 0
                Say { text: col.modelData.label; size: 13; strong: col.on ? 660 : 540; color: col.on ? Theme.accentText : mouse.containsMouse ? Theme.cream : Theme.muted }
                VIcon { visible: col.on; anchors.verticalCenter: parent.verticalCenter; name: "chev"; size: 14; color: Theme.accentText; rotation: head.app.sort.endsWith("-desc") ? 0 : 180 }
            }
            MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: head.app.sortByColumn(col.modelData.k) }
        }
    }
}

import QtQuick
import Nakar.Parts
import ".."

// Recently opened items from this or other apps. Click to open; right-click to reveal folder. Shows as many rows as fit.
Item {
    id: rec
    required property var app
    property real room: 0
    property var items: []
    readonly property int rowH: 44
    readonly property var shown: items.slice(0, Math.max(0, Math.min(6, Math.floor((room - 46) / rowH))))
    function heightOf(k) { return 46 + k * rowH; }
    height: heightOf(Math.max(1, shown.length))

    function reload() { rec.app.engine.run(["recent", "6"], r => { if (r.ok) items = r.items; }); }
    Component.onCompleted: reload()
    Connections { target: rec.app.listing; function onRecentsTouched() { rec.reload(); } }

    Title { id: head; width: parent.width; horizontalAlignment: Text.AlignHCenter; text: qsTr("Recent"); size: 34; color: Theme.cream }
    Text { visible: !rec.items.length; y: 46; width: parent.width; horizontalAlignment: Text.AlignHCenter; text: qsTr("Files you open will appear here"); color: Theme.muted; font.family: Theme.cond; font.weight: Font.DemiBold; font.pixelSize: 12; font.letterSpacing: 1.5; font.capitalization: Font.AllUppercase }
    Column {
        y: 46; width: parent.width
        Repeater {
            model: rec.shown
            Item {
                id: row
                required property var modelData
                readonly property var e: rec.app.listing.entry(modelData.name || Format.baseName(modelData.path), modelData.path, !!modelData.dir, modelData.size, modelData.mtime)
                width: parent.width; height: rec.rowH
                Rectangle { visible: mouse.containsMouse; anchors.fill: parent; radius: Math.min(Theme.radius, 6); color: Theme.fade(Theme.red, 0.16) }
                Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 1; color: Theme.creamA(0.06) }
                Image { id: pic; x: 8; width: 30; height: 30; anchors.verticalCenter: parent.verticalCenter; source: rec.app.listing.picture(row.e); sourceSize.width: 64; fillMode: Image.PreserveAspectCrop; asynchronous: true; visible: status === Image.Ready }
                VIcon { visible: !pic.visible; anchors.centerIn: pic; name: row.e.icon; size: 19; color: Theme.angular ? Theme.creamA(0.8) : Kinds.tint(row.e.cat, row.e.suffix) }
                Column {
                    anchors.left: pic.right; anchors.leftMargin: 12; anchors.right: parent.right; anchors.rightMargin: 6; anchors.verticalCenter: parent.verticalCenter; spacing: 1
                    Text { width: parent.width; text: row.e.name; elide: Text.ElideMiddle; color: Theme.cream; font.family: Theme.ui; font.pixelSize: 13 }
                    Text { width: parent.width; text: Format.when(row.modelData.used) + "  ·  " + Format.pretty(Format.parent(row.e.path), rec.app.homeDir); elide: Text.ElideMiddle; color: Theme.muted; font.family: Theme.cond; font.weight: Font.Medium; font.pixelSize: 11 }
                }
                MouseArea {
                    id: mouse
                    anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; acceptedButtons: Qt.LeftButton | Qt.RightButton
                    onClicked: ev => ev.button === Qt.RightButton ? rec.app.openPath(row.e.path) : rec.app.actions.openFiles([row.e.path])
                }
                Tip { side: "left"; shown: mouse.containsMouse; text: qsTr("Click: open  ·  Right-click: go to its folder") }
            }
        }
    }
}

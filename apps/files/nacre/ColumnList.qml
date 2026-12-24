import QtQuick
import Qt.labs.folderlistmodel
import Nakar.Parts
import Nakar.Files
import Nakar.Nacre
import ".."

// A parent folder in column view: its contents, with the opened child highlighted.
Item {
    id: col
    required property var app
    property string dir: ""
    property string active: ""           // the one open to its right
    property real footroom: 0            // area covered by bottom islands
    FolderListModel {
        id: model
        folder: col.dir ? Format.url(col.dir) : ""
        showDirsFirst: true; showDotAndDotDot: false; showHidden: col.app.showHidden; caseSensitive: false; showOnlyReadable: false
        onStatusChanged: if (status === FolderListModel.Ready) Qt.callLater(col.reveal)
    }
    onActiveChanged: Qt.callLater(reveal)
    function reveal() { const i = model.indexOf(Format.url(active)); if (i >= 0) view.positionViewAtIndex(i, ListView.Contain); }
    ListView {
        id: view
        anchors.fill: parent; anchors.leftMargin: 8; anchors.rightMargin: 8
        footer: Item { width: 1; height: col.footroom }
        clip: true; boundsBehavior: Flickable.StopAtBounds; reuseItems: true
        model: model
        delegate: Item {
            id: row
            required property string fileName
            required property string filePath
            required property bool fileIsDir
            readonly property bool on: filePath === col.active
            readonly property var e: col.app.listing.entry(fileName, filePath, fileIsDir, 1, 0)
            width: ListView.view.width; height: 36
            Rectangle { anchors.fill: parent; anchors.topMargin: 1; anchors.bottomMargin: 1; radius: 12; color: spot.containsDrag ? Theme.fade(Theme.red, 0.25) : Theme.creamA(row.on ? 0.11 : mouse.containsMouse ? 0.05 : 0) }
            FolderIcon { visible: row.fileIsDir; x: 8; anchors.verticalCenter: parent.verticalCenter; size: 24 }
            FileIcon { visible: !row.fileIsDir; x: 8; anchors.verticalCenter: parent.verticalCenter; size: 24; cat: row.e.cat; suffix: row.e.suffix }
            Say { x: 40; width: parent.width - x - 26; anchors.verticalCenter: parent.verticalCenter; text: row.fileName; elide: Text.ElideMiddle; size: 13.5; strong: row.on ? 640 : 510 }
            VIcon { visible: row.fileIsDir; anchors.right: parent.right; anchors.rightMargin: 8; anchors.verticalCenter: parent.verticalCenter; name: "chev"; rotation: -90; size: 14; color: Theme.muted }
            MouseArea {
                id: mouse
                anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; acceptedButtons: Qt.LeftButton | Qt.RightButton | Qt.MiddleButton
                onClicked: ev => {
                    if (ev.button === Qt.MiddleButton && row.fileIsDir) return col.app.newTab(row.filePath);
                    if (ev.button === Qt.RightButton && row.fileIsDir) { const p = mapToItem(null, ev.x, ev.y); return col.app.menu.openAt(p.x, p.y, col.app.placeMenu(row.filePath)); }
                    if (row.fileIsDir) col.app.navigate(row.filePath); else col.app.openPath(row.filePath);
                }
            }
            DropSpot { id: spot; anchors.fill: parent; app: col.app; path: row.filePath; enabled: row.fileIsDir; onWaited: col.app.navigate(path) }
        }
    }
    Rectangle { anchors.right: parent.right; y: -8; width: 1; height: parent.height + 16; color: Theme.creamA(0.08) }
}

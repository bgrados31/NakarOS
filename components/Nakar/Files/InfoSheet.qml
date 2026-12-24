import QtQuick
import Nakar.Parts
import Nakar.Nacre

// The right-hand card: what is selected (or the folder), enlarged, its details, and common actions. `art` changes the drawing.
Item {
    id: sheet
    objectName: "panel"
    required property var app
    property Item behind: null
    required property var d               // { title, sub, icon, rows: [[name, value]], first, second: [text, command], entry: what is drawn if not the selection, calm: no highlighted button }
    readonly property bool lone: app.sel.count === 1
    readonly property var shownEntry: ({ name: d.title, path: app.dir, isDir: d.icon !== "file" && d.icon !== "copy", cat: "dir", suffix: "", size: 0, mtime: 0, broken: false })
    MouseArea { anchors.fill: parent; acceptedButtons: Qt.AllButtons; onWheel: w => w.accepted = true }
    Glass { anchors.fill: parent; behind: sheet.behind; radius: 26 }
    Flickable {
        anchors.fill: parent; anchors.margins: 18; anchors.bottomMargin: 74
        contentHeight: col.height; clip: true; boundsBehavior: Flickable.StopAtBounds
        Column {
            id: col
            width: parent.width; spacing: 6
            Item {
                id: art
                width: parent.width; height: Math.min(190, Math.max(96, sheet.height * 0.28))
                RoundImage { id: big; anchors.fill: parent; cover: false; radius: 16; pixels: 720; visible: ready; source: sheet.app.sel.count <= 1 ? sheet.app.listing.picture(sheet.app.sel.one) : "" }
                EntryIcon { visible: !big.visible && sheet.app.sel.count < 2; anchors.centerIn: parent; size: Math.min(128, parent.height - 8); app: sheet.app; entry: sheet.d.entry || sheet.app.sel.one || sheet.shownEntry }
                // varios: apilados
                Repeater {
                    model: sheet.app.sel.count > 1 ? sheet.app.sel.entries.slice(0, 3) : []
                    EntryIcon { required property var modelData; required property int index; app: sheet.app; entry: modelData; size: 92; z: -index; x: art.width / 2 - 46 + (index === 1 ? -44 : index === 2 ? 44 : 0); y: art.height / 2 - 46 + (index ? 8 : 0); rotation: index === 1 ? -9 : index === 2 ? 9 : 0; opacity: index ? 0.8 : 1 }
                }
            }
            Item { width: 1; height: 4 }
            Say { width: parent.width; horizontalAlignment: Text.AlignHCenter; title: true; size: 18; wrapMode: Text.WrapAtWordBoundaryOrAnywhere; maximumLineCount: 3; text: sheet.d.title }
            Say { visible: text !== ""; width: parent.width; horizontalAlignment: Text.AlignHCenter; quiet: true; size: 13; elide: Text.ElideMiddle; text: sheet.d.sub }
            Item { width: 1; height: 8 }
            Repeater {
                model: sheet.d.rows
                Item {
                    required property var modelData
                    width: col.width; height: val.implicitHeight + 13
                    Say { y: 6; width: 96; quiet: true; size: 13; text: Theme.phrase(parent.modelData[0]) }
                    Say { id: val; x: 100; y: 6; width: parent.width - x; horizontalAlignment: Text.AlignRight; size: 13; strong: 580; wrapMode: Text.WrapAtWordBoundaryOrAnywhere; maximumLineCount: 3; text: parent.modelData[1] }
                }
            }
        }
    }
    Row {
        id: feet
        anchors.left: parent.left; anchors.right: parent.right; anchors.bottom: parent.bottom; anchors.margins: 16; spacing: 8
        readonly property var all: [sheet.d.first, sheet.d.second].filter(x => x)
        Repeater {
            model: feet.all
            RoundButton {
                id: foot
                required property var modelData
                required property int index
                size: 40; width: (feet.width - (feet.all.length - 1) * 8) / feet.all.length; soft: true; filled: index === 0 && !sheet.d.calm
                label: Theme.phrase(modelData[0])
                onClicked: { const p = foot.mapToItem(null, 0, -8), m = sheet.app.menu; m.lastX = p.x; m.lastY = p.y; sheet.app.actions.act(modelData[1]); }
            }
        }
    }
}

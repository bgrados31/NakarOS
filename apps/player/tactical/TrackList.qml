import QtQuick
import Nakar.Parts

// "IN THIS FOLDER": the folder's sound files as rows over dark glass, like the client's
// side panels; the one playing has the teal edge and the playing mark. A click plays it.
Item {
    id: root
    required property var win

    Heading { id: head; text: qsTr("In this folder").toUpperCase() }
    Text {
        anchors.right: parent.right; anchors.baseline: head.baseline
        visible: win.items.length > 0
        text: Format.plural(win.items.length, qsTr("file"), qsTr("files")).toUpperCase()
        color: Theme.creamA(0.5); font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.DemiBold; font.letterSpacing: 1
    }
    Rectangle { id: line; y: head.height + 8; width: parent.width; height: 1; color: Theme.creamA(0.2) }

    // search in the folder (Ctrl+F): shown when there are more files than fit on screen
    property string filter: ""
    function search() { if (field.visible) field.focusAll(); }
    readonly property var shown: { const f = fold(filter); return win.items.map((it, i) => ({ path: it.path, name: it.name, at: i })).filter(it => !f || fold(it.name).includes(f)); }
    function fold(t) { return t.toLowerCase().normalize("NFD").replace(/[\u0300-\u036f]/g, ""); }
    Connections { target: win; function onDirChanged() { field.text = ""; } }
    TextField {
        id: field
        visible: win.items.length > 8
        y: line.y + 12; width: parent.width; height: visible ? 34 : 0
        icon: "search"; hint: qsTr("Search in this folder")
        onTextChanged: root.filter = text.trim()
        onAccepted: { if (root.shown.length) win.pick(root.shown[0].at); win.refocus(); }
        onCancelled: { text = ""; win.refocus(); }
    }
    ScrollBar { target: view; anchors.right: parent.right; anchors.rightMargin: -14; y: view.y; height: view.height }
    Note { visible: !root.shown.length && root.filter !== ""; text: qsTr("Nothing with that name").toUpperCase() }
    ListView {
        id: view
        y: line.y + 12 + (field.visible ? 42 : 0)
        width: parent.width; height: parent.height - y
        clip: true
        spacing: 4
        boundsBehavior: Flickable.StopAtBounds
        model: root.shown
        currentIndex: root.shown.findIndex(it => it.at === win.index)
        onCurrentIndexChanged: if (currentIndex >= 0) positionViewAtIndex(currentIndex, ListView.Contain)
        delegate: Item {
            id: row
            required property var modelData
            readonly property int at: modelData.at
            readonly property bool on: at === win.index
            width: view.width; height: 44
            Rectangle {
                anchors.fill: parent
                color: row.on ? Theme.fade(Theme.teal, 0.12) : rm.containsMouse ? Theme.creamA(0.1) : Theme.navA(0.45)
                Behavior on color { ColorAnimation { duration: 120 } }
            }
            Rectangle { visible: row.on; width: 3; height: parent.height; color: Theme.teal }
            Item {
                id: num
                x: 10; width: 28; height: parent.height
                Text {
                    visible: !(row.on && win.playing)
                    anchors.centerIn: parent
                    text: row.at + 1
                    color: row.on ? Theme.teal : Theme.creamA(0.5); font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.DemiBold
                }
                PlayingBars { visible: row.on; playing: win.playing; anchors.centerIn: parent; opacity: win.playing ? 1 : 0 }
            }
            Text {
                anchors.left: num.right; anchors.leftMargin: 8; anchors.right: ext.left; anchors.rightMargin: 10
                anchors.verticalCenter: parent.verticalCenter
                elide: Text.ElideRight
                text: Format.stem(row.modelData.path)
                color: row.on ? Theme.white : Theme.cream; font.family: Theme.ui; font.pixelSize: 14; font.weight: row.on ? Font.DemiBold : Font.Medium
            }
            Text {
                id: ext
                anchors.right: parent.right; anchors.rightMargin: 12; anchors.verticalCenter: parent.verticalCenter
                text: Format.ext(row.modelData.path).toUpperCase()
                color: Theme.creamA(0.45); font.family: Theme.ui; font.pixelSize: 10; font.weight: Font.Bold; font.letterSpacing: 1
            }
            MouseArea { id: rm; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: win.pick(row.at) }
        }
    }
}

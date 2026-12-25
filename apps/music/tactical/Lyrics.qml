import QtQuick
import Nakar.Parts

// The words of the song, following the line being sung; touching one goes to it. `big`: in the open view, with a teal edge on the line.
Item {
    id: root
    required property var app
    property bool big: false
    property int size: 28
    readonly property var text: app.lyrics || ({})
    readonly property var lines: text.lines || []
    readonly property real now: (app.state.posMs || 0) + 180
    readonly property int line: { if (!text.synced) return -1; let i = -1; for (const l of lines) { if ((l.t || 0) > now) break; i++; } return i; }
    function follow() {
        const it = view.itemAtIndex(line);
        if (!it) { if (line >= 0) view.positionViewAtIndex(line, ListView.Center); return; }
        glide.to = Math.max(view.originY, Math.min(it.y - view.height * 0.33, view.originY + Math.max(0, view.contentHeight - view.height)));
        glide.restart();
    }
    onLineChanged: if (visible && !view.moving) follow()
    onVisibleChanged: if (visible) Qt.callLater(follow)
    ListView {
        id: view
        anchors.fill: parent; clip: true; spacing: root.big ? 18 : 12; boundsBehavior: Flickable.StopAtBounds
        model: root.lines
        onCountChanged: Qt.callLater(root.follow)
        NumberAnimation { id: glide; target: view; property: "contentY"; duration: 450; easing.type: Easing.OutCubic }
        delegate: Text {
            id: said
            required property var modelData
            required property int index
            readonly property bool on: index === root.line
            readonly property bool goes: !!root.text.synced && modelData.t !== undefined
            width: view.width * (root.big ? 0.88 : 1); leftPadding: root.big ? 18 : 0; wrapMode: Text.Wrap; textFormat: Text.PlainText
            text: modelData.text || "♪"
            color: on ? (root.big ? Theme.cream : Theme.teal) : touch.containsMouse && goes ? Theme.creamA(0.85) : !root.text.synced ? Theme.creamA(0.85) : index < root.line ? Theme.creamA(0.32) : root.big ? Theme.creamA(0.55) : Theme.cream
            font.family: Theme.ui; font.pixelSize: root.big ? root.size : on ? 22 : 17; font.weight: root.big || on ? Font.Bold : Font.Medium
            scale: root.big && on ? 1.08 : 1; transformOrigin: Item.Left
            Behavior on scale { NumberAnimation { duration: 200 } }
            Behavior on color { ColorAnimation { duration: 200 } }
            Rectangle { visible: root.big && said.on; y: 6; width: 4; height: parent.height - 12; color: Theme.teal }
            MouseArea { id: touch; anchors.fill: parent; enabled: said.goes; hoverEnabled: true; cursorShape: enabled ? Qt.PointingHandCursor : Qt.ArrowCursor; onClicked: root.app.seek(said.modelData.t) }
        }
    }
    Words {
        visible: !root.lines.length
        anchors.centerIn: parent; width: Math.min(implicitWidth, parent.width - 24); wrapMode: Text.WordWrap; horizontalAlignment: Text.AlignHCenter
        text: (root.app.lyricsLoading ? qsTr("Looking up lyrics…") : root.text.instrumental ? qsTr("Instrumental track") : qsTr("No lyrics for this song")).toUpperCase()
        color: Theme.creamA(0.7); font.pixelSize: 13; font.weight: Font.Bold; font.letterSpacing: 1.5
    }
}

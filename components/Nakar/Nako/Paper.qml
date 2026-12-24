import QtQuick
import Nakar.Parts

// A letter: the paper, what it says, and its photo. With `editable` you can write in it; otherwise you read it whole. Grows with its content.
Item {
    id: root
    property string kind: "sandy"                     // arena, mar, noche, coral
    property bool editable: false
    property alias text: words.text
    property alias input: words
    property string photo: ""                         // a URL or a path
    property string head: ""                          // the date, at the top
    property string sign: ""                          // who signs it, at the bottom
    property string hint: ""
    property int most: 4000
    property real least: 260
    readonly property var kinds: ["sandy", "sea", "nightfall", "coral"]
    readonly property color ink: ({nightfall: "#f3ecd9", sea: "#0d3a44", coral: "#4d1f1c"})[kind] ?? "#3d2a1c"
    readonly property real margin: 38
    signal unphoto()
    implicitHeight: Math.max(least, body.implicitHeight + margin * 2 + 46)
    height: implicitHeight
    ShaderEffect {
        anchors { fill: parent; margins: -4 }
        property real paper: Math.max(0, root.kinds.indexOf(root.kind))
        property real density: Screen.devicePixelRatio || 1
        property vector2d side: Qt.vector2d(width, height)
        vertexShader: Qt.resolvedUrl("crab.vert.qsb"); fragmentShader: Qt.resolvedUrl("paper.frag.qsb")
    }
    MouseArea { anchors.fill: parent; enabled: root.editable; cursorShape: Qt.IBeamCursor; onClicked: words.forceActiveFocus() }
    Column {
        id: body
        x: root.margin; y: root.margin - 6; width: parent.width - root.margin * 2; spacing: 12
        Text { visible: text !== ""; width: parent.width - (root.kind === "nightfall" ? 56 : 0); text: root.head; color: root.ink; opacity: .66; font { family: Theme.ui; pixelSize: 13; weight: 550 } }
        // The photo, taped on and slightly crooked
        Item {
            visible: root.photo !== ""
            readonly property real big: Math.min(1, body.width / Math.max(1, card.width))
            width: parent.width; height: visible ? card.height + 14 : 0
            Rectangle {
                id: card
                readonly property real k: Math.min((body.width - 60) / Math.max(1, shot.implicitWidth), (root.editable ? 150 : 300) / Math.max(1, shot.implicitHeight))
                width: shot.status === Image.Ready ? Math.round(shot.implicitWidth * k) + 16 : 160; height: shot.status === Image.Ready ? Math.round(shot.implicitHeight * k) + 16 : 116
                anchors.horizontalCenter: parent.horizontalCenter; y: 6; rotation: -1.6; antialiasing: true
                color: "#fffdf8"; radius: 2
                Rectangle { z: -1; anchors { fill: parent; topMargin: 4; bottomMargin: -4; leftMargin: -1; rightMargin: -1 } radius: 4; color: "#26201018"; antialiasing: true }
                Image { id: shot; anchors { fill: parent; margins: 8 } asynchronous: true; mipmap: true; antialiasing: true; sourceSize: Qt.size(900, 900); fillMode: Image.PreserveAspectFit; autoTransform: true; source: !root.photo ? "" : root.photo.includes("://") ? root.photo : "file://" + root.photo.split("/").map(encodeURIComponent).join("/") }
                Rectangle { anchors.horizontalCenter: parent.horizontalCenter; y: -9; width: 64; height: 19; rotation: 2.4; antialiasing: true; color: root.kind === "nightfall" ? "#8ccfc6a8" : "#b8f0d9a6"; Rectangle { anchors.fill: parent; color: "transparent"; border { width: 1; color: "#18604020" } antialiasing: true } }
                Rectangle {
                    visible: root.editable; anchors { right: parent.right; top: parent.top; margins: -8 } width: 26; height: 26; radius: 13; color: "#3d2a1c"
                    VIcon { anchors.centerIn: parent; name: "close"; size: 13; color: "#ffffff" }
                    MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: root.unphoto() }
                }
            }
        }
        TextEdit {
            id: words
            width: parent.width; wrapMode: TextEdit.Wrap; textFormat: TextEdit.PlainText; visible: root.editable || text !== ""
            readOnly: !root.editable; selectByMouse: true; activeFocusOnTab: root.editable
            color: root.ink; selectionColor: root.kind === "nightfall" ? "#6f7cc0" : "#ffb59f"; selectedTextColor: root.ink
            font { family: Theme.ui; pixelSize: 17; weight: 480 }
            onTextChanged: if (text.length > root.most) { const at = cursorPosition; text = text.slice(0, root.most); cursorPosition = Math.min(at, root.most) }
            Text { visible: root.editable && words.text === "" && !words.preeditText; width: parent.width; wrapMode: Text.Wrap; text: root.hint; color: root.ink; opacity: .5; font: words.font }
        }
        Text { visible: text !== ""; width: parent.width; horizontalAlignment: Text.AlignRight; elide: Text.ElideRight; text: root.sign ? "— " + root.sign : ""; color: root.ink; font { family: Theme.ui; pixelSize: 16; weight: 650; italic: true } }
    }
}

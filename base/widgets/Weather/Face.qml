import QtQuick
import Nakar.Parts
import Nakar.Widgets

WidgetCard {
    id: root
    readonly property bool light: w.nakar.quality === "light"
    readonly property real esc: Math.max(0.7, Math.min(2, Math.min(width / 320, height / 184)))
    function px(n) { return Math.round(n * esc) }
    margin: Math.round(16 * Math.min(1.25, Math.max(0.75, esc)))

    // ── Weather ──
    Item {
        id: bbox
        anchors.fill: parent
        visible: !root.w.searching
        readonly property bool down: height > root.px(130) && root.w.list.length > 0

        Item {
            id: up
            width: parent.width
            y: bbox.down ? 0 : Math.max(0, Math.round((parent.height - height) / 2))
            height: bbox.down ? parent.height - foot.height - root.px(12) : Math.min(parent.height, root.px(66))
            VIcon {
                id: drawing
                anchors { right: parent.right; rightMargin: -Math.round(width * 0.11); top: parent.top }     // the stroke, not its box, reaches the margin
                name: root.w.icon; size: Math.min(root.px(56), up.height); color: root.c.accent
            }
            Column {
                anchors { left: parent.left; right: drawing.left; rightMargin: root.px(12); top: parent.top }
                Text {
                    id: city
                    width: Math.min(implicitWidth, parent.width)
                    text: root.w.city || root.w.s.error || qsTr("Checking the sky…")
                    color: envelope.containsMouse ? root.c.text : root.c.muted; elide: Text.ElideRight
                    font { family: root.family; pixelSize: root.px(12); weight: 600 }
                    MouseArea { id: envelope; anchors { fill: parent; margins: -4 } hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.w.change() }
                }
                Row {
                    spacing: root.px(10)
                    Text {
                        id: number
                        text: root.w.degrees; color: root.c.text
                        font { family: root.family; pixelSize: root.px(42); weight: 650; features: {"tnum": 1} }
                    }
                    Column {
                        width: up.width - drawing.width - number.width - root.px(22)
                        anchors.verticalCenter: number.verticalCenter
                        Text { width: parent.width; text: root.w.word; color: root.c.text; elide: Text.ElideRight; font { family: root.family; pixelSize: root.px(13); weight: 650 } }
                        Text { width: parent.width; text: root.w.detail; color: root.c.muted; wrapMode: Text.WordWrap; maximumLineCount: 2; elide: Text.ElideRight; font { family: root.family; pixelSize: root.px(12); weight: 500 } }
                    }
                }
            }
        }
        Row {
            id: foot
            visible: bbox.down
            anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
            height: root.px(62)
            readonly property int fit: Math.max(1, Math.min(root.w.list.length, Math.floor(width / root.px(50))))
            Repeater {
                model: foot.fit
                Item {
                    id: step
                    required property int index
                    readonly property var d: root.w.list[index] ?? ({})
                    width: foot.width / foot.fit; height: foot.height
                    // The first starts at the margin and the last ends on it
                    Column {
                        x: foot.fit > 1 ? Math.round((step.width - width) * step.index / (foot.fit - 1)) : 0
                        width: Math.max(hour.implicitWidth, icon.width, value.implicitWidth); spacing: root.px(3)
                        Text { id: hour; anchors.horizontalCenter: parent.horizontalCenter; text: step.d.title ?? ""; color: root.c.muted; font { family: root.family; pixelSize: root.px(11); weight: 550 } }
                        VIcon { id: icon; anchors.horizontalCenter: parent.horizontalCenter; name: step.d.icon ?? "cloud"; size: root.px(20); color: step.d.wets ? root.c.accent : root.c.text }
                        Text { id: value; anchors.horizontalCenter: parent.horizontalCenter; text: step.d.value ?? ""; color: root.c.text; font { family: root.family; pixelSize: root.px(12); weight: 650 } }
                    }
                }
            }
        }
    }

    // ── Pick the city ──
    Column {
        id: choose
        anchors.fill: parent
        visible: root.w.searching
        spacing: root.px(8)
        onVisibleChanged: if (!visible) field.text = ""
        Text {
            width: parent.width; text: qsTr("What city are you in?"); color: root.c.text; elide: Text.ElideRight
            font { family: root.family; pixelSize: root.px(14); weight: 650 }
        }
        Rectangle {
            width: parent.width; height: root.px(38); radius: Math.min(root.w.nakar.theme.radius, height / 2)
            color: root.c.raised
            border { width: field.activeFocus ? 1.5 : 1; color: field.activeFocus ? root.c.accent : Theme.fade(root.c.text, 0.16) }
            VIcon { id: pushpin; anchors { left: parent.left; leftMargin: root.px(12); verticalCenter: parent.verticalCenter } name: "place"; size: root.px(16); color: root.c.accent }
            HoverHandler { cursorShape: Qt.IBeamCursor }
            TapHandler { onTapped: field.forceActiveFocus() }
            TextInput {
                id: field
                anchors { left: pushpin.right; leftMargin: root.px(8); right: parent.right; rightMargin: root.px(12); top: parent.top; bottom: parent.bottom }
                verticalAlignment: TextInput.AlignVCenter; clip: true; selectByMouse: true
                color: root.c.text; selectionColor: root.c.accent; selectedTextColor: root.c.onAccent
                font { family: root.family; pixelSize: root.px(13); weight: 500 }
                Accessible.name: qsTr("City")
                onTextEdited: pause.restart()
                onAccepted: if (root.w.places.length) root.w.choose(root.w.places[0]); else { pause.stop(); root.w.search(text) }
                Keys.onEscapePressed: root.w.leave()
                Timer { id: pause; interval: 450; onTriggered: root.w.search(field.text) }
            }
        }
        Column {
            id: options
            width: parent.width
            visible: root.w.places.length > 0
            readonly property real tall: root.px(30)
            Repeater {
                model: Math.min(root.w.places.length, Math.max(1, Math.floor((choose.height - options.y) / options.tall)))
                Rectangle {
                    id: row
                    required property int index
                    readonly property var d: root.w.places[index] ?? ({})
                    width: options.width; height: options.tall; radius: Math.min(root.w.nakar.theme.radius, root.px(9))
                    color: mouse.containsMouse ? Theme.fade(root.c.accent, 0.16) : "transparent"
                    Text {
                        anchors { left: parent.left; leftMargin: root.px(12); right: parent.right; rightMargin: root.px(12); verticalCenter: parent.verticalCenter }
                        text: row.d.zone ? qsTr("%1, %2").arg(row.d.name).arg(row.d.zone) : row.d.name ?? ""
                        color: root.c.text; elide: Text.ElideRight; font { family: root.family; pixelSize: root.px(12.5); weight: 550 }
                    }
                    MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.w.choose(row.d) }
                }
            }
        }
        Text {
            visible: !root.w.places.length; width: parent.width; wrapMode: Text.WordWrap; color: root.c.muted
            text: root.w.notice || (root.w.waiting ? qsTr("Searching…") : qsTr("Only that city’s weather is looked up. Your location is never checked."))
            font { family: root.family; pixelSize: root.px(12); weight: 500 }
        }
    }
}

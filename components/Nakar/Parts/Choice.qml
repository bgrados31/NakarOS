import QtQuick

// Pick one of several: { id, label, icon, tip }. The selected one is bright; the others remain visible.
Row {
    id: choice
    property var options: []
    property string current: ""
    property bool boxed: false           // straight cells inside a frame, instead of plates
    signal picked(string id)
    spacing: Theme.angular && !boxed ? 2 : 0
    height: boxed ? 26 : 28
    Repeater {
        model: choice.options
        Item {
            id: opt
            required property var modelData
            readonly property bool on: choice.current === modelData.id
            width: Math.max(34, face.implicitWidth + 24); height: choice.height
            Rectangle { visible: choice.boxed; anchors.fill: parent; color: "transparent"; border.width: 1; border.color: Theme.creamA(0.15) }
            Rectangle { visible: choice.boxed; anchors.fill: parent; anchors.margins: 2; color: opt.on ? Theme.cream : mouse.containsMouse ? Theme.creamA(0.1) : "transparent" }
            Plate { visible: !choice.boxed; anchors.fill: parent; fill: opt.on ? Theme.cream : Theme.creamA(mouse.containsMouse ? 0.14 : 0.06) }
            Row {
                id: face
                anchors.centerIn: parent; spacing: 6
                VIcon { visible: !!opt.modelData.icon; anchors.verticalCenter: parent.verticalCenter; name: opt.modelData.icon || "mark"; size: 14; color: opt.on ? Theme.nav : Theme.cream }
                Text {
                    visible: !!opt.modelData.label
                    anchors.verticalCenter: parent.verticalCenter
                    text: opt.modelData.label || ""; color: opt.on ? Theme.nav : Theme.cream
                    font.family: Theme.cond; font.pixelSize: 14; font.weight: Font.DemiBold; font.letterSpacing: Theme.angular ? 1.1 : 0.2
                }
            }
            MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: choice.picked(opt.modelData.id) }
            Tip { shown: mouse.containsMouse; text: opt.modelData.tip || "" }
        }
    }
}

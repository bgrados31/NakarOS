// A small list that opens on top, to choose one. `rows`: { id, name, detail, on, off, icon }.
import QtQuick
import Nakar.Parts
import "Ink.js" as Ink

Item {
    id: menu
    property var rows: []
    property bool open: false
    signal picked(string id)
    height: 0; z: 40
    MouseArea { visible: menu.open; x: -3000; y: -3000; width: 6000; height: 6000; onClicked: menu.open = false }
    Rectangle {
        visible: opacity > 0; opacity: menu.open ? 1 : 0; y: (opacity - 1) * 8
        width: parent.width; height: col.height + 16; radius: 22; color: Ink.panel; border { width: 1; color: Ink.line }
        Behavior on opacity { enabled: !Theme.plain; NumberAnimation { duration: 150 } }
        Column {
            id: col
            x: 8; y: 8; width: parent.width - 16; spacing: 2
            Repeater {
                model: menu.rows
                Tap {
                    id: row
                    required property var modelData
                    width: col.width; height: 44; radius: 15; bare: true; name: modelData.name; enabled: !modelData.off; opacity: enabled ? 1 : 0.4; color: modelData.on ? "#33bee8e8" : hot ? "#21bee8e8" : "transparent"
                    onClicked: { menu.open = false; menu.picked(modelData.id); }
                    Line { x: 16; width: Math.min(implicitWidth, parent.width - 32 - (tick.visible ? 24 : 0) - Math.min(more.implicitWidth, 140)); anchors.verticalCenter: parent.verticalCenter; strong: 600; text: row.modelData.name }
                    Line { id: more; visible: text !== ""; anchors { right: parent.right; rightMargin: 16; verticalCenter: parent.verticalCenter } quiet: true; size: 14; text: row.modelData.detail || "" }
                    VIcon { id: tick; visible: !!row.modelData.done; anchors { right: parent.right; rightMargin: 16; verticalCenter: parent.verticalCenter } name: "check"; size: 16; color: Ink.good }
                }
            }
        }
    }
}

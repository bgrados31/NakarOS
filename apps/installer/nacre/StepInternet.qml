// The connection. It is optional, and the password is written where the network is.
import QtQuick
import Quickshell
import Nakar.Parts
import "Ink.js" as Ink

Item {
    id: step
    required property var app
    required property var face
    readonly property var air: app.air
    readonly property bool searching: air.has && air.on && !air.list.length
    Rectangle {
        id: panel
        anchors.horizontalCenter: parent.horizontalCenter; y: parent.height * 0.385; width: 460; radius: 28; color: Ink.fill; border { width: 1; color: Ink.line }
        height: Math.min(inside.height + 20, step.height - y - 112); clip: true
        Behavior on height { enabled: !Theme.plain; NumberAnimation { duration: 220; easing.type: Easing.OutCubic } }
        Flickable {
            id: pane
            anchors { fill: parent; margins: 10 } contentHeight: inside.height; clip: true; boundsBehavior: Flickable.StopAtBounds
            Column {
                id: inside
                width: pane.width; spacing: 2
                Row0 { visible: step.air.wired; icon: "check"; name: qsTr("Network cable"); value: qsTr("Connected", "installer"); good: true }
                Row0 { visible: !step.air.has && !step.air.wired; icon: "wifi"; name: qsTr("No Wi-Fi was found"); value: "" }
                Line { visible: !step.air.has && !step.air.wired; x: 18; width: parent.width - 36; bottomPadding: 14; wrapMode: Text.Wrap; quiet: true; size: 14; text: qsTr("You can plug in a network cable, or go on without it") }
                Item { visible: step.air.has && !step.air.on; width: parent.width; height: 64; Pill { anchors.centerIn: parent; label: qsTr("Turn on Wi-Fi"); icon: "wifi"; onClicked: step.air.turnOn() } }
                // While it looks: the shape of what is about to come, in its place
                Repeater { model: step.searching ? 4 : 0; Item { required property int index; width: inside.width; height: 52; Rectangle { x: 18; anchors.verticalCenter: parent.verticalCenter; width: 18; height: 14; radius: 4; color: Ink.line } Rectangle { x: 52; anchors.verticalCenter: parent.verticalCenter; width: [150, 190, 120, 170][index]; height: 13; radius: 7; color: Ink.line } } }
                Repeater {
                    // By name: when the list changes, the one being typed in stays as it is
                    model: ScriptModel { values: step.air.has && step.air.on ? step.air.list.slice(0, 14).map(n => n.name) : [] }
                    AirRow { required property var modelData; name: modelData; air: step.air; width: inside.width }
                }
            }
        }
    }
    component Row0: Item {
        property string icon: ""
        property string name: ""
        property string value: ""
        property bool good: false
        width: parent ? parent.width : 0; height: 52
        VIcon { x: 18; anchors.verticalCenter: parent.verticalCenter; name: icon || "wifi"; size: 20; color: good ? Ink.good : Ink.dim }
        Line { x: 52; anchors.verticalCenter: parent.verticalCenter; strong: 620; text: name }
        Line { anchors { right: parent.right; rightMargin: 18; verticalCenter: parent.verticalCenter } color: good ? Ink.good : Ink.dim; text: value }
    }
}

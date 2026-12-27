// A button with its word. `kind`: "go", the one that continues; "bad", the one that erases; "back", any other.
import QtQuick
import Nakar.Parts
import "Ink.js" as Ink

Tap {
    id: pill
    property string kind: "back"
    property string label: ""
    property string icon: ""
    property string after: ""            // an icon behind the word
    property real tall: 48
    name: label
    height: tall; width: row.width + tall; radius: tall / 2
    color: kind === "go" ? hot ? "white" : Ink.foam : kind === "bad" ? hot ? "#ff8d6f" : Ink.red : hot ? "#e6144650" : "#c705262e"
    border { width: kind === "back" ? 1 : 0; color: hot ? "#5cd6f0f0" : Ink.line }
    opacity: enabled ? 1 : 0.32
    scale: down.active && !Theme.plain ? 0.96 : 1
    Behavior on scale { NumberAnimation { duration: 110 } }
    Behavior on opacity { enabled: !Theme.plain; NumberAnimation { duration: 180 } }
    readonly property color word: kind === "back" ? Ink.foam : kind === "bad" ? "#2b0a02" : Ink.deep
    PointHandler { id: down }
    Row {
        id: row
        anchors.centerIn: parent; spacing: 8
        VIcon { visible: pill.icon !== ""; anchors.verticalCenter: parent.verticalCenter; name: pill.icon || "file"; size: 18; color: pill.word }
        Line { visible: pill.label !== ""; anchors.verticalCenter: parent.verticalCenter; text: pill.label; strong: 650; color: pill.word }
        VIcon { visible: pill.after !== ""; anchors.verticalCenter: parent.verticalCenter; name: pill.after || "file"; size: 14; color: pill.word }
    }
}

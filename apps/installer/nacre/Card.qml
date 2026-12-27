// One of a few ways of doing something: what it is called, what it means, and how it does (`marks`: [[name, 1 to 5]]).
import QtQuick
import Nakar.Parts
import "Ink.js" as Ink

Tap {
    id: card
    property string title: ""
    property string text: ""
    property var marks: []
    role: Accessible.RadioButton; name: title
    implicitHeight: words.height + 38
    transform: Translate { y: card.hot && !Theme.plain ? -2 : 0; Behavior on y { NumberAnimation { duration: 180; easing.type: Easing.OutCubic } } }
    Column {
        id: words
        x: 20; anchors.verticalCenter: parent.verticalCenter; width: parent.width - 40; spacing: 4
        Line { width: parent.width; title: true; size: 18; color: card.ink; text: card.title }
        Line { width: parent.width; wrapMode: Text.Wrap; maximumLineCount: 3; size: 14; strong: 520; color: card.faint; text: card.text }
        Item { visible: card.marks.length > 0; width: 1; height: 6 }
        Repeater {
            model: card.marks
            Item {
                id: mark
                required property var modelData
                width: words.width; height: 22
                Line { anchors.verticalCenter: parent.verticalCenter; size: 14; color: card.faint; text: mark.modelData[0] }
                Row { anchors { right: parent.right; verticalCenter: parent.verticalCenter } spacing: 4; Repeater { model: 5; Rectangle { required property int index; width: 15; height: 6; radius: 3; color: index < mark.modelData[1] ? card.on ? Ink.sure : Ink.good : card.on ? "#2407262f" : "#33bee8e8" } } }
            }
        }
    }
}

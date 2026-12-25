import QtQuick
import Nakar.Parts
import "StoreTheme.js" as ST

// Notice plate with left accent stripe (teal, amber warning, or custom accent) and optional CreamButton.
Item {
    id: note
    property string title: ""
    property string body: ""
    property bool warn: false
    property color accentColor: warn ? ST.amber(Theme) : Theme.teal
    property string buttonText: ""
    property string buttonIcon: ""
    property bool buttonDark: false
    property bool buttonEnabled: true
    signal activated()
    readonly property bool stacked: width < 620
    readonly property real btnW: buttonText === "" ? 0 : stacked ? width - 36 : Math.min(240, Math.max(160, width * 0.3))
    height: visible ? texts.height + 28 + (stacked && buttonText !== "" ? 56 : 0) : 0

    Rectangle {
        anchors.fill: parent
        color: Theme.navA(0.55)
        border.width: 1
        border.color: Theme.lineA(0.08)
        Rectangle { width: 4; height: parent.height; color: note.accentColor }
        Column {
            id: texts
            x: 22; y: 14
            width: Math.max(80, parent.width - x - 18 - (note.stacked ? 0 : note.btnW + (note.btnW ? 18 : 0)))
            spacing: 4
            Row {
                visible: note.title !== ""
                spacing: 8
                VIcon { visible: note.warn; name: "shield"; size: 14; color: note.accentColor; anchors.verticalCenter: parent.verticalCenter }
                Text {
                    text: note.title
                    color: note.warn ? note.accentColor : Theme.cream
                    font.family: Theme.ui
                    font.pixelSize: 13
                    font.weight: Font.Bold
                    font.letterSpacing: 1
                }
            }
            Text {
                visible: note.body !== ""
                width: parent.width
                wrapMode: Text.WordWrap
                lineHeight: 1.2
                text: note.body
                color: Theme.creamA(0.78)
                font.family: Theme.ui
                font.pixelSize: 13
            }
        }
        CreamButton {
            visible: note.buttonText !== ""
            x: note.stacked ? 18 : parent.width - width - 14
            y: note.stacked ? texts.y + texts.height + 10 : (parent.height - height) / 2
            width: note.btnW
            height: 44
            dark: note.buttonDark
            text: note.buttonText
            icon: note.buttonIcon
            enabled: note.buttonEnabled
            onClicked: note.activated()
        }
    }
}

import QtQuick
import Nakar.Parts
import Nakar.Nacre

// A calculator key. `kind`: number, sign (an operator), more (functions), or equal.
Item {
    id: key
    property string label: ""
    property string icon: ""
    property string tip: ""
    property string kind: "number"
    signal clicked()
    readonly property bool hot: mouse.containsMouse
    objectName: "edge"
    Accessible.role: Accessible.Button; Accessible.name: tip || label
    Rectangle {
        anchors.fill: parent; radius: Theme.r(Math.min(20, height / 2))
        color: key.kind === "equal" ? (key.hot ? Qt.lighter(Theme.red, 1.08) : Theme.red)
            : key.kind === "sign" ? Theme.fade(Theme.red, key.hot ? 0.28 : 0.16)
            : Theme.fade(Theme.panel, key.kind === "more" ? (key.hot ? 0.7 : 0.28) : key.hot ? 0.95 : 0.6)
        border.width: key.kind === "equal" ? 0 : 1; border.color: Theme.creamA(0.07)
        scale: mouse.pressed && !Theme.plain ? 0.95 : 1
        Behavior on color { ColorAnimation { duration: 110 } }
        Behavior on scale { NumberAnimation { duration: 110; easing.type: Easing.OutCubic } }
    }
    readonly property color ink: kind === "equal" ? Theme.redText : kind === "sign" ? Theme.accentText : Theme.cream
    readonly property real letter: Math.max(13, Math.min(kind === "more" ? 17 : 24, height * 0.42))
    Say { visible: key.icon === ""; anchors.centerIn: parent; width: parent.width - 12; horizontalAlignment: Text.AlignHCenter; fontSizeMode: Text.HorizontalFit; minimumPixelSize: 10; elide: Text.ElideNone; text: key.label; size: key.letter; strong: key.kind === "number" ? 560 : 620; color: key.ink }
    VIcon { visible: key.icon !== ""; anchors.centerIn: parent; name: key.icon || "file"; size: Math.min(24, key.letter + 2); color: key.ink }
    MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: key.clicked() }
    Tip { shown: mouse.containsMouse && !mouse.pressed; text: key.tip }
}

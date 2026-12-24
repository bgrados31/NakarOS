import QtQuick
import Nakar.Parts

// Round borderless icon button. `label` adds a word; `filled`, the accent color; `on`, an active state.
Item {
    id: btn
    property string icon: ""
    property string label: ""
    property string tip: ""
    property string badge: ""
    property real size: 36
    property real iconSize: Math.round(size * 0.55)
    property bool on: false
    property bool filled: false
    property bool soft: false            // with background even at rest
    property bool danger: false
    property color ink: filled ? Theme.redText : danger && hot ? Theme.danger : on ? Theme.accentText : Theme.cream
    readonly property bool hot: mouse.containsMouse && enabled
    signal clicked(var ev)
    implicitWidth: label ? inner.implicitWidth + size * 0.8 : size; implicitHeight: size
    width: implicitWidth; height: size
    opacity: enabled ? 1 : 0.35
    Accessible.role: Accessible.Button; Accessible.name: label || tip
    Rectangle {
        anchors.fill: parent; radius: height / 2
        color: btn.filled ? (btn.hot ? Qt.lighter(Theme.red, 1.08) : Theme.red)
            : btn.danger && btn.hot ? Theme.fade(Theme.danger, 0.16) : btn.on ? Theme.fade(Theme.red, btn.hot ? 0.28 : 0.18)
            : Theme.creamA((btn.hot ? 0.10 : 0) + (btn.soft ? 0.07 : 0))
        scale: mouse.pressed && !Theme.plain ? 0.92 : 1
        Behavior on color { ColorAnimation { duration: 130 } }
        Behavior on scale { NumberAnimation { duration: 120; easing.type: Easing.OutCubic } }
    }
    Row {
        id: inner
        anchors.centerIn: parent; spacing: 7
        VIcon { visible: btn.icon !== ""; anchors.verticalCenter: parent.verticalCenter; anchors.horizontalCenterOffset: 1; name: btn.icon || "file"; size: btn.iconSize; color: btn.ink }
        Say { visible: btn.label !== ""; anchors.verticalCenter: parent.verticalCenter; text: btn.label; color: btn.ink; strong: 620; size: btn.size < 34 ? 13 : 14 }
    }
    Rectangle {
        visible: btn.badge !== ""
        anchors.right: parent.right; anchors.top: parent.top; anchors.margins: -1
        width: Math.max(16, mark.implicitWidth + 8); height: 16; radius: 8; color: Theme.red
        Say { id: mark; anchors.centerIn: parent; text: btn.badge; size: 10; strong: 700; color: Theme.redText }
    }
    MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: btn.enabled ? Qt.PointingHandCursor : Qt.ArrowCursor; onClicked: ev => { used = true; btn.clicked(ev); }; onContainsMouseChanged: used = false; property bool used: false }
    Tip { shown: btn.hot && !mouse.used; text: btn.tip }
}

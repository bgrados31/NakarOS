import QtQuick
import QtQuick.Shapes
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
    // angular: a box; soft, outlined and light under the pointer; filled, red with a cut corner
    readonly property bool boxed: Theme.angular && label !== "" && !filled && (soft || on)
    property color ink: boxed && hot && !on ? Theme.nav : filled ? Theme.redText : danger && hot ? Theme.danger : on ? Theme.accentText : Theme.cream
    readonly property bool hot: mouse.containsMouse && enabled
    signal clicked(var ev)
    implicitWidth: label ? inner.implicitWidth + size * 0.8 : size; implicitHeight: size
    width: implicitWidth; height: size
    opacity: enabled ? 1 : 0.35
    Accessible.role: Accessible.Button; Accessible.name: label || tip
    Rectangle {
        anchors.fill: parent; radius: Theme.r(height / 2)
        visible: !(Theme.angular && btn.filled)
        border { width: btn.boxed || (Theme.angular && btn.soft) ? 1 : 0; color: btn.on ? Theme.red : Theme.creamA(btn.boxed ? 0.45 : 0.14) }
        color: btn.boxed ? (btn.on ? Theme.fade(Theme.red, btn.hot ? 0.28 : 0.18) : Theme.creamA(btn.hot ? 1 : 0)) : btn.filled ? (btn.hot ? Qt.lighter(Theme.red, 1.08) : Theme.red)
            : btn.danger && btn.hot ? Theme.fade(Theme.danger, 0.16) : btn.on ? Theme.fade(Theme.red, btn.hot ? 0.28 : 0.18)
            : Theme.creamA((btn.hot ? 0.10 : 0) + (btn.soft ? 0.07 : 0))
        scale: mouse.pressed && !Theme.plain ? 0.92 : 1
        Behavior on color { ColorAnimation { duration: 130 } }
        Behavior on scale { NumberAnimation { duration: 120; easing.type: Easing.OutCubic } }
    }
    Loader {
        active: Theme.angular && btn.filled; anchors.fill: parent
        sourceComponent: Shape { ShapePath { strokeWidth: -1; fillColor: btn.hot ? Qt.lighter(Theme.red, 1.12) : Theme.red; PathSvg { path: "M0 0 H" + btn.width + " V" + (btn.height - 8) + " L" + (btn.width - 8) + " " + btn.height + " H0 Z" } } }
    }
    Row {
        id: inner
        anchors.centerIn: parent; spacing: 7
        VIcon { visible: btn.icon !== ""; anchors.verticalCenter: parent.verticalCenter; anchors.horizontalCenterOffset: 1; name: btn.icon || "file"; size: btn.iconSize; color: btn.ink }
        Say { visible: btn.label !== ""; anchors.verticalCenter: parent.verticalCenter; text: Theme.angular ? btn.label.toUpperCase() : btn.label; color: btn.ink; strong: Theme.angular ? 700 : 620; font.letterSpacing: Theme.angular ? 1.1 : 0; size: (btn.size < 34 ? 13 : 14) - (Theme.angular ? 2 : 0) }
    }
    Rectangle {
        visible: btn.badge !== ""
        anchors.right: parent.right; anchors.top: parent.top; anchors.margins: -1
        width: Math.max(16, mark.implicitWidth + 8); height: 16; radius: Theme.r(8); color: Theme.red
        Say { id: mark; anchors.centerIn: parent; text: btn.badge; size: 10; strong: 700; color: Theme.redText }
    }
    MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: btn.enabled ? Qt.PointingHandCursor : Qt.ArrowCursor; onClicked: ev => { used = true; btn.clicked(ev); }; onContainsMouseChanged: used = false; property bool used: false }
    Tip { shown: btn.hot && !mouse.used; text: btn.tip }
}

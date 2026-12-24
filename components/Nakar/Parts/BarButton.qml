import QtQuick

// Bar button: icon, label, and ▾ if it opens a menu. `on`: active setting; `accent`: something waiting ("PASTE");
// `danger`: red on hover. With `lit`, only the icon color changes.
Item {
    id: btn
    property string icon: ""
    property string label: ""
    property string tip: ""
    property bool drop: false
    property bool on: false
    property bool lit: false
    property bool accent: false
    property bool danger: false
    property bool files: false             // dragging files over it clicks it repeatedly (back arrows)
    signal activated(Item from)
    readonly property bool hot: mouse.containsMouse && enabled
    implicitWidth: Math.max(34, inner.implicitWidth + 20); implicitHeight: 28
    width: implicitWidth; height: implicitHeight
    opacity: enabled ? 1 : 0.28
    readonly property color ink: on ? Theme.nav : lit ? Theme.red : Theme.cream
    Plate {
        anchors.fill: parent
        visible: btn.on || btn.hot || btn.accent || hold.containsDrag
        fill: hold.containsDrag ? Theme.fade(Theme.red, 0.3) : btn.on ? Theme.cream : btn.accent ? (btn.hot ? Theme.red : Theme.fade(Theme.red, 0.25))
            : btn.danger ? Theme.fade(Theme.danger, 0.3) : Theme.creamA(0.09)
    }
    Row {
        id: inner
        anchors.centerIn: parent; spacing: 6
        VIcon { visible: btn.icon !== ""; anchors.verticalCenter: parent.verticalCenter; name: btn.icon || "mark"; size: 16; color: btn.ink; opacity: btn.on || btn.hot || btn.accent || btn.lit ? 1 : 0.78 }
        Text {
            visible: btn.label !== ""
            anchors.verticalCenter: parent.verticalCenter
            text: btn.label; color: btn.ink; opacity: btn.on || btn.hot || btn.accent ? 1 : 0.85
            font.family: Theme.cond; font.pixelSize: 14; font.weight: Font.DemiBold; font.letterSpacing: Theme.angular ? 1.1 : 0.2
        }
        VIcon { visible: btn.drop; anchors.verticalCenter: parent.verticalCenter; name: "chev"; size: 9; color: btn.ink; opacity: 0.6 }
    }
    MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: btn.enabled ? Qt.PointingHandCursor : Qt.ArrowCursor; onClicked: btn.activated(btn) }
    DropArea { id: hold; anchors.fill: parent; enabled: btn.files; onEntered: drag => drag.accepted = drag.hasUrls; onDropped: ev => ev.accept(Qt.IgnoreAction) }
    Timer { interval: 800; repeat: true; running: hold.containsDrag && btn.enabled; onTriggered: btn.activated(btn) }
    Tip { shown: btn.hot; text: btn.tip }
}

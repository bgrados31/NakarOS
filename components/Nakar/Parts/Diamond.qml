import QtQuick

// Icon button: a diamond in angular themes and a circle in the others. Brightens on hover or when `on`.
// `big` is the primary button in a row (play). `glyph` draws a character instead of the icon.
Item {
    id: root
    property string icon: ""
    property string glyph: ""
    property real size: 35
    property bool big: false
    property bool on: false
    property string badge: ""
    property string tip: ""
    property var hintTo: null            // the item with `hint` describing what the hovered button does
    readonly property bool hovered: mouse.containsMouse
    readonly property bool hot: hovered && enabled
    signal clicked()
    width: size; height: size
    opacity: enabled ? 1 : 0.3
    onHoveredChanged: if (hintTo) { if (hovered) hintTo.hint = tip; else if (hintTo.hint === tip) hintTo.hint = "" }

    Rectangle {
        anchors.centerIn: parent
        width: root.size * (Theme.angular ? 0.7 : 0.96); height: width
        rotation: Theme.angular ? 45 : 0; radius: Theme.angular ? 0 : width / 2
        color: root.big ? (root.hot ? Theme.white : Theme.cream) : root.hot ? Theme.fade(Theme.teal, 0.22) : Theme.navA(0.55)
        border.width: root.big ? 0 : 2
        border.color: root.hot || root.on ? Theme.teal : Theme.creamA(Theme.angular ? 0.6 : 0.25)
        Behavior on color { ColorAnimation { duration: 120 } }
    }
    VIcon {
        visible: root.glyph === ""
        anchors.centerIn: parent
        anchors.horizontalCenterOffset: root.big && root.icon === "play" ? 2 : 0
        name: root.icon || "mark"; size: Math.round(root.size * (root.big ? 0.34 : 0.37))
        color: root.big ? Theme.nav : root.hot ? Theme.white : root.on ? Theme.teal : Theme.cream
    }
    Text {
        visible: root.glyph !== ""
        anchors.centerIn: parent; anchors.verticalCenterOffset: -1
        text: root.glyph; color: root.hot ? Theme.white : Theme.cream
        font.family: Theme.ui; font.pixelSize: root.size * 0.48; font.weight: Font.Bold
    }
    Text {
        visible: root.badge !== ""
        anchors.right: parent.right; anchors.top: parent.top; anchors.rightMargin: 2
        text: root.badge; color: Theme.teal; font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.Bold
    }
    MouseArea {
        id: mouse
        anchors.fill: parent; hoverEnabled: true
        cursorShape: root.enabled ? Qt.PointingHandCursor : Qt.ArrowCursor
        onClicked: root.clicked()
    }
}

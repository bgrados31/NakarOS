import QtQuick

// Scrollbar for a Flickable or list. Only appears when content does not fit.
Item {
    id: root
    required property Flickable target
    visible: target.contentHeight > target.height + 1
    width: 10
    Rectangle { anchors.horizontalCenter: parent.horizontalCenter; width: 2; height: parent.height; color: Theme.lineA(0.06) }
    Rectangle {
        id: thumb
        anchors.horizontalCenter: parent.horizontalCenter
        width: mouse.containsMouse || mouse.pressed ? 6 : 4; radius: Theme.angular ? 0 : 3
        height: Math.max(40, root.target.visibleArea.heightRatio * root.height)
        y: (root.height - height) * Math.max(0, Math.min(1, (root.target.contentY - root.target.originY) / Math.max(1, root.target.contentHeight - root.target.height)))
        color: Theme.cream
        opacity: mouse.containsMouse || mouse.pressed || root.target.moving ? 0.85 : 0.5
        Behavior on width { NumberAnimation { duration: 120 } }
        Behavior on opacity { NumberAnimation { duration: 150 } }
    }
    MouseArea {
        id: mouse
        anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; preventStealing: true
        property real grab: 0
        function to(y) {
            const free = Math.max(1, height - thumb.height), all = root.target.contentHeight - root.target.height;
            root.target.contentY = root.target.originY + Math.max(0, Math.min(1, y / free)) * all;
        }
        onPressed: ev => { grab = ev.y >= thumb.y && ev.y <= thumb.y + thumb.height ? ev.y - thumb.y : thumb.height / 2; to(ev.y - grab); }
        onPositionChanged: ev => { if (pressed) to(ev.y - grab); }
    }
}

import QtQuick

// Nako's home in a bar that does not expand: it rests there while not out, and a click brings it down to the desktop. If the bar can grow, prefer Scene.
Item {
    id: root
    required property var nakar
    readonly property var brain: nakar.mascot
    readonly property bool here: brain.enabled && !brain.out && !brain.touring
    property real size: 36
    readonly property real room: brain.enabled ? Math.round(size) : 0      // space to leave free for it
    width: room; height: size
    visible: brain.enabled
    Component.onCompleted: brain.nest = root
    Component.onDestruction: if (brain.nest === root) brain.nest = null
    Body {
        id: rig
        nakar: root.nakar; nested: true
        anchors.horizontalCenter: parent.horizontalCenter; y: root.here ? parent.height - size - 4 : parent.height
        size: Math.round(root.size * .74); shadow: false; claws: .72; pause: 4; settles: true; resting: root.nakar.effort.resting; still: root.brain.still
        look: root.brain.look; tone: root.brain.tone; shine: root.brain.shine; live: root.here
        mood: root.nakar.notices.quiet ? "asleep" : "normal"
        gaze: touch.containsMouse ? Qt.point((touch.mouseX / width - .5) * 2, .2) : Qt.point(0, 0)
        visible: y < parent.height - 1
        Behavior on y { NumberAnimation { duration: 260; easing.type: Easing.OutBack } }
    }
    MouseArea { id: touch; anchors.fill: parent; enabled: root.here; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onEntered: rig.play("nod"); onClicked: root.brain.summon() }
}

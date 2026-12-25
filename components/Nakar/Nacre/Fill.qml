import QtQuick
import Nakar.Parts

// Progress from 0 to 1. If not yet known, a quiet segment at the start.
Rectangle {
    property real level: 0
    height: 4; radius: Theme.r(2); color: Theme.creamA(0.12)
    Rectangle {
        id: done
        width: parent.width * (parent.level >= 0 ? Math.min(1, parent.level) : 0.12); height: parent.height; radius: Theme.r(2); color: Theme.angular ? Theme.teal : Theme.red
        // tiny steps do not animate: otherwise song progress redraws the window nonstop
        Behavior on width { id: slide; enabled: !Theme.plain && Math.abs((slide.targetValue ?? 0) - done.width) > 6; NumberAnimation { duration: 240; easing.type: Easing.OutCubic } }
    }
}

// The language. Nako says hello in it.
import QtQuick
import Nakar.Parts
import "Ink.js" as Ink
import "../Languages.js" as Languages
import "Search.js" as Search

Item {
    id: step
    required property var app
    required property var face
    readonly property var all: Languages.offered(app.places.spoken || ["en"], app.places.formats)
    readonly property bool halfway: { const l = all.find(l => l.id === app.tongue); return !!l && !l.full; }
    function hello() { face.say(Languages.hello(app.tongue)); face.act("greet"); }
    Component.onCompleted: Qt.callLater(hello)
    // A wheel: the chosen one in the middle, and the rest fading above and below. It goes around, so there is no first and last
    PathView {
        id: wheel
        readonly property real each: 50
        x: parent.width / 2 + 20; y: 96; width: 380; height: parent.height - 220
        clip: true; interactive: true; focus: true; activeFocusOnTab: true
        model: step.all; pathItemCount: Math.min(count, Math.floor(height / each) | 1)
        snapMode: PathView.SnapToItem; preferredHighlightBegin: 0.5; preferredHighlightEnd: 0.5; highlightRangeMode: PathView.StrictlyEnforceRange; highlightMoveDuration: Theme.plain ? 0 : 320
        // The list grows when it is known what the disc has: it stays on the same one, and only what the person does counts as choosing
        property bool chosen: false
        function meet() { chosen = false; const i = step.all.findIndex(l => l.id === step.app.tongue); if (i >= 0) positionViewAtIndex(i, PathView.Center); currentIndex = Math.max(0, i); }
        Component.onCompleted: { meet(); forceActiveFocus(); }
        onModelChanged: Qt.callLater(meet)
        onDraggingChanged: if (dragging) chosen = true
        path: Path {
            startX: wheel.width / 2; startY: wheel.height / 2 - wheel.pathItemCount * wheel.each / 2
            PathAttribute { name: "near"; value: 0 }
            PathLine { x: wheel.width / 2; y: wheel.height / 2 }
            PathAttribute { name: "near"; value: 1 }
            PathLine { x: wheel.width / 2; y: wheel.height / 2 + wheel.pathItemCount * wheel.each / 2 }
            PathAttribute { name: "near"; value: 0 }
        }
        // The language changes when it stops, not with each one that goes by
        onCurrentIndexChanged: settle.restart()
        Timer { id: settle; interval: 260; onTriggered: { const l = step.all[wheel.currentIndex]; if (!l || wheel.moving) { if (wheel.moving) restart(); return; } if (wheel.chosen && l.id !== step.app.tongue) { step.app.speak(l.id); step.hello(); } } }
        function turn(n) { chosen = true; if (n > 0) for (let i = 0; i < n; i++) incrementCurrentIndex(); else for (let i = 0; i > n; i--) decrementCurrentIndex(); }
        Keys.onUpPressed: turn(-1)
        Keys.onDownPressed: turn(1)
        // Writing the beginning of its name goes to it
        property string typed: ""
        Timer { id: forget; interval: 900; onTriggered: wheel.typed = "" }
        Keys.onPressed: e => { if (!e.text || e.modifiers & (Qt.ControlModifier | Qt.AltModifier) || !e.text.trim()) return; typed += Search.plain(e.text); forget.restart(); const i = step.all.findIndex(l => Search.plain(Languages.name(l.id)).startsWith(typed) || Search.plain(Languages.latin(l.id)).startsWith(typed)); if (i >= 0) { chosen = true; currentIndex = i; } e.accepted = true; }
        WheelHandler { property real rest: 0; onWheel: w => { rest += w.angleDelta.y || w.pixelDelta.y * 2; const n = Math.trunc(rest / 90); if (n) { rest -= n * 90; wheel.turn(-n); } } }
        delegate: Item {
            id: one
            required property var modelData
            required property int index
            readonly property bool on: PathView.isCurrentItem
            readonly property real near: PathView.near ?? 0
            width: wheel.width; height: wheel.each; opacity: Math.min(1, 0.06 + near * 1.05)
            Accessible.role: Accessible.RadioButton; Accessible.name: word.text; Accessible.checked: on
            Rectangle { x: 14; anchors.verticalCenter: parent.verticalCenter; width: 9; height: 9; radius: 5; color: Ink.red; scale: one.on ? 1 : 0; Behavior on scale { enabled: !Theme.plain; NumberAnimation { duration: 200; easing.type: Easing.OutBack } } }
            Line {
                id: word
                x: 38; anchors.verticalCenter: parent.verticalCenter; transformOrigin: Item.Left
                title: true; size: 28; scale: 0.72 + 0.28 * Math.pow(one.near, 1.6); text: Languages.name(one.modelData.id); color: one.on || touch.containsMouse ? "white" : Ink.dim
                Behavior on color { enabled: !Theme.plain; ColorAnimation { duration: 160 } }
            }
            MouseArea { id: touch; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: { wheel.forceActiveFocus(); wheel.chosen = true; wheel.currentIndex = one.index; } }
        }
    }
    Line { visible: step.halfway; x: wheel.x + 38; y: wheel.y + wheel.height + 6; width: 340; wrapMode: Text.Wrap; quiet: true; size: 14; text: qsTr("NakarOS is not in this language yet: its screens will be in English") }
}

// The wave crossing the desktop from side to side. Sits above everything except fullscreen windows, takes no clicks, and only exists while passing.
import QtQuick
import Quickshell
import Quickshell.Wayland
import Nakar.Nako

PanelWindow {
    id: root
    required property var nakar
    readonly property var brain: nakar.mascot
    color: "transparent"
    exclusionMode: ExclusionMode.Ignore
    anchors { left: true; right: true; bottom: true }
    implicitHeight: Math.ceil(wave.tall * 1.75)
    WlrLayershell.layer: WlrLayer.Top
    WlrLayershell.namespace: "nakar-wave"
    mask: Region {}
    function surface(x) { return wave.surface(x) }
    readonly property alias front: wave.front
    readonly property alias tall: wave.tall
    readonly property bool rolling: wave.going
    property bool begun: false
    function begin() { if (begun || width < 200) return; begun = true; wave.start(brain.seaway); brain.cue("wave") }
    onWidthChanged: begin()
    Component.onCompleted: { brain.sea = root; begin() }
    Component.onDestruction: if (brain.sea === root) brain.sea = null
    Wave { id: wave; anchors.fill: parent; onDone: root.brain.seaway = 0 }
}

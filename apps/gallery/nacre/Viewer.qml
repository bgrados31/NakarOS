import QtQuick
import Nakar.Parts
import Nakar.Nacre
import ".."

// A photo or video filling the window. Below, the filmstrip of the rest; above, actions in the header.
Item {
    id: view
    required property var win
    required property var lib
    readonly property alias stage: stage
    readonly property bool chrome: !win.full || awake      // in fullscreen the islands tuck away
    property bool awake: true
    readonly property bool low: height < 420
    property bool quiet: false                             // with the editor open
    function wake() { awake = true; rest.restart(); }
    Timer { id: rest; interval: 2400; onTriggered: view.awake = false }
    function center() { strip.positionViewAtIndex(win.index, ListView.Center); }

    // photo color fills the window
    Image {
        id: tone
        anchors.fill: parent
        source: view.visible && view.win.cur && !Theme.plain ? (view.win.cur.video ? "" : view.win.src(view.win.cur.path)) : ""
        sourceSize: Qt.size(20, 20); fillMode: Image.Stretch; smooth: true; asynchronous: true
        opacity: status === Image.Ready ? 1 : 0
        Behavior on opacity { NumberAnimation { duration: 260 } }
    }
    Rectangle { anchors.fill: parent; color: view.win.full ? "#000000" : Theme.fade(Theme.nav, Theme.dark ? 0.72 : 0.66) }

    Stage {
        id: stage
        win: view.win
        opacity: view.quiet ? 0 : 1
        readonly property real edge: view.win.full || view.win.width < 700 ? 0 : Theme.rim
        x: edge; width: parent.width - 2 * edge
        y: view.win.full ? 0 : Theme.under
        height: view.win.full ? parent.height : Math.max(60, parent.height - y - (film.shown ? 60 + 2 * Theme.rim : Theme.rim))
        controls: VideoBar { stage: view.stage; win: view.win }
        controlsInset: 12
    }
    // only if the mouse actually moved: while video plays, Qt repeats the event at the same spot and the islands never hid
    HoverHandler {
        property point last: Qt.point(-1, -1)
        cursorShape: view.win.full && !view.awake ? Qt.BlankCursor : Qt.ArrowCursor
        onPointChanged: { const p = point.position; if (Math.abs(p.x - last.x) + Math.abs(p.y - last.y) < 2) return; last = Qt.point(p.x, p.y); view.wake(); stage.wakeControls(); }
    }

    component Arrow: Item {
        id: arrow
        property int dir: 1
        visible: view.win.items.length > 1 && !view.win.showing && !view.quiet
        width: 84; height: stage.height * 0.6; y: stage.y + (stage.height - height) / 2
        x: dir < 0 ? 0 : view.width - width
        RoundButton {
            anchors.centerIn: parent; size: 46; soft: true; icon: arrow.dir < 0 ? "left" : "right"
            opacity: over.containsMouse || hot ? 1 : 0
            Behavior on opacity { NumberAnimation { duration: 150 } }
            Rectangle { z: -1; anchors.fill: parent; radius: 23; color: Theme.fade(Theme.panel, 0.8) }
            onClicked: view.win.go(arrow.dir)
        }
        MouseArea { id: over; z: -1; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: view.win.go(arrow.dir) }
    }
    Arrow { dir: -1 }
    Arrow { dir: 1 }

    ActionBar {
        id: film
        shown: view.win.items.length > 1 && !view.low && !view.win.full && !view.quiet
        behind: null
        height: 60
        Item {
            width: strip.width + 16; height: 48
            ListView {
                id: strip
                x: 8
                width: Math.min(contentWidth, view.width - 76, 760); height: 48
                orientation: ListView.Horizontal; spacing: 4; clip: true; boundsBehavior: Flickable.StopAtBounds
                model: film.visible ? view.win.items : []
                highlightMoveDuration: 200
                delegate: Item {
                    id: sw
                    required property var modelData
                    required property int index
                    property string thumb: ""
                    readonly property bool on: index === view.win.index
                    width: on ? 66 : 38; height: 48
                    Behavior on width { enabled: !Theme.plain; NumberAnimation { duration: 180; easing.type: Easing.OutCubic } }
                    Component.onCompleted: view.lib.ask(modelData, sw)
                    Component.onDestruction: view.lib.drop(modelData, sw)
                    RoundImage { anchors.fill: parent; anchors.topMargin: sw.on ? 0 : 5; anchors.bottomMargin: anchors.topMargin; radius: sw.on ? 14 : 9; source: sw.thumb; pixels: 160; icon: sw.modelData.video ? "video" : "" }
                    Rectangle { visible: sw.on; anchors.fill: parent; radius: 14; color: "transparent"; border.width: 2.5; border.color: Theme.red }
                    MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: view.win.index = sw.index }
                }
            }
            // the filmstrip fades out along its edges
            Repeater {
                model: 2
                Rectangle {
                    required property int index
                    parent: strip
                    visible: index ? !strip.atXEnd : !strip.atXBeginning
                    x: index ? strip.width - width + 1 : -1; z: 2; width: 36; height: strip.height
                    gradient: Gradient {
                        orientation: Gradient.Horizontal
                        GradientStop { position: index ? 1 : 0; color: Theme.panel }
                        GradientStop { position: index ? 0 : 1; color: Theme.fade(Theme.panel, 0) }
                    }
                }
            }
        }
    }
    Connections { target: view.win; function onIndexChanged() { strip.positionViewAtIndex(view.win.index, ListView.Contain); } }

    // current zoom level; click resets to fit
    RoundButton {
        visible: stage.showsImage && stage.ready && !stage.fitted && !view.quiet
        anchors.right: parent.right; anchors.rightMargin: 20; y: parent.height - height - 22
        label: qsTr("%1%").arg(Math.round(stage.k * 100)); icon: "full"; soft: true; tip: qsTr("Fit to window  ·  0")
        Rectangle { z: -1; anchors.fill: parent; radius: height / 2; color: Theme.fade(Theme.panel, 0.85) }
        onClicked: stage.fit()
    }
}

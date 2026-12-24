import QtQuick

// How each Nako sound looks: falling drops, glasses, wooden bars, or a breath. Moves when it plays.
Item {
    id: root
    property string style: "drop"
    property color color: "#000"
    property bool playing: false
    readonly property var shape: ({
        drop: {w: 1, r: 1, gap: 3, h: [.24, .34, .20, .42, .28, .5], y: [.8, .55, .75, .4, .6, .16]},
        whisper: {w: .7, r: 1, gap: 4, h: [.35, .8, .5, 1, .6, .4], y: null},
        wood: {w: 1, r: .3, gap: 2, h: [.3, .3, .6, .6, 1, .45], y: null},
        crystal: {w: .22, r: 1, gap: 7, h: [.5, 1, .7, .4, .85, .3], y: null}
    })[style] ?? {w: 1, r: 1, gap: 3, h: [.5, .5, .5, .5, .5, .5], y: null}
    implicitWidth: 64; implicitHeight: 28
    Row {
        anchors.horizontalCenter: parent.horizontalCenter
        height: parent.height; spacing: root.shape.gap
        Repeater {
            model: 6
            Item {
                id: one
                required property int index
                readonly property real tall: Math.max(3, root.shape.h[index] * root.height)
                width: root.shape.y ? tall : Math.max(2, 8 * root.shape.w); height: root.height
                property real beat: 1
                SequentialAnimation on beat {
                    running: root.playing && root.visible; loops: Animation.Infinite; alwaysRunToEnd: true
                    PauseAnimation { duration: one.index * 60 }
                    NumberAnimation { to: .45; duration: 130; easing.type: Easing.InOutSine }
                    NumberAnimation { to: 1; duration: 160; easing.type: Easing.InOutSine }
                    PauseAnimation { duration: (5 - one.index) * 60 }
                }
                Rectangle {
                    width: parent.width; height: root.shape.y ? width : one.tall * one.beat
                    y: root.shape.y ? (parent.height - height) * (root.shape.y[one.index] * one.beat) : root.style === "wood" ? parent.height - height : (parent.height - height) / 2
                    radius: root.shape.r * width / 2; color: root.color; antialiasing: true
                }
            }
        }
    }
}

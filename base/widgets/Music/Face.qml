import QtQuick
import Nakar.Parts
import Nakar.Parts as P
import Nakar.Nacre
import Nakar.Widgets

WidgetCard {
    id: root
    readonly property bool light: w.nakar.quality === "light"
    readonly property real esc: Math.max(0.7, Math.min(2, Math.min(width / 320, height / 156)))
    margin: Math.round(16 * Math.min(1.25, Math.max(0.75, esc)))

    // Playing state
    Item {
        visible: root.w.has
        anchors.fill: parent
        readonly property real barTall: root.w.canSearch ? Math.round(30 * root.esc) : 0
        readonly property real barGap: root.w.canSearch ? Math.round(10 * root.esc) : 0
        readonly property real tallSup: Math.max(40, height - barTall - barGap)
        readonly property real artworkSide: Math.min(tallSup, Math.round(84 * root.esc))

        Item {
            id: sup
            width: parent.width; height: parent.tallSup

            Item {
                id: photo
                width: sup.parent.artworkSide; height: width
                anchors.verticalCenter: parent.verticalCenter
                RoundImage {
                    anchors.fill: parent
                    radius: Math.min(root.w.nakar.theme.radius, Math.round(14 * root.esc))
                    source: root.w.artwork
                    seed: root.w.title
                    icon: "music"
                }
                MouseArea {
                    anchors.fill: parent; cursorShape: Qt.PointingHandCursor
                    onClicked: root.w.open()
                }
            }

            Column {
                anchors {
                    left: photo.right; leftMargin: Math.round(12 * root.esc)
                    right: parent.right
                    verticalCenter: parent.verticalCenter
                }
                spacing: Math.round(6 * root.esc)

                Column {
                    width: parent.width
                    spacing: Math.round(2 * root.esc)
                    Text {
                        width: parent.width; text: root.w.title; color: root.c.text
                        elide: Text.ElideRight
                        font { family: root.family; pixelSize: Math.round(15 * root.esc); weight: 700 }
                    }
                    Text {
                        width: parent.width; text: root.w.artist; color: root.c.muted
                        elide: Text.ElideRight
                        font { family: root.family; pixelSize: Math.round(12 * root.esc); weight: 500 }
                    }
                }

                Row {
                    spacing: Math.round(6 * root.esc)
                    Repeater {
                        model: [
                            {ic: "prev", prim: false, fn: () => root.w.previous()},
                            {ic: root.w.plays ? "pause" : "play", prim: true, fn: () => root.w.toggle()},
                            {ic: "next", prim: false, fn: () => root.w.next()}
                        ]
                        Rectangle {
                            id: b
                            required property var modelData
                            readonly property real size: Math.round((modelData.prim ? 34 : 30) * root.esc)
                            width: size; height: size; radius: size / 2
                            anchors.verticalCenter: parent.verticalCenter
                            color: modelData.prim
                                ? (mb.containsMouse ? Theme.mix(root.c.accent, root.c.onAccent, 0.14) : root.c.accent)
                                : (mb.containsMouse ? Theme.fade(root.c.text, 0.14) : Theme.fade(root.c.text, 0.07))
                            Behavior on color { enabled: !root.light; ColorAnimation { duration: 120 } }
                            VIcon {
                                anchors.centerIn: parent
                                name: b.modelData.ic
                                size: Math.round((b.modelData.prim ? 16 : 15) * root.esc)
                                color: b.modelData.prim ? root.c.onAccent : root.c.text
                            }
                            MouseArea {
                                id: mb
                                anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor
                                onClicked: b.modelData.fn()
                            }
                        }
                    }
                }
            }
        }

        // Progreso interactivo
        Item {
            visible: root.w.canSearch
            y: sup.height + parent.barGap
            width: parent.width; height: parent.barTall

            Item {
                id: track
                width: parent.width; height: Math.round(14 * root.esc)
                Rectangle {
                    anchors.verticalCenter: parent.verticalCenter
                    width: parent.width; height: Math.round(5 * root.esc); radius: height / 2
                    color: Theme.fade(root.c.text, 0.14)
                    Rectangle {
                        width: Math.max(height, parent.width * root.w.progress)
                        height: parent.height; radius: height / 2
                        color: root.c.accent
                    }
                }
                MouseArea {
                    anchors.fill: parent; cursorShape: Qt.PointingHandCursor; preventStealing: true
                    function seek(x) { root.w.seekTo(x / Math.max(1, width)) }
                    onPressed: e => seek(e.x)
                    onPositionChanged: e => { if (pressed) seek(e.x) }
                }
            }

            Text {
                anchors { left: parent.left; bottom: parent.bottom }
                text: P.Format.clock(root.w.position * 1000)
                color: root.c.muted
                font { family: root.family; pixelSize: Math.round(10 * root.esc); weight: 500 }
            }
            Text {
                anchors { right: parent.right; bottom: parent.bottom }
                text: P.Format.clock(root.w.duration * 1000)
                color: root.c.muted
                font { family: root.family; pixelSize: Math.round(10 * root.esc); weight: 500 }
            }
        }
    }

    // Clean empty state
    Item {
        visible: !root.w.has
        anchors.fill: parent
        Row {
            anchors.centerIn: parent
            width: parent.width
            spacing: Math.round(12 * root.esc)

            Rectangle {
                id: disk
                width: Math.round(52 * root.esc); height: width
                radius: Math.min(root.w.nakar.theme.radius, Math.round(16 * root.esc))
                anchors.verticalCenter: parent.verticalCenter
                color: Theme.fade(root.c.accent, 0.14)
                VIcon {
                    anchors.centerIn: parent; name: "music"
                    size: Math.round(24 * root.esc); color: root.c.accent
                }
            }

            Column {
                width: Math.max(40, parent.width - disk.width - parent.spacing)
                anchors.verticalCenter: parent.verticalCenter
                spacing: Math.round(4 * root.esc)

                Text {
                    width: parent.width; text: qsTr("Nothing playing"); color: root.c.text
                    elide: Text.ElideRight
                    font { family: root.family; pixelSize: Math.round(15 * root.esc); weight: 700 }
                }
                Text {
                    width: parent.width; text: qsTr("Music you play will appear here"); color: root.c.muted
                    elide: Text.ElideRight
                    font { family: root.family; pixelSize: Math.round(12 * root.esc) }
                }
                Rectangle {
                    width: Math.min(parent.width, openTxt.implicitWidth + Math.round(20 * root.esc))
                    height: Math.round(26 * root.esc); radius: height / 2
                    color: maOpen.containsMouse ? Theme.fade(root.c.accent, 0.24) : Theme.fade(root.c.accent, 0.14)
                    Behavior on color { enabled: !root.light; ColorAnimation { duration: 120 } }
                    Text {
                        id: openTxt
                        anchors.centerIn: parent
                        text: qsTr("Open Music"); color: root.c.accent
                        font { family: root.family; pixelSize: Math.round(11 * root.esc); weight: 650 }
                    }
                    MouseArea {
                        id: maOpen
                        anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor
                        onClicked: root.w.open()
                    }
                }
            }
        }
    }
}

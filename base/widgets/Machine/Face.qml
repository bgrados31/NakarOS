import QtQuick
import Nakar.Parts
import Nakar.Widgets

WidgetCard {
    id: root
    readonly property bool light: w.nakar.quality === "light"
    readonly property real esc: Math.max(0.7, Math.min(2, Math.min(width / 320, height / 196)))
    margin: Math.round(16 * Math.min(1.25, Math.max(0.75, esc)))

    readonly property bool stateRow: w.hasBattery || w.hasNetwork
    readonly property int rows: (stateRow ? 1 : 0) + (w.hasSound ? 1 : 0) + (w.hasBrightness ? 1 : 0)
    readonly property real gap: Math.round(10 * esc)

    component Slider: Rectangle {
        id: slider
        property string icon: ""
        property real value: 0
        property bool off: false
        property bool canToggle: false
        signal moved(real v)
        signal toggled()

        property real hand: -1
        readonly property real seen: hand >= 0 ? hand : value

        width: parent.width
        radius: height / 2
        color: Theme.fade(root.c.text, 0.09)
        clip: true

        Rectangle {
            width: Math.max(height, parent.width * slider.seen)
            height: parent.height; radius: height / 2
            color: slider.off ? Theme.fade(root.c.text, 0.14) : Theme.fade(root.c.accent, root.w.nakar.theme.night ? 0.38 : 0.26)
        }

        MouseArea {
            anchors.fill: parent; preventStealing: true; cursorShape: Qt.PointingHandCursor
            function puts(x) { slider.hand = Math.max(0, Math.min(1, x / Math.max(1, width))); slider.moved(slider.hand) }
            onPressed: e => puts(e.x)
            onPositionChanged: e => { if (pressed) puts(e.x) }
            onReleased: loose.restart()
            onWheel: e => slider.moved(slider.value + Math.sign(e.angleDelta.y) * 0.05)
        }
        Timer { id: loose; interval: 350; onTriggered: slider.hand = -1 }

        Item {
            id: iconZone
            width: parent.height; height: parent.height
            VIcon {
                anchors.centerIn: parent
                name: slider.icon
                size: Math.round(18 * root.esc)
                color: slider.off ? root.c.muted : root.c.text
            }
            MouseArea {
                enabled: slider.canToggle
                anchors.fill: parent
                cursorShape: enabled ? Qt.PointingHandCursor : Qt.ArrowCursor
                onClicked: slider.toggled()
            }
        }

        Text {
            anchors { right: parent.right; rightMargin: Math.round(14 * root.esc); verticalCenter: parent.verticalCenter }
            text: qsTr("%1%").arg(Math.round(slider.seen * 100))
            color: slider.off ? root.c.muted : root.c.text
            font { family: root.family; pixelSize: Math.round(12 * root.esc); weight: 650 }
        }
    }

    Column {
        id: col
        anchors.fill: parent
        spacing: root.gap
        readonly property real rowTall: root.rows > 0 ? Math.max(30, (height - root.gap * (root.rows - 1)) / root.rows) : height

        // Battery and network (only the ones present)
        Row {
            visible: root.stateRow
            width: parent.width; height: col.rowTall
            spacing: root.gap
            readonly property bool two: root.w.hasBattery && root.w.hasNetwork
            readonly property real entryWide: two ? (width - spacing) / 2 : width

            Rectangle {
                visible: root.w.hasBattery
                width: parent.entryWide; height: parent.height
                radius: Math.min(root.w.nakar.theme.radius, Math.round(16 * root.esc))
                color: Theme.fade(root.c.raised, 0.78)
                border { width: 1; color: Theme.fade(root.c.text, root.w.nakar.theme.night ? 0.12 : 0.08) }

                Row {
                    anchors { fill: parent; leftMargin: Math.round(10 * root.esc); rightMargin: Math.round(10 * root.esc) }
                    spacing: Math.round(8 * root.esc)
                    Rectangle {
                        id: icBat
                        width: Math.round(28 * root.esc); height: width; radius: width / 2
                        anchors.verticalCenter: parent.verticalCenter
                        color: Theme.fade(root.c.accent, root.w.loading ? 0.22 : 0.12)
                        VIcon {
                            anchors.centerIn: parent
                            name: root.w.loading ? "bolt" : "battery"
                            size: Math.round(15 * root.esc)
                            color: root.c.accent
                        }
                    }
                    Column {
                        width: Math.max(20, parent.width - icBat.width - parent.spacing)
                        anchors.verticalCenter: parent.verticalCenter
                        Text {
                            width: parent.width; text: root.w.batteryText; color: root.c.text
                            elide: Text.ElideRight
                            font { family: root.family; pixelSize: Math.round(13 * root.esc); weight: 700 }
                        }
                        Text {
                            width: parent.width; text: root.w.batteryDetail; color: root.c.muted
                            elide: Text.ElideRight
                            font { family: root.family; pixelSize: Math.round(11 * root.esc) }
                        }
                    }
                }
            }

            Rectangle {
                visible: root.w.hasNetwork
                width: parent.entryWide; height: parent.height
                radius: Math.min(root.w.nakar.theme.radius, Math.round(16 * root.esc))
                color: maNetwork.containsMouse ? Theme.fade(root.c.accent, 0.16) : Theme.fade(root.c.raised, 0.78)
                border { width: 1; color: Theme.fade(root.c.text, root.w.nakar.theme.night ? 0.12 : 0.08) }
                Behavior on color { enabled: !root.light; ColorAnimation { duration: 120 } }

                Row {
                    anchors { fill: parent; leftMargin: Math.round(10 * root.esc); rightMargin: Math.round(10 * root.esc) }
                    spacing: Math.round(8 * root.esc)
                    Rectangle {
                        id: icNetwork
                        width: Math.round(28 * root.esc); height: width; radius: width / 2
                        anchors.verticalCenter: parent.verticalCenter
                        color: root.w.connectedNetwork ? root.c.accent : Theme.fade(root.c.text, 0.10)
                        VIcon {
                            anchors.centerIn: parent
                            name: root.w.networkIcon
                            size: Math.round(15 * root.esc)
                            color: root.w.connectedNetwork ? root.c.onAccent : root.c.muted
                        }
                    }
                    Column {
                        width: Math.max(20, parent.width - icNetwork.width - parent.spacing)
                        anchors.verticalCenter: parent.verticalCenter
                        Text {
                            width: parent.width; text: root.w.networkTitle; color: root.c.text
                            elide: Text.ElideRight
                            font { family: root.family; pixelSize: Math.round(13 * root.esc); weight: 700 }
                        }
                        Text {
                            width: parent.width; text: root.w.networkDetail; color: root.c.muted
                            elide: Text.ElideRight
                            font { family: root.family; pixelSize: Math.round(11 * root.esc) }
                        }
                    }
                }
                MouseArea {
                    id: maNetwork
                    anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor
                    onClicked: root.w.toggleNetwork()
                }
            }
        }

        // Sonido
        Slider {
            visible: root.w.hasSound
            height: col.rowTall
            icon: root.w.silence ? "mute" : "speaker"
            value: root.w.volume
            off: root.w.silence
            canToggle: true
            onMoved: v => root.w.setVolume(v)
            onToggled: root.w.toggleSilence()
        }

        // Brightness
        Slider {
            visible: root.w.hasBrightness
            height: col.rowTall
            icon: "sun"
            value: root.w.brightness
            onMoved: v => root.w.setBrightness(v)
        }

        // If the computer had none of the four
        Text {
            visible: root.rows === 0
            width: parent.width; height: parent.height
            horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter
            text: qsTr("No controls available")
            color: root.c.muted
            font { family: root.family; pixelSize: Math.round(13 * root.esc) }
        }
    }
}

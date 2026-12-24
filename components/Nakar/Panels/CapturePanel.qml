// Capture or record the screen: area, window, screen, record area, delay, and repeat last area.
import QtQuick
import Nakar.Parts
import Nakar.Nacre

Column {
    id: root
    required property var nakar
    readonly property var cap: nakar.captureApi
    spacing: 12

    Item {
        width: parent.width; height: 32
        Say { x: 0; anchors.verticalCenter: parent.verticalCenter; title: true; size: 18; text: qsTr("Capture & record") }
        RoundButton {
            visible: root.cap.lastZone !== null
            anchors { right: parent.right; verticalCenter: parent.verticalCenter }
            size: 32; soft: true; icon: "refresh"; label: qsTr("Last area")
            tip: qsTr("Repeat last captured area")
            onClicked: root.cap.repeatLastZone()
        }
    }

    Row {
        width: parent.width
        Repeater {
            model: [
                ["crop", qsTr("Region"), "zone"],
                ["window", qsTr("Window"), "window"],
                ["desktop", qsTr("Whole screen"), "screen"],
                ["video", qsTr("Record"), "record"]
            ]
            QuickTile {
                required property var modelData
                short: true
                width: root.width / 4
                icon: modelData[0]
                title: modelData[1]
                tone: modelData[2] === "record" ? "#e5484d" : Theme.red
                onTouches: root.nakar.capture(modelData[2])
            }
        }
    }

    // Delay before capture
    Item {
        width: parent.width; height: 40
        Rectangle { anchors.fill: parent; radius: 20; color: Theme.creamA(.07) }
        Row {
            anchors { left: parent.left; leftMargin: 16; verticalCenter: parent.verticalCenter }
            spacing: 8
            VIcon { size: 16; name: "timer"; color: Theme.muted; anchors.verticalCenter: parent.verticalCenter }
            Say { size: 13; quiet: true; text: qsTr("Delay"); anchors.verticalCenter: parent.verticalCenter }
        }
        Segments {
            anchors { right: parent.right; rightMargin: 4; verticalCenter: parent.verticalCenter }
            pad: 12
            options: [
                { id: "0", label: qsTr("%1 s").arg(0) },
                { id: "3", label: qsTr("%1 s").arg(3) },
                { id: "5", label: qsTr("%1 s").arg(5) },
                { id: "10", label: qsTr("%1 s").arg(10) }
            ]
            current: String(root.cap.delay)
            onPicked: id => root.cap.delay = Number(id)
        }
    }

    // Audio for recording
    ItemRow {
        icon: root.cap.recordAudio ? "speaker" : "mute"
        title: qsTr("Record system audio")
        detail: qsTr("Includes system audio")
        onTouches: root.cap.recordAudio = !root.cap.recordAudio
        Toggler { worn: root.cap.recordAudio; onChanges: root.cap.recordAudio = !root.cap.recordAudio }
    }

    Say { width: parent.width; horizontalAlignment: Text.AlignHCenter; quiet: true; size: 12; wrapMode: Text.Wrap; maximumLineCount: 2; text: qsTr("Captures appear in the corner to copy, save, or annotate") }
}

// Capture or record the screen: an area, a window, or all of it, with delay, sound, and repeat last area.
import QtQuick
import Nakar.Parts
import Nakar.Nacre

Column {
    id: root
    required property var nakar
    readonly property var cap: nakar.captureApi
    spacing: 12

    property bool video: cap.recording
    readonly property var kinds: video
        ? [["crop", qsTr("Region"), "record"], ["window", qsTr("Window"), "record-window"], ["desktop", qsTr("Whole screen"), "record-screen"]]
        : [["crop", qsTr("Region"), "zone"], ["window", qsTr("Window"), "window"], ["desktop", qsTr("Whole screen"), "screen"], ["type", qsTr("Text"), "text"]].concat(cap.lastZone ? [["refresh", qsTr("Last area"), "again"]] : [])

    Item {
        width: parent.width; height: 36
        Say { anchors.verticalCenter: parent.verticalCenter; title: true; size: 18; text: qsTr("Capture & record") }
        Segments {
            anchors { right: parent.right; verticalCenter: parent.verticalCenter }
            options: [{ id: "photo", label: qsTr("Photo") }, { id: "video", label: qsTr("Video", "recording") }]
            current: root.video ? "video" : "photo"
            onPicked: id => root.video = id === "video"
        }
    }

    // Already recording: here too it can be paused or finished
    ItemRow {
        visible: root.video && root.cap.recording
        pressable: false
        icon: "video"
        title: root.cap.recordPaused ? qsTr("Recording paused") : qsTr("Recording the screen")
        detail: Qt.formatTime(new Date(0, 0, 0, 0, 0, root.cap.recordSeconds), root.cap.recordSeconds < 3600 ? "mm:ss" : "h:mm:ss")
        RoundButton { size: 36; soft: true; icon: root.cap.recordPaused ? "play" : "pause"; tip: root.cap.recordPaused ? qsTr("Resume") : qsTr("Pause"); onClicked: root.cap.pauseRecording() }
        RoundButton { size: 36; filled: true; label: qsTr("Stop"); onClicked: root.cap.stopRecording() }
    }

    Row {
        visible: !(root.video && root.cap.recording)
        width: parent.width
        Repeater {
            model: root.kinds
            QuickTile {
                required property var modelData
                short: true
                width: root.width / root.kinds.length
                icon: modelData[0]
                title: modelData[1]
                onTouches: {
                    if (modelData[2] === "again") root.cap.repeatLastZone()
                    else root.cap.start(modelData[2], undefined, modelData[2] === "record-screen")
                }
            }
        }
    }

    // Delay before capture
    Item {
        visible: !(root.video && root.cap.recording)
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
        visible: root.video && !root.cap.recording
        icon: root.cap.recordAudio ? "speaker" : "mute"
        title: qsTr("Record system audio")
        detail: qsTr("Includes system audio")
        onTouches: root.cap.recordAudio = !root.cap.recordAudio
        Toggler { worn: root.cap.recordAudio; onChanges: root.cap.recordAudio = !root.cap.recordAudio }
    }

    ItemRow {
        visible: root.video && !root.cap.recording && root.cap.micReady
        icon: "mic"
        title: qsTr("Record microphone")
        detail: qsTr("Includes your voice")
        onTouches: root.cap.recordMic = !root.cap.recordMic
        Toggler { worn: root.cap.recordMic; onChanges: root.cap.recordMic = !root.cap.recordMic }
    }

    ItemRow {
        visible: !root.video
        icon: "save"
        title: qsTr("Save by itself")
        detail: qsTr("Every screenshot, in Pictures")
        onTouches: root.cap.prefer({autosave: !root.cap.autosave})
        Toggler { worn: root.cap.autosave; onChanges: root.cap.prefer({autosave: !root.cap.autosave}) }
    }
}

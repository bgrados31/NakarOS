// Nako says hello, good-bye, or that it is tidying up: when entering the session, when leaving it and when the desktop loads again.
import QtQuick
import Quickshell
import Quickshell.Io
import Nakar.Nako

Item {
    id: root
    required property var nakar
    property string kind: "enter"
    property string what: ""
    property bool ready: false
    signal done()

    readonly property var c: nakar.theme.colors
    readonly property bool still: nakar.quality === "light"
    property string person: ""
    property bool shown: false
    readonly property int hour: new Date().getHours()
    readonly property string hello: hour < 6 || hour >= 20 ? qsTr("Good evening") : hour < 12 ? qsTr("Good morning") : qsTr("Good afternoon")
    readonly property string title: kind === "enter" ? (person ? qsTr("%1, %2").arg(hello).arg(person) : hello)
        : kind === "reload" ? qsTr("Putting everything in place")
        : what === "reboot" ? qsTr("Back in a moment") : person ? qsTr("See you later, %1").arg(person) : qsTr("See you later")

    FileView {
        path: "/etc/passwd"; blockLoading: true; printErrors: false
        onLoaded: root.person = (text().split("\n").find(l => l.startsWith((Quickshell.env("USER") || "-") + ":"))?.split(":")[4] || "").split(",")[0].trim().split(/\s+/)[0]
    }

    // Its own wallpaper behind, so the desktop that appears is already there. When another theme leaves, that one is still the other's
    Image {
        anchors.fill: parent; visible: root.kind !== "reload"; asynchronous: true; fillMode: Image.PreserveAspectCrop
        source: visible ? root.nakar.wallpaper.moving ? root.nakar.wallpaper.still : root.nakar.wallpaper.file : ""
        sourceSize.height: root.height
        opacity: status === Image.Ready ? .38 : 0
        Behavior on opacity { NumberAnimation { duration: 260 } }
    }
    Column {
        id: middle
        anchors.centerIn: parent; spacing: 24
        opacity: root.shown ? 1 : 0
        transform: Translate { y: root.shown ? 0 : 16; Behavior on y { enabled: !root.still; NumberAnimation { duration: 420; easing.type: Easing.OutCubic } } }
        Behavior on opacity { NumberAnimation { duration: 260 } }
        Nako {
            id: rig
            anchors.horizontalCenter: parent.horizontalCenter
            size: 132; still: true
            look: root.nakar.mascot.look; tone: root.nakar.mascot.tone; shine: root.nakar.mascot.shine
            wear: root.nakar.mascot.wear.filter(w => kinds[w] && !["hand", "other"].includes(kinds[w][0]))
            mood: "happy"
        }
        Text {
            anchors.horizontalCenter: parent.horizontalCenter
            text: root.title; color: root.c.text
            font { family: root.nakar.theme.raw.apps?.fontTitle ?? root.nakar.theme.font; pixelSize: 34; weight: 640 }
        }
    }
    Component.onCompleted: { shown = true; act.start() }
    Timer { id: act; interval: 240; onTriggered: rig.play(root.kind === "reload" ? "celebrate" : "greet") }
    // Long enough to read it, and not a moment more
    property bool read: false
    Timer { running: true; interval: root.kind === "leave" ? 1700 : 1500; onTriggered: root.read = true }
    readonly property bool enough: read && (kind === "leave" || ready)
    onEnoughChanged: if (enough) done()
}

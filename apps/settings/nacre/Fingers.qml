import QtQuick
import Nakar.Parts
import Nakar.Nacre

// The fingers the computer knows: two hands, where each finger is pressed to teach it or to forget it, and next to them what is happening.
// While it learns, the reader tells each touch (`be.finger`) and the fingerprint fills up with them.
Item {
    id: root
    required property var app
    property var facts: ({})
    readonly property var known: facts.enrolled || []
    readonly property var now: app.be.finger || ({})
    property int job: 0                    // the order that is learning, to cancel it
    property string learning: ""
    property string ended: ""              // the last one it learned: it stays seen for a moment
    readonly property color skin: Theme.mix(Theme.panel, Theme.cream, .13)
    readonly property bool low: width < 620
    // untranslated: from here, names of the reader
    readonly property var names: ({"left-little-finger": qsTr("Left little finger"), "left-ring-finger": qsTr("Left ring finger"), "left-middle-finger": qsTr("Left middle finger"), "left-index-finger": qsTr("Left index finger"), "left-thumb": qsTr("Left thumb"),
        "right-thumb": qsTr("Right thumb"), "right-index-finger": qsTr("Right index finger"), "right-middle-finger": qsTr("Right middle finger"), "right-ring-finger": qsTr("Right ring finger"), "right-little-finger": qsTr("Right little finger")})
    // untranslated: to here
    width: parent ? parent.width : 0
    implicitHeight: low ? hands.height + words.height + 40 : Math.max(hands.height, words.height) + 24

    function press(finger) {
        if (job) return
        if (known.includes(finger)) return app.ask.confirm(names[finger], qsTr("It will no longer open this computer."), () => app.applyChange("account", "fingerprint_delete", {finger: finger}, null, qsTr("Fingerprint removed")), qsTr("Remove"))
        ended = ""; learning = finger; app.be.finger = {}
        job = app.be.call("account", "fingerprint_register", {finger: finger}, r => {
            job = 0
            if (r.ok) { ended = finger; rests.restart() } else app.toast.show(r.error, true)
            learning = ""
        })
    }
    function stop() { if (!job) return; app.be.talk.cancel(job); job = 0; learning = "" }
    onVisibleChanged: if (!visible) stop()
    Component.onDestruction: stop()
    Timer { id: rests; interval: 3500; onTriggered: root.ended = "" }
    onNowChanged: if (learning && now.how && now.how !== "ready") { graphic.beat(); graphic.wrong = false }

    component Digit: Item {
        id: digit
        required property string finger
        property real long: 60
        readonly property bool on: root.known.includes(finger)
        readonly property bool busy: root.learning === finger
        width: 28; height: long
        Accessible.role: Accessible.Button; Accessible.name: root.names[finger]; Accessible.checked: on
        activeFocusOnTab: true
        Keys.onReturnPressed: root.press(finger)
        Keys.onSpacePressed: root.press(finger)
        Rectangle {
            anchors.fill: parent; radius: Theme.r(14)
            color: digit.on ? Theme.red : digit.busy ? Theme.mix(root.skin, Theme.red, .3) : touch.containsMouse && !root.job ? Theme.mix(root.skin, Theme.cream, .12) : root.skin
            border { width: digit.activeFocus || digit.busy ? 2 : 0; color: Theme.red }
            Behavior on color { enabled: !Theme.plain; ColorAnimation { duration: 160 } }
            VIcon { visible: digit.on || digit.busy; anchors.horizontalCenter: parent.horizontalCenter; y: 6; size: 16; name: digit.on ? "check" : "finger"; color: digit.on ? Theme.redText : Theme.accentText }
        }
        MouseArea { id: touch; anchors.fill: parent; hoverEnabled: true; cursorShape: root.job ? Qt.ArrowCursor : Qt.PointingHandCursor; onClicked: root.press(digit.finger) }
        Tip { shown: touch.containsMouse && !root.job; text: root.names[digit.finger] }
    }
    // One hand, seen from above; the other is the same, turned over
    component Hand: Item {
        id: hand
        property string side: "left"
        readonly property bool flips: side === "right"
        function at(x, w) { return flips ? width - x - w : x }
        width: 168; height: 152
        Rectangle { x: hand.at(0, 124); y: 74; width: 124; height: 72; radius: Theme.r(30); color: root.skin }
        Digit { finger: hand.side + "-little-finger"; long: 50; x: hand.at(0, 28); y: 40 }
        Digit { finger: hand.side + "-ring-finger"; long: 74; x: hand.at(32, 28); y: 14 }
        Digit { finger: hand.side + "-middle-finger"; long: 84; x: hand.at(64, 28); y: 4 }
        Digit { finger: hand.side + "-index-finger"; long: 72; x: hand.at(96, 28); y: 16 }
        Digit { finger: hand.side + "-thumb"; long: 58; x: hand.at(134, 28); y: 74; rotation: hand.flips ? -24 : 24 }
    }
    Row {
        id: hands
        x: root.low ? Math.round((root.width - width) / 2) : 16; y: 12; spacing: 24
        Hand { side: "left" }
        Hand { side: "right" }
    }
    Item {
        id: words
        x: root.low ? 10 : hands.x + hands.width + 40; y: root.low ? hands.height + 28 : 12
        width: root.width - x - 10; height: Math.max(152, note.implicitHeight)
        readonly property bool shows: root.learning !== "" || root.ended !== ""
        Fingerprint {
            id: graphic
            visible: words.shows; anchors.verticalCenter: parent.verticalCenter; size: 104
            progress: root.ended ? 1 : root.now.of ? root.now.done / root.now.of : 0
        }
        Column {
            id: note
            x: words.shows ? 128 : 0; width: parent.width - x; anchors.verticalCenter: parent.verticalCenter; spacing: 8
            Say {
                width: parent.width; wrapMode: Text.Wrap; size: 16; strong: 640
                text: root.ended ? qsTr("Done. Try it when the screen locks") : root.learning ? root.names[root.learning] : root.known.length ? qsTr("Press a finger to add it or remove it") : qsTr("Press the finger you want to use")
            }
            Say {
                width: parent.width; wrapMode: Text.Wrap; quiet: true; size: 13; visible: !root.ended
                text: {
                    if (!root.learning) return qsTr("It opens the lock screen, gives permission to install things and works with sudo. When you turn on the computer, it still asks for the password.")
                    const how = root.now.how || ""
                    if (how === "") return qsTr("First, your password")
                    if (/remove/.test(how)) return qsTr("Lift the finger and put it again")
                    if (/too-short/.test(how)) return qsTr("A little slower")
                    if (/centered/.test(how)) return qsTr("Put it more in the middle")
                    if (/retry|fast/.test(how)) return qsTr("It was not read well. Once more")
                    return root.facts.swipe ? qsTr("Slide it over the reader, several times") : qsTr("Put it on the reader and lift it, several times, moving it a little")
                }
            }
            Say { visible: root.learning !== "" && !!root.now.of; quiet: true; size: 13; text: qsTr("%1 of %2").arg(root.now.done ?? 0).arg(root.now.of ?? 0) }
            RoundButton { visible: root.job > 0; size: 32; soft: true; label: qsTr("Cancel"); onClicked: root.stop() }
        }
    }
}

import QtQuick
import QtQuick.Shapes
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
    property string over: ""               // the one under the pointer, or with the keyboard
    readonly property bool low: width < 720
    // untranslated: from here, names of the reader
    readonly property var names: ({"left-little-finger": qsTr("Left little finger"), "left-ring-finger": qsTr("Left ring finger"), "left-middle-finger": qsTr("Left middle finger"), "left-index-finger": qsTr("Left index finger"), "left-thumb": qsTr("Left thumb"),
        "right-thumb": qsTr("Right thumb"), "right-index-finger": qsTr("Right index finger"), "right-middle-finger": qsTr("Right middle finger"), "right-ring-finger": qsTr("Right ring finger"), "right-little-finger": qsTr("Right little finger")})
    // untranslated: to here
    width: parent ? parent.width : 0
    implicitHeight: low ? hands.height + words.height + 48 : Math.max(hands.height, words.height) + 32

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

    // The tip of a finger, that is pressed. What it knows is lit; while it learns one, a ring goes around it
    component Fingertip: Item {
        id: tip
        required property string finger
        property real cx
        property real cy
        readonly property bool on: root.known.includes(finger)
        readonly property bool busy: root.learning === finger
        readonly property bool hot: root.over === finger && !root.job
        x: cx - 18; y: cy - 18; width: 36; height: 36
        Accessible.role: Accessible.Button; Accessible.name: root.names[finger]; Accessible.checked: on
        activeFocusOnTab: true
        onActiveFocusChanged: root.over = activeFocus ? finger : root.over === finger ? "" : root.over
        Keys.onReturnPressed: root.press(finger)
        Keys.onSpacePressed: root.press(finger)
        Rectangle {
            anchors.centerIn: parent; width: 24; height: 24; radius: 12
            color: tip.on ? Theme.red : Theme.fade(Theme.accentText, tip.hot || tip.busy ? .16 : 0)
            border { width: tip.on || tip.busy ? 0 : 1.5; color: tip.hot ? Theme.accentText : Theme.creamA(.24) }
            scale: touch.pressed && !Theme.plain ? .88 : tip.hot && !Theme.plain ? 1.14 : 1
            Behavior on scale { enabled: !Theme.plain; NumberAnimation { duration: 160; easing.type: Easing.OutBack } }
            Behavior on color { enabled: !Theme.plain; ColorAnimation { duration: 160 } }
            VIcon { visible: tip.on || tip.hot || tip.busy; anchors.centerIn: parent; size: 14; name: tip.on ? tip.hot ? "close" : "check" : tip.busy ? "finger" : "plus"; color: tip.on ? Theme.redText : Theme.accentText }
        }
        Shape {
            visible: tip.busy; anchors.fill: parent; preferredRendererType: Shape.CurveRenderer
            ShapePath { fillColor: "transparent"; strokeColor: Theme.fade(Theme.red, .22); strokeWidth: 3; PathAngleArc { centerX: 18; centerY: 18; radiusX: 16; radiusY: 16; startAngle: 0; sweepAngle: 360 } }
            ShapePath {
                fillColor: "transparent"; strokeColor: Theme.red; strokeWidth: 3; capStyle: ShapePath.RoundCap
                PathAngleArc {
                    centerX: 18; centerY: 18; radiusX: 16; radiusY: 16; startAngle: -90; sweepAngle: root.now.of ? Math.max(.1, 360 * root.now.done / root.now.of) : .1
                    Behavior on sweepAngle { enabled: !Theme.plain; NumberAnimation { duration: 380; easing.type: Easing.OutCubic } }
                }
            }
        }
        MouseArea { id: touch; anchors.fill: parent; hoverEnabled: true; cursorShape: root.job ? Qt.ArrowCursor : Qt.PointingHandCursor; onContainsMouseChanged: root.over = containsMouse ? tip.finger : root.over === tip.finger ? "" : root.over; onClicked: root.press(tip.finger) }
    }
    // One hand; the other is the same, turned over. It is a single drawing: thick round strokes one over another, and the known fingers in their color
    component Hand: Item {
        id: hand
        property string side: "right"
        readonly property bool flips: side === "left"
        function at(x) { return flips ? width - x : x }
        readonly property var bones: ({thumb: "M98 164C76 156 52 134 38 108", index: "M80 122C74 98 69 74 66 48", middle: "M101 116C100 88 99 60 98 30", ring: "M123 119C126 92 129 68 132 44", little: "M143 129C150 110 157 92 163 74"})
        readonly property var thick: ({thumb: 29, index: 27, middle: 28, ring: 27, little: 24})
        readonly property string look: {
            const c = Theme.cream, ink = Theme.mix(Theme.panel, c, .24).toString(), top = Theme.mix(Theme.panel, c, .05).toString(), low = Theme.mix(Theme.panel, c, .15).toString(), lit = Qt.color(Theme.red).toString()
            const names = {thumb: "thumb", index: "index-finger", middle: "middle-finger", ring: "ring-finger", little: "little-finger"} // untranslated
            const palm = "M80 128C96 118 128 118 142 134C150 152 146 178 136 196C124 206 102 206 92 196C82 184 74 152 80 128Z"
            const body = (color, more) => '<g fill="none" stroke="' + color + '" stroke-linecap="round" stroke-linejoin="round">' + Object.keys(bones).map(b => '<path stroke-width="' + (thick[b] + more) + '" d="' + bones[b] + '"/>').join("") + '<path fill="' + color + '" stroke-width="' + (20 + more) + '" d="' + palm + '"/></g>'
            const ends = {thumb: [38, 108, 84, 158], index: [66, 48, 78, 116], middle: [98, 30, 101, 108], ring: [132, 44, 124, 112], little: [163, 74, 146, 122]}
            const mine = Object.keys(bones).filter(b => root.known.includes(side + "-" + names[b]) || root.learning === side + "-" + names[b])
            return '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 190 214"><defs><linearGradient id="s" gradientUnits="userSpaceOnUse" x1="0" y1="14" x2="0" y2="208"><stop offset="0" stop-color="' + top + '"/><stop offset="1" stop-color="' + low + '"/></linearGradient>'
                + mine.map(b => { const e = ends[b]; return '<linearGradient id="' + b + '" gradientUnits="userSpaceOnUse" x1="' + e[0] + '" y1="' + e[1] + '" x2="' + e[2] + '" y2="' + e[3] + '"><stop offset="0" stop-color="' + lit + '" stop-opacity=".55"/><stop offset="1" stop-color="' + lit + '" stop-opacity="0"/></linearGradient>' }).join("") + "</defs>"
                + body(ink, 2.4) + body("url(#s)", 0)
                + mine.map(b => '<path fill="none" stroke-linecap="round" stroke="url(#' + b + ')" stroke-width="' + thick[b] + '" d="' + bones[b] + '"/>').join("")
                // the lines of the palm
                + '<g fill="none" stroke="' + ink + '" stroke-width="1.3" stroke-linecap="round" stroke-opacity=".7"><path d="M88 142C102 150 122 150 140 142"/><path d="M90 156C104 166 122 168 138 162"/></g></svg>'
        }
        width: 190; height: 236
        Image { width: 190; height: 214; mirror: hand.flips; sourceSize: Qt.size(380, 428); source: "data:image/svg+xml;utf8," + encodeURIComponent(hand.look) }
        Fingertip { finger: hand.side + "-thumb"; cx: hand.at(38); cy: 108 }
        Fingertip { finger: hand.side + "-index-finger"; cx: hand.at(66); cy: 48 }
        Fingertip { finger: hand.side + "-middle-finger"; cx: hand.at(98); cy: 30 }
        Fingertip { finger: hand.side + "-ring-finger"; cx: hand.at(132); cy: 44 }
        Fingertip { finger: hand.side + "-little-finger"; cx: hand.at(163); cy: 74 }
        Say { anchors.horizontalCenter: parent.horizontalCenter; y: 216; quiet: true; size: 12.5; strong: 580; text: hand.flips ? qsTr("Left hand") : qsTr("Right hand") }
    }
    Row {
        id: hands
        x: root.low ? Math.round((root.width - width) / 2) : 16; y: 16; spacing: root.width < 420 ? 0 : 20
        scale: root.width < 400 ? (root.width - 8) / 380 : 1; transformOrigin: Item.Top
        Hand { side: "left" }
        Hand { side: "right" }
    }
    Item {
        id: words
        x: root.low ? 10 : hands.x + hands.width + 48; y: root.low ? hands.height + 32 : 16
        width: root.width - x - 10; height: Math.max(root.low ? 144 : hands.height, note.implicitHeight)
        readonly property bool shows: root.learning !== "" || root.ended !== ""
        Fingerprint {
            id: graphic
            visible: words.shows; anchors.verticalCenter: parent.verticalCenter; size: 144
            progress: root.ended ? 1 : root.now.of ? root.now.done / root.now.of : 0
        }
        Column {
            id: note
            x: words.shows ? 160 : 0; width: Math.min(420, parent.width - x); anchors.verticalCenter: parent.verticalCenter; spacing: 8
            Say {
                width: parent.width; wrapMode: Text.Wrap; size: 16; strong: 640
                text: root.ended ? qsTr("Done. Try it when the screen locks") : root.learning ? root.names[root.learning] : root.over ? root.names[root.over] : root.known.length ? qsTr("Press a finger to add it or remove it") : qsTr("Press the finger you want to use")
            }
            Say {
                width: parent.width; wrapMode: Text.Wrap; quiet: true; size: 13; visible: !root.ended
                text: {
                    if (!root.learning) return qsTr("It is asked for before the password: on the lock screen, to give permission and with sudo. When you turn on the computer, the password is still needed.")
                    const how = root.now.how || ""
                    if (how === "") return qsTr("First, confirm that it’s you")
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

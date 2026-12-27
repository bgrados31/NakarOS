// The parts of the computer around the pearl. Two moments: each one with its driver; and the two graphics cards, face to face, to choose.
import QtQuick
import Nakar.Parts
import "Ink.js" as Ink

Item {
    id: orbit
    required property var app
    required property var pearl
    property bool shown: false
    property bool pair: false            // only the two cards
    property int found: 0
    readonly property bool all: found >= parts.length && app.computer !== null
    readonly property var it: app.computer || ({ cards: [], parts: [] })
    readonly property var names: ({ wifi: qsTr("Wi-Fi"), cable: qsTr("Network cable"), sound: qsTr("Sound"), bluetooth: qsTr("Bluetooth"), camera: qsTr("Camera") })      // untranslated: icons
    readonly property var icons: ({ wifi: "wifi", cable: "globe", sound: "speaker", bluetooth: "bluetooth", camera: "camera" })
    // The cards in front, where they are seen best; the rest around
    readonly property var parts: {
        const cards = it.cards.map(c => ({ card: c, icon: c.maker === "NVIDIA" || c.strong ? "bolt" : "desktop", name: c.name || qsTr("Graphics card"), ready: c.maker !== "NVIDIA" || !it.nvidia || !app.nvidia, missing: false }));
        const rest = (it.parts || []).map(p => ({ card: null, icon: icons[p.kind] || "drive", name: names[p.kind] || p.kind, ready: p.ready, missing: !p.ready }));
        const o = cards.concat(rest), n = o.length, first = cards.length === 2 ? -30 : 0;
        return o.map((p, i) => Object.assign(p, { turn: cards.length === 2 ? i < 2 ? first + i * 60 : 30 + (i - 1) * 300 / (n - 1) : i * 360 / n }));
    }
    opacity: shown ? 1 : 0; visible: opacity > 0
    Behavior on opacity { enabled: !Theme.plain; NumberAnimation { duration: 300 } }
    onShownChanged: { if (shown && !all) search.start(); }
    onAllChanged: if (all && shown) pearl.wake()
    Timer { id: search; interval: Theme.plain ? 1 : 380; repeat: true; onTriggered: { if (!orbit.app.computer) return; if (orbit.found < orbit.parts.length) orbit.found++; else stop(); } }
    readonly property real wide: Math.min(width * 0.33, 400)
    readonly property real tall: height * 0.165
    readonly property real cx: width / 2
    readonly property real cy: height * (pair ? 0.33 : 0.42)
    Rectangle { visible: !Theme.plain; opacity: orbit.pair ? 0 : 0.5; x: orbit.cx - orbit.wide; y: orbit.cy - orbit.tall; width: 2 * orbit.wide; height: 2 * orbit.tall; radius: height / 2; color: "transparent"; border { width: 1; color: "transparent" } Behavior on opacity { NumberAnimation { duration: 400 } } }
    Canvas {
        // The path they follow
        opacity: orbit.pair ? 0 : 1; x: orbit.cx - orbit.wide - 2; y: orbit.cy - orbit.tall - 2; width: 2 * orbit.wide + 4; height: 2 * orbit.tall + 4
        Behavior on opacity { NumberAnimation { duration: 300 } }
        onPaint: { const c = getContext("2d"); c.reset(); c.strokeStyle = Qt.rgba(0.75, 0.91, 0.91, 0.16); c.lineWidth = 1.2; c.ellipse(2, 2, width - 4, height - 4); c.stroke(); }
        onWidthChanged: requestPaint(); onHeightChanged: requestPaint()
    }
    Repeater {
        model: orbit.parts.length
        Item {
            id: sat
            required property int index
            readonly property var p: orbit.parts[index] || ({ name: "", icon: "drive", turn: 0 })
            readonly property bool here: index < orbit.found && (!orbit.pair || !!p.card)
            readonly property real a: p.turn * Math.PI / 180
            readonly property bool off: orbit.pair && !!p.card && (orbit.app.calm ? p.card.strong : orbit.app.power ? !p.card.strong : false)
            readonly property real out: here ? 1 : 0
            readonly property real tx: orbit.cx + (orbit.pair ? (index ? 1 : -1) * 200 : Math.sin(a) * orbit.wide) * out
            readonly property real ty: orbit.cy + (orbit.pair ? 0 : Math.cos(a) * orbit.tall) * out
            x: tx; y: ty; opacity: here ? 1 : 0; scale: here ? orbit.pair ? 1.12 : 0.9 + 0.1 * Math.cos(a) : 0.4
            Behavior on x { enabled: !Theme.plain; NumberAnimation { duration: 700; easing.type: Easing.OutCubic } }
            Behavior on y { enabled: !Theme.plain; NumberAnimation { duration: 700; easing.type: Easing.OutCubic } }
            Behavior on scale { enabled: !Theme.plain; NumberAnimation { duration: 600; easing.type: Easing.OutBack } }
            Behavior on opacity { enabled: !Theme.plain; NumberAnimation { duration: 300 } }
            Rectangle {
                x: -32; y: -32; width: 64; height: 64; radius: 32; opacity: sat.off ? 0.3 : 1
                Behavior on opacity { NumberAnimation { duration: 300 } }
                gradient: Gradient { GradientStop { position: 0; color: "white" } GradientStop { position: 0.35; color: "#ffeee6" } GradientStop { position: 0.7; color: "#e0d5f7" } GradientStop { position: 1; color: "#a3d8d2" } }
                VIcon { anchors.centerIn: parent; name: sat.p.icon; size: 27; color: Ink.deep }
                Rectangle {
                    visible: !orbit.pair
                    x: 44; y: 44; width: 23; height: 23; radius: 12; color: sat.p.ready ? Ink.sure : Ink.red; border { width: 2.5; color: "#0a2c35" }
                    VIcon { anchors.centerIn: parent; name: sat.p.ready ? "check" : sat.p.missing ? "info" : "download"; size: 12; weight: 2.6; color: sat.p.ready ? "white" : "#2b0a02" }
                }
            }
            Column {
                y: 40; width: 236; x: -118; spacing: 1
                Line { width: parent.width; horizontalAlignment: Text.AlignHCenter; strong: 640; color: sat.off ? Ink.dim : Ink.foam; text: sat.p.name }
                Line {
                    width: parent.width; horizontalAlignment: Text.AlignHCenter; size: 14; visible: text !== ""
                    color: !orbit.pair && !sat.p.ready ? Ink.bad : Ink.dim
                    text: orbit.pair ? sat.off ? qsTr("Off", "graphics card") : !orbit.app.power && !orbit.app.calm ? sat.p.card && sat.p.card.strong ? qsTr("In games") : qsTr("Every day", "graphics card") : qsTr("Always", "graphics card")
                        : sat.p.missing ? qsTr("Without a driver") : sat.p.ready ? "" : orbit.app.air.connected ? qsTr("It is downloaded") : qsTr("Pending")
                }
            }
        }
    }
}

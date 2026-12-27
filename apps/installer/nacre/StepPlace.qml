// Where one is: turning the world and touching the city, or looking for it. It gives the clock, the way of writing dates, and the keyboard.
import QtQuick
import Nakar.Parts
import "Ink.js" as Ink
import "../map/Zones.js" as Zones

Item {
    id: step
    required property var app
    required property var face
    readonly property var pearl: face.pearl
    readonly property real rad: Math.PI / 180
    property bool ready: false
    // ── turning ──
    function toward(c, quick) { const to = Qt.point(c.lon * rad, Math.max(-1.1, Math.min(1.1, c.lat * rad))); let d = to.x - pearl.spin.x; d -= Math.round(d / (2 * Math.PI)) * 2 * Math.PI; glide(Qt.point(pearl.spin.x + d, to.y), quick ? 500 : 1100); }
    function glide(to, ms) { turn.stop(); if (Theme.plain) { pearl.spin = to; return; } turn.to = to; turn.duration = ms; turn.start(); }
    PropertyAnimation { id: turn; target: step.pearl; property: "spin"; easing.type: Easing.OutCubic }
    function choose(zone) { app.ownZone = true; app.zone = zone; face.act("nod"); }
    Connections { target: step.app; function onCityChanged() { if (step.app.city) { step.toward(step.app.city, false); step.pearl.ripple(); } } }
    Component.onCompleted: { face.zoom = 1; if (app.city) { toward(app.city, false); pearl.ripple(); } }

    function under(x, y) {
        const p = Qt.point((x - pearl.cx) / pearl.r, -(y - pearl.cy) / pearl.r), d = p.x * p.x + p.y * p.y; if (d > 1) return null;
        const z = Math.sqrt(1 - d), s = Math.sin(pearl.spin.y), c = Math.cos(pearl.spin.y);
        return Qt.point(pearl.spin.x + Math.atan2(p.x, -p.y * s + z * c), Math.asin(p.y * c + z * s));
    }
    function nearest(x, y) {
        const a = under(x, y); if (!a) return null; let best = null, least = 0.35;
        for (const c of app.places.cities) { const la = c.lat * rad, lo = c.lon * rad, d = Math.acos(Math.max(-1, Math.min(1, Math.sin(a.y) * Math.sin(la) + Math.cos(a.y) * Math.cos(la) * Math.cos(a.x - lo)))); if (d < least) { least = d; best = c; } }
        return best;
    }
    // Where a city is on the screen, and whether it is on this side
    function place(c) {
        const lo = c.lon * rad - pearl.spin.x, la = c.lat * rad, n = Math.cos(la) * Math.cos(lo), s = Math.sin(pearl.spin.y), k = Math.cos(pearl.spin.y), y = Math.sin(la);
        return { x: pearl.cx + Math.cos(la) * Math.sin(lo) * pearl.r, y: pearl.cy - (y * k - n * s) * pearl.r, near: y * s + n * k };
    }
    MouseArea {
        id: hand
        anchors.fill: parent; preventStealing: true; hoverEnabled: true
        property point from
        property point last
        property real far: 0
        property point speed: Qt.point(0, 0)
        property real when: 0
        cursorShape: pressed ? Qt.ClosedHandCursor : Math.hypot(mouseX - step.pearl.cx, mouseY - step.pearl.cy) < step.pearl.r ? Qt.OpenHandCursor : Qt.ArrowCursor
        onPressed: m => { turn.stop(); seek.shut(); step.forceActiveFocus(); from = last = Qt.point(m.x, m.y); far = 0; speed = Qt.point(0, 0); when = Date.now(); }
        onPositionChanged: m => {
            step.face.look(m.x, m.y);
            if (!pressed) return;
            const dx = m.x - last.x, dy = m.y - last.y, ms = Math.max(8, Date.now() - when); far = Math.max(far, Math.hypot(m.x - from.x, m.y - from.y));
            if (far > 4) { const r = step.pearl.r; step.pearl.spin = Qt.point(step.pearl.spin.x - dx / r, Math.max(-1.25, Math.min(1.25, step.pearl.spin.y + dy / r))); speed = Qt.point(speed.x * 0.4 - dx / r / ms * 600, speed.y * 0.4 + dy / r / ms * 600); step.pearl.wake(); }
            last = Qt.point(m.x, m.y); when = Date.now();
        }
        // Let go while it moves, it goes on for a while
        onReleased: m => {
            if (far > 4) { if (Date.now() - when < 80 && Math.hypot(speed.x, speed.y) > 0.1) step.glide(Qt.point(step.pearl.spin.x + speed.x * 0.45, Math.max(-1.25, Math.min(1.25, step.pearl.spin.y + speed.y * 0.45))), 1300); return; }
            const c = step.nearest(m.x, m.y); if (c) step.choose(c.zone);
        }
        onWheel: w => step.face.zoom = Math.max(1, Math.min(3, step.face.zoom * Math.exp(w.angleDelta.y * 0.0014)))
    }
    focus: true
    Keys.onPressed: e => { const k = { [Qt.Key_Left]: [-0.25, 0], [Qt.Key_Right]: [0.25, 0], [Qt.Key_Up]: [0, 0.2], [Qt.Key_Down]: [0, -0.2] }[e.key]; if (!k) return; glide(Qt.point(pearl.spin.x + k[0], Math.max(-1.2, Math.min(1.2, pearl.spin.y + k[1]))), 400); e.accepted = true; }

    // The chosen one, with the time it is there
    Rectangle {
        readonly property var at: step.app.city ? step.place(step.app.city) : { x: 0, y: 0, near: -1 }
        x: at.x + 15; y: at.y - height / 2; width: tag.width + 24; height: 32; radius: 14; color: "#db05262e"; border { width: 1; color: Ink.line }
        opacity: step.app.city && at.near > 0.12 && step.pearl.land > 0.6 ? 1 : 0
        Behavior on opacity { NumberAnimation { duration: 180 } }
        Row { id: tag; anchors.centerIn: parent; spacing: 8; Line { strong: 640; text: step.app.city ? step.app.city.city : "" } Line { quiet: true; text: step.face.hour } }
    }
    Seek {
        id: seek
        x: 28; y: 104; width: 290; room: parent.height - 330
        rows: step.app.places.cities.map(c => ({ id: c.zone, name: c.city, detail: step.face.country(c), more: c.country, short: step.face.country(c) })); current: step.app.zone; hint: qsTr("Search for a city or a country")
        onLooked: id => { const c = step.app.places.cities.find(c => c.zone === id); if (c) step.toward(c, true); }
        onPicked: id => { step.face.zoom = Math.max(step.face.zoom, 1.35); step.choose(id); }
        onOpenChanged: if (!open && step.app.city) step.toward(step.app.city, true)
    }
    Column {
        anchors { right: parent.right; rightMargin: 28; verticalCenter: parent.verticalCenter } spacing: 10
        Repeater { model: [["+", 1.35, qsTr("Closer")], ["−", 0.74, qsTr("Farther")]]; Tap { required property var modelData; width: 48; height: 48; name: modelData[2]; Line { anchors.centerIn: parent; anchors.verticalCenterOffset: -2; size: 24; text: modelData[0] } onClicked: step.face.zoom = Math.max(1, Math.min(3, step.face.zoom * modelData[1])) } }
    }
}

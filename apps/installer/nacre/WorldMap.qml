// The time zones on a map of points: one chooses by touching it, and a wave leaves from the city. The wheel comes closer, and dragging moves it.
// It is only drawn while something changes: the light of the day advances once a minute.
import QtQuick
import Nakar.Parts
import Nakar.Nacre
import "../map/Zones.js" as Zones

Item {
    id: map
    property var cities: []              // { zone, city, code, lat, lon }
    property var city: null
    property string hour: ""             // what time it is there
    property date now: new Date()
    signal picked(string zone)
    readonly property real ratio: 360 / (Zones.north - Zones.south)
    implicitHeight: Math.round(width / ratio)

    // ── where one looks ──
    property real zoom: 1
    property point middle: Qt.point(0.5, 0.5)
    readonly property bool close: zoom > 1.01
    function hold(p, z) { const h = 0.5 / z; return Qt.point(Math.max(h, Math.min(1 - h, p.x)), Math.max(h, Math.min(1 - h, p.y))); }
    function look(p, z, moves) { travel.stop(); const to = hold(p, z); if (!moves || Theme.plain) { zoom = z; middle = to; return; } travel.at = to; travel.near = z; travel.start(); }
    function whole() { look(Qt.point(0.5, 0.5), 1, true); }
    // From the list one does not know where it is: it goes there
    function visit() { if (city) look(spot(city), 2.4, true); }
    ParallelAnimation {
        id: travel
        property point at
        property real near: 1
        NumberAnimation { target: map; property: "zoom"; to: travel.near; duration: 700; easing.type: Easing.InOutCubic }
        PropertyAnimation { target: map; property: "middle"; to: travel.at; duration: 700; easing.type: Easing.InOutCubic }
    }

    function spot(c) { return Qt.point((c.lon + 180) / 360, (Zones.north - c.lat) / (Zones.north - Zones.south)); }     // from 0 to 1 on the whole map
    function place(p) { return Qt.point(((p.x - middle.x) * zoom + 0.5) * width, ((p.y - middle.y) * zoom + 0.5) * height); }
    function under(x, y) { return Qt.point((x / width - 0.5) / zoom + middle.x, (y / height - 0.5) / zoom + middle.y); }
    function nearest(x, y) {
        const p = under(x, y); let best = null, least = 0.05;      // further than that is the open sea
        for (const c of cities) { const s = spot(c), d = Math.hypot((s.x - p.x) * ratio, s.y - p.y); if (d < least) { least = d; best = c; } }
        return best;
    }
    // Where the sun is overhead: enough to tell the day from the night
    readonly property int minute: Math.floor(now.getTime() / 60000)
    readonly property vector2d sun: {
        const d = new Date(minute * 60000), day = (Date.UTC(d.getUTCFullYear(), d.getUTCMonth(), d.getUTCDate()) - Date.UTC(d.getUTCFullYear(), 0, 1)) / 86400000;
        return Qt.vector2d((12 - d.getUTCHours() - d.getUTCMinutes() / 60) * Math.PI / 12, -0.4091 * Math.cos(2 * Math.PI * (day + 10) / 365));
    }

    readonly property point pin: city ? spot(city) : Qt.point(0.5, 0.45)
    property string last: ""
    onCityChanged: if (city && city.zone !== last) { last = city.zone; if (sea.birth > 0.9) wave.restart(); }
    NumberAnimation { id: wave; target: sea; property: "wave"; from: 0.001; to: 1; duration: Theme.plain ? 0 : 1500; easing.type: Easing.OutQuad }
    onVisibleChanged: if (visible && sea.birth === 0) rise.start()
    Component.onCompleted: if (visible) rise.start()
    NumberAnimation { id: rise; target: sea; property: "birth"; from: 0; to: 1; duration: Theme.plain ? 0 : 1300; easing.type: Easing.OutCubic; onFinished: if (map.city) wave.restart() }

    clip: true
    Image { id: world; visible: false; source: "../map/world.png"; smooth: false; mipmap: false }
    ShaderEffect {
        id: sea
        anchors.fill: parent
        visible: world.status === Image.Ready
        property var world: world
        property real zone: map.city ? Zones.zones.indexOf(map.city.zone) + 1 : 0
        property real country: map.city ? Zones.countries.indexOf(map.city.code) + 1 : 0
        property real wave: 0
        property real birth: 0
        property real cell: width / grid.x
        property real zoom: map.zoom
        property vector2d grid: Qt.vector2d(360 / Zones.step, (Zones.north - Zones.south) / Zones.step)
        property vector2d middle: Qt.vector2d(map.middle.x, map.middle.y)
        property vector2d pin: Qt.vector2d(map.pin.x, map.pin.y)
        property vector2d sun: map.sun
        property vector2d edges: Qt.vector2d(Zones.north * Math.PI / 180, Zones.south * Math.PI / 180)
        property vector4d ink: Qt.vector4d(Theme.cream.r, Theme.cream.g, Theme.cream.b, 1)
        property vector4d warm: Qt.vector4d(Theme.red.r, Theme.red.g, Theme.red.b, 1)
        fragmentShader: Qt.resolvedUrl("../map/tide.frag.qsb")
    }

    MouseArea {
        id: hand
        property var over: null
        property point from
        property point origin
        property bool moved: false
        anchors.fill: parent; hoverEnabled: true; preventStealing: true
        cursorShape: moved ? Qt.ClosedHandCursor : over ? Qt.PointingHandCursor : Qt.ArrowCursor
        onPressed: m => { from = Qt.point(m.x, m.y); origin = map.middle; moved = false; }
        onPositionChanged: m => {
            if (pressed && map.close && (moved || Math.hypot(m.x - from.x, m.y - from.y) > 6)) { moved = true; over = null; map.look(Qt.point(origin.x - (m.x - from.x) / width / map.zoom, origin.y - (m.y - from.y) / height / map.zoom), map.zoom, false); }
            else if (!pressed) over = map.nearest(m.x, m.y);
        }
        onReleased: m => { if (!moved) { const c = map.nearest(m.x, m.y); if (c) map.picked(c.zone); } moved = false; }
        onExited: over = null
        // What is under the pointer stays under it
        onWheel: w => { const z = Math.max(1, Math.min(6, map.zoom * (w.angleDelta.y > 0 ? 1.25 : 0.8))), p = map.under(w.x, w.y); map.look(Qt.point(p.x - (w.x / width - 0.5) / z, p.y - (w.y / height - 0.5) / z), z, false); over = null; }
    }

    component Name: Rectangle {
        property string name: ""
        property string more: ""
        property point at
        readonly property bool low: at.y < 40
        x: Math.round(Math.max(4, Math.min(map.width - width - 4, at.x - width / 2))); y: Math.round(low ? at.y + 14 : at.y - height - 14)
        width: inside.implicitWidth + 24; height: 28; radius: 14; color: Theme.panel; border { width: 1; color: Theme.creamA(0.1) }
        Row { id: inside; anchors.centerIn: parent; spacing: 8; Say { text: name; size: 13; strong: 640 } Say { visible: more !== ""; text: more; size: 13; quiet: true } }
    }
    // The one under the pointer
    Name { visible: !!hand.over && (!map.city || hand.over.zone !== map.city.zone); name: hand.over ? hand.over.city : ""; at: hand.over ? map.place(map.spot(hand.over)) : Qt.point(0, 0); opacity: 0.92 }
    Rectangle { visible: !!hand.over; readonly property point at: hand.over ? map.place(map.spot(hand.over)) : Qt.point(0, 0); x: at.x - 5; y: at.y - 5; width: 10; height: 10; radius: 5; color: "transparent"; border { width: 2; color: Theme.red } }
    // The chosen one
    Item {
        id: here
        visible: !!map.city && sea.birth > 0.3 && at.x > -8 && at.x < map.width + 8 && at.y > -8 && at.y < map.height + 8
        readonly property point at: map.place(Qt.point(px, py))
        property real px: map.pin.x
        property real py: map.pin.y
        Behavior on px { enabled: here.visible && !Theme.plain; NumberAnimation { duration: 520; easing.type: Easing.OutCubic } }
        Behavior on py { enabled: here.visible && !Theme.plain; NumberAnimation { duration: 520; easing.type: Easing.OutCubic } }
        Rectangle { x: here.at.x - 7; y: here.at.y - 7; width: 14; height: 14; radius: 7; color: Theme.red; border { width: 3; color: Theme.panel } }
        Name { name: map.city ? map.city.city : ""; more: map.hour; at: here.at }
    }
    RoundButton { visible: map.close; anchors { right: parent.right; bottom: parent.bottom; margins: 8 } size: 32; soft: true; icon: "globe"; tip: qsTr("The whole world"); onClicked: map.whole() }
}

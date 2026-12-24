import QtQuick
import QtQuick.Shapes
import Nakar.Parts

// Draw a signature with mouse, pen, or touch. Stored as strokes, cropped to the drawing, and reusable across documents.
Dialog {
    id: pad
    required property var app
    property var strokes: []
    property var cur: []
    title: qsTr("YOUR SIGNATURE"); subtitle: qsTr("Draw it with your mouse or stylus. It stays on this device.")
    accept: qsTr("SAVE"); canAccept: strokes.length > 0; boxWidth: 560
    buttons: null
    function start() { strokes = []; cur = []; popup(); }
    onAccepted: {
        const all = strokes.reduce((a, s) => a.concat(s), []);
        const x0 = Math.min(...all.map(p => p.x)), y0 = Math.min(...all.map(p => p.y)), w = Math.max(8, Math.max(...all.map(p => p.x)) - x0), h = Math.max(8, Math.max(...all.map(p => p.y)) - y0);
        app.prefs.set("sign", { strokes: strokes.map(s => s.reduce((a, p) => { a.push(+((p.x - x0) / w).toFixed(4), +((p.y - y0) / h).toFixed(4)); return a; }, [])), aspect: w / h, width: 2.6 / w });
        shown = false;
        app.tool.name = "sign";
        app.say(qsTr("Signature saved: click where you want to place it"));
    }
    Column {
    width: parent.width; spacing: 12
    Rectangle {
        width: parent.width; height: 190; radius: Theme.angular ? 0 : 18; color: "#ffffff"; border.width: 1; border.color: Theme.creamA(0.2); clip: true
        Rectangle { x: 24; width: parent.width - 48; y: 140; height: 1; color: "#30000000" }
        Text { visible: !pad.strokes.length && !pad.cur.length; anchors.centerIn: parent; text: qsTr("Sign here"); color: "#60000000"; font.family: Theme.ui; font.pixelSize: 16 }
        Repeater {
            model: pad.strokes.concat(pad.cur.length > 1 ? [pad.cur] : [])
            Shape {
                id: line
                required property var modelData
                preferredRendererType: Shape.CurveRenderer
                ShapePath { strokeColor: "#1c1c1f"; strokeWidth: 2.6; fillColor: "transparent"; capStyle: ShapePath.RoundCap; joinStyle: ShapePath.RoundJoin; PathPolyline { path: line.modelData } }
            }
        }
        MouseArea {
            anchors.fill: parent; cursorShape: Qt.CrossCursor; preventStealing: true
            onPressed: m => pad.cur = [Qt.point(m.x, m.y)]
            onPositionChanged: m => { const l = pad.cur[pad.cur.length - 1]; if (Math.hypot(m.x - l.x, m.y - l.y) > 1.5) pad.cur = pad.cur.concat([Qt.point(m.x, m.y)]); }
            onReleased: { if (pad.cur.length > 1) pad.strokes = pad.strokes.concat([pad.cur]); pad.cur = []; }
        }
    }
    TextButton { visible: pad.strokes.length > 0; text: qsTr("Start over"); onClicked: pad.strokes = [] }
    }
}

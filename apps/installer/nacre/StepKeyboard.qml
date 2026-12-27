// The keyboard: what is pressed sinks, and what it would write is seen, whatever the computer was set to before.
import QtQuick
import Nakar.Parts
import "Ink.js" as Ink

Item {
    id: step
    required property var app
    required property var face
    property string written: ""
    readonly property var boards: {
        const o = [], usual = new Set(face.usual.map(k => k.id + "|" + k.variant));
        for (const k of face.usual) o.push({ id: k.id + "|" + k.variant, name: face.board(k.id, k.variant), detail: k.id, group: qsTr("Suggested", "installer") });
        const rest = [];
        for (const l of app.places.layouts) for (const v of [{ id: "" }].concat(l.variants)) if (!usual.has(l.id + "|" + v.id)) rest.push({ id: l.id + "|" + v.id, name: face.board(l.id, v.id), detail: l.id, group: qsTr("All", "installer") });
        return o.concat(rest.sort((a, b) => a.name.localeCompare(b.name)));
    }
    Column {
        anchors.horizontalCenter: parent.horizontalCenter; y: 118; spacing: 26
        Seek {
            id: seek
            anchors.horizontalCenter: parent.horizontalCenter; width: 420; room: 380; rows: step.boards; current: step.app.layout + "|" + step.app.variant; hint: qsTr("Search for a language or a country")
            onPicked: id => { const [l, v] = id.split("|"); step.app.ownLayout = true; step.app.type(l, v || ""); step.written = ""; trial.text = ""; trial.forceActiveFocus(); }
        }
        KeyMap {
            id: board
            anchors.horizontalCenter: parent.horizontalCenter; width: 700; rows: step.app.printed ? step.app.printed.rows : []; opacity: rows.length ? 1 : 0
            onTyped: k => { trial.insert(trial.length, k.low.length === 1 && !k.high ? k.low.toLowerCase() : k.low); step.poke(k.code); trial.forceActiveFocus(); }
        }
        // The field is the screen itself: the compositor writes here with the chosen keyboard, so it is the real test
        Item {
            anchors.horizontalCenter: parent.horizontalCenter; width: 700; height: 60
            TextInput {
                id: trial
                anchors.centerIn: parent; width: Math.min(contentWidth + 4, parent.width); clip: true
                font { family: Theme.display; pixelSize: 36 } color: Ink.foam; selectionColor: Ink.red; maximumLength: 60
                Accessible.name: qsTr("Try your keyboard")
                onTextChanged: step.app.tried = text
                Keys.onPressed: e => { step.press(e.nativeScanCode - 8, true, e.modifiers); e.accepted = false; }
                Keys.onReleased: e => { if (!e.isAutoRepeat) step.press(e.nativeScanCode - 8, false, e.modifiers); e.accepted = false; }
                cursorDelegate: Rectangle { width: 3; radius: 2; color: Ink.red; visible: trial.activeFocus && beat.on }
                onActiveFocusChanged: if (!activeFocus) board.down = ({})
            }
            Line { visible: !trial.text; anchors.centerIn: parent; quiet: true; title: true; size: 24; text: qsTr("Type something") }
            Timer { id: beat; property bool on: true; interval: 550; repeat: true; running: trial.activeFocus && !Theme.plain; onTriggered: on = !on }
        }
    }
    function press(code, on, mods) { board.hold(code, on); board.signs = mods & Qt.GroupSwitchModifier || code === 100 && on ? 2 : mods & Qt.ShiftModifier || (code === 42 || code === 54) && on ? 1 : 0; if (!on && (code === 100 || code === 42 || code === 54)) board.signs = 0; if (on) poke(code); }
    // Each key makes a ripple on the pearl, below it
    function poke(code) { const p = board.spot(code); if (!p) return; const at = mapFromItem(null, p.x, p.y), x = (at.x - face.pearl.cx) / face.pearl.r; face.pearl.poke(x, Math.sqrt(Math.max(0, 1 - x * x)) * 0.97); }
    MouseArea { anchors.fill: parent; z: -1; onClicked: trial.forceActiveFocus() }
    Component.onCompleted: Qt.callLater(() => trial.forceActiveFocus())
}

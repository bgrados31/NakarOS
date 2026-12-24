import QtQuick
import "Rhythm.js" as Rhythm

// Type letter by letter at speaking rhythm: pauses at commas and periods. Does not draw; exposes `shown` characters of `text`.
Item {
    id: root
    property string text: ""
    property int turn: 0                     // changes with each sentence, even if the text is the same
    property bool open: true                 // visible now: waits until then
    property bool instant: false             // no animations: shows all at once
    property int shown: 0
    readonly property bool typing: open && shown < text.length
    property bool resting: false             // paused on a comma or period
    readonly property bool mouthing: typing && !resting
    signal began()
    signal ended()
    signal stressed(string mark)             // just typed a "!", a "?", or an ellipsis
    property var times: []
    property double since: 0
    property int begun: -1
    visible: false

    function begin() {
        if (!open || !text || turn === begun) return
        begun = turn; times = Rhythm.times(text); since = Date.now(); resting = false
        shown = instant ? text.length : 0
        began()
        if (instant) ended()
    }
    function finish() { if (!typing) return; shown = text.length; ended() }
    onOpenChanged: begin()
    onTurnChanged: { shown = 0; Qt.callLater(begin) }
    Component.onCompleted: begin()
    Timer {
        interval: 16; repeat: true; running: root.typing && root.begun === root.turn
        onTriggered: {
            const now = Date.now() - root.since
            let i = root.shown
            while (i < root.times.length - 1 && root.times[i] <= now) i++
            for (let k = root.shown; k < i; k++) if ("!?…".includes(root.text[k])) root.stressed(root.text[k])
            root.shown = i; root.resting = root.times[i] - now > 45
            if (i >= root.text.length) root.ended()
        }
    }
}

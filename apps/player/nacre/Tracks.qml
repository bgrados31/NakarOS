import QtQuick
import Nakar.Parts
import Nakar.Nacre

// Tracks in rows inside a panel spanning line to line (in the queue, the caller provides the panel). `numbers` shows the track number instead of cover art; with `movable` they reorder by dragging.
// Click plays; Ctrl and Shift select multiple; right click opens the menu.
ListView {
    id: list
    required property var win
    property var songs: []
    property bool numbers: false
    property bool movable: false
    property bool withAlbum: width >= 760
    property string known: ""             // the artist already named in the page title: do not repeat it
    property bool small: false            // in the queue, next to what is playing
    property bool canPick: true
    property var hintOf: null             // custom text on the right instead of duration
    property real edge: Theme.rim
    property real side: small ? 18 : edge + 18         // where each row's content starts
    property var picked: ({})
    readonly property int pickedCount: Object.keys(picked).length
    property int anchor: -1
    property int cursor: -1
    signal played(int i)
    signal menu(var it, int i, real x, real y)
    signal moved(int from, int to)
    signal removed(int i)
    onSongsChanged: { const has = {}, keep = {}; for (const it of songs) if (picked[it.path]) keep[it.path] = true; if (Object.keys(keep).length !== pickedCount) picked = keep; if (cursor >= songs.length) cursor = -1; }
    boundsBehavior: Flickable.StopAtBounds
    reuseItems: true
    clip: small
    Slab { parent: list.contentItem; objectName: "wide"; visible: !list.small && list.count > 0; z: -1; radius: 26; x: list.edge; y: -8; width: list.width - 2 * list.edge; height: list.count * list.rowH + 16 }
    cacheBuffer: 400
    readonly property int rowH: small ? 54 : 58
    model: songs
    function toTop() { positionViewAtBeginning(); }
    function clearPick() { picked = ({}); anchor = -1; }
    function pickAll() { const m = {}; for (const it of songs) m[it.path] = true; picked = m; }
    function chosen() { return songs.filter(it => picked[it.path]); }
    function toggle(i, range) {
        const m = Object.assign({}, picked);
        if (range && anchor >= 0) for (let k = Math.min(anchor, i); k <= Math.max(anchor, i); k++) m[songs[k].path] = true;
        else { const p = songs[i].path; if (m[p]) delete m[p]; else m[p] = true; anchor = i; }
        cursor = i; picked = m;
    }
    function step(d) { if (!songs.length) return; cursor = cursor < 0 ? Math.max(0, songs.findIndex(it => it.path === win.curPath)) : Math.max(0, Math.min(songs.length - 1, cursor + d)); positionViewAtIndex(cursor, ListView.Contain); }
    function key(k, mods) {
        const ctrl = mods & Qt.ControlModifier;
        if (ctrl && k === Qt.Key_A && canPick) pickAll();
        else if (k === Qt.Key_Escape && pickedCount) clearPick();
        else if (k === Qt.Key_Down && !ctrl) step(1);
        else if (k === Qt.Key_Up && !ctrl) step(-1);
        else if ((k === Qt.Key_Return || k === Qt.Key_Enter) && cursor >= 0) played(cursor);
        else return false;
        return true;
    }
    // dragging a row: where it started, where it would drop, and where the pointer is
    property int from: -1
    property int to: -1
    property real dragY: 0
    delegate: Item {
        id: row
        required property var modelData
        required property int index
        readonly property var it: modelData
        readonly property bool on: it.path === list.win.curPath
        readonly property bool chosen: !!list.picked[it.path]
        readonly property bool lifted: list.from === index
        readonly property bool hot: mouse.containsMouse || grip.containsMouse || grip.pressed || like.hot || dots.hot
        width: list.width; height: list.rowH
        z: lifted ? 5 : 1
        transform: Translate {
            y: row.lifted ? list.dragY : list.from < 0 ? 0 : row.index > list.from && row.index <= list.to ? -list.rowH : row.index < list.from && row.index >= list.to ? list.rowH : 0
            Behavior on y { enabled: list.from >= 0 && !row.lifted && !Theme.plain; NumberAnimation { duration: 160; easing.type: Easing.OutCubic } }
        }
        Rectangle {
            anchors.fill: parent; anchors.leftMargin: list.side - 10; anchors.rightMargin: anchors.leftMargin; anchors.topMargin: 1; anchors.bottomMargin: 1
            radius: 16
            color: row.lifted ? Theme.panel : row.chosen ? Theme.fade(Theme.red, 0.16) : row.on ? Theme.creamA(0.07) : Theme.creamA(row.hot ? 0.055 : 0)
            border.width: list.cursor === row.index && list.activeFocus || row.lifted ? 1 : 0; border.color: Theme.creamA(0.2)
        }
        MouseArea {
            id: mouse
            anchors.fill: parent; hoverEnabled: true; acceptedButtons: Qt.LeftButton | Qt.RightButton; cursorShape: Qt.PointingHandCursor
            onClicked: ev => {
                if (ev.button === Qt.RightButton) { const p = mapToItem(null, ev.x, ev.y); list.menu(row.it, row.index, p.x, p.y); }
                else if (list.canPick && (ev.modifiers & (Qt.ControlModifier | Qt.ShiftModifier))) list.toggle(row.index, !!(ev.modifiers & Qt.ShiftModifier));
                else if (list.pickedCount) list.toggle(row.index, false);
                else { list.cursor = row.index; list.played(row.index); }
            }
        }
        // cover art or number
        Item {
            id: lead
            x: list.side; width: list.numbers ? 34 : list.rowH - 14; height: list.rowH - 14; anchors.verticalCenter: parent.verticalCenter
            RoundImage { visible: !list.numbers; anchors.fill: parent; radius: 10; pixels: 128; source: visible && row.it.cover ? Format.url(row.it.cover) : ""; seed: row.it.album || row.it.artist || row.it.title || row.it.name; icon: "music"; dim: row.on || row.hot || row.chosen }
            Say { visible: list.numbers && !row.on && !row.hot && !row.chosen; anchors.centerIn: parent; quiet: true; text: row.it.track || row.index + 1 }
            Playing { visible: row.on && !row.hot && !row.chosen; anchors.centerIn: parent; running: list.win.playing; color: list.numbers ? Theme.accentText : Theme.cream }
            VIcon { visible: row.hot || row.chosen; anchors.centerIn: parent; name: row.chosen ? "check" : row.on && list.win.playing ? "pause" : "play"; size: 20; color: row.chosen ? Theme.accentText : Theme.cream }
        }
        readonly property real endX: width - list.side
        readonly property real nameX: lead.x + lead.width + 14
        readonly property real nameW: (list.withAlbum && !list.small ? (tail.x - nameX) * 0.56 : tail.x - nameX) - 14
        Column {
            x: row.nameX; width: row.nameW; anchors.verticalCenter: parent.verticalCenter; spacing: 1
            Say { width: parent.width; strong: row.on ? 680 : 600; color: row.on ? Theme.accentText : Theme.cream; text: row.it.title || Format.stem(row.it.name) }
            Say { visible: text !== ""; width: parent.width; quiet: true; size: 12.5; text: row.it.artist === list.known && list.known ? "" : row.it.artist || (row.it.title ? "" : Format.ext(row.it.name).toUpperCase()) }
        }
        Say { visible: list.withAlbum && !list.small; x: row.nameX + row.nameW + 14; width: tail.x - x - 14; anchors.verticalCenter: parent.verticalCenter; quiet: true; text: row.it.album || "" }
        Row {
            id: tail
            x: row.endX - width; anchors.verticalCenter: parent.verticalCenter; spacing: 2
            RoundButton { id: like; readonly property bool fav: list.win.isFav(row.it.path); visible: !list.small && list.width >= 420; opacity: fav || row.hot ? 1 : 0; size: 32; icon: fav ? "heartFill" : "heart"; ink: fav ? Theme.accentText : Theme.cream; onClicked: list.win.setFav([row.it.path], !fav) }
            Say { anchors.verticalCenter: parent.verticalCenter; width: 48; horizontalAlignment: Text.AlignRight; quiet: true; size: 13; text: list.hintOf ? list.hintOf(row.it) : row.it.dur ? Format.clock(row.it.dur) : "" }
            RoundButton { id: dots; opacity: row.hot ? 1 : 0.35; size: 32; icon: "more"; onClicked: { const p = mapToItem(null, 0, height); list.menu(row.it, row.index, p.x, p.y); } }
            Item {
                visible: list.movable; width: 26; height: 32
                VIcon { anchors.centerIn: parent; name: "grab"; size: 18; color: Theme.creamA(row.hot ? 0.7 : 0.3) }
                MouseArea {
                    id: grip
                    property real start: 0
                    anchors.fill: parent; hoverEnabled: true; preventStealing: true; cursorShape: pressed ? Qt.ClosedHandCursor : Qt.OpenHandCursor
                    onPressed: ev => { start = mapToItem(list, 0, ev.y).y; list.dragY = 0; list.to = row.index; list.from = row.index; }
                    onPositionChanged: ev => {
                        if (!pressed) return;
                        const y = mapToItem(list, 0, ev.y).y;
                        // dragging moves the row and this mouse area with it: measure against the list
                        list.dragY = Math.max(-row.index * list.rowH, Math.min((list.count - 1 - row.index) * list.rowH, y - start));
                        list.to = Math.max(0, Math.min(list.count - 1, row.index + Math.round(list.dragY / list.rowH)));
                    }
                    onReleased: { const a = list.from, b = list.to; list.from = -1; list.to = -1; list.dragY = 0; if (a !== b) list.moved(a, b); }
                }
            }
        }
    }
}

import QtQuick
import Nakar.Parts

// Active copies and moves: progress, speed, ETA, and an x button to cancel (removes partial file; finished ones stay).
// Only shown if they take a while. Draggable anywhere; double-click returns to its corner.
Item {
    id: area
    required property var app
    property Item behind: null
    property point home: Qt.point(width - 18, height - 60)       // resting position of its bottom-right corner
    readonly property bool placed: app.prefs.get("progX") >= 0
    anchors.fill: parent
    Column {
        id: box
        spacing: 8
        property real now: Date.now()
        function fit(v, room, size) { return Math.max(6, Math.min(room - size - 6, v)); }
        x: fit(drag.active ? drag.x0 + drag.activeTranslation.x : area.placed ? area.app.prefs.get("progX") * area.width : area.home.x - width, area.width, width)
        y: fit(drag.active ? drag.y0 + drag.activeTranslation.y : area.placed ? area.app.prefs.get("progY") * area.height : area.home.y - height, area.height, height)
        Timer { interval: 250; repeat: true; running: area.app.engine.transfers.length > 0; triggeredOnStart: true; onTriggered: box.now = Date.now() }
        DragHandler {
            id: drag
            target: null
            property real x0: 0
            property real y0: 0
            property point last
            onActiveTranslationChanged: if (active) last = Qt.point(x0 + activeTranslation.x, y0 + activeTranslation.y)
            onActiveChanged: {
                if (active) { x0 = box.x; y0 = box.y; last = Qt.point(x0, y0); return; }
                const at = last;
                area.app.prefs.set("progX", box.fit(at.x, area.width, box.width) / area.width);
                area.app.prefs.set("progY", box.fit(at.y, area.height, box.height) / area.height);
            }
        }
        TapHandler { onDoubleTapped: { area.app.prefs.set("progX", -1); area.app.prefs.set("progY", -1); } }
        Repeater {
            model: area.app.engine.transfers.length
            Item {
                id: card
                required property int index
                readonly property var t: area.app.engine.transfers[index] || ({ op: "", started: 0, p: 0, t: 0, n: 0, of: 0 })
                readonly property real elapsed: Math.max(1, box.now - t.started)
                readonly property bool light: t.op === "shrink"           // its `p` is already 0 to 1
                readonly property real done: light ? t.p : t.t > 0 ? Math.min(1, t.p / t.t) : t.of > 0 ? t.n / t.of : 0
                readonly property real speed: t.p / (elapsed / 1000)
                visible: elapsed > 600
                width: Math.min(340, area.width - 12); height: col.implicitHeight + 24
                Frost { anchors.fill: parent; behind: area.behind; at: Qt.point(box.x, box.y + card.y); veil: 0.5 }
                Rectangle { visible: Theme.angular; width: 3; height: parent.height; color: Theme.red }
                Column {
                    id: col
                    anchors.left: parent.left; anchors.right: parent.right; anchors.leftMargin: 18; anchors.rightMargin: 10; y: 10; spacing: 6
                    Item {
                        width: parent.width; height: 28
                        Title {
                            anchors.verticalCenter: parent.verticalCenter; size: 24; width: parent.width - 100
                            text: {
                                const verb = card.t.cancelling ? qsTr("CANCELLING…") : card.light ? qsTr("SHRINKING") : card.t.r ? qsTr("REPLACING") : card.t.op === "copy" ? qsTr("COPYING") : qsTr("MOVING");
                                return card.t.of > 1 && !card.t.cancelling ? qsTr("%1  ·  %2 OF %3").arg(verb).arg(Math.min(card.t.n + 1, card.t.of)).arg(card.t.of) : verb;
                            }
                        }
                        Title { anchors.right: x.left; anchors.rightMargin: 6; anchors.verticalCenter: parent.verticalCenter; size: 24; color: Theme.red; text: Math.floor(card.done * 100) + "%" }
                        BarButton { id: x; anchors.right: parent.right; anchors.verticalCenter: parent.verticalCenter; implicitWidth: 28; icon: "close"; danger: true; tip: qsTr("Cancel"); enabled: !card.t.cancelling; onActivated: area.app.engine.cancel(card.t.key) }
                    }
                    Text { width: parent.width - 8; text: card.t.f || qsTr("Preparing…"); elide: Text.ElideMiddle; color: Theme.muted; font.family: Theme.ui; font.pixelSize: 13 }
                    Bar { width: parent.width - 8; value: card.done }
                    Text {
                        visible: card.t.t > 0
                        width: parent.width - 8; elide: Text.ElideRight; color: Theme.creamA(0.7); font.family: Theme.cond; font.weight: Font.DemiBold; font.pixelSize: 13
                        text: card.speed > 0 ? qsTr("%1 of %2  ·  %3/s  ·  %4").arg(Format.human(card.t.p), Format.human(card.t.t), Format.human(Math.round(card.speed)), Format.left((card.t.t - card.t.p) / card.speed * 1000))
                            : qsTr("%1 of %2").arg(Format.human(card.t.p), Format.human(card.t.t))
                    }
                }
            }
        }
    }
}

// Nako's nook: his beach, decorated with what he finds, and the display case where he keeps it.
import QtQuick
import Nakar.Parts
import Nakar.Nacre
import Nakar.Nako

Column {
    id: root
    required property var nakar
    readonly property var t: nakar.mascot.treasures
    property string tab: nakar.panelPage === "showcase" ? "showcase" : "beach"
    property string chosen: ""
    readonly property string name: nakar.mascot.cfg.name
    spacing: 16
    Component.onDestruction: t.seen()
    Segments {
        width: parent.width; even: true; pad: 12
        current: root.tab
        options: [{id: "beach", label: qsTr("%1's beach").arg(root.name)}, {id: "showcase", label: qsTr("Its cabinet · %1 of %2").arg(root.t.count).arg(root.t.kinds.length)}]
        onPicked: id => root.tab = id
    }

    // ── the beach ──
    Beach { id: scene; visible: root.tab === "beach"; width: parent.width; height: Math.round(width * .56); nakar: root.nakar; editable: true; crab: true; lively: visible; clip: !ghost.shown }
    Item {
        visible: root.tab === "beach"
        width: parent.width; height: 92
        readonly property var bag: root.t.furniture.concat(root.t.kinds).map(k => ({k: k, n: root.t.spare(k.id)})).filter(b => b.n > 0)
        ListView {
            id: tray
            anchors.fill: parent; orientation: ListView.Horizontal; spacing: 8; clip: !ghost.shown; boundsBehavior: Flickable.StopAtBounds
            model: parent.bag
            interactive: contentWidth > width
            delegate: Item {
                id: slot
                required property var modelData
                width: 92; height: 92
                Rectangle { anchors.fill: parent; radius: 16; color: Theme.creamA(grab.containsMouse ? .12 : .06) }
                Treasure { x: 22; y: 8; width: 48; height: 48; art: slot.modelData.k.art; tone: root.nakar.mascot.tone; pixel: scene.pixel; night: scene.night }
                Say { x: 6; y: 64; width: parent.width - 12; horizontalAlignment: Text.AlignHCenter; size: 11; text: slot.modelData.k.name }
                Rectangle { visible: slot.modelData.n > 1; anchors { right: parent.right; top: parent.top; margins: 6 } width: Math.max(18, many.implicitWidth + 8); height: 18; radius: 9; color: Theme.creamA(.14); Say { id: many; anchors.centerIn: parent; size: 11; strong: 700; text: slot.modelData.n } }
                MouseArea {
                    id: grab
                    anchors.fill: parent; hoverEnabled: true; cursorShape: ghost.shown ? Qt.ClosedHandCursor : Qt.OpenHandCursor; preventStealing: true
                    property point from
                    onPressed: m => { from = Qt.point(m.x, m.y) }
                    onPositionChanged: m => { if (!pressed || !ghost.shown && Math.hypot(m.x - from.x, m.y - from.y) < 8) return; ghost.item_ = slot.modelData.k; const p = mapToItem(scene, m.x, m.y); ghost.x = p.x - ghost.width / 2; ghost.y = p.y - ghost.height * .9; ghost.at = p }
                    onReleased: { if (!ghost.shown) return scene.add(slot.modelData.k.id); const k = ghost.item_, p = ghost.at; ghost.item_ = null; if (p.x > 0 && p.x < scene.width && p.y > 0 && p.y < scene.height + 20) scene.add(k.id, scene.spot(p.x, p.y)) }
                    onCanceled: ghost.item_ = null
                }
            }
        }
        Say { visible: !tray.count; anchors { fill: parent; leftMargin: 24; rightMargin: 24 } verticalAlignment: Text.AlignVCenter; horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap; quiet: true; text: root.t.count ? qsTr("Everything is on the sand. When %1 finds something else, it'll show up here").arg(root.name) : qsTr("%1 hasn't found anything yet. Say “catch something” or “make a wave”").arg(root.name) }
    }
    // What is being dragged, above everything else
    Item {
        width: 1; height: 0; visible: ghost.shown; z: 9
        Treasure {
            id: ghost
            parent: scene; z: 500
            property var item_: null
            property point at
            readonly property bool shown: item_ !== null
            visible: shown; art: item_?.art ?? 1; tone: root.nakar.mascot.tone; pixel: scene.pixel; night: scene.night
            width: item_ ? scene.side(item_.id, scene.clampY(at.y / scene.height)) : 48; height: width; opacity: .9
        }
    }
    Say { visible: root.tab === "beach"; width: parent.width; quiet: true; size: 13; horizontalAlignment: Text.AlignHCenter; text: root.t.beach.length ? qsTr("Drag things to move them. Right-click puts them back in the box") : qsTr("Drag what you want onto the sand") }

    // ── the display case ──
    Grid {
        id: shelf
        visible: root.tab === "showcase"
        columns: 4; spacing: 8
        readonly property int cell: Math.floor((root.width - spacing * 3) / 4)
        Repeater {
            model: root.t.kinds
            Rectangle {
                id: niche
                required property var modelData
                readonly property var mine: root.t.have[modelData.id] ?? null
                readonly property bool on: root.chosen === modelData.id
                width: shelf.cell; height: 112; radius: 18
                color: on ? Theme.fade(Theme.red, .16) : Theme.creamA(look.containsMouse ? .10 : .05)
                border { width: on ? 2 : 0; color: Theme.red }
                Treasure { anchors.horizontalCenter: parent.horizontalCenter; y: 12; width: 60; height: 60; art: niche.modelData.art; missing: !niche.mine; shade: Theme.creamA(.13); tone: root.nakar.mascot.tone; pixel: scene.pixel }
                Say { x: 8; y: 82; width: parent.width - 16; horizontalAlignment: Text.AlignHCenter; size: 13; quiet: !niche.mine; text: niche.mine ? niche.modelData.name : "?" }
                Rectangle { visible: (niche.mine?.n ?? 0) > 1; anchors { right: parent.right; top: parent.top; margins: 8 } width: Math.max(20, times.implicitWidth + 10); height: 20; radius: 10; color: Theme.creamA(.14); Say { id: times; anchors.centerIn: parent; size: 12; strong: 700; text: niche.mine?.n ?? "" } }
                Rectangle { visible: root.t.fresh.includes(niche.modelData.id); x: 10; y: 10; width: 9; height: 9; radius: 5; color: Theme.red }
                MouseArea { id: look; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.chosen = root.chosen === niche.modelData.id ? "" : niche.modelData.id }
            }
        }
    }
    Column {
        visible: root.tab === "showcase"
        readonly property var k: root.t.kinds.find(k => k.id === root.chosen) ?? null
        readonly property var mine: k ? root.t.have[k.id] ?? null : null
        readonly property var goal: root.t.furniture.find(f => f.need > root.t.count) ?? null
        width: parent.width; spacing: 4; height: 48
        Say { width: parent.width; horizontalAlignment: Text.AlignHCenter; strong: 650; size: 15; text: parent.k ? parent.mine ? parent.k.note : qsTr("Not found yet") : root.t.count ? qsTr("Tap one to hear its story") : qsTr("Still empty") }
        Say { width: parent.width; horizontalAlignment: Text.AlignHCenter; quiet: true; size: 13; text: parent.mine ? qsTr("Found on %1").arg(Qt.locale().toString(new Date(parent.mine.first), "d MMMM yyyy")) : parent.k ? qsTr("Comes from fishing, digging, waves or finishing a focus session") : parent.goal ? qsTr("With %1 different ones, its beach gets: %2").arg(parent.goal.need).arg(parent.goal.name.toLowerCase()) : qsTr("Collection complete!") }      // untranslated: the format
    }
}

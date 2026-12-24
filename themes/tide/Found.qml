// Results, in a single list. On the right, what you can do with the selected item.
import QtQuick
import Nakar.Parts
import Nakar.Nacre

Item {
    id: root
    required property var nakar
    readonly property var f: nakar.finder
    readonly property var list: f.results
    property int chosen: 0
    readonly property var thing: list[Math.min(chosen, list.length - 1)] ?? null
    readonly property bool wide: width > 600
    signal menu(string id, var mouse, Item from)
    function moves(d) { if (list.length) { chosen = (Math.min(chosen, list.length - 1) + d + list.length) % list.length; rows.positionViewAtIndex(chosen, ListView.Contain) } }
    // The mouse selects when it moves, not when the list shifts underneath it
    property point mouse: Qt.point(-1, -1)
    function points(p, i) { const still = mouse.x < 0 || Math.abs(p.x - mouse.x) + Math.abs(p.y - mouse.y) < 3; mouse = p; if (!still) chosen = i }
    function opens() { f.open(thing) }
    function reveal() { if (thing?.path) f.reveal(thing); else opens() }
    Connections { target: root.f; function onAskedChanged() { root.chosen = 0; rows.positionViewAtBeginning() } }

    ListView {
        id: rows
        width: root.wide ? parent.width - entry.width - 14 : parent.width; height: parent.height
        clip: true; boundsBehavior: Flickable.StopAtBounds
        model: root.list
        delegate: Item {
            id: row
            required property var modelData
            required property int index
            readonly property bool heads: index === 0 || root.list[index - 1]?.section !== modelData.section
            readonly property bool big: modelData.kind === "calc"
            width: rows.width; height: (heads ? 30 : 0) + (big ? 76 : 52)
            Say { visible: row.heads; x: 10; height: 30; verticalAlignment: Text.AlignVCenter; quiet: true; size: 12; strong: 620; text: row.modelData.section }
            Item {
                y: row.heads ? 30 : 0; width: parent.width; height: row.big ? 76 : 52
                Rectangle { anchors { fill: parent; margins: 1 } radius: 20; color: row.index === root.chosen ? Theme.fade(Theme.panel, .88) : Theme.fade(Theme.panel, zone.containsMouse ? .45 : 0) }
                Icon { id: paints; x: 10; anchors.verticalCenter: parent.verticalCenter; size: 36; icon: row.modelData.kind === "app" ? row.modelData.icon || "application-x-executable" : ""; stroke: row.modelData.stroke ?? ""; file: row.modelData.path ?? ""; folder: row.modelData.fileKind === "dir" }
                Column {
                    anchors { left: paints.right; leftMargin: 12; right: parent.right; rightMargin: 12; verticalCenter: parent.verticalCenter }
                    Say { width: parent.width; text: row.modelData.title; title: row.big; size: row.big ? 28 : 14; strong: row.big ? 700 : 600; elide: row.modelData.path ? Text.ElideMiddle : Text.ElideRight }
                    Say { visible: text !== ""; width: parent.width; text: row.modelData.detail; quiet: true; size: 12 }
                }
                MouseArea {
                    id: zone
                    anchors.fill: parent; hoverEnabled: true; acceptedButtons: Qt.LeftButton | Qt.RightButton; cursorShape: Qt.PointingHandCursor
                    onPositionChanged: e => root.points(mapToItem(root, e.x, e.y), row.index)
                    onClicked: e => { if (e.button === Qt.LeftButton) root.f.open(row.modelData); else if (row.modelData.kind === "app") root.menu(row.modelData.id, e, row) }
                }
            }
        }
    }
    Item {
        id: entry
        visible: root.wide && root.thing !== null
        anchors.right: parent.right; width: 232; height: parent.height
        Rectangle { anchors.fill: parent; radius: 26; color: Theme.fade(Theme.panel, .5) }
        Column {
            x: 16; width: parent.width - 32; y: 26; spacing: 6
            Icon { anchors.horizontalCenter: parent.horizontalCenter; size: 84; icon: root.thing?.kind === "app" ? root.thing.icon || "application-x-executable" : ""; stroke: root.thing?.stroke ?? ""; file: root.thing?.path ?? ""; folder: root.thing?.fileKind === "dir" }
            Item { width: 1; height: 6 }
            Say { width: parent.width; horizontalAlignment: Text.AlignHCenter; title: true; size: 18; text: root.thing?.title ?? ""; wrapMode: Text.Wrap; maximumLineCount: 3 }
            Say { width: parent.width; horizontalAlignment: Text.AlignHCenter; quiet: true; size: 13; text: (root.thing?.kind === "app" ? root.thing.app.comment || root.thing.detail : root.thing?.detail) ?? ""; wrapMode: Text.Wrap; maximumLineCount: 4 }
            Say { visible: text !== ""; width: parent.width; horizontalAlignment: Text.AlignHCenter; quiet: true; size: 12; text: root.thing?.kind !== "file" ? "" : [root.thing.size > 0 && root.thing.fileKind !== "dir" ? Format.human(root.thing.size) : "", root.thing.mtime ? Qt.locale().toString(new Date(root.thing.mtime > 1e11 ? root.thing.mtime : root.thing.mtime * 1000), qsTr("MMM d, yyyy")) : ""].filter(t => t).join(" · ") }
        }
        Column {
            anchors { bottom: parent.bottom; bottomMargin: 14; horizontalCenter: parent.horizontalCenter } spacing: 6; width: parent.width - 28
            component Makes: Item {
                id: makes
                property string icon
                property string words
                property bool first: false
                signal touches()
                width: parent.width; height: 40
                Rectangle { anchors.fill: parent; radius: 20; color: makes.first ? (zoneH.containsMouse ? Qt.lighter(Theme.red, 1.08) : Theme.red) : Theme.creamA(zoneH.containsMouse ? .14 : .07) }
                VIcon { x: 13; anchors.verticalCenter: parent.verticalCenter; size: 19; name: makes.icon; color: makes.first ? Theme.redText : Theme.cream }
                Say { x: 42; width: parent.width - 52; anchors.verticalCenter: parent.verticalCenter; strong: 600; text: makes.words; color: makes.first ? Theme.redText : Theme.cream }
                MouseArea { id: zoneH; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: makes.touches() }
            }
            Makes { first: true; icon: root.thing?.kind === "calc" ? "copy" : root.thing?.kind === "order" ? "play" : "forward"; words: root.thing?.kind === "calc" ? qsTr("Copy") : root.thing?.kind === "order" ? qsTr("Run") : qsTr("Open"); onTouches: root.opens() }
            Makes { visible: root.thing?.kind === "file"; icon: "folder"; words: qsTr("Show in folder"); onTouches: root.reveal() }
            Makes { visible: root.thing?.kind === "file"; icon: "copy"; words: qsTr("Copy path"); onTouches: { root.f.copy(root.thing.path); root.nakar.launcherOpen = false } }
            Repeater {
                model: root.thing?.kind === "app" ? root.thing.app.actions.slice(0, 2) : []
                Makes { required property var modelData; icon: "newWindow"; words: modelData.name; onTouches: { root.nakar.launcherOpen = false; root.nakar.apps.execute(modelData) } }
            }
            Makes {
                visible: root.thing?.kind === "app"
                readonly property bool ya: visible && root.nakar.apps.isPinned(root.thing.id)
                icon: ya ? "unpin" : "pin"; words: ya ? qsTr("Unpin from dock") : qsTr("Pin to dock"); onTouches: ya ? root.nakar.apps.unpin(root.thing.id) : root.nakar.apps.pin(root.thing.id)
            }
        }
    }
}

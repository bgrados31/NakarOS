import QtQuick
import Nakar.Parts
import "Arrange.js" as Arrange

// The screens on the table, to scale: each one is dragged beside, above or below another. While it moves, an outline shows
// where it will stay. The ones that are off, or repeat another, wait at the side.
Item {
    id: plane
    property var outputs: []
    property string selected: ""
    signal picked(string name)
    signal moved(string name, int nx, int ny, int pull)     // where it was let go, in the units of the desktop

    implicitWidth: 520
    implicitHeight: 240

    readonly property var boxes: Arrange.boxes(outputs)
    readonly property bool movable: boxes.length > 1
    readonly property var resting: (outputs || []).filter(o => !Arrange.placed(o)).map(o => o.name)
    readonly property int restW: 112
    readonly property real tableW: width - (resting.length ? restW + 24 : 0)
    // Room is kept all around, to take one to the other side
    readonly property var view: {
        if (!boxes.length) return { x: 0, y: 0, f: 0.1 };
        const x = Math.min(...boxes.map(b => b.x)), y = Math.min(...boxes.map(b => b.y));
        const w = Math.max(...boxes.map(b => b.x + b.w)) - x, h = Math.max(...boxes.map(b => b.y + b.h)) - y;
        const f = Math.min(tableW * (movable ? 0.64 : 0.9) / w, height * (movable ? 0.6 : 0.7) / h);
        return { x: x - (tableW / f - w) / 2, y: y - (height / f - h) / 2, f: f };
    }
    readonly property int pull: Math.round(12 / view.f)
    property string held: ""                // the one being dragged
    property point at                       // where it is, in the units of the desktop
    readonly property var target: {
        const me = boxes.find(b => b.name === held);
        return me ? Arrange.land(Object.assign({}, me, { x: Math.round(at.x), y: Math.round(at.y) }), boxes.filter(b => b !== me), pull) : null;
    }
    property bool settling: false           // they only slide to their place after letting one go
    Timer { id: settled; interval: 220; onTriggered: plane.settling = false }

    function px(v) { return Math.round((v - view.x) * view.f); }
    function py(v) { return Math.round((v - view.y) * view.f); }

    Rectangle {
        id: table
        anchors.fill: parent
        radius: Theme.angular ? 0 : 18
        color: Theme.navA(Theme.dark ? 0.52 : 0.06)
        border.width: 1
        border.color: Theme.creamA(0.14)
        clip: true

        Rectangle {
            visible: !!plane.target
            x: plane.target ? plane.px(plane.target.x) + 1 : 0
            y: plane.target ? plane.py(plane.target.y) + 1 : 0
            width: plane.target ? plane.px(plane.target.x + plane.target.w) - x - 1 : 0
            height: plane.target ? plane.py(plane.target.y + plane.target.h) - y - 1 : 0
            radius: Theme.angular ? 0 : 10
            color: Theme.fade(Theme.red, 0.14)
            border.width: 2; border.color: Theme.fade(Theme.red, 0.7)
        }

        Repeater {
            model: (plane.outputs || []).length      // by position: a change must not take away the one being dragged
            delegate: Item {
                id: box
                required property int index
                readonly property var it: plane.outputs[index] || ({})
                readonly property string name: String(it.name || "")
                readonly property bool isSel: name === plane.selected
                readonly property bool dragged: plane.held !== "" && name === plane.held
                readonly property var here: plane.boxes.find(b => b.name === name) || null
                readonly property int rest: plane.resting.indexOf(name)

                x: !here ? plane.width - plane.restW - 12 : dragged ? Math.max(4, Math.min(plane.tableW - width - 4, plane.px(plane.at.x))) : plane.px(here.x)
                y: !here ? 12 + rest * 64 : dragged ? Math.max(4, Math.min(plane.height - height - 4, plane.py(plane.at.y))) : plane.py(here.y)
                width: here ? Math.round(here.w * plane.view.f) : plane.restW
                height: here ? Math.round(here.h * plane.view.f) : 56
                z: dragged ? 20 : isSel ? 10 : 1
                Behavior on x { enabled: plane.settling && !Theme.plain; NumberAnimation { duration: 180; easing.type: Easing.OutCubic } }
                Behavior on y { enabled: plane.settling && !Theme.plain; NumberAnimation { duration: 180; easing.type: Easing.OutCubic } }

                Accessible.role: Accessible.Button
                Accessible.name: title.text
                Accessible.onPressAction: plane.picked(box.name)

                Rectangle {
                    anchors.fill: parent; anchors.margins: 1
                    radius: Theme.angular ? 0 : 10
                    color: box.isSel ? Qt.tint(Theme.panel, Theme.fade(Theme.red, Theme.dark ? 0.24 : 0.16)) : Theme.panel
                    border.width: box.isSel ? 2 : 1
                    border.color: box.isSel ? Theme.red : Theme.creamA(0.28)
                    opacity: box.here ? 1 : 0.6

                    Column {
                        anchors.centerIn: parent
                        width: parent.width - 12
                        spacing: 2
                        Text {
                            id: title
                            width: parent.width
                            horizontalAlignment: Text.AlignHCenter
                            elide: Text.ElideRight
                            text: {
                                const o = box.it;
                                const what = /^(eDP|LVDS|DSI)/i.test(box.name)
                                    ? qsTr("Built-in display")
                                    : (((o.brand || "") + " " + (o.model || "")).trim() || qsTr("External display"));
                                return (box.index + 1) + (box.width < 72 ? "" : " · " + what) + (o.primary ? " ★" : "");
                            }
                            color: Theme.white
                            font.family: Theme.ui
                            font.pixelSize: 12
                            font.weight: Font.DemiBold
                        }
                        Text {
                            visible: box.height >= 48 && box.width >= 72
                            width: parent.width
                            horizontalAlignment: Text.AlignHCenter
                            elide: Text.ElideRight
                            text: {
                                const m = Arrange.mode(box.it);
                                return box.it.enabled === false ? qsTr("Off", "display") : box.it.mirrors ? qsTr("Duplicate") : m.w + "×" + m.h + " · " + Math.round((box.it.scale || 1) * 100) + "%";
                            }
                            color: Theme.muted
                            font.family: Theme.ui
                            font.pixelSize: 11
                        }
                    }
                }

                MouseArea {
                    id: hand
                    anchors.fill: parent
                    readonly property bool can: plane.movable && !!box.here
                    preventStealing: can            // the page does not take it to scroll
                    cursorShape: !can ? Qt.PointingHandCursor : box.dragged ? Qt.ClosedHandCursor : Qt.OpenHandCursor
                    property point from
                    onPressed: ev => { plane.picked(box.name); from = mapToItem(plane, ev.x, ev.y); }
                    onPositionChanged: ev => {
                        if (!can) return;
                        const p = mapToItem(plane, ev.x, ev.y), dx = p.x - from.x, dy = p.y - from.y;
                        if (!box.dragged && Math.abs(dx) + Math.abs(dy) < 6) return;
                        plane.at = Qt.point(box.here.x + dx / plane.view.f, box.here.y + dy / plane.view.f);
                        plane.held = box.name;
                    }
                    onReleased: {
                        if (!box.dragged) return;
                        const p = plane.at, pull = plane.pull;
                        plane.settling = true; settled.restart();
                        plane.held = "";
                        plane.moved(box.name, Math.round(p.x), Math.round(p.y), pull);
                    }
                    onCanceled: plane.held = ""
                }
            }
        }

        Text {
            visible: !(plane.outputs && plane.outputs.length)
            anchors.centerIn: parent
            text: qsTr("No configurable displays detected")
            color: Theme.muted
            font.family: Theme.ui
            font.pixelSize: 13
        }
    }
}

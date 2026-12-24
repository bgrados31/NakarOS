import QtQuick
import Nakar.Parts

// Interactive monitor layout: displays each screen to scale and lets you drag them with magnetic snapping.
Item {
    id: plane
    property var outputs: []
    property string selected: ""
    signal picked(string name)
    signal moved(string name, int nx, int ny)

    implicitWidth: 520
    implicitHeight: 204

    function dims(o) {
        var cur = null;
        var modes = o.modes || [];
        for (var i = 0; i < modes.length; i++) {
            if (modes[i].id === o.currentModeId || modes[i].current) { cur = modes[i]; break; }
        }
        var w = cur ? cur.w : 1920;
        var h = cur ? cur.h : 1080;
        if (o.rotation === 90 || o.rotation === 270) { var t = w; w = h; h = t; }
        var sc = Math.max(0.5, Number(o.scale) || 1.0);
        return { w: Math.round(w / sc), h: Math.round(h / sc), rawW: cur ? cur.w : 1920, rawH: cur ? cur.h : 1080, hz: cur ? Math.round(cur.hz) : 60 };
    }

    readonly property var bounds: {
        var arr = outputs || [];
        if (!arr.length) return { minX: 0, minY: 0, spanW: 1920, spanH: 1080, factor: 0.1 };
        var minX = 1e9, minY = 1e9, maxX = -1e9, maxY = -1e9;
        for (var i = 0; i < arr.length; i++) {
            var d = dims(arr[i]);
            var ox = Number(arr[i].x) || 0;
            var oy = Number(arr[i].y) || 0;
            if (ox < minX) minX = ox;
            if (oy < minY) minY = oy;
            if (ox + d.w > maxX) maxX = ox + d.w;
            if (oy + d.h > maxY) maxY = oy + d.h;
        }
        var spanW = Math.max(1200, maxX - minX + 400);
        var spanH = Math.max(800, maxY - minY + 300);
        var f = Math.min((width - 40) / spanW, (height - 36) / spanH);
        return { minX: minX, minY: minY, spanW: spanW, spanH: spanH, factor: Math.max(0.03, Math.min(0.16, f)) };
    }

    function snap(name, rawX, rawY) {
        var arr = outputs || [];
        var me = null;
        for (var i = 0; i < arr.length; i++) if (arr[i].name === name) me = arr[i];
        if (!me) return { x: Math.round(rawX), y: Math.round(rawY) };
        var md = dims(me);
        var x = Math.round(rawX);
        var y = Math.round(rawY);
        var tol = 110;
        for (var j = 0; j < arr.length; j++) {
            var ot = arr[j];
            if (ot.name === name) continue;
            var od = dims(ot);
            var ox = Number(ot.x) || 0;
            var oy = Number(ot.y) || 0;
            if (Math.abs(x - (ox + od.w)) < tol) x = ox + od.w;
            else if (Math.abs((x + md.w) - ox) < tol) x = ox - md.w;
            else if (Math.abs(x - ox) < tol) x = ox;

            if (Math.abs(y - oy) < tol) y = oy;
            else if (Math.abs((y + md.h) - (oy + od.h)) < tol) y = oy + od.h - md.h;
            else if (Math.abs(y - (oy + od.h)) < tol) y = oy + od.h;
            else if (Math.abs((y + md.h) - oy) < tol) y = oy - md.h;
        }
        return { x: x, y: y };
    }

    Rectangle {
        anchors.fill: parent
        radius: Theme.angular ? 0 : 18
        color: Theme.navA(Theme.dark ? 0.52 : 0.06)
        border.width: 1
        border.color: Theme.creamA(0.14)
        clip: true

        Repeater {
            model: plane.outputs || []
            delegate: Item {
                id: box
                required property var modelData
                required property int index
                readonly property var sz: plane.dims(modelData)
                readonly property bool isSel: modelData.name === plane.selected
                readonly property real baseX: (plane.width - (plane.bounds.spanW - 400) * plane.bounds.factor) / 2 + ((Number(modelData.x) || 0) - plane.bounds.minX) * plane.bounds.factor
                readonly property real baseY: (plane.height - (plane.bounds.spanH - 300) * plane.bounds.factor) / 2 + ((Number(modelData.y) || 0) - plane.bounds.minY) * plane.bounds.factor

                x: Math.round(drag.active ? dragX : baseX)
                y: Math.round(drag.active ? dragY : baseY)
                width: Math.max(88, Math.round(sz.w * plane.bounds.factor))
                height: Math.max(58, Math.round(sz.h * plane.bounds.factor))
                z: isSel || drag.active ? 10 : 1

                property real dragX: baseX
                property real dragY: baseY

                Rectangle {
                    anchors.fill: parent
                    radius: Theme.angular ? 0 : 12
                    color: box.modelData.enabled === false
                        ? Theme.creamA(0.05)
                        : box.isSel ? Theme.fade(Theme.red, Theme.dark ? 0.24 : 0.16) : Theme.panel
                    border.width: box.isSel ? 2 : 1
                    border.color: box.isSel ? Theme.red : Theme.creamA(0.28)
                    opacity: box.modelData.enabled === false ? 0.5 : 1.0

                    // Decorative top bar for the display
                    Rectangle {
                        visible: Theme.angular && box.isSel
                        width: parent.width; height: 3; color: Theme.red
                    }

                    Column {
                        anchors.centerIn: parent
                        width: parent.width - 12
                        spacing: 2
                        Text {
                            width: parent.width
                            horizontalAlignment: Text.AlignHCenter
                            elide: Text.ElideRight
                            text: {
                                var o = box.modelData;
                                var n = String(o.name || "");
                                var lbl = /^(eDP|LVDS|DSI)/i.test(n)
                                    ? qsTr("Built-in display")
                                    : (((o.brand || "") + " " + (o.model || "")).trim() || qsTr("External display"));
                                return (box.index + 1) + " · " + lbl + (o.primary ? " ★" : "");
                            }
                            color: Theme.white
                            font.family: Theme.ui
                            font.pixelSize: 12
                            font.weight: Font.DemiBold
                        }
                        Text {
                            width: parent.width
                            horizontalAlignment: Text.AlignHCenter
                            elide: Text.ElideRight
                            text: box.modelData.enabled === false ? qsTr("Off", "display") : (box.sz.rawW + "×" + box.sz.rawH + " · " + Math.round((box.modelData.scale || 1) * 100) + "%")
                            color: Theme.muted
                            font.family: Theme.ui
                            font.pixelSize: 11
                        }
                    }
                }

                MouseArea {
                    id: drag
                    anchors.fill: parent
                    cursorShape: pressed ? Qt.ClosedHandCursor : Qt.OpenHandCursor
                    property bool active: false
                    property real startX: 0
                    property real startY: 0
                    property real origX: 0
                    property real origY: 0
                    onPressed: ev => {
                        plane.picked(box.modelData.name);
                        active = true;
                        startX = ev.x;
                        startY = ev.y;
                        origX = box.baseX;
                        origY = box.baseY;
                        box.dragX = origX;
                        box.dragY = origY;
                    }
                    onPositionChanged: ev => {
                        if (!active) return;
                        box.dragX = Math.max(6, Math.min(plane.width - box.width - 6, box.dragX + (ev.x - startX)));
                        box.dragY = Math.max(6, Math.min(plane.height - box.height - 6, box.dragY + (ev.y - startY)));
                    }
                    onReleased: {
                        if (!active) return;
                        active = false;
                        var dx = box.dragX - origX;
                        var dy = box.dragY - origY;
                        if (Math.abs(dx) + Math.abs(dy) < 4) return;
                        var rawX = (Number(box.modelData.x) || 0) + dx / plane.bounds.factor;
                        var rawY = (Number(box.modelData.y) || 0) + dy / plane.bounds.factor;
                        var sn = plane.snap(box.modelData.name, rawX, rawY);
                        plane.moved(box.modelData.name, sn.x, sn.y);
                    }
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

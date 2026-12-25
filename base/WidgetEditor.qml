// Placing widgets: drag them, resize from the corner, and adjust them in their card. Below, the ones that can be added.
// They snap to the margin, the center, and other widgets' edges so they align without measuring. Everything saves only for this theme.
import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Wayland
import Nakar.Parts
import Nakar.Nacre

PanelWindow {
    id: root
    required property var nakar
    required property rect free                 // area left free by the bar and the dock
    readonly property var ws: nakar.widgets
    // The widgets are placed in the pixels of the theme's drawing (`design`); the cards of the editor stay at their size
    readonly property real k: nakar.theme.scaling(screen)
    readonly property var sel: ws.selected ? ws.find(ws.selected) : null
    property var catalog: []
    readonly property var addable: catalog.filter(c => !ws.uses.includes(c.use))
    function sheet(use) { return catalog.find(c => c.use === use) ?? null }
    visible: ws.editing
    color: "transparent"
    anchors { top: true; bottom: true; left: true; right: true }
    exclusionMode: ExclusionMode.Ignore
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.Exclusive
    onVisibleChanged: if (visible) { list.running = true; keys.forceActiveFocus() } else ws.selected = ""
    Process {
        id: list
        command: [root.nakar.bin, "desktop", "widgets", "list"]
        stdout: StdioCollector { onStreamFinished: try { root.catalog = JSON.parse(text).catalog } catch (e) { console.warn("Widgets: could not read the catalog") } }
    }
    function nudge(dx, dy) { if (!sel) return; const w = place.width, h = place.height, p = ws.spot(sel, w, h); ws.put(sel.use, ws.anchor(sel, p.x + dx, p.y + dy, w, h)) }
    function hide(use) { ws.selected = ""; ws.put(use, {enabled: false}) }
    Item {
        id: keys
        focus: true
        Keys.onPressed: e => {
            const by = e.modifiers & Qt.ShiftModifier ? 1 : 8
            if (e.key === Qt.Key_Escape || e.key === Qt.Key_Return) { if (root.ws.selected && e.key === Qt.Key_Escape) root.ws.selected = ""; else root.ws.editing = false }
            else if (e.key === Qt.Key_Left) root.nudge(-by, 0); else if (e.key === Qt.Key_Right) root.nudge(by, 0)
            else if (e.key === Qt.Key_Up) root.nudge(0, -by); else if (e.key === Qt.Key_Down) root.nudge(0, by)
            else if (e.key === Qt.Key_Delete && root.sel) root.hide(root.sel.use); else return
            e.accepted = true
        }
    }
    Rectangle { anchors.fill: parent; color: "#000000"; opacity: .28 }
    MouseArea { anchors.fill: parent; onClicked: { root.ws.selected = ""; keys.forceActiveFocus() } }

    Item {
        id: place
        x: root.free.x; y: root.free.y; width: root.free.width / root.k; height: root.free.height / root.k
        transform: Scale { xScale: root.k; yScale: root.k }
        // guides: the line it snapped to
        Rectangle { id: guideX; property real at: -1; visible: at >= 0; x: at; width: 1; height: parent.height; color: Theme.red }
        Rectangle { id: guideY; property real at: -1; visible: at >= 0; y: at; height: 1; width: parent.width; color: Theme.red }
        // Snaps to 24 from the edge, the center, and the edges of other widgets. Returns the new position and the guide line.
        function snap(use, at, size, whole, axis) {
            const lines = [[24, 0], [whole / 2, .5], [whole - 24, 1]]
            for (const w of root.ws.list) if (w.use !== use) { const p = root.ws.spot(w, width, height), a = axis === "x" ? p.x : p.y, s = axis === "x" ? w.width : w.height; lines.push([a, 0], [a + s, 1], [a + s + 16, 0], [a - 16, 1]) }
            let best = null
            for (const [l, f] of lines) { const d = Math.abs(at + size * f - l); if (d <= 8 && (!best || d < best.d)) best = {d: d, at: Math.round(l - size * f), line: l} }
            return best ?? {at: Math.round(at), line: -1}
        }
        Repeater {
            model: root.ws.uses
            Item {
                id: box
                required property string modelData
                readonly property var p: root.ws.find(modelData) ?? ({width: 0, height: 0})
                readonly property var at: root.ws.spot(p, place.width, place.height)
                readonly property bool on: root.ws.selected === modelData
                x: at.x; y: at.y; width: p.width; height: p.height; z: on ? 1 : 0
                Rectangle {
                    anchors { fill: parent; margins: -4 }
                    color: Theme.fade(Theme.red, grab.containsMouse || box.on ? .10 : 0); radius: root.nakar.theme.radius + 4
                    border { width: box.on ? 2 : 1; color: box.on ? Theme.red : Theme.fade("#ffffff", grab.containsMouse ? .9 : .5) }
                }
                Rectangle {
                    visible: !root.ws.up[box.modelData]; anchors.fill: parent; color: Theme.panel; radius: 12
                    Say { anchors.centerIn: parent; width: parent.width - 24; horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap; quiet: true; text: qsTr("Can't open") }
                }
                MouseArea {
                    id: grab
                    property point from
                    property bool moved: false
                    anchors.fill: parent; hoverEnabled: true; cursorShape: pressed ? Qt.ClosedHandCursor : Qt.OpenHandCursor
                    onPressed: m => { from = Qt.point(m.x, m.y); moved = false; root.ws.selected = box.modelData; keys.forceActiveFocus() }
                    onPositionChanged: m => {
                        if (!pressed) return
                        const q = mapToItem(place, m.x, m.y)
                        if (!moved && Math.abs(m.x - from.x) + Math.abs(m.y - from.y) < 5) return
                        moved = true
                        const free = m.modifiers & Qt.AltModifier
                        let x = Math.max(0, Math.min(place.width - box.width, q.x - from.x)), y = Math.max(0, Math.min(place.height - box.height, q.y - from.y))
                        const sx = free ? {at: Math.round(x), line: -1} : place.snap(box.modelData, x, box.width, place.width, "x"), sy = free ? {at: Math.round(y), line: -1} : place.snap(box.modelData, y, box.height, place.height, "y")
                        guideX.at = sx.line; guideY.at = sy.line
                        root.ws.preview(box.modelData, root.ws.anchor(box.p, sx.at, sy.at, place.width, place.height))
                    }
                    onReleased: { guideX.at = guideY.at = -1; if (moved) root.ws.put(box.modelData, {x: box.p.x, y: box.p.y, dx: box.p.dx, dy: box.p.dy}) }
                }
                Rectangle {
                    x: parent.width - 8; y: parent.height - 8; width: 16; height: 16; radius: 8
                    visible: box.on || grab.containsMouse || stretch.containsMouse
                    color: Theme.red; border { width: 2; color: "#ffffff" }
                    MouseArea {
                        id: stretch
                        anchors { fill: parent; margins: -6 } hoverEnabled: true; cursorShape: Qt.SizeFDiagCursor
                        onPressed: root.ws.selected = box.modelData
                        onPositionChanged: m => {
                            if (!pressed) return
                            const q = mapToItem(place, m.x, m.y), a = box.at
                            const w = Math.round(Math.max(80, Math.min(1600, place.width - a.x, q.x - a.x)) / 8) * 8, h = Math.round(Math.max(40, Math.min(900, place.height - a.y, q.y - a.y)) / 8) * 8
                            const size = {width: w, height: h}
                            root.ws.preview(box.modelData, Object.assign(size, root.ws.anchor(Object.assign({}, box.p, size), a.x, a.y, place.width, place.height)))
                        }
                        onReleased: root.ws.put(box.modelData, {width: box.p.width, height: box.p.height, x: box.p.x, y: box.p.y, dx: box.p.dx, dy: box.p.dy})
                    }
                }
            }
        }
    }
    Item {
        id: desk
        x: root.free.x; y: root.free.y; width: root.free.width; height: root.free.height
        // the selected widget's card, on whichever side fits
        Rectangle {
            id: card
            readonly property var at: { const p = root.sel ? root.ws.spot(root.sel, place.width, place.height) : {x: 0, y: 0}; return {x: p.x * root.k, y: p.y * root.k, end: (p.x + (root.sel?.width ?? 0)) * root.k} }
            readonly property var info: root.sheet(root.ws.selected)
            visible: !!root.sel
            width: 360; height: Math.min(desk.height - 32, body.implicitHeight + 24); radius: 20
            color: Theme.panel; border { width: 1; color: Theme.edge }
            x: !root.sel ? 0 : at.end + 16 + width <= desk.width - 16 ? at.end + 16 : at.x - 16 - width >= 16 ? at.x - 16 - width : Math.max(16, Math.min(desk.width - width - 16, at.x))
            y: Math.max(16, Math.min(desk.height - height - 16, at.y))
            MouseArea { anchors.fill: parent }
            Flickable {
                anchors { fill: parent; margins: 12 } contentHeight: body.implicitHeight; interactive: contentHeight > height; clip: interactive
                Column {
                    id: body
                    width: parent.width
                    Item {
                        width: parent.width; height: 40
                        Say { x: 10; anchors.verticalCenter: parent.verticalCenter; width: parent.width - 60; title: true; size: 17; text: card.info?.name ?? root.ws.selected }
                        RoundButton { anchors { right: parent.right; rightMargin: 4; verticalCenter: parent.verticalCenter } size: 32; icon: "close"; onClicked: root.ws.selected = "" }
                    }
                    WidgetOptions { id: opts; width: parent.width; schema: card.info?.options ?? []; values: root.sel?.options ?? ({}); onChanged: v => root.ws.put(root.ws.selected, {options: v}) }
                    Toggle { text: qsTr("Above windows"); on: root.sel?.above === true; onToggled: root.ws.put(root.ws.selected, {above: !on}) }
                    Item {
                        width: parent.width; height: 48
                        RoundButton { x: 10; anchors.verticalCenter: parent.verticalCenter; size: 32; soft: true; icon: "eye"; label: qsTr("Hide"); onClicked: root.hide(root.ws.selected) }
                    }
                }
            }
        }
        // below, the ones that can be added
        Rectangle {
            anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 16 }
            width: Math.min(desk.width - 32, tray.implicitWidth + 32); height: 64; radius: 24
            color: Theme.panel; border { width: 1; color: Theme.edge }
            MouseArea { anchors.fill: parent }
            Row {
                id: tray
                anchors.centerIn: parent; spacing: 8
                Say { anchors.verticalCenter: parent.verticalCenter; quiet: true; text: root.addable.length ? qsTr("Add") : qsTr("They are all in place") }
                Flickable {
                    width: Math.min(more.implicitWidth, desk.width - 280); height: 36; contentWidth: more.implicitWidth; clip: contentWidth > width; boundsBehavior: Flickable.StopAtBounds
                    Row {
                        id: more
                        spacing: 8
                        Repeater { model: root.addable; RoundButton { required property var modelData; size: 36; soft: true; icon: modelData.icon; label: modelData.owner && modelData.owner !== root.ws.theme ? modelData.name + " · " + modelData.ownerName : modelData.name; onClicked: { root.ws.put(modelData.use, {enabled: true, x: "center", y: "center", dx: 0, dy: 0, width: modelData.width, height: modelData.height}); root.ws.selected = modelData.use } } }
                    }
                }
                RoundButton { size: 36; filled: true; icon: "check"; label: qsTr("Done"); onClicked: root.ws.editing = false }
            }
        }
    }
}

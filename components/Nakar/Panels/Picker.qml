// The screenshot and recording picker, over the picture of the screen: an area, a window, all of it, a shape drawn by hand or the text there is.
// Letting go of the mouse takes it, as in Windows. With Ctrl held, with the keys, for a video or if the person prefers it, the area stays to be corrected
// first, with its own buttons beside it. The bar is above, and steps aside while something is being marked. A theme changes how it looks with `frame` (the veil and the outline) and `lens` (the magnifier).
import QtQuick
import QtQuick.Shapes
import Quickshell
import Nakar.Parts
import Nakar.Nacre

Item {
    id: root
    required property var nakar
    readonly property var cap: nakar.captureApi
    readonly property var c: nakar.theme.colors
    readonly property string screenName: root.QsWindow.window?.screen?.name ?? ""
    readonly property real screenScale: root.cap.frozenScale || root.QsWindow.window?.devicePixelRatio || 1

    // Selection in logical screen coordinates
    property real selX: 0
    property real selY: 0
    property real selW: 0
    property real selH: 0
    readonly property bool hasSel: selW >= 4 && selH >= 4

    property Component frame: null          // instead of the plain veil and outline: fills the screen and reads `cut`, `marked`, `resizable`, `tone`
    property Component lens: null           // instead of the square magnifier: 124×124, reads `shot`, `curX`, `curY`
    readonly property Image shot: frozenImg
    readonly property color tone: cap.video ? "#e5484d" : c.accent
    // What is lit, in points of the screen; the whole of it in "screen" mode
    readonly property bool marked: cap.target === "screen" || hasCutout
    readonly property bool boxed: cap.target === "zone" || cap.target === "text"
    readonly property bool resizable: boxed && hasSel
    property bool keep: false               // this area waits to be confirmed
    readonly property bool settled: resizable && dragKind === "" && keep
    property var trail: []                  // the line drawn by hand, [x, y]…
    readonly property rect cut: cap.target === "screen" ? Qt.rect(0, 0, width, height) : hasCutout ? Qt.rect(maskX, maskY, maskW, maskH) : Qt.rect(0, 0, 0, 0)

    // Current cursor position (for magnifier and window mode)
    property real curX: width / 2
    property real curY: height / 2
    property bool cursorMoved: false
    property string dragKind: ""         // new | move | nw | ne | sw | se | n | s | w | e
    property real anchorX: 0
    property real anchorY: 0
    property real origX: 0
    property real origY: 0
    property real origW: 0
    property real origH: 0

    // Window under the cursor in "window" mode. KWin counts from the first screen; here, from the corner of this one
    readonly property point corner: Qt.point(root.QsWindow.window?.screen?.x ?? 0, root.QsWindow.window?.screen?.y ?? 0)
    readonly property rect hoveredBox: { const g = hoveredWin?.geometry; if (!g) return Qt.rect(0, 0, 0, 0)
        const x = Math.max(0, g.x - corner.x), y = Math.max(0, g.y - corner.y); return Qt.rect(x, y, Math.min(width, g.x - corner.x + g.width) - x, Math.min(height, g.y - corner.y + g.height) - y) }
    readonly property var hoveredWin: {
        if (cap.target !== "window") return null
        for (const w of nakar.windows.mru) {
            if (w.minimized || !w.geometry) continue
            const g = w.geometry, x = curX + corner.x, y = curY + corner.y
            if (x >= g.x && x <= g.x + g.width && y >= g.y && y <= g.y + g.height) return w
        }
        return null
    }

    onVisibleChanged: if (visible) resetState()
    Component.onCompleted: resetState()

    function resetState() {
        clear()
        bar.waiting = false
        cursorMoved = false
        forceActiveFocus()
    }

    function clear() { selX = 0; selY = 0; selW = 0; selH = 0; dragKind = ""; keep = false; trail = [] }
    // From the bar or a number key. All of the screen has nothing to mark: a photo is taken at once
    function choose(what) {
        clear()
        cap.aim(what)
        if (what === "screen" && !cap.video) cap.commitScreen(screenName)
    }

    // Where to put something of this size beside what is marked, without leaving the screen: on the side asked for, on the other one and, if it reaches
    // both edges, inside. `lined`: "left", "right" or "center" of what is marked
    function beside(w, h, first, lined) {
        const edge = 16, gap = 12, b = cut
        const x = lined === "center" ? b.x + b.width / 2 - w / 2 : lined === "right" ? b.x + b.width - w : b.x
        const over = b.y - gap - h, under = b.y + b.height + gap
        const fits = {above: over >= edge, below: under + h <= height - edge}
        const other = first === "above" ? "below" : "above"
        const y = fits[first] ? (first === "above" ? over : under) : fits[other] ? (other === "above" ? over : under)
            : first === "above" ? Math.max(edge, b.y + gap) : Math.min(height - edge, b.y + b.height - gap) - h
        return Qt.point(Math.round(Math.max(edge, Math.min(width - w - edge, x))), Math.round(y))
    }

    function applyLastZone() {
        const z = cap.lastZone
        if (!z || !(z.w > 2 && z.h > 2)) return
        cap.aim("zone")
        selX = Math.max(0, Math.min(width - 4, z.x))
        selY = Math.max(0, Math.min(height - 4, z.y))
        selW = Math.max(4, Math.min(width - selX, z.w))
        selH = Math.max(4, Math.min(height - selY, z.h))
        keep = true
    }

    function confirm(then) {
        if (cap.target === "screen") {
            cap.commitScreen(screenName)
        } else if (cap.target === "window") {
            cap.commitWindow(hoveredWin ? hoveredWin.uuid : "")
        } else if (hasSel) {
            cap.commitZone(selX, selY, selW, selH, screenName, screenScale, then ?? "", cap.target === "free" ? trail : null)
        } else if (cap.video) {
            cap.commitScreen(screenName)
        }
    }

    function nudge(dx, dy, resize) {
        if (!boxed) { clear(); cap.aim("zone") }
        keep = true
        if (!hasSel) {
            selX = Math.round(width * 0.25)
            selY = Math.round(height * 0.25)
            selW = Math.round(width * 0.5)
            selH = Math.round(height * 0.5)
            return
        }
        if (resize) {
            selW = Math.max(8, Math.min(width - selX, selW + dx))
            selH = Math.max(8, Math.min(height - selY, selH + dy))
        } else {
            selX = Math.max(0, Math.min(width - selW, selX + dx))
            selY = Math.max(0, Math.min(height - selH, selY + dy))
        }
    }

    focus: true
    Keys.onPressed: e => {
        const step = (e.modifiers & Qt.ShiftModifier) ? 10 : 1
        const resize = !!(e.modifiers & Qt.AltModifier)
        if (e.key === Qt.Key_Escape) { cap.cancel(); e.accepted = true }
        else if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter || e.key === Qt.Key_Space) { confirm(); e.accepted = true }
        else if (e.key === Qt.Key_Left) { nudge(-step, 0, resize); e.accepted = true }
        else if (e.key === Qt.Key_Right) { nudge(step, 0, resize); e.accepted = true }
        else if (e.key === Qt.Key_Up) { nudge(0, -step, resize); e.accepted = true }
        else if (e.key === Qt.Key_Down) { nudge(0, step, resize); e.accepted = true }
        else if (e.key === Qt.Key_R) { applyLastZone(); e.accepted = true }
        else if (e.key === Qt.Key_D) { if (!cap.video) bar.waiting = !bar.waiting; e.accepted = true }
        else if (e.key === Qt.Key_1) { choose("zone"); e.accepted = true }
        else if (e.key === Qt.Key_2) { choose("window"); e.accepted = true }
        else if (e.key === Qt.Key_3) { choose("screen"); e.accepted = true }
        else if (e.key === Qt.Key_4) { clear(); cap.aim(cap.target, !cap.video); e.accepted = true }
        else if (e.key === Qt.Key_5 && !cap.video) { choose("free"); e.accepted = true }
        else if (e.key === Qt.Key_6 && !cap.video) { choose("text"); e.accepted = true }
    }

    // ── frozen screen ──
    Image {
        id: frozenImg
        anchors.fill: parent
        source: root.cap.frozenPath ? ("file://" + root.cap.frozenPath) : ""
        fillMode: Image.Stretch
        cache: false
        smooth: false
    }

    // ── dimming around the selected area or window ──
    readonly property real maskX: cap.target === "window" && hoveredWin ? hoveredBox.x : hasSel ? selX : 0
    readonly property real maskY: cap.target === "window" && hoveredWin ? hoveredBox.y : hasSel ? selY : 0
    readonly property real maskW: cap.target === "window" && hoveredWin ? hoveredBox.width : hasSel ? selW : 0
    readonly property real maskH: cap.target === "window" && hoveredWin ? hoveredBox.height : hasSel ? selH : 0
    readonly property bool hasCutout: cap.target !== "screen" && cap.target !== "free" && maskW >= 4 && maskH >= 4

    Loader { anchors.fill: parent; sourceComponent: root.frame ?? plain }
    Component {
        id: plain
        Item {
            Rectangle { visible: !root.hasCutout && root.cap.target !== "screen"; anchors.fill: parent; color: Qt.rgba(0, 0, 0, 0.42) }
            Rectangle { visible: root.hasCutout; x: 0; y: 0; width: parent.width; height: Math.max(0, root.maskY); color: Qt.rgba(0, 0, 0, 0.48) }
            Rectangle { visible: root.hasCutout; x: 0; y: root.maskY + root.maskH; width: parent.width; height: Math.max(0, parent.height - y); color: Qt.rgba(0, 0, 0, 0.48) }
            Rectangle { visible: root.hasCutout; x: 0; y: root.maskY; width: Math.max(0, root.maskX); height: root.maskH; color: Qt.rgba(0, 0, 0, 0.48) }
            Rectangle { visible: root.hasCutout; x: root.maskX + root.maskW; y: root.maskY; width: Math.max(0, parent.width - x); height: root.maskH; color: Qt.rgba(0, 0, 0, 0.48) }

            // Full-screen border when mode === "screen"
            Rectangle {
                visible: root.cap.target === "screen"
                anchors.fill: parent
                color: "transparent"
                border { width: 4; color: root.tone }
            }

            // Frame of the highlighted area or window
            Rectangle {
                visible: root.hasCutout
                x: root.maskX; y: root.maskY; width: root.maskW; height: root.maskH
                color: "transparent"
                border { width: 2; color: root.tone }

                // Handles on the 4 corners for zone/record
                Repeater {
                    model: root.resizable
                        ? [[0, 0], [1, 0], [0, 1], [1, 1]] : []
                    Rectangle {
                        required property var modelData
                        x: modelData[0] * parent.width - 5
                        y: modelData[1] * parent.height - 5
                        width: 10; height: 10; radius: 5
                        color: "#ffffff"
                        border { width: 2; color: root.tone }
                    }
                }
            }
        }
    }

    // ── the line drawn by hand ──
    Shape {
        visible: root.cap.target === "free" && root.trail.length > 1
        anchors.fill: parent
        preferredRendererType: Shape.CurveRenderer
        ShapePath {
            strokeColor: root.tone; strokeWidth: 2.5; fillColor: Qt.alpha("#ffffff", .16)
            capStyle: ShapePath.RoundCap; joinStyle: ShapePath.RoundJoin
            PathPolyline { path: root.trail.map(p => Qt.point(p[0], p[1])) }
        }
    }

    // ── how big it is, or which window; a red dot if it will be a video. Once an area is settled, its buttons say it ──
    Rectangle {
        id: size
        visible: root.hasCutout && !root.settled
        readonly property string label: root.cap.target === "window" && root.hoveredWin
            ? (root.hoveredWin.title || root.hoveredWin.app) + " · " + Math.round(root.maskW) + " × " + Math.round(root.maskH)
            : Math.round(root.maskW) + " × " + Math.round(root.maskH) + " px"
        // Away from the pointer, which carries the magnifier
        readonly property point spot: root.beside(width, height, "above", root.dragKind === "new" && root.curX < root.anchorX ? "right" : "left")
        readonly property bool under: bar.shown && spot.y < bar.y + bar.height + 12 && spot.x < bar.x + bar.width + 12 && spot.x + width > bar.x - 12
        x: spot.x; y: under ? bar.y + bar.height + 12 : spot.y
        width: sizeRow.width + 24; height: 32; radius: Math.min(16, root.nakar.theme.radius)
        color: Qt.alpha(root.c.surface, 0.94)
        border { width: 1; color: Qt.alpha(root.c.text, 0.16) }
        Row {
            id: sizeRow
            anchors.centerIn: parent; spacing: 8
            Rectangle { visible: root.cap.video; anchors.verticalCenter: parent.verticalCenter; width: 8; height: 8; radius: 4; color: "#e5484d" }
            Say { anchors.verticalCenter: parent.verticalCenter; width: Math.min(implicitWidth, root.width - 96); size: 13; strong: 640; text: size.label }
        }
    }

    // ── mouse interaction ──
    MouseArea {
        id: canvasArea
        anchors.fill: parent
        hoverEnabled: true
        readonly property string over: !root.boxed ? "" : root.dragKind || hitHandle(root.curX, root.curY)
        cursorShape: root.cap.target === "free" ? Qt.CrossCursor : !root.boxed ? Qt.PointingHandCursor
            : over === "nw" || over === "se" ? Qt.SizeFDiagCursor : over === "ne" || over === "sw" ? Qt.SizeBDiagCursor
            : over === "n" || over === "s" ? Qt.SizeVerCursor : over === "w" || over === "e" ? Qt.SizeHorCursor
            : over === "move" ? Qt.SizeAllCursor : Qt.CrossCursor

        function hitHandle(mx, my) {
            if (!root.hasSel) return "new"
            const tol = 12
            const nearL = Math.abs(mx - root.selX) <= tol
            const nearR = Math.abs(mx - (root.selX + root.selW)) <= tol
            const nearT = Math.abs(my - root.selY) <= tol
            const nearB = Math.abs(my - (root.selY + root.selH)) <= tol
            if (nearL && nearT) return "nw"
            if (nearR && nearT) return "ne"
            if (nearL && nearB) return "sw"
            if (nearR && nearB) return "se"
            const across = mx > root.selX && mx < root.selX + root.selW, along = my > root.selY && my < root.selY + root.selH
            if (nearT && across) return "n"
            if (nearB && across) return "s"
            if (nearL && along) return "w"
            if (nearR && along) return "e"
            if (mx >= root.selX && mx <= root.selX + root.selW && my >= root.selY && my <= root.selY + root.selH) return "move"
            return "new"
        }

        onPressed: e => {
            root.forceActiveFocus()
            root.curX = e.x; root.curY = e.y; root.cursorMoved = true
            if (root.cap.target === "screen") {
                root.cap.commitScreen(root.screenName)
                return
            }
            if (root.cap.target === "window") {
                root.cap.commitWindow(root.hoveredWin ? root.hoveredWin.uuid : "")
                return
            }
            bar.waiting = false
            if (root.cap.target === "free") { root.dragKind = "free"; root.trail = [[e.x, e.y]]; return }
            root.dragKind = hitHandle(e.x, e.y)
            root.anchorX = e.x; root.anchorY = e.y
            root.origX = root.selX; root.origY = root.selY
            root.origW = root.selW; root.origH = root.selH
            if (root.dragKind === "new") {
                root.selX = e.x; root.selY = e.y; root.selW = 0; root.selH = 0
            }
        }
        onPositionChanged: e => {
            root.curX = e.x; root.curY = e.y; root.cursorMoved = true
            if (!pressed || !root.dragKind) return
            if (root.dragKind === "free") {
                const last = root.trail[root.trail.length - 1], px = Math.max(0, Math.min(root.width, e.x)), py = Math.max(0, Math.min(root.height, e.y))
                if (Math.hypot(px - last[0], py - last[1]) >= 3) root.trail = root.trail.concat([[px, py]])
                return
            }
            const dx = e.x - root.anchorX, dy = e.y - root.anchorY
            if (root.dragKind === "new") {
                const ex = Math.max(0, Math.min(root.width, e.x)), ey = Math.max(0, Math.min(root.height, e.y))      // the pointer can leave the screen
                root.selX = Math.min(root.anchorX, ex)
                root.selY = Math.min(root.anchorY, ey)
                root.selW = Math.abs(ex - root.anchorX)
                root.selH = Math.abs(ey - root.anchorY)
            } else if (root.dragKind === "move") {
                root.selX = Math.max(0, Math.min(root.width - root.origW, root.origX + dx))
                root.selY = Math.max(0, Math.min(root.height - root.origH, root.origY + dy))
            } else {
                // Each letter moves its side; the opposite one stays
                const k = root.dragKind
                if (k.includes("w")) { const nx = Math.max(0, Math.min(root.origX + root.origW - 8, root.origX + dx)); root.selW = root.origX + root.origW - nx; root.selX = nx }
                if (k.includes("n")) { const ny = Math.max(0, Math.min(root.origY + root.origH - 8, root.origY + dy)); root.selH = root.origY + root.origH - ny; root.selY = ny }
                if (k.includes("e")) root.selW = Math.max(8, Math.min(root.width - root.origX, root.origW + dx))
                if (k.includes("s")) root.selH = Math.max(8, Math.min(root.height - root.origY, root.origH + dy))
            }
        }
        onReleased: e => {
            const kind = root.dragKind
            root.dragKind = ""
            if (kind === "free") {
                const xs = root.trail.map(p => p[0]), ys = root.trail.map(p => p[1]), x = Math.min(...xs), y = Math.min(...ys)
                root.selX = x; root.selY = y; root.selW = Math.max(...xs) - x; root.selH = Math.max(...ys) - y
                const space = root.trail.reduce((s, p, i, all) => { const q = all[(i + 1) % all.length]; return s + p[0] * q[1] - q[0] * p[1] }, 0) / 2
                if (root.hasSel && Math.abs(space) > 60) root.confirm(); else root.clear()          // a line that closes nothing is not a shape
            } else if (kind === "new") {
                if (!root.hasSel) return root.clear()
                root.keep = root.cap.video || root.cap.careful || !!(e.modifiers & Qt.ControlModifier)
                if (!root.keep) root.confirm()
            }
        }
        onCanceled: root.clear()
        onDoubleClicked: if (root.hasSel) root.confirm()
    }

    // ── 5× magnifier around the cursor ──
    Item {
        id: loupe
        visible: root.cursorMoved && root.cap.area && root.frozenImgReady && (!root.settled || root.dragKind !== "") && !(bar.shown && bar.hot)
        readonly property real zoom: 5
        readonly property real sz: 124
        width: sz; height: sz
        x: root.curX + 24 + sz < root.width ? root.curX + 24 : root.curX - sz - 24
        y: root.curY + 24 + sz < root.height ? root.curY + 24 : root.curY - sz - 24

        Loader { anchors.fill: parent; sourceComponent: root.lens }
        // Outer shadow to separate the magnifier over dark or light backgrounds
        Rectangle {
            visible: !root.lens
            anchors { fill: parent; margins: -3 }
            radius: 17
            color: Qt.rgba(0, 0, 0, 0.45)
        }
        Rectangle {
            visible: !root.lens
            anchors.fill: parent
            radius: 14
            clip: true
            color: "#111111"
            Image {
                source: frozenImg.source
                cache: false; smooth: false
                width: root.width * loupe.zoom
                height: root.height * loupe.zoom
                x: loupe.sz / 2 - root.curX * loupe.zoom
                y: loupe.sz / 2 - root.curY * loupe.zoom
            }
            // Center crosshair
            Rectangle { anchors.centerIn: parent; width: loupe.sz; height: 1; color: Qt.rgba(1, 0.35, 0.3, 0.85) }
            Rectangle { anchors.centerIn: parent; width: 1; height: loupe.sz; color: Qt.rgba(1, 0.35, 0.3, 0.85) }
            Rectangle { anchors.centerIn: parent; width: 8; height: 8; color: "transparent"; border { width: 1.5; color: "#ffffff" } }
        }
        // Border over the magnified image
        Rectangle {
            visible: !root.lens
            anchors.fill: parent
            radius: 14
            color: "transparent"
            border { width: 2.5; color: "#ffffff" }
        }
        Rectangle {
            anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: root.lens ? 16 : 6 }
            width: coordTxt.implicitWidth + 12; height: 18; radius: 9
            color: Qt.rgba(0, 0, 0, 0.82)
            Say { id: coordTxt; anchors.centerIn: parent; size: 10; strong: 640; color: "#ffffff"; text: Math.round(root.curX) + ", " + Math.round(root.curY) }
        }
    }
    readonly property bool frozenImgReady: frozenImg.status === Image.Ready

    component Pill: Rectangle {
        default property alias pieces: line.data
        readonly property real natural: line.implicitWidth + 16
        width: Math.min(root.width - 32, natural); height: 52; radius: 26
        color: Qt.alpha(root.c.surface, 0.94)
        border { width: 1; color: Qt.alpha(root.c.text, 0.16) }
        MouseArea { anchors.fill: parent }
        Row { id: line; anchors.centerIn: parent; spacing: 4 }
    }
    component Mark: Item { width: 9; height: 36; Rectangle { anchors.centerIn: parent; width: 1; height: 24; color: Qt.alpha(root.c.text, 0.16) } }

    // ── what to capture: above, out of the way while something is being marked ──
    Pill {
        id: bar
        readonly property bool shown: root.dragKind === "" && !root.settled
        readonly property bool hot: over.hovered
        readonly property bool worded: root.width >= 1200
        property bool waiting: false        // choosing how long to wait
        x: Math.round((parent.width - width) / 2); y: 16
        opacity: shown ? 1 : 0; visible: opacity > 0; enabled: shown
        Behavior on opacity { enabled: !Theme.plain; NumberAnimation { duration: 120 } }
        HoverHandler { id: over }

        Repeater {
            model: [[false, "shot", qsTr("Photo")], [true, "video", qsTr("Video", "recording")]]
            RoundButton {
                required property var modelData
                size: 36; soft: on
                on: root.cap.video === modelData[0]
                icon: modelData[1]; tip: modelData[2]
                onClicked: { root.clear(); bar.waiting = false; root.cap.aim(root.cap.target, modelData[0]) }
            }
        }
        Mark {}
        Repeater {
            model: [["zone", "crop", qsTr("Region")], ["window", "window", qsTr("Window")], ["screen", "desktop", qsTr("Screen", "capture")]]
                .concat(root.cap.video ? [] : [["free", "lasso", qsTr("Freeform", "capture")], ["text", "type", qsTr("Text")]])
            RoundButton {
                required property var modelData
                size: 36; soft: on
                on: root.cap.target === modelData[0]
                icon: modelData[1]
                label: bar.worded ? modelData[2] : ""
                tip: modelData[0] === "text" ? qsTr("Copy the text of an area") : bar.worded ? "" : modelData[2]
                onClicked: root.choose(modelData[0])
            }
        }
        Mark {}
        RoundButton { visible: !root.cap.video; size: 36; soft: on; on: bar.waiting; icon: "timer"; tip: qsTr("Wait before capturing (D)"); onClicked: bar.waiting = !bar.waiting }
        Repeater {
            model: bar.waiting && !root.cap.video ? [3, 5, 10] : []
            RoundButton { required property int modelData; size: 36; soft: true; label: qsTr("%1 s").arg(modelData); onClicked: root.cap.later(modelData) }
        }
        RoundButton { visible: root.cap.lastZone !== null && root.cap.target === "zone"; size: 36; icon: "refresh"; tip: qsTr("Repeat last area (R)"); onClicked: root.applyLastZone() }
        RoundButton { visible: !root.cap.video; size: 36; icon: "eyedropper"; tip: qsTr("Copy a color"); onClicked: { root.cap.cancel(); root.cap.pickColor() } }
        RoundButton { visible: !root.cap.video; size: 36; soft: on; on: root.cap.careful; icon: "sliders"; tip: qsTr("Adjust the area before capturing (Ctrl)"); onClicked: root.cap.prefer({careful: !root.cap.careful}) }
        RoundButton {
            visible: root.cap.target === "screen"
            size: 36; filled: true
            icon: root.cap.video ? "play" : "check"
            label: root.cap.video ? qsTr("Record") : qsTr("Capture")
            onClicked: root.confirm()
        }
        Mark {}
        RoundButton { size: 36; icon: "close"; tip: qsTr("Cancel (Esc)"); onClicked: root.cap.cancel() }
    }

    // ── what to do with the area, beside it ──
    Pill {
        id: acts
        readonly property point spot: root.beside(width, height, "below", "center")
        x: spot.x; y: spot.y
        visible: root.settled
        Say { anchors.verticalCenter: parent.verticalCenter; leftPadding: 12; rightPadding: 8; size: 13; strong: 640; font.features: {"tnum": 1}; text: Math.round(root.selW) + " × " + Math.round(root.selH) }
        RoundButton {
            visible: root.cap.video
            size: 36; soft: true; on: root.cap.recordAudio
            icon: root.cap.recordAudio ? "speaker" : "mute"; tip: root.cap.recordAudio ? qsTr("With audio") : qsTr("No audio")
            onClicked: root.cap.recordAudio = !root.cap.recordAudio
        }
        RoundButton {
            visible: root.cap.video && root.cap.micReady
            size: 36; soft: true; on: root.cap.recordMic
            icon: "mic"; tip: root.cap.recordMic ? qsTr("With microphone") : qsTr("No microphone")
            onClicked: root.cap.recordMic = !root.cap.recordMic
        }
        RoundButton { visible: root.cap.target === "zone" && !root.cap.video; size: 36; soft: true; icon: "pencil"; tip: qsTr("Annotate"); onClicked: root.confirm("annotate") }
        RoundButton { visible: root.cap.target === "zone" && !root.cap.video; size: 36; soft: true; icon: "type"; tip: qsTr("Copy text"); onClicked: root.confirm("read") }
        RoundButton { size: 36; soft: true; icon: "close"; tip: qsTr("Choose again"); onClicked: root.clear() }
        RoundButton {
            size: 36; filled: true
            icon: root.cap.video ? "play" : root.cap.target === "text" ? "copy" : "check"
            label: root.cap.video ? qsTr("Record") : root.cap.target === "text" ? qsTr("Copy text") : qsTr("Capture")
            onClicked: root.confirm()
        }
    }
}

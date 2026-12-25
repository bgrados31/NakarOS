// The screenshot and recording picker, over the picture of the screen: area, window, or screen, with dimensions, magnifier, keyboard nudge,
// repeat last area, and delay. A theme changes how it looks with `frame` (the veil and the outline) and `lens` (the magnifier).
import QtQuick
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
    readonly property bool resizable: cap.target === "zone" && hasSel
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

    // Window under the cursor in "window" mode
    readonly property var hoveredWin: {
        if (cap.target !== "window") return null
        for (const w of nakar.windows.mru) {
            if (w.minimized || !w.geometry) continue
            const g = w.geometry
            if (curX >= g.x && curX <= g.x + g.width && curY >= g.y && curY <= g.y + g.height) return w
        }
        return null
    }

    onVisibleChanged: if (visible) resetState()
    Component.onCompleted: resetState()

    function resetState() {
        selX = 0; selY = 0; selW = 0; selH = 0
        dragKind = ""
        cursorMoved = false
        forceActiveFocus()
    }

    function applyLastZone() {
        const z = cap.lastZone
        if (!z || !(z.w > 2 && z.h > 2)) return
        cap.aim("zone")
        selX = Math.max(0, Math.min(width - 4, z.x))
        selY = Math.max(0, Math.min(height - 4, z.y))
        selW = Math.max(4, Math.min(width - selX, z.w))
        selH = Math.max(4, Math.min(height - selY, z.h))
    }

    function confirm() {
        if (cap.target === "screen") {
            cap.commitScreen(screenName)
        } else if (cap.target === "window") {
            cap.commitWindow(hoveredWin ? hoveredWin.uuid : "")
        } else if (hasSel) {
            cap.commitZone(selX, selY, selW, selH, screenName, screenScale)
        } else if (cap.video) {
            cap.commitScreen(screenName)
        }
    }

    function nudge(dx, dy, resize) {
        if (cap.target !== "zone") cap.aim("zone")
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
        else if (e.key === Qt.Key_D) { cap.cycleDelay(); e.accepted = true }
        else if (e.key === Qt.Key_1) { cap.aim("zone"); e.accepted = true }
        else if (e.key === Qt.Key_2) { cap.aim("window"); e.accepted = true }
        else if (e.key === Qt.Key_3) { cap.aim("screen"); e.accepted = true }
        else if (e.key === Qt.Key_4) { cap.aim(cap.target, !cap.video); e.accepted = true }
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
    readonly property real maskX: cap.target === "window" && hoveredWin ? Math.max(0, hoveredWin.geometry.x) : hasSel ? selX : 0
    readonly property real maskY: cap.target === "window" && hoveredWin ? Math.max(0, hoveredWin.geometry.y) : hasSel ? selY : 0
    readonly property real maskW: cap.target === "window" && hoveredWin ? hoveredWin.geometry.width : hasSel ? selW : 0
    readonly property real maskH: cap.target === "window" && hoveredWin ? hoveredWin.geometry.height : hasSel ? selH : 0
    readonly property bool hasCutout: cap.target === "screen" ? false : (maskW >= 4 && maskH >= 4)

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
                    model: root.cap.target === "zone" && root.hasSel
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

    // ── label with dimensions (W × H) or window name; a red dot if it will be a video ──
    Rectangle {
        visible: root.hasCutout
        readonly property string label: root.cap.target === "window" && root.hoveredWin
            ? (root.hoveredWin.title || root.hoveredWin.app) + " · " + Math.round(root.maskW) + " × " + Math.round(root.maskH)
            : Math.round(root.maskW) + " × " + Math.round(root.maskH) + " px"
        x: Math.max(16, Math.min(parent.width - width - 16, root.maskX))
        y: root.maskY >= 52 ? root.maskY - 44 : root.maskY + 12
        width: sizeRow.width + 24; height: 32; radius: Math.min(16, root.nakar.theme.radius)
        color: Qt.alpha(root.c.surface, 0.94)
        border { width: 1; color: Qt.alpha(root.c.text, 0.16) }
        Row {
            id: sizeRow
            anchors.centerIn: parent; spacing: 8
            Rectangle { visible: root.cap.video; anchors.verticalCenter: parent.verticalCenter; width: 8; height: 8; radius: 4; color: "#e5484d" }
            Say { anchors.verticalCenter: parent.verticalCenter; width: Math.min(implicitWidth, root.width - 96); size: 13; strong: 640; text: parent.parent.label }
        }
    }

    // ── mouse interaction ──
    MouseArea {
        id: canvasArea
        anchors.fill: parent
        hoverEnabled: true
        readonly property string over: root.cap.target !== "zone" ? "" : root.dragKind || hitHandle(root.curX, root.curY)
        cursorShape: root.cap.target !== "zone" ? Qt.PointingHandCursor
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
            const dx = e.x - root.anchorX, dy = e.y - root.anchorY
            if (root.dragKind === "new") {
                root.selX = Math.min(root.anchorX, e.x)
                root.selY = Math.min(root.anchorY, e.y)
                root.selW = Math.abs(dx)
                root.selH = Math.abs(dy)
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
        onReleased: root.dragKind = ""
        onDoubleClicked: if (root.hasSel) root.confirm()
    }

    // ── 5× magnifier around the cursor ──
    Item {
        id: loupe
        visible: root.cursorMoved && root.cap.target === "zone" && root.frozenImgReady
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

    // ── floating toolbar ──
    Rectangle {
        id: bar
        anchors.horizontalCenter: parent.horizontalCenter
        // If the area covers the bottom, move the bar to the top
        y: root.hasSel && (root.selY + root.selH > root.height - 104) && root.selY > 96 ? 16 : root.height - height - 24
        width: Math.min(parent.width - 32, barRow.implicitWidth + 24)
        height: 52; radius: 26
        color: Qt.alpha(root.c.surface, 0.94)
        border { width: 1; color: Qt.alpha(root.c.text, 0.16) }
        MouseArea { anchors.fill: parent }

        Row {
            id: barRow
            anchors.centerIn: parent; spacing: 8

            // Photo or video
            Repeater {
                model: [[false, "shot", qsTr("Photo")], [true, "video", qsTr("Video", "recording")]]
                RoundButton {
                    required property var modelData
                    size: 38; soft: true
                    on: root.cap.video === modelData[0]
                    icon: modelData[1]; tip: modelData[2]
                    onClicked: root.cap.aim(root.cap.target, modelData[0])
                }
            }

            Rectangle { width: 1; height: 24; anchors.verticalCenter: parent.verticalCenter; color: Qt.alpha(root.c.text, 0.16) }

            Repeater {
                model: [
                    ["zone", "crop", qsTr("Region")],
                    ["window", "window", qsTr("Window")],
                    ["screen", "desktop", qsTr("Screen", "capture")]
                ]
                RoundButton {
                    required property var modelData
                    size: 38
                    soft: true
                    on: root.cap.target === modelData[0]
                    icon: modelData[1]
                    label: modelData[2]
                    onClicked: root.cap.aim(modelData[0])
                }
            }

            Rectangle { width: 1; height: 24; anchors.verticalCenter: parent.verticalCenter; color: Qt.alpha(root.c.text, 0.16) }

            // What is heard in the video
            RoundButton {
                visible: root.cap.video
                size: 38; soft: true
                on: root.cap.recordAudio
                icon: root.cap.recordAudio ? "speaker" : "mute"
                label: root.cap.recordAudio ? qsTr("With audio") : qsTr("No audio")
                onClicked: root.cap.recordAudio = !root.cap.recordAudio
            }
            RoundButton {
                visible: root.cap.video && root.cap.micReady
                size: 38; soft: true
                on: root.cap.recordMic
                icon: "mic"
                label: root.cap.recordMic ? qsTr("With microphone") : qsTr("No microphone")
                onClicked: root.cap.recordMic = !root.cap.recordMic
            }

            RoundButton {
                visible: root.cap.lastZone !== null && root.cap.target === "zone"
                size: 38; soft: true; icon: "refresh"; label: qsTr("Last area"); tip: qsTr("Repeat last area (R)")
                onClicked: root.applyLastZone()
            }

            RoundButton {
                visible: !root.cap.video
                size: 38; soft: true; icon: "timer"
                label: root.cap.delay > 0 ? qsTr("%1 s").arg(root.cap.delay) : qsTr("No delay")
                tip: qsTr("Change delay (D)")
                onClicked: root.cap.cycleDelay()
            }

            RoundButton {
                visible: root.hasSel || root.cap.target === "screen" || root.cap.video && root.cap.target === "zone"
                size: 38; filled: true
                danger: root.cap.video
                icon: root.cap.video ? "play" : "check"
                label: root.cap.video ? qsTr("Record") : qsTr("Capture")
                onClicked: root.confirm()
            }

            RoundButton {
                size: 38; soft: true; icon: "close"; tip: qsTr("Cancel (Esc)")
                onClicked: root.cap.cancel()
            }
        }
    }
}

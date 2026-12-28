import QtQuick
import QMLTermWidget
import Quickshell
import Nakar.Parts
import Nakar.Nacre

// One shell: the letters, the pointer over them and what is known of the command that runs.
Item {
    id: pane
    required property var app
    required property int key
    required property int tab
    required property string folder_
    required property string order
    property string folder: folder_ || app.homeDir
    readonly property string place: folder === app.homeDir ? "~" : folder.startsWith(app.homeDir + "/") ? "~" + folder.slice(app.homeDir.length) : folder
    property bool running: false
    property string command: ""            // the one that runs
    property string last: ""               // and the one that ended
    property int code: 0
    property double from: 0
    property string news: ""               // "good" or "bad": something ended here and nobody saw it
    readonly property string label: running && command ? command.split(/\s+/).slice(0, 2).join(" ") : place === "~" ? "~" : place.split("/").pop() || "/"
    readonly property bool marked: term.selecting
    readonly property bool front: key === app.pane
    readonly property alias columns: term.columns
    readonly property alias lines: term.lines
    readonly property alias above: term.scrollbarCurrentValue
    signal context(real x, real y, var link)

    function take() { term.forceActiveFocus() }
    function send(t) { session.sendText(t) }
    function text() { return session.history }
    function unmark() { term.clearSelection() }
    property var found: null
    function seek(what, up) {
        if (up) session.search(what, found ? found[1] : term.lines + term.scrollbarMaximum, found ? found[0] : 0, false)
        else session.search(what, found ? found[3] : 0, found ? found[2] + 1 : 0, true)
    }
    // for the tests: what there is where a word is written
    function linkFor(word) {
        const l = text().split("\n"), row = l.map(x => x.includes(word) && !x.includes("printf")).lastIndexOf(true)
        if (row < 0) return undefined
        const m = term.fontMetrics, a = term.linkAt((l[row].indexOf(word) + 1.5) * m.width, (row - term.scrollbarMaximum + .5) * m.height)
        return a.kind + " " + a.text
    }
    onMarkedChanged: if (!marked) found = null
    function act(what) {
        if (what === "copy") { if (marked) { app.copyText(term.selectedText()); term.clearSelection() } }
        else if (what === "paste") term.pasteClipboard()
        else if (what === "all") term.selectAll()
        else if (what === "clear") { session.clearScreen(); send("\f") }
    }
    Component.onCompleted: {
        app.live = Object.assign({}, app.live, {[key]: pane})
        let how = {}
        try { how = JSON.parse(order || "{}") } catch (e) {}
        if (how.run) { command = last = how.run.join(" "); running = true }
        const line = app.program(how)
        session.environment = ["TERM=xterm-256color", "TERM_PROGRAM=NakarOS", "COLORTERM=truecolor", "NAKAR_BIN=" + app.bin].concat(how.run || how.line ? [] : app.prefs.hello && app.panes.count === 1 ? ["NAKAR_HELLO=1"] : [], app.prefs.help ? [] : ["NAKAR_BLESH="])
        session.shellProgram = line[0]; session.shellProgramArgs = line.slice(1)
        starts.start()
    }
    // Once it knows how much room it has: what greets fits then
    Timer { id: starts; interval: 1; onTriggered: { session.startShellProgram(); if (pane.front) pane.take() } }

    QMLTermWidget {
        id: term
        anchors { fill: parent; margins: 16; rightMargin: 14 }
        font { family: pane.app.letters; pointSize: pane.app.prefs.size; hintingPreference: Font.PreferNoHinting }
        lineSpacing: Math.round(pane.app.prefs.size * .1)
        fullCursorHeight: true
        colors: pane.app.inks; cursorColor: pane.app.paper.cursor ?? pane.app.paper.text; backgroundOpacity: 0
        cursorShape: ({block: 0, underline: 1, line: 2})[pane.app.prefs.cursor] ?? 2
        blinkingCursor: false
        opacity: pane.front || pane.app.seen.length < 2 ? 1 : .55
        onActiveFocusChanged: if (activeFocus && !pane.front) pane.app.go(pane.tab, pane.key)
        session: QMLTermSession {
            id: session
            initialWorkingDirectory: pane.folder_
            historySize: 20000
            onFinished: pane.app.drop(pane.key)
            onMatchFound: (c, l, c2, l2) => { pane.found = [c, l, c2, l2]; term.mark(c, l, c2, l2) }
            onTold: (what, t) => pane.told(what, t)
        }
    }
    function told(what, t) {
        if (what === 133) {
            if (t[0] === "C") { command = t.slice(2).trim(); running = true; from = Date.now(); news = "" }
            else if (t[0] === "D" && running) {
                code = Number(t.slice(2)) || 0; last = command; running = false
                term.cursorShape = Qt.binding(() => ({block: 0, underline: 1, line: 2})[app.prefs.cursor] ?? 2)      // a program may have left its own
                app.ended(pane, code, Date.now() - from)
            }
        } else if (what === 7) folder = decodeURIComponent(t.replace(/^file:\/\/[^\/]*/, "").replace(/%(?![0-9a-fA-F]{2})/g, "%25"))
        else if (what === 50) { const m = t.match(/CursorShape=(\d)/); if (m && running) term.cursorShape = Number(m[1]) }
        else if (what === 9 || what === 777) { const l = t.replace(/^notify;/, "").split(";"); if (!app.active || !front) Quickshell.execDetached([app.bin, "desktop", "notice", "org.nakar.terminal", l[0], l.slice(1).join(";")]) }
        else if (what === 10 || what === 11) {      // a program asks for the colours, to know if it is light or dark
            const c = Qt.color(what === 10 ? app.paper.text : app.paper.background), h = v => Math.round(v * 65535).toString(16).padStart(4, "0")
            send("\x1b]" + what + ";rgb:" + h(c.r) + "/" + h(c.g) + "/" + h(c.b) + "\x1b\\")
        }
    }

    // ── the pointer ──
    MouseArea {
        id: mouse
        anchors.fill: parent; hoverEnabled: true; acceptedButtons: Qt.LeftButton | Qt.RightButton | Qt.MiddleButton
        cursorShape: link.text ? Qt.PointingHandCursor : term.terminalUsesMouse ? Qt.ArrowCursor : Qt.IBeamCursor
        property var link: ({})
        property real turn: 0
        readonly property real px: term.x
        readonly property real py: term.y
        function look(ev) { const l = ev.modifiers & Qt.ControlModifier ? term.linkAt(ev.x - px, ev.y - py) : ({}); if (l.text !== link.text) link = l }
        onExited: link = {}
        onPressed: ev => {
            pane.app.go(pane.tab, pane.key)
            if (ev.button === Qt.RightButton && (!term.terminalUsesMouse || ev.modifiers & Qt.ShiftModifier)) return pane.context(ev.x, ev.y, term.linkAt(ev.x - px, ev.y - py))
            look(ev)
            if (link.text) return
            if (ev.button === Qt.MiddleButton && !term.terminalUsesMouse) return term.pasteSelection()
            term.simulateMousePress(ev.x - px, ev.y - py, ev.button, ev.buttons, ev.modifiers)
        }
        onReleased: ev => { if (link.text) { pane.app.follow(link); link = {}; return } if (ev.button !== Qt.RightButton || term.terminalUsesMouse) term.simulateMouseRelease(ev.x - px, ev.y - py, ev.button, ev.buttons, ev.modifiers) }
        onDoubleClicked: ev => { if (ev.button === Qt.LeftButton) term.simulateMouseDoubleClick(ev.x - px, ev.y - py, ev.button, ev.buttons, ev.modifiers) }
        onPositionChanged: ev => { look(ev); if (pressed && !link.text) term.simulateMouseMove(ev.x - px, ev.y - py, ev.button, ev.buttons, ev.modifiers) }
        onWheel: w => {
            if (w.modifiers & Qt.ControlModifier) { pane.app.zoom(Math.sign(w.angleDelta.y)); return }
            // three lines for each notch; with a touchpad, as much as the fingers move
            turn += w.pixelDelta.y && w.angleDelta.y % 120 ? w.pixelDelta.y / Math.max(1, term.fontMetrics.height) : w.angleDelta.y / 40
            const lines = Math.trunc(turn); turn -= lines
            if (!lines) return
            if (term.terminalUsesMouse && !(w.modifiers & Qt.ShiftModifier)) { for (let i = 0; i < Math.max(1, Math.round(Math.abs(lines) / 3)); i++) term.simulateWheel(w.x - px, w.y - py, w.buttons, w.modifiers, Qt.point(0, lines > 0 ? 120 : -120)) }
            else if (term.scrollbarMaximum > 0) term.scrollTo(Math.max(0, Math.min(term.scrollbarMaximum, term.scrollbarCurrentValue - lines)))
            else if (pane.running) term.simulateWheel(w.x - px, w.y - py, w.buttons, 0, Qt.point(0, lines * 40))      // to `less` and the like, as if they were arrows
        }
    }
    Repeater {
        model: mouse.link.rects ?? []
        Rectangle { required property var modelData; x: term.x + modelData.x; y: term.y + modelData.y + modelData.height - 2; width: modelData.width; height: 1; color: pane.app.paper.text }
    }
    DropArea {
        id: drop
        anchors.fill: parent
        onEntered: drag => drag.accepted = drag.hasUrls || drag.hasText
        onDropped: ev => {
            pane.app.go(pane.tab, pane.key)
            const quote = t => /^[\w@%+=:,.\/~-]+$/.test(t) ? t : "'" + t.replace(/'/g, "'\\''") + "'"
            pane.send(ev.hasUrls ? ev.urls.map(u => quote(decodeURIComponent(String(u).replace("file://", "")))).join(" ") + " " : ev.text)
        }
        Rectangle { anchors.fill: parent; anchors.margins: 6; visible: drop.containsDrag; radius: Theme.r(14); color: "transparent"; border.width: 2; border.color: Theme.red }
    }

    // ── what is above ──
    Item {
        id: track
        anchors { right: parent.right; top: parent.top; bottom: parent.bottom; topMargin: 16; bottomMargin: 16; rightMargin: 3 }
        width: 10; visible: term.scrollbarMaximum > 0
        readonly property real all: term.scrollbarMaximum + term.lines
        Rectangle {
            id: thumb
            readonly property bool hot: slider.containsMouse || slider.pressed
            anchors.right: parent.right; anchors.rightMargin: 2
            width: hot ? 6 : 4; radius: Theme.r(3); color: pane.app.paper.text
            height: Math.max(36, track.height * term.lines / track.all); y: (track.height - height) * term.scrollbarCurrentValue / Math.max(1, term.scrollbarMaximum)
            opacity: hot ? .6 : term.scrollbarCurrentValue < term.scrollbarMaximum ? .35 : .12
            Behavior on opacity { enabled: !Theme.plain; NumberAnimation { duration: 150 } }
        }
        MouseArea {
            id: slider
            anchors.fill: parent; hoverEnabled: true; preventStealing: true
            property real grab: 0
            function to(y) { term.scrollTo(Math.round(Math.max(0, Math.min(1, (y - grab) / Math.max(1, height - thumb.height))) * term.scrollbarMaximum)) }
            onPressed: ev => { grab = ev.y >= thumb.y && ev.y <= thumb.y + thumb.height ? ev.y - thumb.y : thumb.height / 2; to(ev.y) }
            onPositionChanged: ev => { if (pressed) to(ev.y) }
        }
    }
    RoundButton {
        anchors { right: parent.right; bottom: parent.bottom; margins: 16; rightMargin: 20 }
        visible: term.scrollbarMaximum - term.scrollbarCurrentValue > term.lines
        icon: "chev"; tip: qsTr("Go to the end"); ink: pane.app.paper.text
        Rectangle { z: -1; anchors.fill: parent; radius: Theme.r(18); color: Theme.fade(pane.app.paper.colors[0], .9) }
        onClicked: { term.scrollTo(term.scrollbarMaximum); pane.take() }
    }
}

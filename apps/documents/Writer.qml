import QtQuick
import Nakar.Parts
import Quickshell.Io

// Text editor for notes, lists, and config files. `.md` files can be previewed rendered. Unsaved edits are stored
// separately so a crash can recover them when the file is reopened.
Item {
    id: writer
    required property var app
    readonly property var doc: app.doc
    property alias text: edit.text
    property alias cursor: edit.cursorPosition
    property bool dirty: false
    property bool locked: false
    property bool preview: false
    property bool replacing: false
    property bool quiet: false                   // text changed from opening a file, not typing
    property real headroom: 0
    property real footroom: 0
    readonly property string ext: Format.ext(doc.file)
    readonly property bool markdown: ["md", "markdown"].indexOf(ext) >= 0
    readonly property bool prose: app.fresh || ["", "txt", "md", "markdown"].indexOf(ext) >= 0       // otherwise, monospace font
    readonly property int letter: app.prefs.get("letter")
    readonly property bool wrap: app.prefs.get("wrap")
    readonly property alias view: flick
    clip: true

    function start(t, readOnly, at) {
        quiet = true; preview = false; replacing = false; query = ""; hits = [];
        locked = readOnly; edit.text = t; edit.cursorPosition = Math.min(at || 0, edit.length);
        dirty = false; quiet = false;
        draft.look();
        Qt.callLater(() => { flick.contentX = 0; see(); });
    }
    function saved() { dirty = false; draft.drop(); }
    function focusText() { if (preview) return app.focusKeys(); edit.forceActiveFocus(); }
    function undo() { edit.undo(); } function redo() { edit.redo(); }
    readonly property bool undoable: edit.canUndo
    readonly property bool redoable: edit.canRedo
    onDirtyChanged: if (!dirty && !quiet) draft.drop()

    // ── text stats ──
    property int words: 0
    // non-whitespace, non-punctuation; internal dots, commas, hyphens, or apostrophes do not split a word
    readonly property var wordly: { const w = "[^\\s.,;:!?¡¿()\\[\\]{}\"«»“”'’…*#<>_`~|=+/\\\\-]"; return new RegExp(w + "+(?:[.,'’-]" + w + "+)*", "g"); }
    property int row: 1
    property int col: 1
    Timer { id: count; interval: 300; onTriggered: { const s = edit.selectedText || edit.text, m = s.length < 2e6 ? s.match(writer.wordly) : null; writer.words = m ? m.length : 0; } }
    function place() { const s = edit.length < 2e6 ? edit.getText(0, edit.cursorPosition) : "", i = Math.max(s.lastIndexOf("\n"), s.lastIndexOf("\u2029")); row = s.split(/[\n\u2029]/).length; col = s.length - i; }
    Timer { id: whereT; interval: 60; onTriggered: writer.place() }

    // ── find and replace ──
    property string query: ""
    property var hits: []
    property int hit: -1
    function find(q) {
        query = q; hits = []; hit = -1;
        if (!q) return edit.deselect();
        // accented letters match unaccented ones; offsets stay aligned with the original text
        const f = s => Array.from({ length: s.length }, (_, i) => { const c = s[i].normalize("NFD")[0].toLowerCase(); return c.length === 1 ? c : s[i]; }).join(""), t = f(edit.text), n = f(q), out = [];
        for (let i = t.indexOf(n); i >= 0 && out.length < 20000; i = t.indexOf(n, i + n.length)) out.push(i);
        hits = out;
        if (out.length) { const k = out.findIndex(i => i >= edit.selectionStart); go(k < 0 ? 0 : k); }
    }
    function go(i) { if (!hits.length) return; hit = (i + hits.length) % hits.length; edit.select(hits[hit], hits[hit] + query.length); see(); }
    function nextHit(d) { go(hit < 0 ? 0 : hit + d); }
    function swapOne(by) { if (locked || hit < 0) return; const at = hits[hit]; edit.select(at, at + query.length); edit.cursorSelection.text = by; edit.cursorPosition = at + by.length; const q = query, k = at + by.length; find(q); const n = hits.findIndex(i => i >= k); if (hits.length) go(n < 0 ? 0 : n); }
    function swapAll(by) {
        if (locked || !hits.length) return;
        const n = hits.length, len = query.length, l = hits.slice(), s = edit.text; let out = "", at = 0;
        l.forEach(i => { out += s.slice(at, i) + by; at = i + len; });
        out += s.slice(at);
        edit.selectAll(); edit.cursorSelection.text = out;
        find(query); app.say(Format.plural(n, qsTr("change made"), qsTr("changes made")));
    }
    function see() {
        const c = edit.cursorRectangle, y = c.y + edit.y, x = c.x + edit.x;
        if (y < flick.contentY + headroom + 20) flick.contentY = Math.max(0, y - headroom - 20);
        else if (y + c.height > flick.contentY + flick.height - footroom - 20) flick.contentY = Math.min(flick.contentHeight - flick.height, y + c.height - flick.height + footroom + 20);
        if (!wrap) { if (x < flick.contentX + 20) flick.contentX = Math.max(0, x - 40); else if (x > flick.contentX + flick.width - 20) flick.contentX = x - flick.width + 60; }
    }

    // ── unsaved backup ──
    FileView {
        id: draft
        readonly property string mine: writer.app.stateDir + "/nakar/documents-draft-" + Qt.md5(writer.doc.file || "fresh") + ".txt"
        property bool has: false
        blockLoading: true; atomicWrites: true; printErrors: false; preload: false
        function look() {
            path = mine; reload();
            const t = text() || "";
            has = t !== "";
            if (has && t !== edit.text) { writer.quiet = true; edit.text = t; writer.quiet = false; writer.dirty = true; writer.app.say(qsTr("Recovered unsaved changes")); }
        }
        function put() { path = mine; setText(edit.text); has = true; }
        function drop() { note.stop(); if (has) { path = mine; setText(""); has = false; } }
    }
    Timer { id: note; interval: 2500; onTriggered: if (writer.dirty) draft.put() }

    Flickable {
        id: flick
        anchors.fill: parent
        visible: !writer.preview
        contentWidth: writer.wrap ? width : Math.max(width, edit.x * 2 + edit.contentWidth); contentHeight: Math.max(height, edit.y + edit.contentHeight + writer.footroom + 60)
        boundsBehavior: Flickable.StopAtBounds; acceptedButtons: Qt.NoButton
        WheelHandler { acceptedModifiers: Qt.ControlModifier; onWheel: ev => writer.app.actions.act(ev.angleDelta.y > 0 ? "zoomIn" : "zoomOut") }
        // paper surface: writing over a colorful background is tiring
        Rectangle { visible: !Theme.angular; x: Math.max(8, edit.x - 44); y: writer.headroom + 4; width: Math.min(flick.contentWidth - 16, edit.width + 88); height: Math.max(flick.height - y - 12, edit.y + edit.contentHeight + 60 - y); radius: 26; color: Theme.fade(Theme.panel, Theme.dark ? 0.8 : 0.82); border.width: 1; border.color: Theme.creamA(0.06) }
        TextEdit {
            id: edit
            readonly property real most: writer.prose ? Math.max(480, writer.letter * 48) : 1e6      // overly long lines are tiring to read
            x: writer.wrap ? Math.max(24, (flick.width - most) / 2) : 28; y: writer.headroom + 34
            width: writer.wrap ? Math.min(most, flick.width - 48) : Math.max(implicitWidth, flick.width - 56)
            height: Math.max(implicitHeight, flick.height - y - writer.footroom)
            textFormat: TextEdit.PlainText; wrapMode: writer.wrap ? TextEdit.Wrap : TextEdit.NoWrap; readOnly: writer.locked; persistentSelection: true
            selectByMouse: true; color: Theme.cream; selectionColor: Theme.red; selectedTextColor: Theme.redText; tabStopDistance: writer.letter * 2.4
            font.family: writer.prose ? Theme.ui : "monospace"; font.pixelSize: writer.letter; font.weight: writer.prose ? 460 : 400
            onTextChanged: { if (!writer.quiet) { writer.dirty = true; note.restart(); } count.restart(); }
            onSelectedTextChanged: count.restart()
            onCursorPositionChanged: whereT.restart()
            onCursorRectangleChanged: if (activeFocus) writer.see()
            Keys.onPressed: ev => {
                const k = ev.key, ctrl = ev.modifiers & Qt.ControlModifier;
                if (k === Qt.Key_Tab && !ctrl) { edit.insertTab(ev.modifiers & Qt.ShiftModifier); ev.accepted = true; }
                else if (k === Qt.Key_Backtab) { edit.insertTab(true); ev.accepted = true; }
                else if ((k === Qt.Key_Return || k === Qt.Key_Enter) && !ctrl && !writer.locked) { edit.newLine(); ev.accepted = true; }
                else if (ctrl && [Qt.Key_C, Qt.Key_X, Qt.Key_V, Qt.Key_A].indexOf(k) >= 0) return;      // the text's own margins/styles
                else ev.accepted = writer.app.keyed(ev);
            }
            // indentation and bullets continue on the next line; an empty bullet ends the list
            function newLine() {
                const at = selectionStart, s = getText(Math.max(0, at - 400), at), l = s.slice(Math.max(s.lastIndexOf("\n"), s.lastIndexOf("\u2029")) + 1), m = /^(\s*)((?:[-*+•]|\d+[.)])\s+(?:\[[ xX]\]\s+)?)?/.exec(l);
                if (m[2] && l.length === m[0].length) { remove(at - l.length, at); return; }
                const next = !m[2] ? "" : /^\d/.test(m[2]) ? m[2].replace(/\d+/, n => +n + 1) : m[2].replace(/\[[xX]\]/, "[ ]");
                if (selectionStart !== selectionEnd) remove(selectionStart, selectionEnd);
                insert(cursorPosition, "\n" + m[1] + (writer.prose ? next : ""));
            }
            // Tab indents selected lines; Shift+Tab outdents them
            function insertTab(back) {
                if (writer.locked) return;
                const a = selectionStart, b = selectionEnd, t = text, unit = writer.prose ? "\t" : "    ";
                if (a === b && !back) return insert(cursorPosition, unit);
                const from = t.lastIndexOf("\n", a - 1) + 1, l = t.slice(from, b).split("\n"), n = l.map(x => back ? x.replace(/^(\t| {1,4})/, "") : unit + x).join("\n");
                remove(from, b); insert(from, n); select(from, from + n.length);
            }
        }
        Text { visible: edit.length === 0 && !edit.preeditText; x: edit.x; y: edit.y; text: qsTr("Start typing"); color: Theme.muted; font: edit.font }
        MouseArea {
            anchors.fill: parent; z: -1; acceptedButtons: Qt.LeftButton
            onPressed: { edit.forceActiveFocus(); if (mouseY > edit.y + edit.contentHeight) edit.cursorPosition = edit.length; }
        }
    }
    // right-click menu without losing the selection
    MouseArea { anchors.fill: flick; visible: flick.visible; acceptedButtons: Qt.RightButton; cursorShape: Qt.IBeamCursor; onClicked: ev => { const p = mapToItem(null, ev.x, ev.y); writer.app.textMenu(p, edit); } }
    ScrollBar { opacity: writer.preview ? 0 : 1; target: flick; anchors.right: parent.right; anchors.top: parent.top; anchors.topMargin: Math.max(2, writer.headroom - 8); anchors.bottom: parent.bottom; anchors.bottomMargin: 2 }

    // ── rendered .md preview. External images are not fetched: opening a note does not leak requests ──
    Flickable {
        id: seen
        anchors.fill: parent; visible: writer.preview
        contentHeight: page_.y + page_.implicitHeight + writer.footroom + 40; boundsBehavior: Flickable.StopAtBounds; acceptedButtons: Qt.NoButton
        Rectangle { visible: !Theme.angular; x: Math.max(8, page_.x - 44); y: writer.headroom + 4; width: Math.min(seen.width - 16, page_.width + 88); height: Math.max(seen.height - y - 12, page_.y + page_.implicitHeight + 60 - y); radius: 26; color: Theme.fade(Theme.panel, Theme.dark ? 0.8 : 0.82); border.width: 1; border.color: Theme.creamA(0.06) }
        TextEdit {
            id: page_
            x: Math.max(24, (seen.width - width) / 2); y: writer.headroom + 34; width: Math.min(Math.max(480, writer.letter * 50), seen.width - 48)
            readOnly: true; selectByMouse: true; wrapMode: TextEdit.Wrap; textFormat: TextEdit.MarkdownText; color: Theme.cream; selectionColor: Theme.red; selectedTextColor: Theme.redText
            font.family: Theme.ui; font.pixelSize: writer.letter + 1; palette.link: Theme.accentText
            baseUrl: writer.doc.file ? Format.url(Format.dirName(writer.doc.file)) + "/" : ""
            text: writer.preview ? edit.text.replace(/!\[([^\]]*)\]\(\s*(?!\.{0,2}\/?[\w%-][^:)]*\))([^)]*)\)/g, "[$1]($2)").replace(/<img[^>]*>/gi, "") : ""
            onLinkActivated: u => { if (/^(https?|mailto):/i.test(u)) writer.app.follow({ url: u }); }
            HoverHandler { cursorShape: page_.hoveredLink ? Qt.PointingHandCursor : Qt.IBeamCursor }
        }
    }
    ScrollBar { opacity: writer.preview ? 1 : 0; target: seen; anchors.right: parent.right; anchors.top: parent.top; anchors.topMargin: Math.max(2, writer.headroom - 8); anchors.bottom: parent.bottom }
}

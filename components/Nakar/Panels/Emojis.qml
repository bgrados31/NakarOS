// Emojis and symbols (Meta+.): full Unicode CLDR catalog (es + en), categories with stroke icons, skin tones, and recents.
// Loads the catalog once and filters in memory (< 2 ms); GridView only instantiates visible items.
import QtQuick
import QtQuick.Shapes
import Quickshell
import Quickshell.Io
import Nakar.Parts
import Nakar.Nacre

Column {
    id: root
    required property var nakar
    property string category: "faces"
    property int tone: 0
    property var allItems: []              // [[char, name, cat, tone, keys], ...]
    property var recent: []
    property int selectedIdx: 0
    property string query: ""
    spacing: 12

    readonly property var categories: [
        // [id, tooltip, svgPath (24x24 trazo)]
        ["recent",   qsTr("Recent"),       "M12 6v6l4 2 M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0"],
        ["faces",       qsTr("Smileys"),           "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18 M9 10h.01 M15 10h.01 M8.5 14.5c1 1.5 2.2 2 3.5 2s2.5-.5 3.5-2"],
        ["gestures",      qsTr("People"),        "M12 7a3 3 0 1 0 0-6 3 3 0 0 0 0 6 M5 21v-2a5 5 0 0 1 5-5h4a5 5 0 0 1 5 5v2"],
        ["nature",  qsTr("Nature"),      "M12 22V12 M12 12C12 7 7 4 3 4c0 5 3 9 9 8 M12 12c0-5 5-8 9-8 0 5-3 9-9 8"],
        ["food",      qsTr("Food"),          "M18 8h1a4 4 0 0 1 0 8h-1 M2 8h16v9a4 4 0 0 1-4 4H6a4 4 0 0 1-4-4V8"],
        ["travel",      qsTr("Travel"),          "M12 22s7-7.2 7-12a7 7 0 1 0-14 0c0 4.8 7 12 7 12 M12 10a2 2 0 1 0 0-4 2 2 0 0 0 0 4"],
        ["activities", qsTr("Activities"),     "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18 M3.6 9h16.8 M3.6 15h16.8 M12 3a14 14 0 0 0 0 18"],
        ["objects",     qsTr("Objects"),         "M9 18h6 M10 22h4 M12 2a7 7 0 0 0-4 12.7V17h8v-2.3A7 7 0 0 0 12 2"],
        ["symbols",    qsTr("Symbols"),        "M12 21.3l-1.4-1.3C5.4 15.4 2 12.3 2 8.5A5.5 5.5 0 0 1 7.5 3c1.8 0 3.5.9 4.5 2.2C13 3.9 14.7 3 16.5 3A5.5 5.5 0 0 1 22 8.5c0 3.8-3.4 6.9-8.6 11.5L12 21.3"],
        ["flags",    qsTr("Flags"),        "M5 21V4 M5 4h11l-2 4 2 4H5"],
        ["arrows",     qsTr("Arrows"),         "M5 12h14 M13 6l6 6-6 6"],
        ["coins",     qsTr("Currency"),         "M12 2v20 M16 6.5c0-2-1.8-3-4-3s-4 1-4 3 1.5 2.5 4 3 4 1 4 3-1.8 3-4 3-4-1-4-3"],
        ["math",       qsTr("Math"),     "M5 12h14 M12 5v14 M5 19l14-14"],
        ["smileys",     qsTr("Kaomoji"),         "M7 4L4 12l3 8 M17 4l3 8-3 8 M9 10h.01 M15 10h.01"]
    ]

    function fold(s) {
        return String(s || "").normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase().trim()
    }

    readonly property var shownItems: {
        const q = fold(query)
        if (q) {
            const toks = q.split(/\s+/).filter(t => t.length > 0)
            const out = []
            for (let i = 0; i < allItems.length; i++) {
                const it = allItems[i]
                const keys = it[4]
                let ok = true
                for (let j = 0; j < toks.length; j++) {
                    if (keys.indexOf(toks[j]) < 0 && it[0].indexOf(toks[j]) < 0) { ok = false; break }
                }
                if (ok) {
                    out.push(it)
                    if (out.length >= 160) break
                }
            }
            return out
        }
        if (category === "recent") {
            return recent.map(ch => [ch, ch, "recent", false, ""])
        }
        return allItems.filter(it => it[2] === category)
    }

    function loadCatalog() {
        listProc.command = [nakar.bin, "desktop", "emojis", "list", "--with-keys", "--tone", String(tone)]
        listProc.running = false
        listProc.running = true
    }

    function setTone(t) {
        tone = t
        Quickshell.execDetached([nakar.bin, "desktop", "emojis", "tone", String(t)])
        loadCatalog()
    }

    function pick(ch) {
        if (!ch) return
        nakar.insertText(ch)
    }

    Component.onCompleted: loadCatalog()

    Process {
        id: listProc
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    const r = JSON.parse(text)
                    if (r.ok) {
                        root.tone = r.tone || 0
                        root.recent = r.recent || []
                        root.allItems = r.items || []
                        root.selectedIdx = 0
                    }
                } catch (e) {}
            }
        }
    }

    // Tabs next to Clipboard (Meta+V / Meta+.)
    Segments {
        width: parent.width; even: true; pad: 12
        current: "emojis"
        options: [{ id: "clipboard", label: qsTr("Clipboard") }, { id: "emojis", label: qsTr("Emoji and symbols") }]
        onPicked: id => { if (id === "clipboard") root.nakar.show("clipboard") }
    }

    // Search bar (Spanish and English) + skin tone picker
    Row {
        width: parent.width; spacing: 8
        TextField {
            id: field
            width: parent.width - toneRow.width - 8
            icon: "search"; hint: qsTr("Search in English or Spanish")
            Component.onCompleted: input.forceActiveFocus()
            onAccepted: if (root.shownItems.length) root.pick(root.shownItems[Math.min(root.selectedIdx, root.shownItems.length - 1)][0])
            onCancelled: root.nakar.panel = ""
            input.onTextChanged: { root.query = field.text; root.selectedIdx = 0 }
            input.Keys.onRightPressed: if (root.shownItems.length) root.selectedIdx = (root.selectedIdx + 1) % root.shownItems.length
            input.Keys.onLeftPressed: if (root.shownItems.length) root.selectedIdx = (root.selectedIdx - 1 + root.shownItems.length) % root.shownItems.length
        }
        Row {
            id: toneRow
            anchors.verticalCenter: parent.verticalCenter
            spacing: 4
            Repeater {
                model: ["#ffd84d", "#f5d6b8", "#dfb088", "#be8455", "#8d5524", "#55331a"]
                Rectangle {
                    required property string modelData
                    required property int index
                    width: 18; height: 18; radius: 9
                    color: modelData
                    border { width: root.tone === index ? 2 : 1; color: root.tone === index ? Theme.red : Theme.lineA(0.28) }
                    MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: root.setTone(index) }
                }
            }
        }
    }

    // Categories with stroke icons (all fit on a single row without clipping)
    Row {
        width: parent.width
        spacing: 2
        readonly property real cellW: Math.floor((width - (root.categories.length - 1) * 2) / root.categories.length)
        Repeater {
            model: root.categories
            Item {
                id: catBtn
                required property var modelData
                readonly property bool active: root.query.trim() === "" && root.category === modelData[0]
                width: parent.cellW; height: 32
                Rectangle {
                    anchors.fill: parent; radius: 10
                    color: catBtn.active ? Theme.fade(Theme.red, 0.22) : catMa.containsMouse ? Theme.creamA(0.1) : "transparent"
                }
                Shape {
                    anchors.centerIn: parent
                    width: 18; height: 18
                    preferredRendererType: Shape.CurveRenderer
                    ShapePath {
                        fillColor: "transparent"
                        strokeColor: catBtn.active ? Theme.red : Theme.cream
                        strokeWidth: 1.7
                        capStyle: ShapePath.RoundCap
                        joinStyle: ShapePath.RoundJoin
                        PathSvg { path: catBtn.modelData[2] }
                    }
                    transform: Scale { xScale: 18 / 24; yScale: 18 / 24 }
                }
                MouseArea {
                    id: catMa
                    anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor
                    onClicked: { field.text = ""; root.query = ""; root.category = catBtn.modelData[0]; root.selectedIdx = 0 }
                }
                Tip { shown: catMa.containsMouse; side: "above"; text: catBtn.modelData[1] }
            }
        }
    }

    // Virtualized grid (GridView only creates visible delegates)
    GridView {
        id: grid
        width: parent.width
        height: 296
        clip: true
        cacheBuffer: 120
        readonly property bool wideCells: root.category === "smileys" && root.query.trim() === ""
        cellWidth: wideCells ? Math.floor(width / 2) : Math.floor(width / 9)
        cellHeight: wideCells ? 44 : 44
        model: root.shownItems
        delegate: Item {
            id: cell
            required property var modelData
            required property int index
            width: grid.cellWidth; height: grid.cellHeight
            Rectangle {
                anchors { fill: parent; margins: 2 }
                radius: 10
                color: cell.index === root.selectedIdx ? Theme.fade(Theme.red, 0.22) : ma.containsMouse ? Theme.creamA(0.1) : "transparent"
                Text {
                    anchors.centerIn: parent
                    text: cell.modelData[0]
                    color: Theme.cream
                    font { family: Theme.ui; pixelSize: grid.wideCells ? 13 : 22 }
                }
            }
            MouseArea {
                id: ma
                anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor
                onClicked: root.pick(cell.modelData[0])
                onEntered: root.selectedIdx = cell.index
            }
        }
        Say {
            visible: root.shownItems.length === 0
            anchors.centerIn: parent; quiet: true
            text: root.category === "recent" ? qsTr("Emoji you use will appear here") : qsTr("No results for that search")
        }
    }

    // Selected item name + count
    Item {
        width: parent.width; height: 20
        Say {
            anchors { left: parent.left; right: cntLbl.left; rightMargin: 8; verticalCenter: parent.verticalCenter }
            quiet: true; size: 12
            text: root.shownItems.length ? root.shownItems[Math.min(root.selectedIdx, root.shownItems.length - 1)][1] : ""
        }
        Say {
            id: cntLbl
            anchors { right: parent.right; verticalCenter: parent.verticalCenter }
            quiet: true; size: 11
            text: root.shownItems.length > 0 ? "%1".arg(root.shownItems.length) : ""
        }
    }
}

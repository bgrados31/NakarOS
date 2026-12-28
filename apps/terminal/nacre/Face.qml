import QtQuick
import Quickshell
import Nakar.Parts
import Nakar.Nacre

// The bar with the tabs, and below it the paper where the panes write.
Item {
    id: face
    required property var app
    readonly property bool searching: find.visible
    readonly property bool choosing: menu.visible
    function search() { find.start() }

    // `act` of the menus
    function does(act) {
        const [what, value] = act.split(":")
        if (what === "size") app.zoom(Number(value))
        else if (what === "paper" || what === "cursor") app.prefs[what] = value
        else if (what === "toggle") { app.prefs[value] = !app.prefs[value]; if (value === "help") app.say(qsTr("The next tabs will open like this")) }
        else if (what === "split") app.split(value === "down")
        else if (what === "search") return search()
        else if (what === "tab") app.open(app.here?.folder)
        else if (what === "window") app.another()
        else if (what === "close") app.shut(app.pane)
        else if (what === "folder") app.follow({kind: "folder", text: app.here.folder})
        else app.here?.act(act)
        app.here?.take()
    }
    function tune(from) {
        const p = app.prefs
        menu.openFrom(from, [
            {label: qsTr("New tab"), icon: "plus", act: "tab", key: "Ctrl+Shift+T"}, {label: qsTr("New window"), icon: "window", act: "window", key: "Ctrl+Shift+N"},
            {label: qsTr("Split to the right"), icon: "columns", act: "split:right", key: "Ctrl+Shift+D"}, {label: qsTr("Split downward"), icon: "list", act: "split:down", key: "Ctrl+Shift+E"}, {sep: true},
            {label: qsTr("Larger letters"), icon: "type", act: "size:1", key: "Ctrl++"}, {label: qsTr("Smaller letters"), icon: "minus", act: "size:-1", key: "Ctrl+−"}, {sep: true},
            {label: qsTr("Dark paper"), on: p.paper === "dark", act: "paper:dark"}, {label: qsTr("Light paper"), on: p.paper === "light", act: "paper:light"}, {label: qsTr("Like the desktop"), on: p.paper === "auto", act: "paper:auto"}, {sep: true},
            {label: qsTr("Suggest while writing"), on: p.help, act: "toggle:help"}, {label: qsTr("Greeting when opening"), on: p.hello, act: "toggle:hello"}, {label: qsTr("Drawing in the background"), on: p.drawing, act: "toggle:drawing"}
        ], true)
    }
    function context(pane, x, y, link) {
        const at = pane.mapToItem(menu, x, y)
        menu.link = link
        menu.openAt(at.x, at.y, (link.text ? [{label: link.kind === "url" ? qsTr("Open link") : qsTr("Open"), icon: "forward", act: "follow"}].concat(link.kind === "path" ? [{label: qsTr("Show in its folder"), icon: "folder", act: "show"}] : [], [{label: link.kind === "url" ? qsTr("Copy link") : qsTr("Copy path"), icon: "copy", act: "copyLink"}, {sep: true}]) : []).concat([
            {label: qsTr("Copy"), icon: "copy", act: pane.marked ? "copy" : "", key: "Ctrl+C"}, {label: qsTr("Paste"), icon: "paste", act: "paste", key: "Ctrl+V"}, {label: qsTr("Select all"), act: "all", key: "Ctrl+Shift+A"}, {sep: true},
            {label: qsTr("Search"), icon: "search", act: "search", key: "Ctrl+Shift+F"}, {label: qsTr("Open this folder"), icon: "folder", act: "folder"}, {label: qsTr("Clear", "terminal"), icon: "erase", act: "clear", key: "Ctrl+Shift+K"}, {sep: true},
            {label: qsTr("Split to the right"), icon: "columns", act: "split:right", key: "Ctrl+Shift+D"}, {label: qsTr("Split downward"), icon: "list", act: "split:down", key: "Ctrl+Shift+E"}, {label: qsTr("Close"), icon: "close", act: "close", key: "Ctrl+Shift+W"}]))
    }

    Shell {
        id: shell
        Item {
            id: paper
            x: Theme.rim; y: Theme.under; width: parent.width - 2 * Theme.rim; height: parent.height - y - Theme.rim
            Paper { anchors.fill: parent; app: face.app }
            Repeater {
                id: all
                model: face.app.panes
                Pane {
                    id: one
                    app: face.app
                    readonly property var span: face.app.places[key] ?? [0, 1]
                    readonly property bool up: face.app.upright
                    visible: tab === face.app.tab
                    x: up ? 0 : Math.round(span[0] * paper.width); y: up ? Math.round(span[0] * paper.height) : 0
                    width: up ? paper.width : Math.round(span[1] * paper.width) - x; height: up ? Math.round(span[1] * paper.height) - y : paper.height
                    onContext: (x, y, link) => face.context(one, x, y, link)
                }
            }
            // the lines between the panes, that can be moved
            Repeater {
                model: Math.max(0, face.app.seen.length - 1)
                Item {
                    id: line
                    required property int index
                    readonly property bool up: face.app.upright
                    readonly property int a: face.app.seen[index] ?? -1
                    readonly property int b: face.app.seen[index + 1] ?? -1
                    readonly property real at: (face.app.places[a] ?? [0, 0])[1]
                    x: up ? 16 : Math.round(at * paper.width) - 6; y: up ? Math.round(at * paper.height) - 6 : 16
                    width: up ? paper.width - 32 : 12; height: up ? 12 : paper.height - 32
                    Rectangle { anchors.centerIn: parent; width: line.up ? parent.width : grip.containsMouse || grip.pressed ? 3 : 1; height: line.up ? (grip.containsMouse || grip.pressed ? 3 : 1) : parent.height; radius: 1.5; color: Theme.fade(face.app.paper.text, grip.containsMouse || grip.pressed ? .4 : .14) }
                    MouseArea {
                        id: grip
                        anchors.fill: parent; hoverEnabled: true; preventStealing: true; cursorShape: line.up ? Qt.SplitVCursor : Qt.SplitHCursor
                        onPositionChanged: ev => {
                            if (!pressed) return
                            const p = mapToItem(paper, ev.x, ev.y), from = face.app.places[line.a][0], to = face.app.places[line.b][1]
                            face.app.resize(line.a, line.b, Math.max(.15, Math.min(.85, ((line.up ? p.y / paper.height : p.x / paper.width) - from) / (to - from))))
                        }
                        onDoubleClicked: face.app.resize(line.a, line.b, .5)
                        onReleased: face.app.here?.take()
                    }
                }
            }
        }
        islands: [
            TopBar {
                id: top
                win: face.app; behind: shell.behind; showTitle: false
                lead: [
                    Item { width: 40; height: 36; VIcon { anchors.centerIn: parent; name: "terminal"; size: 21; color: Theme.accentText } },
                    Say { visible: face.width >= 760; height: 36; verticalAlignment: Text.AlignVCenter; rightPadding: 12; title: true; size: 18; text: face.app.word }
                ]
                Say { visible: face.app.tabs.count < 2; width: Math.min(implicitWidth, top.middleRoom); height: 44; verticalAlignment: Text.AlignVCenter; elide: Text.ElideLeft; quiet: true; strong: 580; text: face.app.here?.place ?? "" }
                TabStrip {
                    objectName: ""; visible: face.app.tabs.count > 1; y: 2; behind: shell.behind
                    width: visible ? Math.min(top.middleRoom, face.app.tabs.count * 190 + 44) : 0
                    addTip: qsTr("New tab  ·  Ctrl+Shift+T")
                    items: face.app.tabItems; current: face.app.index
                    onPicked: i => face.app.goTo(i)
                    onClosed: i => face.app.shutTab(i)
                    onAdded: face.app.open(face.app.here?.folder)
                }
                tools: [
                    RoundButton { visible: face.app.tabs.count < 2; icon: "plus"; tip: qsTr("New tab  ·  Ctrl+Shift+T"); onClicked: face.app.open(face.app.here?.folder) },
                    RoundButton { visible: face.width >= 480; icon: "search"; on: find.visible; tip: qsTr("Search  ·  Ctrl+Shift+F"); onClicked: find.visible ? find.close() : find.start() },
                    RoundButton { id: more; icon: "more"; tip: qsTr("Options"); onClicked: face.tune(more) }
                ]
            },
            Find { id: find; app: face.app; behind: shell.behind; anchors { right: parent.right; rightMargin: Theme.rim + 12 } y: Theme.under + 12 }
        ]
    }
    Menu {
        id: menu
        property var link: ({})
        behind: shell
        onVisibleChanged: if (visible) hand.forceActiveFocus(); else face.app.here?.take()
        Item {
            id: hand
            Keys.onUpPressed: menu.step(-1)
            Keys.onDownPressed: menu.step(1)
            Keys.onReturnPressed: menu.activate()
            Keys.onEscapePressed: menu.close()
        }
        onPicked: act => { if (act === "follow") face.app.follow(link); else if (act === "show") Quickshell.execDetached([face.app.bin, "show", link.text]); else if (act === "copyLink") face.app.copyText(link.text); else face.does(act); face.app.here?.take() }
    }
}

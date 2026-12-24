// Desktop icons (resolved via `xdg-user-dir DESKTOP`). Only loaded when `nakar.prefs.desktop.showIcons` is enabled.
// Reuses Files' engine (`nakar files list`) for real icons, names with special characters, and live watching.
import QtQuick
import Quickshell
import Quickshell.Io
import org.kde.kirigami as Kirigami
import Nakar.Nacre

Item {
    id: root
    required property var nakar
    readonly property var c: nakar.theme.colors
    property string desktopDir: ""
    property var items: []
    property int selectedIndex: -1

    function refresh() {
        if (!desktopDir) return
        listProc.command = [nakar.bin, "files", "list", desktopDir]
        listProc.running = false
        listProc.running = true
    }

    function openItem(it) {
        if (!it || !it.path) return
        Quickshell.execDetached(["xdg-open", it.path])
    }

    // Resolves the desktop folder from xdg-user-dirs (falling back to ~/Escritorio)
    Process {
        id: dirProc
        running: true
        command: ["sh", "-c", 'd=$(command -v xdg-user-dir >/dev/null 2>&1 && xdg-user-dir DESKTOP || true); [ -n "$d" ] && [ "$d" != "$HOME" ] && printf "%s" "$d" || printf "%s/Escritorio" "$HOME"']
        stdout: StdioCollector {
            onStreamFinished: {
                root.desktopDir = text.trim()
                if (root.desktopDir) {
                    dirWatch.path = root.desktopDir
                    root.refresh()
                }
            }
        }
    }

    // Watches changes in the desktop folder without polling
    FileView {
        id: dirWatch
        printErrors: false; watchChanges: true
        onFileChanged: root.refresh()
    }

    // Safe JSON listing from Files' engine (`nakar files list`)
    Process {
        id: listProc
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    const data = JSON.parse(text)
                    const arr = Array.isArray(data) ? data : (Array.isArray(data.items) ? data.items : (Array.isArray(data.entries) ? data.entries : []))
                    root.items = arr
                        .filter(x => x && x.name && !String(x.name).startsWith("."))
                        .map(x => ({
                            name: String(x.name),
                            path: String(x.path || (root.desktopDir + "/" + x.name)),
                            isDir: x.isDir === true || x.kind === "dir" || x.dir === true,
                            icon: String(x.icon || (x.isDir || x.kind === "dir" ? "folder" : "text-x-generic"))
                        }))
                } catch (e) {
                    // Safe fallback if `nakar files list` does not return that format
                    fallbackProc.command = [root.nakar.bin, "files", "folder", root.desktopDir]
                    fallbackProc.running = true
                }
            }
        }
    }

    Process {
        id: fallbackProc
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    const data = JSON.parse(text)
                    const arr = Array.isArray(data.items) ? data.items : []
                    root.items = arr.filter(x => x && x.name && !String(x.name).startsWith(".")).map(x => ({
                        name: String(x.name),
                        path: String(x.path || (root.desktopDir + "/" + x.name)),
                        isDir: x.kind === "dir",
                        icon: String(x.icon || (x.kind === "dir" ? "folder" : "text-x-generic"))
                    }))
                } catch (e) {}
            }
        }
    }

    GridView {
        id: grid
        anchors { fill: parent; topMargin: 64; leftMargin: 24; rightMargin: 24; bottomMargin: 96 }
        cellWidth: 96; cellHeight: 96
        flow: GridView.FlowTopToBottom
        clip: true
        focus: true
        model: root.items
        Keys.onPressed: e => {
            if (!root.items.length) return
            if (e.key === Qt.Key_Down) { root.selectedIndex = Math.min(root.items.length - 1, root.selectedIndex + 1); e.accepted = true }
            else if (e.key === Qt.Key_Up) { root.selectedIndex = Math.max(0, root.selectedIndex - 1); e.accepted = true }
            else if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter) {
                if (root.selectedIndex >= 0 && root.selectedIndex < root.items.length) root.openItem(root.items[root.selectedIndex])
                e.accepted = true
            }
        }
        delegate: Item {
            id: cell
            required property var modelData
            required property int index
            width: 88; height: 88
            Rectangle {
                anchors.fill: parent; radius: 12
                color: cell.index === root.selectedIndex ? Qt.alpha(root.c.accent, 0.28) : ma.containsMouse ? Qt.alpha(root.c.surface, 0.52) : "transparent"
                border { width: cell.index === root.selectedIndex || ma.containsMouse ? 1 : 0; color: cell.index === root.selectedIndex ? root.c.accent : Qt.alpha(root.c.text, 0.16) }
            }
            Column {
                anchors.centerIn: parent; width: parent.width - 8; spacing: 4
                Kirigami.Icon {
                    anchors.horizontalCenter: parent.horizontalCenter
                    width: 40; height: 40
                    source: cell.modelData.icon
                    fallback: cell.modelData.isDir ? "folder" : "text-x-generic"
                }
                Say {
                    width: parent.width
                    horizontalAlignment: Text.AlignHCenter
                    size: 12; strong: 600
                    maximumLineCount: 2; wrapMode: Text.Wrap
                    text: cell.modelData.name
                }
            }
            Item {
                id: dragProxy
                Drag.dragType: Drag.Automatic
                Drag.supportedActions: Qt.CopyAction | Qt.MoveAction
                Drag.mimeData: ({ "text/uri-list": "file://" + cell.modelData.path + "\r\n" })
            }
            MouseArea {
                id: ma
                anchors.fill: parent; hoverEnabled: true
                property real sx: 0; property real sy: 0; property bool dragged: false
                onPressed: e => { sx = e.x; sy = e.y; dragged = false; root.selectedIndex = cell.index; grid.forceActiveFocus() }
                onPositionChanged: e => {
                    if (pressed && !dragged && Math.hypot(e.x - sx, e.y - sy) > 8) {
                        dragged = true
                        dragProxy.Drag.start()
                    }
                }
                onDoubleClicked: root.openItem(cell.modelData)
            }
        }
    }
}

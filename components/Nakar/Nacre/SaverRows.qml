import QtQuick
import Quickshell.Io
import Nakar.Parts

// The screensaver of the theme: whether it comes up, what is seen, after how long and when. The desktop keeps it (`nakar desktop saver`).
Column {
    id: root
    required property string bin
    property var now: null               // what the desktop says; null until it answers
    readonly property bool present: now?.present === true
    readonly property var choices: now?.choices ?? []
    signal failed()
    width: parent ? parent.width : 0
    function look() { tell([]); }
    function tell(order) { line = line.concat([order]); next(); }
    function set(change) { now = Object.assign({}, now, change); tell(["set", JSON.stringify(change)]); }
    function choose(id) { now = Object.assign({}, now, { choice: id }); tell(["choose", id]); }
    function try_() { tell(["try"]); }
    property var line: []
    function next() { if (talk.running || !line.length) return; talk.command = [bin, "desktop", "saver"].concat(line[0]); line = line.slice(1); talk.running = true; }
    Process {
        id: talk
        // While there is more to say, what it answers is already old
        stdout: StdioCollector { onStreamFinished: { let r; try { r = JSON.parse(text); } catch (e) { return; } if (!root.line.length) root.now = r; } }
        onExited: code => { if (code && root.now) root.failed(); Qt.callLater(root.next); }
    }
    // the theme may have changed meanwhile
    readonly property bool here: Window.active && visible
    onHereChanged: if (here) look()

    FieldRow { visible: !root.present; text: qsTr("Screensaver"); hint: root.now ? qsTr("The theme you’re using doesn’t bring one") : "" }
    Toggle {
        visible: root.present
        text: qsTr("Screensaver"); hint: qsTr("What the theme shows while nobody is there")
        on: root.now?.on === true; onToggled: root.set({ on: !on })
    }
    Column {
        visible: root.present
        width: parent.width; enabled: root.now?.on === true
        FieldRow {
            visible: root.choices.length > 0; opacity: enabled ? 1 : 0.4
            below: WallpaperPicker { width: parent.width; want: 150; tall: 84; loose: false; list: root.choices.map(c => ({ id: c.id, name: c.name, day: c.picture })); chosen: "theme:" + (root.now?.choice ?? ""); onPicked: id => root.choose(id.slice(6)) }
        }
        FieldRow {
            text: qsTr("After")
            Segments {
                even: true; pad: 8
                options: [1, 2, 5, 10, 30].map(m => ({ id: String(m * 60), label: qsTr("%1 min").arg(m) }))
                current: String(root.now?.wait ?? 120); onPicked: id => root.set({ wait: Number(id) })
            }
        }
        FieldRow {
            text: qsTr("When"); hint: root.now?.always ? "" : qsTr("“Keep awake” is in the quick settings")
            Segments {
                even: true; pad: 10
                options: [{ id: "awake", label: qsTr("While kept awake") }, { id: "always", label: qsTr("Always") }]
                current: root.now?.always ? "always" : "awake"; onPicked: id => root.set({ always: id === "always" })
            }
        }
    }
}

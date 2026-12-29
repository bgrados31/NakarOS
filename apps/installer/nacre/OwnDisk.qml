// The disk shared out by hand: the whole of it on a strip, and under it only what has been chosen.
import QtQuick
import Quickshell
import Nakar.Parts
import "Ink.js" as Ink
import "../Share.js" as Share

Column {
    id: own
    required property var app
    required property var face
    spacing: 16
    readonly property var uses: ({
        root: { name: qsTr("System"), what: qsTr("NakarOS and your programs"), ink: "#ff8a6b" }, home: { name: qsTr("Your files"), what: qsTr("Documents and photos, apart from the system"), ink: "#bda8f7" },
        efi: { name: qsTr("Startup", "installer"), what: qsTr("What the computer opens when it turns on"), ink: "#f7d28a" }, boot: { name: qsTr("Boot menu"), what: qsTr("The versions of NakarOS to start from"), ink: "#f0b8d0" },
        swap: { name: qsTr("Memory reserve"), what: qsTr("For when the memory fills up"), ink: "#7fe0d2" }, data: { name: qsTr("Shared files", "disk"), what: qsTr("A folder for everybody who uses the computer: /data"), ink: "#9cc7ff" }
    })
    readonly property var formats: [{ id: "ext4", name: "ext4", detail: qsTr("The usual one") }, { id: "btrfs", name: "Btrfs", detail: qsTr("Checks what it keeps") }, { id: "xfs", name: "XFS", detail: qsTr("For large files") }]      // untranslated: names
    readonly property var pieces: app.disk ? Share.strip(app.disk, app.leave, app.spaces) : []
    // What is chosen is known by where it starts: the strip is made again with every change
    property real at: -1
    readonly property var chosen: pieces.find(p => p.start === at && p.kind !== "free") || null
    readonly property var space: chosen && chosen.kind === "space" ? chosen.space : null
    readonly property bool needed: !!chosen && chosen.kind === "part" && chosen.part.kind === "efi" && Share.parts(app.disk, app.leave).some(p => p.kind === "windows" || p.kind === "linux")
    function change(with_) { app.spaces = app.spaces.map((s, i) => i === chosen.index ? Object.assign({}, s, with_) : s); }
    function add(start) { const s = Share.next(app.disks, app.disk, app.leave, app.spaces, start); if (s) { app.spaces = app.spaces.concat([s]); at = s.start; } }
    function remove() { if (space) app.spaces = app.spaces.filter((s, i) => i !== chosen.index); else { app.leave = app.leave.concat([chosen.part.path]); face.act("scare"); } at = -1; }
    function size(n) { return n < Share.GIB ? qsTr("%1 MB").arg(Math.round(n / Share.MIB)) : qsTr("%1 GB").arg(face.gb(n)); }
    function called(p) { return p.kind === "space" ? uses[p.space.use].name : p.kind === "free" ? qsTr("Add") : face.pieceName(p.part); }

    Item {
        id: strip
        width: parent.width; height: 92
        // Small ones keep enough room to be pressed; the rest share what is left by their size
        readonly property real least: 58
        readonly property var widths: {
            const n = own.pieces.length, room = width - 6 * (n - 1), all = own.pieces.reduce((t, p) => t + p.size, 0) || 1;
            const small = own.pieces.map(p => p.size / all * room < least), taken = small.filter(x => x).length * least, big = own.pieces.reduce((t, p, i) => t + (small[i] ? 0 : p.size), 0) || 1;
            return own.pieces.map((p, i) => small[i] ? least : p.size / big * (room - taken));
        }
        function x_(i) { let x = 0; for (let k = 0; k < i; k++) x += widths[k] + 6; return x; }
        Repeater {
            model: own.pieces.length
            Tap {
                id: tile
                required property int index
                readonly property var p: own.pieces[index] || { kind: "free", start: 0, size: 0 }
                readonly property bool free: p.kind === "free"
                readonly property bool mine: p.start === own.at && !free
                readonly property color tint: p.kind === "space" ? own.uses[p.space.use].ink : p.kind === "part" && p.part.kind === "windows" ? "#4ea6dc" : "#8fb9be"
                x: strip.x_(index); width: strip.widths[index] || 0; height: parent.height; radius: 20
                name: own.called(p) + ", " + own.size(p.size); role: free ? Accessible.Button : Accessible.RadioButton
                enabled: !free || !!Share.next(own.app.disks, own.app.disk, own.app.leave, own.app.spaces, p.start)
                color: free ? hot ? Ink.over : "transparent" : Qt.alpha(tint, mine ? 0.5 : hot ? 0.36 : p.kind === "space" ? 0.28 : 0.16)
                border { width: mine ? 2 : 1; color: mine ? Ink.foam : free ? Ink.line : Qt.alpha(tint, 0.55) }
                onClicked: free ? own.add(p.start) : own.at = p.start
                readonly property bool narrow: width < 96
                Column {
                    anchors { left: parent.left; right: parent.right; margins: tile.narrow ? 2 : 8; verticalCenter: parent.verticalCenter } spacing: 2
                    VIcon { visible: tile.narrow; anchors.horizontalCenter: parent.horizontalCenter; name: tile.free ? "plus" : tile.p.kind === "space" ? ({ root: "app", home: "folder", efi: "power", boot: "list", swap: "repeat", data: "people" })[tile.p.space.use] : "drive"; size: 18; color: Ink.foam }
                    Line { visible: !tile.narrow; width: parent.width; horizontalAlignment: Text.AlignHCenter; strong: 660; text: own.called(tile.p) }
                    Line { width: parent.width; horizontalAlignment: Text.AlignHCenter; quiet: true; size: tile.narrow ? 12 : 14; text: own.size(tile.p.size) }
                }
            }
        }
        // The border at the end of each space that is made
        Repeater {
            model: own.pieces.length
            MouseArea {
                id: grip
                required property int index
                readonly property var p: own.pieces[index] || { kind: "free" }
                readonly property var after: own.pieces[index + 1] || null
                visible: p.kind === "space" && !!after && after.kind !== "part"
                x: strip.x_(index + 1) - 3 - width / 2; width: 18; height: strip.height; z: 5
                cursorShape: Qt.SplitHCursor; hoverEnabled: true; preventStealing: true
                property real from: 0
                property real end: 0
                property real each: 1
                property int which: -1
                onPressed: m => { from = mapToItem(strip, m.x, 0).x; which = p.index; end = p.start + p.size; each = (p.size + after.size) / Math.max(1, strip.widths[index] + strip.widths[index + 1]); own.at = p.start; }
                onPositionChanged: m => { if (pressed && which >= 0) own.app.spaces = Share.dragged(own.app.disk, own.app.leave, own.app.spaces, which, end + (mapToItem(strip, m.x, 0).x - from) * each); }
                Rectangle { anchors.centerIn: parent; width: 4; height: 34; radius: 2; color: grip.containsMouse || grip.pressed ? Ink.foam : Ink.dim }
            }
        }
    }

    Rectangle {
        id: detail
        width: parent.width; height: 140; radius: 28; color: Ink.fill; border { width: 1; color: Ink.line } z: 20
        Line { visible: !own.chosen; anchors.centerIn: parent; quiet: true; text: own.app.spaces.length ? qsTr("Choose a space to change it") : own.pieces.some(p => p.kind === "free") ? qsTr("Press Add to make the first space") : qsTr("Choose what leaves to make room") }
        Item {
            visible: !!own.chosen; anchors { fill: parent; margins: 20 }
            Column {
                width: parent.width - out.width - 16; spacing: 2
                Line { width: parent.width; title: true; size: 18; text: own.chosen ? own.called(own.chosen) : "" }
                Line { width: parent.width; quiet: true; size: 14; text: !own.chosen ? "" : own.space ? own.uses[own.space.use].what : own.needed ? qsTr("What stays on this disk needs it to start") : own.chosen.part.path.replace("/dev/", "") + (own.chosen.part.used ? ", " + qsTr("%1 GB used").arg(own.face.gb(own.chosen.part.used)) : "") }
            }
            Pill { id: out; anchors.right: parent.right; tall: 42; icon: "trash"; label: qsTr("Remove"); enabled: !own.needed; onClicked: own.remove() }
            Row {
                visible: !!own.space; anchors.bottom: parent.bottom; spacing: 10
                Item { width: use.width; height: 42; Pill { id: use; tall: 42; label: own.space ? own.uses[own.space.use].name : ""; after: "chev"; onClicked: usesList.open = !usesList.open } }
                Field {
                    id: gb
                    width: 130; height: 42; name: qsTr("Size")
                    property string now: own.space ? String(own.space.size < Share.GIB ? Math.round(own.space.size / Share.GIB * 10) / 10 : own.face.gb(own.space.size)) : ""
                    onNowChanged: text = now
                    Component.onCompleted: text = now
                    input.validator: RegularExpressionValidator { regularExpression: /\d{0,5}([.,]\d)?/ }
                    function apply() { const n = Number(text.replace(",", ".")); if (own.space && n > 0 && text !== now) own.app.spaces = own.app.shared(own.chosen.index, n); text = now; }
                    onAccepted: apply()
                    input.onActiveFocusChanged: if (!input.activeFocus) apply()
                    Line { anchors.verticalCenter: parent.verticalCenter; quiet: true; text: qsTr("GB") }
                }
                Pill { visible: !!own.space && own.space.use !== "efi" && own.space.use !== "swap" && own.space.use !== "boot"; tall: 42; label: own.space ? own.formats.find(f => f.id === own.space.format).name : ""; after: "chev"; onClicked: formatsList.open = !formatsList.open }
            }
        }
        Menu0 {
            id: usesList
            x: 20; y: detail.height - 12; width: 300
            rows: Share.USES.map(u => ({ id: u, name: own.uses[u].name, on: !!own.space && own.space.use === u, off: !own.space || own.space.use !== u && (own.app.spaces.some(s => s.use === u) || own.space.size < Share.LEAST[u]) }))
            onPicked: id => own.change({ use: id, format: id === "efi" || id === "swap" || id === "boot" ? "ext4" : own.space.format })
        }
        Menu0 { id: formatsList; x: use.width + 170; y: detail.height - 12; width: 300; rows: own.formats.map(f => Object.assign({ on: !!own.space && own.space.format === f.id }, f)); onPicked: id => own.change({ format: id }) }
    }
    Row {
        anchors.horizontalCenter: parent.horizontalCenter; spacing: 10
        Pill { tall: 42; label: qsTr("Files apart from the system"); enabled: own.pieces.some(p => p.kind === "free" || p.kind === "space"); onClicked: { own.app.spaces = Share.apart(own.app.disks, own.app.disk, own.app.leave); own.at = -1; } }
        Pill { tall: 42; icon: "undo"; label: qsTr("Start over"); enabled: own.app.spaces.length + own.app.leave.length > 0; onClicked: { own.app.spaces = []; own.app.leave = []; own.at = -1; } }
        Pill { tall: 42; icon: "sliders"; label: qsTr("Partition editor"); onClicked: { own.app.minimized = true; Quickshell.execDetached(["partitionmanager"]); } }
        Pill { tall: 42; icon: "refresh"; label: qsTr("Look again"); onClicked: own.app.look() }
    }
    Line { visible: own.app.encrypt; anchors.horizontalCenter: parent.horizontalCenter; quiet: true; size: 14; text: qsTr("Shared out by hand, the disk is not protected with your password") }
}

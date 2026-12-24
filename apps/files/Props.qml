import QtQuick
import Nakar.Parts

// File or folder properties (Alt+Enter): size, location, dates, owner, and permissions.
// Click a permission to toggle it; only if owned by the user.
Dialog {
    id: box
    required property var app
    property var entry: null
    property var p: ({})
    readonly property bool can: !!p.canChmod
    readonly property string octal: p.ok ? (p.mode & 0o777).toString(8).padStart(3, "0") : ""
    readonly property string folderSize: { const i = entry ? app.infos[entry.path] : null; return i && i.ok ? Format.human(i.size) + "  ·  " + Format.plural(i.count, qsTr("item"), qsTr("items")) : qsTr("Calculating…"); }

    function open(e) {
        entry = e; p = {};
        app.engine.run(["props", e.path], r => { if (box.entry === e) box.p = r; });
        if (e.isDir) app.measure(e.path);
        popup();
    }
    function flip(bit) {
        if (!can) return;
        const e = entry, mode = (p.mode ^ bit) & 0o7777;
        app.engine.run(["chmod", e.path, mode.toString(8).padStart(3, "0")], r => {
            if (box.entry !== e) return;
            if (r.ok) p = Object.assign({}, p, { mode: r.mode }); else app.say(r.msg, true);
        });
    }
    title: entry ? entry.name : ""
    subtitle: !entry ? "" : entry.isDir ? qsTr("Folder") : [Kinds.info[entry.cat].one[0] + Kinds.info[entry.cat].one.slice(1).toLowerCase(), p.ctype].filter(x => x).join("  ·  ")
    error: p.ok === false ? qsTr("Can't read: %1").arg(p.msg) : ""
    boxWidth: 520
    buttons: [{ text: qsTr("CLOSE"), act: "close" }]
    enterAct: "close"
    onChosen: close()
    Column {
        width: parent.width; spacing: 12
        visible: box.p.ok === true
        Column {
            width: parent.width
            Repeater {
                model: !box.p.ok ? [] : [
                    [qsTr("SIZE"), box.entry.isDir ? box.folderSize : box.p.size >= 1024 ? qsTr("%1  (%2 bytes)").arg(Format.human(box.p.size)).arg(Number(box.p.size).toLocaleString(Qt.locale(), "f", 0)) : Format.human(box.p.size)],
                    [qsTr("LOCATION"), Format.pretty(Format.parent(box.entry.path), box.app.homeDir)],
                    box.p.link ? [qsTr("POINTS TO"), box.p.broken ? qsTr("%1  (does not exist)").arg(box.p.target) : box.p.target] : null,
                    box.p.birth ? [qsTr("CREATED"), Format.date(box.p.birth)] : null,
                    [qsTr("MODIFIED"), Format.date(box.p.mtime)],
                    [qsTr("LAST USED"), Format.date(box.p.atime)],
                    [qsTr("FROM"), box.p.group !== box.p.owner ? qsTr("%1  ·  group %2").arg(box.p.owner, box.p.group) : box.p.owner]
                ].filter(x => x)
                DataRow { required property var modelData; width: parent.width; name: modelData[0]; value: modelData[1]; stacked: width < 300; nameWidth: 130 }
            }
        }
        Item {
            visible: !box.p.link
            width: parent.width; height: 28
            Title { anchors.bottom: parent.bottom; text: qsTr("PERMISSIONS"); size: 24; color: Theme.cream }
            Title { anchors.bottom: parent.bottom; anchors.right: parent.right; text: box.octal; size: 24; color: Theme.gold }
        }
        Grid {
            id: grid
            visible: !box.p.link
            width: parent.width; columns: 4; opacity: box.can ? 1 : 0.5
            readonly property real first: Math.min(150, width * 0.34)
            readonly property real cell: (width - first) / 3
            // for folders they read differently: list contents, create/delete, and enter
            readonly property var heads: box.entry && box.entry.isDir ? [qsTr("VIEW"), cell < 82 ? qsTr("CHNG.") : qsTr("CHANGE"), qsTr("ENTER")] : cell < 82 ? [qsTr("READ"), qsTr("WRITE", "short"), qsTr("EXEC.")] : [qsTr("READ"), qsTr("WRITE"), qsTr("EXECUTE")]
            Repeater {
                model: [[""].concat(grid.heads)].concat([[qsTr("Owner"), 6], [qsTr("Group"), 3], [qsTr("Others"), 0]].map(w => [w[0], 4 << w[1], 2 << w[1], 1 << w[1]])).reduce((a, r) => a.concat(r), [])
                Item {
                    id: cell
                    required property var modelData
                    required property int index
                    readonly property bool bit: typeof modelData === "number"
                    width: index % 4 ? grid.cell : grid.first; height: 28
                    Text {
                        visible: !cell.bit
                        anchors.verticalCenter: parent.verticalCenter; x: cell.index % 4 ? (parent.width - width) / 2 : 0
                        text: cell.bit ? "" : cell.modelData
                        color: cell.index > 3 ? Theme.cream : Theme.muted; font.family: cell.index > 3 ? Theme.ui : Theme.cond; font.pixelSize: cell.index > 3 ? 14 : 12; font.weight: cell.index > 3 ? Font.Normal : Font.DemiBold
                    }
                    Check { visible: cell.bit; anchors.centerIn: parent; tint: Theme.angular ? Theme.cream : Theme.red; enabled: box.can; opacity: 1; checked: cell.bit && !!(box.p.mode & cell.modelData); onToggled: box.flip(cell.modelData) }
                }
            }
        }
        Text { visible: !box.p.link && !box.can; width: parent.width; wrapMode: Text.Wrap; text: qsTr("Only %1 can change it.").arg(box.p.owner); color: Theme.muted; font.family: Theme.ui; font.pixelSize: 13 }
    }
}

import QtQuick
import Nakar.Parts
import Nakar.Files
import Nakar.Nacre
import ".."

// Files: large icons, list, or columns. In columns, visited parent folders appear on the left.
Item {
    id: files
    required property var app
    property real headroom: 76
    property real footroom: 90
    readonly property alias field: field
    readonly property string mode: app.viewMode

    // ── columnas ──
    readonly property int colW: 226
    readonly property var trail: {
        if (mode !== "columns" || !app.dir) return [];
        const out = [], c = app.crumbs, n = Math.max(0, Math.min(c.length - 1, Math.floor((width - 300) / colW)));
        for (let i = c.length - 1 - n; i < c.length - 1; i++) out.push({ dir: c[i].path, next: c[i + 1].path });
        return out;
    }
    readonly property bool columns: mode === "columns"
    Slab { id: tray; objectName: "wide"; visible: files.columns; radius: 26; x: Theme.rim; y: files.headroom; width: files.width - 2 * Theme.rim; height: files.height - y - Theme.rim }
    Repeater {
        model: files.trail.length
        ColumnList {
            required property int index
            app: files.app; x: tray.x + index * files.colW; y: tray.y + 8; width: files.colW; height: tray.height - 16
            footroom: files.footroom - Theme.rim - 8
            dir: files.trail[index] ? files.trail[index].dir : ""; active: files.trail[index] ? files.trail[index].next : ""
        }
    }

    FilesNacre {
        id: field
        app: files.app; mode: files.mode
        x: files.columns ? tray.x + files.trail.length * files.colW : 0; y: files.columns ? tray.y + 8 : 0
        width: files.columns ? tray.x + tray.width - x : parent.width; height: files.columns ? tray.height - 16 : parent.height
        headroom: files.columns ? 0 : files.headroom; footroom: files.footroom - (files.columns ? Theme.rim + 8 : 0)
        aboveH: intro.height
        above: Loader { id: intro; width: parent ? parent.width : 0; active: files.app.inStart; visible: active; height: item ? item.implicitHeight : 0; sourceComponent: Start { app: files.app; sets: field.sets } }
    }
    Rectangle { visible: field.dropping; x: Theme.rim; y: files.headroom; width: files.width - 2 * Theme.rim; height: files.height - y - Theme.rim; radius: 26; color: Theme.fade(Theme.red, 0.05); border.width: 2; border.color: Theme.fade(Theme.red, 0.55) }

    Blank {
        anchors.centerIn: undefined
        x: field.x + (field.width - width) / 2; y: Math.max(files.headroom + 10, (files.height - height) / 2)
        visible: files.app.listing.ready && files.app.listing.total === 0 && !files.app.inStart
        icon: files.app.listing.query ? "search" : files.app.inTrash ? "trash" : files.app.listing.readable ? files.app.places.icon(files.app.dir) : "eye"
        title: Theme.phrase(files.app.emptyText[0]); text: files.app.emptyText[1]
        action: files.app.writable && !files.app.listing.query ? qsTr("New folder") : ""
        onClicked: files.app.actions.act("mkdir")
    }
}

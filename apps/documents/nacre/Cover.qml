import QtQuick
import QtQuick.Effects
import Nakar.Parts
import Nakar.Files
import Nakar.Nacre
import ".."

// A document on the start page: its first page with a shadow, title below, and reading progress.
Item {
    id: cover
    required property var app
    required property var entry
    readonly property bool picked: app.sel.picked[entry.path] === true
    readonly property bool focused: app.sel.focusPath === entry.path
    readonly property var at: { const p = (app.prefs.get("places") || {})[entry.path]; return p && p.of > 1 ? p : null; }
    readonly property real done: !at ? 0 : at.end ? 1 : at.page / Math.max(1, at.of - 1)
    readonly property string pic: app.listing.picture(entry)
    Slab { anchors.fill: parent; hot: pick.hovered; picked: cover.picked; focused: cover.focused }
    Item {
        id: stage
        x: 18; y: 18; width: parent.width - 36; height: parent.height - 18 - 66
        Item {
            id: art
            anchors.horizontalCenter: parent.horizontalCenter; anchors.bottom: parent.bottom
            readonly property real k: img.status === Image.Ready && img.implicitWidth ? Math.min(stage.width / img.implicitWidth, stage.height / img.implicitHeight) : 0
            width: k ? img.implicitWidth * k : stage.width; height: k ? img.implicitHeight * k : stage.height
            scale: pick.hovered && !Theme.plain ? 1.02 : 1
            transformOrigin: Item.Bottom
            Behavior on scale { NumberAnimation { duration: 160; easing.type: Easing.OutCubic } }
            RectangularShadow { visible: art.k > 0; anchors.fill: img; offset.y: 3; blur: 12; radius: 4; color: Qt.rgba(0, Theme.dark ? 0 : 0.1, Theme.dark ? 0 : 0.14, Theme.dark ? 0.7 : 0.22) }
            Image { id: img; anchors.fill: parent; source: cover.pic; asynchronous: true; sourceSize.width: 420; smooth: true; mipmap: true }
            Rectangle { visible: art.k > 0; anchors.fill: parent; color: "transparent"; border.width: 1; border.color: Theme.dark ? Qt.rgba(1, 1, 1, 0.14) : Qt.rgba(0, 0.1, 0.12, 0.12) }
            Sheet { visible: !art.k; anchors.horizontalCenter: parent.horizontalCenter; anchors.bottom: parent.bottom; height: Math.min(parent.height, parent.width * 1.3); width: height / 1.3; entry: cover.entry }
            // reading progress as water at the bottom of the page
            Rectangle { visible: cover.done > 0; anchors.bottom: parent.bottom; width: parent.width * cover.done; height: 5; color: Theme.red; opacity: 0.9 }
        }
        Rectangle { visible: cover.app.isStarred(cover.entry.path); x: art.x + art.width - 14; y: art.y - 8; width: 24; height: 24; radius: 12; color: Theme.panel; VIcon { anchors.centerIn: parent; name: "star"; size: 15; color: Theme.gold } }
    }
    Column {
        x: 14; width: parent.width - 28; y: stage.y + stage.height + 10; spacing: 1
        Say { width: parent.width; horizontalAlignment: Text.AlignHCenter; elide: Text.ElideMiddle; size: 13; strong: 580; text: Format.stem(cover.entry.name) || cover.entry.name }
        Say { width: parent.width; horizontalAlignment: Text.AlignHCenter; quiet: true; size: 11.5; text: cover.at ? (cover.at.end ? qsTr("%1  ·  Read").arg(cover.entry.suffix.toUpperCase()) : qsTr("%1  ·  Page %2 of %3").arg(cover.entry.suffix.toUpperCase()).arg(cover.at.page + 1).arg(cover.at.of)) : cover.entry.suffix.toUpperCase() }
    }
    Pick { id: pick; app: cover.app; entry: cover.entry; face: art }
    Tip { shown: pick.hovered && !cover.app.sel.boxing; text: [cover.entry.name, cover.entry.meta, Format.human(cover.entry.size)].join("  ·  ") }
}

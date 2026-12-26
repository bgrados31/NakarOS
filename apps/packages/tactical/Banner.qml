import QtQuick
import Nakar.Parts
import ".."

// Header: emblem, format badge in gold, large title, and contents.
Item {
    id: banner
    required property var app
    property bool compact: false
    readonly property var i: app.pack.info
    readonly property bool make: app.mode === "make"
    readonly property bool open: app.mode === "open"
    readonly property color accent: make ? Theme.teal : "#fad663"
    height: compact ? 86 : 104
    Item {
        id: emblem
        visible: !banner.compact && banner.width >= 480
        width: 96; height: 96; anchors.verticalCenter: parent.verticalCenter
        Rectangle { anchors.centerIn: parent; width: 64; height: 64; rotation: 45; color: Theme.fade(banner.accent, 0.12); border.width: 2; border.color: banner.accent }
        VIcon { anchors.centerIn: parent; name: banner.make ? "plus" : "archive"; size: 30; color: banner.accent }
    }
    Column {
        x: emblem.visible ? 120 : 0; width: parent.width - x; anchors.verticalCenter: parent.verticalCenter; spacing: 2
        Row {
            spacing: 10
            Rectangle {
                visible: chip.text !== ""
                width: chip.implicitWidth + 16; height: 20; color: Theme.gold
                Text { id: chip; anchors.centerIn: parent; text: banner.make ? banner.app.make.format.toUpperCase() : banner.i ? banner.i.format.toUpperCase() : ""; color: "#1b1406"; font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.Bold; font.letterSpacing: 0.5 }
            }
            Text { anchors.verticalCenter: parent.verticalCenter; text: banner.make ? qsTr("New archive").toUpperCase() : banner.open ? qsTr("Archive").toUpperCase() : qsTr("Your archives").toUpperCase(); color: Theme.creamA(0.8); font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.Medium; font.letterSpacing: 1.5 }
            Row {
                visible: !!banner.i && banner.i.encrypted && banner.open
                spacing: 4; anchors.verticalCenter: parent.verticalCenter
                VIcon { name: "lock"; size: 12; color: Theme.violet; anchors.verticalCenter: parent.verticalCenter }
                Text { text: qsTr("Password protected").toUpperCase(); color: Theme.violet; font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.Bold; font.letterSpacing: 1 }
            }
        }
        Title { width: parent.width; text: (banner.make ? banner.app.make.name || qsTr("Archive") : banner.open ? banner.app.pack.name : qsTr("Archives")).toUpperCase(); size: banner.compact ? 38 : 58; lineHeight: 0.9 }
        Text {
            width: parent.width; elide: Text.ElideRight
            text: {
                const i = banner.i;
                if (banner.make) return banner.app.make.summary.toUpperCase();
                if (!banner.open) return qsTr("Open an archive or choose files to compress them").toUpperCase();
                if (!i) return banner.app.pack.loading ? qsTr("Opening…").toUpperCase() : "";
                return [Format.plural(i.files, qsTr("file"), qsTr("files")), i.folders ? Format.plural(i.folders, qsTr("folder"), qsTr("folders")) : "", qsTr("%1 inside").arg(Format.human(i.size)), qsTr("%1 compressed").arg(Format.human(i.packed)),
                        i.parts.length > 1 ? qsTr("%1 parts").arg(i.parts.length) : ""].filter(x => x).join("  ·  ").toUpperCase();
            }
            color: Theme.creamA(0.7); font.family: Theme.ui; font.pixelSize: 13; font.weight: Font.DemiBold; font.letterSpacing: 0.8
        }
    }
}

import QtQuick
import Quickshell
import Nakar.Parts
import Nakar.Index

// Every page, standing: icon and name in capitals, by groups. The open one, lit from the left; the pinned ones, with a star.
// At the foot, always one click away, the themes of other people.
Rectangle {
    id: rail
    required property var app
    readonly property int row: app.height < 520 ? 32 : 38
    readonly property var list: {
        const seen = app.visiblePages, out = [{ page: Pages.byId("startup") }];
        for (const g of Pages.groupList()) {
            const own = seen.filter(p => p.group === g.id);
            if (own.length) out.push({ group: g.label }, ...own.map(p => ({ page: p })));
        }
        return out;
    }
    color: Theme.mix(Theme.nav, "#000000", 0.2)
    MouseArea { anchors.fill: parent }

    ListView {
        id: view
        anchors.fill: parent; anchors.topMargin: 8; anchors.bottomMargin: foot.height
        clip: true; boundsBehavior: Flickable.StopAtBounds; model: rail.list
        function show() { const i = rail.list.findIndex(x => x.page && x.page.id === rail.app.pageId); if (i >= 0) positionViewAtIndex(i, ListView.Contain); }
        Connections { target: rail.app; function onPageIdChanged() { Qt.callLater(view.show); } }
        Component.onCompleted: Qt.callLater(show)
        delegate: Item {
            id: it
            required property var modelData
            readonly property var page: modelData.page || null
            readonly property bool on: !!page && page.id === rail.app.pageId
            readonly property bool lit: mouse.containsMouse
            width: view.width; height: page ? rail.row : 32
            Accessible.role: Accessible.PageTab; Accessible.name: page ? page.title : ""
            Text { id: label; visible: !it.page; x: 18; anchors.bottom: parent.bottom; anchors.bottomMargin: 6; text: (it.modelData.group || "").toUpperCase(); color: Theme.muted; font.family: Theme.ui; font.pixelSize: 10; font.weight: Font.Bold; font.letterSpacing: 1.8 }
            Rectangle { visible: !it.page; x: label.x + label.implicitWidth + 10; anchors.verticalCenter: label.verticalCenter; width: Math.max(0, parent.width - x - 14); height: 1; color: Theme.lineA(0.09) }
            Rectangle {
                visible: it.on; x: 6; width: parent.width - 12; height: parent.height
                gradient: Gradient {
                    orientation: Gradient.Horizontal
                    GradientStop { position: 0; color: Theme.fade(Theme.red, 0.2) }
                    GradientStop { position: 0.85; color: Theme.fade(Theme.red, 0.02) }
                    GradientStop { position: 1; color: Theme.fade(Theme.red, 0) }
                }
                Rectangle { width: 3; height: parent.height; color: Theme.red }
            }
            Rectangle { visible: !!it.page && !it.on && it.lit; x: 6; width: parent.width - 12; height: parent.height; color: Theme.lineA(0.06) }
            VIcon { visible: !!it.page; x: 22; anchors.verticalCenter: parent.verticalCenter; name: it.page ? it.page.icon : "home"; size: 17; color: it.on ? Theme.red : it.lit ? Theme.white : Theme.creamA(0.75) }
            Text { visible: !!it.page; x: 52; width: parent.width - x - 30; elide: Text.ElideRight; anchors.verticalCenter: parent.verticalCenter; text: it.page ? Pages.displayTitle(it.page, rail.app.be.hw).toUpperCase() : ""; color: it.on || it.lit ? Theme.white : Theme.creamA(0.82); font.family: Theme.ui; font.pixelSize: 12; font.weight: it.on ? Font.Bold : Font.DemiBold; font.letterSpacing: 1.1 }
            VIcon { visible: !!it.page && rail.app.isPinned(it.page.id); anchors.right: parent.right; anchors.rightMargin: 16; anchors.verticalCenter: parent.verticalCenter; name: "star"; size: 11; color: Theme.gold }
            MouseArea { id: mouse; anchors.fill: parent; enabled: !!it.page; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: rail.app.go(it.page.id, "", true) }
        }
    }
    Rectangle { anchors.right: parent.right; width: 1; height: parent.height; color: Theme.lineA(0.07) }
    Item {
        id: foot
        anchors.bottom: parent.bottom; width: parent.width; height: rail.app.height < 420 ? 0 : 54; visible: height > 0
        Rectangle { width: parent.width; height: 1; color: Theme.lineA(0.09) }
        Rectangle {
            anchors.fill: parent; anchors.margins: 10
            color: hub.containsMouse ? Theme.tile : Theme.lineA(0.05); border.width: 1; border.color: Theme.lineA(hub.containsMouse ? 0.18 : 0.1)
            Row {
                anchors.centerIn: parent; spacing: 8
                VIcon { anchors.verticalCenter: parent.verticalCenter; name: "palette"; size: 14; color: hub.containsMouse ? Theme.red : Theme.muted }
                Text { anchors.verticalCenter: parent.verticalCenter; text: qsTr("More themes").toUpperCase() + "  ↗"; color: hub.containsMouse ? Theme.white : Theme.muted; font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.Bold; font.letterSpacing: 1 }
            }
            MouseArea { id: hub; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: Quickshell.execDetached(rail.app.nakar("app", "themes", "theme")) }
        }
    }
}

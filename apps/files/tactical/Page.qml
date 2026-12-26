import QtQuick
import Nakar.Parts
import Nakar.Files
import ".."

// Folder view, as grouped cards or a list. Behavior lives in Field (Nakar.Files).
Item {
    id: page
    required property var app
    readonly property bool rows: app.listView
    readonly property alias field: field
    readonly property alias view: field.view
    readonly property alias flat: field.flat
    readonly property alias groups: field.groups
    readonly property alias columns: field.columns
    readonly property alias cardW: field.cardW
    readonly property alias cardH: field.cardH
    readonly property int pad: field.pad
    function rectOf(e) { return field.rectOf(e); }
    function scrollTo(y) { field.scrollTo(y); }
    function ensure(p) { field.ensure(p); }
    function middle(e) { return field.middle(e); }

    // list columns by width: type drops first, then date, then size
    readonly property var cols: Layout.plates(cardW)

    // ── list header: click to sort by that column; click again to reverse ──
    Item {
        id: head
        visible: page.rows
        width: parent.width; height: visible ? 30 : 0
        Rectangle { anchors.fill: parent; color: Theme.navA(0.45) }
        Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 1; color: Theme.creamA(0.1) }
        Repeater {
            model: [{ k: "name", label: qsTr("Name").toUpperCase(), at: "nameX", w: "nameW" }, { k: "size", label: qsTr("Size").toUpperCase(), at: "sizeX", w: "sizeW" },
                    { k: "date", label: page.app.inTrash ? qsTr("DELETED") : qsTr("MODIFIED"), at: "dateX", w: "dateW" }, { k: "type", label: qsTr("Type").toUpperCase(), at: "typeX", w: "typeW" }]
            Item {
                id: col
                required property var modelData
                readonly property bool on: page.app.sort.replace("-desc", "") === modelData.k
                visible: modelData.k === "name" || page.cols[modelData.k]
                x: page.pad + page.cols[modelData.at]; width: page.cols[modelData.w]; height: head.height
                Row {
                    anchors.verticalCenter: parent.verticalCenter; spacing: 6
                    x: col.modelData.k === "size" ? col.width - width : 0
                    Text { text: col.modelData.label; color: col.on || colMouse.containsMouse ? Theme.cream : Theme.muted; font.family: Theme.cond; font.weight: Font.DemiBold; font.pixelSize: 12; font.letterSpacing: Theme.angular ? 1.5 : 0.4 }
                    VIcon { visible: col.on; anchors.verticalCenter: parent.verticalCenter; name: "tri"; size: 8; color: Theme.cream; rotation: page.app.sort.endsWith("-desc") ? 90 : -90 }
                }
                MouseArea { id: colMouse; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: page.app.sortByColumn(col.modelData.k) }
            }
        }
    }

    Field {
        id: field
        app: page.app
        anchors.left: parent.left; anchors.right: parent.right; anchors.top: head.bottom; anchors.bottom: parent.bottom
        // a window narrower than a card shrinks it
        readonly property real fit: page.app.zoom * Math.min(1, Math.max(0.25, (width - 2 * pad) / 250))
        pad: page.app.width < 320 ? 8 : 22
        cardW: page.rows ? Math.max(100, width - 2 * pad) : Math.round(250 * fit)
        cardH: Math.round(page.rows ? 34 * page.app.zoom : 100 * fit)
        colGap: page.rows ? 0 : Math.round((Theme.angular ? 34 : 18) * fit)
        rowGap: page.rows ? 0 : Math.round(13 * fit)
        titleH: page.rows ? 0 : Math.round((Theme.angular ? 54 : 44) * fit)
        groupGap: page.rows ? 0 : Math.round(18 * fit)
        boxColor: Theme.angular ? Theme.cream : Theme.red
        cell: page.rows ? rowSlot : cardSlot
        heading: page.rows ? null : title
        Component { id: cardSlot; Slot { id: c; field: page.field; Card { app: page.app; entry: c.entry } } }
        Component { id: rowSlot; Slot { id: r; field: page.field; ListRow { app: page.app; entry: r.entry; cols: page.cols } } }
        Component {
            id: title
            Row {
                required property var modelData
                visible: modelData.title !== ""
                x: modelData.x; y: modelData.y; spacing: 6
                height: Math.round((Theme.angular ? 44 : 36) * field.fit)
                Title { id: word; anchors.bottom: parent.bottom; text: modelData.title; size: 34 * field.fit; color: modelData.sub ? Theme.muted : Theme.cream }
                Text { anchors.top: word.top; anchors.topMargin: 3; text: modelData.count + (modelData.more ? "+" : ""); color: Theme.muted; font.family: Theme.cond; font.weight: Font.DemiBold; font.pixelSize: 13 }
            }
        }
    }
    // items dropped here land in this folder
    Rectangle { visible: field.dropping; anchors.fill: parent; anchors.margins: 6; radius: Theme.radius; color: Theme.creamA(0.03); border.width: 2; border.color: Theme.creamA(0.45) }
    EmptyPage {
        anchors.centerIn: parent; width: Math.min(parent.width - 24, 520)
        visible: page.app.listing.ready && page.app.listing.total === 0
        title: page.app.emptyText[0]; line: page.app.emptyText[1]
    }
}

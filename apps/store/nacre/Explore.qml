import QtQuick
import Nakar.Parts
import Nakar.Nacre
import "../Menus.js" as Menus

// Full catalog, grouped by section.
Item {
    id: page
    required property var app
    property alias foot: grid.foot
    anchors.fill: parent
    CardGrid {
        id: grid
        app: page.app; model: page.app.catItems
        onReached: page.app.loadMoreCategory()
        head: [
            Flickable {
                objectName: "wide"
                width: grid.sets.width; height: 36; contentWidth: kinds.implicitWidth; clip: true; boundsBehavior: Flickable.StopAtBounds
                Segments { id: kinds; options: Menus.categories.map(c => ({ id: c.key, label: c.name, icon: c.icon })); current: page.app.catKey; compact: natural > grid.sets.width && grid.sets.width < 620; onPicked: id => page.app.pickCategory(id) }
            },
            Item { width: 1; height: 16 },
            SectionHead {
                width: grid.sets.width
                text: Menus.nameOf(page.app.catKey); count: Format.plural(page.app.catTotal, qsTr("app"), qsTr("apps"))
                tools: [
                    RoundButton { id: order; size: 30; soft: true; icon: "sort"; label: page.width < 520 ? "" : Menus.orderName(page.app.catSort); tip: qsTr("Sort"); onClicked: page.app.menu.openFrom(order, Menus.orderMenu(page.app), true) },
                    RoundButton { id: which; size: 30; soft: true; on: page.app.catVerified || page.app.catOrigin !== "flathub"; icon: "sliders"; tip: qsTr("Filter by source"); onClicked: page.app.menu.openFrom(which, Menus.originMenu(page.app.catOrigin, page.app.catVerified, "cat"), true) }
                ]
            },
            Notice { visible: page.app.catOrigin === "nix"; objectName: "edge"; width: grid.sets.wide(Math.min(2, grid.sets.n)); icon: "info"; ink: Theme.violet; text: qsTr("Nix packages are mostly terminal tools. They install just for you and can access your files.") },
            Item { visible: page.app.catOrigin === "nix"; width: 1; height: Theme.gutter }
        ]
    }
    Blank { visible: !page.app.catLoading && page.app.ready && page.app.catItems.length === 0; icon: "grid"; title: qsTr("Nothing matches this filter"); text: qsTr("Try another category or clear the filter.") }
}

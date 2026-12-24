import QtQuick
import Nakar.Parts
import Nakar.Nacre
import "../Menus.js" as Menus

// Results shown as you type. If searching for a Windows app, suggests what to use instead.
Item {
    id: page
    required property var app
    property alias foot: grid.foot
    readonly property var res: app.searchRes
    readonly property var twin: res.equivalence
    anchors.fill: parent
    CardGrid {
        id: grid
        app: page.app; plain: true; model: page.res.items || []
        head: [
            Notice {
                visible: !!page.twin
                objectName: "edge"; width: grid.sets.wide(Math.min(2, grid.sets.n))
                icon: "info"
                title: page.twin ? qsTr("Instead of %1").arg(page.twin.title) : ""; text: page.twin ? page.twin.explanation : ""
                strong: true; action: page.twin && page.twin.includedApp ? qsTr("Open %1").arg(page.twin.nameIncluded || "") : ""
                onClicked: page.app.launchNakarApp(page.twin.includedApp)
            },
            Item { visible: !!page.twin; width: 1; height: 24 },
            SectionHead {
                width: grid.sets.width
                text: page.res.corrected ? qsTr("Results for \"%1\"").arg(page.res.corrected) : qsTr("Results"); count: page.app.searchLoading ? qsTr("Searching…") : String(page.res.total || 0)
                tools: RoundButton { id: which; size: 30; soft: true; on: page.app.searchVerified || page.app.searchOrigin !== "all"; icon: "sliders"; tip: qsTr("Filter by source"); onClicked: page.app.menu.openFrom(which, Menus.originMenu(page.app.searchOrigin, page.app.searchVerified, "find"), true) }
            }
        ]
    }
    Blank { visible: !page.app.searchLoading && !(page.res.items || []).length && !page.twin; icon: "search"; title: qsTr("Nothing found with that name"); text: qsTr("Try another word or what you want to do: \"edit photos\", \"watch videos\"…") }
}

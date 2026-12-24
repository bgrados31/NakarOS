import QtQuick
import Nakar.Parts
import Nakar.Nacre
import "../Menus.js" as Menus
import "../FormatStore.js" as FS

// What is installed: how much space it uses, when it was used, and how to remove it.
ScrollPage {
    id: page
    required property var app
    readonly property var d: app.installedData
    readonly property var items: d.items || []
    readonly property var counts: d.counters || ({})
    readonly property var kinds: Menus.libraryFilters.filter(f => f.id === "all" || f.id === app.libFilter || (counts[f.id === "unused" ? "unused" : f.id] || 0) > 0)
    readonly property Columns sets: Columns { width: page.room; want: 330 }
    Column {
        width: parent.width
        SectionHead {
            width: parent.width
            text: qsTr("My apps"); count: [Format.plural(page.counts.all || 0, qsTr("app"), qsTr("apps")), page.width < 420 ? "" : FS.human(page.d.totalBytes)].filter(Boolean).join("  ·  ")
            tools: RoundButton { id: order; size: 30; soft: true; icon: "sort"; label: page.width < 520 ? "" : Menus.libOrderName(page.app.libSort); tip: qsTr("Sort"); onClicked: page.app.menu.openFrom(order, Menus.libOrderMenu(page.app), true) }
        }
        Flickable {
            objectName: "wide"
            visible: page.kinds.length > 2
            width: parent.width; height: 48; contentWidth: seg.implicitWidth; clip: true; boundsBehavior: Flickable.StopAtBounds
            Segments { id: seg; options: page.kinds.map(f => ({ id: f.id, label: f.label })); current: page.app.libFilter; onPicked: id => page.app.setLibFilter(id) }
        }
        Item {
            visible: page.items.length > 0
            width: parent.width; height: page.sets.tall(page.items.length, 124)
            Repeater {
                model: page.items
                WorkCard {
                    id: row
                    required property var modelData
                    required property int index
                    readonly property var job: page.app.jobFor(modelData.id)
                    readonly property bool mine: !modelData.guarded
                    x: page.sets.cellX(index); y: page.sets.cellY(index, height); width: page.sets.w
                    app: page.app; item: modelData; level: job ? (job.progress >= 0 ? job.progress / 100 : -1) : -2
                    detail: job ? FS.opVerb(job.op) : [modelData.origin === "system" ? qsTr("Included with NakarOS") : modelData.origin === "nix" ? qsTr("From Nix") : modelData.origin === "file" ? qsTr("From a file") : "", FS.textUsage(modelData)].filter(Boolean).join("  ·  ") || modelData.summary || ""
                    value: FS.human(modelData.size)
                    RoundButton { visible: !!page.app.updatesMap[row.modelData.id]; on: true; icon: "download"; tip: qsTr("Update"); enabled: !row.job; onClicked: page.app.updateApp(row.modelData) }
                    RoundButton { visible: row.mine; icon: "trash"; danger: true; tip: qsTr("Uninstall"); enabled: !row.job; onClicked: page.app.uninstallApp(row.modelData, false) }
                    RoundButton { soft: true; icon: "play"; label: qsTr("Open"); enabled: !row.job; onClicked: page.app.launchApp(row.modelData) }
                }
            }
        }
        Item {
            visible: !page.items.length && !page.app.libLoading
            width: parent.width; height: Math.max(300, page.height - Theme.under - 120)
            Blank { icon: "app"; title: qsTr("Nothing here yet"); text: page.app.libFilter === "unused" ? qsTr("You have used all your apps in the last month.") : qsTr("Apps you install will appear here."); action: page.app.libFilter === "all" ? qsTr("Search apps") : qsTr("View all"); onClicked: page.app.libFilter === "all" ? page.app.go("start") : page.app.setLibFilter("all") }
        }
    }
}

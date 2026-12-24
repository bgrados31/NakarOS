import QtQuick
import Nakar.Parts
import Nakar.Nacre
import ".."
import "../FormatStore.js" as FS

// What is in progress, what can be updated, and what was done last.
ScrollPage {
    id: page
    required property var app
    readonly property var d: app.updatesData
    readonly property var news: (d.items || []).filter(u => !app.jobFor(u.id))
    readonly property var q: app.queueData
    readonly property var jobs: (q.current ? [q.current] : []).concat(q.pendings || [])
    readonly property var past: q.history || []
    property bool all: false             // full history, not just the latest
    component Pile: Item {               // cards in a grid
        id: pile
        property alias model: these.model
        property alias card: these.delegate
        readonly property Columns sets: Columns { width: pile.width; want: 330 }
        width: parent ? parent.width : 0; height: sets.tall(these.count, 124)
        Repeater { id: these }
    }

    // without a card: what is available and, right next to it, the action
    Item {
        objectName: "edge"
        width: parent.width; height: stack ? words.height + 60 : 56
        readonly property bool stack: width < 480
        readonly property bool some: page.news.length > 0
        Rectangle {
            id: seal
            width: 56; height: 56; radius: 28; color: Theme.fade(parent.some ? Theme.accentText : Theme.teal, 0.16)
            VIcon { anchors.centerIn: parent; name: seal.parent.some ? "download" : "check"; size: 26; color: seal.parent.some ? Theme.accentText : Theme.teal }
        }
        Column {
            id: words
            x: 72; y: parent.stack ? 4 : (parent.height - height) / 2; spacing: 2
            width: Math.min(Math.max(big.implicitWidth, tiny.implicitWidth), parent.width - x - (parent.stack ? 0 : buttons.width + 24))
            Say { id: big; width: parent.width; title: true; size: page.width < 480 ? 19 : 22; text: page.app.updatesLoading ? qsTr("Checking for updates…") : page.news.length ? Format.plural(page.news.length, qsTr("app to update"), qsTr("apps to update")) : qsTr("Everything is up to date") }
            Say { id: tiny; width: parent.width; quiet: true; size: 13; text: page.d.lastCheck > 0 ? qsTr("Last checked %1").arg(FS.dateShort(page.d.lastCheck)) : qsTr("Checked once a day") }
        }
        Row {
            id: buttons
            x: parent.stack ? 72 : words.x + words.width + 24; y: parent.stack ? parent.height - height : (parent.height - height) / 2; spacing: 8
            RoundButton { visible: page.news.length > 0; size: 40; filled: true; label: page.news.length > 1 ? qsTr("Update all") : qsTr("Update"); onClicked: page.app.updateAll() }
            RoundButton { size: 40; soft: true; icon: "refresh"; tip: qsTr("Check now"); enabled: !page.app.updatesLoading; onClicked: page.app.loadUpdates(true) }
        }
    }
    Column {
        visible: page.jobs.length > 0
        width: parent.width
        SectionHead { width: parent.width; text: qsTr("Running"); count: String(page.jobs.length) }
        Pile {
            id: doing
            model: page.jobs
            card: WorkCard {
                id: job
                required property var modelData
                required property int index
                readonly property bool now: index === 0 && !!page.q.current
                x: doing.sets.cellX(index); y: doing.sets.cellY(index, height); width: doing.sets.w
                app: page.app; item: modelData; opens: false; level: now ? (modelData.progress >= 0 ? modelData.progress / 100 : -1) : -2
                detail: now ? FS.opVerb(modelData.op) : qsTr("Waiting in queue")
                value: now ? [modelData.progress >= 0 ? qsTr("%1%").arg(Math.round(modelData.progress)) : "", FS.speed(modelData.speed), FS.eta(modelData.remaining)].filter(Boolean).join("  ·  ") : ""
                RoundButton { icon: "close"; danger: true; tip: qsTr("Cancel"); onClicked: page.app.cancelJob(job.modelData.jobId) }
            }
        }
    }
    Column {
        visible: page.news.length > 0
        width: parent.width
        SectionHead { width: parent.width; text: qsTr("Available updates") }
        Pile {
            id: fresh
            model: page.news
            card: WorkCard {
                id: one
                required property var modelData
                required property int index
                x: fresh.sets.cellX(index); y: fresh.sets.cellY(index, height); width: fresh.sets.w
                app: page.app; item: modelData; value: FS.human(modelData.download)
                detail: modelData.currentVersion && modelData.freshVersion ? qsTr("From %1 to %2", "version").arg(modelData.currentVersion).arg(modelData.freshVersion) : modelData.freshVersion || ""
                RoundButton { soft: true; label: qsTr("Release notes"); visible: !!one.modelData.news; onClicked: page.app.openApp(one.modelData) }
                RoundButton { visible: page.news.length > 1; icon: "download"; soft: true; tip: qsTr("Update"); onClicked: page.app.updateApp(one.modelData) }
            }
        }
    }
    // beside settings, what was done last: both are always present and end together
    Pairs {
        Section {
            title: qsTr("Update settings")
            whole: page.all
            Toggle {
                text: qsTr("Check daily for updates")
                on: page.d.verifyDaily !== false; onToggled: page.app.saveSettings(!!page.d.autoUpdate, page.d.verifyDaily === false)
            }
            Toggle {
                text: qsTr("Update automatically"); hint: qsTr("Only on charger and not on mobile data")
                enabled: page.d.verifyDaily !== false; on: !!page.d.autoUpdate; onToggled: page.app.saveSettings(!page.d.autoUpdate, page.d.verifyDaily !== false)
            }
            PickRow { text: qsTr("Download sources"); value: (page.app.remotes || []).map(r => r.title || r.name).join(", ") || qsTr("None"); onOpened: page.app.openRemotes() }
            FieldRow { text: qsTr("Catalog"); value: page.app.status.appsCatalog ? Format.plural(page.app.status.appsCatalog, qsTr("app"), qsTr("apps")) : ""; RoundButton { size: 32; soft: true; label: qsTr("Refresh"); onClicked: page.app.syncCatalog(true) } }
        }
        Section {
            title: qsTr("Recent activity")
            whole: page.all
            tools: [
                RoundButton { visible: page.past.length > 3; size: 30; soft: true; label: page.all ? qsTr("Show less") : qsTr("Show all"); onClicked: page.all = !page.all },
                RoundButton { visible: page.past.length > 0; size: 30; soft: true; label: qsTr("Clear", "history"); onClicked: page.app.clearHistory() }
            ]
            Item {
                visible: !page.past.length
                width: parent.width; height: 192
                Column {
                    anchors.centerIn: parent; width: parent.width - 40; spacing: 8
                    VIcon { anchors.horizontalCenter: parent.horizontalCenter; name: "clock"; size: 26; color: Theme.muted }
                    Say { width: parent.width; horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap; quiet: true; size: 13; text: qsTr("Apps you install, update, or remove appear here") }
                }
            }
            Repeater {
                model: page.all ? page.past : page.past.slice(0, 3)
                AppRow {
                    id: past
                    required property var modelData
                    readonly property bool bad: modelData.state === "error"
                    inside: true
                    app: page.app; item: modelData; opens: !!modelData.id && modelData.op !== "repair" && modelData.op !== "update_all"
                    detail: modelData.state === "done" ? FS.opDone(modelData.op) : modelData.state === "cancelled" ? qsTr("Canceled") : modelData.error || qsTr("Failed")
                    RoundButton { visible: (past.bad || past.modelData.state === "cancelled") && !!past.modelData.requestDetail; icon: "refresh"; tip: qsTr("Try again"); onClicked: page.app.retryJob(past.modelData.jobId) }
                    VIcon { anchors.verticalCenter: parent.verticalCenter; name: past.modelData.state === "done" ? "check" : "info"; size: 20; color: past.bad ? Theme.danger : past.modelData.state === "done" ? Theme.teal : Theme.muted }
                }
            }
        }
    }
}

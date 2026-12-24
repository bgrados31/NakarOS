import QtQuick
import Nakar.Parts
import Nakar.Nacre
import "../Menus.js" as Menus
import "../FormatStore.js" as FS

// Store in NakarOS: four sections at the top, each app's card, and below, what is currently installing.
Item {
    id: face
    required property var app
    readonly property Item behind: shell.behind
    readonly property real middleX: width / 2
    readonly property bool slim: width < 760
    readonly property var job: app.queueData.current
    readonly property string page: app.detailCard ? "entry" : app.searching ? "search" : app.page === "downloads" ? "updates" : app.page
    readonly property real foot: Theme.rim + (nav.shown ? nav.height + Theme.rim : 0) + (work.shown ? work.height + Theme.rim : 0)
    readonly property int news: (app.updatesData.items || []).length + app.activeJobCount
    readonly property var tabs: [
        { id: "start", label: qsTr("Home"), icon: "home" }, { id: "explore", label: qsTr("Browse"), icon: "grid" },
        { id: "library", label: qsTr("My apps"), icon: "desktop" }, { id: "updates", label: news ? qsTr("Updates  %1").arg(news) : qsTr("Updates", "tab"), icon: "download" }]
    function toastY(h) { return height - h - foot; }
    function focusSearch(t) { find.start(); if (t) find.text = t; }

    Shell {
        id: shell
        Loader { anchors.fill: parent; active: face.app.ready; visible: face.page === "start"; sourceComponent: Start { app: face.app; foot: face.foot } }
        Loader { id: explore; anchors.fill: parent; active: visible || !!item; visible: face.page === "explore"; sourceComponent: Explore { app: face.app; foot: face.foot } }
        Loader { anchors.fill: parent; active: face.page === "library"; sourceComponent: Mine { app: face.app; foot: face.foot } }
        Loader { anchors.fill: parent; active: face.page === "updates"; sourceComponent: News { app: face.app; foot: face.foot } }
        Loader { anchors.fill: parent; active: face.page === "search"; sourceComponent: Search { app: face.app; foot: face.foot } }
        Loader { anchors.fill: parent; active: face.page === "entry"; sourceComponent: Entry { app: face.app; foot: face.foot } }
        Blank {
            visible: face.app.ready && face.page === "start" && !(face.app.homeData.popular || []).length && face.app.homeLoaded
            icon: "store"; title: qsTr("Catalog missing"); text: qsTr("It downloads once, and then you can browse even offline.")
            action: qsTr("Download it"); onClicked: face.app.syncCatalog(true)
        }
        islands: [
            TopBar {
                id: top
                win: face.app; behind: shell.behind
                icon: "store"; back: face.app.canGoBack; onBackClicked: face.app.goBack()
                title: face.app.detailCard ? face.app.appName : face.app.activeCollection ? face.app.activeCollection.title : face.app.searching ? qsTr("Search") : qsTr("Store")
                showTitle: !(face.width < 520 && find.open)
                Item {
                    visible: !face.slim && face.page !== "entry"
                    width: visible ? seg.implicitWidth + 8 : 0; height: 44
                    Glass { anchors.fill: parent; behind: shell.behind }
                    Segments { id: seg; x: 4; y: 4; compact: face.width < 1080; options: face.tabs; current: face.page; onPicked: id => face.app.go(id) }
                }
                tools: [
                    SearchPill {
                        id: find
                        hint: qsTr("Search apps")
                        wide: Math.min(260, face.width * (face.width < 520 ? 0.5 : 0.28))
                        onTextChanged: if (text !== face.app.query) face.app.setQuery(text)
                        onAccepted: { const l = face.app.searchRes.items || []; if (l.length) face.app.openApp(l[0]); else face.app.refocus(); }
                        onDone: face.app.clearSearch()
                        Connections { target: face.app; function onQueryChanged() { if (find.text !== face.app.query) find.text = face.app.query; } }
                    },
                    RoundButton { id: more; icon: "more"; tip: qsTr("More"); onClicked: face.app.menu.openFrom(more, Menus.moreMenu(face.app), true) }
                ]
            },
            ActionBar {
                id: nav
                behind: shell.behind; shown: face.slim && face.page !== "entry"
                Segments { options: face.tabs; compact: true; mini: face.width < 400; pad: face.width < 360 ? 12 : 14; current: face.page; onPicked: id => face.app.go(id) }
            },
            // what is installing, visible on the other pages
            Item {
                id: work
                readonly property bool shown: !!face.job && face.page !== "updates" && !(face.page === "entry" && face.job.id === face.app.detailCard.id)
                visible: shown
                anchors.horizontalCenter: parent.horizontalCenter
                width: Math.min(face.width - 2 * Theme.rim, 440); height: 56
                y: face.height - height - Theme.rim - (nav.shown ? nav.height + Theme.rim : 0)
                Glass { anchors.fill: parent; behind: shell.behind }
                MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: face.app.go("updates") }
                Column {
                    x: 24; width: stop.x - x - 12; anchors.verticalCenter: parent.verticalCenter; spacing: 7
                    Item {
                        width: parent.width; height: 18
                        Say { width: parent.width - much.width - 12; size: 13.5; strong: 640; text: face.job ? FS.opVerb(face.job.op) + " " + face.job.name : "" }
                        Say { id: much; anchors.right: parent.right; quiet: true; size: 13; text: face.job && face.job.progress >= 0 ? qsTr("%1%").arg(Math.round(face.job.progress)) : "" }
                    }
                    Fill { width: parent.width; level: face.job && face.job.progress >= 0 ? face.job.progress / 100 : -1 }
                }
                RoundButton { id: stop; anchors.right: parent.right; anchors.rightMargin: 10; anchors.verticalCenter: parent.verticalCenter; icon: "close"; danger: true; tip: qsTr("Cancel"); onClicked: if (face.job) face.app.cancelJob(face.job.jobId) }
            },
            Notice {
                visible: !!face.app.status.recovery
                width: Math.min(face.width - 2 * Theme.rim, 640); x: (face.width - width) / 2; y: Theme.under
                Glass { z: -1; anchors.fill: parent; radius: 20; behind: shell.behind }
                icon: "info"; ink: Theme.gold; title: qsTr("Something was interrupted")
                text: face.app.status.recovery ? qsTr("Interrupted while working on %1.").arg(face.app.status.recovery.name) : ""
                action: qsTr("Repair"); strong: true; onClicked: face.app.recover("repair")
            }
        ]
    }
}

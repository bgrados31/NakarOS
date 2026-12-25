import QtQuick
import Nakar.Parts
import Nakar.Nacre
import "../Menus.js" as Menus

// Nacre face of Music: glass islands, color tide only in "Now playing" and mini mode (0 % CPU at rest).
Item {
    id: face
    required property var app
    readonly property Item behind: shell.behind
    readonly property real middleX: width / 2
    readonly property bool slim: width < 780
    readonly property bool mini: app.miniMode
    readonly property bool inNow: app.nowPlaying && !mini
    readonly property string activePage: mini ? "mini" : inNow ? "playing" : app.detail ? "detail" : app.searching ? "search" : app.page
    readonly property var tabs: Menus.mainTabs()
    readonly property real foot: Theme.rim + (nav.shown ? nav.height + Theme.rim : 0) + (dock.visible ? dock.height + Theme.rim : 0)

    function toastY(h) { return height - h - foot; }
    function focusSearch(t) { find.start(); if (t) find.text = t; }

    Shell {
        id: shell

        // Cover-art color tide only renders in "Now playing" or mini mode, and only animates while playing (0 % CPU paused/idle).
        Tide {
            anchors.fill: parent
            visible: face.inNow || face.mini
            source: visible ? face.app.currentCoverUrl : ""
            seed: face.app.currentTrack ? (face.app.currentTrack.title || "") : ""
            level: face.app.state && face.app.state.durMs > 0
                 ? Math.min(1, (face.app.state.posMs || 0) / face.app.state.durMs)
                 : (face.app.playing ? 0.55 : 0.35)
            running: visible && face.app.playing
        }

        Loader { anchors.fill: parent; active: face.app.ready && face.activePage === "start"; sourceComponent: Start { app: face.app; foot: face.foot } }
        Loader { anchors.fill: parent; active: face.activePage === "library"; sourceComponent: Library { app: face.app; foot: face.foot } }
        Loader { anchors.fill: parent; active: face.activePage === "radios"; sourceComponent: Radios { app: face.app; foot: face.foot } }
        Loader { anchors.fill: parent; active: face.activePage === "podcasts"; sourceComponent: Podcasts { app: face.app; foot: face.foot } }
        Loader { anchors.fill: parent; active: face.activePage === "search"; sourceComponent: Search { app: face.app; foot: face.foot } }
        Loader { anchors.fill: parent; active: face.activePage === "detail"; sourceComponent: Detail { app: face.app; foot: face.foot } }
        Loader { anchors.fill: parent; active: face.activePage === "playing"; sourceComponent: NowPlaying { app: face.app } }
        Loader { anchors.fill: parent; active: face.activePage === "mini"; sourceComponent: Mini { app: face.app } }

        islands: [
            TopBar {
                id: top
                win: face.app
                behind: shell.behind
                icon: "music"
                back: face.app.canGoBack && !face.mini
                onBackClicked: face.app.goBack()
                title: face.mini ? qsTr("Music")
                     : face.inNow ? qsTr("Now playing")
                     : face.app.detail ? (face.app.detail.title || qsTr("Music"))
                     : face.app.searching ? qsTr("Search")
                     : qsTr("Music")
                showTitle: !(face.width < 520 && find.open)

                Item {
                    visible: !face.slim && !face.inNow && !face.mini && !face.app.detail
                    width: visible ? seg.implicitWidth + 8 : 0
                    height: 44
                    Glass { visible: !Theme.angular; anchors.fill: parent; behind: shell.behind }
                    Segments {
                        id: seg
                        x: 4
                        y: 4
                        compact: face.width < 1080
                        options: face.tabs
                        current: face.app.page
                        onPicked: id => face.app.go(id)
                    }
                }

                tools: [
                    SearchPill {
                        id: find
                        visible: !face.mini && !face.inNow
                        hint: qsTr("Search music, radio, or podcasts")
                        wide: Math.min(280, face.width * (face.width < 520 ? 0.5 : 0.28))
                        onTextChanged: if (text !== face.app.query) face.app.setQuery(text)
                        onAccepted: {
                            if ((face.app.searchSongs || []).length) face.app.playList(face.app.searchSongs, 0, qsTr("Search results"), "search");
                            else face.app.refocus();
                        }
                        onDone: face.app.clearSearch()
                        Connections {
                            target: face.app
                            function onQueryChanged() {
                                if (find.text !== face.app.query) find.text = face.app.query;
                            }
                        }
                    },
                    RoundButton {
                        visible: !face.mini
                        icon: "sliders"
                        on: !!(face.app.audioSettings.eqEnabled || (face.app.audioSettings.crossfadeMs || 0) > 0)
                        tip: qsTr("Sound & equalizer")
                        onClicked: face.app.openAudioDialog()
                    },
                    RoundButton {
                        id: more
                        visible: !face.mini
                        icon: "more"
                        tip: qsTr("More options")
                        onClicked: face.app.menu.openFrom(more, Menus.moreMenu(face.app), true)
                    }
                ]
            },

            Dock {
                id: dock
                app: face.app
                behind: shell.behind
                visible: !!face.app.currentTrack && !face.inNow && !face.mini
                bottomOffset: nav.shown ? nav.height + Theme.rim : 0
            },

            ActionBar {
                id: nav
                behind: shell.behind
                shown: face.slim && !face.inNow && !face.mini && !face.app.detail
                Segments {
                    options: face.tabs
                    compact: true
                    mini: face.width < 400
                    pad: face.width < 360 ? 12 : 14
                    current: face.app.page
                    onPicked: id => face.app.go(id)
                }
            }
        ]
    }
}

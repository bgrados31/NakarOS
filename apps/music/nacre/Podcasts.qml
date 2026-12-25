import QtQuick
import Nakar.Parts
import Nakar.Nacre
import ".."

// Podcasts: search directory, subscribe via RSS URL, view subscribed shows and new episodes.
Page {
    id: page
    required property var app
    readonly property var home: app.homeData || ({})
    readonly property var newEps: home.newEpisodes || []

    // ── search / RSS subscribe bar ──
    Item {
        objectName: "wide"
        width: parent.width
        height: 66
        Slab { objectName: ""; anchors.fill: parent; radius: Theme.r(22) }
        Row {
            x: 16
            anchors.verticalCenter: parent.verticalCenter
            width: parent.width - 32
            spacing: 8

            TextField {
                id: podInput
                width: parent.width - podBtn.width - 8
                hint: qsTr("Search podcasts or paste an RSS URL (https://…)…")
                onAccepted: podBtn.clicked()
            }
            RoundButton {
                id: podBtn
                size: 38
                filled: true
                icon: podInput.text.trim().startsWith("http") ? "plus" : "search"
                label: podInput.text.trim().startsWith("http") ? qsTr("Subscribe") : qsTr("Search")
                onClicked: {
                    const t = podInput.text.trim();
                    if (!t) return;
                    if (t.startsWith("http://") || t.startsWith("https://")) {
                        page.app.subscribePodcast(t);
                        podInput.text = "";
                    } else {
                        page.app.searchPodcasts(t);
                    }
                }
            }
        }
    }

    // ── podcast search results ──
    Column {
        visible: (page.app.podcastResults || []).length > 0
        width: parent.width
        spacing: 12
        SectionHead {
            width: parent.width
            text: qsTr("Results")
            tools: RoundButton { size: 30; label: qsTr("Clear"); onClicked: page.app.podcastResults = [] }
        }
        CardGrid {
            app: page.app
            items: page.app.podcastResults || []
            want: 186
            onPicked: item => page.app.openCollection("podcast", item)
            onPlayPicked: item => page.app.openCollection("podcast", item)
        }
    }

    // ── tus podcasts suscritos ──
    Column {
        visible: (page.app.podcasts || []).length > 0
        width: parent.width
        spacing: 12
        SectionHead {
            width: parent.width
            text: qsTr("Your podcasts")
            tools: RoundButton { size: 32; icon: "refresh"; label: qsTr("Refresh"); onClicked: page.app.refreshPodcasts() }
        }
        CardGrid {
            app: page.app
            items: page.app.podcasts || []
            want: 186
            onPicked: item => page.app.openCollection("podcast", item)
            onPlayPicked: item => page.app.openCollection("podcast", item)
        }
    }

    // ── latest episodes ──
    Column {
        visible: page.newEps.length > 0
        width: parent.width
        spacing: 12
        SectionHead { width: parent.width; text: qsTr("Latest episodes") }
        Item {
            objectName: "wide"
            width: parent.width
            height: epCol.implicitHeight + 16
            Slab { objectName: ""; anchors.fill: parent; radius: Theme.r(24) }
            Column {
                id: epCol
                y: 8
                width: parent.width
                Repeater {
                    model: page.newEps
                    TrackRow {
                        required property var modelData
                        required property int index
                        app: page.app
                        track: modelData
                        index: index
                        showCover: true
                        onActivated: page.app.playTrack(modelData, modelData.album || modelData.title, modelData.podcastId || modelData.id)
                    }
                }
            }
        }
    }

    Item {
        visible: !(page.app.podcasts || []).length && !(page.app.podcastResults || []).length && !page.newEps.length && !page.app.podcastLoading
        width: parent.width
        height: 260
        Blank {
            icon: "mic"
            title: qsTr("No subscribed podcasts yet")
            text: qsTr("Search for a show above or paste an RSS URL to get new episodes and keep your place.")
        }
    }
}

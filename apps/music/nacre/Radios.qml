import QtQuick
import Nakar.Parts
import Nakar.Nacre
import ".."
import "../Menus.js" as Menus

// Internet radio browser (Radio Browser): by name, country, language, and genre.
Page {
    id: page
    required property var app
    readonly property var facets: app.radioFacets || ({ countries: [], languages: [], tags: [] })
    function countryLabel(item) {
        if (!item) return "";
        return Menus.countryName(item.code || "", item.name || "");
    }

    // ── filtros ──
    Item {
        objectName: "wide"
        width: parent.width
        height: filterCol.implicitHeight + 28
        Slab { objectName: ""; anchors.fill: parent; radius: Theme.r(22) }
        Column {
            id: filterCol
            x: 16
            y: 14
            width: parent.width - 32
            spacing: 10

            Row {
                width: parent.width
                spacing: 8
                TextField {
                    id: qBox
                    width: parent.width - goBtn.width - clearBtn.width - 16
                    hint: qsTr("Search stations by name…")
                    text: page.app.radioQuery
                    onAccepted: { page.app.radioQuery = text; page.app.loadRadios(); }
                }
                RoundButton {
                    id: goBtn
                    size: 38
                    filled: true
                    icon: "search"
                    label: qsTr("Search")
                    onClicked: { page.app.radioQuery = qBox.text; page.app.loadRadios(); }
                }
                RoundButton {
                    id: clearBtn
                    size: 38
                    icon: "refresh"
                    tip: qsTr("Clear filters")
                    onClicked: {
                        qBox.text = "";
                        page.app.radioQuery = "";
                        page.app.radioCountry = "";
                        page.app.radioLanguage = "";
                        page.app.radioTag = "";
                        page.app.loadRadios();
                    }
                }
            }

            // Popular genres in a single scrollable row with clickable chips
            Flickable {
                visible: (page.facets.tags || []).length > 0
                width: parent.width
                height: 36
                contentWidth: tagRow.implicitWidth
                contentHeight: 36
                flickableDirection: Flickable.HorizontalFlick
                boundsBehavior: Flickable.StopAtBounds
                clip: true
                Row {
                    id: tagRow
                    spacing: 6
                    Repeater {
                        model: (page.facets.tags || []).slice(0, 18)
                        RoundButton {
                            required property var modelData
                            size: 34
                            soft: true
                            label: modelData.name
                            on: page.app.radioTag === modelData.name
                            onClicked: {
                                page.app.radioTag = page.app.radioTag === modelData.name ? "" : modelData.name;
                                page.app.loadRadios();
                            }
                        }
                    }
                }
            }

            // Popular countries in a single scrollable row, named in the user's language
            Flickable {
                visible: (page.facets.countries || []).length > 0
                width: parent.width
                height: 36
                contentWidth: countryRow.implicitWidth
                contentHeight: 36
                flickableDirection: Flickable.HorizontalFlick
                boundsBehavior: Flickable.StopAtBounds
                clip: true
                Row {
                    id: countryRow
                    spacing: 6
                    Repeater {
                        model: (page.facets.countries || []).slice(0, 18)
                        RoundButton {
                            required property var modelData
                            size: 34
                            soft: true
                            label: page.countryLabel(modelData)
                            on: page.app.radioCountry === (modelData.code || modelData.name)
                            onClicked: {
                                const val = modelData.code || modelData.name;
                                page.app.radioCountry = page.app.radioCountry === val ? "" : val;
                                page.app.loadRadios();
                            }
                        }
                    }
                }
            }
        }
    }

    SectionHead {
        width: parent.width
        text: qsTr("Stations")
        count: page.app.radioLoading ? qsTr("Loading…") : Format.plural((page.app.radioStations || []).length, qsTr("station"), qsTr("stations"))
    }

    CardGrid {
        visible: (page.app.radioStations || []).length > 0
        app: page.app
        items: page.app.radioStations || []
        want: 186
        onPicked: item => page.app.playTrack(item, item.title, item.id)
        onPlayPicked: item => page.app.playTrack(item, item.title, item.id)
    }

    Item {
        visible: !page.app.radioLoading && !(page.app.radioStations || []).length
        width: parent.width
        height: 240
        Blank {
            icon: "wifi"
            title: page.app.offline ? qsTr("Offline: can't stream radio") : qsTr("No stations found")
            text: page.app.offline
                ? qsTr("Live radio requires an internet connection.")
                : qsTr("Try another name, country, or genre.")
        }
    }
}

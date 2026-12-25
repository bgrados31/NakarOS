import QtQuick
import Nakar.Parts
import Nakar.Nacre
import "Menus.js" as Menus

// Audio settings: 10-band equalizer, ReplayGain, crossfade, playback speed, and output device.
Dialog {
    id: dlg
    required property var app
    title: qsTr("Sound & equalizer")
    subtitle: qsTr("Changes apply immediately and are remembered")
    boxWidth: 560
    buttons: [{ text: qsTr("Close"), act: "\u0000no", filled: true }]
    enterAct: "\u0000no"

    readonly property var a: app.audioSettings
    readonly property var bands: (a && a.eqBands && a.eqBands.length === 10) ? a.eqBands : [0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
    readonly property var bandNames: Menus.eqBandLabels()
    readonly property var presets: Menus.eqPresets()
    readonly property var rgOpts: Menus.replayGainOptions()

    onShownChanged: if (shown) app.loadOutputs()

    Column {
        width: parent.width
        spacing: 16

        // ── Ecualizador ──
        Column {
            width: parent.width
            spacing: 10
            Toggle {
                width: parent.width
                text: qsTr("10-band equalizer")
                hint: qsTr("Adjust bass, mids, and treble")
                on: !!(dlg.a && dlg.a.eqEnabled)
                onToggled: dlg.app.setEq(!(dlg.a && dlg.a.eqEnabled), dlg.a.eqPreset || "flat", dlg.bands)
            }
            Flow {
                width: parent.width
                spacing: 6
                visible: !!(dlg.a && dlg.a.eqEnabled)
                Repeater {
                    model: dlg.presets
                    RoundButton {
                        required property var modelData
                        size: 32
                        label: modelData.label
                        on: (dlg.a && dlg.a.eqPreset) === modelData.id
                        onClicked: dlg.app.setEq(true, modelData.id, null)
                    }
                }
            }
            Item {
                visible: !!(dlg.a && dlg.a.eqEnabled)
                width: parent.width
                height: 152
                Row {
                    anchors.fill: parent
                    spacing: 4
                    Repeater {
                        model: 10
                        Item {
                            id: bandCol
                            required property int index
                            readonly property real db: dlg.bands[index] || 0
                            width: Math.floor((parent.width - 36) / 10)
                            height: parent.height
                            Say {
                                anchors.horizontalCenter: parent.horizontalCenter
                                y: 0
                                size: 11
                                quiet: true
                                text: (bandCol.db > 0 ? "+" : "") + Math.round(bandCol.db)
                            }
                            Item {
                                id: track
                                anchors.horizontalCenter: parent.horizontalCenter
                                y: 20
                                width: 24
                                height: 108
                                Rectangle {
                                    anchors.horizontalCenter: parent.horizontalCenter
                                    width: 4
                                    height: parent.height
                                    radius: Theme.r(2)
                                    color: Theme.creamA(0.14)
                                }
                                Rectangle {
                                    anchors.horizontalCenter: parent.horizontalCenter
                                    y: parent.height / 2
                                    width: 10
                                    height: 1
                                    color: Theme.creamA(0.28)
                                }
                                Rectangle {
                                    readonly property real norm: (bandCol.db + 12) / 24
                                    anchors.horizontalCenter: parent.horizontalCenter
                                    y: Math.round((1 - norm) * (parent.height - height))
                                    width: 16
                                    height: 16
                                    radius: Theme.r(8)
                                    color: Theme.accentText
                                }
                                MouseArea {
                                    anchors.fill: parent
                                    cursorShape: Qt.PointingHandCursor
                                    function applyY(my) {
                                        const frac = 1 - Math.max(0, Math.min(1, my / height));
                                        const nextDb = Math.round((frac * 24 - 12) * 2) / 2;
                                        const copy = dlg.bands.slice();
                                        copy[bandCol.index] = nextDb;
                                        dlg.app.setEq(true, "custom", copy);
                                    }
                                    onPressed: m => applyY(m.y)
                                    onPositionChanged: m => { if (pressed) applyY(m.y); }
                                }
                            }
                            Say {
                                anchors.horizontalCenter: parent.horizontalCenter
                                anchors.bottom: parent.bottom
                                size: 11
                                quiet: true
                                text: dlg.bandNames[bandCol.index] || ""
                            }
                        }
                    }
                }
            }
        }

        Rectangle { width: parent.width; height: 1; color: Theme.creamA(0.08) }

        // ── ReplayGain / volumen parejo ──
        Column {
            width: parent.width
            spacing: 8
            Say { size: 14; strong: 640; text: qsTr("Volume leveling (ReplayGain)") }
            Segments {
                even: true
                width: parent.width
                options: dlg.rgOpts
                current: (dlg.a && dlg.a.replayGain) || "track"
                onPicked: id => dlg.app.setReplayGain(id, (dlg.a && dlg.a.replayGainPreamp) || 0)
            }
        }

        // ── Crossfade ──
        Column {
            width: parent.width
            spacing: 6
            Item {
                width: parent.width
                height: 20
                Say { size: 14; strong: 640; text: qsTr("Crossfade") }
                Say {
                    anchors.right: parent.right
                    size: 13
                    quiet: true
                    text: (dlg.a && dlg.a.crossfadeMs > 0) ? qsTr("%1 s").arg((dlg.a.crossfadeMs / 1000).toFixed(1)) : qsTr("Gapless")
                }
            }
            Vessel {
                width: parent.width
                thick: 8
                live: false
                value: ((dlg.a && dlg.a.crossfadeMs) || 0) / 12000
                step: 1 / 12
                onMoved: v => dlg.app.setCrossfade(Math.round(v * 12) * 1000)
            }
        }

        // ── Velocidad ──
        Column {
            width: parent.width
            spacing: 6
            Item {
                width: parent.width
                height: 20
                Say { size: 14; strong: 640; text: qsTr("Playback speed") }
                Say {
                    anchors.right: parent.right
                    size: 13
                    quiet: true
                    text: dlg.app.rateText((dlg.a && dlg.a.rate) || 1.0)
                }
            }
            Row {
                spacing: 6
                Repeater {
                    model: [0.75, 1.0, 1.25, 1.5, 1.75, 2.0]
                    RoundButton {
                        required property real modelData
                        size: 32
                        label: dlg.app.rateText(modelData)
                        on: Math.abs(((dlg.a && dlg.a.rate) || 1.0) - modelData) < 0.02
                        onClicked: dlg.app.setRate(modelData)
                    }
                }
            }
        }

        // ── Audio output ──
        Column {
            width: parent.width
            spacing: 6
            Say { size: 14; strong: 640; text: qsTr("Audio output") }
            Column {
                width: parent.width
                spacing: 4
                Repeater {
                    model: dlg.app.outputs || []
                    Item {
                        id: outRow
                        required property var modelData
                        readonly property bool chosen: ((dlg.a && dlg.a.output) || "auto") === modelData.id
                        width: parent.width
                        height: 40
                        Slab {
                            objectName: ""
                            anchors.fill: parent
                            radius: Theme.r(12)
                            hot: outHover.containsMouse
                            picked: outRow.chosen
                        }
                        MouseArea {
                            id: outHover
                            anchors.fill: parent
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            onClicked: dlg.app.setOutput(outRow.modelData.id)
                        }
                        VIcon {
                            x: 12
                            anchors.verticalCenter: parent.verticalCenter
                            name: "speaker"
                            size: 16
                            color: outRow.chosen ? Theme.accentText : Theme.muted
                        }
                        Say {
                            x: 38
                            width: parent.width - 52
                            anchors.verticalCenter: parent.verticalCenter
                            strong: outRow.chosen ? 640 : 500
                            text: outRow.modelData.name || outRow.modelData.id
                        }
                    }
                }
            }
        }
    }
}

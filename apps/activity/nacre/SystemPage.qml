import QtQuick
import Nakar.Parts
import Nakar.Nacre

// Computer status: CPU, memory, disk, network, GPU, temperature, and battery with last-minute graphs.
Item {
    id: page
    required property var app
    property bool showTech: false

    readonly property var eq: page.app.systemData || ({})
    readonly property var cpu: eq.cpu || ({})
    readonly property var mem: eq.memory || ({})
    readonly property var disk: eq.disk || ({})
    readonly property var net: eq.network || ({})
    readonly property var gpu: eq.graphics || null
    readonly property var temp: eq.temperature || null
    readonly property var bat: eq.battery || null
    readonly property var hist: eq.history || ({})

    Flickable {
        id: flick
        x: Theme.rim
        width: parent.width - 2 * Theme.rim
        height: parent.height
        contentHeight: col.height + Theme.under + Theme.rim
        clip: true
        boundsBehavior: Flickable.StopAtBounds

        Column {
            id: col
            y: Theme.under
            width: flick.width
            spacing: 24

            Notice {
                visible: page.app.errorMsg !== ""
                icon: "info"; ink: Theme.red
                title: qsTr("Could not read system status")
                text: page.app.errorMsg
            }

            Pairs {
                want: 360

                Section {
                    title: qsTr("Processor")
                    count: page.app.pct(page.cpu.usage)
                    FieldRow {
                        text: page.cpu.model || qsTr("Processor")
                        hint: page.cpu.cores ? Format.plural(page.cpu.cores, qsTr("core"), qsTr("cores")) + (page.cpu.frequency_mhz ? " · " + (page.cpu.frequency_mhz / 1000).toFixed(2).replace(".", Qt.locale().decimalPoint) + " GHz" : "") : ""
                        value: page.app.pct(page.cpu.usage)
                        below: Sparkline { values: page.hist.cpu || []; maxValue: 100; ink: Theme.red }
                    }
                }

                Section {
                    title: qsTr("Memory")
                    count: page.app.pct(page.mem.usage_pct)
                    FieldRow {
                        text: qsTr("%1 of %2").arg(page.app.bytesText(page.mem.used)).arg(page.app.bytesText(page.mem.total))
                        hint: qsTr("Available: %1").arg(page.app.bytesText(page.mem.free))
                        value: page.app.pct(page.mem.usage_pct)
                        below: Sparkline { values: page.hist.memory || []; maxValue: 100; ink: Theme.teal }
                    }
                }

                Section {
                    title: qsTr("Disk")
                    count: page.app.rateText(page.disk.total_bps)
                    FieldRow {
                        text: qsTr("Read %1 · Write %2").arg(page.app.rateText(page.disk.reading_bps)).arg(page.app.rateText(page.disk.writing_bps))
                        hint: page.disk.space_total > 0
                            ? qsTr("Used: %1 of %2").arg(page.app.bytesText(page.disk.used_space)).arg(page.app.bytesText(page.disk.space_total))
                            : qsTr("Activity over the last minute")
                        value: page.app.rateText(page.disk.total_bps)
                        below: Sparkline { values: page.hist.disk || []; maxValue: 0; ink: Theme.gold }
                    }
                }

                Section {
                    title: qsTr("Network")
                    count: page.app.rateText(page.net.total_bps)
                    FieldRow {
                        text: qsTr("Down %1 · Up %2").arg(page.app.rateText(page.net.descent_bps)).arg(page.app.rateText(page.net.upload_bps))
                        hint: page.net.iface ? qsTr("Connection: %1").arg(page.net.iface) : qsTr("No traffic right now")
                        value: page.app.rateText(page.net.total_bps)
                        below: Sparkline { values: page.hist.network || []; maxValue: 0; ink: Theme.accentText }
                    }
                }

                Section {
                    visible: page.gpu !== null
                    title: qsTr("Graphics")
                    count: page.gpu && page.gpu.usage !== null && page.gpu.usage !== undefined ? page.app.pct(page.gpu.usage) : ""
                    FieldRow {
                        text: page.gpu ? page.gpu.name : ""
                        hint: page.gpu && page.gpu.vram_total > 0
                            ? qsTr("Graphics memory: %1 of %2").arg(page.app.bytesText(page.gpu.vram_used)).arg(page.app.bytesText(page.gpu.vram_total))
                            : qsTr("Graphics card usage")
                        value: page.gpu && page.gpu.usage !== null && page.gpu.usage !== undefined ? page.app.pct(page.gpu.usage) : qsTr("Active", "gpu")
                        below: Sparkline {
                            visible: page.gpu && page.gpu.usage !== null && page.gpu.usage !== undefined
                            values: page.hist.graphics || []; maxValue: 100; ink: Theme.red
                        }
                    }
                }

                Section {
                    visible: page.temp !== null || page.bat !== null
                    title: qsTr("Temperature & battery")
                    FieldRow {
                        visible: page.temp !== null
                        text: qsTr("Temperature")
                        hint: page.temp && page.temp.maximum_c > page.temp.cpu_c ? qsTr("Peak: %1").arg(page.app.tempText(page.temp.maximum_c)) : qsTr("Processor")
                        value: page.temp ? page.app.tempText(page.temp.cpu_c) : ""
                    }
                    FieldRow {
                        visible: page.bat !== null
                        text: qsTr("Battery")
                        hint: {
                            if (!page.bat) return "";
                            const parts = [page.bat.state];
                            if (page.bat.remaining_minutes) parts.push(page.app.minutesText(page.bat.remaining_minutes));
                            if (page.bat.watts) parts.push(page.bat.watts.toFixed(1).replace(".", Qt.locale().decimalPoint) + " W");
                            return parts.join(" · ");
                        }
                        value: page.bat ? qsTr("%1%").arg(page.bat.level) : ""
                    }
                }

                Section {
                    whole: true
                    title: qsTr("Technical details")
                    tools: [
                        RoundButton {
                            size: 30; soft: true
                            icon: "chev"
                            label: page.showTech ? qsTr("Hide") : qsTr("Show")
                            onClicked: page.showTech = !page.showTech
                        }
                    ]
                    FieldRow {
                        visible: !page.showTech
                        text: qsTr("Uptime, load average, and cached memory")
                        value: page.eq.lit_seg ? page.app.uptimeText(page.eq.lit_seg) : ""
                    }
                    FieldRow {
                        visible: page.showTech
                        text: qsTr("Uptime")
                        value: page.app.uptimeText(page.eq.lit_seg)
                    }
                    FieldRow {
                        visible: page.showTech
                        text: qsTr("Running processes")
                        value: String(page.app.totalProcesses)
                    }
                    FieldRow {
                        visible: page.showTech && !!page.cpu.load
                        text: qsTr("Load average (1, 5, 15 min)")
                        value: page.cpu.load || ""
                    }
                    FieldRow {
                        visible: page.showTech
                        text: qsTr("Cached memory")
                        value: page.app.bytesText(page.mem.cache)
                    }
                    FieldRow {
                        visible: page.showTech && (page.mem.swap_total || 0) > 0
                        text: qsTr("Swap memory")
                        value: qsTr("%1 of %2").arg(page.app.bytesText(page.mem.swap_used)).arg(page.app.bytesText(page.mem.swap_total))
                    }
                    FieldRow {
                        visible: page.showTech && page.temp !== null && !!page.temp.sensor
                        text: qsTr("Primary sensor")
                        value: page.temp ? page.temp.sensor : ""
                    }
                }
            }
        }
    }

    ScrollBar {
        target: flick
        visible: flick.contentHeight > flick.height + 1
        x: parent.width - width - Math.max(0, (Theme.rim - width) / 2)
        y: Theme.under
        height: Math.max(0, parent.height - y - Theme.rim)
    }
}

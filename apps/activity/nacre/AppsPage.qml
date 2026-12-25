import QtQuick
import org.kde.kirigami as Kirigami
import Nakar.Parts
import Nakar.Nacre

// Open apps grouped by program, with collapsible process list, sorting, and safe closing.
Item {
    id: page
    required property var app
    readonly property bool wide: width >= 680
    readonly property bool showDisk: width >= 820
    readonly property real colAction: 124
    readonly property real colDisk: showDisk ? 96 : 0
    readonly property real colMem: wide ? 92 : 0
    readonly property real colCpu: wide ? 86 : 0

    // Content aligned to Theme.rim and Theme.under
    Item {
        id: frame
        x: Theme.rim
        y: Theme.under
        width: parent.width - 2 * Theme.rim
        height: Math.max(0, parent.height - y - Theme.rim)

        Column {
            id: topArea
            width: parent.width
            spacing: 12

            Notice {
                visible: page.app.errorMsg !== ""
                icon: "info"; ink: Theme.danger
                title: qsTr("Action failed")
                text: page.app.errorMsg
            }
            Notice {
                visible: page.app.noticeMsg !== "" && page.app.errorMsg === ""
                icon: "info"; ink: Theme.teal
                title: page.app.noticeMsg
            }

            SectionHead {
                width: parent.width
                text: qsTr("Running apps")
                count: page.app.ready ? Format.plural(page.app.shownGroups, qsTr("app"), qsTr("apps")) : ""
                tools: [
                    RoundButton {
                        size: 32; soft: true
                        icon: page.app.showSystem ? "app" : "eye"
                        label: page.width >= 560 ? (page.app.showSystem ? qsTr("Hide system") : qsTr("Show system")) : ""
                        tip: page.app.showSystem ? qsTr("Hide system processes") : qsTr("Show system processes")
                        onClicked: page.app.showSystem = !page.app.showSystem
                    }
                ]
            }
        }

        // Main list panel (line to line)
        Slab {
            id: panel
            objectName: "wide"
            y: topArea.height + 4
            width: parent.width
            height: Math.max(80, parent.height - y)
            radius: Theme.r(24)

            // Column header aligned with rows
            Item {
                id: header
                x: 8; y: 6
                width: parent.width - 16
                height: 36

                Row {
                    anchors.fill: parent
                    Item {
                        width: parent.width - page.colCpu - page.colMem - page.colDisk - page.colAction
                        height: parent.height
                        SortBtn {
                            anchors.verticalCenter: parent.verticalCenter
                            x: 12
                            label: qsTr("App")
                            active: page.app.sortBy === "name"
                            asc: page.app.sortAsc
                            onClicked: page.app.setSort("name")
                        }
                    }
                    Item {
                        visible: page.wide
                        width: page.colCpu; height: parent.height
                        SortBtn {
                            anchors.verticalCenter: parent.verticalCenter
                            anchors.right: parent.right; anchors.rightMargin: 8
                            label: qsTr("Processor")
                            active: page.app.sortBy === "cpu"
                            asc: page.app.sortAsc
                            onClicked: page.app.setSort("cpu")
                        }
                    }
                    Item {
                        visible: page.wide
                        width: page.colMem; height: parent.height
                        SortBtn {
                            anchors.verticalCenter: parent.verticalCenter
                            anchors.right: parent.right; anchors.rightMargin: 8
                            label: qsTr("Memory")
                            active: page.app.sortBy === "mem"
                            asc: page.app.sortAsc
                            onClicked: page.app.setSort("mem")
                        }
                    }
                    Item {
                        visible: page.showDisk
                        width: page.colDisk; height: parent.height
                        SortBtn {
                            anchors.verticalCenter: parent.verticalCenter
                            anchors.right: parent.right; anchors.rightMargin: 8
                            label: qsTr("Disk")
                            active: page.app.sortBy === "disk"
                            asc: page.app.sortAsc
                            onClicked: page.app.setSort("disk")
                        }
                    }
                    Item {
                        width: page.colAction; height: parent.height
                        SortBtn {
                            visible: !page.wide
                            anchors.verticalCenter: parent.verticalCenter
                            anchors.right: parent.right; anchors.rightMargin: 8
                            label: page.app.sortBy === "mem" ? qsTr("Memory") : qsTr("Processor")
                            active: true
                            asc: page.app.sortAsc
                            onClicked: page.app.setSort(page.app.sortBy === "cpu" ? "mem" : "cpu")
                        }
                    }
                }

                Rectangle {
                    anchors.bottom: parent.bottom
                    x: 8; width: parent.width - 16; height: 1
                    color: Theme.creamA(0.08)
                }
            }

            ListView {
                id: list
                x: 8
                y: header.y + header.height + 4
                width: parent.width - 16
                height: Math.max(0, parent.height - y - 8)
                clip: true
                boundsBehavior: Flickable.StopAtBounds
                model: page.app.rowsModel
                spacing: 2
                reuseItems: true

                delegate: Item {
                    id: row
                    required property int index
                    required property string rowKey
                    required property bool isChild
                    required property string groupId
                    required property int pid
                    required property string name
                    required property string icon
                    required property bool isApp
                    required property real cpu
                    required property real mem
                    required property real diskBps
                    required property int amount
                    required property bool guarded
                    required property string reason
                    required property bool withoutResponse
                    required property bool askingForce
                    required property string health
                    required property int threads
                    required property bool expanded
                    required property string pidsJson

                    readonly property bool selected: page.app.selectedKey === rowKey
                    width: list.width
                    height: isChild ? 42 : (page.wide ? 50 : 58)

                    Rectangle {
                        anchors.fill: parent
                        radius: Theme.r(12)
                        color: row.selected
                            ? Theme.fade(Theme.red, Theme.dark ? 0.20 : 0.12)
                            : rowMouse.containsMouse
                                ? Theme.creamA(0.05)
                                : row.isChild
                                    ? Theme.creamA(0.025)
                                    : "transparent"
                    }

                    MouseArea {
                        id: rowMouse
                        anchors.fill: parent
                        hoverEnabled: true
                        onClicked: {
                            page.app.selectedKey = row.rowKey;
                            if (!row.isChild) page.app.toggleExpand(row.groupId);
                        }
                    }

                    Row {
                        anchors.fill: parent

                        // Columna 1: desplegable + icono + nombre + estado
                        Item {
                            width: parent.width - page.colCpu - page.colMem - page.colDisk - page.colAction
                            height: parent.height

                            // Collapse arrow (on groups)
                            Item {
                                visible: !row.isChild
                                x: 6; anchors.verticalCenter: parent.verticalCenter
                                width: 24; height: 24
                                VIcon {
                                    anchors.centerIn: parent
                                    name: "chev"
                                    size: 14
                                    color: Theme.muted
                                    rotation: row.expanded ? 0 : -90
                                }
                            }

                            // Actual app or process icon
                            Item {
                                visible: !row.isChild
                                x: 34; anchors.verticalCenter: parent.verticalCenter
                                width: 26; height: 26
                                Kirigami.Icon {
                                    anchors.fill: parent
                                    visible: row.icon !== ""
                                    source: row.icon
                                    fallback: "application-x-executable"
                                }
                                VIcon {
                                    anchors.centerIn: parent
                                    visible: row.icon === ""
                                    name: row.guarded ? "shield" : "app"
                                    size: 18
                                    color: row.guarded ? Theme.muted : Theme.cream
                                }
                            }

                            Column {
                                x: row.isChild ? 44 : 70
                                width: Math.max(40, parent.width - x - 8)
                                anchors.verticalCenter: parent.verticalCenter
                                spacing: 1

                                Row {
                                    width: parent.width
                                    spacing: 6
                                    Say {
                                        width: Math.min(implicitWidth, parent.width - (countBadge.visible ? countBadge.width + 6 : 0) - (hangBadge.visible ? hangBadge.width + 6 : 0))
                                        size: row.isChild ? 12.5 : 13.5
                                        strong: row.isChild ? 480 : 600
                                        color: row.withoutResponse ? Theme.danger : Theme.cream
                                        text: row.isChild ? qsTr("%1  ·  PID %2").arg(row.name).arg(row.pid) : row.name
                                    }
                                    Say {
                                        id: countBadge
                                        visible: !row.isChild && row.amount > 1
                                        size: 12; quiet: true
                                        text: "(" + row.amount + ")"
                                    }
                                    Rectangle {
                                        id: hangBadge
                                        visible: row.withoutResponse
                                        anchors.verticalCenter: parent.verticalCenter
                                        height: 18; width: hangTxt.implicitWidth + 12; radius: Theme.r(9)
                                        color: Theme.fade(Theme.danger, Theme.dark ? 0.28 : 0.16)
                                        Say {
                                            id: hangTxt
                                            anchors.centerIn: parent
                                            size: 11; strong: 650; color: Theme.danger
                                            text: qsTr("Not responding")
                                        }
                                    }
                                }

                                // Secondary line: shows CPU · Mem in narrow windows; explains why for protected apps
                                Say {
                                    visible: text !== ""
                                    width: parent.width
                                    size: 11.5; quiet: true
                                    text: {
                                        if (!page.wide) {
                                            const base = qsTr("CPU %1 · %2").arg(page.app.pct(row.cpu)).arg(page.app.bytesText(row.mem));
                                            return row.guarded && row.reason ? base + " · " + row.reason : base;
                                        }
                                        if (row.guarded && row.reason) return row.reason;
                                        if (row.isChild && row.health) return row.health;
                                        return "";
                                    }
                                }
                            }
                        }

                        // Columna 2: Procesador
                        Item {
                            visible: page.wide
                            width: page.colCpu; height: parent.height
                            Say {
                                anchors.verticalCenter: parent.verticalCenter
                                anchors.right: parent.right; anchors.rightMargin: 8
                                size: row.isChild ? 12.5 : 13.5
                                strong: row.cpu >= 15 ? 650 : 500
                                color: row.cpu >= 30 ? Theme.danger : Theme.cream
                                text: page.app.pct(row.cpu)
                            }
                        }

                        // Columna 3: Memoria
                        Item {
                            visible: page.wide
                            width: page.colMem; height: parent.height
                            Say {
                                anchors.verticalCenter: parent.verticalCenter
                                anchors.right: parent.right; anchors.rightMargin: 8
                                size: row.isChild ? 12.5 : 13.5
                                strong: 500
                                text: page.app.bytesText(row.mem)
                            }
                        }

                        // Columna 4: Disco
                        Item {
                            visible: page.showDisk
                            width: page.colDisk; height: parent.height
                            Say {
                                anchors.verticalCenter: parent.verticalCenter
                                anchors.right: parent.right; anchors.rightMargin: 8
                                size: row.isChild ? 12.5 : 13
                                quiet: row.diskBps < 1024
                                text: page.app.rateText(row.diskBps)
                            }
                        }

                        // Column 5: Action (Close / Force close / Protected)
                        Item {
                            width: page.colAction; height: parent.height

                            RoundButton {
                                visible: !row.guarded
                                anchors.verticalCenter: parent.verticalCenter
                                anchors.right: parent.right; anchors.rightMargin: 8
                                size: row.isChild ? 28 : 30
                                soft: true
                                danger: row.askingForce || row.withoutResponse
                                label: row.askingForce ? qsTr("Force") : qsTr("Close")
                                tip: row.askingForce ? qsTr("Force quit %1").arg(row.name) : qsTr("Quit %1").arg(row.name)
                                onClicked: {
                                    let pids = [];
                                    try { pids = JSON.parse(row.pidsJson); } catch (e) {}
                                    page.app.requestClose(row.name, pids, row.askingForce);
                                }
                            }

                            Item {
                                visible: row.guarded
                                anchors.verticalCenter: parent.verticalCenter
                                anchors.right: parent.right; anchors.rightMargin: 10
                                width: protRow.implicitWidth; height: 26
                                Row {
                                    id: protRow
                                    anchors.centerIn: parent; spacing: 5
                                    VIcon { anchors.verticalCenter: parent.verticalCenter; name: "shield"; size: 14; color: Theme.muted }
                                    Say { anchors.verticalCenter: parent.verticalCenter; size: 12; quiet: true; text: qsTr("System") }
                                }
                                MouseArea { id: protHover; anchors.fill: parent; hoverEnabled: true }
                                Tip { shown: protHover.containsMouse && row.reason !== ""; text: row.reason }
                            }
                        }
                    }
                }
            }

            ScrollBar {
                target: list
                visible: list.contentHeight > list.height + 1
                anchors.right: parent.right; anchors.rightMargin: 2
                y: list.y; height: list.height
            }

            Blank {
                visible: page.app.ready && page.app.rowsModel.count === 0
                anchors.centerIn: parent
                icon: "search"
                title: page.app.query ? qsTr("No matches") : qsTr("No apps")
                text: page.app.query
                    ? qsTr("No app matches \"%1\".").arg(page.app.query)
                    : qsTr("No processes to show right now.")
                action: page.app.query ? qsTr("Clear search") : ""
                onClicked: page.app.query = ""
            }
        }
    }

    component SortBtn: Item {
        id: sb
        property string label: ""
        property bool active: false
        property bool asc: false
        signal clicked()
        implicitWidth: sr.implicitWidth + 12
        implicitHeight: 28
        width: implicitWidth; height: implicitHeight
        Rectangle {
            anchors.fill: parent; radius: Theme.r(8)
            color: Theme.creamA(sm.containsMouse ? 0.08 : 0)
        }
        Row {
            id: sr
            anchors.centerIn: parent; spacing: 4
            Say {
                anchors.verticalCenter: parent.verticalCenter
                size: 12.5
                strong: sb.active ? 680 : 550
                color: sb.active ? Theme.cream : Theme.muted
                text: sb.label
            }
            VIcon {
                visible: sb.active
                anchors.verticalCenter: parent.verticalCenter
                name: "chev"; size: 11; color: Theme.cream
                rotation: sb.asc ? 180 : 0
            }
        }
        MouseArea { id: sm; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: sb.clicked() }
    }
}

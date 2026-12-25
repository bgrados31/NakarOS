import QtQuick
import Nakar.Parts
import ".."
import "../FormatStore.js" as FS
import "StoreTheme.js" as ST

// Downloads and live operation queue: SectionHead, accent-striped active job, queued items,
// and history list with CreamButtons.
Item {
    id: root
    required property var app
    readonly property var q: app.queueData || ({ current: null, pendings: [], history: [] })
    readonly property var cur: q.current
    readonly property var pend: q.pendings || []
    readonly property var hist: q.history || []
    readonly property real side: width < 500 ? 10 : 24

    Flickable {
        id: flick
        anchors.fill: parent
        contentWidth: width
        contentHeight: body.implicitHeight + 40
        boundsBehavior: Flickable.StopAtBounds
        maximumFlickVelocity: 5000
        clip: true

        Column {
            id: body
            x: root.side
            y: 0
            width: Math.max(100, flick.width - 2 * root.side)
            spacing: 14

            Item {
                width: parent.width
                height: 64
                SectionHead {
                    anchors.verticalCenter: parent.verticalCenter
                    width: Math.max(80, parent.width - (clrBtn.visible ? clrBtn.width + 16 : 0))
                    title: qsTr("Downloads").toUpperCase()
                    extra: root.app.activeJobCount > 0 ? String(root.app.activeJobCount) : ""
                }
                CreamButton {
                    id: clrBtn
                    visible: root.hist.length > 0
                    anchors.right: parent.right
                    anchors.verticalCenter: parent.verticalCenter
                    width: root.width < 520 ? 132 : 188
                    height: 40
                    dark: true
                    text: qsTr("Clear history").toUpperCase()
                    onClicked: root.app.clearHistory()
                }
            }

            // Active job
            Rectangle {
                visible: !!root.cur
                width: parent.width
                height: curCol.implicitHeight + 24
                color: Theme.navA(0.6)
                border.width: 1
                border.color: Theme.lineA(0.16)
                Rectangle { width: 4; height: parent.height; color: Theme.teal }
                Column {
                    id: curCol
                    anchors.fill: parent
                    anchors.leftMargin: 18; anchors.rightMargin: 14; anchors.topMargin: 12; anchors.bottomMargin: 12
                    spacing: 10
                    Flow {
                        width: parent.width
                        spacing: 12
                        Row {
                            width: parent.width < 420 ? parent.width : Math.max(120, parent.width - cancelBtn.width - 12)
                            spacing: 12
                            AppArt {
                                width: 40; height: 40
                                anchors.verticalCenter: parent.verticalCenter
                                app: root.app
                                sourceUrl: root.cur ? (root.cur.icon || "") : ""
                                fallbackText: root.cur ? (root.cur.name || "?") : ""
                                diamondFallback: true
                                tint: Theme.teal
                            }
                            Column {
                                width: Math.max(60, parent.width - 52)
                                anchors.verticalCenter: parent.verticalCenter
                                spacing: 2
                                Text {
                                    width: parent.width; elide: Text.ElideRight
                                    text: root.cur ? (FS.opVerb(root.cur.op) + " " + root.cur.name).toUpperCase() : ""
                                    color: Theme.cream
                                    font.family: Theme.ui
                                    font.pixelSize: 14
                                    font.weight: Font.Bold
                                    font.letterSpacing: 0.6
                                }
                                Text {
                                    width: parent.width; elide: Text.ElideRight
                                    text: root.cur ? [
                                        root.cur.phase,
                                        root.cur.progress >= 0 ? "%1 %".arg(Math.round(root.cur.progress)) : "",
                                        FS.speed(root.cur.speed),
                                        FS.eta(root.cur.remaining)
                                    ].filter(Boolean).join("  ·  ") : ""
                                    color: Theme.teal
                                    font.family: Theme.ui
                                    font.pixelSize: 12
                                    font.weight: Font.DemiBold
                                }
                            }
                        }
                        CreamButton {
                            id: cancelBtn
                            width: 132; height: 40
                            dark: true
                            text: qsTr("Cancel").toUpperCase()
                            onClicked: if (root.cur) root.app.cancelJob(root.cur.jobId)
                        }
                    }
                    Item {
                        width: parent.width; height: 3
                        Rectangle { anchors.fill: parent; color: Theme.lineA(0.12) }
                        Rectangle {
                            width: parent.width * (root.cur && root.cur.progress >= 0 ? Math.max(0, Math.min(1, root.cur.progress / 100)) : 0.35)
                            height: parent.height
                            color: Theme.teal
                            Behavior on width { NumberAnimation { duration: 200 } }
                        }
                    }
                }
            }

            // Queued operations
            Column {
                visible: root.pend.length > 0
                width: parent.width
                spacing: 6
                SectionHead { width: parent.width; title: qsTr("Waiting in queue").toUpperCase(); extra: String(root.pend.length) }
                Repeater {
                    model: root.pend
                    delegate: Rectangle {
                        id: pItem
                        required property var modelData
                        width: parent.width
                        height: pFlow.implicitHeight + 20
                        color: Theme.navA(0.55)
                        border.width: 1
                        border.color: Theme.lineA(0.1)
                        Rectangle { width: 4; height: parent.height; color: ST.amber(Theme) }
                        Flow {
                            id: pFlow
                            anchors.fill: parent
                            anchors.leftMargin: 18; anchors.rightMargin: 12; anchors.topMargin: 10; anchors.bottomMargin: 10
                            spacing: 12
                            Text {
                                width: parent.width < 360 ? parent.width : Math.max(100, parent.width - qBtn.width - 12)
                                height: 38; verticalAlignment: Text.AlignVCenter; elide: Text.ElideRight
                                text: "%1  ·  %2".arg(pItem.modelData.name).arg(FS.opVerb(pItem.modelData.op).toUpperCase())
                                color: Theme.cream
                                font.family: Theme.ui
                                font.pixelSize: 14
                                font.weight: Font.DemiBold
                            }
                            CreamButton {
                                id: qBtn
                                width: 112; height: 38
                                dark: true
                                text: qsTr("Remove").toUpperCase()
                                onClicked: root.app.cancelJob(pItem.modelData.jobId)
                            }
                        }
                    }
                }
            }

            // Recent history
            Column {
                visible: root.hist.length > 0
                width: parent.width
                spacing: 6
                SectionHead { width: parent.width; title: qsTr("Recent activity").toUpperCase(); extra: String(root.hist.length) }
                Repeater {
                    model: root.hist
                    delegate: Rectangle {
                        id: hItem
                        required property var modelData
                        readonly property bool bad: modelData.state === "error" || modelData.state === "cancelled"
                        width: parent.width
                        height: Math.max(60, hFlow.implicitHeight + 20)
                        color: Theme.navA(0.55)
                        border.width: 1
                        border.color: Theme.lineA(0.1)
                        Rectangle { width: 4; height: parent.height; color: hItem.bad ? Theme.red : Theme.teal }
                        Flow {
                            id: hFlow
                            anchors.fill: parent
                            anchors.leftMargin: 18; anchors.rightMargin: 12; anchors.topMargin: 10; anchors.bottomMargin: 10
                            spacing: 12
                            Row {
                                width: rBtn.visible && parent.width >= 420 ? Math.max(140, parent.width - rBtn.width - 12) : parent.width
                                spacing: 12
                                VIcon {
                                    anchors.verticalCenter: parent.verticalCenter
                                    name: hItem.bad ? "plus" : "check"
                                    rotation: hItem.bad ? 45 : 0
                                    size: 14
                                    color: hItem.bad ? Theme.red : Theme.teal
                                }
                                Column {
                                    width: Math.max(60, parent.width - 28)
                                    anchors.verticalCenter: parent.verticalCenter
                                    spacing: 2
                                    Text {
                                        width: parent.width; elide: Text.ElideRight
                                        text: hItem.modelData.name || ""
                                        color: Theme.cream
                                        font.family: Theme.ui
                                        font.pixelSize: 15
                                        font.weight: Font.DemiBold
                                    }
                                    Text {
                                        width: parent.width; wrapMode: Text.Wrap
                                        text: hItem.modelData.state === "done" ? FS.opDone(hItem.modelData.op)
                                            : (hItem.modelData.error || hItem.modelData.phase || qsTr("Canceled"))
                                        color: hItem.bad ? Theme.red : Theme.teal
                                        font.family: Theme.ui
                                        font.pixelSize: 12
                                        font.weight: Font.Medium
                                    }
                                }
                            }
                            CreamButton {
                                id: rBtn
                                visible: hItem.bad && !!hItem.modelData.requestDetail
                                width: 132; height: 38
                                text: qsTr("Retry").toUpperCase()
                                onClicked: root.app.retryJob(hItem.modelData.jobId)
                            }
                        }
                    }
                }
            }
        }
    }

    EmptyPage {
        visible: !root.cur && root.pend.length === 0 && root.hist.length === 0
        anchors.centerIn: parent
        width: Math.min(440, parent.width - 2 * root.side)
        title: qsTr("Downloads").toUpperCase()
        line: qsTr("Apps you install, update, or remove appear here")
    }

    ScrollBar { target: flick; anchors.right: parent.right; anchors.rightMargin: 2; y: 6; height: parent.height - 12 }
}

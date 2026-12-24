import QtQuick
import Nakar.Parts
import ".."
import "../FormatStore.js" as FS

// Downloads and operation queue in Tactical: real progress, speed, ETA, cancel, and retry.
Item {
    id: root
    required property var app
    readonly property var q: app.queueData || ({ current: null, pendings: [], history: [] })
    readonly property var cur: q.current
    readonly property var pend: q.pendings || []
    readonly property var hist: q.history || []

    Flickable {
        id: flick
        anchors.fill: parent
        contentWidth: width
        contentHeight: body.implicitHeight + 32
        boundsBehavior: Flickable.StopAtBounds
        clip: true

        Column {
            id: body
            x: Theme.rim; y: Theme.rim
            width: flick.width - 2 * Theme.rim
            spacing: 16

            Flow {
                width: parent.width; spacing: 12
                Column {
                    width: clrBtn.visible && parent.width >= 440 ? Math.max(160, parent.width - clrBtn.width - 12) : parent.width
                    spacing: 4
                    Title { width: parent.width; elide: Text.ElideRight; text: "DESCARGAS Y COLA"; color: Theme.white; size: 28 }
                    Text { width: parent.width; wrapMode: Text.Wrap; text: "SIGUEN FUNCIONANDO AUNQUE CIERRES LA VENTANA"; color: Theme.muted; font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.Bold; font.letterSpacing: 0.8 }
                }
                TextButton { id: clrBtn; visible: root.hist.length > 0; text: "LIMPIAR HISTORIAL"; onClicked: root.app.clearHistory() }
            }

            Rectangle {
                visible: !!root.cur
                width: parent.width; height: curCol.implicitHeight + 24
                color: Theme.panel; border.width: 1; border.color: Theme.teal
                Column {
                    id: curCol; anchors.fill: parent; anchors.margins: 12; spacing: 12
                    Flow {
                        width: parent.width; spacing: 12
                        Column {
                            width: parent.width < 400 ? parent.width : Math.max(120, parent.width - cancelBtn.width - 12); spacing: 4
                            Text {
                                width: parent.width; elide: Text.ElideRight
                                text: root.cur ? "%1 · %2".arg(FS.opVerb(root.cur.op).toUpperCase()).arg(root.cur.name.toUpperCase()) : ""
                                color: Theme.white; font.family: Theme.ui; font.pixelSize: 14; font.weight: Font.Bold
                            }
                            Text {
                                width: parent.width; elide: Text.ElideRight
                                text: root.cur ? [
                                    root.cur.phase,
                                    root.cur.progress >= 0 ? "%1 %".arg(Math.round(root.cur.progress)) : "",
                                    FS.speed(root.cur.speed),
                                    FS.eta(root.cur.remaining)
                                ].filter(Boolean).join("  ·  ") : ""
                                color: Theme.teal; font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.DemiBold
                            }
                        }
                        TextButton { id: cancelBtn; text: "CANCELAR"; onClicked: if (root.cur) root.app.cancelJob(root.cur.jobId) }
                    }
                    Bar {
                        width: parent.width; height: 4; tint: Theme.teal
                        value: root.cur && root.cur.progress >= 0 ? root.cur.progress / 100 : 0.35
                    }
                }
            }

            Column {
                visible: root.pend.length > 0
                width: parent.width; spacing: 8
                SectionTitle { width: parent.width; text: "EN ESPERA"; note: String(root.pend.length) }
                Repeater {
                    model: root.pend
                    Rectangle {
                        id: pItem
                        required property var modelData
                        width: parent.width; height: pFlow.implicitHeight + 24; color: Theme.panel; border.width: 1; border.color: Theme.lineA(0.12)
                        Flow {
                            id: pFlow; anchors.fill: parent; anchors.margins: 12; spacing: 12
                            Text {
                                width: parent.width < 360 ? parent.width : Math.max(100, parent.width - qBtn.width - 12)
                                height: 34; verticalAlignment: Text.AlignVCenter; elide: Text.ElideRight
                                text: "%1 · %2".arg(pItem.modelData.name.toUpperCase()).arg(FS.opVerb(pItem.modelData.op).toUpperCase())
                                color: Theme.cream; font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.Bold
                            }
                            TextButton { id: qBtn; text: "QUITAR"; onClicked: root.app.cancelJob(pItem.modelData.jobId) }
                        }
                    }
                }
            }

            Column {
                visible: root.hist.length > 0
                width: parent.width; spacing: 8
                SectionTitle { width: parent.width; text: "HISTORIAL" }
                Repeater {
                    model: root.hist
                    Rectangle {
                        id: hItem
                        required property var modelData
                        readonly property bool bad: modelData.state === "error" || modelData.state === "cancelled"
                        width: parent.width; height: Math.max(56, hFlow.implicitHeight + 24)
                        color: Theme.panel; border.width: 1; border.color: hItem.bad ? Theme.danger : Theme.lineA(0.12)
                        Flow {
                            id: hFlow; anchors.fill: parent; anchors.margins: 12; spacing: 12
                            Row {
                                width: rBtn.visible && parent.width >= 420 ? Math.max(140, parent.width - rBtn.width - 12) : parent.width
                                spacing: 12
                                VIcon { anchors.verticalCenter: parent.verticalCenter; name: hItem.bad ? "close" : "check"; size: 14; color: hItem.bad ? Theme.danger : Theme.teal }
                                Column {
                                    width: Math.max(60, parent.width - 28); anchors.verticalCenter: parent.verticalCenter; spacing: 2
                                    Text { width: parent.width; elide: Text.ElideRight; text: hItem.modelData.name.toUpperCase(); color: Theme.white; font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.Bold }
                                    Text {
                                        width: parent.width; wrapMode: Text.Wrap
                                        text: hItem.modelData.state === "done" ? FS.opDone(hItem.modelData.op) : (hItem.modelData.error || hItem.modelData.phase || "Cancelado")
                                        color: Theme.creamA(0.72); font.family: Theme.ui; font.pixelSize: 12
                                    }
                                }
                            }
                            TextButton {
                                id: rBtn; visible: hItem.bad && !!hItem.modelData.requestDetail
                                text: "REINTENTAR"; filled: true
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
        anchors.centerIn: parent; width: Math.min(440, parent.width - 2 * Theme.rim)
        title: "SIN DESCARGAS"
        line: "Aquí aparecerán tus instalaciones, actualizaciones y reparaciones en tiempo real."
    }

    ScrollBar { target: flick; anchors.right: parent.right; anchors.rightMargin: 2; y: 6; height: parent.height - 12 }
}

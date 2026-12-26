// Windows-style taskbar: launcher, open windows with hover thumbnails, and clock.
import QtQuick
import QtQuick.Layouts
import Quickshell
import org.kde.kirigami as Kirigami
import Nakar.Parts

Rectangle {
    id: root
    required property var nakar
    readonly property var c: nakar.theme.colors
    property var hoveredTask: null       // {row, uuid, title, icon, item}
    color: c.surface
    Rectangle { width: parent.width; height: 1; color: root.c.line }

    function showPreview(info) {
        hideTimer.stop()
        if (!info) { showTimer.stop(); hideTimer.restart(); return }
        if (hoveredTask) { hoveredTask = info; return }
        showTimer.pending = info
        showTimer.restart()
    }
    Timer { id: showTimer; property var pending: null; interval: 360; onTriggered: root.hoveredTask = pending }
    Timer { id: hideTimer; interval: 220; onTriggered: root.hoveredTask = null }

    PopupWindow {
        id: previewPop
        visible: root.hoveredTask !== null
        color: "transparent"
        anchor.window: root.QsWindow.window
        anchor.item: root.hoveredTask ? root.hoveredTask.item : null
        anchor.edges: Edges.Top
        anchor.gravity: Edges.Top
        anchor.margins.bottom: 8
        implicitWidth: 236
        implicitHeight: previewThumb.has ? 174 : 56

        Rectangle {
            anchors.fill: parent
            radius: Math.max(8, root.nakar.theme.radius)
            color: root.c.surface
            border { width: 1; color: root.c.line }
            HoverHandler { onHoveredChanged: if (hovered) hideTimer.stop(); else hideTimer.restart() }

            Item {
                id: headRow
                anchors { left: parent.left; right: parent.right; top: parent.top; margins: 8 }
                height: 30
                Kirigami.Icon { id: pIcon; width: 18; height: 18; anchors.verticalCenter: parent.verticalCenter; source: root.hoveredTask?.icon }
                Text {
                    anchors { left: pIcon.right; leftMargin: 8; right: pClose.left; rightMargin: 6; verticalCenter: parent.verticalCenter }
                    text: root.hoveredTask?.title ?? ""
                    textFormat: Text.PlainText; elide: Text.ElideRight; color: root.c.text
                    font { family: root.nakar.theme.font; pixelSize: 12; weight: Font.Medium }
                }
                Rectangle {
                    id: pClose
                    anchors { right: parent.right; verticalCenter: parent.verticalCenter }
                    width: 24; height: 24; radius: 12
                    color: pCloseArea.containsMouse ? "#d94343" : Qt.alpha(root.c.text, 0.1)
                    VIcon { anchors.centerIn: parent; size: 12; name: "close"; color: pCloseArea.containsMouse ? "#ffffff" : root.c.text }
                    MouseArea {
                        id: pCloseArea
                        anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor
                        onClicked: {
                            if (root.hoveredTask) root.nakar.windows.closeUuid(root.hoveredTask.uuid)
                            root.hoveredTask = null
                        }
                    }
                }
            }

            Rectangle {
                visible: previewThumb.has
                anchors { left: parent.left; right: parent.right; top: headRow.bottom; bottom: parent.bottom; margins: 8; topMargin: 4 }
                radius: Math.max(4, root.nakar.theme.radius - 2)
                clip: true
                color: Qt.alpha(root.c.text, 0.08)
                Loader {
                    id: previewThumb
                    readonly property bool has: status === Loader.Ready && !!item && item.has
                    anchors.fill: parent
                    active: previewPop.visible && root.nakar.quality !== "light"
                    source: active ? root.nakar.windows.thumb : ""
                    onLoaded: {
                        item.nakar = root.nakar
                        item.uuid = Qt.binding(() => root.hoveredTask?.uuid ?? "")
                        item.active = Qt.binding(() => previewPop.visible)
                    }
                }
            }

            MouseArea {
                anchors { fill: parent; topMargin: 38 }
                cursorShape: Qt.PointingHandCursor
                acceptedButtons: Qt.LeftButton | Qt.MiddleButton
                onClicked: e => {
                    if (!root.hoveredTask) return
                    if (e.button === Qt.MiddleButton) root.nakar.windows.closeUuid(root.hoveredTask.uuid)
                    else root.nakar.windows.activateUuid(root.hoveredTask.uuid)
                    root.hoveredTask = null
                }
            }
        }
    }

    RowLayout {
        anchors { fill: parent; leftMargin: 8; rightMargin: 14 }
        spacing: 4
        Rectangle {
            implicitWidth: 40; implicitHeight: 40; radius: root.nakar.theme.radius
            color: start.containsMouse || root.nakar.launcherOpen ? root.c.raised : "transparent"
            Grid {
                anchors.centerIn: parent
                columns: 2; spacing: 2
                Repeater { model: 4; Rectangle { width: 9; height: 9; radius: 1; color: root.c.accent } }
            }
            MouseArea { id: start; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.nakar.toggleLauncher() }
        }
        ListView {
            Layout.fillWidth: true; Layout.fillHeight: true
            orientation: ListView.Horizontal; spacing: 4; clip: true
            model: root.nakar.windows.model
            delegate: Item {
                id: task
                required property var model
                required property int index
                width: 168; height: ListView.view.height
                Rectangle {
                    anchors { fill: parent; topMargin: 4; bottomMargin: 4 }
                    radius: root.nakar.theme.radius
                    color: task.model.IsActive || area.containsMouse ? root.c.raised : "transparent"
                    Kirigami.Icon { id: icon; x: 10; anchors.verticalCenter: parent.verticalCenter; width: 22; height: 22; source: task.model.decoration }
                    Text {
                        anchors { left: icon.right; right: parent.right; margins: 8; verticalCenter: parent.verticalCenter }
                        text: task.model.display; elide: Text.ElideRight; textFormat: Text.PlainText
                        color: root.c.text; font { family: root.nakar.theme.font; pixelSize: 12 }
                    }
                    Rectangle {
                        anchors { bottom: parent.bottom; horizontalCenter: parent.horizontalCenter }
                        width: task.model.IsActive ? 18 : 6; height: 3; radius: 2
                        color: task.model.IsActive ? root.c.accent : root.c.muted
                    }
                }
                MouseArea {
                    id: area
                    anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor
                    acceptedButtons: Qt.LeftButton | Qt.MiddleButton
                    onContainsMouseChanged: {
                        if (containsMouse) {
                            const w = root.nakar.windows.list[task.index]
                            if (w) root.showPreview({ row: task.index, uuid: w.uuid, title: w.title, icon: w.icon, item: task })
                        } else {
                            root.showPreview(null)
                        }
                    }
                    onClicked: e => {
                        root.hoveredTask = null
                        if (e.button === Qt.MiddleButton) root.nakar.windows.close(task.index)
                        else root.nakar.windows.toggle(task.index)
                    }
                }
            }
        }
        // the computer icon opens control center; the clock opens today and notifications
        Rectangle {
            id: status
            readonly property var s: root.nakar.system
            implicitWidth: glyphs.implicitWidth + 20; implicitHeight: 40; radius: root.nakar.theme.radius
            color: statusArea.containsMouse || root.nakar.panel === "control" ? root.c.raised : "transparent"
            Row {
                id: glyphs
                anchors.centerIn: parent; spacing: 10
                VIcon { visible: status.s.network.present; size: 18; color: root.c.text; name: status.s.network.wired ? "cable" : status.s.network.connected ? "wifi" : "wifiOff" }
                VIcon { visible: status.s.sound.present; size: 18; color: root.c.text; name: status.s.sound.muted ? "mute" : "speaker" }
                Text { visible: status.s.battery.present; anchors.verticalCenter: parent.verticalCenter; text: qsTr("%1%").arg(Math.round(status.s.battery.level * 100)); color: root.c.text; font { family: root.nakar.theme.font; pixelSize: 12 } }
                VIcon { visible: !status.s.network.present && !status.s.sound.present && !status.s.battery.present; size: 18; color: root.c.text; name: "sliders" }
            }
            MouseArea { id: statusArea; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.nakar.show("control") }
        }
        Text {
            MouseArea { anchors { fill: parent; margins: -6 } cursorShape: Qt.PointingHandCursor; onClicked: root.nakar.show("today") }
            text: LocalTime.time(root.nakar.clock.date) + "\n" + Qt.locale().toString(root.nakar.clock.date, Qt.locale().dateFormat(Locale.ShortFormat))
            horizontalAlignment: Text.AlignRight
            color: root.c.text; font { family: root.nakar.theme.font; pixelSize: 12 }
        }
    }
}

// Floating corner thumbnail after capturing or recording: copy, save, drag to another app, and annotate.
import QtQuick
import Quickshell
import Quickshell.Wayland
import Nakar.Parts
import Nakar.Nacre

PanelWindow {
    id: root
    required property var nakar
    readonly property var cap: nakar.captureApi
    readonly property var info: cap.toast
    readonly property var c: nakar.theme.colors
    readonly property bool isImage: info !== null && info.kind === "image"
    readonly property bool isVideo: info !== null && info.kind === "video"

    visible: info !== null && !cap.active && !nakar.theme.draws.includes("shots")
    color: "transparent"
    anchors { right: true; bottom: true }
    margins { right: 16; bottom: 96 }
    implicitWidth: 352
    implicitHeight: card.implicitHeight + 4
    WlrLayershell.layer: WlrLayer.Top
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.None
    exclusionMode: ExclusionMode.Ignore

    Rectangle {
        id: card
        width: parent.width
        implicitHeight: col.implicitHeight + 32
        radius: Math.max(16, Math.min(24, root.nakar.theme.radius + 4))
        color: Qt.alpha(root.c.surface, 0.96)
        border { width: 1; color: Qt.alpha(root.c.text, 0.16) }

        HoverHandler {
            onHoveredChanged: {
                if (hovered) root.cap.pauseToast()
                else root.cap.resumeToast()
            }
        }

        Column {
            id: col
            anchors { left: parent.left; right: parent.right; top: parent.top; margins: 16 }
            spacing: 12

            // Cabecera + cerrar
            Item {
                width: parent.width; height: 28
                VIcon {
                    id: headIco; x: 0; anchors.verticalCenter: parent.verticalCenter; size: 18
                    name: root.isVideo ? "video" : root.isImage ? "shot" : "info"
                    color: root.info?.kind === "error" ? Theme.danger : root.c.accent
                }
                Say {
                    anchors { left: headIco.right; leftMargin: 8; right: closeBtn.left; rightMargin: 8; verticalCenter: parent.verticalCenter }
                    size: 13; strong: 640
                    text: root.info?.msg ?? ""
                }
                RoundButton {
                    id: closeBtn
                    anchors { right: parent.right; verticalCenter: parent.verticalCenter }
                    size: 28; icon: "close"; tip: qsTr("Close")
                    onClicked: root.cap.dismissToast()
                }
            }

            // Thumbnail draggable to other apps
            Item {
                visible: root.isImage
                width: parent.width; height: 160
                Rectangle {
                    id: thumbBox
                    anchors.fill: parent
                    radius: Math.max(12, Math.min(16, root.nakar.theme.radius))
                    clip: true
                    color: Qt.alpha(root.c.text, 0.08)
                    border { width: 1; color: Qt.alpha(root.c.text, 0.12) }

                    Image {
                        anchors.fill: parent
                        source: root.isImage && root.info.path ? ("file://" + root.info.path) : ""
                        fillMode: Image.PreserveAspectFit
                        asynchronous: true; cache: false; smooth: true; mipmap: true
                    }

                    // Dimensions label + drag hint
                    Rectangle {
                        anchors { left: parent.left; bottom: parent.bottom; margins: 8 }
                        width: dimLbl.implicitWidth + 16; height: 24; radius: 12
                        color: Qt.rgba(0, 0, 0, 0.72)
                        Say { id: dimLbl; anchors.centerIn: parent; size: 11; strong: 600; color: "#ffffff"; text: qsTr("%1 × %2 · Drag to drop").arg(root.info?.width ?? 0).arg(root.info?.height ?? 0) }
                    }

                    // Native drag & drop to other apps
                    Item {
                        id: dragProxy
                        Drag.dragType: Drag.Automatic
                        Drag.supportedActions: Qt.CopyAction
                        Drag.mimeData: root.info && root.info.path ? ({ "text/uri-list": "file://" + root.info.path + "\r\n" }) : ({})
                    }
                    MouseArea {
                        anchors.fill: parent
                        cursorShape: Qt.OpenHandCursor
                        property real sx: 0
                        property real sy: 0
                        property bool dragged: false
                        onPressed: e => { sx = e.x; sy = e.y; dragged = false }
                        onPositionChanged: e => {
                            if (!dragged && Math.hypot(e.x - sx, e.y - sy) > 8 && root.info?.path) {
                                dragged = true
                                dragProxy.Drag.start()
                            }
                        }
                        onClicked: if (!dragged) root.cap.annotateToast()
                    }
                }
            }

            // What can be done with it: it is already copied and, unless the person prefers otherwise, saved
            Row {
                visible: root.isImage
                width: parent.width
                spacing: 8
                readonly property bool kept: root.info?.saved === true
                readonly property real wide: Math.floor((width - 2 * 36 - 24) / 2)
                RoundButton { width: parent.wide; size: 36; filled: true; icon: "pencil"; label: qsTr("Annotate"); onClicked: root.cap.annotateToast() }
                RoundButton { width: parent.width - parent.wide - 2 * 36 - 24; size: 36; soft: true; icon: "type"; label: qsTr("Copy text"); onClicked: root.cap.readToast() }
                RoundButton { size: 36; soft: true; icon: parent.kept ? "folder" : "save"; tip: parent.kept ? qsTr("Show folder") : qsTr("Save"); onClicked: { if (!parent.kept) return root.cap.saveToast(); Quickshell.execDetached([root.nakar.bin, "show", root.info.path]); root.cap.dismissToast() } }
                RoundButton { size: 36; soft: true; danger: true; icon: "trash"; tip: qsTr("Delete"); onClicked: root.cap.deleteToast() }
            }

            // Buttons for recorded video
            Row {
                visible: root.isVideo
                width: parent.width; spacing: 8
                readonly property real btnW: Math.floor((width - 8) / 2)
                RoundButton { width: parent.btnW; size: 36; filled: true; icon: "play"; label: qsTr("Open video"); onClicked: { Quickshell.execDetached(["xdg-open", root.info.path]); root.cap.dismissToast() } }
                RoundButton { width: parent.width - parent.btnW - 8; size: 36; soft: true; icon: "folder"; label: qsTr("Show folder"); onClicked: { Quickshell.execDetached([root.nakar.bin, "show", root.info.path]); root.cap.dismissToast() } }
            }
        }
    }
}

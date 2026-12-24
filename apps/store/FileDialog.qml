import QtQuick
import Nakar.Parts
import "FormatStore.js" as FS

// Downloaded file sheet: installs .AppImage / .flatpakref / .flatpak, or explains why .exe/.msi/.deb/.rpm do not work and offers alternatives.
Dialog {
    id: dlg
    required property var app
    readonly property var info: app.fileInspect || ({})
    readonly property bool okFile: !!info.supported
    onClosed: app.refocus()
    boxWidth: 540
    title: okFile ? (info.kind === "appimage" ? qsTr("Install AppImage") : qsTr("Install Flatpak package")) : qsTr("This installer doesn't work on NakarOS")
    subtitle: info.path ? Format.baseName(info.path) + (info.size ? "  ·  " + FS.human(info.size) : "") : ""
    buttons: okFile
        ? [{ text: qsTr("CANCEL"), act: "\u0000no" }, { text: qsTr("INSTALL"), act: "install", filled: true }]
        : [{ text: qsTr("CLOSE"), act: "\u0000no", filled: true }]
    enterAct: okFile ? "install" : "\u0000no"
    onChosen: act => {
        if (act === "install") app.installInspectedFile(nameField.visible ? nameField.text.trim() : "");
    }
    onShownChanged: if (shown && info) nameField.text = info.name || ""

    Column {
        width: parent.width
        spacing: 12

        // ── Compatible file (.AppImage / .flatpakref / .flatpak) ──
        Row {
            visible: dlg.okFile
            width: parent.width; spacing: 14
            AppArt {
                width: 56; height: 56
                app: dlg.app
                sourceUrl: dlg.info.icon || ""
                fallbackText: dlg.info.name || "A"
                tint: Theme.accentText
                radius: Theme.angular ? 0 : 14
            }
            Column {
                width: parent.width - 70; anchors.verticalCenter: parent.verticalCenter; spacing: 3
                Text {
                    width: parent.width; elide: Text.ElideRight
                    text: dlg.info.name || ""
                    color: Theme.cream; font.family: Theme.ui; font.pixelSize: 16; font.weight: Font.Bold
                }
                Text {
                    visible: !!dlg.info.version
                    width: parent.width; elide: Text.ElideRight
                    text: qsTr("Version %1").arg(dlg.info.version || "")
                    color: Theme.muted; font.family: Theme.ui; font.pixelSize: 12
                }
                Text {
                    width: parent.width; wrapMode: Text.Wrap
                    text: dlg.info.summary || ""
                    color: Theme.creamA(0.8); font.family: Theme.ui; font.pixelSize: 13
                }
            }
        }

        Column {
            visible: dlg.okFile && dlg.info.kind === "appimage"
            width: parent.width; spacing: 6
            Text { text: qsTr("Name in the app menu"); color: Theme.muted; font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.DemiBold }
            TextField { id: nameField; width: parent.width; onAccepted: dlg.chosen("install"); onCancelled: dlg.close() }
        }

        Rectangle {
            visible: dlg.okFile && !!dlg.info.freshRemote
            width: parent.width; height: warnCol.implicitHeight + 20
            radius: Theme.angular ? 0 : 14
            color: Theme.fade(Theme.gold, 0.12); border.width: 1; border.color: Theme.fade(Theme.gold, 0.45)
            Column {
                id: warnCol; anchors.fill: parent; anchors.margins: 10; spacing: 4
                Text { text: qsTr("Adds a new external source"); color: Theme.gold; font.family: Theme.ui; font.pixelSize: 13; font.weight: Font.Bold }
                Text {
                    width: parent.width; wrapMode: Text.Wrap
                    text: qsTr("This file will install from \"%1\". Continue only if you trust its publisher.").arg(dlg.info.remoteUrl || dlg.info.nameRemote || "")
                    color: Theme.creamA(0.85); font.family: Theme.ui; font.pixelSize: 12
                }
            }
        }

        // ── Unsupported file (.exe / .msi / .deb / .rpm): explanation + alternatives ──
        Rectangle {
            visible: !dlg.okFile
            width: parent.width; height: whyCol.implicitHeight + 22
            radius: Theme.angular ? 0 : 16
            color: Theme.fade(Theme.danger, 0.1); border.width: 1; border.color: Theme.fade(Theme.danger, 0.35)
            Column {
                id: whyCol; anchors.fill: parent; anchors.margins: 11; spacing: 6
                Text {
                    text: qsTr(".%1 format").arg(dlg.info.kind || "")
                    color: Theme.danger; font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.Bold
                }
                Text {
                    width: parent.width; wrapMode: Text.Wrap; lineHeight: 1.25
                    text: dlg.info.reason || ""
                    color: Theme.cream; font.family: Theme.ui; font.pixelSize: 13
                }
            }
        }

        Text {
            visible: !dlg.okFile && !!dlg.info.equivalenceNote
            width: parent.width; wrapMode: Text.Wrap; lineHeight: 1.25
            text: dlg.info.equivalenceNote || ""
            color: Theme.creamA(0.85); font.family: Theme.ui; font.pixelSize: 13
        }

        Column {
            visible: !dlg.okFile && (dlg.info.alternatives || []).length > 0
            width: parent.width; spacing: 8
            Text {
                text: qsTr("Alternatives ready to install on NakarOS")
                color: Theme.accentText; font.family: Theme.ui; font.pixelSize: 13; font.weight: Font.Bold
            }
            Repeater {
                model: (dlg.info.alternatives || []).slice(0, 4)
                Rectangle {
                    id: altRow
                    required property var modelData
                    width: parent.width; height: 56; radius: Theme.angular ? 0 : 14
                    color: altMouse.containsMouse ? Theme.creamA(0.1) : Theme.creamA(0.05)
                    border.width: 1; border.color: Theme.creamA(0.12)
                    Row {
                        anchors.fill: parent; anchors.margins: 8; spacing: 10
                        AppArt { width: 38; height: 38; anchors.verticalCenter: parent.verticalCenter; app: dlg.app; sourceUrl: altRow.modelData.icon || ""; fallbackText: altRow.modelData.name; radius: Theme.angular ? 0 : 10 }
                        Column {
                            width: parent.width - altAction.width - 58; anchors.verticalCenter: parent.verticalCenter; spacing: 2
                            Text { width: parent.width; elide: Text.ElideRight; text: altRow.modelData.name; color: Theme.cream; font.family: Theme.ui; font.pixelSize: 14; font.weight: Font.DemiBold }
                            Text { width: parent.width; elide: Text.ElideRight; text: altRow.modelData.summary || ""; color: Theme.muted; font.family: Theme.ui; font.pixelSize: 12 }
                        }
                        Text {
                            id: altAction
                            anchors.verticalCenter: parent.verticalCenter
                            text: qsTr("View details ›"); color: Theme.accentText; font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.Bold
                        }
                    }
                    MouseArea {
                        id: altMouse; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor
                        onClicked: { dlg.close(); dlg.app.openApp(altRow.modelData); }
                    }
                }
            }
        }
    }
}

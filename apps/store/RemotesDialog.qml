import QtQuick
import Nakar.Parts

// Flatpak sources (repositories) manager: list, enable/disable, remove, and add with a clear warning.
Dialog {
    id: dlg
    required property var app
    onClosed: app.refocus()
    boxWidth: 560
    title: qsTr("Download sources")
    subtitle: qsTr("The apps you install come from these sources.")
    buttons: [{ text: qsTr("CLOSE"), act: "\u0000no", filled: true }]
    enterAct: "\u0000no"

    Column {
        width: parent.width
        spacing: 12

        // List of configured remotes
        Repeater {
            model: dlg.app.remotes
            Rectangle {
                id: remCard
                required property var modelData
                width: parent.width; height: Math.max(58, rCol.implicitHeight + 18)
                radius: Theme.angular ? 0 : 14
                color: Theme.creamA(0.05); border.width: 1; border.color: Theme.creamA(0.12)
                Row {
                    anchors.fill: parent; anchors.margins: 10; spacing: 10
                    Column {
                        id: rCol
                        width: parent.width - (acts.visible ? acts.width + 10 : 0)
                        anchors.verticalCenter: parent.verticalCenter; spacing: 2
                        Row {
                            spacing: 8
                            Text { text: remCard.modelData.title || remCard.modelData.name; color: Theme.cream; font.family: Theme.ui; font.pixelSize: 14; font.weight: Font.DemiBold }
                            Text {
                                anchors.verticalCenter: parent.verticalCenter
                                text: remCard.modelData.scope === "system" ? qsTr("System-wide") : remCard.modelData.disabled ? qsTr("Disabled") : qsTr("Active")
                                color: remCard.modelData.disabled ? Theme.muted : Theme.teal
                                font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.Bold
                            }
                        }
                        Text { width: parent.width; elide: Text.ElideRight; text: remCard.modelData.url || remCard.modelData.name; color: Theme.muted; font.family: Theme.ui; font.pixelSize: 12 }
                    }
                    Row {
                        id: acts
                        visible: remCard.modelData.scope === "user"
                        anchors.verticalCenter: parent.verticalCenter; spacing: 6
                        TextButton {
                            text: remCard.modelData.disabled ? qsTr("ENABLE") : qsTr("DISABLE")
                            onClicked: dlg.app.toggleRemote(remCard.modelData.name, !!remCard.modelData.disabled)
                        }
                        TextButton {
                            text: qsTr("REMOVE")
                            onClicked: dlg.app.removeRemote(remCard.modelData.name)
                        }
                    }
                }
            }
        }

        // Clear warning before adding an external repository
        Rectangle {
            width: parent.width; height: addCol.implicitHeight + 24
            radius: Theme.angular ? 0 : 16
            color: Theme.fade(Theme.gold, 0.09); border.width: 1; border.color: Theme.fade(Theme.gold, 0.35)
            Column {
                id: addCol; anchors.fill: parent; anchors.margins: 12; spacing: 8
                Text { text: qsTr("Add another source"); color: Theme.cream; font.family: Theme.ui; font.pixelSize: 14; font.weight: Font.Bold }
                Text {
                    width: parent.width; wrapMode: Text.Wrap; lineHeight: 1.2
                    text: qsTr("NakarOS doesn't review third-party sources. Only add addresses you trust.")
                    color: Theme.creamA(0.85); font.family: Theme.ui; font.pixelSize: 12
                }
                Row {
                    width: parent.width; spacing: 8
                    TextField { id: rName; width: Math.min(160, parent.width * 0.35); hint: qsTr("Name") }
                    TextField { id: rUrl; width: parent.width - rName.width - 8; hint: qsTr("https://…/file.flatpakrepo") }
                }
                TextButton {
                    anchors.right: parent.right
                    text: qsTr("ADD")
                    filled: true
                    enabled: rName.text.trim() !== "" && rUrl.text.trim().startsWith("http")
                    onClicked: {
                        dlg.app.addRemote(rName.text.trim(), rUrl.text.trim());
                        rName.text = ""; rUrl.text = "";
                    }
                }
            }
        }
    }
}

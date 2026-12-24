import QtQuick
import Nakar.Parts

// History of previous versions (Flatpak commits) to roll back if an update caused problems.
Dialog {
    id: dlg
    required property var app
    onClosed: app.refocus()
    boxWidth: 520
    title: qsTr("Roll back to a previous version")
    subtitle: app.versionsAppName
    buttons: [{ text: qsTr("CLOSE"), act: "\u0000no", filled: true }]
    enterAct: "\u0000no"

    Column {
        width: parent.width
        spacing: 10

        Text {
            visible: dlg.app.versionsLoading
            text: qsTr("Checking version history…")
            color: Theme.muted; font.family: Theme.ui; font.pixelSize: 13
        }
        Text {
            visible: !dlg.app.versionsLoading && (dlg.app.versionsList || []).length === 0
            width: parent.width; wrapMode: Text.Wrap
            text: qsTr("No previous versions available, or no internet connection.")
            color: Theme.muted; font.family: Theme.ui; font.pixelSize: 13
        }
        Repeater {
            model: dlg.app.versionsList || []
            Rectangle {
                id: rowCard
                required property var modelData
                required property int index
                width: parent.width; height: Math.max(54, vCol.implicitHeight + 16)
                radius: Theme.angular ? 0 : 14
                color: Theme.creamA(0.05); border.width: 1; border.color: Theme.creamA(0.12)
                Row {
                    anchors.fill: parent; anchors.margins: 10; spacing: 10
                    Column {
                        id: vCol
                        width: parent.width - back.width - 10; anchors.verticalCenter: parent.verticalCenter; spacing: 2
                        Text {
                            width: parent.width; elide: Text.ElideRight
                            text: rowCard.modelData.subject || qsTr("Version %1").arg(rowCard.modelData.commit.slice(0, 10))
                            color: Theme.cream; font.family: Theme.ui; font.pixelSize: 13; font.weight: Font.DemiBold
                        }
                        Text {
                            width: parent.width; elide: Text.ElideRight
                            text: rowCard.modelData.date ? qsTr("From %1", "date").arg(rowCard.modelData.date.slice(0, 10).split("-").reverse().join("/")) : ""
                            color: Theme.muted; font.family: Theme.ui; font.pixelSize: 11
                        }
                    }
                    TextButton {
                        id: back
                        anchors.verticalCenter: parent.verticalCenter
                        text: rowCard.index === 0 ? qsTr("CURRENT") : qsTr("ROLL BACK")
                        filled: rowCard.index > 0
                        enabled: rowCard.index > 0
                        onClicked: dlg.app.rollbackTo(rowCard.modelData.commit)
                    }
                }
            }
        }
    }
}

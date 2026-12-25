import QtQuick
import Nakar.Parts
import Nakar.Nacre

// Uniform page header: aligned to the left and right edges (`objectName: "edge"`).
Item {
    id: head
    objectName: "edge"
    required property var app
    property string title: ""
    property string subtitle: ""
    property bool resettable: false
    property int modifiedCount: 0
    property bool slim: false
    property alias extra: extraRow.data

    function changesText(n) {
        return n === 1 ? qsTr("1 change") : qsTr("%1 changes").arg(n);
    }

    width: parent ? parent.width : 320
    implicitHeight: col.implicitHeight
    height: implicitHeight

    Column {
        id: col
        width: parent.width
        spacing: 4

        Item {
            width: parent.width
            height: Math.max(titleRow.implicitHeight, btns.visible ? btns.height : 0)

            Rectangle { visible: Theme.angular; width: 3; height: parent.height - 4; anchors.verticalCenter: parent.verticalCenter; color: Theme.red }
            Row {
                id: titleRow
                anchors.left: parent.left
                anchors.leftMargin: Theme.angular ? 15 : 0
                anchors.right: btns.visible ? btns.left : parent.right
                anchors.rightMargin: btns.visible ? 12 : 0
                anchors.verticalCenter: parent.verticalCenter
                spacing: 8

                Say {
                    anchors.verticalCenter: parent.verticalCenter
                    width: Math.min(implicitWidth, parent.width - (modPill.visible ? modPill.width + 8 : 0))
                    title: true
                    size: (head.slim ? 20 : 24) + (Theme.angular ? 9 : 0)
                    text: head.title
                }

                Rectangle {
                    id: modPill
                    visible: head.modifiedCount > 0
                    anchors.verticalCenter: parent.verticalCenter
                    height: 24
                    width: modTxt.implicitWidth + 16
                    radius: Theme.r(12)
                    color: Theme.fade(Theme.red, Theme.dark ? 0.24 : 0.14)
                    Say {
                        id: modTxt
                        anchors.centerIn: parent
                        size: 11
                        strong: 650
                        color: Theme.accentText
                        text: head.changesText(head.modifiedCount)
                    }
                }
            }

            Row {
                id: btns
                visible: (head.app && head.app.pageId !== "startup") || extraRow.children.length > 0
                anchors.right: parent.right
                anchors.verticalCenter: parent.verticalCenter
                spacing: 8

                Row {
                    id: extraRow
                    anchors.verticalCenter: parent.verticalCenter
                    spacing: 8
                }

                RoundButton {
                    visible: head.app && head.app.pageId !== "startup" && head.resettable && head.modifiedCount > 0
                    size: 36
                    soft: true
                    icon: "refresh"
                    label: head.slim ? "" : qsTr("Restore", "defaults")
                    tip: qsTr("Restore factory defaults")
                    onClicked: head.app.actions.act("resetPage")
                }

                RoundButton {
                    visible: head.app && head.app.pageId !== "startup"
                    size: 36
                    soft: true
                    on: head.app && head.app.isPinned(head.app.pageId)
                    icon: head.app && head.app.isPinned(head.app.pageId) ? "star" : "starLine"
                    tip: head.app && head.app.isPinned(head.app.pageId) ? qsTr("Unpin from Home (Ctrl+D)") : qsTr("Pin to Home (Ctrl+D)")
                    onClicked: head.app.actions.act("pin")
                }
            }
        }

        Say {
            visible: head.subtitle !== ""
            width: parent.width
            wrapMode: Text.Wrap
            maximumLineCount: 2
            quiet: true
            size: 13
            text: head.subtitle
        }
    }
}

import QtQuick
import Nakar.Parts
import Nakar.Widgets

WidgetCard {
    id: root
    readonly property bool light: w.nakar.quality === "light"
    readonly property real esc: Math.max(0.7, Math.min(2, Math.min(width / 320, height / 184)))
    margin: Math.round(16 * Math.min(1.25, Math.max(0.75, esc)))

    Item {
        id: bbox
        anchors.fill: parent
        readonly property real gap: Math.round(8 * root.esc)
        readonly property real tallCab: Math.round(28 * root.esc)
        readonly property real noticesTall: Math.round(36 * root.esc)

        // Header with button to open Clock
        Item {
            id: cab
            width: parent.width; height: bbox.tallCab

            Text {
                anchors { left: parent.left; right: btnClock.left; rightMargin: Math.round(8 * root.esc); verticalCenter: parent.verticalCenter }
                text: qsTr("Up Next")
                color: root.c.text
                elide: Text.ElideRight
                font { family: root.family; pixelSize: Math.round(15 * root.esc); weight: 700 }
            }

            Rectangle {
                id: btnClock
                anchors { right: parent.right; verticalCenter: parent.verticalCenter }
                height: Math.round(26 * root.esc)
                width: clockRow.implicitWidth + Math.round(16 * root.esc)
                radius: height / 2
                color: maClock.containsMouse ? Theme.fade(root.c.accent, 0.24) : Theme.fade(root.c.accent, 0.14)
                Behavior on color { enabled: !root.light; ColorAnimation { duration: 120 } }

                Row {
                    id: clockRow
                    anchors.centerIn: parent
                    spacing: Math.round(5 * root.esc)
                    VIcon {
                        anchors.verticalCenter: parent.verticalCenter
                        name: "clock"
                        size: Math.round(13 * root.esc)
                        color: root.c.accent
                    }
                    Text {
                        anchors.verticalCenter: parent.verticalCenter
                        text: qsTr("Clock")
                        color: root.c.accent
                        font { family: root.family; pixelSize: Math.round(11 * root.esc); weight: 650 }
                    }
                }
                MouseArea {
                    id: maClock
                    anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor
                    onClicked: root.w.openClock()
                }
            }
        }

        // Center: next alarm and timers
        Column {
            id: center
            anchors {
                left: parent.left; right: parent.right
                top: cab.bottom; topMargin: bbox.gap
                bottom: foot.top; bottomMargin: bbox.gap
            }
            spacing: Math.round(6 * root.esc)
            clip: true

            // Next alarm
            Rectangle {
                width: parent.width
                height: Math.min(parent.height, Math.round(42 * root.esc))
                radius: Math.min(root.w.nakar.theme.radius, Math.round(14 * root.esc))
                color: Theme.fade(root.c.raised, 0.78)
                border { width: 1; color: Theme.fade(root.c.text, root.w.nakar.theme.night ? 0.12 : 0.08) }

                Row {
                    anchors { fill: parent; leftMargin: Math.round(10 * root.esc); rightMargin: Math.round(10 * root.esc) }
                    spacing: Math.round(10 * root.esc)

                    Rectangle {
                        id: icAlarm
                        width: Math.round(26 * root.esc); height: width; radius: width / 2
                        anchors.verticalCenter: parent.verticalCenter
                        color: root.w.hasAlarm ? root.c.accent : Theme.fade(root.c.text, 0.09)
                        VIcon {
                            anchors.centerIn: parent
                            name: "bell"
                            size: Math.round(14 * root.esc)
                            color: root.w.hasAlarm ? root.c.onAccent : root.c.muted
                        }
                    }

                    Column {
                        width: Math.max(20, parent.width - icAlarm.width - parent.spacing - (alarmHour.visible ? alarmHour.width + parent.spacing : 0))
                        anchors.verticalCenter: parent.verticalCenter
                        Text {
                            width: parent.width
                            text: root.w.hasAlarm ? root.w.nameAlarm : qsTr("No upcoming alarms")
                            color: root.w.hasAlarm ? root.c.text : root.c.muted
                            elide: Text.ElideRight
                            font { family: root.family; pixelSize: Math.round(13 * root.esc); weight: root.w.hasAlarm ? 650 : 500 }
                        }
                        Text {
                            visible: root.w.hasAlarm && root.w.dayAlarm !== ""
                            width: parent.width
                            text: root.w.dayAlarm
                            color: root.c.muted
                            elide: Text.ElideRight
                            font { family: root.family; pixelSize: Math.round(11 * root.esc) }
                        }
                    }

                    Text {
                        id: alarmHour
                        visible: root.w.hasAlarm
                        anchors.verticalCenter: parent.verticalCenter
                        text: root.w.hourAlarm
                        color: root.c.accent
                        font { family: root.family; pixelSize: Math.round(15 * root.esc); weight: 700 }
                    }
                }
            }

            // Temporizadores activos
            Repeater {
                model: root.w.timerList
                Rectangle {
                    id: rowTemp
                    required property var modelData
                    width: center.width
                    height: Math.round(32 * root.esc)
                    radius: Math.min(root.w.nakar.theme.radius, Math.round(12 * root.esc))
                    color: Theme.fade(root.c.accent, 0.10)

                    Row {
                        anchors { fill: parent; leftMargin: Math.round(10 * root.esc); rightMargin: Math.round(10 * root.esc) }
                        spacing: Math.round(8 * root.esc)
                        VIcon {
                            id: icT
                            anchors.verticalCenter: parent.verticalCenter
                            name: "timer"
                            size: Math.round(14 * root.esc)
                            color: root.c.accent
                        }
                        Text {
                            width: Math.max(20, parent.width - icT.width - remainsT.width - parent.spacing * 2)
                            anchors.verticalCenter: parent.verticalCenter
                            text: rowTemp.modelData.name
                            color: root.c.text
                            elide: Text.ElideRight
                            font { family: root.family; pixelSize: Math.round(12 * root.esc); weight: 600 }
                        }
                        Text {
                            id: remainsT
                            anchors.verticalCenter: parent.verticalCenter
                            text: rowTemp.modelData.remains
                            color: root.c.accent
                            font { family: root.family; pixelSize: Math.round(12 * root.esc); weight: 700 }
                        }
                    }
                }
            }
        }

        // Footer: unread notifications
        Rectangle {
            id: foot
            anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
            height: bbox.noticesTall
            radius: Math.min(root.w.nakar.theme.radius, Math.round(14 * root.esc))
            color: maFoot.containsMouse
                ? Theme.fade(root.c.text, 0.11)
                : (root.w.unread > 0 ? Theme.fade(root.c.accent, 0.14) : Theme.fade(root.c.text, 0.06))
            Behavior on color { enabled: !root.light; ColorAnimation { duration: 120 } }

            Row {
                anchors { fill: parent; leftMargin: Math.round(10 * root.esc); rightMargin: Math.round(10 * root.esc) }
                spacing: Math.round(8 * root.esc)

                VIcon {
                    id: icAv
                    anchors.verticalCenter: parent.verticalCenter
                    name: root.w.doNotDisturb ? "belloff" : "bell"
                    size: Math.round(15 * root.esc)
                    color: root.w.unread > 0 ? root.c.accent : root.c.muted
                }
                Text {
                    width: Math.max(20, parent.width - icAv.width - (badge.visible ? badge.width + parent.spacing : 0) - parent.spacing)
                    anchors.verticalCenter: parent.verticalCenter
                    text: root.w.unread > 0 && root.w.lastNotice ? root.w.noticesText + " · " + root.w.lastNotice : root.w.noticesText
                    color: root.w.unread > 0 ? root.c.text : root.c.muted
                    elide: Text.ElideRight
                    font { family: root.family; pixelSize: Math.round(12 * root.esc); weight: root.w.unread > 0 ? 600 : 500 }
                }
                Rectangle {
                    id: badge
                    visible: root.w.unread > 0
                    anchors.verticalCenter: parent.verticalCenter
                    width: Math.max(Math.round(20 * root.esc), numAv.implicitWidth + Math.round(10 * root.esc))
                    height: Math.round(20 * root.esc); radius: height / 2
                    color: root.c.accent
                    Text {
                        id: numAv
                        anchors.centerIn: parent
                        text: root.w.unread
                        color: root.c.onAccent
                        font { family: root.family; pixelSize: Math.round(11 * root.esc); weight: 700 }
                    }
                }
            }

            MouseArea {
                id: maFoot
                anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor
                onClicked: root.w.openNotices()
            }
        }
    }
}

// Today: the time, calendar, and remaining notifications.
import QtQuick
import Nakar.Parts
import Nakar.Nacre

Item {
    id: root
    required property var nakar
    readonly property var n: nakar.notices
    readonly property bool two: width >= 600
    readonly property date today: nakar.clock.date
    implicitHeight: Math.max(left.y + left.implicitHeight, two ? right.implicitHeight : 0)
    Component.onCompleted: n.seen()
    Connections { target: root.n; function onCountChanged() { root.n.seen() } }
    Column {
        id: right
        x: root.two ? parent.width - width : 0; width: root.two ? 300 : parent.width; spacing: 6
        Say { title: true; size: 60; text: Qt.formatTime(root.today, "h:mm") }
        Say { quiet: true; size: 15; text: { const d = Qt.locale().toString(root.today, qsTr("dddd, MMMM d")); return d[0].toUpperCase() + d.slice(1) } }
        // what is coming up next
        RoundButton {
            readonly property var a: root.nakar.alarms
            readonly property var tally: a.timers.filter(t => t.end > root.today.getTime()).sort((x, y) => x.end - y.end)[0] || null
            readonly property date wings: new Date(tally ? tally.end : a.upcoming ? a.upcoming.at : 0)
            visible: tally !== null || a.upcoming !== null
            size: 34; soft: true; icon: tally ? "timer" : "bell"; tip: qsTr("Open Clock")
            label: Qt.formatTime(wings, "h:mm") + (wings.toDateString() === root.today.toDateString() ? "" : " · " + Qt.locale().toString(wings, "dddd"))
            onClicked: root.nakar.launch("clock")
        }
        Item { width: 1; height: 8 }
        Calendar { width: parent.width; today: root.today }
    }
    Column {
        id: left
        y: root.two ? 0 : right.implicitHeight + 16; width: root.two ? parent.width - 300 - 28 : parent.width; spacing: 10
        Item {
            width: parent.width; height: 38
            Say { x: 4; anchors.verticalCenter: parent.verticalCenter; title: true; size: 20; text: qsTr("Alerts") }
            Row {
                anchors { right: parent.right; verticalCenter: parent.verticalCenter }
                RoundButton { size: 34; icon: root.n.quiet ? "belloff" : "bell"; on: root.n.quiet; tip: root.n.quiet ? qsTr("Resume notifications") : qsTr("Do not disturb"); onClicked: root.n.setQuiet(!root.n.quiet) }
                RoundButton { visible: root.n.count > 0; size: 34; label: qsTr("Clear all"); onClicked: root.n.clear() }
            }
        }
        ListView {
            id: list
            width: parent.width; height: Math.min(contentHeight, Math.max(300, right.implicitHeight - 48)); visible: count > 0
            clip: true; spacing: 6; boundsBehavior: Flickable.StopAtBounds
            model: root.n.list
            delegate: NoticeCard { required property var modelData; width: ListView.view.width; nakar: root.nakar; it: modelData }
        }
        Item {
            visible: !list.visible; width: parent.width; height: root.two ? 240 : 100
            Column {
                anchors.centerIn: parent; spacing: 10
                VIcon { anchors.horizontalCenter: parent.horizontalCenter; size: 38; name: root.n.quiet ? "belloff" : "bell"; color: Theme.creamA(.4) }
                Say { anchors.horizontalCenter: parent.horizontalCenter; quiet: true; text: root.n.quiet ? qsTr("Do not disturb is on") : qsTr("All caught up") }
            }
        }
    }
}

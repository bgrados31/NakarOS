import QtQuick
import Nakar.Parts
import Nakar.Nacre

// Clock face in NakarOS: three pages and the sheet to add an alarm or timer.
Item {
    id: face
    required property var app
    function create() { if (app.page === "timer") pick.timer(); else if (app.page === "alarmList") pick.alarm(null); }

    Shell {
        id: shell
        AlarmsPage { visible: face.app.page === "alarmList"; app: face.app; anchors.fill: parent; onEdit: a => pick.alarm(a) }
        TimersPage { visible: face.app.page === "timer"; app: face.app; anchors.fill: parent; onOther: pick.timer() }
        WatchPage { visible: face.app.page === "stopwatch"; app: face.app; x: Theme.rim; y: Theme.under; width: parent.width - 2 * Theme.rim; height: parent.height - y - Theme.rim }
        islands: [
            TopBar {
                win: face.app; behind: shell.behind; showTitle: false
                lead: [
                    Item { width: 40; height: 36; VIcon { anchors.centerIn: parent; name: "clock"; size: 21; color: Theme.accentText } },
                    Say { visible: face.width >= 780; height: 36; verticalAlignment: Text.AlignVCenter; rightPadding: 12; title: true; size: 18; text: face.app.title }
                ]
                Segments {
                    y: 4
                    compact: face.width < 640; mini: face.width < 440; pad: face.width < 360 ? 9 : 14
                    options: [{ id: "alarmList", label: qsTr("Alarms"), icon: "bell" }, { id: "timer", label: qsTr("Timer"), icon: "timer" }, { id: "stopwatch", label: qsTr("Stopwatch"), icon: "speed" }]
                    current: face.app.page
                    onPicked: id => face.app.page = id
                }
                tools: [
                    RoundButton { visible: face.app.page !== "stopwatch"; icon: "plus"; tip: face.app.page === "alarmList" ? qsTr("New alarm  ·  Ctrl+N") : qsTr("Another time  ·  Ctrl+N"); onClicked: face.create() }
                ]
            }
        ]
    }
    TimeSheet { id: pick; app: face.app; onClosed: face.forceActiveFocus() }
}

import QtQuick
import Nakar.Widgets
import Nakar.Parts as P

Widget {
    id: root
    front: Qt.resolvedUrl("Face.qml")

    readonly property var a: nakar.alarms
    readonly property var n: nakar.notices
    readonly property date now: nakar.clock.date

    // Whatever is up next: next alarm or next reminder
    readonly property var alarm: {
        const ms = now.getTime(), list = (a.reminders || []).map(r => ({at: a.nextOf(r, ms), name: r.text, memory: true})).filter(r => r.at)
        if (a.upcoming) list.push({at: a.upcoming.at, name: a.upcoming.alarm?.name || qsTr("Alarm"), memory: false})
        return list.sort((x, y) => x.at - y.at)[0] ?? null
    }
    readonly property bool hasAlarm: alarm !== null
    readonly property string hourAlarm: hasAlarm ? Qt.formatTime(new Date(alarm.at), Qt.locale().timeFormat(Locale.ShortFormat)) : ""
    readonly property string nameAlarm: hasAlarm ? alarm.name : ""
    readonly property string dayAlarm: {
        if (!hasAlarm) return ""
        const d = new Date(alarm.at)
        if (d.toDateString() === now.toDateString()) return qsTr("Today")
        const s = Qt.locale().toString(d, "dddd")
        return s ? s[0].toUpperCase() + s.slice(1) : ""
    }

    readonly property var timerList: {
        const ms = now.getTime()
        return (a.timers || [])
            .filter(t => t.end > ms)
            .sort((x, y) => x.end - y.end)
            .slice(0, 2)
            .map(t => {
                const rest = Math.max(0, t.end - ms)
                const mins = Math.max(1, Math.ceil(rest / 60000))
                const h = Math.floor(mins / 60), m = mins % 60
                const remains = h > 0 ? (m > 0 ? qsTr("%1 h %2 min").arg(h).arg(m) : qsTr("%1 h").arg(h)) : qsTr("%1 min").arg(mins)
                return {
                    id: t.id,
                    name: t.name || qsTr("Timer"),
                    hour: Qt.formatTime(new Date(t.end), Qt.locale().timeFormat(Locale.ShortFormat)),
                    remains: remains
                }
            })
    }

    readonly property int unread: n.unseen
    readonly property int totalNotices: n.count
    readonly property bool doNotDisturb: n.quiet
    readonly property string lastNotice: n.list && n.list.length > 0 ? (n.list[0].title || "") : ""
    readonly property string noticesText: {
        if (unread > 0) return P.Format.plural(unread, qsTr("%1 unread notification"), qsTr("%1 unread notifications"))
        if (totalNotices > 0) return P.Format.plural(totalNotices, qsTr("%1 notification"), qsTr("%1 notifications"))
        return doNotDisturb ? qsTr("Do not disturb is on") : qsTr("No unread notifications")
    }

    function openClock() { nakar.launch("clock") }
    function openNotices() { nakar.show("today") }
}

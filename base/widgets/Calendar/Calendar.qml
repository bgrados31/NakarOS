import QtQuick
import Nakar.Widgets
import Nakar.Parts

Widget {
    id: root
    front: Qt.resolvedUrl("Face.qml")

    property int jump: 0
    readonly property date today: nakar.clock.date
    readonly property int firstDay: options.start === "domingo" ? 0 : options.start === "lunes" ? 1 : LocalTime.firstDay
    readonly property date month: new Date(today.getFullYear(), today.getMonth() + jump, 1)
    readonly property string title: {
        const t = Qt.locale().toString(month, qsTr("MMMM yyyy"))
        return t ? t[0].toUpperCase() + t.slice(1) : ""
    }
    readonly property int gap: (month.getDay() - firstDay + 7) % 7
    readonly property int days: new Date(month.getFullYear(), month.getMonth() + 1, 0).getDate()
    readonly property int rows: gap + days > 35 ? 6 : 5
    readonly property var headings: {
        const out = []
        for (let i = 0; i < 7; i++) out.push(Qt.locale().dayName((i + firstDay) % 7, Locale.NarrowFormat).toUpperCase())
        return out
    }
    readonly property var cells: {
        const out = [], total = rows * 7, todayDay = today.getDate()
        for (let i = 0; i < total; i++) {
            const n = i - gap + 1
            const valid = n >= 1 && n <= days
            const dow = (i + firstDay) % 7
            out.push({n: n, valid: valid, es: valid && jump === 0 && n === todayDay, finde: dow === 0 || dow === 6})
        }
        return out
    }

    function previous() { jump-- }
    function next() { jump++ }
    function goToToday() { jump = 0 }
}

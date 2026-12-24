// One month. Wheel or arrows switch months; the month name jumps back to today.
import QtQuick
import Nakar.Parts
import Nakar.Nacre

Column {
    id: root
    required property date today
    property int jump: 0                // months offset from the current one
    readonly property date month: new Date(today.getFullYear(), today.getMonth() + jump, 1)
    readonly property int gap: (month.getDay() - Qt.locale().firstDayOfWeek + 7) % 7
    readonly property int days: new Date(month.getFullYear(), month.getMonth() + 1, 0).getDate()
    spacing: 6
    Item {
        width: parent.width; height: 32
        Say { x: 4; anchors.verticalCenter: parent.verticalCenter; strong: 660; size: 15; text: { const t = Qt.locale().toString(root.month, "MMMM yyyy"); return t[0].toUpperCase() + t.slice(1) } MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: root.jump = 0 } }
        Row { anchors.right: parent.right; RoundButton { size: 32; iconSize: 16; icon: "back"; onClicked: root.jump-- } RoundButton { size: 32; iconSize: 16; icon: "forward"; onClicked: root.jump++ } }
    }
    Grid {
        width: parent.width; columns: 7
        Repeater { model: 7; Say { required property int index; width: root.width / 7; height: 24; horizontalAlignment: Text.AlignHCenter; quiet: true; size: 12; strong: 620; text: Qt.locale().dayName((index + Qt.locale().firstDayOfWeek) % 7, Locale.NarrowFormat).toUpperCase() } }
        Repeater {
            model: 42
            Item {
                id: day
                required property int index
                readonly property int n: index - root.gap + 1
                readonly property bool valid: n >= 1 && n <= root.days
                readonly property bool es: valid && root.jump === 0 && n === root.today.getDate()
                width: root.width / 7; height: index < 35 || root.gap + root.days > 35 ? 34 : 0; visible: height > 0
                Rectangle { visible: day.es; anchors.centerIn: parent; width: 32; height: 32; radius: 16; color: Theme.red }
                Say { anchors.centerIn: parent; visible: day.valid; text: day.n; strong: day.es ? 720 : 520; color: day.es ? Theme.redText : Theme.cream; opacity: day.es || (day.index + Qt.locale().firstDayOfWeek) % 7 % 6 ? 1 : .55 }
            }
        }
        WheelHandler { onWheel: e => root.jump += e.angleDelta.y > 0 ? -1 : 1 }
    }
}

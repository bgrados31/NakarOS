import QtQuick
import Nakar.Widgets
import Nakar.Parts

Widget {
    front: Qt.resolvedUrl("Face.qml")
    readonly property string hour: nakar.clock.date.toLocaleTimeString(Qt.locale(), options.format || LocalTime.format)
    readonly property string date: options.date === false ? "" : nakar.clock.date.toLocaleDateString(Qt.locale(), qsTr("dddd, MMMM d"))
}

import QtQuick
import Nakar.Widgets

Widget {
    front: Qt.resolvedUrl("Face.qml")
    readonly property string hour: nakar.clock.date.toLocaleTimeString(Qt.locale(), options.format || Qt.locale().timeFormat(Locale.ShortFormat))
    readonly property string date: options.date === false ? "" : nakar.clock.date.toLocaleDateString(Qt.locale(), qsTr("dddd, MMMM d"))
}

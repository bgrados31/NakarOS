// Brightness, warm light, and when the appearance switches to dark.
import QtQuick
import Nakar.Parts
import Nakar.Nacre

PanelPage {
    id: root
    readonly property var s: nakar ? nakar.system : null
    readonly property var mode: nakar ? nakar.mode : null
    title: qsTr("Display")
    Gauge { visible: !!root.s && root.s.brightness.present; width: parent.width; icon: "sun"; value: root.s?.brightness.level ?? 0; onSets: v => root.s.brightness.set(v) }
    ItemRow { visible: !!root.s && root.s.night.present; icon: "lamp"; title: qsTr("Night light"); detail: root.s?.night.from ? qsTr("From %1 to %2").arg(root.s.night.from).arg(root.s.night.to) : qsTr("Easier on the eyes at night"); onTouches: root.s.night.toggle(); Toggler { worn: root.s?.night.on ?? false; onChanges: root.s.night.toggle() } }
    Item {
        visible: !!root.s && root.s.night.present && root.s.night.on
        width: parent.width; height: 26
        Vessel { x: 14; width: parent.width - 28; live: false; value: 1 - ((root.s?.night.temperature ?? 4500) - 2500) / 3500; onMoved: v => root.s.night.set(2500 + (1 - v) * 3500) }
    }
    Say { leftPadding: 14; topPadding: 6; quiet: true; size: 13; strong: 640; text: qsTr("Look & feel") }
    Item {
        width: parent.width; height: 44
        Rectangle { anchors.fill: parent; radius: 22; color: Theme.creamA(.07) }
        Segments { anchors.centerIn: parent; pad: 20; options: [{id: "light", label: qsTr("Light"), icon: "sun"}, {id: "dark", label: qsTr("Dark"), icon: "moon"}, {id: "auto", label: qsTr("Scheduled"), icon: "clock"}]; current: root.mode?.chosen ?? ""; onPicked: id => root.mode.set(id) }
    }
    Row {
        visible: root.mode?.chosen === "auto"; x: 14; spacing: 10
        component Hour: TextField { width: 92; input.horizontalAlignment: Text.AlignHCenter; input.inputMask: "99:99"; onAccepted: root.mode.hours(night.text, day.text) }
        Say { anchors.verticalCenter: parent.verticalCenter; text: qsTr("Dark from") }
        Hour { id: night; text: root.mode?.from ?? "" }
        Say { anchors.verticalCenter: parent.verticalCenter; text: qsTr("to") }
        Hour { id: day; text: root.mode?.to ?? "" }
        RoundButton { anchors.verticalCenter: parent.verticalCenter; icon: "check"; tip: qsTr("Save"); onClicked: root.mode.hours(night.text, day.text) }
    }
}

import QtQuick
import Nakar.Parts
import Nakar.Nacre

// From one hour to another: for what turns itself on and off.
FieldRow {
    id: hours
    property string from: ""
    property string to: ""
    signal chose(string from, string to)
    text: qsTr("Hours")
    HourField { name: qsTr("Start", "hour"); hour: hours.from; onChose: h => hours.chose(h, hours.to) }
    Say { anchors.verticalCenter: parent.verticalCenter; quiet: true; size: 13.5; text: qsTr("to") }
    HourField { name: qsTr("End"); hour: hours.to; onChose: h => hours.chose(hours.from, h) }
}

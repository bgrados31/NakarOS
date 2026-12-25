import QtQuick
import Nakar.Parts

// An hour of the day, "20:00". It is saved with Enter or when leaving it; one that does not exist goes back to how it was.
//     HourField { hour: "20:00"; name: qsTr("Dark from"); onChose: h => … }
TextField {
    id: field
    property string hour: ""
    property string name: ""             // for screen readers
    signal chose(string h)
    function settle() {
        const h = text;
        if (h === hour) return;
        if (/^([01][0-9]|2[0-3]):[0-5][0-9]$/.test(h)) chose(h);
        else text = hour;
    }
    width: 76; height: 36; implicitHeight: 36; radius: Theme.r(12)
    input.horizontalAlignment: Text.AlignHCenter; input.inputMask: "99:99"
    input.onActiveFocusChanged: if (!input.activeFocus) settle()
    Accessible.role: Accessible.EditableText; Accessible.name: name
    onHourChanged: if (!input.activeFocus || text !== hour) text = hour
    Component.onCompleted: text = hour
    onAccepted: { settle(); input.focus = false; }
    onCancelled: { text = hour; input.focus = false; }
}

import QtQuick
import Nakar.Parts
import Nakar.Nacre
import Nakar.Hours

// Sheet to set an alarm (time, name, and days) or a timer (duration and name).
Dialog {
    id: sheet
    required property var app
    property bool isAlarm: true
    property string id0: ""              // the one being edited; empty for a new one
    property var days: []
    readonly property int total: ((big.value * 60 + mid.value) * 60 + low.value) * 1000
    readonly property string hour: Hours.two(big.value) + ":" + Hours.two(mid.value)

    function alarm(a) {
        const soon = new Date(app.now + 3600000), c = Hours.clock(a ? a.hour : soon.getHours() + ":00");
        isAlarm = true; id0 = a ? a.id : ""; days = a ? a.days.slice() : [];
        big.value = c.h; mid.value = c.m; low.value = 0; name.text = a ? a.name : "";
        popup(); big.start();
    }
    function timer() { isAlarm = false; id0 = ""; big.value = 0; mid.value = 5; low.value = 0; name.text = ""; popup(); mid.start(); }
    function flip(d) { days = days.includes(d) ? days.filter(x => x !== d) : days.concat([d]).sort(); }
    function done() {
        if (isAlarm) app.saveAlarm(Object.assign(id0 ? { id: id0 } : {}, { hour: hour, days: days, name: name.text.trim() }));
        else if (total) app.startTimer(total, name.text.trim());
        else return;
        shown = false;
    }
    boxWidth: 420
    title: !isAlarm ? qsTr("Another time") : id0 ? qsTr("Edit alarm") : qsTr("New alarm")
    enterAct: "yes"
    buttons: (id0 ? [{ text: qsTr("Delete"), act: "remove" }] : []).concat([{ text: qsTr("Cancel"), act: "no" }, { text: isAlarm ? qsTr("Save") : qsTr("Get started"), act: "yes", filled: true }])
    onChosen: act => { if (act === "yes") done(); else { if (act === "remove") app.removeAlarm(id0); shown = false; } }

    // A number input that can be typed or adjusted with buttons, scroll wheel, or arrow keys
    component Wheel: Column {
        id: wheel
        property int value: 0
        property int most: 59
        property string label: ""
        function start() { field.forceActiveFocus(); field.selectAll(); }
        function step(d) { value = (value + d + most + 1) % (most + 1); }
        width: 88; spacing: 4
        RoundButton { anchors.horizontalCenter: parent.horizontalCenter; size: 30; icon: "up"; onClicked: wheel.step(1) }
        Rectangle {
            width: parent.width; height: 72; radius: Theme.r(20); color: Theme.creamA(0.06); border.width: field.activeFocus ? 1.5 : 0; border.color: Theme.fade(Theme.red, 0.7)
            TextInput {
                id: field
                anchors.fill: parent; horizontalAlignment: TextInput.AlignHCenter; verticalAlignment: TextInput.AlignVCenter
                color: Theme.cream; selectionColor: Theme.fade(Theme.red, 0.28); selectedTextColor: Theme.cream; selectByMouse: true; activeFocusOnTab: true
                font { family: Theme.display; weight: 640; pixelSize: 40 }
                maximumLength: 2; inputMethodHints: Qt.ImhDigitsOnly; validator: IntValidator { bottom: 0; top: wheel.most }
                Accessible.name: wheel.label
                text: Hours.two(wheel.value)
                onTextEdited: if (acceptableInput) { const t = text; wheel.value = Number(t); text = t; if (t.length === 2) nextItemInFocusChain().forceActiveFocus(); }
                onActiveFocusChanged: if (activeFocus) selectAll(); else text = Qt.binding(() => Hours.two(wheel.value))
                Keys.onUpPressed: { wheel.step(1); text = Hours.two(wheel.value); }
                Keys.onDownPressed: { wheel.step(-1); text = Hours.two(wheel.value); }
                Keys.onReturnPressed: sheet.chosen("yes")
                Keys.onEnterPressed: sheet.chosen("yes")
                Keys.onEscapePressed: sheet.close()
            }
            WheelHandler { onWheel: w => { wheel.step(w.angleDelta.y > 0 ? 1 : -1); field.text = Hours.two(wheel.value); } }
        }
        RoundButton { anchors.horizontalCenter: parent.horizontalCenter; size: 30; icon: "chev"; iconSize: 14; onClicked: wheel.step(-1) }
        Say { width: parent.width; horizontalAlignment: Text.AlignHCenter; quiet: true; size: 12; text: wheel.label }
    }
    Column {
        width: parent.width; spacing: 16
        Row {
            anchors.horizontalCenter: parent.horizontalCenter; spacing: 12
            Wheel { id: big; most: 23; label: sheet.isAlarm ? qsTr("Hour") : qsTr("Hours") }
            Wheel { id: mid; label: qsTr("Minutes") }
            Wheel { id: low; visible: !sheet.isAlarm; label: qsTr("Seconds") }
        }
        TextField { id: name; width: parent.width; hint: sheet.isAlarm ? qsTr("Name, if you like: Class, Medicine…") : qsTr("Name, if you like: Pasta, Break…"); input.maximumLength: 60; onAccepted: sheet.chosen("yes"); onCancelled: sheet.close() }
        Row {
            id: week
            visible: sheet.isAlarm
            readonly property real cell: Math.min(44, (parent.width - 6 * 6) / 7)
            spacing: (width - 7 * cell) / 6; width: parent.width
            Repeater {
                model: [1, 2, 3, 4, 5, 6, 0]
                Rectangle {
                    id: day
                    required property int modelData
                    readonly property bool on: sheet.days.includes(modelData)
                    width: week.cell; height: week.cell; radius: width / 2
                    color: on ? Theme.red : Theme.creamA(tap.containsMouse ? 0.13 : 0.07)
                    Accessible.role: Accessible.CheckBox; Accessible.name: Qt.locale().dayName(modelData, Locale.LongFormat)
                    Say { anchors.centerIn: parent; strong: 640; text: Qt.locale().dayName(day.modelData, Locale.NarrowFormat).toUpperCase(); color: day.on ? Theme.redText : Theme.cream }
                    MouseArea { id: tap; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: sheet.flip(day.modelData) }
                    Tip { shown: tap.containsMouse; text: Qt.locale().dayName(day.modelData, Locale.LongFormat) }
                }
            }
        }
        Say { visible: sheet.isAlarm; width: parent.width; horizontalAlignment: Text.AlignHCenter; quiet: true; size: 13; text: sheet.days.length ? sheet.app.daysText(sheet.days) : qsTr("Rings once. Pick days to make it repeat.") }
    }
}

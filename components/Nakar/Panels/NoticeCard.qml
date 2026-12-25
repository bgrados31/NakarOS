// An app notification. `brief` when peeking. Click to open; if it accepts replies, answer right here.
import QtQuick
import Nakar.Parts
import Nakar.Nacre
import org.kde.kirigami as Kirigami

Item {
    id: root
    required property var nakar
    required property var it
    property bool brief: false
    property bool typing: false
    signal writes(bool on)
    readonly property var n: nakar.notices
    implicitHeight: inside.implicitHeight + 20; height: implicitHeight
    function makes(t) { const m = Math.floor((nakar.clock.date.getTime() - t) / 60000); return m < 1 ? qsTr("Just now") : m < 60 ? qsTr("%1 min ago").arg(m) : m < 1440 ? qsTr("%1 h ago").arg(Math.floor(m / 60)) : Qt.locale().toString(new Date(t), qsTr("MMM d")) }
    Rectangle { anchors.fill: parent; radius: 22; color: Theme.fade(Theme.panel, zone.containsMouse ? .75 : root.brief ? 0 : .45); Behavior on color { ColorAnimation { duration: 120 } } }
    Rectangle { visible: root.it.urgent; x: 4; y: 14; width: 3; height: parent.height - 28; radius: 1.5; color: root.it.own ? Theme.red : Theme.danger }
    MouseArea { id: zone; anchors.fill: parent; hoverEnabled: true; cursorShape: root.n.opens(root.it) ? Qt.PointingHandCursor : Qt.ArrowCursor; onClicked: root.n.open(root.it.id) }
    Item {
        x: 12; y: 10; width: 40; height: 40
        RoundImage { visible: root.it.image !== ""; anchors.fill: parent; radius: 12; source: root.it.image }
        Kirigami.Icon { visible: !root.it.image; anchors.fill: parent; source: root.it.icon || "dialog-information" }
        Kirigami.Icon { visible: root.it.image !== "" && root.it.icon !== ""; x: 26; y: 26; width: 18; height: 18; source: root.it.icon }
    }
    Column {
        id: inside
        x: 64; y: 9; width: parent.width - 64 - 14; spacing: 2
        Item {
            width: parent.width; height: 18
            Say { width: parent.width - 80; quiet: true; size: 12; text: root.it.app }
            Say { visible: !outside.visible; anchors.right: parent.right; quiet: true; size: 12; text: root.makes(root.it.time) }
        }
        Say { width: parent.width; text: root.it.title; strong: 660; wrapMode: Text.Wrap; maximumLineCount: 2 }
        Say { visible: text !== ""; width: parent.width; text: root.it.body; size: 13; quiet: true; wrapMode: Text.Wrap; maximumLineCount: root.brief ? 3 : 6 }
        Flow {
            visible: !root.typing && (root.it.actions.length > 0 || root.it.reply); width: parent.width; spacing: 6; topPadding: 6
            RoundButton { visible: root.it.reply; size: 32; soft: true; icon: "reply"; label: qsTr("Reply"); onClicked: { root.typing = true; root.writes(true); words.focusAll() } }
            Repeater { model: root.it.actions; RoundButton { required property var modelData; size: 32; soft: true; label: modelData.text; onClicked: root.n.act(root.it.id, modelData.id) } }
        }
        Row {
            visible: root.typing; width: parent.width; topPadding: 6; spacing: 6
            TextField { id: words; width: parent.width - 48; hint: qsTr("Write a reply"); onAccepted: if (text.trim()) { root.writes(false); root.n.answer(root.it.id, text.trim()) } onCancelled: { root.typing = false; root.writes(false) } }
            RoundButton { size: 42; filled: true; icon: "up"; enabled: words.text.trim() !== ""; onClicked: words.accepted() }
        }
    }
    RoundButton { id: outside; visible: zone.containsMouse || hot; anchors { right: parent.right; top: parent.top; margins: 5 } size: 28; icon: "close"; tip: root.brief ? qsTr("Hide") : qsTr("Remove"); onClicked: root.brief && !root.it.own ? root.n.hide(root.it.id) : root.n.dismiss(root.it.id) }
}

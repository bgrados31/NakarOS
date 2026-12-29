import QtQuick
import Nakar.Parts
import Nakar.Nacre

// Comes up when something on this page has been changed and is not saved yet.
ActionBar {
    id: bar
    required property var app
    readonly property bool slim: most < 420
    // While it goes away it keeps saying what it said
    property int n: 1
    readonly property int now: app.unsaved
    onNowChanged: if (now > 0) n = now
    shown: now > 0 || app.be.saving
    Item {
        visible: !bar.slim; width: said.implicitWidth + 24; height: parent.height
        Say { id: said; x: 12; anchors.verticalCenter: parent.verticalCenter; size: 13; strong: 600; text: bar.app.changesText(bar.n) }
    }
    RoundButton { anchors.verticalCenter: parent.verticalCenter; size: 36; label: qsTr("Discard"); enabled: !bar.app.be.saving; onClicked: bar.app.actions.act("discard") }
    RoundButton { anchors.verticalCenter: parent.verticalCenter; size: 36; filled: true; label: bar.app.be.saving ? qsTr("Saving…") : qsTr("Save changes"); tip: qsTr("Ctrl+S"); enabled: !bar.app.be.saving; onClicked: bar.app.actions.act("save") }
}

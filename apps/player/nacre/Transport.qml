import QtQuick
import Nakar.Parts
import Nakar.Nacre

// Previous, pause, and next; with `full`, also shuffle and repeat.
Row {
    id: bar
    required property var win
    property bool full: false
    property real big: 44
    spacing: full ? 10 : 2
    RoundButton { visible: bar.full; anchors.verticalCenter: parent.verticalCenter; size: 42; icon: "shuffle"; on: bar.win.shuffle; tip: qsTr("Shuffle  ·  S"); onClicked: bar.win.setShuffle(!bar.win.shuffle) }
    RoundButton { anchors.verticalCenter: parent.verticalCenter; size: bar.full ? 50 : 38; icon: "prev"; tip: qsTr("Previous  ·  PgUp"); enabled: bar.win.items.length > 1 || bar.win.pos > 3000; onClicked: { if (bar.win.player.position > 3000) bar.win.player.position = 0; else bar.win.go(-1); } }
    RoundButton { anchors.verticalCenter: parent.verticalCenter; size: bar.big; filled: true; icon: bar.win.playing ? "pause" : "play"; tip: bar.win.playing ? qsTr("Pause  ·  Space") : qsTr("Play  ·  Space"); enabled: !!bar.win.cur && bar.win.failed !== bar.win.curPath; onClicked: bar.win.toggle() }
    RoundButton { anchors.verticalCenter: parent.verticalCenter; size: bar.full ? 50 : 38; icon: "next"; tip: qsTr("Next  ·  PgDn"); enabled: bar.win.items.length > 1; onClicked: bar.win.go(1) }
    RoundButton { visible: bar.full; anchors.verticalCenter: parent.verticalCenter; size: 42; icon: "repeat"; on: bar.win.repeat > 0; badge: bar.win.repeat === 2 ? "1" : ""; tip: [qsTr("Repeat: off  ·  R"), qsTr("Repeat: all  ·  R"), qsTr("Repeat: one  ·  R")][bar.win.repeat]; onClicked: bar.win.repeat = (bar.win.repeat + 1) % 3 }
}

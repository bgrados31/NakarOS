import QtQuick
import Nakar.Parts
import Nakar.Nacre

// Active job progress in an island that fills up, and its result when done.
Item {
    id: isle
    required property var app
    readonly property var work: app.work
    property Item behind: null
    readonly property bool shown: work.shown || (!!work.last && !work.busy)
    readonly property bool working: work.shown
    width: Math.min(parent ? parent.width - 2 * Theme.rim : 400, working ? 460 : done.implicitWidth + 12); height: working ? 58 : 48
    MouseArea { anchors.fill: parent }
    Glass { anchors.fill: parent; behind: isle.behind }
    // ── in progress ──
    Item {
        visible: isle.working
        anchors.fill: parent
        Item {
            x: 4; y: 4; height: parent.height - 8; clip: true
            width: isle.work.job && isle.work.job.total > 0 ? (isle.width - 8) * isle.work.level : 0
            Behavior on width { enabled: !Theme.plain; NumberAnimation { duration: 260; easing.type: Easing.OutCubic } }
            Rectangle { width: isle.width - 8; height: parent.height; radius: height / 2; gradient: Gradient { orientation: Gradient.Horizontal; GradientStop { position: 0; color: Theme.fade(Theme.gleam[1], 0.3) } GradientStop { position: 1; color: Theme.fade(Theme.red, 0.42) } } }
        }
        Column {
            x: 24; width: parent.width - 90; anchors.verticalCenter: parent.verticalCenter; spacing: 1
            Say { width: parent.width; strong: 640; size: 14.5; text: isle.work.word + (isle.work.level > 0 ? "  ·  " + qsTr("%1%").arg(Math.floor(isle.work.level * 100)) : "…") }
            Say { width: parent.width; quiet: true; size: 12.5; elide: Text.ElideMiddle; text: isle.work.detail }
        }
        RoundButton { anchors.right: parent.right; anchors.rightMargin: 10; anchors.verticalCenter: parent.verticalCenter; icon: "close"; soft: true; tip: qsTr("Cancel  ·  Esc"); enabled: !!isle.work.job && !isle.work.job.cancelling; onClicked: isle.app.actions.act("cancel") }
    }
    // ── acabado ──
    Row {
        id: done
        visible: !isle.working && !!isle.work.last
        x: 6; anchors.verticalCenter: parent.verticalCenter; spacing: 4
        readonly property var last: isle.work.last || ({ text: "", path: "", open: false })
        Item { width: 36; height: 36; Rectangle { anchors.centerIn: parent; width: 26; height: 26; radius: 13; color: Theme.fade(Theme.teal, 0.2) } VIcon { anchors.centerIn: parent; name: "check"; size: 17; color: Theme.accentText } }
        Say { anchors.verticalCenter: parent.verticalCenter; rightPadding: 10; strong: 600; elide: Text.ElideMiddle; text: done.last.text; width: Math.min(implicitWidth, Math.max(60, isle.parent.width - 40 - 44 - acts.width - 12)) }
        Row {
            id: acts
            spacing: 4
            RoundButton { visible: done.last.open; soft: true; icon: isle.app.width < 560 ? "archive" : ""; label: isle.app.width < 560 ? "" : qsTr("Open it"); tip: isle.app.width < 560 ? qsTr("Open it") : ""; onClicked: isle.app.actions.act("openLast") }
            RoundButton { visible: done.last.path !== ""; filled: true; icon: isle.app.width < 560 ? "folder" : ""; label: isle.app.width < 560 ? "" : qsTr("Show in folder"); tip: isle.app.width < 560 ? qsTr("Show in folder") : ""; onClicked: isle.app.actions.act("reveal") }
            RoundButton { icon: "close"; tip: qsTr("Dismiss"); onClicked: isle.app.actions.act("done") }
        }
    }
}

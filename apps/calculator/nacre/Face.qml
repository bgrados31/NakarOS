import QtQuick
import Nakar.Parts
import Nakar.Nacre

// Calculator face in NakarOS: two pages and, in narrow windows, the history list instead of the keypad.
Item {
    id: face
    required property var app
    readonly property bool wide: width >= 720
    property bool listOpen: false                    // in narrow mode, the list is shown on request
    onWideChanged: listOpen = false

    Shell {
        id: shell
        Sums { visible: face.app.page === "sums"; app: face.app; wide: face.wide; listOpen: face.listOpen; x: Theme.rim; y: Theme.under; width: parent.width - 2 * Theme.rim; height: parent.height - y - Theme.rim; onReused: face.listOpen = false }
        Measures { visible: face.app.page === "measures"; app: face.app; wide: face.wide; menu: menu; anchors.fill: parent }
        islands: [
            TopBar {
                id: top
                win: face.app; behind: shell.behind; showTitle: false
                lead: [
                    Item { width: 40; height: 36; VIcon { anchors.centerIn: parent; name: "calc"; size: 21; color: Theme.accentText } },
                    Say { visible: face.width >= 760; height: 36; verticalAlignment: Text.AlignVCenter; rightPadding: 12; title: true; size: 18; text: face.app.title }
                ]
                Segments {
                    y: 4
                    compact: face.width < 480; mini: face.width < 340
                    options: [{ id: "sums", label: qsTr("Calculate"), icon: "calc" }, { id: "measures", label: qsTr("Units"), icon: "ruler" }]
                    current: face.app.page
                    onPicked: id => face.app.page = id
                }
                tools: [
                    RoundButton { visible: !face.wide && face.app.page === "sums"; icon: "clock"; on: face.listOpen; tip: qsTr("Past calculations"); onClicked: face.listOpen = !face.listOpen }
                ]
            }
        ]
    }
    Menu { id: menu; behind: shell; onPicked: act => face.app.setUnit(act) }
}

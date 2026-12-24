import QtQuick
import Nakar.Parts
import Nakar.Nacre

// Activity face in NakarOS: Apps, Computer, and Startup.
Item {
    id: face
    required property var app

    function focusSearch() { if (search.visible) search.start(); }
    function confirmForce(name) {
        askForce.confirm(
            qsTr("Force quit"),
            qsTr("\"%1\" will close immediately and you may lose unsaved changes.").arg(name),
            () => face.app.confirmPendingForce(),
            qsTr("Force quit")
        );
    }

    Shell {
        id: shell
        AppsPage { visible: face.app.page === "apps"; app: face.app; anchors.fill: parent }
        SystemPage { visible: face.app.page === "machine"; app: face.app; anchors.fill: parent }
        StartupPage { visible: face.app.page === "startup"; app: face.app; anchors.fill: parent }

        islands: [
            TopBar {
                win: face.app; behind: shell.behind; showTitle: false
                lead: [
                    Item { width: 40; height: 36; VIcon { anchors.centerIn: parent; name: "speed"; size: 21; color: Theme.accentText } },
                    Say { visible: face.width >= 780; height: 36; verticalAlignment: Text.AlignVCenter; rightPadding: 12; title: true; size: 18; text: face.app.title }
                ]
                Segments {
                    y: 4
                    compact: face.width < 660; mini: face.width < 440; pad: face.width < 360 ? 9 : 14
                    options: [
                        { id: "apps", label: qsTr("Applications"), icon: "app" },
                        { id: "machine", label: qsTr("Computer"), icon: "speed" },
                        { id: "startup", label: qsTr("Startup"), icon: "power" }
                    ]
                    current: face.app.page
                    onPicked: id => face.app.page = id
                }
                tools: [
                    SearchPill {
                        id: search
                        visible: face.app.page === "apps" || face.app.page === "startup"
                        wide: Math.min(220, Math.max(120, face.width * 0.24))
                        hint: face.app.page === "startup" ? qsTr("Search startup apps") : qsTr("Search apps")
                        text: face.app.query
                        onTextChanged: if (face.app.query !== text) face.app.query = text
                        onDone: face.forceActiveFocus()
                    },
                    RoundButton {
                        visible: face.app.page === "startup"
                        icon: "refresh"; tip: qsTr("Refresh list")
                        onClicked: face.app.loadStartup()
                    }
                ]
            }
        ]
    }

    Ask {
        id: askForce
        onShownChanged: if (!shown) face.forceActiveFocus()
    }
}

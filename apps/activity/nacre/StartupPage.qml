import QtQuick
import Nakar.Parts
import Nakar.Nacre

// Apps that start automatically on session startup (shared with Settings).
Item {
    id: page
    required property var app

    Flickable {
        id: flick
        x: Theme.rim
        width: parent.width - 2 * Theme.rim
        height: parent.height
        contentHeight: col.height + Theme.under + Theme.rim
        clip: true
        boundsBehavior: Flickable.StopAtBounds

        Column {
            id: col
            y: Theme.under
            width: flick.width
            spacing: 24

            Notice {
                visible: page.app.errorMsg !== ""
                icon: "info"; ink: Theme.red
                title: qsTr("Could not update startup item")
                text: page.app.errorMsg
            }

            Pairs {
                want: 380

                Section {
                    whole: true
                    title: qsTr("Startup apps")
                    count: page.app.startupLoaded ? Format.plural(page.app.visibleStartup.length, qsTr("item"), qsTr("items")) : ""
                    tools: [
                        RoundButton {
                            size: 30; soft: true
                            icon: page.app.showInternalStartup ? "eye" : "gear"
                            label: page.width >= 540 ? (page.app.showInternalStartup ? qsTr("With internal") : qsTr("Apps only")) : ""
                            tip: page.app.showInternalStartup ? qsTr("Hide internal system services") : qsTr("Show internal system services")
                            onClicked: page.app.showInternalStartup = !page.app.showInternalStartup
                        }
                    ]

                    Repeater {
                        model: page.app.visibleStartup
                        Toggle {
                            required property var modelData
                            text: modelData.name || modelData.id
                            hint: modelData.system
                                ? (modelData.exec ? qsTr("System · %1").arg(modelData.exec) : qsTr("System-wide"))
                                : (modelData.exec || "")
                            on: !!modelData.enabled
                            onToggled: page.app.toggleStartup(modelData)
                        }
                    }

                    FieldRow {
                        visible: page.app.startupLoaded && page.app.visibleStartup.length === 0
                        text: page.app.query ? qsTr("No matches") : qsTr("No apps open at startup")
                        hint: page.app.query
                            ? qsTr("No startup item matches \"%1\".").arg(page.app.query)
                            : qsTr("Changes take effect next time you sign in.")
                    }
                }
            }

            Say {
                width: parent.width
                wrapMode: Text.Wrap
                quiet: true; size: 13
                text: qsTr("Changes take effect next time you sign in. Shares the same list as Settings.")
            }
        }
    }

    ScrollBar {
        target: flick
        visible: flick.contentHeight > flick.height + 1
        x: parent.width - width - Math.max(0, (Theme.rim - width) / 2)
        y: Theme.under
        height: Math.max(0, parent.height - y - Theme.rim)
    }
}

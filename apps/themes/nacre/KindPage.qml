import QtQuick
import Nakar.Parts
import Nakar.Nacre

// Everything of one kind: first what is on this computer, then what is published.
ScrollPage {
    id: page
    required property var app
    property string kind: "theme"
    readonly property var words: ({
        theme: [qsTr("On this computer"), "createTheme", qsTr("Create a theme"), qsTr("Starting from the one you use")],
        wallpaper: [qsTr("On this computer"), "createWallpaper", qsTr("Add a wallpaper"), qsTr("One photo, or one for day and one for night")],
        lock: [qsTr("On this computer"), "createLock", qsTr("Create a lock screen"), qsTr("Choose the clock and the photo")]
    })[kind]
    onKindChanged: toTop()
    PieceGrid { app: page.app; title: page.words[0]; list: page.app.of(page.kind, true); add: page.words[1]; addText: page.words[2]; addHint: page.words[3] }
    PieceGrid { app: page.app; title: qsTr("From people"); list: page.app.of(page.kind, false) }
    Reach { app: page.app; empty: !page.app.of(page.kind, false).length }
}

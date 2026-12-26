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
    // what is seen while the screen is not locked but nobody is there: it belongs to the theme
    Section {
        visible: page.kind === "lock"
        title: qsTr("While nobody is there")
        tools: [RoundButton { visible: saver.present; size: 28; soft: true; icon: "eye"; label: qsTr("See the screensaver"); onClicked: saver.try_() }]
        SaverRows { id: saver; bin: page.app.bin; onFailed: page.app.say(qsTr("Could not complete action"), true) }
    }
    PieceGrid { app: page.app; title: qsTr("From people"); list: page.app.of(page.kind, false) }
    Reach { app: page.app; empty: !page.app.of(page.kind, false).length }
}

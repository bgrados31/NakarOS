import QtQuick
import Nakar.Parts
import Nakar.Nacre

// What matches what is being typed, here and in the gallery.
ScrollPage {
    id: page
    required property var app
    PieceGrid { app: page.app; title: qsTr("On this computer"); list: page.app.found.filter(p => p.own) }
    PieceGrid { app: page.app; title: qsTr("Yours, and not on this computer"); list: page.app.found.filter(p => p.friend === "own") }
    PieceGrid { app: page.app; title: qsTr("From your friends"); list: page.app.found.filter(p => !!p.friend && p.friend !== "own") }
    PieceGrid { app: page.app; title: qsTr("From people"); list: page.app.found.filter(p => !p.own && !p.friend) }
    Blank { parent: page; visible: !page.app.found.length; icon: "search"; title: qsTr("Nothing matches"); text: qsTr("Try another word, or the name of who made it.") }
}

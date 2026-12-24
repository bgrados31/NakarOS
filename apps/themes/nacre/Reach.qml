import QtQuick
import Nakar.Parts
import Nakar.Nacre

// What to say when the gallery can't be seen: looking for it, no connection, or nothing published yet.
Column {
    id: reach
    required property var app
    property bool empty: false           // it was reached, but there is nothing of this kind
    width: parent ? parent.width : 0
    visible: note.visible || wait.visible
    Say { id: wait; visible: !reach.app.reached && reach.app.looking; width: parent.width; quiet: true; text: qsTr("Looking at what people have shared…") }
    Notice {
        id: note
        readonly property bool lost: !reach.app.reached && !reach.app.looking && reach.app.trouble !== ""
        visible: lost || reach.app.offline || reach.empty && reach.app.reached
        icon: reach.empty && reach.app.reached ? "share" : "wifiOff"
        title: lost ? qsTr("The gallery can’t be seen right now") : reach.app.offline ? qsTr("No connection") : qsTr("Nobody has shared one yet")
        text: lost ? reach.app.trouble : reach.app.offline ? qsTr("This is what was there last time. To get something you need internet.") : qsTr("Make yours and be the first: open it and choose “Share in the gallery”.")
        action: lost || reach.app.offline ? qsTr("Try again") : ""
        onClicked: reach.app.look(true)
    }
}

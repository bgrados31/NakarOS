import QtQuick
import Nakar.Parts

// Right column: options scroll down and, always visible below, the action plate and its buttons.
Item {
    id: side
    default property alias options: col.data
    property alias foot: feet.data
    property alias boxTitle: box.title
    property alias boxLine: box.line
    property alias boxReady: box.enabled
    required property var app
    signal go()
    Flickable {
        id: flick
        visible: height > 30
        width: parent.width; anchors.top: parent.top; anchors.bottom: under.top; anchors.bottomMargin: 12
        contentHeight: col.height; clip: true; boundsBehavior: Flickable.StopAtBounds
        Column { id: col; width: flick.width; spacing: 10 }
    }
    // more below
    Rectangle {
        visible: flick.contentY < flick.contentHeight - flick.height - 2
        anchors.bottom: flick.bottom; width: parent.width; height: 28
        gradient: Gradient { GradientStop { position: 0; color: Theme.fade(Theme.pageLow, 0) } GradientStop { position: 1; color: Theme.pageLow } }
    }
    Column {
        id: under
        width: parent.width; anchors.bottom: parent.bottom; spacing: 10
        PriceBox {
            id: box
            width: parent.width
            busy: side.app.work.busy; word: side.app.work.word.toUpperCase(); level: side.app.work.level
            onClicked: side.go(); onCancelled: side.app.work.cancel()
        }
        Column { id: feet; width: parent.width; spacing: 10 }
        Row {
            id: done
            readonly property var last: side.app.work.last
            visible: !!last && !side.app.work.busy && (last.path !== "" || last.open); spacing: 18
            component Go: TextLink { color: hovered ? Theme.white : Theme.teal; font.pixelSize: 12 }
            Go { visible: !!done.last && done.last.path !== ""; text: qsTr("Done  ·  Show in Files ›").toUpperCase(); onClicked: side.app.actions.act("reveal") }
            Go { visible: !!done.last && done.last.open; text: qsTr("Open it ›").toUpperCase(); onClicked: side.app.actions.act("openLast") }
        }
    }
}

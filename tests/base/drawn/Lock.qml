import QtQuick
import "lock"

// A lock drawn by a theme, for the tests: one colour, and it says in the log what it is told.
Item {
    id: view
    required property var lock
    readonly property int farewell: 200
    property bool failed: lock.choice === "lost"
    Hue { anchors.fill: parent; warm: view.lock.choice === "warm" }
    Text { anchors.centerIn: parent; font.pixelSize: 60; color: "white"; text: view.lock.text("HELLO") + " " + "•".repeat(view.lock.typed) }
    function say() { console.log("DRAWN", JSON.stringify({ place: lock.place, choice: lock.choice, hello: lock.text("HELLO"), person: lock.person !== "", typed: lock.typed, checking: lock.checking, host: lock.host })) }
    Component.onCompleted: say()
    Connections { target: view.lock; function onTypedChanged() { view.say() } function onCheckingChanged() { view.say() } function onTouchingChanged() { console.log("DRAWN touching", view.lock.touching) } function onRefused(finger) { console.log("DRAWN refused", finger) } function onGranted() { console.log("DRAWN granted") } }
}

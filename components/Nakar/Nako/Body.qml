import QtQuick

// The body of the mascot wherever it is seen: Nako, or the figure the theme draws in its place ("mascot": {"view": "Pet.qml"} in theme.json).
// Here stays all that moves it (gestures, moods, digging, what it wears), so the head treats both alike; the view only draws it.
// The view receives `nakar` and `rig`, which is this item, and fills it: its feet go at the bottom middle.
// If it fails to load, Nako comes back.
Nako {
    id: rig
    required property var nakar
    property bool held: false                // someone is dragging it
    property bool nested: false              // resting in the bar
    readonly property string view: String(nakar.mascot.view)
    readonly property string figure: nakar.mascot.figure
    readonly property var drawn: own.item
    bare: own.status === Loader.Ready && own.item !== null
    ownSigns: bare && drawn.signs === true
    Loader {
        id: own
        anchors.fill: parent
        function put() { if (rig.view) setSource(rig.view, {nakar: rig.nakar, rig: rig}); else source = "" }
        onStatusChanged: if (status === Loader.Error) console.warn("Theme: the mascot could not be drawn, Nako takes its place") // untranslated
    }
    onViewChanged: own.put()
    Component.onCompleted: if (own.status === Loader.Null) own.put()
}

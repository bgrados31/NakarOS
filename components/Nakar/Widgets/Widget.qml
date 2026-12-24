// Logic for a widget. What it does lives here, once; how it looks lives in `front`, a separate file that receives it as `w`.
// A theme can override it in "faces" in its theme.json. If omitted or broken, the widget's own face is used with the theme colors.
import QtQuick

Item {
    id: root
    property var nakar
    property var options: ({})
    property var place: ({})
    property url front
    readonly property url ofTheme: nakar && place.use ? nakar.widgets.face(place.use) : ""
    readonly property bool dressed: ofTheme != "" && !skin.fall         // uses the theme's face
    property alias face: skin.item
    Loader {
        id: skin
        anchors.fill: parent
        property bool fall: false
        readonly property url which: root.ofTheme != "" && !fall ? root.ofTheme : root.front
        onWhichChanged: put()
        Component.onCompleted: put()
        function put() { if (which != "" && root.nakar && root.place.use) setSource(which, {w: root}) }
        onStatusChanged: if (status === Loader.Error && which == root.ofTheme) Qt.callLater(() => fall = true)
    }
    onOfThemeChanged: skin.fall = false
    onPlaceChanged: if (!skin.item) skin.put()
}

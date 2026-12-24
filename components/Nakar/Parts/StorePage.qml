import QtQuick
import QtQuick.Shapes

// App home page: theme wallpaper and scrollable content. Provides grid measurements
// (`cols`, `tileW`, `gutter`) so all home pages collapse the same way in a narrow window.
Item {
    id: page
    default property alias content: body.data
    readonly property alias view: flick
    readonly property bool narrow: width < 700
    readonly property bool tall: width >= 700 && height > width * 1.3
    readonly property int cols: tall ? 2 : width >= 700 ? 4 : width >= 300 ? 2 : 1
    readonly property real side: narrow ? 16 : 40
    readonly property real gutter: narrow ? 16 : 80
    readonly property real gap: 16
    readonly property real tileW: (width - 2 * gutter - (cols - 1) * gap) / cols

    Rectangle {
        anchors.fill: parent
        gradient: Gradient {
            GradientStop { position: 0; color: Theme.pageTop }
            GradientStop { position: 1; color: Theme.pageLow }
        }
    }
    Shape {
        visible: Theme.angular
        anchors.fill: parent
        ShapePath {
            strokeWidth: 1; strokeColor: Theme.lineA(0.05); fillColor: "transparent"
            PathSvg { path: "M" + page.width * 0.55 + " 0 L" + page.width * 0.05 + " " + page.height + " M" + page.width * 1.05 + " " + page.height * 0.15 + " L" + page.width * 0.6 + " " + page.height }
        }
    }
    Flickable {
        id: flick
        anchors.fill: parent
        contentWidth: width
        contentHeight: Math.max(height, body.childrenRect.y + body.childrenRect.height + 24)
        boundsBehavior: Flickable.StopAtBounds
        clip: true
        Item { id: body; width: flick.width; height: childrenRect.y + childrenRect.height }
    }
    ScrollBar { target: flick; anchors.right: parent.right; anchors.rightMargin: 4; y: 44; height: parent.height - 48 }
}

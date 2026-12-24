import QtQuick
import QtQuick.Shapes

// Window buttons: `kind` is "full" or "close".
Item {
    id: btn
    property string kind: "close"
    signal clicked()
    width: 36; height: 36
    readonly property color tint: mouse.containsMouse ? Theme.red : Theme.cream
    Shape {
        visible: btn.kind === "full"
        anchors.centerIn: parent; width: 18; height: 18
        ShapePath {
            strokeWidth: 2.2; strokeColor: btn.tint; fillColor: "transparent"; joinStyle: ShapePath.MiterJoin; capStyle: ShapePath.FlatCap
            PathSvg { path: "M1 6 V1 H6 M12 1 H17 V6 M17 12 V17 H12 M6 17 H1 V12" }
        }
    }
    VIcon { visible: btn.kind === "close"; anchors.centerIn: parent; name: "plus"; rotation: 45; size: 22; color: btn.tint }
    MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: btn.clicked() }
}

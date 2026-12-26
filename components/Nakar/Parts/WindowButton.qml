import QtQuick
import QtQuick.Shapes

// Window buttons: `kind` is "min", "max", "unmax", "full" or "close".
Item {
    id: btn
    property string kind: "close"
    property string tip: ""
    signal clicked()
    width: 36; height: 36
    readonly property color tint: mouse.containsMouse ? Theme.red : Theme.cream
    readonly property var drawings: ({
        min: "M2 9 H16",
        max: "M2.5 2.5 H15.5 V15.5 H2.5 Z",
        unmax: "M2 6 H12 V16 H2 Z M6 6 V2 H16 V12 H12",
        full: "M1 6 V1 H6 M12 1 H17 V6 M17 12 V17 H12 M6 17 H1 V12"
    })
    Shape {
        visible: btn.kind !== "close"
        anchors.centerIn: parent; width: 18; height: 18
        ShapePath {
            strokeWidth: btn.kind === "full" ? 2.2 : 2; strokeColor: btn.tint; fillColor: "transparent"; joinStyle: ShapePath.MiterJoin; capStyle: ShapePath.FlatCap
            PathSvg { path: btn.drawings[btn.kind] ?? "" }
        }
    }
    VIcon { visible: btn.kind === "close"; anchors.centerIn: parent; name: "plus"; rotation: 45; size: 22; color: btn.tint }
    MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: btn.clicked() }
    Tip { shown: mouse.containsMouse; text: btn.tip }
}

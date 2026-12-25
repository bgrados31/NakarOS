import QtQuick
import QtQuick.Shapes
import Nakar.Parts

// Four corners around nothing: open it to the whole window.
Shape {
    property color color: Theme.cream
    property real size: 18
    width: size; height: size
    ShapePath { strokeWidth: 2; strokeColor: color; fillColor: "transparent"; joinStyle: ShapePath.MiterJoin; capStyle: ShapePath.FlatCap
        PathSvg { path: { const s = size, a = s * 0.36; return `M1 ${a} V1 H${a} M${s - a} 1 H${s - 1} V${a} M${s - 1} ${s - a} V${s - 1} H${s - a} M${a} ${s - 1} H1 V${s - a}`; } } }
}

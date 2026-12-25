import QtQuick
import "Icons.js" as Icons
import "Glyphs.js" as Glyphs
import "Strokes.js" as Strokes

// An icon. Rounded themes use Strokes.js; angular ones use Icons.js and, for files and their commands, Glyphs.js, that goes first in Files; anything missing there falls back to Strokes.js. "marca" is the theme emblem.
Image {
    id: root
    property string name: "mark"
    property color color: Theme.cream
    property real size: 24
    property real weight: size < 18 ? 2.1 : 1.8      // stroke width, only for stroke icons
    readonly property string tint: Qt.rgba(color.r, color.g, color.b, 1).toString()
    width: size; height: size
    sourceSize: Qt.size(size * 3, size * 3)
    smooth: true; mipmap: true
    source: "data:image/svg+xml;charset=utf-8," + encodeURIComponent(name === "mark" ? Icons.path(Theme.mark, tint) : !Theme.angular && Strokes.has(name) ? Strokes.svg(name, tint, weight) : Icons.has(name) && !(Theme.app === "files" && Glyphs.has(name)) ? Icons.svg(name, tint) : Glyphs.has(name) || !Strokes.has(name) ? Glyphs.svg(name, tint) : Strokes.svg(name, tint, 2))
    Behavior on opacity { NumberAnimation { duration: 140 } }
}

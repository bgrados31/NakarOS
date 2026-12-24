import QtQuick
import Nakar.Widgets

Widget {
    id: root
    front: Qt.resolvedUrl("Face.qml")

    readonly property string shape: options.shape === "row" ? "row" : "fan"
    readonly property string origin: options.origin === "used" ? "used" : "pinned"
    readonly property int limit: Math.max(3, Math.min(8, Math.round(Number(options.limit) || 5)))
    readonly property var source: {
        const used = nakar.apps.frequent ?? []
        const pinned = nakar.apps.pinned ?? []
        return origin === "used" && used.length > 0 ? used : pinned
    }
    readonly property var list: source.slice(0, limit).map(a => ({
        id: a.id,
        name: a.name,
        icon: a.icon || "application-x-executable",
        app: a
    }))

    property int atop: -1

    function focusOn(i) { atop = i >= 0 && i < list.length ? i : -1 }
    function drop(i) { if (atop === i) atop = -1 }
    function open(i) {
        const it = list[i]
        if (it && it.app) nakar.apps.launch(it.app)
    }
}

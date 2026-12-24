import QtQuick

// A spot to drop files: they go to `path`. If a drag hovers over it, emits `waited` so the folder opens and continues.
DropArea {
    id: spot
    required property var app
    property string path: ""
    property bool opens: true
    signal waited()
    onEntered: drag => drag.accepted = drag.hasUrls && app.drops.can(drag.urls, path)
    onDropped: ev => app.drops.take(ev, path)
    Timer { interval: 800; running: spot.containsDrag && spot.opens; onTriggered: spot.waited() }
}

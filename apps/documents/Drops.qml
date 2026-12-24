import QtQuick
import Nakar.Parts

// Drag and drop. Files can be dragged out from the start page; dropped files open or, when reordering pages, get appended.
Item {
    id: drops
    required property var app
    property bool busy: false
    Drag.dragType: Drag.Automatic
    Drag.supportedActions: Qt.CopyAction
    Drag.proposedAction: Qt.CopyAction
    Drag.onDragFinished: busy = false
    function start(e, picture) {
        if (!app.sel.has(e.path)) app.sel.only(e.path);
        busy = true;
        drops.Drag.mimeData = { "text/uri-list": app.sel.paths.map(Format.url).join("\r\n") + "\r\n" };
        drops.Drag.imageSource = picture ? picture.url : "";
        drops.Drag.active = true;
    }
    function pathsOf(urls) { return Array.from(urls || []).map(String).filter(u => u.startsWith("file://")).map(Format.fromUrl); }
    function can(urls, dest) { return !busy && pathsOf(urls).length > 0; }
    function take(ev, dest) {
        const paths = pathsOf(ev.urls);
        ev.accept(Qt.CopyAction);
        if (!paths.length) return;
        if (app.arranging) return app.actions.insert(paths, app.doc.pages);
        if (paths.length > 1 && paths.every(p => /\.(pdf|png|jpe?g|webp)$/i.test(p))) return app.actions.join(paths);
        app.openFile(paths[0]);
    }
}

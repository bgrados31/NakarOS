import QtQuick
import Nakar.Parts

// Drag and drop. Items dragged out are extracted to a temp copy first, so dragging starts when ready (if the mouse is still
// pressed). Inside the archive, dropping onto a folder moves it; items from outside are added.
Item {
    id: drops
    required property var app
    property var dragging: []                    // internal paths of dragged items
    property bool held: false
    property var shot: null
    Drag.dragType: Drag.Automatic
    Drag.supportedActions: Qt.CopyAction | Qt.MoveAction
    Drag.proposedAction: Qt.CopyAction
    Drag.onDragFinished: { dragging = []; shot = null; held = false; }
    function start(e, picture) {
        if (!app.sel.has(e.path)) app.sel.only(e.path);
        const list = app.sel.entries;
        shot = picture; held = true;
        if (app.mode !== "open") return launch(list.map(x => x.path), []);
        const ready = list.map(x => app.taken.copies[x.path]);
        if (ready.every(p => p)) return launch(ready, list.map(x => x.path));
        app.taken.many(list, paths => { list.forEach((x, i) => app.taken.copies[x.path] = paths[i]); if (held) launch(paths, list.map(x => x.path)); });
    }
    function launch(paths, inside) {
        dragging = inside.length ? inside : paths;
        drops.Drag.mimeData = { "text/uri-list": paths.map(Format.url).join("\r\n") + "\r\n" };
        drops.Drag.imageSource = shot ? shot.url : "";
        drops.Drag.active = true;
    }
    // mouse button released before the copy was ready
    function letGo() { if (held && !drops.Drag.active) { held = false; if (app.work.job && app.work.job.kind === "take") app.work.cancel(); } }

    function pathsOf(urls) { return Array.from(urls || []).map(String).filter(u => u.startsWith("file://")).map(Format.fromUrl); }
    function can(urls, dest) {
        if (!pathsOf(urls).length || app.work.busy) return false;
        if (app.mode !== "open") return !dragging.length;
        return app.pack.canEdit && (!dragging.length || !dragging.some(p => p === dest || dest.startsWith(p + "/")) && !dragging.every(p => Format.parent(p) === dest));
    }
    function take(ev, dest) { ev.accept(Qt.CopyAction); drop(ev.urls, dest); }
    function drop(urls, dest) {
        const paths = pathsOf(urls), mine = dragging;
        app.refocus();
        if (!paths.length) return app.say(qsTr("Only files can be dropped"), true);
        if (app.mode === "home") app.receive(paths);
        else if (app.mode === "make") app.make.add(paths);
        else if (mine.length) app.actions.moveInside(mine, dest);
        else app.actions.addPaths(paths, dest);
    }
}

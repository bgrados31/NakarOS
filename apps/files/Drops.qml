import QtQuick
import Nakar.Parts

// Drag and drop. From this window: Ctrl copies, otherwise moves on the same drive and copies across drives. From another app,
// same if moving is allowed. Web drops are always copied: the browser offers move and would lose its original.
Item {
    id: drops
    required property var app
    property var dragging: []              // paths of items dragged from here
    property string from: ""               // folder where the drag started
    property var shot: null                // drag cursor image; must be kept alive while dragging

    Drag.dragType: Drag.Automatic
    Drag.supportedActions: Qt.CopyAction | Qt.MoveAction
    Drag.proposedAction: Qt.MoveAction
    // dropped nowhere: if folders were opened along the way, return to where it started
    Drag.onDragFinished: action => {
        const back = from;
        dragging = []; shot = null; from = "";
        if (action === Qt.IgnoreAction && back && back !== app.dir) {
            app.navigate(back);
            app.say(qsTr("Drag cancelled: back in \"%1\"").arg(app.places.label(back)));
        }
    }
    // a card carries the whole selection, or just itself if unselected
    function urlsFor(e) {
        if (!app.sel.has(e.path)) app.sel.only(e.path); else app.sel.focusPath = e.path;
        dragging = app.sel.paths;
        return dragging.map(Format.url).join("\r\n") + "\r\n";
    }
    function start(e, picture) {
        from = app.dir;
        shot = picture;
        drops.Drag.mimeData = { "text/uri-list": urlsFor(e) };
        drops.Drag.imageSource = picture ? picture.url : "";
        drops.Drag.active = true;
    }

    function pathsOf(urls) { return Array.from(urls || []).map(String).filter(u => u.startsWith("file://")).map(Format.fromUrl); }
    // a folder cannot go inside itself, and nothing drops where it already is
    function can(urls, dest) {
        const paths = pathsOf(urls);
        if (!paths.length || dest === app.places.recent) return false;
        if (dest === app.places.starred) return true;
        return !paths.some(p => p === dest || dest.startsWith(p + "/")) && !paths.every(p => Format.parent(p) === dest);
    }
    function take(ev, dest) { ev.accept(drop(ev.urls, dest, ev.proposedAction, ev.supportedActions, ev.hasHtml)); }
    // return value sent to the source. Never report "moved" to another app: it could delete an original that was only copied here
    function drop(urls, dest, action, supported, web) {
        const own = dragging.length > 0, copy = own ? action === Qt.CopyAction : web || !(supported & Qt.MoveAction);
        const all = pathsOf(urls);
        if (!all.length) { app.say(qsTr("Only files can be dropped"), true); return Qt.IgnoreAction; }
        if (dest === app.places.recent) return Qt.IgnoreAction;
        if (dest === app.places.starred) { app.actions.star(all.filter(p => !app.isStarred(p)), true); return Qt.LinkAction; }
        const paths = all.filter(p => Format.parent(p) !== dest && p !== dest);
        if (!paths.length) return Qt.IgnoreAction;
        if (web && !own && dest === app.trashDir) { app.say(qsTr("Items from web pages don't go to Trash"), true); return Qt.IgnoreAction; }
        app.refocus();
        if (dest === app.trashDir) app.actions.trash(paths);
        else app.actions.transfer(copy ? "copy" : "auto", dest, paths, copy ? qsTr("copy") : qsTr("drop"));
        return own && !copy ? Qt.MoveAction : Qt.CopyAction;
    }
}

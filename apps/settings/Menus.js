.pragma library

function pageMore(app) {
    var items = [
        { label: qsTr("Refresh"), act: "reload", icon: "refresh", key: "F5" }
    ];
    if (app.canUndo) items.push({ label: qsTr("Undo last change"), act: "undo", icon: "undo", key: "Ctrl+Z" });
    if (app.pageId !== "startup") {
        items.push({ label: app.isPinned(app.pageId) ? qsTr("Unpin from Home") : qsTr("Pin to Home"), act: "pin", icon: "star", key: "Ctrl+D" });
    }
    if (app.pageMeta && app.pageMeta.resettable) {
        items.push({ sep: true });
        items.push({ label: qsTr("Restore factory defaults"), act: "resetPage", icon: "refresh", danger: true });
    }
    return items;
}

function pickList(options, current, prefix) {
    return options.map(function(o) {
        return { label: o.label, act: prefix + ":" + o.id, on: String(o.id) === String(current) };
    });
}

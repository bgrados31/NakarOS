import QtQuick
import Nakar.Index

// Central command table: buttons, menus, keyboard shortcuts, and IPC all call here.
QtObject {
    id: actions
    required property var app

    function act(order) {
        var s = String(order || "");
        var i = s.indexOf(":");
        var name = i >= 0 ? s.slice(0, i) : s;
        var arg = i >= 0 ? s.slice(i + 1) : "";
        var fn = table[name];
        if (fn) fn(arg);
        if (!app.asking && !app.searchOpen && !app.capturingShortcut) app.refocus();
    }

    readonly property var table: ({
        go: function(arg) { app.openTarget(arg); },
        back: function() { app.back(); },
        forward: function() { app.forward(); },
        reload: function() { app.reloadCurrent(); },
        save: function() { if (app.unsaved && !app.be.saving) app.saveChanges(false); },
        discard: function() { app.discardChanges(); },
        undo: function() { app.undoLast(); },
        pin: function() { app.togglePin(app.pageId); },
        full: function() { app.full = !app.full; },
        resetPage: function() { app.confirmResetPage(); },
        drawer: function() { app.drawerOpen = !app.drawerOpen; },
        search: function(q) { app.focusSearch(q); },
        confirmDisplay: function() { app.confirmDisplayChange(); },
        revertDisplay: function() { app.revertDisplayChange(); },
        copyReport: function() {
            var rep = app.be.diagnostic && app.be.diagnostic.report ? app.be.diagnostic.report : "";
            if (rep) {
                app.copyText(rep);
                app.toast.show(qsTr("Privacy-safe report copied"));
            }
        }
    })
}

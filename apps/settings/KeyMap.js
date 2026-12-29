.pragma library

// Global Settings shortcuts. They work the same in Nacre and Tactical.
function handle(a, ev) {
    var ctrl = (ev.modifiers & Qt.ControlModifier) !== 0;
    var alt = (ev.modifiers & Qt.AltModifier) !== 0;
    var shift = (ev.modifiers & Qt.ShiftModifier) !== 0;
    var k = ev.key;

    if (a.menu && a.menu.visible) {
        if (k === Qt.Key_Escape) { a.menu.close(); a.refocus(); return true; }
        if (k === Qt.Key_Down) { a.menu.step(1); return true; }
        if (k === Qt.Key_Up) { a.menu.step(-1); return true; }
        if (k === Qt.Key_Return || k === Qt.Key_Enter) { a.menu.activate(); return true; }
        return false;
    }

    if (a.capturingShortcut) return false;
    if (ctrl && k === Qt.Key_Q) { a.quit(); return true; }
    if (ctrl && k === Qt.Key_F) { a.focusSearch(""); return true; }
    if (ctrl && k === Qt.Key_K) { a.focusSearch(""); return true; }
    if (ctrl && k === Qt.Key_S) { a.actions.act("save"); return true; }
    if (ctrl && k === Qt.Key_Z) { a.actions.act("undo"); return true; }
    if (ctrl && k === Qt.Key_D) { a.actions.act("pin"); return true; }
    if (k === Qt.Key_F5) { a.actions.act("reload"); return true; }
    if (k === Qt.Key_F11) { a.actions.act("full"); return true; }
    if (alt && k === Qt.Key_Left) { a.actions.act("back"); return true; }
    if (alt && k === Qt.Key_Right) { a.actions.act("forward"); return true; }
    if (alt && k === Qt.Key_Home) { a.actions.act("go:startup"); return true; }

    if ((ctrl && k === Qt.Key_Tab) || (alt && k === Qt.Key_Down) || (alt && k === Qt.Key_Up)) {
        var dir = (shift || (alt && k === Qt.Key_Up)) ? -1 : 1;
        a.stepPage(dir);
        return true;
    }

    if (k === Qt.Key_Escape) {
        if (a.searchOpen) { a.closeSearch(); return true; }
        if (a.drawerOpen) { a.drawerOpen = false; return true; }
        if (a.canBack) { a.back(); return true; }
        return false;
    }

    // Typing any letter immediately opens search if no input field has focus
    if (!ctrl && !alt && ev.text && ev.text.length === 1 && /^[a-zA-Z0-9\u00C0-\u00FF]$/.test(ev.text)) {
        a.focusSearch(ev.text);
        return true;
    }
    return false;
}

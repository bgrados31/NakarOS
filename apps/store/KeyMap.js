.pragma library
// Store keyboard shortcuts (identical in both faces).
// Typing from any screen automatically opens search.

function handle(win, ev) {
    if (win.asking) return false;
    const ctrl = !!(ev.modifiers & Qt.ControlModifier);
    const alt = !!(ev.modifiers & Qt.AltModifier);
    const shift = !!(ev.modifiers & Qt.ShiftModifier);

    if (win.lightboxShown) {
        if (ev.key === Qt.Key_Escape) { win.closeLightbox(); return true; }
        if (ev.key === Qt.Key_Left) { win.stepLightbox(-1); return true; }
        if (ev.key === Qt.Key_Right) { win.stepLightbox(1); return true; }
        return true;
    }

    if (ev.key === Qt.Key_Escape) { win.goBack(); return true; }
    if (ev.key === Qt.Key_F5 || (ctrl && ev.key === Qt.Key_R)) { win.syncCatalog(true); return true; }
    if (ev.key === Qt.Key_F11) { win.toggleFull(); return true; }
    if (ctrl && ev.key === Qt.Key_F) { win.focusSearch(""); return true; }
    if (ctrl && ev.key === Qt.Key_O) { win.chooseFile(); return true; }
    if (ctrl && ev.key === Qt.Key_Q) { win.quit(); return true; }
    if ((alt && ev.key === Qt.Key_Left) || ev.key === Qt.Key_Backspace) {
        if (win.canGoBack) { win.goBack(); return true; }
    }

    if (ctrl && !shift && !alt) {
        if (ev.key === Qt.Key_1) { win.go("start"); return true; }
        if (ev.key === Qt.Key_2) { win.go("explore"); return true; }
        if (ev.key === Qt.Key_3) { win.go("library"); return true; }
        if (ev.key === Qt.Key_4) { win.go("updates"); return true; }
        if (ev.key === Qt.Key_5) { win.go("downloads"); return true; }
    }

    if (!ctrl && !alt && ev.key === Qt.Key_Slash) {
        win.focusSearch("");
        return true;
    }

    // Search from anywhere simply by starting to type
    if (!ctrl && !alt && ev.text && ev.text.length === 1) {
        const ch = ev.text;
        const code = ch.charCodeAt(0);
        if (code >= 33 && code !== 127) {
            win.focusSearch(ch);
            return true;
        }
    }
    return false;
}

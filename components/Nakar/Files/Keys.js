.pragma library

// Keyboard shortcuts shared across every app that shows files. `a`: the window. They return whether the key was handled.
// First, an open menu and quick look: while active, they own the keys and nothing gets deleted or moved.
function front(a, ev) {
    const k = ev.key, enter = k === Qt.Key_Return || k === Qt.Key_Enter;
    if (a.menu.visible) {
        if (k === Qt.Key_Escape) a.menu.close();
        else if (k === Qt.Key_Down) a.menu.step(1);
        else if (k === Qt.Key_Up) a.menu.step(-1);
        else if (enter) a.menu.activate();
        return true;
    }
    if ((ev.modifiers & Qt.ControlModifier) && k === Qt.Key_Q) { a.quit(); return true; }
    if (!a.quick || !a.quick.shown) return false;
    if (k === Qt.Key_Space || k === Qt.Key_Escape) a.quick.close();
    else if (k === Qt.Key_Left || k === Qt.Key_Up) a.quick.step(-1);
    else if (k === Qt.Key_Right || k === Qt.Key_Down) a.quick.step(1);
    else if (enter) a.quick.open();
    return true;
}
// Then, navigating files, their size, quick look, the menu, and type-to-search
function files(a, ev) {
    const ctrl = ev.modifiers & Qt.ControlModifier, shift = ev.modifiers & Qt.ShiftModifier, alt = ev.modifiers & Qt.AltModifier, k = ev.key;
    if (ctrl) switch (k) {
        case Qt.Key_F: a.focusSearch(""); return true;
        case Qt.Key_Plus: case Qt.Key_Equal: a.setZoom(a.zoom + 0.1); return true;
        case Qt.Key_Minus: a.setZoom(a.zoom - 0.1); return true;
        case Qt.Key_0: a.setZoom(1); return true;
    }
    const where = { [Qt.Key_Down]: "down", [Qt.Key_Up]: "up", [Qt.Key_Right]: "right", [Qt.Key_Left]: "left", [Qt.Key_Home]: "home", [Qt.Key_End]: "end" }[k];
    if (where && !alt) { a.move(where, shift); return true; }
    switch (k) {
        case Qt.Key_PageDown: a.page.scrollTo(a.page.view.contentY + a.page.view.height * 0.9); return true;
        case Qt.Key_PageUp: a.page.scrollTo(a.page.view.contentY - a.page.view.height * 0.9); return true;
        case Qt.Key_Space: if (!ctrl && !alt) { a.quick.toggle(); return true; } break;
        case Qt.Key_Menu: a.keyboardMenu(); return true;
        case Qt.Key_F10: if (shift) { a.keyboardMenu(); return true; } break;
    }
    if (!ctrl && !alt && ev.text && ev.text.length === 1 && ev.text >= " ") { a.focusSearch(ev.text); return true; }
    return false;
}

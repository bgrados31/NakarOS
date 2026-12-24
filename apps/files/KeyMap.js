.pragma library
.import Nakar.Files as Files

// Keyboard shortcuts for Collection. `a`: the window. Returns whether the key was handled.
function handle(a, ev) {
    const ctrl = ev.modifiers & Qt.ControlModifier, shift = ev.modifiers & Qt.ShiftModifier, alt = ev.modifiers & Qt.AltModifier;
    const K = Qt, k = ev.key, go = act => { a.actions.act(act); return true; };
    if (Files.Keys.front(a, ev)) return true;
    if (alt) switch (k) {
        case K.Key_Left: return go("back");
        case K.Key_Right: return go("forward");
        case K.Key_Up: return go("up");
        case K.Key_Home: return go("go:" + a.startDir);
        case K.Key_Return: case K.Key_Enter: return go("props");
    }
    if (ctrl && !shift && k >= K.Key_1 && k <= K.Key_9) { a.selectTab(k - K.Key_1); return true; }
    if (ctrl) switch (k) {
        case K.Key_C: return go(shift ? "copyPath" : "copy");
        case K.Key_X: return go("cut");
        case K.Key_V: return go("paste");
        case K.Key_Z: return go(shift ? "redo" : "undo");
        case K.Key_Y: return go("redo");
        case K.Key_A: return go("all");
        case K.Key_I: return go(shift ? "details" : "invert");
        case K.Key_D: return go("duplicate");
        case K.Key_H: return go("hidden");
        case K.Key_L: if (shift) return go("view"); a.editPath(); return true;
        case K.Key_N: return go(shift ? "mkdir" : "newWindow");
        case K.Key_W: a.closeTab(a.cur); return true;      // closing the last tab closes the window
        case K.Key_T: return go(shift ? "reopen" : "newTab");
        case K.Key_B: return go("favHere");
        case K.Key_Tab: case K.Key_PageDown: a.stepTab(1); return true;
        case K.Key_Backtab: case K.Key_PageUp: a.stepTab(-1); return true;
    }
    switch (k) {
        case K.Key_Escape: a.leave(); return true;
        case K.Key_Return: case K.Key_Enter: return go("open");
        case K.Key_Backspace: return go("back");
        case K.Key_F2: return go("rename");
        case K.Key_F5: return go("refresh");
        case K.Key_F9: a.toggleNav(); return true;
        case K.Key_Delete: return go(a.inTrash ? "deltrash" : "trash");
    }
    return Files.Keys.files(a, ev);
}

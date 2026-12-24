.pragma library
.import Nakar.Files as Files

// Keyboard shortcuts for Packages. `a`: the window. Returns whether the key was handled.
function handle(a, ev) {
    const ctrl = ev.modifiers & Qt.ControlModifier, shift = ev.modifiers & Qt.ShiftModifier, alt = ev.modifiers & Qt.AltModifier;
    const k = ev.key, go = act => { a.actions.act(act); return true; };
    if (Files.Keys.front(a, ev)) return true;
    if (alt && (k === Qt.Key_Left || k === Qt.Key_Up)) return go("back");
    if (ctrl) switch (k) {
        case Qt.Key_E: return go(shift ? "extractTo" : a.mode === "open" ? "extract" : "newPack");
        case Qt.Key_Return: case Qt.Key_Enter: a.actions.main(); return true;
        case Qt.Key_C: return go("copy");
        case Qt.Key_V: return go("paste");
        case Qt.Key_Z: return go(shift ? "redo" : "undo");
        case Qt.Key_Y: return go("redo");
        case Qt.Key_A: return go("all");
        case Qt.Key_I: return go(shift ? "details" : "invert");
        case Qt.Key_L: return go("view:" + (a.viewMode === "list" ? "cards" : "list"));
        case Qt.Key_O: return go("openPack");
        case Qt.Key_N: return go(shift ? "mkdir" : "newPack");
        case Qt.Key_W: Qt.quit(); return true;
    }
    switch (k) {
        case Qt.Key_Escape: a.leave(); return true;
        case Qt.Key_Return: case Qt.Key_Enter: return go("enter");
        case Qt.Key_Backspace: return go("back");
        case Qt.Key_F2: return go("rename");
        case Qt.Key_F5: return go("refresh");
        case Qt.Key_Delete: return go("remove");
    }
    return Files.Keys.files(a, ev);
}

.pragma library
.import Nakar.Files as Files

// Keyboard shortcuts for Documents. `a`: the window. Returns whether the key was handled.
function handle(a, ev) {
    const ctrl = ev.modifiers & Qt.ControlModifier, shift = ev.modifiers & Qt.ShiftModifier, alt = ev.modifiers & Qt.AltModifier, k = ev.key, enter = k === Qt.Key_Return || k === Qt.Key_Enter;
    const go = act => { a.actions.act(act); return true; };
    if (Files.Keys.front(a, ev)) return true;
    if (a.showing) return show(a, k);
    if (ctrl) switch (k) {
        case Qt.Key_O: return go("pick");
        case Qt.Key_N: return go("newText");
        case Qt.Key_W: if (a.mode === "open") return go("home"); a.quit(); return true;
        case Qt.Key_C: return go("copy");
        case Qt.Key_A: return go("all");
    }
    if (a.mode === "home") return home(a, ev, go, ctrl, shift, alt, k, enter);
    if (ctrl) switch (k) {
        case Qt.Key_S: return go(shift ? "saveAs" : "save");
        case Qt.Key_P: return go("print");
        case Qt.Key_F: return go("find");
        case Qt.Key_Z: return go(shift ? "redo" : "undo");
        case Qt.Key_Y: return go("redo");
        case Qt.Key_G: return a.paged ? go("goto") : false;
        case Qt.Key_H: return a.texted ? go("replace") : a.paged ? go("tool:mark") : false;
        case Qt.Key_D: return go("star");
        case Qt.Key_Plus: case Qt.Key_Equal: return go("zoomIn");
        case Qt.Key_Minus: return go("zoomOut");
        case Qt.Key_0: return go("zoom:100");
    }
    if (alt && k === Qt.Key_Left) return go("home");
    switch (k) {
        case Qt.Key_Escape: a.leave(); return true;
        case Qt.Key_F3: return go(shift ? "hit:-1" : "hit:1");
        case Qt.Key_F11: return go("full");
        case Qt.Key_Menu: a.keyboardMenu(); return true;
        case Qt.Key_F10: if (shift) { a.keyboardMenu(); return true; } break;
    }
    if (a.sheeted) return a.table.key(k, ev.modifiers);
    if (a.arranging) return pages(a, go, ctrl, shift, k, ev);
    if (a.paged) return paper(a, go, ctrl, shift, k, enter);
    return false;
}
function home(a, ev, go, ctrl, shift, alt, k, enter) {
    const tabs = ["all", "pdf", "text", "sheet", "slides", "star"];
    if (ctrl && k >= Qt.Key_1 && k <= Qt.Key_6) return go("tab:" + tabs[k - Qt.Key_1]);
    if (ctrl && k === Qt.Key_D) return go("star");
    switch (k) {
        case Qt.Key_Escape: a.leave(); return true;
        case Qt.Key_Return: case Qt.Key_Enter: return go("open");
        case Qt.Key_F2: return go("rename");
        case Qt.Key_Delete: return go("trash");
        case Qt.Key_F11: return go("full");
    }
    return Files.Keys.files(a, ev);
}
function paper(a, go, ctrl, shift, k, enter) {
    const p = a.paper;
    if (ctrl) switch (k) {
        case Qt.Key_Home: return go("first");
        case Qt.Key_End: return go("last");
        case Qt.Key_U: return go("tool:under");
        default: return false;
    }
    switch (k) {
        case Qt.Key_Down: p.scrollBy(70); return true;
        case Qt.Key_Up: p.scrollBy(-70); return true;
        case Qt.Key_Right: case Qt.Key_PageDown: return go("next");
        case Qt.Key_Left: case Qt.Key_PageUp: return go("prev");
        case Qt.Key_Space: p.scrollBy((p.height - p.headroom - p.footroom) * (shift ? -0.9 : 0.9)); return true;
        case Qt.Key_Home: return go("first");
        case Qt.Key_End: return go("last");
        case Qt.Key_Plus: case Qt.Key_Equal: return go("zoomIn");
        case Qt.Key_Minus: return go("zoomOut");
        case Qt.Key_0: return go("fit:auto");
        case Qt.Key_W: return go("fit:width");
        case Qt.Key_P: return go("fit:page");
        case Qt.Key_D: return go("pairs");
        case Qt.Key_N: return go("night");
        case Qt.Key_I: return go("side:index");
        case Qt.Key_F9: return go("side:pages");
        case Qt.Key_A: return go("annotate");
        case Qt.Key_O: return go("arrange");
        case Qt.Key_F: return go("full");
        case Qt.Key_F5: return go("show");
        case Qt.Key_Delete: case Qt.Key_Backspace: return go("remove");
        case Qt.Key_Return: case Qt.Key_Enter: if (p.held) return go("edit"); if (a.doc.query) return go(shift ? "hit:-1" : "hit:1"); return false;
    }
    const tools = { [Qt.Key_1]: "mark", [Qt.Key_2]: "under", [Qt.Key_3]: "strike", [Qt.Key_4]: "note", [Qt.Key_5]: "text", [Qt.Key_6]: "pen", [Qt.Key_7]: "brush", [Qt.Key_8]: "sign", [Qt.Key_9]: "erase" };
    return a.marking && tools[k] ? go("tool:" + tools[k]) : false;
}
function pages(a, go, ctrl, shift, k, ev) {
    switch (k) {
        case Qt.Key_R: return go(shift ? "pTurn:-90" : "pTurn:90");
        case Qt.Key_Delete: case Qt.Key_Backspace: return go("pDelete");
        case Qt.Key_E: return go("pExtract");
        case Qt.Key_D: return go("pDouble");
        case Qt.Key_U: return go("pInsert");
        case Qt.Key_O: return go("arrange");
    }
    return a.pageList.key(k, ev.modifiers);
}
function show(a, k) {
    const p = a.paper;
    if (k === Qt.Key_Escape || k === Qt.Key_F5 || k === Qt.Key_Q) a.stopShow();
    else if ([Qt.Key_Right, Qt.Key_Down, Qt.Key_Space, Qt.Key_PageDown, Qt.Key_Return, Qt.Key_Enter].indexOf(k) >= 0) a.showStep(1);
    else if ([Qt.Key_Left, Qt.Key_Up, Qt.Key_PageUp, Qt.Key_Backspace].indexOf(k) >= 0) a.showStep(-1);
    else if (k === Qt.Key_Home) a.showStep(-1e6);
    else if (k === Qt.Key_End) a.showStep(1e6);
    else if (k === Qt.Key_B || k === Qt.Key_Period) a.showBlack = !a.showBlack;
    return true;
}

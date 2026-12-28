import QtQuick
import Quickshell

// An application window. Closing it from anywhere also exits the process. If there are unsaved changes, `mayClose` returns
// false and prompts: the window stays open. To close from a button or key shortcut, call quit().
FloatingWindow {
    id: win
    color: Theme.nav
    property bool wasShown: false
    property var mayClose: null
    function quit() { if (!mayClose || mayClose()) Qt.quit(); }
    onVisibleChanged: {
        if (visible) wasShown = true;
        else if (wasShown) { if (mayClose && !mayClose()) visible = true; else Qt.quit(); }
    }

    readonly property string homeDir: Quickshell.env("HOME")
    readonly property string stateDir: Quickshell.env("XDG_STATE_HOME") || homeDir + "/.local/state"
    readonly property string cacheDir: Quickshell.env("XDG_CACHE_HOME") || homeDir + "/.cache"
    readonly property string bin: Quickshell.env("NAKAR_BIN") || "nakar"
    function nakar(...args) { return [bin].concat(args.map(String)) }
    // to the clipboard
    function copyText(t) { copier.text(t); }
    function copyPaths(list) { copier.paths(list); }
    Copier { id: copier }
    // common sizes: parts adapt with them
    Binding { target: Theme; property: "rim"; value: win.width < 620 ? 10 : 16 }
    readonly property bool carried: maximized && !fullscreen && Theme.carrying.includes(screen?.name ?? "")      // the bar of the desktop has its buttons
    readonly property bool compact: width < 480
    readonly property bool tight: width < 200
}

import Quickshell.Io

// Crop and annotate a photo in Satty: `edit(path)`. On save, the previous version goes to the trash. `finished` reports the outcome.
// Runs in its own session: closing the app does not close an unfinished drawing.
Process {
    id: editor
    required property var app            // the AppWindow
    property string path
    signal finished(string path, bool saved, string text)
    function edit(p) {
        if (running) return;
        path = p;
        command = ["setsid", "-w"].concat(app.nakar("photo", "edit", p));
        running = true;
    }
    onExited: code => finished(path, code === 0 || code === 5, ({
        0: qsTr("SAVED · PREVIOUS VERSION MOVED TO TRASH"), 3: qsTr("Drawing app (Satty) is not installed"),
        4: qsTr("Can't save to this folder"), 5: qsTr("Saved · previous version kept as \"_ANTERIOR\"") })[code] || "")
}

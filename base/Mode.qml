// Light, dark, or time-based. `nakar mode` saves and applies it; this chooses it and checks the clock.
import QtQuick
import Quickshell
import Quickshell.Io
import Nakar.Parts as Parts

Scope {
    id: root
    required property var clock
    readonly property string bin: Quickshell.env("NAKAR_BIN") || "nakar"
    readonly property string dir: (Quickshell.env("XDG_STATE_HOME") || Quickshell.env("HOME") + "/.local/state") + "/nakar/"
    property string chosen: "light"      // light, dark, or auto
    property string from: "19:00"
    property string to: "06:30"
    property bool dark: false
    function set(mode) { chosen = mode; Quickshell.execDetached([bin, "mode", mode]) }
    function hours(night, day) { chosen = "auto"; from = night; to = day; Quickshell.execDetached([bin, "mode", "auto", night, day]) }
    // Also tells the login screen whether to be light or dark, and to write the time as they read it
    function apply() { Quickshell.execDetached([bin, "mode", "apply"]) }
    function toggle() { set(dark ? "light" : "dark") }
    Connections { target: root.clock; enabled: root.chosen === "auto"; function onDateChanged() { root.apply() } }
    Connections { target: Parts.LocalTime; function onChosenChanged() { root.apply() } }
    FileView {
        path: root.dir + "mode"
        printErrors: false; watchChanges: true; onFileChanged: reload()
        onLoaded: { try { const m = JSON.parse(text()); root.chosen = m.mode; root.from = m.night ?? root.from; root.to = m.day ?? root.to; root.apply() } catch (e) {} }
        onLoadFailed: root.apply()
    }
    FileView { path: root.dir + "mode-now"; printErrors: false; watchChanges: true; blockLoading: true; onFileChanged: reload(); onLoaded: root.dark = text().trim() === "dark" }
}

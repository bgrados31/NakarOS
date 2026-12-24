//@ pragma AppId org.nakar.welcome
import QtQuick
import Quickshell
import Quickshell.Io
import Nakar.Parts
import "nacre" as Nacre

// Mode, wallpaper, programs, and what differs if coming from Windows. The first time Nako walks through it on the desktop (base/Tour.qml);
// this is for themes that opt out and to jump straight to a section: `nakar app welcome programs`. Every change applies immediately; it can be closed anytime and reopened from the launcher.
AppWindow {
    id: win
    title: qsTr("Welcome to NakarOS")
    implicitWidth: 960; implicitHeight: 700
    minimumSize: Qt.size(300, 260)

    readonly property var pages: ["mode", "background", "programs", "guide"]
    property int step: Math.max(0, pages.indexOf(Quickshell.env("NAKAR_FILE") || ""))
    readonly property int steps: pages.length
    property string person: ""             // what the user's name is, if the computer knows it
    property string mode: "light"
    property string wallpaper: ""
    property string own: ""
    property var look: null                // active theme: its wallpapers and colors
    property bool ready: false

    function go(n) { step = Math.max(0, Math.min(steps - 1, n)); }
    function next() { if (step < steps - 1) step++; else quit(); }
    function setMode(m) { mode = m; Quickshell.execDetached(nakar("mode", m)); }
    function setWallpaper(id) { wallpaper = id; Quickshell.execDetached(nakar("background", id)); }
    function launch(app, what) { Quickshell.execDetached(what ? nakar("app", app, what) : nakar("app", app)); }

    Process {
        running: true
        command: win.nakar("desktop", "themes", "list")
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    const r = JSON.parse(text);
                    win.look = r.themes.find(t => t.path === r.activeTheme) || r.themes[0] || null;
                    win.mode = r.mode || "light";
                    win.wallpaper = r.wallpaper || "";
                    if (win.wallpaper.startsWith("/")) win.own = win.wallpaper;
                } catch (e) { console.warn("Could not read the theme", e); }
                win.ready = true;
            }
        }
    }
    Process {
        running: true
        command: ["getent", "passwd", Quickshell.env("USER") || "-"]
        stdout: StdioCollector { onStreamFinished: win.person = (text.split(":")[4] || "").split(",")[0].trim().split(/\s+/)[0] }
    }

    // wallpaper can change externally: "Use a photo of mine" opens Gallery
    FileView {
        path: win.stateDir + "/nakar/wallpaper"
        printErrors: false; watchChanges: true
        onFileChanged: reload()
        onLoaded: { win.wallpaper = text().trim(); if (win.wallpaper.startsWith("/")) win.own = win.wallpaper; }
    }

    IpcHandler {
        target: "welcome"
        function open(page: string): void { win.go(Math.max(Number(page) || 0, win.pages.indexOf(page))); }
        function status(): string { return JSON.stringify({ step: win.step, mode: win.mode, wallpaper: win.wallpaper, ready: win.ready }); }
    }

    Shortcut { sequence: "Escape"; onActivated: win.quit() }
    Shortcut { sequence: "Alt+Right"; onActivated: win.go(win.step + 1) }
    Shortcut { sequence: "Alt+Left"; onActivated: win.go(win.step - 1) }

    Nacre.Face { app: win }
}

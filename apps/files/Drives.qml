import QtQuick
import Nakar.Parts
import Quickshell.Io

// Disks and USB drives with free space. Refreshes on plug, unplug, mount, or write.
Item {
    id: drives
    required property var engine
    required property string dir
    property var list: []                 // { path, label, icon, dev, mounted, eject, free, total, used }
    property string busyDev: ""           // drive currently being opened or ejected
    signal opened(string path)
    signal failed(string msg)

    // drive containing the open folder
    readonly property var current: {
        let best = null;
        list.forEach(d => { if (d.mounted && (dir === d.path || dir.startsWith(d.path === "/" ? "/" : d.path + "/")) && (!best || d.path.length > best.path.length)) best = d; });
        return best;
    }
    function byDev(dev) { return list.find(d => d.dev === dev) || null; }
    function refresh() {
        engine.run(["drives"], r => {
            if (r.ok) list = r.drives.filter(d => d.glyph !== "home").map(d => ({ path: d.path, label: d.label, icon: d.glyph, dev: d.dev || "", mounted: d.mounted, eject: !!d.eject,
                                                free: d.free, total: d.total, used: d.total && d.mounted ? 1 - d.free / d.total : 0 }));
        });
    }
    function mount(dev) {
        if (busyDev) return;
        busyDev = dev;
        engine.run(["mount", dev], r => { busyDev = ""; if (r.ok) opened(r.path); else failed(r.msg); });
    }
    function eject(dev, cb) {
        if (busyDev) return;
        busyDev = dev;
        engine.run(["eject", dev], r => { busyDev = ""; cb(r); });
    }

    Component.onCompleted: refresh()
    // btrfs takes up to half a minute to report freed space: poll several times
    property var waits: []
    Connections { target: drives.engine; function onWrote() { drives.waits = [2600, 7000, 25000]; soon.interval = 400; soon.restart(); } }
    Timer {
        id: soon
        interval: 400
        onTriggered: { drives.refresh(); if (drives.waits.length) { interval = drives.waits[0]; drives.waits = drives.waits.slice(1); restart(); } }
    }
    function lookSoon() { waits = []; soon.interval = 400; soon.restart(); }
    Timer { interval: 2000; repeat: true; running: drives.engine.transfers.length > 0; onTriggered: drives.refresh() }
    Timer { interval: 15000; repeat: true; running: drives.Window.active; onTriggered: drives.refresh() }
    Window.onActiveChanged: if (Window.active) lookSoon()
    Process { command: ["findmnt", "--poll", "--noheadings", "--output", "ACTION"]; running: true; stdout: SplitParser { onRead: drives.lookSoon() } }
    Process { command: ["udevadm", "monitor", "--udev", "--subsystem-match=block"]; running: true; stdout: SplitParser { onRead: line => { if (line.startsWith("UDEV ")) drives.lookSoon(); } } }
}

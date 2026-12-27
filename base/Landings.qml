// What has just been downloaded, told by Nako in a single balloon: if more arrive while it is open, it counts them there instead of losing them.
// It leaves on its own, and it does not speak until each file is whole: browsers save the place with the final name from the beginning.
import QtQuick
import Quickshell

Scope {
    id: root
    required property var brain
    required property var nakar
    property string folder: ""
    property var fresh: []                   // the ones of this balloon, latest first: {name, path}
    property var halves: []                  // the ones still arriving
    property int mine: -1                    // the number of the balloon, to know whether it is still the one open
    readonly property bool telling: brain.speech !== null && brain.speech.n === mine
    property double since: 0
    onTellingChanged: if (!telling && mine >= 0) { mine = -1; fresh = [] }

    readonly property var part: /\.(part|crdownload|tmp|download|partial|aria2|opdownload)$/i
    // "report.pdf" is not whole while there is a "report.pdf.part", or a "report.Xy12.pdf.part" as Firefox calls it
    function half(name, all) {
        const dot = name.lastIndexOf("."), stem = dot > 0 ? name.slice(0, dot) : name, end = dot > 0 ? name.slice(dot) : ""
        for (const n in all) if (part.test(n) && (n.startsWith(name + ".") || n.startsWith(stem + ".") && n.replace(part, "").endsWith(end))) return true
        return false
    }
    Watch {
        id: watch
        folder: "file://" + root.folder
        nameFilters: ["*"]
        onArrived: (name, path) => { if (!root.part.test(name) && !name.startsWith(".")) root.halves = root.halves.concat([{name: name, path: path}]) }
        onLooked: if (root.halves.length) whole.restart()
    }
    // What arrives together is told together
    Timer {
        id: whole
        interval: 700
        onTriggered: {
            const all = watch.known ?? {}, left = [], done = []
            for (const f of root.halves) if (f.name in all) (root.half(f.name, all) ? left : done).push(f)
            root.halves = left
            if (done.length) root.land(done.reverse())
        }
    }
    function land(files) {
        for (const f of files) brain.landed_(f)
        fresh = files.concat(fresh.filter(f => !files.some(x => x.path === f.path))); since = Date.now()
        tell()
    }
    function tell() {
        if (!fresh.length) return
        const last = fresh[0], n = fresh.length, one = n === 1
        const more = {lasts: 9000, act: telling ? "" : "point", every: 0, sign: "done",
            text: one ? brain.line("download", brain.errands.short(last.name)) : qsTr("%1 downloads are ready. The latest, “%2”").arg(n).arg(brain.errands.short(last.name)),
            buttons: [{id: "open", text: one ? qsTr("Open") : qsTr("Open the latest"), main: true}, {id: "show", text: one ? qsTr("Show where it is") : qsTr("See downloads")}],
            then: k => { Quickshell.execDetached(k === "open" ? ["xdg-open", last.path] : [nakar.bin, "show", last.path]); brain.quietDown() }}
        if (telling) { mine = -1; brain.say(more.text, more); mine = brain.speech?.n ?? -1; return }
        // He was saying something else: it waits for a moment, not forever
        if (brain.occupied) { if (Date.now() - since < 60000) again.restart(); else fresh = []; return }
        more.said = () => mine = brain.speech?.n ?? -1
        if (!brain.moment("download", [], more)) fresh = []
    }
    Timer { id: again; interval: 1500; onTriggered: root.tell() }
}

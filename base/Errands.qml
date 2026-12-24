// Nako's file errands: drop one (or several) onto it, it says what it can do and does it. The original is never touched:
// the output goes beside it under another name. It also tidies Downloads, which does move files, so it always asks and can be undone.
import QtQuick
import Quickshell

Scope {
    id: root
    required property var nakar
    required property var brain
    property var files: []
    property string doing: ""                // what it is currently doing
    property real progress: -1               // 0 to 1; -1 if unknown
    readonly property bool busy: doing !== ""
    property bool offered: false             // something is being dragged toward it
    readonly property var names: ({shrink: qsTr("Make it smaller"), jpg: qsTr("Turn into JPG"), png: qsTr("Turn into PNG"), pdf: qsTr("Turn into PDF"), images: qsTr("Extract its pages"), sound: qsTr("Extract the sound"), gif: qsTr("Make a GIF"),
        mp3: qsTr("Turn into MP3"), wav: qsTr("Turn into WAV"), zip: qsTr("Compress"), bottle: qsTr("Put in a bottle")})
    readonly property var during: ({shrink: qsTr("Squeezing…"), zip: qsTr("Packing it all in a box…"), gif: qsTr("Drawing the GIF…"), sound: qsTr("Listening closely…")})
    function size(n) { return Qt.locale().formattedDataSize(n, n < 1048576 ? 0 : 1, Locale.DataSizeTraditionalFormat) }

    // `list`: dropped items as file:// URLs
    function local(list) { return Array.from(list ?? []).map(String).filter(u => u.startsWith("file:///")).map(u => decodeURIComponent(u.slice(7))) }
    // Something is coming closer: steps out to catch it
    function near(on) {
        if (offered === on) return
        offered = on
        if (on) { brain.touch(); if (brain.out && !brain.hosted || brain.come("quick")) { brain.called = true; brain.say(brain.line("give"), {keep: true}); brain.body?.act("receive") } } else if (!busy) brain.quietDown()
    }
    function take(list) {
        offered = false
        if (!list.length) return
        if (busy) { brain.meant = "drop"; return brain.say(qsTr("One thing at a time, I've only got two claws")) }
        if (list.length === 1 && /\.bottle$/i.test(list[0])) return brain.bottles.openFile(list[0])
        files = list
        brain.touch(); brain.called = true
        tool.ask(["errand", "look"].concat(list), o => {
            if (!o.ok) return refuse(o.error)
            const what = o.howmany > 1 ? qsTr("%1 files, %2.").arg(o.howmany).arg(size(o.size)) : o.family === "folder" ? qsTr("The folder “%1”.").arg(short(o.name)) : qsTr("“%1”, %2.").arg(short(o.name)).arg(size(o.size))      // untranslated
            root.brain.body?.act("receive")
            root.brain.offer(what + " " + (o.can.length ? qsTr("What should I do with it?") : qsTr("I don't know what to do with this")), o.can.map((id, i) => ({id: id, text: id === "pdf" && o.howmany > 1 ? qsTr("Join into one PDF") : names[id], main: i === 0})).concat([{id: "no", text: qsTr("Nothing")}]), id => {
                if (id === "no") return root.brain.quietDown()
                if (id === "bottle") { root.brain.quietDown(); return root.brain.bottles.write("", "", root.files[0]) }
                root.make(id)
            })
        })
    }
    function short(name) { return name.length > 32 ? name.slice(0, 20) + "…" + name.slice(-10) : name }
    function refuse(why) { brain.mood = "sad"; brain.soothe(); brain.offer(why || qsTr("I couldn't manage that file"), [{id: "no", text: qsTr("Okay")}], () => brain.quietDown()) }
    function make(what) {
        doing = what; progress = -1
        brain.offer(during[what] ?? qsTr("On it…"), [{id: "no", text: qsTr("Never mind")}], () => { root.doing = ""; tool.drop(); root.brain.quietDown() })
        tool.ask(["errand", "make", what].concat(files), o => {
            root.doing = ""; root.progress = -1
            if (!o.ok) return refuse(o.error)
            const out = o.files[0], less = what === "shrink" && o.before > 0 ? qsTr("From %1 to %2").arg(size(o.before)).arg(size(o.now)) : qsTr("Done: “%1”").arg(short(out.split("/").pop()))
            if (what === "shrink" && o.equal > 0 && !(o.now < o.before)) return root.brain.offer(qsTr("It was already as small as it gets"), [{id: "no", text: qsTr("Okay")}], () => root.brain.quietDown())
            root.brain.meant = "done"
            root.brain.offer(less, [{id: "show", text: qsTr("Show where it is"), main: true}, {id: "open", text: qsTr("Open")}, {id: "no", text: qsTr("Thanks")}], id => {
                if (id === "show") Quickshell.execDetached([root.nakar.bin, "show", out]); else if (id === "open") Quickshell.execDetached(["xdg-open", out])
                if (id === "no") root.brain.trick("thanks"); else root.brain.quietDown()
            })
            root.brain.body?.act("celebrate")
        })
    }
    Tool { id: tool; bin: root.nakar.bin; onStep: o => { if (o.progress !== undefined) root.progress = o.progress } }

    // ── Descargas ──
    function plan(o) { return o.groups.slice(0, 4).map(g => qsTr("%1: %2").arg(g.title).arg(g.howmany)).join(", ") + (o.groups.length > 4 ? "…" : "") }
    function tidy(cb) {
        tidier.ask(["downloads", "look"], o => {
            if (!o.ok) return cb({ok: false, text: o.error})
            if (!o.howmany) return cb({ok: true, text: qsTr("Everything in Downloads is already in its place")})
            cb({ok: true, text: qsTr("There are %1 loose files. They'd go like this: %2").arg(o.howmany).arg(plan(o)), actions: [{text: qsTr("Tidy them"), run: () => root.sort()}, {text: qsTr("Leave them"), run: null}]})
        })
    }
    function sort() {
        brain.body?.act("bury"); brain.say(qsTr("Sweeping up…"), {keep: true})
        tidier.ask(["downloads", "sort"], o => {
            if (!o.ok) return refuse(o.error)
            root.brain.meant = "sparks"
            root.brain.offer(qsTr("Done: %1 files in their folders").arg(o.moved), [{id: "show", text: qsTr("View"), main: true}, {id: "back", text: qsTr("Put it back")}, {id: "no", text: qsTr("Thanks")}], id => {
                if (id === "back") return root.untidy(r => root.brain.say(r.text))
                if (id === "show") Quickshell.execDetached(["xdg-open", o.folder])
                if (id === "no") root.brain.trick("thanks"); else root.brain.quietDown()
            })
        })
    }
    function untidy(cb) { tidier.ask(["downloads", "undo"], o => cb(o.ok ? {ok: true, text: qsTr("Everything as it was")} : {ok: false, text: o.error})) }
    // Once a week it checks if there are many loose files and mentions it
    function lookDownloads() {
        const now = Date.now()
        if (now - (brain.memory.swept ?? 0) < 7 * 86400000 || tidier.busy || brain.occupied || brain.focus.on) return
        tidier.ask(["downloads", "look"], o => {
            if (!o.ok || o.howmany < 40) { if (o.ok) root.brain.remember({swept: now - 6 * 86400000}); return }       // check again tomorrow
            if (root.brain.moment("messy", [o.howmany], {need: 2, every: 0, prop: "magnifier", buttons: [{id: "yes", text: qsTr("See how it'd look"), main: true}, {id: "no", text: qsTr("Not now")}], then: id => {       // untranslated
                if (id === "no") return root.brain.quietDown()
                root.tidy(r => root.brain.answer(r))
            }})) root.brain.remember({swept: now})
        })
    }
    Tool { id: tidier; bin: root.nakar.bin }
}

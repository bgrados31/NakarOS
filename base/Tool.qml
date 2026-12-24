// A `nakar` tool that replies in JSON, one line at a time. Requests are queued in order.
//   ask(["memories", "list"], o => …)          the last thing it says, or {ok: false, error}
//   ask([…], o => …, {text to stdin})          and with `step`, whatever it reports along the way
import QtQuick
import Quickshell.Io

Process {
    id: root
    required property string bin
    property var line: []
    property var job: null
    property var last: null
    readonly property bool busy: job !== null
    signal step(var o)
    function ask(args, done, input) { line.push({args: args, done: done, input: input}); next() }
    function next() {
        if (job || !line.length) return
        job = line.shift(); last = null
        command = [bin].concat(job.args); stdinEnabled = job.input !== undefined; running = true
        if (job.input !== undefined) { write(JSON.stringify(job.input)); stdinEnabled = false }
    }
    // Leaves it unfinished: `nakar` shows nothing until it is done
    function drop() { if (job) { job.done = null; running = false } }
    stdout: SplitParser { onRead: t => { try { const o = JSON.parse(t); root.last = o; if (o.ok === undefined) root.step(o) } catch (e) {} } }
    onExited: {
        const j = job, o = last && last.ok !== undefined ? last : {ok: false, error: qsTr("Something went wrong")}
        job = null
        if (j?.done) j.done(o)
        Qt.callLater(next)
    }
}

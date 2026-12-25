import QtQuick
import Quickshell.Io

// Conversation with a persistent `nakar` subprocess ("… escuchar"): one request per line and one response with its `id`.
// ask(order, options, cb, onLine) returns the request number; cb receives { ok, error, code, …data } (a list in `items`) and onLine gets
// earlier chunks. cancel(number) drops it. Unsolicited messages from the program are emitted on `told`.
Item {
    id: talk
    required property var command                // the full command
    property bool alive: proc.running
    property int last: 0
    property var waiting: ({})
    property var queue: []
    signal told(var ev)
    signal broke()                               // it crashed partway through

    function ask(what, opts, cb, onLine) {
        const id = ++last;
        waiting[id] = { cb: cb || null, onLine: onLine || null };
        const order = Object.assign({ id: id, do: what }, opts || {});
        if (order.id !== id) order.request = id;     // the order is about something with its own `id`: the answer comes back by `request`
        send(order);
        return id;
    }
    function cancel(id) {
        if (!waiting[id]) return;
        delete waiting[id];
        send({ id: id, cancel: true });
    }
    function send(o) {
        const line = JSON.stringify(o) + "\n";
        if (proc.ready) return proc.write(line);
        queue.push(line);
        proc.running = true;
    }
    function stop() { waiting = {}; queue = []; proc.running = false; }

    Process {
        id: proc
        property bool ready: false
        command: talk.command
        stdinEnabled: true
        onStarted: { ready = true; const q = talk.queue; talk.queue = []; q.forEach(l => write(l)); }
        stdout: SplitParser {
            onRead: line => {
                let r; try { r = JSON.parse(line); } catch (e) { return; }
                const w = r.id !== undefined ? talk.waiting[r.id] : null;
                if (r.id === undefined) { if (r.event) talk.told(r); return; }
                if (!w) return;                  // no longer needed
                if (r.ok === undefined && r.error === undefined) { if (w.onLine) w.onLine(r); return; }
                delete talk.waiting[r.id];
                if (w.cb) w.cb(Object.assign({}, r, Array.isArray(r.data) ? { items: r.data } : r.data || {}, { ok: r.ok === true && !r.error }));
            }
        }
        onExited: {
            ready = false;
            const left = talk.waiting;
            talk.waiting = {};
            const cut = Object.keys(left).length > 0;
            for (const id in left) if (left[id].cb) left[id].cb({ ok: false, code: "broken", error: qsTr("The helper process closed unexpectedly") });
            if (cut) talk.broke();
        }
    }
}

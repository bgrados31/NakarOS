import QtQuick
import Nakar.Parts

// The open document. Everything known about it and done to it goes through here via `nakar documents listen`.
// Pages are 0-indexed and coordinates run from 0 to 1 within the page, from the top-left corner.
Item {
    id: doc
    required property var app
    property string file: ""
    property string password: ""
    property var info: null
    property bool loading: false
    property bool converting: false
    property var trouble: null                   // { title, text, code }
    readonly property string name: Format.baseName(file)
    readonly property string kind: info ? info.kind : ""        // pdf | sheet | text
    readonly property int pages: info && info.pages || 0
    readonly property var sizes: info && info.sizes || []
    readonly property bool canEdit: !!info && info.canEdit === true
    // human-readable type: a Word file looks like pages but is a text document
    readonly property string sort: kind === "sheet" ? "sheet" : kind === "text" ? "text" : /^(pptx?|ppsx?|odp)$/.test(Format.ext(file)) ? "slides" : info && info.office ? "word" : "pdf"

    signal opened()
    signal rewritten()                           // modified by another program

    Talk {
        id: talk
        command: doc.app.nakar("documents", "listen")
        onTold: ev => {
            if (ev.event === "converting") doc.converting = true;
            else if (ev.event === "change") again.restart();
        }
        // crashed: reload once, along with unsaved changes
        onBroke: {
            if (!doc.file || doc.trouble || doc.loading) return;
            if (doc.kind === "text" || twice.running) { if (doc.kind !== "text") doc.fail({ code: "broken", error: "" }); return; }
            twice.start(); doc.load();
        }
    }
    Timer { id: twice; interval: 20000 }
    Timer { id: again; interval: 400; onTriggered: doc.rewritten() }
    function ask(what, opts, cb, onLine) { return talk.ask(what, opts, cb, onLine); }
    function drop(id) { talk.cancel(id); }

    function open(path, pass) {
        if (path !== file) password = "";
        file = path; if (pass !== undefined) password = pass;
        load();
    }
    function load(cb) {
        const f = file;
        loading = true; converting = false; trouble = null;
        ask("open", { path: f, password: password || undefined }, r => {
            if (f !== file) return;
            loading = converting = false;
            if (!r.ok) return fail(r);
            outline = [];
            undoable = !!r.undo; redoable = !!r.redo; dirty = !!r.dirty;
            info = r;
            texts = {}; links = {}; stamps = {}; epoch++;       // after `info`: when switching, pages have already requested items with the old number
            if (r.kind === "pdf") {
                if (r.hasOutline) ask("index", {}, o => { if (f === file && o.ok) outline = o.items || []; });
                readMarks();
            }
            opened();
            if (cb) cb();
        });
    }
    function fail(r) {
        loading = converting = false; info = null;
        const t = {
            password: [password ? qsTr("Wrong password") : qsTr("Protected"), password ? qsTr("Try again.") : qsTr("Enter its password to view it.")],
            damaged: [qsTr("Cannot be read"), qsTr("The file is damaged or incomplete.")],
            missing: [qsTr("No longer there"), qsTr("The file was moved, renamed, or deleted.")],
            perm: [qsTr("Can't open"), qsTr("You don't have permission to read this file.")],
            office: [qsTr("LibreOffice required"), qsTr("With it, Word, PowerPoint, and OpenDocument files open right here.")],
            big: [qsTr("File is too large"), qsTr("A file this large won't fit in memory.")],
            broken: [qsTr("Something went wrong reading it"), qsTr("Your saved work is safe.")]
        }[r.code] || [qsTr("Can't open"), r.error || qsTr("This document cannot be viewed here.")];
        trouble = { title: t[0], text: t[1], code: r.code || "" };
    }
    function close() {
        talk.stop();
        file = ""; password = ""; info = null; trouble = null; loading = converting = false;
        outline = []; notes = []; fields = []; texts = {}; links = {}; dirty = undoable = redoable = false;
    }

    // ── rendering ───────────────────────────────────────────────────────────
    property int epoch: 0                        // different document, or different pages
    property var stamps: ({})                    // page -> how many times it changed
    function stamp(p) { return epoch + "." + (stamps[p] || 0); }

    // ── text and links, loaded on demand ────────────────────────────────────
    property var texts: ({})                     // page -> { text, boxes, lines }
    property var links: ({})
    signal textReady(int page)
    function wantText(p) {
        if (texts[p] !== undefined || kind !== "pdf" || p < 0 || p >= pages) return;
        const at = epoch;
        texts[p] = null;
        ask("text", { page: p }, r => { if (at !== epoch) return; texts[p] = r.ok ? lined(r) : { text: "", boxes: [], lines: [] }; textReady(p); });
        ask("links", { page: p }, r => { if (at !== epoch || !r.ok) return; const l = Object.assign({}, links); l[p] = r.items || []; links = l; });
    }
    // lines: where each starts and ends, and its bounding box
    function lined(r) {
        const t = r.text, b = r.boxes, lines = [];
        let cur = null;
        for (let i = 0; i < t.length; i++) {
            const x = b[4 * i] / 1e4, y = b[4 * i + 1] / 1e4, w = b[4 * i + 2] / 1e4, h = b[4 * i + 3] / 1e4;
            if (t[i] === "\n" || t[i] === "\r") { if (cur) cur.end = i + 1; cur = null; continue; }
            if (!(w > 0 && h > 0)) { if (cur) cur.end = i + 1; continue; }
            const mid = y + h / 2;
            if (!cur || mid < cur.y0 || mid > cur.y1 || x < cur.x1 - 0.2) { cur = { start: i, end: i + 1, x0: x, x1: x + w, y0: y, y1: y + h }; lines.push(cur); continue; }
            cur.end = i + 1; cur.x0 = Math.min(cur.x0, x); cur.x1 = Math.max(cur.x1, x + w); cur.y0 = Math.min(cur.y0, y); cur.y1 = Math.max(cur.y1, y + h);
        }
        return { text: t, boxes: b, lines: lines };
    }
    // character at a point; `near`: closest one. Returns the gap index between characters (0...n) or -1
    function charAt(p, x, y, near) {
        const t = texts[p];
        if (!t || !t.lines.length) return -1;
        let line = null, far = 1e9;
        for (const l of t.lines) {
            const dy = y < l.y0 ? l.y0 - y : y > l.y1 ? y - l.y1 : 0, dx = x < l.x0 ? l.x0 - x : x > l.x1 ? x - l.x1 : 0, d = dy * 3 + dx;
            if (d < far) { far = d; line = l; }
        }
        if (!near && far > 0.004) return -1;
        for (let i = line.start; i < line.end; i++) {
            const bx = t.boxes[4 * i] / 1e4, bw = t.boxes[4 * i + 2] / 1e4;
            if (bw > 0 && x < bx + bw / 2) return i;
        }
        let e = line.end;
        while (e > line.start && /[\r\n]/.test(t.text[e - 1])) e--;
        return e;
    }
    function wordAt(p, i) {
        const t = texts[p]; if (!t) return [i, i];
        const is = c => c !== undefined && (/[\d_'’-]/.test(c) || c.toLowerCase() !== c.toUpperCase());
        let a = i, b = i;
        while (a > 0 && is(t.text[a - 1])) a--;
        while (b < t.text.length && is(t.text[b])) b++;
        return [a, b];
    }
    function lineAt(p, i) { const t = texts[p], l = t && t.lines.find(l => i >= l.start && i <= l.end); return l ? [l.start, l.end] : [i, i]; }
    // bounding boxes for a text range, one per line
    function boxesOf(p, a, b) {
        const t = texts[p], out = [];
        if (!t) return out;
        for (const l of t.lines) {
            const s = Math.max(a, l.start), e = Math.min(b, l.end);
            if (s >= e) continue;
            let x0 = 9, x1 = -9;
            for (let i = s; i < e; i++) { const w = t.boxes[4 * i + 2]; if (w > 0) { x0 = Math.min(x0, t.boxes[4 * i] / 1e4); x1 = Math.max(x1, (t.boxes[4 * i] + w) / 1e4); } }
            if (x1 > x0) out.push([x0, l.y0, x1 - x0, l.y1 - l.y0]);
        }
        return out;
    }

    // ── cambios ─────────────────────────────────────────────────────────────
    property var outline: []                     // { t, d, page, y }
    property var notes: []
    property var fields: []
    property bool undoable: false
    property bool redoable: false
    property bool dirty: false
    property bool saving: false
    property int busy: 0
    function readMarks(cb) { const at = epoch; ask("marks", {}, r => { if (at !== epoch) return; if (r.ok) { notes = (r.notes || []).filter(n => n.type !== "link"); fields = r.fields || []; } if (cb) cb(); }); }
    function settle(r) {
        undoable = !!r.undo; redoable = !!r.redo; dirty = !!r.dirty;
        if (r.sizes) {                           // different pages, or different order
            info = Object.assign({}, info, { pages: r.pages, sizes: r.sizes });
            texts = {}; links = {}; stamps = {}; epoch++;
            if (info.hasOutline) ask("index", {}, o => { if (o.ok) outline = o.items || []; });
        } else {
            const s = Object.assign({}, stamps);
            const all = (r.changed || []).length >= pages && pages > 1;      // undoing may restore a different order with the same dimensions
            if (all) links = {};
            (r.changed || []).forEach(p => { s[p] = (s[p] || 0) + 1; delete texts[p]; });
            stamps = s;
            if (all && info.hasOutline) ask("index", {}, o => { if (o.ok) outline = o.items || []; });
        }
        readMarks();
    }
    function change(ops, cb) {
        if (!canEdit) return app.say(info && info.office ? qsTr("This is a preview: open it in LibreOffice to edit") : qsTr("This PDF does not allow edits"), true);
        step("change", { ops: ops }, cb);
    }
    function undo(cb) { if (undoable) step("undo", {}, cb); }
    function redo(cb) { if (redoable) step("redo", {}, cb); }
    function step(what, opts, cb) {
        busy++;
        ask(what, opts, r => { busy--; if (r.ok) settle(r); else app.say(r.error || qsTr("Operation failed"), true); if (cb) cb(r); });
    }
    function save(opts, cb) {
        if (saving) return;
        saving = true;
        ask("save", opts || {}, r => {
            saving = false;
            if (r.ok && !(opts && opts.toCopy)) { dirty = false; if (r.path) file = r.path; info = Object.assign({}, info, { modified: r.modified || info.modified }); }
            if (cb) cb(r);
        });
    }
    // chose not to save: do not prompt again when opening it
    function forget(cb) { const was = dirty; dirty = false; if (was && kind === "pdf") ask("forget", {}, () => cb()); else cb(); }
    // what is under a point: most recently added first
    function noteAt(p, x, y) {
        const s = sizes[p] || [600, 800], mx = 3 / s[0], my = 3 / s[1];
        for (let i = notes.length - 1; i >= 0; i--) {
            const n = notes[i];
            if (n.page !== p) continue;
            const list = n.boxes && n.boxes.length ? n.boxes : n.box ? [n.box] : [];
            if (list.some(b => x >= b[0] - mx && x <= b[0] + b[2] + mx && y >= b[1] - my && y <= b[1] + b[3] + my)) return n;
        }
        return null;
    }
    function linkAt(p, x, y) { return (links[p] || []).find(l => x >= l.box[0] && x <= l.box[0] + l.box[2] && y >= l.box[1] && y <= l.box[1] + l.box[3]) || null; }

    // ── buscar ──────────────────────────────────────────────────────────────
    property string query: ""
    property var hits: []
    property int hit: -1
    property bool searching: false
    property int search: 0
    readonly property var hitsOf: { const m = {}; hits.forEach((h, i) => (m[h.page] = m[h.page] || []).push(i)); return m; }
    signal shown(var h)
    function find(q, from) {
        if (search) drop(search);
        query = q; hits = []; hit = -1; search = 0;
        searching = q.trim() !== "";
        if (!searching) return;
        const got = [], here = from || 0;
        search = ask("search", { q: q.trim() }, r => { searching = false; search = 0; flush(); }, l => { if (l.chunk) { got.push(...l.chunk); if (!soon.running) soon.start(); } });
        const mine = search;
        flush = () => {
            hits = got.slice();
            if (hit < 0 && hits.length) { let i = hits.findIndex(h => (h.page !== undefined ? h.page : h.sheet) >= here); if (i < 0 && searching) return; go(i < 0 ? 0 : i); }
        };
    }
    property var flush: () => {}
    Timer { id: soon; interval: 90; onTriggered: doc.flush() }
    function go(i) { if (!hits.length) return; hit = (i + hits.length) % hits.length; shown(hits[hit]); }
    function nextHit(d) { go(hit < 0 ? 0 : hit + d); }
}

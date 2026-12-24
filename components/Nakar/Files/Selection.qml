import QtQuick

// Selection: via click, Ctrl, Shift, arrows, or a box. `flat` is everything visible, in reading order.
QtObject {
    id: sel
    property var flat: []
    property var byPath: ({})
    property var picked: ({})                  // ruta → true
    property string focusPath: ""
    property string anchor: ""
    readonly property var entries: flat.filter(e => picked[e.path] === true)
    readonly property int count: entries.length
    readonly property var one: count === 1 ? entries[0] : null
    readonly property var paths: entries.map(e => e.path)

    function has(p) { return picked[p] === true; }
    function set(paths) { const m = {}; paths.forEach(p => m[p] = true); picked = m; }
    function only(p) { set(p ? [p] : []); focusPath = p; anchor = p; }
    function clear() { set([]); }
    function all() { set(flat.map(e => e.path)); }
    function invert() { set(flat.filter(e => !picked[e.path]).map(e => e.path)); }
    function toggle(p) { const m = Object.assign({}, picked); if (m[p]) delete m[p]; else m[p] = true; picked = m; focusPath = p; anchor = p; }
    function range(a, b) {
        const x = byPath[a], y = byPath[b];
        if (!x || !y) return only(b);
        set(flat.slice(Math.min(x.fi, y.fi), Math.max(x.fi, y.fi) + 1).map(e => e.path));
        focusPath = b;
    }
    // the folder changed: keep whatever is still there
    function refresh(list) {
        const m = {};
        list.forEach(e => m[e.path] = e);
        byPath = m; flat = list;
        const keep = Object.keys(picked).filter(p => m[p]);
        if (keep.length !== Object.keys(picked).length) set(keep);
    }

    // ← → follow reading order; ↑ ↓ move to the adjacent row, to the closest card in that column
    function move(where, extend) {
        if (!flat.length) return null;
        const cur = byPath[focusPath];
        let t = cur;
        if (where === "end") t = flat[flat.length - 1];
        else if (!cur || where === "home") t = flat[0];
        else if (where === "right") t = flat[Math.min(flat.length - 1, cur.fi + 1)];
        else if (where === "left") t = flat[Math.max(0, cur.fi - 1)];
        else {
            const d = where === "down" ? 1 : -1;
            let i = cur.fi;
            while (flat[i] && flat[i].y === cur.y) i += d;
            if (flat[i]) {
                const y = flat[i].y;
                let best = 1e9;
                for (; flat[i] && flat[i].y === y; i += d) { const far = Math.abs(flat[i].col - cur.col); if (far < best) { best = far; t = flat[i]; } }
            }
        }
        if (extend && anchor) range(anchor, t.path); else only(t.path);
        return t;
    }

    // ── selection box, in page coordinates ──
    property var box: null                     // { x0, y0, x1, y1, moved, base, key }
    readonly property bool boxing: !!box && box.moved
    function boxStart(x, y, adding) { box = { x0: x, y0: y, x1: x, y1: y, moved: false, base: adding ? Object.assign({}, picked) : {}, key: null }; }
    function boxMove(x, y, rectOf) {
        if (!box) return;
        const r = Object.assign({}, box, { x1: x, y1: y });
        if (!r.moved && Math.abs(x - r.x0) + Math.abs(y - r.y0) < 6) return;       // still a click
        r.moved = true;
        const L = Math.min(r.x0, x), R = Math.max(r.x0, x), T = Math.min(r.y0, y), B = Math.max(r.y0, y), m = Object.assign({}, r.base);
        let last = "";
        for (const e of flat) {
            if (e.y > B) break;
            const c = rectOf(e);
            if (c.y + c.height > T && c.x < R && c.x + c.width > L) { m[e.path] = true; last = e.path; }
        }
        const key = Object.keys(m).join("\n");
        if (key !== r.key) { r.key = key; picked = m; if (last) focusPath = last; }
        box = r;
    }
    function boxEnd() { const moved = boxing; if (moved && focusPath) anchor = focusPath; box = null; return moved; }
}

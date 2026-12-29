.pragma library
// The screens on the table: what each one takes, where a dragged one lands, and how all stay together, without gaps or one over another.
// Everything in the units the desktop uses: pixels divided by the scale.

function mode(o) {
    var all = o.modes || [];
    return all.find(function(m) { return m.id === o.currentModeId; }) || all.find(function(m) { return m.current; }) || { w: 1920, h: 1080, hz: 60 };
}
function size(o) {
    var m = mode(o), s = Math.max(0.5, Number(o.scale) || 1), lying = o.rotation === 90 || o.rotation === 270;
    return { w: Math.round((lying ? m.h : m.w) / s), h: Math.round((lying ? m.w : m.h) / s) };
}
// Has a place of its own: it is on, and does not repeat another
function placed(o) { return o.enabled !== false && !o.mirrors; }
function box(o) { var d = size(o); return { name: o.name, x: Number(o.x) || 0, y: Number(o.y) || 0, w: d.w, h: d.h }; }
function boxes(outputs) { return (outputs || []).filter(placed).map(box); }

function over(a, b) { return a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h; }
function between(v, low, high) { return Math.max(low, Math.min(high, v)); }

// The free place nearest to where `me` is, touching one of the others along at least an eighth of a side.
// `pull`: how near two edges or two middles must be to line up.
function land(me, others, pull) {
    var best = null;
    function side(at, long, from, size) {       // along the side: in its place, or lined up with the other
        var least = Math.round(Math.min(long, size) / 8), v = between(at, from - long + least, from + size - least), near = pull;
        [from, from + size - long, Math.round(from + (size - long) / 2)].forEach(function(line) {
            var far = Math.abs(at - line);
            if (far <= near) { v = line; near = far; }
        });
        return v;
    }
    others.forEach(function(o) {
        var y = side(me.y, me.h, o.y, o.h), x = side(me.x, me.w, o.x, o.w);
        [{ x: o.x + o.w, y: y }, { x: o.x - me.w, y: y }, { x: x, y: o.y + o.h }, { x: x, y: o.y - me.h }].forEach(function(p) {
            var it = { name: me.name, x: p.x, y: p.y, w: me.w, h: me.h };
            if (others.some(function(q) { return over(it, q); })) return;
            var dx = p.x - me.x, dy = p.y - me.y, far = dx * dx + dy * dy;
            if (!best || far < best.far) best = { far: far, it: it };
        });
    });
    return best ? best.it : me;
}
// Everyone together again, moving each as little as possible, from the main one outwards. The first corner is 0,0.
function settle(all, first) {
    var left = all.slice(), done = left.splice(Math.max(0, left.findIndex(function(b) { return b.name === first; })), 1);
    while (left.length) {
        var next = left.map(function(b) { var to = land(b, done, 0); return { from: b, to: to, far: Math.pow(to.x - b.x, 2) + Math.pow(to.y - b.y, 2) }; })
            .reduce(function(a, b) { return b.far < a.far ? b : a; });
        left.splice(left.indexOf(next.from), 1);
        done.push(next.to);
    }
    var x = Math.min.apply(null, done.map(function(b) { return b.x; })), y = Math.min.apply(null, done.map(function(b) { return b.y; }));
    return done.map(function(b) { return { name: b.name, x: b.x - x, y: b.y - y, w: b.w, h: b.h }; });
}
function write(outputs, all) {
    all.forEach(function(b) { var o = outputs.find(function(q) { return q.name === b.name; }); o.x = b.x; o.y = b.y; });
    return outputs;
}
function main(outputs) { var o = outputs.find(function(q) { return q.primary && placed(q); }); return o ? o.name : ""; }

// `name` left at x, y: the new places of all
function moved(outputs, name, x, y, pull) {
    var all = boxes(outputs), i = all.findIndex(function(b) { return b.name === name; });
    if (i < 0 || all.length < 2) return outputs;
    var me = all.splice(i, 1)[0];
    me.x = Math.round(x); me.y = Math.round(y);
    return write(outputs, settle(all.concat([land(me, all, pull || 0)]), main(outputs)));
}
// `now` is `was` with another size, turn or scale, or one on or off: what was beside stays beside
function resized(was, now, name) {
    var before = was.find(function(o) { return o.name === name; }), after = now.find(function(o) { return o.name === name; });
    var all = boxes(now), me = all.find(function(b) { return b.name === name; });
    if (!all.length) return now;
    if (me && !placed(before)) {                 // just turned on: to the right of everything
        var rest = all.filter(function(b) { return b !== me; });
        if (rest.length) { me.x = Math.max.apply(null, rest.map(function(b) { return b.x + b.w; })); me.y = rest[0].y; }
    } else if (me) {
        var old = box(before), dx = me.w - old.w, dy = me.h - old.h;
        all.forEach(function(b) {
            if (b === me) return;
            if (b.x >= old.x + old.w) b.x += dx; else if (b.y >= old.y + old.h) b.y += dy;
        });
    }
    return write(now, settle(all, main(now)));
}

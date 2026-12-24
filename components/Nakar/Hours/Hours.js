.pragma library

// When each alarm goes off. Used by Clock, which displays them, and the desktop, which rings them.
// An alarm is { id, hour: "07:30", days: [1, 2…] (0, Sunday), name, on, from }. Without days it rings once: the first time after `from`.

function clock(t) { const p = String(t || "").split(":"); return { h: Math.min(23, Math.max(0, Number(p[0]) || 0)), m: Math.min(59, Math.max(0, Number(p[1]) || 0)) }; }

// Next time it rings after `from` (in milliseconds), or 0
function next(a, from) {
    if (!a || !a.on) return 0;
    const once = !(a.days && a.days.length), start = once ? Number(a.from) || from : from, c = clock(a.hour), d = new Date(start);
    for (let i = 0; i <= 7; i++) {
        const t = new Date(d.getFullYear(), d.getMonth(), d.getDate() + i, c.h, c.m);
        if (t.getTime() > start && (once || a.days.includes(t.getDay()))) return t.getTime() > from ? t.getTime() : 0;
    }
    return 0;
}
// If it was due between two moments, when
function due(a, after, until) { const t = next(a, after); return t && t <= until ? t : 0; }

// The very next one: { at, alarm }
function first(list, from) {
    let best = null;
    for (const a of list || []) { const t = next(a, from); if (t && (!best || t < best.at)) best = { at: t, alarm: a }; }
    return best;
}
function two(n) { return (n < 10 ? "0" : "") + n; }
// 754000 → "12:34"; with hours, "1:02:03"
function span(ms) { const s = Math.max(0, Math.ceil(ms / 1000)), h = Math.floor(s / 3600), m = Math.floor(s / 60) % 60; return h ? h + ":" + two(m) + ":" + two(s % 60) : m + ":" + two(s % 60); }

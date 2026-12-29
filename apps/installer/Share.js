.pragma library
// Sharing out the disk by hand: what is on it, what leaves and what is made, always in the order of the disk. It says the same as `own` in
// rust/installer/src/plan.rs, which checks it all again before writing. Everything is in bytes and falls on whole MiB.
const MIB = 1048576, GIB = 1073741824;
const USES = ["root", "home", "efi", "boot", "swap", "data"];
// The least each one can be, and what it is given when there is room
const LEAST = { efi: 256 * MIB, boot: GIB, root: 18 * GIB, home: GIB, swap: GIB, data: GIB };

function up(n) { return Math.ceil(n / MIB) * MIB; }
function down(n) { return Math.floor(n / MIB) * MIB; }
function parts(disk, leave) { return disk.parts.filter(p => !leave.includes(p.path)); }
function gaps(disk, leave) {
    const stay = parts(disk, leave).slice().sort((a, b) => a.start - b.start), whole = !stay.length, out = [];
    let at = whole ? MIB : up(Math.max(disk.first, MIB));
    const last = whole ? down(disk.size) - MIB : disk.last;
    for (const p of stay.concat([{ start: last, size: 0 }])) {
        const stop = down(p.start);
        if (stop > at) out.push({ start: at, size: stop - at });
        at = Math.max(at, up(p.start + p.size));
    }
    return out;
}
/// Everything, from the beginning of the disk to the end: { kind: "part" | "space" | "free", start, size, … }. Crumbs are not shown.
function strip(disk, leave, spaces) {
    const out = parts(disk, leave).map(p => ({ kind: "part", start: p.start, size: p.size, part: p })).concat(spaces.map((s, i) => ({ kind: "space", start: s.start, size: s.size, space: s, index: i })));
    for (const g of gaps(disk, leave)) {
        let at = g.start;
        const inside = spaces.filter(s => s.start >= g.start && s.start < g.start + g.size).sort((a, b) => a.start - b.start);
        for (const s of inside.concat([{ start: g.start + g.size, size: 0 }])) { if (s.start - at >= GIB / 4) out.push({ kind: "free", start: at, size: s.start - at }); at = s.start + s.size; }
    }
    return out.sort((a, b) => a.start - b.start);
}
function starts(disks, disk, leave, spaces) {
    return spaces.some(s => s.use === "efi") || parts(disk, leave).some(p => p.kind === "efi") || disks.some(d => d !== disk && !d.external && d.parts.some(p => p.kind === "efi"));
}
/// What the empty stretch at `start` would be good for: first what is missing to start, then the system, then the rest.
function next(disks, disk, leave, spaces, start) {
    const free = strip(disk, leave, spaces).find(x => x.kind === "free" && x.start === start);
    if (!free) return null;
    const has = u => spaces.some(s => s.use === u);
    const use = !starts(disks, disk, leave, spaces) ? "efi" : !has("root") ? "root" : USES.find(u => u !== "efi" && u !== "boot" && !has(u));
    if (!use || free.size < LEAST[use]) return null;
    const want = { efi: GIB / 2, swap: 16 * GIB, root: has("home") || free.size < 60 * GIB ? free.size : down(Math.max(40 * GIB, Math.min(150 * GIB, free.size * 0.4))) }[use] || free.size;
    return { use: use, start: free.start, size: Math.min(free.size, want), format: "ext4" };
}
/// The one everybody asks for: the system in one place and the files in another, in the largest empty stretch.
function apart(disks, disk, leave) {
    const free = gaps(disk, leave).sort((a, b) => b.size - a.size)[0], out = [];
    if (!free) return out;
    for (let i = 0; i < 3; i++) {
        const at = out.length ? out[out.length - 1].start + out[out.length - 1].size : free.start, s = next(disks, disk, leave, out, at);
        if (!s || s.use !== "efi" && s.use !== "root" && s.use !== "home") break;
        out.push(s);
    }
    return out;
}
/// Up to where the space `i` can reach: the next one, what stays, or the end.
function limit(disk, leave, spaces, i) {
    const s = spaces[i], g = gaps(disk, leave).find(g => s.start >= g.start && s.start < g.start + g.size), after = spaces.filter(o => o.start > s.start).map(o => o.start);
    return Math.min(g ? g.start + g.size : s.start + s.size, ...after);
}
function resized(disk, leave, spaces, i, size) {
    const s = spaces[i], most = limit(disk, leave, spaces, i) - s.start;
    let to = Math.max(LEAST[s.use], down(size));
    if (most - to < GIB / 4) to = most;                 // no crumbs at the end
    return spaces.map((o, k) => k === i ? Object.assign({}, o, { size: Math.min(most, to) }) : o);
}
/// The border at the end of the space `i` moves to `at`: if the next one touches it, it gives or takes.
function dragged(disk, leave, spaces, i, at) {
    const s = spaces[i], end = s.start + s.size, k = spaces.findIndex(o => o.start === end);
    if (k < 0) return resized(disk, leave, spaces, i, at - s.start);
    const n = spaces[k], stop = n.start + n.size, to = Math.max(s.start + LEAST[s.use], Math.min(stop - LEAST[n.use], down(at)));
    return spaces.map((o, j) => j === i ? Object.assign({}, o, { size: to - s.start }) : j === k ? Object.assign({}, o, { start: to, size: stop - to }) : o);
}
/// Why it cannot go on: "old", "root", "tight", "start", or nothing.
function wrong(disks, disk, leave, spaces) {
    if (disk.table !== "gpt" && parts(disk, leave).length) return "old";
    const root = spaces.find(s => s.use === "root");
    if (!root) return "root";
    if (spaces.some(s => s.size < LEAST[s.use])) return "tight";
    return starts(disks, disk, leave, spaces) ? "" : "start";
}

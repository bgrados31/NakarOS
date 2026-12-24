.pragma library
.import Nakar.Parts as P

// A file as these components understand it, and how they are sorted. `path` is its path and unique key.
function make(name, path, isDir, size, mtime) {
    const suffix = !isDir && name.lastIndexOf(".") > 0 ? P.Format.ext(name) : "", cat = isDir ? "dir" : P.Kinds.of(suffix);
    return { name: name, path: path, isDir: isDir, cat: cat, suffix: suffix, size: isDir ? 0 : size, mtime: mtime, used: 0, key: P.Format.naturalKey(name),
             icon: P.Kinds.glyph(cat), meta: isDir ? "" : P.Format.human(size), broken: false, target: "", trash: null };
}
function byName(a, b) { return P.Format.natural(a.key, b.key) || (a.name < b.name ? -1 : 1); }
const orders = {
    name: byName,
    used: (a, b) => a.used - b.used,
    date: (a, b) => a.mtime - b.mtime,
    size: (a, b) => a.size - b.size,
    type: (a, b) => (P.Kinds.order.indexOf(a.cat) - P.Kinds.order.indexOf(b.cat)) || (a.suffix < b.suffix ? -1 : a.suffix > b.suffix ? 1 : 0)
};
// ties broken by name
function order(by, down) { const f = orders[by] || byName; return (a, b) => (down ? f(b, a) : f(a, b)) || byName(a, b); }

.pragma library
// Paths, sizes, and times, formatted the same way across all apps.

function ext(p) { const i = p.lastIndexOf("."); return i < 0 || i < p.lastIndexOf("/") ? "" : p.substring(i + 1).toLowerCase(); }
function baseName(p) { return p.substring(p.lastIndexOf("/") + 1); }
function dirName(p) { return p.substring(0, p.lastIndexOf("/")); }
function stem(p) { return baseName(p || "").replace(/\.\w+$/, ""); }

// a path as file://; a "#", "?", or "%" in the name would truncate it
function url(p) { return p ? "file://" + p.split("/").map(encodeURIComponent).join("/") : ""; }

// the last two folders, for the header
function trail(dir, home) { return dir.replace(home, "~").split("/").slice(-2).join("  /  ").toUpperCase(); }

function human(bytes) {
    if (!bytes && bytes !== 0 || bytes < 0) return "";
    const u = ["B", "KB", "MB", "GB", "TB"];
    let i = 0, v = bytes;
    while (v >= 1024 && i < u.length - 1) { v /= 1024; i++; }
    return (i ? v.toFixed(1).replace(".", Qt.locale().decimalPoint) : v) + " " + u[i];
}

function two(n) { return ("0" + n).slice(-2); }
function clock(ms) {
    const t = Math.max(0, Math.floor(ms / 1000)), h = Math.floor(t / 3600), m = Math.floor(t / 60) % 60;
    return (h ? h + ":" + two(m) : m) + ":" + two(t % 60);
}
function day(ms) { const d = new Date(ms); return two(d.getDate()) + "/" + two(d.getMonth() + 1) + " · " + two(d.getHours()) + ":" + two(d.getMinutes()); }

// output format of `nakar photo|audio listar|estado`: seconds, bytes, and path (quoted if it has tabs or newlines)
function rows(text) {
    return text.split("\n").filter(l => l).map(l => {
        const f = l.split("\t"), p = f.slice(2).join("\t");
        return { time: parseFloat(f[0]), size: parseInt(f[1]), path: p[0] === '"' ? JSON.parse(p) : p };
    });
}

// ── dates and words ──
function date(ms) { return ms ? Qt.formatDateTime(new Date(ms), qsTr("MM/dd/yyyy · HH:mm")) : ""; }
function daysAgo(d, now) {
    const start = x => new Date(x.getFullYear(), x.getMonth(), x.getDate()).getTime();
    return Math.round((start(now) - start(d)) / 86400000);
}
// "TODAY · 14:02", "YESTERDAY · 09:10", or the date
function when(ms) {
    const d = new Date(ms), ago = daysAgo(d, new Date()), hm = two(d.getHours()) + ":" + two(d.getMinutes());
    return ago === 0 ? qsTr("Today · %1").arg(hm) : ago === 1 ? qsTr("Yesterday · %1").arg(hm) : Qt.formatDateTime(d, qsTr("MM/dd/yyyy"));
}
// the bucket a date falls into when sorting by date
function months() {
    return [qsTr("JANUARY"), qsTr("FEBRUARY"), qsTr("MARCH"), qsTr("APRIL"), qsTr("MAY"), qsTr("JUNE"),
            qsTr("JULY"), qsTr("AUGUST"), qsTr("SEPTEMBER"), qsTr("OCTOBER"), qsTr("NOVEMBER"), qsTr("DECEMBER")];
}
function dateBand(ms, now) {
    if (!ms) return qsTr("NO DATE");
    const d = new Date(ms), ago = daysAgo(d, now);
    if (ago <= 0) return qsTr("TODAY");
    if (ago === 1) return qsTr("YESTERDAY");
    if (ago < 7) return qsTr("Last 7 days");
    if (d.getFullYear() !== now.getFullYear()) return String(d.getFullYear());
    return d.getMonth() === now.getMonth() ? qsTr("THIS MONTH") : months()[d.getMonth()];
}
function plural(n, one, many) { const s = n === 1 ? one : many; return s.indexOf("%1") >= 0 ? s.arg(n) : n + " " + s; }
// "2 min left"
function left(ms) {
    const s = Math.round(ms / 1000), m = Math.round(s / 60);
    if (s < 5) return qsTr("almost done");
    if (s < 60) return qsTr("%1 s left").arg(s);
    return m < 60 ? qsTr("%1 min left").arg(m) : qsTr("%1 h %2 min left").arg(Math.floor(m / 60)).arg(m % 60);
}

// ── names ──
// ~ instead of the home folder
function pretty(p, home) { return p === home || p.startsWith(home + "/") ? "~" + p.slice(home.length) : p; }
function parent(p) { return dirName(p.replace(/\/+$/, "")) || "/"; }
function fromUrl(u) { return decodeURIComponent(String(u).replace(/^file:\/\/(localhost)?/, "")); }
// without accents or case, for comparison
function fold(s) { return String(s).normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase(); }
// human order: "photo 2" before "photo 10". `natural` compares two `naturalKey` keys
function naturalKey(s) { return fold(s).match(/\d+|\D+/g) || []; }
function natural(x, y) {
    for (let i = 0; i < Math.min(x.length, y.length); i++) {
        const p = x[i], q = y[i];
        if (p === q) continue;
        const n = parseInt(p, 10), m = parseInt(q, 10);
        if (!isNaN(n) && !isNaN(m)) return (n - m) || (p.length - q.length);
        return p < q ? -1 : 1;
    }
    return x.length - y.length;
}
// "foo.tar.gz" → "foo"
function archiveStem(name) {
    const m = name.match(/^(.+?)(\.tar\.(gz|xz|bz2|zst|lz4|lzma)|\.(tgz|tbz2|txz|zip|7z|rar|tar|gz|xz|bz2|zst|iso|cab|cpio|jar|apk))$/i);
    return m ? m[1] : name.replace(/\.[^.]*$/, "");
}

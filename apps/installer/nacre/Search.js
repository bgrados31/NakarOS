.pragma library
// Looking for something in a long list of { id, name, detail, more }: without accents, and any of its words in any order.
function plain(s) { return (s || "").normalize("NFD").replace(/[̀-ͯ]/g, "").toLowerCase(); }
function find(rows, text) {
    const t = plain(text).split(" ").filter(w => w);
    if (!t.length) return rows;
    // First what is called like that, then what is in a place called like that
    const rank = r => { const n = " " + plain(r.name); return t.every(w => n.includes(" " + w)) ? 0 : t.every(w => n.includes(w)) ? 1 : 2; };
    return rows.filter(r => { const all = plain([r.name, r.detail, r.more].join(" ")); return t.every(w => all.includes(w)); }).map((r, i) => [rank(r), i, r]).sort((a, b) => a[0] - b[0] || a[1] - b[1]).map(x => x[2]);
}

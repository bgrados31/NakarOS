.pragma library
// The card page: one group below another, all sharing the same left edge, with cards in rows inside.
// blocks: [{ title, items }]; m: { width, pad, top, bottom, centered, cardW, cardH, colGap, rowGap, titleH, groupGap }.
// Assigns each item its column (col), vertical position (y), and index (fi).
function arrange(blocks, m) {
    const avail = Math.max(m.cardW, m.width - 2 * m.pad);
    const cols = Math.max(1, Math.floor((avail + m.colGap) / (m.cardW + m.colGap) + 0.001));
    const used = Math.max(1, Math.min(cols, Math.max(0, ...blocks.map(b => b.items.length))));
    const left = Math.round(!m.centered ? m.pad : Math.max(m.pad, (m.width - (used * (m.cardW + m.colGap) - m.colGap)) / 2));
    const groups = [], flat = [];
    let y = m.top;
    blocks.forEach(b => {
        const titleH = b.title ? m.titleH : 0, rows = Math.ceil(b.items.length / cols);
        b.items.forEach((e, i) => {
            e.col = i % cols;
            e.y = Math.round(y + titleH + Math.floor(i / cols) * (m.cardH + m.rowGap));
            e.fi = flat.length;
            flat.push(e);
        });
        const h = titleH + rows * (m.cardH + m.rowGap) - m.rowGap;
        groups.push({ title: b.title, sub: !!b.sub, more: !!b.more, count: b.items.length, x: left, y: Math.round(y), h: h });
        y += h + m.groupGap;
    });
    return { groups: groups, flat: flat, left: left, cols: cols, contentH: groups.length ? y - m.groupGap + m.bottom : m.top + m.bottom };
}
// Columns that fit in a list of this width: type drops first, then date, then size.
function columns(w) {
    const R = w - 16, c = { type: w >= 660, date: w >= 500, size: w >= 340, sizeW: 88, dateW: 128, typeW: 150, nameX: 56 };
    c.sizeX = R - c.sizeW;
    c.typeX = (c.size ? c.sizeX : R) - 16 - c.typeW;
    c.dateX = (c.type ? c.typeX : c.size ? c.sizeX : R) - 16 - c.dateW;
    c.nameW = (c.date ? c.dateX : c.type ? c.typeX : c.size ? c.sizeX : R + 16) - 16 - c.nameX;
    return c;
}
// Same for the angular themes list, with type at the end.
function plates(w) {
    const R = w - 14, c = { type: w >= 640, date: w >= 470, size: w >= 330, sizeW: 84, dateW: 140, typeW: 130, nameX: 42 };
    c.typeX = R - c.typeW;
    c.dateX = (c.type ? c.typeX : R) - 18 - c.dateW;
    c.sizeX = (c.date ? c.dateX : c.type ? c.typeX : R) - 18 - c.sizeW;
    c.nameW = (c.size ? c.sizeX : c.date ? c.dateX : R + 16) - 16 - c.nameX;
    return c;
}

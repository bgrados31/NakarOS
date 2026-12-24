.pragma library
// The important parts of a sentence, in bold. *Asterisks* mark them manually in the theme color; text in "quotes"
// and numbers with units (18:30, 40 %, 3 GB) highlight automatically.

// The clean text and the highlighted spans: {plain, marks: [[from, to, color]]}
function parse(raw) {
    const text = String(raw ?? "")
    let plain = "", at = 0
    const marks = [], hand = /\*(?=\S)([^*\n]{1,40}?\S?)\*(?![\w*])/g
    for (let m; (m = hand.exec(text));) {
        plain += text.slice(at, m.index)
        marks.push([plain.length, plain.length + m[1].length, true])
        plain += m[1]; at = m.index + m[0].length
    }
    plain += text.slice(at)
    const alone = /«[^»]+»|\d+(?:[:.,]\d+)*(?:[ \u00a0]?(?:%|°C?|[KMGT]B|a\. ?m\.|p\. ?m\.|AM|PM))|\d{1,2}:\d{2}/g
    for (let m; (m = alone.exec(plain));) { const a = m.index, b = a + m[0].length; if (!marks.some(k => a < k[1] && b > k[0])) marks.push([a, b, false]) }
    marks.sort((a, b) => a[0] - b[0])
    return {plain: plain, marks: marks}
}
function safe(t) { return t.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/\n/g, "<br>").replace(/  /g, " &nbsp;") }
// The first `n` characters, ready for a Text with StyledText
function rich(plain, marks, n, color) {
    let out = "", at = 0
    for (const [a, b, own] of marks ?? []) {
        if (a >= n) break
        const t = safe(plain.slice(a, Math.min(b, n)))
        out += safe(plain.slice(at, a)) + (own ? '<b><font color="' + color + '">' + t + "</font></b>" : "<b>" + t + "</b>")
        at = Math.min(b, n)
    }
    return out + safe(plain.slice(at, n))
}

.pragma library
// How fast Nako types: pauses at punctuation, like speaking. Same numbers as rust/voice/src/chat.rs, so sound and text line up.
const LYRICS = 28, COMMA = 140, DOT = 260

function pause(text, i) {       // pause after character i
    if (!/\s/.test(text[i + 1] ?? "")) return 0
    return ",;:".includes(text[i]) ? COMMA : ".!?…\n".includes(text[i]) ? DOT : 0
}
// When each character appears, in milliseconds. The last value is when it finishes
function times(text) {
    const out = []
    let t = 0
    for (let i = 0; i < text.length; i++) { out.push(t); t += LYRICS + pause(text, i) }
    out.push(t)
    return out
}

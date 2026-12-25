.pragma library
// The colors of each family of documents in this face: its row, what is written on it and its card.
var tones = {
    pdf: { row: "#5a2230", ink: "#ff4655", card: "#c23a63" },
    sheet: { row: "#1c4642", ink: "#35d3a6", card: "#1f8f74" },
    slides: { row: "#5a3622", ink: "#f5955b", card: "#c9692b" },
    text: { row: "#1f3a5c", ink: "#63a8ff", card: "#2f6fb8" }
};
function of(kind) { return tones[kind] || tones.text; }

.pragma library
// Colors available for Nako. With "theme", uses the theme's accent. A theme can also pass "#rrggbb".
const all = {coral: "#ff6b4a", pearl: "#f2ede6", mint: "#4fc9a8", lilac: "#a88bf0", honey: "#f3b13c"}
const ids = Object.keys(all)
function tone(id, accent) { return all[id] || (/^#[0-9a-f]{6}$/i.test(id || "") ? id : accent) }
// Light ones iridesce, like nacre
function shine(c) { return Math.max(c.r, c.g, c.b) + Math.min(c.r, c.g, c.b) > 1.6 ? 1 : .12 }

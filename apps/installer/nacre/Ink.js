.pragma library
// The colors of the installer. They do not follow the theme: it starts where the start-up screen ends (brand/boot), in the same deep water.
const foam = "#eef7f5", dim = "#a3c2c5", deep = "#07262f", night = "#04171d", panel = "#0c2f38", red = "#ff7a58", bad = "#ff9d86", good = "#7fe0d2", sure = "#1f9d93", soft = "#4a6a72";
const line = "#26d6f0f0", fill = "#1aaadcde", over = "#30bee8e8", well = "#8c02181e";
// The colors a person can take: the same ones Nako has (components/Nakar/Nako/Colors.js)
const tints = [["coral", "#ff6b4a"], ["pearl", "#f2ede6"], ["mint", "#4fc9a8"], ["lilac", "#a88bf0"], ["honey", "#f3b13c"]];
function tint(id) { return (tints.find(t => t[0] === id) || tints[0])[1]; }

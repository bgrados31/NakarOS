// What the page takes from the rest of the project when it is built: Nako from the desktop, and the texts in Spanish.
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
const NAKO = fileURLToPath(new URL("../components/Nakar/Nako/", import.meta.url));

// src/nako has marks like /*{play}*/: here they get the function, the table, or the shader of that name in components/Nakar/Nako
export function nako() {
  const shader = name => {
    let s = readFileSync(NAKO + "shaders/" + name, "utf8").replace("#version 440", "#version 300 es\nprecision highp float; precision highp int;");
    s = s.replace(/layout\(location = 0\) (in|out)/g, "$1");
    s = s.replace(/layout\(std140, binding = 0\) uniform buf \{([\s\S]*?)\n\};/g, (_, b) => [...b.matchAll(/^\s*(\w+ \w+;)/gm)].map(m => m[1]).filter(l => !l.includes("qt_Matrix")).map(l => "uniform " + l).join("\n"));
    return s.split("\n").map(l => l.replace(/\s*\/\/.*/, "").trim()).filter(Boolean).join("\n");
  };
  const taken = (name, qml) => {
    if (name === "symbols") return readFileSync(NAKO + "Symbol.qml", "utf8").match(/var kinds: \((\{[\s\S]*?\})\)/)[1];
    const table = qml.match(new RegExp(`readonly property var ${name}: \\((\\{[\\s\\S]*?\\})\\)\\n`));
    if (table) return table[1];
    const code = qml.match(new RegExp(`^    function ${name}\\((?:.*\\}|.*\\{\\n(?:.*\\n)*?    \\})\\n`, "m"));
    if (!code) throw Error(`${name} is no longer in Nako.qml`);
    return code[0].replace(/\s+\/\/ .*/g, "").trim();
  };
  const filled = code => { const qml = readFileSync(NAKO + "Nako.qml", "utf8"); return code.replace(/\/\*\{(\w+\.frag)\}\*\//g, (_, n) => shader(n)).replace(/\/\*\{(\w+)\}\*\//g, (_, n) => taken(n, qml)).replaceAll("qt_TexCoord0", "uv").replaceAll("qt_Opacity", "alpha") };
  return {
    filled, tables: () => ["lengths", "moods", "faces"].map(n => Object.keys((0, eval)("(" + taken(n, readFileSync(NAKO + "Nako.qml", "utf8")) + ")"))),
    name: "nako", enforce: "pre",
    transform(code, id) {
      if (!/\/src\/nako\/(nako|painter)\.js$/.test(id.split("?")[0])) return;
      this.addWatchFile(NAKO + "Nako.qml");
      return { code: filled(code), map: null };
    },
  };
}

// Nothing is published with a text left in English, and what is no longer used is said
export function texts() {
  return { name: "texts", hooks: { "astro:build:done": () => {
    const { used, missing } = globalThis.nakarTexts, es = JSON.parse(readFileSync(new URL("src/es.json", import.meta.url)));
    if (missing.size) throw Error("Missing in es.json:\n" + JSON.stringify(Object.fromEntries([...missing].map(t => [t, ""])), null, 1));
    const old = Object.keys(es).filter(t => !used.has(t)); if (old.length) console.log("No longer used in es.json (some depend on download.json):\n  " + old.join("\n  "));
  } } };
}

// Nako on the desktop learns new things, and what it needs for them has to be here too: it makes every gesture with every face before anything is published
export function gestures() {
  return { name: "gestures", hooks: { "astro:build:start": async () => {
    const { filled, tables } = nako(), [lengths, , faces] = tables(), frames = [], kept = {}, none = class { observe() {} };
    for (const [k, v] of Object.entries({ IntersectionObserver: none, ResizeObserver: none, requestAnimationFrame: f => frames.push(f), cancelAnimationFrame() {} })) { kept[k] = globalThis[k]; globalThis[k] = v }
    const { Nako } = await import("data:text/javascript," + encodeURIComponent(filled(readFileSync(new URL("src/nako/nako.js", import.meta.url), "utf8"))));
    let drawn = 0, now = 0; const n = Nako({ clientWidth: 100, getBoundingClientRect: () => ({ left: 0, top: 0, width: 100 }) }, { still: true, port: { postMessage: ({ quads }) => { drawn += quads.length } } });
    for (const g of lengths) { n.set({ mood: faces[drawn % faces.length], wear: [] }); n.play(g); for (let i = 0; i < 90; i++) { now += 33; frames.splice(0).forEach(f => f(now)) } }
    Object.assign(globalThis, kept); if (!drawn) throw Error("Nako drew nothing"); console.log(`Nako: ${lengths.length} gestures`);
  } } };
}

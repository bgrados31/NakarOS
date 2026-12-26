// The texts are written in English where they go, and es.json says them in Spanish: `const t = say(lang)`, `t("Text {n}", {n: 3})`.
import es from "./es.json";
const seen = globalThis.nakarTexts ??= { used: new Set(), missing: new Set() };
export const REPO = "https://github.com/bgrados31/NakarOS", SITE = "https://nakaros.app/";
export const say = lang => (text, values = {}) => {
  seen.used.add(text); if (!(text in es)) seen.missing.add(text);
  return (lang === "es" && es[text] || text).replace(/\{(\w+)\}/g, (m, k) => ({ repo: REPO, ...values })[k] ?? m);
};
// The same for a whole table; what starts with # is an address
export const all = (t, v) => typeof v === "string" ? v && v[0] !== "#" ? t(v) : v : Array.isArray(v) ? v.map(x => all(t, x)) : v && typeof v === "object" ? Object.fromEntries(Object.entries(v).map(([k, x]) => [k, all(t, x)])) : v;

// The light and the color of the page. Whoever changes them says from which button, and the change spreads from there.
import { $$, calm, keep, root, tell } from "./dom.js";
import { wear } from "./color.js";

const dark = matchMedia("(prefers-color-scheme: dark)"), metas = $$("meta[name=theme-color]");
export const night = () => root.dataset.light ? root.dataset.light === "night" : dark.matches;
let color = "#ff6b4a"; try { color = JSON.parse(localStorage.paint).color } catch {}
export const painted = () => color;
const spreads = (change, from) => {
  if (calm || !from || !document.startViewTransition || document.hidden) { change(); return }
  const r = from.getBoundingClientRect(), x = r.left + r.width / 2, y = r.top + r.height / 2, far = Math.hypot(Math.max(x, innerWidth - x), Math.max(y, innerHeight - y));
  document.startViewTransition(change).ready.then(() => root.animate({ clipPath: [`circle(0 at ${x}px ${y}px)`, `circle(${far}px at ${x}px ${y}px)`] }, { duration: 600, easing: "cubic-bezier(.4, 0, .2, 1)", pseudoElement: "::view-transition-new(root)" })).catch(() => {});
};
const shown = () => { const n = night(); $$("[data-to]").forEach(b => b.setAttribute("aria-pressed", (b.dataset.to === "night") === n)); if (root.dataset.light) metas.forEach(m => { m.content = n ? "#000000" : "#eef8f5" }) };
export const light = (to, from) => spreads(() => { root.dataset.light = to; keep("light", to); shown(); tell("light", { night: to === "night" }) }, from);
export const paint = (to, from) => spreads(() => {
  const all = wear(to), plain = to === "#ff6b4a"; color = to;      // the first one is the theme as it comes
  for (const k in all) plain ? root.style.removeProperty(k) : root.style.setProperty(k, all[k]);
  keep("paint", plain ? null : JSON.stringify({ color: to, wear: all })); marks(); tell("paint", { color: to, by: !!from });
}, from);
export const marks = () => $$(".paint:has(.own)").forEach(p => { const all = $$("[data-paint]", p); all.forEach(b => b.setAttribute("aria-pressed", b.dataset.paint === color)); p.querySelector(".own").classList.toggle("on", !all.some(b => b.dataset.paint === color)) });

document.addEventListener("click", e => {
  const lamp = e.target.closest("[data-lamp]"), to = e.target.closest("[data-to]"), dot = e.target.closest("[data-paint]");
  if (lamp) light(night() ? "day" : "night", lamp); else if (to) light(to.dataset.to, to); else if (dot) paint(dot.dataset.paint, dot);
});
let late = 0;
document.addEventListener("input", e => { if (e.target.matches(".own input")) { cancelAnimationFrame(late); late = requestAnimationFrame(() => paint(e.target.value)) } });
document.addEventListener("change", e => { if (e.target.matches(".own input")) paint(e.target.value, e.target.parentElement) });
dark.addEventListener("change", () => { shown(); tell("light", { night: night() }) });
shown(); marks();

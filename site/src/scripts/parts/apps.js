// Each app's window, chosen from the dock
import { $$, tell } from "../dom.js";
const wears = { music: { wear: ["headphones"], play: "dance" }, player: { wear: ["control"], play: "nod" }, documents: { wear: ["glasses_read", "book"] }, files: { wear: ["magnifier"], play: "nod" }, gallery: { play: "charm" }, settings: { play: "nod" } };
export default shelf => {
  const tabs = $$("[role=tab]", shelf), shots = $$(".shot", shelf);
  const show = (i, by) => { tabs.forEach((t, j) => { t.setAttribute("aria-selected", i === j); t.tabIndex = i === j ? 0 : -1 }); shots.forEach((s, j) => { s.hidden = i !== j }); if (by) { const img = tabs[i].querySelector("img"); img.getAnimations().forEach(a => a.cancel()); tabs[i].classList.remove("hop"); requestAnimationFrame(() => tabs[i].classList.add("hop")); tell("nako", wears[tabs[i].id.slice(4)] || {}) } };
  tabs.forEach((t, i) => {
    t.addEventListener("click", () => show(i, true));
    t.addEventListener("keydown", e => { const n = { ArrowRight: i + 1, ArrowLeft: i - 1, Home: 0, End: tabs.length - 1 }[e.key]; if (n === undefined) return; e.preventDefault(); const to = (n + tabs.length) % tabs.length; show(to, true); tabs[to].focus() });
  });
  show(0);
};

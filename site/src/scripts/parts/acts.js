// What Nako is asked for in its own section
import { $, $$, lines as say, press } from "../dom.js";
import { lives } from "../nakos.js";
const does = { clock: ["nod", ["alarmclock"]], rain: ["point", ["umbrella", "scarf"]], study: ["nod", ["glasses_read", "book"]], key: ["", ["magnifier"], "thinking"], letter: ["celebrate", ["bottle"]], music: ["dance", ["headphones"]] };
export default section => {
  const acts = lives($("#act")); if (!acts) return; let over = 0; const all = $$("[data-ask]", section);
  $(".poke", acts.place).addEventListener("click", () => acts.poked());
  all.forEach(b => b.addEventListener("click", () => {
    const id = b.dataset.ask, [gesture, things, mood] = does[id]; clearTimeout(over); press(all, b);
    acts.hush(); acts.n.set({ mood: mood || "normal" }); acts.dress(...things);
    over = setTimeout(() => { acts.n.set({ mood: "normal" }); acts.n.play(gesture || "occur"); acts.say(say[id], 6000) }, mood ? 1500 : 250); if (innerWidth < 1000) acts.place.scrollIntoView({ block: "center" });
    setTimeout(() => { if (b.getAttribute("aria-pressed") === "true") { b.setAttribute("aria-pressed", false); acts.dress() } }, 9000);
  }));
};

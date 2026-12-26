// The Nakos of the page: each one in its place, with what it says and what happens when it is poked
import { $, calm, lines as say, pick } from "./dom.js";
import { Nako, able } from "../nako/nako.js";
import { painted } from "./light.js";
import { lch, mix, read } from "./color.js";

const today = new Date(), day = (today.getMonth() + 1) * 100 + today.getDate();
const season = day >= 1201 || day <= 106 ? ["christmas_hat"] : day >= 1025 && day <= 1031 ? ["pumpkin"] : [];
const tone = c => { const [l, v, h] = lch(read(c)); return l < .55 ? mix(.55, v, h) : read(c) };
const every = new Map();
export function lives(place, bubble = $(".says", place)) {
  if (every.has(place)) return every.get(place);
  if (!able()) return null;
  const n = Nako($("canvas", place), { still: calm, tone: tone(painted()), ready: () => place.classList.add("alive") });
  let quiet = 0, pokes = 0, last = 0;
  const me = { n, place, base: season, dress(...things) { n.set({ wear: [...me.base.filter(() => !things.some(t => t === "sun_glasses")), ...things] }) },
    say(text, ms) { clearTimeout(quiet); if (bubble) { bubble.textContent = text; bubble.classList.remove("gone") } n.set({ talking: !calm }); setTimeout(() => n.set({ talking: false }), Math.min(2600, 300 + text.length * 34)); if (ms !== 0 && bubble) quiet = setTimeout(() => bubble.classList.add("gone"), ms || 2600 + text.length * 60) },
    hush() { clearTimeout(quiet); bubble?.classList.add("gone"); n.set({ talking: false }) },
    poked() {
      pokes = Date.now() - last < 1400 ? pokes + 1 : 1; last = Date.now();
      if (pokes >= 6) { pokes = 0; n.set({ mood: "dizzy" }); me.say(say.dizzy); setTimeout(() => n.set({ mood: "normal" }), 3200); return }
      n.play(pick(["scare", "laugh", "tap", "clap", "wink"])); me.say(say.tickle[(pokes - 1) % say.tickle.length], 1800);
    } };
  me.dress(); every.set(place, me); return me;
}
// All of them look at the pointer; when it rests a while, at whatever they like
let bored = 0;
addEventListener("pointermove", e => { clearTimeout(bored); every.forEach(m => m.n.look(e.clientX, e.clientY)); bored = setTimeout(() => every.forEach(m => m.n.set({ gaze: { x: 0, y: 0 } })), 2500) }, { passive: true });
addEventListener("paint", e => every.forEach(m => m.n.set({ tone: tone(e.detail.color) })));

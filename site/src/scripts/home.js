import { $, calm, lines as say, tell } from "./dom.js";
import "./light.js";
import "./islands.js";

// Nako and its guide come when the page is already there and has nothing else to do
const idle = f => "requestIdleCallback" in window ? requestIdleCallback(f, { timeout: 1500 }) : setTimeout(f, 300);
idle(async () => {
  const { lives } = await import("./nakos.js"), hello = lives($("#hello")); if (!hello) return;
  $(".poke", hello.place).addEventListener("click", () => hello.poked());
  setTimeout(() => { hello.n.play("greet"); hello.say(say.hello, 9000) }, 500);
  addEventListener("light", ({ detail }) => { hello.n.set({ mood: detail.night ? "asleep" : "normal" }); if (detail.night) { hello.dress(); hello.say(say.night, 2600); setTimeout(() => hello.n.set({ mood: "normal" }), 4200) } else { hello.dress("sun_glasses"); hello.say(say.sun, 2600); setTimeout(() => hello.dress(), 5000) } });
  addEventListener("paint", ({ detail }) => { if (detail.by) { hello.n.play("charm"); hello.say(say.painted, 2600); tell("nako", { play: "charm", say: say.painted }) } });
  addEventListener("tune", ({ detail }) => { if (detail.on) { hello.dress("headphones"); hello.n.play("dance") } else hello.dress() });
  idle(() => import("./guide.js").then(m => m.default()));
});

// What only moves while it is in sight, and what moves once
const alive = new IntersectionObserver(es => es.forEach(e => e.target.classList.toggle("on", e.isIntersecting))), once = new IntersectionObserver(es => es.forEach(e => { if (e.isIntersecting) { e.target.classList.add("on"); once.unobserve(e.target) } }), { threshold: .6 });
document.querySelectorAll("section:has(> .tide)").forEach(s => alive.observe(s)); document.querySelectorAll(".scene").forEach(s => once.observe(s));

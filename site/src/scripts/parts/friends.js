// A theme goes to a friend's: the pearl leaves with its color, travels closed, and opens there
import { $, $$, calm, press } from "../dom.js";
export default box => {
  const [you, ana] = $$(".mini", box), way = $(".way", box), pearl = $(".pearl", box), shell = $(".shell", box), told = $(".told", box), all = $$("[data-send]", box); let run = 0;
  const arrives = (c, b) => { ana.style.setProperty("--c", c); told.textContent = told.dataset.said; if (!calm) ana.animate({ transform: ["none", "scale(1.05)", "none"] }, { duration: 420, easing: "ease-out" }); setTimeout(() => b.setAttribute("aria-pressed", false), 900) };
  const sends = async b => {
    const me = ++run, c = b.dataset.send; press(all, b); you.style.setProperty("--c", c); told.textContent = told.dataset.goes;
    if (calm) return arrives(c, b);
    const w = way.clientWidth, h = way.clientHeight, up = `translate(${w / 2}px, ${-h * .62}px)`; pearl.style.setProperty("--c", c); pearl.getAnimations().forEach(a => a.cancel()); shell.getAnimations().forEach(a => a.cancel());
    const goes = (frames, o) => pearl.animate(frames, { duration: 620, fill: "forwards", ...o }).finished.catch(() => {});
    await goes({ transform: ["translate(0, 0) scale(.4)", `translate(${w * .22}px, ${-h * .5}px)`, up], opacity: [0, 1, 1] }, { easing: "ease-out" }); if (me !== run) return;
    pearl.animate({ opacity: 0 }, { duration: 1, fill: "forwards" }); await shell.animate({ transform: ["none", "scale(1.28) rotate(-8deg)", "scale(1.12) rotate(6deg)", "none"] }, { duration: 620, easing: "ease-in-out" }).finished.catch(() => {}); if (me !== run) return;
    await goes({ transform: [up, `translate(${w * .78}px, ${-h * .5}px)`, `translate(${w}px, 0) scale(.4)`], opacity: [1, 1, 0] }, { easing: "ease-in" }); if (me === run) arrives(c, b);
  };
  all.forEach(b => b.addEventListener("click", () => sends(b)));
  if (!calm) { const sees = new IntersectionObserver(es => { if (es.at(-1).isIntersecting) { sees.disconnect(); setTimeout(() => { if (!run) sends(all[2]) }, 700) } }, { threshold: .7 }); sees.observe(way) }
};

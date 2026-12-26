// The figures, thirty times slower. The bars run on their own; only the numbers are written, and only when they change
import { $, $$, calm } from "../dom.js";
export default race => {
  const laps = $$("dl > div", race).map(d => [$("i", d), $("span", d), +d.style.getPropertyValue("--ms")]), slow = $("#slow", race); let lap = 0;
  if (calm) { slow.hidden = true; return }
  const runs = () => {
    cancelAnimationFrame(lap); const from = performance.now();
    laps.forEach(([bar, , ms]) => { bar.getAnimations().forEach(a => a.cancel()); bar.animate({ transform: ["scaleX(0)", "none"] }, { duration: ms * 30 }) });
    const tick = now => { const t = (now - from) / 30; laps.forEach(([, n, ms]) => { const v = String(Math.round(Math.max(0, Math.min(ms, t)))); if (n.firstChild.data !== v) n.firstChild.data = v }); if (t < 70) lap = requestAnimationFrame(tick) }; lap = requestAnimationFrame(tick);
  };
  slow.addEventListener("click", runs); const sees = new IntersectionObserver(es => { if (es.at(-1).isIntersecting) { sees.disconnect(); runs() } }, { threshold: .7 }); sees.observe($("dl", race));
};

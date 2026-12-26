// The drawn desktop: windows that move, a dock that opens them, music that is not heard, and the time of whoever looks at it
import { $, $$, calm, press, tell } from "../dom.js";
export default desk => {
  const wins = $$(".win", desk), dock = Object.fromEntries($$("[data-open]", desk).map(b => [b.dataset.open, b])), front = $("[data-front]", desk), place = $(".deskin", desk); let z = 3;
  const time = () => { const d = new Date(); $("[data-time]", desk).textContent = d.toLocaleTimeString(document.documentElement.lang, { hour: "numeric", minute: "2-digit" }); $("[data-date]", desk).textContent = d.toLocaleDateString(document.documentElement.lang, { weekday: "short", day: "numeric", month: "short" }); setTimeout(time, 60200 - Date.now() % 60000) }; time();
  const icon = $("[data-front]", desk).previousElementSibling;
  const names = w => { front.textContent = w.getAttribute("aria-label"); icon.src = $("img", dock[w.dataset.win]).src };
  const raise = w => { w.style.zIndex = ++z; names(w) };
  const moves = (w, frames, o) => calm ? null : w.animate(frames, { duration: 260, easing: "cubic-bezier(.2, .8, .2, 1)", ...o });
  // It comes out of its icon, and goes back to it
  const from = w => { const a = w.getBoundingClientRect(), b = dock[w.dataset.win].getBoundingClientRect(); return `translate(${b.left + b.width / 2 - a.left - a.width / 2}px, ${b.top - a.top - a.height / 2}px) scale(.12)` };
  const opens = w => { if (w.hidden) { w.hidden = false; dock[w.dataset.win].setAttribute("aria-pressed", true); moves(w, { transform: [from(w), "none"], opacity: [0, 1] }) } raise(w) };
  const shuts = w => { const end = () => { w.hidden = true; const left = wins.filter(x => !x.hidden).sort((a, b) => b.style.zIndex - a.style.zIndex)[0]; if (left) names(left) }; dock[w.dataset.win].setAttribute("aria-pressed", false); const m = moves(w, { transform: ["none", from(w)], opacity: [1, 0] }, { easing: "ease-in", duration: 200 }); m ? m.onfinish = end : end() };
  Object.entries(dock).forEach(([id, b]) => b.addEventListener("click", () => { const w = wins.find(w => w.dataset.win === id); if (!w.hidden && +w.style.zIndex === z) shuts(w); else opens(w) }));
  wins.forEach(w => {
    let x = 0, y = 0, at = null;
    w.addEventListener("pointerdown", () => { if (+w.style.zIndex !== z) raise(w) });
    $("[data-shut]", w).parentElement.addEventListener("click", e => { if (e.target.closest("[data-shut]")) { shuts(w); dock[w.dataset.win].focus({ preventScroll: true }) } });
    const bar = $("header", w);
    bar.addEventListener("pointerdown", e => { if (e.button || e.target.closest("button") || innerWidth <= 720) return; const r = w.getBoundingClientRect(), p = place.getBoundingClientRect(); at = { x: e.clientX - x, y: e.clientY - y, l: p.left - r.left + x - r.width * .6, r: p.right - r.right + x + r.width * .6, t: p.top - r.top + y + 4, b: p.bottom - r.top + y - 90 }; bar.setPointerCapture(e.pointerId); w.classList.add("held") });
    bar.addEventListener("pointermove", e => { if (!at) return; x = Math.max(at.l, Math.min(at.r, e.clientX - at.x)); y = Math.max(at.t, Math.min(at.b, e.clientY - at.y)); w.style.translate = `${x}px ${y}px` });
    const drops = () => { at = null; w.classList.remove("held") }; bar.addEventListener("pointerup", drops); bar.addEventListener("pointercancel", drops);
  });
  addEventListener("resize", () => wins.forEach(w => { w.style.translate = "" }), { passive: true });
  raise(wins.find(w => w.dataset.win === "settings"));
  const play = $("[data-play]", desk); play.addEventListener("click", () => { const on = desk.classList.toggle("playing"); play.setAttribute("aria-pressed", on); tell("tune", { on }) });
  const hangs = $$("[data-wall]", desk); hangs.forEach(b => b.addEventListener("click", () => { press(hangs, b); desk.style.setProperty("--wall", `var(--${b.dataset.wall})`) }));
};

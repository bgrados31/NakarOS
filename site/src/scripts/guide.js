// Nako as a guide: once the first one is out of sight, it comes up from below and goes along
import { $, $$, calm, lines as say } from "./dom.js";
import { lives } from "./nakos.js";
import { able } from "../nako/nako.js";

export default function guides() {
  if (!able()) return;
  let store = null; try { store = sessionStorage } catch {}
  const guide = document.createElement("aside"); guide.className = "guide"; guide.hidden = true;
  guide.innerHTML = '<div class="card" hidden><button type="button" class="shut">×</button><p role="status"></p><a class="go" hidden></a><ul></ul></div><div class="stage"><canvas aria-hidden="true"></canvas><button type="button" class="poke"></button></div>';
  document.body.append(guide);
  const me = lives($(".stage", guide), null), card = $(".card", guide), text = $("p", card), go = $(".go", card), list = $("ul", card), body = $(".poke", guide), shut = $(".shut", card);
  const back = document.createElement("button"); back.type = "button"; back.className = "back"; back.hidden = true; back.ariaLabel = back.title = say.back; back.innerHTML = `<img src="${$("#hello img").src}" alt="" width="40" height="40">`; document.body.append(back);
  body.ariaLabel = say.poke; body.ariaExpanded = "false"; shut.ariaLabel = say.close; me.dress();
  let out = false, told = new Set(), fold = 0, menu = false;
  const closes = () => { card.hidden = true; menu = false; body.ariaExpanded = "false"; clearTimeout(fold) };
  const tells = (t, ms = 6500) => { text.textContent = t; go.hidden = true; list.replaceChildren(); card.hidden = false; menu = false; me.say(t); clearTimeout(fold); if (ms) fold = setTimeout(closes, ms) };
  const offers = () => {
    tells(say.what, 0); menu = true; body.ariaExpanded = "true"; me.n.play("curious");
    list.replaceChildren(...say.ask.map(([q, a, at]) => {
      const li = document.createElement("li"), b = document.createElement("button"); b.type = "button"; b.textContent = q; li.append(b);
      b.addEventListener("click", () => { if (!a) { closes(); me.n.play("somersault"); return } tells(a, 9000); me.n.play("point" + (innerWidth > 720 ? "L" : "")); go.textContent = $(at + " h2").textContent; go.href = at; go.hidden = false; body.focus({preventScroll: true}) });
      return li;
    }));
    const li = document.createElement("li"), b = document.createElement("button"); b.type = "button"; b.className = "leave"; b.textContent = say.leave; b.addEventListener("click", leaves); li.append(b); list.append(li);
  };
  const comes = () => { if (out || leaving) return; out = true; guide.hidden = false; me.n.under(); me.n.play("emerge") };
  const hides = () => { if (!out) return; out = false; closes(); me.n.play("sink"); setTimeout(() => { if (!out) guide.hidden = true }, 1500) };
  // It goes home when it is asked to, and a button stays to call it back
  let leaving = store?.getItem("nako") === "home"; back.hidden = !leaving;
  const leaves = () => { leaving = true; store?.setItem("nako", "home"); tells(say.home, 2200); me.n.play("greet"); setTimeout(() => { if (!leaving) return; closes(); hides(); back.hidden = false }, 2300) };
  back.addEventListener("click", () => { leaving = false; store?.removeItem("nako"); back.hidden = true; check(); if (out) body.focus({preventScroll: true}) });
  shut.addEventListener("click", closes);
  addEventListener("keydown", e => { if (e.key === "Escape" && !card.hidden) closes() });

  // Only one Nako at a time
  const hello = $("#hello"), acts = $("#act"), seen = place => { const r = place.getBoundingClientRect(); return Math.min(r.bottom, innerHeight) - Math.max(r.top, 0) > r.height * .15 };
  const check = () => { if (seen(hello) || seen(acts)) hides(); else comes() }, watch = new IntersectionObserver(check, {threshold: .15});
  watch.observe(hello); watch.observe(acts);
  for (const [w, what] of [[document, "scrollend"], [document, "visibilitychange"], [window, "pageshow"]]) w.addEventListener(what, check);
  // One line for each part, the first time
  const close = new Set(), parts = new IntersectionObserver(es => es.forEach(e => { const id = e.target.id; close[e.isIntersecting ? "add" : "delete"](id); if (!e.isIntersecting || told.has(id) || leaving || innerWidth <= 720 && (id === "download" || id === "fast")) return; const speaks = () => { if (!out || menu || told.has(id) || !close.has(id)) return; if (me.n.gesture === "emerge") return setTimeout(speaks, 300); told.add(id); tells(say[id]); me.n.play(id === "download" ? "celebrate" : id === "questions" ? "curious" : "point" + (innerWidth > 720 ? "L" : "")) }; setTimeout(speaks, 900) }), {rootMargin: "-45% 0px -45% 0px"});
  ["why", "apps", "friends", "fast", "windows", "download", "questions"].forEach(id => { const part = document.getElementById(id); if (part) parts.observe(part) });

  // Picked up and dropped: it falls, and walks back to its corner
  let from = null, x = 0, y = 0, speed = 0, loop = 0;
  const put = () => { guide.style.transform = `translate(${x}px, ${y}px)` };
  body.addEventListener("pointerdown", e => { from = {x: e.clientX - x, y: e.clientY - y, sx: e.clientX, sy: e.clientY, far: false, px: e.clientX}; body.setPointerCapture(e.pointerId); cancelAnimationFrame(loop) });
  body.addEventListener("pointermove", e => {
    if (!from) return; if (!from.far && Math.hypot(e.clientX - from.sx, e.clientY - from.sy) < 8) return;
    if (!from.far) { from.far = true; closes(); me.n.out(); me.n.set({aloft: true, pace: 0}); me.n.sign("exclaim") }
    const r = guide.offsetWidth; x = Math.max(r - innerWidth + 8, Math.min(8, e.clientX - from.x)); y = Math.max(80 - innerHeight + r, Math.min(0, e.clientY - from.y)); me.n.sway((e.clientX - from.px) * 60); from.px = e.clientX; put();
  });
  const drops = () => {
    if (!from) return; const far = from.far; from = null; if (!far && !x && !y) return;
    speed = 0; let before = performance.now(); if (y < -160) tells(say.down, 1500);
    const fall = now => {
      const dt = Math.min(.033, (now - before) / 1000); before = now;
      if (y < 0) { speed += 2600 * dt; y = Math.min(0, y + speed * dt); put(); if (y === 0) { me.n.set({aloft: false}); me.n.bump(Math.min(4, speed / 260)); me.n.play(speed > 900 ? "dizziness" : "celebrate"); setTimeout(() => { if (from) return; me.n.set({pace: 1, facing: x < 0 ? 1 : -1}); before = performance.now(); loop = requestAnimationFrame(walk) }, 2600); return } loop = requestAnimationFrame(fall) }
      else { me.n.set({aloft: false}); loop = requestAnimationFrame(walk) }
    };
    const walk = now => { const dt = Math.min(.033, (now - before) / 1000); before = now; const step = 90 * dt; if (Math.abs(x) <= step) { x = 0; put(); me.n.set({pace: 0}); return } x -= Math.sign(x) * step; put(); loop = requestAnimationFrame(walk) };
    if (calm) { x = y = 0; put(); me.n.set({aloft: false}); return }
    loop = requestAnimationFrame(fall);
  };
  let dragged = false;
  body.addEventListener("pointerup", () => { dragged = !!from?.far; drops() }); body.addEventListener("pointercancel", drops);
  body.addEventListener("click", () => { if (dragged) { dragged = false; return } if (menu) { closes(); me.n.play("nod") } else offers() });
  $$("[data-get]").forEach(a => a.addEventListener("click", () => { if (out) { me.dress("suitcase"); tells(say.got, 9000); me.n.play("celebrate") } }));
  addEventListener("nako", e => { if (out && !menu) { me.dress(...(e.detail.wear || [])); if (e.detail.play) me.n.play(e.detail.play); if (e.detail.say) tells(e.detail.say, 3000) } });
}

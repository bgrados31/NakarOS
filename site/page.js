{
  const $ = (q, from = document) => from.querySelector(q), $$ = (q, from = document) => [...from.querySelectorAll(q)];
  const say = JSON.parse($("#lines").textContent), calm = matchMedia("(prefers-reduced-motion: reduce)").matches, pick = list => list[Math.floor(Math.random() * list.length)];
  document.documentElement.classList.add("js");

  // ── Nako ──
  const today = new Date(), day = (today.getMonth() + 1) * 100 + today.getDate();
  const season = day >= 1201 || day <= 106 ? ["christmas_hat"] : day >= 1025 && day <= 1031 ? ["pumpkin"] : [];
  const every = [];
  // One Nako in one place: its canvas, what it says, and what happens when it is poked
  function lives(place, bubble) {
    let n = null;
    try { n = Nako($("canvas", place), {still: calm}) } catch (e) { console.warn(e) }
    if (!n) return null;
    let quiet = 0, pokes = 0, last = 0;
    const me = {n, place, base: season, dress(...things) { n.set({wear: [...me.base.filter(w => !things.some(t => t === "sun_glasses")), ...things]}) },
      say(text, ms) { clearTimeout(quiet); if (bubble) { bubble.textContent = text; bubble.classList.remove("gone") } n.set({talking: !calm}); setTimeout(() => n.set({talking: false}), Math.min(2600, 300 + text.length * 34)); if (ms !== 0 && bubble) quiet = setTimeout(() => bubble.classList.add("gone"), ms || 2600 + text.length * 60) },
      hush() { clearTimeout(quiet); bubble?.classList.add("gone"); n.set({talking: false}) },
      poked() {
        pokes = Date.now() - last < 1400 ? pokes + 1 : 1; last = Date.now();
        if (pokes >= 6) { pokes = 0; n.set({mood: "dizzy"}); me.say(say.dizzy); setTimeout(() => n.set({mood: "normal"}), 3200); return }
        n.play(pick(["scare", "laugh", "tap", "clap", "wink"])); me.say(say.tickle[(pokes - 1) % say.tickle.length], 1800);
      }};
    every.push(me); return me;
  }
  const hello = lives($("#hello"), $("#hello .says")), acts = hello && lives($("#act"), $("#act .says"));
  if (hello) {
    document.documentElement.classList.add("alive");
    for (const me of [hello, acts]) { me.dress(); const b = $(".poke", me.place); b.ariaLabel = say.poke; b.addEventListener("click", () => me.poked()) }
    setTimeout(() => { hello.n.play("greet"); hello.say(say.hello, 9000) }, 700);
    // All of them look at the pointer; when it rests a while, at whatever they like
    let bored = 0;
    addEventListener("pointermove", e => { clearTimeout(bored); every.forEach(m => m.n.look(e.clientX, e.clientY)); bored = setTimeout(() => every.forEach(m => m.n.set({gaze: {x: 0, y: 0}})), 2500) }, {passive: true});

    // What it is asked for in its own section
    const does = {
      clock: ["nod", ["alarmclock"]], rain: ["point", ["umbrella", "scarf"]], study: ["nod", ["glasses_read", "book"]], key: ["", ["magnifier"], "thinking"], letter: ["celebrate", ["bottle"]], music: ["dance", ["headphones"]],
    };
    let over = 0;
    $$("[data-ask]").forEach(b => b.addEventListener("click", () => {
      const id = b.dataset.ask, [gesture, things, mood] = does[id]; clearTimeout(over);
      $$("[data-ask]").forEach(o => o.setAttribute("aria-pressed", o === b));
      acts.hush(); acts.n.set({mood: mood || "normal"}); acts.dress(...things);
      const answer = () => { acts.n.set({mood: "normal"}); if (gesture) acts.n.play(gesture); else acts.n.play("occur"); acts.say(say[id], 6000) };
      over = setTimeout(answer, mood ? 1500 : 250); if (innerWidth < 1000) acts.place.scrollIntoView({block: "center"});
      setTimeout(() => { if (b.getAttribute("aria-pressed") === "true") { b.setAttribute("aria-pressed", false); acts.dress() } }, 9000);
    }));
  }

  // ── its guide: once the first one is out of sight, it comes up from below and goes along ──
  let store = null; try { store = sessionStorage } catch (e) {}
  if (hello) {
    const guide = document.createElement("aside"); guide.className = "guide"; guide.hidden = true;
    guide.innerHTML = '<div class="card" hidden><button type="button" class="shut">×</button><p role="status"></p><a class="go" hidden></a><ul></ul></div><div class="stage"><canvas aria-hidden="true"></canvas><button type="button" class="poke"></button></div>';
    document.body.append(guide);
    const me = lives($(".stage", guide), null), card = $(".card", guide), text = $("p", card), go = $(".go", card), list = $("ul", card), body = $(".poke", guide), shut = $(".shut", card);
    const back = document.createElement("button"); back.type = "button"; back.className = "back"; back.hidden = true; back.ariaLabel = back.title = say.back; back.innerHTML = `<img src="${$(".brand img, header img").getAttribute("src").replace(/[^/]*$/, "nako.webp")}" alt="" width="40" height="40">`; document.body.append(back);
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
    const seen = ({place}) => { const r = place.getBoundingClientRect(); return Math.min(r.bottom, innerHeight) - Math.max(r.top, 0) > r.height * .15 };
    const check = () => { if (seen(hello) || seen(acts)) hides(); else comes() }, watch = new IntersectionObserver(check, {threshold: .15});
    watch.observe(hello.place); watch.observe(acts.place);
    for (const [w, what] of [[document, "scrollend"], [document, "visibilitychange"], [window, "pageshow"]]) w.addEventListener(what, check);
    // One line for each part, the first time
    const close = new Set(), parts = new IntersectionObserver(es => es.forEach(e => { const id = e.target.id; close[e.isIntersecting ? "add" : "delete"](id); if (!e.isIntersecting || told.has(id) || leaving || innerWidth <= 720 && (id === "download" || id === "fast")) return; const speaks = () => { if (!out || menu || told.has(id) || !close.has(id)) return; if (me.n.gesture === "emerge") return setTimeout(speaks, 300); told.add(id); tells(say[id]); me.n.play(id === "download" ? "celebrate" : id === "questions" ? "curious" : "point" + (innerWidth > 720 ? "L" : "")) }; setTimeout(speaks, 900) }), {rootMargin: "-45% 0px -45% 0px"});
    ["why", "apps", "fast", "themes", "windows", "download", "questions"].forEach(id => parts.observe(document.getElementById(id)));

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

  // ── light and dark ──
  const split = $(".split"), slide = $("input", split); let was = "";
  const put = () => split.style.setProperty("--at", slide.value + "%");
  slide.addEventListener("input", () => {
    put(); const now = slide.value < 6 ? "night" : slide.value > 94 ? "sun" : ""; if (now === was) return; was = now;
    if (!hello) return; hello.n.set({mood: now === "night" ? "asleep" : "normal"}); if (now === "sun") hello.dress("sun_glasses"); else hello.dress(); if (now) hello.say(say[now], 3000);
  }); put();

  // ── the apps, from the dock ──
  const tabs = $$(".dock button"), shots = $$(".shot"), wears = {music: {wear: ["headphones"], play: "dance"}, player: {wear: ["control"], play: "nod"}, documents: {wear: ["glasses_read", "book"]}, files: {wear: ["magnifier"], play: "nod"}, gallery: {play: "charm"}, settings: {play: "nod"}};
  const show = (i, tell) => { tabs.forEach((t, j) => { t.setAttribute("aria-selected", i === j); t.tabIndex = i === j ? 0 : -1 }); shots.forEach((s, j) => { s.hidden = i !== j }); if (tell) { const t = tabs[i]; t.classList.remove("hop"); t.offsetWidth; t.classList.add("hop") } if (tell) dispatchEvent(new CustomEvent("nako", {detail: wears[tabs[i].id.slice(4)] || {}})) };
  tabs.forEach((t, i) => {
    t.addEventListener("click", () => show(i, true));
    t.addEventListener("keydown", e => {
      const n = {ArrowRight: i + 1, ArrowLeft: i - 1, Home: 0, End: tabs.length - 1}[e.key];
      if (n === undefined) return;
      e.preventDefault(); const to = (n + tabs.length) % tabs.length; show(to, true); tabs[to].focus();
    });
  });
  show(0);

  // ── what only moves while it is in sight ──
  const alive = new IntersectionObserver(es => es.forEach(e => e.target.classList.toggle("on", e.isIntersecting)), {threshold: 0}), once = new IntersectionObserver(es => es.forEach(e => { if (e.isIntersecting) { e.target.classList.add("on"); once.unobserve(e.target) } }), {threshold: .6});
  $$("section:has(> .tide)").forEach(s => alive.observe(s)); $$(".scene").forEach(s => once.observe(s));
  const nako = detail => dispatchEvent(new CustomEvent("nako", {detail}));

  // ── the computer that went wrong ──
  const screen = $("#undo"), told = $("#undo-says"), again = $("#undo-again"); let boot = 0;
  const at = (where, text) => { screen.dataset.at = where; if (text) told.textContent = text };
  $$("[data-boot]", screen).forEach(b => b.addEventListener("click", () => {
    const where = b.dataset.boot; clearTimeout(boot); at("turning"); again.hidden = false; again.focus({preventScroll: true});
    boot = setTimeout(() => { at(where, say.boot[where]); nako(where === "today" ? {play: "scare"} : {play: "celebrate", say: say.saved}) }, calm ? 0 : 1300);
  }));
  again.addEventListener("click", () => { clearTimeout(boot); at("menu", say.boot.menu); $("[data-boot=yesterday]", screen).focus({preventScroll: true}); again.hidden = true });

  // ── thirty times slower ──
  const race = $(".race"), laps = $$("dl > div", race).map(d => [$("i", d), $("span", d), +d.style.getPropertyValue("--ms")]); let lap = 0;
  const runs = () => {
    cancelAnimationFrame(lap); const from = performance.now();
    const tick = now => { const t = (now - from) / 30; laps.forEach(([bar, n, ms]) => { const done = Math.max(0, Math.min(ms, t)); n.textContent = Math.round(done); bar.style.transform = `scaleX(${done / ms})` }); if (t < 70) lap = requestAnimationFrame(tick) }; lap = requestAnimationFrame(tick);
  };
  if (calm) $("#slow").hidden = true; else { $("#slow").addEventListener("click", runs); const sees = new IntersectionObserver(es => { if (es.at(-1).isIntersecting) { sees.disconnect(); runs() } }, {threshold: .7}); sees.observe($("dl", race)) }

  // ── one color for the whole page: the same sums as rust/desktop/src/color.rs ──
  const line = x => x <= .04045 ? x / 12.92 : ((x + .055) / 1.055) ** 2.4, curve = x => x <= .0031308 ? x * 12.92 : 1.055 * x ** (1 / 2.4) - .055;
  const read = h => [1, 3, 5].map(i => parseInt(h.slice(i, i + 2), 16) / 255), hex = c => "#" + c.map(x => Math.round(Math.max(0, Math.min(1, x)) * 255).toString(16).padStart(2, "0")).join("");
  const lch = c => { const [r, g, b] = c.map(line), l = Math.cbrt(.4122214708 * r + .5363325363 * g + .0514459949 * b), m = Math.cbrt(.2119034982 * r + .6806995451 * g + .1073969566 * b), s = Math.cbrt(.0883024619 * r + .2817188376 * g + .6299787005 * b), a = 1.9779984951 * l - 2.428592205 * m + .4505937099 * s, d = .0259040371 * l + .7827717662 * m - .808675766 * s; return [.2104542553 * l + .793617785 * m - .0040720468 * s, Math.hypot(a, d), Math.atan2(d, a)] };
  const mix = (l, c, h) => { for (;; c *= .96) { const a = c * Math.cos(h), b = c * Math.sin(h), x = (l + .3963377774 * a + .2158037573 * b) ** 3, m = (l - .1055613458 * a - .0638541728 * b) ** 3, s = (l - .0894841775 * a - 1.291485548 * b) ** 3, r = [4.0767416621 * x - 3.3077115913 * m + .2309699292 * s, -1.2684380046 * x + 2.6097574011 * m - .3413193965 * s, -.0041960863 * x - .7034186147 * m + 1.707614701 * s]; if (c < .002 || r.every(v => v >= -.001 && v <= 1.001)) return r.map(v => curve(Math.max(0, Math.min(1, v)))) } };
  const shine = c => { const [r, g, b] = c.map(line); return .2126 * r + .7152 * g + .0722 * b }, contrast = (a, b) => { const x = shine(a), y = shine(b); return (Math.max(x, y) + .05) / (Math.min(x, y) + .05) };
  const legible = (c, on, least) => { let [l, v, h] = lch(c), x = c; const up = shine(on[0]) < .18; while (on.some(f => contrast(x, f) < least) && l >= 0 && l <= 1) { l += up ? .01 : -.01; x = mix(Math.max(0, Math.min(1, l)), v, h) } return x };
  const atop = c => { const h = lch(c)[2], n = mix(.17, .03, h), b = mix(.985, .008, h); return contrast(c, n) >= contrast(c, b) ? n : b };
  const palette = (accent, night) => {
    const [l, v, h] = lch(accent), tint = Math.min(.014, v * .09), page = night ? [0, 0, 0] : mix(.968, tint, h), raised = night ? mix(.225, tint * .6, h) : [1, 1, 1];
    const ink = night ? mix(.965, tint * .5, h) : mix(.25, Math.min(.03, v * .3), h), mark = legible(night && l < .6 ? mix(.72, v, h) : !night && l > .9 ? mix(.85, v, h) : accent, [page], night ? 2.2 : 1.3);
    let link = legible(mark, [page, raised], 4.6); if (night && lch(link)[0] < .75) link = legible(mix(.75, v, h), [page, raised], 4.6);
    return {page, raised, ink, soft: legible(night ? mix(.72, tint * 1.5, h) : mix(.48, Math.min(.03, v * .3), h), [page, raised], 4.6), accent: mark, on: atop(mark), link, field: night ? mix(.21, .016, h) : mix(.89, Math.min(.07, v * .45), h)};
  };
  const root = document.documentElement, paints = $$("[data-paint]"), own = $(".own"), first = paints[0].dataset.paint; $(".paint").hidden = false;
  const paint = (color, from) => {
    const wears = () => {
      paints.forEach(b => b.setAttribute("aria-pressed", b.dataset.paint === color)); own.classList.toggle("on", !paints.some(b => b.dataset.paint === color));
      const day = palette(read(color), false), dark = palette(read(color), true), plain = color === first;      // the first one is the theme as it comes
      for (const k in day) if (plain) root.style.removeProperty("--" + k); else root.style.setProperty("--" + k, `light-dark(${hex(day[k])}, ${hex(dark[k])})`);
      if (plain) ["--mark", "--on-mark"].forEach(k => root.style.removeProperty(k)); else { root.style.setProperty("--mark", hex(dark.accent)); root.style.setProperty("--on-mark", hex(dark.on)) }
      const [l, v, h] = lch(read(color)); every.forEach(m => m.n.set({tone: l < .55 ? mix(.55, v, h) : read(color)}));
    };
    const told = () => nako({play: "charm", say: say.painted});
    if (calm || !from || !document.startViewTransition) { wears(); if (from) told(); return }
    const r = from.getBoundingClientRect(), x = r.left + r.width / 2, y = r.top + r.height / 2, far = Math.hypot(Math.max(x, innerWidth - x), Math.max(y, innerHeight - y));
    const change = document.startViewTransition(wears); change.ready.then(() => root.animate({clipPath: [`circle(0 at ${x}px ${y}px)`, `circle(${far}px at ${x}px ${y}px)`]}, {duration: 700, easing: "cubic-bezier(.4, 0, .2, 1)", pseudoElement: "::view-transition-new(root)"})).catch(() => {}); change.finished.then(told).catch(() => {});
  };
  paints.forEach(b => b.addEventListener("click", () => paint(b.dataset.paint, b)));
  $("input", own).addEventListener("input", e => paint(e.target.value)); $("input", own).addEventListener("change", e => paint(e.target.value, own));

  // ── copy what has to be written ──
  if (navigator.clipboard) $$("pre").forEach(p => {
    const b = document.createElement("button"); b.type = "button"; b.className = "copy"; b.textContent = say.copy; const box = document.createElement("div"); box.className = "coded"; p.replaceWith(box); box.append(p, b);
    b.addEventListener("click", () => navigator.clipboard.writeText($("code", p).textContent).then(() => { b.textContent = say.copied; setTimeout(() => { b.textContent = say.copy }, 1600) }));
  });
}

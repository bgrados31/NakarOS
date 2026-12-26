// Nako on the web: the same body, gestures, and springs as on the desktop. The build fills in what is marked, taken from
// components/Nakar/Nako (Nako.qml and its shaders), so there is a single Nako to look after. Here there is only how it moves; painter.js draws it, in a
// thread of its own: preparing the drawing takes the graphics card a second or two, and the page must not wait for it.
//   const n = Nako(canvas, {still})     n.set({mood, wear, gaze, pace, facing, talking…}) · n.play(gesture) · n.sign(symbol) · n.look(x, y)
// Idle, it costs nothing: it moves only while something happens, and never out of sight.
const AREA = {x: -150, y: -176, w: 300, h: 238};       // what the canvas covers, in the body's units: 100 from the ground to the eyes
const Qt = {vector4d: (x, y, z, w) => ({x, y, z, w}), callLater: f => setTimeout(f, 0)};

let painter = null, count = 0; const waiting = new Map();
const paints = () => {
  if (painter) return painter;
  painter = new Worker(new URL("./painter.js", import.meta.url), {type: "module"});
  painter.onmessage = ({data}) => { const f = waiting.get(data.id); waiting.delete(data.id); f?.() };
  return painter;
};
export const able = () => typeof Worker === "function" && typeof OffscreenCanvas === "function" && "transferControlToOffscreen" in HTMLCanvasElement.prototype;

export function Nako(canvas, given = {}) {
    const id = ++count, port = given.port || paints();
    if (!given.port) { const paper = canvas.transferControlToOffscreen(); waiting.set(id, () => given.ready?.()); port.postMessage({id, paper}, [paper]) }
    let width = canvas.clientWidth, pointer = null;

    // What the outside decides
    let mood = "normal", pace = 0, facing = 1, gaze = {x: 0, y: 0}, talking = false, mouthOpen = -1, hidden = false, aloft = false, wear = [], claws = 1, legs = true, shadow = true, haste = 1, still = given.still === true, tone = given.tone || [1, .42, .29];
    const working = false, surfing = false, lounging = false, parasol = false, sandy = false, pixel = false, live = true, castleSide = 1, done = () => {};
    // What only the desktop draws: the sand, the board, the umbrella
    let heap = {x: 0}, grains = {x: 0}, castle = {x: 0}, heapAt = {z: 0}, shade = {x: 0}, board = {w: 0}, rod = 0, load = 0, loadMore = 0;
    const fling = () => {}, began = () => {};
    let gestureMood = "", shape = 0, chatter = 0, phase = 0, clock = 0, frame = 1, look1 = 0, look2 = 0, busyMix = 0, queued = "", buried = false, tunnel = 0, lasts = 0, sayLater = "", flip = 0;
    const act = {name: "", t: 0, length: 0}, accent = {kind: "", t: 0, side: 1}, spray = {t: 1, force: 0, side: 0, seed: 0, length: .8, wet: false}, engine = {quiet: false};
    const kinds = /*{kinds}*/, meaning = /*{meaning}*/, feeling = /*{feeling}*/, faces = /*{faces}*/, lengths = /*{lengths}*/, moods = /*{moods}*/;
    const springs = /*{springs}*/;
    const on = place => { for (const w of wear) if (kinds[w]?.[0] === place) return kinds[w][1]; return 0 };
    const rig = {width: 130, height: 100};
    const pen = {k: 1, x: 0, y: 0, area: {x: 0, y: 0}, lid: 1}, glow = {item: {}}, mark = {x: 0, y: 0, kind: "", t: 0, end: 0, holds: false, since: 0, clear() { mark.kind = ""; mark.holds = false }};
    // Read by the borrowed code as plain names: refreshed before each step
    let asleep, inHand, inOther, carrying, digging, face, feel, kindsNow;
    const refresh = () => { asleep = mood === "asleep"; inHand = on("hand"); inOther = on("other"); feel = gestureMood || mood; face = faces[feel] || faces.normal; kindsNow = [on("head"), on("eyes"), on("neck"), on("ears")]; carrying = false; digging = ["sink", "emerge", "peek"].includes(act.name) };

    // Blinking, and changing eyes while the lid is closed
    const wink = {t: 9, get running() { return this.t < .225 }, restart() { this.t = 0; wake() }, step(dt) {
      if (!this.running) { pen.lid = 1; return }
      this.t += dt; const t = this.t; if (t >= .07) shape = face[0];
      const u = Math.min(1, (t - .095) / .13) - 1; pen.lid = t < .07 ? 1 - (t / .07) ** 2 : t < .095 ? 0 : 1 + 2.7 * u ** 3 + 1.7 * u * u } };
    const SYMBOLS = /*{symbols}*/;
    const sign = (id, stays) => { if (!SYMBOLS[id] || still && !stays) return; if (buried || digging) { sayLater = id; return } Object.assign(mark, {kind: id, t: 0, holds: stays === true, end: stays ? 1e9 : SYMBOLS[id][1], since: Date.now()}); wake() };
    const hint = id => { if (id && !(mark.kind && (mark.holds || Date.now() - mark.since < 700))) sign(id) };
    /*{ease}*/
    /*{hold}*/
    /*{play}*/
    /*{stress}*/
    /*{step}*/

    // ── drawing ──
    let quads = [];
    const quad = (...q) => { quads.push(q) };
    const v4 = Qt.vector4d;
    function draw() {
      const w = Math.round(width * Math.max(2, Math.min(2.5, globalThis.devicePixelRatio || 1))), h = Math.round(w * AREA.h / AREA.w);
      if (!w) return;
      quads = [];
      const stride = AREA.w / w, turn = [flip * Math.PI / 180, 12 + pen.pose.y], body = {x: -100, y: -150, w: 200, h: 212}, common = {qt_Opacity: 1, stride, grid: 0};
      quad("crab", body, turn, {...common, shineOn: 0, zone: v4(body.x, body.y, body.w, body.h), color: v4(...tone, 1), ink: v4(.13, .07, .10, 1), pose: pen.pose, eyes: pen.eyes, looks: pen.looks, faceSet: pen.faceSet, mouth: pen.mouth,
        clawI: pen.clawI, clawD: pen.clawD, outside: pen.outside, feet1: pen.feet1, feet2: pen.feet2, feet3: pen.feet3, carries: pen.carries, hand: pen.hand, raises: pen.raises, sandCover: pen.sandCover});
      if (shape > 4.5 && glow.item.at) for (const [x, y] of [[glow.item.at.x, glow.item.at.y], [glow.item.at.z, glow.item.at.w]])
        quad("shine", {x: x - 16, y: y - 16, w: 32, h: 32}, turn, {...common, shape, late_: glow.item.beat, opened: glow.item.open, spin: glow.item.turn});
      if (mark.kind) {
        const t = mark.t, pop = t >= .42 ? 1 : 1 + 2 ** (-9 * t / .42) * Math.sin((t / .42 * 7 - .75) * 2.094), out = Math.max(0, Math.min(1, (mark.end - t) / .2)), box = {x: mark.x - 65 - 84, y: mark.y - 50 - 66, w: 168, h: 104};
        quad("symbol", box, [0, 0], {...common, glyphKind: SYMBOLS[mark.kind][0], zone: v4(-84, -66, 168, 104), life: v4(t, Math.max(0, pop) * (.6 + .4 * out), out, 1), shade: v4(...tone, 1)});
      }
      port.postMessage({id, w, h, area: AREA, quads});
    }

    // ── time ──
    let asked = 0, before = 0, seen = true, idle = 0;
    const wake = () => { engine.quiet = false; clearTimeout(idle); if (!asked && seen) { before = 0; asked = requestAnimationFrame(tick) } };
    function tick(now) {
      asked = 0; if (pointer) aims(); const dt = before ? Math.min(.033, (now - before) / 1000) : .016; before = now;
      refresh(); if (face[0] !== shape && !wink.running) wink.t = 0;
      wink.step(dt); if (talking && Math.random() < dt / .095) chatter = [.15, .55, .85, .35, .7, .05][Math.floor(Math.random() * 6)];
      const lasting = mood === "thinking" ? "dots" : mood === "dizzy" ? "stars" : "";
      if (lasting && mark.kind !== lasting) sign(lasting, true); else if (!lasting && mark.holds) { mark.holds = false; mark.end = Math.min(mark.end, mark.t + .22) }
      step(dt);
      if (mark.kind) { mark.t += dt; if (mark.t >= mark.end) mark.kind = "" }
      draw();
      if (!engine.quiet || mark.kind) asked = requestAnimationFrame(tick); else if (!still) idle = setTimeout(rest, 1300 + Math.random() * 2800);
    }
    // Idle life: blinks, looks around, shifts in place
    function rest() {
      refresh(); if (buried) return;
      if (asleep) return play("breathe");
      if (hidden || Math.random() < .42) return wink.restart();
      if (inHand === 9) return play(Math.random() < .8 ? "read" : "antenna");
      play(["look", "antenna", "claw", "breathe", "look", "curious", "roam", "scratch", "bubbles"][Math.floor(Math.random() * 9)]);
      if (Math.random() < .5) wink.restart();
    }
    new IntersectionObserver(e => { seen = e.at(-1).isIntersecting; if (seen) wake(); else { cancelAnimationFrame(asked); asked = 0; clearTimeout(idle) } }).observe(canvas);
    new ResizeObserver(([e]) => { width = e.contentRect.width; wake() }).observe(canvas);
    // Where the eyes go is worked out once per frame, not once per movement of the pointer
    function aims() { const {x, y} = pointer, r = canvas.getBoundingClientRect(), f = r.width / AREA.w, dx = x - r.left - r.width / 2, dy = y - r.top + (AREA.y + 25) * f, far = Math.hypot(dx, dy) || 1, much = Math.min(1, far / (60 * f)); pointer = null; gaze = {x: dx / far * much, y: dy / far * much} }

    refresh(); shape = face[0]; springs.hide[0] = hidden ? 1 : 0; step(.001); engine.quiet = false; draw(); wake();
    return {
      canvas, sign, stress,
      get gesture() { return act.name }, get mood() { return mood }, get wear() { return wear },
      play(name) { refresh(); play(name) },
      set(o) {
        const was = mood;
        pointer = null; ({mood = mood, pace = pace, facing = facing, gaze = gaze, talking = talking, hidden = hidden, aloft = aloft, wear = wear, shadow = shadow, tone = tone} = o);
        if (mood !== was) { if (act.name && moods[act.name]) act.name = ""; gestureMood = ""; hint(feeling[mood]) }
        if (!talking) chatter = 0; wake();
      },
      // The eyes follow a point of the window
      look(x, y) { if (seen) { pointer = {x, y}; wake() } },
      push(dx, dy) { springs.x[1] += dx * 190; springs.y[1] += dy * 90; springs.lean[1] += dx * 70; springs.sq[1] += 1.6; wake() },
      bump(v) { springs.sq[1] += v; springs.eyeL[1] -= v * 26; springs.eyeR[1] -= v * 22; wake() },
      sway(v) { const q = Math.max(-1, Math.min(1, v / 900)); springs.lean[1] += q * 60; springs.tiltL[1] -= q * 140; springs.tiltR[1] -= q * 120; wake() },
      out() { if (act.name === "emerge") act.t = act.length; buried = false },      // in full view at once: someone has just picked it up
      under() { buried = true; refresh(); step(.001); draw() },
    };
}

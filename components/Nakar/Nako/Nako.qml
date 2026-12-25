import QtQuick

// Nako: a soft little crab. Only its body lives here: spring bones, gestures, and face; crab.frag draws it, with no images.
//   mood    normal · feliz · triste · enfadado · picaro · sorpresa · dormido · pensando · mareado
//             enamorado · ilusion · guino
//   play(gesture)   see `lengths`
//   sign(symbol)    what pops up beside its head (Symbol.qml); each gesture and mood brings its own
//   dig(), emerge()   burrows into the sand and pops out; `buried` while under, `tunnel` (-1 to 1) if tunneling sideways
//   stress("!")   accents what it is saying: a hop, a head tilt…
//   pace    0 still, 1 walking, 2 running; whoever walks it moves it `speed` pixels per second
// Idle, it costs nothing: it only draws while something moves, and every few seconds it does some small thing.
Item {
    id: rig
    property real size: 60                   // height, from the ground to the eyes
    property string mood: "normal"
    property real pace: 0
    property int facing: 1                   // walks sideways, like every crab: only changes which way it looks and leans
    property point gaze: Qt.point(0, 0)      // direction it is looking, from -1 to 1
    property bool talking: false
    property int mouthOpen: -1               // 0 to 100 when mouth openness while speaking is known; -1 to improvise
    property bool hidden: false              // crouched: only the eyes peek out
    property bool still: false               // when the computer is in light mode: no idle gestures
    property bool aloft: false               // in the air: no shadow and legs dangling
    property bool live: true                 // currently visible
    property bool working: false             // typing nonstop: doing something for the user
    property string look: "soft"            // smooth or pixel
    property color tone: "#ff6b4a"           // body color: the theme's
    readonly property color skin: tone.hslLightness < .42 ? Qt.hsla(Math.max(0, tone.hslHue), tone.hslSaturation, .42 + tone.hslLightness * .3, 1) : tone    // dark would hide its eyes
    property real shine: 0                   // how much it iridesces, like nacre
    property real claws: 1                   // 0, claws tucked in; in the bar they barely peek out
    property bool legs: true
    property bool sandy: false               // walks on sand: kicks it up when landing and buries itself to sleep
    property real haste: 1                   // how fast it burrows and pops out
    property bool shadow: true
    property bool surfing: false             // riding the board, on top of a wave
    property bool lounging: false            // lying on the sand, awake
    property bool parasol: false             // with the umbrella up
    property int catching: 3                 // what it is about to fish up: 1 envelope, 3 shell, 4 starfish, 5 boot; 100 and up, a treasure (Treasure.qml)
    property url catchIcon: ""               // who the envelope is from
    property real pause: 1                   // how long it waits between gestures
    property bool settles: false             // left alone, it moves less and less; any attention wakes it up again
    property bool resting: false             // saving battery or out of sight: no idle gestures at all
    property int lull: 0                     // idle gestures since someone last paid attention
    readonly property real patience: pause * (settles ? Math.min(6, 1 + lull / 2) : 1)
    property var wear: []
    readonly property bool pixel: look === "pixel"
    readonly property string gesture: act.name
    readonly property bool asleep: mood === "asleep"
    readonly property real speed: size * 1.05 * pace
    signal done(string gesture)
    // A theme draws another figure in its place (Body.qml): nothing is painted here, and it is told what happens
    property bool bare: false
    property bool ownSigns: false            // it also draws the symbols beside its head
    signal began(string gesture)
    signal signed(string symbol)
    signal stressed(string mark)
    signal bumped(real force)
    signal swayed(real speed)
    signal pushed(real dx, real dy)

    width: Math.round(size * 1.3); height: size
    readonly property var kinds: ({christmas_hat: ["head", 1], wool_hat: ["head", 2], pumpkin: ["head", 3], sun_glasses: ["eyes", 1], glasses_read: ["eyes", 2], scarf: ["neck", 1], headphones: ["ears", 1],
        umbrella: ["hand", 1], magnifier: ["hand", 2], coffee_mug: ["hand", 3], suitcase: ["hand", 4], control: ["hand", 5], alarmclock: ["hand", 6], banner: ["hand", 7], book: ["hand", 9], bottle: ["hand", 10], globe: ["other", 8]})
    function on(place) { for (const w of wear) if (kinds[w]?.[0] === place) return kinds[w][1]; return 0 }
    readonly property int inHand: on("hand")
    readonly property int inOther: on("other")
    onInHandChanged: wake()
    onInOtherChanged: wake()
    // ── symbols: requested ones override the gesture's default ──
    readonly property var meaning: ({bubbles: "bubbles", scare: "exclaim", celebrate: "sparks", dance: "note", laugh: "laughter", clap: "sparks", dizziness: "stars", deny: "no", charm: "heart", occur: "idea", anger: "anger"})
    readonly property var feeling: ({surprise: "exclaim", sad: "cloud", angry: "anger", inlove: "heart", joy: "sparks"})
    readonly property alias symbol: mark.kind
    readonly property alias lastSymbol: mark.last
    function sign(id) { if (buried || digging) { sayLater = id; return } mark.show(id); if (bare && mark.kind === id) signed(id); wake() }
    property string sayLater: ""
    readonly property bool signFresh: mark.shown && Date.now() - mark.since < 700
    function hint(id) { if (id && !signFresh && !mark.holds) sign(id) }
    // While thinking or dizzy, its own stays up
    readonly property string lasting: mood === "thinking" ? "dots" : mood === "dizzy" ? "stars" : ""
    onLastingChanged: { mark.stop(); if (lasting) { mark.show(lasting, true); wake() } }
    // Accents: while typing, the sentence moves its body
    QtObject { id: accent; property string kind: ""; property real t: 0; property real side: 1 }
    function stress(kind) {
        if (digging || buried || asleep) return
        if (kind === "!") { springs.hop[1] += 150; springs.sq[1] -= 1.6; springs.eyeL[1] += 90; springs.eyeR[1] += 110 }
        else if (kind === "?") { accent.side = -accent.side; hint("question") } else if (kind === "…") hint("dots")
        accent.kind = kind; accent.t = 0; stressed(kind); wake()
    }

    // ── face: [eye shape, open, brow, smile, mouth open, mouth width, blush] ──
    readonly property var faces: ({
        normal: [0, 1, 0, .55, 0, 6.5, .55], happy: [1, 1, 0, .5, .62, 7.5, 1], sad: [0, .86, -1, -.5, 0, 5.5, .3], angry: [0, .9, 1, -.35, 0, 6, .6], rascal: [0, .8, .55, .75, 0, 8, .8],
        surprise: [0, 1.16, 0, 0, .95, 3.6, .5], asleep: [2, 1, 0, .1, .28, 2.6, .8], thinking: [0, .82, 0, -.05, 0, 4, .4], dizzy: [3, 1, 0, -.35, .3, 6, .5], inlove: [5, 1, 0, .6, .5, 7, 1], joy: [6, 1, 0, .5, .72, 7.5, .9], wink: [0, 1, 0, .8, 0, 8, .9], tight: [4, 1, 0, .15, 0, 5.5, .9]
    })
    property string gestureMood: ""
    readonly property string feel: gestureMood || mood
    readonly property var face: faces[feel] || faces.normal
    property int shape: 0                    // the visible eye: changes while the lid is closed so it does not jump
    readonly property int wanted: face[0]
    onWantedChanged: wink.restart()
    SequentialAnimation {
        id: wink
        NumberAnimation { target: pen; property: "lid"; to: 0; duration: 70; easing.type: Easing.InQuad }
        ScriptAction { script: rig.shape = rig.wanted }
        PauseAnimation { duration: 25 }
        NumberAnimation { target: pen; property: "lid"; to: 1; duration: 130; easing.type: Easing.OutBack }
    }
    property real chatter: 0
    Timer { interval: 95; repeat: true; running: rig.talking && rig.live && rig.mouthOpen < 0; onTriggered: rig.chatter = [.15, .55, .85, .35, .7, .05][Math.floor(Math.random() * 6)]; onRunningChanged: if (!running) rig.chatter = 0 }

    // ── springs: [value, velocity, stiffness, damping]. Each part chases its target and overshoots slightly, like something with weight ──
    readonly property var springs: ({
        x: [0, 0, 170, 17], y: [0, 0, 210, 17], hop: [0, 0, 420, 30], lean: [0, 0, 120, 12], sq: [0, 0, 260, 13],
        eyeL: [0, 0, 150, 11], eyeR: [0, 0, 135, 10], tiltL: [0, 0, 105, 9], tiltR: [0, 0, 92, 8.4], gx: [0, 0, 300, 28], gy: [0, 0, 300, 28],
        smile: [.55, 0, 260, 24], open: [0, 0, 520, 34], wide: [6.5, 0, 260, 24], blush: [.5, 0, 90, 18], brow: [0, 0, 240, 24], eye: [1, 0, 300, 24],
        ix: [-52, 0, 170, 15], iy: [14, 0, 170, 15], ia: [-.5, 0, 150, 13], io: [.3, 0, 420, 24], dx: [52, 0, 150, 14], dy: [14, 0, 150, 14], da: [.5, 0, 135, 12], do_: [.3, 0, 420, 24],
        out: [1, 0, 190, 15], legs: [1, 0, 160, 18], gait: [0, 0, 90, 16], hide: [0, 0, 130, 16], surf: [0, 0, 120, 13], par: [0, 0, 95, 9.5], hang: [0, 0, 60, 7], spin: [0, 0, 30, 6], bub: [0, 0, 40, 9], bed: [0, 0, 26, 9]
    })
    property real phase: 0
    property real clock: 0
    property real frame: 1
    property real look1: 0
    property real look2: 0
    property real busyMix: 0
    QtObject { id: act; property string name: ""; property real t: 0; property real length: 0 }
    readonly property var lengths: ({greet: 1.9, skip: .95, dance: 4.4, jot: 1.8, point: 1.5, scare: 1.2, laugh: 1.5, celebrate: 2.1, deny: 1.05, nod: .85, stretch: 1.9, claw: .75, look: 1.8, antenna: 1.0, breathe: 2.6,
        clap: 1.5, tap: .55, dizziness: 3.0, scratch: 1.5, curious: 1.5, sprout: .9, roam: 1.3, sink: 1.6, emerge: 1.85, peek: 1.5, read: 5.2, receive: 1.7, launch: 3.0, castle: 7.2, somersault: 1.15, sneeze: 1.9, bubbles: 2.2, bury: 4.8, fish: 6.4, soaked: 2.9, pointL: 1.5, charm: 2.2, occur: 1.6, anger: 1.4, wink: 1.2})
    readonly property var moods: ({greet: "happy", dance: "happy", scare: "surprise", laugh: "happy", celebrate: "joy", charm: "inlove", anger: "angry", wink: "wink", stretch: "tight", point: "happy", clap: "happy", dizziness: "dizzy", tap: "tight", sprout: "normal", pointL: "happy", somersault: "happy", castle: "normal", bury: "normal", fish: "normal", soaked: "normal", read: "normal", receive: "joy", launch: "normal"})
    property string queued: ""
    property bool buried: false              // under the sand: hidden until it emerges
    readonly property bool digging: act.name === "sink" || act.name === "emerge" || act.name === "peek"
    property real tunnel: 0                  // moving underneath: toward which side
    onTunnelChanged: wake()
    // ── sand: the mound, grains, and castle; Sand.qml draws them in two layers ──
    property vector4d heap: Qt.vector4d(0, 0, 0, 0)
    property vector4d grains: Qt.vector4d(0, 0, 0, 0)
    property vector4d castle: Qt.vector4d(0, 0, 0, 0)
    property int castleSide: 1
    property int lasts: 0                    // a figure of a theme says here, when a gesture begins, how long its own takes: 0, like Nako's
    property vector4d heapAt: Qt.vector4d(0, 1, 0, 0)       // where the mound is and how big it is
    // ── props: Prop.qml draws them ──
    property vector4d shade: Qt.vector4d(0, 1, 0, 0)
    property vector4d board: Qt.vector4d(0, 0, 0, 0)
    property vector4d rod: Qt.vector4d(0, 0, 0, 0)
    property vector4d load: Qt.vector4d(0, 0, 0, 0)
    property vector4d loadMore: Qt.vector4d(0, 0, 0, 0)
    readonly property bool carrying: act.name === "bury" || act.name === "fish" || act.name === "launch"
    readonly property bool things: shade.x > 0 || board.w > 0
    onSurfingChanged: wake()
    onLoungingChanged: wake()
    onParasolChanged: wake()
    QtObject { id: spray; property real t: 1; property real force: 0; property real side: 0; property real seed: 0; property real length: .8; property bool wet: false }
    function fling(force, side, wet) { spray.wet = wet === true; spray.t = 0; spray.force = force; spray.side = side ?? 0; spray.seed = (spray.seed + 1) % 50; spray.length = .55 + force * .4; wake() }
    // Pulled out from underneath before it has time to climb out
    function free() { if (!buried && !digging) return; buried = false; tunnel = 0; queued = ""; if (digging) { act.name = ""; gestureMood = "" } fling(1); springs.sq[1] -= 3; wake() }
    function play(name) {
        if (!lengths[name]) return
        if ((digging || buried) && !["sink", "emerge", "peek"].includes(name)) { queued = name; return }      // halfway buried it does not stop: it finishes on the way out
        if (["bury", "fish", "launch"].includes(act.name)) { rod = load = loadMore = Qt.vector4d(0, 0, 0, 0); heapAt = Qt.vector4d(0, 1, 0, 0) }      // what it was in the middle of
        act.name = name; act.t = 0; act.length = lengths[name]; lasts = 0
        gestureMood = moods[name] || ""
        began(name)
        hint(meaning[name]); if (name === "breathe" && asleep) hint("zzz"); if (name === "sink") mark.clear()
        if (name === "look" || name === "curious") { look1 = Math.random() < .5 ? -1 : 1; look2 = Math.random() * 1.4 - .8 }
        if (name === "emerge" || name === "peek") buried = true
        if (name === "emerge") tunnel = 0
        if (name === "sprout") { springs.out[0] = 0; springs.legs[0] = 0; springs.sq[1] -= 3 }
        wake()
    }
    // External forces: landing thud and sway while carried in the air
    function bump(v) { bumped(v); springs.sq[1] += v; springs.eyeL[1] -= v * 26; springs.eyeR[1] -= v * 22; wake() }
    function sway(v) { swayed(v); const q = Math.max(-1, Math.min(1, v / 900)); springs.lean[1] += q * 60; springs.tiltL[1] -= q * 140; springs.tiltR[1] -= q * 120; wake() }
    function push(dx, dy) { pushed(dx, dy); springs.x[1] += dx * 190; springs.y[1] += dy * 90; springs.lean[1] += dx * 70; springs.sq[1] += 1.6; springs.tiltL[1] -= dx * 160; springs.tiltR[1] -= dx * 140; wake() }
    function wake() { rest.stop(); engine.running = Qt.binding(() => rig.live && rig.visible && !engine.quiet); engine.quiet = false }
    function heed() { if (lull) { lull = 0; rest.interval = 1300 + Math.random() * 2800 } wake() }
    onAloftChanged: wake()
    onPaceChanged: wake()
    onFacingChanged: wake()
    onGazeChanged: heed()
    onHiddenChanged: wake()
    onLookChanged: wake()
    onSizeChanged: wake()
    onClawsChanged: wake()
    onLegsChanged: wake()
    onWorkingChanged: wake()
    onTalkingChanged: heed()
    onMouthOpenChanged: wake()
    onChatterChanged: wake()
    onFeelChanged: wake()
    onMoodChanged: { if (act.name && moods[act.name]) act.name = ""; gestureMood = ""; hint(feeling[mood]) }
    onLiveChanged: if (live) wake()

    FrameAnimation {
        id: engine
        property bool quiet: false
        running: rig.live && rig.visible && !quiet
        onTriggered: rig.step(Math.min(0.033, frameTime))
    }
    // Idle life: blinks, looks around, shifts in place
    Timer {
        id: rest
        interval: (1300 + Math.random() * 2800) * rig.patience
        running: rig.live && rig.visible && engine.quiet && !rig.resting && !rig.bare
        onTriggered: {
            rig.lull++
            interval = (1300 + Math.random() * 2800) * rig.patience
            if (rig.buried) return
            if (rig.asleep) return rig.play("breathe")
            if (rig.hidden || rig.still || Math.random() < .42) { wink.restart(); restart(); return }
            if (rig.inHand === 9) return rig.play(Math.random() < .8 ? "read" : "antenna")
            rig.play(["look", "antenna", "claw", "breathe", "look", "curious", "roam", "scratch", "bubbles"][Math.floor(Math.random() * 9)])
            if (Math.random() < .5) wink.restart()
        }
    }

    function ease(x) { return x <= 0 ? 0 : x >= 1 ? 1 : x * x * (3 - 2 * x) }
    // rises, holds, and falls: 0 → 1 → 0 over the gesture
    function hold(t, length, up, down) { return ease(t / up) * ease((length - t) / down) }

    function step(dt) {
        const f = face, w = springs.gait[0], S = Math.sin, C = Math.cos
        const g = {x: 0, y: 0, hop: 0, lean: 0, sq: 0, eyeL: 0, eyeR: 0, tiltL: 0, tiltR: 0, gx: gaze.x, gy: gaze.y, smile: f[3], open: f[4], wide: f[5], blush: f[6], brow: f[2], eye: f[1],
            ix: -52, iy: 15, ia: -.42, io: .25, dx: 52, dy: 15, da: .42, do_: .25, out: claws, legs: legs && !hidden ? 1 : 0, gait: Math.min(1, pace), hide: hidden ? 1 : 0, hang: 0, spin: 0, bub: 0, surf: surfing ? 1 : 0, par: parasol ? 1 : 0, bed: (asleep || lounging) && sandy && !hidden ? 1 : 0}
        clock += dt
        if (spray.t < 1) spray.t = Math.min(1, spray.t + dt / spray.length)
        // Mood changes posture, not just the face
        switch (feel) {
        case "sad": g.eyeL = g.eyeR = -9; g.tiltL = -6; g.tiltR = 6; g.y = 3; g.sq = .04; g.ix = -49; g.dx = 49; g.iy = g.dy = 25; g.ia = -2.75; g.da = 2.75; g.io = g.do_ = .1; g.gy += .5; break
        case "asleep": g.eyeL = g.eyeR = -13; g.tiltL = -3; g.tiltR = 5; g.sq = .10; g.iy = g.dy = 27; g.ix = -27; g.dx = 27; g.ia = -1.45; g.da = 1.45; g.io = g.do_ = 0; g.lean = 2; g.bub = .35; break
        case "angry": g.eyeL = g.eyeR = -3; g.tiltL = 4; g.tiltR = -4; g.iy = g.dy = 4; g.ix = -55; g.dx = 55; g.io = g.do_ = .85; g.sq = -.03; break
        case "surprise": g.eyeL = g.eyeR = 9; g.sq = -.05; g.io = g.do_ = .9; g.iy = g.dy = 4; break
        case "thinking": g.gx = .55; g.gy = -.75; g.eyeL = 4; g.ix = -15; g.iy = 20; g.ia = -.45; g.io = .05 + .12 * (1 + S(clock * 5)); g.lean = 3; break
        case "dizzy": g.lean = S(clock * 5) * 9; g.x = S(clock * 5 + 1) * 3; g.tiltL = S(clock * 5) * 9; g.tiltR = S(clock * 5 + .8) * 9; g.iy = g.dy = 24; break
        }
        if (inHand && !act.name) { const heavy = inHand === 4; g.dx = heavy ? 56 : 54; g.dy = heavy ? 20 : inHand === 1 ? -4 : 2; g.da = heavy ? 2.9 : .1; g.do_ = .12 }
        // With the book: both claws hold it, eyes on the page
        if (inHand === 9 && (!act.name || act.name === "read" || act.name === "antenna" || act.name === "breathe")) { g.ix = -29; g.dx = 29; g.iy = g.dy = 21; g.ia = -.35; g.da = .35; g.io = g.do_ = .1; if (!talking) { g.gy = Math.max(g.gy, .75); g.eye = .86 } }
        if (inOther && !act.name) { g.ix = -53; g.iy = 0; g.ia = -.1; g.io = .1 }
        // Sideways walk: the legs lead the step and the rest lags behind
        if (pace > 0 || w > .02) {
            phase += dt * (1.7 + pace * .85) * (pace > 0 ? 1 : .6)
            const c = phase * 2 * Math.PI
            g.y += (-3.2 * Math.abs(S(c)) + 1) * w; g.lean += (facing * (3 + pace * 2.5) + S(c) * 2.4) * w; g.sq += S(c * 2) * .03 * w
            g.gx += facing * .8 * w; g.tiltL -= facing * 6 * w; g.tiltR -= facing * 6 * w
            g.iy -= (6 + S(c) * 4) * w; if (!inHand) g.dy -= (6 - S(c) * 4) * w; g.io += .25 * w
        }
        // Typing for the user: tips down, tapping in turns and sliding across the keys
        busyMix += ((working ? 1 : 0) - busyMix) * Math.min(1, dt * 7)
        if (busyMix > .02) {
            const b = busyMix, c = clock * 19
            const l = Math.max(0, S(c)), r = Math.max(0, -S(c)), key = S(clock * 2.9) * 3.5, to = (k, v) => g[k] += (v - g[k]) * b
            to("ix", -22 + key); to("dx", 22 + key); to("iy", 25 - l * 10); to("dy", 25 - r * 10); to("ia", -2.55 + l * .4); to("da", 2.55 - r * .4); to("io", .12); to("do_", .12)
            g.gy += .8 * b; g.gx += S(clock * 2.1) * .5 * b; g.y += Math.abs(S(c)) * -.8 * b; g.lean += S(clock * 2.1) * 1.5 * b
        }
        if (talking) {
            const o = mouthOpen >= 0 ? mouthOpen / 100 : chatter
            g.open = Math.max(o, .06); g.wide = 6.6 - o * 1.2; g.smile = .4; g.eyeL += o * 4; g.eyeR += o * 3; g.sq -= o * .025; g.lean += S(clock * 3.1) * 2.4
            if (!act.name && !working) { g.ix += S(clock * 4.3) * 3; g.iy -= 7 + S(clock * 5.1) * 5; if (!inHand) { g.dx += S(clock * 3.7) * 3; g.dy -= 7 + C(clock * 4.7) * 5 } }
        }
        if (accent.kind) {
            const h = hold(accent.t, .95, .16, .3)
            if (accent.kind === "?") { g.lean += accent.side * 9 * h; g[accent.side > 0 ? "eyeL" : "eyeR"] += 7 * h; g.gy -= .35 * h } else if (accent.kind === "!") { g.eye += .12 * h; if (!act.name) { g.iy -= 12 * h; if (!inHand) g.dy -= 12 * h; g.io = Math.max(g.io, .8 * h); g.do_ = Math.max(g.do_, .8 * h) } } else g.gy -= .7 * h
            accent.t += dt; if (accent.t > .95) accent.kind = ""
        }
        if (aloft) { g.legs = 1; g.hang = 1; g.iy -= 16; if (!inHand) g.dy -= 16; g.ia = -.25; g.sq -= .03 }

        // On the board: crouched, claws out for balance
        if (surfing) { const b = S(clock * 3.3); g.lean = -facing * 7 + b * 8; g.sq += .07 + .03 * S(clock * 6.6); g.ix = -58; g.dx = 58; g.iy = -10 - b * 14; g.dy = -10 + b * 14; g.ia = .55; g.da = -.55; g.io = g.do_ = .7; g.gx = facing * .8; g.open = .7; g.smile = .6; g.wide = 7.5; g.blush = 1; g.tiltL -= facing * 9; g.tiltR -= facing * 9; g.eyeL = g.eyeR = 4 }
        // Lying down: one claw behind its head and the other on its belly
        if (lounging && !act.name && !talking) { g.ix = -47; g.iy = -14; g.ia = -.75; g.dx = 13; g.dy = 25 + S(clock * 1.7) * 1.2; g.da = 1.45; g.io = g.do_ = .05; g.lean += S(clock * 1.1) * 1.5; g.smile = .7; g.wide = 7.5 }
        if (act.name) {
            act.t += digging ? dt * haste : dt
            const t = act.t, L = act.length, h = hold(t, L, .18, .26), to = (k, v, m) => g[k] += (v - g[k]) * h * (m ?? 1)
            switch (act.name) {
            case "greet": to("dx", 53 + 5 * S(t * 15)); to("dy", -31); to("da", .15 + .52 * S(t * 15)); to("do_", .5 + .4 * S(t * 15)); g.lean += -5 * h + S(t * 15) * 1.6 * h; g.eyeL += 4 * h; g.eyeR += 6 * h; to("iy", 20); break
            case "skip": { const q = t / L; g.sq = q < .2 ? .20 : q < .58 ? -.13 : q < .74 ? .17 : 0; g.hop = q > .16 && q < .64 ? S((q - .16) / .48 * Math.PI) * 52 : 0; to("iy", -12); to("dy", -12); to("ia", -.2); to("da", .2); g.io = g.do_ = .8 * h; g.hang = q > .2 && q < .62 ? 1 : 0; break }
            case "dance": { const b = t * 2 * Math.PI * 1.95, side = S(b / 2); g.y += -7 * Math.abs(S(b)) * h; g.sq += .07 * C(b * 2) * h; g.lean += side * 13 * h; g.x += side * 9 * h; g.tiltL -= side * 12 * h; g.tiltR -= side * 12 * h; g.gx += side * .8 * h
                to("iy", side > 0 ? -34 : 6); to("dy", side > 0 ? 6 : -34); to("ix", side > 0 ? -44 : -57); to("dx", side > 0 ? 57 : 44); to("ia", side * .7 - .2); to("da", side * .7 + .2); to("io", S(b * 2) > 0 ? .95 : .1); to("do_", S(b * 2) > 0 ? .95 : .1); phase += dt * 1.95 * h; break }
            case "jot": to("ix", -24); to("iy", 29); to("ia", -1.5); to("io", .1); to("dx", 19 + S(t * 19) * 4); to("dy", 17 + C(t * 13) * 2); to("da", 2.35 + .12 * S(t * 19)); to("do_", .08); g.gy = .9 * h; g.eyeL -= 3 * h; break
            case "point": to("dx", 62 + 3 * S(t * 11)); to("dy", -4); to("da", -1.4); to("do_", .2); g.lean += 7 * h; g.gx = h; g.eyeR += 5 * h; g.x += 3 * h; break
            case "pointL": to("ix", -62 - 3 * S(t * 11)); to("iy", -4); to("ia", 1.4); to("io", .2); g.lean -= 7 * h; g.gx = -h; g.eyeL += 5 * h; g.x -= 3 * h; break
            // Looks down, winds up, and digs: three wiggles, each deeper; eyes stay out, and plop!
            case "sink": {
                const q = t / L, dig = q > .13 && q < .56, w = S((q - .13) / .143 * Math.PI)
                if (q < .13) { g.gy = 1; g.hop = S(q / .13 * Math.PI) * 9; g.iy = g.dy = -6; g.ia = -.2; g.da = .2 }
                else if (dig) { g.ix = -30 - w * 20; g.dx = 30 - w * 20; g.iy = 24 - w * 12; g.dy = 24 + w * 12; g.ia = -2.4 + w * .3; g.da = 2.4 + w * .3; g.x += w * 6; g.lean += w * 10; g.gy = .5; g.eyeL = g.eyeR = -3; g.sq = .03 * w }
                else { g.eyeL = g.eyeR = q < .8 ? 7 : -8; g.ix = -30; g.dx = 30; g.iy = g.dy = 26; g.gx = q > .60 && q < .69 ? -1 : q >= .69 && q < .78 ? 1 : 0; g.eye = q > .8 ? .1 : 1.05 }
                for (const m of [.17, .31, .45]) if (t - dt * haste < m * L && t >= m * L) fling(.62, m === .31 ? 1 : -1)
                if (t - dt * haste < .83 * L && t >= .83 * L) fling(.5, 0)
                break
            }
            // Sand shakes, eyes peek out, looks both ways, and leaps out; then shakes itself off
            case "emerge": {
                const q = t / L
                if (q < .56) { g.gx = q > .24 && q < .36 ? -1 : q >= .36 && q < .49 ? 1 : 0; g.eyeL = g.eyeR = 7; g.ix = -30; g.dx = 30; g.iy = g.dy = 24; g.eye = q > .49 && q < .54 ? .1 : 1.05; g.sq = q > .47 ? .12 : 0 }
                else if (q < .76) { g.iy = g.dy = -30; g.ix = -48; g.dx = 48; g.io = g.do_ = .95; g.sq = -.14; g.hop = S((q - .56) / .20 * Math.PI) * 34; g.eyeL = g.eyeR = 5; g.open = .8; g.hang = 1 }
                else { const c = S(t * 34) * (1 - ease((q - .8) / .2)); g.lean += c * 9; g.x += c * 3; g.tiltL -= c * 12; g.tiltR -= c * 12; g.eye = .15; g.iy = g.dy = 6 }
                if (t - dt * haste < .16 * L && t >= .16 * L) fling(.30, 0)
                if (t - dt * haste < .58 * L && t >= .58 * L) fling(1, 0)
                if (t - dt * haste < .82 * L && t >= .82 * L) fling(.34, 0)
                break
            }
            // Halfway through, peeks its eyes out, checks where it is going, and keeps going
            case "peek": { const q = t / L; g.eyeL = g.eyeR = 8; g.gx = q > .3 && q < .5 ? -1 : q >= .5 && q < .72 ? 1 : 0; g.ix = -30; g.dx = 30; g.iy = g.dy = 24; if (t - dt * haste < .1 * L && t >= .1 * L) fling(.3, 0); break }
            // Pats up a sandcastle, sticks the flag in, celebrates… and a claw slips
            case "castle": {
                const q = t / L, e = castleSide, near = e > 0 ? "d" : "i", far = e > 0 ? "i" : "d", at = m => t - dt < m * L && t >= m * L
                if (q < .54) { const c = S(t * 17); g.lean += e * (9 + c * 2); g.gx = e; g.gy = .6; g[near + "x"] = e * (58 + c * 5); g[near + "y"] = 22 - Math.max(0, c) * 13; g[far + "x"] = e * 14; g[far + "y"] = 24 - Math.max(0, -c) * 13; g[near + "a"] = -e * (2.2 - Math.max(0, c) * .5); g[far + "a"] = -e * (2.0 - Math.max(0, -c) * .4); g.y += Math.max(0, c) * -1.5 }
                else if (q < .62) { g.lean += e * 8; g.gx = e; g.gy = -.4; g[near + "x"] = e * 58; g[near + "y"] = -20; g[near + "a"] = -e * .9 }
                else if (q < .76) { const b = Math.abs(S(t * 8)); g.hop = b * 20; g.iy = g.dy = -36; g.ix = -46; g.dx = 46; g.io = g.do_ = .9; g.open = .8; g.smile = .7; g.wide = 7.5; g.blush = 1; g.hang = b > .4 ? 1 : 0 }
                else if (q < .82) { g[near + "x"] = e * 66; g[near + "y"] = 4; g[near + "a"] = -e * 1.4; g.gx = e; g.lean += e * 9; g.smile = .7 }
                else if (q < .92) { g.eyeL = g.eyeR = 13; g.gx = e; g.gy = .4; g.open = .7; g.wide = 3.6; g.smile = 0; g.iy = g.dy = -6; g.lean -= e * 5; g.sq -= .05 }
                else { g.gx = 0; g.gy = 0; g.smile = -.2; g.wide = 5; g.iy = g.dy = -2; g.ix = -56; g.dx = 56; g.ia = 1.0; g.da = -1.0; g.io = g.do_ = .7; g.y -= 2 }
                for (const m of [.10, .22, .34, .46]) if (at(m)) { springs.sq[1] += 1; fling(.24, e) }
                if (at(.63)) sign("sparks"); if (at(.83)) { fling(.8, e); sign("exclaim") } if (at(.93)) sign("drop")
                castle = Qt.vector4d(Math.min(1, q / .54), ease((q - .815) / .07) , e * 98, ease((q - .55) / .05) * (1 - ease((q - .95) / .05)))
                castleFade = 1 - ease((q - .94) / .06)
                break
            }
            // Holding the paper up, digs beside it, drops it in, pats sand over it, and dusts its claws off
            case "bury": {
                const q = t / L, e = castleSide, near = e > 0 ? "d" : "i", far = e > 0 ? "i" : "d", at = m => t - dt < m * L && t >= m * L, drop = ease((q - .44) / .12)
                g[far + "x"] = -e * 40; g[far + "y"] = -36; g[far + "a"] = -e * .1; g[far === "d" ? "do_" : "io"] = .12
                if (q < .12) { g.gy = -.9; g.gx = -e * .4; g[near + "y"] = -10; g.smile = .7 }
                else if (q < .42) { const c = S((q - .12) / .10 * Math.PI * 2 - 1.2); g.lean += e * (9 + c * 3); g.gx = e; g.gy = .7; g[near + "x"] = e * (60 + c * 10); g[near + "y"] = 26 - Math.max(0, c) * 22; g[near + "a"] = -e * (2.5 - Math.max(0, c) * .9); g.y += Math.max(0, c) * -1.5 }
                else if (q < .60) { g.lean += e * 9; g.gx = e; g.gy = .5; g[far + "x"] = -e * 40 + e * 62 * drop; g[far + "y"] = -36 + 40 * drop; g[near + "x"] = e * 62; g[near + "y"] = 4; g[near + "a"] = -e * .9 }
                else if (q < .82) { const c = Math.abs(S((q - .60) / .073 * Math.PI)); g.lean += e * (10 - c * 3); g.gx = e; g.gy = .8; g[near + "x"] = e * 68; g[near + "y"] = 30 - c * 26; g[near + "a"] = -e * (2.2 - c * .6); g[far + "x"] = -e * 46; g[far + "y"] = 14; g.sq += .05 * (1 - c) }
                else { const c = Math.abs(S(t * 15)); g.ix = -12 - 9 * c; g.dx = 12 + 9 * c; g.iy = g.dy = 14; g.ia = -.4; g.da = .4; g.smile = .8; g.wide = 8; g.blush = 1; g.gx = 0 }
                for (const m of [.17, .27, .37]) if (at(m)) fling(.42, e)
                for (const m of [.635, .708, .781]) if (at(m)) { springs.sq[1] += .8; fling(.16, e) }
                heapAt = Qt.vector4d(e * 92, .56, 0, 0)
                const up = ease(q / .08), px = -e * 40, py = -66 - 6 * S(Math.min(1, q / .12) * Math.PI)
                load = Qt.vector4d(px + (e * 92 - px) * drop, py + (62 - py) * drop * drop - 34 * S(drop * Math.PI), e * (S(t * 5) * .08 + drop * .7), 2)
                loadMore = Qt.vector4d(q > .575 ? 0 : up, 0, 1, 0)
                break
            }
            // Casts the line into a hole, waits, feels a tug… and pulls something up
            case "fish": {
                const q = t / L, e = castleSide, near = e > 0 ? "d" : "i", far = e > 0 ? "i" : "d", at = m => t - dt < m * L && t >= m * L, hx = e * 104
                const back = hold(q, .17, .09, .04), cast = ease((q - .15) / .07), tug = q > .50 && q < .70 ? 1 : 0, out = ease((q - .70) / .07), jerk = tug * (S(t * 23) * .5 + S(t * 37) * .5)
                let ang = e * (.52 - 1.35 * back + tug * (.28 + jerk * .06)) - e * .10 * out
                g[near + "x"] = e * (50 - 10 * tug); g[near + "y"] = 2 - 14 * back - 8 * out; g[near + "a"] = -e * .3; g[far + "x"] = -e * (tug ? -16 : 46); g[far + "y"] = tug ? 6 : 18; g[near === "d" ? "do_" : "io"] = .05
                g.gx = e * (q < .16 ? -.3 : .9); g.gy = q < .16 ? -.6 : .7
                if (q > .30 && q < .42) { g.gx = 0; g.gy = 0; g.open = .5 * hold(q - .30, .12, .04, .04); g.eye = 1 - .7 * hold(q - .30, .12, .04, .04); g.wide = 4 }        // bosteza
                if (tug) { g.lean -= e * (11 + jerk * 3); g.x -= e * 4; g.eye = 1.12; g.smile = -.1; g.wide = 5; g.eyeL = g.eyeR = 7; g.sq = .06 + jerk * .02 }
                if (q > .70) { g.lean -= e * 4; g.gy = -.7; g.gx = e * .7; g.open = .75; g.smile = .6; g.wide = 7.5; g.blush = 1; g.hop = q < .84 ? Math.abs(S((q - .70) / .07 * Math.PI)) * 16 : 0; g[far + "x"] = -e * 50; g[far + "y"] = -32; g[far === "d" ? "do_" : "io"] = .9 }
                if (at(.06)) fling(.3, 0); if (at(.22)) fling(.18, 0); if (at(.50)) { sign("exclaim"); springs.hop[1] += 120 } if (at(.58) || at(.65)) fling(.22, 0); if (at(.705)) { fling(.8, -e); sign("sparks") }
                heapAt = Qt.vector4d(hx, .50, 0, 0)
                const cx = springs[near + "x"][0] + springs.x[0], cy = springs[near + "y"][0] + springs.y[0] - Math.max(0, springs.hop[0]), bend = tug * (.85 + jerk * .15) + (out > 0 ? .25 * (1 - ease((q - .8) / .1)) : 0)
                const tx = cx + S(ang) * 98 + e * 10 * bend, ty = cy - C(ang) * 98 + 34 * bend, swing = S((q - .74) * L * 6) * Math.exp(-Math.max(0, q - .74) * 9) * 15
                const far0 = [tx - e * 14 * back, ty + 26], hole = [hx + jerk * 5, 49 + (tug ? 3 : S(t * 4) * 1.3)], hang = [tx + e * 5 + swing, ty + 50]
                let lx = far0[0] + (hole[0] - far0[0]) * cast, ly = far0[1] + (hole[1] - far0[1]) * cast * cast - 22 * S(cast * Math.PI)
                if (out > 0) { lx = hole[0] + (hang[0] - hole[0]) * out; ly = hole[1] + (hang[1] - hole[1]) * out - 34 * S(out * Math.PI) }
                const show = ease(q / .06) * (1 - ease((q - .95) / .05))
                rod = Qt.vector4d(cx, cy, ang, show)
                load = Qt.vector4d(lx, ly, -swing * .02 * e, out > 0 ? catching : 0); loadMore = Qt.vector4d(show * (out > 0 ? .6 + .7 * out : 1), 1, out > .3 ? 0 : 1, bend)
                break
            }
            // A wave just washed over it: dripping wet, shakes off like a dog
            case "soaked": {
                const q = t / L
                if (q < .34) { g.eyeL = g.eyeR = -11; g.tiltL = -13; g.tiltR = 13; g.sq = .10; g.ix = -47; g.dx = 47; g.iy = g.dy = 26; g.ia = -2.75; g.da = 2.75; g.smile = -.25; g.wide = 5; g.gy = .2; g.eye = q > .14 && q < .2 ? .1 : .85 }
                else if (q < .74) { const c = S(t * 36); g.lean += c * 13; g.x += c * 4; g.tiltL -= c * 17; g.tiltR -= c * 17; g.eye = .1; g.ix = -54; g.dx = 54; g.iy = 6 + c * 8; g.dy = 6 - c * 8; g.sq = -.04 }
                else { g.eyeL = g.eyeR = 4; g.open = .55; g.smile = .6; g.wide = 7.5; g.blush = 1; g.iy = g.dy = -4 }
                for (const m of [.02, .16, .27]) if (t - dt < m * L && t >= m * L) fling(.12, 0, true)
                for (const m of [.36, .47, .58, .68]) if (t - dt < m * L && t >= m * L) fling(.75, m === .36 || m === .58 ? 1 : -1, true)
                break
            }
            case "somersault": { const q = t / L; g.sq = q < .2 ? .20 : q < .68 ? -.10 : q < .82 ? .18 : 0; g.hop = q > .16 && q < .72 ? S((q - .16) / .56 * Math.PI) * 66 : 0; to("iy", 16); to("dy", 16); to("ix", -30); to("dx", 30); to("ia", -1.3); to("da", 1.3); g.hang = q > .2 && q < .68 ? 1 : 0
                flip = facing * 360 * ease((q - .18) / .50); if (t - dt < .72 * L && t >= .72 * L && sandy) fling(.4, 0); if (q > .8) { g.iy = g.dy = -30; g.open = .6 } break }
            // Takes a breath… and blows out the sand left in its mouth
            case "sneeze": { const q = t / L; if (q < .52) { const u = ease(q / .52); g.sq -= .12 * u; g.lean -= 7 * u; g.gy = -.9 * u; g.eye = 1 - .75 * u; g.open = .55 * u; g.wide = 4; g.smile = 0; g.eyeL += 6 * u; g.eyeR += 6 * u; g.iy = g.dy = 4 }
                else if (q < .70) { g.sq = .13; g.lean += 12; g.eye = .08; g.open = 1; g.wide = 6; g.smile = 0; g.eyeL = g.eyeR = -9; g.iy = g.dy = 24; g.gy = .7 } else { g.gx = S(t * 9) * .6; g.blush = 1; g.smile = .3; g.wide = 5 }
                if (t - dt < .54 * L && t >= .54 * L) { springs.sq[1] += .6; springs.x[1] -= 60; if (sandy) fling(.7, 1) } break }
            case "bubbles": g.open = .42 + .16 * S(t * 7); g.wide = 3; g.smile = 0; g.gy = -.5 * h; g.gx = .4 * h; g.sq += -.03 * h; break
            case "scare": g.hop = t < .32 ? S(t / .32 * Math.PI) * 24 : 0; g.eyeL += 17 * h; g.eyeR += 17 * h; g.sq += -.10 * h; to("iy", -26); to("dy", -26); to("ix", -50); to("dx", 50); g.io = g.do_ = h; g.x += S(t * 50) * 1.4 * h; break
            case "laugh": { const q = Math.abs(S(t * 15)); g.y += -4 * q * h; g.sq += .06 * (q - .5) * h; g.lean += -4 * h + S(t * 7) * 3 * h; g.open = .4 + .55 * q; to("ix", -19); to("iy", 24); to("ia", -1.45); to("io", .1); g.eyeL += 3 * q * h; g.eyeR += 4 * q * h; break }
            case "celebrate": { const q = Math.abs(S(t * 7.2)); g.hop = q * 26 * h; g.sq += (q < .25 ? .12 : -.06) * h; to("ix", -46); to("dx", 46); to("iy", -38 - 5 * S(t * 21)); to("dy", -38 + 5 * S(t * 21)); to("ia", .2 + .35 * S(t * 21)); to("da", -.2 + .35 * S(t * 21)); g.io = g.do_ = (S(t * 21) > 0 ? .95 : .15) * h; g.hang = q > .4 ? h : 0; break }
            case "deny": g.gx = S(t * 19) * 1.1 * h; g.lean += S(t * 19) * 3 * h; g.tiltL += S(t * 19 - .6) * 12 * h; g.tiltR += S(t * 19 - .9) * 12 * h; break
            case "nod": g.gy = S(t * 16) * 1.1 * h; g.y += S(t * 16) * 4 * h; g.eyeL += -S(t * 16 - .5) * 5 * h; g.eyeR += -S(t * 16 - .7) * 5 * h; break
            case "stretch": { const q = S(Math.min(1, t / (L * .7)) * Math.PI); g.sq += -.15 * q; g.eyeL += 14 * q; g.eyeR += 14 * q; to("ix", -50); to("dx", 50); to("iy", -34); to("dy", -34); to("ia", .12); to("da", -.12); g.io = g.do_ = .8 * q; g.open = .5 * q; g.lean += S(t * 3) * 4 * h; break }
            case "claw": { const s = S(t * 25) > 0 ? .95 : 0; g.do_ = s * h; to("dy", 3); to("da", .2); g.gx += .6 * h; g.gy += .1 * h; g.tiltR += 3 * h; break }
            // Both claws to its chest, swaying
            case "charm": to("ix", -13); to("dx", 13); to("iy", 17); to("dy", 17); to("ia", -.5); to("da", .5); to("io", .1); to("do_", .1); g.lean += S(t * 5.4) * 8 * h; g.x += S(t * 5.4) * 4 * h; g.y -= 2.5 * Math.abs(S(t * 5.4)) * h; g.sq += .03 * S(t * 10.8) * h; break
            // Looks up, and suddenly raises a claw: got it!
            case "occur": if (t < .28) { g.gx = .4; g.gy = -.9; g.lean += 4 } else { to("dx", 46); to("dy", -40 + 3 * Math.exp(-(t - .28) * 5) * S(t * 40)); to("da", -.05); to("do_", .1); g.hop = t < .56 ? S((t - .28) / .28 * Math.PI) * 15 : 0; g.eyeL += 7 * h; g.eyeR += 7 * h; g.open = .6 * h; g.smile = .6; g.sq -= .04 * h } break
            // Kicks its legs and snaps its claws
            case "anger": { const q = Math.abs(S(t * 15)); g.y -= 5 * q * h; g.sq += .09 * (1 - q) * h; g.lean += S(t * 15) * 3 * h; to("iy", -6); to("dy", -6); to("io", S(t * 30) > 0 ? .95 : 0); to("do_", S(t * 30) > 0 ? .95 : 0); g.blush = 1; break }
            case "wink": g.lean += 7 * h; to("dx", 50); to("dy", -16); to("da", .25); to("do_", .9); g.eyeL += 3 * h; break
            case "antenna": g.tiltL += S(t * 14) * 9 * h; g.tiltR += S(t * 14 - 1.4) * 9 * h; g.eyeL += S(t * 14 + 1) * 4 * h; break
            case "breathe": { const q = S(t / L * Math.PI); g.sq += (asleep ? -.075 : -.03) * q; g.eyeL += 2 * q; g.eyeR += 2 * q; g.bub = asleep ? .25 + .75 * q : 0; break }
            case "look": g.gx = look1 * h; g.gy = look2 * h; g.tiltL += look1 * 5 * h; g.tiltR += look1 * 5 * h; g.lean += look1 * 2.4 * h; break
            case "curious": g.lean += look1 * 10 * h; g.gx = look1 * .7 * h; g[look1 > 0 ? "eyeL" : "eyeR"] += 9 * h; g[look1 > 0 ? "eyeR" : "eyeL"] -= 4 * h; g.wide = 4; break
            case "roam": { const c = t * 2 * Math.PI * 1.55; g.y += -2.6 * Math.abs(S(c)) * h; g.lean += S(c) * 4.5 * h; g.x += S(c / 2) * 3 * h; g.iy -= S(c) * 5 * h; g.dy += S(c) * 5 * h; phase += dt * 1.55 * h; break }
            case "scratch": to("ix", -47); to("iy", -31 + 3 * S(t * 24)); to("ia", -1.25 + .2 * S(t * 24)); to("io", .1); g.lean += 5 * h; g.tiltL += 6 * h; g.gx = -.4 * h; g.gy = -.6 * h; break
            case "clap": { const q = Math.abs(S(t * 11)); to("ix", -11 - 13 * q); to("dx", 11 + 13 * q); to("iy", 19); to("dy", 19); to("ia", -.35); to("da", .35); g.io = g.do_ = .1; g.sq += .04 * (1 - q) * h; g.y -= 3 * q * h; break }
            // One page: two lines and turns the leaf
            case "read": { const q = t / L; g.gx = q < .38 ? -.7 + 1.4 * q / .38 : q < .42 ? .7 - 1.4 * (q - .38) / .04 : q < .78 ? -.7 + 1.4 * (q - .42) / .36 : .4 * (1 - (q - .78) / .22); g.gy = .8; if (q > .78 && q < .92) { const k = (q - .78) / .14; g.dy = 21 - 12 * S(k * Math.PI); g.dx = 29 - 22 * k } break }
            // Something is offered to it: claws up and hopping
            case "receive": { const b = Math.abs(S(t * 8.5)); g.hop = b * 9 * h; to("ix", -40); to("dx", 40); to("iy", -34 - 4 * b); to("dy", -34 - 4 * b); g.io = g.do_ = .95; g.ia = .3; g.da = -.3; g.gy = -.8 * h; g.open = .7 * h; g.eyeL = g.eyeR = 8 * h; break }
            // Winds up and tosses the bottle into the water
            case "launch": {
                const q = t / L, e = castleSide, near = e > 0 ? "d" : "i", far = e > 0 ? "i" : "d", fly = Math.max(0, Math.min(1, (q - .46) / .36)), back = hold(q, .46, .14, .05)
                g[near + "x"] = e * (54 - 26 * back); g[near + "y"] = q < .46 ? -6 - 24 * back : -14 + 20 * ease((q - .5) / .2); g[near + "a"] = e * (q < .46 ? .1 + .7 * back : -1.1); g[near === "d" ? "do_" : "io"] = q < .46 ? .1 : .9; g[far + "x"] = -e * 52; g[far + "y"] = 2
                g.lean += e * (q < .46 ? -12 * back : 12 * (1 - ease((q - .5) / .2))); g.gx = e; g.gy = q < .46 ? -.4 : -.7 + 1.4 * fly; if (q > .84) { g.gx = 0; g.gy = 0; g.smile = .8; g.blush = 1; g.iy = g.dy = -26; g.io = g.do_ = .9 }
                const cx = springs[near + "x"][0] + springs.x[0], cy = springs[near + "y"][0] + springs.y[0]
                load = Qt.vector4d(cx + (e * 124 - cx) * fly, cy - 14 + (40 - cy + 14) * fly * fly - 92 * S(fly * Math.PI) * .8, e * (q < .46 ? -.5 * back : fly * 7.5), 6); loadMore = Qt.vector4d(ease(q / .05) * (1 - .55 * fly) * (fly >= 1 ? 0 : 1), 0, 0, 0)
                if (t - dt < .82 * L && t >= .82 * L) { fling(.7, e, true); sign("sparks") }
                break
            }
            case "tap": g.sq += .16 * h; g.eyeL -= 8 * h; g.eyeR -= 8 * h; break
            case "sprout": { const q = t / L; g.out = q < .25 ? 0 : claws; g.legs = q < .12 ? 0 : legs ? 1 : 0; if (q > .3 && q < .8) { g.iy = g.dy = -14; g.io = g.do_ = .9 } g.eyeL = g.eyeR = q < .2 ? -16 : q < .6 ? 6 : 0; break }
            case "dizziness": g.spin = 1; break
            }
            if (t >= L) { const was = act.name; if (was === "sink") buried = true; if (was === "castle") castle = Qt.vector4d(0, 0, 0, 0); if (was === "bury" || was === "fish" || was === "launch") { rod = load = loadMore = Qt.vector4d(0, 0, 0, 0); heapAt = Qt.vector4d(0, 1, 0, 0) } flip = 0; if (was === "emerge") { buried = false; if (sayLater) { const s = sayLater; sayLater = ""; Qt.callLater(() => sign(s)) } } act.name = ""; gestureMood = ""; done(was); if ((was === "emerge" || !buried) && queued) { const q = queued; queued = ""; play(q) } else if (!buried) queued = "" }
        }

        // Integrar
        const s = springs
        let moving = act.name !== "" || pace > 0 || surfing || lounging || talking || aloft || working || busyMix > .02 || tunnel !== 0 || spray.t < 1 || accent.kind !== "" || wink.running || feel === "dizzy" || feel === "thinking" || (inOther && live) || inHand === 3 || inHand === 6
        g.tiltL += s.lean[1] * -.05 - s.x[1] * .05; g.tiltR += s.lean[1] * -.06 - s.x[1] * .06; g.eyeL += -s.hop[1] * .014; g.eyeR += -s.hop[1] * .017
        const n2 = 3, d2 = dt / n2
        for (const n in g) {
            const q = s[n], goal = g[n]
            for (let i = 0; i < n2; i++) { q[1] += ((goal - q[0]) * q[2] - q[1] * q[3]) * d2; q[0] += q[1] * d2 }
            const fine = q[2] < 1 ? 1 : ["sq", "out", "legs", "gait", "hide", "hang", "spin", "surf", "par", "open", "smile", "blush", "brow", "eye", "io", "do_", "ia", "da", "gx", "gy", "bub", "bed"].includes(n) ? .004 : .06
            if (Math.abs(goal - q[0]) > fine || Math.abs(q[1]) > fine * 9) moving = true
        }
        if (s.out[0] < 0) { s.out[0] = 0; s.out[1] = Math.max(0, s.out[1]) }
        engine.quiet = !moving
        // Pixel mode runs at twelve frames per second, like old games
        frame += dt
        if (pixel && moving && frame < .083) return
        frame = 0

        const v = (a, b, c, d) => Qt.vector4d(a, b, c, d), rad = Math.PI / 180
        const hide = s.hide[0], hop = Math.max(0, s.hop[0]), out = s.out[0], air = Math.max(0, Math.min(1, Math.max(s.hang[0], hop / 14)))
        // How deep underground (0 to 1; at 0.46 the eyes peek out) and the mound
        const dq = act.name === "sink" ? act.t / act.length : -1, uq = act.name === "emerge" ? act.t / act.length : -1, pq = act.name === "peek" ? act.t / act.length : -1, EYES = .46
        let sunk = buried ? 1 : 0, mound = buried && tunnel ? .5 : 0, hole = 0
        if (dq >= 0) { sunk = EYES * (ease((dq - .15) / .10) + ease((dq - .29) / .10) + ease((dq - .43) / .11)) / 3 + (1 - EYES) * ease((dq - .80) / .10); mound = .94 * ease((dq - .05) / .13) * (1 - (tunnel ? .4 : 1) * ease((dq - .90) / .10)); hole = ease((dq - .10) / .08) * (1 - ease((dq - .86) / .06)) }
        else if (uq >= 0) { sunk = uq < .56 ? 1 - (1 - EYES) * ease((uq - .15) / .07) + .07 * ease((uq - .49) / .05) : (EYES + .07) * (1 - ease((uq - .56) / .07)); mound = .94 * ease(uq / .15) * (1 + (uq < .15 ? .22 * S(act.t * 46) : 0)) * (1 - ease((uq - .70) / .26)); hole = ease((uq - .13) / .05) * (1 - ease((uq - .64) / .10)) }
        else if (pq >= 0) { sunk = 1 - (1 - EYES) * ease((pq - .08) / .12) * (1 - ease((pq - .82) / .12)); mound = .5 + .3 * hold(act.t, act.length, .2, .2); hole = ease((pq - .06) / .08) * (1 - ease((pq - .88) / .08)) }
        const bed = Math.max(0, s.bed[0]); if (bed > .01) { sunk = Math.max(sunk, bed * .20); mound = Math.max(mound, bed * .72); hole = Math.max(hole, ease(bed * 3)) }
        // To the side: the hole where it buries or fishes
        if (act.name === "bury") { const q = act.t / act.length; mound = .94 * ease((q - .10) / .26) * (1 - ease((q - .84) / .12)) * (1 - .35 * ease((q - .62) / .18)); hole = ease((q - .16) / .10) * (1 - ease((q - .58) / .07)) }
        else if (act.name === "fish") { const q = act.t / act.length; mound = .9 * ease(q / .07) * (1 - ease((q - .88) / .10)); hole = ease((q - .03) / .06) * (1 - ease((q - .86) / .06)) }
        if (spray.wet !== (heapAt.z > .5)) heapAt = v(heapAt.x, heapAt.y, spray.wet ? 1 : 0, 0)
        const open = s.par[0] < .01 ? 0 : s.par[0], on = s.surf[0] < .02 ? 0 : Math.min(1.05, s.surf[0])
        if (open !== shade.x) shade = v(open, castleSide, 0, 0)
        const none = heap.x === 0 && grains.x === 0
        if (mound > 0 || spray.t < 1 || !none) { heap = v(mound, hole, tunnel, clock); grains = v(spray.t < 1 ? Math.max(.001, spray.t) : 0, spray.force, spray.side, spray.seed) }
        pen.sandCover = v(54, 0, 0, sunk > 0 ? 1 : 0)
        const X = s.x[0], Y = s.y[0] - hop + hide * 46 + sunk * 142
        pen.pose = v(X, Y, s.lean[0] * rad, Math.max(-.3, Math.min(.32, s.sq[0])))
        mark.x = rig.width / 2 + (X - S(s.lean[0] * rad) * 92) * pen.k; mark.y = rig.height + (Y - 50 - 55 + s.sq[0] * 60 - Math.max(0, s.eyeL[0] + s.eyeR[0]) * .3) * pen.k
        if (on || board.w) board = v(X, 54 + Y * .6, s.lean[0] * rad * .55, on)
        const eye = (x, hgt, tilt) => { const a = tilt * rad, l = 17 + hgt; return [x + S(a) * l, -12 - C(a) * l] }
        const eI = eye(-21, s.eyeL[0], s.tiltL[0] - 4), eD = eye(21, s.eyeR[0], s.tiltR[0] + 4)
        pen.eyes = v(eI[0], eI[1], eD[0], eD[1])
        const lid = Math.max(0, pen.lid) * s.eye[0]
        pen.looks = v(s.gx[0], s.gy[0], lid, feel === "rascal" ? lid * .62 : feel === "wink" ? 0 : lid)
        pen.faceSet = v(shape, s.brow[0], s.blush[0], clock * 7)
        if (glow.item) {      // where the eyes fall once the body is tilted and squashed
            const q = Math.max(-.3, Math.min(.32, s.sq[0])), a = s.lean[0] * rad, ca = C(a), sa = S(a)
            const spot = e => { const x = (e[0] + s.gx[0] * 2.4) * (1 + q), y = 50 - (50 - e[1] - s.gy[0] * 2) * (1 - q) - 40; return [(X + ca * x + sa * y - pen.area.x) * pen.k + pen.x, (40 + Y - sa * x + ca * y - pen.area.y) * pen.k + pen.y] }
            const l = spot(eI), r = spot(eD)
            glow.item.at = v(l[0], l[1], r[0], r[1]); glow.item.turn = -a; glow.item.open = lid; glow.item.beat = clock * 9
        }
        pen.mouth = v(s.smile[0], Math.max(0, s.open[0]), Math.max(1.5, s.wide[0]), -1)
        // Tucked in, the claw sits inside the body; when extended it stretches from the shoulder
        const reach = Math.min(1.08, out), claw = (x, y, a, o, side) => v(side * 30 + (x - side * 30) * reach, 12 + (y - 12) * reach, a, Math.max(0, Math.min(1.1, o)))
        pen.clawI = claw(s.ix[0], s.iy[0], s.ia[0], s.io[0], -1)
        pen.clawD = claw(s.dx[0], s.dy[0], s.da[0], s.do_[0], 1)
        pen.outside = v(Math.min(1.12, out), Math.min(1.12, out), Math.max(0, s.legs[0]), shadow && !aloft && !surfing && flip % 360 === 0 ? (1 - hide) * (1 - sunk) : 0)
        // Legs: half a step planted, moving back, and half in the air
        const stepping = Math.max(w, act.name === "dance" || act.name === "roam" ? .6 : 0), dir = pace > 0 || w > .1 ? facing : 1
        const foot = (i, side) => {
            const c = ((phase + (i % 2 ? .5 : 0) + (side > 0 ? .25 : 0)) % 1 + 1) % 1, down = c < .5, q = down ? c / .5 : (c - .5) / .5
            const sweep = (down ? 1 - 2 * q : -1 + 2 * ease(q)) * dir, up = down ? 0 : S(q * Math.PI)
            const x = side * (47 - i * 13.5), dangle = S(clock * 6 + i * 1.3 + side) * 2.6
            return [X * (1 - (1 - air) * .75) + x + sweep * 5.5 * stepping - side * 5 * air + dangle * air, 48.5 - up * 6.5 * stepping + (Y - sunk * 142 + 3 + dangle * .5) * air + hide * 30 + sunk * 142]
        }
        const F = [0, 1, 2].map(i => foot(i, -1)).concat([0, 1, 2].map(i => foot(i, 1)))
        pen.feet1 = v(F[0][0], F[0][1], F[1][0], F[1][1]); pen.feet2 = v(F[2][0], F[2][1], F[3][0], F[3][1]); pen.feet3 = v(F[4][0], F[4][1], F[5][0], F[5][1])
        const dress = kindsNow
        pen.carries = v(dress[0], dress[1], dress[2], dress[3])
        pen.hand = v(inHand && !carrying && !surfing && (inHand !== 1 || out > .5) ? inHand : 0, inOther, -s.lean[0] * rad - s.lean[1] * .003 + (s.da[0] - .1) * (inHand === 4 ? 0 : .5), -s.lean[0] * rad + s.x[1] * .004)
        pen.raises = v(act.name === "read" && inHand === 9 ? ease((act.t / act.length - .80) / .14) : 0, 0, asleep && !hidden ? Math.max(0, s.bub[0]) : 0, clock)
    }
    readonly property var kindsNow: [on("head"), on("eyes"), on("neck"), on("ears")]
    onKindsNowChanged: wake()
    Component.onCompleted: { shape = wanted; springs.hide[0] = hidden ? 1 : 0; springs.out[0] = claws; springs.legs[0] = legs ? 1 : 0; step(.001); engine.quiet = false }

    property real flip: 0                    // spins all the way around, in degrees
    property real castleFade: 1
    readonly property bool sand: heap.x > 0 || grains.x > 0 || castle.x > 0
    Loader { active: rig.sand && !rig.bare; opacity: rig.castle.x > 0 ? rig.castleFade : 1; sourceComponent: Sand { host: rig; k: pen.k } }
    Loader { active: rig.things && !rig.bare; sourceComponent: Prop { host: rig; k: pen.k } }
    ShaderEffect {
        id: pen
        visible: !rig.bare
        transform: Rotation { origin.x: -pen.area.x * pen.k; origin.y: (12 + pen.pose.y - pen.area.y) * pen.k; angle: rig.flip }
        // Visible area around the body: room to jump, the umbrella, and raised claws
        readonly property real k: rig.size / 100
        readonly property rect area: Qt.rect(-100, -150, 200, 212)
        x: Math.round(rig.width / 2 + area.x * k); y: Math.round(rig.height + (area.y - 50) * k)
        width: Math.round(area.width * k); height: Math.round(area.height * k)
        // With something worn, render at 2× and downscale: fringes and glints are thinner than a pixel
        readonly property bool fine: !rig.pixel && rig.size <= 220 && (rig.inHand > 0 || rig.inOther > 0 || rig.kindsNow.some(x => x > 0))
        layer.enabled: fine; layer.smooth: true; layer.textureSize: Qt.size(Math.ceil(width * 2 * stride2), Math.ceil(height * 2 * stride2))
        readonly property real stride2: Screen.devicePixelRatio || 1
        property real lid: 1
        property real stride: area.width / Math.max(1, width) / stride2 / (fine ? 2 : 1)
        property real grid: rig.pixel ? Math.max(1, Math.round(rig.size / 34)) * area.width / Math.max(1, width) : 0
        property real shineOn: rig.shine
        property vector4d zone: Qt.vector4d(area.x, area.y, width / k, height / k)
        property vector4d color: Qt.vector4d(rig.skin.r, rig.skin.g, rig.skin.b, 1)
        property vector4d ink: Qt.vector4d(.13, .07, .10, 1)
        property vector4d pose
        property vector4d eyes
        property vector4d looks
        property vector4d faceSet
        property vector4d mouth
        property vector4d clawI
        property vector4d clawD
        property vector4d outside
        property vector4d feet1
        property vector4d feet2
        property vector4d feet3
        property vector4d carries
        property vector4d hand
        property vector4d raises
        property vector4d sandCover
        vertexShader: "crab.vert.qsb"
        fragmentShader: "crab.frag.qsb"
    }
    Loader { id: glow; active: rig.shape > 4.5 && !rig.bare; onLoaded: rig.wake(); sourceComponent: Shine { host: rig; k: pen.k } }
    Loader { active: rig.loadMore.x > 0 && !rig.bare; sourceComponent: Prop { host: rig; k: pen.k; front: true } }
    Loader { active: rig.sand && !rig.bare; sourceComponent: Sand { host: rig; k: pen.k; front: true } }
    // Small, in the bar, the symbol is slightly larger so it reads well
    Symbol { id: mark; k: pen.k * (rig.size < 40 ? 1.12 : 1); tone: rig.skin; pixel: rig.pixel; still: rig.still; visible: rig.live && rig.visible && !rig.ownSigns }
}

// Nako, the mascot: what it does, says, and when. It does not draw anything; its body is in MascotSlot.qml and its lines in Phrases.qml.
// Lives in the bar. If the bar can grow (Nakar.Nako/Scene) it speaks from there; otherwise (Nakar.Nako/Nest), it drops to the desktop, where it also walks around.
// Everything works offline. It never touches files or closes anything on its own: requests go through `nakar.orders`.
import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Wayland
import Nakar.Nako
import Nakar.Parts

Scope {
    id: root
    required property var nakar

    // ── preferences (`nakar settings mascot`) and theme settings ──
    property var saved: ({})
    readonly property var cfg: {
        const d = {enabled: true, name: "Nako", look: "theme", size: "middle", color: "theme", talk: "normal", outings: "clear", tricks: true, dress: true, sounds: true, late: true, away: true, birthday: ""} // untranslated
        const s = saved && typeof saved === "object" ? saved : {}
        const out = {}
        for (const k in d) out[k] = typeof s[k] === typeof d[k] ? s[k] : d[k]
        if (out.name === d.name && root.called_) out.name = root.called_
        out.notify = Object.assign({battery: true, disk: true, network: true, devices: true, downloads: true, updates: true, music: true, weather: true, github: false}, s.notify)
        out.agent = Object.assign({kind: "", command: "", ask: true}, s.agent)     // kind: claude, codex, other
        out.breaks = Object.assign({on: false, minutes: 50}, s.breaks)
        out.focus = Object.assign({minutes: 25, rest: 5}, s.focus)
        out.chirp = Object.assign({on: true, style: "drop", pitch: 1, volume: .6}, s.chirp)      // how it sounds when speaking
        out.voice = Object.assign({talk: "never", wake: false, id: "", pitch: 1.25, speed: 1, mic: ""}, s.voice)     // talk: never, voice (when spoken to), always
        out.voice.service = Object.assign({kind: "", url: "", voice: "", model: ""}, s.voice?.service)
        return out
    }
    readonly property var own: nakar.theme.data.mascot ?? ({})      // {look, color, phrases: {moment: ["…"]}}
    // While the installer is open he is in there, asking the questions: there is only one of him
    readonly property bool enabled: cfg.enabled && !nakar.theme.entry && !nakar.windows.openIds.includes("org.nakar.installer")
    // A figure drawn by the theme, while the person keeps the look of the theme: {view, figures: [{id, name}]}. The one chosen is kept by the theme
    readonly property bool drawn: !!own.view && !!nakar.theme.source && (typeof saved?.look !== "string" || saved.look === "theme")
    readonly property string view: drawn ? nakar.theme.asset(own.view) + "?" + nakar.theme.revision : ""
    readonly property var figures: drawn ? (own.figures ?? []).map(f => ({id: f.id, name: nakar.theme.text(f.name)})) : []
    readonly property string figure: (figures.find(f => f.id === nakar.theme.kept.figure) ?? figures[0])?.id ?? ""
    function setFigure(id) { if (!figures.some(f => f.id === id)) return false; nakar.theme.keep("figure", id); return true }
    readonly property string called_: figures.find(f => f.id === figure)?.name ?? ""       // its name, if the person gave it none
    // Changes something the person decides (Settings › Mascot), for a theme with its own page for it: prefer({outings: "never"})
    property var wished: null
    function prefer(more) { wished = Object.assign({}, wished, more); if (!wish.running) wish.running = true }
    Process {
        id: wish
        command: [root.nakar.bin, "settings", "mascot", "apply"]; stdinEnabled: true
        onStarted: { write(JSON.stringify(root.wished) + "\n"); root.wished = null; stdinEnabled = false }
        onExited: { stdinEnabled = true; if (root.wished) running = true }
    }
    readonly property string look: cfg.look === "theme" ? own.look ?? "soft" : cfg.look
    property string colorNow: ""             // the one it put on today on a whim
    readonly property string color: colorNow || (cfg.color !== "theme" ? cfg.color : own.color ?? "theme")
    readonly property color tone: Colors.tone(color, nakar.theme.colors.accent)
    readonly property real shine: Colors.shine(tone)
    readonly property int size: ({small: 46, middle: 58, big: 76})[cfg.size] ?? 58
    readonly property int level: ["quiet", "little", "normal", "much"].indexOf(cfg.talk)
    readonly property alias errands: errands
    readonly property alias focus: focus
    readonly property alias bottles: bottles
    readonly property alias treasures: treasures
    Errands { id: errands; nakar: root.nakar; brain: root }
    Focus { id: focus; nakar: root.nakar; brain: root }
    Bottles { id: bottles; nakar: root.nakar; brain: root }
    Treasures { id: treasures; nakar: root.nakar; brain: root }
    readonly property bool working: agent.busy || errands.busy       // types nonstop
    readonly property bool still: nakar.quality === "light" || !nakar.prefs.animations

    // ── where it is and how ──
    property var body: null                  // MascotSlot, while it is outside
    property Item nest: null                 // its spot in the bar, if the theme provides one
    property bool out: false
    property bool hosted: false              // out of its corner, but still inside the bar
    property string arrival: "umbrella"      // umbrella, fast, side, sand
    property bool sandy: false               // burrowed into the sand to return: pops back out in the bar
    property bool called: false              // called by the user: may stay on top of windows
    property bool asleep: false
    property string mood: "normal"
    property string prop_: ""                // what it holds in its claw for what it is doing
    property var worn: []                    // what it was asked to wear
    property double touched: 0
    property double since: 0
    readonly property bool touring: nakar.tour.active        // giving the tour: not in the bar
    readonly property bool blocked: nakar.notices.anyFullscreen || touring
    readonly property var today: nakar.clock.date
    readonly property string day: Qt.formatDate(today, "MM-dd")
    readonly property bool christmas: day >= "12-01" || day <= "01-06"
    readonly property var wear: {
        const out = prop_ ? [prop_] : focus.on ? ["book", "glasses_read"] : []
        out.push(...worn)
        if (nakar.system.media.playing && cfg.notify.music) out.push("headphones")
        if (cfg.dress) { if (christmas) out.push("christmas_hat"); else if (day >= "10-25" && day <= "10-31") out.push("pumpkin"); if (cfg.birthday && day === cfg.birthday) out.push("globe"); out.push(...weatherwear) }
        return out
    }
    // Based on the local weather. The big claw is for whatever it is currently doing
    readonly property var weatherwear: {
        const s = nakar.sky, out = []
        if (!s.present) return out
        if ((s.wet || s.now.sky === "snow") && !prop_) out.push("umbrella")
        if (s.celsius <= 8) { out.push("scarf"); if (!christmas) out.push("wool_hat") }
        else if (s.celsius >= 26 && !s.now.night && ["clear", "lights"].includes(s.now.sky)) out.push("sun_glasses")
        return out
    }
    // Floor is visible: no window covers the bottom area
    readonly property bool clear: {
        const d = nakar.desktops.current
        return !nakar.windows.list.some(w => {
            if (w.minimized || !(w.allDesktops || !d || !(w.desktops && w.desktops.length) || w.desktops.includes(d))) return false
            const g = w.geometry, s = w.screenGeometry
            return !g || !s || !s.height || g.y + g.height > s.y + s.height - 300
        })
    }

    // ── hablar ──
    property var speech: null                // {n, text, buttons: [{id, text, main}], keep}
    property bool field: false               // with space to type to it
    property var answerTo: null              // who handles the clicked button
    property int _n: 0
    property var recent: []
    property var heard: []                   // what was said and answered, to review with the arrow keys
    function line(moment, ...args) {
        const mine = own.phrases?.[moment], list = (mine ? mine.map(t => nakar.theme.text(t)) : phrases.lines[moment]) || []
        const fresh = list.filter(t => !recent.includes(t)), text = pick(fresh.length ? fresh : list) ?? ""
        recent = [text].concat(recent).slice(0, 24)
        meant = signs[moment] ?? ""
        return args.reduce((t, a) => String(t).replace(/%\d/, a), text)
    }
    // The symbol matching each moment: clear at a glance whether it is good news, a warning, a question, or affection
    readonly property var signs: ({presentation: "sparks", days: "sparks", turn: "heart", petting: "heart", hit: "anger", thanks: "heart", sorry: "done", affection: "heart", ugly: "cloud", cute: "heart", ok: "sparks", slack: "drop",
        help: "idea", nose: "question", nooigo: "question", sleep: "zzz", awaken: "exclaim", color: "sparks", worn: "sparks", tired: "drop", lowBattery: "drop", batteryEnd: "exclaim", fullBattery: "done", disk: "drop", offline: "cloud",
        withNetwork: "sparks", willrain: "exclaim", willsnow: "exclaim", headphones: "note", gadget: "done", lowGadget: "drop", usb: "exclaim", download: "done", version: "idea", update: "sparks", updateImportant: "exclaim", updating: "done", updateFailed: "drop", updated: "sparks", music: "note", rest: "idea", afternoon: "zzz", christmas: "sparks",
        christmaseve: "sparks", guessed: "sparks", more: "no", minus: "no", number: "idea", pptWon: "sparks", pptLose: "drop", pptEqual: "dots", fright: "exclaim", found: "exclaim", exhausted: "sparks", tracks: "question", waveComes: "exclaim", wavePasses: "", calm: "", spy: "", buried: "done", beach: "", noticeFishing: "", messy: "question", castle: "", sneeze: "", call: ""})
    property string meant: ""                // the one for the last picked line, until it is spoken
    function pick(list) { return list[Math.floor(Math.random() * list.length)] }
    function say(text, more) {
        if (!text && !more?.buttons) return
        const m = more ?? {}, aloud = cfg.voice.talk === "always" && !nakar.notices.quiet || cfg.voice.talk === "voice" && byVoice
        aloudNow = aloud && !voice.listening && voice.speak(Emphasis.parse(text).plain, byVoice && m.asks === true)
        const e = Emphasis.parse(text), sign = m.sign ?? meant
        meant = ""; if (sign) Qt.callLater(() => root.body?.sign(sign))
        speech = {n: ++_n, text: e.plain, marks: e.marks, buttons: m.buttons ?? [], keep: m.keep === true || !m.lasts && (m.buttons ?? []).length > 0}
        answerTo = m.then ?? null
        if (byVoice && m.asks === true && !aloudNow) { turn.interval = Rhythm.times(speech.text).pop() + 350; turn.restart() } else turn.stop()
        hush.interval = m.lasts ?? 2600 + text.length * 60        // `lasts`: it leaves on its own even with buttons
        if (speech.keep) hush.stop(); else hush.restart()
    }
    // Asked the user a question: once they finish typing it, goes back to listening
    Timer { id: turn; onTriggered: if (root.byVoice && root.speech && root.voice.canHear) root.voice.listen() }
    // Plays while typing (Charla notifies when it starts). `cue`: the little sounds for what it does
    property bool aloudNow: false            // voice is reading it aloud: do not overlap
    function utter(text) { if (!cfg.chirp.on || aloudNow || nakar.notices.quiet || voice.listening) return; soon.stop(); if (!Sound.busy) chirp.say(text) }
    function unutter() { chirp.hush() }
    function taste(text, style) { chirp.say(text, style) }      // for choosing how it sounds
    // one sound at a time: if a notification just played, stay quiet; and if it is going to speak on arrival, speaking is enough
    function cue(name) {
        if (!cfg.sounds || nakar.notices.quiet || Sound.busy) return
        if (["sinks", "sprouts", "wave"].includes(name)) return Sound.play("nako-" + name)
        soon.name = name; soon.restart()
    }
    Timer { id: soon; property string name; interval: 60; onTriggered: Sound.play("nako-" + name) }
    Speech { id: chirp; bin: root.nakar.bin; style: root.cfg.chirp.style; pitch: root.cfg.chirp.pitch; volume: root.cfg.chirp.volume * Sound.level }
    // Busy with the user: spontaneous remarks wait
    readonly property bool occupied: field || voice.listening || (speech?.buttons.length ?? 0) > 0
    function quietDown() {
        chirp.hush(); voice.hush(); voice.stop(); byVoice = false
         speech = null; field = false; answerTo = null; hush.stop(); life.wait(7000)
    }
    // The person called it and it waits for an answer. Going on with something else closes the conversation; what it says on its own leaves by itself
    readonly property bool attended: out && (field || called && answerTo !== null && (speech?.buttons.length ?? 0) > 0)
    function leftAlone() { if (attended && !voice.listening) quietDown() }
    property bool held: false                // the pointer is on the balloon: it does not leave while it is being read
    Timer { id: hush; onTriggered: { if (voice.speaking || voice.listening || root.held) return restart(); if (root.field) root.speech = null; else root.quietDown() } }
    function press(id) {
        const f = answerTo
        touch(); speech = null; answerTo = null
        if (f) f(id)
    }

    // ── coming and going ──
    function touch() { touched = Date.now(); asleep = false; if (mood === "asleep") mood = "normal" }
    readonly property bool roomy: nest?.stage === true && nest.ready && nakar.panel === ""
    // `far`: to the desktop, even if the bar has room
    function come(how, far) {
        if (!enabled || blocked) return false
        if (out) { body?.stay(); return true }
        hosted = !far && roomy
        arrival = still ? "side" : how ?? "umbrella"; lounging = false; behind = ""
        asleep = false; mood = "normal"; since = Date.now(); out = true
        return true
    }
    function home() {
        if (!out) return
        chirp.hush(); voice.hush(); voice.stop(); byVoice = false
        if (called) cue("enters")
        speech = null; field = false; called = false; prop_ = ""; asleep = false; mood = "normal"; game = null
        if (body) body.leave(() => { out = false }); else out = false
    }
    // Things that only work on the floor: leaves the bar and does it as soon as it lands
    property var errand: null
    function outside(f, how) {
        if (standing) return f ? f(body) : undefined
        errand = f ?? null
        if (out && hosted) { arrival = still ? "side" : how ?? "sand"; hosted = false } else if (!come(how ?? "sand", true)) { errand = null; return }
        since = Date.now()
    }
    readonly property bool standing: out && !hosted && (body?.landed ?? false)
    onStandingChanged: if (standing && errand) { const f = errand; errand = null; Qt.callLater(() => { if (root.standing) f(root.body) }) }
    onRoomyChanged: if (!roomy && hosted && out) { quietDown(); out = false }       // a panel opened in its spot
    // After saying what it had to say, goes back to its corner
    Timer { interval: 260; running: root.out && root.hosted && !root.due && !root.occupied && !root.speech && !root.game && root.mood === "normal" && !(root.body?.busy ?? false); onTriggered: root.home() }

    // The user calls it: comes down and asks, with space to type
    function summon(text) {
        if (!enabled) return
        if (out && field && !text) { quietDown(); return }
        touch(); called = true
        if (!out) cue("leaves")
        if (!come("quick")) return
        field = true
        if (text) ask(text); else say(line("call"))
        body?.focusField()
    }
    onBlockedChanged: if (blocked && out) { quietDown(); out = false }
    onEnabledChanged: if (!enabled) { quietDown(); out = false }
    // In the way: came out on its own and there is a window where it stands. Finishes the line and leaves
    readonly property bool inTheWay: out && !hosted && !clear && !called && !speech && cfg.outings !== "always"
    onInTheWayChanged: if (inTheWay) leaving.restart(); else leaving.stop()
    Timer { id: leaving; interval: 1400; onTriggered: root.home() }

    // ── what is asked of it ──
    function ask(text) {
        const t = String(text || "").trim()
        if (!t) return
        touch(); heard = [t].concat(heard.filter(x => x !== t)).slice(0, 30)
        if (game && play(t)) return
        // You can also answer its questions by voice
        if (answerTo && speech?.buttons.length) {
            const has = id => speech.buttons.some(b => b.id === id)
            if (/^(s[ií]|vale|claro|dale|ok|okay|yes|yeah|sure)[.!, ]*$/i.test(t) && has("yes")) return press("yes")     // untranslated
            if (/^(no|nop|nope|ahora no|not now)[.!, ]*$/i.test(t) && has("no")) return press("no")
        }
        mood = "thinking"
        nakar.orders.ask(t, r => {
            mood = "normal"
            last = r
            if (r.nako) return trick(r.nako, r.thing)
            if (r.call) return say(line("call"))
            if (r.nothing && agent.connected) return agent.consult(t)
            if (r.nothing) { body?.act("curious"); return say(line("nose")) }
            if (r.gesture) body?.act(r.gesture); else if (r.ok && r.text) body?.act("nod")
            if (r.sad || !r.ok) { mood = "sad"; calm.restart() } else if (!r.confirms && !r.question && !r.gesture && r.text) meant = "done"
            if (r.confirms) return say(r.text, {asks: true, buttons: [{id: "yes", text: qsTr("Yes"), main: true}, {id: "no", text: qsTr("No")}], then: id => root.ask(id)}) // untranslated
            if (r.actions?.length) return answer(r)
            if (r.text) say(r.text, {keep: r.question === true, asks: r.question === true}); else quietDown()
        })
    }
    // What `orders` replies with buttons: {text, acciones: [{text, run}]}; without `run`, closes
    function answer(r) {
        if (!r.actions?.length) return offer(r.text, [], null)
        offer(r.text, r.actions.map((a, i) => ({id: String(i), text: a.text, main: i === 0})), id => { const a = r.actions[Number(id)]; if (a?.run) a.run(); else root.quietDown() })
    }
    function soothe() { calm.restart() }
    property var last: null
    Timer { id: calm; interval: 4200; onTriggered: if (!root.asleep) root.mood = "normal" }

    // ── hablarle ──
    property bool byVoice: false             // spoken to: replies aloud
    readonly property alias voice: voice
    Voice {
        id: voice
        nakar: root.nakar; brain: root
        onSaid: text => {
            root.byVoice = true
            // With a movie or game fullscreen it does not come out: does what was asked and answers aloud
            if (root.blocked) return root.nakar.orders.ask(text, r => { if (r.text && root.cfg.voice.talk !== "never") voice.speak(r.text, r.confirms || r.question) })
            if (!root.out || !root.field) { root.called = true; root.touch(); if (!root.come("quick")) return; root.field = true }
            root.ask(text)
        }
        onNothing: if (root.out) root.say(root.line("nooigo"))
        onCalled: { root.byVoice = true; if (!root.blocked) { root.called = true; root.touch(); root.come("quick") } }
        onListeningChanged: if (listening) { Sound.play("nako1"); if (!root.blocked && root.come("quick")) { root.touch(); root.called = root.field = true; root.speech = null; root.mood = "normal" } }
        onFailed: why => { if (!root.blocked && root.come("quick")) root.say(why) }
    }
    // The talk key: listens for one phrase; if already listening, finishes it
    function listen() {
        if (!enabled) return
        if (voice.canHear && nakar.system.sound.micMuted) return propose(qsTr("The microphone is muted"), qsTr("Turn it on"), () => { nakar.system.sound.toggleMic(); listen() })
        if (voice.canHear) { byVoice = true; return voice.listen() }
        if (voice.getting) return propose(qsTr("I'm downloading my ears: %1%").arg(voice.done))
        propose(qsTr("To hear you I need to download my ears. It's %1 MB, just once, and then it works offline.").arg(Math.round((voice.state?.ear.bytes ?? 0) / 1e6)), qsTr("Download"), fetchEar)
    }
    function propose(text, button, run) { offer(text, button ? [{id: "yes", text: button, main: true}, {id: "no", text: qsTr("Not now")}] : [], id => { if (id === "yes") run(); else quietDown() }) } // untranslated: ids
    function fetchEar() {
        const which = Qt.locale().name.startsWith("es") ? "es-clara" : "en-kristin"
        const ready = (ok, why) => {
            if (!ok) return propose(why, qsTr("Retry"), fetchEar)
            if (!voice.canTalk && !(voice.state?.voices.find(v => v.id === which)?.ready)) voice.get(which, () => propose(qsTr("I can hear you now! Press Meta+H and talk to me")))
            else propose(qsTr("I can hear you now! Press Meta+H and talk to me"))
        }
        voice.get("ear", ready); propose(qsTr("On it. I'll tell you when it's ready"))
    }

    // ── its agent and PRs, if the user connects them ──
    readonly property alias agent: agent
    Agent { id: agent; nakar: root.nakar; brain: root }
    // Comes to report something the user already asked for
    function offer(text, buttons, then) {
        touch(); called = true
        if (!come("quick")) return false
        const go = () => root.say(text, {buttons: buttons, then: then})
        if (body?.landed) go(); else after(900, go)
        return true
    }
    // What must be said even if it cannot come out: sent as a notification instead
    function announce(text, buttons, then) {
        const b = buttons ?? []
        if (enabled && offer(text, b, then ?? (() => root.quietDown()))) return
        nakar.notices.raise({id: "nako-" + Date.now(), app: cfg.name, appId: "org.nakar.nako", icon: "org.nakar.nako", title: cfg.name, body: text, urgent: false, actions: b.map(x => ({id: x.id, text: x.text}))}, key => { if (then && b.some(x => x.id === key)) then(key) })
    }
    function think(text) { touch(); say(text, {keep: true}); mood = "thinking"; if (!prop_) prop_ = "magnifier" }
    function thought(well) { if (prop_ === "magnifier") prop_ = ""; mood = well ? "normal" : "sad"; if (!well) calm.restart() }

    // ── just its own ──
    function trick(what, thing) {
        const b = body
        switch (what) {
        case "dance": b?.act("dance"); b?.sign("note"); return say(line("music"))
        case "skip": return b?.act("skip")
        case "greet": case "hello": b?.act("greet"); return say(hello())
        case "days": case "afternoons": b?.act("greet"); return say(line(what))
        case "nights": b?.act("greet"); say(line("sleep")); return after(3200, () => root.home())
        case "sleep": say(line("sleep")); return after(2600, () => { root.quietDown(); root.sleep() })
        case "awaken": touch(); b?.act("stretch"); return say(line("awaken"))
        case "come": b?.toCenter(); return say(line("call"))
        case "hide": case "goodbye": say(line("goodbye")); b?.act("greet"); return after(1900, () => root.home())
        case "wander": quietDown(); return b?.wander()
        case "color": { colorNow = Colors.ids[(Colors.ids.indexOf(color) + 1) % Colors.ids.length]; b?.act("skip"); return say(line("color")) }
        case "wear": { const id = thing === "glasses" ? "sun_glasses" : thing; worn = worn.includes(id) ? worn.filter(w => w !== id) : worn.concat([id]); b?.act("celebrate"); return say(line("worn")) }
        case "joke": return joke()
        case "wave": return wave()
        case "fish": quietDown(); return outside(() => root.fish())
        case "beach": quietDown(); return outside(() => root.lounge())
        case "castle": quietDown(); return outside(() => root.prank("castle"))
        case "coin": { const heads = Math.random() < .5; b?.act("skip"); return say(line(heads ? "face" : "cross")) }
        case "given": b?.act("skip"); return say(line("given", 1 + Math.floor(Math.random() * 6)))
        case "play": return games()
        case "love-you": b?.act("charm"); return say(line("affection"))
        case "thanks": b?.act("wink"); return say(line("thanks"))
        case "sorry": b?.act("nod"); return say(line("sorry"))
        case "cute": b?.act("charm"); return say(line("cute"))
        case "ugly": mood = "sad"; calm.restart(); return say(line("ugly"))
        case "who": b?.act("greet"); return say(line("who", cfg.name))
        case "how-are-you": { const e = nakar.system.battery; return say(line(e.present && !e.charging && e.level < .3 ? "slack" : "ok")) }
        case "help": b?.act("occur"); return say(line("help"))
        case "github": return agent.summary()
        case "review": return agent.choose()
        }
    }
    function hello() { const h = new Date().getHours(); return line(h < 5 ? "nights" : h < 12 ? "days" : h < 19 ? "afternoons" : "nights") }
    function joke() {
        const [q, a] = line("joke").split("|")
        say(q, {keep: true})
        const n = _n
        after(2400 + q.length * 45, () => { if (root._n !== n) return; root.body?.act("laugh"); root.say(a) })
    }
    function sleep() { if (!out) return; lounging = false; prop_ = ""; asleep = true; mood = "asleep" }
    // Something for a little later, if it is still out by then
    property int due: 0
    function after0(ms, f) { const t = delay.createObject(root, {interval: ms}); t.triggered.connect(() => { f(); t.destroy() }); t.start() }      // no matter what
    function after(ms, f) { const t = delay.createObject(root, {interval: ms}); due++; t.triggered.connect(() => { if (root.out) f(); root.due--; t.destroy() }); t.start() }
    Component { id: delay; Timer {} }

    // ── with the mouse ──
    function tapped() {
        if (game?.kind === "hideout") return found(true)
        if (asleep) { touch(); body?.act("stretch"); return say(line("awaken")) }
        if (field) return quietDown()
        touch(); called = true; field = true
        body?.act(pick(["greet", "nod", "claw"]))
        say(line(Math.random() < .5 ? "tap" : "call"))
        body?.focusField()
    }
    // Repeated taps: gets annoyed on the fourth and dizzy on the seventh
    property var pokes: []
    function poked() {
        const now = Date.now()
        if (mood === "dizzy") return
        if (asleep) return tapped()
        touch(); called = true
        pokes = pokes.filter(t => now - t < 3500).concat([now])
        if (pokes.length >= 7) { pokes = []; mood = "dizzy"; calm.restart(); cue("dizziness"); return say(line("dizziness")) }
        if (pokes.length === 4) { mood = "angry"; calm.restart(); body?.act("anger"); cue("fright"); return say(line("hit")) }
        if (pokes.length < 4) { body?.act("tap"); cue("tap") }
    }
    function petted() { touch(); body?.act(Math.random() < .5 ? "charm" : "laugh"); body?.sign("heart"); cue("laughter"); if (!speech && Math.random() < .6) say(line("petting")) }
    function menu() {
        touch(); called = true
        say(qsTr("What shall we do?"), {buttons: [{id: "speak", text: qsTr("Ask you something"), main: true}, {id: "focus", text: focus.on ? qsTr("Stop studying") : qsTr("Focus")}, {id: "letter", text: bottles.unread.length ? qsTr("Read the bottle") : qsTr("Write a letter")},
            {id: "nook", text: qsTr("Its beach")}, {id: "play", text: qsTr("Gaming")}, {id: "house", text: qsTr("Go home")}, {id: "settings", text: qsTr("Settings")}], then: id => {
            if (id === "speak") { root.field = true; root.say(root.line("call")); root.body?.focusField() }
            else if (id === "play") root.games()
            else if (id === "focus") root.say(focus.on ? focus.stop() : focus.start(0))
            else if (id === "letter") { root.quietDown(); if (bottles.unread.length) bottles.open(); else bottles.write("", "") }
            else if (id === "nook") { root.quietDown(); root.nakar.show("nook", "beach") }
            else if (id === "house") root.trick("goodbye")
            else { root.nakar.launch("settings", "mascot"); root.quietDown() }
        }})
    }

    // ── juegos ──
    property var game: null
    function games() {
        called = true
        say(line("playTime"), {buttons: [{id: "ppt", text: qsTr("Rock, paper, scissors"), main: true}, {id: "number", text: qsTr("Guess the number")}, {id: "hideout", text: qsTr("Hide and seek")}], then: id => {
            if (id === "ppt") root.hands()
            else if (id === "number") { root.game = {kind: "number", n: 1 + Math.floor(Math.random() * 50), tries: 0}; root.field = true; root.say(root.line("number"), {keep: true}); root.body?.focusField() }
            else root.hide()
        }})
    }
    function hands() {
        const names = [qsTr("Rock", "game"), qsTr("Paper"), qsTr("Scissors")]
        say(line("ppt"), {buttons: names.map((t, i) => ({id: String(i), text: t})), then: id => {
            const you = Number(id), me = Math.random() < .6 ? 2 : Math.floor(Math.random() * 2)      // it has claws: almost always picks scissors
            const r = (me - you + 3) % 3
            root.body?.act(r === 1 ? "celebrate" : r === 2 ? "deny" : "claw")
            root.say(root.line(r === 1 ? "pptWon" : r === 2 ? "pptLose" : "pptEqual", names[me]), {buttons: [{id: "other", text: qsTr("Again"), main: true}, {id: "end", text: qsTr("That's enough")}], then: k => k === "other" ? root.hands() : root.quietDown()})
        }})
    }
    // Returns whether what was said belonged to the game
    function play(text) {
        const n = parseInt(text, 10)
        if (game.kind !== "number" || !(n >= 0)) { game = null; return false }
        game.tries++
        if (n === game.n) { body?.act("celebrate"); say(line("guessed", n, game.tries)); game = null } else { body?.act("deny"); say(line(n < game.n ? "more" : "minus"), {keep: true}) }
        return true
    }
    function hide() {
        say(line("hideout")); called = true
        after(2600, () => { root.quietDown(); root.game = {kind: "hideout", at: Date.now()}; root.body?.peek() })
        after(40000, () => { if (root.game?.kind === "hideout") root.found(false) })
    }
    function found(you) { game = null; touch(); body?.back(); body?.act(you ? "scare" : "celebrate"); after(500, () => root.say(root.line(you ? "found" : "exhausted"))) }

    // ── mischief and walks ──
    readonly property var pranks: ({
        holidays: () => { root.prop_ = "suitcase"; root.say(root.line("holidays")); root.after(2600, () => { root.quietDown(); root.body?.trip(() => { root.prop_ = ""; root.worn = root.worn.concat(["sun_glasses"]); root.say(root.line("back")); root.after(20000, () => { root.worn = root.worn.filter(w => w !== "sun_glasses") }) }) }) },
        tracks: () => { root.prop_ = "magnifier"; root.body?.wander(() => { root.body?.act("look"); root.say(root.line("tracks")); root.after(5000, () => { root.prop_ = "" }) }) },
        coffee: () => { root.prop_ = "coffee_mug"; root.say(root.line("coffee")); root.after(14000, () => { root.prop_ = "" }) },
        start: () => { root.prop_ = "control"; root.body?.act("claw"); root.say(root.line("start")); root.after(12000, () => { root.prop_ = "" }) },
        globe: () => root.body?.floatAbout(),
        wave: () => root.wave(),
        spy: () => root.lookOver(),
        fishing: () => root.fish(),
        beach: () => root.lounge(),
        castle: () => { root.after(root.body?.act("castle") || 6100, () => root.say(root.line("castle"))) },
        treasure: () => root.body?.treasure(() => root.after(1500, () => root.say(treasures.found()))),
        sneeze: () => { root.body?.act("sneeze"); root.after(1250, () => root.say(root.line("sneeze"))) },
        fright: () => { root.body?.peek(); root.after(5200, () => { root.body?.back(); root.body?.act("scare"); root.say(root.line("fright")) }) }
    })
    function prank(name) { const k = name || pick(Object.keys(pranks).filter(p => !(own.without ?? []).includes(p))); if (k === "wave" && !name && (!clear || Date.now() - lastWave < 40 * 60000)) return; if (out && pranks[k]) { lounging = false; pranks[k]() } }

    // ── what a friend asks it to do ── (`nakar desktop social play`). It comes out, says who sends it and does it. False: it can't now, and it is told in a notification
    readonly property var gestures: ({
        greet: {text: name => qsTr("%1 says hello").arg(name), act: "greet"},
        heart: {text: name => qsTr("%1 sends you a hug").arg(name), act: "charm", sign: "heart"},
        party: {text: name => qsTr("%1 is celebrating with you").arg(name), act: "celebrate"},
        trick: {text: name => qsTr("%1 sends you this. Watch!").arg(name), trick: true}
    })
    function friend(said) {
        let o; try { o = JSON.parse(said) } catch (e) { return false }
        const g = gestures[o?.gesture]
        if (!g || !o.name || !enabled || blocked || nakar.notices.quiet || occupied || game) return false
        touch(); quietDown()
        outside(b => {
            root.say(g.text(String(o.name).slice(0, 40)), {sign: g.sign})
            if (!g.trick) b.act(g.act)
            else root.after(1700, () => { if (!root.occupied) (root.own.without ?? []).includes("castle") ? root.body?.act("celebrate") : root.prank("castle") })
        })
        return true
    }

    // ── the wave ──
    property var sea: null                   // SeaSlot, while passing
    property int seaway: 0                   // direction: 1 right, -1 left; 0, none
    property double lastWave: 0
    readonly property bool swept: seaway !== 0
    // `then`: what it does after stepping off the board, instead of commenting. Returns whether it is coming
    function wave(then) {
        if (!enabled || blocked || swept) return false
        if (still) { say(line("calm")); return false }
        lounging = false; quietDown()
        outside(b => {
            const dir = b.px < b.width / 2 ? 1 : -1
            root.lastWave = Date.now()
            b.act("scare"); root.say(root.line("waveComes"))
            root.after(1500, () => {
                root.quietDown(); if (!root.body) return
                root.body.awaitWave(dir, () => root.after(2900, () => { if (then) then(); else if (!root.occupied) root.say(Math.random() < .3 ? treasures.found() : root.line("wavePasses")) }))
                root.seaway = dir
            })
        }, "quick")
        return true
    }
    // ── behind a window ──
    property string behind: ""               // the window it is behind
    property var behindAt: null
    // The active window, if there is room above it to peek out
    function hideout() {
        const d = nakar.desktops.current, w = nakar.windows.mru.find(w => !w.minimized && (w.allDesktops || !d || !w.desktops?.length || w.desktops.includes(d)))
        const g = w?.geometry, s = w?.screenGeometry
        return !g || !s || w.fullscreen || w.maximized || g.width < size * 5 || g.y - s.y < size * 1.5 || g.x < s.x || s.x !== 0 || s.y !== 0 ? null : w
    }
    function lookOver() {
        const w = hideout()
        if (!w || still || !body) return false
        const g = w.geometry, s = w.screenGeometry, side = Math.random() < .5 ? .22 : .78
        behindAt = [g.x, g.y, g.width].join(); behind = w.uuid
        const go = () => { if (!root.body) return; root.body.spy(g.x - s.x + g.width * side, s.height - (g.y - s.y), null); root.after(900, () => { root.body?.act("look") }); root.after(2300, () => { if (root.body?.spying && root.level > 1) root.say(root.line("spy")) }); root.after(5600, () => { if (!root.behind) return; root.behind = ""; root.quietDown(); if (root.called) root.body?.duck(); else root.home() }) }
        if (body.landed) { body.sink(go) } else go()
        return true
    }
    // Moved or closed: ducks down before the trick is given away
    readonly property string behindNow: { if (!behind) return ""; const w = nakar.windows.list.find(w => w.uuid === behind), g = w?.geometry; return g && !w.minimized ? [g.x, g.y, g.width].join() : "" }
    onBehindNowChanged: Qt.callLater(() => { if (!root.behind || root.behindNow === root.behindAt) return; root.behind = ""; root.quietDown(); root.body?.duck() })
    // ── fishing rod: occasionally reels something in; if a notification arrives while it is out, catches it ──
    property int catching: 3
    property url catchIcon: ""
    function fish(note) {
        const t = note ? null : treasures.draw()
        catching = note ? 1 : ({seashell: 3, star: 4, boot: 5})[t.id] ?? 100 + t.art; catchIcon = note?.icon ? (note.icon.includes("/") ? note.icon : Quickshell.iconPath(note.icon, true)) : ""
        const what = note ? line("noticeFishing", note.app) : treasures.found(t.id)
        body?.act("fish"); after(5300, () => { if (!root.occupied) root.say(what) })
    }
    property double lastFish: 0
    readonly property var freshest: nakar.notices.fresh[0] ?? null
    onFreshestChanged: {
        if (!freshest || freshest.urgent || !standing || !cfg.tricks || still || speech || field || game || asleep || lounging || body?.busy || Date.now() - lastFish < 90000 || Date.now() - freshest.time > 2000) return
        lastFish = Date.now(); fish(freshest)
    }
    // ── trash: buries what gets thrown away. Purely visual: the file manager moved the file, and it is still in the trash ──
    property double lastBurial: 0
    Connections { target: root.nakar.trash; enabled: root.enabled && root.cfg.tricks && !root.still; function onThrown() { root.bury() } }
    function bury() {
        if (blocked || still || nakar.notices.quiet || level < 1 || speech || field || game || body?.busy || swept || Date.now() - lastBurial < 120000 || cfg.outings === "never" && !out || !clear && cfg.outings !== "always" && !standing) return
        lastBurial = Date.now(); lounging = false
        outside(b => { b.act("bury"); root.after(4300, () => { if (!root.occupied) root.say(root.line("buried")) }) })
    }
    // ── in the sun: umbrella, sunglasses, and lying down ──
    property bool lounging: false
    readonly property bool night: { const h = today.getHours(); return nakar.sky.present ? nakar.sky.now.night === true : h < 7 || h >= 19 }
    function lounge() { lounging = true; if (level > 1) after(1600, () => { if (root.lounging) root.say(root.line("beach")) }); after(24000, () => { if (!root.lounging) return; root.lounging = false; root.body?.act("stretch") }) }

    // Every so often it does something. Outside, every few seconds; at home it just checks if it is time to go out
    property double nextOuting: Date.now() + (5 + Math.random() * 10) * 60000
    Timer {
        id: life
        function wait(ms) { interval = ms; if (running) restart() }
        running: root.enabled && !root.blocked
        interval: 20000; repeat: true
        onTriggered: { interval = root.out ? 9000 + Math.random() * 13000 : 60000; root.live() }
    }
    function live() {
        const now = Date.now()
        if (!out) {
            if (now < nextOuting || level < 1 || cfg.outings === "never" || nakar.notices.quiet || idle.isIdle || (cfg.outings === "clear" && !clear && !(cfg.tricks && hideout()))) return
            nextOuting = now + (8 + Math.random() * 14) * 60000
            // With windows in front there is no floor, but there is somewhere to peek from
            if (!clear && cfg.outings !== "always") { if (Math.random() < .5) come("spies", true); return }
            if (come(Math.random() < .7 ? "sand" : "umbrella", true) && level > 1) after(3500, () => { if (!root.speech) root.say(root.line("stroll")) })
            return
        }
        if (hosted) { if (field && now - touched > 60000) quietDown(); return }
        if (speech || field || game || lounging || swept || body?.busy) { if (field && now - touched > 60000) quietDown(); return }
        const alone = now - touched
        if (called && alone > 45000) { called = false; if (cfg.outings === "never" || (!clear && cfg.outings !== "always")) return home() }
        if (!called && ((!clear && cfg.outings !== "always") || now - Math.max(since, touched) > 6 * 60000)) return home()
        if (idle.isIdle && !asleep) return sleep()
        if (asleep) return
        const d = Math.random()
        if (nakar.system.media.playing && d < .3) { body?.act("dance"); return body?.sign("note") }
        if (d < .5) return body?.wander()
        if (cfg.tricks && d < .68) return prank()
        if (level > 1 && d < (level > 2 ? .9 : .76)) return Math.random() < .5 ? joke() : say(line("musing"))
        body?.act(pick(["stretch", "claw", "greet", "antenna", "look", "somersault", "bubbles"]))
    }

    // ── what happens on the computer ──
    property var told: ({})                  // when it said each thing, to avoid repeating itself
    // need: how talkative it must be to say it. come: drops down even if not clear
    function moment(kind, args, o) {
        const now = Date.now(), m = o ?? {}
        if (!enabled || blocked || level < (m.need ?? 1) || (nakar.notices.quiet && !m.urgent)) return false
        if (now - (told[kind] ?? 0) < (m.every ?? 600000)) return false
        if (!out && !m.come && !clear && !roomy) return false
        if (field || game) return false
        if (!come(m.urgent ? "quick" : "umbrella")) return false
        told[kind] = now
        if (asleep) touch()
        if (m.prop) { prop_ = m.prop; after(9000, () => { if (root.prop_ === m.prop) root.prop_ = "" }) }
        if (m.mood) { mood = m.mood; calm.restart() }
        const text = m.text ?? line(kind, ...(args ?? []))
        after(out && body?.landed ? 0 : 1300, () => { if (root.occupied) return; root.say(text, m); m.said?.(); if (m.act) root.body?.act(m.act); if (m.sign) root.body?.sign(m.sign) })
        return true
    }
    Connections {
        target: root.nakar.alarms
        // What must be said no matter what: drops down holding the alarm clock, with the notification's buttons
        function onRang(id, kind, title, body) {
            if (!root.come("quick")) return
            root.touch(); root.called = true; root.prop_ = "alarmclock"; root.rung = id
            const again = kind === "alarm" ? qsTr("5 more minutes") : qsTr("In 10 minutes")
            const buttons = [{id: kind === "reminder" ? "done" : "stop", text: kind === "reminder" ? qsTr("Done") : qsTr("Stop"), main: true}]
            if (kind !== "timer") buttons.push({id: "later", text: again})
            root.after(700, () => { if (root.rung !== id) return; root.nakar.notices.hide(id); root.body?.act("celebrate"); root.say(kind === "reminder" ? qsTr("You asked me to remind you: %1").arg(title) : title, {buttons: buttons, then: key => root.nakar.notices.act(id, key)}) })
        }
        function onHushed(id) { if (root.rung !== id) return; root.rung = ""; root.prop_ = ""; root.touch(); root.quietDown() }
    }
    property string rung: ""

    readonly property var battery: nakar.system.battery
    readonly property int charge: battery.present ? Math.round(battery.level * 100) : 100
    onChargeChanged: power()
    Connections { target: root.battery; function onChargingChanged() { root.told.batteryEnd = root.told.lowBattery = 0; root.power() } }
    function power() {
        if (!cfg.notify.battery || !battery.present) return
        if (!battery.charging && charge <= 7 && charge > 0) moment("batteryEnd", [charge], {come: true, urgent: true, need: 0, every: 1800000, mood: "surprise", act: "scare", sign: "drop"})
        else if (!battery.charging && charge <= 20 && charge > 0) moment("lowBattery", [charge], {come: true, every: 3600000, mood: "sad", sign: "drop"})
        else if (battery.charging && charge >= 99) moment("fullBattery", [], {every: 6 * 3600000, act: "stretch"})
    }
    // Network flaps when waking the computer: wait for it to settle
    readonly property bool online: nakar.system.network.connected
    property bool wasOnline: true
    onOnlineChanged: settle.restart()
    Timer {
        id: settle
        interval: 9000
        onTriggered: {
            if (root.online === root.wasOnline || !root.cfg.notify.network) return
            root.wasOnline = root.online
            if (root.online) root.moment("withNetwork", [], {act: "celebrate"}); else root.moment("offline", [], {mood: "sad"})
        }
    }
    Connections {
        target: root.nakar.sky
        function onNowChanged() {
            const n = root.nakar.sky.now, l = n.rain
            if (!l || root.nakar.sky.wet || !root.cfg.notify.weather || l.when * 1000 - Date.now() > 3 * 3600000) return
            root.moment(l.snow ? "willsnow" : "willrain", [root.nakar.sky.about(l.hour)], {every: 8 * 3600000, prop: "umbrella"})
        }
    }
    property var linked: null
    readonly property var devices: nakar.system.bluetooth.connected
    onDevicesChanged: {
        const now = devices.map(d => d.id), before = linked
        linked = now
        if (!before || !cfg.notify.devices) return
        const fresh = devices.find(d => !before.includes(d.id))
        if (fresh) moment(fresh.kind === "headset" ? "headphones" : "gadget", [fresh.name], {every: 5000, act: "celebrate", prop: fresh.kind === "headset" ? "headphones" : fresh.kind === "gamepad" ? "control" : ""})
        const low = devices.find(d => d.battery >= 0 && d.battery < .15)
        if (low) moment("lowGadget", [low.name, Math.round(low.battery * 100)], {every: 7200000, come: true, sign: "drop"})
    }
    readonly property string song: nakar.system.media.playing ? nakar.system.media.title : ""
    onSongChanged: if (song && out && cfg.notify.music && !speech) { body?.act("dance"); body?.sign("note"); if (level > 1 && Math.random() < .3) moment("music", [], {need: 2}) }

    // What lands in Downloads and what gets plugged in: watches the folder without polling
    readonly property bool watching: enabled && !still
    LazyLoader {
        active: root.enabled && root.cfg.notify.downloads && root.downloads !== ""
        Landings { brain: root; nakar: root.nakar; folder: root.downloads }
    }
    LazyLoader {
        active: root.enabled && root.cfg.notify.devices
        Watch {
            folder: "file:///run/media/" + Quickshell.env("USER"); showDirs: true; showFiles: false; showOnlyReadable: true
            onArrived: (name, path) => root.moment("usb", [name], {every: 4000, come: true, act: "point", buttons: [{id: "open", text: qsTr("Open"), main: true}, {id: "no", text: qsTr("Not now")}], then: k => { if (k === "open") Quickshell.execDetached(["xdg-open", path]); root.quietDown() }})
        }
    }
    property string downloads: ""
    Process { running: true; command: ["xdg-user-dir", "DOWNLOAD"]; stdout: StdioCollector { onStreamFinished: { const d = text.trim(); root.downloads = d && d !== Quickshell.env("HOME") ? d : "" } } }
    function landed_(f) { landedFiles = landedFiles.filter(x => Date.now() - x.time < 86400000).concat([{name: f.name, path: f.path, time: Date.now()}]).slice(-50) }
    readonly property alias versions: versions
    Versions { id: versions; brain: root }
    Process {
        id: disk
        command: ["df", "-B1", "--output=avail,size", Quickshell.env("HOME")]
        stdout: StdioCollector {
            onStreamFinished: {
                const m = text.match(/(\d+)\s+(\d+)\s*$/)
                if (m && m[1] / m[2] < .06) root.moment("disk", [Qt.locale().formattedDataSize(Number(m[1]), 0)], {every: 24 * 3600000, come: true, mood: "sad"})
            }
        }
    }

    // ── the day: greetings, dates, breaks, and bedtime ──
    IdleMonitor { id: idle; timeout: 240; respectInhibitors: true; enabled: root.enabled; onIsIdleChanged: root.rested(isIdle) }
    property double awaySince: 0
    property double upSince: Date.now()
    function rested(away) {
        if (away) { awaySince = Date.now(); if (out && !field) sleep(); return }
        const gone = Date.now() - awaySince
        upSince = Date.now()
        if (asleep) { touch(); body?.act("stretch") }
        if (gone > 5 * 60000) { goneFor = gone; unlocked.look() }
    }
    // ── while away: reported once the desktop is visible, not behind the lock screen ──
    property double goneFor: 0
    property bool locked: false
    property var landedFiles: []             // what was downloaded: {name, path, time}
    Process {
        id: unlocked
        function look() { if (!running) running = true }
        command: ["busctl", "--user", "call", "org.freedesktop.ScreenSaver", "/ScreenSaver", "org.freedesktop.ScreenSaver", "GetActive"]
        stdout: StdioCollector { onStreamFinished: { root.locked = text.includes("true"); if (root.locked) relook.restart(); else root.welcome() } }
    }
    Timer { id: relook; interval: 3000; onTriggered: unlocked.look() }
    function welcome() {
        const gone = goneFor, r = cfg.away ? since_(awaySince) : null
        goneFor = 0
        if (r && moment("turn", [], {need: 1, every: 60000, come: true, act: "greet", text: [line("turn").replace(/([^.!?…])$/, "$1."), r.text].join(" "), buttons: r.buttons, then: r.then})) return
        if (gone > 25 * 60000) moment("turn", [], {need: 2, every: 3600000, act: "greet"})
    }
    // What arrived since then; null if nothing
    function since_(t) {
        const n = nakar.notices.list.filter(it => it.time > t && !it.own), files = landedFiles.filter(f => f.time > t), late = nakar.notices.list.filter(it => it.time > t && it.own)
        if (!n.length && !files.length && !late.length) return null
        const by = {}, parts = []
        for (const it of n) by[it.app] = (by[it.app] ?? 0) + 1
        const apps = Object.keys(by).sort((a, b) => by[b] - by[a])
        if (late.length) parts.push(qsTr("“%1” went off").arg(late[0].title))
        if (n.length) parts.push(n.length === 1 ? qsTr("one notification from %1").arg(n[0].app) : apps.length === 1 ? qsTr("%1 notifications from %2").arg(n.length).arg(apps[0]) : qsTr("%1 notifications: %2").arg(n.length).arg(apps.slice(0, 3).map(a => a + " " + by[a]).join(", ") + (apps.length > 3 ? "…" : "")))
        if (files.length) parts.push(files.length === 1 ? qsTr("“%1” finished downloading", "clause").arg(errands.short(files[0].name)) : qsTr("%1 files finished downloading").arg(files.length))
        const buttons = []
        if (n.length || late.length) buttons.push({id: "show", text: qsTr("See notifications"), main: true})
        if (files.length) buttons.push({id: "lowered", text: qsTr("See downloads"), main: !buttons.length})
        buttons.push({id: "no", text: qsTr("Okay")})
        return {text: qsTr("While you were away: %1").arg(parts.length > 1 ? parts.slice(0, -1).join(", ") + " " + qsTr("and") + " " + parts[parts.length - 1] : parts[0]), buttons: buttons, then: id => { root.quietDown(); if (id === "show") root.nakar.show("today"); else if (id === "lowered") Quickshell.execDetached([root.nakar.bin, "show", files[0].path]) }}
    }
    property var memory: ({})                // {met, day, night} and, from Versions.qml, {version, failed, offered, offeredAt, running}
    property bool ready: false
    function remember(more) { memory = Object.assign({}, memory, more); notebook.setText(JSON.stringify(memory) + "\n") }
    onTodayChanged: if (ready) minute()
    Timer { interval: 6000; running: root.enabled; onTriggered: { root.ready = true; root.linked = root.devices.map(d => d.id); root.wasOnline = root.online; root.minute() } }
    function minute() {
        const d = new Date(), h = d.getHours(), key = Qt.formatDate(d, "yyyy-MM-dd")
        if (!enabled || idle.isIdle) return
        if (!memory.met) { if (!body?.busy && !speech && !occupied && come("umbrella")) after(hosted ? 1100 : 3200, () => { if (root.occupied || root.speech || root.memory.met) return; root.remember({met: true, day: key}); root.body?.act("greet"); root.say(root.line("presentation", root.cfg.name)) }); return }
        if (memory.day !== key && h >= 5) {
            const special = ({"12-24": "christmaseve", "12-25": "christmas", "12-31": "newYearEve", "01-01": "newYear", "10-31": "halloween", "02-14": "friendship"})[day]
            const what = cfg.birthday === day ? "birthday" : special
            if (what ? moment(what, [d.getFullYear()], {every: 0, act: "celebrate", sign: "sparks"}) : moment(h < 12 ? "days" : h < 19 ? "afternoons" : "nights", [], {need: 2, every: 0, act: "greet"})) remember({day: key})
        }
        const night = h < 4 || (h === 23 && d.getMinutes() >= 30)
        if (cfg.late && night && Date.now() - upSince > 20 * 60000) { const n = Qt.formatDate(new Date(d.getTime() - 5 * 3600000), "yyyy-MM-dd"); if (memory.night !== n && moment("late", [LocalTime.time(d)], {every: 0, come: true, mood: "asleep"})) remember({night: n}) }
        const mins = Math.floor((Date.now() - upSince) / 60000)
        if (cfg.breaks.on && mins >= cfg.breaks.minutes && moment("rest", [mins], {need: 0, every: 0, come: true, prop: "coffee_mug", act: "stretch"})) upSince = Date.now()
        if (cfg.tricks && downloads && level > 1 && d.getMinutes() % 20 === 10) errands.lookDownloads()
        if (cfg.notify.disk && d.getMinutes() % 30 === 5 && !disk.running) disk.running = true
    }

    Phrases { id: phrases }
    FileView {
        id: prefs
        path: (Quickshell.env("XDG_CONFIG_HOME") || Quickshell.env("HOME") + "/.config") + "/nakar/mascot.json"
        printErrors: false; watchChanges: true; blockLoading: true
        onFileChanged: reload()
        onLoadFailed: error => { if (error === FileViewError.FileNotFound) setText("{}\n") }       // must exist before it can be watched
        onLoaded: { try { root.saved = JSON.parse(text() || "{}"); root.colorNow = "" } catch (e) {} }
    }
    FileView {
        id: notebook
        path: root.nakar.orders.stateDir + "/mascot.json"
        printErrors: false; blockLoading: true
        onLoaded: { try { root.memory = JSON.parse(text() || "{}") } catch (e) {} }
    }
    function snapshot() {
        return {enabled: enabled, out: out, called: called, clear: clear, asleep: asleep, mood: mood, look: look, color: color, view: view !== "", figure: figure, name: cfg.name, drawn: body?.drawn ?? null, wear: wear, field: field, hosted: hosted, landed: body?.landed ?? false, x: Math.round(body?.px ?? 0), h: Math.round(body?.h ?? 0), nest: nest !== null,
            says: speech ? speech.text : "", buttons: speech ? speech.buttons.map(b => b.id) : [], game: game?.kind ?? "", busy: body?.busy ?? false,
            focus: focus.on, focusLeft: Math.round(focus.left / 1000), focusDone: focus.done, resting: focus.resting, errand: errands.doing, progress: errands.progress, bottles: bottles.unread.length, treasures: treasures.count, locked: locked,
            symbol: body?.symbol ?? "", listening: voice.listening, speaking: voice.speaking, mouth: voice.mouth, chirp: chirp.last, wave: swept, surfing: body?.surfing ?? false, spying: body?.spying ?? false, gesture: body?.gesture ?? "", lounging: lounging, ear: voice.canHear, voice: voice.canTalk}
    }
}

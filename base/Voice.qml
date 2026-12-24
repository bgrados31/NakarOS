// Nako's ears and voice. Talks to `nakar voice engine`, which starts when needed and shuts down after two minutes of idle time.
// Nothing leaves the computer, except the text to speak if the user chose a cloud voice service.
import QtQuick
import Quickshell
import Quickshell.Io

Scope {
    id: root
    required property var nakar
    required property var brain
    readonly property var cfg: brain.cfg.voice

    property var state: null                 // `nakar voice state`: what is downloaded
    readonly property bool works: (state?.engine ?? false) || !!Quickshell.env("NAKAR_VOICE_ENGINE")
    readonly property bool canHear: works && (state?.ear.ready ?? false)
    readonly property bool canTalk: works && (state?.voices.some(v => v.ready) ?? false) || !!cfg.service.kind
    property bool listening: false
    property bool heard: false               // can be heard now
    property int level: 0                    // 0 a 100, mientras escucha
    property bool speaking: false
    property int mouth: 0                    // 0 a 100, mientras habla
    property bool reply: false               // asked a question: listens again once it finishes speaking
    signal said(string text)                 // what the user said
    signal nothing()
    signal called()
    signal failed(string why)

    // ── the engine ──
    property var queue: []
    property bool up: false
    function send(o) {
        if (up) return engine.write(JSON.stringify(o) + "\n")
        queue = queue.concat([o]); engine.running = true
    }
    Process {
        id: engine
        command: Quickshell.env("NAKAR_VOICE_ENGINE") ? [Quickshell.env("NAKAR_VOICE_ENGINE")] : [root.nakar.bin, "voice", "engine"]
        stdinEnabled: true
        stdout: SplitParser { onRead: l => { try { root.told(JSON.parse(l)) } catch (e) { console.warn("voice:", e) } } }
        onExited: {
            root.up = root.listening = root.heard = root.speaking = false; root.mouth = root.level = 0
            if (root.queue.length || root.waiting) retry.start()
        }
    }
    Timer { id: retry; interval: 1500; onTriggered: root.wake() }
    function told(o) {
        if (o.ready) {
            up = true
            const q = queue; queue = []
            send({name: brain.cfg.name, mic: cfg.mic})
            for (const c of q) send(c)
        }
        if (o.hearing !== undefined) { listening = o.hearing; heard = false; level = 0 }
        if (o.talking) heard = true
        if (o.level !== undefined) level = o.level
        if (o.mouth !== undefined) mouth = o.mouth
        if (o.speaking !== undefined) {
            speaking = o.speaking
            if (!speaking) { mouth = 0; if (root.reply) { root.reply = false; listen() } }
        }
        if (o.call) called()
        if (o.text) said(o.text)
        if (o.nothing) nothing()
        if (o.error) { root.reply = false; failed(o.error) }
    }

    // ── what is requested ──
    function listen() { send(cfg.talk === "never" || cfg.service.kind ? {listens: true} : {listens: true, prepares: cfg.id}) }
    function stop() { if (listening) send({leaves: true}) }
    function hush() { reply = false; if (speaking) send({hushes: true}) }
    function speak(text, asked) {
        if (!canTalk || !text) return false
        reply = asked === true
        const o = {say: text, voice: cfg.id, tone: cfg.pitch, speed: cfg.speed}
        if (cfg.service.kind) o.service = {kind: cfg.service.kind, url: cfg.service.url, voice: cfg.service.voice, model: cfg.service.model}
        send(o)
        return true
    }

    // ── wait to hear its name: only if turned on in settings ──
    readonly property bool waiting: brain.enabled && cfg.wake && canHear
    function wake() { if (waiting || up) send({attentive: waiting}) }
    onWaitingChanged: wake()
    readonly property string who: brain.cfg.name + "\n" + cfg.mic
    onWhoChanged: if (up) send({name: brain.cfg.name, mic: cfg.mic})

    // ── what is downloaded ──
    function look() { status.running = true }
    Process {
        id: status
        command: [root.nakar.bin, "voice", "state"]
        stdout: StdioCollector { onStreamFinished: { try { root.state = JSON.parse(text) } catch (e) {} } }
    }
    readonly property bool wanted: brain.enabled
    onWantedChanged: if (wanted) look()
    Component.onCompleted: if (wanted) look()
    property int done: 0
    property string getting: ""
    function get(id, then) {
        if (getting) return
        getting = id; done = 0; fetch.then = then ?? null
        fetch.command = [nakar.bin, "voice", "download", id]; fetch.running = true
    }
    Process {
        id: fetch
        property var then: null
        stdout: SplitParser { onRead: l => { try { const o = JSON.parse(l); if (o.total) root.done = Math.round(o.sofar * 100 / o.total) } catch (e) {} } }
        stderr: StdioCollector { id: why }
        onExited: code => { root.getting = ""; root.look(); if (then) then(code === 0, why.text.trim()) }
    }
}

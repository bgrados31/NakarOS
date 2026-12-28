// A fake computer with everything, to test the desktop without touching the real one. Same contract as base/System.qml.
import QtQuick
import Quickshell.Io

Item {
    id: root
    property var service
    signal said(string text)
    property var log: []                 // what the views have requested
    // Any state from a test: `ipc fake set battery.level 0.12`, `ipc fake set sound.micBusy true`
    IpcHandler {
        target: "fake"
        function set(what: string, value: string): void { const [part, name] = what.split("."); if (name) root[part][name] = JSON.parse(value); else root[part] = JSON.parse(value) }
    }
    function did(...a) { log = log.concat([a.join(" ")]) }
    readonly property QtObject sound: QtObject {
        property bool present: true; property real volume: .62; property bool muted: false
        function setVolume(v) { muted = false; volume = Math.max(0, Math.min(1, v)) }
        function toggleMute() { muted = !muted }
        property bool micPresent: true; property real micVolume: .8; property bool micMuted: false; property var micApps: []; property bool micBusy: micApps.length > 0
        property QtObject voices: QtObject { property bool mine: false; property var others: []; property var watchers: []; function watch(who, on) { const rest = watchers.filter(w => w !== who); watchers = on ? rest.concat([who]) : rest } }
        function setMic(v) { micVolume = v } function toggleMic() { micMuted = !micMuted }
        property int out: 1
        readonly property var outputs: [{id: 1, name: "Altavoces", current: out === 1}, {id: 2, name: "Auriculares de Ana", current: out === 2}]
        readonly property var inputs: [{id: 3, name: "Micrófono interno", current: true}]
        function pickOutput(id) { out = id } function pickInput(id) {}
        property var streams: [{id: 7, name: "Reproductor", icon: "", program: "player", volume: .9, muted: false}, {id: 8, name: "Firefox", icon: "", program: "firefox", volume: .45, muted: false}]
        function setStream(id, v) { streams = streams.map(s => s.id === id ? Object.assign({}, s, {volume: v}) : s) }
        function muteStream(id, on) { streams = streams.map(s => s.id === id ? Object.assign({}, s, {muted: on}) : s) }
    }
    readonly property QtObject brightness: QtObject { property bool present: true; property real level: .7; function set(v) { level = Math.max(.01, Math.min(1, v)) } }
    readonly property QtObject battery: QtObject { property bool present: true; property real level: .64; property bool charging: false; property bool filling: charging; property real left: 9300
        property real health: .93; property int cycles: 212; property bool canLimit: true; property int limit: 80; property bool once: false; readonly property int stops: once ? 100 : limit
        function setLimit(v) { limit = v; once = false } function setOnce(v) { once = v } }
    readonly property QtObject power: QtObject { property bool present: true; property string profile: "balanced"; property var options: ["saver", "balanced", "performance"]; function set(p) { profile = p }
        property var auto: ({on: false, ac: "balanced", battery: "saver"}); function setAuto(on) { auto = Object.assign({}, auto, {on: on}) } function setFor(source, p) { auto = Object.assign({}, auto, {[source]: p}) } }
    readonly property QtObject network: QtObject {
        id: net
        property bool present: true; property bool wired: false; property bool connected: wifi && on !== ""; property string on: "Casa"; readonly property string name: connected ? on : ""
        property real strength: .82; property bool hasWifi: true; property bool wifi: true; property bool scan: false; property string busy: ""; property string wrong: ""
        property var known: ["Casa", "Trabajo"]
        property real drift: 0; readonly property Timer waves: Timer { interval: 400; repeat: true; running: net.scan; onTriggered: net.drift = Math.random() * .1 }       // each search measures them again, as in real life
        readonly property var list: [["Casa", .82, true], ["Trabajo", .4, true], ["Cafetería de la esquina", .66, false], ["Vecinos 5G", .51, true], ["MOVISTAR_9F21", .22, true]].map(n => ({name: n[0], strength: n[1] + drift, secure: n[2], known: known.includes(n[0]), connected: connected && on === n[0]})).sort((a, b) => b.connected - a.connected || b.known - a.known || b.strength - a.strength)
        function setWifi(v) { wifi = v }
        property string address: "192.168.1.24"; property var watchers: []; function watch(who, on) { const rest = watchers.filter(w => w !== who); watchers = on ? rest.concat([who]) : rest }
        function join(name, key) { wrong = ""; if (key === "malaclave") wrong = name; else { if (!known.includes(name)) known = known.concat([name]); on = name } root.did("join", name, key) }
        function leave(name) { on = "" } function forget(name) { known = known.filter(k => k !== name); if (on === name) on = "" }
    }
    readonly property QtObject bluetooth: QtObject {
        property bool present: true; property bool on: true; property bool scan: false
        function set(v) { on = v }
        property var all: [{id: "a", name: "Auriculares de Ana", kind: "headset", connected: true, paired: true, trusted: true, busy: false, battery: .8}, {id: "b", name: "Teclado", kind: "keyboard", connected: false, paired: true, busy: false, battery: -1}, {id: "c", name: "Móvil", kind: "phone", connected: false, paired: false, busy: false, battery: -1}]
        readonly property var list: on ? all : []; readonly property var connected: list.filter(d => d.connected)
        function toggle(id) { all = all.map(d => d.id === id ? Object.assign({}, d, {connected: !d.connected, paired: true}) : d) } function forget(id) { all = all.filter(d => d.id !== id) } function trust(id, v) { all = all.map(d => d.id === id ? Object.assign({}, d, {trusted: v}) : d) }
    }
    readonly property QtObject airplane: QtObject { property bool present: true; readonly property bool on: !net.wifi && !root.bluetooth.on; function set(v) { net.wifi = !v; root.bluetooth.on = !v } }
    readonly property QtObject hotspot: QtObject {
        property bool present: true; property bool on: false; property int clients: 0; property string name: "nakar"; property string password: "abcd2345ef"; property bool busy: false; property string wrong: ""
        function set(v) { on = v } function rename(n, p) { name = n; password = p }
    }
    readonly property QtObject media: QtObject {
        property string album: "Mareas"; property bool canShuffle: true; property bool shuffle: false; property bool canRepeat: true; property string repeat: ""; property bool canRaise: true
        function toggleShuffle() { shuffle = !shuffle } function nextRepeat() { repeat = ({"": "all", all: "one", one: ""})[repeat] }
        property bool present: true; property bool playing: true; property string title: "Primera luz"; property string artist: "Marina"; property string cover: ""; property string app: "Reproductor"; property real length: 214; property bool canSeek: true; property bool canToggle: true; property bool canNext: true; property bool canPrevious: true; property real at: 61
        function position() { return at } function seek(s) { at = s } function toggle() { playing = !playing } function next() { title = "Bruma" } function previous() { title = "Alba" } function raise() { root.did("raise") }
    }
    // Two that stay without a window: one like Discord, which only gives a strange name, and another that only has a menu
    component Entry: QtObject { property string text: ""; property bool isSeparator: false; property bool enabled: true; property int checkState: 0; property int buttonType: 0; property bool hasChildren: false; signal triggered(); onTriggered: root.did("menu " + text) }
    property var tray: [chat, cloud]
    QtObject { id: chat; property string id: "files_status_icon_1"; property string title: ""; property string tooltipTitle: ""; property string icon: "image://icon/org.nakar.files"; property bool onlyMenu: false; property bool hasMenu: true; property var menu: null; function activate() { root.did("activate files") } function secondaryActivate() {}
        property list<Entry> entries: [Entry { text: "_Mute" }, Entry { text: "Deafen"; checkState: 2; buttonType: 1 }, Entry { isSeparator: true }, Entry { text: "Check for updates"; enabled: false }, Entry { text: "Quit" }] }
    QtObject { id: cloud; property string id: "sync"; property string title: "Sync"; property string tooltipTitle: ""; property string icon: "image://icon/org.nakar.music"; property bool onlyMenu: true; property bool hasMenu: true; property var menu: null; function activate() {} function secondaryActivate() {}
        property list<Entry> entries: [Entry { text: "Pause" }] }
    readonly property QtObject load: QtObject { property bool present: true; property real cpu: .23; property real memory: .41; property int temperature: 52; property var watchers: []; function watch(who, on) { const rest = watchers.filter(w => w !== who); watchers = on ? rest.concat([who]) : rest } }
    property var warnings: ({})
    readonly property QtObject locks: QtObject { property bool present: true; property bool caps: false; property bool num: false; property var watchers: []; function watch(who, on) { const rest = watchers.filter(w => w !== who); watchers = on ? rest.concat([who]) : rest } }
    readonly property QtObject about: QtObject { property string user: "ana"; property string host: "nakar"; property string kernel: "7.3.1" }
    readonly property QtObject night: QtObject { property bool present: true; property bool on: false; property int temperature: 4500; property string from: ""; property string to: ""; function toggle() { on = !on } function set(t) { on = true; temperature = t } }
    readonly property QtObject awake: QtObject { property bool present: true; property bool on: false; function toggle() { on = !on } }
    readonly property QtObject clipboard: QtObject {
        property bool present: true
        property var entries: [{id: 5, kind: "text", preview: "https://nakar.example/guide", ts: 5, starred: false, size: 26}, {id: 4, kind: "text", preview: "La reunión es el jueves a las 10:30, en la sala de siempre. Lleva los papeles y el cargador, que la otra vez se nos olvidó.", ts: 4, starred: false, size: 120}, {id: 3, kind: "text", preview: "Calle Mayor 12, 3.º B", ts: 3, starred: true, size: 22}, {id: 2, kind: "binary", preview: "", ts: 2, starred: false, size: 48200}]
        function copy(id) { root.did("copy", id) } function star(id, on) { entries = entries.map(e => e.id === id ? Object.assign({}, e, {starred: on}) : e) } function remove(id) { entries = entries.filter(e => e.id !== id) } function clear() { entries = entries.filter(e => e.starred) }
    }
    readonly property QtObject session: QtObject { property var can: ({suspend: true, hibernate: false, lock: true}); function go(what) { root.did("session", what) } }
    function snapshot() {
        return {sound: sound.present, volume: Math.round(sound.volume * 100), muted: sound.muted, out: sound.out, brightness: Math.round(brightness.level * 100), battery: battery.present, wifi: network.wifi, network: network.name, wrong: network.wrong, scan: network.scan,
            bluetooth: bluetooth.on, devices: bluetooth.connected.map(d => d.name), trusted: bluetooth.list.filter(d => d.trusted).map(d => d.id), media: media.title, playing: media.playing, at: Math.round(media.at), night: night.on, awake: awake.on, profile: power.profile, clips: clipboard.entries.map(e => e.id), watching: load.watchers, streams: sound.streams, log: log}
    }
}

// What the computer reports to the views: sound, brightness, battery, networks, bluetooth, music, tray, clipboard, and session.
// Anything absent stays present: false. Lists hold simple objects: views do not know about the services.
import QtQuick
import Quickshell
import Quickshell.Bluetooth
import Quickshell.Io
import Quickshell.Networking
import Quickshell.Services.Mpris
import Quickshell.Services.Pipewire
import Quickshell.Services.SystemTray
import Quickshell.Services.UPower

Item {
    id: root
    required property var service
    signal said(string text)             // something went wrong and is worth reporting

    // ── sonido ──
    readonly property var sink: Pipewire.defaultAudioSink
    readonly property var source: Pipewire.defaultAudioSource
    readonly property var nodes: Pipewire.nodes.values.filter(n => n.audio)
    readonly property var playing: nodes.filter(n => n.isStream && n.isSink)
    readonly property var recording: nodes.filter(n => n.isStream && !n.isSink)
    // Discord and other web apps call their sound «WEBRTC VoiceEngine»: then, the name of the program
    function appName(n) { const p = n.properties ?? {}, name = p["application.name"] || p["application.process.binary"] || ""; return /^webrtc/i.test(name) && p["application.process.binary"] || name }
    PwObjectTracker { objects: [root.sink, root.source].concat(root.playing, root.recording).filter(n => n) }
    function nodeName(n) { return n.description || n.nickname || n.name }
    function level(n, v) { if (n?.audio) { n.audio.muted = false; n.audio.volume = Math.max(0, Math.min(1, v)) } }
    readonly property QtObject sound: QtObject {
        readonly property bool present: !!root.sink?.audio
        readonly property real volume: root.sink?.audio?.volume ?? 0
        readonly property bool muted: root.sink?.audio?.muted ?? false
        function setVolume(v) { root.level(root.sink, v) }
        function toggleMute() { if (present) root.sink.audio.muted = !root.sink.audio.muted }
        readonly property bool micPresent: !!root.source?.audio
        readonly property real micVolume: root.source?.audio?.volume ?? 0
        readonly property bool micMuted: root.source?.audio?.muted ?? false
        // The apps that listen: neither what records the speakers nor what only measures how loud it is
        readonly property var micApps: [...new Set(root.recording.filter(n => String(n.properties?.["stream.capture.sink"]) !== "true" && String(n.properties?.["stream.monitor"]) !== "true").map(root.appName).filter(a => a))]
        readonly property bool micBusy: micApps.length > 0
        readonly property alias voices: voices         // who is talking, while a view watches: mine, others, watch(who, on)
        function setMic(v) { root.level(root.source, v) }
        function toggleMic() { if (micPresent) root.source.audio.muted = !root.source.audio.muted }
        readonly property var outputs: root.nodes.filter(n => n.isSink && !n.isStream).map(n => ({id: n.id, name: root.nodeName(n), current: n === root.sink}))
        readonly property var inputs: root.nodes.filter(n => !n.isSink && !n.isStream).map(n => ({id: n.id, name: root.nodeName(n), current: n === root.source}))
        function pickOutput(id) { Pipewire.preferredDefaultAudioSink = root.nodes.find(n => n.id === id) ?? null }
        function pickInput(id) { Pipewire.preferredDefaultAudioSource = root.nodes.find(n => n.id === id) ?? null }
        // what is playing now, app by app
        readonly property var streams: root.playing.map(n => ({id: n.id, name: n.properties?.["application.name"] || root.nodeName(n), icon: n.properties?.["application.icon-name"] || "", program: n.properties?.["application.process.binary"] || n.properties?.["application.id"] || "", volume: n.audio?.volume ?? 0, muted: n.audio?.muted ?? false}))
        function setStream(id, v) { root.level(root.playing.find(n => n.id === id), v) }
        function muteStream(id, on) { const n = root.playing.find(n => n.id === id); if (n?.audio) n.audio.muted = on }
    }
    Voices { id: voices; sound: root.sound; source: root.source; playing: root.playing; named: root.appName }
    readonly property QtObject brightness: QtObject {
        readonly property var data: root.service.state.brightness ?? ({})
        readonly property bool present: data.present === true
        readonly property real level: data.level ?? 0
        function set(v) { root.service.call("brightness.set", {level: Math.max(0.01, Math.min(1, v))}) }
    }

    // ── power ──
    readonly property QtObject battery: QtObject {
        readonly property var device: UPower.displayDevice
        readonly property bool present: device?.ready && device.isPresent && device.isLaptopBattery || false
        readonly property real level: present ? device.percentage : 0
        readonly property bool charging: present && !UPower.onBattery
        readonly property bool filling: charging && [UPowerDeviceState.Charging, UPowerDeviceState.FullyCharged].includes(device.state)      // false: plugged in, but held at its limit
        readonly property real left: !present ? 0 : charging ? device.timeToFull : device.timeToEmpty       // seconds; 0 means unknown
        // How worn it is, and the charge it stops at so it wears less
        readonly property var care: root.service.state.care ?? ({})
        readonly property real health: (care.health ?? -100) / 100        // against a new one; -1 means unknown
        readonly property int cycles: care.cycles ?? -1
        readonly property bool canLimit: care.canLimit === true
        readonly property int limit: care.limit ?? 100
        readonly property bool once: care.once === true                   // to the top this time only
        readonly property int stops: canLimit ? once ? 100 : limit : 100
        function setLimit(percent) { root.service.call("care.limit", {value: Math.round(percent)}) }
        function setOnce(on) { root.service.call("care.once", {on: on}) }
    }
    readonly property QtObject power: QtObject {
        readonly property bool present: root.battery.present || PowerProfiles.hasPerformanceProfile
        readonly property string profile: PowerProfiles.profile === PowerProfile.PowerSaver ? "saver" : PowerProfiles.profile === PowerProfile.Performance ? "performance" : "balanced"
        readonly property var options: PowerProfiles.hasPerformanceProfile ? ["saver", "balanced", "performance"] : ["saver", "balanced"]
        // One for each source, if the person wants it to change by itself
        readonly property var auto: root.service.state.care?.auto ?? ({on: false, ac: "balanced", battery: "saver"})
        function setAuto(on) { root.service.call("care.auto", {on: on}) }
        function setFor(source, p) { root.service.call("care.profile", {source: source, profile: p}) }
        function set(p) { PowerProfiles.profile = p === "saver" ? PowerProfile.PowerSaver : p === "performance" ? PowerProfile.Performance : PowerProfile.Balanced }
    }

    // ── redes ──
    readonly property var wifiCard: Networking.devices.values.find(d => d.type === DeviceType.Wifi) ?? null
    readonly property QtObject network: QtObject {
        id: net
        readonly property var device: Networking.devices.values.find(d => d.connected && d.type === DeviceType.Wired) ?? root.wifiCard
        readonly property bool present: device !== null
        readonly property bool wired: device?.type === DeviceType.Wired
        readonly property bool connected: device?.connected ?? false
        readonly property var current: wired ? null : device?.networks?.values.find(n => n.connected) ?? null
        readonly property string name: wired ? qsTr("Wired") : current?.name ?? ""
        readonly property real strength: wired ? 1 : current?.signalStrength ?? 0
        readonly property bool hasWifi: root.wifiCard !== null
        readonly property bool wifi: Networking.wifiEnabled
        function setWifi(on) { Networking.wifiEnabled = on }
        property bool scan: false       // the view sets this while showing the list
        onScanChanged: if (root.wifiCard) root.wifiCard.scannerEnabled = scan
        property string busy: ""        // the network being joined
        property string wrong: ""       // the one that refused entry
        readonly property var list: (root.wifiCard?.networks?.values ?? []).filter(n => n.name)
            .map(n => ({name: n.name, strength: n.signalStrength, secure: n.security !== WifiSecurityType.Open && n.security !== WifiSecurityType.Owe, known: n.known, connected: n.connected}))
            .sort((a, b) => b.connected - a.connected || b.known - a.known || b.strength - a.strength)
        function find(name) { return root.wifiCard?.networks?.values.find(n => n.name === name) ?? null }
        function join(name, key) { const n = find(name); if (!n) return; wrong = ""; busy = name; if (key) n.connectWithPsk(key); else n.connect(); late.restart() }
        function leave(name) { find(name)?.disconnect() }
        function forget(name) { find(name)?.forget() }
        readonly property Timer late: Timer { interval: 30000; onTriggered: net.busy = "" }
        onConnectedChanged: if (connected) busy = ""
        onNameChanged: if (name === busy) busy = ""
        // What only NetworkManager knows, read while somebody watches
        readonly property string address: root.service.state.network?.address ?? ""
        property var watchers: []
        function watch(who, on) { const rest = watchers.filter(w => w !== who); watchers = on ? rest.concat([who]) : rest }
    }
    Binding { target: root.service; property: "networking"; value: root.network.watchers.length > 0 }
    readonly property QtObject airplane: QtObject {
        readonly property bool present: root.network.hasWifi
        readonly property bool on: present && !root.network.wifi && !(root.bluetooth.present && root.bluetooth.on)
        function set(on) { root.service.call("network.airplane", {on: on}) }
    }
    // This computer giving its connection to others. Its name and password are of the person, and stay between times
    readonly property QtObject hotspot: QtObject {
        id: shared
        readonly property var data: root.service.state.network?.hotspot ?? ({})      // needs network.watch
        readonly property bool present: data.can === true
        readonly property bool on: data.on === true
        readonly property int clients: data.clients ?? 0
        readonly property string name: own.name || root.about.host
        readonly property string password: own.password
        property bool busy: false
        property string wrong: ""
        function set(on) {
            wrong = ""; busy = true
            if (on && !own.password) own.password = Array.from({length: 10}, () => "abcdefghijkmnpqrstuvwxyz23456789"[Math.floor(Math.random() * 32)]).join("")
            root.service.call("network.hotspot", on ? {on: true, name: name.slice(0, 32), password: password} : {on: false})
        }
        function rename(name, password) { own.name = name; own.password = password; if (on) set(true) }
        onOnChanged: busy = false
    }
    FileView {
        path: (Quickshell.env("XDG_CONFIG_HOME") || Quickshell.env("HOME") + "/.config") + "/nakar/hotspot.json"
        printErrors: false; watchChanges: true; atomicWrites: true
        onFileChanged: reload()
        onAdapterUpdated: writeAdapter()
        JsonAdapter { id: own; property string name: ""; property string password: "" }
    }
    Connections {
        target: root.network.busy ? root.network.find(root.network.busy) : null
        ignoreUnknownSignals: true
        function onConnectionFailed(reason) { root.network.wrong = root.network.busy; root.network.busy = "" }
    }
    readonly property QtObject bluetooth: QtObject {
        readonly property var card: Bluetooth.defaultAdapter
        readonly property bool present: !!card
        readonly property bool on: card?.enabled ?? false
        function set(v) { if (card) card.enabled = v }
        property bool scan: false
        onScanChanged: if (card && on) card.discovering = scan
        function kind(icon) { return /head|audio/.test(icon) ? "headset" : /phone/.test(icon) ? "phone" : /mouse/.test(icon) ? "mouse" : /keyboard/.test(icon) ? "keyboard" : /gaming/.test(icon) ? "gamepad" : "bluetooth" }
        readonly property var list: (card?.devices?.values ?? []).filter(d => d.paired || d.connected || d.name !== d.address.replace(/:/g, "-"))
            .map(d => ({id: d.address, name: d.name, kind: kind(d.icon), connected: d.connected, paired: d.paired, trusted: d.trusted, battery: d.batteryAvailable ? d.battery : -1,
                busy: d.pairing || d.state === BluetoothDeviceState.Connecting || d.state === BluetoothDeviceState.Disconnecting}))
            .sort((a, b) => b.connected - a.connected || b.paired - a.paired || a.name.localeCompare(b.name))
        readonly property var connected: list.filter(d => d.connected)
        function find(id) { return card?.devices?.values.find(d => d.address === id) ?? null }
        function toggle(id) { const d = find(id); if (!d) return; if (d.connected) d.disconnect(); else if (d.paired) d.connect(); else { d.trusted = true; d.pair() } }
        function forget(id) { find(id)?.forget() }
        function trust(id, on) { const d = find(id); if (d) d.trusted = on }        // it may connect by itself
    }

    // ── music ──
    readonly property QtObject media: QtObject {
        readonly property var player: Mpris.players.values.find(p => p.isPlaying) ?? Mpris.players.values[0] ?? null
        readonly property bool present: player !== null && player.trackTitle !== ""
        readonly property bool playing: player?.isPlaying ?? false
        readonly property string title: player?.trackTitle ?? ""
        readonly property string artist: player?.trackArtist ?? ""
        readonly property string album: player?.trackAlbum ?? ""
        // some players give the smallest picture there is: the same one, of a size that can be shown
        readonly property string cover: (player?.trackArtUrl ?? "").replace(/(i\.scdn\.co\/image\/ab67616d0000)(4851|1e02)/, "$1b273").replace(/(i\.ytimg\.com\/.*\/)(default|mqdefault|sddefault)\.jpg/, "$1hqdefault.jpg")
        readonly property string app: player?.identity ?? ""
        readonly property real length: player?.lengthSupported ? player.length : 0      // segundos
        readonly property bool canSeek: length > 0 && (player?.canSeek ?? false)
        readonly property bool canToggle: player?.canTogglePlaying ?? false
        readonly property bool canNext: player?.canGoNext ?? false
        readonly property bool canPrevious: player?.canGoPrevious ?? false
        function position() { return player?.positionSupported ? player.position : 0 }  // queried: it does not emit updates on its own
        function seek(s) { if (canSeek) player.position = s }
        function toggle() { if (player?.canTogglePlaying) player.togglePlaying() }
        function next() { if (player?.canGoNext) player.next() }
        function previous() { if (player?.canGoPrevious) player.previous() }
        readonly property bool canShuffle: (player?.shuffleSupported ?? false) && player.canControl
        readonly property bool shuffle: canShuffle && player.shuffle
        function toggleShuffle() { if (canShuffle) player.shuffle = !player.shuffle }
        readonly property bool canRepeat: (player?.loopSupported ?? false) && player.canControl
        readonly property string repeat: !canRepeat || player.loopState === MprisLoopState.None ? "" : player.loopState === MprisLoopState.Track ? "one" : "all"
        function nextRepeat() { if (canRepeat) player.loopState = repeat === "" ? MprisLoopState.Playlist : repeat === "all" ? MprisLoopState.Track : MprisLoopState.None }
        readonly property bool canRaise: player?.canRaise ?? false
        function raise() { if (player?.canRaise) player.raise() }
    }
    // Desktop services from Plasma (e.g. kded6's microphone indicator) duplicate what NakarOS's own bar shows
    function ownService(it) {
        const id = String(it?.id ?? "").toLowerCase(), icon = String(it?.icon ?? "").toLowerCase()
        return id.includes("microphone") || (/^kded6?$/.test(id) && (icon.includes("mic") || icon.includes("audio-input")))
            || /^org\.kde\.plasma\.(volume|networkmanagement|bluetooth|battery|clipboard|notifications|keyboardlayout)/.test(id)
            || id === "klipper" || icon.includes("microphone-sensitivity") || icon.includes("audio-input-microphone")
    }
    readonly property var tray: SystemTray.items.values.filter(it => !ownService(it))

    // ── how busy it is: measured every two seconds, only while somebody watches ──
    readonly property QtObject load: QtObject {
        readonly property var data: root.service.state.load ?? ({})
        readonly property bool present: data.present === true
        readonly property real cpu: data.cpu ?? 0
        readonly property real memory: data.memory ?? 0
        readonly property int temperature: data.temperature ?? 0        // of the processor, in degrees; 0 if it does not say
        property var watchers: []
        function watch(who, on) { const rest = watchers.filter(w => w !== who); watchers = on ? rest.concat([who]) : rest }
    }
    Binding { target: root.service; property: "measuring"; value: root.load.watchers.length > 0 }
    // What is worth warning about: `hot` (degrees; 0, it is not) and `disks` running out of space ({path, free, size, level: 10 or 5}). While somebody watches
    readonly property var warnings: service.state.warnings ?? ({})
    readonly property QtObject locks: QtObject {
        readonly property var data: root.service.state.locks ?? ({})
        readonly property bool present: data.present === true
        readonly property bool caps: data.caps === true
        readonly property bool num: data.num === true
        property var watchers: []
        function watch(who, on) { const rest = watchers.filter(w => w !== who); watchers = on ? rest.concat([who]) : rest }
    }
    Binding { target: root.service; property: "locking"; value: root.locks.watchers.length > 0 }
    readonly property QtObject about: QtObject {
        readonly property string user: Quickshell.env("USER") ?? ""
        readonly property string host: hostFile.text().trim()
        readonly property string kernel: (/^[\d.]+/.exec(kernelFile.text()) ?? [""])[0]
    }
    FileView { id: hostFile; path: "/proc/sys/kernel/hostname"; blockLoading: true; printErrors: false }
    FileView { id: kernelFile; path: "/proc/sys/kernel/osrelease"; blockLoading: true; printErrors: false }

    // ── handled by `nakar service` ──
    readonly property QtObject night: QtObject {
        readonly property var data: root.service.state.nightlight ?? ({})
        readonly property bool present: data.present === true
        readonly property bool on: data.on === true
        readonly property int temperature: data.temperature ?? 4500
        // The hours it follows, "20:00" and "07:00"; empty if it is on all the time
        readonly property string from: data.from ?? ""
        readonly property string to: data.to ?? ""
        function toggle() { root.service.call("nightlight.set", {on: !on}) }
        function set(t) { root.service.call("nightlight.set", {on: true, temperature: Math.round(t)}) }
    }
    readonly property QtObject awake: QtObject {
        readonly property bool present: root.service.state.awake?.present === true
        readonly property bool on: root.service.state.awake?.on === true
        function toggle() { root.service.call("session.awake", {on: !on}) }
    }
    readonly property QtObject clipboard: QtObject {
        readonly property bool present: root.service.state.clipboard?.present === true
        readonly property var entries: root.service.state.clipboard?.entries ?? []     // {id, kind, preview, thumb, starred, ts, size}
        function copy(id) { root.service.call("clipboard.copy", {entry: id}) }
        function star(id, on) { root.service.call("clipboard.star", {entry: id, starred: on}) }
        function remove(id) { root.service.call("clipboard.delete", {entry: id}) }
        function clear() { root.service.call("clipboard.clear", {}) }
    }
    readonly property QtObject session: QtObject {
        readonly property var can: Object.assign({suspend: true, hibernate: false, lock: true}, root.service.state.session)
        function go(what, now) { root.service.call("session." + what, now ? {now: true} : {}) }      // lock, suspend, hibernate, logout, reboot, shutdown
    }
    Connections {
        target: root.service
        function onFailed(what, error) { if (what === "network.hotspot") { root.hotspot.busy = false; root.hotspot.wrong = error || qsTr("Couldn't do that") } else root.said(what.startsWith("session.") ? qsTr("Couldn't do that: %1").arg(error || qsTr("not supported on this system")) : error) }
    }
    function snapshot() {
        return {sound: sound.present, battery: battery.present, network: network.present, bluetooth: bluetooth.present, brightness: brightness.present, media: media.title}
    }
}

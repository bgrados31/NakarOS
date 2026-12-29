//@ pragma AppId org.nakar.installer
import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Services.UPower
import Nakar.Parts
import "nacre" as Nacre
import "Languages.js" as Languages
import "Share.js" as Share

// The installer: one decision per screen. It only looks until "Install" is pressed in the summary; `nakar installer` (rust/installer) does the work,
// as administrator, and leaves its progress in a file: closing or reopening this window does not stop it.
AppWindow {
    id: win
    title: qsTr("Install NakarOS")
    implicitWidth: 1200; implicitHeight: 800
    minimumSize: Qt.size(720, 520)
    fullscreen: !Quickshell.env("NAKAR_INSTALLER_RUN")

    // Which card to use is only asked when there are two. The last three are not questions
    readonly property var pages: ["language", "place", "keyboard", "connection", "computer"].concat(computer && computer.two ? ["cards"] : [], ["programs", "disk", "you", "summary", "install", "done", "failed"])
    readonly property int asked: pages.length - 3
    property int step: 0
    property int reached: 0                // how far one has got: going back to change something does not undo the rest
    property bool returning: false         // came from the summary to change one thing: from here one goes straight back
    onStepChanged: if (step < asked) reached = Math.max(reached, step)
    readonly property string page: pages[step] || "language"
    readonly property string run: Quickshell.env("NAKAR_INSTALLER_RUN") || "/run/nakar"      // the tests use another folder

    // ── what the person chooses ──
    property string tongue: Languages.own(Qt.locale().name)
    property string zone: ""
    property bool ownZone: false           // chosen, not guessed
    property string formats: ""            // empty: those of the country
    property string layout: Languages.keyboard(tongue)
    property string variant: ""
    property bool ownLayout: false
    property string tried: ""              // what was written to try it
    property bool nvidia: true             // its maker's driver, if there is one for this card
    property bool power: false             // the powerful card for everything
    property bool calm: false              // the powerful card stays off
    property string drive: ""
    property string way: ""                // beside · erase · replace · own
    property string piece: ""              // with "replace", the system that leaves
    property real share: 0.5               // how much of what Windows can give goes to NakarOS
    property bool encrypt: false
    property string person: ""
    property string user: ""               // how it signs in: from the name
    property string secret: ""
    property string again: ""
    property string host: "nakaros"        // what the computer is called
    property string color: "coral"         // the person's own: their picture, and their Nako
    property string photo: ""              // that picture, drawn by the screen
    property var programs: ["org.libreoffice.LibreOffice", "org.mozilla.thunderbird", "org.videolan.VLC"]      // by the name Flathub gives them

    // ── what the computer says ──
    property var places: ({ cities: [], formats: [], layouts: [], spoken: ["en"] })
    property var computer: null            // null while looking
    property var disks: null               // null while looking
    property bool blind: false             // it could not look
    property bool efi: true
    property real tight: 0
    readonly property Air air: Air { looks: win.visible && win.page === "connection" }
    readonly property bool online: air.connected || guess.found
    readonly property bool plugged: !UPower.onBattery
    readonly property var city: places.cities.find(c => c.zone === zone) || null
    readonly property var disk: disks ? disks.find(d => d.path === drive) || null : null
    readonly property var ways: disk ? disk.ways : ({})
    readonly property var room: ways.beside || null
    readonly property var leaves: way !== "replace" ? null : (ways.replace || []).find(r => r.path === piece) || (ways.replace && ways.replace.length === 1 ? ways.replace[0] : null)
    readonly property var windows: disk ? disk.parts.find(p => p.kind === "windows") || null : null
    readonly property bool anyWindows: (disks || []).some(d => d.parts.some(p => p.kind === "windows" && !(d === disk && (way === "erase" || leaves && leaves.path === p.path || way === "own" && leave.includes(p.path)))))
    // Sharing it out by hand (Share.js): the partitions that leave and the spaces that are made
    property var leave: []
    property var spaces: []
    /// The spaces, with the one at `i` of so many GB
    function shared(i, gb) { return Share.resized(disk, leave, spaces, i, gb * Share.GIB); }
    readonly property bool byHand: efi && !!disk && disk.size >= tight
    readonly property string askew: way === "own" && disk ? Share.wrong(disks, disk, leave, spaces) : ""
    readonly property real mine: !disk ? 0 : way === "beside" ? (room ? room.least + (room.most - room.least) * share : 0)
        : way === "erase" ? disk.size : way === "replace" ? (leaves ? leaves.size : 0) : spaces.reduce((n, s) => n + s.size, 0)
    // The language with its country, if the system has it
    readonly property string locale: Languages.locale(tongue, city ? city.code : "", places.formats)
    readonly property string written: formats || locale

    // ── the clock there ──
    property int offset: -new Date().getTimezoneOffset()
    property var now: new Date()
    readonly property var there: new Date(now.getTime() + (offset + now.getTimezoneOffset()) * 60000)
    Timer { interval: 1000; running: win.visible && win.step < win.asked; repeat: true; onTriggered: win.now = new Date() }
    Process {
        id: clock
        command: ["date", "+%z"]
        stdout: StdioCollector { onStreamFinished: { const m = text.trim().match(/^([+-])(\d\d)(\d\d)$/); if (m) win.offset = (m[1] === "-" ? -1 : 1) * (Number(m[2]) * 60 + Number(m[3])); } }
    }
    onZoneChanged: { clock.running = false; clock.environment = { TZ: zone }; clock.running = true; }

    // ── installing ──
    property real progress: 0
    property string stage: "start"
    property real began: 0
    property real left: -1                 // minutes, when it can be known
    property bool later: false             // the graphics driver could not be downloaded
    property var missing: []               // nor these programs
    property var failure: null             // { error, detail }

    readonly property string problem: page === "place" ? (city ? "" : qsTr("Choose your city"))
        : page === "disk" ? (!disks ? blind ? qsTr("The disks could not be read") : qsTr("Looking at your disks…") : !disk ? qsTr("There is no disk to install on") : !way || way === "replace" && !leaves ? qsTr("Choose where to put it") : askew ? ({ old: qsTr("This disk can only be used whole: remove everything on it"), root: qsTr("A space for the system is missing"), start: qsTr("A space for the startup is missing"), tight: qsTr("Some space is too small") })[askew] : "")
        : page === "you" ? (!person.trim() ? qsTr("Write your name")
            : !user ? qsTr("The name needs some letter from A to Z")
            : secret.length < 4 ? qsTr("The password needs at least 4 characters")
            : secret !== again ? qsTr("Repeat the password")
            : !/^[A-Za-z0-9]([A-Za-z0-9-]{0,61}[A-Za-z0-9])?$/.test(host) ? qsTr("The computer's name only takes letters, numbers, and dashes") : "") : ""

    function go(n) { returning = false; step = Math.max(0, Math.min(asked - 1, n)); }
    function show(name) { const n = pages.indexOf(name); if (n < 0) return; step = n; if (step >= asked) reached = asked - 1; }
    function change(name) { show(name); returning = true; }
    function next() {
        if (page === "done") Quickshell.execDetached(["systemctl", "reboot"]);
        else if (page === "failed") { failure = null; look(); show("disk"); }
        else if (page === "summary") sure();
        else if (page !== "install" && !problem) { if (returning) { returning = false; show("summary"); } else go(step + 1); }
    }
    signal sure()                          // the face asks before anything is erased
    // "Ángel Ruiz" signs in as "angel". Some names already mean something on the system
    function login(name) { const n = name.trim().split(/\s+/)[0].normalize("NFD").replace(/[^A-Za-z0-9]/g, "").toLowerCase().replace(/^\d+/, "").slice(0, 30); return ["root", "nixos", "nobody", "wheel", "users", "audio", "video", "input", "disk", "render"].includes(n) ? n + "1" : n; }
    onPersonChanged: user = login(person)
    mayClose: () => page !== "install"

    Loader { id: words; active: false; source: "Tongue.qml" }
    function speak(code) { tongue = code; words.active = true; if (words.item) words.item.speak(code); }

    // What the screen says and what the keys write are always the same: it is applied from the start, not only when it is changed
    function type(id, which) { layout = id; variant = which || ""; keys.running = false; keys.running = true; draw(); }
    Process { id: keys; command: win.nakar("settings", "input", "apply", JSON.stringify({ keyboard: { layouts: [win.layout], variants: [win.variant] } })) }
    Component.onCompleted: type(layout, variant)
    onCityChanged: if (city && !ownLayout && layout !== city.layout) type(city.layout, "")
    // The keyboard as it is printed: { rows: [[{ code, low, high, alt }]] }
    property var printed: null
    property var drawn: ({})
    function draw() { const id = layout + "|" + variant; if (drawn[id]) printed = drawn[id]; else { sketch.running = false; sketch.running = true; } }
    Process {
        id: sketch
        command: win.nakar("installer", "keyboard", win.layout, win.variant)
        stdout: StdioCollector { onStreamFinished: { try { const v = JSON.parse(text); win.drawn[v.layout + "|" + v.variant] = v; if (v.layout === win.layout && v.variant === win.variant) win.printed = v; } catch (e) { win.printed = null; } } }
    }

    Process {
        id: listing
        running: true
        command: win.nakar("installer", "places")
        stdout: StdioCollector { onStreamFinished: { try { win.places = JSON.parse(text); } catch (e) { console.warn("Could not read the cities", e); } guess.running = true; } }
    }
    Process {
        id: guess
        property bool found: false
        command: win.nakar("installer", "place")
        stdout: StdioCollector { onStreamFinished: { try { const z = JSON.parse(text).zone; if (z) { guess.found = true; if (!win.ownZone && win.places.cities.some(c => c.zone === z)) win.zone = z; } } catch (e) {} } }
    }
    // Joined a network with the installer already open: it can find out now
    onOnlineChanged: if (online && !guess.found && places.cities.length) guess.running = true

    Process {
        id: self
        running: true
        command: win.nakar("installer", "computer")
        stdout: StdioCollector { onStreamFinished: { try { win.computer = JSON.parse(text); win.power = win.computer.two && !win.computer.laptop; } catch (e) { win.computer = { name: "", processor: "", memory: 0, laptop: false, cards: [], parts: [], nvidia: false, two: false }; } } }
    }
    function look() { disks = null; blind = false; reading.running = false; reading.running = true; }
    Process {
        id: reading
        running: true
        command: ["pkexec"].concat(win.nakar("installer", "disks"))
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    const r = JSON.parse(text), before = win.drive;
                    win.efi = r.efi; win.tight = r.tight; win.disks = r.disks;
                    const at = r.disks.find(d => d.path === before) || r.disks.find(d => d.ways.beside) || r.disks.find(d => d.ways.erase && !d.external) || r.disks[0];
                    win.pick(at ? at.path : "");
                } catch (e) { win.blind = true; }
            }
        }
    }
    function pick(path) {
        drive = path; piece = ""; leave = []; spaces = [];
        // What erases is never chosen on its own, except on a disk with nothing on it
        way = room ? "beside" : disk && !disk.parts.length && ways.erase ? "erase" : "";
    }

    function install() {
        const answers = {
            disk: { disk: drive, seal: disk.seal, way: way, piece: piece, size: Math.round(mine), encrypt: encrypt && way !== "own", leave: way === "own" ? leave : [], spaces: way === "own" ? spaces : [] },
            person: { name: person.trim(), user: user, host: host, password: secret, color: color, photo: photo, zone: zone, locale: locale + ".UTF-8", formats: written + ".UTF-8", layout: layout, variant: variant },
            computer: { nvidia: computer.nvidia && nvidia && !calm, power: computer.two && power && !calm, calm: !!computer.calm && calm },
            programs: programs
        };
        progress = 0; stage = "start"; left = -1; began = Date.now(); failure = null; missing = [];
        work.answers = JSON.stringify(answers); state.old = state.pid;
        show("install");
        work.running = true;
    }
    Process {
        id: work
        property string answers: ""
        stdinEnabled: true
        onStarted: { write(answers); answers = ""; stdinEnabled = false; }
        // Closing the lid or leaving it alone must not put it to sleep halfway
        command: ["pkexec", "systemd-inhibit", "--what=sleep:idle:handle-lid-switch", "--who=NakarOS", "--why=Installing"].concat(win.nakar("installer", "install"))
        stderr: StdioCollector { id: complaint }
        onExited: code => { stdinEnabled = true; state.reload(); if (code && win.page === "install" && !win.failure) late.start(); }
    }
    // It ended without saying why: not even the file with the progress
    Timer { id: late; interval: 1500; onTriggered: if (win.page === "install") win.fail({ error: "other", detail: complaint.text.trim() }) }
    function fail(v) { failure = v; show("failed"); }

    FileView {
        id: state
        path: win.run + "/installer.json"
        property int pid: 0                // who wrote it, and who wrote the one of an earlier attempt
        property int old: 0
        printErrors: false
        onLoaded: {
            let v; try { v = JSON.parse(text()); } catch (e) { return; }
            pid = v.pid;
            if (win.page !== "install") {
                // This window was closed and opened again while it worked
                if (v.state === "working" && win.step === 0) { win.began = 0; alive.pid = v.pid; alive.running = true; }
                return;
            }
            if (v.pid === old) return;
            if (v.state === "failed") { win.fail(v); return; }
            win.stage = v.stage; win.progress = v.done;
            const spent = (Date.now() - win.began) / 60000;
            win.left = win.began && ["copy", "programs"].includes(v.stage) && v.done > 0.15 && spent > 0.3 ? Math.max(1, Math.ceil(spent * (1 - v.done) / v.done)) : ["copy", "programs"].includes(v.stage) ? win.left : -1;
            if (v.state === "done") { win.later = !!v.later; win.missing = v.missing || []; win.progress = 1; win.show("done"); }
        }
    }
    Process { id: alive; property int pid: 0; command: ["test", "-d", "/proc/" + pid]; onExited: code => { if (!code) win.show("install"); } }
    Timer { interval: 600; running: win.page === "install"; repeat: true; onTriggered: state.reload() }

    IpcHandler {
        target: "installer"
        function open(page: string): void { win.show(page); }
        function put(what: string, value: string): void { win[what] = typeof win[what] === "number" ? Number(value) : typeof win[what] === "boolean" ? value === "true" : value; }
        function speak(code: string): void { win.speak(code); }
        function pick(path: string): void { win.pick(path); }
        function next(): void { win.next(); }
        function install(): void { win.install(); }
        function status(): string {
            return JSON.stringify({ page: win.page, problem: win.problem, mine: Math.round(win.mine), zone: win.zone, layout: win.layout, locale: win.locale, formats: win.written, way: win.way, drive: win.drive, disks: win.disks ? win.disks.length : -1,
                user: win.user, tried: win.tried, tongue: win.tongue, progress: win.progress, stage: win.stage, error: win.failure ? win.failure.error : "" });
        }
    }
    Shortcut { sequence: "Alt+Right"; onActivated: win.next() }
    Shortcut { sequence: "Alt+Left"; enabled: win.step < win.asked; onActivated: win.go(win.step - 1) }

    Nacre.Face { app: win }
}

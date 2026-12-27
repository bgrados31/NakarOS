// The installer in NakarOS: a single scene that fills the screen, with one decision in it. The pearl becomes whatever is being chosen, and Nako lives on it.
// What is on top is measured on a sheet at least 1000 by 720 (`sheet`), and the whole of it grows or shrinks with the screen.
import QtQuick
import Quickshell
import Nakar.Parts
import Nakar.Nako
import "Ink.js" as Ink
import "../Languages.js" as Languages
import "../Shop.js" as Shop
import "../map/Zones.js" as Zones

Rectangle {
    id: face
    required property var app
    anchors.fill: parent
    color: Ink.night
    readonly property real k: Math.max(0.4, Math.min(1.5, width / 1000, height / 720))
    readonly property alias pearl: pearl
    readonly property alias orbit: orbit
    property real zoom: 1                // of the globe
    readonly property string page: app.page

    // ── the steps ──
    readonly property var names: ({
        language: ["globe", qsTr("Language")], place: ["place", qsTr("Region", "installer")], keyboard: ["keyboard", qsTr("Keyboard")], connection: ["wifi", qsTr("Internet")], computer: ["bolt", qsTr("Drivers")], cards: ["desktop", qsTr("Graphics", "installer")],
        programs: ["store", qsTr("Programs", "installer")], disk: ["drive", qsTr("Disk")], you: ["person", qsTr("Account")], summary: ["list", qsTr("Summary")]
    })
    readonly property var steps: app.pages.slice(0, app.asked).map(id => ({ id: id, icon: names[id][0], name: names[id][1] }))
    readonly property var titles: {
        const c = app.computer, two = !!c && c.nvidia, d = app.disk, n = app.programs.length;
        return ({
            language: ["", ""],
            place: [qsTr("Where are you?"), qsTr("Turn the world and touch your city, or search for it")],
            keyboard: [qsTr("Try your keyboard"), ""],
            connection: app.air.connected ? [qsTr("You have internet"), qsTr("Your drivers and programs will be downloaded while installing")] : [qsTr("Connect to the internet"), qsTr("It brings your drivers and programs. You can also go on without it")],
            computer: !orbit.all ? [qsTr("Checking your computer"), qsTr("One moment")] : !two ? [qsTr("Everything works"), qsTr("NakarOS already brings every driver your computer needs")]
                : app.nvidia ? [qsTr("Only one driver is missing"), app.air.connected ? qsTr("The one for your NVIDIA is downloaded while installing. The rest already works") : qsTr("The one for your NVIDIA will be added when there is internet. The rest already works")] : [qsTr("Everything works"), qsTr("With what NakarOS already brings")],
            cards: [qsTr("Which graphics card do you want to use?"), qsTr("Your computer has two")],
            programs: [qsTr("Choose your programs"), !n ? qsTr("NakarOS already brings the basics. Add whatever you like") : app.air.connected ? qsTr("%1 chosen, about %2 to download").arg(n).arg(weight(Shop.size(app.programs))) : qsTr("%1 chosen. They need internet: without it, you will find them in the Store").arg(n)],
            disk: !app.disks ? [qsTr("Where do we install it?"), app.blind ? qsTr("The disks could not be read") : qsTr("Looking at your disks…")] : !d ? [qsTr("There is no disk to install on"), qsTr("No disk was found besides the USB")]
                : app.way === "piece" ? [qsTr("Which one is for NakarOS?"), qsTr("What is inside is erased; the others are not touched")] : [qsTr("Where do we install it?"), app.disks.length > 1 ? "" : qsTr("On your disk %1").arg(diskLine(d))],
            you: [qsTr("Your account"), ""],
            summary: [first ? qsTr("All set, %1").arg(first) : qsTr("All set"), app.plugged ? qsTr("Nothing changes on your computer until you press Install") : qsTr("You are on battery: plug it in before installing")],
            install: [qsTr("Installing NakarOS"), doing[app.stage] || ""],
            done: [qsTr("NakarOS is ready"), app.anyWindows ? qsTr("Restart and take out the USB when the screen turns off. When it starts, you can choose NakarOS or Windows") : qsTr("Restart and take out the USB when the screen turns off")],
            failed: [qsTr("It could not be finished"), app.failure ? whys[app.failure.error] || qsTr("Something unexpected happened. You can try again") : ""]
        })[shown] || ["", ""];
    }
    readonly property string first: { const n = app.person.trim().split(/\s+/)[0]; return n.length > 14 ? n.slice(0, 13) + "…" : n; }
    function weight(mb) { return mb >= 950 ? qsTr("%1 GB").arg(Number(mb / 1000).toLocaleString(Qt.locale(), "f", 1)) : qsTr("%1 MB").arg(mb); }
    readonly property var doing: ({ start: qsTr("Getting ready"), shrink: qsTr("Making room next to Windows"), disk: qsTr("Preparing the disk"), recipe: qsTr("Writing down your choices"), copy: qsTr("Copying the system"), boot: qsTr("Preparing the start-up menu"), finish: qsTr("Last details"), programs: qsTr("Adding your programs") })
    readonly property var whys: ({
        changed: qsTr("The disk is not as it was when you chose. Look at it again before continuing; nothing has been touched."),
        gone: qsTr("The disk is no longer there. Check that it is connected; nothing has been touched."),
        shrink: qsTr("Windows could not make room. It has been left as it was: start it once, choose Restart, and try again."),
        disk: qsTr("The disk could not be prepared. If it happens again, the disk may be failing."),
        copy: qsTr("The system could not be copied whole. The USB may be damaged or the disk full. You can try again."),
        finish: qsTr("The system was copied, but the last step failed. You can try again.")
    })

    // ── keyboards ──
    function board(layout, variant) {
        const l = app.places.layouts.find(l => l.id === layout), v = l && variant ? l.variants.find(v => v.id === variant) : null, name = v ? v.name : l ? l.name : layout, said = ((app.places.keyboards || {})[app.tongue] || {})[name] || name;
        return said.charAt(0).toUpperCase() + said.slice(1);
    }
    // The one of the country, the one of the language, and the American one
    readonly property var usual: {
        const o = [], add = (id, variant) => { if (id && !o.some(k => k.id === id && k.variant === variant) && app.places.layouts.some(l => l.id === id)) o.push({ id: id, variant: variant }); };
        add(app.layout, app.variant); if (app.city) add(app.city.layout, ""); if (app.tongue === "es") add("latam", ""); add(Languages.keyboard(app.tongue), ""); add("us", "");
        return o;
    }

    // ── places ──
    function country(c) { const ours = (app.places.countries || {})[app.tongue]; if (ours && ours[c.code]) return ours[c.code]; const l = app.tongue.split("-")[0] + "_" + c.code; return app.places.formats.includes(l) ? Qt.locale(l).nativeTerritoryName : c.country; }
    readonly property string hour: app.there.toLocaleTimeString(Qt.locale(app.written), Locale.ShortFormat)

    // ── the disk ──
    function gb(n) { return Math.round(n / 1073741824); }
    function diskName(d) { return d.name || qsTr("Disk"); }
    function diskLine(d) { return diskName(d) + ", " + qsTr("%1 GB").arg(gb(d.size)); }
    function systemName(path) { const p = app.disk ? app.disk.parts.find(p => p.path === path) : null; return p ? p.name || "Linux" : ""; }      // untranslated
    readonly property string old: app.leaves ? systemName(app.leaves.path) : ""
    // Replacing is only another way when something else would stay
    function keeps(r) { return app.disk.parts.some(p => !r.remove.includes(p.number) && (p.kind === "data" || p.kind === "linux" || p.kind === "windows")); }
    readonly property var options: !app.disk ? [] : [
        { id: "beside", name: app.windows ? qsTr("Next to Windows") : qsTr("In the unused space"), what: app.windows ? qsTr("You choose which one to open when you turn it on") : qsTr("Nothing you have is touched"), shown: !!app.room },
        ...(app.ways.replace || []).filter(keeps).map(r => ({ id: "replace", path: r.path, name: qsTr("Replace %1").arg(systemName(r.path)), what: qsTr("Your other partitions stay"), shown: true })),
        { id: "erase", name: qsTr("The whole disk"), what: app.disk.parts.length ? qsTr("What there is now is erased") : qsTr("It is empty: nothing gets lost"), shown: app.ways.erase },
        { id: "piece", name: qsTr("My way"), what: qsTr("You choose the partition"), shown: app.byHand }
    ].filter(o => o.shown)
    // What gets lost, if anything: its name
    readonly property string loses: !app.disk ? "" : app.way === "erase" ? app.disk.parts.length ? app.windows ? "Windows" : diskName(app.disk) : "" : app.way === "replace" ? old : app.way === "piece" && !app.piece.startsWith("free:") ? pieceName(app.pieces.find(p => p.id === app.piece) || { kind: "data", name: "" }) : ""      // untranslated: Windows
    function pieceName(p) { return p.kind === "free" ? qsTr("Unused space") : p.kind === "efi" ? qsTr("Startup", "installer") : p.kind === "recovery" ? qsTr("Windows recovery") : p.kind === "reserved" ? qsTr("Reserved") : p.name || qsTr("Files"); }
    readonly property var trouble: {
        if (!app.disk || app.room || !app.disk.parts.length || app.way === "piece") return null;
        return ({
            hibernated: { title: qsTr("Windows is only half turned off"), text: qsTr("To keep it, start Windows, choose Restart (not Shut down), and start again from the USB.") },
            dirty: { title: qsTr("Windows needs to check its disk"), text: qsTr("To keep it, start Windows once, let it finish, choose Restart, and come back.") },
            bitlocker: { title: qsTr("Windows has this disk locked with BitLocker"), text: qsTr("To keep it, turn off device encryption in Windows (Settings, Privacy and security), wait until it finishes, and come back.") },
            room: { title: qsTr("There is not enough room to keep what you have"), text: qsTr("NakarOS needs 20 GB. You can free up space in Windows and come back.") },
            old: { title: qsTr("From here it can only use the whole disk"), text: qsTr("The computer started in its old mode. To keep Windows, restart, open the boot menu, and choose the USB that says UEFI.") },
            small: { title: qsTr("This disk is too small"), text: qsTr("NakarOS needs 20 GB.") }
        })[app.ways.reason] || null;
    }
    // The border between the two systems can be moved: from 0 to 1 across what they share
    readonly property bool grip: app.way === "beside" && !!app.room && app.room.most > app.room.least
    readonly property real shared: !app.disk ? 1 : app.way === "beside" && !!app.room && !app.room.from.startsWith("free:") ? (app.disk.parts.find(p => p.path === app.room.from) || app.disk).size : app.disk.size
    function shareTo(mine) { app.share = Math.max(0, Math.min(1, (mine - app.room.least) / (app.room.most - app.room.least))); }
    function drag(at) { shareTo((1 - at) * shared); }

    // ── the password ──
    readonly property real strength: { const p = app.secret; if (!p) return 0; const kinds = [/[a-z]/, /[A-Z]/, /\d/, /[^\w]/].filter(x => x.test(p)).length; return Math.min(1, p.length / 12 * 0.7 + (kinds - 1) * 0.15); }

    // ── from one step to the next: what leaves goes one way and what comes, comes from the other ──
    property string shown: app.page
    property int came: app.step
    property real slide: 0
    property real clear: 1
    onPageChanged: { const way = app.step < came ? -1 : 1; came = app.step; steps0.open = false; if (Theme.plain) { shown = page; return; } turn.stop(); leave.to = -26 * way; arrive.from = 46 * way; turn.start(); }
    SequentialAnimation {
        id: turn
        ParallelAnimation { NumberAnimation { target: face; property: "clear"; to: 0; duration: 130 } NumberAnimation { id: leave; target: face; property: "slide"; duration: 130; easing.type: Easing.InCubic } }
        ScriptAction { script: { face.shown = face.page; pearl.wake(); } }
        ParallelAnimation { NumberAnimation { target: face; property: "clear"; to: 1; duration: 340 } NumberAnimation { id: arrive; target: face; property: "slide"; to: 0; duration: 480; easing.type: Easing.OutCubic } }
    }
    readonly property var files: ({ language: "StepLanguage", place: "StepPlace", keyboard: "StepKeyboard", connection: "StepInternet", computer: "StepDrivers", cards: "StepCards", programs: "StepPrograms", disk: "StepDisk", you: "StepYou", summary: "StepSummary", install: "StepInstall", done: "StepDone", failed: "StepFailed" })

    // ── where the pearl is at each step, and what it is ──
    readonly property var shape: {
        const w = sheet.width, h = sheet.height, low = Math.max(h, w * 0.5) * 0.9, horizon = { cx: w / 2, cy: h * 0.83 + low, r: low, dim: 0.8 };
        return Object.assign({ dim: 0 }, ({
            language: { cx: w / 2 - 230, cy: h * 0.53, r: h * 0.25 }, place: { cx: w / 2, cy: h * 0.545, r: h * 0.3 * zoom }, keyboard: horizon, connection: { cx: w / 2, cy: h * 0.275, r: h * 0.062 }, computer: { cx: w / 2, cy: h * 0.42, r: h * 0.082 },
            cards: { cx: w / 2, cy: h * 0.33, r: h * 0.05 }, programs: horizon, disk: app.way === "piece" ? horizon : { cx: w / 2, cy: stage.item?.middle ?? h * 0.42, r: stage.item?.radius ?? h * 0.17 }, you: { cx: w / 2 - 230, cy: h * 0.42, r: h * 0.135 },
            summary: { cx: w / 2, cy: h * 0.285, r: h * 0.062 }, install: { cx: w / 2, cy: h * 0.49, r: h * 0.25 }, done: { cx: w / 2, cy: h * 0.53, r: h * 0.19 }, failed: { cx: w / 2, cy: h * 0.33, r: h * 0.08 }
        })[page]);
    }

    Item {
        id: sheet
        width: face.width / face.k; height: face.height / face.k
        scale: face.k; transformOrigin: Item.TopLeft
        Pearl {
            id: pearl
            anchors.fill: parent
            cx: face.shape.cx; cy: face.shape.cy; r: face.shape.r; dim: face.shape.dim
            land: face.page === "place" ? 1 : 0
            split: face.page === "disk" && face.shape.dim === 0 && face.app.disk ? 1 : 0
            cut: face.app.way === "erase" ? -0.1 : face.app.disk && !face.app.way ? 1.1 : face.app.disk ? 1 - face.app.mine / face.shared : 0.5
            ring: face.page === "connection" ? 1 : 0; joined: face.app.air.connected ? 1 : 0
            scan: face.page === "computer" && !orbit.all || face.page === "disk" && !face.app.disks && !face.app.blind ? 1 : 0
            grow: face.page === "install" ? 1 : 0; level: 0.1 + 0.9 * face.app.progress; swell: 1.5
            arc: face.page === "you" ? 1 : 0; amount: face.strength
            tint: Ink.tint(face.app.color); tinted: ["you", "summary", "done"].includes(face.page) ? face.app.color === "pearl" ? 0.3 : 0.86 : 0
            busy: face.page === "install" || face.page === "connection" && !face.app.air.connected || scan > 0
            pin: face.app.city ? Qt.point(face.app.city.lon * Math.PI / 180, face.app.city.lat * Math.PI / 180) : Qt.point(0, -2)
            zone: face.app.city ? Zones.zones.indexOf(face.app.city.zone) + 1 : 0
        }
        HoverHandler { onPointChanged: { const p = point.position; pearl.pointer = Qt.point(p.x / sheet.width - 0.5, p.y / sheet.height - 0.5); pearl.wake(); face.look(p.x, p.y); } }

        Orbit { id: orbit; anchors.fill: parent; app: face.app; pearl: pearl; shown: face.page === "computer" || face.page === "cards"; pair: face.page === "cards" }

        // ── Nako ──
        Nako {
            id: crab
            readonly property bool rides: face.page === "install"
            readonly property bool home: ["language", "place", "you", "summary", "install", "done", "failed"].includes(face.page) || face.page === "disk" && face.shape.dim === 0
            // The top of the wave where he is: the same one the shader draws
            readonly property real side: rides ? Math.sin(pearl.time * 0.55) * Math.min(0.34, Math.sqrt(Math.max(0, 1 - Math.pow(pearl.level * 2.1 - 1.05, 2))) * 0.5) : 0
            readonly property real wave: Math.min(1, pearl.level * 2.1 - 1.05 + pearl.swell * (0.034 * Math.sin(side * 5 + pearl.time * 2) + 0.012 * Math.sin(side * 12 - pearl.time * 3.1)))
            property real mix: rides ? 1 : 0
            Behavior on mix { enabled: !Theme.plain; NumberAnimation { duration: 700; easing.type: Easing.InOutCubic } }
            size: face.page === "language" || face.page === "done" ? 84 : rides ? 62 : face.page === "place" ? 68 : 54
            Behavior on size { enabled: !Theme.plain; NumberAnimation { duration: 500 } }
            x: pearl.cx + side * pearl.r * mix - width / 2
            y: pearl.cy - pearl.r * (1 - mix) - wave * pearl.r * mix - height + 3
            opacity: home && y > -size * 0.3 ? 1 : 0; visible: opacity > 0
            Behavior on opacity { enabled: !Theme.plain; NumberAnimation { duration: 260 } }
            live: visible && face.app.visible; settles: !rides; still: Theme.plain
            tone: ["you", "summary", "install", "done"].includes(face.page) ? Ink.tint(face.app.color) : Ink.red
            Behavior on tone { ColorAnimation { duration: 320 } }
            surfing: rides && !Theme.plain
            facing: rides ? Math.cos(pearl.time * 0.55) >= 0 ? 1 : -1 : walk.speed > 0 ? 1 : walk.speed < 0 ? -1 : 1
            pace: rides ? 0 : Math.min(2.4, Math.abs(walk.speed) * 1.7)
            wear: rides ? face.app.stage === "programs" ? ["headphones"] : face.app.stage === "copy" ? ["sun_glasses"] : [] : []
            mood: face.page === "failed" ? "sad" : face.page === "done" ? "joy" : rides ? "happy" : "normal"
        }
        // He walks as fast as the world turns under him, and takes a few more steps when it stops
        QtObject {
            id: walk
            property real last: 0
            property real when: 0
            property real speed: 0
        }
        Connections { target: pearl; function onSpinChanged() { const now = Date.now(), ms = Math.max(8, now - walk.when), v = (pearl.spin.x - walk.last) / ms * 1000; walk.last = pearl.spin.x; if (ms < 200) { if (Math.abs(v) > Math.abs(walk.speed) || v * walk.speed < 0) walk.speed = v; } walk.when = now; slowing.restart(); } }
        Timer { id: slowing; interval: 60; repeat: true; onTriggered: { walk.speed *= 0.8; if (Math.abs(walk.speed) < 0.1) { walk.speed = 0; stop(); } } }
        // On the wave he does not only stand: a jump, a spin, a pose
        Timer { interval: 9000; repeat: true; running: crab.rides && crab.live && !Theme.plain; onTriggered: { const g = ["somersault", "clap", "wink", "laugh", "skip"]; crab.play(g[Math.floor(Math.random() * g.length)]); crab.sign(Math.random() < 0.5 ? "sparks" : "note"); } }
        Rectangle {
            id: bubble
            visible: opacity > 0; opacity: told.text !== "" && face.page === "language" && crab.opacity > 0.5 ? 1 : 0
            Behavior on opacity { NumberAnimation { duration: 220 } }
            x: crab.x + crab.width / 2 - width / 2; y: crab.y - height - 22; width: told.implicitWidth + 34; height: 40; radius: 19; color: Ink.foam
            Rectangle { anchors { horizontalCenter: parent.horizontalCenter; verticalCenter: parent.bottom; verticalCenterOffset: -1 } width: 12; height: 12; rotation: 45; color: Ink.foam }
            Line { id: told; anchors.centerIn: parent; strong: 660; size: 16; color: Ink.deep }
        }

        // ── the title, always in the same place, and the step ──
        Item {
            id: paper
            width: parent.width; height: parent.height; x: face.slide; opacity: face.clear
            Loader { id: stage; anchors.fill: parent; Component.onCompleted: load(); function load() { setSource(face.files[face.shown] + ".qml", { app: face.app, face: face }); } }
            Connections { target: face; function onShownChanged() { stage.load(); } }
            Column {
                anchors.horizontalCenter: parent.horizontalCenter; y: 40; width: parent.width - 340; spacing: 8
                Line { width: parent.width; horizontalAlignment: Text.AlignHCenter; title: true; size: 34; text: face.titles[0] }
                Line { visible: text !== ""; width: parent.width; horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap; quiet: true; size: 16; strong: 520; text: face.titles[1] }
            }
        }

        // ── always there: which step, trying it first, and going on ──
        Pill { id: where; visible: face.app.step < face.app.asked; x: 28; y: 28; tall: 42; label: qsTr("%1 of %2").arg(face.app.step + 1).arg(face.app.asked); after: "chev"; name: qsTr("Steps"); onClicked: steps0.open = !steps0.open }
        Menu0 { id: steps0; x: 28; y: 78; width: 260; rows: face.steps.map((s, i) => ({ id: String(i), name: s.name, on: i === face.app.step, off: i > face.app.reached, done: i < face.app.reached && i !== face.app.step })); onPicked: id => face.app.go(Number(id)) }
        Pill { visible: face.app.fullscreen && (face.app.step < face.app.asked || face.page === "install"); anchors { right: parent.right; rightMargin: 28 } y: 28; tall: 42; label: face.page === "install" ? qsTr("Try NakarOS meanwhile") : qsTr("Try NakarOS first"); onClicked: face.app.minimized = true }
        Row {
            anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 32 } spacing: 12; visible: face.page !== "install"
            Pill { visible: face.app.step > 0 && face.app.step < face.app.asked; icon: "back"; label: qsTr("Back"); onClicked: face.app.go(face.app.step - 1) }
            Pill {
                id: goOn
                kind: face.page === "summary" && face.loses ? "bad" : "go"; enabled: !face.app.problem
                label: face.page === "summary" ? qsTr("Install") : face.page === "done" ? qsTr("Restart") : face.page === "failed" ? qsTr("Try again") : face.app.returning ? qsTr("Done", "installer") : face.page === "connection" && !face.app.air.connected ? qsTr("Go on without internet") : qsTr("Next")
                onClicked: face.app.next()
            }
        }
        // What is missing to go on
        Line { visible: face.app.problem !== "" && face.page === "you"; anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 92 } quiet: true; size: 14; text: face.app.problem }

        // ── the only window: before erasing ──
        Rectangle {
            id: ask
            property bool open: false
            anchors.fill: parent; visible: opacity > 0; opacity: open ? 1 : 0; color: "#a6000c10"; z: 100
            Behavior on opacity { enabled: !Theme.plain; NumberAnimation { duration: 160 } }
            onOpenChanged: if (open) { yes.forceActiveFocus(); face.act("scare"); }
            Keys.onEscapePressed: open = false
            MouseArea { anchors.fill: parent; hoverEnabled: true; onClicked: ask.open = false }
            Rectangle {
                anchors.centerIn: parent; width: 440; height: asked.height + 56; radius: 30; color: Ink.panel; border { width: 1; color: Ink.line }
                MouseArea { anchors.fill: parent }
                Column {
                    id: asked
                    x: 28; y: 28; width: parent.width - 56; spacing: 12
                    Line { width: parent.width; wrapMode: Text.Wrap; title: true; size: 25; text: qsTr("Erase %1?").arg(face.loses) }
                    Line { width: parent.width; wrapMode: Text.Wrap; quiet: true; size: 16; text: face.app.way === "erase" ? qsTr("Everything on this disk is lost: systems, documents, and photos. It cannot be undone.") : qsTr("Everything inside is lost: programs, documents, and photos. It cannot be undone.") }
                    Item { width: 1; height: 4 }
                    Row { anchors.right: parent.right; spacing: 10; Pill { label: qsTr("Cancel"); onClicked: ask.open = false } Pill { id: yes; kind: "bad"; label: qsTr("Erase and install"); onClicked: { ask.open = false; face.begin(); } } }
                }
            }
        }
    }
    Connections { target: face.app; function onSure() { if (face.loses) ask.open = true; else face.begin(); } }

    // The person's picture is this same pearl, with their letter, until they put a photo.
    // It is left in the session's own folder: the installation's belongs to the system, and nobody else writes there
    function begin() { const at = (Quickshell.env("NAKAR_INSTALLER_RUN") || Quickshell.env("XDG_RUNTIME_DIR")) + "/face.png"; portrait.grabToImage(r => { app.photo = r.saveToFile(at) ? at : ""; app.install(); }, Qt.size(512, 512)); }
    Item {
        id: portrait
        width: 256; height: 256; x: -2000
        Pearl { anchors.fill: parent; cx: 128; cy: 128; r: 190; tint: Ink.tint(face.app.color); tinted: face.app.color === "pearl" ? 0.3 : 0.86; held: true }
        Line { anchors.centerIn: parent; title: true; size: 140; color: Ink.deep; text: (face.app.person.trim()[0] || "").toUpperCase() }
    }
    function say(text) { told.text = text; crab.stress("!"); }
    function act(gesture) { crab.play(gesture); }
    function look(x, y) { const dx = x - crab.x - crab.width / 2, dy = y - crab.y - crab.height * 0.3, far = Math.hypot(dx, dy) || 1, much = Math.min(1, far / 90); crab.gaze = Qt.point(dx / far * much, dy / far * much); }
    Connections { target: face.app; function onStepChanged() { if (["done", "install"].includes(face.page)) crab.play("celebrate"); else if (face.page === "summary") crab.play("nod"); } }
}

// The installer in NakarOS: the steps and Nako on the left, a single decision on the right.
import QtQuick
import Quickshell
import Nakar.Parts
import Nakar.Nacre
import Nakar.Nako
import "../Languages.js" as Languages

Shell {
    id: face
    required property var app
    readonly property bool busy: app.page === "install"
    readonly property var steps: [
        { icon: "note", name: qsTr("Language") }, { icon: "place", name: qsTr("Place and time") }, { icon: "keyboard", name: qsTr("Keyboard") }, { icon: "wifi", name: qsTr("Connection") }, { icon: "desktop", name: qsTr("Computer") },
        { icon: "drive", name: qsTr("Disk") }, { icon: "person", name: qsTr("You") }, { icon: "list", name: qsTr("Summary") }
    ]
    readonly property var lines: ({
        language: qsTr("Hi, I'm Nako! We'll have this ready in a few minutes."),
        place: app.city ? app.ownZone ? qsTr("Got it. I'll set the clock.") : qsTr("I think you are around here. Did I get it right?") : qsTr("I don't know where you are. Tell me!"),
        keyboard: ["es", "latam"].includes(app.layout) ? qsTr("Look for your Ñ and your question marks. Do they match?") : qsTr("Try the symbols you use most. Do they match?"),
        connection: app.air.connected ? qsTr("We have internet! That way I'll bring you the best drivers.") : qsTr("With internet I can bring the best drivers. Without it, we install just the same."),
        computer: app.computer && app.computer.two ? qsTr("Two graphics cards! I'll make them take turns.") : qsTr("Nice computer. I already know what it needs."),
        disk: !app.disks ? qsTr("I'm looking at your disks. I only look, I promise.") : app.way === "erase" && !app.disk.parts.length ? qsTr("It is empty: nothing gets lost here.") : app.way === "erase" ? qsTr("Careful: this erases everything on the disk, photos included.") : app.way === "replace" ? qsTr("Careful: whatever is inside is lost.")
            : app.way === "beside" && app.windows ? app.room.from === app.windows.path ? qsTr("Your Windows stays where it is. I only ask it for some room.") : qsTr("There is unused space. I'll go there and touch nothing else.") : qsTr("Where should I settle?"),
        you: qsTr("What should I call you?"),
        summary: qsTr("Check it calmly. I haven't touched anything yet."),
        install: qsTr("Leave it to me. You can go get a coffee."),
        failed: qsTr("I'm sorry. Let's see what happened.")
    })

    // ── languages ──
    readonly property var languages: Languages.offered(app.places.spoken || ["en"], app.places.formats).map(l => ({
        id: l.id, name: Languages.name(l.id), more: Languages.latin(l.id), mark: Languages.name(l.id).slice(0, 2),
        detail: l.full ? qsTr("NakarOS and its programs") : qsTr("The programs and the dates; NakarOS itself, in English"),
        group: l.full ? qsTr("NakarOS speaks it") : qsTr("Only programs and dates")
    }))
    readonly property bool halfway: { const l = languages.find(l => l.id === app.tongue); return !!l && !(app.places.spoken || []).includes(l.id); }

    // ── keyboards ──
    function nameOf(layout, variant) {
        const l = app.places.layouts.find(l => l.id === layout), v = l && variant ? l.variants.find(v => v.id === variant) : null;
        return v ? v.name : l ? l.name : layout;
    }
    readonly property string layoutName: nameOf(app.layout, app.variant)
    // The one of the country, the one of the language, the American one, and the chosen one if it is another
    readonly property var cards: {
        const o = [], add = (id, variant) => { if (id && !o.some(k => k.id === id && k.variant === variant) && (id === app.layout || app.places.layouts.some(l => l.id === id))) o.push({ id: id, variant: variant, name: nameOf(id, variant) }); };
        if (app.city) add(app.city.layout, "");
        const usual = Languages.keyboard(app.tongue);
        if (app.tongue === "es") add("latam", "");
        add(usual, ""); add("us", "");
        if (!o.some(k => k.id === app.layout && k.variant === app.variant)) { if (o.length > 3) o.pop(); add(app.layout, app.variant); }
        return o;
    }

    // ── places and dates ──
    function country(c) { const ours = (app.places.countries || {})[app.tongue]; if (ours && ours[c.code]) return ours[c.code]; const l = app.tongue.split("-")[0] + "_" + c.code; return app.places.formats.includes(l) ? Qt.locale(l).nativeTerritoryName : c.country; }
    function sample(code) { const l = Qt.locale(code); return app.there.toLocaleDateString(l, Locale.ShortFormat) + " · " + Number(1234.5).toLocaleString(l, "f", 2); }
    readonly property string at: app.city ? app.city.city + ", " + country(app.city) : ""
    readonly property string hour: app.there.toLocaleTimeString(Qt.locale(app.written), Locale.ShortFormat)
    readonly property string utc: { const m = Math.abs(app.offset), h = Math.floor(m / 60); return "UTC" + (app.offset < 0 ? "−" : "+") + h + (m % 60 ? ":" + ("0" + m % 60).slice(-2) : ""); }

    // ── the disk ──
    function gb(n) { return Math.round(n / 1073741824); }
    function diskName(d) { return d.name || qsTr("Disk"); }
    function systemName(path) { const p = app.disk ? app.disk.parts.find(p => p.path === path) : null; return p ? p.name || "Linux" : ""; }      // untranslated
    readonly property string old: app.leaves ? systemName(app.leaves.path) : ""
    function wayName(id) { return id === "beside" ? app.windows ? qsTr("Next to Windows") : qsTr("In the unused space") : id === "erase" ? qsTr("Erase everything") : id === "replace" ? qsTr("Replace %1").arg(old) : qsTr("Choose by hand"); }
    readonly property var options: !app.disk ? [] : [
        { id: "beside", icon: "columns", what: app.room && app.windows ? qsTr("Keep both and choose when you turn it on") : qsTr("Nothing you have is touched"), shown: !!app.room },
        { id: "erase", icon: "trash", what: qsTr("The whole disk for NakarOS"), shown: app.ways.erase },
        ...(app.ways.replace || []).map(r => ({ id: "replace", path: r.path, name: qsTr("Replace %1").arg(systemName(r.path)), icon: "refresh", what: qsTr("NakarOS takes its place; other partitions stay"), shown: true })),
        { id: "piece", icon: "sliders", what: qsTr("For those who know their partitions"), shown: app.byHand }
    ].filter(o => o.shown)
    // What was bought, not what the system leaves free: 23.2 is 24
    function memory(mb) { const g = mb / 1024; return g < 3 ? Math.round(g * 10) / 10 : Math.ceil(g / 2) * 2; }
    function pieceName(p) { return p.kind === "free" ? qsTr("Unused space") : p.kind === "efi" ? qsTr("Startup", "installer") : p.kind === "recovery" ? qsTr("Windows recovery") : p.kind === "reserved" ? qsTr("Reserved") : p.name || qsTr("Files"); }
    // Why it cannot go next to Windows, and what can be done about it
    readonly property var trouble: {
        if (!app.disk || app.room || !app.disk.parts.length) return null;
        return ({
            hibernated: { title: qsTr("Windows is only half turned off"), text: qsTr("To keep it, start Windows, choose Restart (not Shut down), and start again from the USB.") },
            dirty: { title: qsTr("Windows needs to check its disk"), text: qsTr("To keep it, start Windows once, let it finish, choose Restart, and come back.") },
            bitlocker: { title: qsTr("Windows has this disk locked with BitLocker"), text: qsTr("To keep it, turn off device encryption in Windows (Settings, Privacy and security), wait until it finishes, and come back.") },
            room: { title: qsTr("There is not enough room to keep what you have"), text: qsTr("NakarOS needs 20 GB. You can free up space in Windows and come back.") },
            old: { title: qsTr("From here it can only use the whole disk"), text: qsTr("The computer started in its old mode. To keep Windows, restart, open the boot menu, and choose the USB that says UEFI.") },
            small: { title: qsTr("This disk is too small"), text: qsTr("NakarOS needs 20 GB.") }
        })[app.ways.reason] || null;
    }
    function piece(p, size) { return { name: pieceName(p), size: size ?? p.size, kind: p.kind === "windows" ? "windows" : p.kind === "free" ? "free" : ["efi", "reserved", "recovery"].includes(p.kind) ? "other" : "data" }; }
    function current(d) {
        const all = d.parts.map(p => ({ start: p.start, it: piece(p) })).concat(d.gaps.map(g => ({ start: g.start, it: piece({ kind: "free", size: g.size }) }))).sort((a, b) => a.start - b.start).map(p => p.it);
        return all.length ? all : [piece({ kind: "free", size: d.size })];
    }
    // How it would be, one way or another; the chosen one is `after`
    function planned(way, which, mine) {
        if (!app.disk) return [];
        const start = { name: qsTr("Startup", "installer"), size: 536870912, kind: "other" }, ours = { name: "NakarOS", size: mine, kind: "nakar" };
        if (way === "erase") return [start, ours];
        const leaves = way === "replace" ? (app.ways.replace || []).find(r => r.path === which) : null;
        const target = way === "beside" ? app.room?.from : leaves ? leaves.path : which, gone = leaves ? app.disk.parts.filter(p => leaves.remove.includes(p.number)).map(p => p.path) : [], o = [];
        for (const p of app.pieces) {
            if (p.kind === "free" && p.id !== target && p.size < 1073741824 || p.id !== target && gone.includes(p.id)) continue;
            if (p.id !== target) o.push(piece(p));
            else if (way === "beside" && p.kind !== "free") o.push(piece(p, p.size - mine), ours);
            else o.push(ours);
        }
        return o;
    }
    function mineIn(way, which) { return way === "beside" ? app.room.least + (app.room.most - app.room.least) * app.share : way === "erase" ? app.disk.size : way === "replace" ? (app.ways.replace.find(r => r.path === which) || { size: 0 }).size : 0; }
    readonly property var after: planned(app.way, app.way === "replace" ? app.leaves?.path : app.piece, app.mine)
    readonly property int grip: app.way === "beside" && app.room && app.room.most > app.room.least ? after.findIndex(p => p.kind === "nakar") : -1
    function shareTo(mine) { app.share = Math.max(0, Math.min(1, (mine - app.room.least) / (app.room.most - app.room.least))); }
    function drag(at) { const p = app.disk.parts.find(p => p.path === app.room.from); shareTo(p.start + p.size - at * app.disk.size); }

    readonly property var doing: ({ start: qsTr("Getting ready"), shrink: qsTr("Making room next to Windows"), disk: qsTr("Preparing the disk"), recipe: qsTr("Writing down your choices"), copy: qsTr("Copying the system"), boot: qsTr("Preparing the start-up menu"), finish: qsTr("Last details") })
    readonly property var whys: ({
        changed: qsTr("The disk is not as it was when you chose. Look at it again before continuing; nothing has been touched."),
        gone: qsTr("The disk is no longer there. Check that it is connected; nothing has been touched."),
        shrink: qsTr("Windows could not make room. It has been left as it was: start it once, choose Restart, and try again."),
        disk: qsTr("The disk could not be prepared. If it happens again, the disk may be failing."),
        copy: qsTr("The system could not be copied whole. The USB may be damaged or the disk full. You can try again."),
        finish: qsTr("The system was copied, but the last step failed. You can try again.")
    })

    Connections {
        target: face.app
        function onSure() {
            const a = face.app;
            if (a.way === "beside" || a.way === "piece" && a.piece.startsWith("free:")) { a.install(); return; }
            if (a.way === "erase" && !a.disk.parts.length) { a.install(); return; }
            const what = a.way === "erase" ? face.diskName(a.disk) : a.way === "replace" ? face.old : face.pieceName(a.pieces.find(p => p.id === a.piece));
            ask.confirm(qsTr("Erase %1?").arg(what), a.way === "erase" ? qsTr("Everything on this disk is lost: systems, documents, and photos. It cannot be undone.") : qsTr("Everything inside is lost: programs, documents, and photos. It cannot be undone."), () => a.install(), qsTr("ERASE AND INSTALL"));
        }
    }

    component Head: Column {
        id: head
        property string title: ""
        property string text: ""
        width: parent.width; spacing: 4; bottomPadding: 8
        Say { width: parent.width; wrapMode: Text.Wrap; title: true; size: 30; text: head.title }
        Say { width: parent.width; wrapMode: Text.Wrap; quiet: true; size: 15; text: head.text }
    }
    component Field: Column {
        id: field
        property string name: ""
        property string hint: ""
        property bool hidden: false
        property string value: ""
        signal typed(string text)
        function start() { box.focusAll(); }
        spacing: 8
        Say { size: 13.5; strong: 600; text: field.name }
        TextField {
            id: box
            width: parent.width; hint: field.hint
            input.echoMode: field.hidden && !peek.seen ? TextInput.Password : TextInput.Normal
            input.anchors.rightMargin: field.hidden ? 36 : 8
            input.onTextEdited: field.typed(text)
            onAccepted: face.app.next()
            // What is written comes from outside too: the user name follows the name
            Binding on text { value: field.value; when: !box.input.activeFocus || field.value !== box.text; restoreMode: Binding.RestoreNone }
            RoundButton { id: peek; property bool seen: false; visible: field.hidden; anchors { right: parent.right; rightMargin: 4; verticalCenter: parent.verticalCenter } size: 32; icon: "eye"; on: seen; tip: qsTr("Show password"); onClicked: seen = !seen }
        }
    }

    // ── left: where we are, and Nako ──
    Item {
        id: rail
        objectName: "panel"
        x: Theme.rim; y: Theme.under; width: 256; height: parent.height - y - Theme.rim
        Slab { objectName: ""; anchors.fill: parent; radius: 26 }
        Column {
            x: 8; y: 8; width: parent.width - 16
            Repeater {
                model: face.steps
                Item {
                    id: stop
                    required property var modelData
                    required property int index
                    readonly property bool on: index === face.app.step
                    readonly property bool past: !on && index <= face.app.reached
                    readonly property bool done: past && (index < face.app.reached || face.app.step > index)
                    width: parent.width; height: 44
                    Accessible.role: Accessible.PageTab; Accessible.name: modelData.name
                    Rectangle { anchors.fill: parent; radius: 18; color: stop.on ? Theme.fade(Theme.red, Theme.dark ? 0.26 : 0.18) : Theme.creamA(tap.containsMouse && stop.past ? 0.05 : 0) }
                    VIcon { x: 14; anchors.verticalCenter: parent.verticalCenter; name: stop.done ? "check" : stop.modelData.icon; size: 18; color: stop.on ? Theme.accentText : stop.done ? Theme.teal : stop.past ? Theme.cream : Theme.muted }
                    Say { x: 44; width: parent.width - 56; anchors.verticalCenter: parent.verticalCenter; size: 14; strong: stop.on ? 660 : 540; color: stop.on ? Theme.accentText : stop.past ? Theme.cream : Theme.muted; text: stop.modelData.name }
                    MouseArea { id: tap; anchors.fill: parent; hoverEnabled: true; enabled: stop.past && face.app.step < face.app.asked; cursorShape: Qt.PointingHandCursor; onClicked: face.app.go(stop.index) }
                }
            }
        }
        Rectangle {
            id: balloon
            visible: rail.height > 520 && face.app.page !== "done"
            x: 16; width: parent.width - 32; height: said.implicitHeight + 24; radius: 18; color: Theme.panel; border { width: 1; color: Theme.creamA(0.08) }
            anchors { bottom: crab.top; bottomMargin: 36 }
            Rectangle { anchors { horizontalCenter: parent.horizontalCenter; verticalCenter: parent.bottom; verticalCenterOffset: -1 } width: 12; height: 12; rotation: 45; color: Theme.panel }
            Say { id: said; x: 14; y: 12; width: parent.width - 28; wrapMode: Text.Wrap; elide: Text.ElideNone; horizontalAlignment: Text.AlignHCenter; size: 13.5; strong: 560; text: face.lines[face.app.page] || "" }
        }
        Nako {
            id: crab
            visible: balloon.visible && face.app.page !== "done"
            anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 20 }
            size: 84; tone: Theme.red; live: balloon.visible && face.app.visible; settles: true
            working: face.busy || face.app.page === "disk" && !face.app.disks && !face.app.blind
            mood: face.app.page === "failed" ? "sad" : face.app.page === "disk" && face.app.way === "erase" && face.app.disk.parts.length ? "surprise" : "normal"
            Component.onCompleted: play("greet")
        }
        Connections { target: face.app; function onStepChanged() { crab.play("nod"); } }
    }

    // ── right: the decision ──
    Flickable {
        id: room
        readonly property Item sheet: [language, place, keyboard, connection, computer, disk, you, summary, install, done, failed][face.app.step]
        x: rail.x + rail.width + Theme.rim; y: Theme.under; width: parent.width - x - Theme.rim; height: parent.height - y - Theme.rim
        contentHeight: sheet.height + (face.busy ? 0 : 52 + Theme.rim); clip: true; boundsBehavior: Flickable.StopAtBounds
        onSheetChanged: { contentY = 0; if (sheet === you && !face.app.person) Qt.callLater(first.start); }

        Column {
            id: language
            visible: room.sheet === this
            width: room.width; spacing: 16
            Head { title: qsTr("Let's install NakarOS"); text: qsTr("A few short questions. Nothing is touched until you say so at the end.") }
            SectionHead { text: qsTr("Language"); height: 24 }
            Dropdown {
                width: room.width; room: Math.max(320, face.height - y - Theme.under - 52 - 3 * Theme.rim)
                rows: face.languages; current: face.app.tongue; hint: qsTr("Search for a language")
                onPicked: id => face.app.speak(id)
            }
            Notice { visible: face.halfway; icon: "info"; title: qsTr("NakarOS is not in %1 yet").arg(Languages.name(face.app.tongue)); text: qsTr("Its screens will be in English. The programs that know it and the dates will be in your language.") }
        }
        Column {
            id: place
            visible: room.sheet === this
            width: room.width; spacing: 16
            Head { title: qsTr("Where are you?"); text: qsTr("Touch the map or search for your city. It is for the clock, the dates, and your keyboard.") }
            Item {
                width: parent.width; height: globe.height + 24
                Slab { anchors.fill: parent; radius: 26 }
                WorldMap {
                    id: globe
                    x: 12; y: 12; width: parent.width - 24; height: implicitHeight
                    cities: face.app.places.cities; city: face.app.city; hour: face.hour; now: face.app.now
                    onPicked: zone => { face.app.ownZone = true; face.app.zone = zone; }
                }
            }
            Section {
                title: qsTr("How it will look")
                PickRow { text: qsTr("City"); value: face.at || qsTr("Choose your city"); onOpened: cities.start() }
                FieldRow { visible: !!face.app.city; text: qsTr("Time", "installer"); value: face.app.there.toLocaleDateString(Qt.locale(face.app.locale), Locale.LongFormat) + " · " + face.hour + " · " + face.utc }
                PickRow { text: qsTr("Dates and numbers"); value: face.sample(face.app.written); onOpened: ways.start() }
            }
        }
        Column {
            id: keyboard
            visible: room.sheet === this
            width: room.width; spacing: 16
            Head { title: qsTr("Is this your keyboard?"); text: qsTr("Compare the symbols next to the Enter key: that is where they differ.") }
            Columns { id: three; width: room.width; want: 160; count: face.cards.length }
            Item {
                width: parent.width; height: three.tall(face.cards.length, 48)
                Repeater {
                    model: face.cards
                    Item {
                        id: kind
                        required property var modelData
                        required property int index
                        readonly property bool on: modelData.id === face.app.layout && modelData.variant === face.app.variant
                        x: three.cellX(index); y: three.cellY(index, 48); width: three.w; height: 48
                        activeFocusOnTab: true
                        Accessible.role: Accessible.RadioButton; Accessible.name: modelData.name; Accessible.checked: on
                        Keys.onSpacePressed: over.clicked(null)
                        Slab { anchors.fill: parent; radius: 18; picked: kind.on; hot: over.containsMouse; focused: kind.activeFocus }
                        Say { anchors.centerIn: parent; width: Math.min(implicitWidth, parent.width - 24); size: 13.5; strong: kind.on ? 660 : 560; text: kind.modelData.name }
                        MouseArea { id: over; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: { face.app.ownLayout = true; face.app.type(kind.modelData.id, kind.modelData.variant); } }
                    }
                }
            }
            KeyMap { id: board; visible: rows.length > 0; width: parent.width; rows: face.app.printed ? face.app.printed.rows : [] }
            Row {
                width: parent.width; spacing: 12
                TextField {
                    id: trial
                    width: parent.width - more.width - 12; icon: "keyboard"; hint: qsTr("Press your keys: they light up above. Try your symbols too")
                    // The number of the key, whatever it writes: 8 less than the one Wayland gives
                    Component.onCompleted: input.Keys.pressed.connect(e => board.press(e.nativeScanCode - 8))
                }
                RoundButton { id: more; size: 42; soft: true; icon: "search"; label: qsTr("Another keyboard"); onClicked: boards.start() }
            }
        }
        Column {
            id: connection
            readonly property var air: face.app.air
            visible: room.sheet === this
            width: room.width; spacing: 16
            Head { title: qsTr("Shall we connect?"); text: qsTr("It is not essential: the USB has everything it needs. With internet it also brings your graphics driver.") }
            Section {
                title: qsTr("Internet")
                FieldRow {
                    text: connection.air.wired ? qsTr("Network cable") : connection.air.name || (connection.air.has ? qsTr("Wi-Fi") : qsTr("No Wi-Fi was found")); hint: connection.air.connected || connection.air.has ? "" : qsTr("You can plug in a network cable, or go on without it")
                    value: connection.air.connected ? qsTr("Connected", "installer") : qsTr("No connection", "installer")
                    RoundButton { visible: connection.air.has && !connection.air.on; size: 36; soft: true; icon: "wifi"; label: qsTr("Turn on Wi-Fi"); onClicked: connection.air.turnOn() }
                }
            }
            Section {
                visible: connection.air.has && connection.air.on
                title: qsTr("Networks nearby")
                Say { visible: !connection.air.list.length; x: 10; height: 48; verticalAlignment: Text.AlignVCenter; quiet: true; text: qsTr("Searching for networks…") }
                Repeater {
                    // By name: when the list changes, the one being typed in stays as it is
                    model: ScriptModel { values: connection.air.list.slice(0, 12).map(n => n.name) }
                    AirRow { required property var modelData; name: modelData; air: connection.air }
                }
            }
            Section {
                title: qsTr("Power", "installer")
                FieldRow { text: face.app.plugged ? qsTr("Plugged in") : qsTr("On battery"); hint: face.app.plugged ? qsTr("Nothing will be cut short") : qsTr("Better plugged in: it takes a few minutes"); VIcon { name: face.app.plugged ? "bolt" : "battery"; size: 20; color: face.app.plugged ? Theme.teal : Theme.muted } }
            }
        }
        Column {
            id: computer
            readonly property var it: face.app.computer || ({ cards: [] })
            readonly property var calm: it.cards.find(c => !c.strong) || null
            readonly property var strong: it.cards.find(c => c.strong) || null
            visible: room.sheet === this
            width: room.width; spacing: 16
            Head { title: qsTr("This is your computer"); text: computer.it.nvidia || computer.it.two ? qsTr("I have looked at its parts and chosen the best driver for each. You can change it.") : qsTr("NakarOS already brings everything it needs: there is nothing to choose.") }
            // The driver of each card, said plainly
            function driver(c) {
                if (c.virtual) return qsTr("It belongs to a virtual machine");
                if (c.maker !== "NVIDIA") return qsTr("Its driver is already here, and it is the best one");
                if (face.app.calm) return qsTr("It will stay off");
                if (!it.nvidia) return qsTr("With the open-source driver: its maker no longer supports this card");
                if (!face.app.nvidia) return qsTr("With the open-source driver, which is already here");
                return face.app.air.connected ? qsTr("NVIDIA's own driver, the best one: it is downloaded while installing") : qsTr("NVIDIA's own driver, the best one. It needs internet: connect, or add it later in Settings");
            }
            Section {
                title: computer.it.name || qsTr("What it has")
                FieldRow { text: qsTr("Processor and memory"); value: [computer.it.processor, computer.it.memory ? qsTr("%1 GB").arg(face.memory(computer.it.memory)) : ""].filter(t => t).join(" · ") || "—" }
                Repeater {
                    model: computer.it.cards
                    FieldRow {
                        required property var modelData
                        text: !computer.it.two ? qsTr("Graphics card") : modelData.strong ? qsTr("Powerful graphics card") : qsTr("Everyday graphics card")
                        hint: computer.driver(modelData)
                        value: modelData.name || "—"
                    }
                }
                FieldRow { text: qsTr("Everything else"); hint: qsTr("Wi-Fi, sound, Bluetooth, camera, touchpad: their drivers come with NakarOS"); VIcon { name: "check"; size: 20; color: Theme.teal } }
            }
            Section {
                visible: !!computer.it.two
                title: qsTr("Which card does the work?")
                Pick { icon: "leaf"; best: !!computer.it.laptop; name: qsTr("Both, each when it is needed"); what: qsTr("%1 draws the desktop and %2 wakes up for games and heavy programs. The battery lasts longer").arg(computer.calm ? computer.calm.name : "").arg(computer.strong ? computer.strong.name : ""); on: !face.app.power && !face.app.calm; onPicked: { face.app.power = false; face.app.calm = false; } }
                Pick { icon: "gamepad"; best: !computer.it.laptop; name: qsTr("Both, with the powerful one first"); what: computer.it.laptop ? qsTr("%1 does everything, always. Good with an external screen; the battery lasts less and it gets warmer").arg(computer.strong ? computer.strong.name : "") : qsTr("%1 does everything, always. Connect your screen to it").arg(computer.strong ? computer.strong.name : ""); on: face.app.power && !face.app.calm; onPicked: { face.app.power = true; face.app.calm = false; } }
                Pick { visible: !!computer.it.calm; icon: "sleep"; name: qsTr("Only the everyday one"); what: qsTr("%1 stays off. It is the one that uses the least, but games run slowly, and on some computers the HDMI port stops working").arg(computer.strong ? computer.strong.name : ""); on: face.app.calm; onPicked: { face.app.power = false; face.app.calm = true; } }
            }
            Section {
                visible: !!computer.it.nvidia && !face.app.calm
                title: qsTr("NVIDIA driver")
                Pick { icon: "bolt"; best: true; name: qsTr("The one from NVIDIA"); what: face.app.air.connected ? qsTr("Games and video at full speed. It is downloaded while installing") : qsTr("Games and video at full speed. It needs internet: connect, or add it later in Settings"); on: face.app.nvidia; onPicked: face.app.nvidia = true }
                Pick { icon: "code"; name: qsTr("The open-source one"); what: qsTr("It is already here and needs no internet, but games run slower"); on: !face.app.nvidia; onPicked: face.app.nvidia = false }
            }
        }
        Column {
            id: disk
            visible: room.sheet === this
            width: room.width; spacing: 16
            Head {
                title: qsTr("Where do we put it?")
                text: !face.app.disks ? face.app.blind ? qsTr("The disks could not be read.") : qsTr("Looking at your disks. It can take a little while if they are large.")
                    : !face.app.disk ? qsTr("No disk was found besides the USB.")
                    : face.app.windows && face.app.windows.used ? qsTr("%1, %2 GB. Windows is using %3 GB of it.").arg(face.diskName(face.app.disk)).arg(face.gb(face.app.disk.size)).arg(face.gb(face.app.windows.used)) : qsTr("%1, %2 GB.").arg(face.diskName(face.app.disk)).arg(face.gb(face.app.disk.size))
            }
            RoundButton { visible: face.app.blind || !!face.app.disks && !face.app.disk; size: 42; soft: true; icon: "refresh"; label: qsTr("Look again"); onClicked: face.app.look() }
            SectionHead { visible: many.count > 1; text: qsTr("Which disk?"); height: 24 }
            Columns { id: which; width: room.width; want: 260; count: many.count }
            Item {
                visible: many.count > 1
                width: parent.width; height: which.tall(many.count, 112)
                Repeater {
                    id: many
                    model: face.app.disks || []
                    Option {
                        required property var modelData
                        required property int index
                        x: which.cellX(index); y: which.cellY(index, 112); width: which.w
                        icon: modelData.external ? "usb" : "drive"; name: modelData.name || modelData.path; parts: face.current(modelData)
                        what: qsTr("%1 GB").arg(face.gb(modelData.size)) + " · " + (modelData.parts.filter(p => p.kind === "windows" || p.kind === "linux").map(p => p.name).join(", ") || (modelData.parts.length ? qsTr("Files") : qsTr("Empty", "disk")))
                        on: face.app.drive === modelData.path; onPicked: face.app.pick(modelData.path)
                    }
                }
            }
            // How it is now, when there is nothing to choose between
            Section {
                visible: many.count === 1 && !!face.app.disk
                title: qsTr("How it is now")
                FieldRow { below: DiskBar { width: parent.width; activeFocusOnTab: false; parts: face.app.disk ? face.current(face.app.disk) : [] } }
            }
            Notice { visible: !!face.trouble; icon: "info"; title: face.trouble ? face.trouble.title : ""; text: face.trouble ? face.trouble.text : ""; action: qsTr("Look again"); onClicked: face.app.look() }
            SectionHead { visible: face.options.length > 0; text: qsTr("What do we do with it?"); height: 24 }
            Columns { id: ways4; width: room.width; want: 260; count: face.options.length }
            Item {
                visible: face.options.length > 0
                width: parent.width; height: ways4.tall(face.options.length, 112)
                Repeater {
                    model: face.options
                    Option {
                        required property var modelData
                        required property int index
                        x: ways4.cellX(index); y: ways4.cellY(index, 112); width: ways4.w
                        parts: modelData.id === "piece" ? face.app.way === "piece" && face.app.piece ? face.after : face.current(face.app.disk) : face.planned(modelData.id, modelData.path, face.mineIn(modelData.id, modelData.path))
                        icon: modelData.icon; name: modelData.name || face.wayName(modelData.id); what: modelData.what; grave: modelData.id === "erase"
                        on: face.app.way === modelData.id && (!modelData.path || face.app.leaves?.path === modelData.path); onPicked: { face.app.piece = modelData.path || ""; face.app.way = modelData.id; }
                    }
                }
            }
            Section {
                visible: face.app.way === "piece"
                title: qsTr("Which one is for NakarOS?")
                Repeater {
                    model: face.app.way === "piece" ? face.app.pieces.filter(p => p.size >= 1073741824 || p.kind !== "free") : []
                    Item {
                        id: piece
                        required property var modelData
                        readonly property bool on: face.app.piece === modelData.id
                        width: parent.width; height: 48; enabled: modelData.fits; opacity: enabled ? 1 : 0.4
                        activeFocusOnTab: enabled
                        Accessible.role: Accessible.RadioButton; Accessible.name: face.pieceName(modelData); Accessible.checked: on
                        Keys.onSpacePressed: face.app.piece = modelData.id
                        Rectangle { anchors.fill: parent; radius: 12; color: Theme.creamA(tapped.containsMouse || piece.activeFocus ? 0.05 : 0) }
                        Dot { x: 10; anchors.verticalCenter: parent.verticalCenter; on: piece.on }
                        Say { x: 44; width: parent.width * 0.5 - 44; anchors.verticalCenter: parent.verticalCenter; size: 13.5; strong: 580; text: face.pieceName(piece.modelData) }
                        Say { anchors { right: parent.right; rightMargin: 10; verticalCenter: parent.verticalCenter } width: parent.width * 0.5 - 10; horizontalAlignment: Text.AlignRight; size: 13.5; strong: 500; color: Theme.muted
                            text: (piece.modelData.kind === "free" ? "" : piece.modelData.id.replace("/dev/", "") + " · ") + (piece.modelData.size < 1073741824 ? qsTr("%1 MB").arg(Math.round(piece.modelData.size / 1048576)) : qsTr("%1 GB").arg(face.gb(piece.modelData.size))) }
                        MouseArea { id: tapped; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: face.app.piece = piece.modelData.id }
                    }
                }
                FieldRow {
                    text: qsTr("Do you need to change them first?"); hint: qsTr("When you finish, come back and look again")
                    RoundButton { size: 36; soft: true; label: qsTr("Partition editor"); onClicked: Quickshell.execDetached(["partitionmanager"]) }
                    RoundButton { size: 36; soft: true; icon: "refresh"; tip: qsTr("Look again"); onClicked: face.app.look() }
                }
            }
            Section {
                visible: !!face.app.disk && face.app.way !== "" && face.app.mine > 0
                title: face.grip > 0 ? qsTr("Share the disk: drag the border") : qsTr("How the disk will be")
                FieldRow { below: DiskBar { width: parent.width; parts: face.after; grip: face.grip; onDragged: at => face.drag(at); onNudged: way => face.shareTo(face.app.mine - way * 1073741824) } }
                Toggle { text: qsTr("Protect the disk with your password"); hint: qsTr("If the computer is stolen, nobody can read your files. It is asked for every time it starts, and cannot be recovered if you forget it."); on: face.app.encrypt; onToggled: face.app.encrypt = !face.app.encrypt }
            }
        }
        Column {
            id: you
            visible: room.sheet === this
            width: room.width; spacing: 16
            Head { title: qsTr("Who is it for?"); text: face.app.encrypt ? qsTr("The password signs you in, allows installing and changing things, and opens the disk. Make it a good one.") : qsTr("Your name appears when you sign in. The password also allows installing and changing things.") }
            Columns { id: pair; width: room.width; want: 200; count: 4; least: 1 }
            Item {
                width: parent.width; height: pair.tall(4, 67)
                Field { id: first; width: pair.w; name: qsTr("Your name"); hint: qsTr("As you want to be called"); value: face.app.person; onTyped: t => { face.app.person = t; if (!face.app.ownUser) face.app.user = face.app.login(t); } }
                Field { x: pair.cellX(1); y: pair.cellY(1, 67); width: pair.w; name: qsTr("User name"); hint: qsTr("One word, in lowercase"); value: face.app.user; onTyped: t => { face.app.user = t; face.app.ownUser = t !== ""; } }
                Field { x: pair.cellX(2); y: pair.cellY(2, 67); width: pair.w; name: qsTr("Password"); hidden: true; hint: qsTr("At least 4 characters"); value: face.app.secret; onTyped: t => face.app.secret = t }
                Field { x: pair.cellX(3); y: pair.cellY(3, 67); width: pair.w; name: qsTr("Again", "installer"); hidden: true; hint: qsTr("The same one"); value: face.app.again; onTyped: t => face.app.again = t }
            }
            Section {
                title: qsTr("When you turn it on")
                Toggle { text: qsTr("Sign in without asking for the password"); hint: qsTr("Convenient at home. It is still needed to install things or unlock."); on: face.app.enter; onToggled: face.app.enter = !face.app.enter }
            }
        }
        Column {
            id: summary
            visible: room.sheet === this
            width: room.width; spacing: 16
            Head { title: qsTr("Is everything right?"); text: qsTr("When you press Install, it starts writing to the disk. Until now nothing has changed.") }
            Pairs {
                want: 260
                Section {
                    title: qsTr("For you")
                    FieldRow { text: qsTr("Name"); value: (face.app.person || "—") + (face.app.user ? " · " + face.app.user : "") }
                    FieldRow { text: qsTr("Language"); value: Languages.name(face.app.tongue) }
                    FieldRow { text: qsTr("Keyboard"); value: face.layoutName }
                }
                Section {
                    title: qsTr("For the clock")
                    FieldRow { text: qsTr("City"); value: face.at || "—" }
                    FieldRow { text: qsTr("Time", "installer"); value: face.hour }
                    FieldRow { text: qsTr("Dates", "installer"); value: face.sample(face.app.written) }
                }
                Section {
                    visible: !!face.app.computer && (face.app.computer.nvidia || face.app.computer.two)
                    whole: true
                    title: qsTr("For the graphics card")
                    FieldRow { visible: !!face.app.computer && face.app.computer.nvidia && !face.app.calm; text: qsTr("Driver"); value: face.app.nvidia ? "NVIDIA" : qsTr("Open-source") }      // untranslated
                    FieldRow { visible: !!face.app.computer && face.app.computer.two; text: qsTr("The two cards"); value: face.app.calm ? qsTr("Only the everyday one") : face.app.power ? qsTr("Both, with the powerful one first") : qsTr("Both, each when it is needed") }
                }
                Section {
                    whole: true
                    title: qsTr("The disk") + (face.app.way ? " · " + face.wayName(face.app.way) : "")
                    FieldRow { below: DiskBar { width: parent.width; parts: face.after } }
                    FieldRow { visible: face.app.encrypt; text: qsTr("Protected with your password"); hint: qsTr("Do not forget it: without it, nobody can open the disk"); VIcon { name: "lock"; size: 20; color: Theme.muted } }
                }
            }
        }
        Column {
            id: install
            visible: room.sheet === this
            width: room.width; spacing: 16
            Head { title: qsTr("Installing NakarOS"); text: qsTr("Don't turn off the computer or take out the USB.") }
            Item {
                width: parent.width; height: 132
                Slab { anchors.fill: parent; radius: 26 }
                Say { id: percent; x: 24; y: 20; title: true; size: 40; text: qsTr("%1%").arg(Math.floor(face.app.progress * 100)) }
                Say { anchors { right: parent.right; rightMargin: 24; left: percent.right; leftMargin: 24 } y: 38; horizontalAlignment: Text.AlignRight; quiet: true; size: 14; text: (face.doing[face.app.stage] || "") + (face.app.left > 0 ? " · " + (face.app.left === 1 ? qsTr("1 minute left") : qsTr("%1 minutes left").arg(face.app.left)) : "") }
                Rectangle {
                    x: 24; y: 92; width: parent.width - 48; height: 12; radius: 6; color: Theme.creamA(0.10)
                    Rectangle { width: Math.max(12, parent.width * face.app.progress); height: 12; radius: 6; color: Theme.red; Behavior on width { enabled: !Theme.plain; NumberAnimation { duration: 500; easing.type: Easing.OutCubic } } }
                }
            }
            Section {
                title: qsTr("Meanwhile")
                FieldRow { text: qsTr("Win opens Start"); hint: qsTr("Type the name of anything: programs, files, sums"); KeyCaps { keys: "Win" } }
                FieldRow { text: qsTr("Capture part of the screen"); hint: qsTr("The same keys as on Windows"); KeyCaps { keys: "Win Shift S" } }
                FieldRow { text: qsTr("Your programs are in the store"); hint: qsTr("Discord, Steam, Spotify… no searching the web"); VIcon { name: "store"; size: 20; color: Theme.muted } }
            }
        }
        Column {
            id: done
            visible: room.sheet === this
            width: room.width; spacing: 16
            Head { title: qsTr("NakarOS is ready"); text: face.app.anyWindows ? qsTr("Restart and take out the USB when the screen turns off. When it starts, you can choose NakarOS or Windows.") : qsTr("Restart and take out the USB when the screen turns off.") }
            Notice { visible: face.app.later; icon: "info"; title: qsTr("The NVIDIA driver is still missing"); text: qsTr("It could not be downloaded. Everything works without it; when you have internet, add it in Settings, Displays.") }
            // At the end he comes out to celebrate
            Item {
                width: parent.width; height: Math.max(180, room.height - 260)
                Nako {
                    anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 24 }
                    size: Math.min(200, parent.height * 0.6); tone: Theme.red; mood: "joy"; live: room.sheet === done && face.app.visible
                    onLiveChanged: if (live) play("celebrate")
                }
            }
        }
        Column {
            id: failed
            visible: room.sheet === this
            width: room.width; spacing: 16
            Head { title: qsTr("It could not be finished"); text: face.app.failure ? face.whys[face.app.failure.error] || qsTr("Something unexpected happened. You can try again.") : "" }
            Section {
                title: qsTr("What the computer said")
                tools: RoundButton { size: 32; soft: true; icon: "copy"; label: qsTr("Copy"); onClicked: face.app.copyText(detail.text) }
                FieldRow {
                    below: Flickable {
                        width: parent.width; height: Math.min(detail.implicitHeight, 260); contentHeight: detail.implicitHeight; clip: true; boundsBehavior: Flickable.StopAtBounds
                        Text { id: detail; width: parent.width; wrapMode: Text.WrapAnywhere; textFormat: Text.PlainText; color: Theme.creamA(0.8); font { family: "monospace"; pixelSize: 12 } text: face.app.failure ? face.app.failure.detail || "—" : "" }
                    }
                }
            }
        }
    }
    ScrollBar { target: room; x: parent.width - 13; y: Theme.under; height: parent.height - y - (face.busy ? Theme.rim : 52 + 2 * Theme.rim) }

    islands: [
        TopBar { win: face.app; behind: face.behind; title: qsTr("Install NakarOS") },
        Item {
            objectName: "wide"
            visible: !face.busy
            anchors { left: parent.left; leftMargin: room.x; right: parent.right; bottom: parent.bottom; rightMargin: Theme.rim; bottomMargin: Theme.rim }
            height: 52
            Glass { anchors.fill: parent; behind: face.behind }
            RoundButton { id: goBack; visible: face.app.step > 0 && face.app.step < face.app.asked; x: 6; anchors.verticalCenter: parent.verticalCenter; size: 40; icon: "back"; label: qsTr("Back"); onClicked: face.app.go(face.app.step - 1) }
            Say { anchors { left: goBack.visible ? goBack.right : parent.left; right: goOn.left; margins: 16; verticalCenter: parent.verticalCenter } horizontalAlignment: Text.AlignHCenter; quiet: true; size: 13; text: face.app.problem }
            RoundButton {
                id: goOn
                anchors { right: parent.right; rightMargin: 6; verticalCenter: parent.verticalCenter }
                size: 40; filled: true; enabled: !face.app.problem
                label: face.app.page === "summary" ? qsTr("Install") : face.app.page === "done" ? qsTr("Restart") : face.app.page === "failed" ? qsTr("Try again") : qsTr("Next")
                onClicked: face.app.next()
            }
        },
        Picker {
            id: cities
            function start() { open(qsTr("Your city"), qsTr("Search for a city or a country"), face.app.places.cities.map(c => ({ id: c.zone, name: c.city, detail: face.country(c), more: c.country })), face.app.zone); }
            onPicked: id => { face.app.ownZone = true; face.app.zone = id; globe.visit(); }
        },
        Picker {
            id: ways
            function start() { open(qsTr("Dates and numbers"), qsTr("Search for a country"), face.app.places.formats.map(f => ({ id: f, name: Qt.locale(f).nativeTerritoryName + (f.startsWith(face.app.tongue) ? "" : " (" + Qt.locale(f).nativeLanguageName + ")"), detail: face.sample(f), own: f.startsWith(face.app.tongue) })).sort((a, b) => b.own - a.own || a.name.localeCompare(b.name)), face.app.written); }
            onPicked: id => face.app.formats = id
        },
        Picker {
            id: boards
            function start() { const o = []; for (const l of face.app.places.layouts) { o.push({ id: l.id, name: l.name, detail: l.id }); for (const v of l.variants) o.push({ id: l.id + "|" + v.id, name: v.name, detail: l.id }); } open(qsTr("Another keyboard"), qsTr("Search for a language or a country"), o, face.app.layout + (face.app.variant ? "|" + face.app.variant : "")); }
            onPicked: id => { const [l, v] = id.split("|"); face.app.ownLayout = true; face.app.type(l, v || ""); }
        },
        Ask { id: ask }
    ]
}

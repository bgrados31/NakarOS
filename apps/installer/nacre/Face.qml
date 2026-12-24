// The installer in NakarOS: the steps and Nako on the left, a single decision on the right.
import QtQuick
import Quickshell
import Nakar.Parts
import Nakar.Nacre
import Nakar.Nako

Shell {
    id: face
    required property var app
    readonly property bool busy: app.page === "install"
    readonly property var steps: [
        { icon: "note", name: qsTr("Language") }, { icon: "place", name: qsTr("Place and time") }, { icon: "keyboard", name: qsTr("Keyboard") }, { icon: "desktop", name: qsTr("Computer") },
        { icon: "drive", name: qsTr("Disk") }, { icon: "person", name: qsTr("You") }, { icon: "list", name: qsTr("Summary") }
    ]
    readonly property var lines: ({
        language: qsTr("Hi, I'm Nako! We'll have this ready in a few minutes."),
        place: app.city ? app.ownZone ? qsTr("Got it. I'll set the clock.") : qsTr("I think you are around here. Did I get it right?") : qsTr("I don't know where you are. Tell me!"),
        keyboard: app.layout === "us" ? qsTr("Try the symbols you use most. Do they match?") : qsTr("Look for your Ñ and your question marks. Do they match?"),
        computer: app.computer && app.computer.two ? qsTr("Two graphics cards! I'll make them take turns.") : qsTr("Nice computer. I already know what it needs."),
        disk: !app.disks ? qsTr("I'm looking at your disks. I only look, I promise.") : app.way === "erase" && !app.disk.parts.length ? qsTr("It is empty: nothing gets lost here.") : app.way === "erase" ? qsTr("Careful: this erases everything on the disk, photos included.") : app.way === "replace" ? qsTr("Careful: whatever is inside is lost.")
            : app.way === "beside" && app.windows ? app.room.from === app.windows.path ? qsTr("Your Windows stays where it is. I only ask it for some room.") : qsTr("There is unused space. I'll go there and touch nothing else.") : qsTr("Where should I settle?"),
        you: qsTr("What should I call you?"),
        summary: qsTr("Check it calmly. I haven't touched anything yet."),
        install: qsTr("Leave it to me. You can go get a coffee."),
        failed: qsTr("I'm sorry. Let's see what happened.")
    })

    // ── keyboards: the drawing only exists for the usual ones ──
    readonly property var drawn: [
        { id: "latam", name: qsTr("Spanish (Latin America)"), rows: ["|° 1! 2\" 3# 4$ 5% 6& 7/ 8( 9) 0= '? ¿¡", "Q W E R T Y U I O P ´¨ +*", "A S D F G H J K L Ñ {[ }]", "<> Z X C V B N M ,; .: -_"] },
        { id: "es", name: qsTr("Spanish (Spain)"), rows: ["ºª 1! 2\" 3· 4$ 5% 6& 7/ 8( 9) 0= '? ¡¿", "Q W E R T Y U I O P `^ +*", "A S D F G H J K L Ñ ´¨ Ç", "<> Z X C V B N M ,; .: -_"] },
        { id: "us", name: qsTr("English (US)"), rows: ["`~ 1! 2@ 3# 4$ 5% 6^ 7& 8* 9( 0) -_ =+", "Q W E R T Y U I O P [{ ]}", "A S D F G H J K L ;: '\" \\|", "Z X C V B N M ,< .> /?"] }
    ]
    readonly property var drawing: app.variant ? null : drawn.find(l => l.id === app.layout) || null
    readonly property string layoutName: {
        if (drawing) return drawing.name;
        const l = app.places.layouts.find(l => l.id === app.layout), v = l && app.variant ? l.variants.find(v => v.id === app.variant) : null;
        return v ? v.name : l ? l.name : app.layout;
    }
    readonly property var cards: drawing ? drawn : drawn.concat([{ id: app.layout, name: layoutName, other: true }])

    // ── places and dates ──
    function country(c) { const ours = (app.places.countries || {})[app.tongue]; if (ours && ours[c.code]) return ours[c.code]; const l = app.tongue + "_" + c.code; return app.places.formats.includes(l) ? Qt.locale(l).nativeTerritoryName : c.country; }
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
            room: { title: qsTr("There is not enough room to keep what you have"), text: qsTr("NakarOS needs 40 GB. You can free up space in Windows and come back.") },
            old: { title: qsTr("From here it can only use the whole disk"), text: qsTr("The computer started in its old mode. To keep Windows, restart, open the boot menu, and choose the USB that says UEFI.") },
            small: { title: qsTr("This disk is too small"), text: qsTr("NakarOS needs 40 GB.") }
        })[app.ways.reason] || null;
    }
    // How the disk will be
    readonly property var after: {
        if (!app.disk) return [];
        const start = { name: qsTr("Startup", "installer"), size: 536870912, kind: "other" }, ours = { name: "NakarOS", size: app.mine, kind: "nakar" };
        if (app.way === "erase") return [start, ours];
        const target = app.way === "beside" ? app.room?.from : app.way === "replace" ? app.leaves?.path : app.piece, gone = app.leaves ? app.disk.parts.filter(p => app.leaves.remove.includes(p.number)).map(p => p.path) : [], o = [];
        for (const p of app.pieces) {
            if (p.kind === "free" && p.id !== target && p.size < 1073741824 || p.id !== target && gone.includes(p.id)) continue;
            const it = { name: pieceName(p), size: p.size, kind: p.kind === "windows" ? "windows" : p.kind === "free" ? "free" : ["efi", "reserved", "recovery"].includes(p.kind) ? "other" : "data" };
            if (p.id !== target) o.push(it);
            else if (app.way === "beside" && p.kind !== "free") o.push(Object.assign(it, { size: p.size - app.mine }), ours);
            else o.push(ours);
        }
        return o;
    }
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
                    readonly property bool past: index < face.app.step
                    width: parent.width; height: 44
                    Accessible.role: Accessible.PageTab; Accessible.name: modelData.name
                    Rectangle { anchors.fill: parent; radius: 18; color: stop.on ? Theme.fade(Theme.red, Theme.dark ? 0.26 : 0.18) : Theme.creamA(tap.containsMouse && stop.past ? 0.05 : 0) }
                    VIcon { x: 14; anchors.verticalCenter: parent.verticalCenter; name: stop.past ? "check" : stop.modelData.icon; size: 18; color: stop.on ? Theme.accentText : stop.past ? Theme.teal : Theme.muted }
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
        readonly property Item sheet: [language, place, keyboard, computer, disk, you, summary, install, done, failed][face.app.step]
        x: rail.x + rail.width + Theme.rim; y: Theme.under; width: parent.width - x - Theme.rim; height: parent.height - y - Theme.rim
        contentHeight: sheet.height + (face.busy ? 0 : 52 + Theme.rim); clip: true; boundsBehavior: Flickable.StopAtBounds
        onSheetChanged: { contentY = 0; if (sheet === you && !face.app.person) Qt.callLater(first.start); }

        Column {
            id: language
            visible: room.sheet === this
            width: room.width; spacing: 16
            Head { title: qsTr("Let's install NakarOS"); text: qsTr("A few short questions. Nothing is touched until you say so at the end.") }
            Columns { id: two; width: room.width; want: 200; count: 2 }
            Item {
                width: parent.width; height: two.tall(2, 80)
                Repeater {
                    model: [{ id: "es", mark: "Es", name: "Español", what: "NakarOS en español" }, { id: "en", mark: "En", name: "English", what: "NakarOS in English" }]      // untranslated: each in its own
                    Option {
                        required property var modelData
                        required property int index
                        x: two.cellX(index); y: two.cellY(index, 80); width: two.w
                        mark: modelData.mark; name: modelData.name; what: modelData.what; on: face.app.tongue === modelData.id; onPicked: face.app.speak(modelData.id)
                    }
                }
            }
            Section {
                title: qsTr("Before we start")
                FieldRow {
                    text: qsTr("Internet"); hint: qsTr("Not essential: the disc carries everything"); value: face.app.online ? qsTr("Connected", "installer") : face.app.wifi ? "" : qsTr("No connection", "installer")
                    RoundButton { visible: !face.app.online && face.app.wifi; size: 36; soft: true; icon: "wifi"; label: qsTr("Connect"); onClicked: Quickshell.execDetached(face.app.nakar("desktop", "control")) }
                }
                FieldRow { text: qsTr("Power", "installer"); hint: qsTr("Better plugged in: it takes a few minutes"); value: face.app.plugged ? qsTr("Plugged in") : qsTr("On battery") }
            }
        }
        Column {
            id: place
            visible: room.sheet === this
            width: room.width; spacing: 16
            Head { title: qsTr("Where are you?"); text: qsTr("For the clock, the dates, and the way numbers are written.") }
            Item {
                width: parent.width; height: 168
                Slab { anchors.fill: parent; radius: 26 }
                Column {
                    visible: !!face.app.city
                    x: 24; width: parent.width - 48; anchors.verticalCenter: parent.verticalCenter; spacing: 4
                    Item {
                        width: parent.width; height: 68
                        Say { id: bigClock; anchors.verticalCenter: parent.verticalCenter; title: true; size: 52; text: face.hour }
                        Row {
                            anchors { right: parent.right; verticalCenter: parent.verticalCenter } spacing: 8
                            VIcon { anchors.verticalCenter: parent.verticalCenter; name: "place"; size: 22; color: Theme.red }
                            Say { width: Math.min(implicitWidth, place.width - 48 - bigClock.width - 54); title: true; size: 24; text: face.app.city ? face.app.city.city : "" }
                        }
                    }
                    Item {
                        width: parent.width; height: 20
                        Say { size: 15; quiet: true; width: parent.width - where.width - 16; text: face.app.there.toLocaleDateString(Qt.locale(face.app.locale), Locale.LongFormat) }
                        Say { id: where; anchors.right: parent.right; quiet: true; size: 15; text: face.app.city ? face.country(face.app.city) + " · " + face.utc : "" }
                    }
                }
                RoundButton { visible: !face.app.city; anchors.centerIn: parent; size: 44; filled: true; icon: "search"; label: qsTr("Choose your city"); onClicked: cities.start() }
            }
            Section {
                title: qsTr("How it will look")
                PickRow { text: qsTr("City"); value: face.at || "—"; onOpened: cities.start() }
                PickRow { text: qsTr("Dates and numbers"); value: face.sample(face.app.written); onOpened: ways.start() }
            }
        }
        Column {
            id: keyboard
            visible: room.sheet === this
            width: room.width; spacing: 16
            Head { title: qsTr("Is this your keyboard?"); text: qsTr("Compare the symbols next to the Enter key: that is where they differ.") }
            Columns { id: three; width: room.width; want: 190; count: face.cards.length }
            Item {
                width: parent.width; height: three.tall(face.cards.length, 48)
                Repeater {
                    model: face.cards
                    Item {
                        id: kind
                        required property var modelData
                        required property int index
                        readonly property bool on: modelData.other || !!face.drawing && face.drawing.id === modelData.id
                        x: three.cellX(index); y: three.cellY(index, 48); width: three.w; height: 48
                        activeFocusOnTab: true
                        Accessible.role: Accessible.RadioButton; Accessible.name: modelData.name; Accessible.checked: on
                        Keys.onSpacePressed: over.clicked(null)
                        Slab { anchors.fill: parent; radius: 18; picked: kind.on; hot: over.containsMouse; focused: kind.activeFocus }
                        Say { anchors.centerIn: parent; width: Math.min(implicitWidth, parent.width - 24); size: 13.5; strong: kind.on ? 660 : 560; text: kind.modelData.name }
                        MouseArea { id: over; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: if (!kind.modelData.other) { face.app.ownLayout = true; face.app.type(kind.modelData.id, ""); } }
                    }
                }
            }
            KeyMap { visible: !!face.drawing; width: parent.width; rows: face.drawing ? face.drawing.rows.map(r => r.split(" ")) : [] }
            Row {
                width: parent.width; spacing: 12
                TextField { width: parent.width - more.width - 12; icon: "keyboard"; hint: qsTr("Type here to try it: ñ ¿ ? @") }
                RoundButton { id: more; size: 42; soft: true; icon: "search"; label: qsTr("Another keyboard"); onClicked: boards.start() }
            }
        }
        Column {
            id: computer
            readonly property var it: face.app.computer || ({ cards: [] })
            readonly property var calm: it.cards.find(c => !c.strong) || null
            readonly property var strong: it.cards.find(c => c.strong) || null
            visible: room.sheet === this
            width: room.width; spacing: 16
            Head { title: qsTr("This is your computer"); text: computer.it.nvidia || computer.it.two ? qsTr("What suits it best is already chosen. You can change it.") : qsTr("NakarOS already brings everything it needs: there is nothing to choose.") }
            Section {
                title: computer.it.name || qsTr("What it has")
                FieldRow { text: qsTr("Processor and memory"); value: [computer.it.processor, computer.it.memory ? qsTr("%1 GB").arg(face.memory(computer.it.memory)) : ""].filter(t => t).join(" · ") || "—" }
                Repeater {
                    model: computer.it.cards
                    FieldRow {
                        required property var modelData
                        text: !computer.it.two ? qsTr("Graphics card") : modelData.strong ? qsTr("Powerful graphics card") : qsTr("Everyday graphics card")
                        hint: modelData.virtual ? qsTr("It belongs to a virtual machine") : modelData.maker === "NVIDIA" || computer.it.two ? "" : qsTr("Its driver is already here")
                        value: modelData.name || "—"
                    }
                }
            }
            SectionHead { visible: !!computer.it.two; text: qsTr("How to use the two"); height: 24 }
            Columns { id: turns; width: room.width; want: 260; count: 2 }
            Item {
                visible: !!computer.it.two
                width: parent.width; height: turns.tall(2, 80)
                Option { width: turns.w; icon: "leaf"; name: qsTr("Each one when it is needed"); what: qsTr("The powerful one wakes up for games. It uses less"); on: !face.app.power; onPicked: face.app.power = false }
                Option { x: turns.cellX(1); y: turns.cellY(1, 80); width: turns.w; icon: "gamepad"; name: qsTr("Always the powerful one"); what: computer.it.laptop ? qsTr("For everything. The battery lasts less") : qsTr("For everything. It uses more power"); on: face.app.power; onPicked: face.app.power = true }
            }
            SectionHead { visible: !!computer.it.nvidia; text: qsTr("NVIDIA driver"); height: 24 }
            Item {
                visible: !!computer.it.nvidia
                width: parent.width; height: turns.tall(2, 80)
                Option { width: turns.w; icon: "check"; name: qsTr("The one from NVIDIA"); what: face.app.online ? qsTr("Recommended. It is downloaded while installing") : qsTr("Recommended. It needs internet: connect, or add it later"); on: face.app.nvidia; onPicked: face.app.nvidia = true }
                Option { x: turns.cellX(1); y: turns.cellY(1, 80); width: turns.w; icon: "code"; name: qsTr("The open-source one"); what: qsTr("It is already here, but games run slower"); on: !face.app.nvidia; onPicked: face.app.nvidia = false }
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
            Columns { id: which; width: room.width; want: 260; count: many.count }
            Item {
                visible: many.count > 1
                width: parent.width; height: which.tall(many.count, 80)
                Repeater {
                    id: many
                    model: face.app.disks || []
                    Option {
                        required property var modelData
                        required property int index
                        x: which.cellX(index); y: which.cellY(index, 80); width: which.w
                        icon: modelData.external ? "usb" : "drive"; name: modelData.name || modelData.path
                        what: qsTr("%1 GB").arg(face.gb(modelData.size)) + " · " + (modelData.parts.filter(p => p.kind === "windows" || p.kind === "linux").map(p => p.name).join(", ") || (modelData.parts.length ? qsTr("Files") : qsTr("Empty", "disk")))
                        on: face.app.drive === modelData.path; onPicked: face.app.pick(modelData.path)
                    }
                }
            }
            Notice { visible: !!face.trouble; icon: "info"; title: face.trouble ? face.trouble.title : ""; text: face.trouble ? face.trouble.text : ""; action: qsTr("Look again"); onClicked: face.app.look() }
            Columns { id: ways4; width: room.width; want: 260; count: face.options.length }
            Item {
                visible: face.options.length > 0
                width: parent.width; height: ways4.tall(face.options.length, 80)
                Repeater {
                    model: face.options
                    Option {
                        required property var modelData
                        required property int index
                        x: ways4.cellX(index); y: ways4.cellY(index, 80); width: ways4.w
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
                    FieldRow { text: qsTr("Language"); value: face.app.tongue === "es" ? "Español" : "English" }      // untranslated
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
                    FieldRow { text: qsTr("Driver"); value: face.app.nvidia ? "NVIDIA" : qsTr("Open-source") }      // untranslated
                    FieldRow { visible: !!face.app.computer && face.app.computer.two; text: qsTr("The two cards"); value: face.app.power ? qsTr("Always the powerful one") : qsTr("Each one when it is needed") }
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
            onPicked: id => { face.app.ownZone = true; face.app.zone = id; }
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

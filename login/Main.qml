// NakarOS login screen (SDDM theme): pick who you are and enter your password. Runs before the session, so it uses nothing from it:
// colors and wallpaper are the defaults, light by day and dark by night. No continuous animations.
import QtQuick
import "Strokes.js" as Strokes

Rectangle {
    id: root
    width: 1600; height: 900
    LayoutMirroring.enabled: Qt.application.layoutDirection === Qt.RightToLeft; LayoutMirroring.childrenInherit: true

    property date now: new Date()
    // Matches whoever is logging in (written by `nakar mode`); if they have never logged in, dark at night
    property var chosen: ({mode: config.mode || "auto", night: "19:00", day: "07:00"})
    // How they chose to read the time; undefined if they did not choose: then, as the language does
    property var twelve
    readonly property string usual: Qt.locale().timeFormat(Locale.ShortFormat).replace(/[:.]ss|\s*t+$/g, "")
    readonly property string clockFormat: twelve === undefined || twelve === /a/i.test(usual) ? usual : twelve ? (Qt.locale().name.startsWith("en") ? "h:mm AP" : "h:mm ap") : "H:mm"    // untranslated
    readonly property string hour: Qt.formatTime(now, "HH:mm")
    readonly property bool dark: chosen.mode === "dark" || chosen.mode === "auto" && (chosen.night > chosen.day ? hour >= chosen.night || hour < chosen.day : hour >= chosen.night && hour < chosen.day)
    function lookMode() {
        const user = people ? faces.itemAt(who) : null, factory = {mode: config.mode || "auto", night: "19:00", day: "07:00"}
        facts.user = user
        if (!user) { chosen = factory; twelve = undefined; hasFinger = false; dress(undefined); return }
        twelve = undefined; hasFinger = false
        const x = new XMLHttpRequest()
        x.onreadystatechange = () => {
            if (x.readyState !== XMLHttpRequest.DONE) return
            try { const m = JSON.parse(x.responseText); twelve = m.twelve; hasFinger = m.finger === true; dress(m.face); chosen = /^(light|dark|auto)$/.test(m.mode) ? {mode: m.mode, night: String(m.night || "19:00"), day: String(m.day || "07:00")} : factory } catch (e) { chosen = factory; hasFinger = false; dress(undefined) }
        }
        try { x.open("GET", "file://" + (config.modes || "/var/lib/nakar/login") + "/" + encodeURIComponent(user.login)); x.send() } catch (e) { chosen = factory }
    }
    onWhoChanged: lookMode()
    readonly property color surface: dark ? "#000000" : "#eef8f5"
    readonly property color raised: dark ? "#1c1c1f" : "#ffffff"
    readonly property color ink: dark ? "#f4f4f5" : "#07262f"
    readonly property color muted: dark ? "#a3a3aa" : "#41626b"
    readonly property color accent: dark ? "#f2ede6" : "#ff6b4a"
    readonly property color onAccent: dark ? "#17130f" : "#2b0a02"
    readonly property color danger: dark ? "#ff7a75" : "#c02a2a"
    readonly property bool low: height < 620
    readonly property int people: userModel.count

    property int who: Math.max(0, userModel.lastIndex)
    property int session: Math.max(0, sessionModel.lastIndex)
    property bool hasFinger: false
    property bool fingerWait: false
    property bool waiting: false
    property string said: ""
    property bool bad: false
    // The theme draws this screen, and it is on it that the password is typed
    readonly property bool faced: face.status === Loader.Ready && !face.item.failed
    readonly property var field: faced ? blind : password
    onFacedChanged: Qt.callLater(() => field.forceActiveFocus())
    readonly property var keys: keyboard      // for whoever has a `keyboard` of their own
    property string asking: ""      // "off" | "restart": confirmed with a second click
    color: dark ? "#050608" : "#d8e6e2"

    FontLoader { source: "fonts/Figtree-Regular.ttf" }
    FontLoader { source: "fonts/Figtree-Medium.ttf" }
    FontLoader { source: "fonts/Figtree-SemiBold.ttf" }
    FontLoader { source: "fonts/Figtree-Bold.ttf" }
    Timer { interval: 10000; repeat: true; running: true; onTriggered: root.now = new Date() }

    component Say: Text { color: root.ink; font { family: "Figtree"; pixelSize: 15; weight: Font.Medium } elide: Text.ElideRight } // untranslated
    component Stroke: Image {
        property string name
        property color tint: root.ink
        property int size: 20
        width: size; height: size; sourceSize: Qt.size(size * 2, size * 2)
        source: "data:image/svg+xml;charset=utf-8," + encodeURIComponent(Strokes.svg(name, Qt.rgba(tint.r, tint.g, tint.b, 1).toString(), 1.9))
    }
    // A corner button: icon and, if present, label. With keyboard, Enter or Space
    component Pill: Rectangle {
        id: pill
        property string icon
        property string label
        property string hint: label
        property bool on: false
        signal clicked()
        height: 40; width: label ? line.implicitWidth + 28 : 40; radius: 20
        color: on ? root.accent : Qt.alpha(root.surface, spot.containsMouse ? .96 : .82)
        border { width: activeFocus ? 2 : 1; color: activeFocus ? root.accent : Qt.alpha(root.ink, .16) }
        activeFocusOnTab: true
        Accessible.role: Accessible.Button; Accessible.name: hint
        Keys.onReturnPressed: clicked(); Keys.onEnterPressed: clicked(); Keys.onSpacePressed: clicked()
        Row {
            id: line; anchors.centerIn: parent; spacing: 8
            Stroke { name: pill.icon; visible: !!pill.icon; tint: pill.on ? root.onAccent : root.ink; anchors.verticalCenter: parent.verticalCenter }
            Say { text: pill.label; visible: !!text; color: pill.on ? root.onAccent : root.ink; font { pixelSize: 14; weight: Font.DemiBold } anchors.verticalCenter: parent.verticalCenter }
        }
        MouseArea { id: spot; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: pill.clicked() }
    }

    function tell(text, wrong) { said = text; bad = !!wrong }
    function choose(i) { if (waiting || i === who) return; who = i; field.text = ""; tell(""); field.forceActiveFocus() }
    function enter(byFinger) {
        if (waiting) return
        const user = people ? faces.itemAt(who) : null, name = user ? user.login : typed.text.trim()
        if (!name) { tell(qsTr("Enter your username"), true); typed.forceActiveFocus(); return }
        const useFinger = byFinger === true || (!field.text && root.hasFinger)
        if (!field.text && !faced && !useFinger && (!user || user.locked)) { tell(qsTr("Enter your password"), true); field.forceActiveFocus(); return }
        waiting = true; fingerWait = useFinger && !field.text
        tell(fingerWait ? qsTr("Put your finger on the reader") : qsTr("Signing in…"))
        patience.restart(); sddm.login(name, byFinger === true ? "" : field.text, session)
    }
    function power(what) {
        if (asking !== what) { asking = what; doubt.restart(); return }
        asking = ""; if (what === "off") sddm.powerOff(); else sddm.reboot()
    }
    Timer { id: doubt; interval: 5000; onTriggered: root.asking = "" }
    // If the system does not respond, allow typing again
    Timer { id: patience; interval: 30000; onTriggered: { root.waiting = false; root.fingerWait = false; root.tell(qsTr("No response. Try again."), true) } }
    Timer { id: forget; interval: 60000; onTriggered: if (!root.waiting) field.text = "" }
    Connections {
        target: sddm
        function onLoginSucceeded() { patience.stop(); root.fingerWait = false; facts.granted() }
        function onLoginFailed() {
            const wasFinger = root.fingerWait
            patience.stop(); root.waiting = false; root.fingerWait = false; field.text = ""
            root.tell(wasFinger ? qsTr("That finger was not recognized") : keyboard.capsLock ? qsTr("Incorrect: Caps Lock is on") : qsTr("Incorrect password"), true)
            facts.refused(wasFinger); field.forceActiveFocus()
        }
        function onInformationMessage(message) { if (message) root.tell(message) }
    }
    Component.onCompleted: (people || typed.text ? password : typed).forceActiveFocus()

    // ── the theme's own drawing, for whoever asked for it with an administrator's password (rust/desktop/src/face.rs). If it does not load, ours ──
    Loader {
        id: face
        anchors.fill: parent
        onStatusChanged: if (status === Loader.Error) console.warn("Login: the theme's view does not load; ours is used") // untranslated
    }
    function dress(choice) {
        const user = people ? faces.itemAt(who) : null
        if (!user || choice === undefined) { face.source = ""; return }
        const at = "file://" + (config.faces || "/var/lib/nakar/faces") + "/" + encodeURIComponent(user.login), x = new XMLHttpRequest()
        x.onreadystatechange = () => {
            if (x.readyState !== XMLHttpRequest.DONE) return
            try { const f = JSON.parse(x.responseText); facts.words = f.words; facts.choice = choice; face.setSource(at + "/" + f.view, { lock: facts }) } catch (e) { face.source = "" }
        }
        try { x.open("GET", at + "/face.json"); x.send() } catch (e) { face.source = "" }
    }
    TextInput {
        id: blind
        width: 1; height: 1; opacity: 0; enabled: root.faced && !root.waiting
        echoMode: TextInput.Password; inputMethodHints: Qt.ImhSensitiveData | Qt.ImhNoPredictiveText | Qt.ImhNoAutoUppercase
        onAccepted: root.enter()
        onTextChanged: if (text) { forget.restart(); if (root.bad) root.tell("") }
        Keys.onEscapePressed: text = ""
    }
    Facts {
        id: facts
        place: "login"
        property var user: null
        readonly property var layout: root.keys.layouts?.[root.keys.currentLayout]
        person: user?.shown ?? ""; picture: user?.picture ?? ""; host: sddm.hostName; people: root.people
        session: sessionNames.count > 1 ? sessionNames.itemAt(root.session)?.name ?? "" : ""
        now: root.now; twelve: /a/i.test(root.clockFormat)
        typed: root.field.text.length; checking: root.waiting; ready: !!user && !user.locked; wrong: root.bad; said: root.said; caps: root.keys.capsLock
        finger: root.hasFinger; touching: root.fingerWait && root.waiting
        keyboard: (layout?.shortName ?? "").toUpperCase(); keyboardName: layout?.longName ?? ""; keyboards: root.keys.layouts?.length ?? 1
        canSleep: sddm.canSuspend; canRestart: sddm.canReboot; canOff: sddm.canPowerOff
        function enter() { root.enter() }
        function clear() { root.field.text = "" }
        function focus() { root.field.forceActiveFocus() }
        function nextPerson() { root.choose((root.who + 1) % root.people) }
        function nextSession() { root.session = (root.session + 1) % sessionModel.count }
        function nextKeyboard() { if (keyboards > 1) root.keys.currentLayout = (root.keys.currentLayout + 1) % keyboards }
        function sleep() { sddm.suspend() }
        function restart() { sddm.reboot() }
        function off() { sddm.powerOff() }
    }
    // The battery, for that drawing: here there is no service to ask
    Timer {
        interval: 60000; repeat: true; triggeredOnStart: true; running: root.faced
        onTriggered: ["BAT0", "BAT1"].forEach(name => {
            const x = new XMLHttpRequest()
            x.onreadystatechange = () => {
                const level = x.readyState === XMLHttpRequest.DONE && /^POWER_SUPPLY_CAPACITY=(\d{1,3})$/m.exec(x.responseText)
                if (level) facts.battery = { level: Math.min(100, Number(level[1])), charging: /^POWER_SUPPLY_STATUS=(Charging|Full|Not charging)$/m.test(x.responseText) }
            }
            try { x.open("GET", "file:///sys/class/power_supply/" + name + "/uevent"); x.send() } catch (e) {}
        })
    }

    // ── ours ──
    Item {
        anchors.fill: parent; visible: !root.faced
        Image { id: scene; anchors.fill: parent; source: root.faced ? "" : root.dark ? config.night : config.day; fillMode: Image.PreserveAspectCrop; asynchronous: true; sourceSize.width: root.width }
        Rectangle { anchors.fill: parent; color: "black"; opacity: root.dark ? .34 : .12 }

        // Top: where you are and which keyboard layout
        Row {
            anchors { left: parent.left; top: parent.top; margins: 16 } spacing: 12
            Pill { visible: sessionModel.count > 1; icon: "window"; label: sessionNames.itemAt(root.session)?.name ?? ""; hint: qsTr("Desktop session"); onClicked: root.session = (root.session + 1) % sessionModel.count }
            Pill { visible: keyboard.capsLock; icon: "keyboard"; label: qsTr("Caps Lock is on"); activeFocusOnTab: false }
        }
        Repeater { id: sessionNames; model: sessionModel; Item { required property string name } }
        Row {
            anchors { right: parent.right; top: parent.top; margins: 16 } spacing: 12
            Pill {
                readonly property var layouts: keyboard.layouts ?? []
                visible: layouts.length > 0; icon: "keyboard"; label: layouts[keyboard.currentLayout]?.longName || layouts[keyboard.currentLayout]?.shortName || ""
                hint: qsTr("Keyboard layout"); onClicked: if (layouts.length > 1) keyboard.currentLayout = (keyboard.currentLayout + 1) % layouts.length
            }
        }

        Column {
            id: middle
            anchors { horizontalCenter: parent.horizontalCenter; verticalCenter: parent.verticalCenter; verticalCenterOffset: root.low ? 0 : -24 }
            width: Math.min(380, root.width - 32); spacing: 24
            Column {
                visible: root.height >= 460; width: parent.width; spacing: 4
                // "3:16 p. m.": the figures big and the rest small beside them, so that it always fits whole
                Row {
                    id: time
                    readonly property var parts: /^(.*\d)(\D*)$/.exec(Qt.locale().toString(root.now, root.clockFormat)) ?? ["", "", ""]
                    anchors.horizontalCenter: parent.horizontalCenter; spacing: 10
                    Say { id: figures; elide: Text.ElideNone; color: "#ffffff"; font { pixelSize: root.low ? 52 : 84; weight: Font.Bold } text: time.parts[1]; style: Text.Raised; styleColor: Qt.rgba(0, 0, 0, .28) }
                    Say { visible: text !== ""; elide: Text.ElideNone; anchors.baseline: figures.baseline; color: "#ffffff"; font { pixelSize: root.low ? 20 : 30; weight: Font.DemiBold } text: time.parts[2].trim(); style: Text.Raised; styleColor: Qt.rgba(0, 0, 0, .28) }
                }
                Say { width: parent.width; horizontalAlignment: Text.AlignHCenter; color: "#ffffff"; font.pixelSize: 18; text: root.now.toLocaleDateString(Qt.locale(), Locale.LongFormat); style: Text.Raised; styleColor: Qt.rgba(0, 0, 0, .28) }
            }
            Rectangle {
                width: parent.width; height: card.implicitHeight + 40; radius: 26
                color: Qt.alpha(root.surface, .9); border { width: 1; color: Qt.alpha(root.ink, .14) }
                Column {
                    id: card
                    anchors { left: parent.left; right: parent.right; top: parent.top; margins: 20 } spacing: 16
                    // Who is logging in. With more than one person, choose with a click or arrow keys
                    ListView {
                        id: row
                        visible: root.people > 0; width: Math.min(parent.width, contentWidth); height: 98; anchors.horizontalCenter: parent.horizontalCenter
                        orientation: ListView.Horizontal; spacing: 12; clip: true; boundsBehavior: Flickable.StopAtBounds
                        model: root.people; currentIndex: root.who; highlightMoveDuration: 140
                        activeFocusOnTab: root.people > 1
                        Keys.onLeftPressed: root.choose(Math.max(0, root.who - 1)); Keys.onRightPressed: root.choose(Math.min(root.people - 1, root.who + 1))
                        delegate: Item {
                            id: person
                            required property int index
                            readonly property var data_: faces.itemAt(index)
                            readonly property bool on: index === root.who
                            width: 96; height: 98; opacity: on ? 1 : .62
                            Accessible.role: Accessible.RadioButton; Accessible.name: title.text; Accessible.checked: on
                            Rectangle {
                                id: face
                                anchors { top: parent.top; topMargin: 2; horizontalCenter: parent.horizontalCenter }
                                width: 68; height: 68; radius: 34; color: Qt.alpha(root.accent, .24)
                                border { width: person.on ? 2 : 1; color: person.on ? root.accent : Qt.alpha(root.ink, .2) }
                                Say { anchors.centerIn: parent; visible: photo.status !== Image.Ready; text: title.text.slice(0, 1).toUpperCase(); font { pixelSize: 28; weight: Font.Bold } }
                                Image { id: photo; anchors { fill: parent; margins: 4 } source: person.data_?.picture ?? ""; sourceSize: Qt.size(136, 136); fillMode: Image.PreserveAspectCrop; asynchronous: true; visible: status === Image.Ready }
                            }
                            Say { id: title; anchors { left: parent.left; right: parent.right; bottom: parent.bottom } horizontalAlignment: Text.AlignHCenter; text: person.data_?.shown ?? ""; font.weight: person.on ? Font.Bold : Font.Medium }
                            MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: root.choose(person.index) }
                        }
                    }
                    Field { id: typed; visible: root.people === 0; icon: "person"; hint: qsTr("User"); wrong: root.bad && !text; onAccepted: password.forceActiveFocus() }
                    Field { id: password; secret: true; icon: "lock"; hint: root.bad && root.said ? root.said : qsTr("Password"); wrong: root.bad; enabled: !root.waiting; onAccepted: root.enter(); onTextChanged: { if (text) { forget.restart(); if (root.bad) root.tell("") } } }
                    Rectangle {
                        id: go
                        width: parent.width; height: 46; radius: 23; color: root.accent; opacity: root.waiting ? .6 : 1
                        activeFocusOnTab: true; border { width: activeFocus ? 2 : 0; color: root.ink }
                        Accessible.role: Accessible.Button; Accessible.name: label.text
                        Keys.onReturnPressed: root.enter(); Keys.onEnterPressed: root.enter(); Keys.onSpacePressed: root.enter()
                        Say { id: label; anchors.centerIn: parent; text: root.waiting && !root.fingerWait ? qsTr("Signing in…") : qsTr("Sign in"); color: root.onAccent; font.weight: Font.Bold }
                        MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: root.enter() }
                    }
                    Rectangle {
                        id: touchGo
                        visible: root.hasFinger && root.people > 0 && (faces.itemAt(root.who)?.locked ?? true)
                        width: parent.width; height: 44; radius: 22
                        color: root.fingerWait ? Qt.alpha(root.accent, .18) : Qt.alpha(root.ink, touchSpot.containsMouse ? .14 : .08)
                        border { width: activeFocus || root.fingerWait ? 2 : 1; color: activeFocus || root.fingerWait ? root.accent : Qt.alpha(root.ink, .16) }
                        opacity: root.waiting && !root.fingerWait ? .5 : 1
                        activeFocusOnTab: true
                        Accessible.role: Accessible.Button; Accessible.name: touchLbl.text
                        Keys.onReturnPressed: root.enter(true); Keys.onEnterPressed: root.enter(true); Keys.onSpacePressed: root.enter(true)
                        Row {
                            anchors.centerIn: parent; spacing: 8
                            Stroke { name: "finger"; size: 18; tint: root.fingerWait ? root.accent : root.ink; anchors.verticalCenter: parent.verticalCenter }
                            Say { id: touchLbl; text: root.fingerWait ? qsTr("Put your finger on the reader") : qsTr("Sign in with fingerprint"); color: root.ink; font { pixelSize: 14; weight: Font.DemiBold } anchors.verticalCenter: parent.verticalCenter }
                        }
                        MouseArea { id: touchSpot; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.enter(true) }
                    }
                    // Failures are shown in the field itself; this is for system messages like fingerprint prompts or an expired password
                    Say { visible: !root.bad && !!text && (!root.waiting || root.fingerWait); width: parent.width; horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap; text: root.said; color: root.muted; font.pixelSize: 14 }
                }
            }
        }
        Row {
            anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 16 } spacing: 12
            Pill { visible: sddm.canSuspend; icon: "sleep"; label: root.width >= 560 ? qsTr("Sleep") : ""; hint: qsTr("Sleep"); onClicked: sddm.suspend() }
            Pill { visible: sddm.canReboot; icon: "refresh"; on: root.asking === "restart"; label: on ? qsTr("Restart?") : root.width >= 560 ? qsTr("Restart") : ""; hint: qsTr("Restart"); onClicked: root.power("restart") }
            Pill { visible: sddm.canPowerOff; icon: "power"; on: root.asking === "off"; label: on ? qsTr("Shut down?") : root.width >= 560 ? qsTr("Shut down") : ""; hint: qsTr("Shut down"); onClicked: root.power("off") }
        }
    }
    // Each person's info, handy even when their portrait is not shown
    Repeater {
        id: faces; model: userModel
        onItemAdded: index => { if (index === root.who) root.lookMode() }
        Item {
            required property string name
            required property string realName
            required property string icon
            required property bool needsPassword
            readonly property string login: name
            readonly property string shown: realName || name
            readonly property bool locked: needsPassword
            readonly property string picture: !icon || /\/\.?default\.face|\.face\.icon$/.test(icon) && icon.includes("/sddm/") ? "" : /^[a-z]+:/.test(icon) ? icon : "file://" + icon
        }
    }

    component Field: Rectangle {
        id: field
        property alias text: input.text
        property string icon
        property string hint
        property bool secret: false
        property bool wrong: false
        property bool open: false
        signal accepted()
        width: parent.width; height: 46; radius: 23; color: root.raised
        border { width: input.activeFocus || wrong ? 2 : 1; color: wrong ? root.danger : input.activeFocus ? root.accent : Qt.alpha(root.ink, .18) }
        function forceActiveFocus() { input.forceActiveFocus() }
        Stroke { id: mark; anchors { left: parent.left; leftMargin: 16; verticalCenter: parent.verticalCenter } name: field.icon; size: 18; tint: root.muted }
        TextInput {
            id: input
            anchors { left: mark.right; leftMargin: 10; right: field.secret ? eye.left : parent.right; rightMargin: field.secret ? 4 : 16; top: parent.top; bottom: parent.bottom }
            verticalAlignment: TextInput.AlignVCenter; clip: true; color: root.ink; selectionColor: root.accent; selectedTextColor: root.onAccent
            font { family: "Figtree"; pixelSize: 16; weight: Font.Medium } // untranslated
            echoMode: field.secret && !field.open ? TextInput.Password : TextInput.Normal; passwordCharacter: "•"
            inputMethodHints: field.secret ? Qt.ImhSensitiveData | Qt.ImhNoPredictiveText | Qt.ImhNoAutoUppercase : Qt.ImhNoAutoUppercase
            activeFocusOnTab: true; onAccepted: field.accepted()
            Accessible.role: Accessible.EditableText; Accessible.name: field.hint
            Keys.onEscapePressed: text = ""
        }
        Say { anchors { left: input.left; right: input.right; verticalCenter: parent.verticalCenter } visible: !input.text; text: field.hint; color: field.wrong ? root.danger : root.muted; font.pixelSize: 16 }
        MouseArea {
            id: eye
            visible: field.secret; width: 46; height: 46; anchors.right: parent.right; cursorShape: Qt.PointingHandCursor
            Accessible.role: Accessible.Button; Accessible.name: field.open ? qsTr("Hide password") : qsTr("Show password")
            onClicked: { field.open = !field.open; input.forceActiveFocus() }
            Stroke { anchors.centerIn: parent; name: "eye"; size: 18; tint: field.open ? root.ink : root.muted }
        }
    }
}

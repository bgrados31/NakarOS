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
        if (!user) { chosen = factory; twelve = undefined; return }
        twelve = undefined
        const x = new XMLHttpRequest()
        x.onreadystatechange = () => {
            if (x.readyState !== XMLHttpRequest.DONE) return
            try { const m = JSON.parse(x.responseText); twelve = m.twelve; chosen = /^(light|dark|auto)$/.test(m.mode) ? {mode: m.mode, night: String(m.night || "19:00"), day: String(m.day || "07:00")} : factory } catch (e) { chosen = factory }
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
    property bool waiting: false
    property string said: ""
    property bool bad: false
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
    function choose(i) { if (waiting || i === who) return; who = i; password.text = ""; tell(""); password.forceActiveFocus() }
    function enter() {
        if (waiting) return
        const user = people ? faces.itemAt(who) : null, name = user ? user.login : typed.text.trim()
        if (!name) { tell(qsTr("Enter your username"), true); typed.forceActiveFocus(); return }
        if (!password.text && (!user || user.locked)) { tell(qsTr("Enter your password"), true); password.forceActiveFocus(); return }
        waiting = true; tell(qsTr("Signing in…")); patience.restart(); sddm.login(name, password.text, session)
    }
    function power(what) {
        if (asking !== what) { asking = what; doubt.restart(); return }
        asking = ""; if (what === "off") sddm.powerOff(); else sddm.reboot()
    }
    Timer { id: doubt; interval: 5000; onTriggered: root.asking = "" }
    // If the system does not respond, allow typing again
    Timer { id: patience; interval: 30000; onTriggered: { root.waiting = false; root.tell(qsTr("No response. Try again."), true) } }
    Timer { id: forget; interval: 60000; onTriggered: if (!root.waiting) password.text = "" }
    Connections {
        target: sddm
        function onLoginSucceeded() { patience.stop() }
        function onLoginFailed() {
            patience.stop(); root.waiting = false; password.text = ""
            root.tell(keyboard.capsLock ? qsTr("Incorrect: Caps Lock is on") : qsTr("Incorrect password"), true); password.forceActiveFocus()
        }
        function onInformationMessage(message) { if (message) root.tell(message) }
    }
    Component.onCompleted: (people || typed.text ? password : typed).forceActiveFocus()

    Image { id: scene; anchors.fill: parent; source: root.dark ? config.night : config.day; fillMode: Image.PreserveAspectCrop; asynchronous: true; sourceSize.width: root.width }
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
            Say { width: parent.width; horizontalAlignment: Text.AlignHCenter; color: "#ffffff"; font { pixelSize: root.low ? 52 : 84; weight: Font.Bold } text: Qt.locale().toString(root.now, root.clockFormat); style: Text.Raised; styleColor: Qt.rgba(0, 0, 0, .28) }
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
                    Say { id: label; anchors.centerIn: parent; text: root.waiting ? qsTr("Signing in…") : qsTr("Sign in"); color: root.onAccent; font.weight: Font.Bold }
                    MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: root.enter() }
                }
                // Failures are shown in the field itself; this is for system messages like an expired password
                Say { visible: !root.waiting && !root.bad && !!text; width: parent.width; horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap; text: root.said; color: root.muted; font.pixelSize: 14 }
            }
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

    Row {
        anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 16 } spacing: 12
        Pill { visible: sddm.canSuspend; icon: "sleep"; label: root.width >= 560 ? qsTr("Sleep") : ""; hint: qsTr("Sleep"); onClicked: sddm.suspend() }
        Pill { visible: sddm.canReboot; icon: "refresh"; on: root.asking === "restart"; label: on ? qsTr("Restart?") : root.width >= 560 ? qsTr("Restart") : ""; hint: qsTr("Restart"); onClicked: root.power("restart") }
        Pill { visible: sddm.canPowerOff; icon: "power"; on: root.asking === "off"; label: on ? qsTr("Shut down?") : root.width >= 560 ? qsTr("Shut down") : ""; hint: qsTr("Shut down"); onClicked: root.power("off") }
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

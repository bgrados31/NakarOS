// NakarOS's own lock screen for kscreenlocker (Plasma 6.8, Plasma/Shell).
// Authentication is 100% delegated to kscreenlocker's `authenticator` object (PAM).
// No wallpaper control and no continuous animations.
import QtQuick
import QtQuick.Shapes
import org.kde.kirigami as Kirigami
import org.kde.plasma.workspace.components as PW
import org.kde.plasma.workspace.keyboardlayout as Keyboards
import org.kde.plasma.private.keyboardindicator as KeyboardIndicator

Item {
    id: root
    // Properties and signals expected by kscreenlocker 6
    property bool debug: false
    property string notification
    property bool viewVisible: false
    signal clearPassword()
    signal notificationRepeated()
    // In unit tests, `testAuthenticator` and `quitFn` can be injected to verify without closing the process
    property var testAuthenticator: null
    property var quitFn: null
    readonly property var auth: testAuthenticator ? testAuthenticator : (typeof authenticator !== "undefined" ? authenticator : null)

    implicitWidth: 1400
    implicitHeight: 860
    anchors.fill: parent

    // Loads Figtree directly from the package or theme so the NakarOS font is always used
    FontLoader { id: figReg; source: Qt.resolvedUrl("fonts/Figtree-Regular.ttf") }
    FontLoader { id: figBold; source: Qt.resolvedUrl("fonts/Figtree-Bold.ttf") }

    readonly property bool hasCfg: typeof config !== "undefined" && config !== null
    readonly property bool dark: (hasCfg && config.dark === true) || Kirigami.Theme.backgroundColor.r < 0.25
    readonly property string fontName: figReg.status === FontLoader.Ready ? figReg.name : (hasCfg && config.font ? String(config.font) : "Figtree") // untranslated
    readonly property int cardRadius: Math.max(4, Math.min(28, (hasCfg && Number(config.radius)) ? Number(config.radius) : 22))
    readonly property color surfaceColor: hasCfg && config.surface ? String(config.surface) : (dark ? "#000000" : "#eef8f5")
    readonly property color raisedColor: hasCfg && config.raised ? String(config.raised) : (dark ? "#1c1c1f" : "#ffffff")
    readonly property color textColor: hasCfg && config.text ? String(config.text) : (dark ? "#f4f4f5" : "#07262f")
    readonly property color mutedColor: hasCfg && config.muted ? String(config.muted) : (dark ? "#a3a3aa" : "#41626b")
    readonly property color accentColor: hasCfg && config.accent ? String(config.accent) : (dark ? "#eceae4" : "#ff6b4a")
    readonly property color onAccentColor: hasCfg && config.onAccent ? String(config.onAccent) : (dark ? "#0c0c0e" : "#2b0a02")
    readonly property color dangerColor: hasCfg && config.danger ? String(config.danger) : (dark ? "#ff7a75" : "#c02a2a")
    readonly property string wallpaperUrl: hasCfg && config.wallpaper ? String(config.wallpaper) : ""
    readonly property bool showNoticePill: hasCfg && config.showNotices !== undefined ? Boolean(config.showNotices) : true

    readonly property bool compactLayout: height < 420 || vkbOpen
    readonly property real availBottom: vkbOpen ? (height - 236) : height

    // The person's style (Themes app). Whatever is odd, or doesn't fit in the window, is drawn as the classic one
    readonly property bool roomy: !compactLayout && width >= 760 && height >= 560
    readonly property string clockPlace: roomy && hasCfg && ["top", "left", "corner"].indexOf(String(config.clockPlace)) >= 0 ? String(config.clockPlace) : "center"
    readonly property real clockSize: { const n = hasCfg ? Number(config.clockSize) : 1; return n >= 0.6 && n <= 1.8 ? n : 1 }
    readonly property bool clockStack: roomy && hasCfg && config.clockStack === true
    readonly property color clockColor: hasCfg && config.clockAccent === true ? accentColor : "#ffffff"
    readonly property real veil: { const n = hasCfg ? Number(config.veil) : -1; return n >= 0 && n <= 0.8 ? n : dark ? 0.42 : 0.16 }
    readonly property bool bare: hasCfg && config.bare === true
    // On the bare photo everything is written in white
    readonly property color overText: bare ? "#ffffff" : textColor

    // The theme draws this screen, and it is on it that the password is typed
    readonly property bool faced: face.status === Loader.Ready && !face.item.failed
    readonly property TextInput field: faced ? blind : pwdField
    property var power: null

    // Authentication state
    property string statusMsg: ""
    property bool statusError: false
    property bool waiting: false
    property string pendingPassword: ""
    // PAM asked for the password and is waiting for a reply. Answering too early drops it and leaves "Checking…" stuck
    property bool promptReady: false
    property bool fingerAgain: false
    property bool noPasswordReady: false
    property bool showPassword: false
    property bool vkbOpen: false
    property bool vkbShift: false
    property bool vkbSymbols: false
    property date now: new Date()
    property int waitingTimeoutMs: 15000

    KeyboardIndicator.KeyState { id: capsState; key: Qt.Key_CapsLock }
    readonly property bool capsLockOn: capsState.locked
    PW.KeyboardLayoutSwitcher { id: kbSwitcher; visible: false; acceptedButtons: Qt.NoButton }

    // On suspend, always clear the typed password
    Loader {
        active: true
        sourceComponent: Component {
            QtObject {
                Component.onCompleted: {
                    try {
                        const sm = Qt.createQmlObject('import org.kde.plasma.private.sessions; SessionManagement {}', root)
                        root.power = sm
                        if (sm && sm.aboutToSuspend) sm.aboutToSuspend.connect(() => root.clearPassword())
                        if (sm && sm.resumingFromSuspend) sm.resumingFromSuspend.connect(() => {
                            if (root.auth && !root.waiting && !root.noPasswordReady) {
                                root.fingerWaits = false
                                root.promptReady = false
                                if (typeof root.auth.stopAuthenticating === "function") root.auth.stopAuthenticating()
                                fingerResume.restart()
                            }
                        })
                    } catch (e) {}
                }
            }
        }
    }

    readonly property string userName: {
        try {
            if (typeof kscreenlocker_userName !== "undefined" && kscreenlocker_userName)
                return String(kscreenlocker_userName)
        } catch (e) {}
        return qsTr("User")
    }
    readonly property string userImage: {
        try {
            if (typeof kscreenlocker_userImage !== "undefined" && kscreenlocker_userImage)
                return String(kscreenlocker_userImage)
        } catch (e) {}
        return ""
    }

    // The theme's view can say goodbye, never for more than a second
    function finishUnlock() {
        const time = faced && facts.animated ? Math.max(0, Math.min(1000, Number(face.item.farewell) || 0)) : 0
        if (farewell.running) return
        if (faced) facts.granted()
        if (time > 0) { farewell.interval = time; farewell.start() } else leave()
    }

    function leave() {
        if (typeof quitFn === "function") quitFn()
        else Qt.quit()
    }

    function translateError(msg) {
        const s = String(msg || "").trim()
        if (!s) return qsTr("Incorrect password. Try again.")
        if (/unlocking failed|authentication failed|incorrect/i.test(s)) return qsTr("Incorrect password. Try again.")
        if (/locked|too many/i.test(s)) return qsTr("Too many attempts. Wait a moment before trying again.")
        return s
    }

    function filterMessagePam(msg) {
        const s = String(msg || "").trim()
        if (!s) return ""
        // Do not show raw standard English PAM messages
        if (/^(password|contrase[ñn]a)\s*:?$/i.test(s)) return ""
        if (/^enter your password/i.test(s)) return ""
        return s
    }

    function submitPassword() {
        if (noPasswordReady) {
            finishUnlock()
            return
        }
        if (waiting) return
        const pwd = field.text
        if (!pwd && faced) { field.forceActiveFocus(); return }     // the theme's view already says what is missing
        if (!pwd) {
            statusError = true
            statusMsg = qsTr("Enter your password to unlock.")
            field.forceActiveFocus()
            return
        }
        if (!auth) {
            statusError = true
            statusMsg = qsTr("Authentication service unavailable.")
            return
        }
        waiting = true
        idleClearTimer.stop()
        pendingPassword = pwd
        statusError = false
        statusMsg = auth.pamTimeout ? qsTr("Wait a moment before trying again…") : qsTr("Checking…")
        waitingWatchdog.restart()
        if (!promptReady) auth.startAuthenticating()
        deliver()
    }

    // The password is sent once PAM has asked for it and is no longer locking out after a previous failure: whichever happens last sends it.
    // kscreenlocker emits the prompt before saving it: replying inside the signal handler drops it, so use `callLater`
    function deliver() {
        if (!auth || !promptReady || auth.pamTimeout || !pendingPassword) return
        const pwd = pendingPassword
        pendingPassword = ""
        promptReady = false
        statusError = false
        statusMsg = qsTr("Checking…")
        waitingWatchdog.restart()
        auth.respond(pwd)
    }

    function toggleVirtualKeyboard() {
        try {
            if (Keyboards.KWinVirtualKeyboard && Keyboards.KWinVirtualKeyboard.enabled) {
                if (Keyboards.KWinVirtualKeyboard.visible) {
                    Keyboards.KWinVirtualKeyboard.active = false
                } else {
                    field.forceActiveFocus()
                    Keyboards.KWinVirtualKeyboard.forceActivate()
                }
                return
            }
        } catch (e) {}
        vkbOpen = !vkbOpen
    }

    onClearPassword: {
        field.text = ""
        pendingPassword = ""
        showPassword = false
        waiting = false
        if (!statusError) statusMsg = ""
        waitingWatchdog.stop()
        idleClearTimer.stop()
    }

    Component.onCompleted: {
        // Texts in the user's language (language/lock.cpp). Separate and guarded: without the module, falls back to Spanish
        try { Qt.createQmlObject("import Nakar.Language; Language {}", root) } catch (e) {}
        field.forceActiveFocus()
        if (auth && typeof auth.startAuthenticating === "function") {
            // With another screen or after reload, PAM may have requested it before this existed
            promptReady = String(auth.promptForSecret || auth.prompt || "") !== "" && !auth.busy
            auth.startAuthenticating()
        }
    }

    // The PAM process takes time to be ready and ignores earlier calls: keep retrying only until it asks for the password
    Timer {
        interval: 500; repeat: true
        running: root.auth !== null && !root.noPasswordReady && (!root.promptReady || root.fingerAgain)
        onTriggered: { root.fingerAgain = false; root.auth.startAuthenticating() }
    }
    // After suspend or a non-interactive error (USB sensor waking up or timeout), wait briefly and re-arm cleanly
    Timer {
        id: fingerResume
        interval: 1200
        onTriggered: if (root.auth && !root.noPasswordReady && !root.waiting) root.auth.startAuthenticating()
    }

    // Clock without continuous animations (updates every 10 s)
    Timer {
        interval: 10000; repeat: true; running: true
        onTriggered: root.now = new Date()
    }

    // Never leave `waiting` stuck if PAM does not reply within 15 s
    Timer {
        id: waitingWatchdog
        interval: root.waitingTimeoutMs
        onTriggered: {
            if (!root.waiting) return
            if (root.auth && root.auth.pamTimeout) return
            root.waiting = false
            root.pendingPassword = ""
            root.statusError = true
            root.statusMsg = qsTr("No response received. Try again.")
            if (root.auth && typeof root.auth.startAuthenticating === "function")
                root.auth.startAuthenticating()
            field.forceActiveFocus()
        }
    }

    // After 30 s with no typing, clear the field for security
    Timer {
        id: idleClearTimer
        interval: 30000
        onTriggered: if (!root.waiting && field.text.length > 0) root.clearPassword()
    }

    // Exact signals of PAMAuthenticator in Plasma 6.8
    Connections {
        target: root.auth
        ignoreUnknownSignals: true

        function onFailed(kind) {
            if (kind !== 0) { root.fingerAgain = true; if (facts.finger && !touch.item?.told) facts.refused(true); return }
            waitingWatchdog.stop()
            root.promptReady = false
            root.waiting = false
            root.pendingPassword = ""
            root.statusError = true
            root.statusMsg = qsTr("Incorrect password. Try again.")
            root.clearPassword()
            facts.refused(false)
            if (root.auth && typeof root.auth.startAuthenticating === "function")
                root.auth.startAuthenticating()
            field.forceActiveFocus()
        }

        function onSucceeded() {
            waitingWatchdog.stop()
            root.waiting = false
            root.pendingPassword = ""
            root.statusError = false
            root.statusMsg = ""
            if (root.auth && typeof root.auth.stopAuthenticating === "function")
                root.auth.stopAuthenticating()
            if (!root.auth || root.auth.hadPrompt !== false) {
                root.finishUnlock()
            } else {
                root.noPasswordReady = true
                if (root.faced) field.forceActiveFocus(); else enterBtn.forceActiveFocus()
            }
        }

        function onPamTimeoutChanged() {
            if (!root.auth) return
            if (!root.auth.pamTimeout) {
                root.deliver()
            } else if (root.waiting && root.pendingPassword) {
                root.statusError = false
                root.statusMsg = qsTr("Wait a moment before trying again…")
            }
        }

        function onInfoMessageChanged() {
            if (root.auth && root.auth.infoMessage) {
                root.statusError = false
                root.statusMsg = String(root.auth.infoMessage)
            }
        }

        function onErrorMessageChanged() {
            if (root.auth && root.auth.errorMessage) {
                waitingWatchdog.stop()
                root.waiting = false
                root.statusError = true
                root.statusMsg = root.translateError(root.auth.errorMessage)
            }
        }

        function onPromptChanged() {
            if (root.auth && root.auth.prompt && root.auth.hadPrompt !== false) { root.promptReady = true; Qt.callLater(root.deliver) }
            if (root.auth && root.auth.prompt) {
                const m = root.filterMessagePam(root.auth.prompt)
                if (m) {
                    root.statusError = false
                    root.statusMsg = m
                }
            }
        }

        function onPromptForSecretChanged() {
            root.showPassword = false
            // When created, it also emits empty without having asked for anything
            if (root.auth && root.auth.hadPrompt !== false) { root.promptReady = true; Qt.callLater(root.deliver) }
            if (root.auth && root.auth.promptForSecret && !root.waiting) {
                const m = root.filterMessagePam(root.auth.promptForSecret)
                if (m) {
                    root.statusError = false
                    root.statusMsg = m
                }
            }
            field.forceActiveFocus()
        }
    }

    // ── the theme's own drawing, if it has one and it loads. The password never goes through it: it is typed here ──
    Loader {
        id: face
        anchors.fill: parent
        readonly property string file: root.hasCfg && config.view ? String(config.view) : ""
        function load() { if (file) setSource(file.startsWith("/") ? "file://" + file.split("/").map(encodeURIComponent).join("/") : "", { lock: facts }) }
        Component.onCompleted: load()
        onStatusChanged: if (status === Loader.Error) console.warn("Lock: the theme's view does not load; ours is used") // untranslated
    }
    TextInput {
        id: blind
        width: 1; height: 1; opacity: 0
        echoMode: TextInput.Password
        inputMethodHints: Qt.ImhSensitiveData | Qt.ImhNoPredictiveText | Qt.ImhNoAutoUppercase
        enabled: root.faced && !root.waiting
        onTextChanged: { if (text.length > 0) { idleClearTimer.restart(); if (root.statusError) { root.statusError = false; root.statusMsg = "" } } else idleClearTimer.stop() }
        onAccepted: root.submitPassword()
        Keys.onEscapePressed: root.clearPassword()
    }
    Loader { id: charge; active: root.faced; source: "Battery.qml" }
    Loader { id: tune; active: root.faced; source: "Music.qml" }
    Loader { id: touch; active: facts.finger; source: "Touch.qml" }
    property bool fingerWrong: false
    property bool fingerWaits: false        // the reader said it is waiting; KDE takes two seconds more to say that there is one
    // Whoever has taught a finger is asked for it first. Writing, or the button, goes to the password, and Escape comes back
    property bool byHand: false
    readonly property bool fingerFirst: facts.finger && !byHand && !noPasswordReady && !waiting
    Connections {
        target: root.auth
        ignoreUnknownSignals: true
        function onNoninteractiveInfo(kind) { if (Number(kind) & 1) root.fingerWaits = true }
        function onNoninteractiveError(kind) {
            if (Number(kind) & 1) {
                root.fingerWaits = false
                if (!root.waiting && !root.noPasswordReady) fingerResume.restart()
            }
        }
        function onAuthenticatorTypesChanged() {
            const has = (Number(root.auth.authenticatorTypes) & 1) !== 0
            if (!has) root.fingerWaits = false
            else if (!root.fingerWaits && !root.waiting && !root.noPasswordReady) root.fingerAgain = true
        }
    }
    Timer { id: fingerRests; interval: 1800; onTriggered: root.fingerWrong = false }
    Connections { target: facts; function onRefused(finger) { if (finger) { root.fingerWrong = true; fingerRests.restart() } } }
    Connections { target: touch.item; function onMissed() { facts.refused(true) } }
    Facts {
        id: facts
        choice: root.hasCfg && config.choice ? String(config.choice) : ""
        quality: root.hasCfg && config.quality ? String(config.quality) : "balanced"
        animated: !(root.hasCfg && config.animated === false)
        words: { try { return JSON.parse(config.words) } catch (e) { return {} } }
        person: root.userName; picture: root.userImage; host: root.hasCfg && config.host ? String(config.host) : ""
        now: root.now; twelve: root.hasCfg && /a/i.test(config.clockFormat || "")
        typed: root.field.text.length; checking: root.waiting; ready: root.noPasswordReady; wrong: root.statusError; said: root.statusMsg; caps: root.capsLockOn
        finger: root.fingerWaits || !!root.auth && (Number(root.auth.authenticatorTypes) & 1) !== 0      // PamAuthenticator::Fingerprint; without a reader or a known finger, 0
        touching: touch.item ? touch.item.on : false
        keyboard: kbSwitcher.layoutNames && kbSwitcher.layoutNames.shortName ? String(kbSwitcher.layoutNames.shortName).toUpperCase() : ""
        keyboardName: kbSwitcher.layoutNames && kbSwitcher.layoutNames.longName ? String(kbSwitcher.layoutNames.longName) : ""
        keyboards: kbSwitcher.hasMultipleKeyboardLayouts ? 2 : 1
        battery: charge.item ? charge.item.said : null
        music: tune.item ? tune.item.said : null
        canSleep: !!root.power && root.power.canSuspend; canRestart: !!root.power && root.power.canReboot; canOff: !!root.power && root.power.canShutdown
        function enter() { root.submitPassword() }
        function clear() { root.clearPassword() }
        function focus() { root.field.forceActiveFocus() }
        function nextKeyboard() { kbSwitcher.keyboardLayout.switchToNextLayout() }
        function screenKeyboard() { root.toggleVirtualKeyboard() }
        function sleep() { root.clearPassword(); root.power.suspend() }
        function restart() { root.power.requestReboot(1) }      // 1: it has already been asked
        function off() { root.power.requestShutdown(1) }
        function previous() { tune.item?.previous() }
        function toggle() { tune.item?.toggle() }
        function next() { tune.item?.next() }
    }
    Timer { id: farewell; onTriggered: root.leave() }

    // ── ours ──
    Item {
        id: ours
        anchors.fill: parent
        visible: !root.faced
        // ── wallpaper (read-only, no controls to change it) ──
        // kscreenlocker already draws the wallpaper plugin (`org.kde.image`) behind; if `config.wallpaper` is set it is also loaded as a fallback.
        Image {
            anchors.fill: parent
            source: root.faced ? "" : root.wallpaperUrl
            fillMode: Image.PreserveAspectCrop
            asynchronous: true
            visible: status === Image.Ready
        }
        Rectangle {
            anchors.fill: parent
            color: Qt.rgba(0, 0, 0, root.veil)
        }

        // ── top bar: notifications without private content, Caps Lock, keyboard layout, and on-screen keyboard ──
        Item {
            id: topStrip
            anchors { left: parent.left; right: parent.right; top: parent.top; margins: 24 }
            height: 40

            Row {
                anchors { left: parent.left; verticalCenter: parent.verticalCenter }
                spacing: 8

                Rectangle {
                    visible: root.showNoticePill
                    height: 36; width: privTxt.implicitWidth + 24; radius: 18
                    color: Qt.alpha(root.surfaceColor, 0.86)
                    border { width: 1; color: Qt.alpha(root.textColor, 0.16) }
                    Text {
                        id: privTxt
                        anchors.centerIn: parent
                        text: qsTr("Session locked · Notifications hidden")
                        color: root.mutedColor
                        font { family: root.fontName; pixelSize: 13; weight: Font.Medium }
                    }
                }

                Rectangle {
                    visible: root.capsLockOn
                    height: 36; width: capsTxt.implicitWidth + 24; radius: 18
                    color: Qt.alpha(root.dangerColor, 0.92)
                    Text {
                        id: capsTxt
                        anchors.centerIn: parent
                        text: qsTr("Caps Lock is on")
                        color: "#ffffff"
                        font { family: root.fontName; pixelSize: 13; weight: Font.DemiBold }
                    }
                }
            }

            Row {
                anchors { right: parent.right; verticalCenter: parent.verticalCenter }
                spacing: 8

                Rectangle {
                    height: 36; width: kbLbl.implicitWidth + 24; radius: 18
                    color: Qt.alpha(root.surfaceColor, 0.86)
                    border { width: 1; color: Qt.alpha(root.textColor, 0.16) }
                    Text {
                        id: kbLbl
                        anchors.centerIn: parent
                        text: kbSwitcher.layoutNames && kbSwitcher.layoutNames.shortName
                              ? String(kbSwitcher.layoutNames.shortName).toUpperCase()
                              : Qt.locale().name.slice(0, 2).toUpperCase()
                        color: root.textColor
                        font { family: root.fontName; pixelSize: 13; weight: Font.DemiBold }
                    }
                    MouseArea {
                        anchors.fill: parent
                        cursorShape: Qt.PointingHandCursor
                        onClicked: kbSwitcher.keyboardLayout.switchToNextLayout()
                    }
                }

                Rectangle {
                    height: 36; width: vkbLbl.implicitWidth + 24; radius: 18
                    color: root.vkbOpen ? root.accentColor : Qt.alpha(root.surfaceColor, 0.86)
                    border { width: 1; color: Qt.alpha(root.textColor, 0.16) }
                    Text {
                        id: vkbLbl
                        anchors.centerIn: parent
                        text: qsTr("Keyboard")
                        color: root.vkbOpen ? root.onAccentColor : root.textColor
                        font { family: root.fontName; pixelSize: 13; weight: Font.DemiBold }
                    }
                    MouseArea {
                        anchors.fill: parent
                        cursorShape: Qt.PointingHandCursor
                        onClicked: root.toggleVirtualKeyboard()
                    }
                }
            }
        }

        // ── the clock away from the card, if the style asks for it ──
        component Clock: Column {
            id: clock
            property int align: Text.AlignHCenter
            spacing: 4
            readonly property string hour: Qt.locale().toString(root.now, (root.hasCfg && config.clockFormat) || Qt.locale().timeFormat(Locale.ShortFormat).replace(/:ss/, ""))
            // "3:16 p. m.": the figures big and the rest small beside them
            readonly property var parts: /^(.*\d)(\D*)$/.exec(hour) ?? ["", hour, ""]
            Row {
                x: clock.align === Text.AlignLeft ? 0 : Math.round((parent.width - width) / 2)
                spacing: Math.round(figures.font.pixelSize * 0.12)
                Text {
                    id: figures
                    horizontalAlignment: clock.align
                    text: root.clockStack ? clock.parts[1].replace(/[^\d]+/, "\n") : clock.parts[1]
                    lineHeight: root.clockStack ? 0.86 : 1
                    color: root.clockColor
                    style: Text.Raised; styleColor: Qt.rgba(0, 0, 0, 0.22)
                    font { family: root.fontName; pixelSize: root.compactLayout ? 40 : Math.round(76 * root.clockSize * (root.clockStack ? 1.3 : 1)); weight: Font.Bold }
                }
                Text {
                    visible: text !== "" && !root.clockStack
                    anchors.baseline: figures.baseline
                    text: clock.parts[2].trim()
                    color: root.clockColor
                    style: Text.Raised; styleColor: Qt.rgba(0, 0, 0, 0.22)
                    font { family: root.fontName; pixelSize: Math.round(figures.font.pixelSize * 0.36); weight: Font.DemiBold }
                }
            }
            Text {
                visible: !root.compactLayout
                width: parent.width
                horizontalAlignment: clock.align
                text: { const d = Qt.locale().toString(root.now, qsTr("dddd, MMMM d")); return d[0].toUpperCase() + d.slice(1) }
                color: "#ffffff"
                style: Text.Raised; styleColor: Qt.rgba(0, 0, 0, 0.3)
                font { family: root.fontName; pixelSize: Math.round(18 * Math.max(1, root.clockSize * 0.85)); weight: Font.Medium }
            }
        }
        Loader {
            id: apart
            active: root.clockPlace !== "center"
            readonly property bool side: root.clockPlace === "left" || root.clockPlace === "corner"
            x: side ? 64 : Math.round((parent.width - width) / 2)
            y: root.clockPlace === "top" ? 96 : root.clockPlace === "corner" ? parent.height - height - 64 : Math.round((parent.height - height) / 2)
            width: side ? Math.round(parent.width / 2) - 96 : parent.width - 128
            sourceComponent: Component { Clock { align: apart.side ? Text.AlignLeft : Text.AlignHCenter } }
        }

        // ── center: clock, date, and unlock card (adapts to short windows and open keyboard) ──

        Column {
            x: apart.side ? parent.width - width - Math.max(64, Math.round((parent.width / 2 - width) / 2)) : Math.round((parent.width - width) / 2)
            y: root.clockPlace === "top" ? Math.min(parent.height - height - 64, Math.max(apart.y + apart.height + 24, Math.round(parent.height * 0.72 - height / 2)))
                : Math.max(root.compactLayout ? 12 : 68, Math.round((root.availBottom - height) / 2))
            width: Math.min(380, parent.width - 32)
            spacing: root.compactLayout ? 8 : 24

            Clock {
                visible: root.clockPlace === "center" && (!root.vkbOpen || root.height >= 540)
                width: parent.width
            }

            Rectangle {
                width: parent.width
                implicitHeight: cardCol.implicitHeight + (root.compactLayout ? 24 : 48)
                radius: root.cardRadius
                color: root.bare ? "transparent" : Qt.alpha(root.surfaceColor, 0.92)
                border { width: root.bare ? 0 : 1; color: Qt.alpha(root.textColor, 0.16) }

                Column {
                    id: cardCol
                    anchors { left: parent.left; right: parent.right; top: parent.top; margins: root.compactLayout ? 12 : 24 }
                    spacing: root.compactLayout ? 8 : 16

                    Row {
                        anchors.horizontalCenter: parent.horizontalCenter
                        spacing: 12
                        Rectangle {
                            width: 44; height: 44; radius: 22
                            color: Qt.alpha(root.accentColor, 0.2)
                            border { width: 1; color: Qt.alpha(root.textColor, 0.16) }
                            clip: true
                            Image {
                                anchors.fill: parent
                                source: root.userImage ? (root.userImage.startsWith("file://") ? root.userImage : "file://" + root.userImage) : ""
                                fillMode: Image.PreserveAspectCrop
                                visible: status === Image.Ready
                            }
                            Text {
                                anchors.centerIn: parent
                                visible: !root.userImage
                                text: root.userName.slice(0, 1).toUpperCase()
                                color: root.overText
                                font { family: root.fontName; pixelSize: 18; weight: Font.Bold }
                            }
                        }
                        Text {
                            anchors.verticalCenter: parent.verticalCenter
                            text: root.userName
                            color: root.overText
                            font { family: root.fontName; pixelSize: 18; weight: Font.DemiBold }
                        }
                    }

                    Item {
                        id: wayIn
                        width: parent.width
                        height: root.fingerFirst ? touchIt.implicitHeight : written.implicitHeight
                        Behavior on height { enabled: facts.animated; NumberAnimation { duration: 200; easing.type: Easing.OutCubic } }

                        Column {
                            id: touchIt
                            z: 2
                            width: parent.width; spacing: 12
                            opacity: root.fingerFirst ? 1 : 0; visible: opacity > 0
                            Behavior on opacity { enabled: facts.animated; NumberAnimation { duration: 140 } }
                            readonly property color ink: root.fingerWrong ? root.dangerColor : facts.touching ? root.accentColor : root.overText
                            Item {
                                width: parent.width; height: root.compactLayout ? 104 : 168
                                // A drop of nacre glass, from components/Nakar/Parts/shaders/print.frag. A light goes down it once when it appears; it lights up with a finger on the reader, goes red if it is not known,
                                // and follows the pointer; meanwhile nothing moves
                                ShaderEffect {
                                    id: whorl
                                    width: parent.height; height: width; anchors.centerIn: parent; visible: !ridges.visible; fragmentShader: "print.frag.qsb"
                                    scale: facts.touching ? 0.96 : 1
                                    property real side: width * Screen.devicePixelRatio
                                    property real dark: root.overText.hslLightness > 0.5 ? 1 : 0
                                    property real much: facts.touching || root.fingerWrong ? 1 : 0
                                    property real rest: 0.85
                                    property real sweep: 0
                                    property real gone: 0
                                    property real wrong: root.fingerWrong ? 1 : 0
                                    property real lit: overPrint.hovered ? 1 : 0
                                    property point light: Qt.point(overPrint.point.position.x / width, overPrint.point.position.y / height)
                                    property color ink: root.overText
                                    property color own: root.accentColor
                                    property color bad: root.dangerColor
                                    HoverHandler { id: overPrint; enabled: facts.animated }
                                    Behavior on scale { enabled: facts.animated; NumberAnimation { duration: 160; easing.type: Easing.OutBack } }
                                    Behavior on much { enabled: facts.animated; NumberAnimation { duration: 420; easing.type: Easing.OutCubic } }
                                    Behavior on wrong { enabled: facts.animated; NumberAnimation { duration: 140 } }
                                    Behavior on lit { NumberAnimation { duration: 220 } }
                                    readonly property bool asks: root.fingerFirst && root.visible
                                    onAsksChanged: if (asks && facts.animated) greets.restart()
                                    Component.onCompleted: if (asks && facts.animated) greets.restart()
                                    NumberAnimation { id: greets; target: whorl; property: "sweep"; from: 0; to: 1; duration: 1500; easing.type: Easing.InOutSine }
                                    NumberAnimation { id: ripple; target: whorl; property: "gone"; from: 0; to: 1; duration: 700; easing.type: Easing.OutCubic; onStopped: whorl.gone = 0 }
                                    SequentialAnimation {
                                        id: shake
                                        NumberAnimation { target: whorl; property: "anchors.horizontalCenterOffset"; to: -7; duration: 60 }
                                        NumberAnimation { target: whorl; property: "anchors.horizontalCenterOffset"; to: 7; duration: 90 }
                                        NumberAnimation { target: whorl; property: "anchors.horizontalCenterOffset"; to: -4; duration: 80 }
                                        NumberAnimation { target: whorl; property: "anchors.horizontalCenterOffset"; to: 0; duration: 90; easing.type: Easing.OutCubic }
                                    }
                                    Connections { target: facts; enabled: facts.animated; function onTouchingChanged() { if (facts.touching) ripple.restart() } function onRefused(finger) { if (finger) shake.restart() } }
                                }
                                Shape {
                                    id: ridges
                                    visible: GraphicsInfo.api === GraphicsInfo.Software || whorl.status === ShaderEffect.Error      // without a graphics card to draw it, the lines alone
                                    width: 24; height: 24; anchors.centerIn: parent; scale: parent.height / 32 * (facts.touching ? 0.94 : 1); preferredRendererType: Shape.CurveRenderer
                                    Behavior on scale { enabled: facts.animated; NumberAnimation { duration: 160; easing.type: Easing.OutBack } }
                                    ShapePath {
                                        fillColor: "transparent"; strokeColor: touchIt.ink; strokeWidth: 1.25; capStyle: ShapePath.RoundCap; joinStyle: ShapePath.RoundJoin
                                        PathSvg { path: "M4.2 8.6C5.400 4.700 8.400 2.400 12 2.400c4.500 0 8 3.500 8 8.100 0 1.300 0 2.500-.1 3.700 M3.700 12.300c.1 1.400 0 2.700-.3 4 M6.100 18.900c.6-2.200.6-5 .6-8.400A5.300 5.300 0 0 1 12 5.100c3 0 5.300 2.400 5.300 5.400 0 3-.1 5.900-.7 8.700 M9 20.700c.6-2.900.5-6.400.5-10.200A2.550 2.550 0 0 1 12 7.900c1.400 0 2.500 1.100 2.500 2.600 0 3.900 0 7.400-.9 10.900 M12 10.700c.1 3.900 0 7.300-.7 10.900 M19.500 16.800c-.1.9-.2 1.700-.4 2.500" }
                                    }
                                }
                            }
                            Text {
                                width: parent.width; horizontalAlignment: Text.AlignHCenter
                                text: root.fingerWrong ? qsTr("That finger was not recognized") : facts.touching ? qsTr("Reading your fingerprint") : qsTr("Put your finger on the reader")
                                color: touchIt.ink
                                font { family: root.fontName; pixelSize: 15; weight: Font.DemiBold }
                            }
                            Rectangle {
                                anchors.horizontalCenter: parent.horizontalCenter
                                width: other.implicitWidth + 32; height: 36; radius: 18
                                color: Qt.alpha(root.overText, otherMa.containsMouse ? 0.16 : 0.08)
                                Text { id: other; anchors.centerIn: parent; text: qsTr("Use the password"); color: root.overText; font { family: root.fontName; pixelSize: 13; weight: Font.DemiBold } }
                                MouseArea { id: otherMa; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: { root.byHand = true; pwdField.forceActiveFocus() } }
                            }
                        }

                        // It is there from the beginning, although it is not seen: whoever starts to write is already writing the password
                        Column {
                            id: written
                            width: parent.width; spacing: root.compactLayout ? 8 : 16
                            opacity: root.fingerFirst ? 0 : 1
                            Behavior on opacity { enabled: facts.animated; NumberAnimation { duration: 140 } }

                            // Password field (hidden if unlocked without a password prompt)
                            Rectangle {
                                visible: !root.noPasswordReady
                                width: parent.width
                                height: 44
                                radius: Math.min(22, root.cardRadius)
                                color: Qt.alpha(root.raisedColor, root.bare ? 0.9 : 1)
                                border {
                                    width: pwdField.activeFocus ? 2 : 1
                                    color: root.statusError ? root.dangerColor : pwdField.activeFocus ? root.accentColor : Qt.alpha(root.textColor, 0.18)
                                }

                                TextInput {
                                    id: pwdField
                                    objectName: "pwdField"
                                    anchors { left: parent.left; leftMargin: 16; right: eyeBtn.left; rightMargin: 8; top: parent.top; bottom: parent.bottom }
                                    verticalAlignment: Text.AlignVCenter
                                    echoMode: root.showPassword ? TextInput.Normal : TextInput.Password
                                    color: root.textColor
                                    selectionColor: root.accentColor
                                    selectedTextColor: root.onAccentColor
                                    font { family: root.fontName; pixelSize: 15 }
                                    clip: true
                                    enabled: !root.waiting
                                    onTextChanged: if (text.length > 0) { idleClearTimer.restart(); root.byHand = true } else idleClearTimer.stop()
                                    onAccepted: root.submitPassword()
                                    Keys.onEscapePressed: { if (text === "") root.byHand = false; root.clearPassword() }
                                    Text {
                                        anchors { left: parent.left; verticalCenter: parent.verticalCenter }
                                        visible: !pwdField.text
                                        text: qsTr("Password")
                                        color: root.mutedColor
                                        font { family: root.fontName; pixelSize: 15 }
                                    }
                                }

                                Rectangle {
                                    id: eyeBtn
                                    anchors { right: parent.right; rightMargin: 6; verticalCenter: parent.verticalCenter }
                                    width: 44; height: 32; radius: 16
                                    color: eyeMa.containsMouse ? Qt.alpha(root.textColor, 0.1) : "transparent"
                                    Text {
                                        anchors.centerIn: parent
                                        text: root.showPassword ? qsTr("Hide") : qsTr("View")
                                        color: root.mutedColor
                                        font { family: root.fontName; pixelSize: 11; weight: Font.DemiBold }
                                    }
                                    MouseArea {
                                        id: eyeMa
                                        anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor
                                        onClicked: root.showPassword = !root.showPassword
                                    }
                                }
                            }

                            // Single primary action: Unlock or Enter (when !hadPrompt)
                            Rectangle {
                                id: enterBtn
                                width: parent.width
                                height: 44
                                radius: Math.min(22, root.cardRadius)
                                color: root.waiting ? Qt.alpha(root.accentColor, 0.6) : root.accentColor
                                Keys.onReturnPressed: root.submitPassword()
                                Keys.onSpacePressed: root.submitPassword()
                                Text {
                                    anchors.centerIn: parent
                                    text: root.noPasswordReady ? qsTr("Sign in") : root.waiting ? qsTr("Checking…") : qsTr("Unlock")
                                    color: root.onAccentColor
                                    font { family: root.fontName; pixelSize: 15; weight: Font.Bold }
                                }
                                MouseArea {
                                    anchors.fill: parent
                                    enabled: !root.waiting || root.noPasswordReady
                                    cursorShape: Qt.PointingHandCursor
                                    onClicked: root.submitPassword()
                                }
                            }
                        }
                        // What is not seen is not pressed
                        MouseArea { anchors.fill: parent; enabled: root.fingerFirst; visible: enabled; z: 1; onClicked: pwdField.forceActiveFocus() }
                    }

                    Rectangle {
                        visible: root.statusMsg !== ""
                        width: parent.width; height: said.implicitHeight + (root.bare ? 16 : 0); radius: 12
                        color: root.bare ? Qt.alpha(root.surfaceColor, 0.9) : "transparent"
                    Text {
                        id: said
                        anchors.verticalCenter: parent.verticalCenter
                        width: parent.width
                        horizontalAlignment: Text.AlignHCenter
                        wrapMode: Text.Wrap
                        text: root.statusMsg
                        color: root.statusError ? root.dangerColor : root.mutedColor
                        font { family: root.fontName; pixelSize: 13; weight: Font.Medium }
                    }
                    }
                }
            }
        }
    }

    // ── fallback on-screen keyboard (with Shift, symbols, space, and Spanish letters) ──
    Loader {
        anchors { left: parent.left; right: parent.right; bottom: parent.bottom; margins: 16 }
        active: root.vkbOpen
        sourceComponent: Component {
            Rectangle {
                height: 216; radius: root.cardRadius
                color: Qt.alpha(root.surfaceColor, 0.95)
                border { width: 1; color: Qt.alpha(root.textColor, 0.18) }
                readonly property var letterRows: [
                    ["1","2","3","4","5","6","7","8","9","0"],
                    ["q","w","e","r","t","y","u","i","o","p"],
                    ["a","s","d","f","g","h","j","k","l","ñ"],
                    ["⇧","z","x","c","v","b","n","m","⌫"],
                    ["#+=","space",".","-","_","↵"]
                ]
                readonly property var symbolRows: [
                    ["!","@","#","$","%","^","&","*","(",")"],
                    ["-","_","=","+","[","]","{","}","\\","|"],
                    [";",":","'","\"",",",".","<",">","/","?"],
                    ["~","`","¡","¿","€","£","¥","°","⌫"], // untranslated
                    ["ABC","space","á","é","í","↵"] // untranslated
                ]
                Column {
                    anchors.centerIn: parent; spacing: 6
                    Repeater {
                        model: root.vkbSymbols ? parent.parent.symbolRows : parent.parent.letterRows
                        Row {
                            required property var modelData
                            anchors.horizontalCenter: parent.horizontalCenter
                            spacing: 6
                            Repeater {
                                model: modelData
                                Rectangle {
                                    required property string modelData
                                    readonly property bool upper: (root.vkbShift || root.capsLockOn) && !root.vkbSymbols && modelData.length === 1
                                    width: modelData === "space" ? 160 : (modelData === "↵" || modelData === "#+=" || modelData === "ABC" || modelData === "⇧" || modelData === "⌫") ? 56 : 38
                                    height: 34; radius: 8
                                    color: (modelData === "⇧" && root.vkbShift) || keyMa.pressed ? root.accentColor : root.raisedColor
                                    border { width: 1; color: Qt.alpha(root.textColor, 0.14) }
                                    Text {
                                        anchors.centerIn: parent
                                        text: modelData === "space" ? qsTr("Space") : upper ? modelData.toUpperCase() : modelData
                                        color: (modelData === "⇧" && root.vkbShift) || keyMa.pressed ? root.onAccentColor : root.textColor
                                        font { family: root.fontName; pixelSize: 13; weight: Font.DemiBold }
                                    }
                                    MouseArea {
                                        id: keyMa
                                        anchors.fill: parent
                                        onClicked: {
                                            if (modelData === "⌫") root.field.text = root.field.text.slice(0, -1)
                                            else if (modelData === "↵") root.submitPassword()
                                            else if (modelData === "⇧") root.vkbShift = !root.vkbShift
                                            else if (modelData === "#+=" || modelData === "ABC") root.vkbSymbols = !root.vkbSymbols
                                            else if (modelData === "space") root.field.text += " "
                                            else {
                                                root.field.text += (upper ? modelData.toUpperCase() : modelData)
                                                if (root.vkbShift) root.vkbShift = false
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

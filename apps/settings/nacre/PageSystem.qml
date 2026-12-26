import QtQuick
import Nakar.Parts
import Nakar.Nacre
import ".."

// Pages 15–20 in Nacre: Date/datetime/language, Accounts, Privacy, Accessibility, Updates/versions, and About/diagnostics.
// All with Pairs + ASection + FieldRow/Toggle/PickRow (48 px rows) and Segments { even: true }.
Column {
    id: root
    property var app: null
    property bool slim: false
    property bool low: false

    width: parent ? parent.width : 600
    spacing: 24

    readonly property string pid: app ? app.pageId : "datetime"
    readonly property var hr: app && app.be && app.be.datetime ? app.be.datetime : ({})
    readonly property var idm: app && app.be && app.be.language ? app.be.language : ({})
    readonly property var cu: app && app.be && app.be.account ? app.be.account : ({})
    readonly property var prv: app && app.be && app.be.privacy ? app.be.privacy : ({})
    readonly property var acc: app && app.be && app.be.accessibility ? app.be.accessibility : ({})
    readonly property var sis: app && app.be && app.be.system ? app.be.system : ({})
    readonly property var dg: app && app.be && app.be.diagnostic ? app.be.diagnostic : ({})
    readonly property var eq: dg.machine || ({})

    property string tzSearch: ""
    property string newName: ""
    property string newHost: ""
    property int expandedGen: -1
    property bool showUpdateErrorDetail: false
    property string openRelease: ""
    readonly property var news: sis.news || ({ current: "", to: "", important: false, pending: [], history: [] })
    readonly property var updStatus: sis.status || ({ state: "idle", message: "", percent: null, when: 0, error: "" })
    readonly property bool updBusy: updStatus.state === "checking" || updStatus.state === "downloading" || updStatus.state === "building"

    // There is a newer version and nobody has asked for it yet
    readonly property bool updOffer: !updBusy && updStatus.state !== "ready" && (news.pending || []).length > 0

    function releaseDate(d) {
        var p = String(d || "").split("-");
        return p.length === 3 ? new Date(p[0], p[1] - 1, p[2]).toLocaleDateString(Qt.locale(), Locale.LongFormat) : "";
    }
    function startUpdate() {
        var go = function() { root.app.applyChange("system", "update", {}, null, qsTr("Preparing NakarOS %1").arg(news.to)); };
        if (!news.important) return go();
        var points = [];
        (news.pending || []).forEach(function(r) { (r.attention || []).forEach(function(t) { points.push("• " + t); }); });
        root.app.ask.confirm(qsTr("Before you update to NakarOS %1").arg(news.to),
            points.concat("", qsTr("Nothing changes until you restart, and you can roll back afterwards.")).join("\n"),
            go, qsTr("Update anyway"));
    }

    function relativeChecked(ts) {
        var n = Number(ts) || 0;
        if (n <= 0) return "";
        var diffMin = Math.max(0, Math.round((Date.now() / 1000 - n) / 60));
        if (diffMin < 2) return qsTr("checked just now");
        if (diffMin < 60) return qsTr("checked %1 min ago").arg(diffMin);
        var diffH = Math.round(diffMin / 60);
        if (diffH === 1) return qsTr("checked 1 hour ago");
        if (diffH < 24) return qsTr("checked %1 hours ago").arg(diffH);
        var diffD = Math.round(diffH / 24);
        return diffD === 1 ? qsTr("checked yesterday") : qsTr("checked %1 days ago").arg(diffD);
    }

    function updateHeadline() {
        var st = updStatus.state || "idle";
        if (st === "checking") return updStatus.message || qsTr("Checking for updates…");
        if (st === "downloading") return updStatus.message || qsTr("Downloading new version…");
        if (st === "building") return updStatus.message || qsTr("Preparing new version…");
        if (st === "ready") return qsTr("An update is ready: it will apply when you restart");
        if (st === "failed") return qsTr("Could not complete the update");
        if (updOffer) return qsTr("NakarOS %1 is available").arg(news.to);
        if (updStatus.offline) return qsTr("Could not check for updates");
        var rel = relativeChecked(updStatus.when);
        return rel ? qsTr("Up to date · %1").arg(rel) : qsTr("All up to date");
    }

    function friendlyLocale(code) {
        var raw = String(code || "").split(".")[0];
        if (!raw) return qsTr("Spanish");
        var loc = Qt.locale(raw);
        var lang = loc.nativeLanguageName || raw;
        lang = lang.charAt(0).toUpperCase() + lang.slice(1);
        var country = loc.nativeCountryName || "";
        return country ? qsTr("%1 (%2)").arg(lang).arg(country) : lang;
    }

    function friendlyZone(tz) {
        var s = String(tz || "UTC");
        var parts = s.split("/");
        var city = parts[parts.length - 1].replace(/_/g, " ");
        return city === "Bogota" ? "Bogotá" : city === "Mexico City" ? qsTr("Mexico City") : city; // untranslated
    }

    function friendlyGenDate(mtime) {
        var n = Number(mtime) || 0;
        if (n <= 0) return "";
        var d = new Date(n * 1000);
        var now = new Date();
        var hh = ("0" + d.getHours()).slice(-2);
        var mm = ("0" + d.getMinutes()).slice(-2);
        var timeStr = hh + ":" + mm;
        var dayDiff = Math.round((new Date(now.getFullYear(), now.getMonth(), now.getDate()).getTime() - new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime()) / 86400000);
        if (dayDiff === 0) return qsTr("Today at %1").arg(timeStr);
        if (dayDiff === 1) return qsTr("Yesterday at %1").arg(timeStr);
        return qsTr("%1 · %2").arg(d.toLocaleDateString(Qt.locale(), Locale.ShortFormat)).arg(timeStr);
    }

    function genSummary(g) {
        var k = String(g.kernel || "").replace(/^.*linux-/, "");
        if (k) return qsTr("Kernel %1").arg(k);
        return qsTr("Saved system version");
    }

    readonly property var filteredZones: {
        var list = hr.timezones || [];
        var q = tzSearch.trim().toLowerCase();
        if (!q) return [];
        return list.filter(function(z) { return String(z).toLowerCase().indexOf(q) >= 0; }).slice(0, 8);
    }

    function localeExampleDate() {
        var loc = Qt.locale(String(idm.current || "").split(".")[0] || "es_ES");
        return (new Date()).toLocaleDateString(loc, Locale.LongFormat);
    }

    function localeExampleNumber() {
        var loc = Qt.locale(String(idm.current || "").split(".")[0] || "es_ES");
        return Number(12345.67).toLocaleString(loc, "f", 2) + " · " + Number(49.90).toLocaleCurrencyString(loc);
    }

    PageHeader {
        app: root.app
        slim: root.slim
        title: root.pid === "datetime" ? qsTr("Date, time & language")
            : root.pid === "account" ? qsTr("Accounts")
            : root.pid === "privacy" ? qsTr("Privacy")
            : root.pid === "accessibility" ? qsTr("Accessibility")
            : root.pid === "system" ? qsTr("Updates")
            : qsTr("About & diagnostics")
        subtitle: root.pid === "datetime" ? qsTr("Automatic clock, city & time zone, system language, and regional formats.")
            : root.pid === "account" ? qsTr("Display name, password, unlock options, and other users.")
            : root.pid === "privacy" ? qsTr("See what uses your camera, mic, or location right now, permissions, and recent history.")
            : root.pid === "accessibility" ? qsTr("Zoom, larger text, typing aids, and reduced motion.")
            : root.pid === "system" ? qsTr("Saved system versions, what changed between them, and safe rollback.")
            : qsTr("Hardware details and a privacy-safe diagnostic report.")
        resettable: root.pid === "datetime" || root.pid === "privacy" || root.pid === "accessibility"
        modifiedCount: root.app ? root.app.be.modifiedList(root.pid).length : 0
    }

    // ==================== PAGE 15: DATE, TIME, AND LANGUAGE (Pairs) ====================
    Pairs {
        visible: root.pid === "datetime"
        width: parent.width

        ASection {
            app: root.app; anchorId: "clock"
            title: qsTr("Date & time")
            FieldRow {
                visible: !!root.hr.ntpManaged
                text: qsTr("Automatic date & time")
                hint: qsTr("Syncs the clock over the internet")
                value: qsTr("Always on")
            }
            Toggle {
                visible: !root.hr.ntpManaged
                width: parent.width
                text: qsTr("Automatic date & time")
                hint: qsTr("Syncs the clock over the internet")
                on: !!root.hr.ntp
                enabled: root.hr.canNtp !== false
                onToggled: root.app.applyChange("datetime", "apply", { ntp: !root.hr.ntp }, null, qsTr("Automatic time updated"))
            }
            FieldRow {
                text: qsTr("Time zone")
                value: root.friendlyZone(root.hr.timezone)
            }
            FieldRow {
                below: TextField {
                    id: tzField
                    width: parent.width
                    hint: qsTr("Search city (e.g. London, Madrid, New York)…")
                    icon: "search"
                    onTextChanged: root.tzSearch = text
                }
            }
            Repeater {
                model: root.filteredZones
                delegate: FieldRow {
                    required property var modelData
                    text: modelData
                    RoundButton {
                        size: 28; soft: true; label: qsTr("Choose")
                        onClicked: {
                            tzField.text = "";
                            root.app.applyChange("datetime", "apply", { timezone: modelData }, null, qsTr("Time zone: %1").arg(modelData));
                        }
                    }
                }
            }
            FieldRow {
                text: qsTr("Clock format")
                Segments {
                    even: true; pad: 10
                    options: [
                        { id: "24", label: qsTr("24 h") },
                        { id: "12", label: qsTr("12 h") }
                    ]
                    current: LocalTime.twelve ? "12" : "24"
                    onPicked: id => root.app.applyChange("datetime", "apply", { use24h: id === "24" }, null, qsTr("Clock format updated"))
                }
            }
            FieldRow {
                text: qsTr("First day of week")
                Segments {
                    even: true; pad: 8
                    options: [
                        { id: "1", label: qsTr("Monday") },
                        { id: "7", label: qsTr("Sunday") },
                        { id: "6", label: qsTr("Saturday") }
                    ]
                    current: String(LocalTime.firstDay || 7)
                    onPicked: id => root.app.applyChange("datetime", "apply", { firstDayOfWeek: Number(id) }, null, qsTr("First day of week updated"))
                }
            }
        }

        ASection {
            app: root.app; anchorId: "language"
            title: qsTr("Language & region")
            PickRow {
                width: parent.width
                icon: "globe"
                text: qsTr("System language")
                value: root.friendlyLocale(root.idm.current)
                onOpened: from => {
                    var list = root.idm.installed || [];
                    if (!list.length) return;
                    root.app.openPick(from, list.slice(0, 20).map(function(l) {
                        var code = typeof l === "string" ? l : (l.code || l.id || "");
                        var label = root.friendlyLocale(code);
                        return {
                            label: label,
                            on: code === root.idm.current,
                            fn: function() {
                                root.app.applyChange("language", "apply", { current: code }, null, qsTr("Language changed to %1").arg(label));
                            }
                        };
                    }));
                }
            }
            FieldRow {
                text: qsTr("Sample date")
                value: root.localeExampleDate()
            }
            FieldRow {
                text: qsTr("Numbers & currency")
                value: root.localeExampleNumber()
            }
            FieldRow {
                visible: !!root.idm.systemManaged
                text: qsTr("When changing language")
                hint: qsTr("Takes effect on next sign-in")
            }
        }
    }

    // ==================== PAGE 16: ACCOUNTS (Pairs) ====================
    Pairs {
        visible: root.pid === "account"
        width: parent.width

        ASection {
            app: root.app; anchorId: "profile"
            title: qsTr("Your account")
            FieldRow {
                below: Row {
                    width: parent.width; spacing: 14
                    Rectangle {
                        anchors.verticalCenter: parent.verticalCenter
                        width: 56; height: 56; radius: Theme.r(28); clip: true
                        color: Theme.fade(Theme.red, Theme.dark ? 0.24 : 0.14)
                        Image {
                            id: avatarImg
                            visible: !!root.cu.avatar && status === Image.Ready
                            anchors.fill: parent
                            source: root.cu.avatar ? ("file://" + root.cu.avatar) : ""
                            fillMode: Image.PreserveAspectCrop
                            asynchronous: true
                        }
                        Say {
                            visible: !avatarImg.visible
                            anchors.centerIn: parent
                            size: 22; strong: 700; color: Theme.accentText
                            text: (root.cu.name || root.cu.user || "U").charAt(0).toUpperCase()
                        }
                    }
                    Column {
                        anchors.verticalCenter: parent.verticalCenter
                        width: Math.max(80, parent.width - 56 - 14 - photoBtn.width - 12)
                        spacing: 2
                        Say { width: parent.width; size: 15; strong: 640; text: root.cu.name || root.cu.user || qsTr("User") }
                        Say { width: parent.width; quiet: true; size: 12.5; text: qsTr("%1 · %2").arg(root.cu.user ? "@" + root.cu.user : "").arg(root.cu.admin ? qsTr("Administrator") : qsTr("Standard account")) }
                    }
                    RoundButton {
                        id: photoBtn
                        anchors.verticalCenter: parent.verticalCenter
                        size: 32; soft: true; icon: "image"; label: qsTr("Change photo")
                        onClicked: {
                            if (root.app && root.app.chooser) {
                                root.app.chooser.open(qsTr("Choose profile photo"), function(p) {
                                    if (p) root.app.applyChange("account", "apply", { avatar: p }, null, qsTr("Profile photo updated"));
                                });
                            }
                        }
                    }
                }
            }
            FieldRow {
                text: qsTr("Display name")
                below: Row {
                    width: parent.width; spacing: 8
                    TextField {
                        id: nameField
                        width: Math.max(80, parent.width - saveNameBtn.width - 8)
                        hint: root.cu.name || qsTr("Your name")
                        onTextChanged: root.newName = text
                    }
                    RoundButton {
                        id: saveNameBtn
                        size: 36; soft: true; label: qsTr("Save")
                        enabled: root.newName.trim() !== "" && root.newName.trim() !== (root.cu.name || "")
                        onClicked: root.app.applyChange("account", "apply", { name: root.newName.trim() }, null, qsTr("Name updated"))
                    }
                }
            }
            FieldRow {
                text: qsTr("Password")
                hint: root.cu.passwordManaged ? qsTr("Managed by system configuration") : qsTr("Protects your session and administrator actions")
                RoundButton {
                    size: 32; soft: true; icon: "lock"; label: qsTr("Change password")
                    enabled: !root.cu.passwordManaged
                    onClicked: root.app.openPasswordDialog()
                }
            }
            FieldRow {
                text: qsTr("Screen lock")
                hint: qsTr("Timeout and password on wake")
                RoundButton { size: 30; soft: true; label: qsTr("Configure"); onClicked: root.app.go("power", "suspension", true) }
            }
            FieldRow {
                text: qsTr("At startup")
                hint: qsTr("Apps that launch when you sign in")
                RoundButton { size: 30; soft: true; label: qsTr("Configure"); onClicked: root.app.go("apps", "startup", true) }
            }
        }

        ASection {
            app: root.app; anchorId: "people"
            stretch: !!(root.cu.users && root.cu.users.length)
            title: qsTr("Other people on this computer")
            tools: [
                RoundButton { size: 28; soft: true; icon: "plus"; label: qsTr("Add"); onClicked: root.app.openAddUser() }
            ]
            FieldRow {
                visible: !(root.cu.users && root.cu.users.length)
                text: qsTr("Only your account exists")
                hint: qsTr("You can add accounts for other people")
            }
            Repeater {
                model: root.cu.users || []
                delegate: FieldRow {
                    required property var modelData
                    text: modelData.name || modelData.user
                    hint: modelData.admin ? qsTr("Administrator") : qsTr("Standard")
                    RoundButton {
                        visible: modelData.user !== root.cu.user
                        size: 28; danger: true; icon: "trash"; tip: qsTr("Delete account")
                        onClicked: root.app.ask.confirm(qsTr("Delete account “%1”").arg(modelData.user), qsTr("Requires administrator confirmation."), function() {
                            root.app.applyChange("account", "user_remove", { uid: modelData.uid, confirm: true }, null, qsTr("Account deleted"));
                        }, qsTr("DELETE"))
                    }
                }
            }
        }

        ASection {
            visible: !!(root.cu.fingerprint && root.cu.fingerprint.present)
            whole: true
            app: root.app; anchorId: "fingerprint"
            title: qsTr("Fingerprint")
            FieldRow {
                text: qsTr("Enrolled fingers")
                value: root.cu.fingerprint && root.cu.fingerprint.enrolled ? String(root.cu.fingerprint.enrolled.length) : "0"
                RoundButton { size: 30; soft: true; icon: "plus"; label: qsTr("Enroll"); onClicked: root.app.applyChange("account", "fingerprint_register", { finger: "right-index-finger" }, null, qsTr("Fingerprint enrolled")) }
                RoundButton { visible: !!(root.cu.fingerprint && root.cu.fingerprint.enrolled && root.cu.fingerprint.enrolled.length); size: 30; danger: true; label: qsTr("Delete"); onClicked: root.app.applyChange("account", "fingerprint_delete", {}, null, qsTr("Fingerprints cleared")) }
            }
        }
    }

    // ==================== PAGE 17: PRIVACY (Pairs) ====================
    Pairs {
        visible: root.pid === "privacy"
        width: parent.width

        ASection {
            app: root.app; anchorId: "sensores"
            title: qsTr("Camera, microphone & location")
            Toggle {
                visible: !!root.prv.micPresent
                width: parent.width
                text: qsTr("Mute microphone")
                hint: qsTr("Blocks microphone input system-wide")
                on: !!root.prv.micMuted
                onToggled: root.app.applyChange("privacy", "apply", { micMuted: !root.prv.micMuted }, null, !root.prv.micMuted ? qsTr("Microphone muted") : qsTr("Microphone unmuted"))
            }
            FieldRow {
                text: qsTr("Currently in use")
                readonly property var iu: root.prv.inUse || ({})
                readonly property var camera: iu.camera || []
                readonly property var mic: iu.mic || []
                readonly property var loc: iu.location || []
                hint: (camera.length || mic.length || loc.length)
                    ? qsTr("Camera: %1 · Mic: %2 · Location: %3").arg(camera.length ? camera.join(", ") : qsTr("none")).arg(mic.length ? mic.join(", ") : qsTr("none")).arg(loc.length ? loc.join(", ") : qsTr("none"))
                    : qsTr("No app is using them right now")
            }
            Repeater {
                model: root.prv.permissions ? (root.prv.permissions.camera || []) : []
                delegate: Toggle {
                    required property var modelData
                    width: parent.width
                    text: qsTr("Camera · %1").arg(modelData.app)
                    on: !!modelData.allowed
                    onToggled: root.app.applyChange("privacy", "apply", { permission: { resource: "camera", app: modelData.app, allowed: !modelData.allowed } }, null, qsTr("Permission updated"))
                }
            }
            FieldRow {
                text: qsTr("Non-portal apps")
                hint: qsTr("Not restricted per app; muting the mic blocks everything")
            }
        }

        ASection {
            app: root.app; anchorId: "recent"
            title: qsTr("Recent files")
            Toggle {
                width: parent.width
                text: qsTr("Remember recent files")
                hint: root.prv.recentCount ? qsTr("%1 items saved").arg(root.prv.recentCount) : qsTr("No items saved")
                on: root.prv.recentFilesEnabled !== false
                onToggled: root.app.applyChange("privacy", "apply", { recentFilesEnabled: root.prv.recentFilesEnabled === false }, null, qsTr("Recent files updated"))
            }
            FieldRow {
                text: qsTr("Recently opened list")
                hint: qsTr("Your actual files are not deleted")
                RoundButton {
                    size: 32; soft: true; icon: "trash"; label: qsTr("Clear history")
                    enabled: (root.prv.recentCount || 0) > 0
                    onClicked: root.app.ask.confirm(qsTr("Clear recent files"), qsTr("Your list of recently opened files will be cleared."), function() {
                        root.app.applyChange("privacy", "clean_recent", {}, null, qsTr("Recent history cleared"));
                    }, qsTr("CLEAR"))
                }
            }
        }
    }

    // ==================== PAGE 18: ACCESSIBILITY (Pairs) ====================
    Pairs {
        visible: root.pid === "accessibility"
        width: parent.width

        ASection {
            app: root.app; anchorId: "vision"
            title: qsTr("Vision & motion")
            Toggle { width: parent.width; text: qsTr("Screen zoom"); hint: qsTr("Magnify any area of the screen"); on: !!root.acc.zoomEnabled; onToggled: root.app.applyChange("accessibility", "apply", { zoomEnabled: !root.acc.zoomEnabled }, null, qsTr("Screen zoom updated")) }
            Toggle { width: parent.width; text: qsTr("Large text"); hint: qsTr("Increases overall text size"); on: !!root.acc.largeText; onToggled: root.app.applyChange("accessibility", "apply", { largeText: !root.acc.largeText }, null, qsTr("Large text updated")) }
            Toggle { width: parent.width; text: qsTr("Reduce motion"); hint: qsTr("Turns off animations and transitions"); on: !!root.acc.reduceMotion; onToggled: root.app.applyChange("accessibility", "apply", { reduceMotion: !root.acc.reduceMotion }, null, qsTr("Motion setting updated")) }
        }

        ASection {
            app: root.app; anchorId: "keyboard"
            title: qsTr("Keyboard & alerts")
            Toggle { width: parent.width; text: qsTr("Slow keys"); hint: qsTr("Requires holding each key briefly"); on: !!root.acc.slowKeys; onToggled: root.app.applyChange("accessibility", "apply", { slowKeys: !root.acc.slowKeys }, null, qsTr("Slow keys updated")) }
            Toggle { width: parent.width; text: qsTr("Bounce keys"); hint: qsTr("Ignores accidental rapid duplicate keypresses"); on: !!root.acc.bounceKeys; onToggled: root.app.applyChange("accessibility", "apply", { bounceKeys: !root.acc.bounceKeys }, null, qsTr("Bounce keys updated")) }
            Toggle { width: parent.width; text: qsTr("Sticky keys"); hint: qsTr("Press Ctrl, Alt, or Shift one key at a time"); on: !!root.acc.stickyKeys; onToggled: root.app.applyChange("accessibility", "apply", { stickyKeys: !root.acc.stickyKeys }, null, qsTr("Sticky keys updated")) }
            Toggle { visible: !!root.acc.screenReaderAvailable; width: parent.width; text: qsTr("Screen reader"); on: !!root.acc.screenReader; onToggled: root.app.applyChange("accessibility", "apply", { screenReader: !root.acc.screenReader }, null, qsTr("Screen reader updated")) }
            Toggle { width: parent.width; text: qsTr("Visual bell"); hint: qsTr("Flash screen instead of beep"); on: !!root.acc.visibleBell; onToggled: root.app.applyChange("accessibility", "apply", { visibleBell: !root.acc.visibleBell }, null, qsTr("Visual bell updated")) }
        }
    }

    // ==================== PAGE 19: UPDATES ====================
    Column {
        visible: root.pid === "system"
        width: parent.width
        spacing: 24

        Item {
            visible: !root.sis.servicePresent
            width: parent.width; height: 280
            Blank {
                icon: "refresh"
                title: qsTr("System updates unavailable")
                text: qsTr("This computer does not have the NakarOS update service installed.")
            }
        }

        Pairs {
            visible: !!root.sis.servicePresent
            width: parent.width

            ASection {
                whole: true
                app: root.app; anchorId: "versions"
                title: qsTr("Status")
                tools: [
                    RoundButton {
                        visible: !root.updBusy && root.updStatus.state !== "ready"
                        size: 28; filled: !root.updOffer; soft: root.updOffer; icon: "refresh"; label: qsTr("Check for updates")
                        onClicked: root.app.applyChange("system", "look", {}, null, qsTr("Checking for updates"))
                    },
                    RoundButton {
                        visible: root.updOffer
                        size: 28; filled: true; icon: "download"; label: root.updStatus.state === "failed" ? qsTr("Try again") : qsTr("Update")
                        onClicked: root.startUpdate()
                    },
                    RoundButton {
                        visible: root.updStatus.state === "ready"
                        size: 28; filled: true; icon: "power"; label: qsTr("Restart now")
                        onClicked: root.app.ask.confirm(
                            qsTr("Restart computer"),
                            qsTr("Open apps will close and the computer will start with the prepared version."),
                            function() { root.app.applyChange("system", "restart", { confirm: true }, null, qsTr("Restarting computer")); },
                            qsTr("Restart").toUpperCase()
                        )
                    }
                ]
                FieldRow {
                    text: root.updateHeadline()
                    hint: root.updStatus.state === "ready" && root.updStatus.to
                        ? qsTr("Prepared version: %1").arg(root.updStatus.to)
                        : root.updStatus.state === "failed"
                        ? (root.updStatus.message || qsTr("Your current system has not been modified."))
                        : root.updBusy ? qsTr("You can keep using the computer.")
                        : root.updStatus.offline ? qsTr("There may be no internet. It will be tried again on its own.")
                        : root.news.current ? qsTr("You have NakarOS %1").arg(root.news.current) : ""
                    value: root.updBusy && root.updStatus.percent !== null && root.updStatus.percent !== undefined
                        ? qsTr("%1%").arg(Math.round(Number(root.updStatus.percent)))
                        : ""
                    RoundButton {
                        visible: root.updStatus.state === "failed" && !!root.updStatus.error
                        size: 28; soft: true; on: root.showUpdateErrorDetail
                        label: root.showUpdateErrorDetail ? qsTr("Hide details") : qsTr("Show details")
                        onClicked: root.showUpdateErrorDetail = !root.showUpdateErrorDetail
                    }
                    below: Column {
                        width: parent.width; spacing: 8
                        Rectangle {
                            visible: root.updBusy
                            width: parent.width; height: 8; radius: Theme.r(4)
                            color: Theme.creamA(0.12); clip: true
                            Rectangle {
                                height: parent.height; radius: Theme.r(4); color: Theme.red
                                readonly property bool hasPct: root.updStatus.percent !== null && root.updStatus.percent !== undefined
                                width: hasPct
                                    ? Math.max(8, Math.round(parent.width * Math.max(0, Math.min(1, Number(root.updStatus.percent) / 100))))
                                    : Math.round(parent.width * 0.35)
                            }
                        }
                        Rectangle {
                            visible: root.updStatus.state === "failed" && root.showUpdateErrorDetail && !!root.updStatus.error
                            width: parent.width
                            height: errDetailTxt.implicitHeight + 16
                            radius: Theme.r(10)
                            color: Theme.creamA(0.06)
                            Say {
                                id: errDetailTxt
                                x: 10; y: 8; width: parent.width - 20
                                wrapMode: Text.WrapAnywhere; quiet: true; size: 11.5
                                text: root.updStatus.error || ""
                            }
                        }
                    }
                }
            }

            ASection {
                whole: true
                visible: (root.news.pending || []).length > 0
                app: root.app; anchorId: "news"
                title: qsTr("What changes")
                Repeater {
                    model: root.news.pending || []
                    delegate: FieldRow {
                        required property var modelData
                        text: qsTr("NakarOS %1").arg(modelData.version)
                        hint: root.releaseDate(modelData.date)
                        below: ReleaseNotes { release: modelData }
                    }
                }
            }

            ASection {
                whole: true
                visible: (root.news.history || []).length > 0
                app: root.app; anchorId: "history"
                title: qsTr("What each version brought")
                Repeater {
                    model: root.news.history || []
                    delegate: FieldRow {
                        id: past
                        required property var modelData
                        readonly property bool open: root.openRelease === modelData.version
                        text: qsTr("NakarOS %1").arg(modelData.version)
                        hint: root.releaseDate(modelData.date)
                        value: modelData.version === root.news.current ? qsTr("Installed", "version") : ""
                        RoundButton {
                            size: 28; soft: true; on: past.open; label: past.open ? qsTr("Hide") : qsTr("See changes")
                            onClicked: root.openRelease = past.open ? "" : modelData.version
                        }
                        below: ReleaseNotes { visible: past.open; release: past.open ? past.modelData : ({}) }
                    }
                }
            }

            ASection {
                whole: true
                visible: (root.sis.generations || []).length > 0
                title: qsTr("Saved versions")
                count: String((root.sis.generations || []).length)
                tools: [
                    RoundButton {
                        visible: !root.updBusy && (root.sis.generations || []).length > 3
                        size: 28; soft: true; icon: "trash"; label: qsTr("Clean old")
                        onClicked: root.app.ask.confirm(
                            qsTr("Clean old versions"),
                            qsTr("Versions older than 30 days will be removed, always keeping the 3 most recent."),
                            function() { root.app.applyChange("system", "clean", {}, null, qsTr("Old version cleanup started")); },
                            qsTr("Clean").toUpperCase()
                        )
                    }
                ]
                Repeater {
                    model: (root.sis.generations || []).slice(0, 10)
                    delegate: Column {
                        required property var modelData
                        readonly property bool isExp: root.expandedGen === modelData.number && !!(root.app && root.app.be.sysDiff)
                        width: parent.width
                        FieldRow {
                            text: root.friendlyGenDate(modelData.mtime) || qsTr("Saved version")
                            hint: qsTr("%1 · #%2").arg(root.genSummary(modelData)).arg(modelData.number)
                            Rectangle {
                                visible: !!modelData.current
                                height: 24; width: curLbl.implicitWidth + 16; radius: Theme.r(12)
                                color: Theme.fade(Theme.red, Theme.dark ? 0.24 : 0.14)
                                Say { id: curLbl; anchors.centerIn: parent; size: 11; strong: 650; color: Theme.accentText; text: qsTr("Current") }
                            }
                            RoundButton {
                                visible: !modelData.current && root.sis.currentGeneration
                                size: 28; soft: true; on: isExp; label: qsTr("Changes")
                                onClicked: {
                                    if (isExp) { root.expandedGen = -1; return; }
                                    root.expandedGen = modelData.number;
                                    root.app.be.call("system", "diff", { from: modelData.number, to: root.sis.currentGeneration }, function(r) { if (r.ok) root.app.be.sysDiff = r; });
                                }
                            }
                            RoundButton {
                                visible: !modelData.current && !root.updBusy
                                size: 28; soft: true; label: qsTr("Roll back")
                                onClicked: root.app.ask.confirm(
                                    qsTr("Roll back to version #%1").arg(modelData.number),
                                    qsTr("This version will be prepared for the next restart without deleting the current one."),
                                    function() { root.app.applyChange("system", "back", { generation: modelData.number }, null, qsTr("Preparing version #%1").arg(modelData.number)); },
                                    qsTr("Roll back").toUpperCase()
                                )
                            }
                        }
                        FieldRow {
                            visible: isExp
                            text: qsTr("Changes from current version")
                            hint: root.app && root.app.be.sysDiff
                                ? qsTr("%1 added · %2 updated · %3 removed").arg((root.app.be.sysDiff.added || []).length).arg((root.app.be.sysDiff.changed || []).length).arg((root.app.be.sysDiff.removed || []).length)
                                : ""
                        }
                    }
                }
            }

            ASection {
                whole: true
                visible: !!(root.sis.create && root.sis.create.canSwitch)
                app: root.app; anchorId: "create"
                title: qsTr("For creators")
                FieldRow {
                    id: tools
                    readonly property bool worn: !!(root.sis.create && root.sis.create.active)
                    text: qsTr("Tools to create themes and programs")
                    hint: qsTr("T3 Code, Claude Code, Codex and the programming languages, with the NakarOS guide for agents. They download now and are ready after a restart.")
                    value: worn ? qsTr("Installed", "tools") : ""
                    RoundButton {
                        visible: !root.updBusy
                        size: 32; soft: true
                        label: tools.worn ? qsTr("Remove") : qsTr("Install")
                        onClicked: root.app.applyChange("system", "create", { on: !tools.worn }, null, tools.worn ? qsTr("Removing the tools") : qsTr("Preparing the tools"))
                    }
                }
            }
        }
    }

    // ==================== PAGE 20: ABOUT AND DIAGNOSTICS (Pairs) ====================
    Pairs {
        visible: root.pid === "about"
        width: parent.width

        ASection {
            app: root.app; anchorId: "machine"
            title: qsTr("About this computer")
            FieldRow { visible: !!root.eq.hostname; text: qsTr("Computer name"); value: root.eq.hostname || "" }
            FieldRow { text: qsTr("System"); value: root.news.current ? qsTr("NakarOS %1").arg(root.news.current) : "NakarOS" }
            FieldRow { visible: !!root.eq.kernel; text: qsTr("Kernel"); value: root.eq.kernel || "" }
            FieldRow { visible: !!root.eq.cpu; text: qsTr("Processor"); value: root.eq.cpu || "" }
            FieldRow { visible: !!(root.eq.gpus && root.eq.gpus.length); text: qsTr("Graphics"); value: root.eq.gpus ? root.eq.gpus.join(", ") : "" }
            FieldRow { visible: !!root.eq.ramMb; text: qsTr("Memory"); value: root.eq.ramMb ? qsTr("%1 GB").arg(Qt.locale().toString(Math.round(root.eq.ramMb / 102.4) / 10, "f", 1)) : "" }
            FieldRow {
                visible: !root.dg.hostnameManaged
                below: Row {
                    width: parent.width; spacing: 8
                    TextField {
                        id: hostField
                        width: Math.max(80, parent.width - rnBtn.width - 8)
                        hint: qsTr("Change computer name")
                        onTextChanged: root.newHost = text
                    }
                    RoundButton {
                        id: rnBtn; size: 36; soft: true; label: qsTr("Rename")
                        enabled: root.newHost.trim() !== ""
                        onClicked: root.app.applyChange("machine", "rename", { hostname: root.newHost.trim() }, null, qsTr("Name updated"))
                    }
                }
            }
            FieldRow {
                visible: !!root.dg.hostnameManaged
                text: qsTr("Fixed system hostname")
                hint: qsTr("Set in system configuration")
            }
        }

        ASection {
            app: root.app; anchorId: "diagnostic"
            title: qsTr("Diagnostics")
            tools: [
                RoundButton { size: 28; filled: true; icon: "copy"; label: qsTr("Copy report"); onClicked: root.app.actions.act("copyReport") }
            ]
            FieldRow {
                text: qsTr("Report without personal data")
                hint: qsTr("No username, passwords, or network addresses")
            }
            Repeater {
                model: root.dg.checks || []
                delegate: FieldRow {
                    required property var modelData
                    text: modelData.name || ""
                    hint: modelData.detail || ""
                    VIcon {
                        name: modelData.status === "error" ? "close" : modelData.status === "absent" ? "info" : "check"
                        size: 16
                        color: modelData.status === "error" ? Theme.danger : modelData.status === "absent" ? Theme.muted : Theme.accentText
                    }
                }
            }
        }
    }
}

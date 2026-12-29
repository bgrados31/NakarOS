//@ pragma AppId org.nakar.settings
import QtQuick
import Quickshell
import Quickshell.Io
import Nakar.Parts
import Nakar.Files
import "nacre" as Nacre
import "tactical" as Tactical
import Nakar.Index
import "KeyMap.js" as KeyMap
import "Menus.js" as Menus
import "Drafts.js" as Drafts

// Engine for the NakarOS Settings app: state, history, natural-language search,
// undo, 15 s display revert timer, dialogs, shortcuts, and IPC. Faces only render.
AppWindow {
    id: win
    title: pageMeta ? qsTr("%1 — Settings").arg(Pages.displayTitle(pageMeta, be.hw)) : qsTr("Settings")
    implicitWidth: 1280
    implicitHeight: 820

    property string pageId: "startup"
    property string anchorId: ""
    property int anchorTick: 0
    property bool full: false
    property bool drawerOpen: false
    property bool capturingShortcut: false

    // Back / forward history
    property var backStack: []
    property var forwardStack: []
    readonly property bool canBack: backStack.length > 0
    readonly property bool canForward: forwardStack.length > 0
    property int switchMs: 0

    // Buscador global
    property string searchText: ""
    property bool searchOpen: false
    property var searchResults: []
    property int searchIndex: 0

    // Session undo + persistent recent history
    property var undoStack: []
    readonly property bool canUndo: undoStack.length > 0
    readonly property var recentChanges: prefs.get("recent") || []
    readonly property var pinnedPages: prefs.get("pinned") || []

    // 15 s countdown to confirm risky display changes
    property bool displayPending: false
    property int displaySeconds: 15

    // Helper dialog state
    property var qrData: ({})
    property string pendingShortcutKey: ""
    property var pendingShortcutTarget: null

    readonly property var pageMeta: Pages.byId(pageId)
    readonly property var visiblePages: Pages.visibleList(be.hw)
    readonly property var look: face.item
    readonly property Item behind: look ? look.behind : null
    readonly property bool asking: ask.shown || qrDlg.shown || pwDlg.shown || wifiDlg.shown || printerDlg.shown || customKeyDlg.shown || autostartDlg.shown || userDlg.shown || leaveDlg.shown

    readonly property alias be: backend
    readonly property alias actions: actEngine
    readonly property alias menu: ctxMenu
    readonly property alias ask: askDlg
    readonly property alias toast: toastBar
    readonly property alias chooser: fileChooser

    Prefs {
        id: prefs
        path: win.stateDir + "/nakar/settings.json"
        defaults: ({
            pinned: [],
            recent: []
        })
    }

    Backend { id: backend; app: win }
    Actions { id: actEngine; app: win }
    Chooser { id: fileChooser; bin: win.bin }

    function begin() {
        be.start();
        var arg = Quickshell.env("NAKAR_FILE") || "";
        if (arg) openTarget(arg);
        refocus();
    }

    function refocus() {
        if (!asking && !searchOpen && !capturingShortcut) keys.forceActiveFocus();
    }

    function openTarget(raw) {
        var t = Pages.parseTarget(raw);
        go(t.page, t.anchor, true);
    }

    function go(id, anchor, pushHistory) {
        var t0 = Date.now();
        var targetPage = Pages.byId(id).id;
        var targetAnchor = anchor || "";
        if (pushHistory !== false && (targetPage !== pageId || targetAnchor !== anchorId)) {
            var bs = backStack.slice();
            bs.push({ page: pageId, anchor: anchorId });
            if (bs.length > 30) bs.shift();
            backStack = bs;
            forwardStack = [];
        }
        if (pageId === "storage" && targetPage !== "storage") be.cancelSpaceScan();
        pageId = targetPage;
        anchorId = targetAnchor;
        drawerOpen = false;
        closeSearch();
        var meta = Pages.byId(targetPage);
        be.loadArea(meta.area, false);
        if (targetAnchor) anchorTick++;
        switchMs = Math.round(Date.now() - t0);
    }

    function back() {
        if (!backStack.length) return;
        var bs = backStack.slice();
        var prev = bs.pop();
        var fs = forwardStack.slice();
        fs.push({ page: pageId, anchor: anchorId });
        backStack = bs;
        forwardStack = fs;
        go(prev.page, prev.anchor, false);
    }

    function forward() {
        if (!forwardStack.length) return;
        var fs = forwardStack.slice();
        var next = fs.pop();
        var bs = backStack.slice();
        bs.push({ page: pageId, anchor: anchorId });
        forwardStack = fs;
        backStack = bs;
        go(next.page, next.anchor, false);
    }

    function stepPage(dir) {
        var list = visiblePages;
        if (!list.length) return;
        var idx = 0;
        for (var i = 0; i < list.length; i++) if (list[i].id === pageId) { idx = i; break; }
        var next = (idx + dir + list.length) % list.length;
        go(list[next].id, "", true);
    }

    function reloadCurrent() {
        var meta = Pages.byId(pageId);
        be.loadArea(meta.area, true, function(r) {
            if (r && r.ok) toast.show(qsTr("Data refreshed"));
        });
    }

    // ---- Buscador ----
    function focusSearch(initial) {
        searchOpen = true;
        if (initial !== undefined && initial !== null && initial !== "") {
            setSearch(initial);
        }
        if (look && look.focusSearch) look.focusSearch(initial || "");
    }

    function setSearch(q) {
        searchText = String(q || "");
        searchResults = Search.query(searchText, be.hw);
        searchIndex = 0;
        searchOpen = searchText.trim().length > 0;
    }

    function closeSearch() {
        searchOpen = false;
        searchText = "";
        searchResults = [];
        searchIndex = 0;
        if (look && look.clearSearch) look.clearSearch();
        refocus();
    }

    function stepSearch(delta) {
        if (!searchResults.length) return;
        searchIndex = (searchIndex + delta + searchResults.length) % searchResults.length;
    }

    function openSearchResult(idx) {
        var i = (idx !== undefined && idx >= 0) ? idx : searchIndex;
        if (!searchResults.length || i >= searchResults.length) return;
        var hit = searchResults[i];
        go(hit.page, hit.anchor, true);
    }

    // ---- Pinned on Home ----
    function isPinned(id) {
        return pinnedPages.indexOf(id) >= 0;
    }

    function togglePin(id) {
        if (!id || id === "startup") return;
        var list = pinnedPages.slice();
        var i = list.indexOf(id);
        if (i >= 0) {
            list.splice(i, 1);
            toast.show(qsTr("Unpinned from Home"));
        } else {
            list.push(id);
            toast.show(qsTr("Pinned to Home"));
        }
        prefs.set("pinned", list);
    }

    // ---- Apply changes with recent history and undo ----
    function addRecent(page, anchor, label) {
        var list = (prefs.get("recent") || []).slice();
        list.unshift({ page: page, anchor: anchor || "", label: label, ts: Date.now() });
        if (list.length > 8) list = list.slice(0, 8);
        prefs.set("recent", list);
    }

    function recordUndo(label, undoFn) {
        var st = undoStack.slice();
        st.push({ label: label, fn: undoFn });
        if (st.length > 25) st.shift();
        undoStack = st;
    }

    // Settings wait for "Save changes" on their page; actions (connect, delete, use this theme) happen at once
    function applyChange(area, action, payload, undoFn, label, cb) {
        if (Drafts.waits(area, action, payload)) {
            be.stage(area, action, payload);
            if (cb) cb({ ok: true, waits: true });
            return;
        }
        applyNow(area, action, payload, undoFn, label, cb);
    }
    readonly property int unsaved: be.pendingOn(pageId)
    function changesText(n) { return n === 1 ? qsTr("1 unsaved change") : qsTr("%1 unsaved changes").arg(n); }
    function saveChanges(all, then) {
        var page = pageId, label = qsTr("Changes in %1").arg(Pages.displayTitle(pageMeta, be.hw));
        be.save(all ? "" : page, (bad, undo, needs) => {
            if (undo.length) {
                recordUndo(label, () => undo.slice().reverse().forEach(u => be.call(u.area, u.action, u.payload)));
                addRecent(page, "", label);
            }
            if (bad.length) toast.show(bad.find(e => e) || qsTr("Some changes could not be saved"), true);
            else toast.show(needs === "relogin" ? qsTr("Saved · Applies on next sign-in") : needs === "rebuild" ? qsTr("Saved · Requires system rebuild") : qsTr("Changes saved"));
            if (then) then(!bad.length);
        });
    }
    function discardChanges() { be.discard(pageId); }
    mayClose: () => { if (!be.pending) return true; leaveDlg.popup(); return false; }

    function applyNow(area, action, payload, undoFn, label, cb) {
        be.call(area, action, payload, function(r) {
            if (r.ok) {
                if (undoFn) recordUndo(label || qsTr("Change", "noun"), undoFn);
                if (label) {
                    addRecent(pageId, anchorId, label);
                    toast.show(r.needs === "relogin"
                        ? qsTr("%1 · Applies on next sign-in").arg(label)
                        : r.needs === "rebuild"
                        ? qsTr("%1 · Requires system rebuild").arg(label)
                        : label);
                }
            } else if (r.error) {
                toast.show(r.error, true);
            }
            if (cb) cb(r);
        });
    }

    function undoLast() {
        if (!undoStack.length) {
            toast.show(qsTr("No recent changes to undo"));
            return;
        }
        var st = undoStack.slice();
        var entry = st.pop();
        undoStack = st;
        if (entry && entry.fn) {
            entry.fn();
            toast.show(qsTr("Undone: %1").arg(entry.label));
        }
    }

    // ---- Restore factory defaults per page ----
    function confirmResetPage() {
        var meta = Pages.byId(pageId);
        if (!meta || !meta.resettable) return;
        ask.confirm(
            qsTr("Reset %1").arg(Pages.displayTitle(meta, be.hw)),
            qsTr("Settings on this page will be reset to their defaults. You can undo this if you change your mind."),
            function() {
                var area = meta.area;
                var prevSnap = JSON.parse(JSON.stringify(be[area] || {}));
                be.forget(area);
                be.call(area, "restore", {}, function(r) {
                    if (r.ok) {
                        if (area === "shortcuts") be.loadArea("shortcuts", true);
                        else if (area === "apps") be.loadArea("apps", true);
                        addRecent(pageId, "", qsTr("Defaults restored in %1").arg(meta.shortTitle));
                        toast.show(qsTr("Defaults restored"));
                    } else if (r.error) {
                        toast.show(r.error, true);
                    }
                    var _ = prevSnap;
                });
            },
            qsTr("Restore", "defaults").toUpperCase()
        );
    }

    // ---- 15 s display protection ----
    function startDisplayGuard(secs) {
        displaySeconds = secs || 15;
        displayPending = true;
        displayTimer.restart();
    }

    function applyDisplays(outputs) {
        be.call("screens", "apply", { outputs: outputs, timeoutSec: 15 }, function(r) {
            if (r.ok) {
                be.loadArea("screens", true);
                startDisplayGuard(r.confirmTimeout || 15);
                addRecent("screens", "monitors", qsTr("Display settings"));
            } else if (r.error) {
                toast.show(r.error, true);
            }
        });
    }

    function confirmDisplayChange() {
        displayTimer.stop();
        displayPending = false;
        be.call("screens", "confirm", {}, function() {
            be.loadArea("screens", true);
            toast.show(qsTr("Display settings saved"));
        });
    }

    function revertDisplayChange() {
        displayTimer.stop();
        displayPending = false;
        be.call("screens", "undo", {}, function() {
            be.loadArea("screens", true);
            toast.show(qsTr("Display settings reverted"));
        });
    }

    Timer {
        id: displayTimer
        interval: 1000
        repeat: true
        running: win.displayPending
        onTriggered: {
            if (win.displaySeconds > 1) {
                win.displaySeconds--;
            } else {
                win.revertDisplayChange();
            }
        }
    }

    // ---- Shared dialogs ----
    function showWifiQr(ssid) {
        be.call("network", "qr", { ssid: ssid }, function(r) {
            if (r.ok) {
                qrData = r;
                qrDlg.popup();
            } else if (r.error) {
                toast.show(r.error, true);
            }
        });
    }

    function openWifiConnect(ssid, hidden) {
        wifiSsidField.text = ssid || "";
        wifiPassField.text = "";
        wifiHiddenCheck.checked = !!hidden;
        wifiDlg.popup();
    }

    // An address the person types: "dns", "proxy" or "pac"
    function openAddress(what, now) {
        addressDlg.what = what;
        adText.text = now || "";
        addressDlg.error = "";
        addressDlg.popup();
    }

    function openPasswordDialog() {
        pwCur.text = "";
        pwNew.text = "";
        pwRep.text = "";
        pwDlg.error = "";
        pwDlg.popup();
    }

    function openAddPrinter() {
        prName.text = "";
        prUri.text = "ipp://";
        prModel.text = "everywhere";
        printerDlg.error = "";
        printerDlg.popup();
    }

    function openCustomShortcut() {
        ckLabel.text = "";
        ckCmd.text = "";
        ckKeys.text = "";
        customKeyDlg.error = "";
        customKeyDlg.popup();
    }

    function openAddAutostart() {
        asName.text = "";
        asExec.text = "";
        autostartDlg.error = "";
        autostartDlg.popup();
    }

    function openAddUser() {
        usUser.text = "";
        usName.text = "";
        usAdmin.checked = false;
        usPass.text = "";
        usAgain.text = "";
        userDlg.error = "";
        userDlg.popup();
    }

    // ---- The face of the theme ----
    Loader {
        id: face
        anchors.fill: parent
        readonly property string which: Theme.ready ? Theme.face : ""
        onWhichChanged: if (which) setSource(which + "/Face.qml", { app: win })
        Component.onCompleted: if (which && !item) setSource(which + "/Face.qml", { app: win })
        onLoaded: Qt.callLater(win.begin)
    }

    Item {
        id: keys
        focus: true
        Keys.onPressed: ev => ev.accepted = KeyMap.handle(win, ev)
    }

    // ---- Closing with something not saved ----
    Dialog {
        id: leaveDlg
        title: win.changesText(win.be.pending)
        buttons: [{ text: qsTr("Close without saving"), act: "leave" }, { text: qsTr("Save changes"), act: "save", filled: true }]
        enterAct: "save"
        onChosen: act => { close(); if (act === "save") win.saveChanges(true, fine => { if (fine) Qt.quit(); }); else Qt.quit(); }
        onClosed: win.refocus()
    }

    // ---- Wi-Fi QR dialog ----
    Dialog {
        id: qrDlg
        title: qsTr("Share Wi‑Fi via QR").toUpperCase()
        subtitle: win.qrData.ssid ? qsTr("Scan with your phone camera to join “%1”.").arg(win.qrData.ssid) : ""
        accept: qsTr("Close").toUpperCase()
        boxWidth: 380
        onAccepted: close()
        onVisibleChanged: if (!visible) win.refocus()
        Column {
            width: parent.width; spacing: 12
            QrCode {
                anchors.horizontalCenter: parent.horizontalCenter
                width: 210; height: 210
                gridSize: win.qrData.size || 0
                modules: win.qrData.modules || []
            }
            Text {
                width: parent.width
                horizontalAlignment: Text.AlignHCenter
                wrapMode: Text.Wrap
                text: win.qrData.security === "open" ? qsTr("Open network (no password)") : qsTr("Includes this network's saved password")
                color: Theme.muted; font.family: Theme.ui; font.pixelSize: 12
            }
        }
    }

    // ---- Connect Wi-Fi / hidden network dialog ----
    Dialog {
        id: wifiDlg
        title: (wifiHiddenCheck.checked ? qsTr("Connect to hidden network") : qsTr("Connect to Wi‑Fi")).toUpperCase()
        subtitle: qsTr("The password is sent directly to the network service and never stored in Settings.")
        accept: qsTr("Connect").toUpperCase()
        canAccept: wifiSsidField.text.trim() !== ""
        onAccepted: {
            var ssid = wifiSsidField.text.trim();
            var pass = wifiPassField.text;
            var hid = wifiHiddenCheck.checked;
            close();
            win.be.call("network", "wifi_connect", { ssid: ssid, password: pass, hidden: hid }, function(r) {
                if (r.ok) {
                    win.addRecent("network", "wifi", qsTr("Wi‑Fi connection “%1”").arg(ssid));
                    win.toast.show(qsTr("Connected to “%1”").arg(ssid));
                } else if (r.error) {
                    win.toast.show(r.error, true);
                }
            });
        }
        onVisibleChanged: if (!visible) win.refocus()
        Column {
            width: parent.width; spacing: 10
            TextField { id: wifiSsidField; width: parent.width; hint: qsTr("Network name"); icon: "wifi" }
            TextField {
                id: wifiPassField; width: parent.width; hint: qsTr("Password (leave blank if open)"); icon: "lock"
                input.echoMode: showWifiPw.checked ? TextInput.Normal : TextInput.Password
                onAccepted: if (wifiDlg.canAccept) wifiDlg.accepted()
            }
            Check { id: showWifiPw; text: qsTr("Show password"); checked: false; onToggled: checked = !checked }
            Check { id: wifiHiddenCheck; text: qsTr("Hidden network"); checked: false; onToggled: checked = !checked }
        }
    }

    // ---- Address dialog: DNS, proxy ----
    Dialog {
        id: addressDlg
        property string what: ""
        readonly property var says: ({
            dns: { title: qsTr("DNS servers"), about: qsTr("One or more addresses, separated by commas."), hint: qsTr("Address (e.g. 1.1.1.1, 9.9.9.9)"), done: qsTr("DNS updated") },
            proxy: { title: qsTr("Network proxy"), about: qsTr("The address of the proxy and its port."), hint: qsTr("Address (e.g. 192.168.1.10:8080)"), done: qsTr("Manual proxy") },
            pac: { title: qsTr("Automatic proxy"), about: qsTr("The address of the file that says which proxy to use."), hint: qsTr("Address (e.g. http://example.org/proxy.pac)"), done: qsTr("Automatic proxy") }
        })[what] ?? ({ title: "", about: "", hint: "", done: "" })
        title: says.title.toUpperCase()
        subtitle: says.about
        accept: qsTr("Apply").toUpperCase()
        canAccept: adText.text.trim() !== ""
        onAccepted: {
            const text = adText.text.trim();
            const payload = what === "dns" ? { mode: "manual", servers: text.split(/[\s,;]+/).filter(s => s) } : what === "pac" ? { mode: "auto", pacUrl: text } : { mode: "manual", http: text };
            win.be.call("network", what === "dns" ? "dns" : "proxy", payload, r => {
                if (r.ok) { addressDlg.close(); win.toast.show(says.done); }
                else addressDlg.error = r.error || "";
            });
        }
        onVisibleChanged: if (!visible) win.refocus()
        Column {
            width: parent.width; spacing: 10
            TextField { id: adText; width: parent.width; hint: addressDlg.says.hint; icon: "globe"; onAccepted: if (addressDlg.canAccept) addressDlg.accepted() }
        }
    }

    // ---- Change password dialog ----
    Dialog {
        id: pwDlg
        title: qsTr("Change password").toUpperCase()
        subtitle: qsTr("Your current password is verified by the system and never stored in plain text.")
        accept: qsTr("Change").toUpperCase()
        canAccept: pwCur.text.length > 0 && pwNew.text.length >= 4 && pwNew.text === pwRep.text
        onAccepted: {
            busy = true; error = "";
            win.be.call("account", "password", { current: pwCur.text, "new": pwNew.text }, function(r) {
                pwDlg.busy = false;
                if (r.ok) {
                    pwDlg.close();
                    win.toast.show(qsTr("Password updated"));
                } else {
                    pwDlg.error = r.error || qsTr("Could not change password");
                }
            });
        }
        onClosed: { pwCur.text = ""; pwNew.text = ""; pwRep.text = ""; win.refocus(); }
        Column {
            width: parent.width; spacing: 10
            TextField { id: pwCur; width: parent.width; hint: qsTr("Current password"); icon: "lock"; input.echoMode: TextInput.Password }
            TextField { id: pwNew; width: parent.width; hint: qsTr("New password (at least 4 characters)"); icon: "lock"; input.echoMode: TextInput.Password }
            TextField { id: pwRep; width: parent.width; hint: qsTr("Repeat new password"); icon: "lock"; input.echoMode: TextInput.Password; onAccepted: if (pwDlg.canAccept) pwDlg.accepted() }
            Text {
                visible: pwRep.text.length > 0 && pwNew.text !== pwRep.text
                text: qsTr("New passwords do not match.")
                color: Theme.danger; font.family: Theme.ui; font.pixelSize: 12
            }
        }
    }

    // ---- Add printer dialog ----
    Dialog {
        id: printerDlg
        title: qsTr("Add printer").toUpperCase()
        subtitle: qsTr("Enter the printer name and network address.")
        accept: qsTr("Add").toUpperCase()
        canAccept: prName.text.trim() !== "" && prUri.text.indexOf("://") > 0
        onAccepted: {
            win.be.call("printers", "add", { name: prName.text.trim(), uri: prUri.text.trim(), model: prModel.text.trim() || "everywhere" }, function(r) {
                if (r.ok) { printerDlg.close(); win.toast.show(qsTr("Printer added")); }
                else printerDlg.error = r.error || qsTr("Could not add printer");
            });
        }
        onVisibleChanged: if (!visible) win.refocus()
        Column {
            width: parent.width; spacing: 10
            TextField { id: prName; width: parent.width; hint: qsTr("Name without spaces (e.g. HomePrinter)") }
            TextField { id: prUri; width: parent.width; hint: qsTr("Address (e.g. ipp://192.168.1.50/ipp/print)") }
            TextField { id: prModel; width: parent.width; hint: qsTr("Driver (everywhere)") }
        }
    }

    // ---- Create custom shortcut dialog ----
    Dialog {
        id: customKeyDlg
        title: qsTr("New custom shortcut").toUpperCase()
        subtitle: qsTr("Assign a key combination to launch any app or command.")
        accept: qsTr("Create").toUpperCase()
        canAccept: ckLabel.text.trim() !== "" && ckCmd.text.trim() !== ""
        onAccepted: {
            win.be.call("shortcuts", "create", { label: ckLabel.text.trim(), command: ckCmd.text.trim(), keys: ckKeys.text.trim() }, function(r) {
                if (r.ok) {
                    customKeyDlg.close();
                    win.addRecent("shortcuts", "own", qsTr("Custom shortcut “%1”").arg(ckLabel.text.trim()));
                    win.toast.show(qsTr("Shortcut created"));
                } else {
                    customKeyDlg.error = r.error || qsTr("Could not create shortcut");
                }
            });
        }
        onVisibleChanged: if (!visible) win.refocus()
        Column {
            width: parent.width; spacing: 10
            TextField { id: ckLabel; width: parent.width; hint: qsTr("Name (e.g. Open notes)") }
            TextField { id: ckCmd; width: parent.width; hint: qsTr("Command (e.g. nakar terminal)") }
            TextField { id: ckKeys; width: parent.width; hint: qsTr("Keys (e.g. Super+Alt+N)") }
        }
    }

    // ---- Add startup app dialog ----
    Dialog {
        id: autostartDlg
        title: qsTr("Add to startup").toUpperCase()
        subtitle: qsTr("This app will launch automatically when you sign in.")
        accept: qsTr("Add").toUpperCase()
        canAccept: asName.text.trim() !== "" && asExec.text.trim() !== ""
        onAccepted: {
            win.be.call("apps", "startup", { add: { name: asName.text.trim(), exec: asExec.text.trim() } }, function(r) {
                if (r.ok) {
                    autostartDlg.close();
                    win.be.loadArea("apps", true);
                    win.toast.show(qsTr("Added to startup"));
                } else autostartDlg.error = r.error || qsTr("Could not add");
            });
        }
        onVisibleChanged: if (!visible) win.refocus()
        Column {
            width: parent.width; spacing: 10
            TextField { id: asName; width: parent.width; hint: qsTr("App name") }
            TextField { id: asExec; width: parent.width; hint: qsTr("Command to run") }
        }
    }

    // ---- Add user dialog ----
    Dialog {
        id: userDlg
        title: qsTr("Add person to computer").toUpperCase()
        subtitle: qsTr("Create a new user account via the system accounts service.")
        accept: qsTr("Create").toUpperCase()
        canAccept: usUser.text.trim() !== "" && usPass.text.length >= 4 && usPass.text === usAgain.text
        onAccepted: {
            busy = true; error = "";
            win.be.call("account", "user_create", { user: usUser.text.trim(), name: usName.text.trim() || usUser.text.trim(), password: usPass.text, admin: usAdmin.checked }, function(r) {
                userDlg.busy = false;
                if (r.ok) { userDlg.close(); win.toast.show(qsTr("Account created")); }
                else userDlg.error = r.error || qsTr("Could not create account");
            });
        }
        onVisibleChanged: if (!visible) win.refocus()
        Column {
            width: parent.width; spacing: 10
            TextField { id: usUser; width: parent.width; hint: qsTr("Username (lowercase, no spaces)") }
            TextField { id: usName; width: parent.width; hint: qsTr("Display name") }
            TextField { id: usPass; width: parent.width; hint: qsTr("Password (at least 4 characters)"); icon: "lock"; input.echoMode: TextInput.Password }
            TextField { id: usAgain; width: parent.width; hint: qsTr("Repeat the password"); icon: "lock"; input.echoMode: TextInput.Password; onAccepted: if (userDlg.canAccept) userDlg.accepted() }
            Check { id: usAdmin; text: qsTr("Administrator account"); checked: false; onToggled: checked = !checked }
        }
    }

    IpcHandler {
        target: "settings"
        function open(p: string): void { win.openTarget(p); }
        function act(order: string): void { win.actions.act(order); }
    }

    // ---- Dropdown menu supporting `act` and local `fn` callbacks ----
    property var _menuCbs: ({})
    function openPick(from, items, right) {
        var cbs = {};
        var mapped = (items || []).map(function(it, idx) {
            if (it.sep) return it;
            if (it.fn) {
                var key = "__cb:" + idx;
                cbs[key] = it.fn;
                return Object.assign({}, it, { act: key });
            }
            return it;
        });
        _menuCbs = cbs;
        ctxMenu.openFrom(from, mapped, !!right);
    }

    Menu {
        id: ctxMenu
        behind: win.behind
        onPicked: a => {
            if (win._menuCbs && win._menuCbs[a]) {
                var fn = win._menuCbs[a];
                win._menuCbs = {};
                fn();
                win.refocus();
            } else {
                win.actions.act(a);
            }
        }
        onVisibleChanged: if (!visible) win.refocus()
    }
    Ask { id: askDlg; onClosed: win.refocus() }
    Toast {
        id: toastBar
        x: Math.round((win.look ? win.look.middleX : win.width / 2) - width / 2)
        y: (win.look ? win.look.toastY(height) : win.height - height - 26) - (win.unsaved > 0 || be.saving ? 60 : 0)      // above the bar for saving
    }
}

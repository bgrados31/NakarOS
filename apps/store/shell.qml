//@ pragma AppId org.nakar.store
import QtQuick
import Nakar.Parts
import Nakar.Files
import Quickshell
import Quickshell.Io
import "FormatStore.js" as FS
import "KeyMap.js" as KeyMap
import "Menus.js" as Menus
import "tactical" as Tactical
import "nacre" as Nacre

// NakarOS Store: shared engine for both faces (`nacre/` and `tactical/`).
// Talks to `nakar store listen` via `Talk` (line-delimited JSON, live queue events).
AppWindow {
    id: win
    title: detailCard ? qsTr("%1 · Store").arg(appName) : searching ? qsTr("Search · Store") : qsTr("Store")
    implicitWidth: 1360
    implicitHeight: 860

    readonly property var look: face.item
    readonly property Item behind: look ? look.behind : null
    readonly property bool nacre: Theme.face === "nacre"
    readonly property bool slim: width < 640
    readonly property bool low: height < 440

    // ── live connection with `nakar store listen` ───────────────────────────
    Talk {
        id: talk
        command: win.nakar("store", "listen")
        onTold: ev => win.handleEvent(ev)
        onBroke: win.say(qsTr("The Store will restart the next time you use it"), true)
    }

    // ── estado global ───────────────────────────────────────────────────────
    property bool ready: false
    property var status: ({ ready: false, flatpak: true, nix: true, remotes: [], appsCatalog: 0, appsNix: 0, offline: false, recovery: null, settings: { autoUpdate: false, verifyDaily: true, lastCheck: 0 }, measure: false, plugged: true, freeSpace: 0 })
    property var collectionsData: []
    property var homeData: ({ featured: [], collections: [], popular: [], recent: [], categories: [], totalCatalog: 0, offline: false })
    property var activeCollection: null
    property bool homeLoaded: false

    // navigation
    property string page: "start"       // inicio | explorar | biblioteca | actualizaciones | descargas
    property var history: []
    readonly property bool searching: query.trim() !== ""
    readonly property bool canGoBack: !!detailCard || !!activeCollection || searching

    // browse categories
    property string catKey: "all"
    property string catOrigin: "flathub" // flathub | nix | all
    property string catSort: "popular"   // popular | recientes | nombre
    property bool catVerified: false
    property var catItems: []
    property int catTotal: 0
    property bool catLoading: false
    property int catReq: 0

    // instant search
    property string query: ""
    property bool searchOpen: false
    property string searchOrigin: "all" // all | flathub | nix
    property bool searchVerified: false
    property var searchRes: ({ q: "", corrected: null, equivalence: null, items: [], total: 0, nixTotal: 0, ms: 0 })
    property bool searchLoading: false
    property int searchReq: 0

    // app details card
    property var detailCard: null
    property var detail: null
    property bool detailLoading: false
    property int detailReq: 0
    readonly property string appName: detail && detail.name ? detail.name : detailCard ? (detailCard.name || detailCard.id || "") : ""

    // mis programas (biblioteca)
    property var installedData: ({ items: [], totalBytes: 0, counters: { all: 0, flathub: 0, nix: 0, file: 0, system: 0, unused: 0 } })
    property var installedMap: ({})
    property string libFilter: "all"
    property string libSort: "name"
    property bool libLoading: false

    // actualizaciones
    property var updatesData: ({ items: [], lastCheck: 0, autoUpdate: false, verifyDaily: true, plugged: true, measure: false })
    property var updatesMap: ({})
    property bool updatesLoading: false

    // descargas / cola viva
    property var queueData: ({ current: null, pendings: [], history: [] })
    readonly property int activeJobCount: (queueData.current ? 1 : 0) + (queueData.pendings ? queueData.pendings.length : 0)

    // sources, versions, viewer, and local file
    property var remotes: []
    property var fileInspect: null
    readonly property bool fileSheetShown: fileDlg.shown
    readonly property bool remotesShown: remDlg.shown
    readonly property bool versionsShown: verDlg.shown
    property bool versionsLoading: false
    property var versionsList: []
    property string versionsAppId: ""
    property string versionsAppName: ""
    property bool lightboxShown: false
    property var lightboxShots: []
    property int lightboxIndex: 0

    // light in-memory cache of URLs already resolved by Rust (disk cache capped at 150 MB)
    property var imgCache: ({})
    function fetchImage(url, cb) {
        if (!url) return 0;
        if (imgCache[url]) { cb(imgCache[url]); return 0; }
        return talk.ask("image", { url: url }, r => {
            if (r.ok && r.path) {
                const local = Format.url(r.path);
                imgCache[url] = local;
                cb(local);
            }
        });
    }
    function cancelImage(reqId) { if (reqId > 0) talk.cancel(reqId); }

    // ── UI helpers and job status ───────────────────────────────────────────
    readonly property bool asking: menu.visible || ask.shown || fileSheetShown || remotesShown || versionsShown
    function say(t, bad) { if (t) toast.show(t, !!bad); }
    function refocus() { keys.forceActiveFocus(); }
    function toggleFull() { win.visibility = win.visibility === Window.FullScreen ? Window.Windowed : Window.FullScreen; }

    function jobFor(appId) {
        if (!appId) return null;
        if (queueData.current && queueData.current.id === appId) return queueData.current;
        const p = queueData.pendings || [];
        for (let i = 0; i < p.length; i++) if (p[i].id === appId) return p[i];
        return null;
    }

    function actionState(app) {
        if (!app || !app.id) return { kind: "none", label: "", can: false, progress: -1 };
        const j = jobFor(app.id);
        if (j) {
            const p = j.progress >= 0 ? Math.round(j.progress) : -1;
            const label = j.state === "in_queue" ? qsTr("Queued") : (p >= 0 ? qsTr("%1 · %2%").arg(FS.opVerb(j.op)).arg(p) : qsTr("%1…").arg(FS.opVerb(j.op)));
            return { kind: "busy", label: label, can: false, progress: p >= 0 ? p / 100 : -1, job: j };
        }
        const inst = installedMap[app.id] || (detail && detail.id === app.id ? detail.installed : null);
        if (inst) {
            if (updatesMap[app.id]) return { kind: "update", label: qsTr("Update"), icon: "download", can: true, progress: -1 };
            return { kind: "open", label: qsTr("Open"), icon: "play", can: true, progress: -1 };
        }
        return { kind: "install", label: qsTr("Install"), icon: "download", can: true, progress: -1 };
    }

    // ── initial load and refreshes ──────────────────────────────────────────
    function loadStatus() {
        talk.ask("state", {}, r => {
            if (!r.ok) return;
            win.status = r;
            win.remotes = r.remotes || [];
            win.ready = true;
            loadHome();
            loadInstalled();
            loadUpdates(false);
            loadQueue();
            loadCategory(catKey, false);
        });
    }

    function loadHome() {
        talk.ask("cover", { collections: win.collectionsData }, r => {
            if (r.ok) win.homeData = r;
            win.homeLoaded = true;
        });
    }

    function loadCategory(key, append) {
        if (catReq > 0) talk.cancel(catReq);
        const offset = append ? catItems.length : 0;
        catLoading = true;
        catReq = talk.ask("category", {
            key: key || "all",
            origin: catOrigin,
            verifiedOnly: catVerified,
            order: catSort,
            offset: offset,
            limit: 120
        }, r => {
            win.catReq = 0;
            win.catLoading = false;
            if (!r.ok) return;
            win.catTotal = r.total || 0;
            win.catItems = append ? win.catItems.concat(r.items || []) : (r.items || []);
        });
    }

    function loadMoreCategory() {
        if (catLoading || catItems.length >= catTotal) return;
        loadCategory(catKey, true);
    }

    function loadInstalled() {
        libLoading = true;
        talk.ask("installed", { order: libSort, filter: libFilter }, r => {
            win.libLoading = false;
            if (!r.ok) return;
            win.installedData = r;
            // Keep a fast map of all installed apps (if filtered, request 'all' only for the map when needed)
            if (win.libFilter === "all") rebuildInstalledMap(r.items || []);
            else talk.ask("installed", { order: "name", filter: "all" }, allR => { if (allR.ok) rebuildInstalledMap(allR.items || []); });
        });
    }

    function rebuildInstalledMap(list) {
        const m = {};
        for (let i = 0; i < list.length; i++) m[list[i].id] = list[i];
        win.installedMap = m;
    }

    function loadUpdates(checkNow) {
        updatesLoading = true;
        talk.ask("updates", { check: !!checkNow }, r => {
            win.updatesLoading = false;
            if (!r.ok) return;
            win.updatesData = r;
            const m = {};
            (r.items || []).forEach(u => m[u.id] = u);
            win.updatesMap = m;
            if (checkNow) say((r.items || []).length ? qsTr("%1 updates available").arg(r.items.length) : qsTr("All your apps are up to date"));
        });
    }

    function loadQueue() {
        talk.ask("state_queue", {}, r => {
            if (r.ok) win.queueData = r;
        });
    }

    function syncCatalog(force) {
        say(qsTr("Updating catalog…"));
        talk.ask("synchronize", { force: !!force }, r => {
            if (!r.ok) return say(r.error || qsTr("Could not update the catalog"), true);
            loadStatus();
            say(r.offline ? qsTr("Offline: using local catalog") : r.change ? qsTr("Catalog updated (%1 apps)").arg(r.appsCatalog) : qsTr("Catalog is already up to date"));
        });
    }

    // ── live queue events ───────────────────────────────────────────────────
    function handleEvent(ev) {
        if (!ev || !ev.event) return;
        if (ev.event === "queue" && ev.data) {
            queueData = ev.data;
        } else if (ev.event === "job" && ev.data) {
            const j = ev.data;
            if (j.state === "ongoing" || j.state === "retrying") {
                queueData = Object.assign({}, queueData, { current: j });
            } else if (j.state === "done" || j.state === "error" || j.state === "cancelled") {
                if (j.state === "done") say(j.name + " · " + FS.opDone(j.op));
                else if (j.state === "error") say(qsTr("%1: %2").arg(j.name).arg(j.error || qsTr("operation failed")), true);
                else if (j.state === "cancelled") say(qsTr("%1 · operation canceled").arg(j.name));
                loadInstalled();
                loadUpdates(false);
                if (detailCard && (detailCard.id === j.id || j.op === "update_all")) reloadDetail();
            }
        }
    }

    function closeAll() { menu.close(); fileDlg.close(); remDlg.close(); verDlg.close(); lightboxShown = false; }

    // ── navigation and search ───────────────────────────────────────────────
    function go(p) {
        closeAll();
        detailCard = null;
        detail = null;
        activeCollection = null;
        if (searching || searchOpen) { query = ""; searchOpen = false; }
        page = p;
        if (p === "explore" && !catItems.length) loadCategory(catKey, false);
        else if (p === "library") loadInstalled();
        else if (p === "updates") loadUpdates(false);
        else if (p === "downloads") loadQueue();
        refocus();
    }

    function openCollection(col) {
        detailCard = null;
        detail = null;
        activeCollection = col;
        page = "start";
        refocus();
    }

    function pickCategory(key) {
        catKey = key;
        loadCategory(key, false);
    }

    function setCatOrigin(o) { catOrigin = o; loadCategory(catKey, false); }
    function setCatSort(s) { catSort = s; loadCategory(catKey, false); }
    function toggleCatVerified() { catVerified = !catVerified; loadCategory(catKey, false); }

    function setLibFilter(f) { libFilter = f; loadInstalled(); }
    function setLibSort(s) { libSort = s; loadInstalled(); }

    function setQuery(t) {
        query = t;
        if (t.trim() !== "") {
            detailCard = null;
            detail = null;
            activeCollection = null;
            searchOpen = true;
            searchTimer.restart();
        } else {
            searchTimer.stop();
            searchRes = { q: "", corrected: null, equivalence: null, items: [], total: 0, nixTotal: 0, ms: 0 };
            searchLoading = false;
        }
    }

    function runSearch() {
        const q = query.trim();
        if (!q) return;
        if (searchReq > 0) talk.cancel(searchReq);
        searchLoading = true;
        searchReq = talk.ask("search", { q: q, origin: searchOrigin, verifiedOnly: searchVerified, limit: 80 }, r => {
            win.searchReq = 0;
            win.searchLoading = false;
            if (r.ok) win.searchRes = r;
        });
    }
    Timer { id: searchTimer; interval: 70; onTriggered: win.runSearch() }

    function setSearchOrigin(o) { searchOrigin = o; if (searching) runSearch(); }
    function toggleSearchVerified() { searchVerified = !searchVerified; if (searching) runSearch(); }
    function focusSearch(initial) {
        searchOpen = true;
        if (look && look.focusSearch) look.focusSearch(initial || "");
        if (initial) setQuery(query + initial);
    }
    function clearSearch() { query = ""; searchOpen = false; searchRes = { q: "", corrected: null, equivalence: null, items: [], total: 0, nixTotal: 0, ms: 0 }; refocus(); }

    function openApp(appOrId, originHint) {
        const card = typeof appOrId === "string"
            ? { id: appOrId, name: appOrId, origin: originHint || "" }
            : appOrId;
        if (!card || !card.id) return;
        closeAll();
        detailCard = card;
        detail = null;
        detailLoading = true;
        askDetail(card, originHint);
        refocus();
    }
    function askDetail(card, originHint) {
        if (detailReq > 0) talk.cancel(detailReq);
        detailReq = talk.ask("entry", { appId: card.id, origin: card.origin || originHint || "" }, r => {
            win.detailReq = 0;
            win.detailLoading = false;
            if (r.ok) win.detail = r;
            else win.say(r.error || qsTr("Could not open app details"), true);
        });
    }

    // when a job finishes: new data arrives without clearing the card or closing anything open above it
    function reloadDetail() {
        if (detailCard) askDetail(detailCard);
    }

    function goBack() {
        if (lightboxShown) { closeLightbox(); return; }
        if (detailCard) { detailCard = null; detail = null; refocus(); return; }
        if (activeCollection) { activeCollection = null; refocus(); return; }
        if (searching || searchOpen) { clearSearch(); return; }
        if (page !== "start") go("start");
    }

    // ── operations and safe confirmations ───────────────────────────────────
    function sendJob(opts) {
        talk.ask("enqueue", opts, r => {
            if (r.ok) {
                if (r.queue) win.queueData = r.queue;
                win.say(qsTr("%1 · added to downloads").arg(opts.name || opts.appId));
                return;
            }
            if (r.code === "metered") {
                ask.confirm(qsTr("Metered connection"), r.error, () => {
                    sendJob(Object.assign({}, opts, { acceptMeasure: true }));
                }, qsTr("Download anyway"));
            } else if (r.code === "unfree") {
                ask.confirm(qsTr("Non-free app (Nix)"), qsTr("%1\n\nThis app's source code is proprietary and not reviewed by the community.").arg(r.error), () => {
                    sendJob(Object.assign({}, opts, { allowUnfree: true }));
                }, qsTr("Install anyway"));
            } else if (r.code === "insecure") {
                ask.confirm(qsTr("Security warning (Nix)"), qsTr("%1\n\nInstalling packages marked as insecure may expose your data.").arg(r.error), () => {
                    sendJob(Object.assign({}, opts, { allowInsecure: true }));
                }, qsTr("I understand the risk, install"));
            } else {
                win.say(r.error || qsTr("Could not start the operation"), true);
            }
        });
    }

    function primaryAction(app) {
        if (!app || !app.id) return;
        const st = actionState(app);
        if (!st.can) return;
        if (st.kind === "open") {
            launchApp(app);
        } else if (st.kind === "update") {
            updateApp(app);
        } else {
            sendJob({
                op: "install",
                appId: app.id,
                name: app.name || app.id,
                origin: app.origin || "flathub",
                remote: app.remote || "flathub",
                icon: app.icon || ""
            });
        }
    }

    function uninstallApp(app, wipeData) {
        if (!app || !app.id) return;
        if (app.guarded || app.origin === "system") return say(qsTr("This app comes with NakarOS and cannot be uninstalled"), true);
        const run = () => sendJob({
            op: "remove",
            appId: app.id,
            name: app.name || app.id,
            origin: app.origin || "flathub",
            icon: app.icon || "",
            deleteData: !!wipeData
        });
        if (wipeData) {
            ask.confirm(
                qsTr("Uninstall and delete data"),
                qsTr("\"%1\" will be removed and its data folder sent to trash if possible.").arg(app.name || app.id),
                run,
                qsTr("Uninstall and delete")
            );
        } else {
            run();
        }
    }

    function updateApp(app) {
        sendJob({
            op: "update",
            appId: app.id,
            name: app.name || app.id,
            origin: app.origin || "flathub",
            icon: app.icon || ""
        });
    }

    function updateAll() {
        if (!(updatesData.items || []).length) return say(qsTr("No pending updates"));
        sendJob({ op: "update_all", appId: "all", name: qsTr("All apps"), origin: "flathub" });
    }

    function cancelJob(jobId) {
        talk.ask("cancel_job", { jobId: jobId }, r => {
            if (r.ok) win.queueData = r;
        });
    }

    function retryJob(jobId) {
        talk.ask("retry_job", { jobId: jobId }, r => {
            if (r.ok && r.queue) win.queueData = r.queue;
            else if (!r.ok) win.say(r.error || qsTr("Could not retry"), true);
        });
    }

    function clearHistory() {
        talk.ask("clean_history", {}, r => {
            if (r.ok && r.queue) win.queueData = r.queue;
        });
    }

    function repairFlatpak() {
        sendJob({ op: "repair", appId: "flatpak:repair", name: qsTr("Flatpak repair"), origin: "flathub" });
    }

    function recover(action) {
        talk.ask("recover", { action: action }, r => {
            if (r.ok) {
                win.status = Object.assign({}, win.status, { recovery: null });
                win.say(r.message || qsTr("Done"));
                loadQueue();
            }
        });
    }

    function launchApp(app) {
        talk.ask("open", { appId: app.id, origin: app.origin || "" }, r => {
            if (r.ok) say(qsTr("Opening %1").arg(app.name || app.id));
            else say(r.error || qsTr("Could not open the app"), true);
        });
    }

    function launchNakarApp(nakarName) {
        Quickshell.execDetached(win.nakar("app", nakarName));
    }

    // ── permissions, versions, sources, and settings ────────────────────────
    function togglePermission(appId, key, active) {
        talk.ask("change_permission", { appId: appId, key: key, active: active }, r => {
            if (!r.ok) return win.say(r.error || qsTr("Could not change the permission"), true);
            if (win.detail && win.detail.id === appId) {
                win.detail = Object.assign({}, win.detail, { permissions: r });
            }
            win.say(qsTr("Permission updated"));
        });
    }

    function resetPermissions(appId) {
        talk.ask("reset_permissions", { appId: appId }, r => {
            if (!r.ok) return win.say(r.error || qsTr("Could not reset"), true);
            if (win.detail && win.detail.id === appId) {
                win.detail = Object.assign({}, win.detail, { permissions: r });
            }
            win.say(qsTr("Default permissions restored"));
        });
    }

    function openVersions(app) {
        if (!app || !app.id) return;
        versionsAppId = app.id;
        versionsAppName = app.name || app.id;
        versionsList = [];
        versionsLoading = true;
        verDlg.popup();
        talk.ask("versions", { appId: app.id, remote: app.remote || "flathub" }, r => {
            win.versionsLoading = false;
            if (r.ok) win.versionsList = r.commits || [];
            else win.say(r.error || qsTr("Could not check version history"), true);
        });
    }

    function rollbackTo(commit) {
        verDlg.close();
        sendJob({ op: "rollback", appId: versionsAppId, name: versionsAppName, origin: "flathub", commit: commit });
    }

    function openRemotes() {
        remDlg.popup();
        talk.ask("origins", {}, r => { if (r.ok) win.remotes = r.remotes || []; });
    }

    function addRemote(name, url) {
        talk.ask("origin_add", { name: name, url: url }, r => {
            if (r.ok) { win.remotes = r.remotes || []; win.say(qsTr("Source added")); }
            else win.say(r.error || qsTr("Could not add the source"), true);
        });
    }

    function removeRemote(name) {
        ask.confirm(qsTr("Remove source"), qsTr("\"%1\" will no longer be checked for new installations and updates.").arg(name), () => {
            talk.ask("origin_remove", { name: name }, r => {
                if (r.ok) { win.remotes = r.remotes || []; win.say(qsTr("Source removed")); }
                else win.say(r.error || qsTr("Could not remove the source"), true);
            });
        }, qsTr("Remove source"));
    }

    function toggleRemote(name, active) {
        talk.ask("origin_activate", { name: name, active: active }, r => {
            if (r.ok) win.remotes = r.remotes || [];
            else win.say(r.error || qsTr("Could not change the source"), true);
        });
    }

    function saveSettings(autoUpdate, verifyDaily) {
        talk.ask("settings", { autoUpdate: autoUpdate, verifyDaily: verifyDaily }, r => {
            if (!r.ok) return;
            win.status = Object.assign({}, win.status, { settings: r });
            win.updatesData = Object.assign({}, win.updatesData, { autoUpdate: r.autoUpdate, verifyDaily: r.verifyDaily });
            if (win.updatesLoading) loadUpdates(false);     // what was in flight still carried the previous setting
            win.say(r.autoUpdate ? qsTr("Apps will update automatically") : qsTr("Apps won't update automatically"));
        });
    }

    // ── local files and screenshot viewer ───────────────────────────────────
    Chooser { id: chooser; bin: win.bin }
    Places { id: places; home: win.homeDir; trashDir: "" }
    function chooseFile() {
        chooser.files(places.xdg.DOWNLOAD, paths => inspectFile(paths[0]), { title: qsTr("Install from file") });
    }

    function inspectFile(path) {
        const clean = Format.fromUrl(path);
        talk.ask("inspect_file", { path: clean }, r => {
            if (!r.ok) return win.say(r.error || qsTr("Could not read that file"), true);
            win.fileInspect = r;
            fileDlg.popup();
        });
    }

    function installInspectedFile(customName) {
        if (!fileInspect || !fileInspect.supported) return;
        const fi = fileInspect;
        fileDlg.close();
        sendJob({
            op: "file_install",
            appId: fi.id || ("file:" + (customName || fi.name)),
            name: customName || fi.name,
            origin: fi.kind === "appimage" ? "file" : "flathub",
            path: fi.path
        });
        go("downloads");
    }

    function openLightbox(shots, index) {
        if (!shots || !shots.length) return;
        lightboxShots = shots;
        lightboxIndex = Math.max(0, Math.min(index || 0, shots.length - 1));
        lightboxShown = true;
    }
    function closeLightbox() { lightboxShown = false; refocus(); }
    function stepLightbox(d) {
        if (!lightboxShots.length) return;
        lightboxIndex = (lightboxIndex + d + lightboxShots.length) % lightboxShots.length;
    }

    // ── action dispatch and external links ──────────────────────────────────
    function act(order) {
        if (order === "chooseFile") chooseFile();
        else if (order === "remotes") openRemotes();
        else if (order === "sync") syncCatalog(true);
        else if (order === "checkUpdates") { go("updates"); loadUpdates(true); }
        else if (order === "repair") repairFlatpak();
        else if (order === "versions" && detail) openVersions(detail);
        else if (order === "remove" && detail) uninstallApp(detail, false);
        else if (order === "removeAll" && detail) uninstallApp(detail, true);
        else if (order.startsWith("order:")) setCatSort(order.slice(6));
        else if (order.startsWith("libOrder:")) setLibSort(order.slice(9));
        else if (order.startsWith("catFrom:")) setCatOrigin(order.slice(8));
        else if (order.startsWith("findFrom:")) setSearchOrigin(order.slice(9));
        else if (order === "catSure") toggleCatVerified();
        else if (order === "findSure") toggleSearchVerified();
        else if (order === "openWeb" && detail && detail.web) Quickshell.execDetached(["xdg-open", detail.web]);
        else if (order === "openDonate" && detail && detail.donateUrl) Quickshell.execDetached(["xdg-open", detail.donateUrl]);
        else if (order === "openBugs" && detail && detail.bugsUrl) Quickshell.execDetached(["xdg-open", detail.bugsUrl]);
    }

    function handleEntry(arg) {
        if (!arg) return;
        talk.ask("resolve_input", { value: arg }, r => {
            if (!r.ok) return win.say(r.error || qsTr("Could not open that link"), true);
            if (r.action === "search" && r.q) {
                win.setQuery(r.q);
                win.runSearch();
            } else if (r.action === "entry" && r.id) {
                win.openApp(r.id);
            } else if (r.action === "file" && r.inspection) {
                win.fileInspect = r.inspection;
                fileDlg.popup();
            }
        });
    }

    IpcHandler {
        target: "store"
        function open(arg: string): void { win.handleEntry(arg); }
        function act(order: string): void { win.act(order); }
    }

    // Dragging files onto the window (.AppImage, .flatpakref, .flatpak, .exe, .deb…)
    DropArea {
        anchors.fill: parent
        z: 500
        onEntered: drag => { drag.accepted = drag.hasUrls; }
        onDropped: drop => {
            if (drop.hasUrls && drop.urls.length > 0) win.inspectFile(String(drop.urls[0]));
        }
    }

    Item { id: keys; focus: true; Keys.onPressed: ev => ev.accepted = KeyMap.handle(win, ev) }

    Loader {
        id: face
        anchors.fill: parent
        readonly property string which: Theme.ready ? Theme.face : ""
        onWhichChanged: if (which) setSource(which + "/Face.qml", { app: win })
        Component.onCompleted: if (which && !item) setSource(which + "/Face.qml", { app: win })
        onLoaded: Qt.callLater(win.begin)
    }

    Menu { id: menu; behind: win.behind; onPicked: a => win.act(a) }
    Ask { id: ask; onClosed: win.refocus() }
    FileDialog { id: fileDlg; app: win }
    RemotesDialog { id: remDlg; app: win }
    VersionsDialog { id: verDlg; app: win }
    Lightbox { id: lbox; app: win }
    Toast { id: toast; x: (win.look ? win.look.middleX : parent.width / 2) - width / 2; y: win.look ? win.look.toastY(height) : win.height - height - 24 }

    FileView {
        id: colsFile
        path: Qt.resolvedUrl("data/collections.json").toString().replace("file://", "")
        printErrors: false
        blockLoading: true
        onLoaded: {
            try { win.collectionsData = Menus.translateCollections(JSON.parse(text())); } catch (e) { win.collectionsData = []; }
        }
    }

    property bool begun: false
    function begin() {
        if (begun || !look) return;
        begun = true;
        loadStatus();
        const arg = Quickshell.env("NAKAR_FILE");
        if (arg) Qt.callLater(() => handleEntry(arg));
    }
}

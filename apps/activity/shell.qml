//@ pragma AppId org.nakar.activity
import QtQuick
import Quickshell
import Quickshell.Io
import Nakar.Parts
import "nacre" as Nacre

// Activity (`nakar app activity [apps|equipo|inicio]`): open apps, computer performance, and startup programs.
AppWindow {
    id: win
    title: qsTr("Activity")
    implicitWidth: 980; implicitHeight: 660
    minimumSize: Qt.size(320, 260)

    readonly property var pages: ["apps", "machine", "startup"]
    property string page: "apps"
    property bool ready: false
    property string errorMsg: ""
    property string noticeMsg: ""
    property string query: ""
    property string sortBy: "cpu"          // cpu | mem | disk | name
    property bool sortAsc: false
    property bool showSystem: false      // what the user opened; internal items only if requested
    property int shownGroups: 0
    property bool showInternalStartup: false
    property int totalProcesses: 0
    property var rawGroups: []
    property var expandedIds: ({})
    property string selectedKey: ""
    property var systemData: ({})
    property var startupItems: []
    property bool startupLoaded: false
    property var pendingForce: null        // { name, pids } to confirm "Force close"

    readonly property alias rowsModel: rowsModel
    ListModel { id: rowsModel }

    // Filtered list of startup programs
    readonly property var visibleStartup: {
        const q = Format.fold(query.trim());
        return (startupItems || []).filter(it => {
            if (!showInternalStartup && it.internal) return false;
            if (!q) return true;
            return Format.fold(it.name || "").includes(q) || Format.fold(it.exec || "").includes(q);
        });
    }

    function pct(v) {
        const n = Number(v || 0);
        return qsTr("%1%").arg(n >= 10 ? n.toFixed(0) : n.toFixed(1)).replace(".", Qt.locale().decimalPoint);
    }
    function bytesText(b) {
        const n = Number(b || 0);
        if (n <= 0) return "0 MB";
        return Format.human(n).replace(",", Qt.locale().decimalPoint);
    }
    function rateText(bps) {
        const n = Number(bps || 0);
        if (n < 1024) return "0 KB/s";
        return Format.human(n).replace(",", Qt.locale().decimalPoint) + "/s";
    }
    function tempText(c) {
        const n = Number(c || 0);
        return n.toFixed(0) + " °C";
    }
    function uptimeText(seg) {
        const s = Math.max(0, Math.floor(Number(seg || 0)));
        const d = Math.floor(s / 86400);
        const h = Math.floor((s % 86400) / 3600);
        const m = Math.floor((s % 3600) / 60);
        if (d > 0) return d === 1 ? qsTr("1 day %1 h").arg(h) : qsTr("%1 days %2 h").arg(d).arg(h);
        if (h > 0) return qsTr("%1 h %2 min").arg(h).arg(m);
        return qsTr("%1 min").arg(Math.max(1, m));
    }
    function minutesText(min) {
        const m = Math.max(1, Math.round(Number(min || 0)));
        const h = Math.floor(m / 60);
        const r = m % 60;
        return h > 0 ? qsTr("%1 h %2 min").arg(h).arg(r) : qsTr("%1 min").arg(m);
    }

    function setSort(col) {
        if (sortBy === col) sortAsc = !sortAsc;
        else { sortBy = col; sortAsc = (col === "name"); }
        rebuildRows();
    }

    function toggleExpand(groupId) {
        const next = Object.assign({}, expandedIds);
        if (next[groupId]) delete next[groupId];
        else next[groupId] = true;
        expandedIds = next;
        rebuildRows();
    }

    function rebuildRows() {
        const q = Format.fold(query.trim());
        let list = (rawGroups || []).filter(g => {
            if (!showSystem && g.internal) return false;
            if (!q) return true;
            if (Format.fold(g.name || "").includes(q)) return true;
            return (g.processes || []).some(p => Format.fold(p.name || "").includes(q) || String(p.pid).includes(q));
        });

        const dir = sortAsc ? 1 : -1;
        list = list.slice().sort((a, b) => {
            // Unresponsive apps are highlighted when sorting by activity
            let cmp = 0;
            if (sortBy === "name") cmp = (a.name || "").localeCompare(b.name || "");
            else if (sortBy === "mem") cmp = (a.mem || 0) - (b.mem || 0);
            else if (sortBy === "disk") cmp = (a.disk_bps || 0) - (b.disk_bps || 0);
            else cmp = (a.cpu || 0) - (b.cpu || 0);
            if (cmp !== 0) return cmp * dir;
            if ((b.mem || 0) !== (a.mem || 0)) return (b.mem || 0) - (a.mem || 0);
            return (a.name || "").localeCompare(b.name || "");
        });

        shownGroups = list.length;
        const flat = [];
        for (let i = 0; i < list.length; i++) {
            const g = list[i];
            const exp = !!expandedIds[g.id];
            flat.push({
                rowKey: "g:" + g.id,
                isChild: false,
                groupId: g.id,
                pid: g.processes && g.processes.length ? g.processes[0].pid : 0,
                name: g.name || "",
                icon: g.icon || "",
                isApp: !!g.is_app,
                cpu: Number(g.cpu || 0),
                mem: Number(g.mem || 0),
                diskBps: Number(g.disk_bps || 0),
                amount: Number(g.amount || 1),
                guarded: !!g.guarded,
                reason: g.reason || "",
                withoutResponse: !!g.without_response,
                askingForce: !!g.asking_force,
                health: "",
                threads: 0,
                expanded: exp,
                pidsJson: JSON.stringify(g.pids_closable || [])
            });
            if (exp && g.processes) {
                for (let j = 0; j < g.processes.length; j++) {
                    const p = g.processes[j];
                    flat.push({
                        rowKey: "p:" + p.pid,
                        isChild: true,
                        groupId: g.id,
                        pid: Number(p.pid || 0),
                        name: p.name || p.comm || "",
                        icon: "",
                        isApp: false,
                        cpu: Number(p.cpu || 0),
                        mem: Number(p.mem || 0),
                        diskBps: Number(p.disk_bps || 0),
                        amount: 1,
                        guarded: !!p.guarded,
                        reason: p.reason || "",
                        withoutResponse: !!p.without_response,
                        askingForce: !!p.asking_force,
                        health: p.health || "",
                        threads: Number(p.threads || 1),
                        expanded: false,
                        pidsJson: p.guarded ? "[]" : JSON.stringify([p.pid])
                    });
                }
            }
        }

        // Update in place to avoid flicker and scroll jumps in long lists
        const n = flat.length;
        const cur = rowsModel.count;
        const common = Math.min(n, cur);
        for (let i = 0; i < common; i++) rowsModel.set(i, flat[i]);
        for (let i = common; i < n; i++) rowsModel.append(flat[i]);
        if (cur > n) rowsModel.remove(n, cur - n);
    }

    onQueryChanged: rebuildRows()
    onShowSystemChanged: rebuildRows()
    onPageChanged: {
        if (page === "startup" && !startupLoaded) loadStartup();
        else if (page !== "startup") sampleNow();
    }

    function sampleNow() {
        if (!talk.alive && !win.visible) return;
        talk.ask("sample", {}, r => {
            if (!r.ok) { errorMsg = r.error || qsTr("Could not read system activity"); ready = true; return; }
            errorMsg = "";
            rawGroups = r.groups || [];
            totalProcesses = Number(r.total_processes || 0);
            systemData = r.machine || ({});
            rebuildRows();
            ready = true;
        });
    }

    function loadStartup() {
        talk.ask("startup", {}, r => {
            startupLoaded = true;
            if (!r.ok) { errorMsg = r.error || qsTr("Could not load startup apps"); return; }
            errorMsg = "";
            startupItems = r.items || [];
        });
    }

    function toggleStartup(item) {
        const next = !item.enabled;
        talk.ask("startup_change", { itemId: item.id, enabled: next }, r => {
            if (!r.ok) {
                errorMsg = r.error || qsTr("Could not update startup for %1").arg(item.name);
                return;
            }
            errorMsg = "";
            startupItems = startupItems.map(x => x.id === item.id ? Object.assign({}, x, { enabled: next }) : x);
        });
    }

    function requestClose(name, pids, forceNow) {
        if (!pids || !pids.length) return;
        if (forceNow) {
            pendingForce = { name: name, pids: pids };
            face.confirmForce(name);
            return;
        }
        sendClose(name, pids, false);
    }

    function sendClose(name, pids, force) {
        talk.ask("close", { pids: pids, force: !!force }, r => {
            if (!r.ok) {
                errorMsg = r.error || qsTr("Could not quit %1").arg(name);
                return;
            }
            errorMsg = "";
            noticeMsg = force
                ? qsTr("%1 was force-quit").arg(name)
                : qsTr("Asked %1 to quit").arg(name);
            noticeClear.restart();
            sampleAfterClose.restart();
        });
    }

    function confirmPendingForce() {
        if (!pendingForce) return;
        const p = pendingForce;
        pendingForce = null;
        sendClose(p.name, p.pids, true);
    }

    Talk {
        id: talk
        command: [win.bin, "activity", "listen"]
        onBroke: win.errorMsg = qsTr("System monitoring stopped unexpectedly")
    }

    // Sample every 2 s only when the window is in front and on Apps or Computer
    Timer {
        id: poll
        interval: 2000
        running: win.visible && !win.minimized && win.page !== "startup"
        repeat: true
        onTriggered: win.sampleNow()
    }
    Timer { id: warmup; interval: 350; repeat: false; onTriggered: if (win.visible) win.sampleNow() }
    Timer { id: sampleAfterClose; interval: 600; repeat: false; onTriggered: if (win.visible) win.sampleNow() }
    Timer { id: noticeClear; interval: 4000; repeat: false; onTriggered: win.noticeMsg = "" }

    Component.onCompleted: {
        const p = Quickshell.env("NAKAR_FILE") || "";
        if (pages.includes(p)) page = p;
        sampleNow();
        warmup.start();
        if (page === "startup") loadStartup();
    }
    Component.onDestruction: talk.stop()

    IpcHandler {
        target: "activity"
        function open(page: string): void { if (win.pages.includes(page)) win.page = page; }
        function status(): string {
            return JSON.stringify({
                page: win.page,
                ready: win.ready,
                groups: win.rawGroups.length,
                rows: win.rowsModel.count,
                processes: win.totalProcesses,
                startup: win.startupItems.length
            });
        }
    }

    Shortcut { sequences: ["Ctrl+Tab", "Ctrl+PgDown"]; onActivated: win.page = win.pages[(win.pages.indexOf(win.page) + 1) % 3] }
    Shortcut { sequence: "Ctrl+PgUp"; onActivated: win.page = win.pages[(win.pages.indexOf(win.page) + 2) % 3] }
    Shortcut { sequences: ["Ctrl+F", "/"]; enabled: win.page === "apps" || win.page === "startup"; onActivated: face.focusSearch() }
    Shortcut { sequences: ["F5", "Ctrl+R"]; onActivated: win.page === "startup" ? win.loadStartup() : win.sampleNow() }
    Shortcut { sequences: ["Ctrl+W", "Ctrl+Q"]; onActivated: win.quit() }

    Nacre.Face { id: face; app: win; anchors.fill: parent }
}

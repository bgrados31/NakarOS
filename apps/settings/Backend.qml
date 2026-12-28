import QtQuick
import Nakar.Parts

// Live bridge over `nakar settings listen` (Parts/Talk).
// Keeps a per-area cache, applies real-time D-Bus events without polling, and manages cancellable batches.
QtObject {
    id: be
    required property var app

    property bool ready: false
    property int readyMs: 0
    property int tick: 0

    // Per-area state (loaded on demand or via D-Bus events)
    property var startup: ({})
    property var network: ({})
    property var bluetooth: ({})
    property var screens: ({})
    property var sound: ({})
    property var appearance: ({})
    property var desktop: ({})
    property var windows: ({})
    property var notifications: ({})
    property var mascot: ({})
    property var input: ({})
    property var shortcuts: ({})
    property var apps: ({})
    property var power: ({})
    property var space: ({})
    property var printers: ({})
    property var datetime: ({})
    property var language: ({})
    property var account: ({})
    property var finger: ({})            // how the touches on the reader go while it learns one: {finger, how, done, of}
    property var privacy: ({})
    property var accessibility: ({})
    property var system: ({})
    property var diagnostic: ({})

    // Real hardware presence (anything the computer lacks is hidden)
    property var hw: ({
        bluetooth: true,
        battery: true,
        touchpad: false,
        touchscreen: false,
        tablet: false,
        brightness: true,
        fingerprint: false,
        nixos: true,
        chargeLimit: false
    })

    // Cancellable disk usage scan
    property int spaceJobId: 0
    property bool spaceScanning: false
    property var spaceChunks: []

    // Network diagnostics and NixOS diff
    property var netDiag: null
    property bool netDiagBusy: false
    property var sysDiff: null
    property var flatpakPerms: ({})

    property var _loaded: ({})
    property double _t0: Date.now()

    readonly property Talk talk: Talk {
        command: be.app.nakar("settings", "listen")
        onTold: ev => be.handleEvent(ev)
        onBroke: be.app.toast.show("The settings engine restarted; retrying…", true)
    }

    function setArea(area, data) {
        if (!data || typeof data !== "object") return;
        be[area] = data;
        var next = Object.assign({}, _loaded);
        next[area] = true;
        _loaded = next;
        updateHw(area, data);
        tick++;
    }

    function updateHw(area, d) {
        var h = Object.assign({}, hw);
        var changed = false;
        function setH(k, v) {
            if (typeof v === "boolean" && h[k] !== v) { h[k] = v; changed = true; }
        }
        if (area === "startup") {
            if (d.bluetooth) setH("bluetooth", d.bluetooth.present);
            if (d.machine && d.machine.battery) setH("battery", d.machine.battery.present);
            if (d.brightness) setH("brightness", d.brightness.present);
            setH("nixos", d.nixos);
        } else if (area === "bluetooth") {
            setH("bluetooth", d.present);
        } else if (area === "screens") {
            if (d.brightness) setH("brightness", d.brightness.present);
        } else if (area === "input") {
            if (d.touchpad) setH("touchpad", d.touchpad.present);
            if (d.touchscreen) setH("touchscreen", d.touchscreen.present);
            if (d.tablet) setH("tablet", d.tablet.present);
        } else if (area === "power") {
            if (d.battery) {
                setH("battery", d.battery.present);
                setH("chargeLimit", d.battery.chargeLimitPresent);
            }
        } else if (area === "account") {
            if (d.fingerprint) setH("fingerprint", d.fingerprint.present);
        } else if (area === "system") {
            setH("nixos", d.nixos);
        }
        if (changed) hw = h;
    }

    function handleEvent(ev) {
        if (!ev || !ev.event || !ev.data) return;
        var a = ev.event;
        if (be[a] !== undefined) setArea(a, ev.data);
    }

    function start() {
        _t0 = Date.now();
        loadArea("startup", true, function() {
            readyMs = Math.round(Date.now() - _t0);
            ready = true;
        });
    }

    function isLoaded(area) {
        return !!_loaded[area];
    }

    function loadArea(area, force, cb) {
        if (!area) return;
        if (area === "space") {
            if (!force && isLoaded("space") && !spaceScanning) { if (cb) cb(space); return; }
            scanSpace(cb);
            return;
        }
        if (!force && isLoaded(area)) {
            if (cb) cb(be[area]);
            return;
        }
        var cmd = area === "startup" ? "startup.summary" : area + ".show";
        talk.ask(cmd, {}, function(r) {
            if (r.ok) {
                setArea(area, r);
                if (area === "datetime") loadArea("language", force);
                if (area === "mascot") loadArea("sound", false);
                if (area === "screens" && r.pendingConfirm) app.startDisplayGuard(15);
            } else if (r.error) {
                app.toast.show(r.error, true);
            }
            if (cb) cb(r);
        });
    }

    function scanSpace(cb) {
        if (spaceJobId > 0) talk.cancel(spaceJobId);
        spaceScanning = true;
        spaceChunks = [];
        spaceJobId = talk.ask("space.show", {}, function(r) {
            spaceScanning = false;
            spaceJobId = 0;
            if (r.ok) setArea("space", r);
            if (cb) cb(r);
        }, function(line) {
            if (line.chunk) {
                var arr = spaceChunks.slice();
                arr.push(line.chunk);
                spaceChunks = arr;
            }
        });
    }

    function cancelSpaceScan() {
        if (spaceJobId > 0) {
            talk.cancel(spaceJobId);
            spaceJobId = 0;
            spaceScanning = false;
        }
    }

    function call(area, action, payload, cb) {
        var cmd = action ? (area + "." + action) : area;
        return talk.ask(cmd, payload || {}, function(r) {
            if (r.ok) {
                // Most writes return the updated area state
                if (area === "datetime" && action === "apply") setArea("datetime", r);
                else if (area === "language" && action === "apply") setArea("language", r);
                else if (area === "network" && action !== "qr" && action !== "diagnostic") setArea("network", r);
                else if (area === "bluetooth") setArea("bluetooth", r);
                else if (area === "screens" && (action === "lighting" || action === "restore")) setArea("screens", r);
                else if (area === "screens" && action === "brightness") {
                    var p2 = Object.assign({}, screens);
                    p2.brightness = r;
                    setArea("screens", p2);
                } else if (area === "sound" && action !== "test_speaker" && action !== "test_micro") setArea("sound", r);
                else if (area === "appearance") setArea("appearance", r);
                else if (area === "desktop") setArea("desktop", r);
                else if (area === "windows") setArea("windows", r);
                else if (area === "notifications") setArea("notifications", r);
                else if (area === "mascot") setArea("mascot", r);
                else if (area === "input") setArea("input", r);
                else if (area === "power") setArea("power", r);
                else if (area === "printers") setArea("printers", r);
                else if (area === "account" && action !== "password") setArea("account", r);
                else if (area === "privacy") setArea("privacy", r);
                else if (area === "accessibility") setArea("accessibility", r);
                else if (area === "system" && action === "apply") setArea("system", r);
                else if (area === "shortcuts" && (action === "create" || action === "delete")) setArea("shortcuts", r);
                else if (area === "apps" && (action === "remove" || action === "restore")) setArea("apps", r);
            }
            if (cb) cb(r);
        });
    }

    function runNetDiagnostic(cb) {
        netDiagBusy = true;
        talk.ask("network.diagnostic", {}, function(r) {
            netDiagBusy = false;
            if (r.ok) netDiag = r;
            else if (r.error) app.toast.show(r.error, true);
            if (cb) cb(r);
        });
    }

    function loadFlatpakPerms(appId, cb) {
        talk.ask("apps.permissions", { id: appId }, function(r) {
            if (r.ok) {
                var next = Object.assign({}, flatpakPerms);
                next[appId] = r;
                flatpakPerms = next;
            }
            if (cb) cb(r);
        });
    }

    function setFlatpakPerm(appId, key, enabled, cb) {
        talk.ask("apps.permissions", { id: appId, key: key, enabled: enabled }, function(r) {
            if (r.ok) {
                var next = Object.assign({}, flatpakPerms);
                next[appId] = r;
                flatpakPerms = next;
                loadArea("apps", true);
            } else if (r.error) {
                app.toast.show(r.error, true);
            }
            if (cb) cb(r);
        });
    }

    function modifiedList(pageId) {
        var area = pageId === "storage" ? "space" : pageId === "about" ? "diagnostic" : pageId;
        var d = be[area];
        if (!d || !d.modified || !Array.isArray(d.modified)) return [];
        return d.modified;
    }

    function isModified(pageId, key) {
        var list = modifiedList(pageId);
        return list.indexOf(key) >= 0;
    }
}

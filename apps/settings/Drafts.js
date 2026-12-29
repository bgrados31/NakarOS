.pragma library

// What has been changed and not saved yet. Each thing that can be saved ("input.apply") has its `patch`, with the same shape as what is sent, and its
// `items`: the ones that are sent apart because they are about one thing of a list (an app's permission).
// Pages do not know about it: they are given the state of the computer with the changes already laid on top.

var areas = ["accessibility", "appearance", "datetime", "desktop", "input", "language", "mascot", "notifications", "power", "privacy", "windows"];

/// Does it wait for "Save changes"? What has its own button (use this theme, connect, delete) or has to be felt while it is moved (volume, brightness) does not.
function waits(area, action, payload) {
    if (area === "screens") return action === "lighting";
    if (action !== "apply" || areas.indexOf(area) < 0) return false;
    return !(area === "appearance" && payload.theme !== undefined);
}

function plain(v) { return v !== null && typeof v === "object" && !Array.isArray(v); }
function same(a, b) { return a === b || JSON.stringify(a) === JSON.stringify(b); }
function merged(a, b) {
    if (!plain(a) || !plain(b)) return b;
    var out = Object.assign({}, a);
    for (var k in b) out[k] = k in a ? merged(a[k], b[k]) : b[k];
    return out;
}

/// The ones about one thing of a list: how it is recognized, and where it is in the state.
function item(area, payload) {
    if (area === "notifications" && payload.app) return { key: "app:" + payload.app.id, list: ["apps"], is: function(x) { return x.id === payload.app.id; }, now: payload.app, put: function(v) { return { app: v }; } };
    if (area === "privacy" && payload.permission) {
        var p = payload.permission;
        return { key: p.resource + ":" + p.app, list: ["permissions", p.resource], is: function(x) { return x.app === p.app; }, now: p, put: function(v) { return { permission: v }; } };
    }
    return null;
}
function found(state, it) {
    var l = state;
    for (var i = 0; i < it.list.length; i++) l = l ? l[it.list[i]] : null;
    return Array.isArray(l) ? l.find(it.is) : undefined;
}

/// The part of the state a patch talks about, with the shape of the patch, and back.
function view(area, state) {
    if (area === "screens") return state.nightlight || {};
    if (area === "appearance") return Object.assign({}, state, { mode: state.mode ? state.mode.mode : undefined });
    return state;
}
function laid(area, state, patch) {
    if (area === "screens") return Object.assign({}, state, { nightlight: merged(state.nightlight || {}, patch) });
    if (area === "appearance" && patch.mode !== undefined) patch = Object.assign({}, patch, { mode: { mode: patch.mode } });
    return merged(state, patch);
}

/// Only what is really different: putting something back the way it was is not a change.
function trimmed(patch, was) {
    var out = {}, some = false;
    for (var k in patch) {
        var old = was ? was[k] : undefined, v = patch[k];
        if (plain(v)) { v = trimmed(v, plain(old) ? old : null); if (v === null) continue; }
        else if (same(v, old)) continue;
        out[k] = v; some = true;
    }
    return some ? out : null;
}
function leaves(patch) {
    var n = 0;
    for (var k in patch) n += plain(patch[k]) ? leaves(patch[k]) : 1;
    return n;
}
/// How it was, with the shape of what changed: what undoing sends.
function before(patch, was) {
    var out = {};
    for (var k in patch) {
        var old = was ? was[k] : undefined;
        if (old === undefined) continue;
        out[k] = plain(patch[k]) ? before(patch[k], old) : old;
    }
    return out;
}

/// `draft` with one change more, or null if nothing is left to save.
function added(draft, area, state, payload) {
    var d = { patch: draft ? draft.patch : {}, items: Object.assign({}, draft ? draft.items : {}) };
    var it = item(area, payload);
    if (it) {
        var old = found(state, it);
        if (old && trimmed(it.now, Object.assign({}, it.now, old)) === null) delete d.items[it.key];
        else d.items[it.key] = payload;
    } else d.patch = merged(d.patch, payload);
    return settled(d, area, state);
}
/// The same draft on a state that has moved meanwhile.
function settled(d, area, state) {
    var patch = trimmed(d.patch, view(area, state)) || {};
    return leaves(patch) || Object.keys(d.items).length ? { patch: patch, items: d.items } : null;
}
function count(d) { return leaves(d.patch) + Object.keys(d.items).length; }

function shown(area, state, d) {
    var out = leaves(d.patch) ? laid(area, state, d.patch) : Object.assign({}, state);
    for (var k in d.items) {
        var it = item(area, d.items[k]);
        out = replaced(out, it.list, function(l) { return l.map(function(x) { return it.is(x) ? Object.assign({}, x, it.now) : x; }); });
    }
    return out;
}
function replaced(state, path, by) {
    if (!path.length) return Array.isArray(state) ? by(state) : state;
    if (!state) return state;
    var out = Object.assign({}, state);
    out[path[0]] = replaced(state[path[0]], path.slice(1), by);
    return out;
}

/// What has to be sent to save it, and to undo it.
function orders(d) { return (leaves(d.patch) ? [d.patch] : []).concat(Object.keys(d.items).map(function(k) { return d.items[k]; })); }
function undoing(d, area, state) {
    var l = leaves(d.patch) ? [before(d.patch, view(area, state))] : [];
    for (var k in d.items) {
        var it = item(area, d.items[k]), old = found(state, it), was = {};
        if (!old) continue;
        for (var f in it.now) was[f] = old[f] === undefined ? it.now[f] : old[f];
        l.push(it.put(was));
    }
    return l;
}

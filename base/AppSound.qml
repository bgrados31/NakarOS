// The sound of each app, for views that show apps: whether it plays something, how loud, and muted. What is chosen stays with the app
// while the session lasts, so what it opens later (another video, a call) starts the same way.
import QtQuick
import Quickshell

Scope {
    id: root
    required property var sound              // nakar.system.sound
    required property var apps
    property var chosen: ({})                // {app: {volume, muted}}

    // The names its sounds may go by: the entry, its program and what it is called
    function names(id) {
        const a = apps.info(id).app, tidy = s => String(s ?? "").toLowerCase().replace(/^(com|org|io|net|dev|app)\.[^.]+\./, "").replace(/[-_.](browser|desktop|bin|stable)$/, "")
        const program = (a?.command ?? []).find(c => !/(^|\/)(env|flatpak|nakar|sh|bash)$|=|^-|^(run|app)$/.test(c)) ?? ""
        return [tidy(id), tidy(program.split("/").pop()), tidy(a?.name)].filter((n, i, l) => n.length > 2 && l.indexOf(n) === i)
    }
    function mine(id) {
        const all = names(id)
        return (sound.streams ?? []).filter(s => [s.program, s.name, s.icon].some(x => { const t = String(x ?? "").toLowerCase(); return t && all.some(n => t === n || t.split(/[\s\-_.]+/).includes(n)) }))
    }
    function playing(id) { return mine(id).length > 0 }
    function volume(id) { return chosen[id]?.volume ?? mine(id)[0]?.volume ?? 1 }
    function muted(id) { return chosen[id]?.muted ?? mine(id).some(s => s.muted) }
    function talking(id) { const others = sound.voices?.others ?? []; return others.length > 0 && mine(id).some(s => others.includes(s.id)) }      // somebody, in a call of it
    function keep(id, what) { chosen = Object.assign({}, chosen, {[id]: Object.assign({}, chosen[id], what)}) }
    function setVolume(id, v) { keep(id, {volume: Math.max(0, Math.min(1, v)), muted: false}); for (const s of mine(id)) dress(id, s) }
    function setMuted(id, on) { keep(id, {muted: on}); for (const s of mine(id)) dress(id, s) }
    function dress(id, s) {
        const c = chosen[id]
        if (c.volume !== undefined && Math.abs(c.volume - s.volume) > .005) sound.setStream(s.id, c.volume)
        if (c.muted !== undefined && c.muted !== s.muted) sound.muteStream(s.id, c.muted)
    }
    // Only what is new takes what was chosen: a change made elsewhere is not undone
    property var known: []
    function look() {
        const now = (sound.streams ?? []).map(s => s.id), fresh = now.filter(i => !known.includes(i))
        known = now
        if (fresh.length) for (const id in chosen) for (const s of mine(id)) if (fresh.includes(s.id)) dress(id, s)
    }
    Connections { target: root.sound; function onStreamsChanged() { Qt.callLater(root.look) } }
    Component.onCompleted: look()
}

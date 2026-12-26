// What Nako finds: shells, starfish, sea glass, the occasional pearl… Stored in its display case and used to decorate its beach. No rush and no rewards
// for staying online: they turn up while fishing, digging, with the waves, and after finishing a focus session.
import QtQuick
import Quickshell
import Quickshell.Io

Scope {
    id: root
    required property var nakar
    required property var brain
    // `art`: the drawing, in treasure.frag. `odds`: how many tickets it has in the draw
    readonly property var kinds: [
        {id: "seashell", art: 1, odds: 20, name: qsTr("Pink shell"), note: qsTr("A classic. You can hear the fan")},
        {id: "conch", art: 2, odds: 16, name: qsTr("Conch"), note: qsTr("Someone used to live here. Left it spotless")},
        {id: "star", art: 3, odds: 14, name: qsTr("Starfish"), note: qsTr("It chose to stay")},
        {id: "clam", art: 4, odds: 14, name: qsTr("Clam"), note: qsTr("Won't say a word")},
        {id: "stone", art: 5, odds: 14, name: qsTr("Round stone"), note: qsTr("A thousand years rolling to end up here")},
        {id: "seaweed", art: 6, odds: 12, name: qsTr("Seaweed"), note: qsTr("Decorative and, in a pinch, edible")},
        {id: "boot", art: 7, odds: 10, name: qsTr("Boot"), note: qsTr("The left one. Still looking for the other")},
        {id: "glass", art: 8, odds: 9, name: qsTr("Sea glass"), note: qsTr("The sea broke it, and the sea polished it")},
        {id: "urchin", art: 9, odds: 8, name: qsTr("Sea urchin"), note: qsTr("Best greeted from afar")},
        {id: "coral", art: 10, odds: 8, name: qsTr("Coral branch"), note: qsTr("Same colour as me. We're almost cousins")},
        {id: "key", art: 11, odds: 5, name: qsTr("Old key"), note: qsTr("It opens something. No idea what yet")},
        {id: "coin", art: 12, odds: 5, name: qsTr("Old coin"), note: qsTr("Nobody takes it, I've tried")},
        {id: "pearl", art: 13, odds: 4, name: qsTr("Pearl"), note: qsTr("Round, white and in no hurry")},
        {id: "seahorse", art: 14, odds: 3, name: qsTr("Seahorse"), note: qsTr("A toy. Or so it says")},
        {id: "anchor", art: 15, odds: 2, name: qsTr("Tiny anchor"), note: qsTr("From a ship that's very small or very far away")},
        {id: "black", art: 16, odds: 1, name: qsTr("Black pearl"), note: qsTr("There are very few. Don't tell anyone")}
    ]
    // For the beach, besides what was found: unlocked by collecting distinct items in the display case
    readonly property var furniture: [
        {id: "towel", art: 20, need: 1, name: qsTr("Towel")}, {id: "castle", art: 21, need: 3, name: qsTr("Castle")}, {id: "palm", art: 22, need: 5, name: qsTr("Palm tree")}, {id: "parasol", art: 23, need: 7, name: qsTr("Parasol")},
        {id: "lantern", art: 24, need: 9, name: qsTr("Lantern")}, {id: "boat", art: 25, need: 12, name: qsTr("Boat")}, {id: "lighthouse", art: 26, need: 16, name: qsTr("Lighthouse")}
    ]
    property var saved: ({})                 // {have: {seashell: {n, first}}, beach: [{id, x, y}], fresh: ["seashell"]}
    readonly property var have: saved.have ?? ({})
    readonly property var beach: saved.beach ?? []
    readonly property int count: kinds.filter(k => have[k.id]).length
    readonly property var fresh: saved.fresh ?? []           // not yet seen in the display case
    function kind(id) { return kinds.find(k => k.id === id) ?? furniture.find(k => k.id === id) ?? null }
    function keep(more) { saved = Object.assign({}, saved, more); store.setText(JSON.stringify(saved) + "\n") }
    function draw() {
        // Items not yet owned show up a bit more often
        const bag = kinds.map(k => ({k: k, w: k.odds * (have[k.id] ? 1 : 1.8)}))
        let r = Math.random() * bag.reduce((s, b) => s + b.w, 0)
        for (const b of bag) { r -= b.w; if (r <= 0) return b.k }
        return kinds[0]
    }
    function add(id) {
        const k = kind(id), was = have[id], h = Object.assign({}, have)
        if (!k) return ""
        h[id] = {n: (was?.n ?? 0) + 1, first: was?.first ?? Date.now()}
        const before = count
        keep({have: h, fresh: was ? fresh : fresh.concat([id])})
        const won = furniture.find(f => f.need === before + 1 && !was)
        return was ? "" : won ? qsTr("New for the cabinet! It also unlocks this for the beach: %1").arg(won.name.toLowerCase()) : qsTr("New for the cabinet! That's %1 of %2").arg(before + 1).arg(kinds.length)
    }
    // Any find, told by Nako
    function found(id) { const k = id ? kind(id) : draw(), extra = add(k.id); return k.name + ". " + (extra || k.note) }
    // Earned for finishing a good work session: appears in the display case and is mentioned later
    property string pending: ""
    function gift() { const k = draw(); pending = k.id; add(k.id) }
    function seen() { if (fresh.length) keep({fresh: []}) }
    function place(id, x, y) { keep({beach: beach.concat([{id: id, x: x, y: y}]).slice(-40)}) }
    function shift(i, x, y) { keep({beach: beach.map((b, n) => n === i ? {id: b.id, x: x, y: y} : b)}) }
    function lift(i) { keep({beach: beach.filter((b, n) => n !== i)}) }
    // How many are left to place
    function spare(id) { const f = furniture.find(f => f.id === id); return (f ? count >= f.need ? 1 : 0 : have[id]?.n ?? 0) - beach.filter(b => b.id === id).length }
    FileView {
        id: store
        path: root.nakar.orders.stateDir + "/treasures.json"
        printErrors: false; blockLoading: true
        onLoaded: { try { const s = JSON.parse(text() || "{}"); if (s && typeof s === "object") root.saved = s } catch (e) {} }
    }
}

.pragma library
// Tabs, filters, and menus shared by both Store faces.

const tabs = [
    { id: "start", get label() { return qsTr("Home"); }, upper: "DESTACADO", shortUpper: "INICIO", icon: "home" },
    { id: "explore", get label() { return qsTr("Browse"); }, upper: "EXPLORAR", shortUpper: "EXPLORAR", icon: "grid" },
    { id: "library", get label() { return qsTr("My apps"); }, upper: "MIS PROGRAMAS", shortUpper: "MIS APPS", icon: "app" },
    { id: "updates", get label() { return qsTr("Updates"); }, upper: "ACTUALIZACIONES", shortUpper: "ACTUALIZAR", icon: "refresh" },
    { id: "downloads", get label() { return qsTr("Downloads"); }, upper: "DESCARGAS", shortUpper: "COLA", icon: "download" },
];

const categories = [ // untranslated: from here
    { key: "all", get name() { return qsTr("All"); }, icon: "grid" },
    { key: "Game", get name() { return qsTr("Games"); }, icon: "gamepad" },
    { key: "AudioVideo", get name() { return qsTr("Audio & video"); }, icon: "video" },
    { key: "Graphics", get name() { return qsTr("Graphics & design"); }, icon: "brush" },
    { key: "Office", get name() { return qsTr("Office"); }, icon: "docs" },
    { key: "Network", get name() { return qsTr("Web"); }, icon: "globe" },
    { key: "Development", get name() { return qsTr("Development"); }, icon: "code" },
    { key: "Education", get name() { return qsTr("Education"); }, icon: "book" },
    { key: "Science", get name() { return qsTr("Science"); }, icon: "wand" },
    { key: "Utility", get name() { return qsTr("Utilities"); }, icon: "sliders" },
    { key: "System", get name() { return qsTr("System"); }, icon: "gear" },
]; // untranslated: to here

const searchOrigins = [
    { id: "all", get label() { return qsTr("All", "source"); } },
    { id: "flathub", label: "Flathub" }, // untranslated
    { id: "nix", label: "Nix" }, // untranslated
];

const categoryOrder = [
    { id: "popular", get label() { return qsTr("Relevance"); } },
    { id: "recent", get label() { return qsTr("New arrivals"); } },
    { id: "name", get label() { return qsTr("Name A–Z"); } },
];

const libraryFilters = [
    { id: "all", get label() { return qsTr("All"); } },
    { id: "flathub", label: "Flathub" }, // untranslated
    { id: "nix", label: "Nix" }, // untranslated
    { id: "file", get label() { return qsTr("From file"); } },
    { id: "system", label: "NakarOS" }, // untranslated
    { id: "unused", get label() { return qsTr("Unused"); } },
];

const libraryOrder = [
    { id: "name", get label() { return qsTr("Name"); } },
    { id: "size", get label() { return qsTr("Size"); } },
    { id: "usage", get label() { return qsTr("Last used"); } },
    { id: "date", get label() { return qsTr("Date"); } },
];

function nameOf(key) { const c = categories.find(x => x.key === key); return !c || key === "all" ? qsTr("All apps") : c.name; }
function labelOf(list, id) { const o = list.find(x => x.id === id); return o ? o.label : ""; }
function orderName(id) { return labelOf(categoryOrder, id); }
function libOrderName(id) { return labelOf(libraryOrder, id); }
function orderMenu(app) { return categoryOrder.map(o => ({ label: o.label, on: app.catSort === o.id, act: "order:" + o.id })); }
function libOrderMenu(app) { return libraryOrder.map(o => ({ label: o.label, on: app.libSort === o.id, act: "libOrder:" + o.id })); }
// where apps come from; `where` is the requesting page: "cat" or "find"
function originMenu(origin, verified, where) {
    return [["all", qsTr("All sources")], ["flathub", qsTr("Apps (Flathub)")], ["nix", qsTr("Terminal apps (Nix)")]].map(o => ({ label: o[1], on: origin === o[0], act: where + "From:" + o[0] }))
        .concat([{ sep: true }, { label: qsTr("Verified only"), on: verified, act: where + "Sure" }]); // untranslated
}

function moreMenu(app) {
    return [
        { label: qsTr("Install a file…"), icon: "folder", act: "chooseFile", key: "Ctrl+O" },
        { label: qsTr("Download sources…"), icon: "globe", act: "remotes" },
        { sep: true },
        { label: qsTr("Refresh catalog"), icon: "refresh", act: "sync", key: "F5" },
        { label: qsTr("Check for updates"), icon: "download", act: "checkUpdates" },
        { label: qsTr("Repair installed apps"), icon: "tools", act: "repair" },
    ];
}

function appDetailMenu(app, d, inst) {
    const out = [], own = !!inst && !d.guarded && d.origin !== "system";
    if (d.web) out.push({ label: qsTr("Website"), icon: "globe", act: "openWeb" });
    if (d.donateUrl) out.push({ label: qsTr("Support the project"), icon: "heart", act: "openDonate" });
    if (d.bugsUrl) out.push({ label: qsTr("Report a problem"), icon: "info", act: "openBugs" });
    if (own) {
        const pak = d.origin !== "nix" && d.origin !== "file";
        if (out.length) out.push({ sep: true });
        if (pak) out.push({ label: qsTr("Roll back to a previous version…"), icon: "restore", act: "versions" });
        out.push({ label: qsTr("Uninstall"), icon: "trash", act: "remove", danger: true });
        if (pak) out.push({ label: qsTr("Uninstall and delete its data…"), icon: "trash", act: "removeAll", danger: true });
    }
    return out;
}

function translateCollections(list) {
    const tr = {
        windows: [qsTr("Coming from Windows"), qsTr("Everything essential to feel at home from day one")],
        study: [qsTr("Study & take notes"), qsTr("Notes, mind maps, books, citations, and flashcards")],
        draw: [qsTr("Draw & design"), qsTr("Illustration, retouching, photography, vectors, and 3D")],
        play: [qsTr("Gaming"), qsTr("Your PC libraries, mods, emulators, and voice chat with friends")],
        video: [qsTr("Audio & video"), qsTr("Editing, recording, mixing, and conversion without watermarks")],
        office: [qsTr("Office & productivity"), qsTr("Documents, email, tasks, and files compatible with everything")],
        security: [qsTr("Security & privacy"), qsTr("Strong passwords, encrypted messaging, and permission control")],
    };
    return (list || []).map(c => {
        const pair = tr[c.id];
        return pair ? Object.assign({}, c, { title: pair[0], subtitle: pair[1] }) : c;
    });
}

import QtQuick
import Nakar.Parts
import Quickshell.Io

// Standard places (Home, Desktop, Downloads…), with their name and icon, and favorites, shared with open and save
// dialogs of other programs.
Item {
    id: places
    required property string home
    required property string trashDir
    readonly property string recent: "recent:"      // lists, not folders
    readonly property string starred: "featured:"
    property bool landing: false                       // there is a home page, separate from the user folder
    readonly property string start: "home:"
    property string configDir: home + "/.config"
    property var xdg: ({ DESKTOP: home + "/Desktop", DOCUMENTS: home + "/Documents", DOWNLOAD: home + "/Downloads",
                         PICTURES: home + "/Pictures", MUSIC: home + "/Music", VIDEOS: home + "/Videos" })
    property var favorites: []
    function isFav(p) { return favorites.some(b => b.path === p); }
    readonly property var list: [
        { label: landing ? qsTr("Home folder") : qsTr("Home"), path: home, icon: landing ? "person" : "home" },
        { label: qsTr("Desktop"), path: xdg.DESKTOP,   icon: "desktop" },
        { label: qsTr("Downloads"),  path: xdg.DOWNLOAD,  icon: "download" },
        { label: qsTr("Documents"), path: xdg.DOCUMENTS, icon: "docs" },
        { label: qsTr("Pictures"),   path: xdg.PICTURES,  icon: "image" },
        { label: qsTr("Music"),     path: xdg.MUSIC,     icon: "music" },
        { label: qsTr("Videos"),     path: xdg.VIDEOS,    icon: "video" }
    ].filter((p, i) => i === 0 || p.path !== home)     // an undefined folder points to Home
    readonly property var byPath: {
        const m = { "/": { label: qsTr("Computer"), icon: "drive" } };
        list.forEach(p => m[p.path] = p);
        m[trashDir] = { label: qsTr("Trash"), icon: "trash" };
        m[recent] = { label: qsTr("Recent"), icon: "clock" };
        m[start] = { label: qsTr("Home"), icon: "home" };
        m[starred] = { label: qsTr("Starred"), icon: "starLine" };
        return m;
    }
    function label(p) { return byPath[p] ? byPath[p].label : Format.baseName(p || ""); }
    function icon(p) { return byPath[p] ? byPath[p].icon : "folder"; }

    function reload() { marks.reload(); }
    FileView {
        path: places.configDir + "/user-dirs.dirs"
        printErrors: false
        onLoaded: {
            const m = Object.assign({}, places.xdg);
            text().split("\n").forEach(line => {
                const r = /^XDG_(\w+)_DIR="(.*)"/.exec(line.trim());
                if (r && m[r[1]] !== undefined) m[r[1]] = r[2].replace("$HOME", places.home).replace(/(.)\/$/, "$1");
            });
            places.xdg = m;
        }
    }
    FileView {
        id: marks
        path: places.configDir + "/gtk-3.0/bookmarks"
        printErrors: false; watchChanges: true
        onFileChanged: reload()
        onLoadFailed: places.favorites = []
        onLoaded: places.favorites = text().split("\n").map(l => l.trim()).filter(l => l.startsWith("file://")).map(l => {
            const sp = l.indexOf(" "), path = Format.fromUrl(sp > 0 ? l.slice(0, sp) : l);
            return { path: path, label: sp > 0 ? l.slice(sp + 1) : Format.baseName(path) };
        })
    }
}

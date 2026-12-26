import QtQuick
import Nakar.Parts
import QtMultimedia
import Quickshell
import Quickshell.Io
import "../Media.js" as Media

// Gallery front page: currently equipped wallpaper and latest screenshot (featured), most recent, favorites, and
// one button per folder. The first four are fixed; the rest are any user folder with photos or videos.
StorePage {
    id: store
    required property var win
    readonly property string h: Quickshell.env("HOME")
    // folders and the client's tier colours: top / bottom of the tile, the mark
    readonly property var cats: [
        { key: "shots", name: qsTr("Screenshots").toUpperCase(), dir: h + "/Pictures/Screenshots", top: "#5c2a52", low: "#3b2238", mark: "#d1548d" },
        { key: "walls", name: qsTr("Wallpapers").toUpperCase(), dir: h + "/Pictures/Wallpapers", top: "#0e6a60", low: "#0b4a46", mark: "#22c7a9" },
        { key: "cards", name: qsTr("Cards").toUpperCase(), dir: h + "/Pictures/card", top: "#6a4128", low: "#33261f", mark: "#f5955b" },
        { key: "videos", name: qsTr("Videos").toUpperCase(), dir: h + "/videowalls", top: "#6b5a24", low: "#3a321c", mark: "#fad663" }
    ]
    // every other folder of hers with pictures or videos (nakar photo folders: Pictures, Videos, Downloads,
    // Documents, Desktop; no hidden folders, no code projects), newest first, after the fixed ones
    property var extras: []
    readonly property var tiers: [
        { top: "#24406a", low: "#1a2b47", mark: "#5b8cff" },
        { top: "#4a2a6a", low: "#2e2045", mark: "#a86bf0" },
        { top: "#2a5a3e", low: "#1d3a2a", mark: "#4fd18b" },
        { top: "#6a2a33", low: "#3b1f24", mark: "#ff6b7d" }
    ]
    readonly property var rootNames: {
        const downloads = qsTr("Downloads").toUpperCase(), pictures = qsTr("Pictures").toUpperCase()
        const videos = qsTr("My videos").toUpperCase(), documents = qsTr("Documents").toUpperCase(), desktop = qsTr("Desktop").toUpperCase()
        return ({ "Downloads": downloads, "Descargas": downloads, "Pictures": pictures, "Imágenes": pictures, // untranslated
            "Videos": videos, "Vídeos": videos, "Documents": documents, "Documentos": documents, "Desktop": desktop, "Escritorio": desktop }) // untranslated
    }
    function folderName(d) {
        const parts = d.replace(h + "/", "").split("/");
        let n = parts[parts.length - 1];
        // a generic last folder (images, fotos…) says little: the one above it names it
        if (parts.length > 2 && /^(images?|img|imgs|fotos?|photos?|pictures?|imagenes|imágenes|media|assets)$/i.test(n)) n = parts[parts.length - 2];
        if (parts.length === 1) return store.rootNames[n] || n.toUpperCase();
        return n.replace(/[_-]+/g, " ").toUpperCase();
    }
    readonly property var sections: cats.concat(extras)
    function cat(k) { return sections.find(c => c.key === k) || cats[0]; }
    function catOf(p) {
        const d = p.substring(0, p.lastIndexOf("/"));
        const c = sections.find(c => c.dir === d) || cats.find(c => p.startsWith(c.dir + "/"));
        return c ? c.key : (Media.isVideo(p) ? "videos" : "walls");
    }
    Process {
        id: dirScan
        command: store.win.nakar("photo", "folders", ...store.cats.map(c => c.dir))
        stdout: StdioCollector {
            onStreamFinished: {
                store.extras = text.split("\n").filter(l => l).map((l, i) => {
                    const f = l.split("\t"), t = store.tiers[i % store.tiers.length];
                    return { key: "d:" + f[2], name: store.folderName(f[2]), dir: f[2], top: t.top, low: t.low, mark: t.mark };
                });
                scan.running = true;             // read their files too
            }
        }
    }

    property var all: []           // { path, size, time, cat }, newest first
    property string wallpaper: ""
    readonly property string cardPath: decodeURIComponent(String(Theme.crest.portrait?.picture || "").replace("file://", ""))      // the one the desktop wears
    property real now: Date.now()
    function newest(k) { return all.find(a => a.cat === k) || null; }
    // t: the file's time in seconds, for a screenshot's title
    function pretty(p, t) { return Media.isShot(p) ? Media.shotTitle(p, t ? t * 1000 : 0) : Format.stem(p).replace(/[_-]+/g, " ").toUpperCase(); }
    function since(t) {
        const s = Math.max(0, Math.floor(now / 1000 - t)), hh = Math.floor(s / 3600), mm = Math.floor(s / 60) % 60, ss = s % 60;
        return hh >= 100 ? Format.plural(Math.floor(hh / 24), qsTr("day"), qsTr("days")).toUpperCase() : [hh, mm, ss].map(Format.two).join(":");
    }

    // FEATURED: what you have on, plus the newest screenshot
    readonly property var featured: {
        const out = [], find = p => all.find(a => a.path === p) || null;
        if (wallpaper) out.push({ tab: qsTr("Wallpaper").toUpperCase(), kind: qsTr("Desktop wallpaper").toUpperCase(), tag: qsTr("Equipped").toUpperCase(), path: wallpaper, item: find(wallpaper), cat: catOf(wallpaper),
            blurb: qsTr("The wallpaper on your desktop right now. Open it to see it large, or browse the rest of the folder and equip another.") });
        const s = newest("shots");
        if (s) out.push({ tab: qsTr("Screenshot").toUpperCase(), kind: qsTr("Screenshot").toUpperCase(), tag: now / 1000 - s.time < 86400 ? qsTr("New", "screenshot").toUpperCase() : qsTr("Latest", "screenshot").toUpperCase(), path: s.path, item: s, cat: "shots",
            blurb: qsTr("Your latest screenshot, fresh from Print Screen. Open it to copy it, crop it and draw on it, or move it to the Trash.") });
        if (cardPath) out.push({ tab: qsTr("Card").toUpperCase(), kind: qsTr("Player card").toUpperCase(), tag: qsTr("Equipped", "feminine").toUpperCase(), path: cardPath, item: find(cardPath), cat: "cards",
            blurb: qsTr("The card you carry in the lobby and on the dock portrait. From the folder you can equip any other photo as your card.") });
        return out;
    }
    property int pick: 0
    readonly property var feat: featured.length ? featured[Math.min(pick, featured.length - 1)] : null
    property real prog: 0
    function choose(i) { pick = i; progAnim.restart(); }
    NumberAnimation {
        id: progAnim
        target: store; property: "prog"; from: 0; to: 1; duration: 9000
        running: store.visible && store.featured.length > 1
        onFinished: { store.pick = (store.pick + 1) % Math.max(1, store.featured.length); Qt.callLater(() => progAnim.restart()); }
    }
    function step(d) { if (featured.length) choose((pick + d + featured.length) % featured.length); }
    function openFeatured() { if (feat) win.openFile(feat.path); }

    Process {
        id: scan
        command: store.win.nakar("photo", "list", ...store.sections.map(c => c.dir))
        stdout: StdioCollector {
            onStreamFinished: store.all = Format.rows(text).map(f => {
                return Object.assign({ cat: store.catOf(f.path) }, f);
            })
        }
    }
    FileView {
        path: store.win.stateDir + "/nakar/wallpaper"
        watchChanges: true; printErrors: false
        onFileChanged: reload()
        onLoaded: store.wallpaper = text().trim().split("\n")[0]
    }
    // FAVORITAS: the ones she marked (win.favs, newest mark first) that still exist, with their size and time
    property var favItems: []
    Process {
        id: favScan
        command: store.win.nakar("photo", "state", ...store.win.favs.slice(0, 40))
        stdout: StdioCollector {
            onStreamFinished: store.favItems = Format.rows(text).map(f => {
                return Object.assign({ cat: store.catOf(f.path) }, f);
            })
        }
    }
    Connections { target: store.win; function onFavsChanged() { if (store.visible) favScan.running = true; } }
    Timer { interval: 1000; repeat: true; running: store.visible; onTriggered: store.now = Date.now() }
    function refresh() { favScan.running = true; scan.running = true; dirScan.running = true; win.thumbsFor(cat("videos").dir); now = Date.now(); }
    onVisibleChanged: if (visible) refresh()
    Component.onCompleted: if (visible) refresh()

    FeatureBanner {
        id: banner
        x: store.side; y: 56
        width: store.width - 2 * store.side
        height: stacked ? stackedHeight
              : store.tall ? Math.min(width * 0.62, store.height * 0.42)
                           : Math.max(200, Math.min(width / 3.2, store.height - y - 252))   // short window: 200, and scrolls
        readonly property var feat: store.feat
        filled: !!feat
        date: feat && feat.item ? Format.day(feat.item.time * 1000) : ""
        title: feat ? store.pretty(feat.path, feat.item ? feat.item.time : 0) : ""
        kind: feat ? feat.kind : ""
        detail: feat && feat.item ? Format.human(feat.item.size) : ""
        tag: feat ? feat.tag : ""
        blurb: feat ? feat.blurb : ""
        action: qsTr("View in Gallery").toUpperCase(); actionShort: qsTr("View").toUpperCase()
        tabs: store.featured.map(f => f.tab)
        pick: store.pick; progress: store.prog
        onOpened: store.openFeatured()
        onSideClicked: if (feat) Quickshell.execDetached(store.win.nakar("show", feat.path))
        onChosen: i => store.choose(i)
        Item {
            anchors.fill: parent
            scale: banner.hovered ? 1.015 : 1
            Behavior on scale { NumberAnimation { duration: 400; easing.type: Easing.OutCubic } }
            Image {
                anchors.fill: parent
                source: store.feat ? store.win.thumbFor(store.feat.path) : ""
                fillMode: Image.PreserveAspectCrop; sourceSize.width: 1600; asynchronous: true
                opacity: status === Image.Ready ? 1 : 0
                Behavior on opacity { NumberAnimation { duration: 260 } }
            }
            // a video plays muted
            Video {
                anchors.fill: parent
                readonly property bool on: store.visible && !!store.feat && Media.isVideo(store.feat.path)
                source: on ? Format.url(store.feat.path) : ""
                visible: on && playbackState === MediaPlayer.PlayingState
                fillMode: VideoOutput.PreserveAspectCrop
                muted: true; loops: MediaPlayer.Infinite
                onSourceChanged: if (source.toString() !== "") play()
            }
        }
    }

    component FileTile: Tile {
        required property var modelData
        readonly property var c: store.cat(modelData.cat)
        width: store.tileW; height: recent.th
        title: store.pretty(modelData.path, modelData.time)
        detail: Format.human(modelData.size); detailRing: true
        picture: store.win.thumbFor(modelData.path)
        badge: Media.isVideo(modelData.path) ? "play" : ""
        high: c.top; low: c.low; tint: c.mark
        onClicked: store.win.openFile(modelData.path)
    }
    SectionTitle {
        id: recentHead
        x: store.gutter; width: store.width - 2 * store.gutter
        y: banner.y + banner.height + 20
        text: qsTr("Recent").toUpperCase()
        note: store.all.length ? qsTr("%1 ago").arg(store.since(store.all[0].time)).toUpperCase() : ""
    }
    Grid {
        id: recent
        x: store.gutter; y: recentHead.y + recentHead.height + 14
        spacing: store.gap; columns: store.cols
        readonly property real th: store.cols === 4 ? Math.max(110, Math.min(store.tileW * 0.53, store.height - y - 80)) : Math.max(110, Math.min(store.tileW * 0.6, store.tall ? 320 : 200))
        Repeater { model: store.all.slice(0, 4); delegate: FileTile {} }
    }
    Text {
        visible: !store.all.length
        anchors.horizontalCenter: parent.horizontalCenter; y: recent.y + 40
        width: Math.min(implicitWidth, store.width - 32); elide: Text.ElideRight
        text: qsTr("No photos or videos yet").toUpperCase()
        color: Theme.muted; font.family: Theme.ui; font.pixelSize: 14; font.weight: Font.DemiBold; font.letterSpacing: 2
    }
    SectionTitle {
        id: favHead
        visible: store.favItems.length > 0
        x: store.gutter; width: store.width - 2 * store.gutter
        y: recent.y + recent.height + 22; height: visible ? 20 : 0
        text: "★  " + qsTr("Favorites").toUpperCase()
    }
    Grid {
        id: favGrid
        visible: favHead.visible
        x: store.gutter; y: favHead.y + favHead.height + 14
        height: visible ? implicitHeight : 0
        spacing: store.gap; columns: store.cols
        Repeater { model: store.favItems.slice(0, 4); delegate: FileTile {} }
    }
    // one button per folder; the last row fills the full width
    Item {
        id: secs
        readonly property real bw: store.cols === 4 ? store.tileW * 0.78 : store.tileW
        readonly property int n: store.sections.length
        readonly property int rows: Math.ceil(n / store.cols)
        anchors.horizontalCenter: parent.horizontalCenter
        y: (favGrid.visible ? favGrid.y + favGrid.height : recent.y + Math.max(recent.height, store.all.length ? 0 : 90)) + 14
        width: store.cols * bw + (store.cols - 1) * store.gap
        height: rows > 0 ? rows * 40 + (rows - 1) * store.gap : 0
        Repeater {
            model: store.sections
            delegate: SectionButton {
                required property var modelData
                required property int index
                readonly property var last: store.newest(modelData.key)
                readonly property int row: Math.floor(index / store.cols)
                readonly property int inRow: Math.min(store.cols, secs.n - row * store.cols)
                text: modelData.name
                enabled: !!last
                picture: last ? store.win.thumbFor(last.path) : ""
                width: (secs.width - (inRow - 1) * store.gap) / inRow
                x: (index % store.cols) * (width + store.gap)
                y: row * (40 + store.gap)
                onClicked: store.win.openFile(last.path)
            }
        }
    }
}

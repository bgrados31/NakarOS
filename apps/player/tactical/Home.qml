import QtQuick
import Nakar.Parts
import QtQuick.Effects
import Quickshell
import Quickshell.Io
import ".."

// Player home screen: now playing, last played, or newest (featured), recent items with their
// cover art, and one button per folder. While a track is playing, you can also jump back to it from here.
StorePage {
    id: home
    required property var win
    readonly property string h: Quickshell.env("HOME")
    readonly property var dirs: [
        { name: "MÚSICA", dir: h + "/Music" },
        { name: "DESCARGAS", dir: h + "/Downloads" },
        { name: "ESCRITORIO", dir: h + "/Desktop" },
        { name: "DOCUMENTOS", dir: h + "/Documents" }
    ]
    property var found: []          // { path, size, time }, newest first
    function inDir(d) { return found.find(f => f.path.startsWith(d + "/")) || null; }

    // what you listened to that still exists (win.recent: { path, time } newest first), then the newest found
    readonly property var tiles: {
        const seen = {}, out = [];
        const add = (path, time, heard) => { if (!seen[path]) { seen[path] = true; out.push({ path: path, time: time, heard: heard }); } };
        win.recent.forEach(r => { if (found.some(f => f.path === r.path) || existing[r.path]) add(r.path, r.time, true); });
        found.forEach(f => add(f.path, f.time * 1000, false));
        return out;
    }
    property var existing: ({})     // recent files outside the scanned folders that are still in place
    readonly property var feat: win.cur && win.playing ? { path: win.cur.path, tag: "SONANDO", heard: true, time: Date.now() }
                              : tiles.length ? Object.assign({ tag: tiles[0].heard ? "ÚLTIMO ESCUCHADO" : "NUEVO" }, tiles[0]) : null
    function openFeatured() { if (!feat) win.chooseFile(); else if (win.cur && feat.path === win.cur.path) win.home = false; else win.openFile(feat.path); }

    Process {
        id: scan
        command: home.win.nakar("audio", "list", ...home.dirs.map(d => d.dir))
        stdout: StdioCollector { onStreamFinished: home.found = Format.rows(text).slice(0, 200) }
    }
    Process {
        id: check
        command: home.win.nakar("photo", "state", ...home.win.recent.map(r => r.path))
        stdout: StdioCollector { onStreamFinished: { const m = {}; Format.rows(text).forEach(f => m[f.path] = true); home.existing = m; } }
    }
    function refresh() { scan.running = true; check.running = true; }
    onVisibleChanged: if (visible) refresh()
    Component.onCompleted: if (visible) refresh()

    readonly property bool current: !!feat && !!win.cur && feat.path === win.cur.path
    CoverFor { id: featCover; path: home.feat ? home.feat.path : ""; win: home.win }
    FeatureBanner {
        id: banner
        x: home.side; y: 56
        width: home.width - 2 * home.side
        height: stacked ? stackedHeight : Math.max(200, Math.min(width / 3.2, home.height - y - 252))
        date: home.feat ? Format.day(home.feat.time) : ""
        title: !home.feat ? "TU REPRODUCTOR" : (home.current ? win.shownTitle : Format.stem(home.feat.path)).toUpperCase()
        kind: !home.feat ? "AÚN NO HAS ESCUCHADO NADA"
            : home.current && win.tagArtist ? win.tagArtist.toUpperCase()
            : Format.dirName(home.feat.path).replace(home.h, "~").split("/").pop().toUpperCase()
        tag: home.feat ? home.feat.tag : "MP3 · FLAC · OGG · WAV"
        blurb: !home.feat ? "Abre un archivo de sonido desde aquí o desde Colección y suena con la carpeta entera, una canción tras otra."
            : home.feat.tag === "SONANDO" ? "Lo que está sonando ahora. Vuelve al reproductor para ver la carpeta, repetir o saltar."
            : "Pulsa para escucharlo; luego sigue con el resto de su carpeta."
        action: !home.feat ? "ABRIR ARCHIVO…" : home.feat.tag === "SONANDO" ? "VOLVER AL REPRODUCTOR" : "ESCUCHAR"
        actionShort: !home.feat ? "ABRIR" : home.feat.tag === "SONANDO" ? "VOLVER" : "ESCUCHAR"
        actionIcon: home.feat ? "play" : "folder"; actionRing: false
        textRight: (art.visible ? art.x : buttonsX) - 30
        onOpened: home.openFeatured()
        onSideClicked: Quickshell.execDetached(home.win.nakar("show", home.feat ? home.feat.path : home.dirs[0].dir))
        // cover art blurred across the background and sharp on the right
        Image { id: featSrc; anchors.fill: parent; source: featCover.url; fillMode: Image.PreserveAspectCrop; sourceSize.width: 480; asynchronous: true; visible: false }
        MultiEffect {
            anchors.fill: parent; source: featSrc
            blurEnabled: true; blur: 1.0; blurMax: 48; brightness: Theme.dark ? -0.15 : 0.1
            opacity: featSrc.status === Image.Ready ? 1 : 0
            Behavior on opacity { NumberAnimation { duration: 260 } }
        }
        Rectangle {
            anchors.fill: parent
            visible: featSrc.status !== Image.Ready
            gradient: Gradient {
                orientation: Gradient.Horizontal
                GradientStop { position: 0; color: Theme.panel }
                GradientStop { position: 1; color: Theme.mix(Theme.soundLow, Theme.soundHigh, 0.5) }
            }
        }
        Item {
            id: art
            readonly property real s: Math.min(banner.height - 60, banner.width * 0.3)
            visible: banner.width >= 900      // narrower: give the space to the title
            x: banner.buttonsX - s - 60; y: (banner.height - s) / 2
            width: s; height: s
            scale: banner.hovered ? 1.02 : 1
            Behavior on scale { NumberAnimation { duration: 400; easing.type: Easing.OutCubic } }
            Image { anchors.fill: parent; source: featCover.url; fillMode: Image.PreserveAspectCrop; sourceSize.width: 600; asynchronous: true }
            VIcon { anchors.centerIn: parent; visible: featSrc.status !== Image.Ready; name: "mark"; size: parent.width * 0.42; color: Theme.fade(Theme.violet, 0.5) }
            Rectangle { anchors.fill: parent; color: "transparent"; border.width: 1; border.color: Theme.lineA(0.2) }
        }
    }

    SectionTitle {
        id: recentHead
        x: home.gutter; width: home.width - 2 * home.gutter
        y: banner.y + banner.height + 20
        text: "RECIENTES"
    }
    Grid {
        id: recent
        x: home.gutter; y: recentHead.y + recentHead.height + 14
        spacing: home.gap; columns: home.cols
        readonly property real th: home.cols === 4 ? Math.max(110, Math.min(home.tileW * 0.53, home.height - y - 80)) : Math.max(110, Math.min(home.tileW * 0.6, 200))
        Repeater {
            model: home.tiles.slice(0, 4)
            delegate: Tile {
                id: tile
                required property var modelData
                CoverFor { id: tc; path: tile.modelData.path; win: home.win }
                width: home.tileW; height: recent.th
                title: Format.stem(modelData.path)
                detail: modelData.heard ? "ESCUCHADO" : Format.ext(modelData.path).toUpperCase(); detailGold: modelData.heard
                picture: tc.url; square: true; fallback: "music"
                high: Theme.soundHigh; low: Theme.soundLow
                onClicked: home.win.openFile(modelData.path)
            }
        }
    }
    Item {
        visible: !home.tiles.length
        x: home.gutter; y: recent.y; width: home.width - 2 * home.gutter; height: visible ? 110 : 0
        Rectangle { anchors.fill: parent; radius: Theme.radius; color: Theme.navA(0.35); border.width: 1; border.color: Theme.lineA(0.08) }
        Column {
            anchors.centerIn: parent; spacing: 8
            VIcon { anchors.horizontalCenter: parent.horizontalCenter; name: "music"; size: 26; color: Theme.fade(Theme.violet, 0.6) }
            Text {
                anchors.horizontalCenter: parent.horizontalCenter
                width: Math.min(implicitWidth, home.width - 2 * home.gutter - 24); elide: Text.ElideRight
                text: "NO HAY ARCHIVOS DE SONIDO EN MÚSICA, DESCARGAS, ESCRITORIO NI DOCUMENTOS"
                color: Theme.muted; font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.DemiBold; font.letterSpacing: 1.5
            }
        }
    }
    Grid {
        anchors.horizontalCenter: parent.horizontalCenter
        y: (home.tiles.length ? recent.y + recent.height : recent.y + 110) + 14
        spacing: home.gap; columns: home.cols
        Repeater {
            model: home.dirs.slice(0, 3).concat([{ name: "ABRIR ARCHIVO…", dir: "" }])
            delegate: SectionButton {
                required property var modelData
                readonly property var last: modelData.dir ? home.inDir(modelData.dir) : null
                strong: modelData.dir === ""
                enabled: strong || !!last
                text: modelData.name
                width: home.cols === 4 ? home.tileW * 0.78 : home.tileW
                onClicked: strong ? home.win.chooseFile() : home.win.openFile(last.path)
            }
        }
    }
}

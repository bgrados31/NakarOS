//@ pragma AppId org.nakar.themes
import QtQuick
import Quickshell
import Quickshell.Io
import Nakar.Parts
import Nakar.Files
import "nacre" as Nacre

// Themes (`nakar app themes [discover|theme|wallpaper|lock|FILE]`): what the desktop wears. One's own themes, wallpapers and lock screens,
// and the ones other people share. Everything is done by `nakar desktop themes` and `nakar desktop gallery`; this only shows and asks.
AppWindow {
    id: win
    title: piece ? qsTr("%1 · Themes").arg(piece.name) : qsTr("Themes")
    implicitWidth: 1240; implicitHeight: 820
    minimumSize: Qt.size(320, 260)

    readonly property var pages: ["discover", "theme", "wallpaper", "lock"]
    property string page: "discover"
    property string query: ""
    property var opened: null            // { kind, id, own }: the piece that is open
    readonly property var piece: opened ? all.find(p => p.kind === opened.kind && p.id === opened.id && p.own === opened.own) || null : null
    readonly property Item behind: face.behind
    readonly property alias menu: ctxMenu
    readonly property alias ask: askDlg
    readonly property alias toast: toastBar
    readonly property alias chooser: fileChooser
    readonly property bool dark: Theme.dark

    // ── what is here and what is published ──
    property var themes: []
    property string activeTheme: ""
    property var local: ({ wallpapers: [], locks: [], lock: "", background: "" })
    property var signing: ({ on: false, can: false })      // whether the theme also draws the sign-in screen
    property var published: []
    property bool ready: false           // what is on this computer
    property bool reached: false         // the gallery answered at least once
    property bool looking: false
    property bool offline: false
    property string trouble: ""
    property string busy: ""             // what is being downloaded: "theme:dawn"
    readonly property var using: themes.find(t => t.path === activeTheme) || null
    readonly property var pal: using ? (dark && using.hasDark ? using.darkColors : using.lightColors) : ({})
    // the wallpaper in use, for the previews of the lock screens without their own photo
    readonly property string back: {
        const b = local.background || "", s = b.startsWith("set:") ? local.wallpapers.find(w => "set:" + w.id === b) : null;
        if (s) return dark && s.night || s.day || "";
        if (b.startsWith("/")) return b;
        const w = using && b.startsWith("theme:") ? using.wallpapers.find(x => "theme:" + x.id === b) : null;
        return w ? (dark && w.night || w.day) : using ? (dark && using.wallpaperNight || using.wallpaper) : "";
    }

    // One shape for everything, whether it is mine, built in or published
    readonly property var all: {
        const l = [];
        for (const t of themes) l.push({ kind: "theme", id: t.id, own: true, mine: t.own, name: t.name, author: t.author || (t.own ? "" : "NakarOS"), about: t.about || "", on: t.path === activeTheme, // untranslated
            meta: t, path: t.path, gallery: t.gallery });
        const w0 = using ? using.wallpapers : [];
        for (const w of local.wallpapers) l.push({ kind: "wallpaper", id: w.id, own: true, mine: true, name: w.name, author: w.author || "", about: w.about || "", day: w.day, night: w.night || "", put: "set:" + w.id, gallery: w.gallery || "" });
        w0.forEach((w, i) => l.push({ kind: "wallpaper", id: "theme:" + w.id, own: true, mine: false, name: w.name, author: using.name, about: "", day: w.day, night: w.night !== w.day ? w.night : "", put: "theme:" + w.id, first: i === 0, gallery: "" }));
        for (const p of l) if (p.kind === "wallpaper") p.on = local.background === p.put || !local.background && !!p.first;
        for (const k of local.locks) l.push({ kind: "lock", id: k.id, own: true, mine: k.own, name: k.name, author: k.author || (k.own ? "" : "NakarOS"), about: k.about || "", day: k.day || "", night: k.night || "", style: k.style, on: local.lock === k.id, gallery: k.gallery || "" }); // untranslated
        for (const x of published) l.push({ kind: x.kind, id: x.id, own: false, mine: false, name: x.name, author: x.author || "", about: x.about || "", on: false, meta: x, day: x.preview, night: x.previewNight || "", style: x.style,
            code: x.code, size: x.size, here: x.mine || "", newer: x.newer });
        return l;
    }
    function of(kind, own) { return all.filter(p => p.kind === kind && p.own === own); }
    readonly property var found: { const q = Format.fold(query.trim()); return !q ? [] : all.filter(p => Format.fold([p.name, p.author, p.about].join(" ")).includes(q) && !(!p.own && p.here)); }
    // The app only offers from the gallery what is not already here; what has a new version is offered again
    readonly property var fresh: all.filter(p => !p.own && (!p.here || p.newer))

    function say(t, bad) { toastBar.show(t, bad); }
    function refocus() { if (!askDlg.shown && !share.shown && !make.shown) keys.forceActiveFocus(); }
    function go(p) { opened = null; query = ""; if (pages.includes(p)) page = p; face.toStart(); }
    function open(p) { opened = p ? { kind: p.kind, id: p.id, own: p.own } : null; face.toStart(); }
    function back_() { if (opened) opened = null; else if (query) query = ""; else if (page !== "discover") page = "discover"; }

    // ── orders, one at a time ──
    property var line: []
    function run(command, then, input, fail) { line = line.concat([{ command: command, then: then, input: input, fail: fail }]); next(); }
    function next() { if (!proc.running && line.length) { proc.job = line[0]; line = line.slice(1); proc.out = proc.err = ""; proc.command = proc.job.command; proc.stdinEnabled = true; proc.running = true; } }
    Process {
        id: proc
        property var job: null
        property string out: ""
        property string err: ""
        stdinEnabled: true
        onStarted: { write((job.input ? JSON.stringify(job.input) : "") + "\n"); stdinEnabled = false; }
        stdout: StdioCollector { onStreamFinished: proc.out = text }
        stderr: StdioCollector { onStreamFinished: proc.err = text.trim() }
        onExited: code => {
            const j = job;
            let r = null; try { r = JSON.parse(out); } catch (e) {}
            if (code === 0 && r) { if (j.then) j.then(r); }
            else if (j.fail) j.fail(err);
            else win.say(err.replace(/^Error: /, "") || qsTr("Could not complete action"), true);
            Qt.callLater(win.next);
        }
    }
    function reload() {
        run(nakar("desktop", "themes", "list"), r => { themes = r.themes; activeTheme = r.activeTheme; });
        run(nakar("desktop", "gallery", "local"), r => { local = r; ready = true; });
        run(nakar("desktop", "login-face", "show"), r => signing = r);
    }
    // The gallery is only asked for when this window opens, not from the desktop. First the list, then the photos that are missing
    function look(again) {
        if (looker.running) return;
        looker.command = nakar("desktop", "gallery", "list").concat(again ? ["--refresh"] : []);
        looking = true; trouble = ""; looker.running = true;
    }
    Process {
        id: looker
        property string err: ""
        stdout: StdioCollector { onStreamFinished: { let r; try { r = JSON.parse(text); } catch (e) { return; } win.published = r.items; win.offline = r.offline; win.reached = true; } }
        stderr: StdioCollector { onStreamFinished: looker.err = text.trim() }
        onExited: code => {
            win.looking = false;
            if (code !== 0) { win.trouble = err.replace(/^Error: /, ""); return; }
            if (win.published.some(x => !x.preview) && !win.offline && command[3] !== "previews") { command = win.nakar("desktop", "gallery", "previews"); running = true; }
        }
    }

    // ── what can be done with each piece ──
    function use(p) {
        if (p.kind === "theme") run(nakar("desktop", "themes", "apply", p.path), () => { say(qsTr("Theme changed")); reload(); });
        else if (p.kind === "wallpaper") setter.go(p);
        else run(nakar("desktop", "gallery", "lock", p.id.replace(/^own:/, "")), () => { say(qsTr("Lock screen changed. You’ll see it the next time you lock")); reload(); });
    }
    // The sign-in screen is everybody's: the system asks for an administrator's password before letting a theme draw it
    function signIn(yes) {
        busy = "sign-in"; // untranslated
        run(nakar("desktop", "login-face", yes ? "on" : "off"), r => { busy = ""; signing = r; say(yes ? qsTr("You’ll see it the next time you sign in") : qsTr("The sign-in screen is the one of NakarOS again")); },
            null, e => { busy = ""; say(e.replace(/^Error: /, ""), true); });
    }
    Process {
        id: setter
        function go(p) { command = win.nakar("background", p.put); running = true; }
        onExited: code => { win.say(code ? qsTr("Could not complete action") : qsTr("Wallpaper changed"), !!code); win.reload(); }
    }
    function get(p) {
        const start = () => {
            busy = p.kind + ":" + p.id;
            run(nakar("desktop", "gallery", "get", p.kind, p.id), r => {
                busy = "";
                published = published.map(x => x.kind === p.kind && x.id === p.id ? Object.assign({}, x, { mine: r.id, newer: false }) : x);
                reload();
                say(qsTr("“%1” is now yours").arg(r.name));
            }, null, e => { busy = ""; say(e.replace(/^Error: /, ""), true); });
        };
        if (p.newer) ask.confirm(qsTr("Update “%1”").arg(p.name), qsTr("The version you have will go to the trash, with whatever you changed in it."), start, qsTr("Update"));
        else if (p.code) ask.confirm(qsTr("This theme includes code"), qsTr("It can do anything a program can. It was reviewed before being published, but only get it if you trust who made it."), start, qsTr("Get it"));
        else start();
    }
    // the piece of mine that came from this published one
    function mineOf(p) { return p.own ? p : all.find(x => x.own && x.kind === p.kind && x.id === p.here) || null; }
    function edit(p) { Quickshell.execDetached(nakar("app", "settings", p.mine ? "themes:edit:" + p.id : "themes:" + p.id)); }
    function widgets(p) { Quickshell.execDetached(nakar("app", "settings", "themes:" + p.id)); }
    readonly property var kinds: [{ name: qsTr("Themes, wallpapers, and lock screens"), globs: ["*.nakartheme", "*.zip"] }]
    function bring(path) {
        run(nakar("desktop", "gallery", "inspect", path), it => {
            const yes = () => run(nakar("desktop", "gallery", "import", path), r => { reload(); page = r.kind; opened = { kind: r.kind, id: r.id, own: true }; say(qsTr("“%1” is now yours").arg(r.name)); });
            if (it.code) ask.confirm(qsTr("“%1” includes code").arg(it.name), qsTr("It can do anything a program can. Only open it if you trust who gave it to you."), yes, qsTr("Open it"));
            else yes();
        });
    }
    function importFile() { chooser.files(homeDir, l => bring(l[0]), { title: qsTr("Open from a file"), filters: kinds }); }
    function exportFile(p) {
        chooser.save(homeDir, p.id + ".nakartheme", to => {
            const at = /\.(nakartheme|zip)$/i.test(to) ? to : to + ".nakartheme";
            run(p.kind === "theme" ? nakar("desktop", "themes", "export", p.id, at) : nakar("desktop", "gallery", "export", p.kind, p.id, at), () => say(qsTr("Saved to %1").arg(Format.pretty(at, homeDir))));
        }, { title: qsTr("Save to a file"), filters: kinds });
    }
    function remove(p) {
        if (p.on) { say(qsTr("You’re using it. Switch to another one before deleting it"), true); return; }
        ask.confirm(qsTr("Delete “%1”").arg(p.name), qsTr("It will be moved to the trash."), () => run(p.kind === "theme" ? nakar("desktop", "themes", "delete", p.id) : nakar("desktop", "gallery", "delete", p.kind, p.id), () => { opened = null; reload(); look(false); say(qsTr("Moved to trash")); }), qsTr("Delete"));
    }
    function createTheme() {
        ask.ask(qsTr("Create a theme"), qsTr("My theme"), name => run(nakar("desktop", "themes", "create", using ? using.id : "tide", name), r => { reload(); edit({ id: r.id, mine: true }); }), qsTr("Create"), false, true);
    }
    function moreMenu(p) {
        const l = [];
        if (p.kind === "theme") l.push({ label: qsTr("Choose its widgets"), icon: "grid", act: "widgets" });
        if (p.kind === "theme" || p.mine) l.push({ label: qsTr("Save to a file"), icon: "download", act: "export" });
        if (p.mine && !p.gallery) l.push({ label: qsTr("Share in the gallery"), icon: "share", act: "share" });
        if (p.mine) l.push({ sep: true }, { label: qsTr("Delete"), icon: "trash", act: "remove" });
        return l;
    }
    function act(a) {
        const p = piece;
        if (a === "import") importFile(); else if (a === "refresh") look(true); else if (a === "createTheme") createTheme();
        else if (a === "createWallpaper") make.begin("wallpaper"); else if (a === "createLock") make.begin("lock");
        else if (!p) return;
        else if (a === "widgets") widgets(p); else if (a === "export") exportFile(p); else if (a === "share") share.begin(p); else if (a === "remove") remove(p);
    }

    // ── window ──
    Item {
        id: keys
        anchors.fill: parent; focus: true
        Keys.onPressed: ev => {
            if (ev.key === Qt.Key_Escape || ev.key === Qt.Key_Backspace) { win.back_(); ev.accepted = true; }
            else if (ev.text.trim() !== "" && !(ev.modifiers & (Qt.ControlModifier | Qt.AltModifier | Qt.MetaModifier))) { face.focusSearch(ev.text); ev.accepted = true; }
        }
    }
    Nacre.Face { id: face; app: win; anchors.fill: parent }
    DropArea {
        anchors.fill: parent
        onEntered: drag => drag.accepted = drag.hasUrls && /\.(nakartheme|zip)$/i.test(drag.urls[0])
        onDropped: ev => win.bring(Format.fromUrl(ev.urls[0]))
    }
    Chooser { id: fileChooser; bin: win.bin }
    Nacre.Share { id: share; app: win; onClosed: win.refocus() }
    Nacre.Make { id: make; app: win; onClosed: win.refocus() }
    Menu { id: ctxMenu; behind: win.behind; onPicked: a => win.act(a); onVisibleChanged: if (!visible) win.refocus() }
    Ask { id: askDlg; onClosed: win.refocus() }
    Toast { id: toastBar; x: Math.round((win.width - width) / 2); y: win.height - height - face.foot - 12 }

    function target(t) {
        if (!t) return;
        if (t.startsWith("/") || t.startsWith("file://")) { bring(Format.fromUrl(t)); return; }
        go(t);
    }
    IpcHandler {
        target: "themes"
        function open(p: string): void { win.target(p); }
        function act(order: string): void { win.act(order); }
    }
    // A moment later: until everything is made `proc` does not say it is running, and only the last order would be done
    Component.onCompleted: { keys.forceActiveFocus(); Qt.callLater(() => { reload(); look(false); target(Quickshell.env("NAKAR_FILE") || ""); }); }

    // What Settings or another program changes shows here on returning
    onActiveChanged: if (active && ready) reload()
    readonly property bool active: keys.Window.active

    Shortcut { sequence: "Ctrl+Tab"; onActivated: win.go(win.pages[(win.pages.indexOf(win.page) + 1) % win.pages.length]) }
    Shortcut { sequence: "Ctrl+Shift+Tab"; onActivated: win.go(win.pages[(win.pages.indexOf(win.page) + win.pages.length - 1) % win.pages.length]) }
    Shortcut { sequence: "Ctrl+F"; onActivated: face.focusSearch("") }
    Shortcut { sequence: "Ctrl+O"; onActivated: win.importFile() }
    Shortcut { sequences: ["F5", "Ctrl+R"]; onActivated: { win.reload(); win.look(true); } }
    Shortcut { sequences: ["Ctrl+W", "Ctrl+Q"]; onActivated: win.quit() }
}

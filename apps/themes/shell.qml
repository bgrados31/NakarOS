//@ pragma AppId org.nakar.themes
import QtQuick
import Quickshell
import Quickshell.Io
import Nakar.Parts
import Nakar.Files
import "nacre" as Nacre

// Themes (`nakar app themes [discover|theme|wallpaper|lock|social|FILE]`): what the desktop wears. One's own themes, wallpapers and lock screens,
// and the ones other people share, with everybody or only with their friends. Everything is done by `nakar desktop themes`, `nakar desktop gallery`
// and `nakar desktop social`; this only shows and asks.
AppWindow {
    id: win
    title: piece ? qsTr("%1 · Themes").arg(piece.name) : qsTr("Themes")
    implicitWidth: 1240; implicitHeight: 820
    minimumSize: Qt.size(320, 260)

    readonly property var pages: ["discover", "theme", "wallpaper", "lock", "social"]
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
    property var circle: ({ friends: [], items: [], shares: [], me: null })      // the friends: who they are, what they share and what I share
    property bool meeting: false
    property var friend: null            // whose menu is open
    readonly property alias progress: slow.progress
    property string sending: ""          // what is being uploaded for the friends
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
        const mine = circle.shares.map(x => x.kind + ":" + x.id);
        for (const p of l) p.shared = !!p.mine && mine.includes(p.kind + ":" + p.id);
        for (const x of published.concat(circle.items, (circle.lost || []).map(x => Object.assign({}, x, { friend: "own" })))) l.push({ kind: x.kind, id: x.friend ? x.friend + "/" + x.id : x.id, own: false, friend: x.friend || "", friendName: x.friendName || "", mine: false, name: x.name, author: x.author || x.friendName || "", about: x.about || "", on: false, meta: x, day: x.preview, night: x.previewNight || "", style: x.style,
            code: x.code, size: x.size, here: x.mine || "", newer: x.newer, have: x.have || 0, haveCode: x.haveCode === true, versions: x.versions || [] });
        return l;
    }
    function of(kind, own) { return all.filter(p => p.kind === kind && p.own === own && !p.friend); }
    readonly property var found: { const q = Format.fold(query.trim()); return !q ? [] : all.filter(p => Format.fold([p.name, p.author, p.about].join(" ")).includes(q) && !(!p.own && p.here)); }
    // The app only offers from the gallery what is not already here; what has a new version is offered again
    readonly property var fresh: all.filter(p => !p.own && !p.friend && (!p.here || p.newer))
    readonly property var given: all.filter(p => p.friend && p.friend !== "own" && (!p.here || p.newer))

    function say(t, bad) { toastBar.show(t, bad); }
    function refocus() { if (!askDlg.shown && !share.shown && !make.shown && !enter.shown && !give.shown) keys.forceActiveFocus(); }
    function go(p) { opened = null; query = ""; if (pages.includes(p)) page = p; face.toStart(); }
    function open(p) { opened = p ? { kind: p.kind, id: p.id, own: p.own } : null; face.toStart(); }
    function back_() { if (opened) opened = null; else if (query) query = ""; else if (page !== "discover") page = "discover"; }

    // ── orders, one at a time ──
    function run(command, then, input, fail) { quick.add(command, then, input, fail); }
    Line { id: quick }
    Line { id: slow }                    // what travels between friends can take minutes, and meanwhile the rest goes on
    component Line: Process {
        id: proc
        property var line: []
        function add(command, then, input, fail) { line = line.concat([{ command: command, then: then, input: input, fail: fail }]); next(); }
        function next() { if (!running && line.length) { job = line[0]; line = line.slice(1); out = err = ""; progress = 0; command = job.command; stdinEnabled = true; running = true; } }
        property var job: null
        property int progress: 0         // what the long ones say while they work
        property string out: ""
        property string err: ""
        stdinEnabled: true
        onStarted: { write((job.input ? JSON.stringify(job.input) : "") + "\n"); stdinEnabled = false; }
        stdout: SplitParser { onRead: l => { const n = /^\{"progress":(\d+)\}$/.exec(l); if (n) proc.progress = Number(n[1]); else proc.out += l + "\n"; } }
        stderr: StdioCollector { onStreamFinished: proc.err = text.trim() }
        onExited: code => {
            const j = job;
            let r = null; try { r = JSON.parse(out); } catch (e) {}
            if (code === 0 && r) { if (j.then) j.then(r); }
            else if (j.fail) j.fail(err);
            else win.say(err.replace(/^Error: /, "") || qsTr("Could not complete action"), true);
            Qt.callLater(proc.next);
        }
    }
    function reload() {
        run(nakar("desktop", "themes", "list"), r => { themes = r.themes; activeTheme = r.activeTheme; });
        run(nakar("desktop", "gallery", "local"), r => { local = r; ready = true; });
        run(nakar("desktop", "login-face", "show"), r => signing = r);
        gather();
    }
    // The friends: what is already known, and, when the window opens, whether they have something new
    function gather(then) { run(nakar("desktop", "social", "list"), r => { circle = Object.assign(r, r.me ? { space: circle.space, away: circle.away, offline: circle.offline } : {}); if (then) then(); }); }
    function meet() {
        if (meeting || !circle.me) return;
        meeting = true;
        slow.add(nakar("desktop", "social", "look"), r => { meeting = false; circle = r; }, null, () => meeting = false);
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
    function get(p, version) {
        // The first time it brings code, whether it is new or a version of something that did not, it is said before anything else
        const one = version ? p.versions.find(v => v.version === version) : null, asks = !!(one ? one.code : p.code) && !p.haveCode;
        // What was already mine asks nothing: it only comes back
        if (p.friend === "own") {
            busy = p.kind + ":" + p.id;
            slow.add(nakar("desktop", "social", "recover", p.kind, p.id.slice(4)).concat(version ? [String(version)] : []), r => { busy = ""; opened = null; reload(); say(qsTr("“%1” is back").arg(r.name)); }, null, e => { busy = ""; say(e.replace(/^Error: /, ""), true); });
            return;
        }
        const start = p.friend ? () => {
            busy = p.kind + ":" + p.id;
            slow.add(nakar("desktop", "social", "get", p.friend, p.kind, p.id.slice(p.friend.length + 1)).concat(version ? [String(version)] : [], asks ? ["--code"] : []), r => { busy = ""; reload(); say(qsTr("“%1” is now yours").arg(r.name)); }, null, e => { busy = ""; say(e.replace(/^Error: /, ""), true); });
        } : () => {
            busy = p.kind + ":" + p.id;
            run(nakar("desktop", "gallery", "get", p.kind, p.id), r => {
                busy = "";
                published = published.map(x => x.kind === p.kind && x.id === p.id ? Object.assign({}, x, { mine: r.id, newer: false }) : x);
                reload();
                say(qsTr("“%1” is now yours").arg(r.name));
            }, null, e => { busy = ""; say(e.replace(/^Error: /, ""), true); });
        };
        const replaced = qsTr("The version you have will go to the trash, with whatever you changed in it."), trust = p.friend ? qsTr("It can do anything a program can, and nobody has reviewed it. Only get it if you trust %1.").arg(p.friendName)
            : qsTr("It can do anything a program can. It was reviewed before being published, but only get it if you trust who made it.");
        if (asks) ask.confirm(p.here ? qsTr("This version now includes code") : qsTr("This theme includes code"), p.here ? trust + "\n\n" + replaced : trust, start, p.here && !version ? qsTr("Update") : qsTr("Get it")); // untranslated
        else if (version) ask.confirm(qsTr("Go to version %1").arg(version), replaced, start, qsTr("Get it"));
        else if (p.newer) ask.confirm(qsTr("Update “%1”").arg(p.name), replaced, start, qsTr("Update"));
        else start();
    }
    // ── friends ──
    // What listens to the cloud touches this file whenever something changes
    FileView { path: win.circle.me ? (Quickshell.env("XDG_CACHE_HOME") || win.homeDir + "/.cache") + "/nakar/social/news" : ""; watchChanges: true; printErrors: false; onFileChanged: { reload(); settle.restart(); } }
    Timer { id: settle; interval: 400; onTriggered: win.reload() }
    function social(order, then, said) { run(nakar("desktop", "social").concat(order), r => { gather(); if (then) then(r); }, said); }
    function add(whom) { slow.add(nakar("desktop", "social", "join"), r => { gather(); say(qsTr("Done. When %1 accepts, you’ll see what they share").arg(r.name)); }, { whom: whom }); }
    function welcome(f) { social(["welcome", f.id], () => { say(qsTr("You and %1 are now friends").arg(f.name)); meet(); }); }
    function friendMenu(f) {
        const l = f.bond === "friend" ? [{ label: qsTr("Say hello"), icon: "chat", act: "play:greet" }, { label: qsTr("Send a hug"), icon: "heart", act: "play:heart" }, { label: qsTr("Celebrate together"), icon: "star", act: "play:party" },
            { label: qsTr("Have their mascot do a trick"), icon: "play", act: "play:trick" }, { sep: true }, { label: f.auto ? qsTr("Ask me before updating") : qsTr("Automatically update what they share"), icon: "refresh", act: "auto" }, { sep: true }] : [];
        return l.concat([{ label: f.bond === "asks" ? qsTr("Don’t accept") : qsTr("Remove"), icon: "trash", act: "forget" }]);
    }
    function automatic(f) {
        const risky = !f.auto && all.some(p => p.friend === f.id && p.code);
        const go = () => social(["auto", f.id, f.auto ? "off" : "on"].concat(risky ? ["--code"] : []));
        if (risky) ask.confirm(qsTr("Something from %1 includes code").arg(f.name), qsTr("Its new versions will come in without asking, and they can do anything a program can. Turn it on only if you trust %1. If something else starts including code, you’ll be asked first.").arg(f.name), go, qsTr("Turn on")); else go();
    }
    function forget(f) {
        const go = () => social(["remove", f.id]);
        if (f.bond === "friend") ask.confirm(qsTr("Remove %1").arg(f.name), qsTr("You’ll stop seeing what each other shares. What you both already got stays."), go, qsTr("Remove")); else go();
    }
    function lend(p, to, notes) {
        sending = p.name; opened = null; page = "social"; // untranslated
        slow.add(nakar("desktop", "social", "share", p.kind, p.id), r => { sending = ""; gather(() => meet()); say(r.fresh || !p.shared ? qsTr("Your friends can now see “%1”").arg(r.name) : qsTr("“%1” hasn’t changed since last time").arg(r.name)); }, { to: to, notes: notes }, e => { sending = ""; say(e.replace(/^Error: /, ""), true); });
    }
    function unlend(p) { slow.add(nakar("desktop", "social", "unshare", p.kind, p.id), () => { gather(); say(qsTr("Your friends no longer see “%1”").arg(p.name)); }); }
    function person(a) {
        if (a === "enter") enter.begin(); else if (a === "restore") enter.restore();
        else if (a === "add") ask.ask(qsTr("Add a friend"), "", add, qsTr("Continue"), false, true);
        else if (a === "invite") run(nakar("desktop", "social", "invite"), r => { copier.text(r.code); say(qsTr("Copied. Send it to your friend: it works once, for one day")); });
        else if (a === "here") social(["here"], () => { circle = Object.assign({}, circle, { away: false }); meet(); });
        else if (a === "rename") ask.ask(qsTr("Change your name"), circle.me.name, t => social(["rename"], null, { name: t }), qsTr("Save"), false, true);
        else if (a === "pin") ask.ask(qsTr("Your new PIN"), "", t => social(["pin"], () => say(qsTr("PIN changed")), { pin: t }), qsTr("Save"), false, true);
        else if (a === "words") run(nakar("desktop", "social", "words"), r => enter.show(r.words));
        else if (a === "leave") ask.confirm(qsTr("Sign out on this computer"), qsTr("What you got stays. Your friends will be here when you sign in again."), () => social(["leave"]), qsTr("Sign out"));
        else if (a === "erase") ask.confirm(qsTr("Delete your account"), qsTr("Your username, your friends and everything you share are deleted from the cloud, for good. Not even your twelve words bring them back. What your friends already have stays with them."), () => social(["erase"], () => say(qsTr("Your account no longer exists"))), qsTr("Delete"));
        else if (a.startsWith("play:")) slow.add(nakar("desktop", "social", "play", friend.id, a.slice(5)), r => say(qsTr("Sent. %1’s mascot will do it").arg(r.name)));
        else if (a === "auto") automatic(friend); else if (a === "forget") forget(friend);
        else return false;
        return true;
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
        if (p.mine && !p.gallery) {
            l.push({ label: p.shared ? qsTr("Send my changes to my friends") : qsTr("Share with my friends"), icon: "people", act: "lend" });
            if (p.shared) l.push({ label: qsTr("Stop sharing with my friends"), icon: "people", act: "unlend" });
            l.push({ label: qsTr("Share in the gallery"), icon: "share", act: "share" });
        }
        if (p.mine) l.push({ sep: true }, { label: qsTr("Delete"), icon: "trash", act: "remove" });
        return l;
    }
    function giving(p) {
        if (!circle.me) go("social"); // untranslated
        else if (circle.friends.some(f => f.bond === "friend")) give.begin(p);
        else { go("social"); say(qsTr("First, add a friend")); } // untranslated
    }
    function act(a) {
        const p = piece;
        if (a === "import") importFile(); else if (a === "refresh") { look(true); meet(); } else if (a === "createTheme") createTheme();
        else if (a === "createWallpaper") make.begin("wallpaper"); else if (a === "createLock") make.begin("lock");
        else if (person(a) || !p) return;
        else if (a === "widgets") widgets(p); else if (a === "export") exportFile(p); else if (a === "share") share.begin(p); else if (a === "lend") giving(p); else if (a === "unlend") unlend(p); else if (a === "remove") remove(p);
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
    Nacre.Enter { id: enter; app: win; onClosed: win.refocus() }
    Nacre.Give { id: give; app: win; onClosed: win.refocus() }
    Copier { id: copier }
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
    Component.onCompleted: { keys.forceActiveFocus(); Qt.callLater(() => { reload(); look(false); gather(() => meet()); target(Quickshell.env("NAKAR_FILE") || ""); }); }

    // What Settings or another program changes shows here on returning
    onActiveChanged: if (active && ready) reload()
    readonly property bool active: keys.Window.active

    Shortcut { sequence: "Ctrl+Tab"; onActivated: win.go(win.pages[(win.pages.indexOf(win.page) + 1) % win.pages.length]) }
    Shortcut { sequence: "Ctrl+Shift+Tab"; onActivated: win.go(win.pages[(win.pages.indexOf(win.page) + win.pages.length - 1) % win.pages.length]) }
    Shortcut { sequence: "Ctrl+F"; onActivated: face.focusSearch("") }
    Shortcut { sequence: "Ctrl+O"; onActivated: win.importFile() }
    Shortcut { sequences: ["F5", "Ctrl+R"]; onActivated: { win.reload(); win.look(true); win.meet(); } }
    Shortcut { sequences: ["Ctrl+W", "Ctrl+Q"]; onActivated: win.quit() }
}

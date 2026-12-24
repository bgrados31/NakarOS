import QtQuick
import Nakar.Parts
import Quickshell
import Quickshell.Io
import "Menus.js" as Menus

// Everything Files (Collection) can do. Menus, buttons, and keys call actions by name: act("copy"), act("sort:date");
// anything after the colon is the argument. Every write records how to undo it.
Item {
    id: actions
    required property var app
    required property var ask                 // prompts (Ask)
    required property var conflict
    required property var batch
    required property var props
    required property var space
    readonly property var engine: app.engine
    readonly property var undo: app.undo

    property var templates: []
    property string templatesDir: ""
    function loadTemplates() { engine.run(["templates"], r => { templates = r.items || []; templatesDir = r.dir || ""; }); }
    Component.onCompleted: loadTemplates()

    function act(order) {
        if (!order) return;
        const i = order.indexOf(":"), name = i < 0 ? order : order.slice(0, i), arg = i < 0 ? "" : order.slice(i + 1);
        if (!table[name]) return console.warn("orden desconocida: " + order);
        table[name](arg);
        if (!app.busy) app.refocus();
    }
    readonly property var table: ({
        // moverse
        go: p => app.navigate(p), tab: p => app.newTab(p), window: p => openWindow(p),
        back: () => app.back(), forward: () => app.forward(), up: () => app.up(),
        newTab: () => app.newTab(app.dir), reopen: () => app.reopenTab(), newWindow: () => openWindow(app.dir),
        openParent: () => app.openPath(app.sel.paths[0]),
        // selection
        open: () => openChosen(), openWith: () => appsMenu("with"), chooseDefault: () => appsMenu("default"),
        "with": id => openWith(id, app.sel.paths), "default": id => setDefault(id),
        openTab: () => app.sel.entries.filter(e => e.isDir).forEach(e => app.newTab(e.path)), openWindow: () => openWindow(app.sel.paths[0]),
        copy: () => hold("copy"), cut: () => hold("cut"), paste: p => paste(p || app.dir), duplicate: () => make(qsTr("duplicate"), ["duplicate"].concat(app.sel.paths)),
        rename: () => rename(), trash: () => { if (app.sel.count) trash(app.sel.paths); }, compress: () => make(qsTr("compress"), ["compress", app.inVirtual ? Format.parent(app.sel.paths[0]) : app.dir].concat(app.sel.paths)),
        pack: () => Quickshell.execDetached(app.nakar("app", "packages", "--with", ...app.sel.paths)),
        gather: () => gather(app.sel.paths),
        extract: how => extract(app.sel.paths[0], how, ""), shrink: () => shrink(app.sel.paths),
        star: () => { const p = app.sel.paths; star(p, !p.every(x => app.isStarred(x))); },
        copyPath: () => copyText(app.sel.paths.join("\n"), app.sel.count > 1 ? qsTr("Paths copied") : qsTr("Path copied")),
        props: () => { if (app.sel.count > 1) return app.say(qsTr("Select a single item to view its properties")); if (app.sel.one || !app.inVirtual) props.open(app.sel.one || folderEntry()); },
        wallpaper: () => { Quickshell.execDetached(app.nakar("background", app.sel.paths[0])); app.say(qsTr("Wallpaper set")); },
        draw: () => editor.edit(app.sel.paths[0]),
        theme: i => Quickshell.execDetached(Theme.apps.fileActions[i].run.map(x => x === "%f" ? app.sel.paths[0] : x.replace("%t", Theme.override || Theme.folder))),
        all: () => app.sel.all(), invert: () => app.sel.invert(),
        // trash
        restore: () => restore(app.sel.paths), deltrash: () => deleteForever(app.sel.entries), empty: () => empty(),
        // folder
        mkdir: () => create(qsTr("NEW FOLDER"), qsTr("New folder"), n => ["mkdir", app.dir, n]), touch: () => create(qsTr("NEW FILE"), qsTr("New document.txt"), n => ["touch", app.dir, n]),
        template: p => create(qsTr("NEW DOCUMENT"), (templates.find(t => t.path === p) || { name: "" }).name, n => ["fromtemplate", app.dir, p, n]),
        newMenu: () => { loadTemplates(); again(Menus.create(app)); }, refresh: () => { app.listing.reload(); app.drives.refresh(); app.say(qsTr("Updated")); },
        hidden: () => app.setHidden(!app.showHidden), view: v => v ? app.setView(v) : app.nextView(), grouped: () => app.prefs.set("grouped", !app.prefs.get("grouped")),
        details: () => app.prefs.set("details", !app.prefs.get("details")), sort: s => app.setSort(s),
        sortMenu: () => app.look.openSort(), everywhere: () => app.useEverywhere(),
        copyDir: () => copyText(app.dir, qsTr("Folder path copied")), folderProps: () => props.open(folderEntry()), space: p => space.open(p || (app.inVirtual || app.inTrash ? app.homeDir : app.dir)),
        terminal: p => Quickshell.execDetached(app.nakar("terminal", p || (app.inVirtual ? app.homeDir : app.dir))),
        fav: p => mark("add", p), unfav: p => mark("remove", p),
        favHere: () => { if (app.places.isFav(app.dir)) act("unfav:" + app.dir); else if (app.canFav) act("fav:" + app.dir); else app.say(qsTr("Already pinned in the sidebar")); },
        findKind: k => app.listing.findKind = k, findDate: d => app.listing.findDate = d, pickFilter: i => app.picker.filter = +i,
        mount: d => app.drives.mount(d), eject: d => eject(d),
        undo: () => undo.back(), redo: () => undo.forward()
    })
    function run(args) { engine.run(args, r => app.say(r.msg, !r.ok)); }
    function mark(how, p) { engine.run(["bookmark", how, p], r => { app.places.reload(); app.say(r.msg, !r.ok); }); }
    function again(list) { app.menu.openAt(app.menu.lastX, app.menu.lastY, list); }
    function folderEntry() { const e = app.listing.entry(app.places.label(app.dir), app.dir, true, 0, 0); return e; }
    function openWindow(p) { Quickshell.execDetached(app.nakar("app", "files", p)); }
    function copyText(t, say) { app.copyText(t); app.say(say); }
    PhotoEditor { id: editor; app: actions.app; onFinished: (path, saved, text) => { if (text) actions.app.say(text[0] + text.slice(1).toLowerCase(), !saved); } }

    // ── abrir ──
    function openChosen() {
        const s = app.sel.entries, one = app.sel.one;
        if (app.picker.active) return one && one.isDir ? app.navigate(one.path) : app.picker.accept();
        if (app.inTrash) return app.say(qsTr("It's in Trash: restore it to open it"));
        if (one) return app.openEntry(one);
        s.filter(e => e.isDir).forEach(e => app.newTab(e.path));
        openFiles(s.filter(e => !e.isDir && !e.broken).map(e => e.path));
    }
    function openFiles(paths) {
        if (!paths.length) return;
        engine.run(["open"].concat(paths), r => {
            if (r.ok) return;
            const p = r.path || paths[0];
            if (r.noexec) return ask.confirm(qsTr("RUN THIS PROGRAM?"), qsTr("\"%1\" is a program and does not yet have permission to run. Only allow it if you trust its source.").arg(Format.baseName(p)),
                                             () => engine.run(["props", p], q => engine.run(["chmod", p, ((q.mode & 0o777) | 0o100).toString(8)], c => c.ok ? openFiles([p]) : app.say(c.msg, true))), qsTr("ALLOW AND OPEN"));
            app.say(r.msg, true);
        });
    }
    function appsMenu(how) {
        engine.run(["apps", app.sel.paths[0]], r => {
            const list = (r.apps || []).map(a => ({ label: a.name, act: how + ":" + a.id, on: !!a.default }));
            if (!list.length) return app.say(qsTr("No apps available for this file type"), true);
            again(how === "default" ? list : [{ label: qsTr("Change default…"), act: "chooseDefault" }, { sep: true }].concat(list));
        });
    }
    function openWith(id, paths) {
        paths.forEach(p => Quickshell.execDetached(app.nakar("recent", "add", p, "files")));
        run(["openwith", id].concat(paths));
    }
    function setDefault(id) {
        const p = app.sel.paths[0];
        engine.run(["defaultapp", id, p], r => { app.say(r.msg, !r.ok); if (r.ok) openWith(id, [p]); });
    }

    // ── copy, move, and paste ──
    function hold(mode) {
        if (!app.sel.count || app.inTrash) return;
        app.clip.put(mode, app.sel.paths);
        app.say(mode === "cut" ? Format.plural(app.sel.count, qsTr("1 item ready to move"), qsTr("%1 items ready to move")) : Format.plural(app.sel.count, qsTr("item copied"), qsTr("items copied")));
    }
    function paste(dest) {
        if (dest === app.trashDir) return app.say(qsTr("Cannot paste in Trash"), true);
        if (app.isVirtual(dest)) return app.say(qsTr("Cannot paste here: open a folder"), true);
        app.clip.read((mode, paths) => {
            if (mode === "image") return pasteImage(dest);
            if (!paths.length) return app.say(qsTr("Nothing to paste"));
            const cut = mode === "cut";
            transfer(cut ? "move" : "copy", dest, paths, cut ? qsTr("move") : qsTr("copy"), r => { if (cut && r.ok) app.clip.clear(); });
        });
    }
    // an image copied from a web page or screenshot: save as a file
    function pasteImage(dest) { saver.dest = dest; saver.running = true; }
    Process {
        id: saver
        property string dest
        command: ["sh", "-c", 'cd -- "$1" || exit 1; n="Imagen pegada"; f="$n.png"; i=2; while [ -e "$f" ]; do f="$n $i.png"; i=$((i+1)); done; wl-paste -t image/png >".$f.part" && [ -s ".$f.part" ] && mv -n -- ".$f.part" "$f" && printf %s "$PWD/$f" || { rm -f -- ".$f.part"; exit 1; }', "sh", dest] // untranslated
        stdout: StdioCollector {
            onStreamFinished: {
                if (!text) return app.say(qsTr("Could not paste image"), true);
                app.pendingSelect = text;
                app.say(qsTr("Image pasted"));
                undo.note(qsTr("paste image"), qsTr("paste image"), { made: [text] });
            }
        }
    }
    // prompt first for files that already exist at the destination
    function transfer(kind, dest, paths, verb, done) {
        const go = policy => engine.run([kind].concat(policy ? ["--policy=" + JSON.stringify(policy)] : [], [dest], paths), r => {
            app.say(r.msg + (r.ok && dest !== app.dir ? "  →  " + app.places.label(dest) : ""), !r.ok);
            // items arriving in the viewed folder get selected
            const come = (r.made || []).concat((r.pairs || []).map(p => p[0]));
            if (dest === app.dir && come.length && come.length <= 200) app.pendingSelect = come;
            undo.count(verb, { made: r.made, moved: r.pairs, trashed: r.replaced, at: r.at });
            if (done) done(r);
        });
        engine.run(["conflicts", kind, dest].concat(paths), c => {
            const list = c.conflicts || [];
            if (!list.length) return go(null);
            conflict.ask(list, app.places.label(dest), policy => {
                if (!policy) return app.say(qsTr("Cancelled: nothing was changed"));
                if (paths.every(p => policy[p.replace(/\/+$/, "")] === "skip")) return app.say(Format.plural(paths.length, qsTr("item skipped"), qsTr("items skipped")));
                go(policy);
            });
        });
    }

    // ── crear ──
    function create(title, name, args) {
        if (!app.writable) return app.say(qsTr("Cannot create items here"), true);
        ask.ask(title, name, v => engine.run(args(v), r => {
            app.say(r.msg, !r.ok);
            if (r.ok) { app.pendingSelect = r.path; undo.note(qsTr("create"), qsTr("create \"%1\"").arg(Format.baseName(r.path)), { made: [r.path] }); }
        }), qsTr("CREATE"));
    }
    // new folder containing the selection
    function gather(paths) {
        if (!app.writable || !paths.length) return app.say(qsTr("Cannot create items here"), true);
        ask.ask(qsTr("FOLDER FROM SELECTION"), qsTr("New folder"), v => engine.run(["mkdir", app.dir, v], r => {
            if (!r.ok) return app.say(r.msg, true);
            undo.note(qsTr("create"), qsTr("create \"%1\"").arg(Format.baseName(r.path)), { made: [r.path] });
            transfer("move", r.path, paths, qsTr("move"), () => app.pendingSelect = r.path);
        }), qsTr("CREATE"));
    }
    // anything creating new items: select them when they appear
    function make(verb, args) {
        if (app.inTrash || args.length < 2) return;
        engine.run(args, r => made(verb, r));
    }
    function made(verb, r) {
        const list = r.made || (r.ok && r.path ? [r.path] : []);
        app.say(r.msg, !r.ok);
        if (list.length) app.pendingSelect = list;
        undo.note(verb, list.length === 1 ? qsTr("%1 \"%2\"").arg(verb, Format.baseName(list[0])) : qsTr("%1 %2").arg(verb, Format.plural(list.length, qsTr("item"), qsTr("items"))), { made: list });
    }
    function extract(file, how, key) {
        engine.run(["extract", file, how], r => {
            if (!r.locked) return made(qsTr("extract"), r);
            ask.ask(key ? qsTr("WRONG PASSWORD") : qsTr("PASSWORD PROTECTED"), "", v => extract(file, how, v), qsTr("EXTRACT"), true);
        }, null, key ? { NAKAR_KEY: key } : null);
    }
    function shrink(paths) { engine.run(["shrink"].concat(paths), r => { made(qsTr("shrink"), r); if (r.ok && r.saved) app.say(r.msg || qsTr("%1 smaller").arg(Format.human(r.saved))); }); }

    // ── rename ──
    function rename() {
        const s = app.sel.entries, e = s[0];
        if (!s.length || app.inTrash) return;
        if (s.length > 1) return batch.open(s);
        ask.ask(qsTr("RENAME"), e.name, v => {
            if (v === e.name) return;
            engine.run(["rename", e.path, v], r => {
                app.say(r.msg, !r.ok);
                if (!r.ok) return;
                app.pendingSelect = r.path;
                app.renamed(e.path, r.path);
                undo.note(qsTr("rename"), qsTr("rename \"%1\"").arg(e.name), { moved: [[r.path, e.path]] });
            });
        }, qsTr("CHANGE"), false, e.isDir);
    }
    function renameMany(list) {
        engine.run(["renamemany"].concat(list.reduce((a, x) => a.concat(x), [])), r => {
            app.say(r.msg, !r.ok);
            (r.pairs || []).forEach(p => app.renamed(p[1], p[0]));
            undo.count(qsTr("rename", "with count"), { moved: r.pairs });
        });
    }

    // ── trash ──
    // done(r): called after trashing. On a drive without trash, prompt before deleting
    function toTrash(paths, done) {
        engine.run(["trash"].concat(paths), r => {
            done(r);
            const no = r.nosupport || [];
            if (no.length) ask.confirm(qsTr("NO TRASH HERE"), no.length === 1 ? qsTr("This drive has no Trash: \"%1\" cannot be recovered. Delete permanently?").arg(Format.baseName(no[0])) : qsTr("This drive has no Trash: %1 items cannot be recovered. Delete permanently?").arg(no.length),
                                       () => run(["delete"].concat(no)), qsTr("DELETE"));
        });
    }
    function trash(paths, done) {
        if (app.inTrash) return app.say(qsTr("Already in Trash"), true);
        toTrash(paths, r => {
            if (r.ok || !(r.nosupport || []).length) app.say(r.ok ? qsTr("%1  ·  Ctrl+Z to restore").arg(r.msg) : r.msg, !r.ok);
            undo.count(qsTr("trash"), { trashed: r.trashed, at: r.at });
            if (done) done(r);
        });
    }
    function restore(paths) { if (paths.length) engine.run(["restore"].concat(paths), r => { app.say(r.msg, !r.ok); undo.count(qsTr("restore"), { made: r.made }); }); }
    function deleteForever(entries) {
        if (!entries.length) return;
        ask.confirm(qsTr("DELETE PERMANENTLY"), entries.length === 1 ? qsTr("\"%1\" cannot be recovered.").arg(entries[0].name) : qsTr("%1 items cannot be recovered.").arg(entries.length), () => run(["deltrash"].concat(entries.map(e => e.path))), qsTr("DELETE"));
    }
    function empty() { ask.confirm(qsTr("EMPTY TRASH"), qsTr("Everything in Trash will be permanently deleted."), () => run(["empty"]), qsTr("EMPTY")); }

    // ── favorites and drives ──
    function star(paths, on) {
        if (!paths.length) return;
        const rest = app.stars.filter(p => paths.indexOf(p) < 0);
        app.prefs.set("stars", on ? rest.concat(paths) : rest);
        app.say(on ? Format.plural(paths.length, qsTr("1 item starred"), qsTr("%1 items starred")) : Format.plural(paths.length, qsTr("1 item unstarred"), qsTr("%1 items unstarred")));
    }
    // leave the drive first: the window cannot keep it open
    function eject(dev) {
        const d = app.drives.byDev(dev);
        if (!d) return;
        const go = () => {
            const back = d.mounted && (app.dir === d.path || app.dir.startsWith(d.path + "/")) ? app.dir : "";
            if (back) app.navigate(app.homeDir);
            app.drives.eject(dev, r => { app.say(r.msg, !r.ok); if (!r.ok && back) app.navigate(back); });
        };
        if (d.mounted && engine.touches(d.path)) ask.confirm(qsTr("STILL IN USE"), qsTr("Files are being copied or moved on \"%1\". Ejecting now will leave them incomplete.").arg(d.label), go, qsTr("EJECT")); else go();
    }
}

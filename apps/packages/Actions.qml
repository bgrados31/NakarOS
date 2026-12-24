import QtQuick
import Nakar.Parts
import Quickshell

// Everything Packages can do. Menus, buttons, and keys call actions by name: act("extract"), act("sort:date"); anything
// after the colon is the argument for that command.
Item {
    id: actions
    required property var app
    required property var ask
    readonly property var pack: app.pack
    readonly property var work: app.work
    readonly property var make: app.make

    function act(order) {
        if (!order) return;
        const i = order.indexOf(":"), name = i < 0 ? order : order.slice(0, i), arg = i < 0 ? "" : order.slice(i + 1);
        if (!table[name]) return console.warn("orden desconocida: " + order);
        table[name](arg);
        if (!app.asking) app.refocus();
    }
    readonly property var table: ({
        // moverse
        home: () => app.goHome(), up: () => app.up(), back: () => app.back(), go: p => app.navigate(p),
        openPack: () => app.chooser.files(startDir(), p => app.receive(p), { title: qsTr("Open archive"), filters: [{ name: qsTr("Archives"), globs: ["*.zip", "*.7z", "*.rar", "*.tar", "*.tar.*", "*.tgz", "*.txz", "*.iso", "*.001"] }, { name: qsTr("All files"), globs: ["*"] }] }),
        newPack: () => app.chooser.files(startDir(), p => app.makeWith(p), { title: qsTr("What do you want to compress?"), accept: qsTr("Choose"), many: true }),
        newFolderPack: () => app.chooser.folder(startDir(), p => app.makeWith(p), qsTr("Which folder do you want to compress?")),
        // selection
        enter: () => { if (!app.look.enter || !app.look.enter()) act("open"); },
        open: () => { if (app.sel.one) app.openEntry(app.sel.one); else if (!app.sel.count) main(); else extract(app.sel.entries); },
        look: () => app.quick.toggle(), all: () => app.sel.all(), invert: () => app.sel.invert(),
        parentOf: () => { const p = app.sel.paths[0]; app.query = ""; app.navigate(Format.parent(p)); app.pendingSelect = p; app.listing.build(); },
        copy: () => copy(), paste: () => app.clip.read((mode, paths) => { if (!paths.length) return app.say(qsTr("No copied files")); if (app.mode === "open") addPaths(paths, app.dir); else if (app.mode === "make") make.add(paths); else app.receive(paths); }),
        copyName: () => { app.copyText(app.sel.entries.map(e => e.name).join("\n")); app.say(qsTr("Name copied")); },
        // extraer
        extract: () => extract(app.sel.entries), extractAll: () => extract([]),
        extractTo: () => app.chooser.folder(app.target, p => extract(app.sel.entries, p[0]), qsTr("Extract to…")),
        dest: p => app.setDest(p || pack.folder), destPick: () => app.chooser.folder(app.target, p => app.setDest(p[0]), qsTr("Extract to…")),
        rule: r => app.prefs.set("rule", r), toggle: k => app.prefs.set(k, !app.prefs.get(k)),
        test: () => { if (pack.info) work.start("test", ["test", pack.file], () => ({ password: pack.password }), () => work.last = { kind: "test", text: qsTr("Archive is OK: everything can be extracted"), path: "", open: false }); },
        // modify the archive
        add: () => edit(() => app.chooser.files(startDir(), p => addPaths(p, app.dir), { title: qsTr("Add to archive"), accept: qsTr("Add"), many: true })),
        addFolder: () => edit(() => app.chooser.folder(startDir(), p => addPaths(p, app.dir), qsTr("Add a folder"))),
        mkdir: () => edit(() => ask.ask(qsTr("NEW FOLDER"), qsTr("New folder"), v => { const n = make.clean(v), p = at(app.dir, n); if (pack.nodes[p]) return app.say(qsTr("\"%1\" already exists").arg(n), true); app.pendingSelect = p; work.change("mkdir", { mkdir: [pack.inner(p)] }, qsTr("Folder created")); }, qsTr("CREATE"))),
        rename: () => edit(() => { const e = app.sel.one; if (e) ask.ask(qsTr("RENAME"), e.name, v => rename(e, make.clean(v)), qsTr("CHANGE"), false, e.isDir); }),
        remove: () => app.mode === "make" ? make.drop(app.sel.paths) : edit(() => remove(app.sel.entries)),
        password: () => edit(() => ask.ask(pack.info.encrypted ? qsTr("NEW PASSWORD") : qsTr("SET PASSWORD"), "", v => lock(v), qsTr("SET"), true)),
        unlock: () => edit(() => lock("")),
        convert: () => { if (!pack.info) return; make.setup(); app.converting = true; },
        undo: () => work.swap(false), redo: () => work.swap(true),
        // crear
        create: () => create(), makeFolder: () => app.chooser.folder(make.folder || app.homeDir, p => make.folder = p[0], qsTr("Save to…")), makeIn: p => make.folder = p,
        format: f => make.format = f, split: n => make.split = +n, level: n => make.level = +n, option: k => make[k] = !make[k],
        // view options
        view: v => app.setView(v), sort: s => app.setSort(s), details: () => app.prefs.set("details", !app.detailed), refresh: () => { if (app.mode === "open") app.changed(); else if (app.mode === "home") app.listing.reload(); },
        // job and its output
        cancel: () => work.cancel(), done: () => work.last = null, reveal: p => reveal(p || (work.last ? work.last.path : pack.file)), openLast: () => app.openPackage(work.last.path),
        showPack: () => reveal(pack.file), menu: () => app.keyboardMenu()
    })
    function startDir() { return app.mode === "open" ? pack.folder : app.places.xdg.DOWNLOAD; }
    function at(dir, name) { return (dir === "/" ? "" : dir) + "/" + name; }
    // primary button, also Enter with nothing selected
    function main() { if (app.making) create(); else if (app.mode === "open") extract([]); else act("openPack"); }
    function reveal(p) { app.engine.run(["isdir", p, app.homeDir], r => Quickshell.execDetached(r.ok ? app.nakar("app", "files", p) : app.nakar("show", p))); }
    function label(p) { return p === app.homeDir ? qsTr("your home folder") : qsTr("\"%1\"").arg(app.places.label(p)); }

    // ── sacar ──
    function extract(list, to) {
        if (!pack.info) return;
        const dest = to || app.target, file = pack.file, trash = !list.length && app.prefs.get("trashAfter");
        const base = list.length && list.every(e => app.dir === "/" || e.path.startsWith(app.dir + "/")) ? app.dir : "/", many = list.length || pack.info.tops.length;
        work.start("extract", ["extract", file, dest], () => ({ password: pack.password, only: list.map(e => pack.inner(e.path)), base: pack.inner(base),
                                                               smart: app.prefs.get("smart") && many > 1, rule: app.prefs.get("rule"), trash: trash }), r => {
            const lost = (r.skipped || []).length;
            if (trash) app.goHome();
            const where = label(r.path === dest || Format.parent(r.path) !== dest || many > 1 ? r.path : dest);
            const mainText = list.length ? Format.plural(list.length, qsTr("%1 item extracted to %2"), qsTr("%1 items extracted to %2")).arg(where) : qsTr("Extracted to %1").arg(where);
            work.last = { kind: "extract", text: lost ? qsTr("%1  ·  %2").arg(mainText, Format.plural(lost, qsTr("unsafe link skipped"), qsTr("unsafe links skipped"))) : mainText, path: r.path, open: false };
            if (app.prefs.get("openAfter")) reveal(r.path);
        });
    }
    function copy() {
        const list = app.sel.entries;
        if (!list.length) return;
        const put = paths => { app.clip.put("copy", paths); app.say(Format.plural(paths.length, qsTr("item copied"), qsTr("items copied"))); };
        if (app.mode === "open") app.taken.many(list, put); else put(list.map(e => e.path));
    }

    // ── cambiar ──
    function edit(f) {
        if (app.mode !== "open" || !pack.info) return;
        if (!pack.canEdit) return app.say(pack.info.parts.length > 1 ? qsTr("Split archives can't be edited") : qsTr("%1 archives can't be edited: convert to ZIP").arg(pack.info.format.toUpperCase()), true);
        f();
    }
    function addPaths(paths, dest) {
        edit(() => {
            const names = paths.map(p => Format.baseName(p.replace(/\/+$/, ""))), same = names.filter(n => pack.nodes[at(dest, n)]);
            const go = () => { app.pendingSelect = names.map(n => at(dest, n)); work.change("add", { add: paths, into: pack.inner(dest) }, Format.plural(paths.length, qsTr("item added"), qsTr("items added"))); };
            if (!same.length) return go();
            ask.confirm(qsTr("ALREADY IN ARCHIVE"), same.length === 1 ? qsTr("\"%1\" already exists in this archive folder. Replace it?").arg(same[0]) : qsTr("%1 of them already exist in this archive folder. Replace them?").arg(same.length), go, qsTr("REPLACE"));
        });
    }
    function rename(e, name) {
        if (!name || name === e.name) return;
        const to = at(Format.parent(e.path), name);
        if (pack.nodes[to]) return app.say(qsTr("\"%1\" already exists").arg(name), true);
        app.pendingSelect = to;
        work.change("rename", { rename: { [pack.inner(e.path)]: pack.inner(to) } }, qsTr("Renamed"));
    }
    function moveInside(paths, dest) {
        edit(() => {
            const list = paths.filter(p => Format.parent(p) !== dest), taken = list.filter(p => pack.nodes[at(dest, Format.baseName(p))]);
            if (!list.length) return;
            if (taken.length) return app.say(qsTr("\"%1\" already exists in that folder").arg(Format.baseName(taken[0])), true);
            const m = {};
            list.forEach(p => m[pack.inner(p)] = pack.inner(at(dest, Format.baseName(p))));
            work.change("move", { rename: m }, Format.plural(list.length, qsTr("item moved"), qsTr("items moved")));
        });
    }
    function remove(list) {
        if (!list.length) return;
        const go = () => work.change("remove", { delete: list.map(e => pack.inner(e.path)) }, Format.plural(list.length, qsTr("%1 item removed from archive"), qsTr("%1 items removed from archive")));
        if (pack.info.packed > 300 * 1024 * 1024) ask.confirm(qsTr("REMOVE FROM ARCHIVE"), qsTr("This is a large archive and may not be undoable. Files on your disk won't be touched."), go, qsTr("REMOVE")); else go();
    }
    function lock(pw) {
        if (["zip", "7z"].indexOf(pack.info.format) < 0) return app.say(qsTr("Only ZIP and 7Z support passwords: convert it first"), true);
        work.change("password", { newPassword: pw, encryptNames: pw !== "" && pack.info.format === "7z" && app.prefs.get("encryptNames") }, pw ? qsTr("Password set") : qsTr("Password removed"));
    }
    // an inner file opened with another program and saved
    property var waiting: []
    function saveBack(e, path) {
        if (app.asking || work.busy) { if (!waiting.some(w => w[1] === path)) waiting = waiting.concat([[e, path]]); return; }
        waiting = waiting.filter(w => w[1] !== path);
        ask.confirm(qsTr("\"%1\" HAS CHANGED").arg(e.name.toUpperCase()), qsTr("You opened it from the archive and saved changes. Update it inside the archive too?"),
                    () => work.change("save", { add: [path], into: pack.inner(Format.parent(e.path)) }, qsTr("Saved to archive")), qsTr("SAVE"));
    }
    Timer { interval: 500; repeat: true; running: actions.waiting.length > 0; onTriggered: if (!actions.app.asking && !actions.work.busy) actions.saveBack(...actions.waiting[0]) }

    // ── crear ──
    function create() {
        if (!make.ready || work.busy) return;
        make.remember();
        if (app.converting) return convert();
        const jobs = make.several ? make.items.map(e => ({ paths: [e.path], file: make.folder + "/" + (e.isDir ? e.name : Format.archiveStem(e.name)) + "." + make.format })) : [{ paths: make.items.map(e => e.path), file: make.file }];
        const pw = make.canPassword ? make.password : "", opts = make.options(), all = make.items.map(e => e.path), originals = make.trashAfter, before = make.total ? make.total.size : 0;
        let size = 0, first = "";
        const next = (i, file, more) => {
            if (i === jobs.length) {
                if (originals) app.engine.run(["trash"].concat(all), r => { if (r.ok) make.clear(); else app.say(r.msg, true); });
                const less = before > size && before > 0 ? Math.round(100 * (1 - size / before)) : 0;
                const sz = Format.human(size);
                const text = jobs.length > 1
                    ? (less >= 2 ? qsTr("%1 archives created  ·  %2, %3% smaller").arg(jobs.length).arg(sz).arg(less) : qsTr("%1 archives created  ·  %2").arg(jobs.length).arg(sz))
                    : (less >= 2 ? qsTr("\"%1\" created  ·  %2, %3% smaller").arg(Format.baseName(first), sz, String(less)) : qsTr("\"%1\" created  ·  %2").arg(Format.baseName(first), sz));
                work.last = { kind: "make", text: text, path: first, open: jobs.length === 1 };
                return;
            }
            const to = file || jobs[i].file;
            work.start("make", ["create", to], Object.assign({ paths: jobs[i].paths, password: pw }, opts, more || {}), r => { size += r.size; first = first || r.path; next(i + 1); },
                       r => r.code === "exists" && taken(to, make.format, jobs.length > 1, (name, over) => next(i, name, over ? { overwrite: true } : {})));
        };
        next(0);
    }
    // name already exists: rename, replace, or skip. `quiet` picks a new name without asking
    function taken(file, format, quiet, go) {
        const other = () => {
            const base = file.slice(0, -(format.length + 1)).replace(/ \((\d+)\)$/, ""), n = +((file.slice(0, -(format.length + 1)).match(/ \((\d+)\)$/) || [0, 1])[1]) + 1;
            go(base + " (" + n + ")." + format, false);
        };
        if (quiet || / \(\d+\)$/.test(file.slice(0, -(format.length + 1)))) { Qt.callLater(other); return true; }
        app.clash.ask(file, a => { if (a && a.rule !== "skip") Qt.callLater(() => a.rule === "replace" ? go(file, true) : other()); }, true);
        return true;
    }
    function convert() {
        const file = pack.file, pw = make.canPassword ? make.password : "", format = make.format, opts = Object.assign({ newPassword: pw }, make.options());
        if (make.file === file && pack.canEdit) return work.change("convert", Object.assign({ target: file }, opts), qsTr("Archive saved"), () => app.converting = false);
        const trash = make.trashAfter;
        const go = (to, over) => work.start("convert", ["change", file], () => Object.assign({ password: pack.password, target: to, overwrite: !!over }, opts), r => {
            const next = r.path;
            if (trash) app.engine.run(["trash", file], t => { if (!t.ok) app.say(t.msg, true); });
            app.openPackage(next);
            pack.password = pw;
            work.last = { kind: "convert", text: qsTr("\"%1\" created  ·  %2").arg(Format.baseName(next), Format.human(r.size)), path: next, open: false };
        }, r => r.code === "exists" && taken(to, format, false, go));
        go(make.file);
    }
}

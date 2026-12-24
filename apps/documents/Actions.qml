import QtQuick
import Nakar.Parts
import Quickshell

// Everything Documents can do. Menus, buttons, and keys call actions by name: act("print"), act("fit:width"); anything
// after the colon is the argument for that command.
Item {
    id: actions
    required property var app
    required property var ask
    readonly property var doc: app.doc
    readonly property var paper: app.paper

    function act(order) {
        if (!order) return;
        const i = order.indexOf(":"), name = i < 0 ? order : order.slice(0, i), arg = i < 0 ? "" : order.slice(i + 1);
        if (!table[name]) return console.warn("orden desconocida: " + order);
        table[name](arg);
        if (!app.asking && !(app.draw && app.draw.writing) && ["find", "replace"].indexOf(name) < 0) app.refocus();
    }
    readonly property var kinds: [{ name: qsTr("Documents"), globs: ["*.pdf", "*.docx", "*.doc", "*.odt", "*.rtf", "*.xlsx", "*.xls", "*.ods", "*.csv", "*.pptx", "*.ppt", "*.odp", "*.txt", "*.md"] }, { name: qsTr("All files"), globs: ["*"] }]
    readonly property var pdfs: [{ name: "PDF", globs: ["*.pdf"] }]
    readonly property var pageable: [{ name: qsTr("PDFs and images"), globs: ["*.pdf", "*.png", "*.jpg", "*.jpeg", "*.webp"] }]
    readonly property string folder: doc.file ? Format.dirName(doc.file) : app.places.xdg.DOCUMENTS || app.homeDir
    readonly property var pages: app.arranging || (app.side === "pages" && app.pageList && app.pageList.sel.length) ? app.pageList.sel : paper ? [paper.page] : []

    readonly property var table: ({
        // start page
        home: () => app.goHome(), pick: () => app.chooser.files(folder, p => app.openFile(p[0]), { title: qsTr("Open document"), filters: kinds }),
        newText: () => app.newText(), tab: t => { app.query = ""; app.tab = t; }, view: v => app.setView(v), size: z => app.setZoom(+z),
        open: () => { const e = app.sel.one; if (e) app.openEntry(e); }, look: () => app.quick.toggle(), all: () => app.mode === "home" ? app.sel.all() : app.sheeted ? app.table.all() : app.arranging ? app.pageList.all() : app.paged ? paper.selectPage(paper.page) : 0,
        join: () => { const p = app.sel.paths.filter(x => /\.pdf$/i.test(x)); if (p.length > 1) join(p); else app.chooser.files(folder, l => join(l), { title: qsTr("What do you want to merge into one PDF?"), accept: qsTr("Merge"), many: true, filters: pageable }); },
        star: () => { const p = targets(), on = !p.every(x => app.isStarred(x)); app.star(p, on); app.say(on ? qsTr("Added to favorites") : qsTr("Removed from favorites")); },
        forget: () => { const all = Object.assign({}, app.prefs.get("places")); app.sel.paths.forEach(p => delete all[p]); app.prefs.set("places", all); app.listing.build(); },
        trash: () => { const p = app.sel.paths.slice(); if (!p.length) return; app.engine.run(["trash"].concat(p), r => { app.say(r.ok ? Format.plural(p.length, qsTr("%1 document moved to Trash"), qsTr("%1 documents moved to Trash")) : r.msg, !r.ok); app.listing.all = app.listing.all.filter(e => p.indexOf(e.path) < 0 || !r.ok); app.listing.build(); }); },
        rename: () => { const e = app.sel.one; if (e) ask.ask(qsTr("RENAME"), e.name, v => app.engine.run(["rename", e.path, v], r => { if (!r.ok) app.say(r.msg, true); }), qsTr("CHANGE")); },
        copyFile: () => { const p = targets(); app.copyPaths(p); app.say(p.length > 1 ? qsTr("%1 files copied").arg(p.length) : qsTr("File copied")); },
        reveal: () => { const p = targets()[0]; if (p) Quickshell.execDetached(app.nakar("show", p)); },
        other: () => { const p = targets()[0]; if (p) Quickshell.execDetached([app.homeDir ? "xdg-open" : "", p]); },
        office: () => app.guard(() => Quickshell.execDetached(["soffice", doc.file])),
        // guardar
        save: () => save(), saveAs: () => saveAs(), saveCopy: () => saveAs(true),
        undo: () => app.texted ? app.writer.undo() : doc.undo(), redo: () => app.texted ? app.writer.redo() : doc.redo(),
        reload: () => app.guard(() => doc.load(() => app.say(qsTr("Reloaded")))),
        print: () => { if (app.mode !== "open" || app.fresh) return; app.say(qsTr("Opening print dialog…")); doc.ask("print", {}, r => { if (!r.ok && r.code !== "cancelled") app.say(r.error || qsTr("Could not print"), true); }); },
        info: () => info(),
        protect: () => ask.ask(qsTr("SET PASSWORD"), "", a => ask.ask(qsTr("TYPE IT AGAIN"), "", b => a === b ? derive("protect", qsTr(" protected"), { password: a }, qsTr("Password-protected copy saved")) : app.say(qsTr("Passwords don't match: try again"), true), qsTr("PROTECT"), true), qsTr("CONTINUE"), true),
        unprotect: () => derive("unprotect", qsTr(" unlocked"), {}, qsTr("Unlocked copy saved")),
        light: () => derive("light", qsTr(" compressed"), {}, r => r.after < r.before ? qsTr("Was %1, now %2").arg(Format.human(r.before), Format.human(r.after)) : qsTr("Already as small as it can get")),
        images: () => app.chooser.folder(folder, p => { app.say(qsTr("Saving pages as images…")); doc.ask("images", { pages: app.arranging && pages.length ? pages : all(), dir: p[0], dpi: 200, format: "png" }, r => finish(r, r.ok ? Format.plural((r.files || []).length, qsTr("image saved"), qsTr("images saved")) : "")); }, qsTr("Where should the images be saved?")),
        // navigation and view
        first: () => paper.goTo(0, 0), last: () => paper.goTo(doc.pages - 1, 0), next: () => paper.turnPage(1), prev: () => paper.turnPage(-1),
        goto: n => { if (n) return paper.goTo(+n - 1, 0, true); ask.ask(qsTr("GO TO PAGE"), String(paper.page + 1), v => { const p = parseInt(v); if (p >= 1 && p <= doc.pages) paper.goTo(p - 1, 0, true); else app.say(qsTr("This document has pages 1 to %1").arg(doc.pages), true); }, qsTr("GO"), false, true); },
        zoomIn: () => zoom(1), zoomOut: () => zoom(-1), zoom: z => app.paged ? paper.zoomTo(+z / 100 * 96 / 72) : app.texted ? app.prefs.set("letter", 15) : app.table.setZoom(1),
        fit: f => paper.setFit(f), pairs: () => { paper.note(paper.headroom); paper.pairs = !paper.pairs; }, cover: () => { paper.note(paper.headroom); paper.cover = !paper.cover; },
        night: () => app.prefs.set("night", !app.night), side: s => app.prefs.set("side", app.side === s ? "" : s), full: () => app.toggleFull(), show: () => app.startShow(), hide: () => app.stopShow(),
        find: () => app.focusSearch(app.paged && paper.hasSel ? paper.selText().slice(0, 80) : ""), hit: d => app.nextHit(+d),
        // anotar
        annotate: () => app.toggleMarking(), tool: n => { if (!app.marking) { if (!doc.canEdit) return doc.change([]); app.marking = true; } if (paper.hasSel && ["mark", "under", "strike"].indexOf(n) >= 0) return app.draw.mark(n); app.tool.name = app.tool.name === n ? "" : n; paper.held = null; if (n === "sign" && app.tool.name && !app.prefs.get("sign")) app.sign(); },
        color: c => { if (paper.held && !app.tool.name) doc.change([{ op: "edit", id: paper.held, color: c }]); else app.tool.setColor(c); },
        width: w => app.tool.setWidth(+w), letter: s => app.prefs.set("textSize", +s), newSign: () => app.sign(),
        mark: n => app.draw.mark(n), noteHere: () => noteOnText(), edit: () => app.draw.edit(paper.heldNote),
        remove: () => { if (app.mode === "home") act("trash"); else if (app.arranging) act("pDelete"); else if (app.paged && paper.held) { const id = paper.held; paper.held = null; doc.change([{ op: "delete", id: id }]); } },
        copy: () => copy(), noteAt: s => { const p = s.split(","); app.marking = true; app.tool.name = "note"; app.draw.put({ page: +p[0], x: +p[1], y: +p[2] }); }, search: () => { const t = paper.selText().replace(/\s+/g, " ").slice(0, 200); if (t) Quickshell.execDetached(["xdg-open", "https://duckduckgo.com/?q=" + encodeURIComponent(t)]); },
        link: u => { const l = JSON.parse(u); if (l.url) { app.copyText(l.url); app.say(qsTr("Link copied")); } },
        flat: () => { if (doc.notes.length) derive("flatten", qsTr(" flattened"), {}, qsTr("Copy saved: annotations are now permanent")); },
        // reorder pages
        arrange: () => app.toggleArranging(),
        pTurn: d => page("rotate", { deg: +d }), pDelete: () => { const p = pages.slice(); if (p.length >= doc.pages) return app.say(qsTr("At least one page must remain"), true); page("remove", {}, () => { app.pageList.sel = []; app.say(Format.plural(p.length, qsTr("%1 page removed  ·  Ctrl+Z to undo"), qsTr("%1 pages removed  ·  Ctrl+Z to undo"))); }); },
        pDouble: () => page("duplicate"), pBlank: () => { const at = pages.length ? Math.max(...pages) + 1 : doc.pages; doc.change([{ op: "white", at: at }], r => { if (r.ok) app.pageList.sel = [at]; }); },
        pMove: to => { const p = pages.slice().sort((a, b) => a - b); if (p.length) doc.change([{ op: "sort", pages: p, to: +to }], r => { if (!r.ok) return; const at = +to - p.filter(x => x < +to).length; app.pageList.sel = p.map((x, i) => at + i); }); },
        pInsert: () => app.chooser.files(folder, l => insert(l, pages.length ? Math.max(...pages) + 1 : doc.pages), { title: qsTr("Insert pages from…"), accept: qsTr("Add"), many: true, filters: pageable }),
        pExtract: () => { const p = pages.slice().sort((a, b) => a - b); app.chooser.save(folder, named(p.length === 1 ? qsTr(" · page %1").arg(p[0] + 1) : qsTr(" · %1 pages").arg(p.length)), to => doc.ask("extract", { pages: p, to: to }, r => finish(r, qsTr("Saved: %1").arg(Format.baseName(to)), to)), { title: qsTr("Extract pages to a new PDF"), filters: pdfs }); },
        // sheets and text
        sheet: i => app.table.show(+i), formulas: () => app.table.formulas = !app.table.formulas,
        wrap: () => app.prefs.set("wrap", !app.prefs.get("wrap")), preview: () => app.writer.preview = !app.writer.preview, replace: () => { app.writer.replacing = !app.writer.replacing; if (app.writer.replacing) app.focusSearch(""); },
        text: what => app.editText(what),
        option: i => { const cb = app.optionCb; app.optionCb = null; if (cb) cb(app.options[+i]); }
    })

    function targets() { return app.mode === "home" ? app.sel.paths : doc.file ? [doc.file] : []; }
    function all() { return Array.from({ length: doc.pages }, (_, i) => i); }
    function named(extra) { return Format.stem(doc.file) + extra + ".pdf"; }
    function zoom(d) { if (app.mode === "home") app.setZoom(app.zoom + d * 0.1); else if (app.paged) paper.zoomBy(d); else if (app.texted) app.prefs.set("letter", Math.max(9, Math.min(40, app.prefs.get("letter") + d))); else if (app.sheeted) app.table.setZoom(app.table.mag + d * 0.1); }
    function page(op, more, cb) { const p = pages.slice().sort((a, b) => a - b); if (p.length) doc.change([Object.assign({ op: op, pages: p }, more || {})], r => { if (r.ok && cb) cb(); }); }

    function copy() {
        if (app.mode === "home") return act("copyFile");
        if (app.sheeted) return app.table.copy();
        if (!app.paged) return;
        if (paper.heldNote && paper.heldNote.text) { app.copyText(paper.heldNote.text); return app.say(qsTr("Note text copied")); }
        const t = paper.selText();
        if (!t) return app.say(qsTr("Select the text you want to copy first"));
        if (doc.info.canCopy === false) return app.say(qsTr("This document restricts copying text"), true);
        app.copyText(t); app.say(qsTr("Copied"));
    }
    function noteOnText() {
        const g = paper.selBoxes()[0]; if (!g) return;
        const last = g.boxes[g.boxes.length - 1];
        app.draw.mark("mark"); app.marking = true; app.tool.name = "note";
        app.draw.put({ page: g.page, x: Math.min(0.96, last[0] + last[2]), y: last[1] });
    }

    // ── guardar ─────────────────────────────────────────────────────────────
    function save(cb) {
        app.draw && app.draw.close();
        if (app.fresh) return saveAs(false, cb);
        if (!app.dirty) { if (cb) cb(true); return; }
        const done = r => {
            if (r.ok) { app.mine = false; app.place_done(); if (app.texted) app.writer.saved(); app.say(qsTr("Saved")); if (cb) cb(true); return; }
            if (cb) cb(false);
            if (r.code === "changed") return ask.confirm(qsTr("CHANGED ON DISK"), qsTr("Another app saved \"%1\" since you opened it. If you continue, your version is kept and the other goes to Trash.").arg(doc.name), () => { app.mine = true; save(cb); }, qsTr("SAVE MINE"));
            if (r.code === "perm") return ask.confirm(qsTr("CANNOT WRITE THERE"), qsTr("This file is read-only. You can save a copy elsewhere."), () => saveAs(false, cb), qsTr("SAVE AS…"));
            app.say(r.error || qsTr("Couldn't save"), true);
        };
        if (doc.info && doc.info.signed && app.unsign !== doc.file)
            return ask.confirm(qsTr("DIGITALLY SIGNED"), qsTr("\"%1\" is digitally signed. Saving edits will invalidate the signature. You can save changes to a copy instead.").arg(doc.name), () => { app.unsign = doc.file; save(cb); }, qsTr("SAVE ANYWAY"));
        const o = app.mine ? { force: true } : {};
        if (app.texted) writeText(Object.assign({ text: app.writer.text }, o), done); else doc.save(o, done);
    }
    function writeText(o, cb) { doc.saving = true; doc.ask("saveText", o, r => { doc.saving = false; cb(r); }); }
    function saveAs(copy, cb) {
        const plain = app.texted, first = plain ? (app.writer.text.trim().split("\n")[0] || "").replace(/[#*_\/\\:]/g, "").trim().slice(0, 50) : "";
        const name = app.fresh ? (first || qsTr("Text")) + ".txt" : copy ? qsTr("%1 (copy).%2").arg(Format.stem(doc.file), plain ? Format.ext(doc.file) : "pdf") : Format.stem(doc.file) + "." + (plain ? Format.ext(doc.file) : "pdf");
        app.chooser.save(folder, name, to => {
            if (plain && !Format.ext(to)) to += ".txt";
            const done = r => {
                if (!r.ok) { app.say(r.error || qsTr("Couldn't save"), true); if (cb) cb(false); return; }
                app.say(qsTr("Saved: %1").arg(Format.baseName(to)));
                if (plain && !copy) { app.writer.saved(); if (!cb) app.openFile(to); }
                if (cb) cb(true);
            };
            if (plain) writeText({ text: app.writer.text, to: to, force: true }, done); else doc.save(copy ? { toCopy: to } : { to: to, force: true }, done);
        }, { title: copy ? qsTr("Save a copy") : qsTr("Save as"), filters: plain ? [{ name: qsTr("Text files"), globs: ["*.txt", "*.md", "*"] }] : pdfs });
    }
    // another version of the document in a new file
    function derive(what, extra, more, said) {
        app.chooser.save(folder, named(extra), to => { app.say(qsTr("One moment…")); doc.ask(what, Object.assign({ to: to }, more), r => finish(r, typeof said === "function" ? r.ok && said(r) : said, to)); }, { title: qsTr("Save new PDF"), filters: pdfs });
    }
    function finish(r, said, to) { app.say(r.ok ? said : r.error || qsTr("Operation failed"), !r.ok); if (r.ok && to) app.quickDone(to); }
    function insert(files, at) {
        const l = files.filter(p => /\.(pdf|png|jpe?g|webp|bmp|tiff?)$/i.test(p));
        if (!l.length) return app.say(qsTr("Only PDFs and images can be added"), true);
        // in reverse, so they keep their order when inserted at the same spot
        doc.change(l.slice().reverse().map(p => ({ op: "insert", path: p, at: at })), r => { if (r.ok) app.say(qsTr("Pages inserted")); });
    }
    function join(files) {
        if (files.length < 2) return app.say(qsTr("Choose two or more files to merge"), true);
        app.chooser.save(Format.dirName(files[0]), qsTr("%1 and %2 more.pdf").arg(Format.stem(files[0])).arg(files.length - 1), to => {
            app.say(qsTr("Merging %1 files…").arg(files.length));
            app.worker.run(["join"], { files: files, to: to }, r => { if (r.ok) app.openFile(to); else app.say(r.error || qsTr("Could not merge files"), true); });
        }, { title: qsTr("Save merged PDF"), accept: qsTr("Merge"), filters: pdfs });
    }
    function info() {
        const i = doc.info; if (!i) return;
        const z = i.sizes && i.sizes[0], mm = v => Math.round(v / 72 * 25.4), paperName = z ? ((a, b) => { const f = { "210×297": "A4", "148×210": "A5", "297×420": "A3", "216×279": qsTr("Letter"), "216×356": qsTr("Legal") }; return f[a + "×" + b] || f[b + "×" + a + ""] || qsTr("%1 × %2 mm").arg(a).arg(b); })(mm(z[0]), mm(z[1])) : "";
        const rows = [i.title && [qsTr("Title"), i.title], i.author && [qsTr("Author"), i.author], [qsTr("Location"), Format.pretty(folder, app.homeDir)], i.size && [qsTr("Size"), Format.human(i.size)], i.pages && [qsTr("Pages"), paperName ? qsTr("%1  ·  %2").arg(i.pages).arg(paperName) : String(i.pages)],
            i.created && [qsTr("Created"), Format.date(i.created)], i.modified && [qsTr("Modified"), Format.date(i.modified)], i.producer && [qsTr("Created with"), i.producer], i.encrypted && [qsTr("Password"), qsTr("Yes")], i.encoding && [qsTr("Encoding"), i.encoding.toUpperCase()]].filter(r => r);
        ask.confirm(doc.name, rows.map(r => r[0] + ":  " + r[1]).join("\n"), null, qsTr("GOT IT"));
    }
}

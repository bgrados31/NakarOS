    IpcHandler {
        target: "qa"
        function act(o: string): void { win.actions.act(o); }
        function open(p: string): void { win.openFile(p); }
        function sel(names: string): void { const a = names ? names.split("|").map(n => (win.sel.flat.find(x => x.name === n) || { path: n }).path) : []; win.sel.set(a); win.sel.focusPath = a[0] || ""; win.sel.anchor = win.sel.focusPath; }
        function write(t: string): void { ask.field.text = t; ask.yes(); }
        function respond(a: string): void { (unsaved.shown ? unsaved : change).chosen(a); }
        function ver(js: string): string { return String(eval(js)); }
        function names(): string { return win.sel.flat.map(e => e.name).join("|"); }
        function rect(n: string): string { const e = win.sel.flat.find(x => x.name === n); if (!e) return ""; const r = win.page.rectOf(e), p = win.page.view.contentItem.mapToItem(null, r.x, r.y); return [p.x, p.y, r.width, r.height].map(Math.round).join(" "); }
        // the point on the window where a point on a page (0…1) falls
        function dot(page: int, x: string, y: string): string { const r = win.paper.rectOf(page), p = win.paper.view.contentItem.mapToItem(null, r.x + x * r.width, r.y + y * r.height); return Math.round(p.x) + " " + Math.round(p.y); }
        function st(): string {
            const p = win.paper, t = win.table, w = win.writer;
            return JSON.stringify({ mode: win.mode, family: doc.sort, file: doc.name, ready: win.mode === "home" ? listing.ready : !doc.loading, bad: doc.trouble ? doc.trouble.code || "?" : "", pages: doc.pages, page: p.page + 1, setting: p.fit, zoom: p.percent, two: p.pairs, night: win.night, side: win.side,
                sel: p.hasSel ? p.selText().slice(0, 60) : "", notes: doc.notes.map(n => n.type).join(","), fields: doc.fields.length, values: doc.fields.map(f => String(f.value)).join("|"), mark: !!p.held, dirty: win.dirty, undo: doc.undoable, redo: doc.redoable,
                searches: doc.query || w.query, hits: doc.query ? doc.hits.length : w.hits.length, hit: doc.query ? doc.hit : w.hit, annotate: win.marking, tool: tool.name, sort: win.arranging, chosen: win.pageList ? win.pageList.sel.join(",") : "", complete: win.full, presents: win.showing, diapo: win.showPage,
                sheet: win.sheeted ? [t.sheet, t.place, t.textOf(t.cur), t.statText].join("~") : "", text: win.texted ? [w.words, w.row, w.col].join(",") : "", total: listing.total, groups: win.page.groups.map(g => g.title + ":" + g.count).join(","), reading: listing.reading.map(e => e.name).join("|"), selection: win.sel.entries.map(e => e.name).join("|"), pest: win.tab,
                notice: toast.text, question: ask.shown ? ask.title : unsaved.shown ? "save?" : change.shown ? "change?" : pad.shown ? "signature" : "", menu: menu.visible ? menu.entries.filter(e => !e.sep).map(e => e.label).join("|") : "", preview: win.quick.shown ? win.quick.entry.name : "", done: Format.baseName(win.made) });
        }
    }

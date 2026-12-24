    IpcHandler {
        target: "qa"
        function cd(p: string): void { win.navigate(p); }
        function sel(names: string): void { const a = names ? names.split("|").map(n => { const e = win.sel.flat.find(x => x.name === n || x.path === n); return e ? e.path : n; }) : []; win.sel.set(a); win.sel.focusPath = a[0] || ""; win.sel.anchor = win.sel.focusPath; }
        function act(o: string): void { win.actions.act(o); }
        function search(q: string): void { win.query = q; }
        function write(t: string): void { ask.field.text = t; ask.yes(); }
        function path(t: string): void { win.openPath(t); }
        function lower(y: real): void { win.page.scrollTo(y); }
        function rect(n: string): string { const e = win.sel.flat.find(x => x.name === n); if (!e) return ""; const r = win.page.rectOf(e), p = win.page.view.contentItem.mapToItem(null, r.x, r.y); return [p.x, p.y, r.width, r.height].map(Math.round).join(" "); }
        function names(): string { return win.sel.flat.map(e => e.name).join("|"); }
        function menuDe(what: string): void { menu.openAt(100, 100, what === "folder" ? win.folderMenu() : win.itemMenu()); }
        function drop(paths: string, destination: string, action: int, supports: int, own: bool, web: bool): int {
            drops.dragging = own ? ["x"] : [];
            const r = drops.drop(paths.split("|").map(p => p.indexOf("://") > 0 ? p : Format.url(p)), destination, action, supports, web);
            drops.dragging = [];
            return r;
        }
        function fits(paths: string, destination: string): bool { return drops.can(paths.split("|").map(p => Format.url(p)), destination); }
        function permission(bit: int): void { props.flip(bit); }
        function option(act: string): void { (conflict.shown ? conflict : space).chosen(act); }
        function spaceMode(m: string): void { space.mode = m; space.count(); }
        function accept(): void { picker.accept(); }
        function rest(): void { conflict.rest = true; }
        function name(mode: string, text: string): void { batch.mode = mode; batch.fields[mode].text = text; }
        function cancelCopy(): void { if (engine.transfers.length) engine.cancel(engine.transfers[0].key); }
        function closeTab(i: int): void { win.closeTab(i); }
        function redoMs(): int { const t = Date.now(); listing.build(); return Date.now() - t; }
        function recent(i: int, right: bool): void { const e = win.look.side.item.recents.shown[i]; if (right) win.openPath(e.path); else win.actions.openFiles([e.path]); }
        function st(): string {
            const entry = win.nacre ? win.look.sheet : win.look.side ? win.look.side.item : null, rec = win.nacre ? null : entry ? entry.recents : null;
            const q = win.quick.shown ? win.quick.entry.name + "|" + (win.quick.peek ? win.quick.peek.kind || "no" : "") : "";
            return JSON.stringify({ dir: win.dir.replace(win.homeDir, "~"), n: listing.total, ready: listing.ready, groups: win.page.groups.map(g => g.title + ":" + g.count).join(","), sel: win.sel.entries.map(e => e.name).join("|"),
                notice: toast.text, question: ask.shown ? ask.title : "", collision: conflict.shown ? conflict.c.name : "", menu: menu.visible ? menu.entries.filter(e => !e.sep).map(e => e.label).join("|") : "",
                entry: entry ? entry.d.heading + "|" + entry.d.title : "", recent: rec && rec.visible ? rec.shown.map(e => Format.baseName(e.path)).join("|") : "-",
                disks: drives.list.map(d => d.label).join("|"), empty: listing.total === 0 ? win.emptyText[0] : "", order: win.sort, list: win.listView, preview_: win.viewMode, searches: win.query, cols: ["size", "date", "type"].filter(k => (win.page.cols || win.look.files.cols)[k]).join(","),
                tabs: win.tabItems.map(t => t.label).join("|"), which: win.cur, preview: q, can: win.writable, y: Math.round(win.page.view.contentY), cards: win.page.cardW + "x" + win.page.cardH, columns: win.page.columns,
                props: props.shown ? props.entry.name + "|" + props.octal + "|" + props.can + "|" + props.folderSize : "", undo: undo.verb, redo: undo.nextVerb, state: win.statusText, searching: listing.searching,
                space: space.shown ? space.mode + "|" + space.rows.length + "|" + space.marks.length : "", several: batch.shown ? batch.plan.map(o => o.name).join("|") + (batch.clashes ? "|CHOCAN" : "") : "", minis: Object.keys(listing.thumbs).filter(p => listing.thumbs[p]).length,
                transfers: engine.transfers.length, carried: engine.transfers.length ? Math.round(100 * engine.transfers[0].p / Math.max(1, engine.transfers[0].t)) : -1, trash: win.sel.flat.map(e => e.trash ? e.meta : "").join("|") });
        }
    }

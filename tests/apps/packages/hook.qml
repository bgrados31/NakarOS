    IpcHandler {
        target: "qa"
        function sel(names: string): void { const a = names ? names.split("|").map(n => { const e = win.sel.flat.find(x => x.name === n || x.path === n); return e ? e.path : n; }) : []; win.sel.set(a); win.sel.focusPath = a[0] || ""; win.sel.anchor = win.sel.focusPath; }
        function act(o: string): void { win.actions.act(o); }
        function search(q: string): void { win.query = q; }
        function enter(p: string): void { win.navigate(p); }
        function write(t: string): void { ask.field.text = t; ask.yes(); }
        function respond(a: string, rest: bool): void { clash.rest = rest; clash.chosen(a); }
        function closeQuestion(): void { ask.close(); clash.close(); }
        function receive(paths: string): void { win.receive(paths.split("|")); }
        function drop(paths: string, destination: string): void { drops.drop(paths.split("|").map(p => Format.url(p)), destination); }
        function fits(paths: string, destination: string): bool { return drops.can(paths.split("|").map(p => Format.url(p)), destination); }
        function relocate(inside: string, destination: string): void { actions.moveInside(inside.split("|"), destination); }
        function take(e: string): void { taken.many([win.pack.nodes[e]], p => win.say(p.join("|"))); }
        function puts(k: string, v: string): void { const old = make[k]; make[k] = typeof old === "number" ? +v : typeof old === "boolean" ? v === "true" : v; }
        function setting(k: string, v: string): void { prefs.set(k, v === "true" ? true : v === "false" ? false : v); }
        function rect(n: string): string { const e = win.sel.flat.find(x => x.name === n); if (!e) return ""; const r = win.page.rectOf(e), p = win.page.view.contentItem.mapToItem(null, r.x, r.y); return [p.x, p.y, r.width, r.height].map(Math.round).join(" "); }
        function names(): string { return win.sel.flat.map(e => e.name).join("|"); }
        function st(): string {
            const i = pack.info;
            return JSON.stringify({ mode: win.mode, convert: win.converting, file: pack.file.replace(win.homeDir, "~"), dir: win.dir, n: listing.total, ready: listing.ready && !pack.loading, groups: win.page.groups.map(g => g.title + ":" + g.count).join(","),
                sel: win.sel.entries.map(e => e.name).join("|"), notice: toast.text, question: ask.shown ? ask.title : "", collision: clash.shown ? Format.baseName(clash.path) : "", menu: menu.visible ? menu.entries.filter(e => !e.sep).map(e => e.label).join("|") : "",
                info: i ? [i.format, i.files, i.folders, i.encrypted, i.parts.length, i.canEdit].join("|") : "", bad: pack.errorCode, job: work.job ? work.job.kind : "", done: work.last ? work.last.text : "", path: work.last ? work.last.path.replace(win.homeDir, "~") : "",
                destination: win.target.replace(win.homeDir, "~"), create: [make.name, make.folder.replace(win.homeDir, "~"), make.format, make.items.length].join("|"), total: make.total ? make.total.files + "|" + make.total.size : "", preview: win.quick.shown ? win.quick.entry.name + "|" + (win.quick.path ? "list" : "") : "",
                undo: work.past.length + "|" + work.future.length, minis: Object.keys(listing.inside).length, searches: win.query, empty: listing.total === 0 ? win.emptyText[0] : "" });
        }
    }

    IpcHandler {
        target: "qa"
        function filesIs(p: string): void { chooser.bin = p; }
        function ir(p: string): void { win.go(p); }
        function search(q: string): void { win.setQuery(q); win.runSearch(); }
        function searchOrigin(o: string): void { win.setSearchOrigin(o); }
        function cat(c: string): void { win.pickCategory(c); }
        function originCat(o: string): void { win.setCatOrigin(o); }
        function collection(id: string): void { const c = (win.homeData.collections || []).find(x => x.id === id); if (c) win.openCollection(c); }
        function entry(id: string, orig: string): void { win.openApp(id, orig); }
        function mainAction(): void { if (win.detail) win.primaryAction(win.detail); }
        function permission(key: string, on: bool): void { if (win.detail) win.togglePermission(win.detail.id, key, on); }
        function resetPermissions(): void { if (win.detail) win.resetPermissions(win.detail.id); }
        function versions(): void { if (win.detail) win.openVersions(win.detail); }
        function viewer(): void { if (win.detail && win.detail.captures && win.detail.captures.length) win.openLightbox(win.detail.captures, 0); }
        function filterLib(f: string): void { win.setLibFilter(f); }
        function orderLib(o: string): void { win.setLibSort(o); }
        function origins(): void { win.openRemotes(); }
        function addOrigin(n: string, u: string): void { win.addRemote(n, u); }
        function removeOrigin(n: string): void { win.removeRemote(n); }
        function autoAct(on: bool): void { win.saveSettings(on, true); }
        function updateAll(): void { win.updateAll(); }
        function file(path: string): void { win.inspectFile(path); }
        function installFile(): void { win.installInspectedFile(""); }
        function confirm(): void { if (ask.shown) ask.yes(); }
        function closeDialog(): void { ask.close(); win.closeAll(); }
        function st(): string {
            const p = win.detail && win.detail.permissions ? win.detail.permissions : null;
            return JSON.stringify({
                ready: win.ready && (win.homeData.totalCatalog || 0) > 0,
                page: win.page,
                collection: win.activeCollection ? win.activeCollection.id : "",
                searches: win.query,
                corrected: win.searchRes.corrected || "",
                eq: win.searchRes.equivalence ? win.searchRes.equivalence.title : "",
                eqApp: win.searchRes.equivalence ? (win.searchRes.equivalence.includedApp || "") : "",
                hits: (win.searchRes.items || []).length,
                firstHit: (win.searchRes.items || []).length ? win.searchRes.items[0].id : "",
                catKey: win.catKey,
                catOrigin: win.catOrigin,
                catN: win.catItems.length,
                entry: win.detail ? win.detail.id : (win.detailCard ? win.detailCard.id : ""),
                listEntry: !!win.detail,
                entryShots: win.detail ? (win.detail.captures || []).length : 0,
                trust: p ? p.trust : "",
                hasChangesPerm: p ? !!p.hasChanges : false,
                libN: (win.installedData.items || []).length,
                libFilter: win.libFilter,
                libOrder: win.libSort,
                upds: (win.updatesData.items || []).length,
                autoUpdate: !!win.updatesData.autoUpdate,
                activeQueue: win.activeJobCount,
                histN: (win.queueData.history || []).length,
                remotesN: (win.remotes || []).length,
                versionsN: (win.versionsList || []).length,
                versionsOpen: win.versionsShown,
                originsOpen: win.remotesShown,
                openFile: win.fileSheetShown,
                kindFile: win.fileInspect ? win.fileInspect.kind : "",
                fileOk: win.fileInspect ? !!win.fileInspect.supported : false,
                fileAlts: win.fileInspect ? (win.fileInspect.alternatives || []).length : 0,
                viewer: win.lightboxShown,
                viewerIdx: win.lightboxIndex,
                question: ask.shown ? ask.title : "",
                notice: toast.text
            });
        }
    }

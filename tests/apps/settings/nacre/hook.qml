    IpcHandler {
        target: "qa"
        function filesIs(p: string): void { chooser.bin = p; }
        function act(o: string): void { win.actions.act(o); }
        function go(target: string): void { win.openTarget(target); }
        function search(q: string): void { win.focusSearch(q); }
        function openResult(idx: int): void { win.openSearchResult(idx); }
        function mode(m: string): void { Theme.mode = m; }
        function ver(js: string): string { return String(eval(js)); }
        function measure(): string {
            var c = win.look;
            if (!c) return JSON.stringify({ ok: false, err: "no look" });
            var rim = c.rim;
            var under = c.under;
            var sided = c.sided;
            var expectedLeft = sided ? (rim + c.sideW + rim) : rim;
            var expectedRight = win.width - rim;
            var currentRight = c.contentX + c.contentW;
            var ok = (c.contentX === expectedLeft) && (currentRight === expectedRight) && (rim === (win.width < 620 ? 10 : 16));
            return JSON.stringify({
                ok: ok,
                w: win.width,
                h: win.height,
                rim: rim,
                under: under,
                sided: sided,
                contentX: c.contentX,
                contentRight: currentRight,
                expectedRight: expectedRight,
                page: win.pageId,
                mode: Theme.mode
            });
        }
        function st(): string {
            return JSON.stringify({
                ready: win.be.ready,
                readyMs: win.be.readyMs,
                switchMs: win.switchMs,
                page: win.pageId,
                anchor: win.anchorId,
                canBack: win.canBack,
                canForward: win.canForward,
                canUndo: win.canUndo,
                searchOpen: win.searchOpen,
                searchCount: win.searchResults.length,
                topResult: win.searchResults.length ? (win.searchResults[0].page + ":" + win.searchResults[0].anchor) : "",
                drawer: win.drawerOpen,
                mode: Theme.mode,
                notice: win.toast.text
            });
        }
    }

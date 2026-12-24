    IpcHandler {
        target: "qa"
        // `x` is evaluated on the window: so tests ask for exactly what they check
        function ver(x: string): string { return String(new Function("win", "l", "c", "e", "return " + x)(win, win.look.lib, win.look, win.look.editor)); }
        function st(): string { const l = win.look.lib, c = win.look, e = c.editor; return JSON.stringify({ ready: l.ready, photos: l.items.length, videos: l.videos.length, favs: l.favs.length, albums: l.albums.length, folders: l.folders.length, memories: l.memories.length,
            tab: c.tab, open: c.album ? c.album.name : "", searches: c.query, previews: c.shown.length, chosen: c.grid.pickedCount, zoom: c.grid.zoom, home: win.home, photo: win.cur ? win.cur.name : "", i: win.index, n: win.items.length,
            list: win.stage.ready, plays: win.stage.playing, info: win.info.visible, editor: e.open, etab: e.tab, changes: e.clean(e.e), steps: e.past.length, bad: e.error, notice: toast.text, menu: c.menu.visible, question: c.ask.shown || e.leave.shown }); }
    }

    IpcHandler {
        target: "qa"
        // `x` is evaluated on the window: so tests ask for exactly what they check
        function ver(x: string): string { return String(new Function("win", "l", "c", "return " + x)(win, win.look.lib, win.look)); }
        function st(): string { const l = win.look.lib; return JSON.stringify({ ready: l.ready, songs: l.items.length, albums: l.albums.length, artists: l.artists.length, lists: l.own.length, tab: win.look.tab, open: win.look.thing ? win.look.thing.title : "", searches: win.look.query,
            rows: win.look.list ? win.look.list.songs.length : -1, chosen: win.look.list ? win.look.list.pickedCount : 0, home: win.home, panel: win.look.now.panel,
            plays: win.shownTitle, playing: win.playing, queue: win.upNext.map(it => (l.byPath[it.path] || it).title), de: win.listName, chance: win.shuffle, vol: Math.round(out.volume * 100), pos: Math.round(win.pos / 1000), notice: note.text, menu: win.look.menu.visible, question: win.look.ask.shown, favs: win.favs.length, sleep: win.sleepText }); }
        function puts(ms: int): void { player.position = ms; }
        function sleep(m: real): void { win.setSleep(m); }
    }

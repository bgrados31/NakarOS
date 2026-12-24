    IpcHandler {
        target: "qa"
        function go(d: int): void { win.go(d); }
        function zoom(f: real): void { win.stage.zoomBy(f); }
        function names(): string { return win.items.map(it => it.name).join("|"); }
        function infoRows(): string { return JSON.stringify(win.info.rows.concat(win.info.fileRows)); }
        function st(): string { return JSON.stringify({ i: win.index, n: win.items.length, name: win.cur ? win.cur.name : "", ready: win.stage.ready, failed: win.stage.failed, shrunk: win.stage.shrunk, anim: win.stage.animating, playing: win.stage.playing, res: win.stage.resText, k: Math.round(win.stage.k * 100), home: win.home, back: win.fromHome, thumbs: Object.keys(win.thumbsMade).length, toast: toast.text, tiles: win.look.front.all.length, feat: win.look.front.feat ? win.look.front.feat.tab : "", title: win.cur && win.cur.shot ? Media.shotTitle(win.cur.path, win.cur.time) : "", shot: win.isShot, showing: win.showing, paused: win.showPaused, secs: win.slideSecs, slideMs: win.slideMs, note: win.look.noteUp, full: win.full, info: win.info.visible, infoRows: win.info.rows.length, map: win.info.mapUrl, isFav: !!win.cur && win.isFav(win.cur.path), favHere: win.favHere, only: win.onlyFavs, favTiles: win.look.front.favItems.length, renaming: namer.shown, notice: namer.error }); }
    }

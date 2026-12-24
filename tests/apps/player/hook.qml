    IpcHandler {
        target: "qa"
        function rep(r: int): void { win.repeat = r; }
        function seekTo(ms: int): void { player.position = ms; }
        function posNow(): string { return JSON.stringify({ shown: win.pos, real: player.position, playing: win.playing }); }
        function speedClick(right: bool): void { win.stepSpeed(right ? -1 : 1, true); }
        function pick(i: int): void { win.pick(i); }
        function goLast(): void { win.index = win.items.findIndex(it => it.path === win.order[win.order.length - 1]); win.restart(); }
        function ord(): string { return JSON.stringify({ shuffle: win.shuffle, last: win.atLast, order: win.order.map(p => p.substring(p.lastIndexOf("/") + 1)), names: win.items.map(it => it.name) }); }
        function filter(): string { return JSON.stringify(win.look.list.shown.map(it => it.name)); }
        function tagsSet(k: string, v: string): void { const f = tagEd.fields.find(x => x.k === k); if (f) f.input.text = v; }
        function tagsCover(p: string): void { tagEd.newCover = p; }
        function tagsSave(): void { tagEd.save(); }
        // save and Esc at the same time: so Esc surely arrives while saving
        function tagsSaveEsc(): bool { tagEd.save(); const saving = tagEd.saving; win.handleKey(Qt.Key_Escape, 0); return saving && tagEd.shown; }
        function tagsSt(): string { return JSON.stringify({ shown: tagEd.shown, ok: !!(tagEd.t && tagEd.t.ok), cover: !!(tagEd.t && tagEd.t.cover), coverOk: !!(tagEd.t && tagEd.t.coverOk), title: tagEd.fields.length ? tagEd.fields[0].input.text : "", error: tagEd.error, pos: Math.round(player.position / 1000) }); }
        function st(): string { return JSON.stringify({ i: win.index, name: win.cur ? win.cur.name : "", playing: win.playing, failed: win.failed !== "", n: win.items.length, vol: Math.round(out.volume * 100), title: win.shownTitle, artist: win.tagArtist, cover: win.cover !== "", home: win.home, back: win.fromHome, tiles: win.look.front ? win.look.front.tiles.length : 0, feat: win.look.front && win.look.front.feat ? win.look.front.feat.tag : "", speed: player.playbackRate, pitch: player.pitchCompensation, silence: out.muted, repeat: win.repeat }); }
    }

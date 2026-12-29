    IpcHandler {
        target: "qa"
        function filesIs(p: string): void { chooser.bin = p; }
        function ir(p: string): void { win.go(p); }
        function lib(sec: string): void { win.go("library"); win.setLibSection(sec); }
        function search(q: string): void { win.setQuery(q); if (q) win.runSearch(); }
        function playLocal(): void {
            win.go("library");
            win.setLibSection("local");
            if ((win.libTracks || []).length) win.playList(win.libTracks, 0, "En este equipo", "lib:local");
        }
        function playFirst(): void {
            const list = win.libTracks || [];
            if (!list.length) return;
            let idx = list.findIndex(t => (t.title || "").indexOf("Sol de Mañana") >= 0);
            if (idx < 0) idx = 0;
            win.playList(list, idx, "En este equipo", "lib:local");
        }
        function playing(on: bool): void { win.nowPlaying = on; }
        function nowPlayingPanel(p: string): void { win.nowPanel = p; }
        function pause(): void { win.pause(); }
        function toggle(): void { win.togglePlay(); }
        function next(): void { win.nextTrack(); }
        function favorite(): void { win.toggleLikeCurrent(); }
        function openMix(): void {
            const m = (win.homeData.mixes || []);
            if (m.length) win.openCollection("playlist", m[0]);
        }
        function openAudio(): void { win.openAudioDialog(); }
        function closeAudio(): void { audioDlg.close(); }
        function createList(name: string): void { win.createPlaylist(name, (win.libTracks || []).slice(0, 2)); }
        function st(): string {
            return JSON.stringify({
                ready: win.ready && win.homeLoaded,
                page: win.page,
                playing: win.nowPlaying,
                panel: win.nowPanel,
                mini: win.miniMode,
                state: win.state ? win.state.status : "",
                title: win.currentTrack ? win.currentTrack.title : "",
                queueN: (win.queue && win.queue.items) ? win.queue.items.length : 0,
                favorite: win.currentTrack ? win.isLiked(win.currentTrack.id) : false,
                lyricsN: (win.lyrics && win.lyrics.lines) ? win.lyrics.lines.length : 0,
                mixesN: (win.homeData && win.homeData.mixes) ? win.homeData.mixes.length : 0,
                radiosN: (win.radioStations || []).length,
                libN: (win.libTracks || []).length,
                listsN: (win.playlists || []).length,
                searchesN: (win.searchSongs || []).length,
                detail: win.detail ? win.detail.title : "",
                audioOpen: audioDlg.shown,
                notice: toast.text
            });
        }
    }

.pragma library
// Menus, tabs, and shared labels for Music (all using qsTr inside functions).

function mainTabs() {
    return [
        { id: "start", label: qsTr("Home"), icon: "home" },
        { id: "library", label: qsTr("Library"), icon: "music" },
        { id: "radios", label: qsTr("Radio"), icon: "wifi" },
        { id: "podcasts", label: qsTr("Podcasts"), icon: "mic" },
    ];
}

function libTabs() {
    return [
        { id: "likes", label: qsTr("Like") },
        { id: "playlists", label: qsTr("Playlists") },
        { id: "local", label: qsTr("On this device") },
        { id: "albums", label: qsTr("Albums") },
        { id: "artists", label: qsTr("Artists") },
        { id: "history", label: qsTr("History") },
        { id: "top", label: qsTr("Most played") },
    ];
}

function searchFilters() {
    return [
        { id: "all", label: qsTr("Everything") },
        { id: "local", label: qsTr("Computer") },
        { id: "line", label: qsTr("Online") },
        { id: "radio", label: qsTr("Radio") },
        { id: "podcast", label: qsTr("Podcasts") },
    ];
}

function sourceLabel(src) {
    if (src === "local") return qsTr("Computer");
    if (src === "line") return qsTr("Online");
    if (src === "radio") return qsTr("Radio", "singular");
    if (src === "podcast") return qsTr("Podcast");
    return src || "";
}

function countryName(code, fallback) {
    const c = (code || "").toUpperCase();
    const map = {
        ES: qsTr("Spain"), MX: qsTr("Mexico"), CO: qsTr("Colombia"), AR: qsTr("Argentina"),
        CL: qsTr("Chile"), PE: qsTr("Peru"), US: qsTr("United States"), GB: qsTr("United Kingdom"),
        DE: qsTr("Germany"), FR: qsTr("France"), IT: qsTr("Italy"), PT: qsTr("Portugal"),
        BR: qsTr("Brazil"), CA: qsTr("Canada"), NL: qsTr("Netherlands"), BE: qsTr("Belgium"),
        CH: qsTr("Switzerland"), AT: qsTr("Austria"), PL: qsTr("Poland"), RU: qsTr("Russia"),
        SE: qsTr("Sweden"), GR: qsTr("Greece"), TR: qsTr("Turkey"), JP: qsTr("Japan"),
        AU: qsTr("Australia"), IN: qsTr("India"), UA: qsTr("Ukraine"), RO: qsTr("Romania"),
        CZ: qsTr("Czechia"), CN: qsTr("China"), KR: qsTr("South Korea"), VE: qsTr("Venezuela"),
        EC: qsTr("Ecuador"), UY: qsTr("Uruguay"), PY: qsTr("Paraguay"), BO: qsTr("Bolivia"),
        CR: qsTr("Costa Rica"), PA: qsTr("Panama"), DO: qsTr("Dominican Republic"),
    };
    if (map[c]) return map[c];
    if (c.length === 2) {
        try {
            const loc = Qt.locale(Qt.locale().name.split("_")[0] + "_" + c);
            if (loc && loc.nativeTerritoryName) return loc.nativeTerritoryName;
        } catch (e) {}
    }
    return fallback || c;
}

function repeatLabel(r) {
    if (r === "one") return qsTr("Repeat this song");
    if (r === "all") return qsTr("Repeat queue");
    return qsTr("Repeat off");
}

function eqPresets() {
    return [
        { id: "flat", label: qsTr("Flat") },
        { id: "rock", label: qsTr("Rock") },
        { id: "pop", label: qsTr("Pop") },
        { id: "jazz", label: qsTr("Jazz") },
        { id: "classical", label: qsTr("Classical") },
        { id: "electronic", label: qsTr("Electronic") },
        { id: "voice", label: qsTr("Vocal") },
        { id: "bass", label: qsTr("Bass") },
        { id: "soft", label: qsTr("Soft") },
    ];
}

function eqBandLabels() {
    // untranslated: from here
    return ["30", "60", "120", "240", "480", "1k", "2k", "4k", "8k", "16k"];
    // untranslated: to here
}

function replayGainOptions() {
    return [
        { id: "off", label: qsTr("Disabled") },
        { id: "track", label: qsTr("Per track") },
        { id: "album", label: qsTr("Per album") },
    ];
}

function moreMenu(app) {
    return [
        { label: qsTr("Open audio file…"), icon: "folder", act: "chooseFiles", key: "Ctrl+O" },
        { label: qsTr("Open link or RSS podcast…"), icon: "globe", act: "openUrl", key: "Ctrl+U" },
        { sep: true },
        { label: qsTr("New playlist…"), icon: "plus", act: "createPlaylist" },
        { label: qsTr("Import playlist (M3U / CSV)…"), icon: "download", act: "importPlaylist" },
        { sep: true },
        { label: qsTr("Sound & equalizer settings…"), icon: "sliders", act: "audioSettings" },
        { label: qsTr("Rescan device music"), icon: "refresh", act: "rescanLocal" },
        { label: qsTr("Offline mode"), icon: "wifiOff", on: !!app.offline, act: "toggleOffline" },
    ];
}

function trackMenu(app, track, ctx) {
    if (!track) return [];
    const c = ctx || {};
    const out = [
        { label: qsTr("Play now"), icon: "play", act: "track:play" },
        { label: qsTr("Play next"), icon: "playlist", act: "track:next" },
        { label: qsTr("Add to end of queue"), icon: "plus", act: "track:queue" },
    ];
    if (!track.live && track.kind !== "episode") {
        out.push({ label: qsTr("Start radio from this song"), icon: "wifi", act: "track:radio" });
    }
    out.push({ sep: true });
    if (track.kind === "radio") {
        const saved = app.isRadioSaved(track.id);
        out.push({ label: saved ? qsTr("Remove from my stations") : qsTr("Save station"), icon: saved ? "heartFill" : "heart", act: "track:saveRadio" });
    } else {
        const liked = app.isLiked(track.id);
        out.push({ label: liked ? qsTr("Unlike") : qsTr("Like"), icon: liked ? "heartFill" : "heart", act: "track:like" });
        out.push({ label: qsTr("Add to playlist…"), icon: "playlist", act: "track:addToPlaylist" });
    }
    if (track.artist && track.kind !== "radio") {
        out.push({ sep: true });
        out.push({ label: qsTr("Go to artist"), icon: "person", act: "track:artist" });
    }
    if (track.album && track.albumId && track.kind !== "radio" && track.kind !== "episode") {
        out.push({ label: qsTr("Go to album"), icon: "disc", act: "track:album" });
    }
    if (c.queueIndex !== undefined && c.queueIndex >= 0) {
        out.push({ sep: true });
        out.push({ label: qsTr("Remove from queue"), icon: "trash", act: "track:removeQueue", danger: true });
    }
    if (c.playlistId && c.playlistIndex !== undefined && c.playlistIndex >= 0) {
        out.push({ sep: true });
        out.push({ label: qsTr("Remove from playlist"), icon: "trash", act: "track:removePlaylist", danger: true });
    }
    return out;
}

function playlistMenu(app, det) {
    if (!det || !det.owned) return [];
    return [
        { label: qsTr("Rename playlist…"), icon: "rename", act: "pl:rename" },
        { sep: true },
        { label: qsTr("Sort by title"), icon: "sort", act: "pl:sort:title" },
        { label: qsTr("Sort by artist"), icon: "sort", act: "pl:sort:artist" },
        { label: qsTr("Sort by album"), icon: "sort", act: "pl:sort:album" },
        { label: qsTr("Sort by duration"), icon: "sort", act: "pl:sort:duration" },
        { sep: true },
        { label: qsTr("Undo last change"), icon: "undo", act: "pl:undo", enabled: !!det.canUndo },
        { label: qsTr("Redo change"), icon: "restore", act: "pl:redo", enabled: !!det.canRedo },
        { sep: true },
        { label: qsTr("Export as M3U8…"), icon: "download", act: "pl:export:m3u" },
        { label: qsTr("Export as CSV…"), icon: "download", act: "pl:export:csv" },
        { sep: true },
        { label: qsTr("Delete playlist…"), icon: "trash", act: "pl:delete", danger: true },
    ];
}

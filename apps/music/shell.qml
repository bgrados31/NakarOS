//@ pragma AppId org.nakar.music
import QtQuick
import Nakar.Parts
import Nakar.Files
import Quickshell
import Quickshell.Io
import "KeyMap.js" as KeyMap
import "Menus.js" as Menus
import "nacre" as Nacre
import "tactical" as Tactical

// NakarOS Music: shared engine connected to `nakar music listen` via `Talk`.
// Playback lives in `nakar music serve` and continues even if the window is closed.
AppWindow {
    id: win
    title: currentTrack && currentTrack.title
         ? qsTr("%1 · Music").arg(currentTrack.title)
         : qsTr("Music")
    implicitWidth: 1320
    implicitHeight: 840

    readonly property var look: face.item
    readonly property Item behind: look ? look.behind : null
    readonly property bool slim: width < 640
    readonly property bool low: height < 440
    readonly property bool miniMode: width < 480 || height < 340

    // ── live connection to `nakar music listen` ─────────────────────────
    Talk {
        id: talk
        command: win.nakar("music", "listen")
        onTold: ev => win.handleEvent(ev)
        onBroke: win.say(qsTr("Music will restart the next time you use it"), true)
    }
    function cancelReq(reqId) { if (reqId > 0) talk.cancel(reqId); }

    // ── global playback and queue state ─────────────────────────────────────
    property bool ready: false
    property var state: ({
        status: "stopped", current: null, currentIndex: -1, posMs: 0, durMs: 0,
        bufferedMs: 0, seekable: false, live: false, liveTitle: "",
        coverLocal: "", coverColors: [], liked: false, shuffle: false, repeat: "off",
        canNext: false, canPrev: false, sourceName: "", sourceId: "",
        audio: { volume: 0.85, muted: false, rate: 1.0, eqEnabled: false, eqPreset: "flat", eqBands: [0,0,0,0,0,0,0,0,0,0], replayGain: "track", replayGainPreamp: 0, crossfadeMs: 0, output: "auto" },
        offline: false, lastError: null, queueLen: 0
    })
    property var queue: ({ items: [], current: -1, order: [], shuffle: false, repeat: "off", sourceName: "", sourceId: "", savedPosMs: 0 })
    property var sources: []
    property bool offline: false
    property var counts: ({ local: 0, likes: 0, playlists: 0, podcasts: 0, radios: 0, follows: 0 })

    readonly property var currentTrack: state && state.current ? state.current : null
    readonly property bool playing: state && state.status === "playing"
    readonly property bool loadingTrack: state && state.status === "loading"
    readonly property var audioSettings: (state && state.audio) ? state.audio : ({ volume: 0.85, muted: false, rate: 1.0, eqEnabled: false, eqPreset: "flat", eqBands: [0,0,0,0,0,0,0,0,0,0], replayGain: "track", replayGainPreamp: 0, crossfadeMs: 0, output: "auto" })
    readonly property string currentCoverUrl: state && state.coverLocal ? Format.url(state.coverLocal) : (currentTrack && currentTrack.cover && !currentTrack.cover.startsWith("http") ? Format.url(currentTrack.cover) : "")
    readonly property var currentCoverColors: (state && state.coverColors && state.coverColors.length >= 3) ? state.coverColors : []

    // ── navigation ──────────────────────────────────────────────────────────
    property string page: "start"         // inicio | biblioteca | radios | podcasts
    property bool nowPlaying: false
    property string nowPanel: "lyrics"      // lyrics | queue | chapters | ""
    property string libSection: "likes"    // all | likes | playlists | local | albums | artists | history | top
    property string query: ""
    property bool searchOpen: false
    readonly property bool searching: query.trim() !== ""
    property var navStack: []              // detail view history
    property var detail: null
    property bool detailLoading: false
    property int detailReq: 0
    readonly property bool canGoBack: nowPlaying || !!detail || searching

    // ── inicio ──────────────────────────────────────────────────────────────
    property var homeData: ({ continuePodcasts: [], mixes: [], newEpisodes: [], radios: [], forgotten: [], recent: [], followedArtists: [], offline: false, sources: [], localCount: 0 })
    property bool homeLoading: false
    property bool homeLoaded: false
    property bool homeSearching: false     // popular stations, which come from the internet

    // ── progressive search ──────────────────────────────────────────────────
    property string searchFilter: "all"    // all | local | linea | radio | podcast
    property var searchChunks: ({})
    property bool searchLoading: false
    property int searchReq: 0
    property var searchErrors: []
    property var searchSongs: []
    property var searchAlbums: []
    property var searchArtists: []
    property var searchPlaylists: []
    property var searchPodcasts: []
    property var searchRadios: []

    // ── biblioteca ──────────────────────────────────────────────────────────
    property var libTracks: []
    property int libTotal: 0
    property bool libLoading: false
    property string libQuery: ""
    property string libSort: "default"
    property var libAlbums: []
    property var libArtists: []
    property var playlists: []
    property var likedMap: ({})
    property var savedRadioMap: ({})

    // ── radios ──────────────────────────────────────────────────────────────
    property var radioStations: []
    property bool radioLoading: false
    property var radioFacets: ({ countries: [], languages: [], tags: [] })
    property string radioQuery: ""
    property string radioCountry: ""
    property string radioLanguage: ""
    property string radioTag: ""

    // ── podcasts ────────────────────────────────────────────────────────────
    property var podcasts: []
    property var podcastResults: []
    property string podcastQuery: ""
    property bool podcastLoading: false

    // ── letras ──────────────────────────────────────────────────────────────
    property string lyricsTrackId: ""
    property var lyrics: ({ synced: false, instrumental: false, source: "", lines: [] })
    property bool lyricsLoading: false
    property int lyricsReq: 0

    // ── outputs and dialogs ─────────────────────────────────────────────────
    property var outputs: []
    property var menuTrack: null
    property var menuCtx: ({})
    property var importProgress: null
    readonly property bool asking: menu.visible || ask.shown || audioDlg.shown || plDlg.shown

    // ── local in-memory cover art cache ─────────────────────────────────────
    property var coverCache: ({})
    function cachedCover(url) { return coverCache[url] || ""; }
    function fetchCover(url, cb) {
        if (!url) return 0;
        if (coverCache[url]) { cb(coverCache[url]); return 0; }
        return talk.ask("cover_info", { url: url }, r => {
            if (r.ok && r.file) {
                const local = Format.url(r.file);
                coverCache[url] = local;
                cb(local);
            }
        });
    }

    // ── utilidades ──────────────────────────────────────────────────────────
    function say(t, bad) { if (t) toast.show(t, !!bad); }
    function refocus() { keys.forceActiveFocus(); }
    function toggleFull() { win.visibility = win.visibility === Window.FullScreen ? Window.Windowed : Window.FullScreen; }
    function rateText(r) { return String(Math.round((r || 1) * 100) / 100).replace(".", Qt.locale().decimalPoint) + "×"; }
    function isLiked(id) { return !!id && (!!likedMap[id] || (currentTrack && currentTrack.id === id && !!state.liked)); }
    function isRadioSaved(id) { return !!id && !!savedRadioMap[id]; }
    function sourceFailures() { return (sources || []).filter(s => !s.ok); }

    // ── initial sync and events ─────────────────────────────────────────────
    function subscribe() {
        talk.ask("subscribe", {}, r => {
            if (!r.ok) return;
            if (r.state) win.state = r.state;
            if (r.queue) win.queue = r.queue;
            if (r.sources) win.sources = r.sources;
            win.offline = !!r.offline;
            if (r.counts) win.counts = r.counts;
            win.ready = true;
            loadHome();
            loadPlaylists();
            loadLikedIds();
            loadSavedRadios();
            if (win.currentTrack) fetchLyricsFor(win.currentTrack);
        });
    }

    function handleEvent(ev) {
        if (!ev || !ev.event) return;
        if (ev.event === "state" && ev.data) {
            const prevId = currentTrack ? currentTrack.id : "";
            win.state = ev.data;
            win.offline = !!ev.data.offline;
            const nextId = ev.data.current ? ev.data.current.id : "";
            if (nextId && nextId !== prevId) {
                fetchLyricsFor(ev.data.current);
                if (ev.data.current.chapters && ev.data.current.chapters.length > 0 && nowPanel === "lyrics") {
                    nowPanel = "chapters";
                }
            }
        } else if (ev.event === "position" && ev.data) {
            win.state = Object.assign({}, win.state, {
                posMs: ev.data.posMs,
                durMs: ev.data.durMs !== undefined ? ev.data.durMs : win.state.durMs,
                bufferedMs: ev.data.bufferedMs !== undefined ? ev.data.bufferedMs : win.state.bufferedMs,
                live: ev.data.live !== undefined ? ev.data.live : win.state.live
            });
        } else if (ev.event === "queue" && ev.data) {
            win.queue = ev.data;
        } else if (ev.event === "library" && ev.data) {
            const w = ev.data.what || "";
            if (w === "likes") loadLikedIds();
            if (w === "playlists") loadPlaylists();
            if (w === "radios") loadSavedRadios();
            if (w === "podcasts") loadPodcasts();
            if (page === "library") loadLibSection(false);
            if (page === "start" && !detail) loadHome();
        } else if (ev.event === "notice" && ev.data) {
            if (ev.data.text) win.say(ev.data.text, ev.data.level === "error");
        } else if (ev.event === "raise") {
            win.raise();
            win.requestActivate();
        }
    }

    // ── playback ────────────────────────────────────────────────────────────
    function playTrack(track, sourceName, sourceId) {
        if (!track) return;
        talk.ask("play_track", { track: track, sourceName: sourceName || track.title || "", sourceId: sourceId || track.id || "" }, r => {
            if (!r.ok) say(r.error || qsTr("Could not play"), true);
        });
    }
    function playList(items, start, sourceName, sourceId, shuffleOpt) {
        if (!items || !items.length) return;
        const opts = { items: items, start: start || 0, sourceName: sourceName || qsTr("Playlist"), sourceId: sourceId || "" };
        if (shuffleOpt !== undefined) opts.shuffle = !!shuffleOpt;
        talk.ask("play_list", opts, r => {
            if (!r.ok) say(r.error || qsTr("Could not play playlist"), true);
        });
    }
    function playQueueIndex(i) { talk.ask("play_index", { index: i }); }
    function playRadioSeed(track) {
        if (!track) return;
        say(qsTr("Starting radio for \"%1\"…").arg(track.title));
        talk.ask("play_radio_seed", { track: track }, r => {
            if (!r.ok) say(r.error || qsTr("Could not start radio"), true);
        });
    }
    function togglePlay() {
        if (!currentTrack && (queue.items || []).length === 0) return;
        talk.ask("toggle");
    }
    function pause() { talk.ask("pause"); }
    function stopPlayback() { talk.ask("stop"); }
    function nextTrack() { talk.ask("next"); }
    function prevTrack() { talk.ask("prev"); }
    function seek(ms) { talk.ask("seek", { posMs: Math.max(0, Math.round(ms)) }); }
    function seekBy(deltaMs) { talk.ask("seek_by", { deltaMs: Math.round(deltaMs) }); }
    function setVolume(v) { talk.ask("set_volume", { volume: Math.max(0, Math.min(1, v)) }); }
    function stepVolume(d) { setVolume((audioSettings.volume || 0) + d); }
    function toggleMute() { talk.ask("set_mute", { muted: !audioSettings.muted }); }
    function toggleShuffle() { talk.ask("set_shuffle", { shuffle: !state.shuffle }); }
    function cycleRepeat() {
        const cur = state.repeat || "off";
        const next = cur === "off" ? "all" : cur === "all" ? "one" : "off";
        talk.ask("set_repeat", { repeat: next });
    }
    function setRate(r) { talk.ask("set_rate", { rate: Math.max(0.5, Math.min(2.5, r)) }); }
    function stepRate(d) { setRate((audioSettings.rate || 1.0) + d); }

    // ── audio avanzado ──────────────────────────────────────────────────────
    function setEq(enabled, preset, bands) {
        const opts = { enabled: !!enabled, preset: preset || "flat" };
        if (bands) opts.bands = bands;
        talk.ask("set_eq", opts);
    }
    function setReplayGain(mode, preamp) { talk.ask("set_replaygain", { mode: mode, preamp: preamp || 0 }); }
    function setCrossfade(ms) { talk.ask("set_crossfade", { ms: Math.max(0, Math.min(12000, Math.round(ms))) }); }
    function loadOutputs() { talk.ask("list_outputs", {}, r => { if (r.ok) win.outputs = r.outputs || []; }); }
    function setOutput(device) { talk.ask("set_output", { device: device }, r => { if (!r.ok) say(r.error || qsTr("Could not switch output"), true); }); }

    // ── cola ────────────────────────────────────────────────────────────────
    function queueAdd(items, next) {
        if (!items || !items.length) return;
        talk.ask("queue_add", { items: items, next: !!next }, r => {
            if (r.ok) say(next ? qsTr("Will play next") : qsTr("Added to queue"));
            else say(r.error || qsTr("Could not add to queue"), true);
        });
    }
    function queueRemove(i) { talk.ask("queue_remove", { index: i }); }
    function queueMove(from, to) { talk.ask("queue_move", { from: from, to: to }); }
    function queueClear() { talk.ask("queue_clear"); }
    function saveQueueAsPlaylist(name) {
        talk.ask("queue_save_playlist", { name: name }, r => {
            if (r.ok) { loadPlaylists(); say(qsTr("Queue saved as \"%1\"").arg(name)); }
            else say(r.error || qsTr("Could not save queue"), true);
        });
    }

    // ── home, library, radios, and podcasts ─────────────────────────────────
    function loadHome() {
        homeLoading = true;
        talk.ask("home", {}, r => {
            win.homeLoading = false;
            win.homeLoaded = true;
            if (!r.ok) return;
            win.homeData = r;
            if (r.sources) win.sources = r.sources;
            win.offline = !!r.offline;
            if (!(r.radios || []).length && !r.offline) loadPopular();
        });
    }
    // Stations for whoever has none saved. The rest of the home does not wait for them
    property var popular: []
    function loadPopular() {
        if (popular.length) { homeData = Object.assign({}, homeData, { radios: popular }); return; }
        homeSearching = true;
        talk.ask("radio_browse", { q: "", country: "", language: "", tag: "", order: "clickcount", limit: 8 }, r => {
            win.homeSearching = false;
            if (!r.ok || (win.homeData.radios || []).length) return;
            win.popular = r.stations || r.items || [];
            win.homeData = Object.assign({}, win.homeData, { radios: win.popular });
        });
    }

    function loadPlaylists() {
        talk.ask("playlists_list", {}, r => { if (r.ok) win.playlists = r.playlists || []; });
    }
    function loadLikedIds() {
        talk.ask("library_tracks", { section: "likes", offset: 0, limit: 500 }, r => {
            if (!r.ok) return;
            const m = {};
            (r.items || []).forEach(p => { m[p.id] = true; });
            win.likedMap = m;
        });
    }
    function loadSavedRadios() {
        talk.ask("library_summary", {}, r => {
            if (!r.ok) return;
            const m = {};
            (r.radios || []).forEach(st => { m[st.id] = true; });
            win.savedRadioMap = m;
            if (r.podcasts) win.podcasts = r.podcasts;
        });
    }

    function setLibSection(sec) {
        libSection = sec;
        libQuery = "";
        loadLibSection(false);
    }

    function loadLibSection(append) {
        if (libSection === "all") {
            loadPlaylists();
            talk.ask("library_albums", { q: "", offset: 0, limit: 200 }, r => { if (r.ok) win.libAlbums = r.items || []; });
            talk.ask("library_artists", { q: "", offset: 0, limit: 200 }, r => { if (r.ok) win.libArtists = r.items || []; });
            return;
        }
        if (libSection === "playlists") { loadPlaylists(); return; }
        if (libSection === "albums") {
            libLoading = true;
            talk.ask("library_albums", { q: libQuery, offset: 0, limit: 200 }, r => {
                win.libLoading = false;
                if (r.ok) { win.libAlbums = r.items || []; win.libTotal = r.total || 0; }
            });
            return;
        }
        if (libSection === "artists") {
            libLoading = true;
            talk.ask("library_artists", { q: libQuery, offset: 0, limit: 200 }, r => {
                win.libLoading = false;
                if (r.ok) { win.libArtists = r.items || []; win.libTotal = r.total || 0; }
            });
            return;
        }
        const offset = append ? libTracks.length : 0;
        libLoading = true;
        talk.ask("library_tracks", { section: libSection, q: libQuery, sort: libSort, offset: offset, limit: 120 }, r => {
            win.libLoading = false;
            if (!r.ok) return;
            win.libTotal = r.total || 0;
            win.libTracks = append ? win.libTracks.concat(r.items || []) : (r.items || []);
        });
    }

    function loadRadios() {
        radioLoading = true;
        talk.ask("radio_browse", { q: radioQuery, country: radioCountry, language: radioLanguage, tag: radioTag, order: "clickcount", limit: 60 }, r => {
            win.radioLoading = false;
            if (r.ok) win.radioStations = r.stations || r.items || [];
            else say(r.error || qsTr("Could not load radio stations"), true);
        });
        if (!(radioFacets.countries || []).length) {
            talk.ask("radio_facets", {}, r => { if (r.ok) win.radioFacets = r; });
        }
    }

    function loadPodcasts() {
        talk.ask("library_summary", {}, r => {
            if (r.ok && r.podcasts) win.podcasts = r.podcasts;
        });
    }
    function refreshPodcasts() {
        if (offline) { say(qsTr("Offline: can't refresh podcasts"), true); return; }
        say(qsTr("Checking for new episodes…"));
        talk.ask("podcast_refresh", {}, r => {
            if (r.ok) {
                loadPodcasts();
                loadHome();
                say(r.newEpisodes ? qsTr("%1 new episodes").arg(r.newEpisodes) : qsTr("Your podcasts are up to date"));
            }
        });
    }

    function searchPodcasts(q) {
        podcastQuery = q;
        if (!q.trim()) { podcastResults = []; return; }
        podcastLoading = true;
        talk.ask("podcast_search", { q: q.trim(), limit: 20 }, r => {
            win.podcastLoading = false;
            if (r.ok) win.podcastResults = r.podcasts || r.items || [];
            else say(r.error || qsTr("Could not search podcasts"), true);
        });
    }

    function subscribePodcast(url) {
        if (!url) return;
        say(qsTr("Subscribing to podcast…"));
        talk.ask("podcast_subscribe", { url: url }, r => {
            if (r.ok) {
                say(qsTr("Subscribed to \"%1\"").arg(r.podcast ? r.podcast.title : qsTr("podcast")));
                loadPodcasts();
                loadHome();
            } else {
                say(r.error || qsTr("Could not subscribe to podcast"), true);
            }
        });
    }

    function unsubscribePodcast(id) {
        talk.ask("podcast_unsubscribe", { podcastId: id }, r => {
            if (r.ok) {
                say(qsTr("Unsubscribed"));
                loadPodcasts();
                if (detail && detail.id === id) detail = Object.assign({}, detail, { followed: false });
            }
        });
    }

    // ── progressive search across all sources ───────────────────────────────
    function setQuery(t) {
        query = t;
        if (t.trim() !== "") {
            nowPlaying = false;
            detail = null;
            searchOpen = true;
            searchTimer.restart();
        } else {
            searchTimer.stop();
            clearSearchResults();
        }
    }
    function clearSearchResults() {
        if (searchReq > 0) { talk.cancel(searchReq); searchReq = 0; }
        searchLoading = false;
        searchChunks = {};
        searchErrors = [];
        searchSongs = [];
        searchAlbums = [];
        searchArtists = [];
        searchPlaylists = [];
        searchPodcasts = [];
        searchRadios = [];
    }
    function rebuildSearchLists() {
        const f = searchFilter;
        let songs = [], albums = [], artists = [], pls = [], pods = [], rads = [], errs = [];
        const order = ["local", "line", "radio", "podcast"];
        for (let i = 0; i < order.length; i++) {
            const k = order[i];
            const b = searchChunks[k];
            if (!b) continue;
            if (b.error && b.error.error) errs.push({ source: k, error: b.error.error, code: b.error.code || "" });
            if (f !== "all" && f !== k) continue;
            if (b.songs) songs = songs.concat(b.songs);
            if (b.albums) albums = albums.concat(b.albums);
            if (b.artists) artists = artists.concat(b.artists);
            if (b.playlists) pls = pls.concat(b.playlists);
            if (b.podcasts) pods = pods.concat(b.podcasts);
            if (b.radios) rads = rads.concat(b.radios);
        }
        searchSongs = songs;
        searchAlbums = albums;
        searchArtists = artists;
        searchPlaylists = pls;
        searchPodcasts = pods;
        searchRadios = rads;
        searchErrors = errs;
    }
    function setSearchFilter(f) { searchFilter = f; rebuildSearchLists(); }
    function runSearch() {
        const q = query.trim();
        if (!q) return;
        clearSearchResults();
        searchLoading = true;
        searchReq = talk.ask("search", { q: q, limit: 15 }, r => {
            win.searchReq = 0;
            win.searchLoading = false;
            if (r.ok) {
                win.offline = !!r.offline;
                if (r.sources) win.sources = r.sources;
            }
        }, line => {
            if (line && line.chunk && line.chunk.source) {
                const next = Object.assign({}, win.searchChunks);
                next[line.chunk.source] = line.chunk;
                win.searchChunks = next;
                win.rebuildSearchLists();
            }
        });
    }
    Timer { id: searchTimer; interval: 180; onTriggered: win.runSearch() }

    function focusSearch(initial) {
        nowPlaying = false;
        searchOpen = true;
        if (look && look.focusSearch) look.focusSearch(initial || "");
        if (initial) setQuery(query + initial);
    }
    function clearSearch() {
        query = "";
        searchOpen = false;
        clearSearchResults();
        refocus();
    }

    // ── navigation and detail views ─────────────────────────────────────────
    function go(p) {
        menu.close();
        nowPlaying = false;
        detail = null;
        navStack = [];
        if (searching || searchOpen) { query = ""; searchOpen = false; clearSearchResults(); }
        page = p;
        if (p === "start") loadHome();
        else if (p === "library") loadLibSection(false);
        else if (p === "radios") loadRadios();
        else if (p === "podcasts") loadPodcasts();
        refocus();
    }

    function askCollection(kind, item, then) {
        const op = kind === "artist" ? "open_artist" : kind === "album" ? "open_album" : kind === "podcast" ? "open_podcast" : "open_playlist";
        return talk.ask(op, { targetId: item.id || "", source: item.source || "local", name: item.title || item.name || "", uri: item.uri || "" }, then);
    }
    // plays it without opening it
    function playCollection(kind, item) {
        if (!item) return;
        askCollection(kind, item, r => {
            if (r.ok && (r.tracks || []).length) playList(r.tracks, 0, r.title || item.title || "", r.id || item.id || "");
            else say(r.error || qsTr("This collection is empty"), true);
        });
    }
    function openCollection(kind, item) {
        if (!item) return;
        menu.close();
        nowPlaying = false;
        if (detail) navStack = navStack.concat([detail]);
        detail = { id: item.id || "", kind: kind, source: item.source || "local", title: item.title || item.name || "", subtitle: item.subtitle || item.artist || "", cover: item.cover || "", uri: item.uri || "", tracks: [], albums: [], owned: !!item.owned, followed: !!item.followed };
        detailLoading = true;
        if (detailReq > 0) talk.cancel(detailReq);
        detailReq = askCollection(kind, item, r => {
            win.detailReq = 0;
            win.detailLoading = false;
            if (r.ok) win.detail = r;
            else win.say(r.error || qsTr("Could not open collection"), true);
        });
        refocus();
    }

    function openUrl(url) {
        if (!url) return;
        say(qsTr("Opening link…"));
        talk.ask("open_url", { url: url }, r => {
            if (!r.ok) return win.say(r.error || qsTr("Could not open that link"), true);
            if (r.kind === "podcast") {
                win.detail = r;
                win.nowPlaying = false;
            } else if (r.tracks && r.tracks.length === 1) {
                win.playTrack(r.tracks[0], r.title, r.id);
            } else if (r.tracks && r.tracks.length > 0) {
                win.detail = r;
                win.nowPlaying = false;
            }
        });
    }

    function goBack() {
        if (nowPlaying) { nowPlaying = false; refocus(); return; }
        if (navStack.length > 0) {
            const copy = navStack.slice();
            detail = copy.pop();
            navStack = copy;
            refocus();
            return;
        }
        if (detail) { detail = null; refocus(); return; }
        if (searching || searchOpen) { clearSearch(); return; }
        if (page !== "start") go("start");
    }

    // ── like, follow, and user playlists ────────────────────────────────────
    function toggleLike(track) {
        if (!track) return;
        const next = !isLiked(track.id);
        talk.ask("toggle_like", { track: track, liked: next }, r => {
            if (!r.ok) return;
            const m = Object.assign({}, win.likedMap);
            if (r.liked) m[track.id] = true; else delete m[track.id];
            win.likedMap = m;
            win.say(r.liked ? qsTr("Saved to Liked") : qsTr("Removed from Liked"));
        });
    }
    function toggleLikeCurrent() { if (currentTrack) toggleLike(currentTrack); }

    function toggleSaveRadio(station) {
        if (!station) return;
        const next = !isRadioSaved(station.id);
        talk.ask("radio_save", { station: station, saved: next }, r => {
            if (!r.ok) return;
            const m = Object.assign({}, win.savedRadioMap);
            if (r.saved) m[station.id] = true; else delete m[station.id];
            win.savedRadioMap = m;
            win.say(r.saved ? qsTr("Station saved") : qsTr("Station removed"));
        });
    }

    function toggleFollow(kind, item) {
        if (!item) return;
        const next = !item.followed;
        talk.ask("toggle_follow", { kind: kind, item: item, followed: next }, r => {
            if (!r.ok) return;
            if (win.detail && win.detail.id === item.id) {
                win.detail = Object.assign({}, win.detail, { followed: !!r.followed });
            }
            win.say(r.followed ? qsTr("Following %1").arg(item.title || "") : qsTr("Unfollowed"));
        });
    }

    function createPlaylist(name, items) {
        talk.ask("playlist_create", { name: name, items: items || [] }, r => {
            if (r.ok) { loadPlaylists(); say(qsTr("Created playlist \"%1\"").arg(name)); }
            else say(r.error || qsTr("Could not create playlist"), true);
        });
    }
    function renamePlaylist(id, name) {
        talk.ask("playlist_rename", { playlistId: id, name: name }, r => {
            if (r.ok) {
                loadPlaylists();
                if (detail && detail.id === id) detail = Object.assign({}, detail, { title: name });
                say(qsTr("Playlist renamed"));
            } else say(r.error || qsTr("Could not rename"), true);
        });
    }
    function deletePlaylist(id, name) {
        ask.confirm(qsTr("Delete playlist"), qsTr("Playlist \"%1\" will be deleted. Songs on your device won't be removed.").arg(name || ""), () => {
            talk.ask("playlist_delete", { playlistId: id }, r => {
                if (r.ok) {
                    loadPlaylists();
                    if (detail && detail.id === id) detail = null;
                    say(qsTr("Playlist deleted"));
                }
            });
        }, qsTr("Delete"));
    }
    function addToPlaylist(plId, items) {
        talk.ask("playlist_add", { playlistId: plId, items: items || [] }, r => {
            if (r.ok) { loadPlaylists(); say(qsTr("Added to playlist")); }
            else say(r.error || qsTr("Could not add"), true);
        });
    }
    function removeFromPlaylist(plId, idx) {
        talk.ask("playlist_remove", { playlistId: plId, indexes: [idx] }, r => {
            if (r.ok && detail && detail.id === plId) {
                detail = Object.assign({}, detail, { tracks: r.playlist.items, total: r.playlist.items.length, canUndo: r.canUndo, canRedo: r.canRedo });
            }
        });
    }
    function moveInPlaylist(plId, from, to) {
        talk.ask("playlist_move", { playlistId: plId, from: from, to: to }, r => {
            if (r.ok && detail && detail.id === plId) {
                detail = Object.assign({}, detail, { tracks: r.playlist.items, canUndo: r.canUndo, canRedo: r.canRedo });
            }
        });
    }
    function sortPlaylist(plId, by) {
        talk.ask("playlist_sort", { playlistId: plId, by: by }, r => {
            if (r.ok && detail && detail.id === plId) {
                detail = Object.assign({}, detail, { tracks: r.playlist.items, canUndo: r.canUndo, canRedo: r.canRedo });
                say(qsTr("Playlist sorted"));
            }
        });
    }
    function undoDetailPlaylist() {
        if (!detail || !detail.owned || !detail.canUndo) return;
        talk.ask("playlist_undo", { playlistId: detail.id }, r => {
            if (r.ok) {
                detail = Object.assign({}, detail, { tracks: r.playlist.items, total: r.playlist.items.length, canUndo: r.canUndo, canRedo: r.canRedo });
                say(qsTr("Change undone"));
            }
        });
    }
    function redoDetailPlaylist() {
        if (!detail || !detail.owned || !detail.canRedo) return;
        talk.ask("playlist_redo", { playlistId: detail.id }, r => {
            if (r.ok) {
                detail = Object.assign({}, detail, { tracks: r.playlist.items, total: r.playlist.items.length, canUndo: r.canUndo, canRedo: r.canRedo });
                say(qsTr("Change redone"));
            }
        });
    }

    // ── letras ──────────────────────────────────────────────────────────────
    function fetchLyricsFor(track) {
        if (!track || !track.id || track.live) {
            lyricsTrackId = "";
            lyrics = { synced: false, instrumental: false, source: "", lines: [] };
            lyricsLoading = false;
            return;
        }
        if (lyricsReq > 0) talk.cancel(lyricsReq);
        lyricsTrackId = track.id;
        lyricsLoading = true;
        lyricsReq = talk.ask("get_lyrics", {
            trackId: track.id,
            title: track.title || "",
            artist: track.artist || "",
            album: track.album || "",
            duration: track.dur || 0,
            path: track.source === "local" ? (track.uri || "") : ""
        }, r => {
            win.lyricsReq = 0;
            win.lyricsLoading = false;
            if (r.ok && win.lyricsTrackId === track.id) {
                const lyr = { synced: !!r.synced, instrumental: !!r.instrumental, source: r.source || "", lines: r.lines || [] };
                win.lyrics = lyr;
                if (!lyr.lines.length && !lyr.instrumental && win.nowPanel === "lyrics" && win.queue && (win.queue.items || []).length > 0) {
                    win.nowPanel = "queue";
                }
            }
        });
    }

    // ── local files, import, and export ─────────────────────────────────────
    Chooser { id: chooser; bin: win.bin }
    Places { id: places; home: win.homeDir; trashDir: "" }
    function chooseFiles() {
        chooser.files(places.xdg.MUSIC, paths => addLocalPaths(paths, "play", ""), { title: qsTr("Open audio file"), many: true });
    }
    function chooseImportPlaylist() {
        chooser.files(win.homeDir, paths => {
            const path = paths[0];
            say(qsTr("Importing playlist…"));
            talk.ask("playlist_import", { path: path, resolveOnline: !win.offline }, r => {
                win.importProgress = null;
                if (r.ok) {
                    loadPlaylists();
                    say(qsTr("Imported playlist with %1 songs").arg(r.matched || 0));
                } else {
                    say(r.error || qsTr("Could not import playlist"), true);
                }
            }, line => {
                if (line && line.chunk) win.importProgress = line.chunk;
            });
        }, { title: qsTr("Import playlist (M3U / CSV)"), filters: [{ name: qsTr("Playlists"), globs: ["*.m3u", "*.m3u8", "*.csv"] }] });
    }
    function exportPlaylist(pl, format) {
        if (!pl) return;
        const ext = format === "csv" ? ".csv" : ".m3u8";
        const safe = (pl.title || "list").replace(/[\/\\:*?"<>|]/g, "_");
        const dest = win.homeDir + "/Música/" + safe + ext;
        talk.ask("playlist_export", { playlistId: pl.id, format: format, to: dest }, r => {
            if (r.ok) say(qsTr("Exported to %1").arg(dest));
            else say(r.error || qsTr("Could not export playlist"), true);
        });
    }
    function addLocalPaths(paths, action, playlistId) {
        const clean = (paths || []).map(p => Format.fromUrl(String(p))).filter(p => p);
        if (!clean.length) return;
        const opts = { paths: clean, action: action || "play" };
        if (playlistId) opts.playlistId = playlistId;
        talk.ask("local_add_paths", opts, r => {
            if (!r.ok) return say(r.error || qsTr("Could not open those files"), true);
            if (action === "playlist") {
                say(qsTr("Added %1 songs to playlist").arg(r.added || 0));
                if (detail && detail.id === playlistId) openCollection("playlist", detail);
            }
        });
    }

    // ── menus and actions ───────────────────────────────────────────────────
    function openTrackMenu(track, ctx, anchor, gx, gy) {
        menuTrack = track;
        menuCtx = ctx || {};
        const items = Menus.trackMenu(win, track, ctx);
        if (anchor) menu.openFrom(anchor, items, true);
        else menu.openAt(gx, gy, items);
    }
    function openUrlDialog() { plDlg.openUrl(); }
    function openAudioDialog() { audioDlg.popup(); }
    function openSaveQueueDialog() { plDlg.openSaveQueue(); }

    function act(order) {
        if (order === "chooseFiles") chooseFiles();
        else if (order === "openUrl") plDlg.openUrl();
        else if (order === "createPlaylist") plDlg.openCreate([]);
        else if (order === "importPlaylist") chooseImportPlaylist();
        else if (order === "audioSettings") audioDlg.popup();
        else if (order === "rescanLocal") {
            say(qsTr("Scanning your device's music…"));
            talk.ask("local_rescan", {}, r => {
                if (r.ok) { say(qsTr("%1 songs on your device").arg(r.total || 0)); loadHome(); if (page === "library") loadLibSection(false); }
            });
        } else if (order === "toggleOffline") {
            talk.ask("offline_mode", { offline: !offline }, r => {
                if (r.ok) { win.offline = !!r.offline; say(win.offline ? qsTr("Offline mode enabled") : qsTr("Back online")); }
            });
        } else if (order.startsWith("track:") && menuTrack) {
            const sub = order.slice(6);
            if (sub === "play") playTrack(menuTrack, menuTrack.title, menuTrack.id);
            else if (sub === "next") queueAdd([menuTrack], true);
            else if (sub === "queue") queueAdd([menuTrack], false);
            else if (sub === "radio") playRadioSeed(menuTrack);
            else if (sub === "like") toggleLike(menuTrack);
            else if (sub === "saveRadio") toggleSaveRadio(menuTrack);
            else if (sub === "addToPlaylist") plDlg.openAddTrack(menuTrack);
            else if (sub === "artist") openCollection("artist", { id: menuTrack.artistId || "", source: menuTrack.source || "local", title: menuTrack.artist });
            else if (sub === "album") openCollection("album", { id: menuTrack.albumId || "", source: menuTrack.source || "local", title: menuTrack.album });
            else if (sub === "removeQueue") queueRemove(menuCtx.queueIndex);
            else if (sub === "removePlaylist") removeFromPlaylist(menuCtx.playlistId, menuCtx.playlistIndex);
        } else if (order.startsWith("pl:") && detail) {
            const sub = order.slice(3);
            if (sub === "rename") plDlg.openRename(detail.id, detail.title);
            else if (sub.startsWith("sort:")) sortPlaylist(detail.id, sub.slice(5));
            else if (sub === "undo") undoDetailPlaylist();
            else if (sub === "redo") redoDetailPlaylist();
            else if (sub === "export:m3u") exportPlaylist(detail, "m3u");
            else if (sub === "export:csv") exportPlaylist(detail, "csv");
            else if (sub === "delete") deletePlaylist(detail.id, detail.title);
        }
    }

    function handleEntry(arg) {
        if (!arg) return;
        if (arg.startsWith("http://") || arg.startsWith("https://")) openUrl(arg);
        else addLocalPaths([arg], "play", "");
    }

    IpcHandler {
        target: "music"
        function open(arg: string): void { win.handleEntry(arg); }
        function toggle(): void { win.togglePlay(); }
        function act(order: string): void { win.act(order); }
    }

    DropArea {
        anchors.fill: parent
        z: 500
        onEntered: drag => { drag.accepted = drag.hasUrls; }
        onDropped: drop => {
            if (!drop.hasUrls || !drop.urls.length) return;
            const urls = drop.urls.map(u => String(u));
            if (win.detail && win.detail.owned) win.addLocalPaths(urls, "playlist", win.detail.id);
            else win.addLocalPaths(urls, "play", "");
        }
    }

    Item { id: keys; focus: true; Keys.onPressed: ev => ev.accepted = KeyMap.handle(win, ev) }

    Loader {
        id: face
        anchors.fill: parent
        readonly property bool canLoad: Theme.ready
        function load() { if (canLoad && !item) setSource(Theme.face + "/Face.qml", { app: win }); }
        onCanLoadChanged: load()
        Component.onCompleted: load()
        onLoaded: Qt.callLater(win.begin)
    }

    Menu { id: menu; behind: win.behind; onPicked: a => win.act(a) }
    Ask { id: ask; onClosed: win.refocus() }
    AudioDialog { id: audioDlg; app: win; onClosed: win.refocus() }
    PlaylistDialog { id: plDlg; app: win; onClosed: win.refocus() }
    Toast {
        id: toast
        x: (win.look ? win.look.middleX : parent.width / 2) - width / 2
        y: win.look ? win.look.toastY(height) : win.height - height - 24
    }

    property bool begun: false
    function begin() {
        if (begun || !look) return;
        begun = true;
        subscribe();
        const arg = Quickshell.env("NAKAR_FILE");
        const given = Quickshell.env("NAKAR_WITH");
        if (given) Qt.callLater(() => handleEntry("with:" + given));
        else if (arg) Qt.callLater(() => handleEntry(arg));
    }
}

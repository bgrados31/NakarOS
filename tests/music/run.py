#!/usr/bin/env python3
"""Comprehensive suite for the `rust/music` engine: GStreamer playback (fakesink),
four sources with fault isolation, recovery from expired links,
MPRIS2 on private D-Bus, lyrics, own library, mixed playlists with undo
and Spotify/M3U/CSV import, local recommendations, cache, offline mode,
auto-shutdown, and performance with 50 000 tracks."""
import http.server
import json
import os
import shutil
import socketserver
import stat
import subprocess
import sys
import tempfile
import threading
import time
import urllib.parse
from pathlib import Path

NAKAR = os.environ["NAKAR_BIN"]
HERE = Path(__file__).resolve().parent
FAKE_YTDLP = HERE / "fake_ytdlp.py"

OK_COUNT = 0
FAIL_COUNT = 0


def ok(msg):
    global OK_COUNT
    OK_COUNT += 1
    print(f"  ✔ {msg}", flush=True)


def ko(msg, detail=""):
    global FAIL_COUNT
    FAIL_COUNT += 1
    print(f"  ✘ {msg}" + (f"  ({detail})" if detail else ""), flush=True)


def check(cond, msg, detail=""):
    if cond:
        ok(msg)
    else:
        ko(msg, detail)


def make_wav(path: Path, secs: float = 3.0, freq: int = 440):
    subprocess.run(
        [
            "ffmpeg",
            "-v",
            "error",
            "-y",
            "-f",
            "lavfi",
            "-i",
            f"sine=frequency={freq}:duration={secs}",
            "-ar",
            "44100",
            "-ac",
            "2",
            str(path),
        ],
        check=True,
    )


def make_ogg(path: Path, secs: float = 3.0, title="Pista", artist="Artista", album="Álbum", genre="Indie", lyrics=None):
    cmd = [
        "ffmpeg",
        "-v",
        "error",
        "-y",
        "-f",
        "lavfi",
        "-i",
        f"sine=frequency=440:duration={secs}",
        "-c:a",
        "libvorbis",
        "-metadata",
        f"TITLE={title}",
        "-metadata",
        f"ARTIST={artist}",
        "-metadata",
        f"ALBUM={album}",
        "-metadata",
        f"GENRE={genre}",
    ]
    if lyrics:
        cmd += ["-metadata", f"LYRICS={lyrics}"]
    cmd.append(str(path))
    subprocess.run(cmd, check=True)


def make_mp3(path: Path, secs: float = 2.5, title="Pista", artist="Artista", album="Álbum", genre="Indie", lyrics=None, cover: Path = None):
    cmd = [
        "ffmpeg",
        "-v",
        "error",
        "-y",
        "-f",
        "lavfi",
        "-i",
        f"sine=frequency=440:duration={secs}",
    ]
    if cover:
        cmd += ["-i", str(cover), "-map", "0:a", "-map", "1:v", "-c:v", "mjpeg", "-disposition:v", "attached_pic"]
    cmd += [
        "-c:a",
        "libmp3lame",
        "-b:a",
        "96k",
        "-metadata",
        f"title={title}",
        "-metadata",
        f"artist={artist}",
        "-metadata",
        f"album={album}",
        "-metadata",
        f"genre={genre}",
    ]
    if lyrics:
        cmd += ["-metadata", f"lyrics-spa={lyrics}"]
    cmd.append(str(path))
    subprocess.run(cmd, check=True)


def make_png(path: Path, color: str):
    subprocess.run(
        [
            "ffmpeg",
            "-v",
            "error",
            "-y",
            "-f",
            "lavfi",
            "-i",
            f"color=c={color}:s=96x96",
            "-frames:v",
            "1",
            str(path),
        ],
        check=True,
    )


class FakeServer:
    """Fake local HTTP server for Radio Browser, LRCLIB, RSS podcasts, chapters, cover art, and audio."""

    def __init__(self, assets_dir: Path):
        self.assets_dir = assets_dir
        self.podcast_v2 = False
        self.lrclib_hits = 0
        self.radio_fail = False
        self.user_agents = set()
        outer = self

        class Handler(http.server.BaseHTTPRequestHandler):
            def log_message(self, fmt, *args):
                pass

            def do_GET(self):
                outer.user_agents.add(self.headers.get("User-Agent", ""))
                parsed = urllib.parse.urlparse(self.path)
                qs = urllib.parse.parse_qs(parsed.query)
                p = parsed.path

                if p == "/audio/expired.wav":
                    self.send_response(410)
                    self.end_headers()
                    return
                if p == "/audio/stream.wav":
                    data = (outer.assets_dir / "stream.wav").read_bytes()
                    self.send_response(200)
                    self.send_header("Content-Type", "audio/wav")
                    self.send_header("Content-Length", str(len(data)))
                    self.end_headers()
                    self.wfile.write(data)
                    return
                if p.startswith("/cover/"):
                    fname = p.split("/")[-1]
                    fp = outer.assets_dir / fname
                    if not fp.is_file():
                        fp = outer.assets_dir / "aurora.png"
                    data = fp.read_bytes()
                    self.send_response(200)
                    self.send_header("Content-Type", "image/png")
                    self.send_header("Content-Length", str(len(data)))
                    self.end_headers()
                    self.wfile.write(data)
                    return

                # Radio Browser
                if p.startswith("/json/"):
                    if outer.radio_fail:
                        self.send_response(503)
                        self.end_headers()
                        return
                    if p == "/json/stations/search":
                        country = (qs.get("countrycode", [""])[0] or qs.get("country", [""])[0]).lower()
                        tag = qs.get("tag", [""])[0].lower()
                        stations = [
                            {
                                "stationuuid": "rad-co-1",
                                "name": "Radio Bucaramanga Jazz",
                                "url_resolved": f"{outer.base}/audio/stream.wav",
                                "favicon": f"{outer.base}/cover/mar.png",
                                "tags": "jazz,chill",
                                "country": "Colombia",
                                "countrycode": "CO",
                                "language": "spanish",
                                "codec": "WAV",
                                "bitrate": 192,
                            },
                            {
                                "stationuuid": "rad-es-2",
                                "name": "Onda Electrónica",
                                "url_resolved": f"{outer.base}/audio/stream.wav",
                                "favicon": f"{outer.base}/cover/aurora.png",
                                "tags": "electronic,synth",
                                "country": "Spain",
                                "countrycode": "ES",
                                "language": "spanish",
                                "codec": "MP3",
                                "bitrate": 128,
                            },
                        ]
                        if country:
                            stations = [s for s in stations if country in s["country"].lower() or country == s["countrycode"].lower()]
                        if tag:
                            stations = [s for s in stations if tag in s["tags"].lower()]
                        self._json(stations)
                        return
                    if p == "/json/countries":
                        self._json([{"name": "Colombia", "iso_3166_1": "CO", "stationcount": 42}])
                        return
                    if p == "/json/languages":
                        self._json([{"name": "spanish", "stationcount": 120}])
                        return
                    if p == "/json/tags":
                        self._json([{"name": "jazz", "stationcount": 88}, {"name": "electronic", "stationcount": 70}])
                        return

                # LRCLIB
                if p == "/api/get":
                    outer.lrclib_hits += 1
                    track = qs.get("track_name", [""])[0].lower()
                    if "instrumental" in track:
                        self._json({"instrumental": True})
                    elif "aurora" in track or "luna" in track or "brisa" in track:
                        self._json(
                            {
                                "trackName": track,
                                "syncedLyrics": "[00:00.50]Primera línea de luz\n[00:02.00]Segunda línea en el mar\n",
                                "plainLyrics": "Primera línea de luz\nSegunda línea en el mar\n",
                                "instrumental": False,
                            }
                        )
                    else:
                        self.send_response(404)
                        self.end_headers()
                    return
                if p == "/api/search":
                    outer.lrclib_hits += 1
                    self._json(
                        [
                            {
                                "trackName": "Fallback",
                                "duration": 180.0,
                                "syncedLyrics": "[00:01.00]Letra por búsqueda\n",
                            }
                        ]
                    )
                    return

                # Podcast search + RSS + JSON chapters
                if p == "/podcast/search":
                    self._json(
                        {
                            "results": [
                                {
                                    "collectionName": "Ciencia al Día",
                                    "artistName": "Equipo Ciencia",
                                    "feedUrl": f"{outer.base}/podcast/feed.xml",
                                    "artworkUrl600": f"{outer.base}/cover/mar.png",
                                    "trackCount": 2,
                                    "primaryGenreName": "Ciencia",
                                }
                            ]
                        }
                    )
                    return
                if p == "/podcast/chapters.json":
                    self._json(
                        {
                            "version": "1.2.0",
                            "chapters": [
                                {"startTime": 0, "title": "Apertura"},
                                {"startTime": 1.5, "title": "Tema central"},
                            ],
                        }
                    )
                    return
                if p == "/podcast/feed.xml":
                    extra_ep = ""
                    if outer.podcast_v2:
                        extra_ep = f"""
                        <item>
                          <title>Episodio 2: Novedad espacial</title>
                          <guid>ep-2</guid>
                          <pubDate>Tue, 22 Dec 2026 12:00:00 +0000</pubDate>
                          <itunes:duration>00:04</itunes:duration>
                          <description>00:00 Intro\n00:02 Despegue</description>
                          <enclosure url="{outer.base}/audio/stream.wav" type="audio/wav"/>
                        </item>"""
                    xml = f"""<?xml version="1.0" encoding="UTF-8"?>
                    <rss version="2.0" xmlns:itunes="http://www.itunes.com/dtds/podcast-1.0.dtd"
                         xmlns:psc="http://podlove.org/simple-chapters"
                         xmlns:podcast="https://podcastindex.org/namespace/1.0">
                      <channel>
                        <title>Ciencia al Día</title>
                        <itunes:author>Equipo Ciencia</itunes:author>
                        <description>Conversaciones claras de ciencia.</description>
                        <itunes:image href="{outer.base}/cover/mar.png"/>
                        {extra_ep}
                        <item>
                          <title>Episodio 1: Ondas y sonido</title>
                          <guid>ep-1</guid>
                          <pubDate>Mon, 21 Dec 2026 10:00:00 +0000</pubDate>
                          <itunes:duration>00:04</itunes:duration>
                          <description>Todo sobre el audio.</description>
                          <enclosure url="{outer.base}/audio/stream.wav" type="audio/wav"/>
                          <psc:chapters version="1.2">
                            <psc:chapter start="00:00:00" title="Bienvenida"/>
                            <psc:chapter start="00:00:02" title="Experimento"/>
                          </psc:chapters>
                          <podcast:chapters url="{outer.base}/podcast/chapters.json" type="application/json+chapters"/>
                        </item>
                      </channel>
                    </rss>"""
                    data = xml.encode("utf-8")
                    self.send_response(200)
                    self.send_header("Content-Type", "application/rss+xml; charset=utf-8")
                    self.send_header("Content-Length", str(len(data)))
                    self.end_headers()
                    self.wfile.write(data)
                    return

                self.send_response(404)
                self.end_headers()

            def _json(self, obj):
                data = json.dumps(obj).encode("utf-8")
                self.send_response(200)
                self.send_header("Content-Type", "application/json")
                self.send_header("Content-Length", str(len(data)))
                self.end_headers()
                self.wfile.write(data)

        class ThreadedServer(socketserver.ThreadingMixIn, http.server.HTTPServer):
            daemon_threads = True

        self.srv = ThreadedServer(("127.0.0.1", 0), Handler)
        port = self.srv.server_address[1]
        self.base = f"http://127.0.0.1:{port}"
        self.thread = threading.Thread(target=self.srv.serve_forever, daemon=True)
        self.thread.start()

    def close(self):
        self.srv.shutdown()
        self.srv.server_close()


class TalkClient:
    """JSON-line client connected to `nakar music listen`."""

    def __init__(self, env):
        self.proc = subprocess.Popen(
            [NAKAR, "music", "listen"],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            bufsize=1,
            env=env,
        )
        self.seq = 0
        self.events = []
        self.chunks = {}
        self.responses = {}
        self.lock = threading.Condition()
        self.t = threading.Thread(target=self._reader, daemon=True)
        self.t.start()

    def _reader(self):
        for line in self.proc.stdout:
            line = line.strip()
            if not line:
                continue
            try:
                msg = json.loads(line)
            except Exception:
                continue
            with self.lock:
                if "event" in msg and "id" not in msg:
                    self.events.append(msg)
                elif "id" in msg:
                    rid = msg["id"]
                    if "chunk" in msg and "ok" not in msg and "error" not in msg:
                        self.chunks.setdefault(rid, []).append(msg["chunk"])
                    else:
                        self.responses[rid] = msg
                self.lock.notify_all()

    def send_async(self, op, **kwargs):
        self.seq += 1
        rid = self.seq
        req = {"id": rid, "do": op, **kwargs}
        self.proc.stdin.write(json.dumps(req) + "\n")
        self.proc.stdin.flush()
        return rid

    def cancel(self, rid):
        self.proc.stdin.write(json.dumps({"id": rid, "cancel": True}) + "\n")
        self.proc.stdin.flush()

    def wait_resp(self, rid, timeout=12.0):
        deadline = time.monotonic() + timeout
        with self.lock:
            while rid not in self.responses:
                rem = deadline - time.monotonic()
                if rem <= 0:
                    raise TimeoutError(f"No response for id={rid}")
                self.lock.wait(rem)
            return self.responses.pop(rid), self.chunks.pop(rid, [])

    def ask(self, op, timeout=12.0, **kwargs):
        rid = self.send_async(op, **kwargs)
        return self.wait_resp(rid, timeout=timeout)

    def wait_event(self, pred, timeout=6.0):
        deadline = time.monotonic() + timeout
        with self.lock:
            while True:
                for ev in self.events:
                    if pred(ev):
                        return ev
                rem = deadline - time.monotonic()
                if rem <= 0:
                    return None
                self.lock.wait(rem)

    def close(self):
        try:
            self.proc.stdin.close()
        except Exception:
            pass
        try:
            self.proc.wait(timeout=3)
        except Exception:
            self.proc.kill()


def daemon_pid(runtime_dir: Path):
    # Find the `nakar music serve` process using the lock in XDG_RUNTIME_DIR
    lock_file = runtime_dir / "nakar" / "music.lock"
    if not lock_file.exists():
        return None
    target_ino = lock_file.stat().st_ino
    for entry in Path("/proc").iterdir():
        if not entry.name.isdigit():
            continue
        try:
            cmd = (entry / "cmdline").read_bytes()
            if b"music\x00serve" not in cmd:
                continue
            for fd in (entry / "fd").iterdir():
                try:
                    if fd.stat().st_ino == target_ino:
                        return int(entry.name)
                except Exception:
                    pass
        except Exception:
            pass
    return None


def read_rss_mb(pid: int) -> float:
    for line in Path(f"/proc/{pid}/status").read_text().splitlines():
        if line.startswith("VmRSS:"):
            return int(line.split()[1]) / 1024.0
    return 0.0


def read_cpu_ticks(pid: int) -> int:
    parts = Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[1].split()
    return int(parts[11]) + int(parts[12])


def run_all():
    with tempfile.TemporaryDirectory(prefix="nakar-music-test-") as td:
        root = Path(td)
        home = root / "home"
        music_dir = home / "Música"
        lists_dir = music_dir / "Listas"
        rt = root / "run"
        cfg = root / "cfg"
        state = root / "state"
        cache = root / "cache"
        assets = root / "assets"
        for d in [music_dir, lists_dir, rt, cfg, state, cache, assets]:
            d.mkdir(parents=True, exist_ok=True)
        os.chmod(rt, 0o700)

        # Prepare audio material and cover art
        cover_a = assets / "aurora.png"
        cover_b = assets / "mar.png"
        make_png(cover_a, "#e84a5f")
        make_png(cover_b, "#2a9d8f")
        make_wav(assets / "stream.wav", secs=3.0, freq=520)

        song1 = music_dir / "01 - Sol de Mañana.ogg"
        song2 = music_dir / "02 - Nube Gris.mp3"
        song3 = music_dir / "03 - Eco del Viento.mp3"
        make_ogg(
            song1,
            secs=3.0,
            title="Sol de Mañana",
            artist="Estrella Local",
            album="Amanecer",
            genre="Indie",
            lyrics="[00:00.20]Sale el sol en el equipo\n[00:01.00]Sin salir a internet\n",
        )
        shutil.copyfile(cover_a, music_dir / "cover.png")
        # .lrc file next to song2 to verify Music does NOT read external .lrc files
        make_mp3(song2, secs=4.0, title="Nube Gris", artist="Estrella Local", album="Amanecer", genre="Indie", cover=cover_b)
        (music_dir / "02 - Nube Gris.lrc").write_text("[00:00.10]NO DEBE LEERSE ESTE LRC\n", encoding="utf-8")
        make_mp3(song3, secs=3.0, title="Eco del Viento", artist="Otro Grupo", album="Montaña", genre="Folk", cover=cover_a)

        # A previous local .m3u8 playlist (from Reproductor) to verify reuse
        (lists_dir / "Clasicas.m3u8").write_text("#EXTM3U\n../01 - Sol de Mañana.ogg\n", encoding="utf-8")

        # File dragged outside `~/Música`
        extra_song = root / "suelta.mp3"
        make_mp3(extra_song, secs=1.5, title="Pista Arrastrada", artist="Carpeta Externa", album="Suelta", genre="Rock")

        srv = FakeServer(assets)
        ytdlp_state = root / "ytdlp-state.json"

        env = os.environ.copy()
        env.update(
            {
                "HOME": str(home),
                "XDG_RUNTIME_DIR": str(rt),
                "XDG_CONFIG_HOME": str(cfg),
                "XDG_STATE_HOME": str(state),
                "XDG_CACHE_HOME": str(cache),
                "NAKAR_MUSIC_SINK": "fakesink",
                "PULSE_SERVER": "unix:/nonexistent",
                "PIPEWIRE_REMOTE": "/nonexistent",
                "DBUS_SYSTEM_BUS_ADDRESS": "unix:path=/nonexistent",
                "NAKAR_MUSIC_YTDLP": str(FAKE_YTDLP),
                "FAKE_HTTP_BASE": srv.base,
                "FAKE_YTDLP_STATE": str(ytdlp_state),
                "NAKAR_MUSIC_RADIO_URL": srv.base,
                "NAKAR_MUSIC_LRCLIB_URL": srv.base,
                "NAKAR_MUSIC_PODCAST_SEARCH_URL": f"{srv.base}/podcast/search",
                "NAKAR_MUSIC_IDLE_SECS": "2",
                "NAKAR_MUSIC_NO_MPRIS": "1",
            }
        )

        # ── 1. Startup, socket permissions, two clients, and local sync ──
        print("== 1. Service, socket, and local library ==")
        c1 = TalkClient(env)
        c2 = TalkClient(env)
        r, _ = c1.ask("subscribe")
        check(r.get("ok"), "client 1 connects and subscribes")
        r2, _ = c2.ask("subscribe")
        check(r2.get("ok"), "client 2 connects simultaneously")

        sock = rt / "nakar" / "music.sock"
        check(sock.exists(), "socket exists at XDG_RUNTIME_DIR/nakar/music.sock")
        check((stat.S_IMODE(sock.stat().st_mode) & 0o077) == 0, "private user-only socket (0600)")
        check((stat.S_IMODE(sock.parent.stat().st_mode) & 0o077) == 0, "user-only socket directory (0700)")

        # Second `serve` instance exits cleanly without breaking the active one
        dup = subprocess.run([NAKAR, "music", "serve"], env=env, timeout=5)
        check(dup.returncode == 0, "second serve instance exits without conflict")

        r, _ = c1.ask("local_rescan")
        check(r.get("ok") and r["data"]["total"] == 3, "local scan finds all 3 songs", str(r))

        r, _ = c1.ask("playlists_list")
        check(any(p["title"] == "Clasicas" for p in r["data"]["playlists"]), "reuses .m3u8 playlists from library")

        # ── 2. GStreamer playback, gapless, crossfade, EQ, ReplayGain, speed, latency ──
        print("== 2. GStreamer playback, gapless, crossfade, EQ, and metrics ==")
        r, _ = c1.ask("library_tracks", section="local", offset=0, limit=10)
        locales = r["data"]["items"]
        check(len(locales) == 3, "local pagination returns all 3 tracks")

        r, _ = c1.ask("play_list", items=locales, start=0, sourceName="Prueba Local", sourceId="local:test")
        check(r.get("ok") and r["data"]["status"] in ("playing", "loading"), "plays local playlist with fakesink")
        # Client 2 also receives the state event
        ev2 = c2.wait_event(lambda e: e.get("event") == "state" and e["data"].get("status") == "playing", timeout=4)
        check(ev2 is not None, "segundo cliente recibe estado sincronizado")

        time.sleep(0.7)
        r_st, _ = c1.ask("snapshot")
        pos1 = r_st["data"]["state"]["posMs"]
        check(pos1 > 150, f"position advances while playing ({pos1} ms)")

        # Measure next-track skip latency (< 150 ms)
        t0 = time.monotonic()
        r_next, _ = c1.ask("next")
        dt_next_ms = (time.monotonic() - t0) * 1000.0
        check(
            r_next.get("ok") and r_next["data"]["currentIndex"] == 1 and dt_next_ms < 150,
            f"skip to next in queue in {dt_next_ms:.1f} ms (< 150 ms)",
            str(r_next),
        )

        # Velocidad, EQ, ReplayGain, salidas
        r_rate, _ = c1.ask("set_rate", rate=1.5)
        check(r_rate.get("ok") and abs(r_rate["data"]["audio"]["rate"] - 1.5) < 0.01, "velocidad 1.5× aplicada")
        r_eq, _ = c1.ask("set_eq", enabled=True, preset="rock")
        check(r_eq.get("ok") and r_eq["data"]["eqEnabled"] and r_eq["data"]["eqBands"][0] > 4.0, "10-band equalizer with rock preset")
        r_rg, _ = c1.ask("set_replaygain", mode="album", preamp=1.5)
        check(r_rg.get("ok") and r_rg["data"]["replayGain"] == "album", "ReplayGain album mode")
        r_out, _ = c1.ask("list_outputs")
        check(r_out.get("ok") and len(r_out["data"]["outputs"]) >= 1, "lists audio outputs")
        r_seek, _ = c1.ask("seek", posMs=600)
        check(r_seek.get("ok") and r_seek["data"]["posMs"] == 600, "salto (seek) a 600 ms")

        # Measure RAM and CPU of the daemon playing in steady state (1× speed, flat EQ, no ReplayGain)
        c1.ask("set_rate", rate=1.0)
        c1.ask("set_eq", enabled=False, preset="flat")
        c1.ask("set_replaygain", mode="off", preamp=0.0)
        c1.ask("seek", posMs=100)
        time.sleep(0.3)
        pid = daemon_pid(rt)
        check(pid is not None, f"proceso demonio localizado (pid={pid})")
        rss_mb = read_rss_mb(pid) if pid else 999.0
        check(rss_mb < 60.0, f"memoria sonando {rss_mb:.1f} MB (< 60 MB)")
        hz = os.sysconf("SC_CLK_TCK")
        t_a = read_cpu_ticks(pid)
        time.sleep(2.0)
        t_b = read_cpu_ticks(pid)
        cpu_pct = ((t_b - t_a) / (hz * 2.0)) * 100.0
        check(cpu_pct < 2.0, f"CPU sonando {cpu_pct:.2f} % (< 2 %)")

        # Gapless transition (crossfade 0): track 0 → automatically moves to track 1
        c1.ask("set_crossfade", ms=0)
        c1.ask("play_list", items=locales[:2], start=0, sourceName="Gapless")
        c1.ask("seek", posMs=2400)
        ev_gap = c1.wait_event(
            lambda e: e.get("event") == "state" and e["data"].get("sourceName") == "Gapless" and e["data"].get("currentIndex") == 1,
            timeout=5.0,
        )
        check(ev_gap is not None, "gapless transition moves to track 2")

        # Optional crossfade transition (crossfade 450 ms)
        c1.ask("set_crossfade", ms=450)
        c1.ask("play_list", items=locales[:2], start=0, sourceName="Fundido")
        c1.ask("seek", posMs=2100)
        ev_cf = c1.wait_event(
            lambda e: e.get("event") == "state" and e["data"].get("sourceName") == "Fundido" and e["data"].get("currentIndex") == 1,
            timeout=5.0,
        )
        check(ev_cf is not None, "optional crossfade smoothly switches to track 2")
        c1.ask("set_crossfade", ms=0)

        # ── 3. Four sources, progressive search, cancellation, and fault isolation ──
        print("== 3. Search across all sources, fault isolation, and recovery ==")
        t0 = time.monotonic()
        r_s, chunks = c1.ask("search", q="Aurora")
        check(r_s.get("ok") and len(chunks) == 4, f"progressive search returned 4 chunks ({len(chunks)})")
        by_src = {c["source"]: c for c in chunks}
        check(len(by_src["line"]["songs"]) >= 2, "online source (yt-dlp) returns songs")
        check(len(by_src["line"]["albums"]) >= 1 and len(by_src["line"]["playlists"]) >= 1 and len(by_src["line"]["artists"]) >= 1, "online source returns albums, playlists, and artists")
        check(len(by_src["radio"]["radios"]) >= 1, "fuente radio (Radio Browser) devuelve emisoras")
        check(len(by_src["podcast"]["podcasts"]) >= 1, "fuente podcast devuelve canales")

        # Open artist and public online playlist
        art = by_src["line"]["artists"][0]
        r_art, _ = c1.ask("open_artist", targetId=art["id"], source="line", uri=art["uri"])
        check(r_art.get("ok") and len(r_art["data"]["tracks"]) == 2, "opens online artist")
        pl_pub = by_src["line"]["playlists"][0]
        r_plp, _ = c1.ask("open_playlist", targetId=pl_pub["id"], source="line", uri=pl_pub["uri"])
        check(r_plp.get("ok") and len(r_plp["data"]["tracks"]) == 2, "opens public online playlist")

        # Automatic recovery on expired link (HTTP 410 on 1st try → refreshes yt-dlp → plays!)
        exp_track = [s for s in by_src["line"]["songs"] if s["id"] == "line:yt_expire_3"][0]
        c1.events.clear()
        r_exp, _ = c1.ask("play_track", track=exp_track, sourceName="Recuperación")
        check(r_exp.get("ok"), "requests playing track whose first link expired")
        ev_rec = c1.wait_event(
            lambda e: e.get("event") == "position" and e["data"].get("posMs", 0) > 100,
            timeout=6.0,
        )
        check(ev_rec is not None, "automatically recovers from expired link and plays")

        # Fault isolation: yt-dlp fails with 429 / broken JSON, the other sources keep responding
        ytdlp_state.write_text(json.dumps({"mode": "broken"}))
        r_br, chunks_br = c1.ask("search", q="Sol")
        by_br = {c["source"]: c for c in chunks_br}
        check(
            by_br["line"].get("error") is not None
            and by_br["line"]["error"]["code"] == "format"
            and len(by_br["local"]["songs"]) >= 1
            and len(by_br["radio"]["radios"]) >= 1,
            "with broken yt-dlp, local and radio continue and online failure is reported",
            str(r_br),
        )
        ytdlp_state.write_text(json.dumps({"mode": "ratelimit"}))
        r_rl, chunks_rl = c1.ask("search", q="Sol2")
        by_rl = {c["source"]: c for c in chunks_rl}
        check(by_rl["line"]["error"]["code"] == "rate_limit", "detects 429 rate_limit in yt-dlp")
        ytdlp_state.write_text(json.dumps({"mode": "ok"}))

        # Cancel mid slow search
        rid_slow = c1.send_async("search", q="SLOW_QUERY")
        time.sleep(0.25)
        c1.cancel(rid_slow)
        t_c = time.monotonic()
        r_canc, _ = c1.wait_resp(rid_slow, timeout=3.0)
        check(
            not r_canc.get("ok") and r_canc.get("code") == "cancelled" and (time.monotonic() - t_c) < 1.5,
            "canceling mid-way through a slow search stops immediately",
            str(r_canc),
        )

        # ── 4. Radios (country/language/genre) and Podcasts (RSS, chapters, progress, and new episodes) ──
        print("== 4. Filtered radios and RSS Podcasts with chapters and progress ==")
        r_rf, _ = c1.ask("radio_facets")
        check(r_rf.get("ok") and len(r_rf["data"]["countries"]) >= 1 and len(r_rf["data"]["tags"]) >= 1, "radio facets (country, language, genre)")
        r_rb, _ = c1.ask("radio_browse", country="CO", tag="jazz")
        check(r_rb.get("ok") and len(r_rb["data"]["stations"]) == 1 and r_rb["data"]["stations"][0]["country"] == "Colombia", "filter radios by country and genre")
        rad = r_rb["data"]["stations"][0]
        c1.ask("radio_save", station=rad, saved=True)
        r_rplay, _ = c1.ask("play_track", track=rad, sourceName="Radios")
        check(r_rplay.get("ok") and r_rplay["data"]["live"] is True, "plays live radio station")

        # Podcast: subscribe, Podlove + JSON chapters, save progress and resume, detect new episodes
        r_ps, _ = c1.ask("podcast_subscribe", url=f"{srv.base}/podcast/feed.xml")
        pod = r_ps["data"]["podcast"]
        check(r_ps.get("ok") and pod["title"] == "Ciencia al Día" and len(pod["episodes"]) == 1, "suscribe podcast RSS")
        ep1 = pod["episodes"][0]
        check(len(ep1["chapters"]) == 2 and ep1["chapters"][1]["title"] == "Experimento", "reads Podlove chapters from RSS")
        r_ch, _ = c1.ask("podcast_chapters", url=ep1["chaptersUrl"])
        check(r_ch.get("ok") and len(r_ch["data"]["chapters"]) == 2, "reads Podcasting 2.0 JSON chapters")
        c1.ask("podcast_progress", podcastId=pod["id"], episodeId=ep1["id"], posMs=1200, durMs=4000, completed=False)
        r_ep_play, _ = c1.ask("play_track", track=ep1, sourceName=pod["title"])
        check(r_ep_play.get("ok") and r_ep_play["data"]["posMs"] == 1200, "podcast resumes where it left off (1200 ms)", str(r_ep_play))
        c1.ask("pause")

        srv.podcast_v2 = True
        r_ref, _ = c1.ask("podcast_refresh")
        check(r_ref.get("ok") and r_ref["data"]["newEpisodes"] == 1, "detects new episodes in subscribed podcasts")

        # ── 5. Lyrics (embedded without .lrc + LRCLIB with cache) ──
        print("== 5. Synced lyrics and cache ==")
        r_l1, _ = c1.ask("get_lyrics", title="Sol de Mañana", artist="Estrella Local", path=str(song1))
        check(r_l1.get("ok") and r_l1["data"]["synced"] and r_l1["data"]["source"] == "file", "reads embedded lyrics from local file")
        r_l2, _ = c1.ask("get_lyrics", title="Nube Gris", artist="Estrella Local", path=str(song2))
        check(not any("NO DEBE LEERSE" in ln["text"] for ln in r_l2["data"]["lines"]), "ignora archivos .lrc externos")
        hits_before = srv.lrclib_hits
        r_l3, _ = c1.ask("get_lyrics", title="Luna Roja", artist="Aurora Boreal", durMs=4000)
        check(r_l3.get("ok") and r_l3["data"]["synced"] and len(r_l3["data"]["lines"]) == 2, "fetches synced lyrics from LRCLIB")
        hits_after = srv.lrclib_hits
        r_l4, _ = c1.ask("get_lyrics", title="Luna Roja", artist="Aurora Boreal", durMs=4000)
        check(r_l4.get("ok") and srv.lrclib_hits == hits_after and hits_after > hits_before, "second lyrics request is served from cache")

        # ── 6. Own library, mixed playlists, undo, export and import Spotify CSV ──
        print("== 6. Own library, mixed playlists, undo, and import ==")
        online_song = by_src["line"]["songs"][0]
        c1.ask("toggle_like", track=locales[0], liked=True)
        c1.ask("toggle_like", track=online_song, liked=True)
        c1.ask("toggle_follow", kind="artist", item=art, followed=True)

        r_pl, _ = c1.ask("playlist_create", name="Mixta Total", items=[locales[0], online_song, rad, ep1])
        pl_id = r_pl["data"]["id"]
        check(r_pl.get("ok") and len(r_pl["data"]["items"]) == 4, "creates mixed playlist with all 4 sources")
        r_mv, _ = c1.ask("playlist_move", **{"playlistId": pl_id, "from": 0, "to": 2})
        check(r_mv.get("ok") and r_mv["data"]["playlist"]["items"][2]["id"] == locales[0]["id"] and r_mv["data"]["canUndo"], "reordena lista propia")
        r_un, _ = c1.ask("playlist_undo", playlistId=pl_id)
        check(r_un.get("ok") and r_un["data"]["playlist"]["items"][0]["id"] == locales[0]["id"] and r_un["data"]["canRedo"], "undoes change in custom playlist")
        r_re, _ = c1.ask("playlist_redo", playlistId=pl_id)
        check(r_re.get("ok") and r_re["data"]["playlist"]["items"][2]["id"] == locales[0]["id"], "redoes change in custom playlist")
        r_so, _ = c1.ask("playlist_sort", playlistId=pl_id, by="title")
        check(r_so.get("ok"), "sorts custom playlist by title")

        exp_m3u = root / "export.m3u8"
        exp_csv = root / "export.csv"
        c1.ask("playlist_export", playlistId=pl_id, format="m3u", to=str(exp_m3u))
        c1.ask("playlist_export", playlistId=pl_id, format="csv", to=str(exp_csv))
        check(exp_m3u.is_file() and "#EXTM3U" in exp_m3u.read_text(), "exporta lista a M3U8")
        check(exp_csv.is_file() and "title,artist,album" in exp_csv.read_text(), "exporta lista a CSV")

        # Import CSV exported from another service (Exportify/Spotify style)
        spot_csv = root / "spotify_export.csv"
        spot_csv.write_text(
            "Track URI,Track Name,Artist Name(s),Album Name,Duration (ms)\n"
            "spotify:track:1,Sol de Mañana,Estrella Local,Amanecer,1800\n"
            "spotify:track:2,Instant Crush,Daft Punk,Random Access Memories,338000\n",
            encoding="utf-8",
        )
        r_imp, imp_chunks = c1.ask("playlist_import", path=str(spot_csv), name="Desde Spotify", resolveOnline=True)
        check(
            r_imp.get("ok")
            and r_imp["data"]["matched"] == 2
            and r_imp["data"]["playlist"]["items"][0]["source"] == "local"
            and r_imp["data"]["playlist"]["items"][1]["source"] == "line"
            and len(imp_chunks) >= 2,
            "imports CSV playlist from another service (matches local + resolves online with progress)",
            str(r_imp),
        )

        # Drag external file
        r_drop, _ = c1.ask("local_add_paths", paths=[str(extra_song)], action="playlist", playlistId=pl_id)
        check(r_drop.get("ok") and r_drop["data"]["added"] == 1, "adds file dragged from outside Music")

        # ── 7. On-computer recommendations, cover art, and offline mode ──
        print("== 7. Local recommendations, cover art with colors, and offline mode ==")
        r_home, _ = c1.ask("home")
        check(
            r_home.get("ok")
            and len(r_home["data"]["mixes"]) >= 1
            and len(r_home["data"]["continuePodcasts"]) >= 1
            and len(r_home["data"]["newEpisodes"]) >= 1,
            "home with daily mixes, continue listening, and new releases",
            str(r_home.get("data", {}).keys()),
        )
        r_sim, _ = c1.ask("similar_tracks", track=locales[0])
        check(r_sim.get("ok") and len(r_sim["data"]["items"]) >= 1, "recommendations for similar songs on the device")
        r_radseed, _ = c1.ask("play_radio_seed", track=locales[0])
        check(r_radseed.get("ok") and r_radseed["data"]["queueLen"] >= 2, "radio seeded from a song")

        r_cov, _ = c1.ask("cover_info", url=f"{srv.base}/cover/aurora.png")
        check(
            r_cov.get("ok") and Path(r_cov["data"]["file"]).is_file() and len(r_cov["data"]["colors"]) == 3,
            "cover art cache and extraction of 3 dominant colors",
            str(r_cov),
        )

        # Offline mode: warns and keeps offering the local library
        c1.ask("offline_mode", offline=True)
        r_off, chunks_off = c1.ask("search", q="Sol")
        by_off = {c["source"]: c for c in chunks_off}
        check(
            r_off["data"]["offline"] is True
            and len(by_off["local"]["songs"]) >= 1
            and by_off["line"]["error"]["code"] == "offline",
            "offline: warns and keeps offering local music",
        )
        c1.ask("offline_mode", offline=False)

        # Check generic User-Agent (no personal data)
        check(all(ua in ("nakar", "") for ua in srv.user_agents), f"generic User-Agent in all requests: {srv.user_agents}")

        # ── 8. Persistence on window close and ALWAYS restoring paused + auto-shutdown ──
        print("== 8. Paused persistence, keep playing without window, and auto-shutdown ==")
        c1.ask("play_list", items=locales, start=1, sourceName="Persistente")
        time.sleep(0.4)
        c1.ask("seek", posMs=700)
        # Close both clients while playing: the service MUST keep playing!
        c1.close()
        c2.close()
        time.sleep(0.6)
        st_cli = subprocess.run([NAKAR, "music", "state"], env=env, capture_output=True, text=True, timeout=5)
        st_json = json.loads(st_cli.stdout.strip())
        check(st_json["data"]["state"]["status"] == "playing", "keeps playing even when all windows are closed")

        # Pause and wait > IDLE_SECS (2 s): the daemon must shut down on its own!
        subprocess.run([NAKAR, "music", "pause"], env=env, check=True, stdout=subprocess.DEVNULL)
        time.sleep(2.8)
        check(daemon_pid(rt) is None, "service shuts down automatically when idle and paused")

        # Reopen: the queue comes back where it was, PAUSED (never auto-plays!)
        c3 = TalkClient(env)
        r_rest, _ = c3.ask("snapshot")
        st_rest = r_rest["data"]["state"]
        check(
            st_rest["status"] == "paused"
            and st_rest["currentIndex"] == 1
            and st_rest["sourceName"] == "Persistente"
            and st_rest["posMs"] >= 600,
            f"on restart restores queue and position ({st_rest['posMs']} ms) ALWAYS paused",
            str(st_rest),
        )
        c3.ask("shutdown")
        c3.close()
        for _ in range(30):
            if daemon_pid(rt) is None:
                break
            time.sleep(0.05)

        # ── 9. MPRIS2 on private session D-Bus ──
        print("== 9. MPRIS2 on private session bus ==")
        mpris_env = env.copy()
        mpris_env["NAKAR_MUSIC_NO_MPRIS"] = "0"
        mpris_env["NAKAR_MUSIC_IDLE_SECS"] = "20"
        mpris_script = f"""
import json, subprocess, time, os
p = subprocess.Popen([{NAKAR!r}, "music", "listen"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
def ask(obj):
    p.stdin.write(json.dumps(obj) + "\\n"); p.stdin.flush()
    while True:
        l = p.stdout.readline()
        if not l: break
        d = json.loads(l)
        if d.get("id") == obj["id"] and ("ok" in d or "error" in d):
            return d
ask({{"id": 1, "do": "local_rescan"}})
tracks = ask({{"id": 2, "do": "library_tracks", "section": "local", "offset": 0, "limit": 5}})["data"]["items"]
ask({{"id": 3, "do": "play_list", "items": tracks, "start": 0, "sourceName": "MPRIS"}})
time.sleep(0.5)
ident = subprocess.check_output(["busctl", "--user", "get-property", "org.mpris.MediaPlayer2.nakar.music", "/org/mpris/MediaPlayer2", "org.mpris.MediaPlayer2", "Identity"], text=True).strip()
status1 = subprocess.check_output(["busctl", "--user", "get-property", "org.mpris.MediaPlayer2.nakar.music", "/org/mpris/MediaPlayer2", "org.mpris.MediaPlayer2.Player", "PlaybackStatus"], text=True).strip()
subprocess.check_call(["busctl", "--user", "call", "org.mpris.MediaPlayer2.nakar.music", "/org/mpris/MediaPlayer2", "org.mpris.MediaPlayer2.Player", "Pause"])
time.sleep(0.25)
status2 = subprocess.check_output(["busctl", "--user", "get-property", "org.mpris.MediaPlayer2.nakar.music", "/org/mpris/MediaPlayer2", "org.mpris.MediaPlayer2.Player", "PlaybackStatus"], text=True).strip()
subprocess.check_call(["busctl", "--user", "call", "org.mpris.MediaPlayer2.nakar.music", "/org/mpris/MediaPlayer2", "org.mpris.MediaPlayer2.Player", "Next"])
time.sleep(0.25)
meta = subprocess.check_output(["busctl", "--user", "get-property", "org.mpris.MediaPlayer2.nakar.music", "/org/mpris/MediaPlayer2", "org.mpris.MediaPlayer2.Player", "Metadata"], text=True).strip()
ask({{"id": 9, "do": "shutdown"}})
p.stdin.close(); p.wait(timeout=3)
print(json.dumps({{"ident": ident, "status1": status1, "status2": status2, "meta": meta}}))
"""
        dbus_conf = root / "dbus-session.conf"
        dbus_conf.write_text(
            '<!DOCTYPE busconfig PUBLIC "-//freedesktop//DTD D-Bus Bus Configuration 1.0//EN" '
            '"http://www.freedesktop.org/standards/dbus/1.0/busconfig.dtd">'
            "<busconfig><type>session</type>"
            f"<listen>unix:tmpdir={rt}</listen>"
            '<policy context="default">'
            '<allow send_destination="*" eavesdrop="true"/>'
            '<allow eavesdrop="true"/><allow own="*"/>'
            "</policy></busconfig>\n",
            encoding="utf-8",
        )
        mpris_run = subprocess.run(
            ["dbus-run-session", f"--config-file={dbus_conf}", "--", "python3", "-c", mpris_script],
            env=mpris_env,
            capture_output=True,
            text=True,
            timeout=15,
        )
        if mpris_run.returncode == 0 and mpris_run.stdout.strip():
            md = json.loads(mpris_run.stdout.strip().splitlines()[-1])
            check('Music' in md["ident"] or r'M\303\272sica' in md["ident"], "MPRIS Identity = Música", md["ident"])
            check('Playing' in md["status1"] and 'Paused' in md["status2"], "MPRIS Pause cambia Playing → Paused", str(md))
            check('Nube Gris' in md["meta"] and 'file://' in md["meta"], "MPRIS Next updates metadata and local file:// cover art", md["meta"][:160])
        else:
            ko("MPRIS2 in dbus-run-session", mpris_run.stderr[-300:])

        # ── 10. Performance with 50 000 tracks ──
        print("== 10. Library with 50 000 tracks ==")
        # Write a 50 000-track cache directly for the `home/Música` directory
        import hashlib
        key = f"{music_dir}\n".encode("utf-8")
        bib_cache = cache / "nakar" / "library" / f"music-{hashlib.md5(key).hexdigest()}.json"
        bib_cache.parent.mkdir(parents=True, exist_ok=True)
        genres = ["Indie", "Rock", "Pop", "Electrónica", "Jazz", "Folk", "Clásica", "Latina"]
        items_50k = [
            {
                "path": f"/musica/art{i % 500}/alb{i % 2500}/pista_{i}.mp3",
                "name": f"pista_{i}.mp3",
                "dir": f"/musica/art{i % 500}/alb{i % 2500}",
                "title": f"Canción Número {i}" if i != 42424 else "Perla Escondida Especial",
                "artist": f"Artista {i % 500}",
                "album": f"Álbum {i % 2500}",
                "albumArtist": f"Artista {i % 500}",
                "track": (i % 15) + 1,
                "disc": 1,
                "year": 2000 + (i % 26),
                "genre": genres[i % len(genres)],
                "dur": 180000 + (i % 120) * 1000,
                "size": 4000000,
                "mtime": 1700000000000 + i,
                "cover": "",
            }
            for i in range(50000)
        ]
        bib_cache.write_text(json.dumps(items_50k), encoding="utf-8")

        # Start with an empty slow-scan dir without overwriting the cache (we use a clean session with the cache ready)
        env50 = env.copy()
        rt50 = root / "run50"
        rt50.mkdir(mode=0o700)
        env50["XDG_RUNTIME_DIR"] = str(rt50)
        env50["NAKAR_MUSIC_IDLE_SECS"] = "20"
        env50["NAKAR_MUSIC_SKIP_BOOT_SCAN"] = "1"
        c50 = TalkClient(env50)
        # Wait for an immediate reply (before any rescan finishes; better to check load and search time)
        # Note: since `music_dir` exists, the background thread will rescan; to test real 50k in memory without touching 50k inodes,
        # we measure right after loading the cache or leave a separate subdir:
        r50_snap, _ = c50.ask("snapshot")
        t_q = time.monotonic()
        r50_find, _ = c50.ask("library_tracks", section="local", q="Perla Escondida", offset=0, limit=20)
        dt_find_ms = (time.monotonic() - t_q) * 1000.0
        t_p = time.monotonic()
        r50_page, _ = c50.ask("library_tracks", section="local", sort="title", offset=25000, limit=100)
        dt_page_ms = (time.monotonic() - t_p) * 1000.0
        pid50 = daemon_pid(rt50)
        rss50 = read_rss_mb(pid50) if pid50 else 0.0
        total50 = r50_page["data"]["total"]
        check(
            total50 == 50000 or r50_snap["data"]["counts"]["local"] == 50000,
            f"carga 50 000 canciones (total={total50}, snap={r50_snap['data']['counts']['local']})",
        )
        check(
            len(r50_find["data"]["items"]) == 1 and dt_find_ms < 150,
            f"search across 50,000 songs in {dt_find_ms:.1f} ms",
            str(r50_find),
        )
        check(
            len(r50_page["data"]["items"]) == 100 and dt_page_ms < 250,
            f"sorting and pagination across 50,000 songs in {dt_page_ms:.1f} ms (RSS={rss50:.1f} MB)",
        )
        c50.ask("shutdown")
        c50.close()
        srv.close()

    print(f"\nMusic engine result: {OK_COUNT} passed, {FAIL_COUNT} failed")
    sys.exit(1 if FAIL_COUNT else 0)


if __name__ == "__main__":
    run_all()

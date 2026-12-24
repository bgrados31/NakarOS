#!/usr/bin/env python3
"""Fake yt-dlp for tests: mimics searches, albums, artists, public playlists,
stream resolution, expired links, slowness, rate limiting, and broken JSON."""
import json
import os
import sys
import time

BASE = os.environ.get("FAKE_HTTP_BASE", "http://127.0.0.1:18999")
STATE = os.environ.get("FAKE_YTDLP_STATE", "/tmp/fake-ytdlp-state.json")
MODE = os.environ.get("FAKE_YTDLP_MODE", "ok")


def load_state():
    try:
        with open(STATE, "r", encoding="utf-8") as f:
            return json.load(f)
    except Exception:
        return {"resolves": {}}


def save_state(st):
    try:
        with open(STATE, "w", encoding="utf-8") as f:
            json.dump(st, f)
    except Exception:
        pass


def main():
    args = sys.argv[1:]
    # Check that cookies are never used and a generic User-Agent is sent
    if "--cookies" in args or "--cookies-from-browser" in args:
        sys.stderr.write("ERROR: prohibido usar cookies\n")
        sys.exit(2)

    target = args[-1] if args else ""
    st = load_state()
    mode = st.get("mode", MODE)

    if mode == "fail" or "ERR_FAIL" in target:
        sys.stderr.write("ERROR: online service unavailable\n")
        sys.exit(1)
    if mode == "broken" or "ERR_BROKEN" in target:
        sys.stdout.write("{json roto sin cerrar")
        sys.exit(0)
    if mode == "ratelimit" or "ERR_429" in target:
        sys.stderr.write("ERROR: HTTP Error 429: Too Many Requests\n")
        sys.exit(1)
    if mode == "slow" or "SLOW_QUERY" in target:
        time.sleep(5.0)
    if "ERR_OFFLINE" in target:
        sys.stderr.write("ERROR: Unable to download webpage: Temporary failure in name resolution\n")
        sys.exit(1)

    if target.startswith("ytsearch"):
        _, q = target.split(":", 1)
        q_low = q.lower()
        entries = [
            {
                "_type": "url",
                "id": "yt_aurora_1",
                "title": "Luna Roja - Aurora Boreal",
                "channel": "Aurora Boreal",
                "channel_id": "UC_AURORA_1",
                "channel_url": "https://example.test/channel/UC_AURORA_1",
                "album": "Noche Polar",
                "duration": 4.0,
                "url": "https://example.test/watch?v=yt_aurora_1",
                "thumbnails": [{"url": f"{BASE}/cover/aurora.png", "width": 320, "height": 320}],
            },
            {
                "_type": "url",
                "id": "yt_breeze_2",
                "title": "Brisa del Sur - Mar abierto",
                "channel": "Mar abierto",
                "channel_id": "UC_SEA_2",
                "channel_url": "https://example.test/channel/UC_SEA_2",
                "album": "Horizonte",
                "duration": 3.5,
                "url": "https://example.test/watch?v=yt_breeze_2",
                "thumbnails": [{"url": f"{BASE}/cover/mar.png", "width": 320, "height": 320}],
            },
            {
                "_type": "url",
                "id": "yt_expire_3",
                "title": "Señal Caduca - Prueba Red",
                "channel": "Prueba Red",
                "channel_id": "UC_PROBE_3",
                "channel_url": "https://example.test/channel/UC_PROBE_3",
                "duration": 4.0,
                "url": "https://example.test/watch?v=yt_expire_3",
                "thumbnails": [{"url": f"{BASE}/cover/aurora.png", "width": 320, "height": 320}],
            },
        ]
        # If searching for a specific Spotify-export track, return an exact match
        if "instant crush" in q_low:
            entries = [
                {
                    "_type": "url",
                    "id": "yt_instant_crush",
                    "title": "Daft Punk - Instant Crush",
                    "artist": "Daft Punk",
                    "album": "Random Access Memories",
                    "channel": "Daft Punk",
                    "channel_id": "UC_DAFT",
                    "duration": 338.0,
                    "url": "https://example.test/watch?v=yt_instant_crush",
                    "thumbnails": [{"url": f"{BASE}/cover/aurora.png", "width": 320, "height": 320}],
                }
            ]
        out = {
            "_type": "playlist",
            "id": q,
            "title": q,
            "entries": entries,
            "playlists": [
                {
                    "id": "PL_PUBLIC_1",
                    "title": "Éxitos del Norte",
                    "channel": "Curador Público",
                    "url": "https://example.test/playlist?list=PL_PUBLIC_1",
                    "playlist_count": 2,
                    "thumbnails": [{"url": f"{BASE}/cover/mar.png", "width": 320, "height": 320}],
                }
            ],
            "albums": [
                {
                    "id": "ALB_NIGHT_1",
                    "title": "Noche Polar Album",
                    "artist": "Aurora Boreal",
                    "url": "https://example.test/playlist?list=ALB_NIGHT_1",
                    "playlist_count": 2,
                    "thumbnails": [{"url": f"{BASE}/cover/aurora.png", "width": 320, "height": 320}],
                }
            ],
        }
        print(json.dumps(out))
        return

    if "/playlist?" in target or "/channel/" in target:
        is_chan = "/channel/" in target
        out = {
            "_type": "playlist",
            "id": "UC_AURORA_1" if is_chan else "PL_PUBLIC_1",
            "title": "Aurora Boreal" if is_chan else "Éxitos del Norte",
            "channel": "Aurora Boreal" if is_chan else "Curador Público",
            "thumbnails": [{"url": f"{BASE}/cover/aurora.png", "width": 320, "height": 320}],
            "entries": [
                {
                    "_type": "url",
                    "id": "yt_aurora_1",
                    "title": "Luna Roja",
                    "artist": "Aurora Boreal",
                    "album": "Noche Polar",
                    "duration": 4.0,
                    "url": "https://example.test/watch?v=yt_aurora_1",
                    "thumbnails": [{"url": f"{BASE}/cover/aurora.png", "width": 320, "height": 320}],
                },
                {
                    "_type": "url",
                    "id": "yt_breeze_2",
                    "title": "Brisa del Sur",
                    "artist": "Mar abierto",
                    "album": "Horizonte",
                    "duration": 3.5,
                    "url": "https://example.test/watch?v=yt_breeze_2",
                    "thumbnails": [{"url": f"{BASE}/cover/mar.png", "width": 320, "height": 320}],
                },
            ],
        }
        print(json.dumps(out))
        return

    # Direct audio stream resolution (`-f bestaudio ... -J <url>`)
    resolves = st.setdefault("resolves", {})
    n = resolves.get(target, 0) + 1
    resolves[target] = n
    save_state(st)

    if "yt_expire_3" in target and n == 1:
        # First time returns a link that replies 403/410 (expired) to test auto-recovery
        stream_url = f"{BASE}/audio/expired.wav"
    else:
        stream_url = f"{BASE}/audio/stream.wav"

    out = {
        "id": target.split("=")[-1],
        "title": "Canción en línea",
        "duration": 4.0,
        "url": stream_url,
        "is_live": False,
        "expires_in": 1800,
        "http_headers": {"User-Agent": "nakar"},
    }
    print(json.dumps(out))


if __name__ == "__main__":
    main()

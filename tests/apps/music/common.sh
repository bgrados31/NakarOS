# Isolated environment for Music UI tests: no real audio (fakesink) or real internet.
mkdir -p "$HOME/Música" "$HOME/bin"
cp -a "$F/musica/"* "$HOME/Música/"

export XDG_MUSIC_DIR="$HOME/Música"
export NAKAR_MUSIC_SINK=fakesink
export PULSE_SERVER=unix:/nonexistent
export PIPEWIRE_REMOTE=/nonexistent
export NAKAR_MUSIC_NO_MPRIS=1
export NAKAR_MUSIC_IDLE_SECS=15
export GST_PLUGIN_SYSTEM_PATH_1_0
GST_PLUGIN_SYSTEM_PATH_1_0=$(cat "$F/gst_path")

# Fake local HTTP server for radios, podcasts, LRCLIB and cover art (without holding stdout/stderr)
cat >"$HOME/fake_srv.py" <<'PY'
import http.server, json, pathlib, sys

port_file = pathlib.Path(sys.argv[1])
covers = pathlib.Path(sys.argv[2])

class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def send_json(self, obj):
        b = json.dumps(obj).encode()
        self.send_response(200); self.send_header("Content-Type", "application/json"); self.send_header("Content-Length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self):
        p = self.path
        base = f"http://127.0.0.1:{self.server.server_port}"
        if p.startswith("/cover/"):
            f = covers / p.split("/")[-1]
            b = f.read_bytes() if f.is_file() else b""
            self.send_response(200 if b else 404); self.send_header("Content-Type", "image/jpeg"); self.send_header("Content-Length", str(len(b))); self.end_headers(); self.wfile.write(b)
        elif p.startswith("/json/stations/search"):
            self.send_json([
                {"stationuuid": "r1", "name": "Radio Marea FM", "url_resolved": f"{base}/audio/live", "country": "Spain", "language": "spanish", "tags": "indie,pop", "bitrate": 128, "codec": "MP3", "favicon": f"{base}/cover/mar.jpg"},
                {"stationuuid": "r2", "name": "Jazz Nocturno", "url_resolved": f"{base}/audio/live", "country": "Spain", "language": "spanish", "tags": "jazz,chill", "bitrate": 192, "codec": "MP3", "favicon": f"{base}/cover/brisa.jpg"},
            ])
        elif p.startswith("/json/countries"):
            self.send_json([{"name": "Spain", "iso_3166_1": "ES", "stationcount": 200}, {"name": "Mexico", "iso_3166_1": "MX", "stationcount": 150}])
        elif p.startswith("/json/languages"):
            self.send_json([{"name": "spanish", "stationcount": 300}])
        elif p.startswith("/json/tags"):
            self.send_json([{"name": "indie", "stationcount": 120}, {"name": "jazz", "stationcount": 90}, {"name": "rock", "stationcount": 80}])
        elif p.startswith("/podcast/search"):
            self.send_json({"results": [{"collectionName": "Ciencia al Día", "artistName": "Radio Ciencia", "feedUrl": f"{base}/podcast/feed.xml", "artworkUrl600": f"{base}/cover/bosque.jpg", "trackCount": 2, "primaryGenreName": "Ciencia"}]})
        elif p.startswith("/podcast/feed.xml"):
            xml = f'''<?xml version="1.0" encoding="UTF-8"?>
<rss version="2.0" xmlns:itunes="http://www.itunes.com/dtds/podcast-1.0.dtd" xmlns:psc="http://podlove.org/simple-chapters">
<channel><title>Ciencia al Día</title><itunes:author>Radio Ciencia</itunes:author><description>Divulgación diaria.</description>
<itunes:image href="{base}/cover/bosque.jpg"/>
<item><title>El sonido del espacio</title><guid>ep1</guid><enclosure url="{base}/audio/live" type="audio/mpeg"/>
<itunes:duration>12:30</itunes:duration><pubDate>Tue, 22 Dec 2026 10:00:00 +0000</pubDate>
<psc:chapters><psc:chapter start="00:00:00" title="Introducción"/><psc:chapter start="00:04:00" title="Ondas en el vacío"/></psc:chapters></item>
</channel></rss>'''.encode()
            self.send_response(200); self.send_header("Content-Type", "application/rss+xml"); self.send_header("Content-Length", str(len(xml))); self.end_headers(); self.wfile.write(xml)
        elif p.startswith("/api/get") or p.startswith("/api/search"):
            self.send_json({"syncedLyrics": "[00:00.00] Amanece sobre el mar en calma\n[00:01.20] Las olas pintan luces de nácar\n[00:02.40] Todo suena claro en la mañana\n[00:03.60] Sin prisa y sin ruido de fondo\n[00:04.80] Sigue el ritmo hasta el final"})
        else:
            self.send_response(404); self.end_headers()

srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H)
port_file.write_text(str(srv.server_port))
srv.serve_forever()
PY
python3 "$HOME/fake_srv.py" "$HOME/fake_server_port" "$F/caratulas" >/dev/null 2>&1 </dev/null &
FAKE_SRV_PID=$!
for _ in $(seq 1 40); do [[ -s "$HOME/fake_server_port" ]] && break; sleep 0.05; done
FAKE_PORT=$(cat "$HOME/fake_server_port")
export NAKAR_MUSIC_RADIO_URL="http://127.0.0.1:${FAKE_PORT}"
export NAKAR_MUSIC_PODCAST_SEARCH_URL="http://127.0.0.1:${FAKE_PORT}/podcast/search"
export NAKAR_MUSIC_LRCLIB_URL="http://127.0.0.1:${FAKE_PORT}"
export NAKAR_MUSIC_YTDLP="$HOME/bin/fake-ytdlp"

cat >"$HOME/bin/fake-ytdlp" <<EOF
#!/usr/bin/env python3
import json, sys
print(json.dumps({
    "entries": [
        {"id": "yt1", "title": "Luna Azul", "artist": "Cielo Norte", "album": "Noche", "duration": 210, "thumbnail": "http://127.0.0.1:${FAKE_PORT}/cover/mar.jpg", "url": "https://www.youtube.com/watch?v=yt1"}
    ]
}))
EOF
chmod +x "$HOME/bin/fake-ytdlp"

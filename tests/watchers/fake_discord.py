#!/usr/bin/env python3
"""A fake Discord for the voice rows' QA: its local RPC socket (the subset discord-voice.py uses) and the StreamKit
token endpoint, so no test ever reaches a real Discord or the Internet.
  fake_discord.py <ipc socket> <control fifo> <token port> [--deny]
The control fifo takes lines: `speak <id>`, `stop <id>`, `join <id> <name>`, `leave <id>`, `move <channel id|none>`.
Every request is logged to <ipc socket>.log as one JSON line (the QA checks AUTHORIZE asks with prompt `none`)."""
import http.server, json, os, socket, struct, sys, threading

SOCK, FIFO, PORT = sys.argv[1], sys.argv[2], int(sys.argv[3])
DENY = "--deny" in sys.argv
ME = {"id": "1", "username": "lucia", "global_name": "Lucia"}
CHANNELS = {"100": {"id": "100", "name": "General", "people": {"1": "Lucia", "2": "Valentina", "3": "Sebas"}},
            "200": {"id": "200", "name": "Partida", "people": {"1": "Lucia", "4": "Camilo"}},
            "300": {"id": "300", "name": "", "people": {"1": "Lucia", "6": "Mariana"}}}     # a private call (DM): no name
selected = "100"
conn = None
subs = set()                        # (evt, channel id or "")
lock = threading.Lock()
log = open(SOCK + ".log", "a", buffering=1)


def frame(c, op, data):
    body = json.dumps(data).encode()
    c.sendall(struct.pack("<II", op, len(body)) + body)


def channel(cid):
    ch = CHANNELS.get(cid)
    if not ch:
        return None
    return {"id": ch["id"], "name": ch["name"], "voice_states": [
        {"nick": name if uid != "1" else "", "user": {"id": uid, "username": name.lower(), "global_name": name}}
        for uid, name in ch["people"].items()]}


def dispatch(evt, data, cid=""):
    with lock:
        if conn and ((evt, cid) in subs):
            frame(conn, 1, {"cmd": "DISPATCH", "evt": evt, "data": data})


def serve(c):
    global conn, selected
    def exact(n):
        buf = b""
        while len(buf) < n:
            part = c.recv(n - len(buf))
            if not part:
                raise ConnectionError
            buf += part
        return buf
    try:
        while True:
            op, n = struct.unpack("<II", exact(8))
            msg = json.loads(exact(n))
            log.write(json.dumps({"op": op, **msg}) + "\n")
            if op == 0:
                with lock:
                    conn = c
                frame(c, 1, {"cmd": "DISPATCH", "evt": "READY", "data": {"v": 1}})
                continue
            cmd, args, nonce = msg.get("cmd"), msg.get("args") or {}, msg.get("nonce")
            reply = {"cmd": cmd, "nonce": nonce, "data": {}}
            if cmd == "AUTHORIZE":
                reply = ({"cmd": cmd, "nonce": nonce, "evt": "ERROR", "data": {"code": 5000, "message": "OAuth2 Error: access_denied"}}
                         if DENY else {"cmd": cmd, "nonce": nonce, "data": {"code": "c0de"}})
            elif cmd == "AUTHENTICATE":
                reply["data"] = {"user": ME} if args.get("access_token") == "tok" else None
                if reply["data"] is None:
                    reply = {"cmd": cmd, "nonce": nonce, "evt": "ERROR", "data": {"code": 4009, "message": "Invalid token"}}
            elif cmd == "GET_SELECTED_VOICE_CHANNEL":
                reply["data"] = channel(selected)
            elif cmd == "GET_CHANNEL":
                reply["data"] = channel(args.get("channel_id"))
            elif cmd in ("SUBSCRIBE", "UNSUBSCRIBE"):
                key = (msg.get("evt"), args.get("channel_id", ""))
                with lock:
                    (subs.add if cmd == "SUBSCRIBE" else subs.discard)(key)
                reply["data"] = {"evt": msg.get("evt")}
            with lock:
                frame(c, 1, reply)
    except (ConnectionError, OSError):
        with lock:
            if conn is c:
                conn = None
                subs.clear()


def control():
    global selected
    while True:
        with open(FIFO) as f:
            for line in f:
                w = line.split()
                if not w:
                    continue
                if w[0] in ("speak", "stop"):
                    dispatch("SPEAKING_START" if w[0] == "speak" else "SPEAKING_STOP", {"user_id": w[1], "channel_id": selected}, selected)
                elif w[0] == "join":
                    CHANNELS[selected]["people"][w[1]] = " ".join(w[2:])
                    dispatch("VOICE_STATE_CREATE", {"nick": "", "user": {"id": w[1], "username": w[2].lower(), "global_name": " ".join(w[2:])}}, selected)
                elif w[0] == "leave":
                    CHANNELS[selected]["people"].pop(w[1], None)
                    dispatch("VOICE_STATE_DELETE", {"user": {"id": w[1]}}, selected)
                elif w[0] == "move":
                    selected = None if w[1] == "none" else w[1]
                    dispatch("VOICE_CHANNEL_SELECT", {"channel_id": selected, "guild_id": "9"})


class Token(http.server.BaseHTTPRequestHandler):
    def do_POST(self):
        body = json.loads(self.rfile.read(int(self.headers.get("Content-Length", 0))) or b"{}")
        log.write(json.dumps({"token": body}) + "\n")
        ok = body.get("code") == "c0de"
        self.send_response(200 if ok else 400)
        self.send_header("Content-Type", "application/json")
        self.end_headers()
        self.wfile.write(json.dumps({"access_token": "tok"} if ok else {"error": "invalid_grant"}).encode())

    def log_message(self, *a):
        pass


if os.path.exists(SOCK):
    os.unlink(SOCK)
if not os.path.exists(FIFO):
    os.mkfifo(FIFO)
srv = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
srv.bind(SOCK)
srv.listen(4)
threading.Thread(target=control, daemon=True).start()
threading.Thread(target=http.server.HTTPServer(("127.0.0.1", PORT), Token).serve_forever, daemon=True).start()
while True:
    c, _ = srv.accept()
    threading.Thread(target=serve, args=(c,), daemon=True).start()

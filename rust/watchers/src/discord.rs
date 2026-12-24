//! Watcher `discord` (replaces `discord-voice.py`).
//!
//! Tracks the Discord voice channel via the local RPC socket
//! (`$XDG_RUNTIME_DIR/discord-ipc-N` or `VALORANT_DISCORD_IPC`) and prints one
//! sorted JSON line per state change for `Voice.qml`.
//!
//! Honors `VALORANT_DISCORD_IPC` and `VALORANT_DISCORD_TOKEN_URL` for tests
//! against `fake_discord.py`, and exits if its parent dies (`PR_SET_PDEATHSIG`).

use std::collections::{BTreeMap, VecDeque};
use std::env;
use std::io::{self, Read, Write};
use std::net::TcpStream;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::Serialize;
use serde_json::{Value, json};

const CLIENT_ID: &str = "207646673902501888";
const SCOPES: &[&str] = &["rpc", "messages.read", "rpc.notifications.read"];
const DEFAULT_TOKEN_URL: &str = "https://streamkit.discord.com/overlay/token";
const CHANNEL_EVENTS: &[&str] = &[
    "SPEAKING_START",
    "SPEAKING_STOP",
    "VOICE_STATE_CREATE",
    "VOICE_STATE_UPDATE",
    "VOICE_STATE_DELETE",
];

#[derive(Debug, Clone, Serialize)]
struct StateDiscord {
    // Fields in alphabetical order to match `json.dumps(..., sort_keys=True)`.
    channel: String,
    me: String,
    speaking: Vec<String>,
    state: String,
    users: BTreeMap<String, String>,
}

impl Default for StateDiscord {
    fn default() -> Self {
        Self {
            channel: String::new(),
            me: String::new(),
            speaking: Vec::new(),
            state: "off".to_string(),
            users: BTreeMap::new(),
        }
    }
}

struct Emitter {
    state: StateDiscord,
    said: Option<String>,
}

impl Emitter {
    fn new() -> Self {
        Self {
            state: StateDiscord::default(),
            said: None,
        }
    }

    fn say(&mut self) -> io::Result<()> {
        let line = serde_json::to_string(&self.state).unwrap_or_default();
        if self.said.as_deref() != Some(line.as_str()) {
            let mut out = io::stdout().lock();
            out.write_all(line.as_bytes())?;
            out.write_all(b"\n")?;
            out.flush()?;
            self.said = Some(line);
        }
        Ok(())
    }
}

enum ErrorRpc {
    Connection(String),
    Permission(String),
    Other(String),
}

impl ErrorRpc {
    fn message(&self) -> &str {
        match self {
            Self::Connection(m) | Self::Permission(m) | Self::Other(m) => m,
        }
    }

    fn is_connection(&self) -> bool {
        matches!(self, Self::Connection(_))
    }
}

struct Rpc {
    stream: UnixStream,
    events: VecDeque<Value>,
    seq: u64,
}

impl Rpc {
    fn connect(path: &str) -> Result<Self, ErrorRpc> {
        let stream = UnixStream::connect(path).map_err(|e| ErrorRpc::Connection(e.to_string()))?;
        let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
        let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));
        Ok(Self {
            stream,
            events: VecDeque::new(),
            seq: 0,
        })
    }

    fn send(&mut self, op: u32, data: &Value) -> Result<(), ErrorRpc> {
        let payload = serde_json::to_vec(data).map_err(|e| ErrorRpc::Other(e.to_string()))?;
        let mut header = [0u8; 8];
        header[..4].copy_from_slice(&op.to_le_bytes());
        header[4..8].copy_from_slice(&(payload.len() as u32).to_le_bytes());
        self.stream
            .write_all(&header)
            .and_then(|_| self.stream.write_all(&payload))
            .map_err(|e| ErrorRpc::Connection(e.to_string()))
    }

    fn read_exact(&mut self, n: usize) -> Result<Vec<u8>, ErrorRpc> {
        let mut buf = vec![0u8; n];
        let mut read = 0;
        while read < n {
            match self.stream.read(&mut buf[read..]) {
                Ok(0) => {
                    let why = "Discord closed the connection"; // untranslated
                    return Err(ErrorRpc::Connection(why.to_string()));
                }
                Ok(k) => read += k,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(ErrorRpc::Connection(e.to_string())),
            }
        }
        Ok(buf)
    }

    fn read(&mut self) -> Result<Value, ErrorRpc> {
        loop {
            let head = self.read_exact(8)?;
            let op = u32::from_le_bytes([head[0], head[1], head[2], head[3]]);
            let n = u32::from_le_bytes([head[4], head[5], head[6], head[7]]) as usize;
            let raw = self.read_exact(n)?;
            let data: Value = if raw.is_empty() {
                json!({})
            } else {
                serde_json::from_slice(&raw).map_err(|e| ErrorRpc::Other(e.to_string()))?
            };
            if op == 3 {
                // Ping -> Pong with the same payload.
                self.send(4, &data)?;
                continue;
            }
            if op == 2 {
                let msg = data
                    .get("message")
                    .and_then(Value::as_str)
                    .unwrap_or("closed")
                    .to_string();
                return Err(ErrorRpc::Connection(msg));
            }
            return Ok(data);
        }
    }

    fn call(
        &mut self,
        cmd: &str,
        args: Value,
        evt: Option<&str>,
        delay_segs: u64,
    ) -> Result<Value, ErrorRpc> {
        self.seq += 1;
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let nonce = format!("nakar-{}-{}-{}", std::process::id(), self.seq, ts);
        let mut msg = json!({
            "cmd": cmd,
            "args": args,
            "nonce": nonce,
        });
        if let Some(e) = evt
            && let Some(obj) = msg.as_object_mut()
        {
            obj.insert("evt".to_string(), Value::String(e.to_string()));
        }

        self.send(1, &msg)?;
        let _ = self
            .stream
            .set_read_timeout(Some(Duration::from_secs(delay_segs)));
        let result = loop {
            match self.read() {
                Ok(data) => {
                    if data.get("nonce").and_then(Value::as_str) == Some(nonce.as_str()) {
                        if data.get("evt").and_then(Value::as_str) == Some("ERROR") {
                            let err = data
                                .get("data")
                                .and_then(|d| d.get("message"))
                                .and_then(Value::as_str)
                                .unwrap_or("error")
                                .to_string();
                            break Err(ErrorRpc::Permission(err));
                        }
                        break Ok(data.get("data").cloned().unwrap_or(Value::Null));
                    }
                    self.events.push_back(data);
                }
                Err(e) => break Err(e),
            }
        };
        let _ = self.stream.set_read_timeout(None);
        result
    }
}

fn paths_sockets() -> Vec<String> {
    if let Ok(path) = env::var("VALORANT_DISCORD_IPC")
        && !path.is_empty()
    {
        return vec![path];
    }
    let run = env::var("XDG_RUNTIME_DIR")
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| {
            // SAFETY: getuid has no preconditions.
            let uid = unsafe { libc::getuid() };
            format!("/run/user/{uid}")
        });
    let bases = [
        run.clone(),
        format!("{run}/app/com.discordapp.Discord"),
        format!("{run}/snap.discord"),
        "/tmp".to_string(),
    ];
    let mut out = Vec::new();
    for base in bases {
        for i in 0..10 {
            let path = format!("{base}/discord-ipc-{i}");
            if Path::new(&path).exists() {
                out.push(path);
            }
        }
    }
    out
}

fn name_of(vs: &Value) -> String {
    let nick = vs
        .get("nick")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty());
    let u = vs.get("user");
    let global = u
        .and_then(|u| u.get("global_name"))
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty());
    let user = u
        .and_then(|u| u.get("username"))
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty());
    nick.or(global).or(user).unwrap_or("Jugador").to_string()
}

fn request_token(rpc: &mut Rpc, emitter: &mut Emitter) -> Result<Option<String>, ErrorRpc> {
    emitter.state.state = "auth".to_string();
    let _ = emitter.say();

    let resp = match rpc.call(
        "AUTHORIZE",
        json!({
            "client_id": CLIENT_ID,
            "scopes": SCOPES,
            "prompt": "none",
        }),
        None,
        180,
    ) {
        Ok(d) => d,
        Err(ErrorRpc::Permission(_)) => {
            emitter.state.state = "denied".to_string();
            let _ = emitter.say();
            return Ok(None);
        }
        Err(e) => return Err(e),
    };

    let code = resp
        .get("code")
        .and_then(Value::as_str)
        .ok_or_else(|| ErrorRpc::Other("missing code in AUTHORIZE".to_string()))?; // untranslated

    let url = env::var("VALORANT_DISCORD_TOKEN_URL")
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| DEFAULT_TOKEN_URL.to_string());
    let payload = serde_json::to_string(&json!({ "code": code }))
        .map_err(|e| ErrorRpc::Other(e.to_string()))?;

    let resp_json = post_json(&url, &payload)?;
    let tok = resp_json
        .get("access_token")
        .and_then(Value::as_str)
        .ok_or_else(|| ErrorRpc::Other("falta access_token".to_string()))?; // untranslated
    Ok(Some(tok.to_string()))
}

fn post_json(url: &str, payload: &str) -> Result<Value, ErrorRpc> {
    if let Some(rest) = url.strip_prefix("http://") {
        return plain_http_post(rest, payload);
    }
    // For real HTTPS use, delegate to `curl` without adding TLS dependencies.
    let output = Command::new("curl")
        .args([
            "-fsS",
            "--max-time",
            "15",
            "-H",
            "Content-Type: application/json", // untranslated
            "-A",
            "ryoku-valorant",
            "-d",
            payload,
            url,
        ])
        .stderr(Stdio::piped())
        .output()
        .map_err(|e| ErrorRpc::Other(e.to_string()))?;
    if !output.status.success() {
        return Err(ErrorRpc::Other(format!(
            "HTTP error: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        )));
    }
    serde_json::from_slice(&output.stdout).map_err(|e| ErrorRpc::Other(e.to_string()))
}

fn plain_http_post(without_scheme: &str, payload: &str) -> Result<Value, ErrorRpc> {
    let (authority, path) = match without_scheme.find('/') {
        Some(pos) => (&without_scheme[..pos], &without_scheme[pos..]),
        None => (without_scheme, "/"),
    };
    let addr = if authority.contains(':') {
        authority.to_string()
    } else {
        format!("{authority}:80")
    };

    let mut tcp = TcpStream::connect(&addr).map_err(|e| ErrorRpc::Other(e.to_string()))?;
    let _ = tcp.set_read_timeout(Some(Duration::from_secs(15)));
    let _ = tcp.set_write_timeout(Some(Duration::from_secs(15)));

    let request = format!(
        // untranslated
        "POST {path} HTTP/1.1\r\nHost: {authority}\r\nContent-Type: application/json\r\nUser-Agent: nakar\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
        payload.len()
    );
    tcp.write_all(request.as_bytes())
        .map_err(|e| ErrorRpc::Other(e.to_string()))?;

    let mut response = Vec::new();
    tcp.read_to_end(&mut response)
        .map_err(|e| ErrorRpc::Other(e.to_string()))?;

    let sep = response
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or_else(|| ErrorRpc::Other("respuesta HTTP incompleta".to_string()))?; // untranslated
    let headers = String::from_utf8_lossy(&response[..sep]);
    let status = headers
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|c| c.parse::<u16>().ok())
        .unwrap_or(0);
    if !(200..300).contains(&status) {
        return Err(ErrorRpc::Other(format!("HTTP {status}")));
    }

    let mut body = &response[sep + 4..];
    let chunked = headers.lines().any(|l| {
        l.to_ascii_lowercase()
            .contains("transfer-encoding: chunked")
    });
    let decoded;
    if chunked {
        decoded = decode_chunked(body);
        body = &decoded;
    }
    serde_json::from_slice(body).map_err(|e| ErrorRpc::Other(e.to_string()))
}

fn decode_chunked(mut data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    while let Some(pos) = data.windows(2).position(|w| w == b"\r\n") {
        let size_hex = String::from_utf8_lossy(&data[..pos]);
        let size =
            usize::from_str_radix(size_hex.split(';').next().unwrap_or("").trim(), 16).unwrap_or(0);
        data = &data[pos + 2..];
        if size == 0 || data.len() < size {
            break;
        }
        out.extend_from_slice(&data[..size]);
        data = &data[size..];
        if data.starts_with(b"\r\n") {
            data = &data[2..];
        }
    }
    out
}

fn join(
    rpc: &mut Rpc,
    emitter: &mut Emitter,
    channel: Option<&Value>,
    previous: Option<&str>,
) -> Result<Option<String>, ErrorRpc> {
    if let Some(old) = previous {
        for evt in CHANNEL_EVENTS {
            let _ = rpc.call("UNSUBSCRIBE", json!({ "channel_id": old }), Some(evt), 10);
        }
    }

    let Some(channel) = channel.filter(|v| v.is_object()) else {
        emitter.state.state = "ready".to_string();
        emitter.state.channel.clear();
        emitter.state.users.clear();
        emitter.state.speaking.clear();
        let _ = emitter.say();
        return Ok(None);
    };

    let cid = channel
        .get("id")
        .and_then(Value::as_str)
        .ok_or_else(|| ErrorRpc::Other("missing channel id".to_string()))? // untranslated
        .to_string();

    for evt in CHANNEL_EVENTS {
        rpc.call("SUBSCRIBE", json!({ "channel_id": cid }), Some(evt), 10)?;
    }

    let mut users = BTreeMap::new();
    if let Some(list) = channel.get("voice_states").and_then(Value::as_array) {
        for vs in list {
            if let Some(uid) = vs
                .get("user")
                .and_then(|u| u.get("id"))
                .and_then(Value::as_str)
            {
                users.insert(uid.to_string(), name_of(vs));
            }
        }
    }

    emitter.state.state = "ready".to_string();
    emitter.state.channel = channel
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    emitter.state.users = users;
    emitter.state.speaking.clear();
    let _ = emitter.say();
    Ok(Some(cid))
}

fn handle(
    rpc: &mut Rpc,
    emitter: &mut Emitter,
    ev: &Value,
    current: Option<String>,
) -> Result<Option<String>, ErrorRpc> {
    let kind = ev.get("evt").and_then(Value::as_str).unwrap_or("");
    let data = ev.get("data").unwrap_or(&Value::Null);

    match kind {
        "SPEAKING_START" => {
            if let Some(uid) = data.get("user_id").and_then(Value::as_str)
                && !uid.is_empty()
                && !emitter.state.speaking.iter().any(|u| u == uid)
            {
                emitter.state.speaking.push(uid.to_string());
                let _ = emitter.say();
            }
        }
        "SPEAKING_STOP" => {
            let uid = data.get("user_id").and_then(Value::as_str).unwrap_or("");
            emitter.state.speaking.retain(|u| u != uid);
            let _ = emitter.say();
        }
        "VOICE_STATE_CREATE" | "VOICE_STATE_UPDATE" => {
            if let Some(uid) = data
                .get("user")
                .and_then(|u| u.get("id"))
                .and_then(Value::as_str)
                && !uid.is_empty()
            {
                emitter.state.users.insert(uid.to_string(), name_of(data));
                let _ = emitter.say();
            }
        }
        "VOICE_STATE_DELETE" => {
            let uid = data
                .get("user")
                .and_then(|u| u.get("id"))
                .and_then(Value::as_str)
                .unwrap_or("");
            emitter.state.users.remove(uid);
            emitter.state.speaking.retain(|u| u != uid);
            let _ = emitter.say();
        }
        "VOICE_CHANNEL_SELECT" => {
            let channel = match data.get("channel_id").and_then(Value::as_str) {
                Some(cid) if !cid.is_empty() => {
                    Some(rpc.call("GET_CHANNEL", json!({ "channel_id": cid }), None, 10)?)
                }
                _ => None,
            };
            return join(rpc, emitter, channel.as_ref(), current.as_deref());
        }
        _ => {}
    }
    Ok(current)
}

pub fn main(_args: &[String]) -> i32 {
    if !crate::die_with_parent() {
        return 0;
    }

    let mut emitter = Emitter::new();
    let mut rpc: Option<Rpc> = None;
    for path in paths_sockets() {
        if let Ok(mut cand) = Rpc::connect(&path)
            && cand
                .send(0, &json!({ "v": 1, "client_id": CLIENT_ID }))
                .is_ok()
            && cand
                .read()
                .ok()
                .and_then(|v| {
                    v.get("evt")
                        .and_then(Value::as_str)
                        .map(ToString::to_string)
                })
                .as_deref()
                == Some("READY")
        {
            rpc = Some(cand);
            break;
        }
    }

    let Some(mut rpc) = rpc else {
        emitter.state.state = "off".to_string();
        let _ = emitter.say();
        return 1;
    };

    let flow = (|| -> Result<i32, ErrorRpc> {
        let Some(tok) = request_token(&mut rpc, &mut emitter)? else {
            return Ok(0);
        };
        let auth = rpc.call("AUTHENTICATE", json!({ "access_token": tok }), None, 10)?;
        let me = auth
            .get("user")
            .and_then(|u| u.get("id"))
            .and_then(Value::as_str)
            .ok_or_else(|| ErrorRpc::Other("missing user.id in AUTHENTICATE".to_string()))? // untranslated
            .to_string();
        emitter.state.me = me;
        let _ = emitter.say();

        rpc.call("SUBSCRIBE", json!({}), Some("VOICE_CHANNEL_SELECT"), 10)?;
        let initial_channel = rpc.call("GET_SELECTED_VOICE_CHANNEL", json!({}), None, 10)?;
        let mut current = join(&mut rpc, &mut emitter, Some(&initial_channel), None)?;

        loop {
            while let Some(ev) = rpc.events.pop_front() {
                current = handle(&mut rpc, &mut emitter, &ev, current)?;
            }
            let ev = rpc.read()?;
            if ev.get("cmd").and_then(Value::as_str) == Some("DISPATCH") {
                current = handle(&mut rpc, &mut emitter, &ev, current)?;
            }
        }
    })();

    match flow {
        Ok(code) => code,
        Err(e) => {
            emitter.state.state = if e.is_connection() { "off" } else { "error" }.to_string();
            emitter.state.speaking.clear();
            let _ = emitter.say();
            eprintln!("discord-voice: {}", e.message());
            1
        }
    }
}

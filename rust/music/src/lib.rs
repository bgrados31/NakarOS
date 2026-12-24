//! NakarOS own Music engine (`nakar music …`).
//! - `nakar music serve`: persistent background service on `$XDG_RUNTIME_DIR/nakar/music.sock`
//! - `nakar music listen`: line-delimited JSON bridge for `Parts/Talk.qml`
//! - `nakar music state|toggle|pause|play|next|previous|volume|search|queue|stop|quit|…`

mod audio;
mod library;
mod lyrics;
mod model;
mod mpris;
mod network;
mod recommend;
mod server;
mod sources;

use nakar_language::t;
use serde_json::{Value as V, json};
use std::env;
use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

pub fn main(args: &[String]) -> i32 {
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_IGN);
    }
    let Some((sub, rest)) = args.split_first() else {
        print_usage();
        return 2;
    };
    match sub.as_str() {
        "serve" => server::serve(),
        "listen" => bridge_listen(),
        "state" => direct_command(json!({"id": 1, "do": "snapshot"})),
        "toggle" => direct_command(json!({"id": 1, "do": "toggle"})),
        "pause" => direct_command(json!({"id": 1, "do": "pause"})),
        "play" => {
            if let Some(arg) = rest.first() {
                if arg.starts_with("http://") || arg.starts_with("https://") {
                    direct_command(json!({"id": 1, "do": "open_url", "url": arg}))
                } else {
                    direct_command(
                        json!({"id": 1, "do": "local_add_paths", "paths": rest, "action": "play"}),
                    )
                }
            } else {
                direct_command(json!({"id": 1, "do": "resume"}))
            }
        }
        "next" => direct_command(json!({"id": 1, "do": "next"})),
        "previous" => direct_command(json!({"id": 1, "do": "prev"})),
        "stop" => direct_command(json!({"id": 1, "do": "stop"})),
        "queue" => direct_command(json!({"id": 1, "do": "get_queue"})),
        "volume" => {
            let Some(v) = rest.first().and_then(|s| s.parse::<f64>().ok()) else {
                eprintln!("Usage: nakar music volume 0..100 (or 0.0..1.0)");
                return 2;
            };
            let norm = if v > 1.0 { v / 100.0 } else { v };
            direct_command(json!({"id": 1, "do": "set_volume", "volume": norm}))
        }
        "silence" => {
            let m = rest
                .first()
                .is_none_or(|s| matches!(s.as_str(), "1" | "si" | "sí" | "true" | "on")); // untranslated
            direct_command(json!({"id": 1, "do": "set_mute", "muted": m}))
        }
        "search" => {
            let q = rest.join(" ");
            if q.trim().is_empty() {
                eprintln!("Usage: nakar music search TEXT");
                return 2;
            }
            direct_command_with_chunks(json!({"id": 1, "do": "search", "q": q}))
        }
        "request" => {
            let Some(raw) = rest.first() else {
                eprintln!("Usage: nakar music request '{{...}}'");
                return 2;
            };
            match serde_json::from_str::<V>(raw) {
                Ok(mut v) => {
                    if v.get("id").is_none() {
                        v["id"] = json!(1);
                    }
                    direct_command_with_chunks(v)
                }
                Err(_) => {
                    eprintln!("Invalid JSON");
                    2
                }
            }
        }
        "quit" => {
            // Do not start the service just to shut it down.
            if let Ok(mut st) = UnixStream::connect(server::path_socket()) {
                let _ = writeln!(st, r#"{{"id":1,"do":"shutdown"}}"#);
                let _ = st.flush();
                let mut line = String::new();
                let mut rd = BufReader::new(st);
                let _ = rd.read_line(&mut line);
                if !line.is_empty() {
                    print!("{line}");
                }
                0
            } else {
                println!(r#"{{"ok":true,"data":{{"closing":false}}}}"#);
                0
            }
        }
        _ => {
            print_usage();
            2
        }
    }
}

fn print_usage() {
    eprintln!(
        "Usage: nakar music serve | listen | state | toggle | pause | play [FILE] | next | previous | stop | queue | volume N | silence | search TEXT | request JSON | quit"
    );
}

fn connect_or_start() -> Result<UnixStream, String> {
    let sock = server::path_socket();
    if let Ok(s) = UnixStream::connect(&sock) {
        return Ok(s);
    }
    if env::var("NAKAR_MUSIC_NO_AUTOSTART").is_ok_and(|v| v == "1") {
        return Err(t("Music service is not running").to_string());
    }
    let exe = env::current_exe()
        .map_err(|e| nakar_language::tr!("Couldn't find the nakar program: {why}", why = e))?;
    let mut cmd = Command::new(exe);
    cmd.args(["music", "serve"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // Detach from the caller's session so playback continues if the window is closed.
    unsafe {
        cmd.pre_exec(|| {
            libc::setsid();
            Ok(())
        });
    }
    cmd.spawn()
        .map_err(|e| nakar_language::tr!("Couldn't start the Music service: {why}", why = e))?;

    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(4) {
        if let Ok(s) = UnixStream::connect(&sock) {
            return Ok(s);
        }
        thread::sleep(Duration::from_millis(25));
    }
    Err(t("Music service took too long to respond").to_string())
}

/// Bidirectional bridge between `stdin/stdout` (Talk.qml) and the persistent service socket.
fn bridge_listen() -> i32 {
    unsafe {
        let parent = libc::getppid();
        libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM, 0, 0, 0);
        if libc::getppid() != parent {
            return 0;
        }
    }
    let stream = match connect_or_start() {
        Ok(s) => s,
        Err(msg) => {
            println!(
                "{}",
                json!({"ok": false, "code": "unavailable", "error": msg})
            );
            return 1;
        }
    };
    let Ok(mut sock_w) = stream.try_clone() else {
        return 1;
    };

    // Reader thread from socket → stdout
    let h_in = thread::spawn(move || {
        let rd = BufReader::new(stream);
        let mut out = io::stdout().lock();
        for line in rd.lines().map_while(Result::ok) {
            if out.write_all(line.as_bytes()).is_err()
                || out.write_all(b"\n").is_err()
                || out.flush().is_err()
            {
                break;
            }
        }
    });

    // Current thread: stdin → socket
    let stdin = io::stdin();
    for line in stdin.lock().lines().map_while(Result::ok) {
        if sock_w.write_all(line.as_bytes()).is_err()
            || sock_w.write_all(b"\n").is_err()
            || sock_w.flush().is_err()
        {
            break;
        }
    }
    let _ = sock_w.shutdown(std::net::Shutdown::Both);
    let _ = h_in.join();
    0
}

fn direct_command(req: V) -> i32 {
    direct_command_with_chunks(req)
}

fn direct_command_with_chunks(req: V) -> i32 {
    let mut stream = match connect_or_start() {
        Ok(s) => s,
        Err(msg) => {
            println!(
                "{}",
                json!({"ok": false, "code": "unavailable", "error": msg})
            );
            return 1;
        }
    };
    if writeln!(stream, "{req}").is_err() || stream.flush().is_err() {
        println!(
            "{}",
            json!({"ok": false, "code": "unavailable", "error": t("Lost connection to the Music service")})
        );
        return 1;
    }
    let rd = BufReader::new(stream);
    let mut out = io::stdout().lock();
    for line in rd.lines().map_while(Result::ok) {
        let _ = writeln!(out, "{line}");
        let _ = out.flush();
        if let Ok(v) = serde_json::from_str::<V>(&line)
            && (v.get("ok").is_some() || v.get("error").is_some())
        {
            return if v["ok"] == true { 0 } else { 1 };
        }
    }
    1
}

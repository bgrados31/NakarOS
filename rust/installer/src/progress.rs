//! How far along it is: `/run/nakar/installer.json`, which the screen reads. And what Nix tells while it copies the system.
use crate::orders::log;
use serde_json::{Value as V, json};
use std::{collections::HashMap, fs, path::PathBuf};

pub const STATE: &str = "/run/nakar/installer.json";

pub struct Progress {
    at: PathBuf,
    stage: &'static str,
    done: f64,
    /// How much of the bar the system takes: the rest is for the programs, which come last.
    pub share: f64,
}

impl Progress {
    pub fn new(at: impl Into<PathBuf>) -> Self {
        Self {
            at: at.into(),
            stage: "start",
            done: 0.0,
            share: 1.0,
        }
    }

    /// Never goes back, and is only written when it can be noticed.
    pub fn go(&mut self, stage: &'static str, done: f64) {
        let done = if stage == "programs" {
            self.share + (1.0 - self.share) * done
        } else {
            self.share * done
        };
        let done = done.clamp(self.done, 1.0);
        if stage == self.stage && done - self.done < 0.002 {
            return;
        }
        if stage != self.stage {
            log(&format!("── {stage}"));
        }
        (self.stage, self.done) = (stage, done);
        self.put(json!({"state": "working"}));
    }

    pub fn put(&self, mut v: V) {
        v["stage"] = json!(self.stage);
        v["done"] = json!((self.done * 1000.0).round() / 1000.0);
        v["pid"] = json!(std::process::id());
        let fresh = self.at.with_extension("fresh");
        let r = fs::write(&fresh, v.to_string()).and_then(|()| fs::rename(&fresh, &self.at));
        if let Err(e) = r {
            log(&format!("!! progress: {e}"));
        }
    }
}

/// Reads `--log-format internal-json`: how many bytes there are to copy and how many are already there.
#[derive(Default)]
pub struct Nix {
    kinds: HashMap<u64, u64>,
    expected: HashMap<u64, u64>,
    copied: HashMap<u64, u64>,
}

const COPY_PATH: u64 = 100;
const PROGRESS: u64 = 105;
const EXPECTED: u64 = 106;
const BUILD_LOG: u64 = 101;

impl Nix {
    /// The line worth keeping, if any.
    pub fn hears(&mut self, line: &str) -> Option<String> {
        let Some(text) = line.strip_prefix("@nix ") else {
            return Some(line.to_owned());
        };
        let v: V = serde_json::from_str(text).ok()?;
        let id = v["id"].as_u64().unwrap_or(0);
        let field = |i: usize| v["fields"][i].as_u64().unwrap_or(0);
        match v["action"].as_str()? {
            "start" => {
                self.kinds.insert(id, v["type"].as_u64().unwrap_or(0));
                let says = v["text"].as_str().unwrap_or_default();
                (says.starts_with("building ")).then(|| says.to_owned())
            }
            "stop" => {
                self.kinds.remove(&id);
                None
            }
            "result" => {
                match v["type"].as_u64()? {
                    PROGRESS if self.kinds.get(&id) == Some(&COPY_PATH) => {
                        self.copied.insert(id, field(0));
                    }
                    EXPECTED if field(0) == COPY_PATH => {
                        self.expected.insert(id, field(1));
                    }
                    BUILD_LOG => return v["fields"][0].as_str().map(str::to_owned),
                    _ => {}
                }
                None
            }
            "msg" if v["level"].as_u64().unwrap_or(9) <= 3 => {
                Some(plain(v["msg"].as_str().unwrap_or_default()))
            }
            _ => None,
        }
    }

    /// (copied, to copy) in bytes.
    pub fn bytes(&self) -> (u64, u64) {
        (self.copied.values().sum(), self.expected.values().sum())
    }
}

/// Without terminal colors.
fn plain(s: &str) -> String {
    let mut out = String::new();
    let mut from = s.chars();
    while let Some(c) = from.next() {
        if c == '\u{1b}' {
            from.by_ref().find(char::is_ascii_alphabetic);
        } else {
            out.push(c);
        }
    }
    out
}

#[test]
fn listens_to_nix() {
    let mut n = Nix::default();
    let mut say = |l: &str| n.hears(l);
    assert_eq!(
        say("copying channel...").as_deref(),
        Some("copying channel...")
    );
    assert_eq!(
        say(r#"@nix {"action":"start","id":1,"type":103,"text":"copying 9 paths"}"#),
        None
    );
    say(r#"@nix {"action":"result","id":1,"type":106,"fields":[100,1000]}"#);
    say(r#"@nix {"action":"start","id":2,"type":100,"text":"copying path"}"#);
    say(r#"@nix {"action":"result","id":2,"type":105,"fields":[300,400,0,0]}"#);
    say(r#"@nix {"action":"stop","id":2}"#);
    assert_eq!(
        say("@nix {\"action\":\"msg\",\"level\":0,\"msg\":\"\\u001b[31;1merror:\\u001b[0m bad\"}")
            .as_deref(),
        Some("error: bad")
    );
    assert_eq!(n.bytes(), (300, 1000));
}

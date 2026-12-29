//! The conversation with an engine (`nakar … listen`): one request per line, one answer with its number, and what changes on its own.
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    env,
    io::{BufRead, BufReader, Write},
    process::{Child, ChildStdin, Command, Stdio},
    sync::{Arc, Mutex, atomic::{AtomicU64, Ordering}},
};

pub enum Told { Answer(u64, String, Value), Piece(String, Value), News(String, Value) }

#[derive(Clone)]
pub struct Engine(Arc<Inner>);
struct Inner {
    to: Mutex<ChildStdin>,
    child: Mutex<Child>,
    asked: Mutex<HashMap<u64, String>>,
    last: AtomicU64,
}

impl Engine {
    /// `what` is the engine: `["settings", "listen"]`. `hear` is called from another thread, in the order the engine speaks.
    pub fn start(what: &[&str], mut hear: impl FnMut(Told) + Send + 'static) -> std::io::Result<Engine> {
        let mut child = Command::new(env::var_os("NAKAR_BIN").unwrap_or_else(|| "nakar".into()))
            .args(what).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn()?;
        let (to, from) = (child.stdin.take().unwrap(), child.stdout.take().unwrap());
        let me = Engine(Arc::new(Inner { to: Mutex::new(to), child: Mutex::new(child), asked: Default::default(), last: AtomicU64::new(0) }));
        let own = Arc::downgrade(&me.0);
        std::thread::spawn(move || {
            for line in BufReader::new(from).lines().map_while(Result::ok) {
                let Ok(v) = serde_json::from_str::<Value>(&line) else { continue };
                if let Some(of) = v["event"].as_str() { hear(Told::News(of.to_owned(), v["data"].clone())); continue; }
                let Some(me) = own.upgrade() else { break };
                let Some(id) = v["id"].as_u64() else { continue };
                let mut asked = me.asked.lock().unwrap();
                if v["ok"].is_null() && v["error"].is_null() {
                    if let Some(what) = asked.get(&id).cloned() { drop(asked); hear(Told::Piece(what, v["chunk"].clone())); }
                } else if let Some(what) = asked.remove(&id) {
                    drop(asked);
                    hear(Told::Answer(id, what, v));
                }
            }
        });
        Ok(me)
    }
    pub fn ask(&self, what: &str, with: Value) -> u64 {
        let id = self.0.last.fetch_add(1, Ordering::Relaxed) + 1;
        self.0.asked.lock().unwrap().insert(id, what.to_owned());
        let mut order = json!({"id": id, "do": what});
        if let Some(o) = with.as_object() {
            for (k, v) in o {
                // The order is about something with its own `id`: the answer comes back by `request`
                if k == "id" { order["request"] = json!(id); }
                order[k] = v.clone();
            }
        }
        self.send(&order);
        id
    }
    pub fn cancel(&self, id: u64) {
        self.0.asked.lock().unwrap().remove(&id);
        self.send(&json!({"id": id, "cancel": true}));
    }
    fn send(&self, v: &Value) {
        let mut to = self.0.to.lock().unwrap();
        let _ = writeln!(to, "{v}").and_then(|()| to.flush());
    }
}
impl Drop for Inner {
    fn drop(&mut self) {
        let c = self.child.get_mut().unwrap();
        let _ = c.kill();
        let _ = c.wait();
    }
}

type Then<S> = Box<dyn FnOnce(&mut S, &Value)>;
/// An engine and who waits for each of its answers. `heard` gives it what it hears; the answer comes with what it says, and `ok` and `error` beside it.
pub struct Asks<S> { engine: Option<Engine>, waits: HashMap<u64, Then<S>> }
impl<S> Default for Asks<S> { fn default() -> Self { Asks { engine: None, waits: HashMap::new() } } }
impl<S: 'static> Asks<S> {
    /// `at` says where it is kept in the window.
    pub fn start(&mut self, what: &[&str], window: rune::AppHandle<S>, at: fn(&mut S) -> &mut Asks<S>) -> std::io::Result<()> {
        self.engine = Some(Engine::start(what, move |told| window.update(move |s: &mut S, _| {
            let Told::Answer(id, _, v) = told else { return };
            let Some(then) = at(s).waits.remove(&id) else { return };
            let mut r = v["data"].clone();
            if !r.is_object() { r = json!({}); }
            (r["ok"], r["error"]) = (v["ok"].clone(), v["error"].clone());
            then(s, &r);
        }))?);
        Ok(())
    }
    pub fn ask(&mut self, what: &str, with: Value, then: impl FnOnce(&mut S, &Value) + 'static) {
        let Some(e) = &self.engine else { return };
        let id = e.ask(what, with);
        self.waits.insert(id, Box::new(then));
    }
}

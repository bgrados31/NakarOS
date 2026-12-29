//! Persistent bidirectional JSON-line client for `nakar music listen`.
use crate::App;
use nakar_kit::engine::{Engine, Told};
use rune::AppHandle;
use serde_json::{Value, json};
use std::collections::HashMap;

type Callback = Box<dyn FnOnce(&mut App, &Value)>;

pub struct Talk {
    engine: Option<Engine>,
    waits: HashMap<u64, Callback>,
}

impl Default for Talk {
    fn default() -> Self {
        Self { engine: None, waits: HashMap::new() }
    }
}

impl Talk {
    pub fn start(&mut self, handle: AppHandle<App>) -> std::io::Result<()> {
        let engine = Engine::start(&["music", "listen"], move |told| { // untranslated
            handle.update(move |s: &mut App, tx| match told {
                Told::Answer(id, _, v) => {
                    let Some(cb) = s.talk.waits.remove(&id) else { return };
                    let mut r = if v["data"].is_object() {
                        v["data"].clone()
                    } else if v["data"].is_array() {
                        json!({ "items": v["data"] })
                    } else {
                        json!({})
                    };
                    let ok = v["ok"] == true && v["error"].is_null();
                    r["ok"] = json!(ok);
                    if !v["error"].is_null() {
                        r["error"] = v["error"].clone();
                    }
                    if !v["code"].is_null() {
                        r["code"] = v["code"].clone();
                    }
                    cb(s, &r);
                }
                Told::Piece(what, chunk) => match what.as_str() {
                    "search" => s.on_search_chunk(&chunk), // untranslated
                    "playlist_import" => s.on_import_chunk(&chunk), // untranslated
                    _ => {}
                },
                Told::News(event, data) => s.handle_event(&event, &data, tx),
            });
        })?;
        self.engine = Some(engine);
        Ok(())
    }

    pub fn ask(&mut self, what: &str, with: Value, then: impl FnOnce(&mut App, &Value) + 'static) {
        let _ = self.ask_with_id(what, with, then);
    }

    pub fn ask_with_id(&mut self, what: &str, with: Value, then: impl FnOnce(&mut App, &Value) + 'static) -> u64 {
        let Some(e) = &self.engine else { return 0 };
        let id = e.ask(what, with);
        self.waits.insert(id, Box::new(then));
        id
    }

    pub fn cancel(&mut self, id: u64) {
        if id == 0 { return; }
        self.waits.remove(&id);
        if let Some(e) = &self.engine {
            e.cancel(id);
        }
    }
}

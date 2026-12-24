use super::*;
use manager::Clock;
use std::collections::HashMap;
use zbus::{
    blocking::Connection,
    zvariant::{OwnedObjectPath, OwnedValue, Value},
};
const PATH: &str = "/org/freedesktop/portal/desktop";
const IFACE: &str = "org.freedesktop.impl.portal.FileChooser";
type Options = HashMap<String, OwnedValue>;
type Response = (u32, Options);
type Filter = (String, Vec<(u32, String)>);
type Choice = (String, String, Vec<(String, String)>, String);
struct Request {
    cancel: Arc<AtomicBool>,
    bus: Connection,
    handle: OwnedObjectPath,
    backend: Arc<std::sync::Mutex<Option<String>>>,
}
#[zbus::interface(name = "org.freedesktop.impl.portal.Request")]
impl Request {
    fn close(&self) {
        self.cancel.store(true, Ordering::Relaxed);
        if let Some(name) = self.backend.lock().unwrap().clone() {
            let c = self.bus.clone();
            let path = self.handle.clone();
            std::thread::spawn(move || {
                let _ = c.call_method(
                    Some(name.as_str()),
                    &path,
                    Some("org.freedesktop.impl.portal.Request"),
                    "Close",
                    &(),
                );
            });
        }
    }
}
struct Picker {
    bus: Connection,
    clock: Clock,
}
pub fn register(c: &Connection, clock: Clock) -> Result<()> {
    c.object_server().at(
        PATH,
        Picker {
            bus: c.clone(),
            clock,
        },
    )?;
    c.request_name("org.freedesktop.impl.portal.desktop.nakar")?;
    Ok(())
}
struct Ask {
    method: &'static str,
    handle: OwnedObjectPath,
    app: String,
    parent: String,
    title: String,
    op: Options,
    backend: Arc<std::sync::Mutex<Option<String>>>,
}
fn value<T: TryFrom<OwnedValue>>(op: &Options, k: &str) -> Option<T> {
    op.get(k)?.try_clone().ok()?.try_into().ok()
}
fn bytes(mut v: Vec<u8>) -> PathBuf {
    while v.last() == Some(&0) {
        v.pop();
    }
    OsString::from_vec(v).into()
}
fn state() -> PathBuf {
    env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| glib::home_dir().join(".local/state"))
        .join("nakar/picker.json")
}
fn filter(f: &Filter) -> V {
    let mut globs = vec![];
    for (k, t) in &f.1 {
        if *k == 0 {
            globs.push(t.clone())
        } else {
            globs.extend(programs::globs(t))
        }
    }
    globs.sort();
    globs.dedup();
    json!({"name":f.0,"globs":globs})
}
fn empty(n: u32) -> Response {
    (n, HashMap::new())
}
impl Ask {
    fn alternative(&self, c: &Connection, cancel: &AtomicBool) -> Response {
        for backend in ["kde", "gtk"] {
            if cancel.load(Ordering::Relaxed) {
                return empty(1);
            }
            let name = format!("org.freedesktop.impl.portal.desktop.{backend}");
            *self.backend.lock().unwrap() = Some(name.clone());
            if let Ok(r) = c.call_method(
                Some(name.as_str()),
                PATH,
                Some(IFACE),
                self.method,
                &(&self.handle, &self.app, &self.parent, &self.title, &self.op),
            ) && let Ok(v) = r.body().deserialize()
            {
                return if cancel.load(Ordering::Relaxed) {
                    empty(1)
                } else {
                    v
                };
            }
        }
        empty(2)
    }
    fn choose(&self, c: &Connection, cancel: &AtomicBool) -> Result<Response> {
        let op = &self.op;
        let several = self.method == "SaveFiles";
        let mode = if several || self.method == "OpenFile" && value(op, "directory") == Some(true) {
            "folder"
        } else if self.method == "SaveFile" {
            "save"
        } else {
            "open"
        };
        let file = bytes(value(op, "current_file").unwrap_or_default());
        let mut dir = bytes(value(op, "current_folder").unwrap_or_default());
        if dir.as_os_str().is_empty() && !file.as_os_str().is_empty() {
            dir = parent(&file).into()
        }
        if !dir.is_dir() {
            dir = fs::read(state())
                .ok()
                .and_then(|b| serde_json::from_slice::<V>(&b).ok())
                .and_then(|v| v["dir"].as_str().map(PathBuf::from))
                .filter(|p| p.is_dir())
                .or_else(|| {
                    if mode == "save" {
                        glib::user_special_dir(glib::UserDirectory::Downloads)
                            .filter(|p| p.is_dir())
                    } else {
                        None
                    }
                })
                .unwrap_or_else(glib::home_dir)
        }
        let mut filters: Vec<Filter> = value(op, "filters").unwrap_or_default();
        let mut index = 0;
        if let Some(current) = value::<Filter>(op, "current_filter") {
            if let Some(i) = filters.iter().position(|x| x.0 == current.0) {
                index = i
            } else {
                filters.insert(0, current)
            }
        }
        let names: Vec<PathBuf> = value::<Vec<Vec<u8>>>(op, "files")
            .unwrap_or_default()
            .into_iter()
            .map(bytes)
            .collect();
        let tmp = tempfile::tempdir()?;
        let output = tmp.path().join("output.json");
        let mut cmd = manager::collection(&dir)?;
        cmd.env("NAKAR_CHOOSE", mode)
            .env("NAKAR_CHOOSE_OUTPUT", &output)
            .env("NAKAR_CHOOSE_TITLE", &self.title)
            .env(
                "NAKAR_CHOOSE_ACCEPT",
                value::<String>(op, "accept_label").unwrap_or_default(),
            )
            .env(
                "NAKAR_CHOOSE_SEVERAL",
                if value(op, "multiple") == Some(true) {
                    "1"
                } else {
                    "0"
                },
            )
            .env(
                "NAKAR_CHOOSE_NAME",
                if mode == "save" {
                    value::<String>(op, "current_name").unwrap_or_else(|| name(&file))
                } else {
                    String::new()
                },
            )
            .env(
                "NAKAR_CHOOSE_FILTERS",
                serde_json::to_string(&filters.iter().map(filter).collect::<Vec<_>>())?,
            )
            .env("NAKAR_CHOOSE_FILTER", index.to_string())
            .env("NAKAR_CHOOSE_FILES", serde_json::to_string(&names)?);
        let start = Instant::now();
        let Ok(mut h) = cmd.spawn() else {
            return Ok(self.alternative(c, cancel));
        };
        let status = loop {
            if cancel.load(Ordering::Relaxed) {
                let _ = h.kill();
                let _ = h.wait();
                return Ok(empty(1));
            }
            if let Some(r) = h.try_wait()? {
                break r;
            }
            std::thread::sleep(Duration::from_millis(30))
        };
        let Some(got) = fs::read(output)
            .ok()
            .and_then(|v| serde_json::from_slice::<V>(&v).ok())
        else {
            return Ok(if !status.success() && start.elapsed().as_secs() < 8 {
                self.alternative(c, cancel)
            } else {
                empty(1)
            });
        };
        let mut paths: Vec<PathBuf> =
            serde_json::from_value(got["paths"].clone()).unwrap_or_default();
        paths.retain(|p| p.is_absolute());
        if paths.is_empty() {
            return Ok(empty(1));
        }
        let save_dir = if mode == "folder" {
            &paths[0]
        } else {
            parent(&paths[0])
        };
        let _ = save(&state(), json!({"dir":save_dir}).to_string().as_bytes());
        if several {
            paths = names
                .iter()
                .filter_map(|p| p.file_name().map(|n| paths[0].join(n)))
                .collect()
        }
        if paths.is_empty() {
            return Ok(empty(1));
        }
        let mut r = Options::new();
        r.insert(
            "uris".into(),
            Value::from(paths.iter().map(|p| uri(p, false)).collect::<Vec<_>>()).try_into()?,
        );
        r.insert("writable".into(), true.into());
        if let Some(f) = got["filter"].as_u64().and_then(|i| filters.get(i as usize)) {
            r.insert("current_filter".into(), Value::from(f.clone()).try_into()?);
        }
        if let Some(v) = value::<Vec<Choice>>(op, "choices") {
            r.insert(
                "choices".into(),
                Value::from(
                    v.into_iter()
                        .map(|(id, _, _, x)| (id, x))
                        .collect::<Vec<_>>(),
                )
                .try_into()?,
            );
        }
        Ok((0, r))
    }
}
impl Picker {
    async fn serve(&self, p: Ask) -> Response {
        let c = self.bus.clone();
        let clock = self.clock.clone();
        clock.activity(1);
        let r = blocking::unblock(move || {
            let cancel = Arc::new(AtomicBool::new(false));
            let server = c.object_server();
            if !matches!(
                server.at(
                    &p.handle,
                    Request {
                        cancel: cancel.clone(),
                        bus: c.clone(),
                        handle: p.handle.clone(),
                        backend: p.backend.clone()
                    }
                ),
                Ok(true)
            ) {
                return empty(2);
            }
            let r = p.choose(&c, &cancel).unwrap_or_else(|_| empty(2));
            let _ = server.remove::<Request, _>(&p.handle);
            r
        })
        .await;
        clock.activity(-1);
        r
    }
}
#[zbus::interface(name = "org.freedesktop.impl.portal.FileChooser")]
impl Picker {
    #[zbus(property, name = "version")]
    fn version(&self) -> u32 {
        4
    }
    async fn open_file(
        &self,
        handle: OwnedObjectPath,
        app: String,
        parent: String,
        title: String,
        op: Options,
    ) -> Response {
        self.serve(Ask {
            method: "OpenFile",
            handle,
            app,
            parent,
            title,
            op,
            backend: Default::default(),
        })
        .await
    }
    async fn save_file(
        &self,
        handle: OwnedObjectPath,
        app: String,
        parent: String,
        title: String,
        op: Options,
    ) -> Response {
        self.serve(Ask {
            method: "SaveFile",
            handle,
            app,
            parent,
            title,
            op,
            backend: Default::default(),
        })
        .await
    }
    async fn save_files(
        &self,
        handle: OwnedObjectPath,
        app: String,
        parent: String,
        title: String,
        op: Options,
    ) -> Response {
        self.serve(Ask {
            method: "SaveFiles",
            handle,
            app,
            parent,
            title,
            op,
            backend: Default::default(),
        })
        .await
    }
}

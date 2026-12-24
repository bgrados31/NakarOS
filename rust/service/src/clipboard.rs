use super::*;
use std::{
    os::fd::AsFd,
    time::{SystemTime, UNIX_EPOCH},
};
use wayland_client::{
    Connection as Wayland, Dispatch, Proxy as _, QueueHandle, delegate_noop, event_created_child,
    globals::{GlobalListContents, registry_queue_init},
    protocol::{wl_registry, wl_seat::WlSeat},
};
use wayland_protocols::ext::data_control::v1::client::{
    ext_data_control_device_v1::{self as device, ExtDataControlDeviceV1 as Device},
    ext_data_control_manager_v1::ExtDataControlManagerV1 as Manager,
    ext_data_control_offer_v1::{self as offer, ExtDataControlOfferV1 as Offer},
    ext_data_control_source_v1::{self as source, ExtDataControlSourceV1 as Source},
};
const LIMIT: u64 = 8 * 1024 * 1024;
/// PNG thumbnail of at most 256 pixels. A huge or damaged image gets none.
fn thumbnail(data: &[u8]) -> Option<(Vec<u8>, u32, u32)> {
    let mut reader = image::ImageReader::new(io::Cursor::new(data))
        .with_guessed_format()
        .ok()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(128 * 1024 * 1024);
    reader.limits(limits);
    let small = reader.decode().ok()?.thumbnail(256, 256);
    let mut out = io::Cursor::new(Vec::new());
    small.write_to(&mut out, image::ImageFormat::Png).ok()?;
    Some((out.into_inner(), small.width(), small.height()))
}
#[derive(Default)]
pub(super) struct History {
    dir: PathBuf,
    entries: Vec<Json>,
    present: bool,
}
impl History {
    pub fn load(dir: PathBuf) -> Result<Self> {
        fs::create_dir_all(&dir)?;
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o700))?;
        let entries = match fs::read(dir.join("index.json")) {
            Ok(data) => {
                serde_json::from_value(serde_json::from_slice::<Json>(&data)?["entries"].take())?
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => vec![],
            Err(e) => return Err(e.into()),
        };
        Ok(Self {
            dir,
            entries,
            present: false,
        })
    }
    fn file(&self, e: &Json) -> PathBuf {
        self.dir
            .join(format!("{}.data", e["id"].as_u64().unwrap_or_default()))
    }
    pub fn publish(&self, t: &Topic) {
        t.publish(json!({"entries":self.entries,"present":self.present}))
    }
    fn save(&mut self, entries: Vec<Json>, t: &Topic) -> Result<()> {
        let tmp = self.dir.join("index.tmp");
        fs::write(&tmp, serde_json::to_vec(&json!({"entries":entries}))?)?;
        fs::rename(tmp, self.dir.join("index.json"))?;
        for old in &self.entries {
            if !entries.iter().any(|e| e["id"] == old["id"]) {
                let _ = fs::remove_file(self.file(old));
                let _ = fs::remove_file(self.file(old).with_extension("png"));
            }
        }
        self.entries = entries;
        self.publish(t);
        Ok(())
    }
    fn add(&mut self, mime: String, data: Vec<u8>, t: &Topic) -> Result<()> {
        let ts = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos() as u64;
        let mut entries = self.entries.clone();
        let mut item = if let Some(i) = entries.iter().position(|e| {
            e["mime"] == mime
                && e["size"] == data.len()
                && fs::read(self.file(e)).is_ok_and(|v| v == data)
        }) {
            entries.remove(i)
        } else {
            let kind = if mime.starts_with("image/") {
                "image"
            } else if mime.starts_with("text/") || mime == "UTF8_STRING" {
                "text"
            } else {
                "binary"
            };
            let preview = if kind == "text" {
                String::from_utf8_lossy(&data)
                    .chars()
                    .take(200)
                    .collect::<String>()
            } else {
                String::new()
            };
            let id = entries
                .iter()
                .filter_map(|e| e["id"].as_u64())
                .max()
                .unwrap_or(0)
                .checked_add(1)
                .ok_or("índice")?; // untranslated
            let mut item = json!({"id":id,"kind":kind,"mime":mime,"preview":preview,"size":data.len(),"starred":false});
            let file = self.file(&item);
            if kind == "image"
                && let Some((png, w, h)) = thumbnail(&data)
            {
                let thumb = file.with_extension("png");
                fs::write(&thumb, png)?;
                item["thumb"] = json!(thumb);
                item["thumbW"] = json!(w);
                item["thumbH"] = json!(h);
            }
            fs::write(file, data)?;
            item
        };
        item["ts"] = json!(ts);
        entries.insert(0, item);
        let mut count = 0;
        entries.retain(|e| {
            if e["starred"] == true {
                return true;
            }
            count += 1;
            count <= 100
        });
        self.save(entries, t)
    }
    pub fn call(&mut self, name: &str, a: &Json, t: &Topic) -> Result<()> {
        if self.dir.as_os_str().is_empty() {
            return Err("history".into());
        }
        let mut entries = self.entries.clone();
        if name == "clipboard.clear" {
            entries.retain(|e| e["starred"] == true)
        } else {
            let i = entries
                .iter()
                .position(|e| e["id"].is_number() && e["id"] == a["entry"])
                .ok_or("input")?;
            match name {
                "clipboard.star" => {
                    entries[i]["starred"] = json!(a["starred"].as_bool().ok_or("favorite")?)
                }
                "clipboard.delete" => {
                    entries.remove(i);
                }
                "clipboard.copy" => {
                    return serve(
                        None,
                        Some((
                            entries[i]["mime"].as_str().ok_or("format")?.to_owned(),
                            fs::read(self.file(&entries[i]))?,
                        )),
                    );
                }
                _ => return Err("método".into()), // untranslated
            }
        }
        self.save(entries, t)
    }
}
struct State {
    app: Option<Arc<Service>>,
    data: Arc<Vec<u8>>,
    done: bool,
}
delegate_noop!(State: ignore WlSeat);
delegate_noop!(State: ignore Manager);
impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for State {
    fn event(
        _: &mut Self,
        _: &wl_registry::WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Wayland,
        _: &QueueHandle<Self>,
    ) {
    }
}
type Types = Mutex<Vec<String>>;
impl Dispatch<Offer, Types> for State {
    fn event(
        _: &mut Self,
        _: &Offer,
        event: offer::Event,
        types: &Types,
        _: &Wayland,
        _: &QueueHandle<Self>,
    ) {
        if let offer::Event::Offer { mime_type } = event {
            types.lock().unwrap().push(mime_type)
        }
    }
}
fn preferred(types: &[String]) -> Option<String> {
    if types
        .iter()
        .any(|s| s.eq_ignore_ascii_case("x-kde-passwordManagerHint"))
    {
        return None;
    }
    [
        "text/uri-list",
        "image/png",
        "text/plain;charset=utf-8",
        "text/plain",
        "UTF8_STRING",
    ]
    .iter()
    .find_map(|ty| types.iter().find(|s| s.eq_ignore_ascii_case(ty)))
    .or_else(|| types.iter().find(|s| s.contains('/')))
    .cloned()
}
impl Dispatch<Device, ()> for State {
    event_created_child!(State,Device,[device::EVT_DATA_OFFER_OPCODE=>(Offer,Types::default())]);
    fn event(
        state: &mut Self,
        _: &Device,
        event: device::Event,
        _: &(),
        conn: &Wayland,
        _: &QueueHandle<Self>,
    ) {
        match event {
            device::Event::Selection { id: Some(o) } => {
                if let Some(app) = state.app.clone()
                    && let Some(mime) = preferred(&o.data::<Types>().unwrap().lock().unwrap())
                    && let Ok((reader, writer)) = UnixStream::pair()
                {
                    o.receive(mime.clone(), writer.as_fd());
                    drop(writer);
                    let _ = conn.flush();
                    thread::spawn(move || {
                        let _ = reader.set_read_timeout(Some(Duration::from_secs(3)));
                        let mut data = Vec::new();
                        if reader.take(LIMIT + 1).read_to_end(&mut data).is_ok()
                            && !data.is_empty()
                            && data.len() as u64 <= LIMIT
                        {
                            let _ = app.history.lock().unwrap().add(mime, data, &app.clip);
                        }
                    });
                }
                o.destroy();
            }
            device::Event::PrimarySelection { id: Some(o) } => o.destroy(),
            device::Event::Finished => state.done = true,
            _ => (),
        }
    }
}
impl Dispatch<Source, ()> for State {
    fn event(
        state: &mut Self,
        _: &Source,
        event: source::Event,
        _: &(),
        _: &Wayland,
        _: &QueueHandle<Self>,
    ) {
        match event {
            source::Event::Send { fd, .. } => {
                let data = state.data.clone();
                thread::spawn(move || {
                    let _ = fs::File::from(fd).write_all(&data);
                });
            }
            source::Event::Cancelled => state.done = true,
            _ => (),
        }
    }
}
fn serve(app: Option<Arc<Service>>, copy: Option<(String, Vec<u8>)>) -> Result<()> {
    let conn = Wayland::connect_to_env()?;
    let (globals, mut queue) = registry_queue_init::<State>(&conn)?;
    let q = queue.handle();
    let seat: WlSeat = globals.bind(&q, 1..=1, ())?;
    let mgr: Manager = globals.bind(&q, 1..=1, ())?;
    let dev = mgr.get_data_device(&seat, &q, ());
    let mut state = State {
        app,
        data: Arc::default(),
        done: false,
    };
    if let Some((mime, data)) = copy {
        let src = mgr.create_data_source(&q, ());
        src.offer(mime.clone());
        if mime.starts_with("text/plain") && mime != "text/plain" {
            src.offer("text/plain".into())
        }
        state.data = Arc::new(data);
        dev.set_selection(Some(&src));
        queue.roundtrip(&mut state)?;
    } else if let Some(app) = &state.app {
        let mut h = app.history.lock().unwrap();
        h.present = true;
        h.publish(&app.clip);
    }
    thread::spawn(move || {
        while !state.done && queue.blocking_dispatch(&mut state).is_ok() {}
        if let Some(app) = state.app {
            let mut h = app.history.lock().unwrap();
            h.present = false;
            h.publish(&app.clip);
        }
    });
    Ok(())
}
pub(super) fn watch(app: Arc<Service>) -> Result<()> {
    serve(Some(app), None)
}

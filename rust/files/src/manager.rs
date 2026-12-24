use super::*;
use std::{collections::HashSet, sync::Mutex};
use zbus::blocking::Connection;
#[derive(Clone)]
pub struct Clock(Arc<Mutex<(Instant, usize)>>);
impl Clock {
    pub fn activity(&self, change: isize) {
        let mut r = self.0.lock().unwrap();
        r.0 = Instant::now();
        r.1 = r.1.saturating_add_signed(change)
    }
}
struct Manager(Clock);
pub fn collection(p: &Path) -> io::Result<Command> {
    let mut c = Command::new(env::current_exe()?);
    c.args(["app", "files"])
        .arg(p)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    Ok(c)
}
impl Manager {
    fn open(&self, uris: Vec<String>, folder: bool, props: bool) {
        self.0.activity(0);
        let mut seen = HashSet::new();
        for u in uris.into_iter().take(8) {
            let p = if u.starts_with("file://") {
                let Ok((p, _)) = glib::filename_from_uri(&u) else {
                    continue;
                };
                p
            } else {
                PathBuf::from(u)
            };
            if !seen.insert(if folder {
                p.clone()
            } else {
                parent(&p).to_owned()
            }) {
                continue;
            }
            if let Ok(mut c) = collection(&p) {
                if props {
                    c.env("NAKAR_PROPERTIES", "1");
                }
                if let Ok(mut h) = c.spawn() {
                    std::thread::spawn(move || {
                        let _ = h.wait();
                    });
                }
            }
        }
    }
}
#[zbus::interface(name = "org.freedesktop.FileManager1")]
impl Manager {
    fn show_folders(&self, uris: Vec<String>, _startup_id: String) {
        self.open(uris, true, false)
    }
    fn show_items(&self, uris: Vec<String>, _startup_id: String) {
        self.open(uris, false, false)
    }
    fn show_item_properties(&self, uris: Vec<String>, _startup_id: String) {
        self.open(uris, false, true)
    }
}
pub fn serve(picker: bool) -> Result<()> {
    let c = Connection::session()?;
    let r = Clock(Arc::new(Mutex::new((Instant::now(), 0))));
    let limit = if picker {
        crate::picker::register(&c, r.clone())?;
        600
    } else {
        c.object_server()
            .at("/org/freedesktop/FileManager1", Manager(r.clone()))?;
        c.request_name("org.freedesktop.FileManager1")?;
        60
    };
    loop {
        std::thread::sleep(Duration::from_secs(1));
        let (t, n) = *r.0.lock().unwrap();
        if n == 0 && t.elapsed().as_secs() >= limit {
            return Ok(());
        }
    }
}

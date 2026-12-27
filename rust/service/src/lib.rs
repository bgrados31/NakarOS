//! Local bridge between themes and desktop services.
mod brightness;
mod care;
mod clipboard;
mod curtain;
mod desktop;
mod held;
mod load;
mod network;
mod notifications;
mod power;
mod warnings;
use serde_json::{Value as Json, json};
use std::{
    env, fmt, fs,
    io::{self, BufRead, BufReader, Read, Write},
    os::unix::{
        fs::{FileTypeExt, PermissionsExt},
        net::{UnixListener, UnixStream},
    },
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    thread,
    time::Duration,
};
use zbus::blocking::{Connection, MessageIterator, Proxy};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
#[derive(Debug)]
struct UserError(String);
impl fmt::Display for UserError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for UserError {}
#[derive(Default, Clone)]
struct Topic(Arc<Mutex<(Json, Vec<Arc<UnixStream>>)>>);
impl Topic {
    fn publish(&self, state: Json) {
        let mut t = self.0.lock().unwrap();
        if t.0 == state {
            return;
        }
        let line = format!("{state}\n");
        t.0 = state;
        t.1.retain(|s| (&**s).write_all(line.as_bytes()).is_ok());
    }
    fn subscribe(&self, mut s: UnixStream) -> io::Result<()> {
        let writer = Arc::new(s.try_clone()?);
        {
            let mut t = self.0.lock().unwrap();
            writeln!(s, "{}", t.0)?;
            t.1.push(writer.clone());
        }
        let _ = s.read(&mut [0]);
        self.0
            .lock()
            .unwrap()
            .1
            .retain(|w| !Arc::ptr_eq(w, &writer));
        Ok(())
    }
}
struct Service {
    system: Option<Connection>,
    session: Option<Connection>,
    net: Topic,
    light: Topic,
    clip: Topic,
    bright: Topic,
    awake: Topic,
    sess: Topic,
    held: Topic,
    load: load::Load,
    warnings: warnings::Warnings,
    locks: Topic,
    care: care::Care,
    curtain: curtain::Curtain,
    backlight: brightness::Controller,
    desk: Arc<Mutex<desktop::State>>,
    history: Mutex<clipboard::History>,
}
fn signals(
    bus: &Connection,
    rule: &str,
    mut update: impl FnMut(zbus::Message) + Send + 'static,
) -> zbus::Result<()> {
    let stream = MessageIterator::for_match_rule(rule, bus, Some(256))?;
    thread::spawn(move || {
        for msg in stream.flatten() {
            update(msg)
        }
    });
    Ok(())
}
impl Service {
    fn call(&self, name: &str, a: &Json) -> Result<()> {
        match name.split('.').next() {
            Some("network") => network::call(self.system.as_ref().ok_or("red")?, name, a),
            Some("care") => self.care.call(self.system.as_ref(), name, a),
            Some("clipboard") => self.history.lock().unwrap().call(name, a, &self.clip),
            Some("brightness") if name == "brightness.set" => self.backlight.set(a),
            _ => desktop::call(
                self.session.as_ref(),
                self.system.as_ref(),
                &self.desk,
                name,
                a,
                &self.light,
            ),
        }
    }
    fn client(self: Arc<Self>, s: UnixStream) -> io::Result<()> {
        s.set_write_timeout(Some(Duration::from_millis(250)))?;
        let mut reader = BufReader::new(s.try_clone()?);
        let writer = Arc::new(Mutex::new(s.try_clone()?));
        loop {
            let mut line = String::new();
            if reader.by_ref().take(65536).read_line(&mut line)? == 0 || !line.ends_with('\n') {
                return Ok(());
            }
            let mut parts = line.trim().splitn(3, ' ');
            let (verb, name) = (parts.next(), parts.next().unwrap_or(""));
            if verb == Some("subscribe") {
                if name == "load" {
                    self.load.wake();
                }
                if name == "warnings" {
                    self.warnings.wake();
                }
                return match name {
                    "network" => &self.net,
                    "nightlight" => &self.light,
                    "clipboard" => &self.clip,
                    "brightness" => &self.bright,
                    "awake" => &self.awake,
                    "session" => &self.sess,
                    "held" => &self.held,
                    "load" => &self.load.topic,
                    "warnings" => &self.warnings.topic,
                    "locks" => &self.locks,
                    "care" => &self.care.topic,
                    "leaving" => &self.curtain.topic,
                    _ => return Ok(()),
                }
                .subscribe(s);
            }
            let a = serde_json::from_str::<Json>(parts.next().unwrap_or("{}")).unwrap_or_default();
            let valid = verb == Some("call") && a.is_object();
            let pending = valid && ["network.wifiConnect", "network.hotspot"].contains(&name);
            let app = self.clone();
            let name = name.to_owned();
            let writer = writer.clone();
            let respond = move || -> io::Result<()> {
                let result = if valid && app.clone().curtain(&name, &a) {
                    Ok(())
                } else if valid {
                    app.call(&name, &a)
                } else {
                    Err("request".into())
                };
                // Only our own messages. Bus errors could include credentials.
                let error = match &result {
                    Ok(()) => String::new(),
                    Err(e) => e
                        .downcast_ref::<network::Failure>()
                        .map(ToString::to_string)
                        .or_else(|| e.downcast_ref::<UserError>().map(ToString::to_string))
                        .unwrap_or_else(|| {
                            nakar_language::t("Couldn't complete the operation").into()
                        }),
                };
                let mut reply = json!({"ok":result.is_ok(),"error":error});
                if let Some(id) = a.get("id").filter(|v| v.is_number()) {
                    reply["id"] = id.clone()
                }
                writeln!(writer.lock().unwrap(), "{reply}")
            };
            if pending {
                thread::spawn(respond);
            } else {
                respond()?;
            }
        }
    }
}
/// If the computer shut down without confirming a display change, reverts to the ones that worked.
fn recover_screens() {
    if let Ok(exe) = env::current_exe()
        && let Ok(mut child) = std::process::Command::new(exe)
            .args(["settings", "screens", "_recover"])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .spawn()
    {
        thread::spawn(move || child.wait());
    }
}
/// Where this was kept up to 0.1.2.
const FORMER: &str = "ryoku";

/// What was in the former folder comes along, once: the clipboard and the night light of whoever updates.
fn bring_from(old: &Path, new: &Path) {
    for name in ["clipboard", "flags.json"] {
        let (from, to) = (old.join(name), new.join(name));
        if from.exists() && !to.exists() && fs::create_dir_all(new).is_ok() {
            let _ = fs::rename(from, to);
        }
    }
    let _ = fs::remove_dir(old); // only if nothing else is there
}
fn run(without_notices: bool) -> Result<()> {
    let path = PathBuf::from(env::var("XDG_RUNTIME_DIR")?).join("nakar-shell.sock");
    let states = env::var_os("XDG_STATE_HOME")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or(PathBuf::from(env::var("HOME")?).join(".local/state"));
    let dir = states.join("nakar/service");
    bring_from(&states.join(FORMER), &dir);

    let _lock = fs::File::create(path.with_extension("lock"))?;
    _lock.try_lock()?;
    if path
        .symlink_metadata()
        .is_ok_and(|m| m.file_type().is_socket())
        && UnixStream::connect(&path).is_err_and(|e| e.kind() == io::ErrorKind::ConnectionRefused)
    {
        fs::remove_file(&path)?;
    }
    let listener = UnixListener::bind(&path)?;
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600))?;
    let history = clipboard::History::load(dir.join("clipboard"));
    let usable = history.is_ok();
    let system = Connection::system().ok();
    let session = Connection::session().ok();
    let net = Topic::default();
    let light = Topic::default();
    let clip = Topic::default();
    let bright = Topic::default();
    let awake = Topic::default();
    let sess = Topic::default();
    let backlight = brightness::Controller::start(system.as_ref(), bright.clone());
    let desk = desktop::start(
        session.as_ref(),
        system.as_ref(),
        light.clone(),
        awake.clone(),
        sess.clone(),
        dir,
    );
    let app = Arc::new(Service {
        system,
        session,
        net,
        light,
        clip,
        bright,
        awake,
        sess,
        held: Default::default(),
        load: Default::default(),
        warnings: Default::default(),
        locks: Default::default(),
        care: Default::default(),
        curtain: Default::default(),
        backlight,
        desk,
        history: Mutex::new(history.unwrap_or_default()),
    });
    network::start(app.system.as_ref(), app.net.clone());
    held::start(app.session.as_ref(), app.held.clone());
    if !without_notices {
        notifications::start(app.session.as_ref());
    }
    power::start(app.clone(), !without_notices);
    recover_screens();
    app.history.lock().unwrap().publish(&app.clip);
    let worker = app.clone();
    thread::spawn(move || {
        if !usable || clipboard::watch(worker).is_err() {
            eprintln!("Could not open the history or the Wayland clipboard");
        }
    });
    for s in listener.incoming().flatten() {
        let app = app.clone();
        thread::spawn(move || {
            let _ = app.client(s);
        });
    }
    Ok(())
}
pub fn main(args: &[String]) -> i32 {
    // New files, including temporary ones, are private from creation.
    unsafe {
        libc::umask(0o077);
    }
    let without_notices = args.iter().any(|a| a == "--no-notices");
    if run(without_notices).is_err() {
        eprintln!("Could not start the NakarOS service");
        1
    } else {
        0
    }
}

#[cfg(test)]
mod former {
    use super::*;

    #[test]
    fn what_was_kept_comes_along_and_only_that() {
        let d = env::temp_dir().join(format!("nakar-former-{}", std::process::id()));
        let (old, new) = (d.join("old"), d.join("nakar/service"));
        fs::create_dir_all(old.join("clipboard")).unwrap();
        fs::write(old.join("clipboard/index.json"), "[]").unwrap();
        fs::write(old.join("flags.json"), "{}").unwrap();
        bring_from(&old, &new);
        assert!(new.join("clipboard/index.json").exists() && new.join("flags.json").exists());
        assert!(!old.exists(), "nothing was left there");
        fs::create_dir_all(&old).unwrap();
        fs::write(old.join("flags.json"), "other").unwrap();
        fs::write(old.join("notes"), "of someone else").unwrap();
        bring_from(&old, &new);
        assert_eq!(fs::read_to_string(new.join("flags.json")).unwrap(), "{}");
        assert!(old.join("notes").exists());
        fs::remove_dir_all(d).unwrap();
    }
}

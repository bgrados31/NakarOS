//! Pictures: icons of apps, wallpapers, photos. They are read apart, and drawn when they are ready.
use rune::{ImageCache, Image, Pixels, SurfaceFit};
use std::{cell::RefCell, collections::HashMap, hash::{DefaultHasher, Hash, Hasher}};

type Wake = std::sync::Arc<dyn Fn() + Send + Sync>;
#[derive(Default)]
pub struct Pictures { from: Option<ImageCache>, wake: Option<Wake>, all: RefCell<HashMap<String, Image>> }
impl Pictures {
    pub fn new(wake: impl Fn() + Send + Sync + 'static) -> Pictures {
        let wake: Wake = std::sync::Arc::new(wake);
        Pictures { from: Some(ImageCache::new(wake.clone())), wake: Some(wake), all: Default::default() }
    }
    fn get(&self, key: String, load: impl FnOnce(&ImageCache) -> Image) -> Option<Pixels> {
        let from = self.from.as_ref()?;
        let mut all = self.all.borrow_mut();
        let i = all.entry(key).or_insert_with(|| load(from));
        (i.is_ready() && i.error().is_none()).then(|| i.pixels().clone())
    }
    pub fn sign(&self, name: &str) -> Option<Pixels> {
        if name.is_empty() { return None; }
        self.get(format!("icon {name}"), |c| if name.starts_with('/') { c.file(name, 22.0, 2.0) } else { c.themed_icon(&[name], None, 22.0, 2.0) })
    }
    /// A drawing written as SVG, by its tallest side.
    pub fn svg(&self, what: &str, tall: f32) -> Option<Pixels> { self.get(what.to_owned(), |c| c.svg(what.as_bytes().to_vec(), tall, 2.0)) }
    pub fn file(&self, path: &str, w: f32, h: f32) -> Option<Pixels> {
        let path = path.strip_prefix("file://").unwrap_or(path);
        if path.is_empty() { return None; }
        let still = if film(path) { first(path, self.wake.clone()) } else { Some(path.to_owned()) };
        let path = still.as_deref()?;
        self.get(format!("{w:.0}x{h:.0} {path}"), |c| c.file_resized(path, [w, h], 2.0, SurfaceFit::Fill))
    }
    /// Fits the whole picture inside `[w, h]` without cropping.
    pub fn contain(&self, path: &str, w: f32, h: f32) -> Option<Pixels> {
        let path = path.strip_prefix("file://").unwrap_or(path);
        if path.is_empty() { return None; }
        self.get(format!("fit {w:.0}x{h:.0} {path}"), |c| c.file_resized(path, [w, h], 2.0, SurfaceFit::Fit))
    }
    /// Loads a picture at exact 1:1 logical pixels (e.g. lookup-table textures like world.png).
    pub fn exact(&self, path: &str, w: f32, h: f32) -> Option<Pixels> {
        let path = path.strip_prefix("file://").unwrap_or(path);
        if path.is_empty() { return None; }
        self.get(format!("exact {w:.0}x{h:.0} {path}"), |c| c.file_resized(path, [w, h], 1.0, SurfaceFit::Fill))
    }
    /// Drops cached entries for `path` (e.g. after overwriting embedded cover art).
    pub fn forget(&self, path: &str) {
        let clean = path.strip_prefix("file://").unwrap_or(path);
        if clean.is_empty() { return; }
        self.all.borrow_mut().retain(|k, _| !k.ends_with(clean));
    }
}

pub const FILMS: &[&str] = &["mp4", "webm", "mkv", "mov", "m4v", "avi", "gif"];
/// It moves: a video, or a GIF.
pub fn film(path: &str) -> bool { path.rsplit_once('.').is_some_and(|(_, e)| FILMS.contains(&e.to_lowercase().as_str())) }
/// The first picture of a video: those of a theme have it beside them; for one's own it is taken apart, and drawn when it is ready.
fn first(path: &str, wake: Option<Wake>) -> Option<String> {
    let beside = format!("{}.jpg", path.rsplit_once('.')?.0);
    if std::path::Path::new(&beside).exists() { return Some(beside); }
    let folder = std::env::var_os("XDG_CACHE_HOME").map_or_else(|| std::path::Path::new(&std::env::var_os("HOME").unwrap_or_default()).join(".cache"), Into::into).join("nakar/films");
    let mut h = DefaultHasher::new();
    path.hash(&mut h);
    let to = folder.join(format!("{:016x}.jpg", h.finish()));
    if to.exists() { return Some(to.to_string_lossy().into_owned()); }
    let (half, from) = (to.with_extension("half.jpg"), path.to_owned());
    // Only one takes it, and only once
    if std::fs::create_dir_all(&folder).is_ok() && std::fs::File::create_new(&half).is_ok() {
        std::thread::spawn(move || {
            let done = std::process::Command::new("ffmpeg").args(["-v", "error", "-y", "-i"]).arg(&from).args(["-frames:v", "1"]).arg(&half).status();
            // When it cannot be read, what is half done stays, not to try again with each drawing
            if done.is_ok_and(|s| s.success()) && std::fs::rename(&half, &to).is_ok() && let Some(w) = wake { w(); }
        });
    }
    None
}

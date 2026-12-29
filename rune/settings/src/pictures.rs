//! Pictures: icons of apps, wallpapers, photos. They are read apart, and drawn when they are ready.
use rune::{ImageCache, Image, Pixels, SurfaceFit};
use std::{cell::RefCell, collections::HashMap};

#[derive(Default)]
pub struct Pictures { from: Option<ImageCache>, all: RefCell<HashMap<String, Image>> }
impl Pictures {
    pub fn new(wake: impl Fn() + Send + Sync + 'static) -> Pictures { Pictures { from: Some(ImageCache::new(std::sync::Arc::new(wake))), all: Default::default() } }
    fn get(&self, key: String, load: impl FnOnce(&ImageCache) -> Image) -> Option<Pixels> {
        let from = self.from.as_ref()?;
        let mut all = self.all.borrow_mut();
        let i = all.entry(key).or_insert_with(|| load(from));
        i.is_ready().then(|| i.pixels().clone())
    }
    pub fn sign(&self, name: &str) -> Option<Pixels> {
        if name.is_empty() { return None; }
        self.get(format!("icon {name}"), |c| if name.starts_with('/') { c.file(name, 22.0, 2.0) } else { c.themed_icon(&[name], None, 22.0, 2.0) })
    }
    pub fn file(&self, path: &str, w: f32, h: f32) -> Option<Pixels> {
        let path = path.strip_prefix("file://").unwrap_or(path);
        if path.is_empty() { return None; }
        // Of a video, its first picture is beside it
        let still = [".mp4", ".webm"].iter().find_map(|e| path.strip_suffix(e)).map(|f| format!("{f}.jpg"));
        let path = still.as_deref().unwrap_or(path);
        self.get(format!("{w:.0}x{h:.0} {path}"), |c| c.file_resized(path, [w, h], 2.0, SurfaceFit::Fill))
    }
}

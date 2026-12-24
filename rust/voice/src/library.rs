//! Bridge to `libnakar-voice.so` (voice/voice.c), loaded only when needed: anyone not using voice pays no cost.
use anyhow::{Result, bail};
use std::{
    env,
    ffi::{CString, c_char, c_float, c_int, c_void},
    path::Path,
    sync::OnceLock,
};

type P = *const c_void;

struct Api {
    ear: unsafe extern "C" fn(
        *const c_char,
        *const c_char,
        *const c_char,
        *const c_char,
        c_int,
    ) -> P,
    ear_end: unsafe extern "C" fn(P),
    writes: unsafe extern "C" fn(P, *const c_float, c_int, *mut c_char, c_int) -> c_int,
    attentive: unsafe extern "C" fn(*const c_char, c_float, c_float) -> P,
    attentive_end: unsafe extern "C" fn(P),
    attentive_clean: unsafe extern "C" fn(P),
    attentive_hear: unsafe extern "C" fn(P, *const c_float, c_int) -> c_int,
    attentive_phrase: unsafe extern "C" fn(P, *mut c_int) -> c_int,
    voice: unsafe extern "C" fn(*const c_char, *const c_char, *const c_char, c_int) -> P,
    voice_end: unsafe extern "C" fn(P),
    say: unsafe extern "C" fn(P, *const c_char, c_float, *mut c_int, *mut c_int) -> *mut c_float,
    free: unsafe extern "C" fn(*mut c_float),
}

fn api() -> Result<&'static Api> {
    static API: OnceLock<Option<Api>> = OnceLock::new();
    match API.get_or_init(load) {
        Some(a) => Ok(a),
        None => bail!(nakar_language::t(
            "This system doesn't include Nako's voice engine"
        )),
    }
}

pub fn has() -> bool {
    api().is_ok()
}

// Types match `Api`
#[allow(clippy::missing_transmute_annotations)]
fn load() -> Option<Api> {
    let path = env::var("NAKAR_VOICE")
        .ok()
        .filter(|r| !r.is_empty())
        .or_else(|| option_env!("NAKAR_VOICE").map(String::from))?;
    let path = CString::new(path).ok()?;
    let hand = unsafe { libc::dlopen(path.as_ptr(), libc::RTLD_NOW | libc::RTLD_LOCAL) };
    if hand.is_null() {
        return None;
    }
    macro_rules! sym {
        ($n:literal) => {{
            let p = unsafe { libc::dlsym(hand, concat!($n, "\0").as_ptr().cast()) };
            if p.is_null() {
                return None;
            }
            unsafe { std::mem::transmute::<*mut c_void, _>(p) }
        }};
    }
    Some(Api {
        ear: sym!("nv_ear"),
        ear_end: sym!("nv_ear_end"),
        writes: sym!("nv_write"),
        attentive: sym!("nv_attentive"),
        attentive_end: sym!("nv_attentive_end"),
        attentive_clean: sym!("nv_attentive_clean"),
        attentive_hear: sym!("nv_attentive_hear"),
        attentive_phrase: sym!("nv_attentive_phrase"),
        voice: sym!("nv_voice"),
        voice_end: sym!("nv_voice_end"),
        say: sym!("nv_say"),
        free: sym!("nv_free"),
    })
}

fn c(path: &Path) -> Result<CString> {
    Ok(CString::new(path.to_string_lossy().as_bytes())?)
}

fn loaded(p: P) -> Result<P> {
    if p.is_null() {
        bail!(nakar_language::t("Couldn't open the voice package"));
    }
    Ok(p)
}

/// Transcribes speech to text.
pub struct Ear(P, &'static Api);
impl Ear {
    /// `locale`: "es" or "en"
    pub fn open(o: &crate::packages::Hears, locale: &str) -> Result<Self> {
        let a = api()?;
        let (m, d, l) = (c(&o.model)?, c(&o.writes)?, c(&o.tokens)?);
        let i = CString::new(locale)?;
        let p = unsafe { (a.ear)(m.as_ptr(), d.as_ptr(), l.as_ptr(), i.as_ptr(), 2) };
        Ok(Self(loaded(p)?, a))
    }
    pub fn writes(&self, sound: &[f32]) -> String {
        let mut b = vec![0u8; 4096];
        let n = unsafe {
            (self.1.writes)(
                self.0,
                sound.as_ptr(),
                sound.len() as c_int,
                b.as_mut_ptr().cast(),
                b.len() as c_int,
            )
        };
        b.truncate(n.max(0) as usize);
        String::from_utf8_lossy(&b).trim().to_string()
    }
}
impl Drop for Ear {
    fn drop(&mut self) {
        unsafe { (self.1.ear_end)(self.0) }
    }
}

/// Detects when speech is happening and when it is not.
pub struct Attentive(P, &'static Api);
impl Attentive {
    pub fn open(model: &Path, silence: f32, maximum: f32) -> Result<Self> {
        let a = api()?;
        let m = c(model)?;
        Ok(Self(
            loaded(unsafe { (a.attentive)(m.as_ptr(), silence, maximum) })?,
            a,
        ))
    }
    pub fn clean(&self) {
        unsafe { (self.1.attentive_clean)(self.0) }
    }
    pub fn hears(&self, sound: &[f32]) -> bool {
        unsafe { (self.1.attentive_hear)(self.0, sound.as_ptr(), sound.len() as c_int) != 0 }
    }
    /// A sentence has finished
    pub fn phrase(&self) -> bool {
        let mut from = 0;
        unsafe { (self.1.attentive_phrase)(self.0, &mut from) > 0 }
    }
}
impl Drop for Attentive {
    fn drop(&mut self) {
        unsafe { (self.1.attentive_end)(self.0) }
    }
}

/// Reads aloud.
pub struct Voice(P, &'static Api);
impl Voice {
    pub fn open(model: &Path, tokens: &Path, data: &Path) -> Result<Self> {
        let a = api()?;
        let (m, l, d) = (c(model)?, c(tokens)?, c(data)?);
        Ok(Self(
            loaded(unsafe { (a.voice)(m.as_ptr(), l.as_ptr(), d.as_ptr(), 2) })?,
            a,
        ))
    }
    pub fn say(&self, text: &str, speed: f32) -> Option<(Vec<f32>, u32)> {
        let t = CString::new(text.replace('\0', "")).ok()?;
        let (mut n, mut rhythm) = (0, 0);
        let p = unsafe { (self.1.say)(self.0, t.as_ptr(), speed, &mut n, &mut rhythm) };
        if p.is_null() {
            return None;
        }
        let s = unsafe { std::slice::from_raw_parts(p, n.max(0) as usize) }.to_vec();
        unsafe { (self.1.free)(p) };
        Some((s, rhythm.max(1) as u32))
    }
}
impl Drop for Voice {
    fn drop(&mut self) {
        unsafe { (self.1.voice_end)(self.0) }
    }
}

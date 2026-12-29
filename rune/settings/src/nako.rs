//! Nako, alive: Blood says where each part of it is (blood/nakar/nako.blood) and a shader draws it (rune/nako). Moving, it does not lay out the window again.
use crate::{App, blood};
use rune::{Color, El, ElementShader, Live, ShaderSpec, ShaderUniforms, el};
use std::{array, sync::{Arc, Condvar, Mutex, OnceLock}, time::{Duration, Instant}};

/// What it knows how to do, by the numbers of `LENGTHS` in Blood.
#[derive(Clone, Copy)]
pub enum Do { Greet = 1, Skip, Dance, Laugh, Celebrate, Nod, Claw }
const ASLEEP: u32 = 1;
const TALKING: u32 = 2;
const FRAME: Duration = Duration::from_millis(16);

#[derive(Default)]
struct Want { act: u32, how: u32, look: [f32; 2], seen: bool, new: bool, gone: bool }
pub struct Nako { at: [Live<[f32; 4]>; 12], want: Arc<(Mutex<Want>, Condvar)>, going: OnceLock<()> }
impl Default for Nako {
    fn default() -> Self { Nako { at: rest(0).map(Live::new), want: Default::default(), going: OnceLock::new() } }
}
impl Drop for Nako { fn drop(&mut self) { self.tell(|w| w.gone = true); } }

/// How it is when nothing happens.
fn rest(how: u32) -> [[f32; 4]; 12] {
    let mut out = [[0.0; 4]; 12];
    blood::nako(&mut [0.0; 64], 0, how, [0.0; 2], 0.001, &mut out);
    out
}
impl Nako {
    fn tell(&self, f: impl FnOnce(&mut Want)) {
        let mut w = self.want.0.lock().unwrap_or_else(|e| e.into_inner());
        f(&mut w);
        w.new = true;
        self.want.1.notify_one();
    }
    pub fn play(&self, what: Do) { self.tell(|w| w.act = what as u32); }
    pub fn talk(&self, on: bool) { self.tell(|w| w.how = if on { w.how | TALKING } else { w.how & !TALKING }); }
    pub fn look(&self, to: [f32; 2]) { self.tell(|w| w.look = to); }
    /// Out of sight it does not move.
    pub fn leave(&self) { self.tell(|w| { w.seen = false; w.how &= !TALKING; }); }
    fn seen(&self, asleep: bool) {
        self.going.get_or_init(|| {
            let (want, at) = (self.want.clone(), self.at.clone());
            std::thread::spawn(move || live(&want, &at));
        });
        let how = |w: &Want| if asleep { w.how | ASLEEP } else { w.how & !ASLEEP };
        let same = { let w = self.want.0.lock().unwrap_or_else(|e| e.into_inner()); w.seen && w.how == how(&w) };
        if !same { self.tell(|w| { w.seen = true; w.how = how(w); }); }
    }
    /// The one that moves. `size` is how tall it is, from the ground to its eyes.
    pub fn view(&self, size: f32, look: &str, tone: Color, asleep: bool) -> El {
        self.seen(asleep);
        let at = &self.at;
        draw(size, look, tone, |u| at.iter().fold(u, |u, v| u.live_vec4(v)))
    }
}

fn live(want: &(Mutex<Want>, Condvar), at: &[Live<[f32; 4]>; 12]) {
    let mut keeps = [0.0; 64];
    let mut out = [[0.0; 4]; 12];
    let (mut busy, mut last) = (true, Instant::now());
    loop {
        let (act, how, look) = {
            let mut w = want.0.lock().unwrap_or_else(|e| e.into_inner());
            while !w.seen && !w.gone { w = want.1.wait(w).unwrap_or_else(|e| e.into_inner()); last = Instant::now(); }
            // At rest it is only asked now and then whether it feels like doing something
            if !busy && !w.new { w = want.1.wait_timeout(w, FRAME * 16).unwrap_or_else(|e| e.into_inner()).0; }
            if w.gone { return; }
            w.new = false;
            (std::mem::take(&mut w.act), w.how, w.look)
        };
        let gone = last.elapsed().as_secs_f32().min(0.3);
        last = Instant::now();
        // Never a step so long that the springs fly away
        let steps = (gone / 0.033).ceil().max(1.0);
        busy = false;
        for i in 0..steps as u32 { busy |= blood::nako(&mut keeps, if i == 0 { act } else { 0 }, how, look, gone / steps, &mut out); }
        for (l, v) in at.iter().zip(out) { l.set(v); }
        if busy { std::thread::sleep(FRAME); }
    }
}

/// One that does not move, for the choices.
pub fn still(size: f32, look: &str, tone: Color) -> El {
    static AT: OnceLock<[[f32; 4]; 12]> = OnceLock::new();
    draw(size, look, tone, |u| AT.get_or_init(|| rest(0)).iter().fold(u, |u, v| u.vec4(*v)))
}

/// What is around its body: room to jump and to raise its claws.
const ROOM: [f32; 4] = [-92.0, -110.0, 184.0, 172.0];
fn draw(size: f32, look: &str, tone: Color, at: impl FnOnce(ShaderUniforms) -> ShaderUniforms) -> El {
    static SPEC: OnceLock<ShaderSpec> = OnceLock::new();
    let k = size / 100.0;
    let [r, g, b] = {
        let h = tone.hex();
        let c: [f32; 3] = array::from_fn(|i| u8::from_str_radix(&h[1 + i * 2..3 + i * 2], 16).unwrap_or(0) as f32 / 255.0);
        // A dark one would hide its eyes
        let light = (c[0].max(c[1]).max(c[2]) + c[0].min(c[1]).min(c[2])) / 2.0;
        if light < 0.42 { let up = (0.42 - light * 0.7) / (1.0 - light); c.map(|v| v + (1.0 - v) * up) } else { c }
    };
    // The light ones iridesce, like nacre
    let shine = if r.max(g).max(b) + r.min(g).min(b) > 1.6 { 1.0 } else { 0.12 };
    let square = if look == "pixel" { (size / 34.0).round().max(1.0) / k } else { 0.0 };
    // The order of NAMES in rune/nako/shader: the first of what Blood says goes with the first of all
    let u = at(ShaderUniforms::new().vec4([square, shine, 0.0, 0.0]).vec4(ROOM).vec4([r, g, b, 1.0]));
    let spec = SPEC.get_or_init(|| ShaderSpec::new(include_str!("../../nako/crab.wgsl")));
    el().size((size * 1.3).round(), size).a11y_hidden().child(
        el().absolute((size * 1.3).round() / 2.0 + ROOM[0] * k, size + (ROOM[1] - 50.0) * k).size(ROOM[2] * k, ROOM[3] * k)
            .shader(ElementShader::new(spec).uniforms(u).hide_while_compiling()))
}

pub fn tone(s: &App, id: &str) -> Color {
    let own = |id: &str| match id { "coral" => rune::hex("#ff6b4a"), "pearl" => rune::hex("#f2ede6"), "mint" => rune::hex("#4fc9a8"), "lilac" => rune::hex("#a88bf0"), "honey" => rune::hex("#f3b13c"), v => rune::hex(v) };
    own(id).or_else(|| own(s.theme.mascot().1)).unwrap_or(s.theme.accent)
}

//! In-place live GPU photo editor powered by `adjust.wgsl` and Blood crop/geometry math.
use crate::App;
use crate::grid::TOP_UNDER;
use crate::model::{EditParams, FILTERS, FilterPreset};
use nakar_kit::{
    blood,
    parts::{Button, RIM, font, glass, icon, quiet, segments},
    words::say,
};
use rune::{
    Color, Cursor, El, ElementShader, Phase, Pixels, ScrollSpec, ShaderSpec, ShaderUniforms,
    SurfaceFit, col, el, row, text,
};
use std::sync::OnceLock;

#[derive(Default)]
pub struct EditorState {
    pub open: bool,
    pub path: String,
    pub tab: &'static str, // "lighting" | "color" | "filters" | "crop"
    pub params: EditParams,
    pub past: Vec<EditParams>,
    pub next: Vec<EditParams>,
    pub ratio: f64, // 0 = free, -1 = original, >0 = fixed w/h
    pub compare: bool,
    pub busy: bool,
    pub error: String,
    drag_base: Option<EditParams>,
}

impl EditorState {
    pub fn start(&mut self, path: String) {
        self.open = true;
        self.path = path;
        self.tab = "lighting";
        self.params = EditParams::default();
        self.past.clear();
        self.next.clear();
        self.ratio = 0.0;
        self.compare = false;
        self.busy = false;
        self.error.clear();
        self.drag_base = None;
    }

    pub fn mark(&mut self) {
        self.past.push(self.params.clone());
        if self.past.len() > 60 {
            self.past.remove(0);
        }
        self.next.clear();
    }

    pub fn undo(&mut self) {
        if let Some(prev) = self.past.pop() {
            self.next.push(self.params.clone());
            self.params = prev;
        }
    }

    pub fn redo(&mut self) {
        if let Some(nxt) = self.next.pop() {
            self.past.push(self.params.clone());
            self.params = nxt;
        }
    }

    pub fn apply_filter(&mut self, preset: &FilterPreset) {
        self.mark();
        self.params.apply_filter(preset);
    }

    pub fn turn(&mut self, dir: i32, nat_w: f64, nat_h: f64) {
        self.mark();
        let next_crop = blood::gallery_crop_turn(self.params.crop, dir);
        let flip_sign = if self.params.fh != self.params.fv { -dir } else { dir };
        self.params.turn = (self.params.turn + flip_sign).rem_euclid(4);
        self.params.crop = next_crop;
        if self.ratio != 0.0 {
            self.fit_ratio(nat_w, nat_h);
        }
    }

    pub fn mirror(&mut self, vertical: bool) {
        self.mark();
        self.params.angle = -self.params.angle;
        self.params.crop = blood::gallery_crop_flip(self.params.crop, vertical);
        if vertical {
            self.params.fv = !self.params.fv;
        } else {
            self.params.fh = !self.params.fh;
        }
    }

    pub fn fit_ratio(&mut self, nat_w: f64, nat_h: f64) {
        if self.ratio == 0.0 {
            return;
        }
        let (cw, ch) = if self.params.is_quarter_turned() { (nat_h, nat_w) } else { (nat_w, nat_h) };
        let r = if self.ratio < 0.0 { cw / ch.max(1.0) } else { self.ratio };
        self.params.crop = blood::gallery_crop_fit_ratio(r, cw, ch);
    }
}

fn adjust_spec() -> &'static ShaderSpec {
    static SPEC: OnceLock<ShaderSpec> = OnceLock::new();
    SPEC.get_or_init(|| ShaderSpec::new(include_str!("adjust.wgsl")))
}

fn build_shader(
    px: &Pixels,
    p: &EditParams,
    canvas_w: f32,
    canvas_h: f32,
    crop_mode: bool,
    compare: bool,
    fit: SurfaceFit,
    use_src: bool,
) -> ElementShader {
    let rad = (p.angle as f64).to_radians();
    let scale = blood::gallery_straighten_scale(p.angle, canvas_w as f64, canvas_h as f64) as f32;
    let c = p.crop;
    let u = ShaderUniforms::new()
        .vec4([p.light as f32, p.contrast as f32, p.high as f32, p.shade as f32])
        .vec4([p.sat as f32, p.warm as f32, p.tint as f32, p.fade as f32])
        .vec4([p.vig as f32, if compare { 2.0 } else { 0.0 }, rad as f32, scale])
        .vec4([c[0] as f32, c[1] as f32, c[2] as f32, c[3] as f32])
        .vec4([
            p.turn.rem_euclid(4) as f32,
            if p.fh { 1.0 } else { 0.0 },
            if p.fv { 1.0 } else { 0.0 },
            if crop_mode { 1.0 } else { 0.0 },
        ])
        .vec4([canvas_w.max(1.0), canvas_h.max(1.0), if use_src { 1.0 } else { 0.0 }, 0.0]);
    let mut sh = ElementShader::new(adjust_spec()).uniforms(u).clock(false);
    if !use_src {
        sh = sh.texture_fit(px, fit);
    }
    sh
}

pub fn render_editor(s: &App, w: f32, h: f32) -> El {
    let t = &s.theme;
    let ed = &s.editor;
    let side = w >= 760.0;
    let rim = if w < 620.0 { 10.0 } else { RIM };

    let sheet_w = if side { (w * 0.34).min(330.0) } else { w - 2.0 * rim };
    let sheet_h = if side { h - TOP_UNDER - rim } else { (h * 0.45).min(280.0) };
    let sheet_x = if side { w - sheet_w - rim } else { rim };
    let sheet_y = if side { TOP_UNDER } else { h - sheet_h - rim };

    let area_x = rim;
    let area_y = TOP_UNDER;
    let area_w = (if side { sheet_x } else { w } - rim - area_x).max(100.0);
    let area_h = (if side { h } else { sheet_y } - rim - area_y).max(100.0);

    let (nat_w, nat_h) = s.viewer_nat_size();
    let nat_w = nat_w.max(1.0);
    let nat_h = nat_h.max(1.0);
    let (canvas_w, canvas_h) = if ed.params.is_quarter_turned() {
        (nat_h, nat_w)
    } else {
        (nat_w, nat_h)
    };
    let cropping = ed.tab == "crop";
    let view_crop = if cropping { [0.0, 0.0, 1.0, 1.0] } else { ed.params.crop };
    let cw_eff = (canvas_w * view_crop[2] as f32).max(1.0);
    let ch_eff = (canvas_h * view_crop[3] as f32).max(1.0);
    let k = (area_w / cw_eff).min(area_h / ch_eff);
    let port_w = (cw_eff * k).round().max(1.0);
    let port_h = (ch_eff * k).round().max(1.0);
    let port_x = area_x + ((area_w - port_w) * 0.5).round();
    let port_y = area_y + ((area_h - port_h) * 0.5).round();

    let mut root = el().key("editor-root").size(w, h).fill(t.nav);

    // Live GPU preview port
    let px_opt = s.viewer_pixels(&ed.path);
    if let Some(px) = &px_opt {
        let mut port = el()
            .key("editor-port")
            .absolute(port_x, port_y)
            .size(port_w, port_h)
            .child(
                el().absolute(0.0, 0.0)
                    .size(port_w, port_h)
                    .radius(6.0)
                    .clip_rounded(6.0)
                    .shadow(4.0, 20.0, Color::BLACK.alpha(0.28))
                    .pixels_fit(px, SurfaceFit::Stretch)
                    .shader(build_shader(px, &ed.params, canvas_w, canvas_h, cropping, ed.compare, SurfaceFit::Stretch, false)),
            );

        if cropping {
            port = port.child(render_crop_box(s, port_w, port_h, canvas_w as f64, canvas_h as f64));
        } else {
            port = port.on_drag(|s: &mut App, d, _| {
                s.editor.compare = d.phase == Phase::Down || d.phase == Phase::Move;
            });
        }
        root = root.child(port);

        if ed.compare && !cropping {
            root = root.child(
                el().absolute(port_x + 12.0, port_y + 12.0)
                    .px(10.0)
                    .py(4.0)
                    .radius(10.0)
                    .fill(Color::BLACK.alpha(0.62))
                    .child(text(say("Before")).font(font(12.5, 660.0)).color(Color::WHITE)),
            );
        }
    } else {
        root = root.child(
            el().absolute(area_x, area_y)
                .size(area_w, area_h)
                .center()
                .child(text(say("Can't open this image")).font(font(15.0, 600.0)).color(t.muted)),
        );
    }

    // Controls sheet
    let inner_w = (sheet_w - 36.0).max(160.0);
    let tab_opts = vec![
        ("lighting".into(), say("Light")),
        ("color".into(), say("Color")),
        ("filters".into(), say("Filters")),
        ("crop".into(), say("Crop")),
    ];
    let tabs = segments(s, "ed-tabs", ed.tab, tab_opts, |s, id| {
        s.editor.tab = match id {
            "color" => "color",
            "filters" => "filters",
            "crop" => "crop",
            _ => "lighting",
        };
    });

    let body_content = match ed.tab {
        "color" => col().w(inner_w).shrink_by(0.0).gap(6.0)
            .child(ed_knob(s, "sat", say("Saturation"), "drop", false, inner_w))
            .child(ed_knob(s, "warm", say("Warmth"), "sun", false, inner_w))
            .child(ed_knob(s, "tint", say("Tint"), "filters", false, inner_w))
            .child(ed_knob(s, "fade", say("Fade"), "eye", true, inner_w)),
        "filters" => render_filters(s, px_opt.as_ref(), inner_w),
        "crop" => render_crop_controls(s, inner_w, nat_w as f64, nat_h as f64),
        _ => col().w(inner_w).shrink_by(0.0).gap(6.0)
            .child(ed_knob(s, "light", say("Light"), "sun", false, inner_w))
            .child(ed_knob(s, "contrast", say("Contrast"), "contrast", false, inner_w))
            .child(ed_knob(s, "high", say("Highlights"), "sliders", false, inner_w))
            .child(ed_knob(s, "shade", say("Shadows"), "moon", false, inner_w))
            .child(ed_knob(s, "vig", say("Vignette"), "vignette", true, inner_w)),
    };

    let dirty = ed.params.is_dirty();
    let can_save = dirty && !ed.busy;
    let footer_h = if ed.error.is_empty() { 58.0 } else { 88.0 };
    let body_h = (sheet_h - 62.0 - footer_h).max(40.0);

    let mut save_copy = Button::word(say("Save copy")).size(38.0).go(s, "ed-save-copy", |s, tx| {
        s.save_editor(true, tx);
    });
    let mut save_main = Button::word(if ed.busy { say("Saving…") } else { say("Save") })
        .size(38.0)
        .filled()
        .go(s, "ed-save", |s, tx| {
            s.save_editor(false, tx);
        });
    if !can_save {
        save_copy = save_copy.opacity(0.42);
        save_main = save_main.opacity(0.42);
    }

    let sheet = glass(t, 26.0, 0.88)
        .key("editor-sheet")
        .absolute(sheet_x, sheet_y)
        .size(sheet_w, sheet_h)
        .shadow(4.0, 22.0, Color::BLACK.alpha(0.14))
        .on_press(|_: &mut App| {})
        .child(
            col()
                .size(sheet_w, sheet_h)
                .px(18.0)
                .py(14.0)
                .gap(10.0)
                .child(row().w(inner_w).justify_center().child(tabs))
                .child(
                    col()
                        .key("ed-body-scroll")
                        .w(inner_w)
                        .h(body_h)
                        .scroll(ScrollSpec::default())
                        .child(body_content),
                )
                .child(
                    col()
                        .w(inner_w)
                        .gap(8.0)
                        .children((!ed.error.is_empty()).then(|| {
                            text(ed.error.clone()).font(font(12.5, 560.0)).color(t.danger).wrap()
                        }))
                        .child(
                            row()
                                .w(inner_w)
                                .gap(8.0)
                                .child(save_copy.grow(1.0))
                                .child(save_main.grow(1.0)),
                        ),
                ),
        );

    root.child(sheet)
}

fn ed_knob(s: &App, key: &'static str, label: String, ic: &'static str, half: bool, w: f32) -> El {
    let t = &s.theme;
    let raw = s.editor.params.get_slider(key);
    let norm = if half { raw.clamp(0.0, 1.0) } else { (raw.clamp(-1.0, 1.0) + 1.0) * 0.5 } as f32;
    let active = raw.abs() > 0.001;
    let knob = 16.0;
    let x = knob * 0.5 + norm * (w - knob).max(1.0);
    let zero = if half { 0.0 } else { w * 0.5 };

    col()
        .key(format!("ed-knob-{key}"))
        .w(w)
        .h(52.0)
        .gap(4.0)
        .child(
            row()
                .w(w)
                .gap(8.0)
                .center_y()
                .child(icon(ic, 16.0, if active { t.accent_text } else { t.muted }))
                .child(text(label).font(font(13.0, 580.0)).color(t.text).grow(1.0))
                .child(quiet(t, format!("{}", (raw * 100.0).round() as i32))),
        )
        .child(
            el().key(format!("ed-sl-{key}"))
                .size(w, 24.0)
                .cursor(Cursor::Pointer)
                .on_drag(move |s: &mut App, d, _| {
                    if d.phase == Phase::Down {
                        s.editor.mark();
                    }
                    let mut n = ((d.x - knob * 0.5) / (w - knob).max(1.0)).clamp(0.0, 1.0);
                    if !half && (n - 0.5).abs() < 0.025 {
                        n = 0.5;
                    }
                    let v = if half { n as f64 } else { n as f64 * 2.0 - 1.0 };
                    s.editor.params.set_slider(key, (v * 100.0).round() / 100.0);
                })
                .child(el().absolute(0.0, 9.0).size(w, 6.0).radius(3.0).fill(t.ink(0.14)))
                .child(
                    el().absolute(zero.min(x), 9.0)
                        .size((x - zero).abs(), 6.0)
                        .radius(3.0)
                        .fill(t.accent)
                        .opacity(if active { 1.0 } else { 0.0 }),
                )
                .child(
                    el().absolute(x - knob * 0.5, 4.0)
                        .size(knob, knob)
                        .radius(8.0)
                        .fill(Color::WHITE)
                        .border(1.0, Color::BLACK.alpha(0.10))
                        .shadow(1.0, 4.0, Color::BLACK.alpha(0.18)),
                ),
        )
}

fn render_filters(s: &App, px: Option<&Pixels>, w: f32) -> El {
    let t = &s.theme;
    let cols = ((w / 92.0).floor() as usize).max(3);
    let gap = 8.0;
    let tw = ((w - gap * (cols - 1) as f32) / cols as f32).floor().max(48.0);
    let mut rows_col = col().w(w).shrink_by(0.0).gap(10.0);
    let mut i = 0;
    while i < FILTERS.len() {
        let mut r = row().w(w).gap(gap);
        for c in 0..cols {
            if let Some(preset) = FILTERS.get(i + c) {
                let on = s.editor.params.matches_filter(preset);
                let mut fp = EditParams::default();
                fp.apply_filter(preset);
                let pr: FilterPreset = *preset;
                let mut box_el = el()
                    .size(tw, tw)
                    .radius(12.0)
                    .clip_rounded(12.0)
                    .fill(t.ink(0.08));
                if let Some(p) = px {
                    box_el = box_el.child(
                        el().absolute(0.0, 0.0)
                            .size(tw, tw)
                            .pixels_fit(p, SurfaceFit::Fill)
                            .shader(build_shader(p, &fp, 1.0, 1.0, false, false, SurfaceFit::Fill, true)),
                    );
                }
                if on {
                    box_el = box_el.border(3.0, t.accent);
                }
                r = r.child(
                    col()
                        .key(format!("flt-{}", preset.name))
                        .w(tw)
                        .gap(4.0)
                        .cursor(Cursor::Pointer)
                        .on_press(move |s: &mut App| s.editor.apply_filter(&pr))
                        .child(box_el)
                        .child(
                            row().w(tw).justify_center().child(
                                text(say(preset.name))
                                    .font(font(11.5, if on { 680.0 } else { 520.0 }))
                                    .color(if on { t.accent_text } else { t.text })
                                    .truncate(),
                            ),
                        ),
                );
            } else {
                r = r.child(el().size(tw, 1.0));
            }
        }
        rows_col = rows_col.child(r);
        i += cols;
    }
    rows_col
}

fn render_crop_controls(s: &App, w: f32, nat_w: f64, nat_h: f64) -> El {
    let t = &s.theme;
    let angle = s.editor.params.angle;
    let norm = ((angle.clamp(-45.0, 45.0) + 45.0) / 90.0) as f32;
    let knob = 16.0;
    let x = knob * 0.5 + norm * (w - knob).max(1.0);
    let zero = w * 0.5;

    let ratio_btns: Vec<(&str, f64)> = vec![
        // untranslated: numeric aspect ratios except Free/Original handled below
        ("Free", 0.0), ("Original", -1.0), ("1:1", 1.0), ("4:3", 4.0 / 3.0),
        ("3:4", 3.0 / 4.0), ("16:9", 16.0 / 9.0), ("9:16", 9.0 / 16.0),
    ];
    let mut r_row1 = row().w(w).gap(6.0);
    let mut r_row2 = row().w(w).gap(6.0);
    for (idx, (lbl, val)) in ratio_btns.into_iter().enumerate() {
        let on = (s.editor.ratio - val).abs() < 0.001;
        let word = if idx < 2 { say(lbl) } else { lbl.to_string() };
        let b = Button::word(word).size(32.0).on(on).go(s, format!("ratio-{idx}"), move |s, _| {
            s.editor.ratio = val;
            if val != 0.0 {
                s.editor.mark();
                s.editor.fit_ratio(nat_w, nat_h);
            }
        });
        if idx < 4 {
            r_row1 = r_row1.child(b);
        } else {
            r_row2 = r_row2.child(b);
        }
    }

    col()
        .w(w)
        .shrink_by(0.0)
        .gap(14.0)
        .child(
            row()
                .w(w)
                .gap(6.0)
                .child(Button::sign("rotate", say("Rotate left  ·  Shift+R")).size(40.0).go(s, "ed-rot-l", move |s, _| s.editor.turn(-1, nat_w, nat_h)))
                .child(Button::sign("turn", say("Rotate right  ·  R")).size(40.0).go(s, "ed-rot-r", move |s, _| s.editor.turn(1, nat_w, nat_h)))
                .child(Button::sign("flip", say("Flip horizontally  ·  H")).size(40.0).go(s, "ed-flip-h", |s, _| s.editor.mirror(false)))
                .child(
                    el().key("ed-flip-v")
                        .role("button")
                        .label(say("Flip vertically  ·  V"))
                        .size(40.0, 40.0)
                        .radius(20.0)
                        .fill(t.ink(0.07))
                        .hover(t.ink(0.11))
                        .center()
                        .cursor(Cursor::Pointer)
                        .help(say("Flip vertically  ·  V"))
                        .on_press(|s: &mut App| s.editor.mirror(true))
                        .child(icon("flip", 17.0, t.text).rotate(std::f32::consts::FRAC_PI_2)),
                ),
        )
        .child(
            col()
                .w(w)
                .gap(4.0)
                .child(
                    row()
                        .w(w)
                        .child(text(say("Straighten")).font(font(13.0, 580.0)).color(t.text).grow(1.0))
                        .child(quiet(t, format!("{:.1}°", angle))),
                )
                .child(
                    el().key("ed-angle-sl")
                        .size(w, 24.0)
                        .cursor(Cursor::Pointer)
                        .on_drag(move |s: &mut App, d, _| {
                            if d.phase == Phase::Down {
                                s.editor.mark();
                            }
                            let mut n = ((d.x - knob * 0.5) / (w - knob).max(1.0)).clamp(0.0, 1.0);
                            if (n - 0.5).abs() < 0.025 {
                                n = 0.5;
                            }
                            s.editor.params.angle = (((n as f64 * 90.0) - 45.0) * 10.0).round() / 10.0;
                        })
                        .child(el().absolute(0.0, 9.0).size(w, 6.0).radius(3.0).fill(t.ink(0.14)))
                        .child(
                            el().absolute(zero.min(x), 9.0)
                                .size((x - zero).abs(), 6.0)
                                .radius(3.0)
                                .fill(t.accent)
                                .opacity(if angle.abs() > 0.05 { 1.0 } else { 0.0 }),
                        )
                        .child(
                            el().absolute(x - knob * 0.5, 4.0)
                                .size(knob, knob)
                                .radius(8.0)
                                .fill(Color::WHITE)
                                .border(1.0, Color::BLACK.alpha(0.10))
                                .shadow(1.0, 4.0, Color::BLACK.alpha(0.18)),
                        ),
                ),
        )
        .child(text(say("Aspect ratio")).font(font(13.0, 580.0)).color(t.text))
        .child(col().w(w).gap(6.0).child(r_row1).child(r_row2))
}

fn render_crop_box(s: &App, pw: f32, ph: f32, canvas_w: f64, canvas_h: f64) -> El {
    let c = s.editor.params.crop;
    let rx = (c[0] as f32 * pw).round();
    let ry = (c[1] as f32 * ph).round();
    let rw = (c[2] as f32 * pw).round().max(12.0);
    let rh = (c[3] as f32 * ph).round().max(12.0);
    let veil = Color::BLACK.alpha(0.58);

    let mut overlay = el()
        .key("crop-overlay")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        // 4 veil rectangles outside crop box
        .child(el().absolute(0.0, 0.0).size(pw, ry.max(0.0)).fill(veil))
        .child(el().absolute(0.0, ry + rh).size(pw, (ph - ry - rh).max(0.0)).fill(veil))
        .child(el().absolute(0.0, ry).size(rx.max(0.0), rh).fill(veil))
        .child(el().absolute(rx + rw, ry).size((pw - rx - rw).max(0.0), rh).fill(veil))
        // Crop rectangle + rule-of-thirds + drag to move
        .child(
            el().key("crop-box")
                .absolute(rx, ry)
                .size(rw, rh)
                .border(1.5, Color::WHITE.alpha(0.88))
                .cursor(Cursor::Grab)
                .on_drag(move |s: &mut App, d, _| {
                    if d.phase == Phase::Down {
                        s.editor.mark();
                        s.editor.drag_base = Some(s.editor.params.clone());
                    } else if let Some(base) = s.editor.drag_base.clone() {
                        let dx = d.dx as f64 / pw.max(1.0) as f64;
                        let dy = d.dy as f64 / ph.max(1.0) as f64;
                        s.editor.params.crop = blood::gallery_crop_move(base.crop, dx, dy);
                        if d.phase == Phase::Up {
                            s.editor.drag_base = None;
                        }
                    }
                })
                .child(el().absolute(rw / 3.0, 0.0).size(1.0, rh).fill(Color::WHITE.alpha(0.3)))
                .child(el().absolute(rw * 2.0 / 3.0, 0.0).size(1.0, rh).fill(Color::WHITE.alpha(0.3)))
                .child(el().absolute(0.0, rh / 3.0).size(rw, 1.0).fill(Color::WHITE.alpha(0.3)))
                .child(el().absolute(0.0, rh * 2.0 / 3.0).size(rw, 1.0).fill(Color::WHITE.alpha(0.3))),
        );

    let handles: [(i32, i32); 8] = [
        (-1, -1), (1, -1), (-1, 1), (1, 1), (0, -1), (0, 1), (-1, 0), (1, 0),
    ];
    for (hi, (sx, sy)) in handles.into_iter().enumerate() {
        let corner = sx != 0 && sy != 0;
        let gw = if corner { 16.0 } else if sx != 0 { 6.0 } else { 26.0 };
        let gh = if corner { 16.0 } else if sx != 0 { 26.0 } else { 6.0 };
        let hx = rx + rw * ((sx + 1) as f32 * 0.5) - 18.0;
        let hy = ry + rh * ((sy + 1) as f32 * 0.5) - 18.0;
        overlay = overlay.child(
            el().key(format!("crop-grip-{hi}"))
                .absolute(hx, hy)
                .size(36.0, 36.0)
                .center()
                .cursor(Cursor::Pointer)
                .on_drag(move |s: &mut App, d, _| {
                    if d.phase == Phase::Down {
                        s.editor.mark();
                        s.editor.drag_base = Some(s.editor.params.clone());
                    } else if let Some(base) = s.editor.drag_base.clone() {
                        let dx = d.dx as f64 / pw.max(1.0) as f64;
                        let dy = d.dy as f64 / ph.max(1.0) as f64;
                        let r = if s.editor.ratio < 0.0 {
                            canvas_w / canvas_h.max(1.0)
                        } else {
                            s.editor.ratio
                        };
                        s.editor.params.crop = blood::gallery_crop_pull(
                            base.crop, sx, sy, dx, dy, r, canvas_w, canvas_h,
                        );
                        if d.phase == Phase::Up {
                            s.editor.drag_base = None;
                        }
                    }
                })
                .child(
                    el().size(gw, gh)
                        .radius(gw.min(gh) * 0.5)
                        .fill(Color::WHITE)
                        .border(1.0, Color::BLACK.alpha(0.28)),
                ),
        );
    }
    overlay
}

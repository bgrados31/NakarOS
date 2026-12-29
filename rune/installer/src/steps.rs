//! All 13 NakarOS Installer steps (`nacre/Step*.qml`, `OwnDisk.qml`, `KeyMap.qml`,
//! `Orbit.qml`, `Pearl.qml`, `AirRow.qml`, `Card.qml`, `Pill.qml`, `Seek.qml`).
use crate::App;
use crate::model::{
    DiskInfo, SHARE_USES, SHOP_KINDS, StripKind, gb_round, ink, lang_name, piece_name,
    share_least_bytes, share_next, share_strip, shop_app_name, shop_kind_name, shop_what,
    staying_parts, tint_label,
};
use nakar_kit::{
    blood,
    parts::{font, icon, input, title_font},
    words::{fill, fold, said, say},
};
use rune::{
    Color, Cursor, Drag, El, ElementShader, Phase, ScrollSpec, ShaderSpec, ShaderUniforms,
    SurfaceFit, TextEdit, Tx, col, edit_access, el, row, text,
};
use std::sync::OnceLock;

fn pearl_spec() -> &'static ShaderSpec {
    static SPEC: OnceLock<ShaderSpec> = OnceLock::new();
    SPEC.get_or_init(|| ShaderSpec::new(include_str!("pearl.wgsl")))
}

pub fn render_pearl_backdrop(s: &App, w: f32, h: f32, cx: f32, cy: f32, r: f32, dim: f32) -> El {
    let page = s.page();
    let land = if page == "place" { 1.0 } else { 0.0 };
    let split = if page == "disk" && dim < 0.01 && s.disk().is_some() { 1.0 } else { 0.0 };
    let cut = if s.way == "erase" {
        -0.1
    } else if s.disk().is_some() && s.way.is_empty() {
        1.1
    } else if s.disk().is_some() {
        1.0 - (s.mine_bytes() as f32 / (s.shared_bytes().max(1) as f32))
    } else {
        0.5
    };
    let ring = if page == "connection" { 1.0 } else { 0.0 };
    let joined = if s.air.connected() { 1.0 } else { 0.0 };
    let scan = if (page == "computer" && !s.orbit_done)
        || (page == "disk" && s.disks.is_none() && !s.blind)
    {
        1.0
    } else {
        0.0
    };
    let grow = if page == "install" { 1.0 } else { 0.0 };
    let level = 0.1 + 0.9 * s.progress;
    let arc = if page == "you" { 1.0 } else { 0.0 };
    let amount = s.password_strength();
    let tinted = if matches!(page, "you" | "summary" | "done") {
        if s.color == "pearl" { 0.3 } else { 0.86 }
    } else {
        0.0
    };
    let tint = ink::tint_rgb(&s.color);
    let (pin_lon, pin_lat, zone_num) = if let Some(c) = s.city() {
        (
            (c.lon as f32).to_radians(),
            (c.lat as f32).to_radians(),
            crate::model::zone_number(&c.zone),
        )
    } else {
        (0.0, -2.0, 0.0)
    };
    let live_clock = page == "install" || (page == "connection" && !s.air.connected()) || scan > 0.0;

    let u = ShaderUniforms::new()
        .vec4([w.max(1.0), h.max(1.0), cx, cy])
        .vec4([r.max(1.0), land, split, cut])
        .vec4([ring, joined, scan, grow])
        .vec4([level, 1.5, dim, arc])
        .vec4([amount, tinted, zone_num, s.ripple_since])
        .vec4([s.spin_x as f32, s.spin_y as f32, pin_lon, pin_lat])
        .vec4([s.pointer_x, s.pointer_y, 8.0, if live_clock { 1.0 } else { 0.0 }])
        .vec4([0.0, 0.0, 9.0, 0.0])
        .vec4([tint[0], tint[1], tint[2], 1.0]);

    let mut sh = ElementShader::new(pearl_spec()).uniforms(u).clock(live_clock);
    if let Some(px) = s.kit.pictures.exact(&s.world_path, 180.0, 69.0) {
        sh = sh.texture_fit(&px, SurfaceFit::Fill);
    }

    el().key("inst-pearl")
        .absolute(0.0, 0.0)
        .size(w, h)
        .fill(ink::night())
        .shader(sh)
}

// ── Shared Installer primitives (`Pill.qml`, `Card.qml`, `Menu0.qml`) ───────
pub fn pill(
    key: impl Into<String>,
    ic: &'static str,
    label: String,
    after: &'static str,
    kind: &'static str,
    enabled: bool,
    tall: f32,
    act: impl Fn(&mut App, &mut Tx) + 'static,
) -> El {
    let (bg, hov, fg, brd) = match kind {
        "go" => (ink::foam(), Color::WHITE, ink::deep(), Color::TRANSPARENT),
        "bad" => (ink::red(), ink::bad(), ink::deep(), Color::TRANSPARENT),
        _ => (ink::fill(), ink::over(), ink::foam(), ink::line()),
    };
    let mut r = row()
        .key(key.into())
        .h(tall)
        .px(if label.is_empty() { 12.0 } else { 18.0 })
        .gap(8.0)
        .center()
        .radius(tall * 0.5)
        .fill(bg)
        .border(1.0, brd)
        .opacity(if enabled { 1.0 } else { 0.35 });
    if !ic.is_empty() {
        r = r.child(icon(ic, 17.0, fg));
    }
    if !label.is_empty() {
        r = r.child(text(label).font(font(14.5, 650.0)).color(fg));
    }
    if !after.is_empty() {
        r = r.child(icon(after, 14.0, fg));
    }
    if enabled {
        r = r.hover(hov).cursor(Cursor::Pointer).on_press(act);
    }
    r
}

pub fn card_tile(
    s: &App,
    key: impl Into<String>,
    w: f32,
    title: String,
    body: String,
    marks: &[(String, usize)],
    on: bool,
    act: impl Fn(&mut App, &mut Tx) + 'static,
) -> El {
    let mut c = col()
        .key(key.into())
        .w(w)
        .min_h(94.0)
        .padding(18.0)
        .gap(6.0)
        .radius(24.0)
        .fill(if on { Color::srgba_u8(0xBE, 0xE8, 0xE8, 0x36) } else { ink::fill() })
        .hover(ink::over())
        .border(if on { 2.0 } else { 1.0 }, if on { ink::foam() } else { ink::line() })
        .cursor(Cursor::Pointer)
        .on_press(act)
        .child(
            row()
                .w(w - 36.0)
                .gap(8.0)
                .center_y()
                .child(text(title).font(title_font(s, 17.0)).color(ink::foam()).wrap().w(w - 64.0).grow(1.0))
                .child(if on {
                    el().size(22.0, 22.0)
                        .radius(11.0)
                        .fill(ink::foam())
                        .center()
                        .child(icon("check", 13.0, ink::deep()))
                } else {
                    el().size(22.0, 22.0).radius(11.0).border(1.5, ink::line())
                }),
        );
    if !body.is_empty() {
        c = c.child(text(body).font(font(13.5, 480.0)).color(ink::dim()).wrap().w(w - 36.0));
    }
    if !marks.is_empty() {
        let mut mcol = col().w(w - 36.0).pt(6.0).gap(5.0);
        for (lbl, score) in marks {
            let mut dots = row().gap(4.0).center_y();
            for i in 0..5 {
                dots = dots.child(
                    el().size(8.0, 8.0)
                        .radius(4.0)
                        .fill(if i < *score { ink::foam() } else { ink::line() }),
                );
            }
            mcol = mcol.child(
                row()
                    .w(w - 36.0)
                    .center_y()
                    .child(text(lbl.clone()).font(font(12.5, 560.0)).color(ink::dim()).grow(1.0))
                    .child(dots),
            );
        }
        c = c.child(mcol);
    }
    c
}

#[derive(Clone)]
pub struct MenuRow {
    pub id: String,
    pub name: String,
    pub detail: String,
    pub on: bool,
    pub off: bool,
    pub done: bool,
}

pub fn render_menu0(
    key: &'static str,
    x: f32,
    y: f32,
    w: f32,
    max_h: f32,
    rows: &[MenuRow],
    pick: impl Fn(&mut App, String, &mut Tx) + Clone + 'static,
) -> El {
    let mut inner = col().w(w - 12.0).shrink_by(0.0).gap(2.0);
    for (idx, r) in rows.iter().enumerate() {
        let id = r.id.clone();
        let cb = pick.clone();
        let mut item = row()
            .key(format!("{key}-{idx}"))
            .w(w - 12.0)
            .min_h(40.0)
            .px(12.0)
            .py(6.0)
            .gap(10.0)
            .center_y()
            .radius(14.0)
            .fill(if r.on { Color::srgba_u8(0xBE, 0xE8, 0xE8, 0x30) } else { Color::TRANSPARENT })
            .opacity(if r.off { 0.36 } else { 1.0 })
            .child(if r.on {
                el().size(8.0, 8.0).radius(4.0).fill(ink::red())
            } else if r.done {
                icon("check", 14.0, ink::good())
            } else {
                el().size(14.0, 14.0)
            })
            .child(
                col()
                    .grow(1.0)
                    .min_w(0.0)
                    .child(text(r.name.clone()).font(font(14.0, if r.on { 660.0 } else { 540.0 })).color(ink::foam()).truncate()),
            );
        if !r.detail.is_empty() {
            item = item.child(text(r.detail.clone()).font(font(12.0, 500.0)).color(ink::dim()).truncate());
        }
        if !r.off {
            item = item
                .hover(ink::over())
                .cursor(Cursor::Pointer)
                .on_press(move |s: &mut App, tx: &mut Tx| cb(s, id.clone(), tx));
        }
        inner = inner.child(item);
    }

    el().key(key)
        .absolute(x, y)
        .w(w)
        .max_h(max_h)
        .padding(6.0)
        .radius(20.0)
        .fill(ink::panel())
        .border(1.0, ink::line())
        .shadow(10.0, 28.0, Color::BLACK.alpha(0.45))
        .on_press(|_: &mut App| {})
        .child(col().w(w - 12.0).max_h((max_h - 12.0).max(80.0)).scroll(ScrollSpec::default()).child(inner))
}

fn ocean_input(s: &App, key: &'static str, edit: &TextEdit, hint: &str, secret: bool) -> El {
    let mut t = s.theme.clone();
    t.text = ink::foam();
    t.muted = ink::dim();
    t.accent = ink::red();
    t.panel = ink::panel();
    input(&t, key, edit, hint, secret)
}

// ── 1. StepLanguage ─────────────────────────────────────────────────────────
pub fn render_language(s: &App, w: f32, h: f32) -> El {
    let all = s.offered_langs();
    let cur_idx = all.iter().position(|l| l.id == s.tongue).unwrap_or(0);
    let halfway = all.get(cur_idx).is_some_and(|l| !l.full);

    let list_w = 360.0f32.min((w * 0.44).max(260.0));
    let list_x = if w >= 720.0 { w * 0.5 + 24.0 } else { (w - list_w) * 0.5 };
    let list_y = if w >= 720.0 { 96.0 } else { h * 0.46 };
    let list_h = (h - list_y - 128.0).max(160.0);

    let mut inner = col().w(list_w).shrink_by(0.0).gap(4.0);
    for (idx, item) in all.iter().enumerate() {
        let on = item.id == s.tongue;
        let id_cl = item.id.clone();
        let dist = (idx as i32 - cur_idx as i32).abs();
        let alpha = if on { 1.0 } else if dist <= 2 { 0.78 } else { 0.55 };
        inner = inner.child(
            row()
                .key(format!("lg-{}", item.id))
                .w(list_w)
                .h(48.0)
                .px(14.0)
                .gap(14.0)
                .center_y()
                .radius(16.0)
                .fill(if on { Color::srgba_u8(0xBE, 0xE8, 0xE8, 0x26) } else { Color::TRANSPARENT })
                .hover(ink::fill())
                .cursor(Cursor::Pointer)
                .opacity(alpha)
                .on_press(move |s: &mut App| s.speak(&id_cl))
                .child(if on {
                    el().size(9.0, 9.0).radius(4.5).fill(ink::red())
                } else {
                    el().size(9.0, 9.0)
                })
                .child(
                    text(lang_name(&item.id).to_string())
                        .font(title_font(s, if on { 25.0 } else { 20.0 }))
                        .color(if on { Color::WHITE } else { ink::dim() })
                        .truncate(),
                ),
        );
    }

    let mut root = el()
        .size(w, h)
        .child(
            col()
                .key("lg-scroll")
                .absolute(list_x, list_y)
                .size(list_w, list_h)
                .scroll(ScrollSpec::default())
                .child(inner),
        );

    if halfway {
        root = root.child(
            el().absolute(list_x + 14.0, list_y + list_h + 6.0)
                .w(list_w - 20.0)
                .child(
                    text(say("NakarOS is not in this language yet: its screens will be in English"))
                        .font(font(13.0, 480.0))
                        .color(ink::dim())
                        .wrap()
                        .w(list_w - 20.0),
                ),
        );
    }
    root
}

// ── 2. StepPlace ────────────────────────────────────────────────────────────
pub fn render_place(s: &App, w: f32, h: f32, cx: f32, cy: f32, r: f32) -> El {
    // Interactive globe drag + click to pick nearest city
    let globe_area = el()
        .key("pl-globe")
        .absolute(0.0, 0.0)
        .size(w, h)
        .cursor(Cursor::Pointer)
        .on_drag(move |s: &mut App, d: &mut Drag, _: &mut Tx| {
            match d.phase {
                Phase::Down => {
                    s.city_open = false;
                    s.globe_drag_origin = Some((s.spin_x, s.spin_y, d.x, d.y));
                    s.globe_dragged = false;
                }
                Phase::Move => {
                    if let Some((ox, oy, x0, y0)) = s.globe_drag_origin {
                        let dx = d.x - x0;
                        let dy = d.y - y0;
                        if dx.hypot(dy) > 4.0 {
                            s.globe_dragged = true;
                            let rr = r.max(40.0) as f64;
                            s.spin_x = ox - (dx as f64) / rr;
                            s.spin_y = (oy + (dy as f64) / rr).clamp(-1.25, 1.25);
                        }
                    }
                }
                Phase::Up => {
                    if !s.globe_dragged {
                        s.pick_city_at(d.x, d.y, cx, cy, r);
                    }
                    s.globe_drag_origin = None;
                }
            }
        });

    let mut root = el().size(w, h).child(globe_area);

    // Floating city + local clock tag projected onto the 3D sphere
    if let Some(c) = s.city() {
        let (px, py, near) = s.project_city(c, cx, cy, r);
        if near > 0.12 {
            let tag_x = (px + 14.0).clamp(16.0, (w - 220.0).max(16.0));
            let tag_y = (py - 16.0).clamp(96.0, (h - 130.0).max(96.0));
            root = root.child(
                row()
                    .absolute(tag_x, tag_y)
                    .h(32.0)
                    .px(12.0)
                    .gap(8.0)
                    .center_y()
                    .radius(14.0)
                    .fill(Color::srgba_u8(0x05, 0x26, 0x2E, 0xDD))
                    .border(1.0, ink::line())
                    .child(text(c.city.clone()).font(font(13.5, 640.0)).color(ink::foam()))
                    .child(text(s.city_clock_str()).font(font(13.0, 500.0)).color(ink::dim())),
            );
        }
    }

    // Searchable city Seek box on the left
    let sw = 290.0f32.min((w - 56.0).max(200.0));
    let cur_label = s
        .city()
        .map(|c| format!("{}, {}", c.city, s.country_label(c)))
        .unwrap_or_else(|| say("Search for a city or a country"));
    let search_bar = row()
        .key("pl-seek-box")
        .absolute(28.0, 112.0)
        .w(sw)
        .h(46.0)
        .px(14.0)
        .gap(8.0)
        .center_y()
        .radius(23.0)
        .fill(ink::panel())
        .border(1.0, if s.city_open { ink::foam() } else { ink::line() })
        .on_press(|s: &mut App, tx: &mut Tx| {
            s.city_open = true;
            tx.focus("pl-seek-in", false); // untranslated
        })
        .child(icon("search", 16.0, ink::dim()))
        .child(
            ocean_input(s, "pl-seek-in", &s.city_search, &cur_label, false)
                .on_edit(edit_access(|s: &mut App| {
                    s.city_open = true;
                    &mut s.city_search
                }))
                .grow(1.0),
        );
    root = root.child(search_bar);

    if s.city_open {
        let q = fold(s.city_search.text.trim());
        let rows: Vec<MenuRow> = s
            .places
            .cities
            .iter()
            .filter(|c| {
                if q.is_empty() {
                    return true;
                }
                fold(&c.city).contains(&q)
                    || fold(&s.country_label(c)).contains(&q)
                    || fold(&c.country).contains(&q)
            })
            .take(60)
            .map(|c| MenuRow {
                id: c.zone.clone(),
                name: c.city.clone(),
                detail: s.country_label(c),
                on: c.zone == s.zone,
                off: false,
                done: false,
            })
            .collect();
        root = root.child(render_menu0(
            "pl-cities",
            28.0,
            164.0,
            sw,
            (h - 290.0).max(120.0),
            &rows,
            |s, zone, tx| {
                s.choose_zone(&zone);
                s.globe_zoom = s.globe_zoom.max(1.35);
                s.city_open = false;
                s.city_search = TextEdit::new("");
                tx.blur();
            },
        ));
    }

    // Zoom +/- buttons on the right
    root = root.child(
        col()
            .absolute(w - 76.0, (h - 106.0) * 0.5)
            .gap(10.0)
            .child(
                el().key("pl-zin")
                    .size(48.0, 48.0)
                    .radius(24.0)
                    .fill(ink::fill())
                    .hover(ink::over())
                    .border(1.0, ink::line())
                    .center()
                    .cursor(Cursor::Pointer)
                    .help(say("Closer"))
                    .on_press(|s: &mut App| s.globe_zoom = (s.globe_zoom * 1.35).clamp(1.0, 3.0))
                    .child(text("+").font(font(22.0, 600.0)).color(ink::foam())),
            )
            .child(
                el().key("pl-zout")
                    .size(48.0, 48.0)
                    .radius(24.0)
                    .fill(ink::fill())
                    .hover(ink::over())
                    .border(1.0, ink::line())
                    .center()
                    .cursor(Cursor::Pointer)
                    .help(say("Farther"))
                    .on_press(|s: &mut App| s.globe_zoom = (s.globe_zoom * 0.74).clamp(1.0, 3.0))
                    .child(text("−").font(font(22.0, 600.0)).color(ink::foam())),
            ),
    );

    root
}

// ── 3. StepKeyboard ─────────────────────────────────────────────────────────
pub fn render_keyboard(s: &App, w: f32, h: f32) -> El {
    let bw = 700.0f32.min((w - 48.0).max(320.0));
    let sw = 420.0f32.min(bw);
    let cur_board = s.board_label(&s.layout, &s.variant);

    let search_bar = row()
        .key("kb-seek-box")
        .w(sw)
        .h(46.0)
        .px(14.0)
        .gap(8.0)
        .center_y()
        .radius(23.0)
        .fill(ink::panel())
        .border(1.0, if s.kb_open { ink::foam() } else { ink::line() })
        .on_press(|s: &mut App, tx: &mut Tx| {
            s.kb_open = !s.kb_open;
            if s.kb_open {
                tx.focus("kb-seek-in", false); // untranslated
            }
        })
        .child(icon("keyboard", 17.0, ink::dim()))
        .child(
            ocean_input(s, "kb-seek-in", &s.kb_search, &cur_board, false)
                .on_edit(edit_access(|s: &mut App| {
                    s.kb_open = true;
                    &mut s.kb_search
                }))
                .grow(1.0),
        )
        .child(icon("chev", 14.0, ink::dim()));

    // Drawn 4-row XKB keyboard (`KeyMap.qml`)
    let gap = 6.0f32;
    let unit = (bw + gap) / 15.0;
    let mut kb_rows = col().w(bw).gap(7.0);
    if let Some(printed) = &s.printed {
        let edges: [[f32; 2]; 4] = [
            [0.0, 1.75],
            [1.45, 1.45],
            [1.75, 1.05],
            [if printed.rows.get(3).is_some_and(|r| r.len() > 10) { 1.25 } else { 2.25 }, 2.55],
        ];
        for (ri, rdata) in printed.rows.iter().take(4).enumerate() {
            let side = edges[ri];
            let each = (15.0 - side[0] - side[1]) * unit / (rdata.len().max(1) as f32);
            let mut r = row().w(bw).h(46.0).gap(gap);
            if side[0] > 0.0 {
                r = r.child(
                    el().size((side[0] * unit - gap).max(16.0), 46.0)
                        .radius(10.0)
                        .fill(Color::srgb_u8(0x3A, 0x5A, 0x62)),
                );
            }
            for k in rdata {
                let kw = (each - gap).max(18.0);
                let both = !k.high.is_empty();
                let show_alt = !k.alt.is_empty()
                    && kw > 32.0
                    && matches!(
                        k.alt.as_str(),
                        "@" | "#" | "\\" | "|" | "~" | "{" | "}" | "[" | "]" | "€" | "^" | "`"
                    );
                let out_ch = if k.low.chars().count() == 1 && !both {
                    k.low.to_lowercase()
                } else {
                    k.low.clone()
                };
                let kcode = k.code;
                let hit = s.kb_last_code == Some(kcode);
                let mut cap = el()
                    .key(format!("kbc-{ri}-{kcode}"))
                    .size(kw, 46.0)
                    .radius(10.0)
                    .fill(if hit { ink::red() } else { Color::srgb_u8(0xE6, 0xF1, 0xEF) })
                    .hover(Color::WHITE)
                    .cursor(Cursor::Pointer)
                    .on_press(move |s: &mut App, tx: &mut Tx| {
                        s.kb_last_code = Some(kcode);
                        s.tried_edit.text.push_str(&out_ch);
                        s.tried_edit.focus = s.tried_edit.text.len();
                        s.tried_edit.anchor = s.tried_edit.focus;
                        tx.focus("kb-trial", false); // untranslated
                    });
                if both {
                    cap = cap
                        .child(el().absolute(7.0, 4.0).child(text(k.high.clone()).font(font(12.0, 650.0)).color(ink::deep().alpha(0.75))))
                        .child(el().absolute(7.0, 24.0).child(text(k.low.clone()).font(font(12.5, 680.0)).color(ink::deep())));
                } else {
                    cap = cap.center().child(text(k.low.clone()).font(font(14.5, 680.0)).color(ink::deep()));
                }
                if show_alt {
                    cap = cap.child(
                        el().absolute((kw - 16.0).max(4.0), 24.0)
                            .child(text(k.alt.clone()).font(font(11.5, 650.0)).color(Color::srgb_u8(0xB9, 0x3A, 0x1E))),
                    );
                }
                r = r.child(cap);
            }
            if side[1] > 0.0 {
                r = r.child(
                    el().size((side[1] * unit - gap).max(16.0), 46.0)
                        .radius(10.0)
                        .fill(Color::srgb_u8(0x3A, 0x5A, 0x62)),
                );
            }
            kb_rows = kb_rows.child(r);
        }
    }

    // Live compositor typing field
    let trial = row()
        .w(bw)
        .h(56.0)
        .px(18.0)
        .center_y()
        .radius(18.0)
        .fill(ink::fill())
        .border(1.0, if s.tried_edit.focused { ink::foam() } else { ink::line() })
        .child(
            ocean_input(s, "kb-trial", &s.tried_edit, &say("Type something"), false)
                .on_edit(edit_access(|s: &mut App| &mut s.tried_edit))
                .grow(1.0),
        );

    let mut root = el()
        .size(w, h)
        .child(
            col()
                .absolute((w - bw) * 0.5, 114.0)
                .w(bw)
                .items_center()
                .gap(20.0)
                .child(search_bar)
                .child(kb_rows)
                .child(trial),
        );

    if s.kb_open {
        let q = fold(s.kb_search.text.trim());
        let boards = s.keyboard_choices();
        let rows: Vec<MenuRow> = boards
            .into_iter()
            .filter(|(_, name, det)| q.is_empty() || fold(name).contains(&q) || fold(det).contains(&q))
            .take(80)
            .map(|(id, name, det)| MenuRow {
                on: id == format!("{}|{}", s.layout, s.variant),
                id,
                name,
                detail: det,
                off: false,
                done: false,
            })
            .collect();
        root = root.child(render_menu0(
            "kb-menu",
            (w - sw) * 0.5,
            166.0,
            sw,
            (h - 280.0).max(140.0),
            &rows,
            |s, id, tx| {
                let mut sp = id.splitn(2, '|');
                let l = sp.next().unwrap_or("us").to_string(); // untranslated
                let v = sp.next().unwrap_or("").to_string();
                s.own_layout = true;
                s.apply_layout(&l, &v);
                s.tried_edit = TextEdit::new("");
                s.kb_open = false;
                s.kb_search = TextEdit::new("");
                tx.focus("kb-trial", false); // untranslated
            },
        ));
    }

    root
}

// ── 4. StepInternet ─────────────────────────────────────────────────────────
pub fn render_internet(s: &App, w: f32, h: f32) -> El {
    let pw = 460.0f32.min((w - 40.0).max(280.0));
    let py = (h * 0.37).max(170.0);
    let ph = (h - py - 112.0).max(160.0);
    let iw = pw - 20.0;

    let mut list = col().w(iw).shrink_by(0.0).gap(4.0);

    if s.air.wired {
        list = list.child(
            row()
                .w(iw)
                .h(50.0)
                .px(16.0)
                .gap(12.0)
                .center_y()
                .child(icon("check", 18.0, ink::good()))
                .child(text(say("Network cable")).font(font(14.5, 620.0)).color(ink::foam()).grow(1.0))
                .child(text(said("Connected", "installer")).font(font(13.5, 580.0)).color(ink::good())),
        );
    }

    if !s.air.has_wifi && !s.air.wired {
        list = list
            .child(
                row()
                    .w(iw)
                    .h(46.0)
                    .px(16.0)
                    .gap(12.0)
                    .center_y()
                    .child(icon("wifi", 18.0, ink::dim()))
                    .child(text(say("No Wi-Fi was found")).font(font(14.5, 620.0)).color(ink::foam())),
            )
            .child(
                el().px(16.0)
                    .pb(12.0)
                    .child(
                        text(say("You can plug in a network cable, or go on without it"))
                            .font(font(13.5, 480.0))
                            .color(ink::dim())
                            .wrap()
                            .w(iw - 32.0),
                    ),
            );
    } else if s.air.has_wifi && !s.air.wifi_on {
        list = list.child(
            row()
                .w(iw)
                .h(64.0)
                .center()
                .child(pill("air-on", "wifi", say("Turn on Wi-Fi"), "", "", true, 42.0, |s, _| s.turn_on_wifi())),
        );
    } else if s.air.has_wifi && s.air.list.is_empty() {
        for (i, bw) in [150.0f32, 190.0, 120.0, 170.0].into_iter().enumerate() {
            list = list.child(
                row()
                    .key(format!("air-sk-{i}"))
                    .w(iw)
                    .h(48.0)
                    .px(16.0)
                    .gap(14.0)
                    .center_y()
                    .child(el().size(18.0, 14.0).radius(4.0).fill(ink::line()))
                    .child(el().size(bw, 13.0).radius(6.5).fill(ink::line())),
            );
        }
    } else {
        for net in s.air.list.iter().take(14) {
            let ssid = net.name.clone();
            let ssid_join = net.name.clone();
            let is_open = s.wifi_ask == net.name && !net.connected;
            let is_busy = s.air.busy == net.name;
            let is_bad = s.air.wrong == net.name && !net.connected;
            let bars_on = ((net.strength * 4.0).ceil() as usize).clamp(1, 4);
            let mut bars = row().h(14.0).gap(2.5).items_end();
            for b in 0..4 {
                bars = bars.child(
                    el().size(3.5, 5.0 + (b as f32) * 3.0)
                        .radius(1.75)
                        .fill(if b < bars_on { ink::foam() } else { Color::srgba_u8(0xDC, 0xF5, 0xF5, 0x40) }),
                );
            }
            let status_txt = if net.connected {
                said("Connected", "installer")
            } else if is_busy {
                say("Connecting…")
            } else if !net.secure {
                said("Open", "network")
            } else {
                String::new()
            };
            let secure = net.secure;
            let known = net.known;
            let connected = net.connected;

            let mut head = row()
                .key(format!("wf-{}", net.name))
                .w(iw)
                .h(50.0)
                .px(16.0)
                .gap(12.0)
                .center_y()
                .radius(18.0)
                .hover(ink::over())
                .cursor(Cursor::Pointer)
                .on_press(move |s: &mut App, tx: &mut Tx| {
                    if connected || s.air.busy == ssid {
                        return;
                    }
                    if !secure || (known && s.air.wrong != ssid) {
                        s.join_wifi(&ssid, "");
                    } else if s.wifi_ask == ssid {
                        s.wifi_ask.clear();
                    } else {
                        s.wifi_ask = ssid.clone();
                        s.wifi_pass = TextEdit::new("");
                        tx.focus("wf-psk", false); // untranslated
                    }
                })
                .child(bars)
                .child(text(net.name.clone()).font(font(14.5, 620.0)).color(ink::foam()).truncate().grow(1.0));
            if !status_txt.is_empty() {
                head = head.child(text(status_txt).font(font(13.0, 560.0)).color(if net.connected { ink::good() } else { ink::dim() }));
            } else if net.secure && !is_open {
                head = head.child(icon("lock", 16.0, ink::dim()));
            }

            let mut wrap = col()
                .w(iw)
                .radius(20.0)
                .fill(if is_open { Color::srgba_u8(0xBE, 0xE8, 0xE8, 0x18) } else { Color::TRANSPARENT })
                .child(head);

            if is_open {
                let can_join = s.wifi_pass.text.len() >= 8 && !is_busy;
                wrap = wrap.child(
                    row()
                        .w(iw)
                        .px(10.0)
                        .pb(10.0)
                        .gap(8.0)
                        .center_y()
                        .child(
                            row()
                                .grow(1.0)
                                .h(44.0)
                                .px(14.0)
                                .center_y()
                                .radius(22.0)
                                .fill(ink::panel())
                                .border(1.0, ink::line())
                                .child(
                                    ocean_input(s, "wf-psk", &s.wifi_pass, &say("Password"), true)
                                        .on_edit(edit_access(|s: &mut App| &mut s.wifi_pass))
                                        .on_submit(move |s: &mut App, _| {
                                        if s.wifi_pass.text.len() >= 8 {
                                            let psk = s.wifi_pass.text.clone();
                                            s.join_wifi(&ssid_join, &psk);
                                        }
                                    })
                                    .grow(1.0),
                                ),
                        )
                        .child(pill("wf-go", "forward", String::new(), "", "go", can_join, 42.0, {
                            let ssid2 = net.name.clone();
                            move |s, _| {
                                let psk = s.wifi_pass.text.clone();
                                s.join_wifi(&ssid2, &psk);
                            }
                        })),
                );
                if is_bad {
                    wrap = wrap.child(
                        el().px(18.0)
                            .pb(10.0)
                            .child(text(say("That is not it. Correct it and try again")).font(font(13.0, 520.0)).color(ink::bad())),
                    );
                }
            }
            list = list.child(wrap);
        }
    }

    el().size(w, h).child(
        el().absolute((w - pw) * 0.5, py)
            .w(pw)
            .max_h(ph)
            .padding(10.0)
            .radius(28.0)
            .fill(ink::fill())
            .border(1.0, ink::line())
            .child(col().w(iw).max_h((ph - 20.0).max(100.0)).scroll(ScrollSpec::default()).child(list)),
    )
}

// ── 5 & 6. StepDrivers + StepCards (with Hardware Orbit) ────────────────────
pub fn render_orbit(s: &App, w: f32, h: f32, pair: bool) -> El {
    let Some(comp) = &s.computer else { return el() };
    let wide = (w * 0.33).min(380.0);
    let tall = h * 0.165;
    let cx = w * 0.5;
    let cy = h * if pair { 0.33 } else { 0.42 };

    struct Sat {
        icon: &'static str,
        name: String,
        ready: bool,
        missing: bool,
        is_card: bool,
        strong: bool,
        deg: f32,
    }
    let mut sats: Vec<Sat> = Vec::new();
    for c in &comp.cards {
        let ic = if c.maker == "NVIDIA" || c.strong { "bolt" } else { "desktop" }; // untranslated
        let ready = c.maker != "NVIDIA" || !comp.nvidia || !s.nvidia;
        sats.push(Sat {
            icon: ic,
            name: if c.name.is_empty() { say("Graphics card") } else { c.name.clone() },
            ready,
            missing: false,
            is_card: true,
            strong: c.strong,
            deg: 0.0,
        });
    }
    if !pair {
        for p in &comp.parts {
            let (ic, nm) = match p.kind.as_str() {
                "wifi" => ("wifi", say("Wi-Fi")),
                "cable" => ("globe", say("Network cable")),
                "sound" => ("speaker", say("Sound")),
                "bluetooth" => ("bluetooth", say("Bluetooth")),
                "camera" => ("camera", say("Camera")),
                other => ("drive", other.to_string()),
            };
            sats.push(Sat {
                icon: ic,
                name: nm,
                ready: p.ready,
                missing: !p.ready,
                is_card: false,
                strong: false,
                deg: 0.0,
            });
        }
    }
    let n = sats.len().max(1);
    let cards_n = comp.cards.len();
    for (i, st) in sats.iter_mut().enumerate() {
        st.deg = if cards_n == 2 && !pair {
            if i < 2 { -30.0 + (i as f32) * 60.0 } else { 30.0 + ((i - 1) as f32) * 300.0 / ((n - 1).max(1) as f32) }
        } else {
            (i as f32) * 360.0 / (n as f32)
        };
    }

    let mut layer = el().absolute(0.0, 0.0).size(w, h);
    for (i, st) in sats.iter().enumerate() {
        let a = st.deg.to_radians();
        let tx = cx + if pair { (if i == 0 { -1.0 } else { 1.0 }) * 190.0f32.min(w * 0.28) } else { a.sin() * wide };
        let ty = cy + if pair { 0.0 } else { a.cos() * tall };
        let off = pair && st.is_card && (if s.calm { st.strong } else if s.power { !st.strong } else { false });
        let sub = if pair {
            if off {
                said("Off", "graphics card")
            } else if !s.power && !s.calm {
                if st.strong { say("In games") } else { said("Every day", "graphics card") }
            } else {
                said("Always", "graphics card")
            }
        } else if st.missing {
            say("Without a driver")
        } else if st.ready {
            String::new()
        } else if s.air.connected() {
            say("It is downloaded")
        } else {
            say("Pending")
        };

        let mut orb = el()
            .size(60.0, 60.0)
            .radius(30.0)
            .fill(Color::srgb_u8(0xE8, 0xF0, 0xEE))
            .opacity(if off { 0.3 } else { 1.0 })
            .center()
            .child(icon(st.icon, 26.0, ink::deep()));
        if !pair {
            orb = orb.child(
                el().absolute(40.0, 40.0)
                    .size(22.0, 22.0)
                    .radius(11.0)
                    .fill(if st.ready { ink::sure() } else { ink::red() })
                    .border(2.0, ink::panel())
                    .center()
                    .child(icon(
                        if st.ready { "check" } else if st.missing { "info" } else { "download" },
                        11.0,
                        if st.ready { Color::WHITE } else { ink::deep() },
                    )),
            );
        }

        layer = layer.child(
            col()
                .absolute(tx - 110.0, ty - 30.0)
                .w(220.0)
                .items_center()
                .gap(6.0)
                .child(orb)
                .child(text(st.name.clone()).font(font(13.5, 640.0)).color(if off { ink::dim() } else { ink::foam() }).truncate().max_w(210.0))
                .child(if !sub.is_empty() {
                    text(sub).font(font(12.5, 500.0)).color(if !pair && !st.ready { ink::bad() } else { ink::dim() })
                } else {
                    el()
                }),
        );
    }
    layer
}

pub fn render_drivers(s: &App, w: f32, h: f32) -> El {
    let mut root = el().size(w, h).child(render_orbit(s, w, h, false));
    if s.computer.as_ref().is_some_and(|c| c.nvidia) {
        let cw = 296.0f32.min((w - 64.0) * 0.48);
        root = root.child(
            row()
                .absolute(0.0, h - 224.0)
                .w(w)
                .gap(14.0)
                .justify_center()
                .child(card_tile(
                    s,
                    "drv-nv",
                    cw,
                    say("NVIDIA's own"),
                    say("Games and video at full speed"),
                    &[],
                    s.nvidia,
                    |s, _| s.nvidia = true,
                ))
                .child(card_tile(
                    s,
                    "drv-open",
                    cw,
                    say("The open-source one"),
                    say("Already here; games run slower"),
                    &[],
                    !s.nvidia,
                    |s, _| s.nvidia = false,
                )),
        );
    }
    root
}

pub fn render_cards(s: &App, w: f32, h: f32) -> El {
    let comp = s.computer.as_ref();
    let weak = comp.and_then(|c| c.cards.iter().find(|x| !x.strong));
    let strong = comp.and_then(|c| c.cards.iter().find(|x| x.strong));
    let short_name = |a: Option<&crate::model::CardInfo>, b: Option<&crate::model::CardInfo>| -> String {
        let Some(c) = a else { return String::new() };
        let other_maker = b.map(|x| x.maker.as_str()).unwrap_or("");
        if !c.maker.is_empty() && c.maker != other_maker { c.maker.clone() } else { c.name.clone() }
    };
    let calm_lbl = short_name(weak, strong);
    let power_lbl = short_name(strong, weak);
    let laptop = comp.is_some_and(|c| c.laptop);
    let show_calm = comp.is_some_and(|c| c.calm);
    let eff = if laptop { say("Battery") } else { said("Saving", "energy") };
    let games = say("Games");

    let cols = if show_calm { 3.0 } else { 2.0 };
    let cw = 264.0f32.min(((w - 56.0 - 14.0 * (cols - 1.0)) / cols).max(160.0));

    let mut cards = row()
        .absolute(0.0, h - 278.0)
        .w(w)
        .gap(14.0)
        .justify_center()
        .child(card_tile(
            s,
            "gpu-both",
            cw,
            said("Both", "graphics cards"),
            fill("%1 every day and %2 in games", &[&calm_lbl, &power_lbl]),
            &[(eff.clone(), 4), (games.clone(), 5)],
            !s.power && !s.calm,
            |s, _| { s.power = false; s.calm = false; },
        ))
        .child(card_tile(
            s,
            "gpu-pow",
            cw,
            fill("Always %1", &[&power_lbl]),
            if laptop { say("All the power, all the time") } else { say("All the power. Connect your screen to it") },
            &[(eff.clone(), 2), (games.clone(), 5)],
            s.power && !s.calm,
            |s, _| { s.power = true; s.calm = false; },
        ));
    if show_calm {
        cards = cards.child(card_tile(
            s,
            "gpu-calm",
            cw,
            fill("Only %1", &[&calm_lbl]),
            fill("%1 stays off. On some computers, so does the HDMI port", &[&power_lbl]),
            &[(eff, 5), (games, 2)],
            s.calm,
            |s, _| { s.power = false; s.calm = true; },
        ));
    }

    el().size(w, h).child(render_orbit(s, w, h, true)).child(cards)
}

// ── 7. StepPrograms ─────────────────────────────────────────────────────────
pub fn render_programs(s: &App, w: f32, h: f32) -> El {
    let bw = 850.0f32.min((w - 40.0).max(320.0));
    let by = 148.0f32;
    let bh = (h - by - 112.0).min(430.0).max(200.0);
    let side_w = if bw >= 620.0 { 230.0 } else { 150.0 };
    let right_w = (bw - side_w - 25.0).max(160.0);

    let mut left_col = col().w(side_w).shrink_by(0.0).gap(2.0);
    for (idx, kind) in SHOP_KINDS.iter().enumerate() {
        let on = s.prog_kind == idx;
        let many = kind.list.iter().filter(|a| !a.id.is_empty() && s.programs.iter().any(|p| p == a.id)).count();
        let mut r = row()
            .key(format!("pk-{}", kind.id))
            .w(side_w)
            .h(50.0)
            .px(14.0)
            .gap(12.0)
            .center_y()
            .radius(15.0)
            .fill(if on { Color::srgba_u8(0xBE, 0xE8, 0xE8, 0x2B) } else { Color::TRANSPARENT })
            .hover(Color::srgba_u8(0xBE, 0xE8, 0xE8, 0x21))
            .cursor(Cursor::Pointer)
            .on_press(move |s: &mut App| s.prog_kind = idx)
            .child(icon(kind.icon, 19.0, ink::foam()))
            .child(text(shop_kind_name(kind.id)).font(font(14.0, 620.0)).color(ink::foam()).truncate().grow(1.0));
        if many > 0 {
            r = r.child(
                el().size(24.0, 24.0)
                    .radius(12.0)
                    .fill(ink::foam())
                    .center()
                    .child(text(many.to_string()).font(font(12.5, 750.0)).color(ink::deep())),
            );
        }
        left_col = left_col.child(r);
    }

    let mut right_col = col().w(right_w).shrink_by(0.0).gap(4.0);
    let kind = &SHOP_KINDS[s.prog_kind.min(SHOP_KINDS.len() - 1)];
    for app in kind.list {
        let ours = app.id.is_empty();
        let taken = !ours && s.programs.iter().any(|p| p == app.id);
        let id_str = app.id.to_string();
        let mut r = row()
            .key(format!("pr-{}", if ours { app.name } else { app.id }))
            .w(right_w)
            .h(64.0)
            .px(12.0)
            .gap(14.0)
            .center_y()
            .radius(18.0)
            .child(
                el().size(42.0, 42.0)
                    .radius(13.0)
                    .fill(app.color())
                    .center()
                    .child(icon(app.icon, 21.0, ink::deep())),
            )
            .child(
                col()
                    .grow(1.0)
                    .min_w(0.0)
                    .gap(1.0)
                    .child(text(app.name.to_string()).font(font(14.5, 640.0)).color(ink::foam()).truncate())
                    .child(text(shop_what(app.what)).font(font(13.0, 480.0)).color(ink::dim()).truncate()),
            )
            .child(
                text(if ours { say("Already here") } else { fill("%1 MB", &[&app.mb.to_string()]) })
                    .font(font(13.0, 520.0))
                    .color(ink::dim()),
            );
        if !ours {
            r = r
                .hover(Color::srgba_u8(0xBE, 0xE8, 0xE8, 0x21))
                .cursor(Cursor::Pointer)
                .on_press(move |s: &mut App| s.toggle_program(&id_str))
                .child(
                    el().size(24.0, 24.0)
                        .radius(12.0)
                        .fill(if taken { ink::foam() } else { Color::TRANSPARENT })
                        .border(1.8, if taken { ink::foam() } else { Color::srgba_u8(0xD6, 0xF0, 0xF0, 0x61) })
                        .center()
                        .child(if taken { icon("check", 13.0, ink::deep()) } else { el() }),
                );
        } else {
            r = r.child(el().size(24.0, 24.0));
        }
        right_col = right_col.child(r);
    }

    el().size(w, h).child(
        row()
            .absolute((w - bw) * 0.5, by)
            .size(bw, bh)
            .padding(10.0)
            .gap(10.0)
            .radius(28.0)
            .fill(ink::fill())
            .border(1.0, ink::line())
            .child(col().w(side_w).h(bh - 20.0).scroll(ScrollSpec::default()).child(left_col))
            .child(el().w(1.0).h(bh - 20.0).fill(ink::line()))
            .child(col().w(right_w).h(bh - 20.0).scroll(ScrollSpec::default()).child(right_col)),
    )
}

// ── 8. StepDisk + OwnDisk ───────────────────────────────────────────────────
pub fn render_disk(s: &App, w: f32, h: f32, cx: f32, cy: f32, r: f32) -> El {
    let hand = s.way == "own";
    let uw = (w - 64.0).min(900.0).max(280.0);
    let mut root = el().size(w, h);

    // Multi-disk selector pill
    if let Some(disks) = &s.disks
        && disks.len() > 1
    {
        let lbl = s.disk().map(|d| s.disk_line(d)).unwrap_or_default();
        root = root.child(
            row()
                .absolute(0.0, 96.0)
                .w(w)
                .justify_center()
                .child(pill("dk-which", "", lbl, "chev", "", true, 38.0, |s, _| s.disk_menu_open = !s.disk_menu_open)),
        );
    }

    // Split Pearl left/right GB readouts + draggable split handle (`StepDisk.qml`)
    if !hand && let Some(d) = s.disk() {
        let mine = s.mine_bytes();
        let stays_bytes = if s.way == "erase" {
            0
        } else if s.way.is_empty() {
            d.size
        } else {
            let total = if s.way == "beside" {
                s.room()
                    .and_then(|rm| d.parts.iter().find(|p| p.path == rm.from))
                    .map_or(d.size, |p| p.size)
            } else {
                d.size
            };
            total.saturating_sub(mine)
        };

        if stays_bytes > 0 {
            let lx = (cx - r - 230.0).max(16.0);
            root = root.child(
                col()
                    .absolute(lx, cy - 26.0)
                    .w(196.0)
                    .items_end()
                    .gap(2.0)
                    .child(text(s.disk_stays_label()).font(title_font(s, 19.0)).color(ink::foam()))
                    .child(text(fill("%1 GB", &[&gb_round(stays_bytes).to_string()])).font(font(15.0, 520.0)).color(ink::dim())),
            );
        }
        if mine > 0 && !s.way.is_empty() {
            let rx = (cx + r + 34.0).min(w - 210.0);
            root = root.child(
                col()
                    .absolute(rx, cy - 26.0)
                    .w(196.0)
                    .gap(2.0)
                    .child(text("NakarOS".to_string()).font(title_font(s, 19.0)).color(ink::foam())) // untranslated
                    .child(text(fill("%1 GB", &[&gb_round(mine).to_string()])).font(font(15.0, 520.0)).color(ink::dim())),
            );
        }

        // Draggable split overlay over the Pearl
        if s.can_grip() {
            let gx = cx - r;
            let gw = (2.0 * r).max(60.0);
            root = root.child(
                el().key("dk-grip")
                    .absolute(gx, cy - r)
                    .size(gw, gw)
                    .cursor(Cursor::Grab)
                    .on_drag(move |s: &mut App, dr: &mut Drag, _: &mut Tx| {
                        let frac = (dr.x / gw).clamp(0.0, 1.0) as f64;
                        let shared = s.shared_bytes().max(1) as f64;
                        s.share_to((1.0 - frac) * shared);
                    }),
            );
        }
    }

    // Bottom stack: OwnDisk or Trouble + Way cards + Encrypt toggle
    let mut under = col().w(uw).items_center().gap(12.0);

    if hand && let Some(d) = s.disk().cloned() {
        under = under.child(render_own_disk(s, &d, uw));
    }

    if let Some((tt, tb)) = s.disk_trouble() {
        let tw = uw.min(660.0);
        under = under.child(
            row()
                .w(tw)
                .px(18.0)
                .py(14.0)
                .gap(14.0)
                .center_y()
                .radius(24.0)
                .fill(ink::fill())
                .border(1.0, ink::line())
                .child(icon("info", 20.0, ink::dim()))
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(3.0)
                        .child(text(tt).font(font(14.5, 650.0)).color(ink::foam()).wrap().w((tw - 190.0).max(120.0)))
                        .child(text(tb).font(font(13.0, 480.0)).color(ink::dim()).wrap().w((tw - 190.0).max(120.0))),
                )
                .child(pill("dk-re1", "", say("Look again"), "", "", true, 40.0, |s, _| s.reload_disks())),
        );
    }

    // Mode option cards
    let opts = s.disk_options();
    if !opts.is_empty() {
        let cols = if opts.len() > 4 { 3 } else { opts.len().max(1) };
        let cw = ((uw - 12.0 * (cols.saturating_sub(1) as f32)) / (cols as f32)).min(256.0).max(150.0);
        let mut grid = col().items_center().gap(12.0);
        for chunk in opts.chunks(cols) {
            let mut r = row().gap(12.0).justify_center();
            for o in chunk {
                let id_s = o.id.clone();
                let path_s = o.path.clone();
                let on = s.way == o.id && (o.path.is_empty() || s.leaves_path() == o.path);
                r = r.child(card_tile(
                    s,
                    format!("dk-w-{}-{}", o.id, o.path),
                    cw,
                    o.name.clone(),
                    o.what.clone(),
                    &[],
                    on,
                    move |s, _| {
                        s.piece = path_s.clone();
                        s.way = id_s.clone();
                        s.own_at = None;
                        s.own_menu = None;
                    },
                ));
            }
            grid = grid.child(r);
        }
        under = under.child(grid);
    }

    // Encryption toggle
    if s.disk().is_some() && !s.way.is_empty() && !hand {
        let knob_x = if s.encrypt { 20.0 } else { 3.0 };
        under = under.child(
            row()
                .key("dk-enc")
                .h(44.0)
                .px(18.0)
                .gap(14.0)
                .center_y()
                .radius(22.0)
                .hover(ink::fill())
                .cursor(Cursor::Pointer)
                .on_press(|s: &mut App| s.encrypt = !s.encrypt)
                .child(text(say("Protect the disk with my password")).font(font(14.5, 600.0)).color(ink::foam()))
                .child(
                    el().size(42.0, 25.0)
                        .radius(12.5)
                        .fill(if s.encrypt { ink::sure() } else { Color::srgba_u8(0xDC, 0xF5, 0xF5, 0x38) })
                        .child(el().absolute(knob_x, 3.0).size(19.0, 19.0).radius(9.5).fill(Color::WHITE)),
                ),
        );
        if s.encrypt {
            under = under.child(
                text(say("It is asked for every time it starts. If you forget it, your files are lost"))
                    .font(font(13.0, 480.0))
                    .color(ink::dim()),
            );
        }
    }

    if s.blind || (s.disks.is_some() && s.disk().is_none()) {
        under = under.child(pill("dk-re2", "refresh", say("Look again"), "", "", true, 42.0, |s, _| s.reload_disks()));
    }

    let bottom_y = if hand {
        (h - 532.0).max(110.0)
    } else if h < 580.0 {
        (h - 252.0).max(h * 0.45)
    } else {
        (h - 320.0).max(h * 0.50)
    };
    root = root.child(el().absolute((w - uw) * 0.5, bottom_y).w(uw).child(under));

    // Disk dropdown menu if open
    if s.disk_menu_open
        && let Some(disks) = &s.disks
    {
        let rows: Vec<MenuRow> = disks
            .iter()
            .map(|d| {
                let os_names: Vec<String> = d
                    .parts
                    .iter()
                    .filter(|p| p.kind == "windows" || p.kind == "linux")
                    .map(|p| p.name.clone())
                    .filter(|n| !n.is_empty())
                    .collect();
                let detail = if !os_names.is_empty() {
                    os_names.join(", ")
                } else if !d.parts.is_empty() {
                    say("Files")
                } else {
                    said("Empty", "disk")
                };
                MenuRow {
                    id: d.path.clone(),
                    name: s.disk_line(d),
                    detail,
                    on: d.path == s.drive,
                    off: false,
                    done: false,
                }
            })
            .collect();
        root = root.child(render_menu0("dk-list", (w - 440.0) * 0.5, 140.0, 440.0, 260.0, &rows, |s, p, _| {
            s.pick_disk(&p);
            s.disk_menu_open = false;
        }));
    }

    root
}

fn use_meta(u: &str) -> (String, String, Color) {
    match u {
        "root" => (say("System"), say("NakarOS and your programs"), Color::srgb_u8(0xFF, 0x8A, 0x6B)),
        "home" => (say("Your files"), say("Documents and photos, apart from the system"), Color::srgb_u8(0xBD, 0xA8, 0xF7)),
        "efi" => (said("Startup", "installer"), say("What the computer opens when it turns on"), ink::gold()),
        "boot" => (say("Boot menu"), say("The versions of NakarOS to start from"), Color::srgb_u8(0xF0, 0xB8, 0xD0)),
        "swap" => (say("Memory reserve"), say("For when the memory fills up"), ink::good()),
        _ => (said("Shared files", "disk"), say("A folder for everybody who uses the computer: /data"), Color::srgb_u8(0x9C, 0xC7, 0xFF)),
    }
}

fn render_own_disk(s: &App, disk: &DiskInfo, w: f32) -> El {
    let disks_slice = s.disks.as_deref().unwrap_or(&[]);
    let pieces = share_strip(disk, &s.leave, &s.spaces);
    let sizes_mib: Vec<i64> = pieces.iter().map(|p| ((p.size / crate::model::MIB).max(1)) as i64).collect();
    let widths = blood::installer_strip_widths(&sizes_mib, w as f64, 6.0, 58.0);

    let chosen = s.own_at.and_then(|at| {
        pieces.iter().find(|p| p.start == at && !matches!(p.kind, StripKind::Free)).cloned()
    });
    let fmt_sz = |bytes: u64| -> String {
        if bytes < crate::model::GIB {
            fill("%1 MB", &[&(bytes / crate::model::MIB).to_string()])
        } else {
            fill("%1 GB", &[&gb_round(bytes).to_string()])
        }
    };

    // Visual strip
    let mut strip_el = el().w(w).h(88.0);
    let mut x_acc = 0.0f32;
    for (i, p) in pieces.iter().enumerate() {
        let pw = widths.get(i).copied().unwrap_or(58.0);
        let free = matches!(p.kind, StripKind::Free);
        let mine = !free && s.own_at == Some(p.start);
        let tint = match &p.kind {
            StripKind::Space(sp, _) => use_meta(&sp.use_kind).2,
            StripKind::Part(pt) if pt.kind == "windows" => Color::srgb_u8(0x4E, 0xA6, 0xDC),
            StripKind::Part(_) => Color::srgb_u8(0x8F, 0xB9, 0xBE),
            StripKind::Free => ink::dim(),
        };
        let label = match &p.kind {
            StripKind::Space(sp, _) => use_meta(&sp.use_kind).0,
            StripKind::Part(pt) => piece_name(pt),
            StripKind::Free => say("Add"),
        };
        let can_add = !free || share_next(disks_slice, disk, &s.leave, &s.spaces, p.start).is_some();
        let narrow = pw < 94.0;
        let start_val = p.start;

        let mut inner_c = col().items_center().gap(2.0);
        if narrow {
            let ic = match &p.kind {
                StripKind::Free => "plus",
                StripKind::Space(sp, _) => match sp.use_kind.as_str() {
                    "root" => "app",
                    "home" => "folder",
                    "efi" => "power",
                    "boot" => "list",
                    "swap" => "repeat",
                    _ => "people",
                },
                StripKind::Part(_) => "drive",
            };
            inner_c = inner_c.child(icon(ic, 16.0, ink::foam()));
        } else {
            inner_c = inner_c.child(text(label).font(font(13.5, 650.0)).color(ink::foam()).truncate().max_w(pw - 12.0));
        }
        inner_c = inner_c.child(text(fmt_sz(p.size)).font(font(if narrow { 11.0 } else { 13.0 }, 500.0)).color(ink::dim()));

        let mut tile = el()
            .key(format!("od-p-{i}"))
            .absolute(x_acc, 0.0)
            .size(pw, 88.0)
            .radius(18.0)
            .fill(if free { Color::TRANSPARENT } else { tint.alpha(if mine { 0.48 } else { 0.26 }) })
            .border(if mine { 2.0 } else { 1.0 }, if mine { ink::foam() } else if free { ink::line() } else { tint.alpha(0.55) })
            .center()
            .opacity(if can_add { 1.0 } else { 0.35 })
            .child(inner_c);
        if can_add {
            tile = tile
                .hover(if free { ink::over() } else { tint.alpha(0.4) })
                .cursor(Cursor::Pointer)
                .on_press(move |s: &mut App| {
                    if free {
                        s.own_add_space(start_val);
                    } else {
                        s.own_select(start_val);
                    }
                });
        }
        strip_el = strip_el.child(tile);

        // Draggable divider after a newly created space when followed by Free or Space
        if let StripKind::Space(_, sp_idx) = p.kind
            && let Some(after) = pieces.get(i + 1)
            && !matches!(after.kind, StripKind::Part(_))
        {
            let div_x = x_acc + pw - 6.0;
            let bytes_per_px = ((p.size + after.size) as f64) / ((pw + widths.get(i + 1).copied().unwrap_or(58.0)).max(1.0) as f64);
            let orig_end = p.start + p.size;
            strip_el = strip_el.child(
                el().key(format!("od-g-{i}"))
                    .absolute(div_x, 0.0)
                    .size(18.0, 88.0)
                    .center()
                    .cursor(Cursor::Grab)
                    .on_drag(move |s: &mut App, dr: &mut Drag, _: &mut Tx| {
                        if dr.phase == Phase::Down {
                            s.own_drag_x0 = dr.x;
                        } else if dr.phase == Phase::Move {
                            let dx = (dr.x - s.own_drag_x0) as f64;
                            let target = (orig_end as f64 + dx * bytes_per_px).max(0.0) as u64;
                            s.own_drag_space(sp_idx, target);
                        }
                    })
                    .child(el().size(4.0, 34.0).radius(2.0).fill(ink::foam().alpha(0.8))),
            );
        }
        x_acc += pw + 6.0;
    }

    // Detail box below strip
    let mut detail_box = el()
        .w(w)
        .h(126.0)
        .padding(18.0)
        .radius(24.0)
        .fill(ink::fill())
        .border(1.0, ink::line());

    if let Some(ch) = &chosen {
        let is_space = matches!(ch.kind, StripKind::Space(_, _));
        let needed = if let StripKind::Part(pt) = &ch.kind {
            pt.kind == "efi" && staying_parts(disk, &s.leave).iter().any(|p| p.kind == "windows" || p.kind == "linux")
        } else {
            false
        };
        let (title, sub) = match &ch.kind {
            StripKind::Space(sp, _) => {
                let (nm, wh, _) = use_meta(&sp.use_kind);
                (nm, wh)
            }
            StripKind::Part(pt) => {
                let s_line = if needed {
                    say("What stays on this disk needs it to start")
                } else {
                    let dev = pt.path.replace("/dev/", ""); // untranslated
                    if pt.used > 0 {
                        format!("{dev}, {}", fill("%1 GB used", &[&gb_round(pt.used).to_string()]))
                    } else {
                        dev
                    }
                };
                (piece_name(pt), s_line)
            }
            StripKind::Free => (String::new(), String::new()),
        };

        let mut dcol = col().w(w - 36.0).gap(10.0).child(
            row()
                .w(w - 36.0)
                .center_y()
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(2.0)
                        .child(text(title).font(title_font(s, 17.0)).color(ink::foam()).truncate())
                        .child(text(sub).font(font(13.0, 480.0)).color(ink::dim()).truncate()),
                )
                .child(pill("od-rm", "trash", say("Remove"), "", "", !needed, 38.0, |s, _| s.own_remove_selected())),
        );

        if let StripKind::Space(sp, idx) = &ch.kind {
            let sp_idx = *idx;
            let use_nm = use_meta(&sp.use_kind).0;
            let show_fmt = !matches!(sp.use_kind.as_str(), "efi" | "swap" | "boot");
            let fmt_nm = match sp.format.as_str() {
                "btrfs" => "Btrfs", // untranslated
                "xfs" => "XFS",     // untranslated
                _ => "ext4",        // untranslated
            };
            let mut controls = row()
                .gap(10.0)
                .center_y()
                .child(pill("od-use", "", use_nm, "chev", "", true, 38.0, |s, _| {
                    s.own_menu = if s.own_menu == Some("use") { None } else { Some("use") }; // untranslated
                }))
                .child(
                    row()
                        .w(128.0)
                        .h(38.0)
                        .px(12.0)
                        .gap(6.0)
                        .center_y()
                        .radius(19.0)
                        .fill(ink::panel())
                        .border(1.0, ink::line())
                        .child(
                            ocean_input(s, "od-gb-in", &s.own_gb_edit, "", false)
                                .on_edit(edit_access(|s: &mut App| &mut s.own_gb_edit))
                                .on_submit(move |s: &mut App, _| s.own_apply_gb(sp_idx))
                                .grow(1.0),
                        )
                        .child(text(say("GB")).font(font(12.5, 520.0)).color(ink::dim())),
                );
            if show_fmt {
                controls = controls.child(pill("od-fmt", "", fmt_nm.into(), "chev", "", true, 38.0, |s, _| {
                    s.own_menu = if s.own_menu == Some("fmt") { None } else { Some("fmt") }; // untranslated
                }));
            }
            dcol = dcol.child(controls);
        }
        let _ = is_space;
        detail_box = detail_box.child(dcol);
    } else {
        let prompt = if !s.spaces.is_empty() {
            say("Choose a space to change it")
        } else if pieces.iter().any(|p| matches!(p.kind, StripKind::Free)) {
            say("Press Add to make the first space")
        } else {
            say("Choose what leaves to make room")
        };
        detail_box = detail_box.center().child(text(prompt).font(font(14.0, 500.0)).color(ink::dim()));
    }

    // Bottom helper buttons
    let can_apart = pieces.iter().any(|p| matches!(p.kind, StripKind::Free | StripKind::Space(_, _)));
    let can_reset = !s.spaces.is_empty() || !s.leave.is_empty();
    let tools = row()
        .gap(8.0)
        .justify_center()
        .wrap()
        .child(pill("od-apart", "", say("Files apart from the system"), "", "", can_apart, 38.0, |s, _| s.own_apart()))
        .child(pill("od-reset", "undo", say("Start over"), "", "", can_reset, 38.0, |s, _| {
            s.spaces.clear();
            s.leave.clear();
            s.own_at = None;
            s.own_menu = None;
        }))
        .child(pill("od-gpart", "sliders", say("Partition editor"), "", "", true, 38.0, |_, tx| {
            crate::bridge::launch_partition_manager();
            tx.minimize();
        }))
        .child(pill("od-ref", "refresh", say("Look again"), "", "", true, 38.0, |s, _| s.reload_disks()));

    let mut out = col().w(w).items_center().gap(12.0).child(strip_el).child(detail_box).child(tools);
    if s.encrypt {
        out = out.child(
            text(say("Shared out by hand, the disk is not protected with your password"))
                .font(font(13.0, 480.0))
                .color(ink::dim()),
        );
    }

    // Optional Use/Format popup menu
    if let Some(kind_m) = s.own_menu
        && let Some(ch) = &chosen
        && let StripKind::Space(sp, idx) = &ch.kind
    {
        let sp_idx = *idx;
        if kind_m == "use" {
            let rows: Vec<MenuRow> = SHARE_USES
                .iter()
                .map(|&u| {
                    let already = sp.use_kind != u && s.spaces.iter().any(|x| x.use_kind == u);
                    let small = sp.use_kind != u && sp.size < share_least_bytes(u);
                    MenuRow {
                        id: u.into(),
                        name: use_meta(u).0,
                        detail: String::new(),
                        on: sp.use_kind == u,
                        off: already || small,
                        done: false,
                    }
                })
                .collect();
            out = out.child(render_menu0("od-use-m", 18.0, 120.0, 260.0, 240.0, &rows, move |s, u, _| {
                if let Some(sp) = s.spaces.get_mut(sp_idx) {
                    sp.use_kind = u.clone();
                    if matches!(u.as_str(), "efi" | "swap" | "boot") {
                        sp.format = "ext4".into(); // untranslated
                    }
                }
                s.own_menu = None;
            }));
        } else if kind_m == "fmt" {
            let fmts = [
                ("ext4", "ext4", say("The usual one")),      // untranslated
                ("btrfs", "Btrfs", say("Checks what it keeps")), // untranslated
                ("xfs", "XFS", say("For large files")),      // untranslated
            ];
            let rows: Vec<MenuRow> = fmts
                .iter()
                .map(|(id, nm, det)| MenuRow {
                    id: (*id).into(),
                    name: (*nm).into(),
                    detail: det.clone(),
                    on: sp.format == *id,
                    off: false,
                    done: false,
                })
                .collect();
            out = out.child(render_menu0("od-fmt-m", 240.0, 120.0, 280.0, 180.0, &rows, move |s, f, _| {
                if let Some(sp) = s.spaces.get_mut(sp_idx) {
                    sp.format = f;
                }
                s.own_menu = None;
            }));
        }
    }

    out
}

// ── 9. StepYou ──────────────────────────────────────────────────────────────
pub fn render_you(s: &App, w: f32, h: f32, cx: f32, cy: f32, r: f32) -> El {
    let initial = s
        .person_edit
        .text
        .trim()
        .chars()
        .next()
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_default();
    let named = !s.person_edit.text.trim().is_empty();
    let pass_ok = s.secret_edit.text.len() >= 4;
    let same = !s.again_edit.text.is_empty() && s.secret_edit.text == s.again_edit.text;
    let strength = s.password_strength();

    let (str_note, str_col) = if s.secret_edit.text.is_empty() {
        (String::new(), ink::dim())
    } else if strength < 0.4 {
        (say("Weak"), ink::bad())
    } else if strength < 0.75 {
        (said("Fair", "password"), ink::gold())
    } else {
        (say("Strong"), ink::good())
    };

    // Left: initial on the tinted Pearl + 5 color swatches below
    let mut swatches = row().gap(14.0).justify_center();
    for &(cid, rgb, _) in ink::TINTS {
        let on = s.color == cid;
        let cid_s = cid.to_string();
        let ccol = Color::srgb_u8(rgb[0], rgb[1], rgb[2]);
        swatches = swatches.child(
            el().key(format!("yc-{cid}"))
                .size(34.0, 34.0)
                .radius(17.0)
                .fill(ccol)
                .border(if on { 2.5 } else { 1.0 }, if on { ink::foam() } else { Color::WHITE.alpha(0.25) })
                .cursor(Cursor::Pointer)
                .help(tint_label(cid))
                .on_press(move |s: &mut App| s.color = cid_s.clone()),
        );
    }

    let left_x = (cx - 140.0).max(16.0);
    let swatches_y = (cy + r * 1.18 + 20.0).min(h - 170.0);

    // Right: progressive form fields
    let fw = 380.0f32.min((w * 0.46).max(260.0));
    let fx = if w >= 720.0 { w * 0.5 + 16.0 } else { (w - fw) * 0.5 };
    let fy = if w >= 720.0 { 134.0 } else { h * 0.42 };

    let field_box = |inner: El, focused: bool| -> El {
        row()
            .w(fw)
            .h(48.0)
            .px(16.0)
            .gap(8.0)
            .center_y()
            .radius(24.0)
            .fill(ink::panel())
            .border(1.5, if focused { ink::foam() } else { ink::line() })
            .child(inner)
    };

    let name_block = col()
        .w(fw)
        .gap(6.0)
        .child(text(said("Name", "person")).font(font(14.0, 620.0)).color(ink::foam()))
        .child(field_box(
            ocean_input(s, "you-name", &s.person_edit, &said("Name", "person"), false)
                .on_edit(edit_access(|s: &mut App| {
                    s.sync_login_from_person();
                    &mut s.person_edit
                }))
                .on_submit(|s: &mut App, tx: &mut Tx| {
                s.sync_login_from_person();
                if !s.person_edit.text.trim().is_empty() {
                    tx.focus("you-pass", false); // untranslated
                }
            })
            .grow(1.0),
            s.person_edit.focused,
        ));

    let pass_block = col()
        .w(fw)
        .gap(6.0)
        .opacity(if named { 1.0 } else { 0.36 })
        .child(
            row()
                .w(fw)
                .child(text(say("Password")).font(font(14.0, 620.0)).color(ink::foam()).grow(1.0))
                .child(text(str_note).font(font(13.0, 600.0)).color(str_col)),
        )
        .child(
            row()
                .w(fw)
                .h(48.0)
                .px(16.0)
                .gap(8.0)
                .center_y()
                .radius(24.0)
                .fill(ink::panel())
                .border(1.5, if s.secret_edit.focused { ink::foam() } else { ink::line() })
                .child(
                    ocean_input(s, "you-pass", &s.secret_edit, &say("Password"), !s.show_secret)
                        .on_edit(edit_access(|s: &mut App| &mut s.secret_edit))
                        .on_submit(|s: &mut App, tx: &mut Tx| {
                        if s.secret_edit.text.len() >= 4 {
                            tx.focus("you-again", false); // untranslated
                        }
                    })
                    .grow(1.0),
                )
                .child(
                    el().key("you-eye")
                        .size(30.0, 30.0)
                        .radius(15.0)
                        .hover(ink::over())
                        .center()
                        .cursor(Cursor::Pointer)
                        .on_press(|s: &mut App| s.show_secret = !s.show_secret)
                        .child(icon("eye", 17.0, if s.show_secret { ink::foam() } else { ink::dim() })),
                ),
        );

    let again_block = col()
        .w(fw)
        .gap(6.0)
        .opacity(if pass_ok { 1.0 } else { 0.36 })
        .child(text(say("Repeat the password")).font(font(14.0, 620.0)).color(ink::foam()))
        .child(
            row()
                .w(fw)
                .h(48.0)
                .px(16.0)
                .gap(8.0)
                .center_y()
                .radius(24.0)
                .fill(ink::panel())
                .border(1.5, if s.again_edit.focused { ink::foam() } else { ink::line() })
                .child(
                    ocean_input(s, "you-again", &s.again_edit, &say("Repeat the password"), !s.show_secret)
                        .on_edit(edit_access(|s: &mut App| &mut s.again_edit))
                        .on_submit(|s: &mut App, tx: &mut Tx| s.next(tx))
                        .grow(1.0),
                )
                .child(if same { icon("check", 18.0, ink::good()) } else { el().size(18.0, 18.0) }),
        );

    let host_block = if s.naming_host {
        field_box(
            ocean_input(s, "you-host", &s.host_edit, &say("Computer's name"), false)
                .on_edit(edit_access(|s: &mut App| &mut s.host_edit))
                .on_submit(|s: &mut App, tx: &mut Tx| {
                s.finish_host_edit();
                tx.blur();
            })
            .grow(1.0),
            s.host_edit.focused,
        )
    } else {
        row()
            .w(fw)
            .h(44.0)
            .gap(6.0)
            .center_y()
            .child(text(say("This computer will be called")).font(font(14.0, 500.0)).color(ink::dim()))
            .child(
                el().key("you-host-btn")
                    .h(32.0)
                    .px(10.0)
                    .radius(12.0)
                    .hover(ink::over())
                    .center()
                    .cursor(Cursor::Pointer)
                    .on_press(|s: &mut App, tx: &mut Tx| {
                        s.naming_host = true;
                        s.host_edit.anchor = 0;
                        s.host_edit.focus = s.host_edit.text.len();
                        tx.focus("you-host", false); // untranslated
                    })
                    .child(text(s.host_edit.text.clone()).font(font(14.5, 660.0)).color(ink::foam())),
            )
    };

    let mut root = el().size(w, h);
    if !initial.is_empty() && w >= 720.0 {
        root = root.child(
            el().absolute(cx - r, cy - r)
                .size(r * 2.0, r * 2.0)
                .center()
                .child(text(initial).font(title_font(s, (r * 0.9).clamp(32.0, 120.0))).color(ink::deep())),
        );
    }
    if w >= 720.0 {
        root = root.child(
            col()
                .absolute(left_x, swatches_y)
                .w(280.0)
                .items_center()
                .gap(12.0)
                .child(swatches)
                .child(
                    text(say("Your color: your picture and your Nako will have it"))
                        .font(font(13.0, 480.0))
                        .color(ink::dim())
                        .wrap()
                        .w(260.0),
                ),
        );
    }
    root.child(
        col()
            .absolute(fx, fy)
            .w(fw)
            .gap(14.0)
            .child(name_block)
            .child(pass_block)
            .child(again_block)
            .child(host_block),
    )
}

// ── 10. StepSummary ─────────────────────────────────────────────────────────
pub fn render_summary(s: &App, w: f32, h: f32) -> El {
    let steps = s.step_defs();
    let count = steps.len().saturating_sub(1);
    let cols: usize = if w >= 860.0 { 3 } else if w >= 540.0 { 2 } else { 1 };
    let gw = (w - 56.0).min(830.0);
    let tw = ((gw - 12.0 * (cols.saturating_sub(1) as f32)) / (cols as f32)).floor();

    let mut grid = col().w(gw).gap(12.0);
    for chunk in steps[..count].chunks(cols) {
        let mut r = row().w(gw).gap(12.0);
        for st in chunk {
            let sid = st.id;
            let val = s.summary_value(sid);
            let danger = sid == "disk" && !s.loses_label().is_empty();
            r = r.child(
                row()
                    .key(format!("sm-{sid}"))
                    .size(tw, 84.0)
                    .px(16.0)
                    .gap(12.0)
                    .center_y()
                    .radius(22.0)
                    .fill(if danger { ink::red().alpha(0.16) } else { ink::fill() })
                    .hover(if danger { ink::red().alpha(0.24) } else { ink::over() })
                    .border(1.0, if danger { ink::bad().alpha(0.55) } else { ink::line() })
                    .cursor(Cursor::Pointer)
                    .on_press(move |s: &mut App| s.change_from_summary(sid))
                    .child(icon(st.icon, 20.0, if danger { ink::bad() } else { ink::dim() }))
                    .child(
                        col()
                            .grow(1.0)
                            .min_w(0.0)
                            .gap(2.0)
                            .child(text(st.name.clone()).font(font(13.0, 500.0)).color(ink::dim()).truncate())
                            .child(text(val).font(font(15.0, 660.0)).color(if danger { ink::bad() } else { ink::foam() }).truncate()),
                    )
                    .child(
                        el().h(24.0)
                            .px(9.0)
                            .radius(9.0)
                            .fill(Color::srgb_u8(0x17, 0x43, 0x4C))
                            .center()
                            .child(text(say("Change")).font(font(12.0, 620.0)).color(ink::foam())),
                    ),
            );
        }
        grid = grid.child(r);
    }

    let gy = (h * 0.37).min(h - 380.0).max(168.0);
    el().size(w, h).child(el().absolute((w - gw) * 0.5, gy).w(gw).child(grid))
}

// ── 11. StepInstall ─────────────────────────────────────────────────────────
pub fn render_install(s: &App, w: f32, h: f32) -> El {
    let pct = fill("%1%", &[&((s.progress * 100.0).floor() as i32).to_string()]);
    let sub = if s.eta_min > 0 {
        if s.eta_min == 1 {
            say("About 1 minute left")
        } else {
            fill("About %1 minutes left", &[&s.eta_min.to_string()])
        }
    } else {
        say("Don't turn off the computer or take out the USB")
    };
    el().size(w, h).child(
        col()
            .absolute(0.0, h - 134.0)
            .w(w)
            .items_center()
            .gap(6.0)
            .child(text(pct).font(title_font(s, 48.0)).color(ink::foam()))
            .child(text(sub).font(font(14.5, 500.0)).color(ink::dim())),
    )
}

// ── 12. StepDone ────────────────────────────────────────────────────────────
pub fn render_done(s: &App, w: f32, h: f32) -> El {
    let mut lacks = Vec::new();
    if s.later {
        lacks.push(say("the NVIDIA driver, in Settings"));
    }
    if !s.missing.is_empty() {
        let names: Vec<String> = s.missing.iter().map(|id| shop_app_name(id)).collect();
        lacks.push(fill("%1, in the Store", &[&names.join(", ")]));
    }
    if lacks.is_empty() {
        return el().size(w, h);
    }
    let bw = 620.0f32.min((w - 40.0).max(260.0));
    let mut lines = col()
        .grow(1.0)
        .min_w(0.0)
        .gap(4.0)
        .child(text(say("Something could not be downloaded")).font(font(14.5, 650.0)).color(ink::foam()));
    for lk in lacks {
        lines = lines.child(
            text(fill("Add it when you have internet: %1", &[&lk]))
                .font(font(13.5, 480.0))
                .color(ink::dim())
                .wrap()
                .w(bw - 90.0),
        );
    }
    el().size(w, h).child(
        row()
            .absolute((w - bw) * 0.5, h - 220.0)
            .w(bw)
            .px(18.0)
            .py(16.0)
            .gap(14.0)
            .radius(24.0)
            .fill(ink::fill())
            .border(1.0, ink::line())
            .child(icon("info", 20.0, ink::dim()))
            .child(lines),
    )
}

// ── 13. StepFailed ──────────────────────────────────────────────────────────
pub fn render_failed(s: &App, w: f32, h: f32) -> El {
    let bw = 720.0f32.min((w - 40.0).max(280.0));
    let by = h * 0.48;
    let bh = (h - by - 116.0).max(140.0);
    let detail = s
        .failure
        .as_ref()
        .map(|f| if f.detail.is_empty() { "—".to_string() } else { f.detail.clone() })
        .unwrap_or_else(|| "—".to_string());
    let detail_copy = detail.clone();

    el().size(w, h).child(
        col()
            .absolute((w - bw) * 0.5, by)
            .size(bw, bh)
            .padding(18.0)
            .gap(10.0)
            .radius(28.0)
            .fill(ink::fill())
            .border(1.0, ink::line())
            .child(
                row()
                    .w(bw - 36.0)
                    .center_y()
                    .child(text(say("What the computer said")).font(font(14.5, 650.0)).color(ink::foam()).grow(1.0))
                    .child(pill("fl-cp", "copy", say("Copy"), "", "", true, 34.0, move |_, tx| {
                        tx.copy_text_or_html(detail_copy.clone(), None);
                    })),
            )
            .child(
                col()
                    .w(bw - 36.0)
                    .h((bh - 84.0).max(60.0))
                    .scroll(ScrollSpec::default())
                    .child(
                        text(detail)
                            .font(font(12.5, 480.0))
                            .color(ink::dim())
                            .wrap()
                            .w(bw - 36.0),
                    ),
            ),
    )
}

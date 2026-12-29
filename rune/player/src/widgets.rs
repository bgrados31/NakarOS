//! Reusable Player widgets obeying docs/design-rules.md: single margin, fixed button columns,
//! sRGB-safe colors, zero idle redraws, and cached cover-art ambient backdrop.
use crate::{
    App,
    model::{Song, Thing, ThingKind},
};
use nakar_kit::{
    blood,
    icons::strokes,
    parts::{Button, font, icon, quiet, title_font},
    theme::Theme,
    words::say,
};
use rune::{
    Align, Color, Cursor, El, LineCap, Mods, Pixels, PointerEvent, Shape, SurfaceFit, Tx, col, el, row, text,
};

pub const GUTTER: f32 = 12.0;

pub fn heart_icon(filled: bool, size: f32, c: Color) -> El {
    let w = if size < 18.0 { 2.1 } else { 1.8 };
    let d = strokes("heart");
    let shape = if filled {
        Shape::new().fill_svg(d, c).stroke_svg(d, w, LineCap::Round, c).view_box(24.0, 24.0)
    } else {
        Shape::new().stroke_svg(d, w, LineCap::Round, c).view_box(24.0, 24.0)
    };
    el().size(size, size).a11y_hidden().shape(shape)
}

pub fn cover_art(
    s: &App,
    cover_path: &str,
    seed: &str,
    fallback_icon: &'static str,
    size: f32,
    radius: f32,
    circle: bool,
) -> El {
    let r = if circle { size / 2.0 } else { radius };
    if !cover_path.is_empty()
        && let Some(px) = s.pictures.file(cover_path, size, size)
    {
        return el()
            .size(size, size)
            .radius(r)
            .clip_rounded(r)
            .pixels_fit(&px, SurfaceFit::Fill);
    }
    let (c1, c2) = blood::music_seed_rgb(seed, s.theme.dark);
    let col1 = Color::srgb_u8(c1[0], c1[1], c1[2]);
    let col2 = Color::srgb_u8(c2[0], c2[1], c2[2]);
    let ink = if s.theme.dark { Color::WHITE.alpha(0.72) } else { Color::BLACK.alpha(0.55) };
    let mut box_el = el()
        .size(size, size)
        .radius(r)
        .clip_rounded(r)
        .linear_gradient(std::f32::consts::FRAC_PI_4, vec![(0.0, col1), (1.0, col2)])
        .center();
    if !fallback_icon.is_empty() {
        box_el = box_el.child(icon(fallback_icon, (size * 0.36).clamp(16.0, 64.0), ink));
    }
    box_el
}

pub fn cover_mosaic(s: &App, albums: &[Thing], size: f32) -> El {
    let gap = 6.0;
    let cell = ((size - gap) / 2.0).max(24.0);
    let mut c = col().size(size, size).gap(gap);
    for r in 0..2 {
        let mut rw = row().gap(gap);
        for col_i in 0..2 {
            let idx = r * 2 + col_i;
            if let Some(al) = albums.get(idx) {
                rw = rw.child(cover_art(s, &al.cover, &al.title, "disc", cell, 12.0, false));
            }
        }
        c = c.child(rw);
    }
    c
}

/// Static 3-bar playback indicator (0 % idle CPU).
pub fn playing_bars(t: &Theme, playing: bool) -> El {
    let ink = t.accent_text;
    let h = if playing { [8.0, 14.0, 10.0] } else { [5.0, 5.0, 5.0] };
    row()
        .size(16.0, 16.0)
        .center()
        .gap(2.0)
        .items_end()
        .a11y_hidden()
        .child(el().size(3.0, h[0]).radius(1.5).fill(ink))
        .child(el().size(3.0, h[1]).radius(1.5).fill(ink))
        .child(el().size(3.0, h[2]).radius(1.5).fill(ink))
}

pub fn section_head(s: &App, title: String, count: String) -> El {
    let t = &s.theme;
    let mut r = row().w_full().h(32.0).gap(8.0).center_y().child(
        text(title)
            .role("heading")
            .font(title_font(s, 17.0))
            .color(t.text)
            .truncate()
            .shrink(),
    );
    if !count.is_empty() {
        r = r.child(quiet(t, count).truncate().shrink());
    }
    r
}

pub fn blank_card(
    s: &App,
    ic: &'static str,
    title: String,
    body: String,
    action: Option<(String, impl Fn(&mut App, &mut Tx) + 'static)>,
) -> El {
    let t = &s.theme;
    let mut c = col()
        .w_full()
        .center()
        .gap(8.0)
        .py(48.0)
        .px(24.0)
        .radius(24.0)
        .fill(t.glass())
        .border(1.0, t.ink(0.07))
        .child(el().size(52.0, 52.0).radius(18.0).fill(t.soft()).center().mb(4.0).child(icon(ic, 26.0, t.accent_text)))
        .child(text(title).role("heading").font(title_font(s, 18.0)).color(t.text).align(Align::Center).wrap())
        .child(text(body).font(font(13.0, 500.0)).color(t.muted).align(Align::Center).max_w(420.0).wrap());
    if let Some((label, cb)) = action {
        c = c.child(el().h(6.0)).child(Button::word(label).filled().size(36.0).go(s, "blank-act", cb).focusable(false));
    }
    c
}

/// Fixed-column transport controls: `[Shuffle | Prev | Play/Pause | Next | Repeat]` when `full`,
/// or `[Prev | Play/Pause | Next]` in Dock. Disabled buttons stay faded in place, never shifted.
pub fn transport_controls(s: &App, key_prefix: &str, full: bool, big: f32) -> El {
    let t = &s.theme;
    let can_prev = !s.items.is_empty();
    let can_next = !s.items.is_empty();
    let can_play = s.cur_song().is_some() && !s.is_failed_cur();
    let small = if full { 40.0 } else { 34.0 };
    let gap = if full { 8.0 } else { 4.0 };

    let mut r = row().gap(gap).center_y().shrink_by(0.0);
    if full {
        r = r.child(
            Button::sign("shuffle", say("Shuffle · S"))
                .size(small)
                .on(s.prefs.shuffle)
                .go(s, format!("{key_prefix}-shuf"), |s, _| s.toggle_shuffle())
                .focusable(false),
        );
    }
    let prev = if can_prev {
        Button::sign("prev", say("Previous · P"))
            .size(small)
            .go(s, format!("{key_prefix}-prev"), |s, _| {
                if s.pos_ms > 3_000 { s.seek_to(0); } else { s.go(-1); }
            })
            .focusable(false)
    } else {
        Button::sign("prev", say("Previous · P"))
            .size(small)
            .go(s, format!("{key_prefix}-prev"), |_, _| {})
            .focusable(false)
            .opacity(0.32)
            .cursor(Cursor::Default)
    };
    let toggle_ic = if s.playing { "pause" } else { "play" };
    let toggle_lbl = say(if s.playing { "Pause · Space" } else { "Play · Space" });
    let play_btn = if can_play {
        Button::sign(toggle_ic, toggle_lbl)
            .filled()
            .size(big)
            .go(s, format!("{key_prefix}-toggle"), |s, _| s.toggle_play())
            .focusable(false)
    } else {
        Button::sign(toggle_ic, toggle_lbl)
            .filled()
            .size(big)
            .go(s, format!("{key_prefix}-toggle"), |_, _| {})
            .focusable(false)
            .opacity(0.38)
            .cursor(Cursor::Default)
    };
    let next = if can_next {
        Button::sign("next", say("Next · N"))
            .size(small)
            .go(s, format!("{key_prefix}-next"), |s, _| s.go(1))
            .focusable(false)
    } else {
        Button::sign("next", say("Next · N"))
            .size(small)
            .go(s, format!("{key_prefix}-next"), |_, _| {})
            .focusable(false)
            .opacity(0.32)
            .cursor(Cursor::Default)
    };
    r = r.child(prev).child(play_btn).child(next);
    if full {
        let rep_tip = match s.repeat {
            1 => say("Repeat: all  ·  R"),
            2 => say("Repeat: one  ·  R"),
            _ => say("Repeat: off  ·  R"),
        };
        let mut rep = el()
            .size(small, small)
            .child(
                Button::sign("repeat", rep_tip)
                    .size(small)
                    .on(s.repeat != 0)
                    .go(s, format!("{key_prefix}-rep"), |s, _| s.cycle_repeat())
                    .focusable(false),
            );
        if s.repeat == 2 {
            rep = rep.child(
                row()
                    .pin(None, Some(2.0), Some(2.0), None)
                    .size(15.0, 15.0)
                    .radius(7.5)
                    .fill(t.accent)
                    .center()
                    .child(text("1".to_owned()).font(font(9.5, 750.0)).color(t.on_accent)), // untranslated
            );
        }
        r = r.child(rep);
    }
    r
}

pub fn volume_control(s: &App, key_prefix: &'static str, slider_w: f32) -> El {
    let muted = s.muted || s.prefs.volume <= 0.005;
    let mut r = row().gap(6.0).center_y().shrink_by(0.0).child(
        Button::sign(if muted { "mute" } else { "speaker" }, say("Mute · M"))
            .size(34.0)
            .go(s, format!("{key_prefix}-mute"), |s, _| s.toggle_mute())
            .focusable(false),
    );
    if slider_w >= 40.0 {
        let vol = if s.muted { 0.0 } else { s.prefs.volume as f32 };
        r = r.child(bar_slider(s, key_prefix, say("Volume"), vol, slider_w, 5.0, true, true, |s, v| {
            s.set_volume(v as f64);
        }));
    }
    r
}

pub fn cover_card(
    s: &App,
    key: String,
    thing: &Thing,
    card_w: f32,
) -> El {
    let t = &s.theme;
    let img_sz = (card_w - 20.0).max(60.0);
    let is_artist = thing.kind == ThingKind::Artist;
    let ic = if !thing.icon.is_empty() {
        thing.icon
    } else if is_artist {
        "person"
    } else {
        "music"
    };
    let align = if is_artist { Align::Center } else { Align::Start };
    let open_item = thing.clone();
    let play_item = thing.clone();
    let menu_item = thing.clone();
    let anchor = format!("{key}-more");

    let play_btn = row()
        .key(format!("{key}-play"))
        .role("button")
        .label(say("Play"))
        .focusable(false)
        .size(34.0, 34.0)
        .radius(17.0)
        .center()
        .fill(t.accent)
        .hover_brightness(1.08)
        .shadow(2.0, 10.0, Color::BLACK.alpha(0.28))
        .cursor(Cursor::Pointer)
        .help(say("Play"))
        .on_press(move |s: &mut App| s.play_thing(&play_item, None))
        .child(icon("play", 15.0, t.on_accent));

    let art = el()
        .size(img_sz, img_sz)
        .child(cover_art(s, &thing.cover, &thing.title, ic, img_sz, 14.0, is_artist))
        .children((!thing.items.is_empty()).then(|| el().pin(None, None, Some(8.0), Some(8.0)).child(play_btn)));

    col()
        .key(key)
        .role("button")
        .label(thing.title.clone())
        .focusable(false)
        .w(card_w)
        .shrink_by(0.0)
        .padding(10.0)
        .gap(8.0)
        .radius(20.0)
        .fill(t.glass())
        .border(1.0, t.ink(0.07))
        .hover(t.ink(if t.dark { 0.08 } else { 0.05 }))
        .cursor(Cursor::Pointer)
        .on_press(move |s: &mut App| s.open_thing(&open_item))
        .on_secondary_press_local(move |s: &mut App, _: PointerEvent, _| {
            s.open_thing_menu(menu_item.clone(), anchor.clone());
        })
        .child(art)
        .child(
            col()
                .w_full()
                .gap(2.0)
                .px(2.0)
                .child(text(thing.title.clone()).font(font(13.5, 640.0)).color(t.text).align(align).truncate())
                .child(text(thing.text.clone()).font(font(12.0, 500.0)).color(t.muted).align(align).truncate()),
        )
}

pub fn cover_grid(s: &App, key: &str, avail_w: f32, want: f32, items: &[Thing]) -> El {
    let (_cols, card_w, _card_h) = blood::music_grid(avail_w, want, 2, GUTTER);
    let mut grid = row().key(key.to_owned()).w_full().flex_wrap().gap(GUTTER);
    for (i, item) in items.iter().enumerate() {
        grid = grid.child(cover_card(s, format!("{key}-{i}"), item, card_w));
    }
    grid
}

pub fn shelf(s: &App, key: &str, title: String, want: f32, items: &[Thing]) -> Option<El> {
    if items.is_empty() {
        return None;
    }
    let mut strip = row().gap(GUTTER).pb(4.0);
    for (i, item) in items.iter().enumerate() {
        strip = strip.child(cover_card(s, format!("{key}-{i}"), item, want));
    }
    Some(
        col()
            .key(key.to_owned())
            .w_full()
            .gap(8.0)
            .child(section_head(s, title, String::new()))
            .child(row().w_full().scroll_x().scroll_mouse_drag(true).child(strip)),
    )
}

#[allow(clippy::too_many_arguments)]
pub fn track_row(
    s: &App,
    key: String,
    row_w: f32,
    song: &Song,
    index: usize,
    list_key: &'static str,
    show_cover: bool,
    show_number: bool,
    show_album: bool,
    movable: bool,
    move_count: usize,
    selected: bool,
    hint: Option<String>,
    on_activate: impl Fn(&mut App, &mut Tx) + 'static,
    on_select: Option<Box<dyn Fn(&mut App, bool)>>,
    on_move: impl Fn(&mut App, usize, usize) + Clone + 'static,
    on_menu: impl Fn(&mut App, String) + Clone + 'static,
) -> El {
    let t = &s.theme;
    let compact = row_w < 460.0;
    let is_cur = s.cur_path() == song.path;
    let fav = s.is_fav(&song.path);
    let lit = t.accent_text;
    let fill = if selected {
        t.accent.alpha(if t.dark { 0.24 } else { 0.18 })
    } else if is_cur {
        t.accent.alpha(if t.dark { 0.15 } else { 0.11 })
    } else {
        Color::TRANSPARENT
    };

    let num = if show_number && song.track > 0 {
        format!("{}", song.track)
    } else {
        format!("{}", index + 1)
    };

    let mut lead = row().gap(8.0).center_y();
    if !show_cover || !compact {
        lead = lead.child(el().size(24.0, 40.0).center().child(if selected {
            el().size(18.0, 18.0).radius(9.0).fill(t.accent).center().child(icon("check", 11.0, t.on_accent))
        } else if is_cur {
            playing_bars(t, s.playing)
        } else {
            quiet(t, num)
        }));
    }
    if show_cover {
        lead = lead.child(cover_art(s, &song.cover, &song.album, "music", 40.0, 10.0, false));
    }

    let mut meta_parts = Vec::new();
    if !song.artist.is_empty() {
        meta_parts.push(song.artist.as_str());
    }
    if show_album && !compact && !song.album.is_empty() {
        meta_parts.push(song.album.as_str());
    }
    let subtitle = meta_parts.join(" · "); // untranslated

    let center = col()
        .grow(1.0)
        .min_w(0.0)
        .gap(2.0)
        .child(
            text(song.display_title())
                .font(font(14.0, if is_cur { 680.0 } else { 560.0 }))
                .color(if is_cur { lit } else { t.text })
                .truncate(),
        )
        .children((!subtitle.is_empty()).then(|| text(subtitle).font(font(12.0, 500.0)).color(t.muted).truncate()));

    // Fixed right-side columns: disabled actions stay faded in place so icons never shift.
    let mut actions = row().gap(2.0).center_y().shrink_by(0.0);
    if movable && !compact {
        let can_up = index > 0;
        let can_down = index + 1 < move_count;
        let on_up = on_move.clone();
        let on_dn = on_move;
        let up_btn = if can_up {
            Button::sign("up", say("Move up"))
                .size(30.0)
                .faint()
                .go(s, format!("{key}-up"), move |s, _| on_up(s, index, index - 1))
                .focusable(false)
        } else {
            Button::sign("up", say("Move up"))
                .size(30.0)
                .faint()
                .go(s, format!("{key}-up"), |_, _| {})
                .focusable(false)
                .opacity(0.26)
                .cursor(Cursor::Default)
        };
        let dn_btn = if can_down {
            Button::sign("chev", say("Move down"))
                .size(30.0)
                .faint()
                .go(s, format!("{key}-dn"), move |s, _| on_dn(s, index, index + 1))
                .focusable(false)
        } else {
            Button::sign("chev", say("Move down"))
                .size(30.0)
                .faint()
                .go(s, format!("{key}-dn"), |_, _| {})
                .focusable(false)
                .opacity(0.26)
                .cursor(Cursor::Default)
        };
        actions = actions.child(up_btn).child(dn_btn);
    }

    if !compact {
        let dur_txt = if let Some(h) = hint {
            h
        } else if song.dur > 0 {
            blood::music_clock(song.dur as i64)
        } else {
            String::new()
        };
        actions = actions.child(row().w(52.0).justify_end().pr(4.0).child(quiet(t, dur_txt)));
    }

    let fav_tip = say(if fav { "Remove from favorites" } else { "Favorite" });
    let fav_path = song.path.clone();
    let fav_btn = row()
        .key(format!("{key}-fav"))
        .role("button")
        .label(fav_tip.clone())
        .focusable(false)
        .size(34.0, 34.0)
        .radius(17.0)
        .center()
        .hover(t.ink(0.1))
        .cursor(Cursor::Pointer)
        .help(fav_tip)
        .on_press(move |s: &mut App| s.toggle_fav_path(&fav_path))
        .child(heart_icon(fav, 17.0, if fav { lit } else { t.muted }));

    let more_key = format!("{key}-more");
    let anchor = more_key.clone();
    let on_menu_btn = on_menu.clone();
    let more_btn = Button::sign("more", say("More options"))
        .size(34.0)
        .faint()
        .go(s, more_key, move |s, _| on_menu_btn(s, anchor.clone()))
        .focusable(false);

    actions = actions.child(fav_btn).child(more_btn);

    let rc_anchor = format!("{key}-more");
    let _ = list_key;
    let mut tr = row()
        .key(key)
        .w_full()
        .h(56.0)
        .px(10.0)
        .gap(12.0)
        .center_y()
        .radius(14.0)
        .fill(fill)
        .hover(t.ink(if t.dark { 0.06 } else { 0.045 }))
        .cursor(Cursor::Pointer)
        .on_press(on_activate)
        .on_secondary_press_local(move |s: &mut App, _: PointerEvent, _| {
            on_menu(s, rc_anchor.clone());
        });
    if let Some(sel_cb) = on_select {
        let sel_cb = std::rc::Rc::new(sel_cb);
        let sc = sel_cb.clone();
        tr = tr
            .on_press_with(Mods::CTRL, move |s: &mut App| sc(s, false))
            .on_press_with(Mods::SHIFT, move |s: &mut App| sel_cb(s, true));
    }
    tr.child(lead)
        .child(center)
        .child(actions)
}

/// Generates a cached ambient cover-tinted backdrop once per track change.
pub fn make_ambient_pixels(seed: &str, theme: &Theme) -> Pixels {
    const W: u32 = 240;
    const H: u32 = 160;
    let to_rgb = |c: Color| -> [u8; 3] {
        let h = c.hex();
        let n = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap_or(0);
        [n(1), n(3), n(5)]
    };
    let (c1, c2) = blood::music_seed_rgb(seed, theme.dark);
    let base = to_rgb(theme.nav);
    let accent = to_rgb(theme.accent);
    let tones = [base, c1, accent, c2];
    Pixels::from_rgba(W, H, blood::nacre(tones, if theme.dark { 0.72 } else { 0.62 }, W, H))
}

pub fn bar_slider(
    s: &App,
    key: &'static str,
    label: String,
    value: f32,
    width: f32,
    thick: f32,
    enabled: bool,
    live: bool,
    on_commit: impl Fn(&mut App, f32) + Clone + 'static,
) -> El {
    let t = &s.theme;
    const KNOB: f32 = 14.0;
    let held = s.held(key);
    let at = held.unwrap_or(value).clamp(0.0, 1.0);
    let x = KNOB / 2.0 + at * (width - KNOB).max(1.0);
    let bar_h = if held.is_some() { thick + 2.0 } else { thick };
    let on_drag_fn = on_commit.clone();
    let on_step_fn = on_commit;
    let mut track = el()
        .key(key.to_owned())
        .role("slider")
        .label(label)
        .size(width, 22.0)
        .range_value(at as f64, 0.0, 1.0)
        .opacity(if enabled { 1.0 } else { 0.42 })
        .child(el().absolute(0.0, 11.0 - bar_h / 2.0).size(width, bar_h).radius(bar_h / 2.0).fill(t.ink(0.16)))
        .child(el().absolute(0.0, 11.0 - bar_h / 2.0).size(x, bar_h).radius(bar_h / 2.0).fill(t.accent))
        .child(
            el()
                .absolute(x - KNOB / 2.0, 11.0 - KNOB / 2.0)
                .size(KNOB, KNOB)
                .radius(KNOB / 2.0)
                .fill(Color::WHITE)
                .border(1.0, Color::BLACK.alpha(0.1))
                .shadow(1.0, 3.0, Color::BLACK.alpha(0.2)),
        );
    if enabled {
        track = track
            .cursor(Cursor::Pointer)
            .on_drag(move |s: &mut App, d, _| {
                if d.phase == rune::Phase::Up {
                    if let Some(v) = s.let_go(key) {
                        if !d.escaped {
                            on_drag_fn(s, v);
                        }
                    }
                    return;
                }
                let v = ((d.x - KNOB / 2.0) / (width - KNOB).max(1.0)).clamp(0.0, 1.0);
                s.hold(key, v);
                if live {
                    on_drag_fn(s, v);
                }
            })
            .on_step(move |s: &mut App, by, _| on_step_fn(s, (value + by as f32 * 0.02).clamp(0.0, 1.0)));
    }
    track
}

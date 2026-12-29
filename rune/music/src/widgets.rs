//! Reusable Music widgets obeying docs/design-rules.md: single margin, fixed button columns,
//! sRGB-safe colors, zero idle redraws, and cached cover-art ambient backdrop.
use crate::{
    App,
    model::{Card, Track, TrackMenuCtx, source_label},
};
use nakar_kit::{
    blood,
    icons::strokes,
    parts::{Button, font, icon, quiet, title_font},
    theme::Theme,
    words::say,
};
use rune::{
    Align, Color, Cursor, El, LineCap, Pixels, PointerEvent, Shape, SurfaceFit, Tx, col, el, hex, row, text,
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

pub fn cover_art(s: &App, cover_url: &str, seed: &str, fallback_icon: &'static str, size: f32, radius: f32, circle: bool) -> El {
    let r = if circle { size / 2.0 } else { radius };
    let resolved = s.resolve_cover(cover_url);
    if !resolved.is_empty()
        && let Some(px) = s.pictures.file(&resolved, size, size)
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
    el()
        .size(size, size)
        .radius(r)
        .clip_rounded(r)
        .linear_gradient(std::f32::consts::FRAC_PI_4, vec![(0.0, col1), (1.0, col2)])
        .center()
        .child(icon(fallback_icon, (size * 0.36).clamp(16.0, 64.0), ink))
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

pub fn section_head(s: &App, title: String, count: String, tools: Vec<El>) -> El {
    let t = &s.theme;
    let mut r = row()
        .w_full()
        .h(32.0)
        .gap(8.0)
        .center_y()
        .child(text(title).role("heading").font(title_font(s, 17.0)).color(t.text).truncate().shrink());
    if !count.is_empty() {
        r = r.child(quiet(t, count).truncate().shrink());
    }
    r.child(el().grow(1.0)).children(tools)
}

pub fn notice_banner(
    s: &App,
    key: &str,
    ic: &'static str,
    tint: Color,
    title: String,
    body: String,
    action: Option<(String, impl Fn(&mut App, &mut Tx) + 'static)>,
) -> El {
    let t = &s.theme;
    let mut r = row()
        .key(key.to_owned())
        .w_full()
        .padding(14.0)
        .gap(12.0)
        .center_y()
        .radius(18.0)
        .fill(tint.alpha(if t.dark { 0.16 } else { 0.11 }))
        .border(1.0, tint.alpha(0.32))
        .child(el().size(34.0, 34.0).radius(12.0).fill(tint.alpha(0.18)).center().child(icon(ic, 18.0, tint)))
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(2.0)
                .child(text(title).font(font(13.5, 650.0)).color(t.text).wrap())
                .children((!body.is_empty()).then(|| text(body).font(font(12.5, 500.0)).color(t.muted).wrap())),
        );
    if let Some((label, cb)) = action {
        r = r.child(Button::word(label).size(32.0).go(s, format!("{key}-act"), cb).focusable(false));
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

pub fn card_grid(
    s: &App,
    key: &str,
    avail_w: f32,
    want: f32,
    items: &[Card],
    on_pick: impl Fn(&mut App, Card) + Clone + 'static,
    on_play: impl Fn(&mut App, Card) + Clone + 'static,
) -> El {
    let t = &s.theme;
    let (_cols, card_w, _card_h) = blood::music_grid(avail_w, want, 2, GUTTER);
    let img_sz = (card_w - 20.0).max(60.0);
    let mut grid = row().key(key.to_owned()).w_full().flex_wrap().gap(GUTTER);
    for (i, item) in items.iter().enumerate() {
        let is_artist = item.kind == "artist";
        let is_radio = item.kind == "radio";
        let ic = if is_artist {
            "person"
        } else if is_radio {
            "wifi"
        } else if item.kind == "podcast" {
            "mic"
        } else if item.kind == "playlist" || item.kind == "mix" {
            "playlist"
        } else {
            "disc"
        };
        let sub = if !item.subtitle.is_empty() {
            item.subtitle.clone()
        } else if item.count > 0 {
            crate::model::plural(item.count, "song", "songs")
        } else {
            String::new()
        };
        let pick_item = item.clone();
        let play_item = item.clone();
        let on_pick = on_pick.clone();
        let on_play = on_play.clone();
        let play_btn = row()
            .key(format!("{key}-play-{i}"))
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
            .on_press(move |s: &mut App| on_play(s, play_item.clone()))
            .child(icon("play", 15.0, t.on_accent));
        let art = el()
            .size(img_sz, img_sz)
            .child(cover_art(s, &item.cover, &item.title, ic, img_sz, 14.0, is_artist))
            .child(el().pin(None, None, Some(8.0), Some(8.0)).child(play_btn));
        let align = if is_artist { Align::Center } else { Align::Start };
        let card = col()
            .key(format!("{key}-{i}"))
            .role("button")
            .label(item.title.clone())
            .focusable(false)
            .w(card_w)
            .padding(10.0)
            .gap(8.0)
            .radius(20.0)
            .fill(t.glass())
            .border(1.0, t.ink(0.07))
            .hover(t.ink(if t.dark { 0.08 } else { 0.05 }))
            .cursor(Cursor::Pointer)
            .on_press(move |s: &mut App| on_pick(s, pick_item.clone()))
            .child(art)
            .child(
                col()
                    .w_full()
                    .gap(2.0)
                    .px(2.0)
                    .child(text(item.title.clone()).font(font(13.5, 640.0)).color(t.text).align(align).truncate())
                    .child(text(sub).font(font(12.0, 500.0)).color(t.muted).align(align).truncate()),
            );
        grid = grid.child(card);
    }
    grid
}

/// A single track, episode, or station row with fixed right-side button columns.
#[allow(clippy::too_many_arguments)]
pub fn track_row(
    s: &App,
    key: String,
    row_w: f32,
    track: &Track,
    index: usize,
    show_cover: bool,
    show_source: bool,
    movable: bool,
    move_count: usize,
    ctx: TrackMenuCtx,
    on_activate: impl Fn(&mut App) + 'static,
    on_move: impl Fn(&mut App, usize, usize) + Clone + 'static,
) -> El {
    let t = &s.theme;
    let compact = row_w < 440.0;
    let is_cur = s.current_track().is_some_and(|c| c.id == track.id);
    let liked = if track.kind == "radio" { s.is_radio_saved(&track.id) } else { s.is_liked(&track.id) };
    let lit = t.accent_text;
    let fill = if is_cur {
        t.accent.alpha(if t.dark { 0.16 } else { 0.12 })
    } else {
        Color::TRANSPARENT
    };

    let ic = if track.kind == "radio" {
        "wifi"
    } else if track.kind == "episode" {
        "mic"
    } else {
        "music"
    };

    let mut lead = row().gap(8.0).center_y();
    if !show_cover || !compact {
        lead = lead.child(
            el().size(24.0, 42.0).center().child(if is_cur {
                playing_bars(t, s.is_playing())
            } else {
                quiet(t, format!("{}", index + 1))
            }),
        );
    }
    if show_cover {
        lead = lead.child(cover_art(s, &track.cover, &track.title, ic, 42.0, 10.0, false));
    }

    let mut meta_parts = Vec::new();
    if !track.artist.is_empty() { meta_parts.push(track.artist.as_str()); }
    if !track.album.is_empty() && !compact { meta_parts.push(track.album.as_str()); }
    let subtitle = meta_parts.join(" · "); // untranslated

    let mut sub_row = row().w_full().gap(8.0).center_y().min_w(0.0);
    if !subtitle.is_empty() {
        sub_row = sub_row.child(text(subtitle).font(font(12.0, 500.0)).color(t.muted).truncate().shrink());
    }
    if show_source && !compact && !track.source.is_empty() {
        sub_row = sub_row.child(
            row()
                .h(18.0)
                .px(7.0)
                .center()
                .radius(9.0)
                .fill(t.ink(0.08))
                .shrink_by(0.0)
                .child(text(source_label(&track.source)).font(font(10.0, 550.0)).color(t.muted)),
        );
    }

    let center = col()
        .grow(1.0)
        .min_w(0.0)
        .gap(2.0)
        .child(
            text(track.title.clone())
                .font(font(14.0, if is_cur { 680.0 } else { 560.0 }))
                .color(if is_cur { lit } else { t.text })
                .truncate(),
        )
        .child(sub_row);

    // Fixed right-side columns: disabled actions stay faded in place so icons never shift.
    let mut actions = row().gap(2.0).center_y().shrink_by(0.0);
    if movable && !compact {
        let can_up = index > 0;
        let can_down = index + 1 < move_count;
        let on_up = on_move.clone();
        let on_dn = on_move;
        let up_btn = if can_up {
            Button::sign("up", say("Move up")).size(30.0).faint().go(s, format!("{key}-up"), move |s, _| on_up(s, index, index - 1)).focusable(false)
        } else {
            Button::sign("up", say("Move up")).size(30.0).faint().go(s, format!("{key}-up"), |_, _| {}).focusable(false).opacity(0.26).cursor(Cursor::Default)
        };
        let dn_btn = if can_down {
            Button::sign("chev", say("Move down")).size(30.0).faint().go(s, format!("{key}-dn"), move |s, _| on_dn(s, index, index + 1)).focusable(false)
        } else {
            Button::sign("chev", say("Move down")).size(30.0).faint().go(s, format!("{key}-dn"), |_, _| {}).focusable(false).opacity(0.26).cursor(Cursor::Default)
        };
        actions = actions.child(up_btn).child(dn_btn);
    }

    if !compact {
        let dur_txt = if track.live {
            say("Live")
        } else if track.dur > 0 {
            blood::music_clock(track.dur)
        } else {
            String::new()
        };
        actions = actions.child(row().w(52.0).justify_end().pr(4.0).child(quiet(t, dur_txt)));
    }

    let like_tip = if track.kind == "radio" {
        say(if liked { "Remove station" } else { "Save station" })
    } else {
        say(if liked { "Unlike" } else { "Like" })
    };
    let tr_like = track.clone();
    let like_btn = row()
        .key(format!("{key}-like"))
        .role("button")
        .label(like_tip.clone())
        .focusable(false)
        .size(34.0, 34.0)
        .radius(17.0)
        .center()
        .hover(t.ink(0.1))
        .cursor(Cursor::Pointer)
        .help(like_tip)
        .on_press(move |s: &mut App| {
            if tr_like.kind == "radio" {
                s.toggle_save_radio(&tr_like);
            } else {
                s.toggle_like(&tr_like);
            }
        })
        .child(heart_icon(liked, 17.0, if liked { lit } else { t.muted }));

    let tr_menu = track.clone();
    let ctx_menu = ctx.clone();
    let more_key = format!("{key}-more");
    let anchor = more_key.clone();
    let more_btn = Button::sign("more", say("More options"))
        .size(34.0)
        .faint()
        .go(s, more_key, move |s, _| s.open_track_menu(tr_menu.clone(), ctx_menu.clone(), anchor.clone()))
        .focusable(false);

    actions = actions.child(like_btn).child(more_btn);

    let tr_rc = track.clone();
    let ctx_rc = ctx;
    let rc_anchor = format!("{key}-more");
    row()
        .key(key)
        .w_full()
        .h(58.0)
        .px(10.0)
        .gap(12.0)
        .center_y()
        .radius(14.0)
        .fill(fill)
        .hover(t.ink(if t.dark { 0.06 } else { 0.045 }))
        .cursor(Cursor::Pointer)
        .on_press(move |s: &mut App| on_activate(s))
        .on_secondary_press_local(move |s: &mut App, _: PointerEvent, _| {
            s.open_track_menu(tr_rc.clone(), ctx_rc.clone(), rc_anchor.clone());
        })
        .child(lead)
        .child(center)
        .child(actions)
}

/// Generates a cached ambient cover-tinted backdrop once per track change.
pub fn make_ambient_pixels(colors: &[String], theme: &Theme) -> Pixels {
    const W: u32 = 240;
    const H: u32 = 160;
    let to_rgb = |c: Color| -> [u8; 3] {
        let h = c.hex();
        let n = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap_or(0);
        [n(1), n(3), n(5)]
    };
    let parsed: Vec<[u8; 3]> = colors.iter().filter_map(|s| hex(s).map(to_rgb)).collect();
    let base = to_rgb(theme.nav);
    let accent = to_rgb(theme.accent);
    let tones = if parsed.len() >= 3 {
        [base, parsed[0], parsed[1], parsed[2]]
    } else if !parsed.is_empty() {
        [base, parsed[0], accent, parsed[0]]
    } else {
        [base, accent, base, accent]
    };
    Pixels::from_rgba(W, H, blood::nacre(tones, if theme.dark { 0.72 } else { 0.62 }, W, H))
}

/// Horizontal or vertical progress/volume track that supports click/drag and keyboard stepping.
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
                        if !d.escaped { on_drag_fn(s, v); }
                    }
                    return;
                }
                let v = ((d.x - KNOB / 2.0) / (width - KNOB).max(1.0)).clamp(0.0, 1.0);
                s.hold(key, v);
                if live { on_drag_fn(s, v); }
            })
            .on_step(move |s: &mut App, by, _| on_step_fn(s, (value + by as f32 * 0.02).clamp(0.0, 1.0)));
    }
    track
}

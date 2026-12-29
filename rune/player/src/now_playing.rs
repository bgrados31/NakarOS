//! Floating bottom Dock and full-screen Now Playing (cover tide backdrop, lyrics, Up next queue).
use crate::{
    App,
    model::{file_ext, speed_text, plural},
    widgets::{bar_slider, blank_card, cover_art, heart_icon, track_row, transport_controls, volume_control},
};
use nakar_kit::{
    blood,
    parts::{Button, font, glass, quiet, title_font},
    words::say,
};
use rune::{Color, Cursor, El, ScrollSpec, SurfaceFit, WheelEvent, col, el, row, text};

pub fn dock_view(s: &App, win_w: f32, win_h: f32, rim: f32) -> Option<El> {
    let cur = s.cur_song()?;
    let t = &s.theme;
    let width = win_w - 2.0 * rim;
    let wide = width >= 760.0;
    let roomy = width >= 940.0;
    let height: f32 = 76.0;
    let y = win_h - height - rim;
    let pos = s.pos_ms;
    let dur = s.dur_ms;
    let title = s.shown_title();
    let sub = if s.is_failed_cur() {
        say("Can't play")
    } else if !s.tag_artist.is_empty() {
        s.tag_artist.clone()
    } else {
        cur.artist.clone()
    };
    let fav = s.is_fav(&cur.path);
    let fav_path = cur.path.clone();
    let cover_path = if !s.active_cover.is_empty() {
        s.active_cover.clone()
    } else {
        s.lib.song(&cur.path).map(|it| it.cover.clone()).unwrap_or_default()
    };
    let veil = t.panel.alpha(if t.dark { 0.88 } else { 0.90 });

    let body: El = if !wide {
        let frac = if dur > 0 { (pos as f32 / dur as f32).clamp(0.0, 1.0) } else { 0.0 };
        let bar_w = (width - 44.0).max(40.0);
        el()
            .size(width, height)
            .child(
                row()
                    .w_full()
                    .h(height - 4.0)
                    .px(10.0)
                    .gap(10.0)
                    .center_y()
                    .justify_between()
                    .child(
                        row()
                            .key("dock-open")
                            .role("button")
                            .label(title.clone())
                            .focusable(false)
                            .grow(1.0)
                            .min_w(0.0)
                            .gap(10.0)
                            .center_y()
                            .cursor(Cursor::Pointer)
                            .on_press(|s: &mut App| s.home = false)
                            .child(cover_art(s, &cover_path, &title, "music", 48.0, 14.0, false))
                            .child(
                                col()
                                    .grow(1.0)
                                    .min_w(0.0)
                                    .gap(1.0)
                                    .child(text(title).font(font(14.0, 660.0)).color(t.text).truncate())
                                    .children((!sub.is_empty()).then(|| {
                                        text(sub).font(font(12.0, 500.0)).color(if s.is_failed_cur() { t.danger } else { t.muted }).truncate()
                                    })),
                            ),
                    )
                    .child(transport_controls(s, "dock-t", false, 40.0)),
            )
            .child(
                el()
                    .absolute(22.0, height - 6.0)
                    .size(bar_w, 3.0)
                    .radius(1.5)
                    .fill(t.ink(0.14))
                    .child(el().size((bar_w * frac).round(), 3.0).radius(1.5).fill(t.accent)),
            )
    } else {
        let side_w = (width * 0.27).max(188.0).min(280.0).floor();
        let right_w = if roomy { 174.0 } else { 84.0 };
        let center_w = (width - side_w - right_w - 56.0).max(200.0);
        let seek_w = (center_w - 230.0).max(80.0);
        let seek_val = if dur > 0 { (pos as f32 / dur as f32).clamp(0.0, 1.0) } else { 0.0 };
        let dur_cap = dur;

        let left = row()
            .w(side_w)
            .gap(4.0)
            .center_y()
            .shrink_by(0.0)
            .child(
                row()
                    .key("dock-open")
                    .role("button")
                    .label(title.clone())
                    .focusable(false)
                    .grow(1.0)
                    .min_w(0.0)
                    .gap(10.0)
                    .center_y()
                    .cursor(Cursor::Pointer)
                    .on_press(|s: &mut App| s.home = false)
                    .child(cover_art(s, &cover_path, &title, "music", 48.0, 14.0, false))
                    .child(
                        col()
                            .grow(1.0)
                            .min_w(0.0)
                            .gap(1.0)
                            .child(text(title).font(font(14.0, 660.0)).color(t.text).truncate())
                            .children((!sub.is_empty()).then(|| {
                                text(sub).font(font(12.0, 500.0)).color(if s.is_failed_cur() { t.danger } else { t.muted }).truncate()
                            })),
                    ),
            )
            .child(
                row()
                    .key("dock-like")
                    .role("button")
                    .label(say("Favorite  ·  D"))
                    .focusable(false)
                    .size(34.0, 34.0)
                    .radius(17.0)
                    .center()
                    .hover(t.ink(0.09))
                    .cursor(Cursor::Pointer)
                    .help(say("Favorite  ·  D"))
                    .on_press(move |s: &mut App| s.toggle_fav_path(&fav_path))
                    .child(heart_icon(fav, 17.0, if fav { t.accent_text } else { t.muted })),
            );

        let middle = row()
            .w(center_w)
            .gap(10.0)
            .center_y()
            .child(transport_controls(s, "dock-t", false, 42.0))
            .child(row().w(40.0).justify_end().child(quiet(t, blood::music_clock(pos))))
            .child(bar_slider(s, "dock-seek", say("Seek"), seek_val, seek_w, 5.0, s.seekable && dur > 0 && !s.is_failed_cur(), false, move |s, v| {
                s.seek_to((v as f64 * dur_cap as f64) as i64);
            }))
            .child(row().w(40.0).child(quiet(t, if dur > 0 { blood::music_clock(dur) } else { String::new() })));

        let right = row()
            .w(right_w)
            .justify_end()
            .gap(4.0)
            .center_y()
            .shrink_by(0.0)
            .child(volume_control(s, "dock-vol", if roomy { 84.0 } else { 0.0 }))
            .child(
                Button::sign("playlist", say("Up next"))
                    .size(34.0)
                    .go(s, "dock-queue", |s, _| {
                        s.now_panel = "queue"; // untranslated
                        s.home = false;
                    })
                    .focusable(false),
            );

        row()
            .w_full()
            .h(height)
            .px(12.0)
            .gap(12.0)
            .center_y()
            .justify_between()
            .child(left)
            .child(middle)
            .child(right)
    };

    Some(
        el()
            .key("player-dock")
            .absolute(rim, y)
            .size(width, height)
            .on_wheel(|s: &mut App, ev: WheelEvent, _| {
                if ev.dy != 0.0 {
                    let step = if ev.dy < 0.0 { 0.05 } else { -0.05 };
                    s.set_volume(s.prefs.volume + step);
                    return true;
                }
                false
            })
            .child(
                glass(t, 24.0, if t.dark { 0.88 } else { 0.90 })
                    .size(width, height)
                    .fill(veil)
                    .border(1.0, t.ink(if t.dark { 0.1 } else { 0.08 }))
                    .child(body),
            ),
    )
}

pub fn now_playing_view(s: &App, win_w: f32, win_h: f32, rim: f32, under: f32) -> El {
    let t = &s.theme;
    let cur = s.cur_song();
    let wide = win_w >= 860.0;
    let low = win_h < 520.0;
    let panel = s.now_panel;
    let covered = !wide && !panel.is_empty();
    let failed = s.is_failed_cur();

    let backdrop = s.ambient_pixels.as_ref().map(|px| {
        el().key("now-tide").pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).pixels_fit(px, SurfaceFit::Stretch)
    });
    let veil = if t.dark { Color::BLACK.alpha(0.44) } else { Color::WHITE.alpha(0.50) };

    let aside_w = if wide && !panel.is_empty() {
        (win_w * 0.45).round().min(540.0)
    } else {
        0.0
    };
    let main_w = if wide && !panel.is_empty() {
        (win_w - aside_w - 3.0 * rim).max(200.0)
    } else {
        (win_w - 2.0 * rim).max(200.0)
    };
    let main_h = (win_h - under - rim).max(150.0);
    let inner_w = main_w.min(460.0);

    let title = if cur.is_some() { s.shown_title() } else { say("Nothing playing") };
    let artist_name = if !s.tag_artist.is_empty() {
        s.tag_artist.clone()
    } else {
        cur.and_then(|c| s.lib.song(&c.path)).map(|it| it.artist.clone()).unwrap_or_default()
    };
    let album_name = if !s.tag_album.is_empty() {
        s.tag_album.clone()
    } else {
        cur.and_then(|c| s.lib.song(&c.path)).map(|it| it.album.clone()).unwrap_or_default()
    };

    let mut meta = row().w_full().gap(6.0).center_y();
    if failed {
        meta = meta.child(text(say("Can't play this file")).font(font(15.0, 560.0)).color(t.danger).truncate());
    } else if let Some(c) = cur {
        let who_lbl = if !artist_name.is_empty() {
            artist_name.clone()
        } else {
            file_ext(&c.path).to_uppercase()
        };
        let can_artist = !artist_name.is_empty();
        let who_el = text(who_lbl).font(font(15.0, 520.0)).color(t.muted).truncate().shrink();
        meta = meta.child(if can_artist {
            el().role("button").label(artist_name.clone()).focusable(false).cursor(Cursor::Pointer)
                .on_press(|s: &mut App| s.open_current_artist())
                .child(who_el)
        } else {
            who_el
        });
        if !album_name.is_empty() {
            let alb_el = text(format!("·  {album_name}")).font(font(15.0, 520.0)).color(t.muted).truncate().shrink(); // untranslated
            meta = meta.child(
                el().role("button").label(album_name.clone()).focusable(false).cursor(Cursor::Pointer)
                    .on_press(|s: &mut App| s.open_current_album())
                    .child(alb_el),
            );
        }
    }

    let fav = cur.is_some_and(|c| s.is_fav(&c.path));
    let like_btn = row()
        .key("now-like")
        .role("button")
        .label(say("Favorite  ·  D"))
        .focusable(false)
        .size(42.0, 42.0)
        .radius(21.0)
        .center()
        .hover(t.ink(0.1))
        .opacity(if cur.is_some() { 1.0 } else { 0.35 })
        .cursor(if cur.is_some() { Cursor::Pointer } else { Cursor::Default })
        .help(say("Favorite  ·  D"))
        .on_press(|s: &mut App| s.toggle_fav_current())
        .child(heart_icon(fav, 20.0, if fav { t.accent_text } else { t.text }));

    let seek_val = if s.dur_ms > 0 { (s.pos_ms as f32 / s.dur_ms as f32).clamp(0.0, 1.0) } else { 0.0 };
    let dur_cap = s.dur_ms;
    let seek = bar_slider(s, "now-seek", say("Seek"), seek_val, inner_w, 8.0, s.seekable && s.dur_ms > 0 && !failed, false, move |s, v| {
        s.seek_to((v as f64 * dur_cap as f64) as i64);
    });
    let clocks = row()
        .w(inner_w)
        .h(20.0)
        .justify_between()
        .child(quiet(t, blood::music_clock(s.pos_ms)))
        .child(quiet(t, if s.dur_ms > 0 { format!("−{}", blood::music_clock((s.dur_ms - s.pos_ms).max(0))) } else { String::new() }));

    let deck_h_est: f32 = if low { 184.0 } else { 236.0 };
    let max_art = (inner_w - 20.0).min(main_h - deck_h_est - 24.0).min(380.0);
    let show_art = !covered && max_art >= 100.0;

    let mut deck = col()
        .w(inner_w)
        .gap(if low { 4.0 } else { 10.0 })
        .child(
            row()
                .w_full()
                .gap(8.0)
                .center_y()
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(2.0)
                        .child(text(title).font(title_font(s, if low || covered { 21.0 } else { 27.0 })).color(t.text).truncate())
                        .child(meta),
                )
                .child(like_btn),
        )
        .child(col().w_full().gap(2.0).child(seek).child(clocks))
        .child(row().w_full().justify_center().child(transport_controls(s, "now-t", true, if low { 54.0 } else { 64.0 })));

    if !low {
        let spd = s.prefs.speed;
        let bottom = row()
            .gap(8.0)
            .center_y()
            .child(volume_control(s, "now-vol", if inner_w >= 300.0 { 108.0 } else { 0.0 }))
            .child(
                Button::word(speed_text(spd))
                    .size(34.0)
                    .on((spd - 1.0).abs() > 0.01)
                    .go(s, "now-speed", |s, _| s.step_speed(1, true))
                    .focusable(false),
            );
        deck = deck.child(row().w_full().justify_center().pt(2.0).child(bottom));
    }

    let mut stage_col = col().w(inner_w).items_center().gap(18.0);
    if show_art {
        let art_sz = max_art.round();
        let rad = (art_sz * 0.09).round().min(34.0);
        let cover_path = if !s.active_cover.is_empty() {
            s.active_cover.clone()
        } else {
            cur.and_then(|c| s.lib.song(&c.path)).map(|it| it.cover.clone()).unwrap_or_default()
        };
        let seed = if !s.tag_album.is_empty() { &s.tag_album } else { "Nakar" }; // untranslated
        stage_col = stage_col.child(
            el()
                .size(art_sz, art_sz)
                .radius(rad)
                .shadow(10.0, 32.0, Color::BLACK.alpha(0.32))
                .child(cover_art(s, &cover_path, seed, "music", art_sz, rad, false)),
        );
    }
    stage_col = stage_col.child(deck);

    let stage = el().absolute(rim, under).size(main_w, main_h).child(if covered {
        col().size(main_w, main_h).justify_end().items_center().child(stage_col)
    } else {
        el().size(main_w, main_h).center().child(stage_col)
    });

    let aside = if !panel.is_empty() {
        let ax = if wide { win_w - aside_w - rim } else { rim };
        let aw = if wide { aside_w } else { win_w - 2.0 * rim };
        let ah = if wide { main_h } else { (main_h - deck_h_est - 18.0).max(110.0) };
        let body_h = (ah - 62.0).max(40.0);
        let inner_aw = (aw - 24.0).max(120.0);

        let body: El = if panel == "lyrics" {
            lyrics_panel(s, inner_aw, body_h)
        } else {
            let up = s.up_next();
            if up.is_empty() {
                el().size(inner_aw, body_h).center().child(quiet(
                    t,
                    say(if s.repeat == 1 {
                        "Starts over when finished"
                    } else {
                        "This is the last song"
                    }),
                ))
            } else {
                let total = up.len();
                let movable = s.pool.is_some();
                let mut list = col().w(inner_aw).gap(2.0);
                for (i, song) in up.iter().enumerate() {
                    let song_c = song.clone();
                    let path_c = song.path.clone();
                    list = list.child(track_row(
                        s,
                        format!("q-tr-{i}"),
                        inner_aw,
                        song,
                        i,
                        "queue",
                        true,
                        false,
                        false,
                        movable,
                        total,
                        false,
                        None,
                        move |s: &mut App, _| s.play_now(&path_c),
                        None,
                        |s: &mut App, from, to| s.queue_move(from, to),
                        move |s: &mut App, anchor: String| s.open_song_menu(vec![song_c.clone()], Some(i), anchor, false),
                    ));
                }
                col().key("now-queue-scroll").size(inner_aw, body_h).scroll(ScrollSpec::default()).child(list.shrink_by(0.0))
            }
        };

        let head_title = say(if panel == "lyrics" { "Lyrics" } else { "Up next" });
        let head_count = if panel == "queue" && !s.up_next().is_empty() {
            plural(s.up_next().len(), "song", "songs")
        } else {
            String::new()
        };
        let mut head = row()
            .w_full()
            .h(36.0)
            .gap(8.0)
            .center_y()
            .child(text(head_title).role("heading").font(title_font(s, 18.0)).color(t.text));
        if !head_count.is_empty() {
            head = head.child(quiet(t, head_count));
        }

        Some(
            glass(t, 26.0, if t.dark { 0.72 } else { 0.76 })
                .key("now-aside")
                .absolute(ax, under)
                .size(aw, ah)
                .padding(12.0)
                .border(1.0, t.ink(0.08))
                .child(col().w_full().h_full().gap(10.0).child(head).child(body)),
        )
    } else {
        None
    };

    el()
        .key("now-playing")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .children(backdrop)
        .child(el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).fill(veil))
        .child(stage)
        .children(aside)
}

fn lyrics_panel(s: &App, w: f32, h: f32) -> El {
    let t = &s.theme;
    if !s.lyrics.ready {
        return el().size(w, h).center().child(quiet(t, say("Loading…")));
    }
    if s.lyrics.lines.is_empty() {
        return el().size(w, h).center().child(blank_card(
            s,
            "lines",
            say("No lyrics"),
            say("If you save a matching .lrc file next to the song, lyrics will sync automatically."),
            None::<(String, fn(&mut App, &mut rune::Tx))>,
        ));
    }
    let sync = s.lyrics.sync;
    let active = if sync {
        let times: Vec<i64> = s.lyrics.lines.iter().map(|l| l.t).collect();
        blood::music_active_lyric(&times, s.pos_ms, 250)
    } else {
        None
    };
    let mut list = col().w(w).gap(if sync { 12.0 } else { 6.0 }).py(if sync { 24.0 } else { 8.0 });
    for (i, line) in s.lyrics.lines.iter().enumerate() {
        let on = active == Some(i);
        let txt = if !line.text.is_empty() {
            line.text.clone()
        } else if sync {
            "·  ·  ·".to_owned() // untranslated
        } else {
            " ".to_owned() // untranslated
        };
        let ts = line.t;
        let line_el = text(txt)
            .font(if sync { title_font(s, if on { 25.0 } else { 22.0 }) } else { font(16.0, 520.0) })
            .color(t.text)
            .opacity(if !sync { 0.92 } else if on { 1.0 } else { 0.42 })
            .wrap();
        list = list.child(if sync {
            row()
                .key(format!("lyr-{i}"))
                .role("button")
                .focusable(false)
                .w_full()
                .px(6.0)
                .py(2.0)
                .radius(10.0)
                .hover(t.ink(0.06))
                .cursor(Cursor::Pointer)
                .on_press(move |s: &mut App| s.seek_to(ts))
                .child(line_el)
        } else {
            row().w_full().px(6.0).child(line_el)
        });
    }
    col().key("now-lyr-scroll").size(w, h).scroll(ScrollSpec::default()).child(list.shrink_by(0.0))
}

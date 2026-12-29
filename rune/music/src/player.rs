//! Floating bottom Dock, full-screen Now Playing (lyrics/queue/chapters), and automatic Mini mode.
use crate::{
    App,
    model::{Card, NowPanel, TrackMenuCtx, rate_text, repeat_label, source_label},
    widgets::{bar_slider, cover_art, heart_icon, track_row},
};
use nakar_kit::{
    blood,
    parts::{Button, font, glass, icon, quiet, segments, title_font},
    words::say,
};
use rune::{Align, Color, Cursor, El, ScrollSpec, SurfaceFit, col, el, row, text};

pub fn dock_view(s: &App, win_w: f32, win_h: f32, rim: f32, bottom_offset: f32) -> Option<El> {
    let cur = s.current_track()?;
    let t = &s.theme;
    let width = win_w - 2.0 * rim;
    let wide = width >= 860.0;
    let tight = width < 560.0;
    let height: f32 = if tight { 68.0 } else { 80.0 };
    let y = win_h - height - rim - bottom_offset;
    let pos = s.state.pos_ms;
    let dur = s.state.dur_ms;
    let title = if s.state.live && !s.state.live_title.is_empty() {
        s.state.live_title.clone()
    } else {
        cur.title.clone()
    };
    let artist = if !cur.artist.is_empty() { cur.artist.clone() } else { source_label(&cur.source) };
    let cover_url = s.current_cover_url();
    let ic = if cur.kind == "radio" { "wifi" } else { "music" };
    let liked = s.is_liked(&cur.id);
    let veil = t.panel.alpha(if t.dark { 0.88 } else { 0.90 });

    let left_w = if tight {
        (width - 150.0).max(120.0)
    } else {
        (width * 0.30).min(310.0).floor()
    };

    let mut left_info = row()
        .key("dock-open")
        .role("button")
        .label(title.clone())
        .focusable(false)
        .w(left_w)
        .h(48.0)
        .gap(10.0)
        .center_y()
        .cursor(Cursor::Pointer)
        .on_press(|s: &mut App| s.now_playing = true)
        .child(cover_art(s, &cover_url, &cur.title, ic, 48.0, 12.0, false))
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(2.0)
                .child(text(title).font(font(14.0, 660.0)).color(t.text).truncate())
                .child(text(artist).font(font(12.0, 500.0)).color(t.muted).truncate()),
        );
    if !tight {
        left_info = left_info.child(
            row()
                .key("dock-like")
                .role("button")
                .label(say("Like · D"))
                .focusable(false)
                .size(34.0, 34.0)
                .radius(17.0)
                .center()
                .hover(t.ink(0.09))
                .cursor(Cursor::Pointer)
                .help(say("Like · D"))
                .on_press(|s: &mut App| s.toggle_like_current())
                .child(heart_icon(liked, 17.0, if liked { t.accent_text } else { t.muted })),
        );
    }

    let prev_btn = |sz: f32, key: &str| {
        if s.state.can_prev {
            Button::sign("prev", say("Previous · P")).size(sz).go(s, key, |s, _| s.prev_track()).focusable(false)
        } else {
            Button::sign("prev", say("Previous · P")).size(sz).go(s, key, |_, _| {}).focusable(false).opacity(0.32).cursor(Cursor::Default)
        }
    };
    let next_btn = |sz: f32, key: &str| {
        if s.state.can_next {
            Button::sign("next", say("Next · N")).size(sz).go(s, key, |s, _| s.next_track()).focusable(false)
        } else {
            Button::sign("next", say("Next · N")).size(sz).go(s, key, |_, _| {}).focusable(false).opacity(0.32).cursor(Cursor::Default)
        }
    };

    let body = if tight {
        row()
            .w_full()
            .h(height)
            .px(12.0)
            .gap(8.0)
            .center_y()
            .justify_between()
            .child(left_info)
            .child(
                row()
                    .gap(2.0)
                    .center_y()
                    .shrink_by(0.0)
                    .child(Button::sign(if s.is_playing() { "pause" } else { "play" }, say(if s.is_playing() { "Pause" } else { "Play" })).filled().size(38.0).go(s, "dock-toggle", |s, _| s.toggle_play()).focusable(false))
                    .child(next_btn(34.0, "dock-next-t"))
                    .child(Button::sign("up", say("Expand")).size(34.0).go(s, "dock-up", |s, _| s.now_playing = true).focusable(false)),
            )
    } else {
        let right_w = if width >= 1060.0 { 236.0 } else { 146.0 };
        let center_w = (width - left_w - right_w - 64.0).clamp(180.0, 460.0);
        let seek_w = (center_w - 92.0).max(80.0);

        let mut ctrls = row().gap(4.0).center_y();
        if wide {
            ctrls = ctrls.child(Button::sign("shuffle", say("Shuffle · S")).size(32.0).on(s.state.shuffle).go(s, "dock-shuf", |s, _| s.toggle_shuffle()).focusable(false));
        }
        ctrls = ctrls
            .child(prev_btn(34.0, "dock-prev"))
            .child(Button::sign(if s.is_playing() { "pause" } else { "play" }, say(if s.is_playing() { "Pause · Space" } else { "Play · Space" })).filled().size(40.0).go(s, "dock-toggle", |s, _| s.toggle_play()).focusable(false))
            .child(next_btn(34.0, "dock-next"));
        if wide {
            ctrls = ctrls.child(Button::sign("repeat", repeat_label(&s.state.repeat)).size(32.0).on(s.state.repeat != "off").go(s, "dock-rep", |s, _| s.cycle_repeat()).focusable(false));
        }

        let seek_val = if dur > 0 { (pos as f32 / dur as f32).clamp(0.0, 1.0) } else if s.state.live { 1.0 } else { 0.0 };
        let dur_ms = dur;
        let seek_row = row()
            .w(center_w)
            .gap(8.0)
            .center_y()
            .child(row().w(38.0).justify_end().child(quiet(t, if s.state.live { say("LIVE") } else { blood::music_clock(pos) })))
            .child(bar_slider(s, "dock-seek", say("Seek"), seek_val, seek_w, 5.0, s.state.seekable && dur > 0, false, move |s, v| {
                s.seek((v as f64 * dur_ms as f64) as i64);
            }))
            .child(row().w(38.0).child(quiet(t, if dur > 0 { blood::music_clock(dur) } else { String::new() })));

        let center = col().w(center_w).center().gap(0.0).child(ctrls).child(seek_row);

        let muted = s.state.audio.muted || s.state.audio.volume <= 0.01;
        let mut right = row().w(right_w).justify_end().gap(4.0).center_y()
            .child(Button::sign(if muted { "mute" } else { "speaker" }, say("Mute · M")).size(34.0).go(s, "dock-mute", |s, _| s.toggle_mute()).focusable(false));
        if width >= 1060.0 {
            let vol = if s.state.audio.muted { 0.0 } else { s.state.audio.volume as f32 };
            right = right.child(bar_slider(s, "dock-vol", say("Volume"), vol, 84.0, 5.0, true, true, |s, v| s.set_volume(v as f64)));
        }
        right = right
            .child(Button::sign("lines", say("Lyrics")).size(34.0).go(s, "dock-lyrics", |s, _| { s.now_panel = NowPanel::Lyrics; s.now_playing = true; }).focusable(false))
            .child(Button::sign("playlist", say("Play queue")).size(34.0).go(s, "dock-queue", |s, _| { s.now_panel = NowPanel::Queue; s.now_playing = true; }).focusable(false))
            .child(Button::sign("full", say("Expand")).size(34.0).go(s, "dock-full", |s, _| s.now_playing = true).focusable(false));

        row()
            .w_full()
            .h(height)
            .px(12.0)
            .gap(12.0)
            .center_y()
            .justify_between()
            .child(left_info)
            .child(center)
            .child(right)
    };

    Some(
        el()
            .key("music-dock")
            .absolute(rim, y)
            .size(width, height)
            .child(glass(t, 24.0, if t.dark { 0.88 } else { 0.90 }).size(width, height).fill(veil).border(1.0, t.ink(if t.dark { 0.1 } else { 0.08 })).child(body)),
    )
}

pub fn now_playing_view(s: &App, win_w: f32, win_h: f32, rim: f32, under: f32) -> El {
    let t = &s.theme;
    let cur = s.current_track();
    let wide = win_w >= 880.0;
    let low = win_h < 540.0;
    let has_chapters = cur.is_some_and(|c| !c.chapters.is_empty());
    let panel = s.now_panel;
    let covered = !wide && panel != NowPanel::None;

    let backdrop = s.ambient_pixels.as_ref().map(|px| {
        el().key("now-tide").pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).pixels_fit(px, SurfaceFit::Stretch)
    });
    let veil_color = if t.dark { Color::BLACK.alpha(0.44) } else { Color::WHITE.alpha(0.50) };

    let aside_w = if wide && panel != NowPanel::None {
        (win_w * 0.45).min(540.0).round()
    } else {
        0.0
    };
    let main_w = if wide && panel != NowPanel::None {
        (win_w - aside_w - 3.0 * rim).max(200.0)
    } else {
        (win_w - 2.0 * rim).max(200.0)
    };
    let main_h = (win_h - under - rim).max(160.0);
    let inner_w = main_w.min(460.0);

    let pos = s.state.pos_ms;
    let dur = s.state.dur_ms;
    let title = match cur {
        Some(_) if s.state.live && !s.state.live_title.is_empty() => s.state.live_title.clone(),
        Some(c) => c.title.clone(),
        None => say("Nothing playing"),
    };
    let liked = cur.is_some_and(|c| s.is_liked(&c.id));

    let mut meta_links = row().w_full().gap(6.0).center_y();
    if let Some(c) = cur {
        let artist_lbl = if !c.artist.is_empty() { c.artist.clone() } else { source_label(&c.source) };
        let can_artist = !c.artist.is_empty() && c.kind != "radio";
        let ac = Card { id: c.artist_id.clone(), source: c.source.clone(), title: c.artist.clone(), kind: "artist".into(), ..Default::default() };
        let artist_el = text(artist_lbl).font(font(15.0, 520.0)).color(t.muted).truncate().shrink();
        meta_links = meta_links.child(if can_artist {
            el().role("button").label(c.artist.clone()).focusable(false).cursor(Cursor::Pointer)
                .on_press(move |s: &mut App| s.open_collection("artist", ac.clone()))
                .child(artist_el)
        } else {
            artist_el
        });
        if !c.album.is_empty() && c.kind != "radio" {
            let can_album = !c.album_id.is_empty();
            let alc = Card { id: c.album_id.clone(), source: c.source.clone(), title: c.album.clone(), kind: "album".into(), ..Default::default() };
            let alb_el = text(format!("·  {}", c.album)).font(font(15.0, 520.0)).color(t.muted).truncate().shrink(); // untranslated
            meta_links = meta_links.child(if can_album {
                el().role("button").label(c.album.clone()).focusable(false).cursor(Cursor::Pointer)
                    .on_press(move |s: &mut App| s.open_collection("album", alc.clone()))
                    .child(alb_el)
            } else {
                alb_el
            });
        }
    }

    let like_btn = row()
        .key("now-like")
        .role("button")
        .label(say("Like · D"))
        .focusable(false)
        .size(42.0, 42.0)
        .radius(21.0)
        .center()
        .hover(t.ink(0.1))
        .opacity(if cur.is_some() { 1.0 } else { 0.35 })
        .cursor(if cur.is_some() { Cursor::Pointer } else { Cursor::Default })
        .help(say("Like · D"))
        .on_press(|s: &mut App| s.toggle_like_current())
        .child(heart_icon(liked, 20.0, if liked { t.accent_text } else { t.text }));

    let seek_val = if dur > 0 { (pos as f32 / dur as f32).clamp(0.0, 1.0) } else if s.state.live { 1.0 } else { 0.0 };
    let dur_ms = dur;
    let seek = bar_slider(s, "now-seek", say("Seek"), seek_val, inner_w, 8.0, s.state.seekable && dur > 0, false, move |s, v| {
        s.seek((v as f64 * dur_ms as f64) as i64);
    });
    let clocks = row()
        .w(inner_w)
        .h(20.0)
        .justify_between()
        .child(quiet(t, if s.state.live { say("Live") } else { blood::music_clock(pos) }))
        .child(quiet(t, if dur > 0 { format!("−{}", blood::music_clock((dur - pos).max(0))) } else { String::new() }));

    let play_sz = if low { 54.0 } else { 64.0 };
    let t_gap = if win_w < 360.0 { 6.0 } else { 12.0 };
    let transport = row()
        .gap(t_gap)
        .center_y()
        .child(Button::sign("shuffle", say("Shuffle · S")).size(40.0).on(s.state.shuffle).go(s, "now-shuf", |s, _| s.toggle_shuffle()).focusable(false))
        .child(if s.state.can_prev {
            Button::sign("prev", say("Previous · P")).size(44.0).go(s, "now-prev", |s, _| s.prev_track()).focusable(false)
        } else {
            Button::sign("prev", say("Previous · P")).size(44.0).go(s, "now-prev", |_, _| {}).focusable(false).opacity(0.32).cursor(Cursor::Default)
        })
        .child(Button::sign(if s.is_playing() { "pause" } else { "play" }, say(if s.is_playing() { "Pause · Space" } else { "Play · Space" })).filled().size(play_sz).go(s, "now-play", |s, _| s.toggle_play()).focusable(false))
        .child(if s.state.can_next {
            Button::sign("next", say("Next · N")).size(44.0).go(s, "now-next", |s, _| s.next_track()).focusable(false)
        } else {
            Button::sign("next", say("Next · N")).size(44.0).go(s, "now-next", |_, _| {}).focusable(false).opacity(0.32).cursor(Cursor::Default)
        })
        .child(Button::sign("repeat", repeat_label(&s.state.repeat)).size(40.0).on(s.state.repeat != "off").go(s, "now-rep", |s, _| s.cycle_repeat()).focusable(false));

    let deck_h_est: f32 = if low { 188.0 } else { 244.0 };
    let max_art = (inner_w - 24.0).min(main_h - deck_h_est - 24.0).min(380.0);
    let show_art = !covered && max_art >= 110.0;

    let mut deck = col()
        .w(inner_w)
        .gap(if low { 6.0 } else { 10.0 })
        .child(
            row().w_full().gap(8.0).center_y()
                .child(
                    col().grow(1.0).min_w(0.0).gap(3.0)
                        .child(text(title).font(title_font(s, if low || covered { 20.0 } else { 26.0 })).color(t.text).truncate())
                        .child(meta_links),
                )
                .child(like_btn),
        )
        .child(col().w_full().gap(2.0).child(seek).child(clocks))
        .child(row().w_full().justify_center().child(transport));

    if !low {
        let muted = s.state.audio.muted || s.state.audio.volume <= 0.01;
        let vol = if s.state.audio.muted { 0.0 } else { s.state.audio.volume as f32 };
        let r_now = s.state.audio.rate;
        let eq_on = s.state.audio.eq_enabled || s.state.audio.crossfade_ms > 0;
        let mut bottom_row = row().gap(8.0).center_y()
            .child(Button::sign(if muted { "mute" } else { "speaker" }, say("Mute · M")).size(36.0).go(s, "now-mute", |s, _| s.toggle_mute()).focusable(false));
        if inner_w >= 300.0 {
            bottom_row = bottom_row.child(bar_slider(s, "now-vol", say("Volume"), vol, 96.0, 5.0, true, true, |s, v| s.set_volume(v as f64)));
        }
        bottom_row = bottom_row
            .child(
                Button::word(rate_text(r_now))
                    .size(36.0)
                    .on((r_now - 1.0).abs() > 0.02)
                    .go(s, "now-rate", move |s, _| {
                        let next = if r_now >= 1.99 { 0.75 } else { blood::music_step_rate(r_now, 0.25) };
                        s.set_rate(next);
                    })
                    .focusable(false),
            )
            .child(Button::sign("sliders", say("Sound & equalizer")).size(36.0).on(eq_on).go(s, "now-eq", |s, _| s.open_audio_dialog()).focusable(false));
        if !wide {
            let panel_open = panel != NowPanel::None;
            bottom_row = bottom_row.child(
                Button::sign(if panel_open { "close" } else { "lines" }, if panel_open { say("Hide panel") } else { say("Show lyrics & queue") })
                    .size(36.0)
                    .on(panel_open)
                    .go(s, "now-panel-toggle", move |s, _| {
                        s.now_panel = if panel_open { NowPanel::None } else { NowPanel::Lyrics };
                    })
                    .focusable(false),
            );
        }
        deck = deck.child(row().w_full().justify_center().pt(4.0).child(bottom_row));
    }

    let mut stage_col = col().w(inner_w).center().gap(16.0);
    if show_art {
        let art_sz = max_art.round();
        let rad = (art_sz * 0.08).round().min(32.0);
        let cover_url = s.current_cover_url();
        let seed = cur.map_or("", |c| c.title.as_str());
        let ic = match cur.map(|c| c.kind.as_str()) {
            Some("radio") => "wifi",
            Some("episode") => "mic",
            _ => "music",
        };
        stage_col = stage_col.child(
            el().size(art_sz, art_sz).radius(rad).shadow(10.0, 32.0, Color::BLACK.alpha(0.32))
                .child(cover_art(s, &cover_url, seed, ic, art_sz, rad, false)),
        );
    }
    stage_col = stage_col.child(deck);

    let stage = el()
        .absolute(rim, under)
        .size(main_w, main_h)
        .child(if covered {
            col().size(main_w, main_h).justify_end().items_center().child(stage_col)
        } else {
            el().size(main_w, main_h).center().child(stage_col)
        });

    let aside = if panel != NowPanel::None {
        let ax = if wide { win_w - aside_w - rim } else { rim };
        let aw = if wide { aside_w } else { win_w - 2.0 * rim };
        let ah = if wide { main_h } else { (main_h - deck_h_est - 24.0).max(120.0) };
        let mut tabs = vec![
            ("lyrics".to_owned(), say("Lyrics")), // untranslated
            ("queue".to_owned(), say("Queue")), // untranslated
        ];
        if has_chapters {
            tabs.push(("chapters".to_owned(), say("Chapters"))); // untranslated
        }
        let mut head = row()
            .w_full()
            .h(40.0)
            .center_y()
            .justify_between()
            .child(segments(s, "now-tabs", panel.id(), tabs, |s, id| s.now_panel = NowPanel::from_id(id)));
        if panel == NowPanel::Queue && !s.queue.items.is_empty() {
            head = head.child(
                row().gap(4.0)
                    .child(Button::sign("plus", say("Save queue as playlist")).size(32.0).go(s, "q-save", |s, _| s.open_save_queue_dialog()).focusable(false))
                    .child(Button::sign("trash", say("Clear queue")).size(32.0).danger().go(s, "q-clear", |s, _| s.queue_clear()).focusable(false)),
            );
        }

        let body_h = (ah - 64.0).max(40.0);
        let body: El = match panel {
            NowPanel::Lyrics => lyrics_panel(s, aw - 24.0, body_h, win_w >= 1200.0),
            NowPanel::Queue => {
                if s.queue.items.is_empty() {
                    el().size(aw - 24.0, body_h).center().child(quiet(t, say("Queue is empty")))
                } else {
                    let mut list = col().w_full().gap(2.0);
                    let total = s.queue.items.len();
                    for (i, tr) in s.queue.items.iter().enumerate() {
                        list = list.child(track_row(
                            s,
                            format!("q-tr-{i}"),
                            aw - 24.0,
                            tr,
                            i,
                            true,
                            true,
                            true,
                            total,
                            TrackMenuCtx { queue_index: Some(i), playlist_id: None, playlist_index: None },
                            move |s| s.play_queue_index(i),
                            |s, from, to| s.queue_move(from, to),
                        ));
                    }
                    col().key("now-queue-scroll").size(aw - 24.0, body_h).scroll(ScrollSpec::default()).child(list.w(aw - 24.0).shrink_by(0.0))
                }
            }
            NowPanel::Chapters => {
                let chaps = cur.map_or(&[][..], |c| c.chapters.as_slice());
                let starts: Vec<i64> = chaps.iter().map(|c| c.start_ms).collect();
                let active_i = blood::music_active_chapter(&starts, pos);
                let mut list = col().w_full().gap(4.0);
                for (i, ch) in chaps.iter().enumerate() {
                    let is_act = active_i == Some(i);
                    let st_ms = ch.start_ms;
                    list = list.child(
                        row()
                            .key(format!("chap-{i}"))
                            .role("button")
                            .label(ch.title.clone())
                            .focusable(false)
                            .w_full()
                            .h(48.0)
                            .px(12.0)
                            .gap(10.0)
                            .center_y()
                            .radius(12.0)
                            .fill(if is_act { t.accent.alpha(0.16) } else { Color::TRANSPARENT })
                            .hover(t.ink(0.06))
                            .cursor(Cursor::Pointer)
                            .on_press(move |s: &mut App| s.seek(st_ms))
                            .child(row().w(58.0).child(text(blood::music_clock(st_ms)).font(font(12.0, 520.0)).color(if is_act { t.accent_text } else { t.muted })))
                            .child(text(ch.title.clone()).font(font(14.0, if is_act { 660.0 } else { 500.0 })).color(if is_act { t.accent_text } else { t.text }).grow(1.0).truncate()),
                    );
                }
                col().key("now-chap-scroll").size(aw - 24.0, body_h).scroll(ScrollSpec::default()).child(list.w(aw - 24.0).shrink_by(0.0))
            }
            NowPanel::None => el(),
        };

        Some(
            el()
                .key("now-aside")
                .absolute(ax, under)
                .size(aw, ah)
                .padding(12.0)
                .radius(26.0)
                .fill(t.glass())
                .border(1.0, t.ink(0.07))
                .child(col().size(aw - 24.0, ah - 24.0).gap(10.0).child(head).child(body)),
        )
    } else {
        None
    };

    el()
        .key("now-playing")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .children(backdrop)
        .child(el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).fill(veil_color))
        .child(stage)
        .children(aside)
}

fn lyrics_panel(s: &App, w: f32, h: f32, large: bool) -> El {
    let t = &s.theme;
    if s.lyrics.lines.is_empty() {
        let heading = if s.lyrics_loading {
            say("Looking up lyrics…")
        } else if s.lyrics.instrumental {
            say("Instrumental track")
        } else {
            say("No lyrics for this song")
        };
        let mut c = col()
            .size(w, h)
            .center()
            .gap(10.0)
            .px(16.0)
            .child(icon(if s.lyrics.instrumental { "music" } else { "lines" }, 32.0, t.muted))
            .child(text(heading).font(font(15.0, 620.0)).color(t.text).align(Align::Center));
        if !s.lyrics_loading && !s.lyrics.instrumental {
            let has_q = !s.queue.items.is_empty();
            c = c.child(
                text(if has_q {
                    say("While it plays, you can view and reorder what comes next in the queue.")
                } else {
                    say("If the song has embedded lyrics or is on LRCLIB, they will appear here.")
                })
                .font(font(13.0, 500.0))
                .color(t.muted)
                .align(Align::Center)
                .max_w(320.0)
                .wrap(),
            );
            if has_q {
                c = c.child(
                    Button::word(say("View queue"))
                        .size(36.0)
                        .go(s, "lyr-to-queue", |s, _| s.now_panel = NowPanel::Queue)
                        .focusable(false),
                );
            }
        }
        return c;
    }

    let times: Vec<i64> = s.lyrics.lines.iter().map(|l| l.t).collect();
    let active = if s.lyrics.synced {
        blood::music_active_lyric(&times, s.state.pos_ms, 180)
    } else {
        None
    };
    let mut list = col().w_full().gap(if large { 14.0 } else { 10.0 }).py(20.0);
    for (i, line) in s.lyrics.lines.iter().enumerate() {
        let is_cur = s.lyrics.synced && active == Some(i);
        let is_past = s.lyrics.synced && active.is_some_and(|a| i < a);
        let sz = if is_cur { if large { 22.0 } else { 20.0 } } else if large { 18.0 } else { 16.0 };
        let ink = if is_cur {
            t.text
        } else if is_past {
            t.text.alpha(0.42)
        } else {
            t.text.alpha(0.68)
        };
        let ts = line.t;
        let mut r = row()
            .key(format!("lyr-{i}"))
            .w_full()
            .px(10.0)
            .py(5.0)
            .radius(12.0)
            .child(text(line.text.clone()).font(font(sz, if is_cur { 700.0 } else { 500.0 })).color(ink).wrap().grow(1.0));
        if s.lyrics.synced {
            r = r.hover(t.ink(0.08)).cursor(Cursor::Pointer).on_press(move |s: &mut App| s.seek(ts));
        }
        list = list.child(r);
    }
    col().key("now-lyr-scroll").size(w, h).scroll(ScrollSpec::default()).child(list.w(w).shrink_by(0.0))
}

pub fn mini_view(s: &App, win_w: f32, win_h: f32, rim: f32, under: f32) -> El {
    let t = &s.theme;
    let cur = s.current_track();
    let horizontal = win_w > win_h * 1.35;
    let pos = s.state.pos_ms;
    let dur = s.state.dur_ms;
    let title = cur.map_or_else(|| say("Nothing playing"), |c| c.title.clone());
    let artist = cur.map_or_else(
        || if horizontal { say("Pick a song to start") } else { String::new() },
        |c| if !c.artist.is_empty() { c.artist.clone() } else { source_label(&c.source) },
    );
    let cover_url = s.current_cover_url();
    let seed = cur.map_or("", |c| c.title.as_str());
    let ic = if cur.is_some_and(|c| c.kind == "radio") { "wifi" } else { "music" };
    let liked = cur.is_some_and(|c| s.is_liked(&c.id));
    let seek_val = if dur > 0 { (pos as f32 / dur as f32).clamp(0.0, 1.0) } else if s.state.live { 1.0 } else { 0.0 };
    let veil_color = if t.dark { Color::BLACK.alpha(0.42) } else { Color::WHITE.alpha(0.48) };
    let backdrop = s.ambient_pixels.as_ref().map(|px| {
        el().key("mini-tide").pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).pixels_fit(px, SurfaceFit::Stretch)
    });

    let avail_w = (win_w - 2.0 * rim).max(160.0);
    let avail_h = (win_h - under - rim).max(100.0);

    let prev_b = |sz: f32, k: &str| {
        if s.state.can_prev {
            Button::sign("prev", say("Previous")).size(sz).go(s, k, |s, _| s.prev_track()).focusable(false)
        } else {
            Button::sign("prev", say("Previous")).size(sz).go(s, k, |_, _| {}).focusable(false).opacity(0.32).cursor(Cursor::Default)
        }
    };
    let next_b = |sz: f32, k: &str| {
        if s.state.can_next {
            Button::sign("next", say("Next")).size(sz).go(s, k, |s, _| s.next_track()).focusable(false)
        } else {
            Button::sign("next", say("Next")).size(sz).go(s, k, |_, _| {}).focusable(false).opacity(0.32).cursor(Cursor::Default)
        }
    };

    let body = if horizontal {
        let side = (avail_h - 8.0).clamp(72.0, 168.0).round();
        let right_w = (avail_w - side - 16.0).max(100.0);
        let dur_ms = dur;
        let clock_txt = if s.state.live {
            say("Live")
        } else if dur > 0 {
            format!("{} / {}", blood::music_clock(pos), blood::music_clock(dur))
        } else {
            blood::music_clock(pos)
        };
        row()
            .absolute(rim, under)
            .size(avail_w, avail_h)
            .gap(16.0)
            .center_y()
            .child(cover_art(s, &cover_url, seed, ic, side, 18.0, false))
            .child(
                col()
                    .w(right_w)
                    .gap(8.0)
                    .child(
                        row().w_full().gap(8.0).center_y()
                            .child(
                                col().grow(1.0).min_w(0.0).gap(2.0)
                                    .child(text(title).font(title_font(s, 19.0)).color(t.text).truncate())
                                    .child(text(artist).font(font(13.0, 500.0)).color(t.muted).truncate()),
                            )
                            .child(
                                row().key("mini-like").role("button").label(say("Like")).focusable(false).size(36.0, 36.0).radius(18.0).center()
                                    .hover(t.ink(0.1)).opacity(if cur.is_some() { 1.0 } else { 0.35 })
                                    .cursor(if cur.is_some() { Cursor::Pointer } else { Cursor::Default })
                                    .on_press(|s: &mut App| s.toggle_like_current())
                                    .child(heart_icon(liked, 18.0, if liked { t.accent_text } else { t.muted })),
                            ),
                    )
                    .child(bar_slider(s, "mini-seek-h", say("Seek"), seek_val, right_w, 6.0, s.state.seekable && dur > 0, false, move |s, v| {
                        s.seek((v as f64 * dur_ms as f64) as i64);
                    }))
                    .child(
                        row().gap(8.0).center_y()
                            .child(prev_b(36.0, "mini-prev-h"))
                            .child(Button::sign(if s.is_playing() { "pause" } else { "play" }, say(if s.is_playing() { "Pause" } else { "Play" })).filled().size(42.0).go(s, "mini-play-h", |s, _| s.toggle_play()).focusable(false))
                            .child(next_b(36.0, "mini-next-h"))
                            .child(el().w(6.0))
                            .child(quiet(t, clock_txt)),
                    ),
            )
    } else {
        let side = (avail_w - 16.0).min(win_h - under - 220.0).clamp(96.0, 240.0).round();
        let dur_ms = dur;
        col()
            .absolute(rim, under)
            .w(avail_w)
            .items_center()
            .gap(12.0)
            .child(cover_art(s, &cover_url, seed, ic, side, 22.0, false))
            .child(
                col().w_full().gap(2.0).items_center()
                    .child(text(title).font(title_font(s, 19.0)).color(t.text).align(Align::Center).truncate())
                    .child(text(artist).font(font(13.0, 500.0)).color(t.muted).align(Align::Center).truncate()),
            )
            .child(bar_slider(s, "mini-seek-v", say("Seek"), seek_val, avail_w, 6.0, s.state.seekable && dur > 0, false, move |s, v| {
                s.seek((v as f64 * dur_ms as f64) as i64);
            }))
            .child(
                row().w_full().justify_between()
                    .child(quiet(t, if s.state.live { say("Live") } else { blood::music_clock(pos) }))
                    .child(quiet(t, if dur > 0 { blood::music_clock(dur) } else { String::new() })),
            )
            .child(
                row().gap(8.0).center_y()
                    .child(prev_b(38.0, "mini-prev-v"))
                    .child(Button::sign(if s.is_playing() { "pause" } else { "play" }, say(if s.is_playing() { "Pause" } else { "Play" })).filled().size(52.0).go(s, "mini-play-v", |s, _| s.toggle_play()).focusable(false))
                    .child(next_b(38.0, "mini-next-v")),
            )
    };

    el()
        .key("music-mini")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .children(backdrop)
        .child(el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).fill(veil_color))
        .child(body)
}

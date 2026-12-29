//! Music pages: Home (Start), Library, Radios, Podcasts, Search, and Collection Detail.
use crate::{
    App,
    model::{Card, LibSection, NowPanel, SearchFilter, TrackMenuCtx, country_name, dedupe_artists, plural, source_label},
    widgets::{blank_card, card_grid, cover_art, notice_banner, section_head, track_row},
};
use nakar_kit::{
    blood,
    parts::{Button, boxed, font, icon, input, quiet, segments, title_font},
    words::{fill, say},
};
use rune::{
    Color, Cursor, El, Key, KeyEvent, TextEdit, Tx, col, edit_access, el, row, text,
};

fn gold(dark: bool) -> Color {
    if dark { Color::srgb_u8(240, 192, 92) } else { Color::srgb_u8(184, 122, 16) }
}

pub fn start_view(s: &App, room: f32) -> El {
    let t = &s.theme;
    let mut page = col().key("page-start").w_full().gap(24.0);
    let failures: Vec<_> = s.sources.iter().filter(|src| !src.ok).collect();

    if s.offline || !failures.is_empty() {
        let title = if s.offline { say("No internet connection") } else { say("Some sources aren't responding") };
        let body = if s.offline {
            say("You can keep listening to your device's music and saved playlists.")
        } else {
            failures.iter().map(|f| format!("{}: {}", f.name, f.detail)).collect::<Vec<_>>().join(" · ") // untranslated
        };
        let act_label = if s.offline { say("Go to device music") } else { say("Retry") };
        let tint = if s.offline { gold(t.dark) } else { t.accent_text };
        let offline = s.offline;
        page = page.child(notice_banner(
            s,
            "start-notice",
            if s.offline { "wifiOff" } else { "info" },
            tint,
            title,
            body,
            Some((act_label, move |s: &mut App, _: &mut Tx| {
                if offline {
                    s.go(crate::model::Page::Library);
                    s.set_lib_section(LibSection::Local);
                } else {
                    s.load_home();
                }
            })),
        ));
    }

    // Continue listening / Now playing hero card
    if let Some(cur) = s.current_track() {
        let hero_wide = room >= 880.0;
        let hero_h: f32 = if hero_wide { 188.0 } else { 164.0 };
        let art_sz = hero_h - 36.0;
        let ic = if cur.kind == "radio" { "wifi" } else { "music" };
        let cover_url = s.current_cover_url();
        let meta = [cur.artist.as_str(), cur.album.as_str()]
            .into_iter()
            .filter(|x| !x.is_empty())
            .collect::<Vec<_>>()
            .join(" · "); // untranslated
        let pos = s.state.pos_ms;
        let dur = s.state.dur_ms;

        let hero_actions = row()
            .gap(8.0)
            .child(
                row()
                    .key("hero-play")
                    .role("button")
                    .label(if s.is_playing() { say("Pause") } else { say("Resume") })
                    .focusable(false)
                    .h(38.0)
                    .px(16.0)
                    .gap(6.0)
                    .center()
                    .radius(19.0)
                    .fill(t.accent)
                    .hover_brightness(1.06)
                    .cursor(Cursor::Pointer)
                    .on_press(|s: &mut App| s.toggle_play())
                    .child(icon(if s.is_playing() { "pause" } else { "play" }, 16.0, t.on_accent))
                    .child(text(if s.is_playing() { say("Pause") } else { say("Resume") }).font(font(13.0, 620.0)).color(t.on_accent)),
            )
            .child(
                row()
                    .key("hero-full")
                    .role("button")
                    .label(say("Expand"))
                    .focusable(false)
                    .h(38.0)
                    .px(16.0)
                    .gap(6.0)
                    .center()
                    .radius(19.0)
                    .fill(t.ink(0.08))
                    .hover(t.ink(0.12))
                    .cursor(Cursor::Pointer)
                    .on_press(|s: &mut App| s.now_playing = true)
                    .child(icon("full", 16.0, t.text))
                    .child(text(say("Expand")).font(font(13.0, 620.0)).color(t.text)),
            );
        let mut info = col()
            .grow(1.0)
            .min_w(0.0)
            .gap(8.0)
            .child(
                text(if s.is_playing() { say("Now playing") } else { say("Continue listening") })
                    .font(font(12.0, 650.0))
                    .color(t.accent_text),
            )
            .child(
                col()
                    .w_full()
                    .gap(2.0)
                    .child(text(cur.title.clone()).font(title_font(s, 22.0)).color(t.text).truncate())
                    .child(text(meta).font(font(14.0, 500.0)).color(t.muted).truncate()),
            );
        if dur > 0 {
            let pct = (pos as f32 / dur as f32).clamp(0.0, 1.0);
            info = info.child(
                row()
                    .w_full()
                    .max_w(320.0)
                    .h(5.0)
                    .radius(2.5)
                    .fill(t.ink(0.14))
                    .clip_rounded(2.5)
                    .child(el().h(5.0).grow(pct).flex_basis(0.0).radius(2.5).fill(t.accent))
                    .child(el().h(5.0).grow(1.0 - pct).flex_basis(0.0)),
            );
        }
        info = info.child(hero_actions);

        let mut hero = row()
            .key("home-hero")
            .w_full()
            .min_h(hero_h)
            .padding(18.0)
            .gap(20.0)
            .center_y()
            .radius(26.0)
            .fill(t.glass())
            .border(1.0, t.ink(0.07))
            .cursor(Cursor::Pointer)
            .on_press(|s: &mut App| s.now_playing = true)
            .child(cover_art(s, &cover_url, &cur.title, ic, art_sz, 18.0, false))
            .child(info);

        if hero_wide {
            let ci = s.state.current_index.unwrap_or(0);
            let has_ci = s.state.current_index.is_some();
            let up_next: Vec<(usize, &_)> = if has_ci && ci + 1 < s.queue.items.len() {
                s.queue.items[ci + 1..].iter().take(3).enumerate().map(|(k, tr)| (ci + 1 + k, tr)).collect()
            } else {
                Vec::new()
            };
            let side_w = (room * 0.34).min(340.0).floor();
            let mut side = col().w(side_w).shrink_by(0.0).gap(6.0).child(
                text(if !up_next.is_empty() { say("Up next in queue") } else { say("With this song") })
                    .font(font(12.0, 640.0))
                    .color(t.muted),
            );
            if !up_next.is_empty() {
                for (qi, tr) in up_next {
                    side = side.child(
                        row()
                            .key(format!("hero-next-{qi}"))
                            .role("button")
                            .label(tr.title.clone())
                            .focusable(false)
                            .w_full()
                            .h(38.0)
                            .px(6.0)
                            .gap(10.0)
                            .center_y()
                            .radius(10.0)
                            .hover(t.ink(0.06))
                            .cursor(Cursor::Pointer)
                            .on_press(move |s: &mut App| s.play_queue_index(qi))
                            .child(cover_art(s, &tr.cover, &tr.title, "music", 28.0, 7.0, false))
                            .child(
                                col()
                                    .grow(1.0)
                                    .min_w(0.0)
                                    .child(text(tr.title.clone()).font(font(13.0, 560.0)).color(t.text).truncate())
                                    .child(text(tr.artist.clone()).font(font(11.0, 500.0)).color(t.muted).truncate()),
                            ),
                    );
                }
            } else {
                let seed_tr = cur.clone();
                let actions = [
                    ("radio", "wifi", say("Start similar radio"), say("Build an automatic queue from this song")),
                    ("lyrics", "lines", say("View lyrics"), say("Follow the song line by line")),
                    ("sound", "sliders", say("Sound & equalizer"), say("Adjust bands, crossfade, and audio output")),
                ];
                for (id, ic, title, sub) in actions {
                    let seed_c = seed_tr.clone();
                    side = side.child(
                        row()
                            .key(format!("hero-q-{id}"))
                            .role("button")
                            .label(title.clone())
                            .focusable(false)
                            .w_full()
                            .h(38.0)
                            .px(6.0)
                            .gap(10.0)
                            .center_y()
                            .radius(10.0)
                            .hover(t.ink(0.06))
                            .cursor(Cursor::Pointer)
                            .on_press(move |s: &mut App| match id {
                                "radio" => s.play_radio_seed(seed_c.clone()),
                                "lyrics" => {
                                    s.now_panel = NowPanel::Lyrics;
                                    s.now_playing = true;
                                }
                                _ => s.open_audio_dialog(),
                            })
                            .child(el().size(28.0, 28.0).radius(8.0).fill(t.ink(0.08)).center().child(icon(ic, 15.0, t.accent_text)))
                            .child(
                                col()
                                    .grow(1.0)
                                    .min_w(0.0)
                                    .child(text(title).font(font(13.0, 560.0)).color(t.text).truncate())
                                    .child(text(sub).font(font(11.0, 500.0)).color(t.muted).truncate()),
                            ),
                    );
                }
            }
            hero = hero.child(side);
        }
        page = page.child(hero);
    }

    // Daily mixes
    if !s.home.mixes.is_empty() {
        page = page.child(
            col().w_full().gap(12.0)
                .child(section_head(s, say("Daily mixes"), say("Made on your device"), vec![]))
                .child(card_grid(
                    s,
                    "home-mixes",
                    room,
                    196.0,
                    &s.home.mixes,
                    |s, item| s.open_collection("playlist", item),
                    |s, item| s.play_collection("playlist", item),
                )),
        );
    }

    // Podcasts in progress
    if !s.home.continue_podcasts.is_empty() {
        let mut list = col().w_full().padding(8.0).gap(2.0).radius(24.0).fill(t.glass()).border(1.0, t.ink(0.07));
        for (i, tr) in s.home.continue_podcasts.iter().take(5).enumerate() {
            let tr_play = tr.clone();
            let src_name = if !tr.album.is_empty() { tr.album.clone() } else { tr.title.clone() };
            let src_id = if !tr.podcast_id.is_empty() { tr.podcast_id.clone() } else { tr.id.clone() };
            list = list.child(track_row(
                s,
                format!("home-pod-{i}"),
                room - 16.0,
                tr,
                i,
                true,
                false,
                false,
                0,
                TrackMenuCtx::default(),
                move |s| s.play_track(tr_play.clone(), src_name.clone(), src_id.clone()),
                |_, _, _| {},
            ));
        }
        page = page.child(
            col().w_full().gap(12.0)
                .child(section_head(s, say("Continue your podcasts"), String::new(), vec![]))
                .child(list),
        );
    }

    // New podcast episodes
    if !s.home.new_episodes.is_empty() {
        let mut list = col().w_full().padding(8.0).gap(2.0).radius(24.0).fill(t.glass()).border(1.0, t.ink(0.07));
        for (i, tr) in s.home.new_episodes.iter().take(6).enumerate() {
            let tr_play = tr.clone();
            let src_name = if !tr.album.is_empty() { tr.album.clone() } else { tr.title.clone() };
            let src_id = if !tr.podcast_id.is_empty() { tr.podcast_id.clone() } else { tr.id.clone() };
            list = list.child(track_row(
                s,
                format!("home-newep-{i}"),
                room - 16.0,
                tr,
                i,
                true,
                false,
                false,
                0,
                TrackMenuCtx::default(),
                move |s| s.play_track(tr_play.clone(), src_name.clone(), src_id.clone()),
                |_, _, _| {},
            ));
        }
        page = page.child(
            col().w_full().gap(12.0)
                .child(section_head(s, say("New episodes"), String::new(), vec![]))
                .child(list),
        );
    }

    // Radios (with placeholder slabs while fetching popular stations)
    if !s.home.radios.is_empty() || s.home_searching {
        let browse = Button::word(say("Browse"))
            .size(32.0)
            .go(s, "home-radios-browse", |s, _| s.go(crate::model::Page::Radios))
            .focusable(false);
        let body = if !s.home.radios.is_empty() {
            let cards: Vec<Card> = s.home.radios.iter().take(8).map(Card::from_track).collect();
            card_grid(
                s,
                "home-radios",
                room,
                176.0,
                &cards,
                |s, item| s.play_track(item.to_track(), item.title.clone(), item.id.clone()),
                |s, item| s.play_track(item.to_track(), item.title.clone(), item.id.clone()),
            )
        } else {
            let (_cols, card_w, card_h) = blood::music_grid(room, 176.0, 2, 12.0);
            let mut g = row().w_full().flex_wrap().gap(12.0);
            for i in 0..8 {
                g = g.child(el().key(format!("radio-ph-{i}")).size(card_w, card_h).radius(20.0).fill(t.glass()).border(1.0, t.ink(0.06)));
            }
            g
        };
        page = page.child(
            col().w_full().gap(12.0)
                .child(section_head(s, say("Radio"), String::new(), vec![browse]))
                .child(body),
        );
    }

    // Recently added
    if !s.home.recently_added.is_empty() {
        let all_tracks = s.home.recently_added.clone();
        let play_all = Button::word(say("Play all"))
            .size(32.0)
            .go(s, "home-added-all", move |s, _| s.play_list(all_tracks.clone(), 0, say("Recently added"), "home:added".into(), None))
            .focusable(false);
        let mut list = col().w_full().padding(8.0).gap(2.0).radius(24.0).fill(t.glass()).border(1.0, t.ink(0.07));
        for (i, tr) in s.home.recently_added.iter().take(6).enumerate() {
            let all_c = s.home.recently_added.clone();
            list = list.child(track_row(
                s,
                format!("home-added-{i}"),
                room - 16.0,
                tr,
                i,
                true,
                false,
                false,
                0,
                TrackMenuCtx::default(),
                move |s| s.play_list(all_c.clone(), i, say("Recently added"), "home:added".into(), None),
                |_, _, _| {},
            ));
        }
        page = page.child(
            col().w_full().gap(12.0)
                .child(section_head(s, say("Recently added"), String::new(), vec![play_all]))
                .child(list),
        );
    }

    // Your artists (deduped followed + local)
    let artists = dedupe_artists(&s.home.followed_artists, &s.home.local_artists, 8);
    if !artists.is_empty() {
        let view_all = Button::word(say("View all"))
            .size(32.0)
            .go(s, "home-artists-all", |s, _| {
                s.go(crate::model::Page::Library);
                s.set_lib_section(LibSection::Artists);
            })
            .focusable(false);
        page = page.child(
            col().w_full().gap(12.0)
                .child(section_head(s, say("Your artists"), String::new(), vec![view_all]))
                .child(card_grid(
                    s,
                    "home-artists",
                    room,
                    164.0,
                    &artists,
                    |s, item| s.open_collection("artist", item),
                    |s, item| s.play_collection("artist", item),
                )),
        );
    }

    // Haven't played in a while
    if !s.home.forgotten.is_empty() {
        let all_tracks = s.home.forgotten.clone();
        let play_all = Button::word(say("Play all"))
            .size(32.0)
            .go(s, "home-forg-all", move |s, _| s.play_list(all_tracks.clone(), 0, say("Haven't played in a while"), "home:forgotten".into(), None))
            .focusable(false);
        let mut list = col().w_full().padding(8.0).gap(2.0).radius(24.0).fill(t.glass()).border(1.0, t.ink(0.07));
        for (i, tr) in s.home.forgotten.iter().take(6).enumerate() {
            let all_c = s.home.forgotten.clone();
            list = list.child(track_row(
                s,
                format!("home-forg-{i}"),
                room - 16.0,
                tr,
                i,
                true,
                true,
                false,
                0,
                TrackMenuCtx::default(),
                move |s| s.play_list(all_c.clone(), i, say("Haven't played in a while"), "home:forgotten".into(), None),
                |_, _, _| {},
            ));
        }
        page = page.child(
            col().w_full().gap(12.0)
                .child(section_head(s, say("Haven't played in a while"), String::new(), vec![play_all]))
                .child(list),
        );
    }

    // Empty state
    let empty = s.home_loaded
        && !s.home_searching
        && s.current_track().is_none()
        && s.home.mixes.is_empty()
        && s.home.continue_podcasts.is_empty()
        && s.home.new_episodes.is_empty()
        && s.home.radios.is_empty()
        && s.home.forgotten.is_empty()
        && s.home.recent.is_empty()
        && s.home.recently_added.is_empty()
        && artists.is_empty();
    if empty {
        page = page.child(blank_card(
            s,
            "music",
            say("Your music starts here"),
            say("Search songs online, tune in to radio, add a podcast, or open files from your device."),
            Some((say("Open audio file"), |s: &mut App, tx: &mut Tx| s.choose_files(tx))),
        ));
    }
    page
}

pub fn library_view(s: &App, room: f32) -> El {
    let t = &s.theme;
    let sec = s.lib_section;
    let mut page = col().key("page-library").w_full().gap(18.0);

    // Sub-tabs row (wraps smoothly)
    let mut tabs = row().w_full().flex_wrap().gap(8.0);
    for st in LibSection::ALL {
        let on = sec == st;
        tabs = tabs.child(
            Button::word(st.label())
                .size(36.0)
                .on(on)
                .go(s, format!("lib-tab-{}", st.id()), move |s, _| s.set_lib_section(st))
                .focusable(false),
        );
    }
    page = page.child(tabs);

    let count_str = if sec == LibSection::Playlists {
        plural(s.playlists.len(), "playlist", "playlists")
    } else if s.lib_total > 0 {
        plural(s.lib_total, "item", "items")
    } else {
        String::new()
    };

    let mut action_btns = Vec::new();
    if sec == LibSection::Playlists {
        action_btns.push(
            Button::word(say("New playlist")).filled().size(34.0)
                .go(s, "lib-new-pl", |s, _| s.open_create_playlist(vec![]))
                .focusable(false),
        );
        action_btns.push(
            Button::word(say("Import")).size(34.0)
                .go(s, "lib-import-pl", |s, tx| s.choose_import_playlist(tx))
                .focusable(false),
        );
    } else if sec == LibSection::Local {
        action_btns.push(
            Button::word(say("Rescan")).size(34.0)
                .go(s, "lib-rescan", |s, _| s.rescan_local())
                .focusable(false),
        );
    }
    if sec.is_track_list() && !s.lib_tracks.is_empty() {
        let tracks = s.lib_tracks.clone();
        let src_id = format!("lib:{}", sec.id());
        action_btns.push(
            Button::word(say("Play all")).filled().size(34.0)
                .go(s, "lib-play-all", move |s, _| s.play_list(tracks.clone(), 0, say("Library"), src_id.clone(), None))
                .focusable(false),
        );
    }

    let stacked = sec.has_filter() && room < 680.0;
    let title_grp = row()
        .gap(10.0)
        .center_y()
        .child(text(sec.label()).role("heading").font(title_font(s, 18.0)).color(t.text))
        .children((!count_str.is_empty()).then(|| quiet(t, count_str)));

    let filter_box = sec.has_filter().then(|| {
        boxed(
            t,
            "search",
            input(t, "lib-filter", s.kit.typed.get("lib-filter").unwrap_or(&s.nothing), &say("Filter…"), false)
                .on_edit(edit_access(|s: &mut App| {
                    s.lib_filter_dirty();
                    s.kit.typed.entry("lib-filter").or_insert_with(|| TextEdit::new(""))
                }))
                .on_submit(|s: &mut App, tx: &mut Tx| {
                    s.load_lib_section(false);
                    tx.blur();
                })
                .on_input_key(|s: &mut App, e: &KeyEvent, tx: &mut Tx| {
                    if e.key == Key::Escape {
                        s.kit.typed.remove("lib-filter");
                        s.load_lib_section(false);
                        tx.blur();
                        return true;
                    }
                    false
                }),
        )
    });

    if stacked {
        let mut head = col().w_full().gap(10.0);
        head = head.child(row().w_full().center_y().gap(8.0).child(title_grp).child(el().grow(1.0)).children(action_btns));
        if let Some(fb) = filter_box {
            head = head.child(fb);
        }
        page = page.child(head);
    } else {
        let mut head = row().w_full().min_h(44.0).gap(10.0).center_y().child(title_grp).child(el().grow(1.0));
        if let Some(fb) = filter_box {
            head = head.child(row().w(240.0).shrink_by(0.0).child(fb));
        }
        head = head.children(action_btns);
        page = page.child(head);
    }

    match sec {
        LibSection::Playlists if !s.playlists.is_empty() => {
            page = page.child(card_grid(
                s,
                "lib-playlists",
                room,
                186.0,
                &s.playlists,
                |s, item| s.open_collection("playlist", item),
                |s, item| s.play_collection("playlist", item),
            ));
        }
        LibSection::Albums if !s.lib_albums.is_empty() => {
            page = page.child(card_grid(
                s,
                "lib-albums",
                room,
                186.0,
                &s.lib_albums,
                |s, item| s.open_collection("album", item),
                |s, item| s.play_collection("album", item),
            ));
        }
        LibSection::Artists if !s.lib_artists.is_empty() => {
            page = page.child(card_grid(
                s,
                "lib-artists",
                room,
                164.0,
                &s.lib_artists,
                |s, item| s.open_collection("artist", item),
                |s, item| s.play_collection("artist", item),
            ));
        }
        _ if sec.is_track_list() && !s.lib_tracks.is_empty() => {
            let mut list = col().w_full().padding(8.0).gap(2.0).radius(24.0).fill(t.glass()).border(1.0, t.ink(0.07));
            for (i, tr) in s.lib_tracks.iter().enumerate() {
                let all_c = s.lib_tracks.clone();
                let src_id = format!("lib:{}", sec.id());
                list = list.child(track_row(
                    s,
                    format!("lib-tr-{i}"),
                    room - 16.0,
                    tr,
                    i,
                    true,
                    sec != LibSection::Local,
                    false,
                    0,
                    TrackMenuCtx::default(),
                    move |s| s.play_list(all_c.clone(), i, say("Library"), src_id.clone(), None),
                    |_, _, _| {},
                ));
            }
            page = page.child(list);
            if s.lib_tracks.len() < s.lib_total {
                let lbl = if s.lib_loading {
                    say("Loading…")
                } else {
                    fill("Load more (%1 of %2)", &[&s.lib_tracks.len().to_string(), &s.lib_total.to_string()])
                };
                let btn = Button::word(lbl).size(38.0);
                let btn = if s.lib_loading {
                    btn.go(s, "lib-more", |_, _| {}).focusable(false).opacity(0.5)
                } else {
                    btn.go(s, "lib-more", |s, _| s.load_lib_section(true)).focusable(false)
                };
                page = page.child(row().w_full().justify_center().child(btn));
            }
        }
        _ if !s.lib_loading => {
            let (ic, title, body, act) = match sec {
                LibSection::Playlists => (
                    "playlist",
                    say("No playlists yet"),
                    say("Create a playlist mixing local songs, online tracks, radio, or podcasts, or import an M3U or CSV file."),
                    Some((say("Create new playlist"), true)),
                ),
                LibSection::Likes => ("music", say("No liked songs yet"), say("Music you play or save will appear here."), None),
                LibSection::Local => (
                    "music",
                    say("No music found in your folder"),
                    say("Music you play or save will appear here."),
                    Some((say("Open audio file"), false)),
                ),
                _ => ("music", say("Nothing here yet"), say("Music you play or save will appear here."), None),
            };
            if let Some((lbl, is_pl)) = act {
                page = page.child(blank_card(
                    s,
                    ic,
                    title,
                    body,
                    Some((lbl, move |s: &mut App, tx: &mut Tx| {
                        if is_pl { s.open_create_playlist(vec![]); } else { s.choose_files(tx); }
                    })),
                ));
            } else {
                page = page.child(blank_card(s, ic, title, body, None::<(String, fn(&mut App, &mut Tx))>));
            }
        }
        _ => {}
    }
    page
}

pub fn radios_view(s: &App, room: f32) -> El {
    let t = &s.theme;
    let mut page = col().key("page-radios").w_full().gap(18.0);

    let search_input = boxed(
        t,
        "search",
        input(t, "radio-q", s.kit.typed.get("radio-q").unwrap_or(&s.nothing), &say("Search stations by name…"), false)
            .on_edit(edit_access(|s: &mut App| s.kit.typed.entry("radio-q").or_insert_with(|| TextEdit::new(""))))
            .on_submit(|s: &mut App, tx: &mut Tx| {
                s.load_radios();
                tx.blur();
            }),
    );

    let mut filter_col = col()
        .w_full()
        .padding(14.0)
        .gap(10.0)
        .radius(22.0)
        .fill(t.glass())
        .border(1.0, t.ink(0.07))
        .child(
            row()
                .w_full()
                .gap(8.0)
                .center_y()
                .child(row().grow(1.0).min_w(0.0).child(search_input))
                .child(
                    Button::word(say("Search"))
                        .filled()
                        .size(38.0)
                        .go(s, "radio-search-btn", |s, _| s.load_radios())
                        .focusable(false),
                )
                .child(
                    Button::sign("refresh", say("Clear filters"))
                        .size(38.0)
                        .go(s, "radio-clear-btn", |s, _| s.clear_radio_filters())
                        .focusable(false),
                ),
        );

    if !s.radio_facets.tags.is_empty() {
        let mut tag_row = row().gap(6.0).pr(8.0);
        for (i, tag) in s.radio_facets.tags.iter().take(18).enumerate() {
            let name = tag.name.clone();
            let on = s.radio_tag == name;
            tag_row = tag_row.child(
                Button::word(name.clone())
                    .size(34.0)
                    .on(on)
                    .go(s, format!("radio-tag-{i}"), move |s, _| {
                        s.radio_tag = if s.radio_tag == name { String::new() } else { name.clone() };
                        s.load_radios();
                    })
                    .focusable(false),
            );
        }
        filter_col = filter_col.child(row().w_full().h(38.0).scroll_x().center_y().child(tag_row));
    }

    if !s.radio_facets.countries.is_empty() {
        let mut c_row = row().gap(6.0).pr(8.0);
        for (i, c) in s.radio_facets.countries.iter().take(18).enumerate() {
            let val = if !c.code.is_empty() { c.code.clone() } else { c.name.clone() };
            let lbl = country_name(&c.code, &c.name);
            let on = s.radio_country == val;
            c_row = c_row.child(
                Button::word(lbl)
                    .size(34.0)
                    .on(on)
                    .go(s, format!("radio-country-{i}"), move |s, _| {
                        s.radio_country = if s.radio_country == val { String::new() } else { val.clone() };
                        s.load_radios();
                    })
                    .focusable(false),
            );
        }
        filter_col = filter_col.child(row().w_full().h(38.0).scroll_x().center_y().child(c_row));
    }

    page = page.child(filter_col);

    let count = if s.radio_loading {
        say("Loading…")
    } else {
        plural(s.radio_stations.len(), "station", "stations")
    };
    page = page.child(section_head(s, say("Stations"), count, vec![]));

    if !s.radio_stations.is_empty() {
        let cards: Vec<Card> = s.radio_stations.iter().map(Card::from_track).collect();
        page = page.child(card_grid(
            s,
            "radio-grid",
            room,
            186.0,
            &cards,
            |s, item| s.play_track(item.to_track(), item.title.clone(), item.id.clone()),
            |s, item| s.play_track(item.to_track(), item.title.clone(), item.id.clone()),
        ));
    } else if !s.radio_loading {
        page = page.child(blank_card(
            s,
            "wifi",
            if s.offline { say("Offline: can't stream radio") } else { say("No stations found") },
            if s.offline { say("Live radio requires an internet connection.") } else { say("Try another name, country, or genre.") },
            None::<(String, fn(&mut App, &mut Tx))>,
        ));
    }
    page
}

pub fn podcasts_view(s: &App, room: f32) -> El {
    let t = &s.theme;
    let mut page = col().key("page-podcasts").w_full().gap(18.0);
    let q_text = s.typed("podcast-q").trim().to_owned();
    let is_url = q_text.starts_with("http://") || q_text.starts_with("https://");

    page = page.child(
        row()
            .w_full()
            .padding(14.0)
            .gap(8.0)
            .center_y()
            .radius(22.0)
            .fill(t.glass())
            .border(1.0, t.ink(0.07))
            .child(
                row().grow(1.0).min_w(0.0).child(boxed(
                    t,
                    if is_url { "globe" } else { "search" },
                    input(t, "podcast-q", s.kit.typed.get("podcast-q").unwrap_or(&s.nothing), &say("Search podcasts or paste an RSS URL (https://…)…"), false)
                        .on_edit(edit_access(|s: &mut App| s.kit.typed.entry("podcast-q").or_insert_with(|| TextEdit::new(""))))
                        .on_submit(|s: &mut App, tx: &mut Tx| {
                            s.submit_podcast_bar();
                            tx.blur();
                        }),
                )),
            )
            .child(
                Button::word(if is_url { say("Subscribe") } else { say("Search") })
                    .filled()
                    .size(38.0)
                    .go(s, "pod-go", |s, _| s.submit_podcast_bar())
                    .focusable(false),
            ),
    );

    if !s.podcast_results.is_empty() {
        let clr = Button::word(say("Clear"))
            .size(30.0)
            .go(s, "pod-clear", |s, _| s.podcast_results.clear())
            .focusable(false);
        page = page.child(
            col().w_full().gap(12.0)
                .child(section_head(s, say("Results"), String::new(), vec![clr]))
                .child(card_grid(
                    s,
                    "pod-results",
                    room,
                    186.0,
                    &s.podcast_results,
                    |s, item| s.open_collection("podcast", item),
                    |s, item| s.open_collection("podcast", item),
                )),
        );
    }

    if !s.podcasts.is_empty() {
        let ref_btn = Button::word(say("Refresh"))
            .size(32.0)
            .go(s, "pod-refresh", |s, _| s.refresh_podcasts())
            .focusable(false);
        page = page.child(
            col().w_full().gap(12.0)
                .child(section_head(s, say("Your podcasts"), String::new(), vec![ref_btn]))
                .child(card_grid(
                    s,
                    "pod-subs",
                    room,
                    186.0,
                    &s.podcasts,
                    |s, item| s.open_collection("podcast", item),
                    |s, item| s.open_collection("podcast", item),
                )),
        );
    }

    if !s.home.new_episodes.is_empty() {
        let mut list = col().w_full().padding(8.0).gap(2.0).radius(24.0).fill(t.glass()).border(1.0, t.ink(0.07));
        for (i, tr) in s.home.new_episodes.iter().enumerate() {
            let tr_play = tr.clone();
            let src_name = if !tr.album.is_empty() { tr.album.clone() } else { tr.title.clone() };
            let src_id = if !tr.podcast_id.is_empty() { tr.podcast_id.clone() } else { tr.id.clone() };
            list = list.child(track_row(
                s,
                format!("pod-ep-{i}"),
                room - 16.0,
                tr,
                i,
                true,
                false,
                false,
                0,
                TrackMenuCtx::default(),
                move |s| s.play_track(tr_play.clone(), src_name.clone(), src_id.clone()),
                |_, _, _| {},
            ));
        }
        page = page.child(
            col().w_full().gap(12.0)
                .child(section_head(s, say("Latest episodes"), String::new(), vec![]))
                .child(list),
        );
    }

    if s.podcasts.is_empty() && s.podcast_results.is_empty() && s.home.new_episodes.is_empty() && !s.podcast_loading {
        page = page.child(blank_card(
            s,
            "mic",
            say("No subscribed podcasts yet"),
            say("Search for a show above or paste an RSS URL to get new episodes and keep your place."),
            None::<(String, fn(&mut App, &mut Tx))>,
        ));
    }
    page
}

pub fn search_view(s: &App, room: f32) -> El {
    let t = &s.theme;
    let mut page = col().key("page-search").w_full().gap(18.0);
    let opts: Vec<(String, String)> = SearchFilter::ALL.iter().map(|f| (f.id().to_owned(), f.label())).collect();
    let mut filter_row = row()
        .w_full()
        .flex_wrap()
        .gap(10.0)
        .center_y()
        .child(segments(s, "search-filter", s.search_filter.id(), opts, |s, id| {
            s.set_search_filter(SearchFilter::from_id(id));
        }));
    if s.search_loading {
        filter_row = filter_row.child(quiet(t, say("Searching…")));
    }
    page = page.child(filter_row);

    if !s.search_errors.is_empty() {
        let body = s
            .search_errors
            .iter()
            .map(|e| format!("{}: {}", source_label(&e.source), e.error)) // untranslated
            .collect::<Vec<_>>()
            .join(" · "); // untranslated
        page = page.child(notice_banner(
            s,
            "search-errs",
            "info",
            gold(t.dark),
            say("Some sources couldn't respond"),
            body,
            None::<(String, fn(&mut App, &mut Tx))>,
        ));
    }

    let q_now = s.typed("query").trim().to_owned();
    let has_any = !s.search_songs.is_empty()
        || !s.search_artists.is_empty()
        || !s.search_albums.is_empty()
        || !s.search_playlists.is_empty()
        || !s.search_podcasts.is_empty()
        || !s.search_radios.is_empty();

    if !s.search_songs.is_empty() {
        let mut list = col().w_full().padding(8.0).gap(2.0).radius(24.0).fill(t.glass()).border(1.0, t.ink(0.07));
        for (i, tr) in s.search_songs.iter().enumerate() {
            let all_c = s.search_songs.clone();
            let title_lbl = fill("Search: %1", &[&q_now]);
            let src_id = format!("search:{q_now}");
            list = list.child(track_row(
                s,
                format!("srch-song-{i}"),
                room - 16.0,
                tr,
                i,
                true,
                true,
                false,
                0,
                TrackMenuCtx::default(),
                move |s| s.play_list(all_c.clone(), i, title_lbl.clone(), src_id.clone(), None),
                |_, _, _| {},
            ));
        }
        page = page.child(
            col().w_full().gap(12.0)
                .child(section_head(s, say("Songs"), format!("{}", s.search_songs.len()), vec![]))
                .child(list),
        );
    }

    if !s.search_artists.is_empty() {
        page = page.child(
            col().w_full().gap(12.0)
                .child(section_head(s, say("Artists"), String::new(), vec![]))
                .child(card_grid(s, "srch-artists", room, 164.0, &s.search_artists, |s, i| s.open_collection("artist", i), |s, i| s.play_collection("artist", i))),
        );
    }
    if !s.search_albums.is_empty() {
        page = page.child(
            col().w_full().gap(12.0)
                .child(section_head(s, say("Albums"), String::new(), vec![]))
                .child(card_grid(s, "srch-albums", room, 186.0, &s.search_albums, |s, i| s.open_collection("album", i), |s, i| s.play_collection("album", i))),
        );
    }
    if !s.search_playlists.is_empty() {
        page = page.child(
            col().w_full().gap(12.0)
                .child(section_head(s, say("Playlists"), String::new(), vec![]))
                .child(card_grid(s, "srch-playlists", room, 186.0, &s.search_playlists, |s, i| s.open_collection("playlist", i), |s, i| s.play_collection("playlist", i))),
        );
    }
    if !s.search_podcasts.is_empty() {
        page = page.child(
            col().w_full().gap(12.0)
                .child(section_head(s, say("Podcasts"), String::new(), vec![]))
                .child(card_grid(s, "srch-podcasts", room, 186.0, &s.search_podcasts, |s, i| s.open_collection("podcast", i), |s, i| s.play_collection("podcast", i))),
        );
    }
    if !s.search_radios.is_empty() {
        let cards: Vec<Card> = s.search_radios.iter().map(Card::from_track).collect();
        page = page.child(
            col().w_full().gap(12.0)
                .child(section_head(s, say("Radio"), String::new(), vec![]))
                .child(card_grid(
                    s,
                    "srch-radios",
                    room,
                    186.0,
                    &cards,
                    |s, item| s.play_track(item.to_track(), item.title.clone(), item.id.clone()),
                    |s, item| s.play_track(item.to_track(), item.title.clone(), item.id.clone()),
                )),
        );
    }

    if !s.search_loading && !has_any {
        page = page.child(blank_card(
            s,
            "search",
            fill("No results for “%1”", &[&q_now]),
            if s.offline {
                say("You're offline: searched only your device's music.")
            } else {
                say("Try different words or check the filters above.")
            },
            None::<(String, fn(&mut App, &mut Tx))>,
        ));
    }
    page
}

pub fn detail_view(s: &App, room: f32) -> El {
    let Some(d) = s.detail.as_ref() else { return col() };
    let t = &s.theme;
    let is_artist = d.kind == "artist";
    let is_podcast = d.kind == "podcast";
    let is_owned = d.owned;
    let narrow = room < 560.0;
    let cover_sz = if narrow { 96.0 } else { 136.0 };
    let ic = if is_artist { "person" } else if is_podcast { "mic" } else { "playlist" };
    let kind_lbl = if is_artist {
        say("Artist")
    } else if is_podcast {
        say("Podcast")
    } else if d.kind == "album" {
        say("Album")
    } else if d.kind == "mix" {
        say("Daily mix")
    } else {
        say("Playlist")
    };

    let count_lbl = if !d.tracks.is_empty() {
        plural(d.tracks.len(), if is_podcast { "episode" } else { "song" }, if is_podcast { "episodes" } else { "songs" })
    } else {
        String::new()
    };
    let sub_line = if is_owned {
        count_lbl
    } else {
        [d.subtitle.as_str(), count_lbl.as_str()]
            .into_iter()
            .filter(|x| !x.is_empty())
            .collect::<Vec<_>>()
            .join(" · ") // untranslated
    };

    let tracks_play = d.tracks.clone();
    let det_title = d.title.clone();
    let det_id = d.id.clone();
    let play_btn = if !d.tracks.is_empty() {
        Button::word(say("Play")).filled().size(38.0)
            .go(s, "det-play", move |s, _| s.play_list(tracks_play.clone(), 0, det_title.clone(), det_id.clone(), Some(false)))
            .focusable(false)
    } else {
        Button::word(say("Play")).filled().size(38.0)
            .go(s, "det-play", |_, _| {})
            .focusable(false)
            .opacity(0.42)
            .cursor(Cursor::Default)
    };

    let mut btns = row().w_full().flex_wrap().gap(8.0).child(play_btn);
    if d.tracks.len() > 1 && !is_podcast {
        let tracks_sh = d.tracks.clone();
        let det_title2 = d.title.clone();
        let det_id2 = d.id.clone();
        btns = btns.child(
            Button::word(say("Shuffle")).size(38.0)
                .go(s, "det-shuffle", move |s, _| s.play_list(tracks_sh.clone(), 0, det_title2.clone(), det_id2.clone(), Some(true)))
                .focusable(false),
        );
    }
    if is_artist {
        let card = Card {
            id: d.id.clone(),
            kind: "artist".into(),
            source: d.source.clone(),
            title: d.title.clone(),
            subtitle: d.subtitle.clone(),
            cover: d.cover.clone(),
            uri: d.uri.clone(),
            followed: d.followed,
            ..Default::default()
        };
        btns = btns.child(
            Button::word(if d.followed { say("Following") } else { say("Follow") })
                .size(38.0)
                .on(d.followed)
                .go(s, "det-follow", move |s, _| s.toggle_follow("artist", card.clone()))
                .focusable(false),
        );
    }
    if is_podcast {
        let pid = d.id.clone();
        let uri = d.uri.clone();
        let followed = d.followed;
        btns = btns.child(
            Button::word(if followed { say("Subscribed") } else { say("Subscribe") })
                .size(38.0)
                .on(followed)
                .go(s, "det-sub", move |s, _| {
                    if followed { s.unsubscribe_podcast(&pid); } else { s.subscribe_podcast(&uri); }
                })
                .focusable(false),
        );
    }
    if is_owned {
        let undo_btn = if d.can_undo {
            Button::word(say("Undo")).size(38.0).go(s, "det-undo", |s, _| s.undo_detail_playlist()).focusable(false)
        } else {
            Button::word(say("Undo")).size(38.0).go(s, "det-undo", |_, _| {}).focusable(false).opacity(0.36).cursor(Cursor::Default)
        };
        btns = btns.child(undo_btn).child(
            Button::sign("more", say("Playlist options"))
                .size(38.0)
                .go(s, "det-more", |s, _| s.open_playlist_menu("det-more".into()))
                .focusable(false),
        );
    }

    let mut head_info = col()
        .grow(1.0)
        .min_w(0.0)
        .gap(8.0)
        .child(text(kind_lbl).font(font(12.0, 640.0)).color(t.accent_text))
        .child(text(d.title.clone()).role("heading").font(title_font(s, if narrow { 20.0 } else { 26.0 })).color(t.text).wrap());
    if !sub_line.is_empty() {
        head_info = head_info.child(text(sub_line).font(font(14.0, 500.0)).color(t.muted).truncate());
    }
    if !d.description.trim().is_empty() {
        head_info = head_info.child(text(d.description.trim().to_owned()).font(font(13.0, 500.0)).color(t.muted).wrap());
    }
    head_info = head_info.child(btns);

    let header = row()
        .key("det-head")
        .w_full()
        .padding(18.0)
        .gap(20.0)
        .center_y()
        .radius(26.0)
        .fill(t.glass())
        .border(1.0, t.ink(0.07))
        .child(cover_art(s, &d.cover, &d.title, ic, cover_sz, 18.0, is_artist))
        .child(head_info);

    let mut page = col().key("page-detail").w_full().gap(22.0).child(header);

    if !d.tracks.is_empty() {
        let heading = if is_podcast { say("Episodes") } else if is_artist { say("Popular") } else { say("Songs") };
        let mut list = col().w_full().padding(8.0).gap(2.0).radius(24.0).fill(t.glass()).border(1.0, t.ink(0.07));
        let pl_id_owner = d.id.clone();
        let total = d.tracks.len();
        for (i, tr) in d.tracks.iter().enumerate() {
            let all_c = d.tracks.clone();
            let det_title = d.title.clone();
            let det_id = d.id.clone();
            let pl_id_mv = pl_id_owner.clone();
            let ctx = if is_owned {
                TrackMenuCtx { playlist_id: Some(pl_id_owner.clone()), playlist_index: Some(i), queue_index: None }
            } else {
                TrackMenuCtx::default()
            };
            list = list.child(track_row(
                s,
                format!("det-tr-{i}"),
                room - 16.0,
                tr,
                i,
                d.kind != "album",
                is_owned,
                is_owned,
                total,
                ctx,
                move |s| s.play_list(all_c.clone(), i, det_title.clone(), det_id.clone(), None),
                move |s, from, to| s.move_in_playlist(&pl_id_mv, from, to),
            ));
        }
        page = page.child(
            col().w_full().gap(12.0)
                .child(section_head(s, heading, format!("{total}"), vec![]))
                .child(list),
        );
    }

    if !d.albums.is_empty() {
        page = page.child(
            col().w_full().gap(12.0)
                .child(section_head(s, say("Albums"), String::new(), vec![]))
                .child(card_grid(s, "det-albums", room, 186.0, &d.albums, |s, i| s.open_collection("album", i), |s, i| s.play_collection("album", i))),
        );
    }

    if !s.detail_loading && d.tracks.is_empty() && d.albums.is_empty() {
        page = page.child(blank_card(
            s,
            "music",
            say("This collection is empty"),
            if is_owned { say("Drag files here or add songs from any menu.") } else { String::new() },
            None::<(String, fn(&mut App, &mut Tx))>,
        ));
    }
    page
}

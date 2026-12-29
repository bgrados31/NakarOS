//! Library pages for Player: Listen (Hero + shelves), Songs, Albums/Artists/Playlists grids,
//! Collection Detail, and instant Search results.
use crate::{
    App,
    model::{Song, Thing, ThingKind, plural, span_text},
    widgets::{blank_card, cover_art, cover_grid, cover_mosaic, section_head, shelf, track_row},
};
use nakar_kit::{
    blood,
    parts::{Button, font, quiet, title_font},
    words::{fill, say},
};
use rune::{Cursor, El, ScrollSpec, Tx, col, el, row, text};

pub fn listen_view(s: &App, avail_w: f32, win_h: f32, rim: f32, under: f32, bottom_pad: f32) -> El {
    let t = &s.theme;
    let slim = avail_w < 640.0;
    let cell = if avail_w < 600.0 {
        136.0
    } else if win_h < 720.0 || avail_w < 1000.0 {
        148.0
    } else {
        172.0
    };

    let hero_h = if slim {
        132.0
    } else if win_h < 720.0 {
        204.0
    } else {
        228.0
    };
    let art_sz = hero_h - 32.0;

    let cur_song = s.cur_song();
    let recent0 = s.lib.recent_things.first();
    let now_cover = cur_song
        .map(|_| s.active_cover.as_str())
        .filter(|c| !c.is_empty())
        .or_else(|| cur_song.and_then(|c| s.lib.song(&c.path)).map(|it| it.cover.as_str()))
        .or_else(|| recent0.map(|r| r.cover.as_str()))
        .unwrap_or("");
    let now_seed = cur_song
        .map(|c| {
            if !s.tag_album.is_empty() {
                s.tag_album.as_str()
            } else {
                c.title.as_str()
            }
        })
        .or_else(|| recent0.map(|r| r.title.as_str()))
        .unwrap_or("Nakar"); // untranslated

    let show_mosaic = cur_song.is_none() && recent0.is_none() && s.lib.new_albums.len() >= 4;
    let art: El = if show_mosaic {
        cover_mosaic(s, &s.lib.new_albums[..4], art_sz)
    } else {
        cover_art(s, now_cover, now_seed, "music", art_sz, 20.0, false)
    };

    let eyebrow = if cur_song.is_some() {
        say(if s.playing { "Now playing" } else { "Continue listening" })
    } else if recent0.is_some() {
        say("Recently played")
    } else {
        say("Your music")
    };
    let headline = if cur_song.is_some() {
        s.shown_title()
    } else if let Some(r) = recent0 {
        r.title.clone()
    } else {
        plural(s.lib.items.len(), "song", "songs")
    };
    let subtitle = if let Some(c) = cur_song {
        let mut parts = Vec::new();
        let artist = if !s.tag_artist.is_empty() { &s.tag_artist } else { &c.artist };
        let album = if !s.tag_album.is_empty() { &s.tag_album } else { &c.album };
        if !artist.is_empty() { parts.push(artist.as_str()); }
        if !album.is_empty() { parts.push(album.as_str()); }
        parts.join("  ·  ") // untranslated
    } else if let Some(r) = recent0 {
        r.text.clone()
    } else {
        span_text(&s.lib.items)
    };

    let primary_lbl = if cur_song.is_some() {
        if s.playing {
            nakar_kit::words::said("Pause", "noun") // untranslated
        } else {
            say("Resume")
        }
    } else {
        say("Listen")
    };
    let primary_ic = if cur_song.is_some() && s.playing { "pause" } else { "play" };

    let mut hero_btns = row().gap(8.0).center_y().child(
        Button { sign: primary_ic, ..Button::word(primary_lbl) }
            .filled()
            .size(if slim { 38.0 } else { 42.0 })
            .go(s, "hero-play", |s, _| {
                if s.cur_song().is_some() {
                    s.toggle_play();
                } else if let Some(r) = s.lib.recent_things.first().cloned() {
                    s.play_thing(&r, None);
                } else {
                    s.mix_all();
                }
            })
            .focusable(false),
    );
    let mix_btn = if avail_w < 460.0 {
        Button::sign("shuffle", say("Shuffle all"))
            .size(if slim { 38.0 } else { 42.0 })
            .go(s, "hero-mix", |s, _| s.mix_all())
            .focusable(false)
    } else {
        Button { sign: "shuffle", ..Button::word(say("Shuffle all")) }
            .size(if slim { 38.0 } else { 42.0 })
            .go(s, "hero-mix", |s, _| s.mix_all())
            .focusable(false)
    };
    hero_btns = hero_btns.child(mix_btn);

    let mut info = col().grow(1.0).min_w(0.0).gap(4.0).justify_center();
    if !slim {
        info = info.child(text(eyebrow).font(font(13.0, 640.0)).color(t.accent_text).truncate());
    }
    info = info
        .child(
            text(headline)
                .role("heading")
                .font(title_font(s, if slim { 20.0 } else { 30.0 }))
                .color(t.text)
                .wrap()
                .max_lines(if slim { 1 } else { 2 }),
        )
        .children((!subtitle.is_empty()).then(|| {
            text(subtitle)
                .font(font(if slim { 13.0 } else { 15.0 }, 500.0))
                .color(t.muted)
                .truncate()
        }))
        .child(el().h(if slim { 4.0 } else { 10.0 }))
        .child(hero_btns);

    let mut hero = row()
        .key("listen-hero")
        .w_full()
        .h(hero_h)
        .padding(16.0)
        .gap(if slim { 14.0 } else { 24.0 })
        .center_y()
        .radius(26.0)
        .fill(t.glass())
        .border(1.0, t.ink(0.07))
        .child(art)
        .child(info);

    // Wide hero right-side column: next 3 songs or first 3 tracks of the last session.
    if avail_w >= 860.0 {
        let side_songs: Vec<Song> = if cur_song.is_some() {
            s.up_next()
                .into_iter()
                .take(3)
                .map(|it| s.lib.song(&it.path).cloned().unwrap_or(it))
                .collect()
        } else if let Some(r) = recent0 && r.items.len() > 1 {
            r.items.iter().take(3).cloned().collect()
        } else {
            Vec::new()
        };
        if !side_songs.is_empty() {
            let side_w = (avail_w * 0.38).min(460.0).round();
            let side_lbl = say(if cur_song.is_some() { "Up next" } else { "Tracks" });
            let mut side = col()
                .w(side_w)
                .h(hero_h - 32.0)
                .gap(2.0)
                .justify_center()
                .shrink_by(0.0)
                .child(
                    row()
                        .h(24.0)
                        .px(10.0)
                        .center_y()
                        .child(text(side_lbl).font(font(13.0, 640.0)).color(t.muted)),
                );
            let row_h = if hero_h < 216.0 { 48.0 } else { 54.0 };
            let thumb_sz = if hero_h < 216.0 { 36.0 } else { 40.0 };
            for (i, song) in side_songs.iter().enumerate() {
                let path = song.path.clone();
                let r_opt = recent0.cloned();
                side = side.child(
                    row()
                        .key(format!("hero-next-{i}"))
                        .role("button")
                        .label(song.display_title())
                        .focusable(false)
                        .w_full()
                        .h(row_h)
                        .px(10.0)
                        .gap(10.0)
                        .center_y()
                        .radius(14.0)
                        .hover(t.ink(0.06))
                        .cursor(Cursor::Pointer)
                        .on_press(move |s: &mut App| {
                            if s.cur_song().is_some() {
                                s.play_now(&path);
                            } else if let Some(ref r) = r_opt {
                                s.play_from(r.items.clone(), i, &r.id, &r.title);
                            }
                        })
                        .child(cover_art(s, &song.cover, &song.album, "music", thumb_sz, 10.0, false))
                        .child(
                            col()
                                .grow(1.0)
                                .min_w(0.0)
                                .gap(1.0)
                                .child(text(song.display_title()).font(font(13.5, 620.0)).color(t.text).truncate())
                                .children((!song.artist.is_empty()).then(|| {
                                    text(song.artist.clone()).font(font(12.0, 500.0)).color(t.muted).truncate()
                                })),
                        )
                        .child(quiet(t, if song.dur > 0 { blood::music_clock(song.dur as i64) } else { String::new() })),
                );
            }
            hero = hero.child(side);
        }
    }

    let mut content = col().w(avail_w).gap(16.0).pt(4.0).pb(bottom_pad).child(hero);

    let non_empty_lists: Vec<Thing> = s.lib.lists.iter().filter(|l| !l.items.is_empty()).cloned().collect();
    if let Some(sh) = shelf(s, "shelf-recent", say("Recent"), cell, &s.lib.recent_things) {
        content = content.child(sh);
    }
    if let Some(sh) = shelf(s, "shelf-new", say("New in your music"), cell, &s.lib.new_albums) {
        content = content.child(sh);
    }
    if let Some(sh) = shelf(s, "shelf-old", say("Not played in a while"), cell, &s.lib.forgotten) {
        content = content.child(sh);
    }
    if let Some(sh) = shelf(s, "shelf-lists", say("Playlists"), cell, &non_empty_lists) {
        content = content.child(sh);
    }
    if let Some(sh) = shelf(s, "shelf-genres", say("By genre"), cell, &s.lib.genres) {
        content = content.child(sh);
    }

    col()
        .key("listen-scroll")
        .absolute(0.0, under)
        .size(avail_w + 2.0 * rim, win_h - under)
        .px(rim)
        .scroll(ScrollSpec::default())
        .child(content.shrink_by(0.0))
}

pub fn songs_view(s: &App, avail_w: f32, win_h: f32, rim: f32, under: f32, bottom_pad: f32) -> El {
    let songs = s.lib.sorted(&s.prefs.sort, &s.prefs.plays);
    let show_plays = s.prefs.sort == "plays";
    let mut list = col().w(avail_w).gap(2.0).pb(bottom_pad);
    let snap = songs.clone();
    for (i, song) in songs.iter().enumerate() {
        let sel = s.selected.contains(&song.path);
        let hint = show_plays.then(|| {
            let n = s.prefs.plays.get(&song.path).copied().unwrap_or(0);
            format!("{n} ×") // untranslated
        });
        let song_c = song.clone();
        let list_c = snap.clone();
        let list_m = snap.clone();
        let path_c = song.path.clone();
        let list_sel = list_c.clone();
        list = list.child(track_row(
            s,
            format!("all-tr-{i}"),
            avail_w,
            song,
            i,
            "all",
            true,
            false,
            avail_w >= 760.0,
            false,
            0,
            sel,
            hint,
            move |s: &mut App, _: &mut Tx| {
                s.play_from(list_c.clone(), i, "all", &say("All your music"));
            },
            Some(Box::new(move |s: &mut App, shift: bool| {
                s.toggle_select(&path_c, shift, &list_sel);
            })),
            |_, _, _| {},
            move |s: &mut App, anchor: String| {
                let chosen = if s.selected.contains(&song_c.path) {
                    s.chosen_from(&list_m)
                } else {
                    vec![song_c.clone()]
                };
                s.open_song_menu(chosen, None, anchor, false);
            },
        ));
    }

    col()
        .key("songs-scroll")
        .absolute(0.0, under)
        .size(avail_w + 2.0 * rim, win_h - under)
        .px(rim)
        .scroll(ScrollSpec::default())
        .child(list.shrink_by(0.0))
}

pub fn covers_view(s: &App, avail_w: f32, win_h: f32, rim: f32, under: f32, bottom_pad: f32) -> El {
    let items: &[Thing] = match s.tab {
        "albums" => &s.lib.albums,
        "artists" => &s.lib.artists,
        _ => &s.lib.lists,
    };
    let want = if avail_w < 600.0 { 148.0 } else { 184.0 };
    let body: El = if items.is_empty() {
        let (ic, title, desc) = match s.tab {
            "albums" => ("disc", say("Nothing here"), say("Save songs in your Music folder and they'll appear here automatically with their artwork.")),
            "artists" => ("people", say("Nothing here"), say("Save songs in your Music folder and they'll appear here automatically with their artwork.")),
            _ => ("playlist", say("No playlists yet"), say("Nothing here")),
        };
        blank_card(s, ic, title, desc, None::<(String, fn(&mut App, &mut Tx))>)
    } else {
        cover_grid(s, "covers-grid", avail_w, want, items)
    };
    col()
        .key(format!("covers-{}", s.tab))
        .absolute(0.0, under)
        .size(avail_w + 2.0 * rim, win_h - under)
        .px(rim)
        .scroll(ScrollSpec::default())
        .child(col().w(avail_w).pt(4.0).pb(bottom_pad).child(body).shrink_by(0.0))
}

pub fn detail_view(s: &App, thing: &Thing, avail_w: f32, win_h: f32, rim: f32, under: f32, bottom_pad: f32) -> El {
    let t = &s.theme;
    let narrow = avail_w < 620.0 || win_h < 440.0;
    let art_sz = if narrow { 112.0 } else { 200.0 };
    let is_artist = thing.kind == ThingKind::Artist;
    let movable = thing.kind == ThingKind::List && !thing.auto && thing.name.is_some();
    let rad = if narrow { 16.0 } else { 24.0 };
    let kind_lbl = say(match thing.kind {
        ThingKind::Album => "Album",
        ThingKind::Artist => "Artist",
        ThingKind::List => "Playlist",
        ThingKind::Genre => "Genre",
        ThingKind::Song => "Song",
    });

    let mut meta_parts = Vec::new();
    if !thing.artist.is_empty() { meta_parts.push(thing.artist.clone()); }
    if thing.year > 0 { meta_parts.push(thing.year.to_string()); }
    meta_parts.push(plural(thing.items.len(), "song", "songs"));
    let sp = span_text(&thing.items);
    if !sp.is_empty() { meta_parts.push(sp); }
    let meta_txt = meta_parts.join("  ·  "); // untranslated

    let thing_play = thing.clone();
    let thing_mix = thing.clone();
    let thing_more = thing.clone();
    let mut btns = row().gap(8.0).center_y();
    if !thing.items.is_empty() {
        let play_btn = if narrow {
            Button::sign("play", say("Listen")).filled().size(38.0).go(s, "det-play", move |s, _| s.play_thing(&thing_play, Some(false))).focusable(false)
        } else {
            Button { sign: "play", ..Button::word(say("Listen")) }.filled().size(42.0).go(s, "det-play", move |s, _| s.play_thing(&thing_play, Some(false))).focusable(false)
        };
        let mix_btn = if narrow {
            Button::sign("shuffle", say("Shuffle")).size(38.0).go(s, "det-mix", move |s, _| s.play_thing(&thing_mix, Some(true))).focusable(false)
        } else {
            Button { sign: "shuffle", ..Button::word(say("Shuffle")) }.size(42.0).go(s, "det-mix", move |s, _| s.play_thing(&thing_mix, Some(true))).focusable(false)
        };
        btns = btns.child(play_btn).child(mix_btn);
    }
    btns = btns.child(
        Button::sign("more", say("More"))
            .size(if narrow { 38.0 } else { 42.0 })
            .go(s, "det-more", move |s, _| s.open_thing_menu(thing_more.clone(), "det-more".into()))
            .focusable(false),
    );

    let head = row()
        .key("detail-head")
        .w_full()
        .gap(if narrow { 16.0 } else { 24.0 })
        .center_y()
        .child(cover_art(s, &thing.cover, &thing.title, thing.icon, art_sz, rad, is_artist))
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(5.0)
                .child(text(kind_lbl).font(font(13.0, 640.0)).color(t.accent_text))
                .child(text(thing.title.clone()).role("heading").font(title_font(s, if narrow { 23.0 } else { 36.0 })).color(t.text).wrap().max_lines(2))
                .child(text(meta_txt).font(font(if narrow { 13.0 } else { 15.0 }, 500.0)).color(t.muted).truncate())
                .child(el().h(6.0))
                .child(btns),
        );

    let mut content = col().w(avail_w).gap(18.0).pt(4.0).pb(bottom_pad).child(head);

    if is_artist {
        let albums = s.lib.albums_of(thing);
        if let Some(sh) = shelf(s, "det-albums", say("Albums"), if narrow { 124.0 } else { 152.0 }, &albums) {
            content = content.child(sh);
        }
    }

    let mut tracks = col().w_full().gap(2.0);
    let total = thing.items.len();
    let list_name = thing.name.clone();
    let snap = thing.items.clone();
    let tid = thing.id.clone();
    let ttitle = thing.title.clone();
    for (i, song) in thing.items.iter().enumerate() {
        let sel = s.selected.contains(&song.path);
        let song_c = song.clone();
        let list_c = snap.clone();
        let list_m = snap.clone();
        let path_c = song.path.clone();
        let tid_c = tid.clone();
        let ttitle_c = ttitle.clone();
        let list_name_mv = list_name.clone();
        let snap_mv = snap.clone();
        let list_sel = list_c.clone();
        tracks = tracks.child(track_row(
            s,
            format!("det-tr-{i}"),
            avail_w,
            song,
            i,
            "detail",
            thing.kind != ThingKind::Album,
            thing.kind == ThingKind::Album,
            avail_w >= 820.0 && thing.kind != ThingKind::Album,
            movable,
            total,
            sel,
            None,
            move |s: &mut App, _: &mut Tx| {
                s.play_from(list_c.clone(), i, &tid_c, &ttitle_c);
            },
            Some(Box::new(move |s: &mut App, shift: bool| {
                s.toggle_select(&path_c, shift, &list_sel);
            })),
            move |s: &mut App, from: usize, to: usize| {
                if let Some(ref name) = list_name_mv {
                    let mut paths: Vec<String> = snap_mv.iter().map(|x| x.path.clone()).collect();
                    let perm = blood::player_queue_move(paths.len(), from, to);
                    let reordered: Vec<String> = perm.into_iter().filter_map(|idx| paths.get(idx).cloned()).collect();
                    paths = reordered;
                    s.set_list_paths(name.clone(), paths);
                }
            },
            move |s: &mut App, anchor: String| {
                let chosen = if s.selected.contains(&song_c.path) {
                    s.chosen_from(&list_m)
                } else {
                    vec![song_c.clone()]
                };
                s.open_song_menu(chosen, None, anchor, movable);
            },
        ));
    }
    content = content.child(tracks);

    col()
        .key(format!("detail-scroll-{}", thing.id))
        .absolute(0.0, under)
        .size(avail_w + 2.0 * rim, win_h - under)
        .px(rim)
        .scroll(ScrollSpec::default())
        .child(content.shrink_by(0.0))
}

pub fn search_view(s: &App, avail_w: f32, win_h: f32, rim: f32, under: f32, bottom_pad: f32) -> El {
    if s.search_songs.is_empty() && s.search_things.is_empty() {
        return col()
            .absolute(rim, under)
            .size(avail_w, win_h - under)
            .pt(12.0)
            .child(blank_card(
                s,
                "search",
                fill("Nothing matches \"%1\"", &[&s.query]),
                say("Try a title, artist, album, genre or year."),
                None::<(String, fn(&mut App, &mut Tx))>,
            ));
    }

    let mut content = col().w(avail_w).gap(16.0).pt(4.0).pb(bottom_pad);
    if let Some(sh) = shelf(
        s,
        "search-things",
        say("Artists, albums and playlists"),
        if avail_w < 600.0 { 132.0 } else { 150.0 },
        &s.search_things,
    ) {
        content = content.child(sh);
    }

    if !s.search_songs.is_empty() {
        let mut tracks = col().w_full().gap(2.0).child(section_head(s, say("Songs"), plural(s.search_songs.len(), "song", "songs")));
        let snap = s.search_songs.clone();
        let q_lbl = format!("«{}»", s.query); // untranslated
        for (i, song) in s.search_songs.iter().enumerate() {
            let sel = s.selected.contains(&song.path);
            let song_c = song.clone();
            let list_c = snap.clone();
            let list_m = snap.clone();
            let path_c = song.path.clone();
            let q_c = q_lbl.clone();
            let list_sel = list_c.clone();
            tracks = tracks.child(track_row(
                s,
                format!("hit-tr-{i}"),
                avail_w,
                song,
                i,
                "hits",
                true,
                false,
                avail_w >= 760.0,
                false,
                0,
                sel,
                None,
                move |s: &mut App, _: &mut Tx| {
                    s.play_from(list_c.clone(), i, "find", &q_c);
                },
                Some(Box::new(move |s: &mut App, shift: bool| {
                    s.toggle_select(&path_c, shift, &list_sel);
                })),
                |_, _, _| {},
                move |s: &mut App, anchor: String| {
                    let chosen = if s.selected.contains(&song_c.path) {
                        s.chosen_from(&list_m)
                    } else {
                        vec![song_c.clone()]
                    };
                    s.open_song_menu(chosen, None, anchor, false);
                },
            ));
        }
        content = content.child(tracks);
    }

    col()
        .key("search-scroll")
        .absolute(0.0, under)
        .size(avail_w + 2.0 * rim, win_h - under)
        .px(rim)
        .scroll(ScrollSpec::default())
        .child(content.shrink_by(0.0))
}

//! Store views: Home (`Start.qml`), Browse (`Explore.qml`), My apps (`Mine.qml`),
//! Updates & Downloads (`News.qml`), Search (`Search.qml`), and App Detail (`Entry.qml`).
use crate::App;
use crate::model::{
    AppItem, CATEGORIES, accent_tone, cat_sort_label, category_heading, category_name, date_short,
    eta_label, hue_color, human_size, lib_filter_label, lib_sort_label, op_done, op_verb,
    origin_label, plural, short_license, speed_label, text_usage,
};
use nakar_kit::{
    blood,
    parts::{Button, GUTTER, blank, font, icon, segments, title_font},
    words::{fill, say},
};
use rune::{Color, Cursor, El, ScrollSpec, SurfaceFit, Tx, col, el, row, text};

pub fn btn_both(
    s: &App,
    key: impl Into<String>,
    ic: &'static str,
    word: String,
    tip: String,
    size: f32,
    filled: bool,
    enabled: bool,
    act: impl Fn(&mut App, &mut Tx) + 'static,
) -> El {
    let t = &s.theme;
    if !enabled {
        let mut r = row()
            .key(key.into())
            .h(size)
            .px(if size < 34.0 { 12.0 } else { 16.0 })
            .gap(6.0)
            .center()
            .radius(size * 0.5)
            .fill(t.ink(0.07))
            .opacity(0.45);
        if !ic.is_empty() {
            r = r.child(icon(ic, if size < 34.0 { 15.0 } else { 17.0 }, t.muted));
        }
        if !word.is_empty() {
            r = r.child(text(word).font(font(13.0, 620.0)).color(t.muted));
        }
        return r;
    }
    Button {
        name: if tip.is_empty() { word.clone() } else { tip.clone() },
        sign: ic,
        word,
        size,
        filled,
        soft: !filled,
        on: false,
        danger: false,
        faint: false,
    }
    .go(s, key, act)
    .help(tip)
}

pub fn render_app_art(s: &App, url: &str, fallback_name: &str, w: f32, h: f32, radius: f32, cover: bool) -> El {
    let t = &s.theme;
    if let Some(local) = s.resolve_image(url) {
        let px_opt = if cover {
            s.kit.pictures.file(&local, w, h)
        } else {
            s.kit.pictures.contain(&local, w, h)
        };
        if let Some(px) = px_opt {
            return el()
                .size(w, h)
                .radius(radius)
                .clip_rounded(radius)
                .fill(t.ink(0.04))
                .center()
                .child(el().size(w, h).pixels_fit(&px, if cover { SurfaceFit::Fill } else { SurfaceFit::Fit }));
        }
    }
    let hue = blood::store_icon_hue(fallback_name);
    let col_bg = hue_color(hue, t.dark);
    let ch = fallback_name
        .chars()
        .find(|c| c.is_alphanumeric())
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_else(|| "?".into()); // untranslated
    el().size(w, h)
        .radius(radius)
        .fill(col_bg.alpha(if t.dark { 0.24 } else { 0.16 }))
        .border(1.0, col_bg.alpha(0.28))
        .center()
        .child(text(ch).font(title_font(s, (h * 0.42).clamp(14.0, 36.0))).color(col_bg))
}

fn render_notice(
    s: &App,
    w: f32,
    ic: &'static str,
    ink: Color,
    title: String,
    body: String,
    action_btn: Option<El>,
) -> El {
    let t = &s.theme;
    let text_w = (w - 80.0 - if action_btn.is_some() { 130.0 } else { 0.0 }).max(120.0);
    let mut txt = col().grow(1.0).min_w(0.0).gap(2.0);
    if !title.is_empty() {
        txt = txt.child(text(title).font(font(14.0, 660.0)).color(t.text).wrap().w(text_w));
    }
    if !body.is_empty() {
        txt = txt.child(text(body).font(font(12.5, 480.0)).color(t.muted).wrap().w(text_w));
    }
    let mut r = row()
        .w(w)
        .px(16.0)
        .py(14.0)
        .gap(14.0)
        .center_y()
        .radius(20.0)
        .fill(t.glass())
        .border(1.0, ink.alpha(0.26))
        .child(
            el().size(38.0, 38.0)
                .radius(13.0)
                .fill(ink.alpha(0.15))
                .center()
                .child(icon(ic, 20.0, ink)),
        )
        .child(txt);
    if let Some(btn) = action_btn {
        r = r.child(btn);
    }
    r
}

fn section_head(s: &App, w: f32, title: String, count: String, tools: Vec<El>) -> El {
    let t = &s.theme;
    let mut r = row()
        .w(w)
        .min_h(34.0)
        .gap(10.0)
        .center_y()
        .child(text(title).font(title_font(s, 18.0)).color(t.text).truncate());
    if !count.is_empty() {
        r = r.child(text(count).font(font(13.0, 520.0)).color(t.muted).truncate());
    }
    r = r.child(el().grow(1.0));
    for tool in tools {
        r = r.child(tool);
    }
    r
}

pub fn render_app_cards_grid(s: &App, items: &[AppItem], room: f32, plain: bool) -> El {
    let (cols, cw) = blood::store_grid_cols(room as f64, 330.0, 1, GUTTER as f64);
    let mut grid = col().w(room).gap(GUTTER);
    for chunk in items.chunks(cols.max(1)) {
        let mut r = row().w(room).gap(GUTTER);
        for item in chunk {
            r = r.child(render_app_card(s, item, cw, plain));
        }
        grid = grid.child(r);
    }
    grid
}

fn render_app_card(s: &App, item: &AppItem, w: f32, plain: bool) -> El {
    let t = &s.theme;
    let act = s.action_state(item);
    let busy = act.kind == "busy";
    let teal = if t.dark { Color::srgb_u8(78, 192, 182) } else { Color::srgb_u8(28, 146, 138) };
    let gold = Color::srgb_u8(218, 152, 34);
    let item_open = item.clone();
    let item_act = item.clone();

    let sub = if !plain && !item.equivalence_note.is_empty() {
        item.equivalence_note.clone()
    } else {
        item.summary.clone()
    };
    let warn = if item.insecure {
        Some((say("Known security issues"), t.danger))
    } else if item.not_free {
        Some((say("Proprietary"), gold))
    } else {
        None
    };

    let mut name_row = row()
        .gap(5.0)
        .center_y()
        .child(text(item.name.clone()).font(font(14.5, 660.0)).color(t.text).truncate());
    if item.verified {
        name_row = name_row.child(icon("shield", 14.0, teal));
    }

    let mut txt = col()
        .grow(1.0)
        .min_w(0.0)
        .gap(2.0)
        .child(name_row)
        .child(text(sub).font(font(12.5, 480.0)).color(t.muted).truncate());
    if let Some((wt, wc)) = warn {
        txt = txt.child(text(wt).font(font(11.5, 620.0)).color(wc).truncate());
    }

    let go_btn = if act.can {
        Button::sign(if busy { "clock" } else { act.icon }, act.label.clone())
            .on(act.kind == "update")
            .go(s, format!("ac-go-{}", item.id), move |s, _| s.primary_action(&item_act))
    } else {
        el().size(36.0, 36.0)
            .radius(18.0)
            .fill(t.ink(0.06))
            .center()
            .help(act.label.clone())
            .child(icon("clock", 16.0, t.accent))
    };

    let mut card = el()
        .key(format!("ac-{}", item.id))
        .size(w, 102.0)
        .radius(20.0)
        .fill(t.glass())
        .hover(t.ink(if t.dark { 0.08 } else { 0.05 }))
        .border(1.0, t.ink(0.08))
        .cursor(Cursor::Pointer)
        .on_press(move |s: &mut App, tx: &mut Tx| s.open_app(item_open.clone(), tx))
        .child(
            row()
                .absolute(0.0, 0.0)
                .size(w, 102.0)
                .px(16.0)
                .gap(14.0)
                .center_y()
                .child(render_app_art(s, &item.icon, &item.name, 54.0, 54.0, 14.0, false))
                .child(txt)
                .child(go_btn),
        );

    if busy {
        let frac = if act.progress >= 0.0 { act.progress.clamp(0.08, 1.0) } else { 0.35 };
        card = card.child(
            el().absolute(18.0, 96.0)
                .size((w - 36.0) * frac, 4.0)
                .radius(2.0)
                .fill(t.accent),
        );
    }

    card
}

// ── Home (`Start.qml`) ──────────────────────────────────────────────────────
pub fn render_start(s: &App, w: f32, h: f32, headroom: f32, footroom: f32, rim: f32) -> El {
    let t = &s.theme;
    let room = (w - 2.0 * rim).max(200.0);

    if s.ready && s.home_loaded && s.home.popular.is_empty() && s.active_collection.is_none() {
        let btn = Button::word(say("Download it")).filled().go(s, "st-dl-cat", |s, _| s.sync_catalog(true));
        return col()
            .w(w)
            .h(h)
            .pt(headroom)
            .pb(footroom)
            .px(rim)
            .center()
            .child(blank(
                s,
                "store",
                say("Catalog missing"),
                say("It downloads once, and then you can browse even offline."),
                Some(btn),
            ));
    }

    let mut body = col().w(room).shrink_by(0.0).gap(22.0);

    // Open collection view
    if let Some(col_item) = &s.active_collection {
        body = body
            .child(section_head(s, room, col_item.subtitle.clone(), plural(col_item.items.len(), say("app"), say("apps")), vec![]))
            .child(render_app_cards_grid(s, &col_item.items, room, false));
        return wrap_scroll("st-start-scroll", w, h, headroom, footroom, rim, body);
    }

    // Featured hero stage (1 or 2 cards)
    if !s.home.featured.is_empty() {
        let spots = &s.home.featured;
        let both = if room >= 1100.0 && spots.len() > 1 { 2 } else { 1 };
        let each_w = ((room - GUTTER * (both - 1) as f32) / both as f32).floor();
        let mut stage = row().w(room).h(260.0).gap(GUTTER);
        for idx in 0..both {
            let sp = &spots[(s.hero_index + idx) % spots.len()];
            let pictured = each_w >= 540.0 && s.resolve_image(&sp.capture).is_some();
            let act = s.action_state(sp);
            let sp_open = sp.clone();
            let sp_act = sp.clone();
            let shot_w = if pictured { (each_w * 0.50).min(228.0 * 16.0 / 9.0) } else { 0.0 };
            let txt_w = (each_w - shot_w - if pictured { 64.0 } else { 48.0 }).max(140.0);

            let left_col = col()
                .w(txt_w)
                .gap(10.0)
                .child(render_app_art(s, &sp.icon, &sp.name, 60.0, 60.0, 15.0, false))
                .child(
                    col()
                        .w(txt_w)
                        .gap(3.0)
                        .child(text(sp.name.clone()).font(title_font(s, 24.0)).color(t.text).truncate())
                        .child(text(sp.summary.clone()).font(font(13.0, 480.0)).color(t.muted).wrap().w(txt_w)),
                )
                .child(row().child(btn_both(
                    s,
                    format!("hero-act-{idx}"),
                    act.icon,
                    act.label.clone(),
                    act.label.clone(),
                    38.0,
                    idx == 0 && act.kind != "busy",
                    act.can,
                    move |s, _| s.primary_action(&sp_act),
                )));

            let mut hero = el()
                .key(format!("st-hero-{idx}"))
                .size(each_w, 260.0)
                .radius(26.0)
                .fill(t.glass())
                .hover(t.ink(if t.dark { 0.07 } else { 0.04 }))
                .border(1.0, t.ink(0.08))
                .cursor(Cursor::Pointer)
                .on_press(move |s: &mut App, tx: &mut Tx| s.open_app(sp_open.clone(), tx))
                .child(
                    row()
                        .absolute(0.0, 0.0)
                        .size(each_w, 260.0)
                        .px(22.0)
                        .gap(16.0)
                        .center_y()
                        .child(left_col)
                        .child(if pictured {
                            render_app_art(s, &sp.capture, &sp.name, shot_w, 224.0, 14.0, true)
                        } else {
                            el()
                        }),
                );

            if idx == both - 1 && spots.len() > both {
                hero = hero.child(
                    row()
                        .absolute(each_w - 92.0, 260.0 - 48.0)
                        .h(38.0)
                        .px(4.0)
                        .gap(2.0)
                        .center_y()
                        .radius(19.0)
                        .fill(t.panel.alpha(0.88))
                        .border(1.0, t.ink(0.1))
                        .on_press(|_: &mut App| {})
                        .child(Button::sign("back", say("Previous")).size(32.0).go(s, "hero-prev", |s, _| {
                            let n = s.home.featured.len().max(1);
                            s.hero_index = (s.hero_index + n - 1) % n;
                        }))
                        .child(Button::sign("forward", say("Next")).size(32.0).go(s, "hero-next", |s, _| {
                            let n = s.home.featured.len().max(1);
                            s.hero_index = (s.hero_index + 1) % n;
                        })),
                );
            }
            stage = stage.child(hero);
        }
        body = body.child(stage);
    }

    // Getting started collections
    if !s.home.collections.is_empty() {
        let (cols, cw) = blood::store_grid_cols(room as f64, 330.0, 1, GUTTER as f64);
        let mut grid = col().w(room).gap(GUTTER);
        for chunk in s.home.collections.chunks(cols.max(1)) {
            let mut r = row().w(room).gap(GUTTER);
            for c in chunk {
                let ink = accent_tone(&c.accent, t.dark, t.accent);
                let c_cl = c.clone();
                let max_icons = (((cw - 32.0) / 48.0).floor() as usize).max(1);
                let mut strip = row().gap(8.0);
                for it in c.items.iter().take(max_icons) {
                    strip = strip.child(render_app_art(s, &it.icon, &it.name, 40.0, 40.0, 11.0, false));
                }
                r = r.child(
                    col()
                        .key(format!("st-col-{}", c.id))
                        .size(cw, 134.0)
                        .padding(16.0)
                        .gap(14.0)
                        .radius(20.0)
                        .fill(t.glass())
                        .hover(t.ink(if t.dark { 0.08 } else { 0.05 }))
                        .border(1.0, t.ink(0.08))
                        .cursor(Cursor::Pointer)
                        .on_press(move |s: &mut App| s.open_collection(c_cl.clone()))
                        .child(
                            row()
                                .w(cw - 32.0)
                                .gap(12.0)
                                .center_y()
                                .child(
                                    el().size(40.0, 40.0)
                                        .radius(13.0)
                                        .fill(ink.alpha(0.16))
                                        .center()
                                        .child(icon(&c.icon, 20.0, ink)),
                                )
                                .child(
                                    col()
                                        .grow(1.0)
                                        .min_w(0.0)
                                        .gap(1.0)
                                        .child(text(c.title.clone()).font(font(14.5, 660.0)).color(t.text).truncate())
                                        .child(text(c.subtitle.clone()).font(font(12.0, 480.0)).color(t.muted).truncate()),
                                ),
                        )
                        .child(strip),
                );
            }
            grid = grid.child(r);
        }
        body = body.child(
            col()
                .w(room)
                .gap(10.0)
                .child(section_head(s, room, say("Getting started"), String::new(), vec![]))
                .child(grid),
        );
    }

    // Categories quick grid
    let cats: Vec<_> = s.home.categories.iter().filter(|c| c.total > 0).collect();
    if !cats.is_empty() {
        let (cols, cw) = blood::store_grid_cols(room as f64, 190.0, 2, GUTTER as f64);
        let mut grid = col().w(room).gap(GUTTER);
        for chunk in cats.chunks(cols.max(2)) {
            let mut r = row().w(room).gap(GUTTER);
            for c in chunk {
                let key = c.key.clone();
                r = r.child(
                    row()
                        .key(format!("st-cat-{}", c.key))
                        .size(cw, 54.0)
                        .px(16.0)
                        .gap(12.0)
                        .center_y()
                        .radius(16.0)
                        .fill(t.glass())
                        .hover(t.ink(if t.dark { 0.08 } else { 0.05 }))
                        .border(1.0, t.ink(0.08))
                        .cursor(Cursor::Pointer)
                        .on_press(move |s: &mut App, tx: &mut Tx| {
                            s.go_page("explore", tx); // untranslated
                            s.pick_category(&key);
                        })
                        .child(icon(&c.icon, 20.0, t.accent))
                        .child(text(c.name.clone()).font(font(13.5, 600.0)).color(t.text).truncate().grow(1.0))
                        .child(text(c.total.to_string()).font(font(12.5, 500.0)).color(t.muted)),
                );
            }
            grid = grid.child(r);
        }
        body = body.child(
            col()
                .w(room)
                .gap(10.0)
                .child(section_head(s, room, say("Categories"), String::new(), vec![]))
                .child(grid),
        );
    }

    // Most popular / Verified
    if !s.home.popular.is_empty() {
        let heading = if s.home.offline { say("Verified") } else { say("Most popular") };
        let top12: Vec<AppItem> = s.home.popular.iter().take(12).cloned().collect();
        body = body.child(
            col()
                .w(room)
                .gap(10.0)
                .child(section_head(s, room, heading, String::new(), vec![]))
                .child(render_app_cards_grid(s, &top12, room, false)),
        );
    }

    // Downloaded an app from the web?
    let pick_btn = Button::word(say("Choose file")).go(s, "st-choose-f", |s, _| s.choose_file());
    body = body.child(render_notice(
        s,
        room.min(680.0),
        "folder",
        t.accent,
        say("Downloaded an app from the web?"),
        say("Open it here or drop it onto the window. If it's for Windows, we'll show you what to use instead."),
        Some(pick_btn),
    ));

    wrap_scroll("st-start-scroll", w, h, headroom, footroom, rim, body)
}

// ── Browse (`Explore.qml`) ──────────────────────────────────────────────────
pub fn render_explore(s: &App, w: f32, h: f32, headroom: f32, footroom: f32, rim: f32) -> El {
    let t = &s.theme;
    let room = (w - 2.0 * rim).max(200.0);

    // Category filter bar (wrapping pills so narrow windows never clip!)
    let mut cat_row = row().w(room).gap(6.0).wrap();
    for &(key, ic) in CATEGORIES {
        let active = s.cat_key == key;
        let k_s = key.to_string();
        cat_row = cat_row.child(
            row()
                .key(format!("ex-cat-{key}"))
                .h(34.0)
                .px(12.0)
                .gap(6.0)
                .center_y()
                .radius(17.0)
                .fill(if active { t.accent.alpha(if t.dark { 0.24 } else { 0.16 }) } else { t.ink(0.06) })
                .hover(t.ink(0.1))
                .border(1.0, if active { t.accent.alpha(0.5) } else { Color::TRANSPARENT })
                .cursor(Cursor::Pointer)
                .on_press(move |s: &mut App| s.pick_category(&k_s))
                .child(icon(ic, 15.0, if active { t.accent } else { t.muted }))
                .child(text(category_name(key)).font(font(12.5, if active { 640.0 } else { 540.0 })).color(if active { t.accent } else { t.text })),
        );
    }

    let sort_btn = btn_both(
        s,
        "ex-sort",
        "sort",
        if w < 520.0 { String::new() } else { cat_sort_label(&s.cat_sort) },
        say("Sort"),
        32.0,
        false,
        true,
        |s, _| s.open_cat_sort_menu(),
    );
    let filt_on = s.cat_verified || s.cat_origin != "flathub";
    let filt_btn = Button::sign("sliders", say("Filter by source"))
        .size(32.0)
        .on(filt_on)
        .go(s, "ex-origin", |s, _| s.open_origin_menu(false));

    let mut body = col()
        .w(room)
        .shrink_by(0.0)
        .gap(14.0)
        .child(cat_row)
        .child(section_head(
            s,
            room,
            category_heading(&s.cat_key),
            plural(s.cat_total, say("app"), say("apps")),
            vec![sort_btn, filt_btn],
        ));

    if s.cat_origin == "nix" {
        let violet = if t.dark { Color::srgb_u8(176, 142, 246) } else { Color::srgb_u8(120, 78, 208) };
        body = body.child(render_notice(
            s,
            room.min(680.0),
            "info",
            violet,
            String::new(),
            say("Nix packages are mostly terminal tools. They install just for you and can access your files."),
            None,
        ));
    }

    if s.cat_items.is_empty() && !s.cat_loading && s.ready {
        body = body.child(blank(
            s,
            "grid",
            say("Nothing matches this filter"),
            say("Try another category or clear the filter."),
            None,
        ));
    } else {
        body = body.child(render_app_cards_grid(s, &s.cat_items, room, false));
        if s.cat_items.len() < s.cat_total {
            body = body.child(
                row().w(room).justify_center().child(
                    Button::word(say("Show all")).go(s, "ex-more", |s, _| s.load_more_category()),
                ),
            );
        }
    }

    wrap_scroll("st-exp-scroll", w, h, headroom, footroom, rim, body)
}

// ── My apps (`Mine.qml`) ────────────────────────────────────────────────────
pub fn render_mine(s: &App, w: f32, h: f32, headroom: f32, footroom: f32, rim: f32) -> El {
    let t = &s.theme;
    let room = (w - 2.0 * rim).max(200.0);

    let mut count_parts = vec![plural(s.installed_counters.all, say("app"), say("apps"))];
    if w >= 420.0 && s.installed_total_bytes > 0 {
        count_parts.push(human_size(s.installed_total_bytes));
    }
    let sort_btn = btn_both(
        s,
        "lib-sort",
        "sort",
        if w < 520.0 { String::new() } else { lib_sort_label(&s.lib_sort) },
        say("Sort"),
        32.0,
        false,
        true,
        |s, _| s.open_lib_sort_menu(),
    );

    let mut body = col()
        .w(room)
        .shrink_by(0.0)
        .gap(14.0)
        .child(section_head(s, room, say("My apps"), count_parts.join("  ·  "), vec![sort_btn]));

    // Filter segments (show only non-empty sources + All + active)
    let filter_opts: Vec<(String, String)> = ["all", "flathub", "nix", "file", "system", "unused"] // untranslated
        .iter()
        .filter(|&&id| id == "all" || id == s.lib_filter || s.installed_counters.of(id) > 0)
        .map(|&id| (id.to_string(), lib_filter_label(id)))
        .collect();
    if filter_opts.len() > 2 {
        body = body.child(segments(s, "lib-filt", &s.lib_filter, filter_opts, |s, id| {
            s.set_lib_filter(id);
        }));
    }

    if s.installed_items.is_empty() && !s.lib_loading {
        let is_all = s.lib_filter == "all";
        let btn = Button::word(if is_all { say("Search apps") } else { say("View all") })
            .filled()
            .go(s, "lib-empty-act", move |s, tx| {
                if is_all { s.go_page("start", tx); } else { s.set_lib_filter("all"); } // untranslated
            });
        body = body.child(blank(
            s,
            "app",
            say("Nothing here yet"),
            if s.lib_filter == "unused" {
                say("You have used all your apps in the last month.")
            } else {
                say("Apps you install will appear here.")
            },
            Some(btn),
        ));
    } else {
        let (cols, cw) = blood::store_grid_cols(room as f64, 340.0, 1, GUTTER as f64);
        let mut grid = col().w(room).gap(GUTTER);
        for chunk in s.installed_items.chunks(cols.max(1)) {
            let mut r = row().w(room).gap(GUTTER);
            for item in chunk {
                let job = s.job_for(&item.id);
                let busy = job.is_some();
                let has_upd = s.updates_map.contains_key(&item.id);
                let can_rm = !item.guarded && item.origin != "system";
                let detail = if let Some(j) = job {
                    op_verb(&j.op)
                } else {
                    let mut p = Vec::new();
                    match item.origin.as_str() {
                        "system" => p.push(say("Included with NakarOS")),
                        "nix" => p.push(say("From Nix")),
                        "file" => p.push(say("From a file")),
                        _ => {}
                    }
                    let u = text_usage(item.last_usage, item.days_unused, item.unused, item.installed_in);
                    if !u.is_empty() { p.push(u); }
                    if p.is_empty() { item.summary.clone() } else { p.join("  ·  ") }
                };

                // Fixed button columns: Update | Uninstall | Open (unavailable faded in place!)
                let it_open = item.clone();
                let it_upd = item.clone();
                let it_rm = item.clone();
                let it_launch = item.clone();

                let upd_slot = if has_upd && !busy {
                    Button::sign("download", say("Update")).on(true).size(34.0)
                        .go(s, format!("mi-up-{}", item.id), move |s, _| s.update_app(&it_upd))
                } else {
                    el().size(34.0, 34.0).center().opacity(0.24).child(icon("download", 16.0, t.muted))
                };
                let rm_slot = if can_rm && !busy {
                    Button::sign("trash", say("Uninstall")).danger().size(34.0)
                        .go(s, format!("mi-rm-{}", item.id), move |s, _| s.uninstall_app(&it_rm, false))
                } else {
                    el().size(34.0, 34.0).center().opacity(0.24).child(icon("trash", 16.0, t.muted))
                };
                let open_slot = btn_both(
                    s,
                    format!("mi-op-{}", item.id),
                    "play",
                    say("Open"),
                    say("Open"),
                    34.0,
                    false,
                    !busy,
                    move |s, _| s.launch_app(&it_launch),
                );

                let sz = human_size(item.size);
                let mut card = col()
                    .key(format!("mi-{}", item.id))
                    .size(cw, 124.0)
                    .padding(14.0)
                    .gap(10.0)
                    .radius(20.0)
                    .fill(t.glass())
                    .hover(t.ink(if t.dark { 0.08 } else { 0.05 }))
                    .border(1.0, t.ink(0.08))
                    .cursor(Cursor::Pointer)
                    .on_press(move |s: &mut App, tx: &mut Tx| s.open_app(it_open.clone(), tx))
                    .child(
                        row()
                            .w(cw - 28.0)
                            .gap(12.0)
                            .center_y()
                            .child(render_app_art(s, &item.icon, &item.name, 46.0, 46.0, 12.0, false))
                            .child(
                                col()
                                    .grow(1.0)
                                    .min_w(0.0)
                                    .gap(2.0)
                                    .child(text(item.name.clone()).font(font(14.5, 660.0)).color(t.text).truncate())
                                    .child(text(detail).font(font(12.0, 480.0)).color(t.muted).truncate()),
                            ),
                    )
                    .child(
                        row()
                            .w(cw - 28.0)
                            .gap(6.0)
                            .center_y()
                            .child(text(sz).font(font(12.0, 560.0)).color(t.muted).truncate().grow(1.0))
                            .child(upd_slot)
                            .child(rm_slot)
                            .child(open_slot),
                    );

                if let Some(j) = job {
                    let frac = if j.progress >= 0.0 { (j.progress as f32 / 100.0).clamp(0.08, 1.0) } else { 0.35 };
                    card = card.child(
                        el().absolute(16.0, 118.0)
                            .size((cw - 32.0) * frac, 4.0)
                            .radius(2.0)
                            .fill(t.accent),
                    );
                }

                r = r.child(card);
            }
            grid = grid.child(r);
        }
        body = body.child(grid);
    }

    wrap_scroll("st-mine-scroll", w, h, headroom, footroom, rim, body)
}

// ── Updates & Downloads (`News.qml`) ────────────────────────────────────────
pub fn render_news(s: &App, w: f32, h: f32, headroom: f32, footroom: f32, rim: f32) -> El {
    let t = &s.theme;
    let room = (w - 2.0 * rim).max(200.0);
    let teal = if t.dark { Color::srgb_u8(78, 192, 182) } else { Color::srgb_u8(28, 146, 138) };

    let pending_updates: Vec<_> = s.updates.iter().filter(|u| s.job_for(&u.id).is_none()).cloned().collect();
    let some = !pending_updates.is_empty();

    let status_title = if s.updates_loading {
        say("Checking for updates…")
    } else if some {
        plural(pending_updates.len(), say("app to update"), say("apps to update"))
    } else {
        say("Everything is up to date")
    };
    let status_sub = if s.updates_last_check > 0 {
        fill("Last checked %1", &[&date_short(s.updates_last_check)])
    } else {
        say("Checked once a day")
    };

    let mut top_btns = row().gap(8.0).center_y();
    if some {
        top_btns = top_btns.child(
            Button::word(if pending_updates.len() > 1 { say("Update all") } else { say("Update") })
                .size(38.0)
                .filled()
                .go(s, "nw-up-all", |s, _| s.update_all()),
        );
    }
    top_btns = top_btns.child(
        Button::sign("refresh", say("Check now"))
            .size(38.0)
            .go(s, "nw-check", |s, _| s.load_updates(true)),
    );

    let seal = el()
        .size(54.0, 54.0)
        .radius(27.0)
        .fill(if some { t.accent.alpha(0.16) } else { teal.alpha(0.16) })
        .center()
        .child(icon(if some { "download" } else { "check" }, 25.0, if some { t.accent } else { teal }));

    let status_row = row()
        .w(room)
        .gap(16.0)
        .center_y()
        .wrap()
        .child(seal)
        .child(
            col()
                .grow(1.0)
                .min_w(180.0)
                .gap(2.0)
                .child(text(status_title).font(title_font(s, if room < 480.0 { 18.0 } else { 22.0 })).color(t.text))
                .child(text(status_sub).font(font(13.0, 480.0)).color(t.muted)),
        )
        .child(top_btns);

    let mut body = col().w(room).shrink_by(0.0).gap(20.0).child(status_row);

    // Running queue
    let mut jobs = Vec::new();
    if let Some(c) = &s.queue.current {
        jobs.push((true, c.clone()));
    }
    for p in &s.queue.pendings {
        jobs.push((false, p.clone()));
    }
    if !jobs.is_empty() {
        let (cols, cw) = blood::store_grid_cols(room as f64, 330.0, 1, GUTTER as f64);
        let mut grid = col().w(room).gap(GUTTER);
        for chunk in jobs.chunks(cols.max(1)) {
            let mut r = row().w(room).gap(GUTTER);
            for (is_now, j) in chunk {
                let jid = j.job_id;
                let detail = if *is_now { op_verb(&j.op) } else { say("Waiting in queue") };
                let mut vals = Vec::new();
                if *is_now {
                    if j.progress >= 0.0 { vals.push(fill("%1%", &[&(j.progress.round() as i32).to_string()])); }
                    let sp = speed_label(j.speed);
                    if !sp.is_empty() { vals.push(sp); }
                    let et = eta_label(j.remaining);
                    if !et.is_empty() { vals.push(et); }
                }
                let mut card = col()
                    .key(format!("nw-job-{jid}"))
                    .size(cw, 118.0)
                    .padding(14.0)
                    .gap(8.0)
                    .radius(20.0)
                    .fill(t.glass())
                    .border(1.0, t.ink(0.08))
                    .child(
                        row()
                            .w(cw - 28.0)
                            .gap(12.0)
                            .center_y()
                            .child(render_app_art(s, &j.icon, &j.name, 44.0, 44.0, 12.0, false))
                            .child(
                                col()
                                    .grow(1.0)
                                    .min_w(0.0)
                                    .gap(2.0)
                                    .child(text(j.name.clone()).font(font(14.5, 660.0)).color(t.text).truncate())
                                    .child(text(detail).font(font(12.5, 480.0)).color(t.muted).truncate()),
                            ),
                    )
                    .child(
                        row()
                            .w(cw - 28.0)
                            .center_y()
                            .child(text(vals.join("  ·  ")).font(font(12.0, 560.0)).color(t.muted).truncate().grow(1.0))
                            .child(Button::sign("close", say("Cancel")).danger().size(32.0).go(s, format!("nw-can-{jid}"), move |s, _| {
                                s.cancel_job(jid);
                            })),
                    );
                if *is_now {
                    let frac = if j.progress >= 0.0 { (j.progress as f32 / 100.0).clamp(0.08, 1.0) } else { 0.35 };
                    card = card.child(
                        el().absolute(16.0, 112.0)
                            .size((cw - 32.0) * frac, 4.0)
                            .radius(2.0)
                            .fill(t.accent),
                    );
                }
                r = r.child(card);
            }
            grid = grid.child(r);
        }
        body = body.child(
            col()
                .w(room)
                .gap(10.0)
                .child(section_head(s, room, say("Running"), jobs.len().to_string(), vec![]))
                .child(grid),
        );
    }

    // Available updates
    if !pending_updates.is_empty() {
        let (cols, cw) = blood::store_grid_cols(room as f64, 330.0, 1, GUTTER as f64);
        let mut grid = col().w(room).gap(GUTTER);
        for chunk in pending_updates.chunks(cols.max(1)) {
            let mut r = row().w(room).gap(GUTTER);
            for u in chunk {
                let ver_line = if !u.current_version.is_empty() && !u.fresh_version.is_empty() {
                    fill("From %1 to %2", &[&u.current_version, &u.fresh_version])
                } else {
                    u.fresh_version.clone()
                };
                let app_stub = AppItem {
                    id: u.id.clone(),
                    name: u.name.clone(),
                    icon: u.icon.clone(),
                    origin: u.origin.clone(),
                    ..AppItem::default()
                };
                let a_open = app_stub.clone();
                let a_upd = app_stub.clone();
                let mut acts = row().gap(6.0).center_y();
                if !u.news.is_empty() {
                    let a_notes = app_stub.clone();
                    acts = acts.child(Button::word(say("Release notes")).go(s, format!("nw-rn-{}", u.id), move |s, tx| {
                        s.open_app(a_notes.clone(), tx);
                    }));
                }
                acts = acts.child(Button::sign("download", say("Update")).size(34.0).go(s, format!("nw-u1-{}", u.id), move |s, _| {
                    s.update_app(&a_upd);
                }));
                r = r.child(
                    col()
                        .key(format!("nw-u-{}", u.id))
                        .size(cw, 118.0)
                        .padding(14.0)
                        .gap(8.0)
                        .radius(20.0)
                        .fill(t.glass())
                        .hover(t.ink(if t.dark { 0.08 } else { 0.05 }))
                        .border(1.0, t.ink(0.08))
                        .cursor(Cursor::Pointer)
                        .on_press(move |s: &mut App, tx: &mut Tx| s.open_app(a_open.clone(), tx))
                        .child(
                            row()
                                .w(cw - 28.0)
                                .gap(12.0)
                                .center_y()
                                .child(render_app_art(s, &u.icon, &u.name, 44.0, 44.0, 12.0, false))
                                .child(
                                    col()
                                        .grow(1.0)
                                        .min_w(0.0)
                                        .gap(2.0)
                                        .child(text(u.name.clone()).font(font(14.5, 660.0)).color(t.text).truncate())
                                        .child(text(ver_line).font(font(12.5, 480.0)).color(t.muted).truncate()),
                                ),
                        )
                        .child(
                            row()
                                .w(cw - 28.0)
                                .center_y()
                                .child(text(human_size(u.download)).font(font(12.0, 560.0)).color(t.muted).grow(1.0))
                                .child(acts),
                        ),
                );
            }
            grid = grid.child(r);
        }
        body = body.child(
            col()
                .w(room)
                .gap(10.0)
                .child(section_head(s, room, say("Available updates"), String::new(), vec![]))
                .child(grid),
        );
    }

    // Bottom pair: Update settings + Recent activity
    let side_by_side = room >= 720.0 && !s.history_all;
    let card_w = if side_by_side { ((room - GUTTER) / 2.0).floor() } else { room };

    let rem_names = if s.remotes.is_empty() {
        say("None")
    } else {
        s.remotes.iter().map(|r| r.title.as_str()).collect::<Vec<_>>().join(", ")
    };
    let settings_card = col()
        .w(card_w)
        .padding(16.0)
        .gap(8.0)
        .radius(20.0)
        .fill(t.glass())
        .border(1.0, t.ink(0.08))
        .child(text(say("Update settings")).font(title_font(s, 15.0)).color(t.text))
        .child(render_toggle_row(
            s,
            "st-set-daily",
            card_w - 32.0,
            say("Check daily for updates"),
            String::new(),
            s.verify_daily,
            true,
            |s| s.save_settings(s.auto_update, !s.verify_daily),
        ))
        .child(render_toggle_row(
            s,
            "st-set-auto",
            card_w - 32.0,
            say("Update automatically"),
            say("Only on charger and not on mobile data"),
            s.auto_update,
            s.verify_daily,
            |s| s.save_settings(!s.auto_update, s.verify_daily),
        ))
        .child(
            row()
                .key("st-set-rem")
                .w(card_w - 32.0)
                .h(42.0)
                .px(8.0)
                .gap(8.0)
                .center_y()
                .radius(10.0)
                .hover(t.ink(0.05))
                .cursor(Cursor::Pointer)
                .on_press(|s: &mut App| s.open_remotes())
                .child(text(say("Download sources")).font(font(13.5, 580.0)).color(t.text).grow(1.0))
                .child(text(rem_names).font(font(12.5, 520.0)).color(t.accent).truncate().max_w(140.0)),
        )
        .child(
            row()
                .w(card_w - 32.0)
                .h(42.0)
                .px(8.0)
                .gap(8.0)
                .center_y()
                .child(text(say("Catalog")).font(font(13.5, 580.0)).color(t.text).grow(1.0))
                .child(if s.apps_catalog > 0 {
                    text(plural(s.apps_catalog, say("app"), say("apps"))).font(font(12.5, 500.0)).color(t.muted)
                } else {
                    el()
                })
                .child(Button::word(say("Refresh")).size(30.0).go(s, "st-cat-sync", |s, _| s.sync_catalog(true))),
        );

    let mut hist_tools = Vec::new();
    if s.queue.history.len() > 3 {
        hist_tools.push(
            Button::word(if s.history_all { say("Show less") } else { say("Show all") })
                .size(28.0)
                .go(s, "st-h-all", |s, _| s.history_all = !s.history_all),
        );
    }
    if !s.queue.history.is_empty() {
        hist_tools.push(Button::word(say("Clear")).size(28.0).go(s, "st-h-clr", |s, _| s.clear_history()));
    }
    let mut hist_hdr = row()
        .w(card_w - 32.0)
        .gap(6.0)
        .center_y()
        .child(text(say("Recent activity")).font(title_font(s, 15.0)).color(t.text).grow(1.0));
    for ht in hist_tools {
        hist_hdr = hist_hdr.child(ht);
    }

    let mut hist_card = col()
        .w(card_w)
        .padding(16.0)
        .gap(10.0)
        .radius(20.0)
        .fill(t.glass())
        .border(1.0, t.ink(0.08))
        .child(hist_hdr);

    if s.queue.history.is_empty() {
        hist_card = hist_card.child(
            col()
                .w(card_w - 32.0)
                .h(168.0)
                .center()
                .gap(8.0)
                .child(icon("clock", 26.0, t.muted))
                .child(
                    text(say("Apps you install, update, or remove appear here"))
                        .font(font(13.0, 480.0))
                        .color(t.muted)
                        .wrap()
                        .w((card_w - 64.0).max(120.0)),
                ),
        );
    } else {
        let take_n = if s.history_all { s.queue.history.len() } else { 3 };
        for h_item in s.queue.history.iter().take(take_n) {
            let bad = h_item.state == "error";
            let detail = match h_item.state.as_str() {
                "done" => op_done(&h_item.op),
                "cancelled" => say("Canceled"),
                _ => if !h_item.error.is_empty() { h_item.error.clone() } else { say("Failed") },
            };
            let jid = h_item.job_id;
            let mut r = row()
                .key(format!("st-hi-{jid}"))
                .w(card_w - 32.0)
                .h(52.0)
                .px(8.0)
                .gap(10.0)
                .center_y()
                .radius(12.0)
                .hover(t.ink(0.05))
                .child(render_app_art(s, &h_item.icon, &h_item.name, 36.0, 36.0, 10.0, false))
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(1.0)
                        .child(text(h_item.name.clone()).font(font(13.5, 620.0)).color(t.text).truncate())
                        .child(text(detail).font(font(12.0, 480.0)).color(t.muted).truncate()),
                );
            if (bad || h_item.state == "cancelled") && h_item.can_retry {
                r = r.child(Button::sign("refresh", say("Try again")).size(32.0).go(s, format!("st-ret-{jid}"), move |s, _| {
                    s.retry_job(jid);
                }));
            }
            r = r.child(icon(
                if h_item.state == "done" { "check" } else { "info" },
                18.0,
                if bad { t.danger } else if h_item.state == "done" { teal } else { t.muted },
            ));
            hist_card = hist_card.child(r);
        }
    }

    let bottom = if side_by_side {
        row().w(room).gap(GUTTER).child(settings_card).child(hist_card)
    } else {
        col().w(room).gap(GUTTER).child(settings_card).child(hist_card)
    };
    body = body.child(bottom);

    wrap_scroll("st-news-scroll", w, h, headroom, footroom, rim, body)
}

// ── Search (`Search.qml`) ───────────────────────────────────────────────────
pub fn render_search(s: &App, w: f32, h: f32, headroom: f32, footroom: f32, rim: f32) -> El {
    let t = &s.theme;
    let room = (w - 2.0 * rim).max(200.0);
    let mut body = col().w(room).shrink_by(0.0).gap(16.0);

    if let Some(tw) = &s.search_res.equivalence {
        let act_btn = if !tw.included_app.is_empty() {
            let app_id = tw.included_app.clone();
            Some(Button::word(fill("Open %1", &[&tw.name_included])).filled().go(s, "st-eq-open", move |_, _| {
                crate::bridge::launch_nakar_app(&app_id);
            }))
        } else {
            None
        };
        body = body.child(render_notice(
            s,
            room.min(680.0),
            "info",
            t.accent,
            fill("Instead of %1", &[&tw.title]),
            tw.explanation.clone(),
            act_btn,
        ));
    }

    let heading = if !s.search_res.corrected.is_empty() {
        fill("Results for \"%1\"", &[&s.search_res.corrected])
    } else {
        say("Results")
    };
    let cnt = if s.search_loading { say("Searching…") } else { s.search_res.total.to_string() };
    let filt_on = s.search_verified || s.search_origin != "all";
    let filt_btn = Button::sign("sliders", say("Filter by source"))
        .size(32.0)
        .on(filt_on)
        .go(s, "sr-origin", |s, _| s.open_origin_menu(true));

    body = body.child(section_head(s, room, heading, cnt, vec![filt_btn]));

    if s.search_res.items.is_empty() && !s.search_loading && s.search_res.equivalence.is_none() {
        body = body.child(blank(
            s,
            "search",
            say("Nothing found with that name"),
            say("Try another word or what you want to do: \"edit photos\", \"watch videos\"…"),
            None,
        ));
    } else if !s.search_res.items.is_empty() {
        body = body.child(render_app_cards_grid(s, &s.search_res.items, room, true));
    }

    wrap_scroll("st-search-scroll", w, h, headroom, footroom, rim, body)
}

// ── App Detail (`Entry.qml`) ────────────────────────────────────────────────
pub fn render_entry(s: &App, w: f32, h: f32, headroom: f32, footroom: f32, rim: f32) -> El {
    let t = &s.theme;
    let room = (w - 2.0 * rim).max(200.0);
    let wide = room >= 860.0;
    let stack = room < 640.0;
    let teal = if t.dark { Color::srgb_u8(78, 192, 182) } else { Color::srgb_u8(28, 146, 138) };
    let gold = Color::srgb_u8(218, 152, 34);
    let violet = if t.dark { Color::srgb_u8(176, 142, 246) } else { Color::srgb_u8(120, 78, 208) };

    let Some(card_stub) = s.detail_card.as_ref() else {
        return el();
    };
    let d_opt = s.detail.as_ref();
    let item = d_opt.map(|d| &d.item).unwrap_or(card_stub);
    let inst = d_opt
        .and_then(|d| d.installed.as_ref())
        .or_else(|| s.installed_map.get(&item.id));
    let act = s.action_state(item);

    // Facts list
    let mut facts: Vec<(String, String)> = Vec::new();
    if let Some(d) = d_opt {
        facts.push((say("Source"), origin_label(&d.item.origin)));
        let ver = inst.map(|u| u.version.as_str()).filter(|v| !v.is_empty()).unwrap_or(&d.version);
        if !ver.is_empty() {
            facts.push((say("Version"), ver.to_string()));
        }
        if !d.age_label.is_empty() {
            facts.push((say("Age rating"), d.age_label.clone()));
        }
        if let Some(u) = inst && u.size > 0 {
            facts.push((say("Size"), human_size(u.size)));
        } else if d.installed_bytes > 0 {
            facts.push((say("Install size"), human_size(d.installed_bytes)));
        }
        if inst.is_none() && d.download > 0 {
            facts.push((say("Download"), human_size(d.download)));
        }
        if let Some(u) = inst {
            let us = text_usage(u.last_usage, u.days_unused, u.unused, u.installed_in);
            if !us.is_empty() {
                facts.push((say("Usage"), us));
            }
        }
        if d.popularity > 0 {
            let compact = blood::store_short_num(d.popularity, true);
            facts.push((say("This month"), fill("%1 times", &[&compact])));
        }
        if !d.license.is_empty() {
            facts.push((say("License"), short_license(&d.license)));
        }
    }

    // Hero card
    let art_sz = if room < 420.0 { 56.0 } else if wide { 104.0 } else { 84.0 };
    let make_act_row = || -> El {
        let item_act = item.clone();
        let mut r = row().gap(8.0).center_y().child(btn_both(
            s,
            "en-prim",
            act.icon,
            act.label.clone(),
            act.label.clone(),
            40.0,
            act.kind != "busy",
            act.can,
            move |s, _| s.primary_action(&item_act),
        ));
        if let Some(j) = s.job_for(&item.id) {
            let jid = j.job_id;
            r = r.child(Button::sign("close", say("Cancel")).danger().size(40.0).go(s, "en-can", move |s, _| {
                s.cancel_job(jid);
            }));
        }
        if !s.detail_menu_items().is_empty() {
            r = r.child(Button::sign("more", say("More")).size(40.0).go(s, "en-more", |s, _| {
                s.open_detail_menu();
            }));
        }
        r
    };

    let mut title_line = row()
        .gap(8.0)
        .center_y()
        .child(text(item.name.clone()).font(title_font(s, if room < 420.0 { 20.0 } else { 26.0 })).color(t.text).truncate());
    if item.verified {
        title_line = title_line.child(icon("shield", 20.0, teal));
    }

    let mut words_col = col().grow(1.0).min_w(0.0).gap(4.0).child(title_line);
    if let Some(d) = d_opt && !d.developer.is_empty() {
        words_col = words_col.child(text(d.developer.clone()).font(font(13.5, 600.0)).color(t.accent).truncate());
    }
    words_col = words_col.child(text(item.summary.clone()).font(font(13.5, 480.0)).color(t.muted).wrap().w(if wide { (room * 0.42).max(200.0) } else { (room - art_sz - 72.0).max(120.0) }));
    if wide {
        words_col = words_col.child(el().h(6.0)).child(make_act_row());
    }

    let mut hero_inner = row()
        .w(room - 44.0)
        .gap(20.0)
        .center_y()
        .child(render_app_art(s, &item.icon, &item.name, art_sz, art_sz, art_sz * 0.25, false))
        .child(words_col);

    if wide && !facts.is_empty() {
        let tw = (room * 0.42).min(420.0).max(260.0);
        let fw = ((tw - 24.0) / 3.0).floor().max(72.0);
        let mut tbl = col().w(tw).gap(12.0);
        for chunk in facts.chunks(3) {
            let mut r = row().w(tw).gap(12.0);
            for (k, v) in chunk {
                r = r.child(
                    col()
                        .w(fw)
                        .gap(2.0)
                        .child(text(k.clone()).font(font(11.5, 520.0)).color(t.muted).truncate())
                        .child(text(v.clone()).font(font(13.5, 640.0)).color(t.text).truncate()),
                );
            }
            tbl = tbl.child(r);
        }
        hero_inner = hero_inner.child(tbl);
    } else if !stack {
        hero_inner = hero_inner.child(make_act_row());
    }

    let mut hero_box = col()
        .w(room)
        .padding(22.0)
        .gap(14.0)
        .radius(26.0)
        .fill(t.glass())
        .border(1.0, t.ink(0.08))
        .child(hero_inner);
    if stack {
        hero_box = hero_box.child(make_act_row());
    }
    if act.kind == "busy" {
        let frac = if act.progress >= 0.0 { act.progress.clamp(0.08, 1.0) } else { 0.35 };
        hero_box = hero_box.child(
            el().w(room - 44.0)
                .h(5.0)
                .radius(2.5)
                .fill(t.ink(0.1))
                .child(el().w((room - 44.0) * frac).h(5.0).radius(2.5).fill(t.accent)),
        );
    }

    let mut body = col().w(room).shrink_by(0.0).gap(16.0).child(hero_box);

    // Build warning notes helper
    let make_notes = |nw: f32| -> Vec<El> {
        let mut out = Vec::new();
        if item.insecure {
            let msg = d_opt.map(|d| d.insecure_notice.as_str()).filter(|x| !x.is_empty()).map(ToString::to_string)
                .unwrap_or_else(|| say("You will be asked to confirm before installing."));
            out.push(render_notice(s, nw, "shield", t.danger, say("Has known security flaws"), msg, None));
        }
        if d_opt.is_some_and(|d| d.runtime_eol) {
            out.push(render_notice(
                s, nw, "info", gold,
                say("Uses a runtime that is no longer updated"),
                say("It still works, but no longer receives security fixes."),
                None,
            ));
        }
        if item.not_free && !item.insecure {
            out.push(render_notice(
                s, nw, "lock", gold, String::new(),
                say("Not open source: only its author can see how it is built."),
                None,
            ));
        }
        if item.origin == "nix" {
            out.push(render_notice(
                s, nw, "info", violet, String::new(),
                say("From Nix: installs just for you and can access your files."),
                None,
            ));
        }
        out
    };

    let has_warnings = item.insecure || item.not_free || item.origin == "nix" || d_opt.is_some_and(|d| d.runtime_eol);
    let perms_opt = d_opt.and_then(|d| d.permissions.as_ref()).filter(|p| p.available);
    let has_side = wide && (perms_opt.is_some() || has_warnings);

    // On narrow, show warnings + facts cards above main content
    if !wide {
        for n in make_notes(room) {
            body = body.child(n);
        }
        if !facts.is_empty() {
            let (cols, cw) = blood::store_grid_cols(room as f64, 165.0, 2, GUTTER as f64);
            let mut fg = col().w(room).gap(GUTTER);
            for chunk in facts.chunks(cols.max(2)) {
                let mut r = row().w(room).gap(GUTTER);
                for (k, v) in chunk {
                    r = r.child(
                        col()
                            .size(cw, 66.0)
                            .px(16.0)
                            .justify_center()
                            .gap(2.0)
                            .radius(16.0)
                            .fill(t.glass())
                            .border(1.0, t.ink(0.08))
                            .child(text(k.clone()).font(font(11.5, 520.0)).color(t.muted).truncate())
                            .child(text(v.clone()).font(font(13.5, 640.0)).color(t.text).truncate()),
                    );
                }
                fg = fg.child(r);
            }
            body = body.child(fg);
        }
    }

    // Main column + optional 352px right sidebar (Permissions & Warnings)
    let side_w = if has_side { 352.0 } else { 0.0 };
    let main_w = if has_side { (room - side_w - GUTTER).max(300.0) } else { room };
    let mut main_col = col().w(main_w).gap(16.0);

    // Screenshot reel
    if let Some(d) = d_opt && !d.captures.is_empty() {
        let (fit, tw, th) = blood::store_shot_layout(main_w as f64, d.captures.len(), GUTTER as f64);
        let fit_n = fit.max(1);
        let start = s.shot_offset.min(d.captures.len().saturating_sub(fit_n));
        let shown = d.captures.len().saturating_sub(start).min(fit_n).max(1);
        let strip_w = (tw * shown as f32 + GUTTER * shown.saturating_sub(1) as f32).min(main_w);
        let mut strip = row().w(strip_w).h(th).gap(GUTTER);
        for (rel, shot) in d.captures.iter().skip(start).take(fit_n).enumerate() {
            let abs_idx = start + rel;
            let url = if !shot.thumb.is_empty() { &shot.thumb } else { &shot.full };
            let shots_cl = d.captures.clone();
            strip = strip.child(
                el().key(format!("en-sh-{abs_idx}"))
                    .size(tw, th)
                    .radius(18.0)
                    .clip_rounded(18.0)
                    .cursor(Cursor::Pointer)
                    .on_press(move |s: &mut App| s.open_lightbox(shots_cl.clone(), abs_idx))
                    .child(render_app_art(s, url, &item.name, tw, th, 18.0, true)),
            );
        }
        let mut reel_box = el().w(strip_w).h(th).child(strip);
        if start > 0 {
            reel_box = reel_box.child(
                el().absolute(10.0, (th - 38.0) * 0.5)
                    .radius(19.0)
                    .fill(t.panel.alpha(0.9))
                    .child(Button::sign("back", say("Previous")).size(38.0).go(s, "sh-prev", |s, _| {
                        s.shot_offset = s.shot_offset.saturating_sub(1);
                    })),
            );
        }
        if start + fit_n < d.captures.len() {
            reel_box = reel_box.child(
                el().absolute((strip_w - 48.0).max(10.0), (th - 38.0) * 0.5)
                    .radius(19.0)
                    .fill(t.panel.alpha(0.9))
                    .child(Button::sign("forward", say("Next")).size(38.0).go(s, "sh-next", |s, _| {
                        s.shot_offset += 1;
                    })),
            );
        }
        main_col = main_col.child(reel_box);
    }

    // What it does card
    let desc_full = if let Some(d) = d_opt {
        if !d.description.is_empty() { d.description.clone() } else { d.item.summary.clone() }
    } else {
        say("One moment…")
    };
    let is_long = desc_full.len() > 420;
    let desc_shown = if is_long && !s.desc_expanded {
        let mut cut = 400.min(desc_full.len());
        while cut > 0 && !desc_full.is_char_boundary(cut) { cut -= 1; }
        format!("{}…", desc_full[..cut].trim_end())
    } else {
        desc_full
    };
    let mut about_card = col()
        .w(main_w)
        .padding(20.0)
        .gap(10.0)
        .radius(24.0)
        .fill(t.glass())
        .border(1.0, t.ink(0.08))
        .child(text(say("What it does")).font(title_font(s, 17.0)).color(t.text))
        .child(text(desc_shown).font(font(13.5, 480.0)).color(t.text).wrap().w(main_w - 40.0));
    if is_long {
        about_card = about_card.child(
            row().child(
                Button::word(if s.desc_expanded { say("Read less") } else { say("Read more") })
                    .go(s, "en-desc-tog", |s, _| s.desc_expanded = !s.desc_expanded),
            ),
        );
    }
    main_col = main_col.child(about_card);

    // What's new card
    if let Some(d) = d_opt && !d.versions.is_empty() {
        let mut news_card = col()
            .w(main_w)
            .padding(20.0)
            .gap(12.0)
            .radius(24.0)
            .fill(t.glass())
            .border(1.0, t.ink(0.08))
            .child(text(say("What's new")).font(title_font(s, 17.0)).color(t.text));
        for v in d.versions.iter().take(3) {
            let mut vcol = col()
                .w(main_w - 40.0)
                .gap(3.0)
                .child(
                    row()
                        .w(main_w - 40.0)
                        .center_y()
                        .child(text(fill("Version %1", &[&v.version])).font(font(14.0, 660.0)).color(t.text).grow(1.0))
                        .child(text(date_short(v.date)).font(font(12.0, 480.0)).color(t.muted)),
                );
            if !v.notes.is_empty() {
                vcol = vcol.child(text(v.notes.clone()).font(font(13.0, 480.0)).color(t.muted).wrap().w(main_w - 40.0));
            }
            news_card = news_card.child(vcol);
        }
        main_col = main_col.child(news_card);
    }

    // Permissions card helper
    let make_perms_card = |pw: f32| -> Option<El> {
        let p = perms_opt?;
        let ink = match p.trust.as_str() {
            "high" => teal,
            "medium" => gold,
            _ => t.danger,
        };
        let mut card = col()
            .w(pw)
            .padding(18.0)
            .gap(10.0)
            .radius(24.0)
            .fill(t.glass())
            .border(1.0, t.ink(0.08))
            .child(text(say("What it can access")).font(title_font(s, 17.0)).color(t.text))
            .child(
                row()
                    .w(pw - 36.0)
                    .gap(10.0)
                    .child(icon("shield", 20.0, ink))
                    .child(
                        col()
                            .grow(1.0)
                            .min_w(0.0)
                            .gap(2.0)
                            .child(text(p.label.clone()).font(font(14.0, 660.0)).color(ink))
                            .child(text(p.summary.clone()).font(font(12.5, 480.0)).color(t.muted).wrap().w((pw - 70.0).max(100.0))),
                    ),
            );

        for pi in &p.items {
            if pi.editable {
                let app_id = item.id.clone();
                let key = pi.key.clone();
                let next_on = !pi.active;
                card = card.child(render_toggle_row(
                    s,
                    format!("pm-{}", pi.key),
                    pw - 36.0,
                    pi.title.clone(),
                    pi.detail.clone(),
                    pi.active,
                    true,
                    move |s| s.toggle_permission(&app_id, &key, next_on),
                ));
            } else {
                card = card.child(
                    col()
                        .w(pw - 36.0)
                        .px(8.0)
                        .py(4.0)
                        .gap(1.0)
                        .child(text(pi.title.clone()).font(font(13.0, 580.0)).color(t.text).wrap().w(pw - 52.0))
                        .child(text(pi.detail.clone()).font(font(12.0, 460.0)).color(t.muted).wrap().w(pw - 52.0)),
                );
            }
        }

        if p.editable && p.has_changes {
            let app_id = item.id.clone();
            card = card.child(btn_both(
                s,
                "pm-reset",
                "restore",
                say("Reset to defaults"),
                say("Reset to defaults"),
                34.0,
                false,
                true,
                move |s, _| s.reset_permissions(&app_id),
            ));
        }
        Some(card)
    };

    if has_side {
        let mut side_col = col().w(side_w).gap(GUTTER);
        for n in make_notes(side_w) {
            side_col = side_col.child(n);
        }
        if let Some(pc) = make_perms_card(side_w) {
            side_col = side_col.child(pc);
        }
        body = body.child(row().w(room).gap(GUTTER).child(main_col).child(side_col));
    } else {
        body = body.child(main_col);
        if let Some(pc) = make_perms_card(room) {
            body = body.child(pc);
        }
    }

    // Similar apps
    if let Some(d) = d_opt && !d.similar.is_empty() {
        body = body.child(
            col()
                .w(room)
                .gap(10.0)
                .child(section_head(s, room, say("Similar apps"), String::new(), vec![]))
                .child(render_app_cards_grid(s, &d.similar, room, false)),
        );
    }

    wrap_scroll("st-entry-scroll", w, h, headroom, footroom, rim, body)
}

fn render_toggle_row(
    s: &App,
    key: impl Into<String>,
    w: f32,
    label: String,
    hint: String,
    on: bool,
    enabled: bool,
    toggle: impl Fn(&mut App) + 'static,
) -> El {
    let t = &s.theme;
    let mut txt = col()
        .grow(1.0)
        .min_w(0.0)
        .gap(1.0)
        .child(text(label).font(font(13.0, 560.0)).color(t.text).wrap().w((w - 66.0).max(80.0)));
    if !hint.is_empty() {
        txt = txt.child(text(hint).font(font(11.5, 460.0)).color(t.muted).wrap().w((w - 66.0).max(80.0)));
    }
    let knob_x = if on { 18.0 } else { 2.0 };
    let switch = el()
        .size(38.0, 22.0)
        .radius(11.0)
        .fill(if on { t.accent } else { t.ink(0.18) })
        .child(el().absolute(knob_x, 2.0).size(18.0, 18.0).radius(9.0).fill(Color::WHITE));

    let mut r = row()
        .key(key.into())
        .w(w)
        .px(8.0)
        .py(6.0)
        .gap(10.0)
        .radius(10.0)
        .center_y()
        .opacity(if enabled { 1.0 } else { 0.45 })
        .child(txt)
        .child(switch);
    if enabled {
        r = r
            .hover(t.ink(0.05))
            .cursor(Cursor::Pointer)
            .on_press(move |s: &mut App| toggle(s));
    }
    r
}

fn wrap_scroll(key: &'static str, w: f32, h: f32, headroom: f32, footroom: f32, rim: f32, body: El) -> El {
    col()
        .key(key)
        .absolute(0.0, 0.0)
        .size(w, h)
        .scroll(ScrollSpec::default())
        .child(el().w(w).shrink_by(0.0).pt(headroom).pb(footroom).px(rim).child(body))
}

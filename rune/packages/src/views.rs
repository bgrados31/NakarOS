//! Main Packages UI surfaces: Start hero cards & shelves, Archive Jar header + breakdown,
//! Cards & sticky List content views, Details InfoSheet, Create/Convert Options sheet, and JobIsland.
use crate::App;
use crate::dialogs::MenuItem;
use crate::model::{
    FORMATS, MakeupSlice, PackEntry, build_detail_card, build_makeup,
    format_date, format_label, format_line, human_size, jar_palette, kind_icon, kind_tint,
    kind_title, level_label, plural, split_label, split_short_label,
};
use nakar_kit::{
    blood,
    parts::{Button, GUTTER, blank, boxed, font, glass, icon, input, quiet, segments, title_font},
    words::{fill, say},
};
use rune::{Color, Cursor, El, Mods, ScrollSpec, SurfaceFit, Tx, col, edit_access, el, row, text};

pub fn render_main_area(
    s: &App,
    w: f32,
    h: f32,
    headroom: f32,
    footroom: f32,
    rim: f32,
    blocks: &[(String, Vec<PackEntry>)],
) -> El {
    let t = &s.theme;
    let inner_w = (w - 2.0 * rim).max(200.0);

    // Loading / error / empty states for Open and Make modes
    let total_items: usize = blocks.iter().map(|(_, items)| items.len()).sum();
    if s.mode != "home" && total_items == 0 {
        let wrap = col().w(w).h(h).pt(headroom).pb(footroom).px(rim).center();
        if s.pack_loading {
            return wrap.child(blank(s, "archive", say("Opening…"), String::new(), None));
        }
        if let Some((heading, body)) = s.pack_trouble() {
            let ic = if s.pack_error_code == "password" { "lock" } else { "archive" };
            let btn_lbl = if s.pack_error_code == "password" {
                say("Enter password")
            } else {
                say("Open another")
            };
            let is_pw = s.pack_error_code == "password";
            let btn = Button::word(btn_lbl).filled().go(s, "err-act", move |s, tx| {
                if is_pw {
                    s.open_password_prompt(false, tx);
                } else {
                    s.run_action("openPack", tx);
                }
            });
            return wrap.child(blank(s, ic, heading, body, Some(btn)));
        }
        if s.mode == "make" {
            let btn = Button::word(say("Choose files")).filled().go(s, "make-pick", |s, tx| {
                s.run_action("newPack", tx);
            });
            return wrap.child(blank(
                s,
                "archive",
                say("NOTHING TO COMPRESS"),
                say("Drop files or folders here, or choose them"),
                Some(btn),
            ));
        }
        let (title, sub) = if !s.query.trim().is_empty() {
            (say("NO RESULTS"), say("Nothing matches that name in the archive"))
        } else {
            (
                say("Empty folder"),
                if s.can_edit_pack() { say("Drop files here to add them") } else { String::new() },
            )
        };
        let ic = if !s.query.trim().is_empty() { "search" } else { "archive" };
        return wrap.child(blank(s, ic, title, sub, None));
    }

    let mut content = col().w(inner_w).shrink_by(0.0).gap(16.0);

    // Header (Start hero cards, Archive Jar + makeup, or Make Contents + estimate)
    if let Some(hdr) = render_head(s, inner_w) {
        content = content.child(hdr);
    }

    let list_mode = s.mode != "home" && s.prefs.view == "list";
    for (bi, (btitle, items)) in blocks.iter().enumerate() {
        let mut sec = col().key(format!("pblk-{bi}")).w(inner_w).gap(10.0);
        if !btitle.is_empty() {
            sec = sec.child(
                row()
                    .gap(8.0)
                    .center_y()
                    .child(text(btitle.clone()).font(title_font(s, 15.0)).color(t.text))
                    .child(text(items.len().to_string()).font(font(13.0, 520.0)).color(t.muted)),
            );
        }
        if list_mode {
            sec = sec.child(render_list(s, items, inner_w));
        } else {
            sec = sec.child(render_cards(s, items, inner_w));
        }
        content = content.child(sec);
    }

    // Drop target highlight when dragging files over the window
    let scroll_el = col()
        .key("pkg-scroll")
        .absolute(0.0, 0.0)
        .size(w, h)
        .scroll(ScrollSpec::default())
        .on_press(|s: &mut App| {
            s.sel.clear();
            s.menu = None;
        })
        .on_secondary_press(|s: &mut App, ev, _| {
            s.open_folder_menu(ev.x, ev.y);
        })
        .child(
            el().w(w)
                .shrink_by(0.0)
                .pt(headroom)
                .pb(footroom)
                .px(rim)
                .child(content),
        );

    scroll_el
}

fn render_head(s: &App, w: f32) -> Option<El> {
    let t = &s.theme;

    if s.mode == "home" {
        let cols = if w >= 520.0 { 2 } else { 1 };
        let cw = if cols == 2 { ((w - GUTTER) / 2.0).floor() } else { w };
        let ch = if cols == 2 { 140.0 } else { 92.0 };
        let open_card = render_hero_card(
            s,
            "hero-open",
            cw,
            ch,
            cols == 2,
            "archive",
            true,
            say("Open archive"),
            "ZIP, 7Z, RAR, TAR, ISO…".into(), // untranslated
            |s, tx| s.run_action("openPack", tx),
        );
        let comp_card = render_hero_card(
            s,
            "hero-make",
            cw,
            ch,
            cols == 2,
            "plus",
            false,
            say("Compress files"),
            say("Or drop them in this window"),
            move |s, _| {
                let wx = s.last_w.get();
                let x = if cols == 2 { (wx * 0.52).max(16.0) } else { 36.0 };
                let y = if cols == 2 { 190.0 } else { 248.0 };
                s.open_source_menu(x, y);
            },
        );
        return Some(if cols == 2 {
            row().w(w).gap(GUTTER).child(open_card).child(comp_card)
        } else {
            col().w(w).gap(GUTTER).child(open_card).child(comp_card)
        });
    }

    let show_card = (s.mode == "make" && !s.make.items.is_empty())
        || (s.mode == "open" && s.pack_info.is_some() && s.dir == "/" && s.query.trim().is_empty());
    if !show_card {
        return None;
    }

    let is_make = s.mode == "make";
    let seed = if is_make { s.make.name_edit.text.as_str() } else { s.pack_stem() };
    let hue = blood::pkgs_jar_hue(seed);
    let (c_a, c_b) = jar_palette(hue, t.dark);
    let fill_ratio = if let Some(job) = &s.job
        && job.total > 0
    {
        let lv = job.level();
        if is_make { 1.0 - 0.5 * lv } else { lv }
    } else if is_make {
        1.0
    } else {
        s.pack_info.as_ref().map_or(1.0, |i| i.ratio())
    }
    .clamp(0.08, 1.0);

    let makeup: Vec<MakeupSlice> = if w >= 720.0 {
        if is_make {
            build_makeup(&s.make.items)
        } else {
            let files: Vec<PackEntry> = s.pack_nodes.values().filter(|e| !e.is_dir).cloned().collect();
            build_makeup(&files)
        }
    } else {
        Vec::new()
    };

    let show_jar = w >= 320.0;
    let jar_w = 84.0f32;
    let jar_h = 96.0f32;
    let liquid_h = (jar_h * fill_ratio).clamp(10.0, jar_h);
    let jar_icon = if !is_make && s.pack_info.as_ref().is_some_and(|i| i.encrypted) {
        "lock" // untranslated
    } else {
        "archive" // untranslated
    };

    let jar = el()
        .size(jar_w, jar_h)
        .radius(18.0)
        .clip_rounded(18.0)
        .fill(t.ink(if t.dark { 0.08 } else { 0.05 }))
        .border(1.0, t.ink(0.14))
        .child(
            el().absolute(0.0, jar_h - liquid_h)
                .size(jar_w, liquid_h)
                .fill(c_a.alpha(if t.dark { 0.72 } else { 0.56 }))
                .child(
                    el().absolute(0.0, liquid_h * 0.45)
                        .size(jar_w, liquid_h * 0.55)
                        .fill(c_b.alpha(if t.dark { 0.52 } else { 0.45 })),
                ),
        )
        .child(
            el().absolute(0.0, 0.0)
                .size(jar_w, jar_h)
                .center()
                .child(icon(jar_icon, 32.0, if t.dark { Color::WHITE.alpha(0.9) } else { t.text.alpha(0.84) })),
        );

    let title_str = if is_make { say("Contents") } else { s.pack_stem().to_string() };
    let line1 = if is_make {
        s.make.summary()
    } else if let Some(i) = &s.pack_info {
        let mut parts = vec![
            i.format.to_ascii_uppercase(),
            plural(i.files, say("file"), say("files")),
        ];
        if i.folders > 0 {
            parts.push(plural(i.folders, say("folder"), say("folders")));
        }
        parts.join("  ·  ")
    } else {
        String::new()
    };
    let line2 = if is_make {
        if let Some(tot) = &s.make.total {
            fill("%1 free on disk", &[&human_size(tot.free)])
        } else {
            say("Counting…")
        }
    } else if let Some(i) = &s.pack_info {
        let pct = i.savings_pct();
        if pct >= 2 {
            fill(
                "%1 inside, %2 on disk: %3% smaller",
                &[&human_size(i.size), &human_size(i.packed), &pct.to_string()],
            )
        } else {
            fill("%1 inside, %2 on disk", &[&human_size(i.size), &human_size(i.packed)])
        }
    } else {
        String::new()
    };

    let mut info_col = col()
        .grow(1.0)
        .gap(3.0)
        .child(text(title_str).font(title_font(s, 23.0)).color(t.text).truncate())
        .child(text(line1).font(font(13.5, 580.0)).color(t.text).truncate())
        .child(text(line2).font(font(12.5, 480.0)).color(t.muted).truncate());

    if !is_make && let Some(i) = &s.pack_info {
        let mut badges: Vec<String> = Vec::new();
        if i.encrypted {
            badges.push(say("Password protected"));
        }
        if i.parts.len() > 1 {
            badges.push(fill("In %1 parts", &[&i.parts.len().to_string()]));
        }
        if !i.can_edit {
            badges.push(say("Extract-only"));
        }
        if !badges.is_empty() {
            let mut br = row().pt(3.0).gap(6.0).wrap();
            for b in badges {
                br = br.child(
                    el().h(22.0)
                        .px(9.0)
                        .radius(11.0)
                        .fill(t.accent.alpha(0.14))
                        .center()
                        .child(text(b).font(font(11.5, 620.0)).color(t.accent)),
                );
            }
            info_col = info_col.child(br);
        }
    }

    let mut body = row().w(w - 36.0).gap(18.0).center_y();
    if show_jar {
        body = body.child(jar);
    }
    body = body.child(info_col);

    if !makeup.is_empty() {
        let mw = (w * 0.40).min(420.0).max(220.0);
        let mut bar_row = row().w(mw).h(12.0).gap(3.0);
        let usable = (mw - 3.0 * (makeup.len().saturating_sub(1) as f32)).max(20.0);
        for sl in &makeup {
            let sw = (usable * sl.part).max(8.0);
            bar_row = bar_row.child(el().w(sw).h(12.0).radius(5.0).fill(kind_tint(sl.cat, false, t.dark)));
        }
        let leg_w = ((mw - 16.0) / 3.0).floor().max(64.0);
        let mut leg_wrap = row().w(mw).gap(8.0).wrap();
        for sl in &makeup {
            leg_wrap = leg_wrap.child(
                row()
                    .w(leg_w)
                    .gap(7.0)
                    .child(el().mt(4.0).size(9.0, 9.0).radius(4.5).fill(kind_tint(sl.cat, false, t.dark)))
                    .child(
                        col()
                            .grow(1.0)
                            .gap(1.0)
                            .child(text(kind_title(sl.cat)).font(font(12.5, 600.0)).color(t.text).truncate())
                            .child(text(human_size(sl.bytes)).font(font(11.5, 480.0)).color(t.muted).truncate()),
                    ),
            );
        }
        body = body.child(col().w(mw).gap(12.0).child(bar_row).child(leg_wrap));
    }

    Some(
        el().radius(24.0)
            .fill(t.glass())
            .border(1.0, t.ink(0.08))
            .w(w)
            .px(18.0)
            .py(18.0)
            .child(body),
    )
}

#[allow(clippy::too_many_arguments)]
fn render_hero_card(
    s: &App,
    key: &'static str,
    w: f32,
    h: f32,
    tall: bool,
    ic: &'static str,
    strong: bool,
    title: String,
    line: String,
    on_go: impl Fn(&mut App, &mut Tx) + 'static,
) -> El {
    let t = &s.theme;
    let spot = el()
        .size(48.0, 48.0)
        .radius(24.0)
        .fill(if strong { t.accent } else { t.accent.alpha(0.16) })
        .center()
        .child(icon(ic, 24.0, if strong { t.on_accent } else { t.accent }));

    let txt_col = col()
        .gap(2.0)
        .grow(1.0)
        .child(text(title).font(title_font(s, 18.0)).color(t.text).truncate())
        .child(text(line).font(font(13.0, 480.0)).color(t.muted).truncate());

    let inner = if tall {
        col()
            .size(w - 40.0, h - 36.0)
            .child(spot)
            .child(el().grow(1.0))
            .child(txt_col)
    } else {
        row()
            .size(w - 40.0, h - 28.0)
            .gap(16.0)
            .center_y()
            .child(spot)
            .child(txt_col)
    };

    el().radius(24.0)
        .fill(t.glass())
        .border(1.0, t.ink(0.08))
        .key(key)
        .size(w, h)
        .px(20.0)
        .py(if tall { 18.0 } else { 14.0 })
        .hover(t.ink(if t.dark { 0.08 } else { 0.05 }))
        .cursor(Cursor::Pointer)
        .on_press(move |s: &mut App, tx: &mut Tx| {
            on_go(s, tx);
        })
        .child(inner)
}

fn render_cards(s: &App, items: &[PackEntry], w: f32) -> El {
    let t = &s.theme;
    let want_w = (158.0 * s.prefs.zoom).clamp(112.0, 260.0);
    let (cols, cw_f32, _) = blood::files_columns_layout(w as f64, want_w, GUTTER as f64);
    let cols = cols.max(1);
    let cw = cw_f32.floor().max(100.0);
    let ch = if s.mode == "home" { 154.0 } else { (cw * 0.98).clamp(124.0, 210.0) };
    let art_h = (ch - 58.0).max(58.0);

    let mut grid = col().w(w).gap(GUTTER);
    for chunk in items.chunks(cols) {
        let mut r = row().w(w).gap(GUTTER);
        for e in chunk {
            let sel = s.sel.contains(&e.path);
            let tint = kind_tint(e.cat, e.is_dir, t.dark);
            let thumb = if s.mode == "open" {
                s.inside_thumbs.get(&e.path).cloned()
            } else {
                None
            };

            let art = if let Some(tp) = thumb
                && let Some(px) = s.kit.pictures.contain(&tp, cw - 24.0, art_h)
            {
                el().size(cw - 24.0, art_h)
                    .radius(10.0)
                    .clip_rounded(10.0)
                    .fill(t.ink(0.05))
                    .center()
                    .child(el().size(cw - 24.0, art_h).pixels_fit(&px, SurfaceFit::Fit))
            } else {
                let mut badge = el()
                    .size(52.0, 52.0)
                    .radius(15.0)
                    .fill(tint.alpha(if t.dark { 0.22 } else { 0.14 }))
                    .center()
                    .child(icon(kind_icon(e.cat, e.is_dir), 28.0, tint));
                if e.locked {
                    badge = badge.child(
                        el().absolute(34.0, 34.0)
                            .size(18.0, 18.0)
                            .radius(9.0)
                            .fill(t.panel)
                            .center()
                            .child(icon("lock", 11.0, t.accent)),
                    );
                }
                el().size(cw - 24.0, art_h).center().child(badge)
            };

            let sub_txt = if s.mode == "home" {
                if e.meta.is_empty() { human_size(e.size) } else { format!("{} · {}", e.meta, human_size(e.size)) }
            } else if e.is_dir {
                e.meta.clone()
            } else {
                human_size(e.size)
            };

            let e_click = e.clone();
            let e_ctrl = e.clone();
            let e_shift = e.clone();
            let e_menu = e.clone();
            r = r.child(
                el().key(format!("pc-{}", e.path))
                    .size(cw, ch)
                    .px(12.0)
                    .py(10.0)
                    .radius(18.0)
                    .fill(if sel {
                        t.accent.alpha(if t.dark { 0.22 } else { 0.14 })
                    } else {
                        t.panel.alpha(if t.dark { 0.72 } else { 0.68 })
                    })
                    .hover(if sel {
                        t.accent.alpha(if t.dark { 0.26 } else { 0.18 })
                    } else {
                        t.ink(if t.dark { 0.09 } else { 0.06 })
                    })
                    .border(1.0, if sel { t.accent.alpha(0.7) } else { t.ink(0.08) })
                    .cursor(Cursor::Pointer)
                    .on_press(move |s: &mut App, tx: &mut Tx| {
                        s.on_entry_click(&e_click, false, false, tx);
                    })
                    .on_press_with(Mods::CTRL, move |s: &mut App, tx: &mut Tx| {
                        s.on_entry_click(&e_ctrl, true, false, tx);
                    })
                    .on_press_with(Mods::SHIFT, move |s: &mut App, tx: &mut Tx| {
                        s.on_entry_click(&e_shift, false, true, tx);
                    })
                    .on_secondary_press(move |s: &mut App, ev, _| {
                        s.on_entry_menu(&e_menu, ev.x, ev.y);
                    })
                    .child(
                        col()
                            .w(cw - 24.0)
                            .gap(4.0)
                            .items_center()
                            .child(art)
                            .child(
                                text(e.name.clone())
                                    .font(font(13.0, 580.0))
                                    .color(t.text)
                                    .truncate()
                                    .w(cw - 24.0),
                            )
                            .child(
                                text(sub_txt)
                                    .font(font(11.5, 480.0))
                                    .color(t.muted)
                                    .truncate()
                                    .w(cw - 24.0),
                            ),
                    ),
            );
        }
        grid = grid.child(r);
    }
    grid
}

fn render_list(s: &App, items: &[PackEntry], w: f32) -> El {
    let t = &s.theme;
    let cols = blood::files_list_columns(w as f64);
    let mut table = col().w(w).gap(2.0);

    // Sticky-style translucent header row
    let hdr_btn = |label: String, key: &'static str, col_w: f32| -> El {
        let active = s.prefs.sort.starts_with(key);
        let arrow = if active {
            if s.prefs.sort.ends_with("-desc") { " ↓" } else { " ↑" }
        } else {
            ""
        };
        let mut cell = el()
            .h(32.0)
            .px(6.0)
            .radius(8.0)
            .hover(t.ink(0.06))
            .cursor(Cursor::Pointer)
            .on_press(move |s: &mut App| s.sort_by_column(key))
            .child(
                text(format!("{label}{arrow}"))
                    .font(font(12.0, if active { 640.0 } else { 560.0 }))
                    .color(if active { t.accent } else { t.muted })
                    .truncate(),
            );
        if col_w > 0.0 {
            cell = cell.w(col_w);
        } else {
            cell = cell.grow(1.0);
        }
        cell
    };

    let mut hdr = row()
        .w(w)
        .h(34.0)
        .px(12.0)
        .gap(8.0)
        .center_y()
        .radius(12.0)
        .fill(t.panel.alpha(if t.dark { 0.85 } else { 0.8 }))
        .border(1.0, t.ink(0.08))
        .child(hdr_btn(say("Name"), "name", 0.0));
    if cols.show_date {
        hdr = hdr.child(hdr_btn(say("Date"), "date", cols.date_w as f32));
    }
    if cols.show_type {
        hdr = hdr.child(hdr_btn(say("Type"), "type", cols.type_w as f32));
    }
    if cols.show_size {
        hdr = hdr.child(hdr_btn(say("Size"), "size", cols.size_w as f32));
    }
    table = table.child(hdr);

    for e in items {
        let sel = s.sel.contains(&e.path);
        let tint = kind_tint(e.cat, e.is_dir, t.dark);
        let e_click = e.clone();
        let e_ctrl = e.clone();
        let e_shift = e.clone();
        let e_menu = e.clone();

        let mut r = row()
            .key(format!("pr-{}", e.path))
            .w(w)
            .h(42.0)
            .px(12.0)
            .gap(10.0)
            .center_y()
            .radius(12.0)
            .fill(if sel {
                t.accent.alpha(if t.dark { 0.22 } else { 0.14 })
            } else {
                Color::TRANSPARENT
            })
            .hover(if sel {
                t.accent.alpha(if t.dark { 0.26 } else { 0.18 })
            } else {
                t.ink(0.06)
            })
            .border(1.0, if sel { t.accent.alpha(0.6) } else { Color::TRANSPARENT })
            .cursor(Cursor::Pointer)
            .on_press(move |s: &mut App, tx: &mut Tx| {
                s.on_entry_click(&e_click, false, false, tx);
            })
            .on_press_with(Mods::CTRL, move |s: &mut App, tx: &mut Tx| {
                s.on_entry_click(&e_ctrl, true, false, tx);
            })
            .on_press_with(Mods::SHIFT, move |s: &mut App, tx: &mut Tx| {
                s.on_entry_click(&e_shift, false, true, tx);
            })
            .on_secondary_press(move |s: &mut App, ev, _| {
                s.on_entry_menu(&e_menu, ev.x, ev.y);
            })
            .child(
                el().size(28.0, 28.0)
                    .radius(8.0)
                    .fill(tint.alpha(if t.dark { 0.2 } else { 0.13 }))
                    .center()
                    .child(icon(kind_icon(e.cat, e.is_dir), 16.0, tint)),
            )
            .child(
                row()
                    .grow(1.0)
                    .gap(6.0)
                    .center_y()
                    .child(text(e.name.clone()).font(font(13.5, 540.0)).color(t.text).truncate())
                    .child(if e.locked { icon("lock", 13.0, t.accent) } else { el() }),
            );

        if cols.show_date {
            r = r.child(
                text(format_date(e.mtime))
                    .font(font(12.5, 480.0))
                    .color(t.muted)
                    .w(cols.date_w as f32)
                    .truncate(),
            );
        }
        if cols.show_type {
            let typ = if e.is_dir { say("Folder") } else { e.suffix.to_ascii_uppercase() };
            r = r.child(
                text(typ)
                    .font(font(12.5, 480.0))
                    .color(t.muted)
                    .w(cols.type_w as f32)
                    .truncate(),
            );
        }
        if cols.show_size {
            let sz = if e.is_dir {
                if e.bytes > 0 { human_size(e.bytes) } else { plural(e.holds, say("file"), say("files")) }
            } else {
                human_size(e.size)
            };
            r = r.child(
                text(sz)
                    .font(font(12.5, 500.0))
                    .color(t.muted)
                    .w(cols.size_w as f32)
                    .truncate(),
            );
        }
        table = table.child(r);
    }

    table
}

pub fn render_details_sheet(s: &App, x: f32, y: f32, w: f32, h: f32) -> El {
    let t = &s.theme;
    let selected = s.selected_entries();
    let d = build_detail_card(
        &s.pack_file,
        &s.dir,
        &s.query,
        s.pack_info.as_ref(),
        &s.pack_nodes,
        &selected,
        &s.inside_thumbs,
        t.dark,
    );
    let inner_w = w - 28.0;

    let preview = if let Some(tp) = &d.thumb_path
        && let Some(px) = s.kit.pictures.contain(tp, inner_w, 130.0)
    {
        el().size(inner_w, 130.0)
            .radius(14.0)
            .clip_rounded(14.0)
            .fill(t.ink(0.05))
            .center()
            .child(el().size(inner_w, 130.0).pixels_fit(&px, SurfaceFit::Fit))
    } else {
        el().size(inner_w, 86.0)
            .radius(16.0)
            .fill(d.tint.alpha(if t.dark { 0.16 } else { 0.11 }))
            .center()
            .child(icon(d.icon, 36.0, d.tint))
    };

    let mut content = col()
        .w(inner_w)
        .shrink_by(0.0)
        .gap(10.0)
        .child(text(d.heading).font(font(11.5, 680.0)).color(t.muted))
        .child(preview)
        .child(text(d.title).font(title_font(s, 17.0)).color(t.text).truncate().w(inner_w));
    if !d.sub.is_empty() {
        content = content.child(text(d.sub).font(font(12.5, 500.0)).color(t.muted).truncate().w(inner_w));
    }

    if d.first.is_some() || d.second.is_some() {
        let mut acts = row().w(inner_w).gap(8.0).pt(2.0);
        if let Some((lbl, act)) = d.first {
            acts = acts.child(
                Button::word(lbl)
                    .filled()
                    .go(s, "det-1", move |s, tx| s.run_action(act, tx)),
            );
        }
        if let Some((lbl, act)) = d.second {
            acts = acts.child(
                Button::word(lbl)
                    .go(s, "det-2", move |s, tx| s.run_action(act, tx)),
            );
        }
        content = content.child(acts);
    }

    if !d.rows.is_empty() {
        content = content.child(el().w(inner_w).h(1.0).my(2.0).fill(t.ink(0.1)));
        let mut tbl = col().w(inner_w).gap(7.0);
        for (k, v) in d.rows {
            tbl = tbl.child(
                row()
                    .w(inner_w)
                    .gap(8.0)
                    .center_y()
                    .child(text(k).font(font(11.5, 620.0)).color(t.muted).w(104.0).truncate())
                    .child(text(v).font(font(12.5, 540.0)).color(t.text).truncate().grow(1.0)),
            );
        }
        content = content.child(tbl);
    }

    glass(t, 24.0, 0.86)
        .key("pkg-details")
        .absolute(x, y)
        .size(w, h)
        .padding(14.0)
        .child(col().size(inner_w, (h - 28.0).max(40.0)).scroll(ScrollSpec::default()).child(content))
}

pub fn render_options_sheet(s: &App, x: f32, y: f32, w: f32, h: f32, closable: bool) -> El {
    let t = &s.theme;
    let m = &s.make;
    let caps = m.caps();
    let several = m.several(s.converting);
    let inner_w = w - 28.0;

    let mut hdr = row()
        .w(inner_w)
        .h(34.0)
        .center_y()
        .child(
            text(if s.converting { say("Save as another format") } else { say("New archive") })
                .font(title_font(s, 18.0))
                .color(t.text)
                .truncate()
                .grow(1.0),
        );
    if closable {
        hdr = hdr.child(Button::sign("close", say("Close  ·  Esc")).size(32.0).go(s, "opt-close", |s, _| {
            s.options_open = false;
            if s.converting {
                s.converting = false;
            }
        }));
    }

    // Name field with .format suffix
    let name_box = row()
        .w(inner_w)
        .gap(6.0)
        .center_y()
        .opacity(if several { 0.42 } else { 1.0 })
        .child(
            boxed(
                t,
                "",
                input(t, "pkg-make-name", &m.name_edit, &say("Archive"), false)
                    .on_submit(|s: &mut App, tx: &mut Tx| s.run_action("create", tx))
                    .on_edit(edit_access(|s: &mut App| &mut s.make.name_edit)),
            )
            .grow(1.0),
        )
        .child(
            el().h(36.0)
                .px(10.0)
                .radius(10.0)
                .fill(t.ink(0.06))
                .center()
                .child(text(format!(".{}", m.format)).font(font(12.5, 600.0)).color(t.muted)),
        );

    // Format segments: ZIP | 7Z | TAR...
    let tar_lbl = if caps.is_tar { format_label(&m.format) } else { "TAR" }; // untranslated
    let cur_seg = if caps.is_tar { "tar" } else if m.format == "7z" { "7z" } else { "zip" }; // untranslated
    let fmt_segs = segments(
        s,
        "pkg-fmt",
        cur_seg,
        vec![
            ("zip".into(), "ZIP".into()),     // untranslated
            ("7z".into(), "7Z".into()),       // untranslated
            ("tar".into(), tar_lbl.into()),   // untranslated
        ],
        |s: &mut App, id| match id {
            "zip" => s.set_make_format("zip"), // untranslated
            "7z" => s.set_make_format("7z"),   // untranslated
            _ => {
                let items: Vec<MenuItem> = FORMATS[2..]
                    .iter()
                    .map(|(fid, lbl)| {
                        MenuItem::act(format!("{lbl}  ·  {}", format_line(fid)), "", format!("format:{fid}"))
                            .on(s.make.format == *fid)
                    })
                    .collect();
                let wx = s.last_w.get();
                s.open_menu_at((wx - 280.0).max(16.0), 260.0, items);
            }
        },
    );

    let mut content = col()
        .w(inner_w)
        .shrink_by(0.0)
        .gap(10.0)
        .child(hdr)
        .child(quiet(t, say("Name")))
        .child(name_box)
        .child(quiet(t, say("Format")))
        .child(fmt_segs)
        .child(text(format_line(&m.format)).font(font(12.0, 480.0)).color(t.muted).w(inner_w));

    // Compression level (1..5)
    if caps.can_level {
        let lv = m.level.clamp(1, 5);
        let mut dots = row().w(inner_w).h(28.0).gap(4.0).center_y();
        for step in 1..=5 {
            let on = step <= lv;
            let active = step == lv;
            dots = dots.child(
                el().key(format!("lv-{step}"))
                    .grow(1.0)
                    .h(10.0)
                    .radius(5.0)
                    .fill(if on { t.accent.alpha(if active { 1.0 } else { 0.65 }) } else { t.ink(0.12) })
                    .hover(t.accent.alpha(0.85))
                    .cursor(Cursor::Pointer)
                    .on_press(move |s: &mut App| s.make.level = step),
            );
        }
        content = content.child(
            col()
                .w(inner_w)
                .gap(4.0)
                .child(
                    row()
                        .w(inner_w)
                        .center_y()
                        .child(text(say("Size")).font(font(13.0, 580.0)).color(t.text).grow(1.0))
                        .child(text(level_label(lv)).font(font(13.0, 620.0)).color(t.accent)),
                )
                .child(dots),
        );
    }

    // Password (ZIP & 7Z)
    if caps.can_password {
        let mut pw_row = row()
            .w(inner_w)
            .gap(6.0)
            .center_y()
            .child(
                boxed(
                    t,
                    "lock",
                    input(t, "pkg-make-pw", &m.password_edit, &say("No password"), !m.password_seen)
                        .on_submit(|s: &mut App, tx: &mut Tx| s.run_action("create", tx))
                        .on_edit(edit_access(|s: &mut App| &mut s.make.password_edit)),
                )
                .grow(1.0),
            );
        let has_pw = !m.password_edit.text.is_empty();
        let eye_btn = if has_pw {
            Button::sign("eye", if m.password_seen { say("Hide") } else { say("Show it") })
                .size(34.0)
                .on(m.password_seen)
                .go(s, "pw-eye", |s, _| s.make.password_seen = !s.make.password_seen)
        } else {
            el().size(34.0, 34.0).center().opacity(0.32).child(icon("eye", 17.0, t.muted))
        };
        pw_row = pw_row.child(eye_btn);

        content = content.child(quiet(t, say("Password"))).child(pw_row);
        if caps.is_7z && has_pw {
            content = content.child(render_toggle_row(
                s,
                "opt-enc-names",
                inner_w,
                say("Encrypt file names too"),
                say("Contents are hidden without the password"),
                m.encrypt_names,
                |s| s.make.encrypt_names = !s.make.encrypt_names,
            ));
        }
    }

    content = content.child(el().w(inner_w).h(1.0).my(2.0).fill(t.ink(0.1)));

    // Split into volumes (ZIP & 7Z)
    if caps.can_split {
        content = content.child(
            row()
                .key("opt-split")
                .w(inner_w)
                .h(38.0)
                .px(8.0)
                .radius(10.0)
                .hover(t.ink(0.06))
                .center_y()
                .cursor(Cursor::Pointer)
                .on_press(|s: &mut App| {
                    let items: Vec<MenuItem> = crate::model::SPLITS
                        .iter()
                        .map(|&mb| MenuItem::act(split_label(mb), "", format!("split:{mb}")).on(s.make.split == mb))
                        .collect();
                    let wx = s.last_w.get();
                    s.open_menu_at((wx - 280.0).max(16.0), 420.0, items);
                })
                .child(text(say("Split into volumes")).font(font(13.0, 560.0)).color(t.text).grow(1.0))
                .child(text(split_short_label(m.split)).font(font(12.5, 580.0)).color(t.accent)),
        );
    }

    if !s.converting && m.items.len() > 1 {
        content = content.child(render_toggle_row(
            s,
            "opt-sep",
            inner_w,
            say("One archive per item"),
            String::new(),
            m.separate,
            |s| s.make.separate = !s.make.separate,
        ));
    }

    if caps.is_7z {
        content = content.child(render_toggle_row(
            s,
            "opt-solid",
            inner_w,
            say("Solid compression"),
            say("Smaller size, but extracting a single file is slower"),
            m.solid,
            |s| s.make.solid = !s.make.solid,
        ));
    }

    if !s.converting {
        content = content.child(render_toggle_row(
            s,
            "opt-junk",
            inner_w,
            say("Skip junk files"),
            say("Junk files from other systems, like Thumbs.db"),
            m.junk,
            |s| {
                s.make.junk = !s.make.junk;
                s.measure_make();
            },
        ));
    }

    content = content.child(render_toggle_row(
        s,
        "opt-verify",
        inner_w,
        say("Verify when done"),
        String::new(),
        m.verify,
        |s| s.make.verify = !s.make.verify,
    ));

    content = content.child(render_toggle_row(
        s,
        "opt-trash",
        inner_w,
        if s.converting { say("Move original to Trash") } else { say("Move originals to Trash") },
        String::new(),
        m.trash_after,
        |s| s.make.trash_after = !s.make.trash_after,
    ));

    glass(t, 24.0, if t.dark { 0.88 } else { 0.84 })
        .key("pkg-options")
        .absolute(x, y)
        .size(w, h)
        .padding(14.0)
        .on_press(|_: &mut App| {})
        .child(col().size(inner_w, (h - 28.0).max(40.0)).scroll(ScrollSpec::default()).child(content))
}

fn render_toggle_row(
    s: &App,
    key: &'static str,
    w: f32,
    label: String,
    hint: String,
    on: bool,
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
        .child(
            el().absolute(knob_x, 2.0)
                .size(18.0, 18.0)
                .radius(9.0)
                .fill(Color::WHITE),
        );

    row()
        .key(key)
        .w(w)
        .px(8.0)
        .py(6.0)
        .gap(10.0)
        .radius(10.0)
        .hover(t.ink(0.06))
        .center_y()
        .cursor(Cursor::Pointer)
        .on_press(move |s: &mut App| toggle(s))
        .child(txt)
        .child(switch)
}

pub fn render_job_island(s: &App, area_w: f32, h: f32, rim: f32) -> Option<El> {
    let t = &s.theme;
    if s.quick.open {
        return None;
    }

    if let Some(job) = &s.job
        && job.shown
    {
        let iw = 460.0f32.min((area_w - 2.0 * rim).max(240.0));
        let ih = 58.0f32;
        let ix = ((area_w - iw) * 0.5).max(rim);
        let iy = h - ih - rim;
        let lv = job.level();
        let fill_w = (iw - 8.0) * lv;
        let heading = if lv > 0.0 {
            format!("{}  ·  {}", job.word(), fill("%1%", &[&((lv * 100.0).floor() as i32).to_string()]))
        } else {
            format!("{}…", job.word())
        };

        return Some(
            glass(t, 28.0, 0.92)
                .key("pkg-job-working")
                .absolute(ix, iy)
                .size(iw, ih)
                .shadow(6.0, 22.0, Color::BLACK.alpha(if t.dark { 0.45 } else { 0.16 }))
                .child(if fill_w > 4.0 {
                    el().absolute(4.0, 4.0)
                        .size(fill_w, ih - 8.0)
                        .radius((ih - 8.0) * 0.5)
                        .fill(t.accent.alpha(0.32))
                } else {
                    el()
                })
                .child(
                    row()
                        .absolute(0.0, 0.0)
                        .size(iw, ih)
                        .px(18.0)
                        .gap(10.0)
                        .center_y()
                        .child(
                            col()
                                .grow(1.0)
                                .gap(1.0)
                                .child(text(heading).font(font(14.0, 640.0)).color(t.text).truncate())
                                .child(text(job.detail()).font(font(12.0, 480.0)).color(t.muted).truncate()),
                        )
                        .child(if job.cancelling {
                            el().size(36.0, 36.0).center().opacity(0.35).child(icon("close", 17.0, t.muted))
                        } else {
                            Button::sign("close", say("Cancel  ·  Esc"))
                                .go(s, "job-cancel", |s, tx| s.run_action("cancel", tx))
                        }),
                ),
        );
    }

    if let Some(last) = &s.last_result
        && s.job.is_none()
    {
        let compact = area_w < 560.0;
        let max_w = (area_w - 2.0 * rim).max(220.0);
        let ih = 48.0f32;
        let iy = h - ih - rim;

        let mut bar = row()
            .h(ih)
            .px(8.0)
            .gap(6.0)
            .center_y()
            .child(
                el().size(28.0, 28.0)
                    .radius(14.0)
                    .fill(t.accent.alpha(0.18))
                    .center()
                    .child(icon("check", 16.0, t.accent)),
            )
            .child(
                text(last.text.clone())
                    .font(font(13.5, 600.0))
                    .color(t.text)
                    .truncate()
                    .max_w((max_w - if compact { 160.0 } else { 320.0 }).max(80.0)),
            );

        if last.open {
            bar = bar.child(if compact {
                Button::sign("archive", say("Open it")).go(s, "last-open", |s, tx| s.run_action("openLast", tx))
            } else {
                Button::word(say("Open it")).go(s, "last-open", |s, tx| s.run_action("openLast", tx))
            });
        }
        if !last.path.is_empty() {
            bar = bar.child(if compact {
                Button::sign("folder", say("Show in folder")).filled().go(s, "last-rev", |s, tx| s.run_action("reveal", tx))
            } else {
                Button::word(say("Show in folder")).filled().go(s, "last-rev", |s, tx| s.run_action("reveal", tx))
            });
        }
        bar = bar.child(Button::sign("close", say("Dismiss")).go(s, "last-done", |s, tx| s.run_action("done", tx)));

        return Some(
            row().key("pkg-job-done-wrap")
                .absolute(0.0, iy)
                .w(area_w)
                .h(ih)
                .justify_center()
                .child(
                    glass(t, 24.0, 0.92)
                        .shadow(6.0, 22.0, Color::BLACK.alpha(if t.dark { 0.45 } else { 0.16 }))
                        .child(bar),
                ),
        );
    }

    None
}

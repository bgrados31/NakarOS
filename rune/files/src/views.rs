//! Main file area (Start page, Icon view, List view with sticky header, Miller Columns view),
//! right-hand InfoSheet, and floating bottom islands (search filters, clipboard tray,
//! selection ActionBar, and Picker bar).
use crate::App;
use crate::model::{
    DriveInfo, FileEntry, ListingGroup, build_detail_card, date_filter_label, format_when,
    human_size, kind_one, kind_tint_for, kind_title, parent_dir, plural_copied, plural_copied_items,
    plural_files, plural_results, plural_selected, plural_to_move,
};
use nakar_kit::{
    blood,
    parts::{Button, GUTTER, RIM, font, glass, icon, quiet, title_font},
    words::{fill, say},
};
use rune::{
    Color, Cursor, El, Mods, ScrollSpec, SurfaceFit, Tx, col, edit_access, el, row, text,
};

pub const TOP_UNDER: f32 = 44.0 + 2.0 * RIM;

pub fn entry_art(s: &App, e: &FileEntry, size: f32) -> El {
    let t = &s.theme;
    if let Some(px) = s.entry_thumb(e, size, size) {
        return el()
            .size(size, size)
            .radius((size * 0.16).clamp(6.0, 14.0))
            .clip_rounded((size * 0.16).clamp(6.0, 14.0))
            .fill(t.ink(0.06))
            .child(
                el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .pixels_fit(&px, SurfaceFit::Fill),
            );
    }
    let tint = if e.broken { t.danger } else { kind_tint_for(e.cat, &e.suffix, t.dark) };
    let r = (size * 0.22).clamp(6.0, 16.0);
    let mut box_el = el()
        .size(size, size)
        .radius(r)
        .fill(tint.alpha(if t.dark { 0.20 } else { 0.16 }))
        .border(1.0, tint.alpha(if t.dark { 0.34 } else { 0.28 }))
        .center()
        .child(icon(e.icon, (size * 0.50).clamp(13.0, 44.0), tint));
    if !e.is_dir && !e.broken && !e.suffix.is_empty() && e.suffix.len() <= 4 && size >= 44.0 {
        box_el = box_el.child(
            el().absolute(size - 6.0 - (e.suffix.len() as f32 * 6.5 + 8.0), size - 18.0)
                .px(4.0)
                .h(14.0)
                .radius(4.0)
                .fill(tint)
                .center()
                .child(
                    text(e.suffix.to_uppercase())
                        .font(font(8.5, 720.0))
                        .color(if tint.contrast(Color::WHITE) > 3.2 { Color::WHITE } else { Color::BLACK }),
                ),
        );
    }
    box_el
}

pub fn render_main_area(
    s: &App,
    area_x: f32,
    area_y: f32,
    area_w: f32,
    area_h: f32,
    groups: &[ListingGroup],
    headroom: f32,
    footroom: f32,
) -> El {
    let rim = if area_w < 620.0 { 10.0 } else { RIM };
    let mode = s.effective_view_mode(area_w);
    let content_w = (area_w - 2.0 * rim).max(80.0);

    // Column view wraps parent trail columns + active folder inside one glass slab
    if mode == "columns" {
        return render_columns_view(s, area_x, area_y, area_w, area_h, rim, headroom, footroom, groups);
    }

    let mut inner = col().w(content_w).shrink_by(0.0).pt(headroom).pb(footroom);
    if s.in_start() {
        inner = inner.child(render_start_sections(s, content_w));
    }

    let flat_total: usize = groups.iter().map(|g| g.items.len()).sum();
    if flat_total == 0 && !s.in_start() {
        return el()
            .key("files-empty-wrap")
            .absolute(area_x, area_y)
            .size(area_w, area_h)
            .pt(headroom)
            .pb(footroom)
            .center()
            .child(render_empty_state(s));
    }

    if mode == "list" && flat_total > 0 {
        inner = inner.child(render_list_view(s, content_w, groups));
    } else if flat_total > 0 {
        inner = inner.child(render_cards_view(s, content_w, groups));
    }

    el().key("files-area")
        .absolute(area_x, area_y)
        .size(area_w, area_h)
        .child(
            col()
                .key("files-scroll")
                .size(area_w, area_h)
                .px(rim)
                .scroll(ScrollSpec::default())
                .on_secondary_press(|s: &mut App, ev, _| {
                    s.open_folder_menu(ev.x, ev.y);
                })
                .on_press(|s: &mut App| {
                    if !s.picker.active() {
                        s.sel.clear();
                    }
                })
                .child(inner),
        )
        .children((mode == "list" && !s.in_start() && flat_total > 0).then(|| {
            // Sticky list header bar aligned with slab columns
            render_list_head(s, rim, headroom, content_w)
        }))
}

fn render_empty_state(s: &App) -> El {
    let t = &s.theme;
    let (title, body, ic) = if !s.readable {
        (say("NO PERMISSION"), say("You don't have permission to view this folder"), "eye")
    } else if !s.query.is_empty() {
        if s.searching > 0 {
            (
                say("SEARCHING…"),
                fill("Searching for \"%1\", including subfolders", &[&s.query]),
                "search",
            )
        } else {
            (
                say("NO RESULTS"),
                fill("Nothing matches \"%1\"", &[&s.query]),
                "search",
            )
        }
    } else if s.in_trash() {
        (say("TRASH IS EMPTY"), say("Items you delete will appear here"), "trash")
    } else if s.dir == crate::model::VIRTUAL_RECENT || s.in_start() {
        (say("NOTHING RECENT"), say("Files you open will appear here"), "clock")
    } else if s.dir == crate::model::VIRTUAL_STARRED {
        (
            say("NOTHING STARRED"),
            say("Right-click a file → Star, or drag it to \"Starred\""),
            "starLine",
        )
    } else {
        (
            say("Empty folder"),
            say("Drop something here, or right-click to create a folder"),
            s.places.icon(&s.dir),
        )
    };
    let mut c = col()
        .w(360.0)
        .gap(10.0)
        .center()
        .child(icon(ic, 56.0, t.muted.alpha(0.55)))
        .child(text(title).font(title_font(s, 20.0)).color(t.text))
        .child(text(body).font(font(13.5, 500.0)).color(t.muted).wrap());
    if s.writable() && s.query.is_empty() {
        c = c.child(
            el().pt(6.0).child(
                Button::word(say("New folder"))
                    .size(38.0)
                    .filled()
                    .go(s, "empty-mkdir", |s, tx| s.open_mkdir_prompt(tx)),
            ),
        );
    }
    c
}

fn render_start_sections(s: &App, content_w: f32) -> El {
    let t = &s.theme;
    let zoom = s.prefs.zoom.clamp(0.7, 1.8) as f32;
    let icon_sz = (88.0 * zoom).min((content_w - 24.0).max(40.0)).round();
    let half = ((content_w - GUTTER) * 0.5).floor();
    let want = (icon_sz + 72.0).min(if icon_sz + 24.0 <= half { half } else { content_w });
    let (n_cols, cell_w, gap) = blood::files_columns_layout(content_w as f64, want as f64, GUTTER as f64);

    let unit = if cell_w >= 132.0 { 1 } else { n_cols.min(2) };
    let place_cols = (n_cols / unit).max(1);
    let place_w = cell_w * unit as f32 + gap * (unit.saturating_sub(1) as f32);

    let mut places_list = s.places.standard_list();
    if !places_list.is_empty() {
        places_list.remove(0); // Home folder already sits in sidebar; Start matches QML `.slice(1)`
    }
    for f in &s.places.favorites {
        places_list.push(f.clone());
    }

    let mut out = col().w(content_w).shrink_by(0.0).gap(GUTTER);
    out = out.child(section_head(t, say("Your places"), 0, false));

    let mut idx = 0;
    while idx < places_list.len() {
        let mut r = row().w(content_w).gap(gap);
        for c in 0..place_cols {
            if let Some(p) = places_list.get(idx + c) {
                let p_open = p.path.clone();
                let p_mid = p.path.clone();
                let p_menu = p.path.clone();
                let sz = if place_w < 150.0 { 36.0 } else { 44.0 };
                let fe = FileEntry::make(p.label.clone(), p.path.clone(), true, 0, 0);
                r = r.child(
                    row()
                        .key(format!("st-p-{}", idx + c))
                        .size(place_w, 72.0)
                        .px(if place_w < 150.0 { 10.0 } else { 12.0 })
                        .gap(if place_w < 150.0 { 8.0 } else { 10.0 })
                        .center_y()
                        .radius(20.0)
                        .fill(t.ink(0.05))
                        .border(1.0, t.ink(0.08))
                        .hover(t.ink(0.09))
                        .cursor(Cursor::Pointer)
                        .on_press(move |s: &mut App, tx: &mut Tx| s.navigate(&p_open, false, tx))
                        .on_middle_press(move |s: &mut App, tx: &mut Tx| s.new_tab(&p_mid, tx))
                        .on_secondary_press(move |s: &mut App, ev, _| {
                            s.open_place_menu(&p_menu, ev.x, ev.y);
                        })
                        .child(entry_art(s, &fe, sz))
                        .child(
                            text(p.label.clone())
                                .font(font(if place_w < 170.0 { 13.0 } else { 14.0 }, 620.0))
                                .color(t.text)
                                .truncate()
                                .grow(1.0),
                        ),
                );
            } else {
                r = r.child(el().size(place_w, 1.0));
            }
        }
        out = out.child(r);
        idx += place_cols;
    }

    if !s.drives.is_empty() {
        out = out.child(el().h(12.0));
        out = out.child(section_head(t, say("Drives"), 0, false));
        let pair = n_cols.min(((272.0 / (cell_w + GUTTER)).ceil() as usize).max(1));
        let abreast = (n_cols / pair).max(1);
        let share = if s.drives.len() > abreast {
            ((content_w - (abreast - 1) as f32 * GUTTER) / abreast as f32).floor().max(120.0)
        } else {
            cell_w * pair as f32 + gap * (pair.saturating_sub(1) as f32)
        };
        let d_gap = if abreast > 1 && s.drives.len() > abreast {
            (content_w - abreast as f32 * share) / (abreast - 1) as f32
        } else {
            gap
        };
        let mut di = 0;
        while di < s.drives.len() {
            let mut r = row().w(content_w).gap(d_gap);
            for c in 0..abreast {
                if let Some(d) = s.drives.get(di + c) {
                    r = r.child(render_drive_card(s, di + c, d, share));
                } else {
                    r = r.child(el().size(share, 1.0));
                }
            }
            out = out.child(r);
            di += abreast;
        }
    }

    out.child(el().h(12.0))
}

fn render_drive_card(s: &App, idx: usize, d: &DriveInfo, w: f32) -> El {
    let t = &s.theme;
    let full = d.used > 0.9;
    let busy = !d.dev.is_empty() && s.busy_drive == d.dev;
    let d_click = d.clone();
    let d_menu = d.clone();
    let d_eject = d.dev.clone();
    let fill_h = if d.mounted { (68.0 * d.used as f32).max(12.0) } else { 0.0 };
    let top_col = if full { t.danger.alpha(0.75) } else { rune::hex("#8fdcd4").unwrap_or(t.accent) };
    let bot_col = if full { t.danger } else { rune::hex("#3fa9ad").unwrap_or(t.accent) };

    let status = if busy {
        say("One moment…")
    } else if !d.mounted {
        say("Click to open")
    } else {
        fill("%1 free of %2", &[&human_size(d.free), &human_size(d.total)])
    };

    let mut card = row()
        .key(format!("st-drv-{idx}"))
        .size(w, 92.0)
        .px(12.0)
        .gap(12.0)
        .center_y()
        .radius(20.0)
        .fill(t.ink(0.05))
        .border(1.0, t.ink(0.08))
        .hover(t.ink(0.09))
        .cursor(Cursor::Pointer)
        .on_press(move |s: &mut App, tx: &mut Tx| {
            if d_click.mounted {
                s.navigate(&d_click.path, false, tx);
            } else {
                s.mount_drive(&d_click.dev);
            }
        })
        .on_secondary_press(move |s: &mut App, ev, _| {
            s.open_drive_menu(&d_menu, ev.x, ev.y);
        })
        .child(
            el().size(48.0, 68.0)
                .radius(16.0)
                .clip_rounded(16.0)
                .fill(t.ink(0.07))
                .children(d.mounted.then(|| {
                    el().pin(Some(0.0), None, Some(0.0), Some(0.0))
                        .h(fill_h)
                        .radius((fill_h * 0.5).min(16.0))
                        .gradient(top_col, bot_col)
                }))
                .child(
                    el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                        .center()
                        .child(icon(
                            d.icon,
                            24.0,
                            if d.used > 0.55 { Color::WHITE } else { t.text },
                        )),
                ),
        )
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(4.0)
                .child(text(d.label.clone()).font(font(15.0, 640.0)).color(t.text).truncate())
                .child(
                    text(status)
                        .font(font(13.0, 500.0))
                        .color(if full { t.danger } else { t.muted })
                        .truncate(),
                ),
        );

    if d.eject && d.mounted && !d.dev.is_empty() {
        card = card.child(
            Button::sign("eject", say("Eject"))
                .size(34.0)
                .go(s, format!("st-ej-{idx}"), move |s, _| s.ask_eject(&d_eject)),
        );
    } else {
        card = card.child(el().size(34.0, 34.0));
    }
    card
}

fn section_head(t: &nakar_kit::theme::Theme, title: String, count: usize, more: bool) -> El {
    let mut r = row().w_full().h(30.0).gap(8.0).center_y();
    r = r.child(text(title).font(font(12.5, 680.0)).color(t.muted));
    if count > 0 {
        let lbl = if more { format!("{count}+") } else { count.to_string() };
        r = r.child(quiet(t, lbl));
    }
    r
}

fn render_cards_view(s: &App, content_w: f32, groups: &[ListingGroup]) -> El {
    let t = &s.theme;
    let zoom = s.prefs.zoom.clamp(0.7, 1.8) as f32;
    let icon_sz = (88.0 * zoom).min((content_w - 24.0).max(40.0)).round();
    let half = ((content_w - GUTTER) * 0.5).floor();
    let want = (icon_sz + 72.0).min(if icon_sz + 24.0 <= half { half } else { content_w });
    let (n_cols, cell_w, gap) = blood::files_columns_layout(content_w as f64, want as f64, GUTTER as f64);
    let card_h = icon_sz + 68.0;

    let mut out = col().w(content_w).shrink_by(0.0).gap(24.0);
    for (gi, g) in groups.iter().enumerate() {
        let mut g_col = col().w(content_w).shrink_by(0.0).gap(GUTTER);
        if !g.title.is_empty() {
            g_col = g_col.child(section_head(t, g.title.clone(), g.items.len(), g.more));
        }
        let mut i = 0;
        while i < g.items.len() {
            let mut r = row().w(content_w).gap(gap);
            for c in 0..n_cols {
                if let Some(e) = g.items.get(i + c) {
                    r = r.child(render_card_cell(s, gi * 10_000 + i + c, e, cell_w, card_h, icon_sz));
                } else {
                    r = r.child(el().size(cell_w, 1.0));
                }
            }
            g_col = g_col.child(r);
            i += n_cols;
        }
        out = out.child(g_col);
    }
    out
}

fn render_card_cell(s: &App, idx: usize, e: &FileEntry, w: f32, h: f32, icon_sz: f32) -> El {
    let t = &s.theme;
    let picked = s.sel.contains(&e.path);
    let focused = s.focus_path == e.path;
    let is_cut = s.clip_mode == "cut" && s.clip_paths.contains(&e.path);
    let starred = s.prefs.is_starred(&e.path);
    let writing = s.writing_progress(&e.path);
    let e_click = e.clone();
    let e_menu = e.clone();

    let mut card = el()
        .key(format!("card-{idx}"))
        .size(w, h)
        .radius(20.0)
        .fill(if picked { t.accent.alpha(if t.dark { 0.24 } else { 0.15 }) } else { t.ink(0.0) })
        .hover(if picked { t.accent.alpha(if t.dark { 0.28 } else { 0.18 }) } else { t.ink(0.06) })
        .border(
            if focused && !picked { 1.5 } else if picked { 1.0 } else { 0.0 },
            t.accent.alpha(if picked { 0.5 } else { 0.4 }),
        )
        .opacity(if is_cut { 0.4 } else { 1.0 })
        .cursor(Cursor::Pointer)
        .on_press({
            let ec = e_click.clone();
            move |s: &mut App, tx: &mut Tx| s.on_entry_click(&ec, false, false, tx)
        })
        .on_press_with(Mods::CTRL, {
            let ec = e_click.clone();
            move |s: &mut App, tx: &mut Tx| s.on_entry_click(&ec, true, false, tx)
        })
        .on_press_with(Mods::SHIFT, move |s: &mut App, tx: &mut Tx| {
            s.on_entry_click(&e_click, false, true, tx)
        })
        .on_secondary_press(move |s: &mut App, ev, _| s.on_entry_right_click(&e_menu, ev.x, ev.y))
        .child(
            col()
                .size(w, h)
                .px(8.0)
                .pt(12.0)
                .gap(6.0)
                .center()
                .child(
                    entry_art(s, e, icon_sz)
                        .opacity(if writing.is_some() { 0.4 } else { 1.0 }),
                )
                .child(
                    text(e.name.clone())
                        .font(font(13.0, if picked { 620.0 } else { 520.0 }))
                        .color(if e.broken { t.danger } else { t.text })
                        .w(w - 16.0)
                        .wrap()
                        .max_lines(2),
                ),
        );

    if let Some(p) = writing {
        let bw = icon_sz * 0.8;
        card = card.child(
            el().absolute((w - bw) * 0.5, 12.0 + icon_sz - 10.0)
                .size(bw, 6.0)
                .radius(3.0)
                .fill(t.ink(0.14))
                .child(
                    el().size((bw * p).max(6.0), 6.0)
                        .radius(3.0)
                        .fill(t.accent),
                ),
        );
    }

    if starred {
        card = card.child(
            el().absolute((w + icon_sz) * 0.5 - 16.0, 10.0)
                .size(22.0, 22.0)
                .radius(11.0)
                .fill(t.nav)
                .border(1.0, t.ink(0.1))
                .center()
                .child(icon("star", 13.0, rune::hex("#f3b13c").unwrap_or(t.accent))),
        );
    }
    card
}

fn render_list_head(s: &App, rim: f32, y: f32, content_w: f32) -> El {
    let t = &s.theme;
    let inner_w = (content_w - 16.0).max(80.0);
    let cols = blood::files_list_columns(inner_w as f64);
    let sort_by = s.effective_sort().trim_end_matches("-desc").to_string();
    let desc = s.effective_sort().ends_with("-desc");

    let head_col = |k: &'static str, lbl: String, x: f32, cw: f32, right_align: bool| -> El {
        let on = sort_by == k;
        let mut inner = row().gap(5.0).center_y();
        inner = inner.child(
            text(lbl)
                .font(font(13.0, if on { 660.0 } else { 540.0 }))
                .color(if on { t.accent_text } else { t.muted }),
        );
        if on {
            inner = inner.child(
                icon("chev", 13.0, t.accent_text)
                    .rotate(if desc { 0.0 } else { std::f32::consts::PI }),
            );
        }
        row()
            .key(format!("lh-{k}"))
            .absolute(8.0 + x, 0.0)
            .size(cw, 44.0)
            .center_y()
            .justify_end_if(right_align)
            .cursor(Cursor::Pointer)
            .on_press(move |s: &mut App| s.sort_by_column(k))
            .child(inner)
    };

    let mut bar = glass(t, 20.0, 0.9)
        .key("list-head")
        .absolute(rim, y)
        .size(content_w, 44.0)
        .child(head_col("name", say("Name"), cols.name_x, cols.name_w, false));
    if cols.show_date {
        bar = bar.child(head_col(
            "date",
            if s.in_trash() { say("Deleted") } else { say("Modified") },
            cols.date_x,
            cols.date_w,
            false,
        ));
    }
    if cols.show_type {
        bar = bar.child(head_col("type", say("Type"), cols.type_x, cols.type_w, false));
    }
    if cols.show_size {
        bar = bar.child(head_col("size", say("Size"), cols.size_x, cols.size_w, true));
    }
    bar
}

trait RowExt {
    fn justify_end_if(self, cond: bool) -> Self;
}
impl RowExt for El {
    fn justify_end_if(self, cond: bool) -> Self {
        if cond { self.justify_end() } else { self }
    }
}

fn render_list_view(s: &App, content_w: f32, groups: &[ListingGroup]) -> El {
    let t = &s.theme;
    let zoom = s.prefs.zoom.clamp(0.7, 1.8) as f32;
    let row_h = (44.0 * zoom).round();
    let inner_w = (content_w - 16.0).max(80.0);
    let cols = blood::files_list_columns(inner_w as f64);

    let mut slab_col = col().w(content_w).shrink_by(0.0).pt(if s.in_start() { 8.0 } else { 44.0 }).px(8.0).pb(8.0);
    let mut flat_idx = 0usize;
    for g in groups {
        if g.sub && !g.title.is_empty() {
            slab_col = slab_col.child(
                row().w(inner_w).h(30.0).px(10.0).center_y().child(section_head(t, g.title.clone(), g.items.len(), g.more)),
            );
        }
        for e in &g.items {
            slab_col = slab_col.child(render_list_row(s, flat_idx, e, inner_w, row_h, Some(cols)));
            flat_idx += 1;
        }
    }

    el().key("list-slab")
        .w(content_w)
        .radius(26.0)
        .fill(t.ink(0.04))
        .border(1.0, t.ink(0.08))
        .child(slab_col)
}

fn render_list_row(
    s: &App,
    idx: usize,
    e: &FileEntry,
    w: f32,
    h: f32,
    cols_opt: Option<blood::FilesListCols>,
) -> El {
    let t = &s.theme;
    let picked = s.sel.contains(&e.path);
    let focused = s.focus_path == e.path;
    let is_cut = s.clip_mode == "cut" && s.clip_paths.contains(&e.path);
    let writing = s.writing_progress(&e.path).is_some();
    let starred = s.prefs.is_starred(&e.path);
    let e_click = e.clone();
    let e_menu = e.clone();
    let art_sz = if cols_opt.is_some() { (34.0f32).min(h - 8.0) } else { 24.0 };
    let art_x = if cols_opt.is_some() { 10.0 } else { 8.0 };
    let name_x = art_x + art_sz + if cols_opt.is_some() { 12.0 } else { 8.0 };

    let mut r = el()
        .key(format!("lrow-{idx}"))
        .size(w, h)
        .radius(12.0)
        .fill(if picked { t.accent.alpha(if t.dark { 0.24 } else { 0.15 }) } else { t.ink(0.0) })
        .hover(if picked { t.accent.alpha(if t.dark { 0.28 } else { 0.18 }) } else { t.ink(0.06) })
        .border(if focused && !picked { 1.5 } else { 0.0 }, t.accent.alpha(0.4))
        .opacity(if is_cut { 0.4 } else if writing { 0.5 } else { 1.0 })
        .cursor(Cursor::Pointer)
        .on_press({
            let ec = e_click.clone();
            move |s: &mut App, tx: &mut Tx| s.on_entry_click(&ec, false, false, tx)
        })
        .on_press_with(Mods::CTRL, {
            let ec = e_click.clone();
            move |s: &mut App, tx: &mut Tx| s.on_entry_click(&ec, true, false, tx)
        })
        .on_press_with(Mods::SHIFT, move |s: &mut App, tx: &mut Tx| {
            s.on_entry_click(&e_click, false, true, tx)
        })
        .on_secondary_press(move |s: &mut App, ev, _| s.on_entry_right_click(&e_menu, ev.x, ev.y))
        .child(
            el().absolute(art_x, (h - art_sz) * 0.5)
                .size(art_sz, art_sz)
                .child(entry_art(s, e, art_sz)),
        );

    let name_end = cols_opt.map_or(w - if e.is_dir { 34.0 } else { 12.0 }, |c| c.name_x + c.name_w);
    let mut name_row = row()
        .absolute(name_x, 0.0)
        .size((name_end - name_x).max(40.0), h)
        .gap(8.0)
        .center_y()
        .child(
            text(e.name.clone())
                .font(font(13.5, if picked { 620.0 } else { 530.0 }))
                .color(if e.broken { t.danger } else { t.text })
                .truncate()
                .min_w(0.0)
                .shrink(),
        );
    if starred {
        name_row = name_row.child(icon("star", 13.0, rune::hex("#f3b13c").unwrap_or(t.accent)));
    }
    let away = if s.in_trash() || s.in_virtual() {
        e.meta.clone()
    } else {
        let pd = parent_dir(&e.path);
        if pd == s.dir {
            String::new()
        } else if s.dir == "/" {
            pd.trim_start_matches('/').to_string()
        } else {
            pd.strip_prefix(&format!("{}/", s.dir)).unwrap_or("").to_string()
        }
    };
    if !away.is_empty() && cols_opt.is_some() {
        name_row = name_row.child(quiet(t, away).truncate().shrink());
    }
    r = r.child(name_row);

    if let Some(c) = cols_opt {
        if c.show_date {
            r = r.child(
                row().absolute(c.date_x, 0.0).size(c.date_w, h).center_y()
                    .child(text(format_when(e.mtime)).font(font(13.0, 500.0)).color(t.muted).truncate()),
            );
        }
        if c.show_type {
            let k = if e.broken { say("Broken link") } else { kind_one(e.cat) };
            let t_str = if !e.suffix.is_empty() && e.suffix.len() <= 5 {
                format!("{k}  ·  {}", e.suffix.to_uppercase())
            } else {
                k
            };
            r = r.child(
                row().absolute(c.type_x, 0.0).size(c.type_w, h).center_y()
                    .child(text(t_str).font(font(13.0, 500.0)).color(t.muted).truncate()),
            );
        }
        if c.show_size {
            let sz_str = if e.is_dir { String::new() } else { human_size(e.size) };
            r = r.child(
                row().absolute(c.size_x, 0.0).size(c.size_w, h).center_y().justify_end()
                    .child(text(sz_str).font(font(13.0, 500.0)).color(t.muted)),
            );
        }
    } else if e.is_dir {
        r = r.child(
            el().absolute(w - 26.0, (h - 15.0) * 0.5)
                .child(icon("chev", 15.0, t.muted).rotate(-std::f32::consts::FRAC_PI_2)),
        );
    }
    r
}

#[allow(clippy::too_many_arguments)]
fn render_columns_view(
    s: &App,
    area_x: f32,
    area_y: f32,
    area_w: f32,
    area_h: f32,
    rim: f32,
    headroom: f32,
    footroom: f32,
    groups: &[ListingGroup],
) -> El {
    let t = &s.theme;
    let tray_x = rim;
    let tray_y = headroom;
    let tray_w = (area_w - 2.0 * rim).max(160.0);
    let tray_h = (area_h - tray_y - rim).max(120.0);
    let col_w = 226.0;
    let crumbs = s.breadcrumbs();
    let max_parents = ((tray_w - 300.0) / col_w).floor().max(0.0) as usize;
    let n_parents = crumbs.len().saturating_sub(1).min(max_parents);
    let start_c = crumbs.len().saturating_sub(1 + n_parents);

    let mut slab = el()
        .key("cols-slab")
        .absolute(tray_x, tray_y)
        .size(tray_w, tray_h)
        .radius(26.0)
        .clip_rounded(26.0)
        .fill(t.ink(0.04))
        .border(1.0, t.ink(0.08));

    for idx in 0..n_parents {
        let p_dir = &crumbs[start_c + idx].1;
        let next_dir = &crumbs[start_c + idx + 1].1;
        let entries = s.cached_parent_entries(p_dir);
        let inner_w = col_w - 16.0;
        let mut c_list = col().w(inner_w).shrink_by(0.0).gap(2.0).pb((footroom - rim - 8.0).max(8.0));
        for (ei, e) in entries.iter().enumerate() {
        let on = e.path == *next_dir;
        let ep = e.path.clone();
        let is_dir = e.is_dir;
        let starred = s.prefs.is_starred(&e.path);
        c_list = c_list.child(
            row()
                .key(format!("pcol-{idx}-{ei}"))
                .size(inner_w, 36.0)
                .px(8.0)
                .gap(8.0)
                .center_y()
                .radius(12.0)
                .fill(if on { t.ink(0.11) } else { t.ink(0.0) })
                .hover(if on { t.ink(0.11) } else { t.ink(0.05) })
                .cursor(Cursor::Pointer)
                .on_press(move |s: &mut App, tx: &mut Tx| {
                    if is_dir {
                        s.navigate(&ep, false, tx);
                    } else {
                        s.open_typed_path(&ep, tx);
                    }
                })
                .child(entry_art(s, e, 24.0))
                .child(
                    row()
                        .gap(5.0)
                        .center_y()
                        .min_w(0.0)
                        .grow(1.0)
                        .child(
                            text(e.name.clone())
                                .font(font(13.5, if on { 640.0 } else { 510.0 }))
                                .color(if e.broken { t.danger } else { t.text })
                                .truncate()
                                .min_w(0.0)
                                .shrink(),
                        )
                        .children(starred.then(|| {
                            icon("star", 12.0, rune::hex("#f3b13c").unwrap_or(t.accent))
                        })),
                )
                .children(is_dir.then(|| {
                    icon("chev", 14.0, t.muted).rotate(-std::f32::consts::FRAC_PI_2)
                })),
        );
        }
        slab = slab.child(
            col()
                .absolute(idx as f32 * col_w, 8.0)
                .size(col_w, tray_h - 16.0)
                .px(8.0)
                .scroll(ScrollSpec::default())
                .child(c_list),
        );
        slab = slab.child(
            el().absolute((idx + 1) as f32 * col_w - 1.0, 0.0)
                .size(1.0, tray_h)
                .fill(t.ink(0.08)),
        );
    }

    let act_x = n_parents as f32 * col_w;
    let act_w = (tray_w - act_x).max(120.0);
    let act_inner = (act_w - 16.0).max(80.0);
    let mut act_col = col().w(act_inner).shrink_by(0.0).gap(2.0).pb((footroom - rim - 8.0).max(8.0));
    let mut flat_i = 0usize;
    for g in groups {
        for e in &g.items {
            act_col = act_col.child(render_list_row(s, flat_i, e, act_inner, 36.0, None));
            flat_i += 1;
        }
    }
    slab = slab.child(
        col()
            .key("files-scroll")
            .absolute(act_x, 8.0)
            .size(act_w, tray_h - 16.0)
            .px(8.0)
            .scroll(ScrollSpec::default())
            .on_secondary_press(|s: &mut App, ev, _| s.open_folder_menu(ev.x, ev.y))
            .child(act_col),
    );

    el().key("files-cols-area")
        .absolute(area_x, area_y)
        .size(area_w, area_h)
        .child(slab)
}

pub fn render_info_sheet(s: &App, x: f32, y: f32, w: f32, h: f32, groups: &[ListingGroup]) -> El {
    let t = &s.theme;
    let sel_entries: Vec<&FileEntry> = groups
        .iter()
        .flat_map(|g| g.items.iter())
        .filter(|e| s.sel.contains(&e.path))
        .collect();
    let total: usize = groups.iter().map(|g| g.items.len()).sum();
    let mut count_map: std::collections::HashMap<&'static str, usize> = std::collections::HashMap::new();
    for g in groups {
        for e in &g.items {
            *count_map.entry(e.cat).or_insert(0) += 1;
        }
    }
    let mut counts: Vec<(&str, usize)> = Vec::new();
    for &k in crate::model::KIND_KEYS {
        if let Some(&c) = count_map.get(k) {
            counts.push((k, c));
        }
    }
    let card = build_detail_card(
        &sel_entries,
        &s.dir,
        &s.places.home,
        s.in_trash(),
        s.in_virtual(),
        s.writable(),
        total,
        s.readable,
        &s.query,
        &counts,
        s.current_drive().map(|d| d.free),
        &s.folder_infos,
        &s.places,
    );

    let inner_w = w - 36.0;
    let art_h = (h * 0.28).clamp(96.0, 180.0);
    let art = if sel_entries.len() > 1 {
        let mut stack = el().size(inner_w, art_h);
        for (i, e) in sel_entries.iter().take(3).enumerate() {
            let off_x = if i == 1 { -44.0 } else if i == 2 { 44.0 } else { 0.0 };
            let off_y = if i > 0 { 8.0 } else { 0.0 };
            stack = stack.child(
                el().absolute((inner_w - 86.0) * 0.5 + off_x, (art_h - 86.0) * 0.5 + off_y)
                    .size(86.0, 86.0)
                    .opacity(if i > 0 { 0.8 } else { 1.0 })
                    .child(entry_art(s, e, 86.0)),
            );
        }
        stack
    } else if let Some(e) = sel_entries.first() {
        el().size(inner_w, art_h).center().child(entry_art(s, e, art_h.min(128.0)))
    } else {
        let fe = FileEntry::make(card.title.clone(), s.dir.clone(), card.icon != "file" && card.icon != "copy", 0, 0);
        el().size(inner_w, art_h).center().child(entry_art(s, &fe, art_h.min(116.0)))
    };

    let mut body = col()
        .w(inner_w)
        .shrink_by(0.0)
        .gap(8.0)
        .child(art)
        .child(
            text(card.title)
                .font(title_font(s, 17.0))
                .color(t.text)
                .w(inner_w)
                .wrap()
                .max_lines(3),
        );
    if !card.sub.is_empty() {
        body = body.child(
            text(card.sub)
                .font(font(13.0, 500.0))
                .color(t.muted)
                .w(inner_w)
                .truncate(),
        );
    }
    body = body.child(el().h(6.0));
    for (k, v) in card.rows {
        body = body.child(
            row()
                .w(inner_w)
                .gap(8.0)
                .py(4.0)
                .child(text(k).font(font(12.5, 500.0)).color(t.muted).w(96.0))
                .child(
                    text(v)
                        .font(font(12.5, 580.0))
                        .color(t.text)
                        .grow(1.0)
                        .wrap()
                        .max_lines(3),
                ),
        );
    }

    let mut feet = row().w(inner_w).gap(8.0);
    if let Some((lbl, act)) = card.first {
        feet = feet.child(
            Button::word(lbl)
                .size(40.0)
                .filled()
                .go(s, "info-btn-1", move |s, tx| s.run_action(&act, tx))
                .grow(1.0),
        );
    } else {
        feet = feet.child(el().h(40.0).grow(1.0));
    }
    if let Some((lbl, act)) = card.second {
        feet = feet.child(
            Button::word(lbl)
                .size(40.0)
                .go(s, "info-btn-2", move |s, tx| s.run_action(&act, tx))
                .grow(1.0),
        );
    }

    glass(t, 26.0, 0.88)
        .key("info-sheet")
        .absolute(x, y)
        .size(w, h)
        .shadow(4.0, 22.0, Color::BLACK.alpha(0.12))
        .on_press(|_: &mut App| {})
        .child(
            col()
                .size(w, h)
                .px(18.0)
                .py(18.0)
                .gap(12.0)
                .child(
                    col()
                        .key("info-scroll")
                        .w(inner_w)
                        .h((h - 92.0).max(40.0))
                        .scroll(ScrollSpec::default())
                        .child(body),
                )
                .child(feet),
        )
}

pub fn render_bottom_island(s: &App, area_x: f32, area_w: f32, h: f32, groups: &[ListingGroup]) -> Option<El> {
    let t = &s.theme;
    let rim = if area_w < 620.0 { 10.0 } else { RIM };

    if s.picker.active() {
        return Some(render_pick_island(s, area_x + rim, h, area_w - 2.0 * rim));
    }

    if !s.sel.is_empty() && !s.quick.shown {
        let bin = s.in_trash();
        let all_starred = !s.sel.is_empty() && s.sel.iter().all(|p| s.prefs.is_starred(p));
        let words = area_w >= 760.0;
        let mut bar = row().h(48.0).px(8.0).gap(4.0).center_y();
        bar = bar
            .child(Button::sign("close", say("Clear selection  ·  Esc")).size(34.0).go(s, "sel-clr", |s, _| s.sel.clear()))
            .child(text(plural_selected(s.sel.len())).font(font(13.0, 640.0)).color(t.text).px(6.0));
        let act_btn = |ic: &'static str, lbl: String, act: &'static str, danger: bool, on: bool, key: &'static str| {
            let mut b = if words {
                let mut x = Button::word(lbl.clone()).size(34.0).on(on);
                x.sign = ic;
                x
            } else {
                Button::sign(ic, lbl).size(34.0).on(on)
            };
            if danger { b = b.danger(); }
            b.go(s, key, move |s, tx| s.run_action(act, tx))
        };
        if !bin {
            bar = bar
                .child(act_btn("copy", say("Copy"), "copy", false, false, "sel-copy"))
                .child(act_btn("cut", say("Move"), "cut", false, false, "sel-cut"))
                .child(act_btn("rename", say("Name"), "rename", false, false, "sel-ren"))
                .child(act_btn(if all_starred { "star" } else { "starLine" }, say("Star"), "star", false, all_starred, "sel-star"))
                .child(act_btn("trash", say("Trash"), "trash", true, false, "sel-trash"));
        } else {
            bar = bar
                .child(act_btn("restore", say("Restore"), "restore", false, false, "sel-rest"))
                .child(act_btn("trash", say("Delete"), "deltrash", true, false, "sel-del"));
        }
        bar = bar.child(Button::sign("more", say("More")).size(34.0).go(s, "sel-more", |s, _| {
            s.open_selection_menu_center();
        }));
        return Some(
            row()
                .key("sel-bar-wrap")
                .pin(Some(area_x + rim), None, None, Some(rim))
                .w(area_w - 2.0 * rim)
                .justify_center()
                .child(glass(t, 24.0, 0.92).key("sel-bar").shadow(4.0, 20.0, Color::BLACK.alpha(0.16)).child(bar)),
        );
    }

    if !s.query.is_empty() {
        let total: usize = groups.iter().map(|g| g.items.len()).sum();
        let k_lbl = if s.find_kind.is_empty() { say("ALL") } else { kind_title(s.find_kind) };
        let d_lbl = date_filter_label(s.find_date);
        let status = if s.searching > 0 { say("Searching…") } else { plural_results(total) };
        let mut kb = Button::word(k_lbl).size(34.0).on(!s.find_kind.is_empty());
        kb.sign = "filters"; // untranslated
        let mut db = Button::word(d_lbl).size(34.0).on(!s.find_date.is_empty());
        db.sign = "calendar"; // untranslated
        return Some(
            row()
                .key("find-bar-wrap")
                .pin(Some(area_x + rim), None, None, Some(rim))
                .w(area_w - 2.0 * rim)
                .justify_center()
                .child(
                    glass(t, 24.0, 0.92)
                        .shadow(4.0, 20.0, Color::BLACK.alpha(0.14))
                        .child(
                            row()
                                .h(48.0)
                                .px(8.0)
                                .gap(6.0)
                                .center_y()
                                .child(kb.go(s, "flt-kind", |s, _| s.open_kind_filter_menu()))
                                .child(db.go(s, "flt-date", |s, _| s.open_date_filter_menu()))
                                .child(quiet(t, status).px(8.0)),
                        ),
                ),
        );
    }

    if s.can_paste() {
        let cut = s.clip_mode == "cut";
        let lbl = if cut {
            plural_to_move(s.clip_paths.len())
        } else {
            plural_copied_items(s.clip_paths.len())
        };
        let _ = plural_copied;
        return Some(
            row()
                .key("clip-bar-wrap")
                .pin(Some(area_x + rim), None, None, Some(rim))
                .w(area_w - 2.0 * rim)
                .justify_center()
                .child(
                    glass(t, 24.0, 0.92)
                        .shadow(4.0, 20.0, Color::BLACK.alpha(0.14))
                        .child(
                            row()
                                .h(48.0)
                                .px(10.0)
                                .gap(8.0)
                                .center_y()
                                .child(icon(if cut { "cut" } else { "copy" }, 18.0, t.accent_text))
                                .child(text(lbl).font(font(13.5, 600.0)).color(t.text))
                                .child(
                                    Button::word(if cut { say("Move here") } else { say("Paste here") })
                                        .size(34.0)
                                        .filled()
                                        .go(s, "clip-paste", |s, tx| s.run_action("paste", tx)),
                                )
                                .child(Button::sign("close", say("Forget it")).size(34.0).go(s, "clip-clr", |s, _| {
                                    s.clear_clipboard();
                                })),
                        ),
                ),
        );
    }

    None
}

fn render_pick_island(s: &App, x: f32, win_h: f32, w: f32) -> El {
    let t = &s.theme;
    let narrow = w < 560.0;
    let bh = if narrow { 104.0 } else { 58.0 };
    let y = win_h - bh - RIM;

    let mut feet = row().gap(6.0).center_y();
    if let Some(f) = s.picker.filters.get(s.picker.filter) {
        let mut fb = Button::word(f.name.clone()).size(40.0);
        fb.sign = "filters"; // untranslated
        feet = feet.child(fb.go(s, "pick-flt", |s, _| s.open_picker_filter_menu()));
    }
    feet = feet
        .child(Button::word(say("Cancel")).size(40.0).go(s, "pick-cancel", |_, tx| tx.quit()))
        .child(
            Button::word(if !s.picker.replacing.is_empty() { say("REPLACE") } else { s.picker.word.clone() })
                .size(40.0)
                .filled()
                .go(s, "pick-ok", |s, tx| s.picker_accept(tx)),
        );

    let left_area = if s.picker.mode == "save" {
        el().grow(1.0)
            .h(40.0)
            .px(14.0)
            .radius(20.0)
            .fill(t.ink(0.08))
            .center_y()
            .child(
                nakar_kit::parts::input(t, "pick-name", &s.pick_name_edit, &say("File name"), false)
                    .on_edit(edit_access(|s: &mut App| {
                        s.picker.replacing.clear();
                        &mut s.pick_name_edit
                    }))
                    .on_submit(|s: &mut App, tx: &mut Tx| s.picker_accept(tx)),
            )
    } else {
        let summary = if s.sel.len() > 1 {
            plural_files(s.sel.len())
        } else if let Some(first) = s.sel.iter().next() {
            crate::model::base_name(first)
        } else if s.picker.mode == "folder" {
            s.places.label(&s.dir)
        } else {
            say("Choose a file")
        };
        col()
            .grow(1.0)
            .min_w(0.0)
            .gap(2.0)
            .child(text(s.picker.heading.clone()).font(title_font(s, 15.0)).color(t.text).truncate())
            .child(text(summary).font(font(12.5, 500.0)).color(t.muted).truncate())
    };

    glass(t, 28.0, 0.94)
        .key("pick-island")
        .absolute(x, y)
        .size(w, bh)
        .shadow(4.0, 20.0, Color::BLACK.alpha(0.16))
        .child(if narrow {
            col()
                .size(w, bh)
                .px(10.0)
                .py(9.0)
                .gap(6.0)
                .child(left_area)
                .child(row().w(w - 20.0).justify_end().child(feet))
        } else {
            row()
                .size(w, bh)
                .px(10.0)
                .gap(10.0)
                .center_y()
                .child(left_area)
                .child(feet)
        })
}

//! Virtualized justified photo grid powered by Blood `gallery_grid_layout`,
//! Memories horizontal shelf, section headers with Choose toggle, and right-edge timeline scrubber.
use crate::App;
use crate::model::{MemoryView, PhotoItem, SectionMeta, format_clock};
use nakar_kit::{
    blood::{self, GalleryLayout},
    parts::{Button, GUTTER, RIM, font, glass, icon, quiet, title_font},
    words::say,
};
use rune::{
    Color, Cursor, El, Mods, Phase, ScrollSpec, SurfaceFit, Tx, col, el, row, text,
};

pub const TOP_UNDER: f32 = 44.0 + 2.0 * RIM;

pub fn zoom_row_h(zoom: i32, w: f32) -> f64 {
    let base = match zoom.clamp(0, 4) {
        0 => 84.0,
        1 => 132.0,
        2 => 190.0,
        3 => 262.0,
        _ => 360.0,
    };
    base * if w < 600.0 { 0.72 } else { 1.0 }
}

pub fn zoom_by_kind(zoom: i32) -> u8 {
    match zoom.clamp(0, 4) {
        0 => 0,
        1 | 2 => 1,
        _ => 2,
    }
}

pub fn compute_layout(items: &[PhotoItem], sections: &[SectionMeta], room: f32, zoom: i32) -> GalleryLayout {
    let aspects: Vec<f64> = items.iter().map(PhotoItem::aspect).collect();
    let sec_starts: Vec<u32> = sections.iter().map(|s| s.start as u32).collect();
    let sec_counts: Vec<u32> = sections.iter().map(|s| s.count as u32).collect();
    let row_h = zoom_row_h(zoom, room + 2.0 * RIM);
    let by = zoom_by_kind(zoom);
    blood::gallery_grid_layout(&aspects, room as f64, row_h, zoom.clamp(0, 4) as u8, by, &sec_starts, &sec_counts)
}

pub fn render_grid(
    s: &App,
    items: &[PhotoItem],
    sections: &[SectionMeta],
    memories: &[MemoryView],
    layout: &GalleryLayout,
    w: f32,
    h: f32,
    bottom_inset: f32,
) -> El {
    let rim = if w < 620.0 { 10.0 } else { RIM };
    let room = (w - 2.0 * rim).max(100.0);
    let t = &s.theme;
    let picking = !s.picked.is_empty();
    let show_memories = !memories.is_empty();
    let mem_card_h = (room * 0.2).clamp(150.0, 220.0);
    let memories_total_h = if show_memories { 36.0 + mem_card_h + 24.0 } else { 0.0 };

    let view_h = (h - TOP_UNDER).max(120.0);
    let scroll_y = s.grid_scroll_y;
    let vis_lo = (scroll_y - memories_total_h - 320.0).max(0.0);
    let vis_hi = scroll_y - memories_total_h + view_h + 320.0;

    let mut inner = col().w(room).shrink_by(0.0).pb(bottom_inset);

    if show_memories {
        let mut shelf = row().key("memories-row").gap(GUTTER).shrink_by(0.0);
        for (mi, mem) in memories.iter().enumerate() {
            let cw = mem_card_h * 1.45;
            let first = mem.items.first();
            let px = first.and_then(|it| s.thumb_pixels(it, cw, mem_card_h));
            let mut card = el()
                .key(format!("mem-{mi}"))
                .role("button")
                .label(mem.title.clone())
                .size(cw, mem_card_h)
                .shrink_by(0.0)
                .radius(20.0)
                .clip_rounded(20.0)
                .cursor(Cursor::Pointer)
                .fill(t.ink(0.08))
                .on_press(move |s: &mut App, tx: &mut Tx| s.open_memory(mi, tx));
            if let Some(p) = px {
                card = card.child(
                    el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                        .pixels_fit(&p, SurfaceFit::Fill),
                );
            } else {
                card = card.child(
                    el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                        .center()
                        .child(icon("photos", 28.0, t.muted)),
                );
            }
            card = card
                .child(
                    el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                        .gradient(Color::TRANSPARENT, Color::srgba_u8(0, 20, 25, 190)),
                )
                .child(
                    col()
                        .pin(Some(16.0), None, Some(16.0), Some(14.0))
                        .gap(2.0)
                        .child(
                            text(mem.title.clone())
                                .font(title_font(&s.kit, 19.0))
                                .color(Color::WHITE)
                                .truncate(),
                        )
                        .child(
                            text(mem.text.clone())
                                .font(font(12.5, 500.0))
                                .color(Color::WHITE.alpha(0.86))
                                .truncate(),
                        ),
                );
            shelf = shelf.child(card);
        }
        inner = inner.child(
            col()
                .w(room)
                .shrink_by(0.0)
                .mb(24.0)
                .child(
                    row()
                        .w(room)
                        .h(36.0)
                        .center_y()
                        .child(text(say("Memories")).font(title_font(&s.kit, 18.0)).color(t.text)),
                )
                .child(
                    el().key("memories-scroll")
                        .w(room)
                        .h(mem_card_h)
                        .scroll_x()
                        .scroll_mouse_drag(true)
                        .child(shelf),
                ),
        );
    }

    // Canvas container for virtualized justified rows
    let mut canvas = el()
        .key("grid-canvas")
        .size(room, layout.total_h.max(1.0))
        .shrink_by(0.0);

    for (ri, r) in layout.rows.iter().enumerate() {
        if r.y + r.h < vis_lo || r.y > vis_hi {
            continue;
        }
        if !r.is_cells {
            for hi in r.first..(r.first + r.count).min(layout.heads.len()) {
                let hd = layout.heads[hi];
                let Some(sec) = sections.get(hd.sec_idx) else { continue };
                let sec_from = sec.start;
                let sec_count = sec.count;
                let all_picked = sec_count > 0
                    && items[sec_from..(sec_from + sec_count).min(items.len())]
                        .iter()
                        .all(|it| s.picked.contains(&it.path));
                let mut hrow = row()
                    .key(format!("sec-{ri}-{hi}"))
                    .absolute(hd.x, r.y)
                    .size(hd.w, r.h)
                    .gap(10.0)
                    .center_y()
                    .child(
                        text(sec.title.clone())
                            .font(title_font(&s.kit, 17.5))
                            .color(t.text)
                            .min_w(0.0)
                            .truncate(),
                    )
                    .child(quiet(t, sec_count.to_string()))
                    .child(el().grow(1.0));
                let choose_label = if hd.w < 220.0 {
                    String::new()
                } else {
                    say("Choose")
                };
                let mut btn = Button::word(choose_label)
                    .size(28.0)
                    .on(all_picked);
                if hd.w < 220.0 {
                    btn.sign = "check";
                    btn.name = say("Choose");
                }
                let btn_el = btn
                    .go(s, format!("sec-pick-{hi}"), move |s, _| {
                        s.toggle_section(sec_from, sec_count);
                    })
                    .opacity(if picking || all_picked { 1.0 } else { 0.6 });
                hrow = hrow.child(btn_el);
                canvas = canvas.child(hrow);
            }
        } else {
            for ci in r.first..(r.first + r.count).min(layout.cells.len()) {
                let cell = layout.cells[ci];
                let Some(it) = items.get(cell.item_idx) else { continue };
                let idx = cell.item_idx;
                let path = it.path.clone();
                let is_picked = s.picked.contains(&path);
                let is_ring = s.grid_cursor == Some(idx);
                let is_fav = s.prefs.is_fav(&path);
                let corner = if cell.w < 110.0 { 6.0 } else { 12.0 };
                let inset = if is_picked { (cell.w * 0.06).min(10.0) } else { 0.0 };
                let inner_w = (cell.w - 2.0 * inset).max(16.0);
                let inner_h = (r.h - 2.0 * inset).max(16.0);
                let px = s.thumb_pixels(it, inner_w, inner_h);

                let mut pic = el()
                    .size(inner_w, inner_h)
                    .radius(corner)
                    .clip_rounded(corner)
                    .fill(t.ink(0.06));
                if let Some(p) = px {
                    pic = pic.pixels_fit(&p, SurfaceFit::Fill);
                } else {
                    pic = pic.center().child(icon(
                        if it.video { "video" } else { "image" },
                        22.0,
                        t.muted.alpha(0.7),
                    ));
                }
                if is_picked || is_ring {
                    pic = pic.border(3.0, t.accent);
                }

                let (p_open, p_ctrl, p_shift, p_menu) = (path.clone(), path.clone(), path.clone(), path.clone());
                let mut tile = el()
                    .key(format!("photo-{idx}"))
                    .role("button")
                    .label(it.name.clone())
                    .absolute(cell.x, r.y)
                    .size(cell.w, r.h)
                    .cursor(Cursor::Pointer)
                    .on_press_with(Mods::CTRL, move |s: &mut App| s.toggle_pick_idx(idx, &p_ctrl, false))
                    .on_press_with(Mods::SHIFT, move |s: &mut App| s.toggle_pick_idx(idx, &p_shift, true))
                    .on_press(move |s: &mut App, tx: &mut Tx| {
                        if !s.picked.is_empty() {
                            s.toggle_pick_idx(idx, &p_open, false);
                        } else {
                            s.open_viewer_from_grid(idx, tx);
                        }
                    })
                    .on_secondary_press(move |s: &mut App, e, _| {
                        s.open_photo_menu(&p_menu, e.x, e.y);
                    })
                    .child(el().absolute(inset, inset).child(pic));

                if is_picked {
                    let p_check = path.clone();
                    tile = tile.child(
                        el().key(format!("pick-{idx}"))
                            .absolute(8.0, 8.0)
                            .size(24.0, 24.0)
                            .radius(12.0)
                            .fill(t.accent)
                            .center()
                            .on_press(move |s: &mut App| s.toggle_pick_idx(idx, &p_check, false))
                            .child(icon("check", 14.0, t.on_accent)),
                    );
                } else if cell.w >= 64.0 && picking {
                    let p_check = path.clone();
                    tile = tile.child(
                        el().key(format!("pick-{idx}"))
                            .absolute(8.0, 8.0)
                            .size(24.0, 24.0)
                            .radius(12.0)
                            .fill(Color::BLACK.alpha(0.32))
                            .border(1.5, Color::WHITE)
                            .on_press(move |s: &mut App| s.toggle_pick_idx(idx, &p_check, false)),
                    );
                }

                if is_fav && cell.w >= 80.0 {
                    tile = tile.child(
                        el().absolute(8.0, r.h - 24.0)
                            .size(18.0, 18.0)
                            .center()
                            .child(icon("heartFill", 15.0, Color::WHITE)),
                    );
                }

                if it.video && cell.w >= 90.0 {
                    let badge_txt = if it.dur > 0 {
                        format_clock(it.dur as i64)
                    } else {
                        String::new()
                    };
                    let bw = if badge_txt.is_empty() { 24.0 } else { 54.0 };
                    tile = tile.child(
                        row()
                            .absolute(cell.w - bw - 8.0, r.h - 28.0)
                            .h(20.0)
                            .px(6.0)
                            .gap(4.0)
                            .center_y()
                            .radius(10.0)
                            .fill(Color::BLACK.alpha(0.58))
                            .child(icon("play", 10.0, Color::WHITE))
                            .children((!badge_txt.is_empty()).then(|| {
                                text(badge_txt)
                                    .font(font(11.0, 640.0))
                                    .color(Color::WHITE)
                            })),
                    );
                }

                canvas = canvas.child(tile);
            }
        }
    }

    inner = inner.child(canvas);

    let scroller = col()
        .key("grid-scroll")
        .absolute(0.0, TOP_UNDER)
        .size(w, view_h)
        .px(rim)
        .scroll(ScrollSpec::default())
        .on_scroll_offset_state(|s: &mut App, pos, _| {
            if (pos.offset[1] - s.grid_scroll_y).abs() > 8.0 {
                s.grid_scroll_y = pos.offset[1];
            }
        })
        .on_wheel(|s: &mut App, e, tx| {
            if e.mods.ctrl && e.dy != 0.0 {
                s.step_zoom(if e.dy > 0.0 { 1 } else { -1 }, tx);
                return true;
            }
            false
        })
        .child(inner);

    // Optional right-edge timeline scrubber when > 40 items
    let max_scroll = (memories_total_h + layout.total_h + bottom_inset - view_h).max(0.0);
    if w >= 480.0 && view_h >= 320.0 && items.len() > 40 && max_scroll > 40.0 {
        let track_h = view_h - 32.0;
        let frac = (scroll_y / max_scroll).clamp(0.0, 1.0);
        let knob_y = frac * (track_h - 34.0);
        let here = s.grid_here_label(items, sections, layout, memories_total_h);
        let mut scrubber = el()
            .key("timeline")
            .absolute(w - 18.0, TOP_UNDER + 4.0)
            .size(16.0, track_h)
            .cursor(Cursor::Pointer)
            .on_drag(move |s: &mut App, d, tx| {
                let f = ((d.y - 17.0) / (track_h - 34.0).max(1.0)).clamp(0.0, 1.0);
                s.grid_scroll_y = f * max_scroll;
                tx.scroll_to("grid-scroll", 0.0, s.grid_scroll_y);
                s.timeline_active = d.phase != Phase::Up;
            })
            .child(
                el().absolute(7.0, 0.0)
                    .size(3.0, track_h)
                    .radius(1.5)
                    .fill(t.ink(if s.timeline_active { 0.16 } else { 0.07 })),
            )
            .child(
                el().absolute(if s.timeline_active { 3.0 } else { 5.0 }, knob_y)
                    .size(if s.timeline_active { 11.0 } else { 7.0 }, 34.0)
                    .radius(6.0)
                    .fill(t.accent),
            );
        if s.timeline_active && !here.is_empty() {
            scrubber = scrubber.child(
                glass(t, 16.0, 0.96)
                    .absolute(-120.0, knob_y)
                    .h(34.0)
                    .px(14.0)
                    .center()
                    .child(text(here).font(font(12.5, 640.0)).color(t.text)),
            );
        }
        el().size(w, h).child(scroller).child(scrubber)
    } else {
        el().size(w, h).child(scroller)
    }
}

//! Start page: "Continue reading" liquid-tank cards, date-banded document cover grid,
//! text-sheet fallback previews, empty states, and Start-page QuickLook overlay.
use crate::App;
use crate::model::{
    DocEntry, ReadingItem, ShelfBand, file_stem, human_size, kind_tint, plural,
};
use nakar_kit::{
    blood,
    parts::{Button, GUTTER, RIM, blank, font, glass, icon, quiet, title_font},
    words::{fill, say},
};
use rune::{
    Align, Color, Cursor, El, Mods, ScrollSpec, SurfaceFit, Tx, col, el, row, text,
};

pub fn render_home(
    s: &App,
    w: f32,
    h: f32,
    headroom: f32,
    footroom: f32,
    reading: &[ReadingItem],
    bands: &[ShelfBand],
) -> El {
    let t = &s.theme;
    let rim = if w < 620.0 { 10.0 } else { RIM };
    let content_w = (w - 2.0 * rim).max(160.0);

    let total: usize = bands.iter().map(|b| b.items.len()).sum();
    if s.recent_ready && total == 0 {
        let (ic, title, desc, act) = if !s.home_query.trim().is_empty() {
            (
                "search",
                fill("Nothing matches \"%1\"", &[s.home_query.trim()]),
                say("Search by document name."),
                None,
            )
        } else if s.tab == "star" {
            (
                "star",
                say("No favorites yet"),
                say("Press Ctrl+D on a document to keep it handy here."),
                None,
            )
        } else {
            (
                "docs",
                say("Nothing here yet"),
                say("Files you save in Documents, Downloads, or Desktop appear here automatically."),
                Some(Button::word(say("Open document")).size(36.0).filled().go(s, "home-open", |s, tx| {
                    s.run_action("pick", tx);
                })),
            )
        };
        return el()
            .key("home-empty")
            .absolute(rim, headroom)
            .size(content_w, (h - headroom - footroom).max(160.0))
            .center()
            .child(el().w(content_w.min(480.0)).child(blank(s, ic, title, desc, act)));
    }

    let want = (176.0 * s.prefs.zoom as f32).min(((content_w - GUTTER) * 0.5).max(132.0));
    let (n_cols, card_w, gap) = blood::files_columns_layout(content_w as f64, want as f64, GUTTER as f64);
    let card_h = ((card_w - 36.0).max(60.0) * 1.3).round() + 80.0;

    let mut inner = col()
        .w(content_w)
        .shrink_by(0.0)
        .pt(headroom)
        .pb(footroom);

    // ── Continue reading ──
    if s.tab == "all" && s.home_query.trim().is_empty() && !reading.is_empty() {
        inner = inner.child(render_reading_strip(s, content_w, n_cols, card_w, gap, reading));
    }

    // ── Date-banded cover grid ──
    let mut flat_idx = 0usize;
    for (bi, band) in bands.iter().enumerate() {
        if !band.title.is_empty() {
            let mut head = row()
                .w(content_w)
                .h(38.0)
                .gap(8.0)
                .center_y()
                .child(text(band.title.clone()).font(title_font(s, 15.0)).color(t.text));
            head = head.child(quiet(t, band.items.len().to_string()));
            inner = inner.child(head);
        }
        let mut i = 0;
        while i < band.items.len() {
            let mut r = row().w(content_w).gap(gap).mb(GUTTER);
            for c in 0..n_cols {
                if let Some(e) = band.items.get(i + c) {
                    r = r.child(render_cover_card(s, flat_idx, e, card_w, card_h));
                    flat_idx += 1;
                } else {
                    r = r.child(el().size(card_w, 1.0));
                }
            }
            inner = inner.child(r);
            i += n_cols;
        }
        if bi + 1 < bands.len() {
            inner = inner.child(el().h(12.0));
        }
    }

    col()
        .key("home-scroll")
        .absolute(0.0, 0.0)
        .size(w, h)
        .px(rim)
        .scroll(ScrollSpec::default())
        .on_press(|s: &mut App| s.home_sel.clear())
        .on_secondary_press(|s: &mut App, ev, _| s.open_home_menu(ev.x, ev.y))
        .child(inner)
}

fn render_reading_strip(
    s: &App,
    content_w: f32,
    n_cols: usize,
    card_w: f32,
    gap: f32,
    reading: &[ReadingItem],
) -> El {
    let t = &s.theme;
    let fits = (n_cols / 2).clamp(1, 3);
    let shown = reading.len().min(fits);
    let first_col = |i: usize| -> usize { i * (n_cols / fits) + i.min(n_cols % fits) };

    let mut strip = row().w(content_w).h(124.0).gap(gap);
    for (idx, item) in reading.iter().take(shown).enumerate() {
        let span = first_col(idx + 1).saturating_sub(first_col(idx)).max(1);
        let cw = if shown == 1 && n_cols > span {
            (card_w * span as f32 + gap * (span - 1) as f32).min(content_w)
        } else {
            card_w * span as f32 + gap * (span - 1) as f32
        };
        strip = strip.child(render_reading_card(s, idx, item, cw));
    }

    col()
        .w(content_w)
        .mb(24.0)
        .child(
            row()
                .w(content_w)
                .h(38.0)
                .center_y()
                .child(text(say("Continue reading")).font(title_font(s, 15.0)).color(t.text)),
        )
        .child(strip)
}

fn render_reading_card(s: &App, idx: usize, item: &ReadingItem, w: f32) -> El {
    let t = &s.theme;
    let done = (item.page as f32 / (item.of.saturating_sub(1).max(1) as f32)).clamp(0.0, 1.0);
    let pending = item.of.saturating_sub(item.page + 1);
    let level = 0.08 + done * 0.84;
    let (ca, cb) = blood::music_seed_rgb(&item.entry.name, t.dark);
    let col_a = Color::srgb_u8(ca[0], ca[1], ca[2]).alpha(if t.dark { 0.65 } else { 0.55 });
    let col_b = Color::srgb_u8(cb[0], cb[1], cb[2]).alpha(if t.dark { 0.78 } else { 0.68 });
    let fill_h = (124.0 * level).round();

    let p_open = item.entry.path.clone();
    let p_forget = item.entry.path.clone();
    let thumb = render_thumb_or_sheet(s, &item.entry, 68.0, 92.0);
    let left_txt = if pending > 0 {
        fill("%1 left", &[&pending.to_string()])
    } else {
        say("Almost finished")
    };

    el().key(format!("rd-{idx}"))
        .size(w, 124.0)
        .radius(20.0)
        .clip_rounded(20.0)
        .fill(t.ink(0.05))
        .border(1.0, t.ink(0.09))
        .hover(t.ink(0.09))
        .cursor(Cursor::Pointer)
        .on_press(move |s: &mut App, tx: &mut Tx| s.open_file(&p_open, None, tx))
        .child(
            el().pin(Some(0.0), None, Some(0.0), Some(0.0))
                .h(fill_h)
                .gradient(col_a, col_b),
        )
        .child(el().absolute(18.0, 16.0).size(68.0, 92.0).child(thumb))
        .child(
            col()
                .absolute(102.0, 0.0)
                .size((w - 134.0).max(40.0), 124.0)
                .justify_center()
                .gap(3.0)
                .child(
                    text(file_stem(&item.entry.name))
                        .font(title_font(s, 15.0))
                        .color(t.text)
                        .truncate(),
                )
                .child(
                    text(fill("Page %1 of %2", &[&(item.page + 1).to_string(), &item.of.to_string()]))
                        .font(font(13.0, 540.0))
                        .color(t.text),
                )
                .child(text(left_txt).font(font(12.0, 500.0)).color(t.text.alpha(0.72)).truncate()),
        )
        .child(
            el().key(format!("rd-x-{idx}"))
                .absolute(w - 36.0, 10.0)
                .size(26.0, 26.0)
                .radius(13.0)
                .fill(t.panel.alpha(0.72))
                .hover(t.panel.alpha(0.95))
                .center()
                .cursor(Cursor::Pointer)
                .help(say("Remove from Continue reading"))
                .on_press(move |s: &mut App| s.forget_place(&p_forget))
                .child(icon("close", 13.0, t.text)),
        )
}

fn render_cover_card(s: &App, idx: usize, e: &DocEntry, w: f32, h: f32) -> El {
    let t = &s.theme;
    let picked = s.home_sel.contains(&e.path);
    let focused = s.home_focus == e.path;
    let starred = s.prefs.is_starred(&e.path);
    let place = s.prefs.places.get(&e.path).filter(|p| p.of > 1);
    let done = place.map_or(0.0f32, |p| {
        if p.end {
            1.0
        } else {
            (p.page as f32 / (p.of.saturating_sub(1).max(1) as f32)).clamp(0.0, 1.0)
        }
    });

    let stage_w = (w - 36.0).max(48.0);
    let stage_h = (h - 84.0).max(60.0);
    let art_w = stage_w.min(stage_h / 1.3);
    let art_h = (art_w * 1.3).min(stage_h);

    let sub = match place {
        Some(p) if p.end => fill("%1  ·  Read", &[&e.suffix.to_uppercase()]),
        Some(p) => fill(
            "%1  ·  Page %2 of %3",
            &[&e.suffix.to_uppercase(), &(p.page + 1).to_string(), &p.of.to_string()],
        ),
        None => e.suffix.to_uppercase(),
    };

    let mut stage = el()
        .absolute(18.0, 18.0)
        .size(stage_w, stage_h)
        .child(
            el().absolute((stage_w - art_w) * 0.5, stage_h - art_h)
                .size(art_w, art_h)
                .radius(5.0)
                .clip_rounded(5.0)
                .shadow(3.0, 12.0, Color::BLACK.alpha(if t.dark { 0.45 } else { 0.16 }))
                .child(render_thumb_or_sheet(s, e, art_w, art_h))
                .children((done > 0.0).then(|| {
                    el().pin(Some(0.0), None, None, Some(0.0))
                        .size((art_w * done).max(4.0), 5.0)
                        .fill(t.accent.alpha(0.92))
                })),
        );

    if starred {
        stage = stage.child(
            el().absolute((stage_w + art_w) * 0.5 - 14.0, (stage_h - art_h - 8.0).max(0.0))
                .size(24.0, 24.0)
                .radius(12.0)
                .fill(t.panel)
                .shadow(1.0, 4.0, Color::BLACK.alpha(0.16))
                .center()
                .child(icon("star", 14.0, rune::hex("#f3b13c").unwrap_or(t.accent))),
        );
    }

    let p_click = e.path.clone();
    let p_ctrl = e.path.clone();
    let p_shift = e.path.clone();
    let p_menu = e.path.clone();
    let tip = format!("{}  ·  {}  ·  {}", e.name, e.meta, human_size(e.size));

    el().key(format!("cov-{idx}"))
        .size(w, h)
        .radius(20.0)
        .fill(if picked {
            t.accent.alpha(if t.dark { 0.24 } else { 0.15 })
        } else {
            t.ink(0.04)
        })
        .hover(if picked {
            t.accent.alpha(if t.dark { 0.28 } else { 0.18 })
        } else {
            t.ink(0.08)
        })
        .border(
            if picked || focused { 1.5 } else { 1.0 },
            if picked || focused { t.accent.alpha(0.6) } else { t.ink(0.07) },
        )
        .cursor(Cursor::Pointer)
        .help(tip)
        .on_press(move |s: &mut App, tx: &mut Tx| s.on_home_card_click(&p_click, false, false, tx))
        .on_press_with(Mods::CTRL, move |s: &mut App, tx: &mut Tx| s.on_home_card_click(&p_ctrl, true, false, tx))
        .on_press_with(Mods::SHIFT, move |s: &mut App, tx: &mut Tx| s.on_home_card_click(&p_shift, false, true, tx))
        .on_secondary_press(move |s: &mut App, ev, _| s.on_home_card_menu(&p_menu, ev.x, ev.y))
        .child(stage)
        .child(
            col()
                .absolute(12.0, stage_h + 26.0)
                .w(w - 24.0)
                .gap(2.0)
                .child(
                    text(file_stem(&e.name))
                        .font(font(13.0, 580.0))
                        .color(t.text)
                        .align(Align::Center)
                        .truncate()
                        .w(w - 24.0),
                )
                .child(
                    text(sub)
                        .font(font(11.5, 500.0))
                        .color(t.muted)
                        .align(Align::Center)
                        .truncate()
                        .w(w - 24.0),
                ),
        )
}

fn render_thumb_or_sheet(s: &App, e: &DocEntry, w: f32, h: f32) -> El {
    let t = &s.theme;
    if let Some(img_path) = s.cover_thumbs.get(&e.path)
        && let Some(px) = s.kit.pictures.contain(img_path, w, h)
    {
        return el()
            .size(w, h)
            .radius(5.0)
            .clip_rounded(5.0)
            .fill(if t.dark { t.panel } else { Color::WHITE })
            .border(1.0, t.ink(0.14))
            .child(el().size(w, h).pixels_fit(&px, SurfaceFit::Fit));
    }

    let bg = if t.dark { t.panel } else { Color::WHITE };
    let words = s.sheet_previews.get(&e.path).map(String::as_str).unwrap_or("");
    if !words.is_empty() {
        let pad = (w * 0.1).max(6.0);
        return el()
            .size(w, h)
            .radius(5.0)
            .clip_rounded(5.0)
            .fill(bg)
            .border(1.0, t.ink(0.14))
            .child(
                text(words.to_string())
                    .absolute(pad, pad)
                    .w((w - 2.0 * pad).max(20.0))
                    .font(font((w / 19.0).clamp(6.0, 9.0), 460.0))
                    .color(t.text.alpha(0.75))
                    .wrap(),
            );
    }

    let glyph = match e.group {
        "sheet" => "sheet",
        "slides" => "slides",
        "pdf" => "book",
        _ => "docs",
    };
    let tint = kind_tint(&e.suffix, t.dark);
    el().size(w, h)
        .radius(5.0)
        .fill(bg)
        .border(1.0, t.ink(0.14))
        .center()
        .child(icon(glyph, (w * 0.38).clamp(20.0, 44.0), tint))
}

#[derive(Debug, Clone, Default)]
pub struct HomeQuickLook {
    pub open: bool,
    pub path: String,
    pub name: String,
    pub loading: bool,
    pub ok: bool,
    pub kind: String,
    pub image: String,
    pub pages: u64,
    pub text: String,
    pub msg: String,
}

pub fn render_home_quicklook(s: &App, w: f32, h: f32) -> Option<El> {
    if !s.quick.open {
        return None;
    }
    let t = &s.theme;
    let body_x = if w < 560.0 { 10.0 } else { 28.0 };
    let body_y = 76.0;
    let body_w = (w - 2.0 * body_x).max(80.0);
    let body_h = (h - body_y - body_x).max(80.0);

    let body = if s.quick.loading {
        el().size(body_w, body_h)
            .center()
            .child(text(say("LOADING…")).font(title_font(s, 18.0)).color(t.muted))
    } else if !s.quick.ok {
        el().size(body_w, body_h)
            .center()
            .child(
                col()
                    .gap(8.0)
                    .center()
                    .child(icon("docs", 48.0, t.muted))
                    .child(text(if s.quick.msg.is_empty() { say("No preview") } else { s.quick.msg.clone() }).font(font(14.0, 520.0)).color(t.muted)),
            )
    } else if !s.quick.image.is_empty()
        && let Some(px) = s.kit.pictures.file(&s.quick.image, body_w, body_h)
    {
        el().size(body_w, body_h)
            .center()
            .child(el().size(body_w, body_h).pixels_fit(&px, SurfaceFit::Fit))
    } else if !s.quick.text.is_empty() {
        el().size(body_w, body_h)
            .radius(18.0)
            .fill(t.ink(0.05))
            .border(1.0, t.ink(0.1))
            .child(
                col()
                    .absolute(24.0, 20.0)
                    .size((body_w - 48.0).max(40.0), (body_h - 40.0).max(40.0))
                    .scroll(ScrollSpec::default())
                    .child(
                        text(s.quick.text.clone())
                            .font(rune::tok::TextStyle {
                                family: rune::tok::Family::intern("monospace"),
                                ..font(13.0, 480.0)
                            })
                            .color(t.text)
                            .w((body_w - 48.0).max(40.0))
                            .wrap()
                            .shrink_by(0.0),
                    ),
            )
    } else {
        el().size(body_w, body_h)
            .center()
            .child(text(say("Press Enter to open")).font(font(14.0, 520.0)).color(t.muted))
    };

    let detail = if s.quick.pages > 0 {
        plural(s.quick.pages as usize, "page", "pages")
    } else {
        String::new()
    };
    let open_p = s.quick.path.clone();

    Some(
        el().key("home-ql")
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .fill(t.nav.alpha(0.96))
            .on_press(|s: &mut App| s.quick.open = false)
            .child(el().absolute(body_x, body_y).size(body_w, body_h).on_press(|_: &mut App| {}).child(body))
            .child(
                glass(t, 22.0, 0.92)
                    .absolute(16.0, 14.0)
                    .h(44.0)
                    .px(14.0)
                    .child(
                        row()
                            .h(44.0)
                            .gap(10.0)
                            .center_y()
                            .child(icon("docs", 18.0, t.accent_text))
                            .child(
                                col()
                                    .child(text(s.quick.name.clone()).font(title_font(s, 14.0)).color(t.text).truncate())
                                    .children((!detail.is_empty()).then(|| quiet(t, detail))),
                            ),
                    ),
            )
            .child(
                glass(t, 22.0, 0.92)
                    .absolute((w - 154.0).max(16.0), 14.0)
                    .h(44.0)
                    .px(6.0)
                    .child(
                        row()
                            .h(44.0)
                            .gap(4.0)
                            .center_y()
                            .child(Button::word(say("Open")).size(34.0).filled().go(s, "hql-open", move |s, tx| {
                                s.quick.open = false;
                                s.open_file(&open_p, None, tx);
                            }))
                            .child(Button::sign("close", say("Close")).size(34.0).go(s, "hql-close", |s, _| {
                                s.quick.open = false;
                            })),
                    ),
            ),
    )
}

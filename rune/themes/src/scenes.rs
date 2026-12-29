//! Miniature previews matching ThemeScene.qml and LockScene.qml, plus day/night wallpaper cards.
use crate::{
    App,
    model::{b_of, pal_color, s_of},
};
use chrono::Local;
use nakar_kit::{
    blood,
    parts::{font, icon},
    place,
    words::say,
};
use rune::{Align, Color, El, SurfaceFit, col, el, row, text, tok::TextStyle};
use serde_json::Value;

pub fn photo_scene(s: &App, day: &str, night: &str, dark: bool, w: f32, h: f32, radius: f32) -> El {
    let t = &s.theme;
    let use_night = dark && !night.is_empty();
    let main_path = if use_night { night } else { day };
    let mut box_el = el().size(w, h).radius(radius).clip_rounded(radius).fill(t.ink(0.08));
    if let Some(px) = s.pictures.file(main_path, w, h) {
        box_el = box_el.pixels_fit(&px, SurfaceFit::Fill);
    }
    if !night.is_empty() {
        let seal = if w < 220.0 { 28.0 } else { 40.0 };
        let pad = if w < 220.0 { 8.0 } else { 12.0 };
        let other = if use_night { day } else { night };
        let mut badge = el()
            .pin(None, None, Some(pad), Some(pad))
            .size(seal, seal)
            .radius(seal * 0.5)
            .clip_rounded(seal * 0.5)
            .fill(t.ink(0.18));
        if let Some(px) = s.pictures.file(other, seal, seal) {
            badge = badge.pixels_fit(&px, SurfaceFit::Fill);
        }
        badge = badge.child(
            el().absolute(0.0, 0.0)
                .size(seal, seal)
                .radius(seal * 0.5)
                .border(2.0, Color::WHITE.alpha(0.8)),
        );
        box_el = box_el.child(badge);
    }
    box_el
}

pub fn theme_scene(s: &App, meta: &Value, dark: bool, studio: bool, w: f32, h: f32) -> El {
    let t = &s.theme;
    let k = w / 1600.0;
    let pal = if dark && b_of(&meta["hasDark"]) { &meta["darkColors"] } else { &meta["lightColors"] };
    let surface = pal_color(pal, "surface", if dark { Color::srgb_u8(20, 26, 36) } else { Color::srgb_u8(243, 243, 243) });
    let raised = pal_color(pal, "raised", if dark { Color::srgb_u8(30, 36, 44) } else { Color::WHITE });
    let ink = pal_color(pal, "text", if dark { Color::WHITE } else { Color::srgb_u8(27, 27, 27) });
    let muted = pal_color(pal, "muted", if dark { Color::srgb_u8(160, 168, 178) } else { Color::srgb_u8(95, 95, 95) });
    let accent = pal_color(pal, "accent", t.accent);
    let on_accent = pal_color(pal, "onAccent", t.on_accent);
    let line = pal_color(pal, "line", ink.alpha(0.16));
    let square = b_of(&meta["angular"]);
    let islands = !square;
    let ui_r = if square { 0.0 } else { 14.0 };
    let back = if dark && !s_of(&meta["wallpaperNight"]).is_empty() {
        s_of(&meta["wallpaperNight"])
    } else {
        s_of(&meta["wallpaper"])
    };

    let mut root = el().size(w, h).radius(20.0).clip_rounded(20.0).fill(surface);
    if !back.is_empty() && let Some(px) = s.pictures.file(back, w, h) {
        root = root.pixels_fit(&px, SurfaceFit::Fill);
    }

    let gap = (10.0 * k).max(6.0);
    let bar_h = (38.0 * k).max(if studio || !islands { 18.0 } else { 10.0 });
    let bar_w = w - 2.0 * gap;
    let now_time = {
        let now = Local::now();
        place::clock(chrono::Timelike::hour(&now), chrono::Timelike::minute(&now))
    };
    let pill_bg = raised.alpha(0.88);
    let pill_border = line.alpha(0.30);

    let bar = if islands {
        let pr = bar_h * 0.5;
        let lw = if studio { 66.0 } else { (260.0 * k).min(bar_w * 0.28) };
        let cw = if studio { 64.0 } else { (300.0 * k).min(bar_w * 0.34) };
        let rw = if studio { 64.0 } else { (260.0 * k).min(bar_w * 0.28) };
        let mut left = row().size(lw, bar_h).radius(pr).fill(pill_bg).border(1.0, pill_border).center();
        let mut mid = row().size(cw, bar_h).radius(pr).fill(pill_bg).border(1.0, pill_border).center();
        let mut right = row().size(rw, bar_h).radius(pr).fill(pill_bg).border(1.0, pill_border).center();
        if studio {
            let fsz = (bar_h * 0.52).round().max(9.0);
            left = left.gap(4.0)
                .child(el().size(6.0, 6.0).radius(3.0).fill(accent))
                .child(text(say("Home")).font(font(fsz, 620.0)).color(ink));
            mid = mid.child(text(now_time.clone()).font(font(fsz, 700.0)).color(ink));
            right = right.gap(4.0)
                .child(icon("wifi", fsz, ink))
                .child(icon("speaker", fsz, ink))
                .child(icon("battery", fsz, ink));
        }
        row().absolute(gap, gap).size(bar_w, bar_h).justify_between().center_y().child(left).child(mid).child(right)
    } else {
        let r = if square { 2.0 } else { (bar_h * 0.5).min(ui_r * 0.6) };
        let mut b = row().absolute(gap, gap).size(bar_w, bar_h).px(8.0).radius(r).fill(raised.alpha(0.86)).justify_between().center_y();
        if studio {
            let fsz = (bar_h * 0.54).round().max(9.0);
            b = b.border(1.0, line.alpha(0.25))
                .child(el().w(44.0))
                .child(text(now_time.clone()).font(font(fsz, 650.0)).color(ink))
                .child(row().gap(4.0).center_y().child(icon("wifi", fsz, ink)).child(icon("speaker", fsz, ink)).child(icon("battery", fsz, ink)));
        }
        b
    };

    let dock_h = if studio { (48.0 * k).round().max(26.0) } else { (56.0 * k).max(16.0) };
    let dock_w = if studio { (220.0 * k).max(170.0).min(w - 24.0) } else { (460.0 * k).max(110.0).min(w - 24.0) };
    let dock_y = h - dock_h - (10.0 * k).max(6.0);
    let dock_r = if square { 0.0 } else { (dock_h * 0.5).min((ui_r * 0.7).max(8.0)) };
    let mut dock = row()
        .absolute(((w - dock_w) * 0.5).round(), dock_y)
        .size(dock_w, dock_h)
        .radius(dock_r)
        .fill(raised.alpha(0.86))
        .center();
    if studio {
        let side = (dock_h * 0.66).round().max(16.0);
        let ir = if square { 0.0 } else { (side * 0.35).min(6.0) };
        dock = dock.border(1.0, line.alpha(0.30)).gap((10.0 * k).round().max(6.0)).children(
            ["folder", "image", "music", "sheet", "gear"].into_iter().map(|ic| {
                row().size(side, side).radius(ir).fill(accent.alpha(0.18)).center().child(icon(ic, side * 0.58, accent))
            }),
        );
    }

    root = root.child(bar).child(dock);

    if studio && h >= 180.0 {
        let mid_top = gap + bar_h + (12.0 * k).max(8.0);
        let mid_bot = dock_y - (12.0 * k).max(8.0);
        let mid_h = (mid_bot - mid_top).max(110.0);
        let mx = (18.0 * k).max(12.0);
        let win_w = (w - 2.0 * mx - 46.0).max(200.0);
        let win_h = (mid_h * 0.94).min(mid_h);
        let win_y = mid_top + ((mid_h - win_h) * 0.5).round();
        let wr = if square { 0.0 } else { (ui_r * 0.9).min(16.0) };
        let title_h = 26.0;
        let side_w = (win_w * 0.29).round().max(68.0);
        let accent_link = accent.mix(if dark { Color::WHITE } else { Color::BLACK }, 0.22);

        let nav_rows = ["Home", "Network", "Look & feel", "Sound", "Battery"];
        let mut side = col().w(side_w).h_full().padding(4.0).gap(2.0).radius((ui_r * 0.45).min(10.0)).fill(raised.alpha(0.72)).border(1.0, line.alpha(0.18));
        for (i, label) in nav_rows.iter().enumerate() {
            let active = i == 2;
            side = side.child(
                row().w_full().h(20.0).px(6.0).gap(4.0).center_y().radius((ui_r * 0.3).min(7.0))
                    .fill(if active { accent.alpha(if dark { 0.26 } else { 0.16 }) } else { Color::TRANSPARENT })
                    .child(text(say(label)).font(font(9.5, if active { 700.0 } else { 520.0 })).color(if active { accent_link } else { muted }).truncate()),
            );
        }

        let card1 = col().w_full().padding(7.0).gap(6.0).radius((ui_r * 0.45).min(10.0)).fill(raised).border(1.0, line.alpha(0.22))
            .child(
                row().w_full().justify_between().center_y()
                    .child(text(say("Dark mode")).font(font(9.5, 580.0)).color(ink))
                    .child(el().size(22.0, 12.0).radius(6.0).fill(accent).child(el().size(8.0, 8.0).radius(4.0).fill(on_accent).absolute(12.0, 2.0))),
            )
            .child(
                row().w_full().justify_between().center_y()
                    .child(text(say("Brightness")).font(font(9.5, 580.0)).color(ink))
                    .child(el().size(54.0, 5.0).radius(2.5).fill(ink.alpha(0.14)).child(el().size(38.0, 5.0).radius(2.5).fill(accent))),
            );

        let btns = row().w_full().justify_end().gap(6.0)
            .child(row().h(20.0).px(10.0).center().radius((ui_r * 0.45).min(10.0)).fill(ink.alpha(0.09)).child(text(say("Cancel")).font(font(9.5, 580.0)).color(ink)))
            .child(row().h(20.0).px(10.0).center().radius((ui_r * 0.45).min(10.0)).fill(accent).child(text(say("Accept")).font(font(9.5, 650.0)).color(on_accent)));

        let right_pane = col().grow(1.0).min_w(0.0).h_full().gap(6.0)
            .child(text(say("Look & feel")).font(font(10.5, 700.0)).color(ink).truncate())
            .child(card1)
            .child(el().grow(1.0))
            .child(btns);

        let sample_win = col()
            .absolute(mx, win_y)
            .size(win_w, win_h)
            .radius(wr)
            .clip_rounded(wr)
            .fill(surface)
            .border(1.0, line.alpha(0.35))
            .shadow(4.0, 14.0, Color::BLACK.alpha(0.18))
            .child(
                row().w_full().h(title_h).px(10.0).justify_between().center_y().fill(raised).border(1.0, line.alpha(0.18))
                    .child(text(say("Settings")).font(font(10.5, 660.0)).color(ink))
                    .child(row().gap(4.0).children((0..3).map(|i| el().size(7.0, 7.0).radius(3.5).fill(if i == 2 { accent } else { muted.alpha(0.45) })))),
            )
            .child(row().w_full().grow(1.0).min_h(0.0).padding(8.0).gap(8.0).child(side).child(right_pane));

        root = root.child(sample_win);
    }

    root.child(
        el().absolute(0.0, 0.0)
            .size(w, h)
            .radius(20.0)
            .border(1.0, t.ink(0.12)),
    )
}

pub fn lock_scene(s: &App, style: &Value, back_path: &str, pal: &Value, dark: bool, person: &str, radius: f32, w: f32, h: f32) -> El {
    let t = &s.theme;
    let clk = &style["clock"];
    let place_code = match s_of(&clk["place"]) {
        "top" => 1u8,
        "left" => 2u8,
        "corner" => 3u8,
        _ => 0u8,
    };
    let big = clk["size"].as_f64().unwrap_or(1.0) as f32;
    let stack = b_of(&clk["stack"]);
    let bare = s_of(&style["card"]) == "bare";
    let veil = style["veil"].as_f64().map_or(if dark { 0.42 } else { 0.16 }, |v| v as f32);

    let accent = pal_color(pal, "accent", t.accent);
    let surface = pal_color(pal, "surface", t.panel);
    let raised = pal_color(pal, "raised", Color::WHITE);
    let text_ink = if bare { Color::WHITE } else { pal_color(pal, "text", t.text) };
    let clock_ink = if s_of(&clk["color"]) == "accent" { accent } else { Color::WHITE };

    let lay = blood::themes_lock_layout(w, h, place_code, big, stack);
    let [k, cx, cy, cw, cpx, dpx, card_x, card_y, card_w, card_h, side_f] = lay;
    let side = side_f > 0.5;

    let now = Local::now();
    let hm = format!("{:02}:{:02}", chrono::Timelike::hour(&now), chrono::Timelike::minute(&now));
    let clock_text = if stack {
        let mut p = hm.split(':');
        format!("{}\n{}", p.next().unwrap_or("09"), p.next().unwrap_or("41"))
    } else {
        hm
    };
    let today = place::here().today();

    let mut root = el().size(w, h).radius(radius).clip_rounded(radius).fill(t.ink(0.14));
    if !back_path.is_empty() && let Some(px) = s.pictures.file(back_path, w, h) {
        root = root.pixels_fit(&px, SurfaceFit::Fill);
    }
    root = root.child(el().absolute(0.0, 0.0).size(w, h).fill(Color::BLACK.alpha(veil.clamp(0.0, 0.9))));

    let align = if side { Align::Start } else { Align::Center };
    let clock_box = col()
        .absolute(cx, cy)
        .w(cw)
        .gap(4.0 * k)
        .align(align)
        .child(text(clock_text).font(TextStyle { ..font(cpx, 700.0) }).color(clock_ink).align(align))
        .child(text(today).font(font(dpx, 500.0)).color(Color::WHITE).align(align));

    let av = (44.0 * k).max(16.0);
    let initial = person.chars().next().unwrap_or('N').to_uppercase().to_string();
    let mut card = el()
        .absolute(card_x, card_y)
        .size(card_w, card_h)
        .radius(22.0 * k)
        .fill(if bare { Color::TRANSPARENT } else { surface.alpha(0.92) });

    let mut who = row().gap(10.0 * k).center_y()
        .child(row().size(av, av).radius(av * 0.5).fill(accent.alpha(0.35)).center().child(text(initial).font(font((18.0 * k).max(7.0), 700.0)).color(text_ink)));
    if !person.is_empty() {
        who = who.child(text(person.to_owned()).font(font((18.0 * k).max(7.0), 600.0)).color(text_ink));
    }
    let pad_x = 24.0 * k;
    let bar_w = (card_w - 2.0 * pad_x).max(20.0);
    let bar_h = (44.0 * k).max(12.0);
    card = card
        .child(row().absolute(0.0, 24.0 * k).w(card_w).justify_center().child(who))
        .child(el().absolute(pad_x, 84.0 * k).size(bar_w, bar_h).radius(bar_h * 0.5).fill(raised.alpha(0.95)).border(1.0, accent))
        .child(el().absolute(pad_x, 144.0 * k).size(bar_w, bar_h).radius(bar_h * 0.5).fill(accent));

    root.child(clock_box).child(card)
}

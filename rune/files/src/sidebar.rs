//! Docked/drawer places sidebar (`F9`): Home, Recent, Starred, standard places, bookmarks, drives, and Trash.
use crate::App;
use crate::model::{DriveInfo, VIRTUAL_RECENT, VIRTUAL_STARRED, VIRTUAL_START};
use nakar_kit::{
    parts::{RIM, font, glass, icon},
    words::say,
};
use rune::{Color, Cursor, El, ScrollSpec, Tx, col, el, row, text};

enum SideRow {
    Head(String),
    Place { path: String, label: String, glyph: &'static str },
    Drive(DriveInfo),
}

pub fn render_sidebar(s: &App, w: f32, h: f32, drawer: bool) -> El {
    let t = &s.theme;
    let sw = (232.0f32).min((w - 2.0 * RIM).max(160.0));
    let sh = (h - 2.0 * RIM).max(120.0);

    let mut rows: Vec<SideRow> = vec![
        SideRow::Place { path: VIRTUAL_START.into(), label: say("Home"), glyph: "home" },
        SideRow::Place { path: VIRTUAL_RECENT.into(), label: say("Recent"), glyph: "clock" },
        SideRow::Place { path: VIRTUAL_STARRED.into(), label: say("Starred"), glyph: "starLine" },
        SideRow::Head(say("Places")),
    ];
    for p in s.places.standard_list() {
        rows.push(SideRow::Place { path: p.path, label: p.label, glyph: p.icon });
    }
    if !s.places.favorites.is_empty() {
        rows.push(SideRow::Head(say("Bookmarks")));
        for f in &s.places.favorites {
            rows.push(SideRow::Place { path: f.path.clone(), label: f.label.clone(), glyph: "folder" });
        }
    }
    if !s.drives.is_empty() {
        rows.push(SideRow::Head(say("Drives")));
        for d in &s.drives {
            rows.push(SideRow::Drive(d.clone()));
        }
    }

    let inner_w = (sw - 16.0).max(80.0);
    let mut list_col = col().w(inner_w).shrink_by(0.0).gap(2.0).pb(8.0);
    for (idx, r) in rows.into_iter().enumerate() {
        match r {
            SideRow::Head(lbl) => {
                list_col = list_col.child(
                    el().w(inner_w)
                        .h(32.0)
                        .px(12.0)
                        .child(
                            el().pin(Some(12.0), None, Some(12.0), Some(6.0))
                                .child(text(lbl).font(font(12.0, 640.0)).color(t.muted)),
                        ),
                );
            }
            SideRow::Place { path, label, glyph } => {
                list_col = list_col.child(place_row(s, idx, path, label, glyph, inner_w));
            }
            SideRow::Drive(d) => {
                list_col = list_col.child(drive_row(s, idx, d, inner_w));
            }
        }
    }

    let foot_h = 54.0;
    let body_h = (sh - 16.0 - foot_h).max(40.0);
    let trash_path = s.places.trash.clone();
    let trash_el = place_row(s, 9999, trash_path, say("Trash"), "trash", inner_w);

    let panel = glass(t, 26.0, if drawer { 0.96 } else { 0.88 })
        .key("sidebar-panel")
        .absolute(RIM, RIM)
        .size(sw, sh)
        .shadow(4.0, 22.0, Color::BLACK.alpha(if drawer { 0.24 } else { 0.12 }))
        .on_press(|_: &mut App| {})
        .child(
            col()
                .size(sw, sh)
                .px(8.0)
                .py(8.0)
                .child(
                    col()
                        .key("sidebar-scroll")
                        .w(inner_w)
                        .h(body_h)
                        .scroll(ScrollSpec::default())
                        .child(list_col),
                )
                .child(
                    col()
                        .w(inner_w)
                        .h(foot_h)
                        .gap(6.0)
                        .child(
                            el().w(inner_w - 20.0)
                                .h(1.0)
                                .fill(t.ink(0.09))
                                .self_center(),
                        )
                        .child(trash_el),
                ),
        );

    if drawer {
        el().key("sidebar-overlay")
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .fill(Color::BLACK.alpha(if t.dark { 0.55 } else { 0.35 }))
            .on_press(|s: &mut App| s.drawer_open = false)
            .child(panel)
    } else {
        panel
    }
}

fn place_row(s: &App, idx: usize, path: String, label: String, glyph: &'static str, w: f32) -> El {
    let t = &s.theme;
    let on = s.dir == path;
    let p_left = path.clone();
    let p_mid = path.clone();
    let p_right = path.clone();
    row()
        .key(format!("side-p-{idx}"))
        .size(w, 38.0)
        .px(12.0)
        .gap(12.0)
        .center_y()
        .radius(16.0)
        .fill(if on { t.soft() } else { t.ink(0.0) })
        .hover(if on { t.soft() } else { t.ink(0.06) })
        .cursor(Cursor::Pointer)
        .on_press(move |s: &mut App, tx: &mut Tx| s.navigate(&p_left, false, tx))
        .on_middle_press(move |s: &mut App, tx: &mut Tx| s.new_tab(&p_mid, tx))
        .on_secondary_press(move |s: &mut App, ev, _| {
            s.open_place_menu(&p_right, ev.x, ev.y);
        })
        .child(icon(glyph, 19.0, if on { t.accent_text } else { t.text }))
        .child(
            text(label)
                .font(font(13.5, if on { 660.0 } else { 530.0 }))
                .color(if on { t.accent_text } else { t.text })
                .truncate()
                .grow(1.0),
        )
}

fn drive_row(s: &App, idx: usize, d: DriveInfo, w: f32) -> El {
    let t = &s.theme;
    let on = d.mounted && s.dir == d.path;
    let h = if d.mounted { 46.0 } else { 38.0 };
    let d_click = d.clone();
    let d_menu = d.clone();
    let d_eject = d.dev.clone();
    let bar_w = (w - 42.0 - 44.0).max(32.0);
    let fill_w = (bar_w * d.used as f32).max(4.0);
    let full = d.used > 0.9;
    let can_eject = d.eject && d.mounted && !d.dev.is_empty();

    let mut content = col()
        .grow(1.0)
        .min_w(0.0)
        .gap(4.0)
        .child(
            text(d.label.clone())
                .font(font(13.5, if on { 660.0 } else { 530.0 }))
                .color(if on { t.accent_text } else { t.text })
                .opacity(if d.mounted { 1.0 } else { 0.6 })
                .truncate(),
        );
    if d.mounted {
        content = content.child(
            el().w(bar_w)
                .h(4.0)
                .radius(2.0)
                .fill(t.ink(0.1))
                .child(
                    el().size(fill_w, 4.0)
                        .radius(2.0)
                        .fill(if full { t.danger } else { rune::hex("#4cb8b6").unwrap_or(t.accent) }),
                ),
        );
    }

    let mut r = row()
        .key(format!("side-d-{idx}"))
        .size(w, h)
        .px(12.0)
        .gap(12.0)
        .center_y()
        .radius(16.0)
        .fill(if on { t.soft() } else { t.ink(0.0) })
        .hover(if on { t.soft() } else { t.ink(0.06) })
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
        .child(icon(d.icon, 19.0, if on { t.accent_text } else { t.text }).opacity(if d.mounted { 1.0 } else { 0.5 }))
        .child(content);

    // Fixed right-column slot for Eject button (faded when unavailable so rows stay aligned).
    if can_eject {
        r = r.child(
            el().key(format!("side-ej-{idx}"))
                .role("button")
                .label(say("Eject"))
                .size(28.0, 28.0)
                .radius(14.0)
                .hover(t.ink(0.1))
                .center()
                .cursor(Cursor::Pointer)
                .help(say("Eject"))
                .on_press(move |s: &mut App| s.ask_eject(&d_eject))
                .child(icon("eject", 15.0, t.muted)),
        );
    } else {
        r = r.child(el().size(28.0, 28.0));
    }
    r
}

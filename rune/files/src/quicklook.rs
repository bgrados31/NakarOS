//! Full-window QuickLook preview overlay (`Space`).
use crate::App;
use crate::model::{FileEntry, QuickPeek, human_size, kind_tint_for, plural_hidden, plural_items, plural_pages};
use nakar_kit::{
    blood,
    parts::{Button, RIM, font, glass, icon, quiet, title_font},
    words::{fill, say},
};
use rune::{Color, Cursor, El, Phase, ScrollSpec, SurfaceFit, col, el, row, text};

#[derive(Default)]
pub struct QuickState {
    pub shown: bool,
    pub entry: Option<FileEntry>,
    pub peek: Option<QuickPeek>,
    pub path: String,
    pub pos_ms: i64,
    pub dur_ms: i64,
    pub playing: bool,
    pub media_error: String,
}

impl QuickState {
    pub fn close(&mut self) {
        self.shown = false;
        self.entry = None;
        self.peek = None;
        self.path.clear();
        self.pos_ms = 0;
        self.dur_ms = 0;
        self.playing = false;
        self.media_error.clear();
    }
}

pub fn render_quicklook(s: &App, w: f32, h: f32, flat: &[FileEntry]) -> Option<El> {
    if !s.quick.shown {
        return None;
    }
    let e = s.quick.entry.as_ref()?;
    let t = &s.theme;
    let fi = flat.iter().position(|x| x.path == e.path).unwrap_or(0);
    let can_back = fi > 0;
    let can_next = fi + 1 < flat.len();
    let pages_txt = s
        .quick
        .peek
        .as_ref()
        .filter(|p| p.pages > 0)
        .map(|p| plural_pages(p.pages))
        .unwrap_or_default();
    let detail = [
        if e.is_dir { String::new() } else { human_size(e.size) },
        pages_txt,
        fill("%1 of %2", &[&(fi + 1).to_string(), &flat.len().to_string()]),
    ]
    .into_iter()
    .filter(|x| !x.is_empty())
    .collect::<Vec<_>>()
    .join("  ·  ");

    let mut tray_row = row().h(44.0).px(4.0).gap(4.0).center_y();
    if w >= 520.0 {
        let mut prev_b = Button::sign("back", say("Previous  ·  ←")).size(36.0).go(s, "ql-prev", |s, tx| s.quick_step(-1, tx));
        let mut next_b = Button::sign("forward", say("Next  ·  →")).size(36.0).go(s, "ql-next", |s, tx| s.quick_step(1, tx));
        if !can_back { prev_b = prev_b.opacity(0.35); }
        if !can_next { next_b = next_b.opacity(0.35); }
        tray_row = tray_row.child(prev_b).child(next_b);
    }
    tray_row = tray_row
        .child(Button::word(say("Open")).size(36.0).filled().go(s, "ql-open", |s, tx| s.quick_open(tx)))
        .child(Button::sign("close", say("Close  ·  Space")).size(36.0).go(s, "ql-close", |s, _| s.close_quick()));

    let tray_w = if w >= 520.0 { 220.0 } else { 140.0 };
    let head_max = (w - tray_w - 3.0 * RIM).max(120.0);

    let body_x = if w < 560.0 { 10.0 } else { 28.0 };
    let body_y = 60.0 + if w < 560.0 { 10.0 } else { 24.0 };
    let body_w = (w - 2.0 * body_x).max(80.0);
    let body_h = (h - body_y - body_x).max(80.0);

    let body = match e.cat {
        "image" => {
            if let Some(px) = s.kit.pictures.file(&s.quick.path, body_w, body_h) {
                el().size(body_w, body_h)
                    .center()
                    .child(el().size(body_w, body_h).pixels_fit(&px, SurfaceFit::Fit))
            } else {
                say_block(s, e, "image", say("Can't display"), say("It's damaged or its format isn't supported"))
            }
        }
        "video" => {
            if !s.quick.media_error.is_empty() {
                say_block(s, e, "video", say("CAN'T PLAY"), s.quick.media_error.clone())
            } else {
                let frac = if s.quick.dur_ms > 0 {
                    (s.quick.pos_ms as f32 / s.quick.dur_ms as f32).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let bar_w = (body_w * 0.72).clamp(160.0, 680.0);
                col()
                    .size(body_w, body_h)
                    .gap(12.0)
                    .center()
                    .child(
                        el().size(body_w, (body_h - 40.0).max(60.0))
                            .radius(12.0)
                            .clip_rounded(12.0)
                            .fill(Color::BLACK)
                            .cursor(Cursor::Pointer)
                            .on_press(|s: &mut App| s.quick_toggle_media())
                            .child(
                                el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                                    .pixels_fit(&s.ql_video_frame(), SurfaceFit::Fit),
                            ),
                    )
                    .child(
                        row()
                            .w(bar_w)
                            .gap(10.0)
                            .center_y()
                            .child(Button::sign(if s.quick.playing { "pause" } else { "play" }, say("Play")).size(32.0).go(s, "ql-vplay", |s, _| s.quick_toggle_media()))
                            .child(
                                el().h(16.0)
                                    .grow(1.0)
                                    .center_y()
                                    .cursor(Cursor::Pointer)
                                    .on_drag(move |s: &mut App, d, _| {
                                        if d.phase == Phase::Down || d.phase == Phase::Move {
                                            let r = (d.x / (bar_w - 84.0).max(1.0)).clamp(0.0, 1.0);
                                            s.quick_seek_frac(r);
                                        }
                                    })
                                    .child(
                                        el().w_full().h(5.0).radius(3.0).fill(t.ink(0.18))
                                            .child(el().size(((bar_w - 84.0).max(1.0)) * frac, 5.0).radius(3.0).fill(t.accent)),
                                    ),
                            )
                            .child(quiet(t, blood::music_clock(s.quick.pos_ms))),
                    )
            }
        }
        "audio" => {
            let frac = if s.quick.dur_ms > 0 {
                (s.quick.pos_ms as f32 / s.quick.dur_ms as f32).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let bar_w = body_w.min(480.0);
            let status_txt = if !s.quick.media_error.is_empty() {
                say("Can't play")
            } else {
                format!("{}  /  {}", blood::music_clock(s.quick.pos_ms), blood::music_clock(s.quick.dur_ms))
            };
            col()
                .size(body_w, body_h)
                .center()
                .gap(14.0)
                .child(Button::sign(if s.quick.playing { "pause" } else { "play" }, say("Play")).size(68.0).filled().go(s, "ql-aplay", |s, _| s.quick_toggle_media()))
                .child(text(crate::model::file_stem(&e.name, false)).font(title_font(s, 24.0)).color(t.text).truncate())
                .child(
                    el().size(bar_w, 18.0)
                        .center_y()
                        .cursor(Cursor::Pointer)
                        .on_drag(move |s: &mut App, d, _| {
                            if d.phase == Phase::Down || d.phase == Phase::Move {
                                s.quick_seek_frac((d.x / bar_w.max(1.0)).clamp(0.0, 1.0));
                            }
                        })
                        .child(el().size(bar_w, 6.0).radius(3.0).fill(t.ink(0.16)).child(el().size(bar_w * frac, 6.0).radius(3.0).fill(t.accent))),
                )
                .child(quiet(t, status_txt))
        }
        _ => match s.quick.peek.as_ref() {
            None => say_block(s, e, e.icon, say("LOADING…"), String::new()),
            Some(pk) if !pk.ok => say_block(s, e, e.icon, say("Can't read file"), pk.msg.clone()),
            Some(pk) => match pk.kind.as_str() {
                "pdf" => {
                    if let Some(px) = s.kit.pictures.file(&pk.image, body_w, body_h) {
                        el().size(body_w, body_h)
                            .center()
                            .child(el().size(body_w, body_h).pixels_fit(&px, SurfaceFit::Fit))
                    } else {
                        say_block(s, e, e.icon, say("No preview"), say("Press Enter to open with its app"))
                    }
                }
                "text" => {
                    let body_txt = if pk.text.is_empty() {
                        say("(empty)")
                    } else if pk.truncated {
                        format!("{}\n…", pk.text)
                    } else {
                        pk.text.clone()
                    };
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
                                    text(body_txt)
                                        .font(rune::tok::TextStyle {
                                            family: rune::tok::Family::intern("monospace"),
                                            ..font(13.0, 480.0)
                                        })
                                        .color(if pk.text.is_empty() { t.muted } else { t.text })
                                        .w((body_w - 48.0).max(40.0))
                                        .wrap()
                                        .shrink_by(0.0),
                                ),
                        )
                }
                "archive" => {
                    if pk.locked {
                        say_block(s, e, "lock", say("PASSWORD PROTECTED"), say("You'll be asked for it when extracting"))
                    } else {
                        let cw = body_w.min(760.0);
                        let hdr = if pk.count > pk.items.len() as u64 {
                            format!("{}  ·  {}", plural_items(pk.count as usize), pk.items.len())
                        } else {
                            plural_items(pk.count as usize)
                        };
                        let mut list = col().w(cw).shrink_by(0.0);
                        for (i, item) in pk.items.iter().enumerate() {
                            let is_d = item.ends_with('/');
                            let cat = if is_d { "dir" } else { crate::model::kind_key(blood::files_kind_of(&crate::model::file_ext(item))) };
                            list = list.child(
                                row()
                                    .w(cw)
                                    .h(30.0)
                                    .px(10.0)
                                    .gap(10.0)
                                    .center_y()
                                    .fill(if i % 2 == 1 { t.ink(0.04) } else { t.ink(0.0) })
                                    .child(icon(crate::model::kind_glyph(cat), 15.0, kind_tint_for(cat, &crate::model::file_ext(item), t.dark)))
                                    .child(text(item.clone()).font(font(13.5, 500.0)).color(t.text).truncate().grow(1.0)),
                            );
                        }
                        el().size(body_w, body_h)
                            .center()
                            .child(
                                col()
                                    .w(cw)
                                    .h(body_h)
                                    .gap(8.0)
                                    .child(text(hdr).font(font(14.0, 620.0)).color(kind_tint_for("archive", &e.suffix, t.dark)))
                                    .child(
                                        col()
                                            .w(cw)
                                            .h((body_h - 32.0).max(40.0))
                                            .scroll(ScrollSpec::default())
                                            .child(list),
                                    ),
                            )
                    }
                }
                "dir" => {
                    let title = if pk.count > 0 { plural_items(pk.count as usize) } else { say("Empty folder") };
                    let sub = if pk.hidden > 0 {
                        fill("%1  ·  Enter to open", &[&plural_hidden(pk.hidden)])
                    } else {
                        say("Press Enter to open")
                    };
                    say_block(s, e, "folder", title, sub)
                }
                _ => say_block(s, e, e.icon, say("No preview"), say("Press Enter to open with its app")),
            },
        },
    };

    Some(
        el().key("quicklook-overlay")
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .fill(t.nav.alpha(0.965))
            .on_press(|s: &mut App| s.close_quick())
            .child(el().absolute(body_x, body_y).size(body_w, body_h).on_press(|_: &mut App| {}).child(body))
            .child(
                glass(t, 22.0, 0.92)
                    .absolute(12.0, 12.0)
                    .h(44.0)
                    .max_w(head_max)
                    .px(14.0)
                    .child(
                        row()
                            .h(44.0)
                            .gap(10.0)
                            .center_y()
                            .child(icon(e.icon, 20.0, t.accent_text))
                            .child(
                                col()
                                    .min_w(0.0)
                                    .shrink()
                                    .child(text(e.name.clone()).font(title_font(s, 14.5)).color(t.text).truncate())
                                    .child(quiet(t, detail).truncate()),
                            ),
                    ),
            )
            .child(
                glass(t, 22.0, 0.92)
                    .absolute(w - tray_w - 12.0, 12.0)
                    .child(tray_row),
            ),
    )
}

fn say_block(s: &App, e: &FileEntry, ic: &'static str, title: String, line: String) -> El {
    let t = &s.theme;
    let tint = kind_tint_for(e.cat, &e.suffix, t.dark);
    let mut c = col()
        .gap(10.0)
        .center()
        .child(icon(ic, 72.0, tint))
        .child(text(title).font(title_font(s, 24.0)).color(t.text));
    if !line.is_empty() {
        c = c.child(text(line).font(font(14.0, 500.0)).color(t.muted).wrap());
    }
    el().w_full().h_full().center().child(c)
}

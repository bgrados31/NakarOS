//! Photo and video viewer: ambient backdrop, zoomed/panned image, streaming GStreamer video
//! with auto-hiding controls and subtitles, side arrows, bottom filmstrip, InfoSheet, and slideshow bar.
use crate::App;
use crate::grid::TOP_UNDER;
use crate::model::{day_name, file_dir, format_clock, human_size, pretty_path, time_hm, date_time_short};
use nakar_kit::{
    parts::{Button, RIM, font, glass, icon, quiet, title_font},
    words::{fill, say},
};
use rune::{Color, Cursor, El, Phase, ScrollSpec, SurfaceFit, Tx, col, el, row, text};

pub fn render_viewer(s: &App, w: f32, h: f32) -> El {
    let t = &s.theme;
    let cur = s.current_item();
    let full = s.fullscreen;
    let low = h < 420.0;
    let show_film = s.viewer_items.len() > 1 && !low && !full && !s.editor.open;
    let film_h = if show_film { 60.0 + 2.0 * RIM } else { RIM };
    let edge = if full || w < 700.0 { 0.0 } else { RIM };
    let sx = edge;
    let sy = if full { 0.0 } else { TOP_UNDER };
    let sw = (w - 2.0 * edge).max(80.0);
    let sh = (if full { h } else { h - sy - film_h }).max(60.0);

    let mut root = el().key("viewer-root").size(w, h).fill(if full { Color::BLACK } else { t.nav });

    // Ambient backdrop tinted by current photo (when not fullscreen)
    if !full
        && let Some(it) = cur
        && !it.video
        && let Some(px) = s.viewer_pixels(&it.path)
    {
        root = root
            .child(
                el().key("viewer-ambient")
                    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .pixels_fit(&px, SurfaceFit::Stretch)
                    .opacity(0.65),
            )
            .child(
                el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .fill(t.nav.alpha(if t.dark { 0.72 } else { 0.66 })),
            );
    }

    // Stage content
    let mut stage = el()
        .key("stage")
        .absolute(sx, sy)
        .size(sw, sh)
        .clip_rounded(0.0);

    if let Some(it) = cur {
        if it.video {
            if s.vid_failed {
                stage = stage.child(stage_note(t, say("Can't play this video")));
            } else {
                // Compute fitted video rectangle so shadow/border/VideoBar align tightly around video
                let (nat_w, nat_h) = if s.vid_w > 0 && s.vid_h > 0 {
                    (s.vid_w as f32, s.vid_h as f32)
                } else if it.w > 0 && it.h > 0 {
                    (it.w as f32, it.h as f32)
                } else {
                    (16.0, 9.0)
                };
                let fk = (sw / nat_w).min(sh / nat_h);
                let vw = (nat_w * fk).round().max(1.0);
                let vh = (nat_h * fk).round().max(1.0);
                let vx = ((sw - vw) * 0.5).round();
                let vy = ((sh - vh) * 0.5).round();

                let mut vframe = el()
                    .key("video-frame")
                    .absolute(vx, vy)
                    .size(vw, vh)
                    .fill(Color::BLACK)
                    .cursor(Cursor::Pointer)
                    .on_press(|s: &mut App, tx: &mut Tx| s.on_video_click(tx))
                    .on_pointer_move_local(|s: &mut App, e, tx| {
                        s.on_viewer_pointer_move(e.x, e.y, tx);
                    })
                    .child(
                        el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                            .pixels_fit(&s.video_frame, SurfaceFit::Fit),
                    );
                if !full {
                    vframe = vframe
                        .shadow(6.0, 24.0, Color::BLACK.alpha(0.32))
                        .border(1.0, t.ink(0.16));
                }
                stage = stage.child(vframe);

                // Subtitles (sidecar or embedded) above VideoBar
                let sub_line = s.active_subtitle_line();
                let bar_visible = s.vid_controls_awake || !s.vid_playing;
                if !sub_line.is_empty() {
                    let up = if bar_visible { 48.0 + 24.0 } else { 20.0 };
                    let fs = (vh * 0.05).clamp(15.0, 38.0);
                    let sw_sub = (vw - 40.0).max(120.0);
                    stage = stage.child(
                        row()
                            .key("video-subs")
                            .pin(Some(vx + 20.0), None, None, Some(sh - (vy + vh) + up))
                            .w(sw_sub)
                            .justify_center()
                            .child(
                                el().px(12.0)
                                    .py(4.0)
                                    .radius(8.0)
                                    .fill(Color::BLACK.alpha(0.62))
                                    .child(
                                        text(sub_line)
                                            .font(font(fs, 640.0))
                                            .color(Color::WHITE)
                                            .wrap(),
                                    ),
                            ),
                    );
                }

                // Auto-hiding VideoBar inside fitted video bounds
                if bar_visible {
                    let bw = (vw - 24.0).max(150.0);
                    let bx = vx + (vw - bw) * 0.5;
                    let by = vy + vh - 48.0 - 12.0;
                    stage = stage.child(render_video_bar(s, bx, by, bw));
                }
            }
        } else {
            // Photo stage with zoom/pan
            if s.current_failed() {
                stage = stage.child(stage_note(t, say("CAN'T OPEN THIS IMAGE")));
            } else if let Some(px) = s.viewer_pixels(&it.path) {
                let (nat_w, nat_h) = s.viewer_nat_size();
                let fit_k = if nat_w > 0.0 && nat_h > 0.0 {
                    1.0f32.min((sw / nat_w).min(sh / nat_h))
                } else {
                    1.0
                };
                let k = s.zoom_k.unwrap_or(fit_k);
                let pw = (nat_w * k).round().max(1.0);
                let ph = (nat_h * k).round().max(1.0);
                let cw = sw.max(pw);
                let ch = sh.max(ph);
                let pan_x = s.pan_x.clamp(0.0, (cw - sw).max(0.0));
                let pan_y = s.pan_y.clamp(0.0, (ch - sh).max(0.0));
                let dx = ((cw - pw) * 0.5 - pan_x).round();
                let dy = ((ch - ph) * 0.5 - pan_y).round();

                let shown_x = dx.max(0.0);
                let shown_y = dy.max(0.0);
                let shown_w = (dx + pw).min(sw) - shown_x;
                let shown_h = (dy + ph).min(sh) - shown_y;

                let mut pic = el()
                    .key("stage-photo")
                    .absolute(dx, dy)
                    .size(pw, ph)
                    .pixels_fit(&px, SurfaceFit::Stretch);
                if !full && shown_w > 1.0 && shown_h > 1.0 {
                    pic = pic
                        .shadow(6.0, 26.0, Color::BLACK.alpha(0.28))
                        .border(1.0, t.ink(0.16));
                }

                stage = stage
                    .cursor(if k > fit_k + 0.01 { Cursor::Grab } else { Cursor::Default })
                    .on_press(move |s: &mut App, tx: &mut Tx| s.on_photo_click(sw, sh, tx))
                    .on_wheel(move |s: &mut App, e, _| {
                        if e.dy != 0.0 {
                            let f = if e.dy > 0.0 { 1.15 } else { 1.0 / 1.15 };
                            s.zoom_by(f, sw, sh, e.x, e.y);
                            return true;
                        }
                        false
                    })
                    .on_drag(move |s: &mut App, d, _| {
                        s.drag_pan(d.phase, d.x, d.y, sw, sh);
                    })
                    .child(pic);
            } else {
                stage = stage.child(
                    el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                        .center()
                        .child(icon("image", 36.0, t.muted)),
                );
            }
        }
    } else {
        stage = stage.child(stage_note(t, say("No photos or videos in this folder")));
    }

    root = root.child(stage);

    // Side navigation arrows
    if s.viewer_items.len() > 1 && !s.showing && !s.editor.open {
        let arrow_h = (sh * 0.55).max(80.0);
        let ay = sy + (sh - arrow_h) * 0.5;
        root = root
            .child(side_arrow(s, -1, 0.0, ay, 76.0, arrow_h))
            .child(side_arrow(s, 1, w - 76.0, ay, 76.0, arrow_h));
    }

    // Floating zoom % pill (bottom-right when zoomed)
    if let Some(it) = cur
        && !it.video
        && !s.current_failed()
        && !s.editor.open
        && let Some(k) = s.zoom_k
    {
        let (nw, nh) = s.viewer_nat_size();
        let fit_k = if nw > 0.0 && nh > 0.0 { 1.0f32.min((sw / nw).min(sh / nh)) } else { 1.0 };
        if (k - fit_k).abs() > 0.01 {
            let pct = format!("{}%", (k * 100.0).round() as i32);
            let mut pill = Button::word(pct).size(34.0);
            pill.sign = "full";
            pill.name = say("Fit to window  ·  0");
            root = root.child(
                glass(t, 18.0, 0.9)
                    .key("zoom-pill")
                    .absolute(w - 116.0, h - 56.0)
                    .child(pill.go(s, "zoom-reset", |s, _| s.reset_zoom())),
            );
        }
    }

    // Bottom filmstrip
    if show_film {
        root = root.child(render_filmstrip(s, w, h));
    }

    // Right-hand InfoSheet
    if s.info_open && !s.showing && !s.editor.open {
        root = root.child(render_info_sheet(s, w, h));
    }

    // Slideshow floating control bar
    if s.showing && (s.show_paused || s.show_note_awake) {
        root = root.child(render_slideshow_bar(s, w, h));
    }

    root
}

fn stage_note(t: &nakar_kit::theme::Theme, msg: String) -> El {
    el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .center()
        .child(text(msg).font(font(16.0, 600.0)).color(t.muted))
}

fn side_arrow(s: &App, dir: i32, x: f32, y: f32, aw: f32, ah: f32) -> El {
    let t = &s.theme;
    let sign = if dir < 0 { "back" } else { "forward" };
    let label = if dir < 0 { say("Previous") } else { say("Next") };
    el().key(if dir < 0 { "nav-prev" } else { "nav-next" })
        .absolute(x, y)
        .size(aw, ah)
        .center()
        .cursor(Cursor::Pointer)
        .on_press(move |s: &mut App, tx: &mut Tx| s.step_viewer(dir, tx))
        .child(
            glass(t, 23.0, 0.85)
                .size(46.0, 46.0)
                .center()
                .shadow(2.0, 12.0, Color::BLACK.alpha(0.18))
                .hover(t.ink(0.14))
                .child(icon(sign, 20.0, t.text))
                .help(label),
        )
}

fn render_video_bar(s: &App, x: f32, y: f32, bw: f32) -> El {
    let dur = s.vid_dur_ms.max(1);
    let frac = (s.vid_pos_ms as f32 / dur as f32).clamp(0.0, 1.0);
    let vol = if s.vid_muted { 0.0 } else { s.prefs.volume as f32 };
    let has_tracks = s.video_sub_options().len() > 1 || s.vid_audio_tracks.len() > 1;
    let rate_lbl = format!("{}×", s.vid_rate);

    let play_btn = vid_icon_btn(
        if s.vid_playing { "pause" } else { "play" },
        say("Pause  ·  Space"),
        "vid-play",
        true,
        false,
        |s, _| s.toggle_video_play(),
    );
    let mute_btn = vid_icon_btn(
        if s.vid_muted || s.prefs.volume <= 0.001 { "mute" } else { "speaker" },
        say("Mute  ·  M"),
        "vid-mute",
        true,
        false,
        |s, _| s.toggle_video_mute(),
    );
    let subs_btn = vid_icon_btn(
        "subs",
        say("Subtitles and audio  ·  S"),
        "vid-subs",
        has_tracks,
        !s.active_sub_id.is_empty(),
        move |s, _| s.open_video_tracks_menu(x + bw - 140.0, y - 160.0),
    );
    let full_btn = vid_icon_btn(
        "full",
        say("Fullscreen  ·  F"),
        "vid-full",
        true,
        s.fullscreen,
        |s, tx| s.toggle_fullscreen(tx),
    );

    let rate_btn = row()
        .key("vid-rate")
        .role("button")
        .label(say("Speed"))
        .h(32.0)
        .px(8.0)
        .center()
        .radius(16.0)
        .cursor(Cursor::Pointer)
        .hover(Color::WHITE.alpha(0.16))
        .on_press(|s: &mut App| s.cycle_video_rate())
        .child(text(rate_lbl).font(font(12.0, 650.0)).color(Color::WHITE));

    let fixed_left = 44.0 + 48.0;
    let fixed_right = 46.0 + 38.0 + 38.0 + 44.0 + 38.0 + if bw >= 440.0 { 88.0 } else { 0.0 };
    let seek_w = (bw - fixed_left - fixed_right - 24.0).max(52.0);

    let mut bar = row()
        .key("video-bar")
        .absolute(x, y)
        .size(bw, 48.0)
        .px(6.0)
        .gap(4.0)
        .center_y()
        .radius(24.0)
        .fill(Color::srgba_u8(0x10, 0x10, 0x12, 194))
        .border(1.0, Color::WHITE.alpha(0.14))
        .on_press(|_: &mut App| {})
        .child(play_btn)
        .child(
            text(format_clock(s.vid_pos_ms))
                .font(font(12.0, 620.0))
                .color(Color::WHITE)
                .w(42.0),
        )
        .child(video_slider("vid-seek", seek_w, frac, |s, v| {
            let target = (v as f64 * s.vid_dur_ms as f64).round() as i64;
            s.seek_video(target);
        }));

    if bw >= 260.0 {
        bar = bar.child(
            text(format_clock(s.vid_dur_ms))
                .font(font(12.0, 500.0))
                .color(Color::WHITE.alpha(0.75))
                .w(42.0),
        );
    }
    bar = bar.child(mute_btn);
    if bw >= 440.0 {
        bar = bar.child(video_slider("vid-vol", 80.0, vol, |s, v| {
            s.set_video_volume(v as f64);
        }));
    }
    bar = bar.child(subs_btn);
    if bw >= 320.0 {
        bar = bar.child(rate_btn);
    }
    bar.child(full_btn)
}

fn vid_icon_btn(
    sign: &'static str,
    tip: String,
    key: &'static str,
    enabled: bool,
    on: bool,
    act: impl Fn(&mut App, &mut Tx) + 'static,
) -> El {
    let mut b = el()
        .key(key)
        .role("button")
        .label(tip.clone())
        .size(34.0, 34.0)
        .radius(17.0)
        .center()
        .fill(if on { Color::WHITE.alpha(0.22) } else { Color::TRANSPARENT })
        .help(tip)
        .child(icon(sign, 16.0, Color::WHITE));
    if enabled {
        b = b.cursor(Cursor::Pointer).hover(Color::WHITE.alpha(0.16)).on_press(act);
    } else {
        b = b.opacity(0.35);
    }
    b
}

fn video_slider(
    key: &'static str,
    w: f32,
    val: f32,
    on_change: impl Fn(&mut App, f32) + Clone + 'static,
) -> El {
    let knob = 12.0;
    let x = (knob * 0.5) + val.clamp(0.0, 1.0) * (w - knob).max(1.0);
    let cb = on_change.clone();
    el().key(key)
        .size(w, 28.0)
        .cursor(Cursor::Pointer)
        .on_press(move |s: &mut App| { let _ = &cb; let _ = s; })
        .on_drag(move |s: &mut App, d, _| {
            let v = ((d.x - knob * 0.5) / (w - knob).max(1.0)).clamp(0.0, 1.0);
            if d.phase == Phase::Down || d.phase == Phase::Move || d.phase == Phase::Up {
                on_change(s, v);
            }
        })
        .child(
            el().absolute(0.0, 12.0)
                .size(w, 4.0)
                .radius(2.0)
                .fill(Color::WHITE.alpha(0.28)),
        )
        .child(
            el().absolute(0.0, 12.0)
                .size(x.max(4.0), 4.0)
                .radius(2.0)
                .fill(Color::WHITE),
        )
        .child(
            el().absolute(x - knob * 0.5, 8.0)
                .size(knob, knob)
                .radius(knob * 0.5)
                .fill(Color::WHITE),
        )
}

fn render_filmstrip(s: &App, w: f32, _h: f32) -> El {
    let t = &s.theme;
    let max_w = (w - 64.0).min(760.0).max(120.0);
    let mut strip = row().key("filmstrip-row").h(48.0).gap(4.0).center_y().shrink_by(0.0);
    for (idx, it) in s.viewer_items.iter().enumerate() {
        let on = idx == s.viewer_index;
        let tw = if on { 66.0 } else { 38.0 };
        let th = if on { 48.0 } else { 38.0 };
        let px = s.thumb_pixels(it, tw, th);
        let mut sw = el()
            .key(format!("film-{idx}"))
            .role("button")
            .label(it.name.clone())
            .size(tw, th)
            .shrink_by(0.0)
            .radius(if on { 12.0 } else { 8.0 })
            .clip_rounded(if on { 12.0 } else { 8.0 })
            .fill(t.ink(0.08))
            .cursor(Cursor::Pointer)
            .on_press(move |s: &mut App, tx: &mut Tx| s.select_viewer_index(idx, tx));
        if let Some(p) = px {
            sw = sw.pixels_fit(&p, SurfaceFit::Fill);
        } else {
            sw = sw.center().child(icon(if it.video { "video" } else { "image" }, 14.0, t.muted));
        }
        if on {
            sw = sw.border(2.5, t.accent);
        }
        strip = strip.child(sw);
    }

    let total_w: f32 = s
        .viewer_items
        .iter()
        .enumerate()
        .map(|(i, _)| if i == s.viewer_index { 66.0 } else { 38.0 } + 4.0)
        .sum::<f32>()
        .max(40.0)
        - 4.0;
    let inner_w = total_w.min(max_w);
    row()
        .key("filmstrip-place")
        .pin(Some(RIM), None, Some(RIM), Some(RIM))
        .justify_center()
        .child(
            glass(t, 22.0, 0.9)
                .h(60.0)
                .px(8.0)
                .center_y()
                .shadow(4.0, 20.0, Color::BLACK.alpha(0.14))
                .child(
                    el().key("filmstrip-scroll")
                        .w(inner_w)
                        .h(48.0)
                        .scroll_x()
                        .child(strip),
                ),
        )
}

fn render_info_sheet(s: &App, w: f32, h: f32) -> El {
    let t = &s.theme;
    let it = s.current_item();
    let sw = 320.0f32.min((w - 2.0 * RIM).max(200.0));
    let max_h = (h - TOP_UNDER - 60.0 - 2.0 * RIM).max(160.0);

    let mut content = col().w(sw - 40.0).shrink_by(0.0).gap(6.0);
    let date_title = it.map(|i| day_name(i.taken)).unwrap_or_else(|| say("No date"));
    let time_sub = it.map(|i| time_hm(i.taken)).unwrap_or_default();
    content = content
        .child(text(date_title).font(title_font(&s.kit, 19.0)).color(t.text).wrap())
        .child(quiet(t, time_sub))
        .child(el().h(6.0));

    if let Some(item) = it {
        content = content.child(
            row()
                .key("info-rename")
                .role("button")
                .label(say("Rename"))
                .w_full()
                .px(14.0)
                .py(10.0)
                .gap(8.0)
                .center_y()
                .radius(14.0)
                .fill(t.ink(0.05))
                .hover(t.ink(0.10))
                .cursor(Cursor::Pointer)
                .on_press(|s: &mut App, tx: &mut Tx| s.open_rename_prompt(tx))
                .child(
                    text(item.name.clone())
                        .font(font(13.5, 620.0))
                        .color(t.text)
                        .grow(1.0)
                        .min_w(0.0)
                        .wrap(),
                )
                .child(icon("pencil", 16.0, t.muted)),
        );
        content = content.child(el().h(6.0));

        // File rows
        let res = if !item.video && !s.current_failed() {
            let (nw, nh) = s.viewer_nat_size();
            if nw > 0.0 && nh > 0.0 {
                format!("{} × {}", nw.round() as u32, nh.round() as u32)
            } else {
                String::new()
            }
        } else if item.video && s.vid_w > 0 && s.vid_h > 0 {
            format!("{} × {}", s.vid_w, s.vid_h)
        } else {
            String::new()
        };
        let sz_txt = [res, human_size(item.size)]
            .into_iter()
            .filter(|x| !x.is_empty())
            .collect::<Vec<_>>()
            .join("  ·  ");
        if !sz_txt.is_empty() {
            content = content.child(info_row(t, say("SIZE"), sz_txt, None));
        }
        let mod_txt = date_time_short(item.mtime);
        if !mod_txt.is_empty() {
            content = content.child(info_row(t, say("MODIFIED"), mod_txt, None));
        }

        // EXIF rows
        let place_lbl = say("PLACE");
        for (k, v) in &s.exif.rows {
            let url = if k == &place_lbl && !s.exif.map_url.is_empty() {
                Some(s.exif.map_url.clone())
            } else {
                None
            };
            let display = if url.is_some() {
                format!("{v}\n{}", say("View on map"))
            } else {
                v.clone()
            };
            content = content.child(info_row(t, k.clone(), display, url));
        }
        content = content.child(info_row(t, say("FOLDER"), pretty_path(&file_dir(&item.path)), None));
    }

    glass(t, 26.0, if t.dark { 0.88 } else { 0.90 })
        .key("info-sheet")
        .absolute(w - sw - RIM, TOP_UNDER)
        .w(sw)
        .max_h(max_h)
        .shadow(4.0, 24.0, Color::BLACK.alpha(0.18))
        .on_press(|_: &mut App| {})
        .child(
            col()
                .w(sw)
                .max_h(max_h)
                .padding(20.0)
                .scroll(ScrollSpec::default())
                .child(content),
        )
}

fn info_row(
    t: &nakar_kit::theme::Theme,
    label: String,
    val: String,
    link_url: Option<String>,
) -> El {
    let is_link = link_url.is_some();
    let mut r = row()
        .w_full()
        .py(5.0)
        .gap(8.0)
        .child(
            text(label)
                .font(font(12.0, 560.0))
                .color(t.muted)
                .w(96.0)
                .shrink_by(0.0),
        )
        .child(
            text(val)
                .font(font(12.5, 500.0))
                .color(if is_link { t.accent_text } else { t.text })
                .grow(1.0)
                .min_w(0.0)
                .wrap(),
        );
    if let Some(url) = link_url {
        r = r
            .cursor(Cursor::Pointer)
            .on_press(move |_: &mut App| crate::bridge::open_url(&url));
    }
    r
}

fn render_slideshow_bar(s: &App, _w: f32, _h: f32) -> El {
    let t = &s.theme;
    let cur = s.current_item();
    let status = if cur.is_some_and(|i| i.video) {
        fill(
            "%1 of %2  ·  full video",
            &[&(s.viewer_index + 1).to_string(), &s.viewer_items.len().to_string()],
        )
    } else {
        fill(
            "%1 of %2  ·  every %3 s",
            &[
                &(s.viewer_index + 1).to_string(),
                &s.viewer_items.len().to_string(),
                &s.slide_secs.to_string(),
            ],
        )
    };
    row()
        .key("slideshow-bar")
        .pin(Some(RIM), None, Some(RIM), Some(28.0))
        .justify_center()
        .child(
            glass(t, 22.0, 0.92)
                .h(48.0)
                .px(10.0)
                .gap(8.0)
                .center_y()
                .shadow(4.0, 20.0, Color::BLACK.alpha(0.22))
                .child(
                    Button::sign(if s.show_paused { "play" } else { "pause" }, say("Space"))
                        .size(34.0)
                        .go(s, "show-pause", |s, tx| s.pause_slideshow(tx)),
                )
                .child(text(status).font(font(13.0, 620.0)).color(t.text).px(6.0))
                .child(Button::sign("minus", say("Faster  ·  ↑")).size(32.0).go(s, "show-fast", |s, tx| s.speed_slideshow(-1, tx)))
                .child(Button::sign("plus", say("Slower  ·  ↓")).size(32.0).go(s, "show-slow", |s, tx| s.speed_slideshow(1, tx)))
                .child(Button::sign("close", say("End  ·  Esc")).size(32.0).go(s, "show-stop", |s, tx| s.stop_slideshow(tx))),
        )
}

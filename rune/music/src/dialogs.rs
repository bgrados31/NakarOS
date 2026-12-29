//! Dialogs and anchored menus for Music: Sound & equalizer, Playlist/URL dialog, Delete confirm, and context menus.
use crate::{
    App,
    model::{Track, eq_band_labels, eq_presets, plural, rate_text, replay_gain_options},
    widgets::bar_slider,
};
use nakar_kit::{
    blood,
    parts::{Button, boxed, dialog, font, glass, icon, input, quiet, segments, title_font},
    words::{fill, say},
};
use rune::{
    Align, Color, Cursor, Drag, El, Key, KeyEvent, Phase, Side, TextEdit, Transition, Tx, col, el, row, text,
};

#[derive(Clone)]
pub struct MenuItem {
    pub label: String,
    pub sign: &'static str,
    pub key: &'static str,
    pub act: &'static str,
    pub enabled: bool,
    pub danger: bool,
    pub checked: Option<bool>,
    pub sep: bool,
}

impl MenuItem {
    pub fn item(label: String, sign: &'static str, key: &'static str, act: &'static str) -> Self {
        Self { label, sign, key, act, enabled: true, danger: false, checked: None, sep: false }
    }
    pub fn danger(mut self) -> Self { self.danger = true; self }
    pub fn enabled(mut self, ok: bool) -> Self { self.enabled = ok; self }
    pub fn checked(mut self, on: bool) -> Self { self.checked = Some(on); self }
    pub fn sep() -> Self {
        Self { label: String::new(), sign: "", key: "", act: "", enabled: false, danger: false, checked: None, sep: true }
    }
}

pub struct MenuPopup {
    pub anchor: String,
    pub items: Vec<MenuItem>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlMode {
    Create,
    Rename,
    AddTrack,
    SaveQueue,
    OpenUrl,
}

pub struct PlDialog {
    pub mode: PlMode,
    pub target_id: String,
    pub pending: Vec<Track>,
    pub edit: TextEdit,
}

impl PlDialog {
    pub fn create(tracks: Vec<Track>) -> Self {
        Self { mode: PlMode::Create, target_id: String::new(), pending: tracks, edit: TextEdit::new("") }
    }
    pub fn save_queue() -> Self {
        Self { mode: PlMode::SaveQueue, target_id: String::new(), pending: Vec::new(), edit: TextEdit::new("") }
    }
    pub fn rename(id: String, current: &str) -> Self {
        Self { mode: PlMode::Rename, target_id: id, pending: Vec::new(), edit: TextEdit::new(current) }
    }
    pub fn add_track(track: Track) -> Self {
        Self { mode: PlMode::AddTrack, target_id: String::new(), pending: vec![track], edit: TextEdit::new("") }
    }
    pub fn open_url() -> Self {
        Self { mode: PlMode::OpenUrl, target_id: String::new(), pending: Vec::new(), edit: TextEdit::new("") }
    }
}

pub struct ConfirmDialog {
    pub id: String,
    pub title: String,
    pub body: String,
    pub accept: String,
}

pub fn menu_view(s: &App) -> Option<El> {
    let m = s.menu.as_ref()?;
    let t = &s.theme;
    let mut inside = col().gap(2.0).min_w(284.0);
    for (i, item) in m.items.iter().enumerate() {
        if item.sep {
            inside = inside.child(el().w_full().h(1.0).my(4.0).fill(t.ink(0.1)));
            continue;
        }
        let act = item.act;
        let ink = if item.danger { t.danger } else { t.text };
        let ic_ink = if item.danger { t.danger } else if item.checked == Some(true) { t.accent_text } else { t.muted };
        let mut r = row()
            .key(format!("menu-item-{i}"))
            .role("menuitem")
            .label(item.label.clone())
            .focusable(false)
            .w_full()
            .h(34.0)
            .px(10.0)
            .gap(10.0)
            .center_y()
            .radius(10.0)
            .opacity(if item.enabled { 1.0 } else { 0.38 })
            .child(icon(item.sign, 15.0, ic_ink))
            .child(text(item.label.clone()).font(font(13.0, 560.0)).color(ink).grow(1.0).truncate());
        if item.checked == Some(true) {
            r = r.child(icon("check", 14.0, t.accent_text));
        } else if !item.key.is_empty() {
            r = r.child(text(item.key.to_owned()).font(font(11.5, 500.0)).color(t.muted));
        }
        if item.enabled {
            r = r.hover(t.ink(0.08)).cursor(Cursor::Pointer).on_press(move |s: &mut App, tx: &mut Tx| {
                s.menu = None;
                s.run_action(act, tx);
            });
        }
        inside = inside.child(r);
    }
    Some(
        glass(t, 16.0, 0.96)
            .key("ctx-menu")
            .role("menu")
            .anchored(m.anchor.clone(), Side::Bottom, Align::End, 6.0)
            .padding(6.0)
            .modal(true, |s: &mut App| s.menu = None)
            .transition(Transition::opacity())
            .child(inside),
    )
}

pub fn audio_dialog_view(s: &App, win_w: f32) -> Option<El> {
    if !s.audio_open {
        return None;
    }
    let t = &s.theme;
    let a = &s.state.audio;
    let dlg_w: f32 = 560.0;
    let inner_w = dlg_w.min((win_w - 64.0).max(280.0)) - 48.0;

    let mut body = col()
        .w_full()
        .gap(16.0)
        .child(
            col().gap(2.0)
                .child(text(say("Sound & equalizer")).role("heading").font(title_font(s, 18.0)).color(t.text))
                .child(text(say("Changes apply immediately and are remembered")).font(font(13.0, 500.0)).color(t.muted)),
        );

    // 10-band equalizer (flush row matching ReplayGain, Crossfade, Speed, and Output edges)
    let eq_toggle = row()
        .key("eq-enable")
        .role("switch")
        .label(say("10-band equalizer"))
        .checked(a.eq_enabled)
        .focusable(false)
        .w_full()
        .min_h(44.0)
        .gap(10.0)
        .center_y()
        .radius(12.0)
        .cursor(Cursor::Pointer)
        .on_press(|s: &mut App| {
            let next = !s.state.audio.eq_enabled;
            let preset = s.state.audio.eq_preset.clone();
            let bands = s.state.audio.eq_bands;
            s.set_eq(next, &preset, Some(bands));
        })
        .child(
            col().grow(1.0).min_w(0.0).gap(1.0)
                .child(text(say("10-band equalizer")).font(font(14.0, 640.0)).color(t.text).truncate())
                .child(quiet(t, say("Adjust bass, mids, and treble")).truncate()),
        )
        .child(nakar_kit::parts::rail(t, a.eq_enabled));
    let mut eq_col = col().w_full().gap(10.0).child(eq_toggle);

    if a.eq_enabled {
        let mut presets_row = row().w_full().flex_wrap().gap(6.0);
        for (pid, label) in eq_presets() {
            let on = a.eq_preset == pid;
            presets_row = presets_row.child(
                Button::word(label)
                    .size(32.0)
                    .on(on)
                    .go(s, format!("eq-pre-{pid}"), move |s, _| {
                        let bands = blood::music_eq_preset(pid);
                        s.set_eq(true, pid, bands);
                    })
                    .focusable(false),
            );
        }
        eq_col = eq_col.child(presets_row);

        let names = eq_band_labels();
        let band_w = ((inner_w - 36.0) / 10.0).floor().max(24.0);
        let mut bands_row = row().w_full().h(152.0).gap(4.0);
        for i in 0..10 {
            let db = a.eq_bands[i].clamp(-12.0, 12.0);
            let norm = ((db + 12.0) / 24.0) as f32;
            let knob_y = ((1.0 - norm) * (108.0 - 16.0)).round();
            let db_lbl = if db > 0.0 {
                format!("+{}", db.round() as i32)
            } else {
                format!("{}", db.round() as i32)
            };
            let track = el()
                .key(format!("eq-band-{i}"))
                .role("slider")
                .label(names[i].to_owned())
                .size(24.0, 108.0)
                .cursor(Cursor::Pointer)
                .on_drag(move |s: &mut App, d: &mut Drag, _| {
                    let next_db = blood::music_eq_from_y(d.y, 108.0);
                    let mut copy = s.state.audio.eq_bands;
                    copy[i] = next_db;
                    s.state.audio.eq_enabled = true;
                    s.state.audio.eq_preset = "custom".into(); // untranslated
                    s.state.audio.eq_bands = copy;
                    if d.phase == Phase::Up {
                        s.set_eq(true, "custom", Some(copy)); // untranslated
                    }
                })
                .child(el().absolute(10.0, 0.0).size(4.0, 108.0).radius(2.0).fill(t.ink(0.14)))
                .child(el().absolute(7.0, 54.0).size(10.0, 1.0).fill(t.ink(0.28)))
                .child(el().absolute(4.0, knob_y).size(16.0, 16.0).radius(8.0).fill(t.accent_text).shadow(1.0, 3.0, Color::BLACK.alpha(0.2)));

            bands_row = bands_row.child(
                col().w(band_w).h(152.0).items_center().justify_between()
                    .child(text(db_lbl).font(font(11.0, 500.0)).color(t.muted))
                    .child(track)
                    .child(text(names[i].to_owned()).font(font(11.0, 500.0)).color(t.muted)),
            );
        }
        eq_col = eq_col.child(bands_row);
    }

    body = body
        .child(eq_col)
        .child(el().w_full().h(1.0).fill(t.ink(0.08)));

    // ReplayGain
    body = body.child(
        col().w_full().gap(8.0)
            .child(text(say("Volume leveling (ReplayGain)")).font(font(14.0, 640.0)).color(t.text))
            .child(segments(s, "rg-seg", &a.replay_gain, replay_gain_options(), |s, id| {
                let preamp = s.state.audio.replay_gain_preamp;
                s.set_replay_gain(id, preamp);
            })),
    );

    // Crossfade
    let cf_lbl = if a.crossfade_ms > 0 {
        fill("%1 s", &[&format!("{:.1}", a.crossfade_ms as f64 / 1000.0)])
    } else {
        say("Gapless")
    };
    body = body.child(
        col().w_full().gap(6.0)
            .child(row().w_full().justify_between().center_y()
                .child(text(say("Crossfade")).font(font(14.0, 640.0)).color(t.text))
                .child(quiet(t, cf_lbl)))
            .child(bar_slider(s, "audio-cf", say("Crossfade"), a.crossfade_ms as f32 / 12000.0, inner_w, 8.0, true, false, |s, v| {
                let secs = (v * 12.0).round() as u32;
                s.set_crossfade(secs * 1000);
            })),
    );

    // Speed
    let mut speed_row = row().w_full().flex_wrap().gap(6.0);
    for r in [0.75f64, 1.0, 1.25, 1.5, 1.75, 2.0] {
        let on = (a.rate - r).abs() < 0.02;
        speed_row = speed_row.child(
            Button::word(rate_text(r))
                .size(32.0)
                .on(on)
                .go(s, format!("spd-{}", (r * 100.0) as i32), move |s, _| s.set_rate(r))
                .focusable(false),
        );
    }
    body = body.child(
        col().w_full().gap(6.0)
            .child(row().w_full().justify_between().center_y()
                .child(text(say("Playback speed")).font(font(14.0, 640.0)).color(t.text))
                .child(quiet(t, rate_text(a.rate))))
            .child(speed_row),
    );

    // Audio outputs
    if !s.outputs.is_empty() {
        let mut outs = col().w_full().gap(4.0);
        for (i, dev) in s.outputs.iter().enumerate() {
            let chosen = a.output == dev.id || (a.output.is_empty() && dev.id == "auto");
            let id = dev.id.clone();
            let lbl = if !dev.name.is_empty() { dev.name.clone() } else { dev.id.clone() };
            outs = outs.child(
                row()
                    .key(format!("out-{i}"))
                    .role("button")
                    .label(lbl.clone())
                    .focusable(false)
                    .w_full()
                    .h(40.0)
                    .px(12.0)
                    .gap(10.0)
                    .center_y()
                    .radius(12.0)
                    .fill(if chosen { t.soft() } else { t.ink(0.03) })
                    .hover(t.ink(0.08))
                    .cursor(Cursor::Pointer)
                    .on_press(move |s: &mut App| s.set_output(&id))
                    .child(icon("speaker", 16.0, if chosen { t.accent_text } else { t.muted }))
                    .child(text(lbl).font(font(13.5, if chosen { 640.0 } else { 500.0 })).color(t.text).grow(1.0).truncate()),
            );
        }
        body = body.child(
            col().w_full().gap(6.0)
                .child(text(say("Audio output")).font(font(14.0, 640.0)).color(t.text))
                .child(outs),
        );
    }

    body = body.child(
        row().w_full().justify_end().child(
            Button::word(say("Close")).filled().size(36.0).go(s, "audio-close", |s, _| s.audio_open = false).focusable(false),
        ),
    );

    Some(dialog(s, "audio-dialog", say("Sound & equalizer"), dlg_w, |s: &mut App| s.audio_open = false, body))
}

pub fn playlist_dialog_view(s: &App) -> Option<El> {
    let d = s.pl_dlg.as_ref()?;
    let t = &s.theme;
    let title = match d.mode {
        PlMode::Rename => say("Rename playlist"),
        PlMode::AddTrack => say("Add to playlist"),
        PlMode::OpenUrl => say("Open link or podcast"),
        PlMode::SaveQueue => say("Save queue as playlist"),
        PlMode::Create => say("New playlist"),
    };
    let sub = match d.mode {
        PlMode::OpenUrl => say("Paste a video link, public playlist, or podcast RSS feed"),
        PlMode::AddTrack => say("Pick an existing playlist or create a new one"),
        _ => String::new(),
    };
    let accept_lbl = match d.mode {
        PlMode::Rename => say("Save"),
        PlMode::OpenUrl => say("Open"),
        PlMode::AddTrack => say("Create & add"),
        _ => say("Create"),
    };
    let hint = match d.mode {
        PlMode::OpenUrl => say("https://…"),
        PlMode::AddTrack => say("Or type a new playlist name"),
        _ => say("Playlist name"),
    };

    let mut body = col().w_full().gap(12.0).child(
        col().gap(4.0)
            .child(text(title.clone()).role("heading").font(title_font(s, 18.0)).color(t.text))
            .children((!sub.is_empty()).then(|| text(sub).font(font(13.0, 500.0)).color(t.muted).wrap())),
    );

    if d.mode == PlMode::AddTrack {
        let owned: Vec<_> = s.playlists.iter().filter(|p| p.owned).collect();
        if !owned.is_empty() {
            let mut list = col().w_full().gap(4.0);
            for (i, pl) in owned.iter().enumerate() {
                let pl_id = pl.id.clone();
                let pending = d.pending.clone();
                list = list.child(
                    row()
                        .key(format!("add-pl-{i}"))
                        .role("button")
                        .label(pl.title.clone())
                        .focusable(false)
                        .w_full()
                        .h(44.0)
                        .px(12.0)
                        .gap(10.0)
                        .center_y()
                        .radius(12.0)
                        .fill(t.ink(0.03))
                        .hover(t.ink(0.08))
                        .cursor(Cursor::Pointer)
                        .on_press(move |s: &mut App| {
                            s.add_to_playlist(&pl_id, pending.clone());
                            s.pl_dlg = None;
                        })
                        .child(icon("playlist", 16.0, t.accent_text))
                        .child(text(pl.title.clone()).font(font(13.5, 600.0)).color(t.text).grow(1.0).truncate())
                        .child(quiet(t, plural(pl.count, "song", "songs"))),
                );
            }
            body = body.child(list);
        }
    }

    let fld = boxed(
        t,
        "",
        input(t, "dlg-input", &d.edit, &hint, false)
            .autofocus()
            .on_edit_opt(rune::edit_access_opt(|s: &mut App| s.pl_dlg.as_mut().map(|x| &mut x.edit)))
            .on_submit(|s: &mut App, _| s.submit_pl_dialog())
            .on_input_key(|s: &mut App, e: &KeyEvent, _| {
                if e.key == Key::Escape {
                    s.pl_dlg = None;
                    return true;
                }
                false
            }),
    );
    body = body.child(fld);

    let can = !d.edit.text.trim().is_empty();
    let go = Button::word(accept_lbl).filled().size(36.0);
    let go = if can {
        go.go(s, "pl-accept", |s, _| s.submit_pl_dialog()).focusable(false)
    } else {
        go.go(s, "pl-accept", |_, _| {}).focusable(false).opacity(0.42).cursor(Cursor::Default)
    };
    body = body.child(
        row().w_full().gap(8.0).justify_end()
            .child(Button::word(say("Cancel")).plain().size(36.0).go(s, "pl-cancel", |s, _| s.pl_dlg = None).focusable(false))
            .child(go),
    );

    Some(dialog(s, "pl-dialog", title, 460.0, |s: &mut App| s.pl_dlg = None, body))
}

pub fn confirm_dialog_view(s: &App) -> Option<El> {
    let c = s.confirm.as_ref()?;
    let t = &s.theme;
    let body = col()
        .w_full()
        .gap(14.0)
        .child(
            col().gap(4.0)
                .child(text(c.title.clone()).role("heading").font(title_font(s, 18.0)).color(t.text).wrap())
                .child(text(c.body.clone()).font(font(13.0, 500.0)).color(t.muted).wrap()),
        )
        .child(
            row().w_full().gap(8.0).justify_end()
                .child(Button::word(say("Cancel")).plain().size(36.0).go(s, "cf-cancel", |s, _| s.confirm = None).focusable(false))
                .child(Button::word(c.accept.clone()).filled().danger().size(36.0).go(s, "cf-accept", |s, _| s.submit_confirm()).focusable(false)),
        );
    Some(dialog(s, "cf-dialog", c.title.clone(), 440.0, |s: &mut App| s.confirm = None, body))
}

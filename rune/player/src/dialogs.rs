//! Menus and dialogs for Player: anchored MenuPopup, playlist PromptDialog,
//! Remove playlist ConfirmDialog, and TagEditorDialog (`E`).
use crate::{
    App,
    model::{Song, TagInfo, file_name},
    widgets::cover_art,
};
use nakar_kit::{
    parts::{Button, boxed, dialog, font, glass, icon, input, quiet, title_font},
    words::say,
};
use rune::{Align, Cursor, El, FileDialogOptions, Key, KeyEvent, Side, TextEdit, Transition, Tx, col, el, row, text};

#[derive(Clone)]
pub struct MenuItem {
    pub label: String,
    pub sign: &'static str,
    pub key: &'static str,
    pub act: String,
    pub enabled: bool,
    pub danger: bool,
    pub checked: Option<bool>,
    pub sep: bool,
}

impl MenuItem {
    pub fn item(label: String, sign: &'static str, key: &'static str, act: impl Into<String>) -> Self {
        Self { label, sign, key, act: act.into(), enabled: true, danger: false, checked: None, sep: false }
    }
    pub fn danger(mut self) -> Self { self.danger = true; self }
    pub fn checked(mut self, on: bool) -> Self { self.checked = Some(on); self }
    pub fn sep() -> Self {
        Self { label: String::new(), sign: "", key: "", act: String::new(), enabled: false, danger: false, checked: None, sep: true }
    }
}

#[derive(Clone)]
pub enum MenuKind {
    Songs { songs: Vec<Song>, queue_index: Option<usize> },
    AddToList { paths: Vec<String> },
    Thing { id: String },
    Now,
    Sort,
}

pub struct MenuPopup {
    pub anchor: String,
    pub kind: MenuKind,
    pub items: Vec<MenuItem>,
    pub selected: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PromptMode {
    NewList,
    RenameList,
}

pub struct PromptDialog {
    pub mode: PromptMode,
    pub old_name: String,
    pub pending_paths: Vec<String>,
    pub edit: TextEdit,
}

pub struct ConfirmDialog {
    pub name: String,
    pub thing_id: String,
    pub title: String,
    pub body: String,
    pub accept: String,
}

pub struct TagEditorDialog {
    pub path: String,
    pub info: Option<TagInfo>,
    pub new_cover: String, // "" keep · path · "-" remove
    pub saving: bool,
    pub error: String,
    pub title: TextEdit,
    pub artist: TextEdit,
    pub album: TextEdit,
    pub date: TextEdit,
    pub track: TextEdit,
    pub genre: TextEdit,
    pub seq: u64,
}

impl TagEditorDialog {
    pub fn new(path: String, seq: u64) -> Self {
        Self {
            path,
            info: None,
            new_cover: String::new(),
            saving: false,
            error: String::new(),
            title: TextEdit::new(""),
            artist: TextEdit::new(""),
            album: TextEdit::new(""),
            date: TextEdit::new(""),
            track: TextEdit::new(""),
            genre: TextEdit::new(""),
            seq,
        }
    }

    pub fn fill_from(&mut self, info: TagInfo) {
        self.title = TextEdit::new(&info.title);
        self.artist = TextEdit::new(&info.artist);
        self.album = TextEdit::new(&info.album);
        self.date = TextEdit::new(&info.date);
        self.track = TextEdit::new(&info.track);
        self.genre = TextEdit::new(&info.genre);
        if !info.ok {
            self.error = nakar_kit::words::fill("Can't read: %1", &[&info.msg]);
        }
        self.info = Some(info);
    }

    pub fn field_mut(&mut self, idx: usize) -> Option<&mut TextEdit> {
        match idx {
            0 => Some(&mut self.title),
            1 => Some(&mut self.artist),
            2 => Some(&mut self.album),
            3 => Some(&mut self.date),
            4 => Some(&mut self.track),
            5 => Some(&mut self.genre),
            _ => None,
        }
    }
}

pub fn menu_view(s: &App) -> Option<El> {
    let m = s.menu.as_ref()?;
    let t = &s.theme;
    let mut inside = col().gap(2.0).min_w(260.0);
    for (i, item) in m.items.iter().enumerate() {
        if item.sep {
            inside = inside.child(el().w_full().h(1.0).my(4.0).fill(t.ink(0.1)));
            continue;
        }
        let act = item.act.clone();
        let active = m.selected == i;
        let ink = if item.danger { t.danger } else { t.text };
        let ic_ink = if item.danger {
            t.danger
        } else if item.checked == Some(true) {
            t.accent_text
        } else {
            t.muted
        };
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
            .fill(if active { t.ink(0.08) } else { rune::Color::TRANSPARENT })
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
                s.run_menu_action(&act, tx);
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

pub fn prompt_dialog_view(s: &App) -> Option<El> {
    let d = s.prompt.as_ref()?;
    let t = &s.theme;
    let title = match d.mode {
        PromptMode::NewList => say("New playlist"),
        PromptMode::RenameList => say("Rename"),
    };
    let accept_lbl = match d.mode {
        PromptMode::NewList => say("Create"),
        PromptMode::RenameList => say("Change"),
    };
    let can = !d.edit.text.trim().is_empty();
    let fld = boxed(
        t,
        "",
        input(t, "prompt-input", &d.edit, &say("Playlist name"), false)
            .autofocus()
            .on_edit_opt(rune::edit_access_opt(|s: &mut App| s.prompt.as_mut().map(|x| &mut x.edit)))
            .on_submit(|s: &mut App, tx| s.submit_prompt(tx))
            .on_input_key(|s: &mut App, e: &KeyEvent, _| {
                if e.key == Key::Escape {
                    s.prompt = None;
                    return true;
                }
                false
            }),
    );
    let go = Button::word(accept_lbl).filled().size(36.0);
    let go = if can {
        go.go(s, "prompt-accept", |s, tx| s.submit_prompt(tx)).focusable(false)
    } else {
        go.go(s, "prompt-accept", |_, _| {}).focusable(false).opacity(0.42).cursor(Cursor::Default)
    };
    let body = col()
        .w_full()
        .gap(12.0)
        .child(text(title.clone()).role("heading").font(title_font(s, 18.0)).color(t.text))
        .child(fld)
        .child(
            row()
                .w_full()
                .gap(8.0)
                .justify_end()
                .child(Button::word(say("Cancel")).plain().size(36.0).go(s, "prompt-cancel", |s, _| s.prompt = None).focusable(false))
                .child(go),
        );
    Some(dialog(s, "prompt-dialog", title, 440.0, |s: &mut App| s.prompt = None, body))
}

pub fn confirm_dialog_view(s: &App) -> Option<El> {
    let c = s.confirm.as_ref()?;
    let t = &s.theme;
    let body = col()
        .w_full()
        .gap(14.0)
        .child(
            col()
                .gap(4.0)
                .child(text(c.title.clone()).role("heading").font(title_font(s, 18.0)).color(t.text).wrap())
                .child(text(c.body.clone()).font(font(13.0, 500.0)).color(t.muted).wrap()),
        )
        .child(
            row()
                .w_full()
                .gap(8.0)
                .justify_end()
                .child(Button::word(say("Cancel")).plain().size(36.0).go(s, "cf-cancel", |s, _| s.confirm = None).focusable(false))
                .child(Button::word(c.accept.clone()).filled().danger().size(36.0).go(s, "cf-accept", |s, _| s.submit_confirm()).focusable(false)),
        );
    Some(dialog(s, "cf-dialog", c.title.clone(), 440.0, |s: &mut App| s.confirm = None, body))
}

pub fn tag_editor_view(s: &App, win_w: f32) -> Option<El> {
    let ed = s.tag_editor.as_ref()?;
    let t = &s.theme;
    let dlg_w: f32 = 600.0;
    let stacked = win_w < 620.0;
    let ready = ed.info.as_ref().is_some_and(|i| i.ok);
    let cover_ok = ed.info.as_ref().is_some_and(|i| i.cover_ok);
    let has_cover = ed.new_cover != "-"
        && (!ed.new_cover.is_empty() || ed.info.as_ref().is_some_and(|i| i.cover));

    let shown_cover = if ed.new_cover == "-" {
        String::new()
    } else if !ed.new_cover.is_empty() {
        ed.new_cover.clone()
    } else if ed.info.as_ref().is_some_and(|i| i.cover) {
        if ed.path == s.cur_path() && !s.active_cover.is_empty() {
            s.active_cover.clone()
        } else {
            s.lib.song(&ed.path).map(|it| it.cover.clone()).unwrap_or_default()
        }
    } else {
        String::new()
    };

    let mut body = col().w_full().gap(14.0).child(
        col()
            .gap(2.0)
            .child(text(say("EDIT TAGS")).role("heading").font(title_font(s, 18.0)).color(t.text))
            .child(quiet(t, file_name(&ed.path)).truncate()),
    );

    if ed.info.is_none() {
        body = body.child(row().w_full().h(120.0).center().child(quiet(t, say("Loading…"))));
    } else if ready {
        let art_sz = if stacked { 112.0 } else { 150.0 };
        let art_box = if !shown_cover.is_empty() {
            cover_art(s, &shown_cover, &ed.path, "music", art_sz, 16.0, false)
        } else {
            el()
                .size(art_sz, art_sz)
                .radius(16.0)
                .fill(t.ink(0.06))
                .border(1.0, t.ink(0.14))
                .center()
                .padding(10.0)
                .child(
                    text(say(if !cover_ok {
                        "This format doesn't support cover art"
                    } else {
                        "No cover art"
                    }))
                    .font(font(11.0, 600.0))
                    .color(t.muted)
                    .align(Align::Center)
                    .wrap(),
                )
        };
        let mut cover_col = col().w(if stacked { (dlg_w.min(win_w - 64.0) - 48.0).max(160.0) } else { 150.0 }).items_center().gap(8.0).child(art_box);
        if cover_ok {
            let mut btns = row().gap(6.0).justify_center().child(
                Button::word(say("Change…"))
                    .size(30.0)
                    .go(s, "tag-cover-pick", |_, tx| {
                        let opts = FileDialogOptions {
                            title: say("Choose cover art"),
                            filters: vec![(say("Images"), vec!["jpg".into(), "jpeg".into(), "png".into(), "webp".into()])], // untranslated
                            ..Default::default()
                        };
                        tx.open_file(opts, |s: &mut App, res, _| {
                            if let Ok(Some(path)) = res
                                && let Some(ed) = s.tag_editor.as_mut()
                            {
                                ed.new_cover = path.to_string_lossy().into_owned();
                            }
                        });
                    })
                    .focusable(false),
            );
            let rm_btn = Button::word(say("REMOVE")).size(30.0);
            btns = btns.child(if has_cover {
                rm_btn.go(s, "tag-cover-rm", |s, _| {
                    if let Some(ed) = s.tag_editor.as_mut() {
                        ed.new_cover = "-".into(); // untranslated
                    }
                }).focusable(false)
            } else {
                rm_btn.go(s, "tag-cover-rm", |_, _| {}).focusable(false).opacity(0.32).cursor(Cursor::Default)
            });
            cover_col = cover_col.child(btns);
        }

        let specs: [(&str, &str, &TextEdit, usize); 6] = [
            ("tag-title", "TITLE", &ed.title, 0),
            ("tag-artist", "ARTIST", &ed.artist, 1),
            ("tag-album", "ALBUM", &ed.album, 2),
            ("tag-date", "Year", &ed.date, 3),
            ("tag-track", "Track", &ed.track, 4),
            ("tag-genre", "GENRE", &ed.genre, 5),
        ];
        let mut fields_col = col().grow(1.0).min_w(0.0).gap(8.0);
        for (key, lbl, edit, idx) in specs {
            let mut inp = input(t, key, edit, "", false)
                .on_edit_opt(rune::edit_access_opt(move |s: &mut App| {
                    s.tag_editor.as_mut().and_then(|x| x.field_mut(idx))
                }))
                .on_submit(|s: &mut App, tx| s.save_tags(tx))
                .on_input_key(|s: &mut App, e: &KeyEvent, _| {
                    if e.key == Key::Escape {
                        if s.tag_editor.as_ref().is_some_and(|x| !x.saving) {
                            s.tag_editor = None;
                        }
                        return true;
                    }
                    false
                });
            if idx == 0 {
                inp = inp.autofocus();
            }
            fields_col = fields_col.child(
                col()
                    .w_full()
                    .gap(3.0)
                    .child(text(say(lbl)).font(font(11.0, 640.0)).color(t.muted))
                    .child(boxed(t, "", inp)),
            );
        }

        let content = if stacked {
            col().w_full().gap(14.0).items_center().child(cover_col).child(fields_col)
        } else {
            row().w_full().gap(18.0).items_start().child(cover_col).child(fields_col)
        };
        body = body.child(content);
    }

    if !ed.error.is_empty() {
        body = body.child(text(ed.error.clone()).font(font(12.5, 560.0)).color(t.danger).wrap());
    }

    let can_save = ready && !ed.saving;
    let save_btn = Button::word(say(if ed.saving { "SAVING…" } else { "SAVE" })).filled().size(36.0);
    let save_btn = if can_save {
        save_btn.go(s, "tag-save", |s, tx| s.save_tags(tx)).focusable(false)
    } else {
        save_btn.go(s, "tag-save", |_, _| {}).focusable(false).opacity(0.42).cursor(Cursor::Default)
    };
    let cancel_btn = Button::word(say("Cancel")).plain().size(36.0);
    let cancel_btn = if !ed.saving {
        cancel_btn.go(s, "tag-cancel", |s, _| s.tag_editor = None).focusable(false)
    } else {
        cancel_btn.go(s, "tag-cancel", |_, _| {}).focusable(false).opacity(0.42).cursor(Cursor::Default)
    };
    body = body.child(row().w_full().gap(8.0).justify_end().child(cancel_btn).child(save_btn));

    Some(dialog(s, "tag-dialog", say("EDIT TAGS"), dlg_w, |s: &mut App| {
        if s.tag_editor.as_ref().is_some_and(|x| !x.saving) {
            s.tag_editor = None;
        }
    }, body))
}

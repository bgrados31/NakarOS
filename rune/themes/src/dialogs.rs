//! Dialogs and anchored menus for Themes: Ask, Menu, Make (wallpaper/lock), Share, Give, and Enter (Social sign-in).
use crate::{
    App,
    model::{Piece, active_palette, active_wallpaper, pretty_path, s_of},
    scenes::{lock_scene, photo_scene},
};
use nakar_kit::{
    blood,
    parts::{Button, boxed, dialog, font, glass, icon, input, segments, switch, title_font},
    place,
    state::nakar,
    words::{fill, said, say},
};
use rune::{
    Align, Color, Cursor, El, FileDialogOptions, Key, KeyEvent, Side, TextEdit, Transition, Tx, col, el, row, text,
};
use serde_json::{Value, json};
use std::rc::Rc;

pub struct MenuItem {
    pub label: String,
    pub sign: &'static str,
    pub key: &'static str,
    pub act: &'static str,
    pub sep: bool,
}

impl MenuItem {
    pub fn item(label: String, sign: &'static str, key: &'static str, act: &'static str) -> Self {
        Self { label, sign, key, act, sep: false }
    }
    pub fn sep() -> Self {
        Self { label: String::new(), sign: "", key: "", act: "", sep: true }
    }
}

pub struct MenuPopup {
    pub anchor: String,
    pub items: Vec<MenuItem>,
}

pub struct AskDialog {
    pub title: String,
    pub about: String,
    pub accept: String,
    pub is_input: bool,
    pub secret: bool,
    pub edit: TextEdit,
    pub error: String,
    pub busy: bool,
    pub danger: bool,
    pub on_confirm: Option<Rc<dyn Fn(&mut App, &mut Tx)>>,
    pub on_text: Option<Rc<dyn Fn(&mut App, String, &mut Tx)>>,
}

impl AskDialog {
    pub fn confirm(title: String, about: String, accept: String, danger: bool, act: impl Fn(&mut App, &mut Tx) + 'static) -> Self {
        Self {
            title,
            about,
            accept,
            is_input: false,
            secret: false,
            edit: TextEdit::new(""),
            error: String::new(),
            busy: false,
            danger,
            on_confirm: Some(Rc::new(act)),
            on_text: None,
        }
    }

    pub fn prompt(title: String, initial: &str, accept: String, secret: bool, act: impl Fn(&mut App, String, &mut Tx) + 'static) -> Self {
        Self {
            title,
            about: String::new(),
            accept,
            is_input: true,
            secret,
            edit: TextEdit::new(initial),
            error: String::new(),
            busy: false,
            danger: false,
            on_confirm: None,
            on_text: Some(Rc::new(act)),
        }
    }
}

pub struct MakeDialog {
    pub lock: bool,
    pub name: TextEdit,
    pub day: String,
    pub night: String,
    pub place: &'static str,
    pub size: f32,
    pub stack: bool,
    pub tinted: bool,
    pub bare: bool,
    pub veil: f32,
    pub error: String,
    pub busy: bool,
}

impl MakeDialog {
    pub fn new(lock: bool) -> Self {
        let initial = if lock { say("My lock screen") } else { String::new() };
        Self {
            lock,
            name: TextEdit::new(&initial),
            day: String::new(),
            night: String::new(),
            place: "center",
            size: 1.0,
            stack: false,
            tinted: false,
            bare: false,
            veil: 0.2,
            error: String::new(),
            busy: false,
        }
    }

    pub fn style(&self) -> Value {
        json!({
            "clock": { "place": self.place, "size": self.size, "stack": self.stack, "color": if self.tinted { "accent" } else { "white" } },
            "veil": self.veil,
            "card": if self.bare { "bare" } else { "card" },
        })
    }

    pub fn can_accept(&self) -> bool {
        !self.busy && !self.name.text.trim().is_empty() && (self.lock || !self.day.is_empty())
    }
}

pub struct ShareDialog {
    pub piece: Piece,
    pub author: TextEdit,
    pub about: TextEdit,
    pub own_rights: bool,
    pub done: Option<Value>,
    pub error: String,
    pub busy: bool,
}

impl ShareDialog {
    pub fn new(p: Piece) -> Self {
        let author = TextEdit::new(&p.author);
        let about = TextEdit::new(&p.about);
        Self { piece: p, author, about, own_rights: false, done: None, error: String::new(), busy: false }
    }

    pub fn can_accept(&self) -> bool {
        !self.busy && !self.author.text.trim().is_empty() && !self.about.text.trim().is_empty() && self.own_rights
    }
}

pub struct GiveDialog {
    pub piece: Piece,
    pub chosen: Vec<String>,
    pub notes: TextEdit,
    pub before: bool,
}

impl GiveDialog {
    pub fn new(p: Piece, chosen: Vec<String>, before: bool) -> Self {
        Self { piece: p, chosen, notes: TextEdit::new(""), before }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnterStep {
    Web,
    New,
    Pin,
    Lost,
    Words,
    Kept,
}

pub struct EnterDialog {
    pub step: EnterStep,
    pub code: String,
    pub link: String,
    pub known: String,
    pub words: String,
    pub again: bool,
    pub copied: bool,
    pub name: TextEdit,
    pub user: TextEdit,
    pub pin: TextEdit,
    pub one: TextEdit,
    pub error: String,
    pub busy: bool,
}

impl EnterDialog {
    pub fn new(step: EnterStep) -> Self {
        Self {
            step,
            code: String::new(),
            link: String::new(),
            known: String::new(),
            words: String::new(),
            again: false,
            copied: false,
            name: TextEdit::new(""),
            user: TextEdit::new(""),
            pin: TextEdit::new(""),
            one: TextEdit::new(""),
            error: String::new(),
            busy: false,
        }
    }

    pub fn clear_secrets(&mut self) {
        self.pin = TextEdit::new("");
        self.one = TextEdit::new("");
        self.words.clear();
    }

    pub fn can_accept(&self) -> bool {
        if self.busy {
            return false;
        }
        match self.step {
            EnterStep::New => {
                !self.name.text.trim().is_empty()
                    && !self.user.text.trim().is_empty()
                    && self.pin.text.trim().len() >= 6
            }
            EnterStep::Pin | EnterStep::Words => !self.one.text.trim().is_empty(),
            _ => false,
        }
    }
}

pub fn menu_view(s: &App) -> Option<El> {
    let m = s.menu.as_ref()?;
    let t = &s.theme;
    let mut inside = col().gap(2.0).min_w(210.0);
    for (i, item) in m.items.iter().enumerate() {
        if item.sep {
            inside = inside.child(el().w_full().h(1.0).my(4.0).fill(t.ink(0.1)));
            continue;
        }
        let act = item.act;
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
            .hover(t.ink(0.08))
            .cursor(Cursor::Pointer)
            .on_press(move |s: &mut App, tx: &mut Tx| {
                s.menu = None;
                s.run_action(act, tx);
            })
            .child(icon(item.sign, 15.0, t.muted))
            .child(text(item.label.clone()).font(font(13.0, 560.0)).color(t.text).grow(1.0).truncate());
        if !item.key.is_empty() {
            r = r.child(text(item.key.to_owned()).font(font(11.5, 500.0)).color(t.muted));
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

pub fn ask_view(s: &App) -> Option<El> {
    let d = s.ask.as_ref()?;
    let t = &s.theme;
    let mut body = col().w_full().gap(14.0);
    let mut head = col().w_full().gap(4.0).child(text(d.title.clone()).role("heading").font(title_font(s, 18.0)).color(t.text).wrap());
    if !d.about.is_empty() {
        head = head.child(text(d.about.clone()).font(font(13.0, 500.0)).color(t.muted).wrap());
    }
    body = body.child(head);
    if d.is_input {
        let mut fld = input(t, "ask-entry", &d.edit, &d.title, d.secret)
            .autofocus()
            .on_submit(|s: &mut App, tx: &mut Tx| submit_ask(s, tx))
            .on_input_key(|s: &mut App, e: &KeyEvent, _| {
                if e.key == Key::Escape {
                    s.close_ask();
                    return true;
                }
                false
            });
        fld = fld.on_edit_opt(rune::edit_access_opt(|s: &mut App| s.ask.as_mut().map(|a| &mut a.edit)));
        body = body.child(boxed(t, if d.secret { "lock" } else { "" }, fld));
    }
    if !d.error.is_empty() {
        body = body.child(text(d.error.clone()).role("alert").font(font(12.5, 560.0)).color(t.danger).wrap());
    }
    let can = !d.busy && (!d.is_input || !d.edit.text.trim().is_empty());
    let go = Button::word(d.accept.clone()).filled().size(36.0);
    let go = if d.danger { go.danger() } else { go };
    let accept_btn = if can {
        go.go(s, "ask-accept", |s, tx| submit_ask(s, tx)).focusable(false)
    } else {
        go.go(s, "ask-accept", |_, _| {}).focusable(false).opacity(0.42).cursor(Cursor::Default)
    };
    body = body.child(
        row().w_full().gap(8.0).justify_end()
            .child(Button::word(say("Cancel")).plain().size(36.0).go(s, "ask-cancel", |s, _| s.close_ask()).focusable(false))
            .child(accept_btn),
    );
    Some(dialog(s, "ask-dialog", d.title.clone(), 440.0, |s: &mut App| s.close_ask(), body))
}

fn submit_ask(s: &mut App, tx: &mut Tx) {
    let (is_input, val, confirm, on_text) = {
        let Some(d) = s.ask.as_mut() else { return };
        if d.busy || (d.is_input && d.edit.text.trim().is_empty()) {
            return;
        }
        (d.is_input, d.edit.text.trim().to_owned(), d.on_confirm.clone(), d.on_text.clone())
    };
    s.close_ask();
    if is_input {
        if let Some(cb) = on_text {
            cb(s, val, tx);
        }
    } else if let Some(cb) = confirm {
        cb(s, tx);
    }
}

pub fn make_view(s: &App, win_w: f32, win_h: f32) -> Option<El> {
    let m = s.make.as_ref()?;
    let t = &s.theme;
    let wide = m.lock && (win_w - 80.0).min(960.0) >= 820.0;
    let dlg_w: f32 = if m.lock { 920.0 } else { 520.0 };
    let inner_w = dlg_w.min((win_w - 64.0).max(280.0)) - 48.0;
    let left_w = if wide { ((inner_w - 24.0) * 0.5).floor() } else { inner_w };
    let spot_w = ((left_w - 12.0) * 0.5).floor();
    let spot_h = (spot_w * 9.0 / 16.0).round().max(88.0);

    let photo_slot = |which: &'static str, file: &str, label: String| -> El {
        let can_clear = !file.is_empty() && (which == "night" || m.lock);
        let mut box_el = el()
            .key(format!("make-photo-{which}"))
            .role("button")
            .label(label.clone())
            .focusable(false)
            .size(spot_w, spot_h)
            .radius(16.0)
            .clip_rounded(16.0)
            .fill(t.ink(0.06))
            .border(1.0, t.ink(0.14))
            .cursor(Cursor::Pointer)
            .on_press(move |_: &mut App, tx: &mut Tx| {
                let filters = vec![(say("Images"), vec!["jpg".into(), "jpeg".into(), "png".into(), "webp".into()])];
                tx.open_file(FileDialogOptions { title: say("Choose a photo"), filters, ..Default::default() }, move |s: &mut App, got, _| {
                    if let Ok(Some(p)) = got && let Some(mk) = &mut s.make {
                        let path = p.to_string_lossy().into_owned();
                        if which == "day" {
                            if mk.name.text.trim().is_empty() {
                                mk.name.text = blood::themes_stem_name(&path);
                            }
                            mk.day = path;
                        } else {
                            mk.night = path;
                        }
                    }
                });
            });
        if !file.is_empty() {
            box_el = box_el.child(photo_scene(s, file, "", false, spot_w, spot_h, 16.0));
        } else {
            box_el = box_el.child(
                col().size(spot_w, spot_h).center().gap(6.0).px(8.0)
                    .child(icon(if which == "day" { "sun" } else { "moon" }, 22.0, t.accent_text))
                    .child(text(label).font(font(12.5, 520.0)).color(t.muted).wrap().align(Align::Center)),
            );
        }
        if can_clear {
            box_el = box_el.child(
                el().pin(None, Some(8.0), Some(8.0), None)
                    .child(Button::sign("close", say("Remove")).size(28.0).go(s, format!("make-clear-{which}"), move |s, _| {
                        if let Some(mk) = &mut s.make {
                            if which == "day" { mk.day.clear(); } else { mk.night.clear(); }
                        }
                    }).focusable(false)),
            );
        }
        box_el
    };

    let mut preview_col = col().w(left_w).gap(12.0);
    if m.lock {
        let pw = left_w.min((win_h * 0.34 * 16.0 / 9.0).max(160.0));
        let ph = (pw * 9.0 / 16.0).round();
        let pal = active_palette(s.using(), t.dark);
        let back = if t.dark && !m.night.is_empty() {
            m.night.clone()
        } else if !m.day.is_empty() {
            m.day.clone()
        } else {
            active_wallpaper(s.using(), &s.local, t.dark)
        };
        preview_col = preview_col.child(row().w_full().justify_center().child(lock_scene(s, &m.style(), &back, &pal, t.dark, "Ana", 16.0, pw, ph))); // untranslated
    }
    let name_field = boxed(
        t,
        "",
        input(t, "make-name", &m.name, &say("Name"), false)
            .autofocus()
            .on_edit_opt(rune::edit_access_opt(|s: &mut App| s.make.as_mut().map(|mk| &mut mk.name)))
            .on_submit(|s: &mut App, _| s.submit_make())
            .on_input_key(|s: &mut App, e: &KeyEvent, _| {
                if e.key == Key::Escape { s.make = None; return true; }
                false
            }),
    );
    preview_col = preview_col
        .child(name_field)
        .child(
            row().w_full().gap(12.0)
                .child(photo_slot("day", &m.day, if m.lock { say("Your wallpaper, or choose a photo") } else { say("Choose a photo") }))
                .child(photo_slot("night", &m.night, say("Another for the night, if you like"))),
        );

    let main_area = if m.lock {
        let picks = col().w(if wide { inner_w - left_w - 24.0 } else { inner_w }).gap(4.0)
            .child(row().w_full().min_h(44.0).px(10.0).justify_between().center_y().gap(8.0)
                .child(text(say("Clock")).font(font(13.0, 580.0)).color(t.text))
                .child(segments(s, "mk-place", m.place, vec![
                    ("center".into(), say("Center")), ("top".into(), say("Top")), ("left".into(), say("Left")), ("corner".into(), say("Corner")),
                ], |s, id| if let Some(mk) = &mut s.make { mk.place = match id { "top" => "top", "left" => "left", "corner" => "corner", _ => "center" }; })))
            .child(row().w_full().min_h(44.0).px(10.0).justify_between().center_y().gap(8.0)
                .child(text(say("Clock size")).font(font(13.0, 580.0)).color(t.text))
                .child(segments(s, "mk-size", &format!("{}", m.size), vec![
                    ("0.7".into(), say("Small")), ("1".into(), say("Medium")), ("1.4".into(), say("Large")), ("1.8".into(), say("Huge")),
                ], |s, id| if let Some(mk) = &mut s.make { mk.size = id.parse().unwrap_or(1.0); })))
            .child(row().w_full().min_h(44.0).px(10.0).justify_between().center_y().gap(8.0)
                .child(text(say("Darken the photo")).font(font(13.0, 580.0)).color(t.text))
                .child(segments(s, "mk-veil", &format!("{}", m.veil), vec![
                    ("0".into(), said("No", "amount")), ("0.2".into(), say("A little")), ("0.45".into(), say("Quite")),
                ], |s, id| if let Some(mk) = &mut s.make { mk.veil = id.parse().unwrap_or(0.2); })))
            .child(switch(s, "mk-stack", &say("Hours over minutes"), "", m.stack, |s, _| if let Some(mk) = &mut s.make { mk.stack = !mk.stack; }))
            .child(switch(s, "mk-tint", &say("Clock in the theme’s color"), "", m.tinted, |s, _| if let Some(mk) = &mut s.make { mk.tinted = !mk.tinted; }))
            .child(switch(s, "mk-bare", &say("No card behind the password"), "", m.bare, |s, _| if let Some(mk) = &mut s.make { mk.bare = !mk.bare; }));
        if wide { row().w_full().gap(24.0).child(preview_col).child(picks) } else { col().w_full().gap(12.0).child(preview_col).child(picks) }
    } else {
        preview_col
    };

    let can = m.can_accept();
    let save_btn = Button::word(say("Save")).filled().size(36.0);
    let save_btn = if can {
        save_btn.go(s, "make-save", |s, _| s.submit_make()).focusable(false)
    } else {
        save_btn.go(s, "make-save", |_, _| {}).focusable(false).opacity(0.42).cursor(Cursor::Default)
    };
    let mut body = col().w_full().gap(14.0)
        .child(text(if m.lock { say("Create a lock screen") } else { say("Add a wallpaper") }).role("heading").font(title_font(s, 18.0)).color(t.text))
        .child(main_area);
    if !m.error.is_empty() {
        body = body.child(text(m.error.clone()).role("alert").font(font(12.5, 560.0)).color(t.danger).wrap());
    }
    body = body.child(
        row().w_full().gap(8.0).justify_end()
            .child(Button::word(say("Cancel")).plain().size(36.0).go(s, "make-cancel", |s, _| s.make = None).focusable(false))
            .child(save_btn),
    );
    Some(dialog(s, "make-dialog", say(if m.lock { "Create a lock screen" } else { "Add a wallpaper" }), dlg_w, |s: &mut App| s.make = None, body))
}

pub fn share_view(s: &App) -> Option<El> {
    let sh = s.share.as_ref()?;
    let t = &s.theme;
    let mut body = col().w_full().gap(14.0);
    if let Some(done) = &sh.done {
        let p = s_of(&done["path"]);
        let sz = done["size"].as_f64().unwrap_or(0.0);
        let url = s_of(&done["url"]).to_owned();
        let show_path = p.to_owned();
        body = body
            .child(text(say("It’s ready to upload")).role("heading").font(title_font(s, 18.0)).color(t.text))
            .child(text(say("1. Sign in to GitHub on the page that opens. It’s free.")).font(font(13.0, 500.0)).color(t.text).wrap())
            .child(text(say("2. Drag the file that you’ll see selected in Files into the box.")).font(font(13.0, 500.0)).color(t.text).wrap())
            .child(text(say("3. Send it. It’s checked on its own and published once it’s approved.")).font(font(13.0, 500.0)).color(t.text).wrap())
            .child(text(fill("The file: %1 (%2)", &[&pretty_path(p, &s.home), &place::size(sz)])).font(font(12.5, 500.0)).color(t.muted).wrap());
        if done["code"] == true {
            body = body.child(
                row().w_full().padding(12.0).gap(8.0).radius(12.0).fill(Color::srgb_u8(217, 154, 43).alpha(0.16))
                    .child(icon("info", 16.0, Color::srgb_u8(217, 154, 43)))
                    .child(text(say("It includes code, so someone will have to read it first and it may take longer.")).font(font(12.5, 500.0)).color(t.text).wrap().grow(1.0)),
            );
        }
        body = body.child(
            row().w_full().gap(8.0).justify_end()
                .child(Button::word(say("Close")).plain().size(36.0).go(s, "share-close", |s, _| s.share = None).focusable(false))
                .child(Button::word(say("Open the page")).filled().size(36.0).go(s, "share-open", move |s, _| {
                    let _ = std::process::Command::new("xdg-open").arg(&url).spawn();
                    nakar(&["show", &show_path]);
                    s.share = None;
                }).focusable(false)),
        );
    } else {
        let can = sh.can_accept();
        let go = Button::word(say("Continue")).filled().size(36.0);
        let go = if can {
            go.go(s, "share-go", |s, _| s.submit_share()).focusable(false)
        } else {
            go.go(s, "share-go", |_, _| {}).focusable(false).opacity(0.42).cursor(Cursor::Default)
        };
        body = body
            .child(col().gap(4.0)
                .child(text(say("Share in the gallery")).role("heading").font(title_font(s, 18.0)).color(t.text))
                .child(text(say("Anyone will be able to see it and get it.")).font(font(13.0, 500.0)).color(t.muted)))
            .child(boxed(t, "", input(t, "share-author", &sh.author, &say("How you want to sign it"), false)
                .autofocus()
                .on_edit_opt(rune::edit_access_opt(|s: &mut App| s.share.as_mut().map(|x| &mut x.author)))))
            .child(boxed(t, "", input(t, "share-about", &sh.about, &say("What it is, in one sentence"), false)
                .on_edit_opt(rune::edit_access_opt(|s: &mut App| s.share.as_mut().map(|x| &mut x.about)))
                .on_submit(|s: &mut App, _| s.submit_share())))
            .child(switch(s, "share-own", &say("The images are mine or free to share"), &say("Art from games, films, or brands isn’t allowed. You can still use it on your computer."), sh.own_rights, |s, _| {
                if let Some(x) = &mut s.share { x.own_rights = !x.own_rights; }
            }));
        if !sh.error.is_empty() {
            body = body.child(text(sh.error.clone()).role("alert").font(font(12.5, 560.0)).color(t.danger).wrap());
        }
        body = body.child(
            row().w_full().gap(8.0).justify_end()
                .child(Button::word(say("Cancel")).plain().size(36.0).go(s, "share-cancel", |s, _| s.share = None).focusable(false))
                .child(go),
        );
    }
    Some(dialog(s, "share-dialog", say("Share in the gallery"), 480.0, |s: &mut App| s.share = None, body))
}

pub fn give_view(s: &App) -> Option<El> {
    let g = s.give.as_ref()?;
    let t = &s.theme;
    let friends: Vec<&Value> = crate::model::list(&s.circle["friends"]).iter().filter(|f| s_of(&f["bond"]) == "friend").collect();
    let mut rows = col().w_full().gap(2.0);
    for f in friends {
        let id = s_of(&f["id"]).to_owned();
        let name = s_of(&f["name"]).to_owned();
        let user = s_of(&f["user"]);
        let hint = if user.is_empty() { String::new() } else { format!("@{user}") }; // untranslated
        let on = g.chosen.contains(&id);
        rows = rows.child(switch(s, &format!("give-{id}"), &name, &hint, on, move |s, _| {
            if let Some(gv) = &mut s.give {
                if let Some(pos) = gv.chosen.iter().position(|x| x == &id) {
                    gv.chosen.remove(pos);
                } else {
                    gv.chosen.push(id.clone());
                }
            }
        }));
    }
    let can = !g.chosen.is_empty();
    let go = Button::word(say(if g.before { "Send" } else { "Share" })).filled().size(36.0);
    let go = if can {
        go.go(s, "give-go", |s, _| s.submit_give()).focusable(false)
    } else {
        go.go(s, "give-go", |_, _| {}).focusable(false).opacity(0.42).cursor(Cursor::Default)
    };
    let body = col().w_full().gap(14.0)
        .child(col().gap(4.0)
            .child(text(say(if g.before { "Send your changes" } else { "Share with your friends" })).role("heading").font(title_font(s, 18.0)).color(t.text))
            .child(text(g.piece.name.clone()).font(font(13.0, 500.0)).color(t.muted)))
        .child(rows)
        .child(boxed(t, "", input(t, "give-notes", &g.notes, &say(if g.before { "What’s new? (optional)" } else { "Say something about it (optional)" }), false)
            .on_edit_opt(rune::edit_access_opt(|s: &mut App| s.give.as_mut().map(|x| &mut x.notes)))
            .on_submit(|s: &mut App, _| s.submit_give())))
        .child(text(say("Only the ones you choose will be able to see it and get it.")).font(font(12.5, 500.0)).color(t.muted).wrap())
        .child(
            row().w_full().gap(8.0).justify_end()
                .child(Button::word(say("Cancel")).plain().size(36.0).go(s, "give-cancel", |s, _| s.give = None).focusable(false))
                .child(go),
        );
    Some(dialog(s, "give-dialog", say("Share with your friends"), 480.0, |s: &mut App| s.give = None, body))
}

pub fn enter_view(s: &App) -> Option<El> {
    let e = s.enter.as_ref()?;
    let t = &s.theme;
    let title = match e.step {
        EnterStep::Web => say("Sign in"),
        EnterStep::Pin => say("Hello again"),
        EnterStep::Lost => say("Forgot your PIN?"),
        EnterStep::Words => say("Your twelve words"),
        EnterStep::Kept => say("Keep these twelve words"),
        EnterStep::New => say("How your friends will see you"),
    };
    let mut body = col().w_full().gap(12.0);
    let mut head = col().w_full().gap(4.0).child(text(title.clone()).role("heading").font(title_font(s, 18.0)).color(t.text));
    if e.step == EnterStep::Pin && !e.known.is_empty() {
        head = head.child(text(format!("@{}", e.known)).font(font(13.0, 500.0)).color(t.muted)); // untranslated
    }
    body = body.child(head);

    let about = match e.step {
        EnterStep::Web if !e.link.is_empty() => say("Sign in with Google or GitHub on the page that has opened, and check that it shows this same code."),
        EnterStep::Web if e.error.is_empty() => say("Getting ready…"),
        EnterStep::Pin => say("Write your PIN to bring your friends and your themes back to this computer."),
        EnterStep::Lost => say("With your twelve words you come back without losing anything. If you don’t have them either, you can start over with the same username, but you’ll have to add your friends again."),
        EnterStep::Words => say("Write them in order, separated by spaces."),
        EnterStep::Kept => say("If one day you forget your PIN, they’re the only way back. Write them down somewhere safe and don’t give them to anyone. You can see them again in Social."),
        _ => String::new(),
    };
    if !about.is_empty() {
        body = body.child(text(about).font(font(13.0, 500.0)).color(t.text).wrap());
    }
    if e.step == EnterStep::Web && !e.code.is_empty() {
        body = body.child(row().w_full().justify_center().py(6.0).child(text(e.code.clone()).font(title_font(s, 34.0)).color(t.text)));
    }
    if e.step == EnterStep::Kept {
        body = body.child(
            el().w_full().padding(14.0).radius(14.0).fill(t.ink(0.06))
                .child(text(e.words.clone()).font(rune::tok::TextStyle { family: rune::tok::Family::Mono, ..font(14.0, 500.0) }).color(t.text).wrap()),
        );
    }
    if e.step == EnterStep::New {
        body = body
            .child(boxed(t, "", input(t, "ent-name", &e.name, &say("Your name"), false).autofocus()
                .on_edit_opt(rune::edit_access_opt(|s: &mut App| s.enter.as_mut().map(|x| &mut x.name)))))
            .child(boxed(t, "", input(t, "ent-user", &e.user, &say("Your username, so they can find you"), false)
                .on_edit_opt(rune::edit_access_opt(|s: &mut App| s.enter.as_mut().map(|x| &mut x.user)))))
            .child(boxed(t, "lock", input(t, "ent-pin", &e.pin, &say("A PIN with at least 6 characters"), true)
                .on_edit_opt(rune::edit_access_opt(|s: &mut App| s.enter.as_mut().map(|x| &mut x.pin)))
                .on_submit(|s: &mut App, _| s.submit_enter())))
            .child(text(say("The PIN locks what is yours and isn’t kept anywhere, so you’ll be asked for it on another computer.")).font(font(12.5, 500.0)).color(t.muted).wrap());
    }
    if matches!(e.step, EnterStep::Pin | EnterStep::Words) {
        let secret = e.step == EnterStep::Pin;
        let hint = if secret { say("Your PIN") } else { String::new() };
        body = body.child(boxed(
            t,
            if secret { "lock" } else { "" },
            input(t, "ent-one", &e.one, &hint, secret)
                .autofocus()
                .on_edit_opt(rune::edit_access_opt(|s: &mut App| s.enter.as_mut().map(|x| &mut x.one)))
                .on_submit(|s: &mut App, _| s.submit_enter()),
        ));
    }
    if !e.error.is_empty() {
        body = body.child(text(e.error.clone()).role("alert").font(font(12.5, 560.0)).color(t.danger).wrap());
    }

    let mut btns = row().w_full().gap(8.0).justify_end();
    match e.step {
        EnterStep::Web => {
            btns = btns.child(Button::word(say("Close")).plain().size(36.0).go(s, "ent-close", |s, _| s.close_enter()).focusable(false));
            if !e.link.is_empty() {
                let link = e.link.clone();
                btns = btns.child(Button::word(say("Open the page")).filled().size(36.0).go(s, "ent-open", move |_, _| {
                    let _ = std::process::Command::new("xdg-open").arg(&link).spawn();
                }).focusable(false));
            }
        }
        EnterStep::Kept => {
            let words = e.words.clone();
            btns = btns
                .child(Button::word(say(if e.copied { "Copied" } else { "Copy them" })).size(36.0).go(s, "ent-copy", move |s, tx: &mut Tx| {
                    tx.copy(&words);
                    if let Some(x) = &mut s.enter { x.copied = true; }
                }).focusable(false))
                .child(Button::word(say("I’ve kept them")).filled().size(36.0).go(s, "ent-done", |s, _| s.close_enter()).focusable(false));
        }
        EnterStep::Lost => {
            btns = btns
                .child(Button::word(say("Start over")).size(36.0).go(s, "ent-over", |s, _| {
                    if let Some(x) = &mut s.enter {
                        x.again = true;
                        x.user.text = x.known.clone();
                        x.error.clear();
                        x.step = EnterStep::New;
                    }
                }).focusable(false))
                .child(Button::word(say("Use my words")).filled().size(36.0).go(s, "ent-words", |s, _| {
                    if let Some(x) = &mut s.enter {
                        x.clear_secrets();
                        x.error.clear();
                        x.step = EnterStep::Words;
                    }
                }).focusable(false));
        }
        EnterStep::Pin => {
            btns = btns
                .child(Button::word(say("I forgot it")).size(36.0).go(s, "ent-forgot", |s, _| {
                    if let Some(x) = &mut s.enter {
                        x.error.clear();
                        x.step = EnterStep::Lost;
                    }
                }).focusable(false));
            let ok = e.can_accept();
            let go = Button::word(say("Continue")).filled().size(36.0);
            btns = btns.child(if ok {
                go.go(s, "ent-go", |s, _| s.submit_enter()).focusable(false)
            } else {
                go.go(s, "ent-go", |_, _| {}).focusable(false).opacity(0.42).cursor(Cursor::Default)
            });
        }
        EnterStep::New | EnterStep::Words => {
            let label = say(if e.step == EnterStep::New { "Create it" } else { "Continue" });
            let ok = e.can_accept();
            let go = Button::word(label).filled().size(36.0);
            btns = btns
                .child(Button::word(say("Cancel")).plain().size(36.0).go(s, "ent-cancel", |s, _| s.close_enter()).focusable(false))
                .child(if ok {
                    go.go(s, "ent-go", |s, _| s.submit_enter()).focusable(false)
                } else {
                    go.go(s, "ent-go", |_, _| {}).focusable(false).opacity(0.42).cursor(Cursor::Default)
                });
        }
    }
    Some(dialog(s, "enter-dialog", title, 480.0, |s: &mut App| s.close_enter(), body.child(btns)))
}

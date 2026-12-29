//! Menus, confirmation modals, downloaded-file sheet (`FileDialog.qml`),
//! Flatpak remotes manager (`RemotesDialog.qml`), version rollback history (`VersionsDialog.qml`),
//! and fullscreen screenshot lightbox (`Lightbox.qml`) for Rune Store.
use crate::App;
use crate::model::{FileInspection, base_name, human_size};
use crate::pages::render_app_art;
use nakar_kit::{
    parts::{Button, RIM, boxed, font, glass, icon, input, title_font},
    words::{fill, say},
};
use rune::{Color, Cursor, El, ScrollSpec, SurfaceFit, TextEdit, Tx, col, edit_access, el, row, text};
use serde_json::Value;

#[derive(Debug, Clone)]
pub struct MenuItem {
    pub sep: bool,
    pub label: String,
    pub icon: &'static str,
    pub act: String,
    pub key: String,
    pub on: bool,
    pub danger: bool,
}

impl MenuItem {
    pub fn sep() -> Self {
        Self { sep: true, label: String::new(), icon: "", act: String::new(), key: String::new(), on: false, danger: false }
    }
    pub fn act(label: String, ic: &'static str, act: impl Into<String>) -> Self {
        Self { sep: false, label, icon: ic, act: act.into(), key: String::new(), on: false, danger: false }
    }
    pub fn key(mut self, k: impl Into<String>) -> Self { self.key = k.into(); self }
    pub fn on(mut self, on: bool) -> Self { self.on = on; self }
    pub fn danger(mut self) -> Self { self.danger = true; self }
}

pub fn tidy_menu(items: Vec<MenuItem>) -> Vec<MenuItem> {
    let mut out: Vec<MenuItem> = Vec::new();
    for it in items {
        if it.sep {
            if !out.is_empty() && !out.last().unwrap().sep {
                out.push(it);
            }
        } else {
            out.push(it);
        }
    }
    while out.last().is_some_and(|x| x.sep) {
        out.pop();
    }
    out
}

#[derive(Debug, Clone)]
pub struct MenuPopup {
    pub x: f32,
    pub y: f32,
    pub items: Vec<MenuItem>,
    pub active: usize,
}

impl MenuPopup {
    pub fn new(x: f32, y: f32, items: Vec<MenuItem>) -> Self {
        let items = tidy_menu(items);
        let active = items.iter().position(|i| !i.sep).unwrap_or(0);
        Self { x, y, items, active }
    }

    pub fn step(&mut self, dir: i32) {
        let n = self.items.len();
        if n == 0 { return; }
        let mut i = self.active as i32;
        for _ in 0..n {
            i = (i + dir).rem_euclid(n as i32);
            if !self.items[i as usize].sep {
                self.active = i as usize;
                return;
            }
        }
    }
}

#[derive(Clone)]
pub enum ConfirmKind {
    EnqueueRetry(Value),
    UninstallWipe { id: String, name: String, origin: String, icon: String },
    RemoveRemote(String),
}

#[derive(Clone)]
pub struct ConfirmDialog {
    pub title: String,
    pub body: String,
    pub accept_label: String,
    pub danger: bool,
    pub kind: ConfirmKind,
}

pub fn render_menu(s: &App, menu: &MenuPopup, w: f32, h: f32) -> El {
    let t = &s.theme;
    let mw = 276.0f32.min((w - 2.0 * RIM).max(180.0));
    let est_h: f32 = menu.items.iter().map(|i| if i.sep { 9.0 } else { 36.0 }).sum::<f32>() + 12.0;
    let mh = est_h.min((h - 24.0).max(80.0));
    let mx = menu.x.clamp(10.0, (w - mw - 10.0).max(10.0));
    let my = menu.y.clamp(10.0, (h - mh - 10.0).max(10.0));

    let mut list = col().w(mw - 12.0).gap(2.0);
    for (idx, it) in menu.items.iter().enumerate() {
        if it.sep {
            list = list.child(el().w(mw - 24.0).h(1.0).mx(6.0).my(3.0).fill(t.ink(0.1)));
            continue;
        }
        let act = it.act.clone();
        let active = idx == menu.active;
        let fg = if it.danger { t.danger } else if it.on { t.accent } else { t.text };
        let ic = if !it.icon.is_empty() { it.icon } else if it.on { "check" } else { "" }; // untranslated
        let mut r = row()
            .key(format!("smi-{idx}"))
            .w(mw - 12.0)
            .h(34.0)
            .px(10.0)
            .gap(10.0)
            .center_y()
            .radius(9.0)
            .fill(if active { t.ink(0.08) } else { Color::TRANSPARENT })
            .hover(t.ink(0.09))
            .cursor(Cursor::Pointer)
            .on_press(move |s: &mut App, tx: &mut Tx| {
                s.menu = None;
                s.run_action(&act, tx);
            });
        if !ic.is_empty() {
            r = r.child(icon(ic, 16.0, fg));
        } else {
            r = r.child(el().size(16.0, 16.0));
        }
        r = r.child(text(it.label.clone()).font(font(13.5, if it.on { 620.0 } else { 520.0 })).color(fg).truncate().grow(1.0));
        if !it.key.is_empty() {
            r = r.child(text(it.key.clone()).font(font(11.5, 500.0)).color(t.muted));
        }
        list = list.child(r);
    }

    el().key("st-menu-bg")
        .absolute(0.0, 0.0)
        .size(w, h)
        .on_press(|s: &mut App| s.menu = None)
        .on_secondary_press(|s: &mut App, _, _| s.menu = None)
        .child(
            glass(t, 16.0, 0.94)
                .key("st-menu-box")
                .absolute(mx, my)
                .w(mw)
                .padding(6.0)
                .shadow(8.0, 26.0, Color::BLACK.alpha(if t.dark { 0.45 } else { 0.16 }))
                .on_press(|_: &mut App| {})
                .child(list),
        )
}

pub fn render_confirm(s: &App, cf: &ConfirmDialog, w: f32, h: f32) -> El {
    let t = &s.theme;
    let bw = 480.0f32.min((w - 2.0 * RIM).max(260.0));
    let ok_btn = if cf.danger {
        Button::word(cf.accept_label.clone()).filled().danger().go(s, "st-cf-ok", |s, tx| s.submit_confirm(tx))
    } else {
        Button::word(cf.accept_label.clone()).filled().go(s, "st-cf-ok", |s, tx| s.submit_confirm(tx))
    };

    el().key("st-cf-bg")
        .absolute(0.0, 0.0)
        .size(w, h)
        .fill(Color::BLACK.alpha(if t.dark { 0.56 } else { 0.34 }))
        .center()
        .on_press(|s: &mut App| s.confirm = None)
        .child(
            glass(t, 24.0, 0.94)
                .key("st-cf-box")
                .w(bw)
                .padding(22.0)
                .shadow(10.0, 32.0, Color::BLACK.alpha(if t.dark { 0.5 } else { 0.2 }))
                .on_press(|_: &mut App| {})
                .child(
                    col()
                        .w(bw - 44.0)
                        .gap(12.0)
                        .child(text(cf.title.clone()).font(title_font(s, 18.0)).color(t.text).wrap().w(bw - 44.0))
                        .child(text(cf.body.clone()).font(font(13.5, 480.0)).color(t.muted).wrap().w(bw - 44.0))
                        .child(
                            row()
                                .w(bw - 44.0)
                                .pt(6.0)
                                .gap(8.0)
                                .center_y()
                                .child(el().grow(1.0))
                                .child(Button::word(say("Cancel")).go(s, "st-cf-cancel", |s, _| s.confirm = None))
                                .child(ok_btn),
                        ),
                ),
        )
}

pub fn render_file_dialog(s: &App, fi: &FileInspection, name_edit: &TextEdit, w: f32, h: f32) -> El {
    let t = &s.theme;
    let bw = 540.0f32.min((w - 2.0 * RIM).max(280.0));
    let iw = bw - 44.0;
    let title = if fi.supported {
        if fi.kind == "appimage" { say("Install AppImage") } else { say("Install Flatpak package") }
    } else {
        say("This installer doesn't work on NakarOS")
    };
    let sub = if !fi.path.is_empty() {
        let sz = human_size(fi.size);
        if sz.is_empty() { base_name(&fi.path) } else { format!("{}  ·  {sz}", base_name(&fi.path)) }
    } else {
        String::new()
    };

    let mut inner = col()
        .w(iw)
        .gap(12.0)
        .child(text(title).font(title_font(s, 18.0)).color(t.text).wrap().w(iw));
    if !sub.is_empty() {
        inner = inner.child(text(sub).font(font(12.5, 500.0)).color(t.muted).truncate().w(iw));
    }

    if fi.supported {
        let mut info_col = col()
            .grow(1.0)
            .min_w(0.0)
            .gap(2.0)
            .child(text(fi.name.clone()).font(font(16.0, 680.0)).color(t.text).truncate());
        if !fi.version.is_empty() {
            info_col = info_col.child(text(fill("Version %1", &[&fi.version])).font(font(12.0, 500.0)).color(t.muted).truncate());
        }
        if !fi.summary.is_empty() {
            info_col = info_col.child(text(fi.summary.clone()).font(font(13.0, 480.0)).color(t.muted).wrap().w((iw - 70.0).max(80.0)));
        }
        inner = inner.child(
            row()
                .w(iw)
                .gap(14.0)
                .center_y()
                .child(render_app_art(s, &fi.icon, &fi.name, 56.0, 56.0, 14.0, false))
                .child(info_col),
        );
        if fi.kind == "appimage" {
            inner = inner.child(
                col()
                    .w(iw)
                    .gap(6.0)
                    .child(text(say("Name in the app menu")).font(font(12.0, 600.0)).color(t.muted))
                    .child(
                        boxed(
                            t,
                            "",
                            input(t, "st-file-name", name_edit, &say("Name"), false)
                                .on_submit(|s: &mut App, tx: &mut Tx| s.install_inspected_file(tx))
                                .on_edit(edit_access(|s: &mut App| &mut s.file_name_edit)),
                        )
                        .w(iw),
                    ),
            );
        }
        if fi.fresh_remote {
            let src = if !fi.remote_url.is_empty() { &fi.remote_url } else { &fi.name_remote };
            let gold = Color::srgb_u8(218, 152, 34);
            inner = inner.child(
                col()
                    .w(iw)
                    .padding(12.0)
                    .gap(4.0)
                    .radius(14.0)
                    .fill(gold.alpha(0.12))
                    .border(1.0, gold.alpha(0.45))
                    .child(text(say("Adds a new external source")).font(font(13.0, 680.0)).color(gold))
                    .child(
                        text(fill("This file will install from \"%1\". Continue only if you trust its publisher.", &[src]))
                            .font(font(12.0, 480.0))
                            .color(t.text)
                            .wrap()
                            .w(iw - 24.0),
                    ),
            );
        }
    } else {
        inner = inner.child(
            col()
                .w(iw)
                .padding(12.0)
                .gap(6.0)
                .radius(14.0)
                .fill(t.danger.alpha(0.1))
                .border(1.0, t.danger.alpha(0.35))
                .child(text(fill(".%1 format", &[&fi.kind])).font(font(12.0, 700.0)).color(t.danger))
                .child(text(fi.reason.clone()).font(font(13.0, 480.0)).color(t.text).wrap().w(iw - 24.0)),
        );
        if !fi.equivalence_note.is_empty() {
            inner = inner.child(text(fi.equivalence_note.clone()).font(font(13.0, 480.0)).color(t.text).wrap().w(iw));
        }
        if !fi.alternatives.is_empty() {
            let mut alts = col()
                .w(iw)
                .gap(8.0)
                .child(text(say("Alternatives ready to install on NakarOS")).font(font(13.0, 680.0)).color(t.accent));
            for alt in fi.alternatives.iter().take(4) {
                let alt_cl = alt.clone();
                alts = alts.child(
                    row()
                        .key(format!("st-alt-{}", alt.id))
                        .w(iw)
                        .h(56.0)
                        .px(10.0)
                        .gap(10.0)
                        .center_y()
                        .radius(14.0)
                        .fill(t.ink(0.05))
                        .hover(t.ink(0.1))
                        .border(1.0, t.ink(0.1))
                        .cursor(Cursor::Pointer)
                        .on_press(move |s: &mut App, tx: &mut Tx| {
                            s.file_inspect = None;
                            s.open_app(alt_cl.clone(), tx);
                        })
                        .child(render_app_art(s, &alt.icon, &alt.name, 38.0, 38.0, 10.0, false))
                        .child(
                            col()
                                .grow(1.0)
                                .min_w(0.0)
                                .gap(1.0)
                                .child(text(alt.name.clone()).font(font(14.0, 620.0)).color(t.text).truncate())
                                .child(text(alt.summary.clone()).font(font(12.0, 480.0)).color(t.muted).truncate()),
                        )
                        .child(text(say("View details ›")).font(font(12.0, 660.0)).color(t.accent)),
                );
            }
            inner = inner.child(alts);
        }
    }

    let mut btns = row().w(iw).pt(6.0).gap(8.0).center_y().child(el().grow(1.0));
    if fi.supported {
        btns = btns
            .child(Button::word(say("CANCEL")).go(s, "st-fd-cancel", |s, _| s.file_inspect = None))
            .child(Button::word(say("INSTALL")).filled().go(s, "st-fd-go", |s, tx| s.install_inspected_file(tx)));
    } else {
        btns = btns.child(Button::word(say("CLOSE")).filled().go(s, "st-fd-close", |s, _| s.file_inspect = None));
    }
    inner = inner.child(btns);

    el().key("st-file-bg")
        .absolute(0.0, 0.0)
        .size(w, h)
        .fill(Color::BLACK.alpha(if t.dark { 0.56 } else { 0.34 }))
        .center()
        .on_press(|s: &mut App| s.file_inspect = None)
        .child(
            glass(t, 24.0, 0.94)
                .w(bw)
                .max_h((h - 40.0).max(200.0))
                .padding(22.0)
                .shadow(10.0, 32.0, Color::BLACK.alpha(if t.dark { 0.5 } else { 0.2 }))
                .on_press(|_: &mut App| {})
                .child(inner),
        )
}

pub fn render_remotes_dialog(s: &App, w: f32, h: f32) -> El {
    let t = &s.theme;
    let bw = 560.0f32.min((w - 2.0 * RIM).max(280.0));
    let iw = bw - 44.0;
    let teal = if t.dark { Color::srgb_u8(78, 192, 182) } else { Color::srgb_u8(28, 146, 138) };
    let gold = Color::srgb_u8(218, 152, 34);

    let mut inner = col()
        .w(iw)
        .shrink_by(0.0)
        .gap(12.0)
        .child(text(say("Download sources")).font(title_font(s, 18.0)).color(t.text))
        .child(text(say("The apps you install come from these sources.")).font(font(13.0, 480.0)).color(t.muted));

    for rem in &s.remotes {
        let badge_txt = if rem.scope == "system" {
            say("System-wide")
        } else if rem.disabled {
            say("Disabled")
        } else {
            say("Active")
        };
        let badge_col = if rem.disabled { t.muted } else { teal };
        let rname1 = rem.name.clone();
        let rname2 = rem.name.clone();
        let next_active = rem.disabled;

        let mut r = row()
            .key(format!("st-rem-{}", rem.name))
            .w(iw)
            .px(12.0)
            .py(10.0)
            .gap(10.0)
            .center_y()
            .radius(14.0)
            .fill(t.ink(0.05))
            .border(1.0, t.ink(0.1))
            .child(
                col()
                    .grow(1.0)
                    .min_w(0.0)
                    .gap(2.0)
                    .child(
                        row()
                            .gap(8.0)
                            .center_y()
                            .child(text(rem.title.clone()).font(font(14.0, 620.0)).color(t.text).truncate())
                            .child(text(badge_txt).font(font(11.0, 700.0)).color(badge_col)),
                    )
                    .child(
                        text(if rem.url.is_empty() { rem.name.clone() } else { rem.url.clone() })
                            .font(font(12.0, 480.0))
                            .color(t.muted)
                            .truncate(),
                    ),
            );
        if rem.scope == "user" {
            r = r
                .child(
                    Button::word(if rem.disabled { say("ENABLE") } else { say("DISABLE") })
                        .go(s, format!("rem-tog-{}", rem.name), move |s, _| s.toggle_remote(&rname1, next_active)),
                )
                .child(
                    Button::word(say("REMOVE"))
                        .danger()
                        .go(s, format!("rem-del-{}", rem.name), move |s, _| s.confirm_remove_remote(&rname2)),
                );
        }
        inner = inner.child(r);
    }

    let can_add = !s.rem_name_edit.text.trim().is_empty() && s.rem_url_edit.text.trim().starts_with("http");
    let add_btn = if can_add {
        Button::word(say("ADD")).filled().go(s, "rem-add", |s, _| s.submit_add_remote())
    } else {
        el().h(30.0)
            .px(14.0)
            .radius(15.0)
            .fill(t.ink(0.07))
            .opacity(0.4)
            .center()
            .child(text(say("ADD")).font(font(13.0, 620.0)).color(t.muted))
    };

    inner = inner.child(
        col()
            .w(iw)
            .padding(12.0)
            .gap(8.0)
            .radius(16.0)
            .fill(gold.alpha(0.09))
            .border(1.0, gold.alpha(0.35))
            .child(text(say("Add another source")).font(font(14.0, 680.0)).color(t.text))
            .child(
                text(say("NakarOS doesn't review third-party sources. Only add addresses you trust."))
                    .font(font(12.0, 480.0))
                    .color(t.text)
                    .wrap()
                    .w(iw - 24.0),
            )
            .child(
                row()
                    .w(iw - 24.0)
                    .gap(8.0)
                    .child(
                        boxed(
                            t,
                            "",
                            input(t, "st-rem-name", &s.rem_name_edit, &say("Name"), false)
                                .on_edit(edit_access(|s: &mut App| &mut s.rem_name_edit)),
                        )
                        .w(((iw - 24.0) * 0.34).min(160.0)),
                    )
                    .child(
                        boxed(
                            t,
                            "",
                            input(t, "st-rem-url", &s.rem_url_edit, &say("https://…/file.flatpakrepo"), false)
                                .on_edit(edit_access(|s: &mut App| &mut s.rem_url_edit)),
                        )
                        .grow(1.0),
                    ),
            )
            .child(row().w(iw - 24.0).child(el().grow(1.0)).child(add_btn)),
    );

    inner = inner.child(
        row()
            .w(iw)
            .pt(4.0)
            .child(el().grow(1.0))
            .child(Button::word(say("CLOSE")).filled().go(s, "rem-close", |s, _| s.remotes_open = false)),
    );

    el().key("st-rem-bg")
        .absolute(0.0, 0.0)
        .size(w, h)
        .fill(Color::BLACK.alpha(if t.dark { 0.56 } else { 0.34 }))
        .center()
        .on_press(|s: &mut App| s.remotes_open = false)
        .child(
            glass(t, 24.0, 0.94)
                .w(bw)
                .max_h((h - 48.0).max(220.0))
                .padding(22.0)
                .shadow(10.0, 32.0, Color::BLACK.alpha(if t.dark { 0.5 } else { 0.2 }))
                .on_press(|_: &mut App| {})
                .child(col().w(iw).max_h((h - 92.0).max(160.0)).scroll(ScrollSpec::default()).child(inner)),
        )
}

pub fn render_versions_dialog(s: &App, w: f32, h: f32) -> El {
    let t = &s.theme;
    let bw = 520.0f32.min((w - 2.0 * RIM).max(280.0));
    let iw = bw - 44.0;

    let mut inner = col()
        .w(iw)
        .shrink_by(0.0)
        .gap(10.0)
        .child(text(say("Roll back to a previous version")).font(title_font(s, 18.0)).color(t.text))
        .child(text(s.versions_app_name.clone()).font(font(13.0, 500.0)).color(t.muted));

    if s.versions_loading {
        inner = inner.child(text(say("Checking version history…")).font(font(13.0, 480.0)).color(t.muted));
    } else if s.versions_list.is_empty() {
        inner = inner.child(
            text(say("No previous versions available, or no internet connection."))
                .font(font(13.0, 480.0))
                .color(t.muted)
                .wrap()
                .w(iw),
        );
    } else {
        for (idx, vc) in s.versions_list.iter().enumerate() {
            let title = if !vc.subject.is_empty() {
                vc.subject.clone()
            } else {
                let short: String = vc.commit.chars().take(10).collect();
                fill("Version %1", &[&short])
            };
            let date_str = if vc.date.len() >= 10 {
                let d = &vc.date[..10];
                let parts: Vec<&str> = d.split('-').collect();
                if parts.len() == 3 {
                    fill("From %1", &[&format!("{}/{}/{}", parts[2], parts[1], parts[0])])
                } else {
                    String::new()
                }
            } else {
                String::new()
            };
            let commit_cl = vc.commit.clone();
            let act_btn = if idx == 0 {
                el().h(30.0)
                    .px(12.0)
                    .radius(15.0)
                    .fill(t.ink(0.06))
                    .opacity(0.6)
                    .center()
                    .child(text(say("CURRENT")).font(font(12.0, 620.0)).color(t.muted))
            } else {
                Button::word(say("ROLL BACK")).filled().go(s, format!("ver-rb-{idx}"), move |s, _| {
                    s.rollback_to(&commit_cl);
                })
            };
            inner = inner.child(
                row()
                    .key(format!("st-ver-{idx}"))
                    .w(iw)
                    .px(12.0)
                    .py(10.0)
                    .gap(10.0)
                    .center_y()
                    .radius(14.0)
                    .fill(t.ink(0.05))
                    .border(1.0, t.ink(0.1))
                    .child(
                        col()
                            .grow(1.0)
                            .min_w(0.0)
                            .gap(2.0)
                            .child(text(title).font(font(13.0, 620.0)).color(t.text).truncate())
                            .child(text(date_str).font(font(11.5, 480.0)).color(t.muted).truncate()),
                    )
                    .child(act_btn),
            );
        }
    }

    inner = inner.child(
        row()
            .w(iw)
            .pt(6.0)
            .child(el().grow(1.0))
            .child(Button::word(say("CLOSE")).filled().go(s, "ver-close", |s, _| s.versions_open = false)),
    );

    el().key("st-ver-bg")
        .absolute(0.0, 0.0)
        .size(w, h)
        .fill(Color::BLACK.alpha(if t.dark { 0.56 } else { 0.34 }))
        .center()
        .on_press(|s: &mut App| s.versions_open = false)
        .child(
            glass(t, 24.0, 0.94)
                .w(bw)
                .max_h((h - 48.0).max(200.0))
                .padding(22.0)
                .shadow(10.0, 32.0, Color::BLACK.alpha(if t.dark { 0.5 } else { 0.2 }))
                .on_press(|_: &mut App| {})
                .child(col().w(iw).max_h((h - 92.0).max(140.0)).scroll(ScrollSpec::default()).child(inner)),
        )
}

pub fn render_lightbox(s: &App, w: f32, h: f32) -> El {
    let shots = &s.lightbox_shots;
    let cur = shots.get(s.lightbox_index.min(shots.len().saturating_sub(1)));
    let sw = (w - 104.0).clamp(240.0, 1280.0);
    let sh = (h - 130.0).clamp(180.0, 760.0);

    let pic = if let Some(shot) = cur {
        let url = if !shot.full.is_empty() { &shot.full } else { &shot.thumb };
        if let Some(local) = s.resolve_image(url)
            && let Some(px) = s.kit.pictures.contain(&local, sw, sh)
        {
            el().size(sw, sh)
                .radius(18.0)
                .clip_rounded(18.0)
                .center()
                .child(el().size(sw, sh).pixels_fit(&px, SurfaceFit::Fit))
        } else {
            el().size(sw, sh).center().child(icon("image", 48.0, Color::WHITE.alpha(0.5)))
        }
    } else {
        el()
    };

    let lb_btn = |key: &'static str, ic: &'static str, tip: String, sz: f32, act: fn(&mut App)| -> El {
        el().key(key)
            .size(sz, sz)
            .radius(sz * 0.5)
            .fill(Color::WHITE.alpha(0.16))
            .hover(Color::WHITE.alpha(0.28))
            .border(1.0, Color::WHITE.alpha(0.22))
            .center()
            .cursor(Cursor::Pointer)
            .help(tip)
            .on_press(move |s: &mut App| act(s))
            .child(icon(ic, sz * 0.44, Color::WHITE))
    };

    let mut root = el()
        .key("st-lightbox")
        .absolute(0.0, 0.0)
        .size(w, h)
        .fill(Color::BLACK.alpha(0.86))
        .on_press(|s: &mut App| s.lightbox_open = false)
        .child(
            el().absolute((w - sw) * 0.5, (h - sh) * 0.5)
                .size(sw, sh)
                .on_press(|_: &mut App| {})
                .child(pic),
        )
        .child(
            row()
                .absolute(w - 160.0, 16.0)
                .w(144.0)
                .gap(10.0)
                .center_y()
                .justify_end()
                .child(if shots.len() > 1 {
                    text(format!("{} / {}", s.lightbox_index + 1, shots.len()))
                        .font(font(13.0, 620.0))
                        .color(Color::srgb_u8(236, 232, 225))
                } else {
                    el()
                })
                .child(lb_btn("lb-close", "close", say("Close  ·  Esc"), 38.0, |s| s.lightbox_open = false)),
        );

    if shots.len() > 1 {
        root = root
            .child(
                el().absolute(16.0, (h - 44.0) * 0.5)
                    .child(lb_btn("lb-prev", "back", say("Previous"), 44.0, |s| s.step_lightbox(-1))),
            )
            .child(
                el().absolute(w - 60.0, (h - 44.0) * 0.5)
                    .child(lb_btn("lb-next", "forward", say("Next"), 44.0, |s| s.step_lightbox(1))),
            );
    }

    if let Some(shot) = cur
        && !shot.caption.is_empty()
    {
        root = root.child(
            row()
                .absolute(32.0, h - 46.0)
                .w((w - 64.0).max(120.0))
                .justify_center()
                .child(
                    text(shot.caption.clone())
                        .font(font(14.0, 540.0))
                        .color(Color::srgb_u8(236, 232, 225))
                        .truncate(),
                ),
        );
    }

    root
}

//! Context menus, prompts/confirmations, BatchRename, Conflict, Props (with 3×3 octal permissions matrix),
//! Space usage (Largest items + Duplicates), and draggable Transfer progress cards.
use crate::App;
use crate::model::{
    ConflictItem, FileEntry, PropsData, SpaceResult, TransferItem, format_date, format_left,
    human_size, kind_glyph, kind_one, kind_tint_for, parent_dir, plural_clashes, plural_files,
    plural_items, pretty_path,
};
use nakar_kit::{
    blood,
    parts::{Button, RIM, font, glass, icon, quiet, segments, title_font},
    words::{fill, say},
};
use rune::{
    Color, Cursor, El, Phase, ScrollSpec, TextEdit, Tx, col, edit_access_opt, el, row, text,
};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone)]
pub struct MenuItem {
    pub label: String,
    pub action: String, // "" = separator or disabled
    pub icon: &'static str,
    pub key: String,
    pub danger: bool,
    pub checked: bool,
    pub enabled: bool,
    pub sep: bool,
}

impl MenuItem {
    pub fn sep() -> Self {
        Self {
            label: String::new(),
            action: String::new(),
            icon: "",
            key: String::new(),
            danger: false,
            checked: false,
            enabled: true,
            sep: true,
        }
    }

    pub fn act(label: String, icon: &'static str, action: impl Into<String>) -> Self {
        Self {
            label,
            action: action.into(),
            icon,
            key: String::new(),
            danger: false,
            checked: false,
            enabled: true,
            sep: false,
        }
    }

    pub fn disabled(label: String) -> Self {
        Self {
            label,
            action: String::new(),
            icon: "",
            key: String::new(),
            danger: false,
            checked: false,
            enabled: false,
            sep: false,
        }
    }

    pub fn key(mut self, k: impl Into<String>) -> Self {
        self.key = k.into();
        self
    }

    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    pub fn on(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }
}

pub struct MenuPopup {
    pub x: f32,
    pub y: f32,
    pub items: Vec<MenuItem>,
    pub active: usize,
}

impl MenuPopup {
    pub fn new(x: f32, y: f32, items: Vec<MenuItem>) -> Self {
        let active = items.iter().position(|i| !i.sep && i.enabled).unwrap_or(0);
        Self { x, y, items, active }
    }

    pub fn step(&mut self, dir: i32) {
        if self.items.is_empty() { return; }
        let n = self.items.len() as i32;
        for step in 1..=n {
            let idx = (self.active as i32 + dir * step).rem_euclid(n) as usize;
            if !self.items[idx].sep && self.items[idx].enabled {
                self.active = idx;
                break;
            }
        }
    }
}

#[derive(Clone)]
pub enum PromptKind {
    Mkdir,
    Touch,
    Template(String),
    Gather(Vec<String>),
    Rename(String, String), // (path, old_name)
    ExtractKey(String, String), // (file, how)
}

pub struct PromptDialog {
    pub title: String,
    pub confirm_label: String,
    pub edit: TextEdit,
    pub secret: bool,
    pub kind: PromptKind,
}

#[derive(Clone)]
pub enum ConfirmKind {
    ExecProgram(String, u32),
    NoTrashDelete(Vec<String>),
    DeleteForever(Vec<String>),
    EmptyTrash,
    EjectBusy(String),
}

pub struct ConfirmDialog {
    pub title: String,
    pub body: String,
    pub confirm_label: String,
    pub danger: bool,
    pub kind: ConfirmKind,
}

pub struct BatchDialog {
    pub items: Vec<FileEntry>,
    pub mode: &'static str, // "number" | "replace" | "add"
    pub exact: bool,
    pub base_edit: TextEdit,
    pub from_edit: TextEdit,
    pub find_edit: TextEdit,
    pub by_edit: TextEdit,
    pub before_edit: TextEdit,
    pub after_edit: TextEdit,
}

pub struct BatchRow {
    pub path: String,
    pub old_name: String,
    pub new_name: String,
    pub same: bool,
    pub clash: bool,
}

impl BatchDialog {
    pub fn open(items: Vec<FileEntry>) -> Self {
        let stems: Vec<String> = items
            .iter()
            .map(|e| crate::model::file_stem(&e.name, e.is_dir))
            .collect();
        let stem_refs: Vec<&str> = stems.iter().map(String::as_str).collect();
        let pref = blood::files_common_prefix(&stem_refs);
        Self {
            items,
            mode: "number", // untranslated
            exact: false,
            base_edit: TextEdit::new(&pref),
            from_edit: TextEdit::new("1"),
            find_edit: TextEdit::new(""),
            by_edit: TextEdit::new(""),
            before_edit: TextEdit::new(""),
            after_edit: TextEdit::new(""),
        }
    }

    pub fn plan(&self, existing_paths: &HashSet<String>) -> Vec<BatchRow> {
        let mode_id = match self.mode {
            "replace" => 1,
            "add" => 2,
            _ => 0,
        };
        let start_at = self.from_edit.text.trim().parse::<i32>().unwrap_or(0).max(0);
        let total = self.items.len() as i32;
        let mine: HashSet<&str> = self.items.iter().map(|e| e.path.as_str()).collect();
        let (a, b) = match mode_id {
            1 => (self.find_edit.text.as_str(), self.by_edit.text.as_str()),
            2 => (self.before_edit.text.as_str(), self.after_edit.text.as_str()),
            _ => (self.base_edit.text.as_str(), ""),
        };
        let mut seen = HashSet::new();
        let mut rows = Vec::with_capacity(self.items.len());
        for (i, e) in self.items.iter().enumerate() {
            let old_stem = crate::model::file_stem(&e.name, e.is_dir);
            let ext = crate::model::file_suffix_with_dot(&e.name, e.is_dir);
            let new_stem = blood::files_batch_stem(mode_id, &old_stem, i as i32, start_at, total, a, b, self.exact);
            let new_name = format!("{new_stem}{ext}");
            let to = format!("{}/{}", parent_dir(&e.path), new_name);
            let same = new_name == e.name;
            let clash = new_stem.is_empty()
                || new_name.contains('/')
                || seen.contains(&to)
                || (existing_paths.contains(&to) && !mine.contains(to.as_str()));
            seen.insert(to);
            rows.push(BatchRow {
                path: e.path.clone(),
                old_name: e.name.clone(),
                new_name,
                same,
                clash,
            });
        }
        rows
    }
}

pub struct ConflictDialog {
    pub kind: String, // copy | move | auto
    pub dest: String,
    pub verb: String,
    pub paths: Vec<String>,
    pub list: Vec<ConflictItem>,
    pub at: usize,
    pub policy: HashMap<String, String>,
    pub apply_rest: bool,
    pub clear_clip: bool,
}

pub struct PropsDialog {
    pub entry: FileEntry,
    pub data: PropsData,
}

pub struct SpaceDialog {
    pub path: String,
    pub mode: &'static str, // "big" | "same"
    pub result: Option<SpaceResult>,
    pub seen_files: u64,
    pub seen_bytes: u64,
    pub marked: HashMap<String, u64>,
    pub req_id: u64,
    pub pid: std::sync::Arc<std::sync::Mutex<Option<u32>>>,
}

pub fn render_menu(s: &App, w: f32, h: f32) -> Option<El> {
    let menu = s.menu.as_ref()?;
    let t = &s.theme;
    let mw = 264.0f32;
    let est_h = menu.items.iter().map(|i| if i.sep { 9.0 } else { 36.0 }).sum::<f32>() + 12.0;
    let mx = menu.x.clamp(8.0, (w - mw - 8.0).max(8.0));
    let my = menu.y.clamp(8.0, (h - est_h.min(h - 16.0) - 8.0).max(8.0));

    let mut list = col().w(mw - 12.0).shrink_by(0.0).gap(1.0);
    for (i, item) in menu.items.iter().enumerate() {
        if item.sep {
            list = list.child(el().w(mw - 32.0).h(1.0).my(4.0).self_center().fill(t.ink(0.09)));
            continue;
        }
        let act = item.action.clone();
        let active = i == menu.active && item.enabled;
        let fg = if !item.enabled {
            t.muted.alpha(0.5)
        } else if item.danger {
            t.danger
        } else if item.checked {
            t.accent_text
        } else {
            t.text
        };
        let mut r = row()
            .key(format!("mn-{i}"))
            .w(mw - 12.0)
            .h(34.0)
            .px(10.0)
            .gap(10.0)
            .center_y()
            .radius(12.0)
            .fill(if active { t.ink(0.09) } else { t.ink(0.0) })
            .hover(if item.enabled { t.ink(0.09) } else { t.ink(0.0) })
            .cursor(if item.enabled { Cursor::Pointer } else { Cursor::Default })
            .on_press(move |s: &mut App, tx: &mut Tx| {
                if !act.is_empty() {
                    s.menu = None;
                    s.run_action(&act, tx);
                }
            });
        let lead_ic = if item.checked { "check" } else { item.icon };
        r = r.child(if !lead_ic.is_empty() {
            icon(lead_ic, 16.0, fg)
        } else {
            el().size(16.0, 16.0)
        });
        r = r.child(text(item.label.clone()).font(font(13.0, if item.checked { 640.0 } else { 520.0 })).color(fg).truncate().grow(1.0));
        if !item.key.is_empty() {
            r = r.child(quiet(t, item.key.clone()));
        }
        list = list.child(r);
    }

    Some(
        el().key("menu-backdrop")
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .on_press(|s: &mut App| s.menu = None)
            .child(
                glass(t, 18.0, 0.96)
                    .key("menu-popup")
                    .absolute(mx, my)
                    .w(mw)
                    .max_h((h - 16.0).max(120.0))
                    .padding(6.0)
                    .shadow(6.0, 26.0, Color::BLACK.alpha(0.22))
                    .on_press(|_: &mut App| {})
                    .child(col().w(mw - 12.0).max_h((h - 28.0).max(100.0)).scroll(ScrollSpec::default()).child(list)),
            ),
    )
}

pub fn render_prompt(s: &App, w: f32) -> Option<El> {
    let pr = s.prompt.as_ref()?;
    let t = &s.theme;
    let dw = (420.0f32).min(w - 2.0 * RIM);
    Some(dialog_backdrop(
        t,
        dw,
        col()
            .w(dw - 36.0)
            .gap(14.0)
            .child(text(pr.title.clone()).font(title_font(s, 17.0)).color(t.text))
            .child(
                el().w(dw - 36.0)
                    .h(40.0)
                    .px(12.0)
                    .radius(14.0)
                    .fill(t.ink(0.08))
                    .border(1.5, t.accent.alpha(0.65))
                    .center_y()
                    .child(
                        nakar_kit::parts::input(t, "prompt-edit", &pr.edit, &pr.title, pr.secret)
                            .on_edit_opt(edit_access_opt(|s: &mut App| s.prompt.as_mut().map(|x| &mut x.edit)))
                            .on_submit(|s: &mut App, tx: &mut Tx| s.submit_prompt(tx)),
                    ),
            )
            .child(
                row()
                    .w(dw - 36.0)
                    .justify_end()
                    .gap(8.0)
                    .child(Button::word(say("Cancel")).size(36.0).go(s, "pr-cancel", |s, _| s.prompt = None))
                    .child(Button::word(pr.confirm_label.clone()).size(36.0).filled().go(s, "pr-ok", |s, tx| s.submit_prompt(tx))),
            ),
    ))
}

pub fn render_confirm(s: &App, w: f32) -> Option<El> {
    let cf = s.confirm.as_ref()?;
    let t = &s.theme;
    let dw = (440.0f32).min(w - 2.0 * RIM);
    let mut ok = Button::word(cf.confirm_label.clone()).size(36.0).filled();
    if cf.danger { ok = ok.danger(); }
    Some(dialog_backdrop(
        t,
        dw,
        col()
            .w(dw - 36.0)
            .gap(12.0)
            .child(text(cf.title.clone()).font(title_font(s, 17.0)).color(t.text))
            .child(text(cf.body.clone()).font(font(13.5, 500.0)).color(t.muted).wrap())
            .child(
                row()
                    .w(dw - 36.0)
                    .pt(6.0)
                    .justify_end()
                    .gap(8.0)
                    .child(Button::word(say("Cancel")).size(36.0).go(s, "cf-cancel", |s, _| s.confirm = None))
                    .child(ok.go(s, "cf-ok", |s, tx| s.submit_confirm(tx))),
            ),
    ))
}

pub fn render_batch_rename(s: &App, w: f32, h: f32) -> Option<El> {
    let br = s.batch.as_ref()?;
    let t = &s.theme;
    let dw = (620.0f32).min(w - 2.0 * RIM);
    let iw = dw - 36.0;
    let existing: HashSet<String> = s.all_dir_paths();
    let rows = br.plan(&existing);
    let clashes = rows.iter().filter(|r| r.clash).count();
    let changes = rows.iter().filter(|r| !r.same).count();
    let can_ok = clashes == 0 && changes > 0;

    let tabs = segments(
        s,
        "br-mode",
        br.mode,
        vec![
            ("number".into(), say("NUMBER")),
            ("replace".into(), say("REPLACE")),
            ("add".into(), say("ADD")),
        ],
        |s, id| {
            if let Some(b) = s.batch.as_mut() {
                b.mode = match id {
                    "replace" => "replace",
                    "add" => "add",
                    _ => "number",
                };
            }
        },
    );

    let mode_fields = match br.mode {
        "replace" => col()
            .w(iw)
            .gap(10.0)
            .child(
                row().w(iw).gap(12.0)
                    .child(labeled_field(t, say("FIND"), (iw - 12.0) * 0.5, "br-find", &br.find_edit, |s| s.batch.as_mut().map(|b| &mut b.find_edit)))
                    .child(labeled_field(t, say("REPLACE WITH"), (iw - 12.0) * 0.5, "br-by", &br.by_edit, |s| s.batch.as_mut().map(|b| &mut b.by_edit))),
            )
            .child(
                row().gap(8.0).center_y().cursor(Cursor::Pointer)
                    .on_press(|s: &mut App| { if let Some(b) = s.batch.as_mut() { b.exact = !b.exact; } })
                    .child(icon(if br.exact { "check" } else { "ellipse" }, 16.0, if br.exact { t.accent_text } else { t.muted }))
                    .child(text(say("Match case")).font(font(13.0, 520.0)).color(t.text)),
            ),
        "add" => row().w(iw).gap(12.0)
            .child(labeled_field(t, say("AT START"), (iw - 12.0) * 0.5, "br-before", &br.before_edit, |s| s.batch.as_mut().map(|b| &mut b.before_edit)))
            .child(labeled_field(t, say("AT END"), (iw - 12.0) * 0.5, "br-after", &br.after_edit, |s| s.batch.as_mut().map(|b| &mut b.after_edit))),
        _ => row().w(iw).gap(12.0)
            .child(labeled_field(t, say("NAME  (#: WHERE THE NUMBER GOES)"), iw - 122.0, "br-base", &br.base_edit, |s| s.batch.as_mut().map(|b| &mut b.base_edit)))
            .child(labeled_field(t, say("START AT"), 110.0, "br-from", &br.from_edit, |s| s.batch.as_mut().map(|b| &mut b.from_edit))),
    };

    let list_h = (rows.len() as f32 * 28.0 + 12.0).min((h - 420.0).max(96.0));
    let mut prev_col = col().w(iw - 16.0).shrink_by(0.0);
    for r in &rows {
        let fg = if r.clash { t.danger } else if r.same { t.muted.alpha(0.5) } else { t.text };
        prev_col = prev_col.child(
            row().w(iw - 16.0).h(28.0).px(6.0).gap(8.0).center_y()
                .child(text(r.old_name.clone()).font(font(13.0, 480.0)).color(t.muted).truncate().grow(1.0))
                .child(icon("forward", 11.0, t.muted.alpha(0.5)))
                .child(text(r.new_name.clone()).font(font(13.0, if r.same { 480.0 } else { 620.0 })).color(fg).truncate().grow(1.0)),
        );
    }

    let mut accept = Button::word(fill("RENAME %1", &[&changes.to_string()])).size(36.0).filled().go(s, "br-ok", |s, tx| {
        s.submit_batch_rename(tx);
    });
    if !can_ok { accept = accept.opacity(0.4); }

    Some(dialog_backdrop(
        t,
        dw,
        col()
            .w(iw)
            .gap(12.0)
            .child(text(fill("RENAME %1 ITEMS", &[&br.items.len().to_string()])).font(title_font(s, 17.0)).color(t.text))
            .child(tabs)
            .child(mode_fields)
            .child(
                el().w(iw).h(list_h).radius(14.0).fill(t.ink(0.05)).padding(6.0)
                    .child(col().w(iw - 12.0).h((list_h - 12.0).max(40.0)).scroll(ScrollSpec::default()).child(prev_col)),
            )
            .children((clashes > 0).then(|| {
                text(plural_clashes(clashes)).font(font(12.5, 560.0)).color(t.danger).wrap()
            }))
            .child(
                row().w(iw).justify_end().gap(8.0)
                    .child(Button::word(say("Cancel")).size(36.0).go(s, "br-cancel", |s, _| s.batch = None))
                    .child(accept),
            ),
    ))
}

fn labeled_field(
    t: &nakar_kit::theme::Theme,
    lbl: String,
    w: f32,
    key: &'static str,
    now: &TextEdit,
    access: fn(&mut App) -> Option<&mut TextEdit>,
) -> El {
    col().w(w).gap(5.0)
        .child(text(lbl).font(font(11.5, 640.0)).color(t.muted).truncate())
        .child(
            el().w(w).h(38.0).px(12.0).radius(12.0).fill(t.ink(0.08)).center_y()
                .child(nakar_kit::parts::input(t, key, now, "", false).on_edit_opt(edit_access_opt(access))),
        )
}

pub fn render_conflict(s: &App, w: f32) -> Option<El> {
    let cf = s.conflict.as_ref()?;
    let c = cf.list.get(cf.at)?;
    let t = &s.theme;
    let dw = (520.0f32).min(w - 2.0 * RIM);
    let iw = dw - 36.0;
    let remaining = cf.list.len().saturating_sub(cf.at + 1);
    let base_title = if c.same {
        say("ALREADY IN THIS FOLDER")
    } else if c.is_dir {
        say("FOLDER ALREADY EXISTS")
    } else {
        say("FILE ALREADY EXISTS")
    };
    let title = if cf.list.len() > 1 {
        fill("%1  ·  %2 OF %3", &[&base_title, &(cf.at + 1).to_string(), &cf.list.len().to_string()])
    } else {
        base_title
    };
    let subtitle = if c.same {
        fill("\"%1\" is already here. You can make a copy next to it.", &[&c.name])
    } else {
        fill("\"%2\" already exists in \"%1\". What do you want to do?", &[&s.places.label(&cf.dest), &c.name])
    };

    let side_card = |hdr: String, side: &crate::model::ConflictSide, newer: bool, larger: bool| {
        let sz_txt = if larger {
            fill("%1  ·  larger", &[&human_size(side.size.max(0) as u64)])
        } else {
            human_size(side.size.max(0) as u64)
        };
        let dt_txt = if newer {
            fill("%1  ·  newer", &[&format_date(side.mtime)])
        } else {
            format_date(side.mtime)
        };
        col().grow(1.0).min_w(0.0).gap(4.0).padding(12.0).radius(14.0).fill(t.ink(0.05))
            .child(text(hdr).font(font(11.5, 660.0)).color(t.muted))
            .children((side.size >= 0).then(|| text(sz_txt).font(font(13.5, if larger { 640.0 } else { 500.0 })).color(t.text)))
            .child(text(dt_txt).font(font(12.5, if newer { 640.0 } else { 500.0 })).color(t.muted).truncate())
    };

    let mut body = col().w(iw).gap(12.0)
        .child(text(title).font(title_font(s, 17.0)).color(t.text))
        .child(text(subtitle).font(font(13.5, 500.0)).color(t.muted).wrap());

    if !c.same {
        body = body.child(
            row().w(iw).gap(12.0)
                .child(side_card(say("EXISTING"), &c.have, c.have.mtime > c.incoming.mtime + 1000, c.have.size > c.incoming.size))
                .child(side_card(say("INCOMING"), &c.incoming, c.incoming.mtime > c.have.mtime + 1000, c.incoming.size > c.have.size)),
        );
    }

    if remaining > 0 {
        let lbl = if remaining == 1 {
            say("Apply to the other matching item")
        } else {
            fill("Apply to the other %1 matching items", &[&remaining.to_string()])
        };
        body = body.child(
            row().gap(8.0).center_y().cursor(Cursor::Pointer)
                .on_press(|s: &mut App| { if let Some(x) = s.conflict.as_mut() { x.apply_rest = !x.apply_rest; } })
                .child(icon(if cf.apply_rest { "check" } else { "ellipse" }, 16.0, if cf.apply_rest { t.accent_text } else { t.muted }))
                .child(text(lbl).font(font(13.0, 520.0)).color(t.text)),
        );
    }

    let mut btns = row().w(iw).justify_end().gap(8.0);
    btns = btns.child(Button::word(say("SKIP")).size(36.0).go(s, "cf-skip", |s, tx| s.choose_conflict("skip", tx)));
    if !c.same {
        btns = btns.child(Button::word(say("REPLACE")).size(36.0).go(s, "cf-repl", |s, tx| s.choose_conflict("replace", tx)));
    }
    btns = btns.child(
        Button::word(if c.same { say("MAKE A COPY") } else { say("KEEP BOTH") })
            .size(36.0).filled()
            .go(s, "cf-both", |s, tx| s.choose_conflict("both", tx)),
    );

    Some(dialog_backdrop(t, dw, body.child(btns)))
}

pub fn render_props(s: &App, w: f32) -> Option<El> {
    let pr = s.props.as_ref()?;
    let t = &s.theme;
    let dw = (520.0f32).min(w - 2.0 * RIM);
    let iw = dw - 36.0;
    let e = &pr.entry;
    let p = &pr.data;
    let sub = if e.is_dir {
        say("Folder")
    } else {
        [kind_one(e.cat), p.ctype.clone()].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join("  ·  ")
    };
    let mut body = col().w(iw).gap(10.0)
        .child(text(e.name.clone()).font(title_font(s, 18.0)).color(t.text).truncate())
        .child(text(sub).font(font(13.0, 500.0)).color(t.muted));

    if !p.ok {
        body = body.child(text(if p.msg.is_empty() { say("Calculating…") } else { fill("Can't read: %1", &[&p.msg]) }).font(font(13.0, 520.0)).color(t.muted));
    } else {
        let sz_txt = if e.is_dir {
            if let Some(i) = s.folder_infos.get(&e.path) && i.ready {
                format!("{}  ·  {}", human_size(i.size), plural_items(i.count as usize))
            } else {
                say("Calculating…")
            }
        } else {
            human_size(p.size)
        };
        let mut rows = vec![
            (say("SIZE"), sz_txt),
            (say("LOCATION"), pretty_path(&parent_dir(&e.path), &s.places.home)),
        ];
        if p.link {
            rows.push((say("POINTS TO"), if p.broken { fill("%1  (does not exist)", &[&p.target]) } else { p.target.clone() }));
        }
        if p.birth > 0 {
            rows.push((say("CREATED"), format_date(p.birth)));
        }
        rows.push((say("MODIFIED"), format_date(p.mtime)));
        rows.push((say("LAST USED"), format_date(p.atime)));
        let who = if p.group != p.owner { fill("%1  ·  group %2", &[&p.owner, &p.group]) } else { p.owner.clone() };
        rows.push((say("FROM"), who));

        for (k, v) in rows {
            body = body.child(
                row().w(iw).gap(8.0)
                    .child(text(k).font(font(12.0, 620.0)).color(t.muted).w(124.0))
                    .child(text(v).font(font(13.0, 520.0)).color(t.text).grow(1.0).wrap()),
            );
        }

        if !p.link {
            let octal = format!("{:03o}", p.mode & 0o777);
            body = body.child(el().h(6.0))
                .child(
                    row().w(iw).center_y()
                        .child(text(say("PERMISSIONS")).font(font(13.0, 680.0)).color(t.text).grow(1.0))
                        .child(text(octal).font(font(13.0, 700.0)).color(t.accent_text)),
                );
            let heads = if e.is_dir {
                [say("VIEW"), say("CHANGE"), say("ENTER")]
            } else {
                [say("READ"), say("WRITE"), say("EXECUTE")]
            };
            let cell_w = (iw - 130.0) / 3.0;
            let mut grid = col().w(iw).gap(4.0).opacity(if p.can_chmod { 1.0 } else { 0.5 });
            grid = grid.child(
                row().w(iw)
                    .child(el().w(130.0))
                    .child(row().w(cell_w).justify_center().child(quiet(t, heads[0].clone())))
                    .child(row().w(cell_w).justify_center().child(quiet(t, heads[1].clone())))
                    .child(row().w(cell_w).justify_center().child(quiet(t, heads[2].clone()))),
            );
            for (lbl, shift) in [(say("Owner"), 6), (say("Group"), 3), (say("Others"), 0)] {
                let mut r = row().w(iw).h(30.0).center_y()
                    .child(text(lbl).font(font(13.0, 520.0)).color(t.text).w(130.0));
                for bit in [4u32 << shift, 2u32 << shift, 1u32 << shift] {
                    let on = (p.mode & bit) != 0;
                    let can = p.can_chmod;
                    r = r.child(
                        row().w(cell_w).h(28.0).center()
                            .cursor(if can { Cursor::Pointer } else { Cursor::Default })
                            .on_press(move |s: &mut App| {
                                if can { s.toggle_chmod_bit(bit); }
                            })
                            .child(
                                el().size(18.0, 18.0).radius(6.0)
                                    .fill(if on { t.accent } else { t.ink(0.1) })
                                    .border(1.0, if on { t.accent } else { t.ink(0.22) })
                                    .center()
                                    .children(on.then(|| icon("check", 12.0, t.on_accent))),
                            ),
                    );
                }
                grid = grid.child(r);
            }
            body = body.child(grid);
            if !p.can_chmod {
                body = body.child(quiet(t, fill("Only %1 can change it.", &[&p.owner])));
            }
        }
    }

    body = body.child(
        row().w(iw).pt(6.0).justify_end()
            .child(Button::word(say("CLOSE")).size(36.0).go(s, "prp-close", |s, _| s.props = None)),
    );
    Some(dialog_backdrop(t, dw, body))
}

pub fn render_space(s: &App, w: f32, h: f32) -> Option<El> {
    let sp = s.space.as_ref()?;
    let t = &s.theme;
    let dw = (740.0f32).min(w - 2.0 * RIM);
    let iw = dw - 36.0;
    let where_txt = pretty_path(&sp.path, &s.places.home);
    let subtitle = match sp.result.as_ref() {
        Some(r) if r.ok && sp.mode == "big" => {
            if let Some(free) = r.free {
                fill("%1  ·  %2  ·  %3 free", &[&where_txt, &human_size(r.size), &human_size(free)])
            } else {
                fill("%1  ·  %2", &[&where_txt, &human_size(r.size)])
            }
        }
        Some(r) if r.ok => {
            if !r.groups.is_empty() {
                fill("%1  ·  %2 can be freed", &[&where_txt, &human_size(r.waste)])
            } else {
                fill("%1  ·  no duplicates", &[&where_txt])
            }
        }
        _ => where_txt,
    };

    let tabs = segments(
        s,
        "sp-mode",
        sp.mode,
        vec![
            ("big".into(), say("LARGEST ITEMS")),
            ("same".into(), say("DUPLICATES")),
        ],
        |s, id| s.set_space_mode(if id == "same" { "same" } else { "big" }),
    );
    let mut top_row = row().w(iw).gap(8.0).center_y().child(tabs);
    if sp.mode == "big" && sp.path != "/" {
        top_row = top_row.child(Button::sign("up", say("Parent folder")).size(34.0).go(s, "sp-up", |s, _| {
            s.space_go_parent();
        }));
    }
    if sp.mode == "same" && sp.result.as_ref().is_some_and(|r| !r.groups.is_empty()) {
        top_row = top_row.child(Button::word(say("SELECT EXTRAS")).size(34.0).go(s, "sp-extras", |s, _| {
            s.space_mark_extras();
        }));
    }

    let list_h = (h - 320.0).clamp(160.0, 420.0);
    let list_content = match sp.result.as_ref() {
        None => el().size(iw, list_h).center().child(
            text(fill("Counting…  %1  ·  %2", &[&plural_files(sp.seen_files as usize), &human_size(sp.seen_bytes)]))
                .font(font(14.0, 500.0)).color(t.muted),
        ),
        Some(r) if !r.ok => el().size(iw, list_h).center().child(text(r.msg.clone()).font(font(14.0, 500.0)).color(t.danger)),
        Some(r) if sp.mode == "big" && r.items.is_empty() => el().size(iw, list_h).center().child(text(say("Empty folder")).font(font(14.0, 520.0)).color(t.muted)),
        Some(r) if sp.mode == "same" && r.groups.is_empty() => el().size(iw, list_h).center().child(text(say("NO DUPLICATES")).font(font(14.0, 520.0)).color(t.muted)),
        Some(r) if sp.mode == "big" => {
            let most = r.items.first().map_or(1, |i| i.size.max(1)) as f32;
            let mut lc = col().w(iw).shrink_by(0.0).gap(2.0);
            for (idx, it) in r.items.iter().enumerate() {
                let checked = sp.marked.contains_key(&it.path);
                let cat = if it.is_dir { "dir" } else { crate::model::kind_key(blood::files_kind_of(&crate::model::file_ext(&it.path))) };
                let p_mark = it.path.clone();
                let sz = it.size;
                let p_open = it.path.clone();
                let is_dir = it.is_dir;
                let bar_w = if iw >= 460.0 { 130.0 } else { 0.0 };
                let mut r_el = row().key(format!("spb-{idx}")).w(iw).h(36.0).px(8.0).gap(10.0).center_y().radius(10.0).hover(t.ink(0.06))
                    .child(
                        el().size(20.0, 20.0).radius(6.0).cursor(Cursor::Pointer)
                            .fill(if checked { t.accent } else { t.ink(0.1) })
                            .center()
                            .on_press(move |s: &mut App| s.space_toggle_mark(p_mark.clone(), sz, None))
                            .children(checked.then(|| icon("check", 12.0, t.on_accent))),
                    )
                    .child(icon(kind_glyph(cat), 16.0, kind_tint_for(cat, &crate::model::file_ext(&it.path), t.dark)))
                    .child(
                        text(crate::model::base_name(&it.path))
                            .font(font(13.5, 520.0)).color(t.text).truncate().grow(1.0)
                            .cursor(Cursor::Pointer)
                            .on_press(move |s: &mut App, tx: &mut Tx| {
                                if is_dir {
                                    s.space_open_dir(p_open.clone());
                                } else {
                                    s.close_space();
                                    s.open_typed_path(&p_open, tx);
                                }
                            }),
                    );
                if bar_w > 0.0 {
                    r_el = r_el.child(
                        el().size(bar_w, 6.0).radius(3.0).fill(t.ink(0.12))
                            .child(el().size((bar_w * it.size as f32 / most).max(4.0), 6.0).radius(3.0).fill(t.accent)),
                    );
                }
                r_el = r_el.child(text(human_size(it.size)).font(font(13.0, 560.0)).color(t.muted).w(76.0));
                lc = lc.child(r_el);
            }
            col().w(iw).h(list_h).scroll(ScrollSpec::default()).child(lc)
        }
        Some(r) => {
            let mut lc = col().w(iw).shrink_by(0.0).gap(2.0);
            for (gi, g) in r.groups.iter().enumerate() {
                lc = lc.child(
                    el().w(iw).h(30.0).px(8.0).pt(8.0)
                        .child(text(fill("%1 identical  ·  %2 each", &[&g.paths.len().to_string(), &human_size(g.size)])).font(font(12.5, 660.0)).color(rune::hex("#f3b13c").unwrap_or(t.accent))),
                );
                for (pi, p) in g.paths.iter().enumerate() {
                    let checked = sp.marked.contains_key(p);
                    let p_mark = p.clone();
                    let sz = g.size;
                    lc = lc.child(
                        row().key(format!("sps-{gi}-{pi}")).w(iw).h(34.0).px(8.0).gap(10.0).center_y().radius(10.0).hover(t.ink(0.06))
                            .child(
                                el().size(20.0, 20.0).radius(6.0).cursor(Cursor::Pointer)
                                    .fill(if checked { t.accent } else { t.ink(0.1) })
                                    .center()
                                    .on_press(move |s: &mut App| s.space_toggle_mark(p_mark.clone(), sz, Some(gi)))
                                    .children(checked.then(|| icon("check", 12.0, t.on_accent))),
                            )
                            .child(text(pretty_path(p, &s.places.home)).font(font(13.0, 500.0)).color(t.text).truncate().grow(1.0))
                            .child(text(human_size(g.size)).font(font(13.0, 560.0)).color(t.muted).w(76.0)),
                    );
                }
            }
            col().w(iw).h(list_h).scroll(ScrollSpec::default()).child(lc)
        }
    };

    let freed: u64 = sp.marked.values().sum();
    let mut feet = row().w(iw).justify_end().gap(8.0)
        .child(Button::word(say("CLOSE")).size(36.0).go(s, "sp-close", |s, _| s.close_space()));
    if !sp.marked.is_empty() {
        feet = feet.child(
            Button::word(fill("MOVE TO TRASH  ·  %1", &[&human_size(freed)])).size(36.0).filled().danger()
                .go(s, "sp-trash", |s, tx| s.space_trash_marked(tx)),
        );
    }

    Some(dialog_backdrop(
        t,
        dw,
        col().w(iw).gap(12.0)
            .child(text(say("DISK USAGE")).font(title_font(s, 17.0)).color(t.text))
            .child(text(subtitle).font(font(13.0, 500.0)).color(t.muted).truncate())
            .child(top_row)
            .child(list_content)
            .child(feet),
    ))
}

pub fn render_transfers(s: &App, w: f32, h: f32, dock_up: bool) -> Option<El> {
    let now = crate::engine::now_ms();
    let visible: Vec<&TransferItem> = s
        .transfers
        .iter()
        .filter(|tr| now - tr.started_ms > 600)
        .collect();
    if visible.is_empty() {
        return None;
    }
    let t = &s.theme;
    let cw = (330.0f32).min(w - 2.0 * RIM);
    let est_h = visible.len() as f32 * 102.0;
    let bx = if s.prefs.prog_x >= 0.0 {
        (s.prefs.prog_x as f32 * w).clamp(8.0, (w - cw - 8.0).max(8.0))
    } else {
        (w - cw - RIM).max(8.0)
    };
    let by = if s.prefs.prog_y >= 0.0 {
        (s.prefs.prog_y as f32 * h).clamp(8.0, (h - est_h - 8.0).max(8.0))
    } else {
        (h - est_h - if dock_up { 78.0 } else { RIM }).max(8.0)
    };

    let mut stack = col().w(cw).gap(8.0);
    for tr in visible {
        let elapsed = (now - tr.started_ms).max(1) as f64;
        let light = tr.op == "shrink";
        let frac = if light {
            tr.p.clamp(0.0, 1.0)
        } else if tr.t > 0.0 {
            (tr.p / tr.t).clamp(0.0, 1.0)
        } else if tr.of > 0 {
            (tr.n as f64 / tr.of as f64).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let speed = tr.p / (elapsed / 1000.0);
        let verb = if tr.cancelling {
            say("CANCELLING…")
        } else if light {
            say("SHRINKING")
        } else if tr.replacing {
            say("REPLACING")
        } else if tr.op == "copy" {
            say("COPYING")
        } else {
            say("MOVING")
        };
        let head = if tr.of > 1 && !tr.cancelling {
            fill("%1  ·  %2 OF %3", &[&verb, &(tr.n + 1).min(tr.of).to_string(), &tr.of.to_string()])
        } else {
            verb
        };
        let tkey = tr.key;
        let mut cancel_btn = Button::sign("close", say("Cancel")).size(28.0).danger().go(s, format!("tr-x-{tkey}"), move |s, _| {
            s.cancel_transfer(tkey);
        });
        if tr.cancelling { cancel_btn = cancel_btn.opacity(0.35); }
        let card = glass(t, 18.0, 0.94)
            .w(cw)
            .padding(12.0)
            .shadow(4.0, 18.0, Color::BLACK.alpha(0.18))
            .on_drag(move |s: &mut App, d, _| {
                if d.phase == Phase::Up {
                    let nx = ((bx + d.dx).clamp(8.0, (w - cw - 8.0).max(8.0))) / w.max(1.0);
                    let ny = ((by + d.dy).clamp(8.0, (h - est_h - 8.0).max(8.0))) / h.max(1.0);
                    s.prefs.prog_x = nx as f64;
                    s.prefs.prog_y = ny as f64;
                    s.prefs.save();
                }
            })
            .child(
                col().w(cw - 24.0).gap(6.0)
                    .child(
                        row().w(cw - 24.0).center_y().gap(6.0)
                            .child(text(head).font(font(13.0, 680.0)).color(t.text).grow(1.0).truncate())
                            .child(text(format!("{}%", (frac * 100.0).floor() as i32)).font(font(13.0, 700.0)).color(t.accent_text))
                            .child(cancel_btn),
                    )
                    .child(text(if tr.f.is_empty() { say("Preparing…") } else { tr.f.clone() }).font(font(12.5, 500.0)).color(t.muted).truncate())
                    .child(el().w(cw - 24.0).h(5.0).radius(3.0).fill(t.ink(0.14)).child(el().w(((cw - 24.0) * frac as f32).max(4.0)).h(5.0).radius(3.0).fill(t.accent)))
                    .children((tr.t > 0.0).then(|| {
                        let txt = if speed > 0.0 {
                            fill("%1 of %2  ·  %3/s  ·  %4", &[
                                &human_size(tr.p as u64),
                                &human_size(tr.t as u64),
                                &human_size(speed.round() as u64),
                                &format_left((tr.t - tr.p) / speed * 1000.0),
                            ])
                        } else {
                            fill("%1 of %2", &[&human_size(tr.p as u64), &human_size(tr.t as u64)])
                        };
                        quiet(t, txt).truncate()
                    })),
            );
        stack = stack.child(card);
    }

    Some(el().key("transfers-box").absolute(bx, by).child(stack))
}

fn dialog_backdrop(t: &nakar_kit::theme::Theme, dw: f32, content: El) -> El {
    el().key("dlg-backdrop")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(Color::BLACK.alpha(if t.dark { 0.45 } else { 0.25 }))
        .center()
        .on_press(|s: &mut App| {
            s.prompt = None;
            s.confirm = None;
            s.batch = None;
            s.props = None;
            s.conflict = None;
            s.close_space();
        })
        .child(
            glass(t, 24.0, 0.96)
                .w(dw)
                .padding(18.0)
                .shadow(8.0, 32.0, Color::BLACK.alpha(0.24))
                .on_press(|_: &mut App| {})
                .child(content),
        )
}

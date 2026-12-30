//! Themes (`nakar app themes [discover|theme|wallpaper|lock|social|FILE]`): browse, install, create, and share themes, wallpapers, and lock screens.
//! Grid layout, lock-screen preview geometry, search, and filename cleanup run in Blood (`blood/nakar/themes.blood`); engines and auth stay in Rust.
#![deny(unsafe_code)]

mod dialogs;
mod jobs;
mod model;
mod scenes;
mod views;

use dialogs::{AskDialog, EnterDialog, EnterStep, GiveDialog, MakeDialog, MenuItem, MenuPopup, ShareDialog};
use jobs::{Queue, WebProc};
use model::{Page, Piece, PieceKey, b_of, list, s_of};
use nakar_kit::{
    Kit,
    parts::{Button, RIM, boxed, font, glass, icon, input, signs, title_font},
    state::nakar,
    window,
    words::{fill, said, say},
};
use rune::{
    AppSpec, CloseResponse, Cx, El, FileDialogOptions, Key, KeyEvent, ScrollSpec, TextEdit, Tx, col, edit_access, el, row, text,
};
use serde_json::{Value, json};
use std::{
    env,
    ops::{Deref, DerefMut},
    path::PathBuf,
};

struct App {
    kit: Kit<App>,
    quick: Option<Queue<App>>,
    slow: Option<Queue<App>>,
    web: WebProc,
    home: String,
    page: Page,
    opened: Option<PieceKey>,
    entry_dark: bool,
    themes: Vec<Value>,
    active_theme: String,
    local: Value,
    signing: Value,
    saver: Value,
    published: Vec<Value>,
    circle: Value,
    all: Vec<Piece>,
    ready: bool,
    reached: bool,
    looking: bool,
    offline: bool,
    trouble: String,
    busy: String,
    meeting: bool,
    progress: u8,
    sending: String,
    friend: Option<Value>,
    drop_over: bool,
    menu: Option<MenuPopup>,
    ask: Option<AskDialog>,
    make: Option<MakeDialog>,
    share: Option<ShareDialog>,
    give: Option<GiveDialog>,
    enter: Option<EnterDialog>,
}

impl Deref for App {
    type Target = Kit<App>;
    fn deref(&self) -> &Kit<App> { &self.kit }
}
impl DerefMut for App {
    fn deref_mut(&mut self) -> &mut Kit<App> { &mut self.kit }
}

impl App {
    fn new() -> Self {
        let kit: Kit<App> = Kit::default();
        let entry_dark = kit.theme.dark;
        Self {
            kit,
            quick: None,
            slow: None,
            web: WebProc::default(),
            home: env::var("HOME").unwrap_or_default(),
            page: Page::Discover,
            opened: None,
            entry_dark,
            themes: Vec::new(),
            active_theme: String::new(),
            local: json!({ "wallpapers": [], "locks": [], "lock": "", "background": "" }),
            signing: json!({ "on": false, "can": false }),
            saver: Value::Null,
            published: Vec::new(),
            circle: json!({ "friends": [], "items": [], "shares": [], "me": null }),
            all: Vec::new(),
            ready: false,
            reached: false,
            looking: false,
            offline: false,
            trouble: String::new(),
            busy: String::new(),
            meeting: false,
            progress: 0,
            sending: String::new(),
            friend: None,
            drop_over: false,
            menu: None,
            ask: None,
            make: None,
            share: None,
            give: None,
            enter: None,
        }
    }

    fn rebuild_all(&mut self) {
        self.all = model::build_all(&self.themes, &self.active_theme, &self.local, &self.published, &self.circle);
    }

    fn using(&self) -> Option<&Value> {
        self.themes.iter().find(|t| s_of(&t["path"]) == self.active_theme)
    }

    fn current_piece(&self) -> Option<&Piece> {
        let k = self.opened.as_ref()?;
        self.all.iter().find(|p| p.kind == k.kind && p.id == k.id && p.own == k.own)
    }

    fn any_modal(&self) -> bool {
        self.menu.is_some() || self.ask.is_some() || self.make.is_some() || self.share.is_some() || self.give.is_some() || self.enter.is_some()
    }

    fn close_ask(&mut self) {
        if let Some(a) = &mut self.ask {
            a.edit = TextEdit::new("");
        }
        self.ask = None;
    }

    fn close_enter(&mut self) {
        self.web.stop();
        if let Some(e) = &mut self.enter {
            e.clear_secrets();
        }
        self.enter = None;
    }

    fn go(&mut self, p: Page) {
        self.opened = None;
        self.typed.remove("query");
        self.page = p;
    }

    fn open_piece(&mut self, key: PieceKey) {
        self.entry_dark = self.theme.dark;
        self.opened = Some(key);
    }

    fn back(&mut self) {
        if self.opened.is_some() {
            self.opened = None;
        } else if !self.typed("query").trim().is_empty() {
            self.typed.remove("query");
        } else if self.page != Page::Discover {
            self.page = Page::Discover;
        }
    }

    fn q(&self, args: &[&str], stdin: Option<Value>, then: impl FnOnce(&mut App, Result<Value, String>) + Send + 'static) {
        if let Some(q) = &self.quick {
            q.push(args.iter().map(|s| (*s).to_owned()).collect(), stdin, false, then);
        }
    }

    fn slow_q(&self, args: &[&str], stdin: Option<Value>, then: impl FnOnce(&mut App, Result<Value, String>) + Send + 'static) {
        if let Some(q) = &self.slow {
            q.push(args.iter().map(|s| (*s).to_owned()).collect(), stdin, true, then);
        }
    }

    fn reload(&mut self) {
        self.q(&["desktop", "themes", "list"], None, |s, res| {
            if let Ok(r) = res {
                s.themes = list(&r["themes"]).to_vec();
                s.active_theme = s_of(&r["activeTheme"]).to_owned();
                s.rebuild_all();
            }
        });
        self.q(&["desktop", "gallery", "local"], None, |s, res| {
            if let Ok(r) = res {
                s.local = r;
                s.ready = true;
                s.rebuild_all();
            }
        });
        self.q(&["desktop", "login-face", "show"], None, |s, res| {
            if let Ok(r) = res { s.signing = r; }
        });
        self.q(&["desktop", "saver"], None, |s, res| {
            if let Ok(r) = res { s.saver = r; }
        });
        self.gather(false);
    }

    fn gather(&mut self, then_meet: bool) {
        self.q(&["desktop", "social", "list"], None, move |s, res| {
            if let Ok(mut r) = res {
                if !r["me"].is_null() {
                    for k in ["space", "away", "offline"] {
                        if r[k].is_null() && !s.circle[k].is_null() {
                            r[k] = s.circle[k].clone();
                        }
                    }
                }
                s.circle = r;
                s.rebuild_all();
                if then_meet { s.meet(); }
            }
        });
    }

    fn meet(&mut self) {
        if self.meeting || self.circle["me"].is_null() {
            return;
        }
        self.meeting = true;
        self.slow_q(&["desktop", "social", "look"], None, |s, res| {
            s.meeting = false;
            if let Ok(r) = res {
                s.circle = r;
                s.rebuild_all();
            }
        });
    }

    fn look(&mut self, refresh: bool) {
        if self.looking {
            return;
        }
        let Some(handle) = self.handle.clone() else { return };
        self.looking = true;
        self.trouble.clear();
        jobs::run_gallery_look(
            handle,
            refresh,
            |s: &mut App, res, will_preview| {
                if !will_preview { s.looking = false; }
                match res {
                    Ok(v) => {
                        s.published = list(&v["items"]).to_vec();
                        s.offline = b_of(&v["offline"]);
                        s.reached = true;
                        s.rebuild_all();
                    }
                    Err(e) => {
                        s.looking = false;
                        s.trouble = e;
                    }
                }
            },
            |s: &mut App, v| {
                s.looking = false;
                if let Some(items) = v["items"].as_array() {
                    s.published = items.clone();
                    s.rebuild_all();
                }
            },
        );
    }

    fn saver_order(&mut self, extra: &[&str], _stdin: Option<Value>) {
        let mut args = vec!["desktop", "saver"];
        args.extend_from_slice(extra);
        self.q(&args, None, |s, res| match res {
            Ok(r) => s.saver = r,
            Err(_) => s.notice(say("Could not complete action"), true),
        });
    }

    fn saver_set(&mut self, change: Value) {
        if let (Some(obj), Some(dst)) = (change.as_object(), self.saver.as_object_mut()) {
            for (k, v) in obj { dst.insert(k.clone(), v.clone()); }
        }
        let raw = change.to_string();
        self.saver_order(&["set", &raw], None);
    }

    fn use_piece(&mut self, p: &Piece) {
        match p.kind.as_str() {
            "theme" => {
                let path = p.path.clone();
                self.q(&["desktop", "themes", "apply", &path], None, |s, res| match res {
                    Ok(_) => { s.notice(say("Theme changed"), false); s.reload(); }
                    Err(e) => s.notice(e, true),
                });
            }
            "wallpaper" => {
                let put = p.put.clone();
                self.q(&["background", &put], None, |s, res| match res {
                    Ok(_) => { s.notice(say("Wallpaper changed"), false); s.reload(); }
                    Err(_) => { s.notice(say("Could not complete action"), true); s.reload(); }
                });
            }
            _ => {
                let id = p.id.strip_prefix("own:").unwrap_or(&p.id).to_owned();
                self.q(&["desktop", "gallery", "lock", &id], None, |s, res| match res {
                    Ok(_) => { s.notice(say("Lock screen changed. You’ll see it the next time you lock"), false); s.reload(); }
                    Err(e) => s.notice(e, true),
                });
            }
        }
    }

    fn set_sign_in(&mut self, yes: bool) {
        self.busy = "sign-in".into(); // untranslated
        let op = if yes { "on" } else { "off" };
        self.q(&["desktop", "login-face", op], None, move |s, res| {
            s.busy.clear();
            match res {
                Ok(r) => {
                    s.signing = r;
                    s.notice(say(if yes { "You’ll see it the next time you sign in" } else { "The sign-in screen is the one of NakarOS again" }), false);
                }
                Err(e) => s.notice(e, true),
            }
        });
    }

    fn get_piece(&mut self, p: &Piece, version: Option<u64>) {
        let one_code = version
            .and_then(|v| p.versions.iter().find(|x| x.version == v))
            .map_or(p.code, |x| x.code);
        let asks = one_code && !p.have_code;
        if p.friend == "own" {
            self.busy = p.busy_tag();
            let raw_id = p.id.strip_prefix("own/").unwrap_or(&p.id).to_owned();
            let kind = p.kind.clone();
            let ver_s = version.map(|v| v.to_string());
            let mut args = vec!["desktop".into(), "social".into(), "recover".into(), kind, raw_id];
            if let Some(vs) = ver_s { args.push(vs); }
            if let Some(q) = &self.slow {
                q.push(args, None, true, |s, res| {
                    s.busy.clear();
                    match res {
                        Ok(r) => { s.opened = None; s.reload(); s.notice(fill("“%1” is back", &[s_of(&r["name"])]), false); }
                        Err(e) => s.notice(e, true),
                    }
                });
            }
            return;
        }

        let p_run = p.clone();
        let start = move |s: &mut App, _: &mut Tx| {
            s.busy = p_run.busy_tag();
            let kind = p_run.kind.clone();
            let id = p_run.id.clone();
            if !p_run.friend.is_empty() {
                let raw_id = id.strip_prefix(&format!("{}/", p_run.friend)).unwrap_or(&id).to_owned();
                let mut args = vec!["desktop".into(), "social".into(), "get".into(), p_run.friend.clone(), kind, raw_id];
                if let Some(v) = version { args.push(v.to_string()); }
                if asks { args.push("--code".into()); }
                if let Some(q) = &s.slow {
                    q.push(args, None, true, |s, res| {
                        s.busy.clear();
                        match res {
                            Ok(r) => { s.reload(); s.notice(fill("“%1” is now yours", &[s_of(&r["name"])]), false); }
                            Err(e) => s.notice(e, true),
                        }
                    });
                }
            } else {
                let kind2 = kind.clone();
                let id2 = id.clone();
                s.q(&["desktop", "gallery", "get", &kind, &id], None, move |s, res| {
                    s.busy.clear();
                    match res {
                        Ok(r) => {
                            let mine_id = s_of(&r["id"]).to_owned();
                            for item in &mut s.published {
                                if s_of(&item["kind"]) == kind2 && s_of(&item["id"]) == id2 {
                                    item["mine"] = json!(mine_id);
                                    item["newer"] = json!(false);
                                }
                            }
                            s.reload();
                            s.notice(fill("“%1” is now yours", &[s_of(&r["name"])]), false);
                        }
                        Err(e) => s.notice(e, true),
                    }
                });
            }
        };

        let replaced = say("The version you have will go to the trash, with whatever you changed in it.");
        let trust = if !p.friend.is_empty() {
            fill("It can do anything a program can, and nobody has reviewed it. Only get it if you trust %1.", &[&p.friend_name])
        } else {
            say("It can do anything a program can. It was reviewed before being published, but only get it if you trust who made it.")
        };
        if asks {
            let title = say(if !p.here.is_empty() { "This version now includes code" } else { "This theme includes code" });
            let msg = if !p.here.is_empty() { format!("{trust}\n\n{replaced}") } else { trust };
            let btn = say(if !p.here.is_empty() && version.is_none() { "Update" } else { "Get it" });
            self.ask = Some(AskDialog::confirm(title, msg, btn, false, start));
        } else if let Some(v) = version {
            self.ask = Some(AskDialog::confirm(fill("Go to version %1", &[&v.to_string()]), replaced, say("Get it"), false, start));
        } else if p.newer {
            self.ask = Some(AskDialog::confirm(fill("Update “%1”", &[&p.name]), replaced, say("Update"), false, start));
        } else {
            let mut dummy_run = start;
            let _ = &mut dummy_run;
            // Execute directly without confirmation dialog
            self.busy = p.busy_tag();
            if !p.friend.is_empty() {
                let raw_id = p.id.strip_prefix(&format!("{}/", p.friend)).unwrap_or(&p.id).to_owned();
                let args = vec!["desktop".into(), "social".into(), "get".into(), p.friend.clone(), p.kind.clone(), raw_id];
                if let Some(q) = &self.slow {
                    q.push(args, None, true, |s, res| {
                        s.busy.clear();
                        match res {
                            Ok(r) => { s.reload(); s.notice(fill("“%1” is now yours", &[s_of(&r["name"])]), false); }
                            Err(e) => s.notice(e, true),
                        }
                    });
                }
            } else {
                let (k2, i2) = (p.kind.clone(), p.id.clone());
                self.q(&["desktop", "gallery", "get", &p.kind, &p.id], None, move |s, res| {
                    s.busy.clear();
                    match res {
                        Ok(r) => {
                            let mine_id = s_of(&r["id"]).to_owned();
                            for item in &mut s.published {
                                if s_of(&item["kind"]) == k2 && s_of(&item["id"]) == i2 {
                                    item["mine"] = json!(mine_id);
                                    item["newer"] = json!(false);
                                }
                            }
                            s.reload();
                            s.notice(fill("“%1” is now yours", &[s_of(&r["name"])]), false);
                        }
                        Err(e) => s.notice(e, true),
                    }
                });
            }
        }
    }

    fn bring_file(&mut self, path: String) {
        let p2 = path.clone();
        let p3 = path.clone();
        self.q(&["desktop", "gallery", "inspect", &path], None, move |s, res| match res {
            Ok(it) => {
                let name = s_of(&it["name"]).to_owned();
                let run_import = move |s: &mut App, _: &mut Tx| {
                    s.q(&["desktop", "gallery", "import", &p2], None, |s, res| match res {
                        Ok(r) => {
                            s.reload();
                            if let Some(pg) = Page::from_id(s_of(&r["kind"])) { s.page = pg; }
                            s.opened = Some(PieceKey { kind: s_of(&r["kind"]).into(), id: s_of(&r["id"]).into(), own: true });
                            s.notice(fill("“%1” is now yours", &[s_of(&r["name"])]), false);
                        }
                        Err(e) => s.notice(e, true),
                    });
                };
                if b_of(&it["code"]) {
                    s.ask = Some(AskDialog::confirm(
                        fill("“%1” includes code", &[&name]),
                        say("It can do anything a program can. Only open it if you trust who gave it to you."),
                        say("Open it"),
                        false,
                        run_import,
                    ));
                } else {
                    s.q(&["desktop", "gallery", "import", &p3], None, |s, res| match res {
                        Ok(r) => {
                            s.reload();
                            if let Some(pg) = Page::from_id(s_of(&r["kind"])) { s.page = pg; }
                            s.opened = Some(PieceKey { kind: s_of(&r["kind"]).into(), id: s_of(&r["id"]).into(), own: true });
                            s.notice(fill("“%1” is now yours", &[s_of(&r["name"])]), false);
                        }
                        Err(e) => s.notice(e, true),
                    });
                }
            }
            Err(e) => s.notice(e, true),
        });
    }

    fn import_file(&mut self, tx: &mut Tx) {
        let filters = vec![(say("Themes, wallpapers, and lock screens"), vec!["nakartheme".into(), "zip".into()])];
        tx.open_file(FileDialogOptions { title: say("Open from a file"), filters, ..Default::default() }, |s: &mut App, got, _| {
            if let Ok(Some(p)) = got { s.bring_file(p.to_string_lossy().into_owned()); }
        });
    }

    fn export_piece(&mut self, p: Piece, tx: &mut Tx) {
        let filters = vec![(say("Themes, wallpapers, and lock screens"), vec!["nakartheme".into(), "zip".into()])];
        tx.save_file(FileDialogOptions { title: say("Save to a file"), file_name: Some(format!("{}.nakartheme", p.id)), filters, ..Default::default() }, move |s: &mut App, got, _| {
            if let Ok(Some(to)) = got {
                let mut at = to.to_string_lossy().into_owned();
                if !at.to_lowercase().ends_with(".nakartheme") && !at.to_lowercase().ends_with(".zip") {
                    at.push_str(".nakartheme");
                }
                let at_show = at.clone();
                if p.kind == "theme" {
                    s.q(&["desktop", "themes", "export", &p.id, &at], None, move |s, res| match res {
                        Ok(_) => {
                            let msg = fill("Saved to %1", &[&model::pretty_path(&at_show, &s.home)]);
                            s.notice(msg, false);
                        }
                        Err(e) => s.notice(e, true),
                    });
                } else {
                    s.q(&["desktop", "gallery", "export", &p.kind, &p.id, &at], None, move |s, res| match res {
                        Ok(_) => {
                            let msg = fill("Saved to %1", &[&model::pretty_path(&at_show, &s.home)]);
                            s.notice(msg, false);
                        }
                        Err(e) => s.notice(e, true),
                    });
                }
            }
        });
    }

    fn remove_piece(&mut self, p: Piece) {
        if p.on {
            self.notice(say("You’re using it. Switch to another one before deleting it"), true);
            return;
        }
        let name = p.name.clone();
        self.ask = Some(AskDialog::confirm(
            fill("Delete “%1”", &[&name]),
            say("It will be moved to the trash."),
            say("Delete"),
            true,
            move |s, _| {
                if p.kind == "theme" {
                    s.q(&["desktop", "themes", "delete", &p.id], None, |s, res| match res {
                        Ok(_) => { s.opened = None; s.reload(); s.look(false); s.notice(say("Moved to trash"), false); }
                        Err(e) => s.notice(e, true),
                    });
                } else {
                    s.q(&["desktop", "gallery", "delete", &p.kind, &p.id], None, |s, res| match res {
                        Ok(_) => { s.opened = None; s.reload(); s.look(false); s.notice(say("Moved to trash"), false); }
                        Err(e) => s.notice(e, true),
                    });
                }
            },
        ));
    }

    fn edit_piece(&self, p: &Piece) {
        let arg = if p.mine { format!("themes:edit:{}", p.id) } else { format!("themes:{}", p.id) };
        nakar(&["app", "settings", &arg]);
    }

    fn more_menu_items(&self, p: &Piece) -> Vec<MenuItem> {
        let mut l = Vec::new();
        if p.kind == "theme" {
            l.push(MenuItem::item(say("Choose its widgets"), "grid", "", "widgets"));
        }
        if p.kind == "theme" || p.mine {
            l.push(MenuItem::item(say("Save to a file"), "download", "", "export"));
        }
        if p.mine && p.gallery.is_empty() {
            l.push(MenuItem::item(say(if p.shared { "Send my changes to my friends" } else { "Share with my friends" }), "people", "", "lend"));
            if p.shared {
                l.push(MenuItem::item(say("Stop sharing with my friends"), "people", "", "unlend"));
            }
            l.push(MenuItem::item(say("Share in the gallery"), "share", "", "share"));
        }
        if p.mine {
            l.push(MenuItem::sep());
            l.push(MenuItem::item(say("Delete"), "trash", "", "remove"));
        }
        l
    }

    fn friend_menu_items(&self, f: &Value) -> Vec<MenuItem> {
        let mut l = Vec::new();
        if s_of(&f["bond"]) == "friend" {
            l.push(MenuItem::item(say("Say hello"), "chat", "", "play:greet"));
            l.push(MenuItem::item(say("Send a hug"), "heart", "", "play:heart"));
            l.push(MenuItem::item(say("Celebrate together"), "star", "", "play:party"));
            l.push(MenuItem::item(say("Have their mascot do a trick"), "play", "", "play:trick"));
            l.push(MenuItem::sep());
            l.push(MenuItem::item(say(if b_of(&f["auto"]) { "Ask me before updating" } else { "Automatically update what they share" }), "refresh", "", "auto"));
            l.push(MenuItem::sep());
        }
        let label = say(if s_of(&f["bond"]) == "asks" { "Don’t accept" } else { "Remove" });
        l.push(MenuItem::item(label, "trash", "", "forget"));
        l
    }

    fn welcome_friend(&mut self, f: &Value) {
        let id = s_of(&f["id"]).to_owned();
        let name = s_of(&f["name"]).to_owned();
        self.q(&["desktop", "social", "welcome", &id], None, move |s, res| match res {
            Ok(_) => { s.gather(true); s.notice(fill("You and %1 are now friends", &[&name]), false); }
            Err(e) => s.notice(e, true),
        });
    }

    fn submit_make(&mut self) {
        let Some(m) = self.make.as_mut() else { return };
        if !m.can_accept() { return; }
        m.busy = true;
        m.error.clear();
        let kind = if m.lock { "lock" } else { "wallpaper" };
        let mut payload = json!({ "name": m.name.text.trim(), "day": m.day, "night": m.night });
        if m.lock {
            let st = m.style();
            if let (Some(dst), Some(src)) = (payload.as_object_mut(), st.as_object()) {
                for (k, v) in src { dst.insert(k.clone(), v.clone()); }
            }
        }
        self.q(&["desktop", "gallery", "create", kind], Some(payload), move |s, res| match res {
            Ok(r) => {
                s.make = None;
                s.reload();
                if let Some(pg) = Page::from_id(kind) { s.page = pg; }
                s.opened = Some(PieceKey { kind: s_of(&r["kind"]).into(), id: s_of(&r["id"]).into(), own: true });
            }
            Err(e) => if let Some(mk) = &mut s.make { mk.busy = false; mk.error = e; },
        });
    }

    fn submit_share(&mut self) {
        let Some(sh) = self.share.as_mut() else { return };
        if !sh.can_accept() { return; }
        sh.busy = true;
        sh.error.clear();
        let (kind, id) = (sh.piece.kind.clone(), sh.piece.id.clone());
        let body = json!({ "author": sh.author.text.trim(), "about": sh.about.text.trim() });
        self.q(&["desktop", "gallery", "publish", &kind, &id], Some(body), |s, res| match res {
            Ok(r) => {
                if let Some(x) = &mut s.share { x.busy = false; x.done = Some(r); }
                s.reload();
            }
            Err(e) => if let Some(x) = &mut s.share { x.busy = false; x.error = e; },
        });
    }

    fn submit_give(&mut self) {
        let Some(g) = self.give.take() else { return };
        let (p, to, notes) = (g.piece, g.chosen, g.notes.text.trim().to_owned());
        self.sending = p.name.clone();
        self.progress = 0;
        self.opened = None;
        self.page = Page::Social;
        let shared_before = p.shared;
        self.slow_q(&["desktop", "social", "share", &p.kind, &p.id], Some(json!({ "to": to, "notes": notes })), move |s, res| {
            s.sending.clear();
            match res {
                Ok(r) => {
                    s.gather(true);
                    let fresh = b_of(&r["fresh"]);
                    let msg = if fresh || !shared_before {
                        fill("Your friends can now see “%1”", &[s_of(&r["name"])])
                    } else {
                        fill("“%1” hasn’t changed since last time", &[s_of(&r["name"])])
                    };
                    s.notice(msg, false);
                }
                Err(e) => s.notice(e, true),
            }
        });
    }

    fn submit_enter(&mut self) {
        let Some(e) = self.enter.as_mut() else { return };
        if !e.can_accept() { return; }
        e.busy = true;
        e.error.clear();
        match e.step {
            EnterStep::New => {
                let body = json!({ "name": e.name.text.trim(), "user": e.user.text.trim(), "pin": e.pin.text.trim(), "again": e.again });
                self.q(&["desktop", "social", "create"], Some(body), |s, res| match res {
                    Ok(r) => {
                        s.gather(true);
                        if let Some(x) = &mut s.enter {
                            x.busy = false;
                            x.pin = TextEdit::new("");
                            x.words = s_of(&r["words"]).to_owned();
                            x.step = EnterStep::Kept;
                        }
                    }
                    Err(err) => if let Some(x) = &mut s.enter { x.busy = false; x.error = err; },
                });
            }
            EnterStep::Pin => {
                let body = json!({ "pin": e.one.text.clone() });
                self.q(&["desktop", "social", "open"], Some(body), |s, res| match res {
                    Ok(r) => { s.gather(true); s.close_enter(); s.notice(fill("Hello again, %1", &[s_of(&r["name"])]), false); }
                    Err(err) => if let Some(x) = &mut s.enter { x.busy = false; x.error = err; },
                });
            }
            EnterStep::Words => {
                let body = json!({ "words": e.one.text.clone() });
                self.q(&["desktop", "social", "restore"], Some(body), |s, res| match res {
                    Ok(r) => { s.gather(true); s.close_enter(); s.notice(fill("Hello again, %1", &[s_of(&r["name"])]), false); }
                    Err(err) => if let Some(x) = &mut s.enter { x.busy = false; x.error = err; },
                });
            }
            _ => {}
        }
    }

    fn begin_web_enter(&mut self) {
        self.enter = Some(EnterDialog::new(EnterStep::Web));
        let Some(handle) = self.handle.clone() else { return };
        self.web.start(
            handle,
            |s: &mut App, v| {
                let Some(e) = &mut s.enter else { return };
                if e.step != EnterStep::Web { return; }
                if let Some(link) = v["link"].as_str() {
                    e.code = s_of(&v["code"]).to_owned();
                    e.link = link.to_owned();
                    let _ = std::process::Command::new("xdg-open").arg(link).spawn();
                } else if b_of(&v["ok"]) {
                    e.known = s_of(&v["user"]).to_owned();
                    e.name.text = s_of(&v["name"]).to_owned();
                    e.step = if !e.known.is_empty() { EnterStep::Pin } else { EnterStep::New };
                }
            },
            |s: &mut App, err| {
                if let Some(e) = &mut s.enter && e.step == EnterStep::Web {
                    e.code.clear();
                    e.link.clear();
                    e.busy = false;
                    e.error = err;
                }
            },
        );
    }

    fn run_action(&mut self, act: &str, tx: &mut Tx) {
        match act {
            "import" => self.import_file(tx),
            "refresh" => { self.look(true); self.meet(); }
            "createTheme" => {
                let base = self.using().map_or("tide", |u| s_of(&u["id"])).to_owned();
                self.ask = Some(AskDialog::prompt(say("Create a theme"), &say("My theme"), say("Create"), false, move |s, name, _| {
                    s.q(&["desktop", "themes", "create", &base, &name], None, |s, res| match res {
                        Ok(r) => { s.reload(); nakar(&["app", "settings", &format!("themes:edit:{}", s_of(&r["id"]))]); }
                        Err(e) => s.notice(e, true),
                    });
                }));
            }
            "createWallpaper" => self.make = Some(MakeDialog::new(false)),
            "createLock" => self.make = Some(MakeDialog::new(true)),
            "enter" => self.begin_web_enter(),
            "restore" => self.enter = Some(EnterDialog::new(EnterStep::Words)),
            "add" => {
                self.ask = Some(AskDialog::prompt(say("Add a friend"), "", say("Continue"), false, |s, whom, _| {
                    s.slow_q(&["desktop", "social", "join"], Some(json!({ "whom": whom })), |s, res| match res {
                        Ok(r) => { s.gather(false); s.notice(fill("Done. When %1 accepts, you’ll see what they share", &[s_of(&r["name"])]), false); }
                        Err(e) => s.notice(e, true),
                    });
                }));
            }
            "invite" => {
                self.q(&["desktop", "social", "invite"], None, |s, res| match res {
                    Ok(r) => {
                        let code = s_of(&r["code"]).to_owned();
                        nakar_clipboard_fallback(&code);
                        s.notice(say("Copied. Send it to your friend: it works once, for one day"), false);
                    }
                    Err(e) => s.notice(e, true),
                });
            }
            "here" => {
                self.q(&["desktop", "social", "here"], None, |s, res| match res {
                    Ok(_) => { s.circle["away"] = json!(false); s.gather(true); }
                    Err(e) => s.notice(e, true),
                });
            }
            "rename" => {
                let cur = s_of(&self.circle["me"]["name"]).to_owned();
                self.ask = Some(AskDialog::prompt(say("Change your name"), &cur, say("Save"), false, |s, name, _| {
                    s.q(&["desktop", "social", "rename"], Some(json!({ "name": name })), |s, res| match res {
                        Ok(_) => s.gather(false),
                        Err(e) => s.notice(e, true),
                    });
                }));
            }
            "pin" => {
                self.ask = Some(AskDialog::prompt(say("Your new PIN"), "", say("Save"), true, |s, pin, _| {
                    s.q(&["desktop", "social", "pin"], Some(json!({ "pin": pin })), |s, res| match res {
                        Ok(_) => { s.gather(false); s.notice(say("PIN changed"), false); }
                        Err(e) => s.notice(e, true),
                    });
                }));
            }
            "words" => {
                self.q(&["desktop", "social", "words"], None, |s, res| match res {
                    Ok(r) => {
                        let mut d = EnterDialog::new(EnterStep::Kept);
                        d.words = s_of(&r["words"]).to_owned();
                        s.enter = Some(d);
                    }
                    Err(e) => s.notice(e, true),
                });
            }
            "leave" => {
                self.ask = Some(AskDialog::confirm(
                    say("Sign out on this computer"),
                    say("What you got stays. Your friends will be here when you sign in again."),
                    say("Sign out"),
                    false,
                    |s, _| {
                        s.q(&["desktop", "social", "leave"], None, |s, res| match res {
                            Ok(_) => s.gather(false),
                            Err(e) => s.notice(e, true),
                        });
                    },
                ));
            }
            "erase" => {
                self.ask = Some(AskDialog::confirm(
                    say("Delete your account"),
                    say("Your username, your friends and everything you share are deleted from the cloud, for good. Not even your twelve words bring them back. What your friends already have stays with them."),
                    say("Delete"),
                    true,
                    |s, _| {
                        s.q(&["desktop", "social", "erase"], None, |s, res| match res {
                            Ok(_) => { s.gather(false); s.notice(say("Your account no longer exists"), false); }
                            Err(e) => s.notice(e, true),
                        });
                    },
                ));
            }
            a if a.starts_with("play:") => {
                let Some(f) = &self.friend else { return };
                let (fid, what) = (s_of(&f["id"]).to_owned(), a.trim_start_matches("play:").to_owned());
                self.slow_q(&["desktop", "social", "play", &fid, &what], None, |s, res| match res {
                    Ok(r) => s.notice(fill("Sent. %1’s mascot will do it", &[s_of(&r["name"])]), false),
                    Err(e) => s.notice(e, true),
                });
            }
            "auto" => {
                let Some(f) = self.friend.clone() else { return };
                let fid = s_of(&f["id"]).to_owned();
                let fname = s_of(&f["name"]).to_owned();
                let was = b_of(&f["auto"]);
                let risky = !was && self.all.iter().any(|p| p.friend == fid && p.code);
                let mode = if was { "off" } else { "on" };
                if risky {
                    self.ask = Some(AskDialog::confirm(
                        fill("Something from %1 includes code", &[&fname]),
                        fill("Its new versions will come in without asking, and they can do anything a program can. Turn it on only if you trust %1. If something else starts including code, you’ll be asked first.", &[&fname]),
                        say("Turn on"),
                        false,
                        move |s, _| {
                            s.q(&["desktop", "social", "auto", &fid, "on", "--code"], None, |s, res| match res {
                                Ok(_) => s.gather(false),
                                Err(e) => s.notice(e, true),
                            });
                        },
                    ));
                } else {
                    self.q(&["desktop", "social", "auto", &fid, mode], None, |s, res| match res {
                        Ok(_) => s.gather(false),
                        Err(e) => s.notice(e, true),
                    });
                }
            }
            "forget" => {
                let Some(f) = self.friend.clone() else { return };
                let fid = s_of(&f["id"]).to_owned();
                let fname = s_of(&f["name"]).to_owned();
                if s_of(&f["bond"]) == "friend" {
                    self.ask = Some(AskDialog::confirm(
                        fill("Remove %1", &[&fname]),
                        say("You’ll stop seeing what each other shares. What you both already got stays."),
                        say("Remove"),
                        true,
                        move |s, _| {
                            s.q(&["desktop", "social", "remove", &fid], None, |s, res| match res {
                                Ok(_) => s.gather(false),
                                Err(e) => s.notice(e, true),
                            });
                        },
                    ));
                } else {
                    self.q(&["desktop", "social", "remove", &fid], None, |s, res| match res {
                        Ok(_) => s.gather(false),
                        Err(e) => s.notice(e, true),
                    });
                }
            }
            "widgets" => if let Some(p) = self.current_piece() { nakar(&["app", "settings", &format!("themes:{}", p.id)]); },
            "export" => if let Some(p) = self.current_piece().cloned() { self.export_piece(p, tx); },
            "share" => if let Some(p) = self.current_piece().cloned() { self.share = Some(ShareDialog::new(p)); },
            "lend" => if let Some(p) = self.current_piece().cloned() {
                if self.circle["me"].is_null() {
                    self.go(Page::Social);
                } else {
                    let friends: Vec<&Value> = list(&self.circle["friends"]).iter().filter(|f| s_of(&f["bond"]) == "friend").collect();
                    if friends.is_empty() {
                        self.go(Page::Social);
                        self.notice(say("First, add a friend"), false);
                    } else {
                        let old = list(&self.circle["shares"]).iter().find(|x| s_of(&x["kind"]) == p.kind && s_of(&x["id"]) == p.id);
                        let chosen = if let Some(o) = old {
                            list(&o["to"]).iter().filter_map(Value::as_str).map(str::to_owned).collect()
                        } else if friends.len() == 1 {
                            vec![s_of(&friends[0]["id"]).to_owned()]
                        } else {
                            Vec::new()
                        };
                        let before = p.shared;
                        self.give = Some(GiveDialog::new(p, chosen, before));
                    }
                }
            },
            "unlend" => if let Some(p) = self.current_piece().cloned() {
                let name = p.name.clone();
                self.slow_q(&["desktop", "social", "unshare", &p.kind, &p.id], None, move |s, res| match res {
                    Ok(_) => { s.gather(false); s.notice(fill("Your friends no longer see “%1”", &[&name]), false); }
                    Err(e) => s.notice(e, true),
                });
            },
            "remove" => if let Some(p) = self.current_piece().cloned() { self.remove_piece(p); },
            _ => {}
        }
    }
}

fn nakar_clipboard_fallback(text: &str) {
    let mut cmd = std::process::Command::new("wl-copy");
    if let Ok(mut child) = cmd.stdin(std::process::Stdio::piped()).spawn() {
        if let Some(mut stdin) = child.stdin.take() {
            let _ = std::io::Write::write_all(&mut stdin, text.as_bytes());
        }
        std::thread::spawn(move || child.wait());
    }
}

fn view(s: &App, cx: &mut Cx<App>) -> El {
    let (w, h) = cx.window_size();
    cx.keyboard_focus_only();
    let t = &s.theme;
    let rim = if w < 620.0 { 10.0 } else { RIM };
    let under = 44.0 + 2.0 * rim;
    let piece = s.current_piece();
    let searching = !s.typed("query").trim().is_empty();
    let slim = w < 900.0;
    let show_bottom_nav = slim && piece.is_none();
    let foot = rim + if show_bottom_nav { 52.0 + rim } else { 0.0 };

    let tabs_el = |compact: bool| -> El {
        let all = Page::ALL.map(|p| {
            let (id, ic, label) = p.tab_meta();
            let text = if p == Page::Lock { said(label, "noun") } else { say(label) };
            (id.to_owned(), if compact && w < 460.0 { ic } else { "" }, text)
        });
        signs(s, "pages", s.page.id(), all.into(), |s, id| {
            if let Some(p) = Page::from_id(id) { s.go(p); }
        })
    };

    let mut top = row().key("top").absolute(rim, 0.0).w(w - 2.0 * rim).h(under).gap(8.0).center_y().window_drag();
    if piece.is_some() || searching {
        top = top.child(Button::sign("back", say("Back")).size(36.0).go(s, "btn-back", |s, _| s.back()).focusable(false));
    } else {
        top = top.child(icon("palette", 21.0, t.accent_text));
    }
    let title_str = piece.map_or_else(|| say("Themes"), |p| p.name.clone());
    if w >= 520.0 || piece.is_some() {
        top = top.child(text(title_str).key("title").role("heading").font(title_font(s, 18.0)).color(t.text).truncate().shrink());
    }
    if !slim && piece.is_none() {
        top = top.child(el().grow(1.0)).child(glass(t, 22.0, 0.9).padding(4.0).child(tabs_el(false)));
    }
    top = top.child(el().grow(1.0));
    if piece.is_none() {
        let sw = (w * if w < 520.0 { 0.42 } else { 0.20 }).clamp(120.0, 240.0);
        let search_box = row().w(sw).shrink_by(0.0).child(boxed(
            t,
            "search",
            input(t, "query", s.kit.typed.get("query").unwrap_or(&s.nothing), &say("Search themes and wallpapers"), false)
                .on_edit(edit_access(|s: &mut App| s.kit.typed.entry("query").or_insert_with(|| TextEdit::new(""))))
                .on_submit(|s: &mut App, tx: &mut Tx| {
                    let found = model::search(&s.all, &s.typed("query"));
                    if let Some(first) = found.first() {
                        let k = first.key();
                        s.open_piece(k);
                        tx.blur();
                    }
                })
                .on_input_key(|s: &mut App, e: &KeyEvent, tx: &mut Tx| {
                    if e.key == Key::Escape { s.typed.remove("query"); tx.blur(); return true; }
                    false
                }),
        ));
        top = top.child(search_box).child(Button::sign("plus", say("Add")).size(36.0).go(s, "btn-add", |s, _| {
            s.menu = Some(MenuPopup {
                anchor: "btn-add".into(),
                items: vec![
                    MenuItem::item(say("Create a theme"), "palette", "", "createTheme"),
                    MenuItem::item(say("Add a wallpaper"), "image", "", "createWallpaper"),
                    MenuItem::item(say("Create a lock screen"), "lock", "", "createLock"),
                    MenuItem::sep(),
                    MenuItem::item(say("Open from a file"), "folder", "Ctrl+O", "import"),
                ],
            });
        }).focusable(false));
    }
    top = top.child(window::buttons(s, w < 340.0, cx.is_maximized(), |_, tx| tx.quit()));

    let room = (w - 2.0 * rim).max(200.0);
    let body = if let Some(p) = piece {
        views::entry_view(s, p, room)
    } else if searching {
        views::search_view(s, room)
    } else {
        match s.page {
            Page::Discover => views::discover_view(s, room),
            Page::Theme | Page::Wallpaper | Page::Lock => views::kind_view(s, s.page, room),
            Page::Social => views::social_view(s, room),
        }
    };

    let scroller = col()
        .key(format!("page-{}", piece.map_or_else(|| if searching { "search" } else { s.page.id() }, |p| p.id.as_str())))
        .absolute(0.0, under)
        .size(w, (h - under - foot + rim).max(40.0))
        .px(rim)
        .scroll(ScrollSpec::default())
        .child(body.w(room).shrink_by(0.0).pb(rim + if show_bottom_nav { 52.0 } else { 0.0 }));

    let bottom_nav = show_bottom_nav.then(|| {
        row().key("nav-place").pin(Some(rim), None, Some(rim), Some(rim)).justify_center()
            .child(glass(t, 26.0, 0.92).padding(4.0).child(tabs_el(true)))
    });

    let toast = s.toast.as_ref().map(|(what, bad)| {
        row().key("toast-place").pin(Some(rim), None, Some(rim), Some(foot + 12.0)).justify_center()
            .child(glass(t, 22.0, 0.92).key("toast").role("status").label(what.clone())
                .child(row().h(42.0).px(18.0).center_y().child(text(what.clone()).font(font(13.0, 600.0)).color(if *bad { t.danger } else { t.text }))))
    });

    let drop_frame = s.drop_over.then(|| {
        el().pin(Some(4.0), Some(4.0), Some(4.0), Some(4.0)).radius(18.0).border(2.0, t.accent)
    });

    let root = window::ground(s)
        .on_drop_hover(|s: &mut App, over, _| s.drop_over = over)
        .on_drop_files(|s: &mut App, paths, _| {
            s.drop_over = false;
            if let Some(first) = paths.into_iter().next() {
                let p = first.to_string_lossy().into_owned();
                let low = p.to_lowercase();
                if low.ends_with(".nakartheme") || low.ends_with(".zip") {
                    s.bring_file(p);
                }
            }
        })
        .child(top)
        .child(scroller)
        .children(bottom_nav)
        .children(toast)
        .children(drop_frame)
        .children(dialogs::menu_view(s))
        .children(dialogs::ask_view(s))
        .children(dialogs::make_view(s, w, h))
        .children(dialogs::share_view(s))
        .children(dialogs::give_view(s))
        .children(dialogs::enter_view(s));
    window::edges(root)
}

fn keys(s: &mut App, e: &KeyEvent, tx: &mut Tx) -> bool {
    if s.any_modal() {
        if e.key == Key::Escape {
            if s.menu.is_some() { s.menu = None; }
            else if s.ask.is_some() { s.close_ask(); }
            else if s.make.is_some() { s.make = None; }
            else if s.share.is_some() { s.share = None; }
            else if s.give.is_some() { s.give = None; }
            else if s.enter.is_some() { s.close_enter(); }
            return true;
        }
        return false;
    }
    match &e.key {
        Key::Tab if e.mods.ctrl && !e.mods.shift => s.go(s.page.step(1)),
        Key::Tab if e.mods.ctrl => s.go(s.page.step(Page::ALL.len() - 1)),
        Key::Command('f') => { if s.current_piece().is_none() { tx.focus("query", false); } }
        Key::Command('o') => s.import_file(tx),
        Key::Command('r') | Key::Function(5) => { s.reload(); s.look(true); s.meet(); }
        Key::Command('w' | 'q') => tx.quit(),
        Key::Function(11) => tx.toggle_maximized(),
        Key::Escape | Key::Backspace => s.back(),
        Key::Text(ch) if !e.mods.ctrl && !e.mods.alt && !ch.trim().is_empty() && s.current_piece().is_none() => {
            s.kit.typed.entry("query").or_insert_with(|| TextEdit::new("")).text.push_str(ch);
            tx.focus("query", false);
        }
        _ => return false,
    }
    true
}

fn social_cache_dir() -> PathBuf {
    env::var_os("XDG_CACHE_HOME")
        .map_or_else(|| PathBuf::from(&env::var("HOME").unwrap_or_default()).join(".cache"), PathBuf::from)
        .join("nakar/social")
}

pub fn main() {
    let spec = AppSpec::<App> {
        min_size: Some((320.0, 260.0)),
        on_key: Some(keys),
        ..AppSpec::new(say("Themes"), (1240.0, 820.0), App::new, view)
    };
    window::run(
        "org.nakar.themes",
        spec,
        |handle| {
            let mut s = App::new();
            s.handle = Some(handle.clone());
            s.quick = Some(Queue::start(handle.clone(), |_, _| {}));
            s.slow = Some(Queue::start(handle.clone(), |s: &mut App, pct| s.progress = pct));
            window::watch(handle, social_cache_dir(), &["news"], |s: &mut App, _| s.reload());
            s.reload();
            s.look(false);
            s.gather(true);
            if let Some(arg) = env::args().nth(1).or_else(|| env::var("NAKAR_FILE").ok()) {
                if arg.starts_with('/') || arg.starts_with("file://") {
                    let p = arg.strip_prefix("file://").unwrap_or(&arg).to_owned();
                    s.bring_file(p);
                } else if let Some(pg) = Page::from_id(&arg) {
                    s.go(pg);
                }
            }
            s
        },
        |s, _| {
            s.web.stop();
            CloseResponse::Close
        },
    );
}

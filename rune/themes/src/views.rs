//! Pages of Themes: Discover, Kind (Theme/Wallpaper/Lock + Screensaver), Search, Entry detail, and Social.
use crate::{
    App,
    model::{self, Page, Piece, active_palette, active_wallpaper, b_of, format_date, kind_label, list, s_of},
    scenes::{lock_scene, photo_scene, theme_scene},
};
use nakar_kit::{
    blood,
    parts::{Button, GUTTER, blank, font, gallery, icon, pair, quiet, section_with, segments, slab, switch, title_font, whole},
    place,
    words::{fill, say},
};
use rune::{Color, Cursor, El, Tx, col, el, row, text};
use serde_json::{Value, json};

fn notice_bar(s: &App, ic: &'static str, title: String, body: String, action: Option<(String, &'static str)>, strong: bool) -> El {
    let t = &s.theme;
    let tint = if strong { t.accent.alpha(if t.dark { 0.18 } else { 0.11 }) } else { t.glass() };
    let mut r = row().w_full().padding(14.0).gap(12.0).center_y().radius(18.0).fill(tint).border(1.0, if strong { t.accent.alpha(0.35) } else { t.ink(0.08) })
        .child(row().size(36.0, 36.0).radius(12.0).fill(if strong { t.accent.alpha(0.22) } else { t.ink(0.07) }).center().child(icon(ic, 18.0, if strong { t.accent_text } else { t.muted })))
        .child(col().grow(1.0).min_w(0.0).gap(2.0).child(text(title).font(font(13.5, 650.0)).color(t.text).wrap()).children((!body.is_empty()).then(|| quiet(t, body).wrap())));
    if let Some((label, act)) = action {
        let btn = Button::word(label).size(32.0);
        let btn = if strong { btn.filled() } else { btn };
        r = r.child(btn.go(s, format!("notice-{act}"), move |s, tx: &mut Tx| s.run_action(act, tx)).focusable(false));
    }
    r
}

fn reach_banner(s: &App, empty: bool) -> Option<El> {
    let lost = !s.reached && !s.looking && !s.trouble.is_empty();
    if !s.reached && s.looking {
        return Some(quiet(&s.theme, say("Looking at what people have shared…")));
    }
    if lost {
        return Some(notice_bar(s, "wifiOff", say("The gallery can’t be seen right now"), s.trouble.clone(), Some((say("Try again"), "refresh")), false));
    }
    if s.offline {
        return Some(notice_bar(s, "wifiOff", say("No connection"), say("This is what was there last time. To get something you need internet."), Some((say("Try again"), "refresh")), false));
    }
    if empty && s.reached {
        return Some(notice_bar(s, "share", say("Nobody has shared one yet"), say("Make yours and be the first: open it and choose “Share in the gallery”."), None, false));
    }
    None
}

fn piece_card(s: &App, p: &Piece, card_w: f32, thumb_h: f32) -> El {
    let t = &s.theme;
    let waiting = s.busy == p.busy_tag() && !p.own;
    let scene = if p.kind == "theme" {
        theme_scene(s, &p.meta, t.dark, false, card_w, thumb_h)
    } else if p.kind == "lock" && !p.style.is_null() {
        let pal = active_palette(s.using(), t.dark);
        let back = if t.dark && !p.night.is_empty() {
            p.night.clone()
        } else if !p.day.is_empty() {
            p.day.clone()
        } else if p.own {
            active_wallpaper(s.using(), &s.local, t.dark)
        } else {
            String::new()
        };
        lock_scene(s, &p.style, &back, &pal, t.dark, "", 20.0, card_w, thumb_h)
    } else {
        photo_scene(s, &p.day, &p.night, t.dark, card_w, thumb_h, 20.0)
    };

    let mut thumb = el().size(card_w, thumb_h).radius(20.0).child(scene).child(
        el().absolute(0.0, 0.0)
            .size(card_w, thumb_h)
            .radius(20.0)
            .border(if p.on { 3.0 } else { 1.0 }, if p.on { t.accent } else { t.ink(0.10) }),
    );
    if p.on {
        thumb = thumb.child(
            row().pin(None, Some(10.0), Some(10.0), None)
                .size(26.0, 26.0)
                .radius(13.0)
                .fill(t.accent)
                .center()
                .child(icon("check", 15.0, t.on_accent)),
        );
    }

    let badge_word = if waiting {
        say("Getting it…")
    } else if p.newer {
        say("New version")
    } else if p.code {
        say("Includes code")
    } else if !p.here.is_empty() {
        say("You have it")
    } else {
        String::new()
    };
    let badge_gold = p.code && !p.newer;
    let sub = if p.on {
        say("In use")
    } else if !p.author.is_empty() {
        fill("By %1", &[&p.author])
    } else {
        say("Yours")
    };
    let mut foot = row().w(card_w).h(42.0).gap(8.0).center_y()
        .child(col().grow(1.0).min_w(0.0).gap(1.0)
            .child(text(p.name.clone()).font(font(14.0, 640.0)).color(t.text).truncate())
            .child(quiet(t, sub).truncate()));
    if !badge_word.is_empty() {
        let tint = if badge_gold { Color::srgb_u8(217, 154, 43) } else { t.teal };
        foot = foot.child(
            row().h(24.0).px(10.0).radius(12.0).fill(tint.alpha(if t.dark { 0.22 } else { 0.14 })).center()
                .child(text(badge_word).font(font(11.5, 620.0)).color(t.text)),
        );
    }
    let pk = p.key();
    col().key(format!("card-{}-{}-{}", p.kind, p.id, u8::from(p.own)))
        .role("button")
        .label(p.name.clone())
        .focusable(false)
        .w(card_w)
        .gap(6.0)
        .cursor(Cursor::Pointer)
        .on_press(move |s: &mut App, _: &mut Tx| s.open_piece(pk.clone()))
        .child(thumb)
        .child(foot)
}

fn piece_grid(s: &App, title: String, items: &[&Piece], room: f32, max_rows: usize, more: Option<Page>, add: Option<(&'static str, String, String)>) -> Option<El> {
    if items.is_empty() && add.is_none() {
        return None;
    }
    let t = &s.theme;
    let (_, card_w, thumb_h, _, shown) = blood::themes_grid(room, items.len(), max_rows, add.is_some());
    let mut head = row().w_full().h(32.0).gap(8.0).center_y()
        .child(text(title).role("heading").font(title_font(s, 15.0)).color(t.text).truncate());
    if !items.is_empty() {
        head = head.child(quiet(t, items.len().to_string()));
    }
    head = head.child(el().grow(1.0));
    if let Some(target) = more && items.len() > shown {
        head = head.child(Button::word(say("See all")).size(30.0).go(s, format!("more-{}", target.id()), move |s, _| s.go(target)).focusable(false));
    }

    let mut grid = row().w_full().flex_wrap().gap(GUTTER);
    for p in items.iter().take(shown) {
        grid = grid.child(piece_card(s, p, card_w, thumb_h));
    }
    if let Some((act, label, hint)) = add {
        let plus_box = el()
            .size(card_w, thumb_h)
            .radius(20.0)
            .fill(t.panel.alpha(0.65))
            .border(1.0, t.ink(0.16))
            .center()
            .child(row().size(44.0, 44.0).radius(22.0).fill(t.soft()).center().child(icon("plus", 22.0, t.accent_text)));
        grid = grid.child(
            col().key(format!("add-{act}"))
                .role("button")
                .label(label.clone())
                .focusable(false)
                .w(card_w)
                .gap(6.0)
                .cursor(Cursor::Pointer)
                .on_press(move |s: &mut App, tx: &mut Tx| s.run_action(act, tx))
                .child(plus_box)
                .child(col().w(card_w).h(42.0).gap(1.0).justify_center()
                    .child(text(label).font(font(14.0, 640.0)).color(t.text).truncate())
                    .child(quiet(t, hint).truncate())),
        );
    }
    Some(col().w_full().gap(8.0).child(head).child(grid))
}

pub fn discover_view(s: &App, room: f32) -> El {
    let now_items: Vec<&Piece> = ["theme", "wallpaper", "lock"]
        .into_iter()
        .filter_map(|k| s.all.iter().find(|p| p.kind == k && p.on))
        .collect();
    let given = model::given(&s.all);
    let fresh = model::fresh(&s.all);
    let ths: Vec<&Piece> = fresh.iter().copied().filter(|p| p.kind == "theme").collect();
    let wps: Vec<&Piece> = fresh.iter().copied().filter(|p| p.kind == "wallpaper").collect();
    let lks: Vec<&Piece> = fresh.iter().copied().filter(|p| p.kind == "lock").collect();

    col().w_full().gap(24.0)
        .children(piece_grid(s, say("On your desktop"), &now_items, room, 0, None, None))
        .children(piece_grid(s, say("From your friends"), &given, room, 1, Some(Page::Social), None))
        .children(reach_banner(s, s.published.is_empty()))
        .children(piece_grid(s, say("Themes from people"), &ths, room, 2, Some(Page::Theme), None))
        .children(piece_grid(s, say("Wallpapers from people"), &wps, room, 2, Some(Page::Wallpaper), None))
        .children(piece_grid(s, say("Lock screens from people"), &lks, room, 1, Some(Page::Lock), None))
}

fn saver_section(s: &App, room: f32) -> El {
    let sv = &s.saver;
    let present = b_of(&sv["present"]);
    let on = b_of(&sv["on"]);
    let mut rows = Vec::new();
    let mut tools = Vec::new();
    if !present {
        let hint = if sv.is_null() { String::new() } else { say("The theme you’re using doesn’t bring one") };
        rows.push(row().w_full().min_h(48.0).px(10.0).center_y().child(col().gap(1.0).child(text(say("Screensaver")).font(font(13.5, 580.0)).color(s.theme.text)).children((!hint.is_empty()).then(|| quiet(&s.theme, hint)))));
    } else {
        tools.push(Button { sign: "eye", ..Button::word(say("See the screensaver")) }.size(28.0).go(s, "saver-try", |s, _| s.saver_order(&["try"], None)).focusable(false));
        rows.push(switch(s, "saver-on", &say("Screensaver"), &say("What the theme shows while nobody is there"), on, move |s, _| {
            s.saver_set(json!({ "on": !on }));
        }));
        let choices: Vec<_> = list(&sv["choices"])
            .iter()
            .map(|c| (c["id"].clone(), s_of(&c["name"]).to_owned(), s_of(&c["picture"]).to_owned(), String::new()))
            .collect();
        if !choices.is_empty() {
            let pick = gallery(s, "saver-choices", room - 34.0, 150.0, 0.56, choices, &sv["choice"], |s, v| {
                if let Some(id) = v.as_str() {
                    let owned = id.to_owned();
                    s.saver["choice"] = json!(owned);
                    s.saver_order(&["choose", &owned], None);
                }
            });
            rows.push(row().w_full().px(10.0).py(6.0).opacity(if on { 1.0 } else { 0.4 }).child(pick));
        }
        let wait_now = sv["wait"].as_i64().unwrap_or(120).to_string();
        let wait_opts = [1, 2, 5, 10, 30].into_iter().map(|m| ((m * 60).to_string(), fill("%1 min", &[&m.to_string()]))).collect();
        rows.push(row().w_full().min_h(48.0).px(10.0).justify_between().center_y().gap(8.0).opacity(if on { 1.0 } else { 0.4 })
            .child(text(say("After")).font(font(13.5, 580.0)).color(s.theme.text))
            .child(segments(s, "saver-wait", &wait_now, wait_opts, |s, id| {
                if let Ok(n) = id.parse::<i64>() { s.saver_set(json!({ "wait": n })); }
            })));
        let always = b_of(&sv["always"]);
        rows.push(row().w_full().min_h(48.0).px(10.0).justify_between().center_y().gap(8.0).opacity(if on { 1.0 } else { 0.4 })
            .child(col().gap(1.0).child(text(say("When")).font(font(13.5, 580.0)).color(s.theme.text)).children((!always).then(|| quiet(&s.theme, say("“Keep awake” is in the quick settings")))))
            .child(segments(s, "saver-when", if always { "always" } else { "awake" }, vec![
                ("awake".into(), say("While kept awake")),
                ("always".into(), say("Always")),
            ], |s, id| s.saver_set(json!({ "always": id == "always" })))));
    }
    whole(section_with(s, "saver", &say("While nobody is there"), String::new(), tools, rows))
}

pub fn kind_view(s: &App, page: Page, room: f32) -> El {
    let kind = page.id();
    let (add_act, add_label, add_hint) = match page {
        Page::Theme => ("createTheme", say("Create a theme"), say("Starting from the one you use")),
        Page::Wallpaper => ("createWallpaper", say("Add a wallpaper"), say("One photo, or one for day and one for night")),
        _ => ("createLock", say("Create a lock screen"), say("Choose the clock and the photo")),
    };
    let local_items = model::of(&s.all, kind, true);
    let remote_items = model::of(&s.all, kind, false);
    let mut c = col().w_full().gap(24.0)
        .children(piece_grid(s, say("On this computer"), &local_items, room, 0, None, Some((add_act, add_label, add_hint))));
    if page == Page::Lock {
        c = c.child(saver_section(s, room));
    }
    c.children(piece_grid(s, say("From people"), &remote_items, room, 0, None, None))
        .children(reach_banner(s, remote_items.is_empty()))
}

pub fn search_view(s: &App, room: f32) -> El {
    let found = model::search(&s.all, &s.typed("query"));
    if found.is_empty() {
        return blank(s, "search", say("Nothing matches"), say("Try another word, or the name of who made it."), None);
    }
    let own: Vec<&Piece> = found.iter().copied().filter(|p| p.own).collect();
    let lost: Vec<&Piece> = found.iter().copied().filter(|p| p.friend == "own").collect();
    let fr: Vec<&Piece> = found.iter().copied().filter(|p| !p.friend.is_empty() && p.friend != "own").collect();
    let pub_: Vec<&Piece> = found.iter().copied().filter(|p| !p.own && p.friend.is_empty()).collect();
    col().w_full().gap(24.0)
        .children(piece_grid(s, say("On this computer"), &own, room, 0, None, None))
        .children(piece_grid(s, say("Yours, and not on this computer"), &lost, room, 0, None, None))
        .children(piece_grid(s, say("From your friends"), &fr, room, 0, None, None))
        .children(piece_grid(s, say("From people"), &pub_, room, 0, None, None))
}

pub fn entry_view(s: &App, p: &Piece, room: f32) -> El {
    let t = &s.theme;
    let mine = model::mine_of(&s.all, p);
    let waiting = s.busy == p.busy_tag();
    let two_sides = if p.kind == "theme" { b_of(&p.meta["hasDark"]) } else { !p.night.is_empty() };
    let dark = s.entry_dark;
    let take = !p.own && (mine.is_none() || p.newer);
    let in_use = mine.is_some_and(|m| m.on) && !take;
    let main_enabled = !waiting && !in_use;

    let main_label = if waiting {
        if s.progress > 0 { fill("Getting it… %1 %", &[&s.progress.to_string()]) } else { say("Getting it…") }
    } else if take {
        if p.newer { say("Update") } else if p.friend == "own" { say("Bring it back") } else { say("Get it") }
    } else if in_use {
        say("In use")
    } else {
        say("Use it")
    };
    let main_icon = if waiting { "clock" } else if take { "download" } else { "check" };

    let aside = 380.0f32;
    let split = room >= 440.0 + GUTTER + aside;
    let prev_w = if split { room - aside - GUTTER } else { room };
    let prev_h = (prev_w * 9.0 / 16.0).round();

    let preview = if p.kind == "theme" {
        theme_scene(s, &p.meta, dark, true, prev_w, prev_h)
    } else if p.kind == "lock" && !p.style.is_null() {
        let pal = active_palette(s.using(), dark);
        let back = if dark && !p.night.is_empty() {
            p.night.clone()
        } else if !p.day.is_empty() {
            p.day.clone()
        } else if p.own {
            active_wallpaper(s.using(), &s.local, dark)
        } else {
            String::new()
        };
        lock_scene(s, &p.style, &back, &pal, dark, "Ana", 20.0, prev_w, prev_h) // untranslated
    } else {
        photo_scene(s, &p.day, if dark { &p.night } else { "" }, dark, prev_w, prev_h, 20.0)
    };

    let mut panel_body = col().w_full().gap(16.0)
        .child(col().w_full().gap(4.0)
            .child(text(p.name.clone()).role("heading").font(title_font(s, 24.0)).color(t.text).wrap())
            .children((!p.about.is_empty()).then(|| quiet(t, p.about.clone()).wrap())));

    if two_sides {
        panel_body = panel_body.child(segments(s, "entry-side", if dark { "night" } else { "day" }, vec![
            ("day".into(), say("Day")),
            ("night".into(), say("Night")),
        ], |s, id| s.entry_dark = id == "night"));
    }

    let p_main = p.clone();
    let mine_use = mine.cloned();
    let mut main_btn = Button { name: main_label.clone(), sign: main_icon, word: main_label, size: 42.0, filled: main_enabled, soft: true, on: false, danger: false, faint: false };
    main_btn.filled = main_enabled;
    let mut actions = row().w_full().gap(8.0).center_y().child(if main_enabled {
        main_btn.go(s, "entry-main", move |s, _| if take { s.get_piece(&p_main, None); } else if let Some(m) = &mine_use { s.use_piece(m); }).focusable(false)
    } else {
        main_btn.go(s, "entry-main", |_, _| {}).focusable(false).opacity(0.42).cursor(Cursor::Default)
    });

    if p.own && p.kind == "theme" && p.mine {
        let edit_p = p.clone();
        actions = actions.child(Button { sign: "brush", ..Button::word(say("Edit")) }.size(42.0).go(s, "entry-edit", move |s, _| s.edit_piece(&edit_p)).focusable(false));
    }
    if p.own {
        let more_items = s.more_menu_items(p);
        if !more_items.is_empty() {
            actions = actions.child(Button::sign("more", say("More")).size(42.0).go(s, "entry-more", move |s, _| {
                s.menu = Some(crate::dialogs::MenuPopup { anchor: "entry-more".into(), items: s.more_menu_items(&s.current_piece().unwrap()) });
            }).focusable(false));
        }
    }
    panel_body = panel_body.child(actions);

    if p.own && p.on && b_of(&s.signing["can"]) && (p.kind == "theme" || (p.kind == "lock" && p.id.starts_with("theme:"))) {
        let on = b_of(&s.signing["on"]);
        let sw = switch(s, "entry-signin", &say("Also when signing in"), &say("It asks for an administrator’s password. What is seen there stays the same even if the theme changes"), on, move |s, _| {
            if s.busy.is_empty() { s.set_sign_in(!on); }
        });
        panel_body = panel_body.child(if s.busy.is_empty() { sw } else { sw.opacity(0.45) });
    }

    let mut facts = vec![
        (say("What it is"), kind_label(&p.kind)),
        (say("Made by"), if p.author.is_empty() { say("You") } else { p.author.clone() }),
    ];
    if !p.friend.is_empty() && p.friend != "own" && p.friend_name != p.author {
        facts.push((say("Shared by"), p.friend_name.clone()));
    }
    facts.push((say("Day and night"), say(if two_sides { "Yes, changes on its own" } else { "The same all day" })));
    if !p.own && p.size > 0.0 {
        facts.push((nakar_kit::words::said("Download", "noun"), place::size(p.size)));
    }
    if !p.own {
        let inside = if p.code { say("Includes code") } else if p.kind == "theme" { say("Only colors, images, and fonts") } else { say("Only images") };
        facts.push((say("Inside"), inside));
    }
    let mut fact_col = col().w_full().gap(10.0);
    for (k, v) in facts {
        fact_col = fact_col.child(
            row().w_full().justify_between().gap(12.0)
                .child(quiet(t, k))
                .child(text(v).font(font(13.0, 600.0)).color(t.text).truncate()),
        );
    }
    panel_body = panel_body.child(fact_col);
    let side_card = slab(s).w(if split { aside } else { room }).padding(24.0).child(panel_body);

    let top_duo = if split {
        row().w_full().gap(GUTTER).child(el().size(prev_w, prev_h).child(preview)).child(side_card)
    } else {
        col().w_full().gap(GUTTER).child(el().size(prev_w, prev_h).child(preview)).child(side_card)
    };

    let mut page = col().w_full().gap(24.0).child(top_duo);
    if !p.friend.is_empty() && !p.versions.is_empty() {
        let mut vrows = Vec::new();
        for v in &p.versions {
            let here = p.have == v.version;
            let pv = p.clone();
            let ver = v.version;
            let mut r = row().w_full().min_h(48.0).px(10.0).gap(12.0).center_y()
                .child(col().grow(1.0).min_w(0.0).gap(1.0)
                    .child(text(fill("Version %1", &[&v.version.to_string()])).font(font(13.5, 580.0)).color(t.text))
                    .children((!v.notes.is_empty()).then(|| quiet(t, v.notes.clone()).truncate())))
                .child(quiet(t, if here { say("You have it") } else { format_date(&v.time) }));
            if (!p.here.is_empty() || p.friend == "own") && !here {
                let btn = Button { sign: "download", ..Button::word(say("Get it")) }.size(30.0);
                r = r.child(if !waiting {
                    btn.go(s, format!("ver-{ver}"), move |s, _| s.get_piece(&pv, Some(ver))).focusable(false)
                } else {
                    btn.go(s, format!("ver-{ver}"), |_, _| {}).focusable(false).opacity(0.4).cursor(Cursor::Default)
                });
            }
            vrows.push(r);
        }
        page = page.child(whole(section_with(s, "versions", &say("Versions"), String::new(), vec![], vrows)));
    }

    let more: Vec<&Piece> = s.all.iter().filter(|x| {
        x.kind == p.kind
            && !(x.id == p.id && x.own == p.own)
            && !(!x.own && !x.here.is_empty())
            && !mine.is_some_and(|m| m.id == x.id && m.own == x.own && m.kind == x.kind)
    }).collect();
    page.children(piece_grid(s, say("More like this"), &more, room, 1, None, None))
}

fn friend_about(f: &Value) -> String {
    let user = s_of(&f["user"]);
    let who = if user.is_empty() { String::new() } else { format!("@{user} · ") }; // untranslated
    let msg = match s_of(&f["bond"]) {
        "asks" => say("Wants to be your friend"),
        "waiting" => say("Hasn’t accepted you yet"),
        "gone" => say("No longer shares with you"),
        _ => match f["count"].as_u64().unwrap_or(0) {
            0 => say("Hasn’t shared anything yet"),
            1 => say("Shares one thing"),
            n => fill("Shares %1 things", &[&n.to_string()]),
        },
    };
    format!("{who}{msg}")
}

pub fn social_view(s: &App, room: f32) -> El {
    let t = &s.theme;
    let me = &s.circle["me"];
    if me.is_null() {
        let go = Button::word(say("Sign in with Google or GitHub")).filled().size(36.0).go(s, "social-enter", |s, tx: &mut Tx| s.run_action("enter", tx)).focusable(false);
        return col().w_full().gap(12.0).center().py(40.0)
            .child(blank(
                s,
                "people",
                say("Share with your friends"),
                say("Send them your themes and get theirs. When someone improves one, the others are told. Everything is locked on your computer and only your friends can open it."),
                Some(go),
            ))
            .child(Button::word(say("I have my twelve words")).size(34.0).go(s, "social-restore", |s, tx: &mut Tx| s.run_action("restore", tx)).focusable(false));
    }

    let friends = list(&s.circle["friends"]);
    let lost = b_of(&s.circle["offline"]) || friends.iter().any(|f| s_of(&f["trouble"]) == "offline");
    let mut out = col().w_full().gap(24.0);
    if b_of(&s.circle["away"]) {
        out = out.child(notice_bar(s, "people", say("You’re in on another computer"), say("Only the last one you came in on gets what’s new."), Some((say("Use this one"), "here")), true));
    }
    if !s.sending.is_empty() {
        let msg = if s.progress > 0 {
            fill("%1 % done. Don’t close this window until it finishes.", &[&s.progress.to_string()])
        } else {
            say("If it’s large, it can take a few minutes. Don’t close this window until it finishes.")
        };
        out = out.child(notice_bar(s, "share", fill("Sharing “%1”…", &[&s.sending]), msg, None, false));
    }
    if lost && !s.meeting {
        out = out.child(notice_bar(s, "wifiOff", say("No connection"), say("This is what was there last time. To get something you need internet."), Some((say("Try again"), "refresh")), false));
    }

    let mut frows = Vec::new();
    if friends.is_empty() {
        frows.push(row().w_full().min_h(48.0).px(10.0).center_y().child(col().gap(1.0)
            .child(text(say("Nobody yet")).font(font(13.5, 580.0)).color(t.text))
            .child(quiet(t, say("Add a friend by their username, or with the invitation they sent you.")))));
    } else {
        for f in friends {
            let fid = s_of(&f["id"]).to_owned();
            let f_clone = f.clone();
            let f_menu = f.clone();
            let mut r = row().w_full().min_h(52.0).px(10.0).gap(8.0).center_y()
                .child(col().grow(1.0).min_w(0.0).gap(1.0)
                    .child(text(s_of(&f["name"]).to_owned()).font(font(13.5, 580.0)).color(t.text).truncate())
                    .child(quiet(t, friend_about(f)).truncate()));
            if s_of(&f["bond"]) == "asks" {
                r = r.child(Button::word(say("Accept")).filled().size(32.0).go(s, format!("acc-{fid}"), move |s, _| s.welcome_friend(&f_clone)).focusable(false));
            }
            let mkey = format!("fr-more-{fid}");
            let mkey2 = mkey.clone();
            r = r.child(Button::sign("more", say("More")).size(32.0).go(s, mkey, move |s, _| {
                s.friend = Some(f_menu.clone());
                s.menu = Some(crate::dialogs::MenuPopup { anchor: mkey2.clone(), items: s.friend_menu_items(&f_menu) });
            }).focusable(false));
            frows.push(r);
        }
    }
    let fr_sec = section_with(s, "friends", &say("Friends"), if friends.is_empty() { String::new() } else { friends.len().to_string() }, vec![
        Button { sign: "plus", ..Button::word(say("Add")) }.size(30.0).go(s, "fr-add", |s, tx: &mut Tx| s.run_action("add", tx)).focusable(false),
    ], frows);

    let my_name = s_of(&me["name"]).to_owned();
    let my_user = s_of(&me["user"]);
    let my_hint = if my_user.is_empty() { String::new() } else { format!("@{my_user}") }; // untranslated
    let mut yrows = vec![
        row().w_full().min_h(52.0).px(10.0).gap(8.0).center_y()
            .child(col().grow(1.0).min_w(0.0).gap(1.0)
                .child(text(my_name).font(font(13.5, 580.0)).color(t.text).truncate())
                .children((!my_hint.is_empty()).then(|| quiet(t, my_hint))))
            .child(Button::sign("more", say("More")).size(32.0).go(s, "me-more", |s, _| {
                s.menu = Some(crate::dialogs::MenuPopup {
                    anchor: "me-more".into(),
                    items: vec![
                        crate::dialogs::MenuItem::item(say("Change your name"), "person", "", "rename"),
                        crate::dialogs::MenuItem::item(say("Change your PIN"), "lock", "", "pin"),
                        crate::dialogs::MenuItem::item(say("See your twelve words"), "shield", "", "words"),
                        crate::dialogs::MenuItem::sep(),
                        crate::dialogs::MenuItem::item(say("Sign out on this computer"), "exit", "", "leave"),
                        crate::dialogs::MenuItem::item(say("Delete your account"), "trash", "", "erase"),
                    ],
                });
            }).focusable(false)),
        row().w_full().min_h(52.0).px(10.0).gap(8.0).center_y()
            .child(col().grow(1.0).min_w(0.0).gap(1.0)
                .child(text(say("Invite someone")).font(font(13.5, 580.0)).color(t.text))
                .child(quiet(t, say("They write your username, or you send them an invitation.")).truncate()))
            .child(Button { sign: "copy", ..Button::word(say("Copy invitation")) }.size(32.0).go(s, "me-invite", |s, tx: &mut Tx| s.run_action("invite", tx)).focusable(false)),
    ];
    let space = &s.circle["space"];
    if !space.is_null() {
        let used = space["used"].as_f64().unwrap_or(0.0);
        let total = used + space["left"].as_f64().unwrap_or(0.0);
        yrows.push(row().w_full().min_h(44.0).px(10.0).justify_between().center_y()
            .child(text(say("What you share takes up")).font(font(13.5, 580.0)).color(t.text))
            .child(quiet(t, fill("%1 of %2", &[&place::size(used), &place::size(total)]))));
    }
    let you_sec = section_with(s, "you", &say("You"), String::new(), vec![], yrows);
    out = out.child(pair(room, fr_sec, you_sec));

    for f in friends {
        let fid = s_of(&f["id"]);
        let fname = s_of(&f["name"]);
        let items: Vec<&Piece> = s.all.iter().filter(|p| p.friend == fid).collect();
        out = out.children(piece_grid(s, fill("From %1", &[fname]), &items, room, 0, None, None));
    }
    let lost_items: Vec<&Piece> = s.all.iter().filter(|p| p.friend == "own").collect();
    let shared_items: Vec<&Piece> = s.all.iter().filter(|p| p.own && p.shared).collect();
    out.children(piece_grid(s, say("Yours, and not on this computer"), &lost_items, room, 0, None, None))
        .children(piece_grid(s, say("What you share"), &shared_items, room, 0, None, None))
}

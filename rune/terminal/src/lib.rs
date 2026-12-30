//! Terminal (`nakar terminal [FOLDER] [-- LINE]`): tabs, split panes, search, links, and theme papers.
//! The VT500 emulator, search, link scanning, and split-pane math live in Blood (`blood/nakar/terminal.blood`).
#![deny(unsafe_code)]

mod find;
mod menus;
mod pane;
mod paper;
mod pty;

use nakar_kit::{
    Kit, blood, parts::*, theme, window,
    words::{fill, say},
};
use pane::Pane;
use paper::Paper;
use pty::{Pty, build_launch};
use rune::{
    AppSpec, CloseResponse, Cursor, Cx, El, Key, KeyEvent, Phase, SurfaceFit, TextEdit, Tx, col, el, row, text,
};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    ops::{Deref, DerefMut},
    path::PathBuf,
    time::Instant,
};

#[derive(Clone)]
enum SplitNode {
    Leaf(usize),
    Split { up: bool, list: Vec<SplitNode>, parts: Vec<f64> },
}

impl SplitNode {
    fn keys(&self, out: &mut Vec<usize>) {
        match self {
            SplitNode::Leaf(k) => out.push(*k),
            SplitNode::Split { list, .. } => {
                for n in list { n.keys(out); }
            }
        }
    }
    fn split(&mut self, target: usize, new_key: usize, up: bool) -> bool {
        match self {
            SplitNode::Leaf(k) if *k == target => {
                *self = SplitNode::Split { up, list: vec![SplitNode::Leaf(target), SplitNode::Leaf(new_key)], parts: vec![1.0, 1.0] };
                true
            }
            SplitNode::Leaf(_) => false,
            SplitNode::Split { up: cur_up, list, parts } => {
                if *cur_up == up && let Some(i) = list.iter().position(|n| matches!(n, SplitNode::Leaf(k) if *k == target)) {
                    let half = parts[i] * 0.5;
                    parts[i] = half;
                    list.insert(i + 1, SplitNode::Leaf(new_key));
                    parts.insert(i + 1, half);
                    return true;
                }
                for n in list {
                    if n.split(target, new_key, up) { return true; }
                }
                false
            }
        }
    }
    fn remove(self, target: usize) -> Option<SplitNode> {
        match self {
            SplitNode::Leaf(k) => (k != target).then_some(SplitNode::Leaf(k)),
            SplitNode::Split { up, list, parts } => {
                let mut nl = Vec::new();
                let mut np = Vec::new();
                for (n, p) in list.into_iter().zip(parts) {
                    if let Some(kept) = n.remove(target) {
                        nl.push(kept);
                        np.push(p);
                    }
                }
                match nl.len() {
                    0 => None,
                    1 => nl.pop(),
                    _ => Some(SplitNode::Split { up, list: nl, parts: np }),
                }
            }
        }
    }
    fn flatten(&self, nodes: &mut Vec<i32>, children: &mut Vec<i32>, weights: &mut Vec<f64>, keys: &mut Vec<usize>) -> usize {
        let id = nodes.len() / 4;
        match self {
            SplitNode::Leaf(k) => {
                let slot = keys.len();
                keys.push(*k);
                nodes.extend([0, slot as i32, 0, 0]);
            }
            SplitNode::Split { up, list, parts } => {
                nodes.extend([if *up { 2 } else { 1 }, list.len() as i32, 0, 0]);
                let mut child_ids = Vec::with_capacity(list.len());
                for c in list {
                    child_ids.push(c.flatten(nodes, children, weights, keys) as i32);
                }
                let first = children.len() as i32;
                children.extend(child_ids);
                weights.extend(parts.iter().copied());
                nodes[id * 4 + 2] = first;
            }
        }
        id
    }
    fn set_ratio(&mut self, node_target: usize, child_i: usize, ratio: f64, cursor: &mut usize) {
        let me = *cursor;
        *cursor += 1;
        if let SplitNode::Split { list, parts, .. } = self {
            if me == node_target && child_i > 0 && child_i < parts.len() {
                let both = parts[child_i - 1] + parts[child_i];
                parts[child_i - 1] = both * ratio;
                parts[child_i] = both * (1.0 - ratio);
                return;
            }
            for c in list {
                c.set_ratio(node_target, child_i, ratio, cursor);
            }
        }
    }
}

struct Tab {
    key: usize,
    tree: SplitNode,
}

pub struct Prefs {
    pub size: i32,
    pub paper: String,
    pub cursor: String,
    pub hello: bool,
    pub help: bool,
    pub drawing: bool,
}

impl Default for Prefs {
    fn default() -> Self {
        Prefs { size: 12, paper: "dark".into(), cursor: "line".into(), hello: true, help: true, drawing: true } // untranslated
    }
}

fn prefs_path() -> PathBuf {
    theme::state().join("terminal.json") // untranslated
}

impl Prefs {
    fn load() -> Prefs {
        let v: Value = std::fs::read(prefs_path()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        let d = Prefs::default();
        Prefs {
            size: v["size"].as_i64().map_or(d.size, |n| (n as i32).clamp(8, 28)),
            paper: v["paper"].as_str().filter(|s| matches!(*s, "dark" | "light" | "auto")).unwrap_or(&d.paper).to_owned(), // untranslated
            cursor: v["cursor"].as_str().filter(|s| matches!(*s, "line" | "block" | "underline")).unwrap_or(&d.cursor).to_owned(), // untranslated
            hello: v["hello"].as_bool().unwrap_or(d.hello),
            help: v["help"].as_bool().unwrap_or(d.help),
            drawing: v["drawing"].as_bool().unwrap_or(d.drawing),
        }
    }
    fn save(&self) {
        let v = json!({
            "size": self.size,
            "paper": self.paper,
            "cursor": self.cursor,
            "hello": self.hello,
            "help": self.help,
            "drawing": self.drawing,
        });
        let _ = nakar_kit::state::write(&prefs_path(), &v.to_string());
    }
}

pub struct ConfirmClose {
    pub title: String,
    pub body: String,
    pub keys: Vec<usize>,
    pub quit_after: bool,
}

pub struct App {
    kit: Kit<App>,
    prefs: Prefs,
    tabs: Vec<Tab>,
    pub panes: Vec<Pane>,
    made: usize,
    tab: usize,
    pane: usize,
    last: HashMap<usize, usize>,
    pub cell_w: f32,
    pub cell_h: f32,
    pub find_open: bool,
    pub find_info: blood::TermSearch,
    last_find_query: String,
    pub menu: Option<menus::OpenMenu>,
    confirm: Option<ConfirmClose>,
    home: String,
    done: bool,
    win_focused: bool,
    paper_w: f32,
    paper_h: f32,
}

impl Deref for App {
    type Target = Kit<App>;
    fn deref(&self) -> &Kit<App> { &self.kit }
}
impl DerefMut for App {
    fn deref_mut(&mut self) -> &mut Kit<App> { &mut self.kit }
}

impl App {
    fn new() -> App {
        let prefs = Prefs::load();
        let fsize = prefs.size as f32;
        let home = std::env::var("HOME").unwrap_or_else(|_| "/".into());
        App {
            kit: Kit::default(),
            prefs,
            tabs: Vec::new(),
            panes: Vec::new(),
            made: 0,
            tab: 0,
            pane: 0,
            last: HashMap::new(),
            cell_w: (fsize * 0.6).max(6.0),
            cell_h: (fsize * 1.4).round().max(12.0),
            find_open: false,
            find_info: blood::TermSearch::default(),
            last_find_query: String::new(),
            menu: None,
            confirm: None,
            home,
            done: false,
            win_focused: true,
            paper_w: 968.0,
            paper_h: 572.0,
        }
    }

    fn current_paper(&self) -> Paper {
        Paper::resolve(&self.theme, &self.prefs.paper)
    }

    fn sync_palettes(&self) {
        let p = self.current_paper();
        for pane in &self.panes { p.apply_to(&pane.term); }
    }

    fn tab_index(&self) -> usize {
        self.tabs.iter().position(|t| t.key == self.tab).unwrap_or(0)
    }

    fn seen_keys(&self) -> Vec<usize> {
        let mut out = Vec::new();
        if let Some(t) = self.tabs.iter().find(|t| t.key == self.tab) {
            t.tree.keys(&mut out);
        }
        out
    }

    fn here(&self) -> Option<&Pane> {
        self.panes.iter().find(|p| p.key == self.pane)
    }

    fn here_mut(&mut self) -> Option<&mut Pane> {
        let k = self.pane;
        self.panes.iter_mut().find(|p| p.key == k)
    }

    fn spawn_pane(&mut self, tab_key: usize, folder: &str, order_json: Option<&str>) -> usize {
        self.made += 1;
        let pk = self.made;
        let first = self.panes.is_empty();
        let launch = build_launch(folder, order_json, self.prefs.hello, self.prefs.help, first);
        let init_cmd = launch.initial_command.clone();
        let folder_str = launch.folder.to_string_lossy().into_owned();
        let paper = self.current_paper();
        let rows = 24u32;
        let cols = 80u32;
        let term = blood::Term::new(rows as u64, cols as u64, paper.dark);
        paper.apply_to(&term);

        let pty = if let Some(h) = self.handle.clone() {
            let h_exit = h.clone();
            Pty::spawn(
                launch,
                rows as u16,
                cols as u16,
                (cols as f32 * self.cell_w) as u16,
                (rows as f32 * self.cell_h) as u16,
                move |bytes| {
                    h.update(move |s: &mut App, tx| s.on_pty_bytes(pk, &bytes, tx));
                },
                move || {
                    h_exit.update(move |s: &mut App, tx| s.drop_pane(pk, tx));
                },
            ).ok()
        } else {
            None
        };

        let mut p = Pane {
            key: pk,
            tab: tab_key,
            term,
            pty,
            snap: blood::TermSnap::default(),
            folder: folder_str,
            home: self.home.clone(),
            running: init_cmd.is_some(),
            command: init_cmd.clone().unwrap_or_default(),
            last: init_cmd.unwrap_or_default(),
            code: 0,
            started_at: None,
            news: "",
            cursor_override: None,
            hover_link: None,
            drag_origin: None,
            drag_moved: false,
            wheel_acc: 0.0,
            drop_over: false,
            cols,
            rows,
            px_w: cols as f32 * self.cell_w,
            px_h: rows as f32 * self.cell_h,
            scroll_grab: 0.0,
        };
        p.refresh();
        self.panes.push(p);
        pk
    }

    fn on_pty_bytes(&mut self, pk: usize, bytes: &[u8], tx: &mut Tx) {
        let mut notify: Option<(String, String)> = None;
        let active_pane = self.pane == pk;
        let win_focused = self.win_focused;
        if let Some(p) = self.panes.iter_mut().find(|p| p.key == pk) {
            let events = p.term.feed(bytes);
            for ev in events {
                match ev {
                    blood::TermEvent::Reply(rep) => p.send_bytes(&rep),
                    blood::TermEvent::Cwd(cwd) => p.folder = cwd,
                    blood::TermEvent::CmdStart(cmd) => {
                        p.command = cmd.trim().to_owned();
                        p.running = true;
                        p.started_at = Some(Instant::now());
                        p.news = "";
                    }
                    blood::TermEvent::CmdEnd(code) => {
                        if p.running {
                            p.code = code;
                            p.last = p.command.clone();
                            p.running = false;
                            p.cursor_override = None;
                            let elapsed = p.started_at.take().map_or(0, |t| t.elapsed().as_secs());
                            let looking = active_pane && win_focused;
                            if !looking { p.news = if code != 0 { "bad" } else { "good" }; }
                            if elapsed >= 10 && !win_focused {
                                let title = say(if code != 0 { "It ended with an error" } else { "It finished" });
                                notify = Some((title, p.last.clone()));
                            }
                        }
                    }
                    blood::TermEvent::CursorShape(sh) => {
                        if p.running { p.cursor_override = Some(sh); }
                    }
                    blood::TermEvent::Notify(title, body) => {
                        if !win_focused || !active_pane { notify = Some((title, body)); }
                    }
                    blood::TermEvent::Title(_) | blood::TermEvent::Bell => {}
                }
            }
            p.refresh();
            if active_pane {
                let place = p.label();
                let word = say("Terminal");
                tx.set_title(if place != word { format!("{place} — {word}") } else { word });
            }
        }
        if let Some((title, body)) = notify {
            nakar_kit::state::nakar(&["desktop", "notice", "org.nakar.terminal", &title, &body]);
        }
    }

    fn open_tab(&mut self, folder: &str, order_json: Option<&str>) {
        self.made += 1;
        let tk = self.made;
        let pk = self.spawn_pane(tk, folder, order_json);
        self.tabs.push(Tab { key: tk, tree: SplitNode::Leaf(pk) });
        self.go(tk, Some(pk));
    }

    fn split_pane(&mut self, up: bool) {
        if self.seen_keys().len() >= 6 {
            return self.notice(say("There is no room for more"), true);
        }
        let folder = self.here().map_or_else(|| self.home.clone(), |p| p.folder.clone());
        let (tk, target) = (self.tab, self.pane);
        let pk = self.spawn_pane(tk, &folder, None);
        if let Some(tab) = self.tabs.iter_mut().find(|t| t.key == tk) {
            tab.tree.split(target, pk, up);
        }
        self.go(tk, Some(pk));
    }

    fn go(&mut self, tab_key: usize, pane_key: Option<usize>) {
        self.tab = tab_key;
        let fallback = self.last.get(&tab_key).copied();
        let mut keys = Vec::new();
        if let Some(t) = self.tabs.iter().find(|t| t.key == tab_key) { t.tree.keys(&mut keys); }
        let next = pane_key.filter(|k| keys.contains(k))
            .or_else(|| fallback.filter(|k| keys.contains(k)))
            .or_else(|| keys.first().copied())
            .unwrap_or(0);
        self.pane = next;
        self.last.insert(tab_key, next);
        if self.win_focused && let Some(p) = self.here_mut() { p.news = ""; }
    }

    fn focus_pane(&mut self, pk: usize) {
        if let Some(tk) = self.panes.iter().find(|p| p.key == pk).map(|p| p.tab) {
            self.go(tk, Some(pk));
        }
    }

    fn go_tab(&mut self, idx: usize) {
        if self.tabs.is_empty() { return; }
        let tk = self.tabs[idx % self.tabs.len()].key;
        self.go(tk, None);
    }

    fn step_tab(&mut self, dir: isize) {
        if self.tabs.len() < 2 { return; }
        let i = (self.tab_index() as isize + dir).rem_euclid(self.tabs.len() as isize) as usize;
        self.go_tab(i);
    }

    fn beside(&mut self, dir: isize) {
        let keys = self.seen_keys();
        if keys.len() < 2 { return; }
        let at = keys.iter().position(|k| *k == self.pane).unwrap_or(0) as isize;
        let next = keys[(at + dir).rem_euclid(keys.len() as isize) as usize];
        self.go(self.tab, Some(next));
    }

    fn drop_pane(&mut self, pk: usize, tx: &mut Tx) {
        let Some(pos) = self.panes.iter().position(|p| p.key == pk) else { return };
        let tk = self.panes[pos].tab;
        self.panes.remove(pos);
        let mut rest = Vec::new();
        if let Some(tpos) = self.tabs.iter().position(|t| t.key == tk) {
            let tree = std::mem::replace(&mut self.tabs[tpos].tree, SplitNode::Leaf(0));
            let mut before_keys = Vec::new();
            tree.keys(&mut before_keys);
            let before = before_keys.iter().position(|k| *k == pk).unwrap_or(0);
            if let Some(kept) = tree.remove(pk) {
                kept.keys(&mut rest);
                self.tabs[tpos].tree = kept;
                if tk == self.tab && self.pane == pk {
                    let target = rest[before.saturating_sub(1).min(rest.len() - 1)];
                    self.go(tk, Some(target));
                } else if self.last.get(&tk) == Some(&pk) {
                    self.last.insert(tk, rest[0]);
                }
                return;
            }
            if self.tabs.len() == 1 {
                self.tabs.clear();
                self.done = true;
                tx.quit();
                return;
            }
            self.tabs.remove(tpos);
            self.last.remove(&tk);
            if tk == self.tab {
                let next_i = tpos.min(self.tabs.len() - 1);
                self.go_tab(next_i);
            }
        }
    }

    fn busy_of(&self, keys: &[usize]) -> Vec<(usize, String)> {
        keys.iter().filter_map(|k| {
            let p = self.panes.iter().find(|p| p.key == *k)?;
            if p.running {
                Some((*k, p.command.clone()))
            } else {
                p.pty.as_ref().and_then(Pty::foreground_command).map(|cmd| (*k, cmd))
            }
        }).collect()
    }

    fn warn_or_close(&mut self, keys: Vec<usize>, quit_after: bool, tx: &mut Tx) {
        let busy = self.busy_of(&keys);
        if busy.is_empty() {
            if quit_after {
                self.done = true;
                tx.quit();
            } else {
                for k in keys { self.drop_pane(k, tx); }
            }
            return;
        }
        let title = if busy.len() == 1 {
            say("Something is still running")
        } else {
            fill("%1 things are still running", &[&busy.len().to_string()])
        };
        let names = busy.iter().map(|(_, c)| c.as_str()).collect::<Vec<_>>().join("”, “");
        let body = fill("“%1” would stop halfway.", &[&names]);
        self.confirm = Some(ConfirmClose { title, body, keys, quit_after });
    }

    fn shut_pane(&mut self, pk: usize, tx: &mut Tx) {
        self.warn_or_close(vec![pk], false, tx);
    }

    fn shut_tab(&mut self, idx: usize, tx: &mut Tx) {
        if let Some(tab) = self.tabs.get(idx) {
            let mut keys = Vec::new();
            tab.tree.keys(&mut keys);
            self.warn_or_close(keys, false, tx);
        }
    }

    fn request_quit(&mut self, tx: &mut Tx) -> bool {
        if self.done { return true; }
        let keys: Vec<usize> = self.panes.iter().map(|p| p.key).collect();
        let busy = self.busy_of(&keys);
        if busy.is_empty() {
            self.done = true;
            return true;
        }
        self.warn_or_close(keys, true, tx);
        false
    }

    fn refit_panes(&mut self) {
        let (cw, ch) = (self.cell_w.max(1.0), self.cell_h.max(1.0));
        for p in &mut self.panes {
            let cols = ((p.px_w - 2.0 * pane::PAD_X).max(40.0) / cw).floor() as u32;
            let rows = ((p.px_h - 2.0 * pane::PAD_Y).max(20.0) / ch).floor() as u32;
            p.ensure_size(rows, cols, p.px_w, p.px_h);
        }
    }

    fn zoom(&mut self, delta: i32) {
        self.prefs.size = if delta == 0 { 12 } else { (self.prefs.size + delta).clamp(8, 28) };
        self.cell_h = (self.prefs.size as f32 * 1.4).round().max(12.0);
        self.prefs.save();
        self.refit_panes();
    }

    fn open_find(&mut self, tx: &mut Tx) {
        self.find_open = true;
        self.menu = None;
        let e = self.kit.typed.entry("find").or_insert_with(|| TextEdit::new(""));
        e.focused = true;
        (e.anchor, e.focus) = (0, e.text.len());
        let q = e.text.clone();
        tx.focus("find", true);
        if !q.is_empty() { self.run_find(&q, 0); }
    }

    fn close_find(&mut self, tx: &mut Tx) {
        self.find_open = false;
        self.find_info = blood::TermSearch::default();
        if let Some(e) = self.kit.typed.get_mut("find") { e.focused = false; }
        tx.blur();
        if let Some(p) = self.here_mut() {
            p.term.search("", 0);
            p.term.select(0, 0, 0, 0, 0);
            p.refresh();
        }
    }

    fn run_find(&mut self, query: &str, dir: i8) {
        self.last_find_query = query.to_owned();
        let found = self.here_mut().map(|p| {
            let res = p.term.search(query, dir);
            p.refresh();
            res
        });
        if let Some(res) = found { self.find_info = res; }
    }

    fn step_find(&mut self, dir: i8) {
        let q = self.typed("find").to_owned();
        if !q.is_empty() { self.run_find(&q, dir); }
    }

    fn copy_selected(&mut self, tx: &mut Tx) {
        if let Some(p) = self.here_mut() && p.marked() {
            let txt = p.term.selected_text();
            if !txt.is_empty() { tx.copy(&txt); }
            p.term.select(0, 0, 0, 0, 0);
            p.refresh();
        }
    }

    fn paste_into(&mut self, pk: usize, text: &str) {
        if text.is_empty() { return; }
        if let Some(p) = self.panes.iter_mut().find(|p| p.key == pk) {
            let bytes = p.term.encode_paste(text);
            p.send_bytes(&bytes);
            if p.snap.viewport_offset > 0 {
                p.term.scroll(2, 0);
                p.refresh();
            }
        }
    }

    fn follow_link(&self, is_url: bool, target: &str) {
        let is_dir = !is_url && std::path::Path::new(target).is_dir();
        if is_dir {
            nakar_kit::state::nakar(&["app", "files", target]); // untranslated
        } else {
            nakar_kit::state::nakar(&["run", "xdg-open", target]); // untranslated
        }
    }

    fn another_window(&self) {
        let folder = self.here().map_or_else(|| self.home.clone(), |p| p.folder.clone());
        nakar_kit::state::nakar(&["terminal", &folder]); // untranslated
    }

    fn run_menu_action(&mut self, act: &str, tx: &mut Tx) {
        let link = self.menu.as_ref().and_then(|m| match &m.kind {
            menus::MenuKind::Context { link, .. } => link.clone(),
            menus::MenuKind::Options => None,
        });
        self.menu = None;
        let (what, val) = act.split_once(':').unwrap_or((act, ""));
        match what {
            "follow" => if let Some((is_url, target)) = link { self.follow_link(is_url, &target); },
            "show" => if let Some((_, target)) = link { nakar_kit::state::nakar(&["show", &target]); }, // untranslated
            "copyLink" => if let Some((_, target)) = link { tx.copy(&target); },
            "size" => self.zoom(val.parse().unwrap_or(0)),
            "paper" => { self.prefs.paper = val.to_owned(); self.prefs.save(); self.sync_palettes(); }
            "cursor" => { self.prefs.cursor = val.to_owned(); self.prefs.save(); }
            "toggle" => {
                match val {
                    "help" => { self.prefs.help = !self.prefs.help; self.notice(say("The next tabs will open like this"), false); }
                    "hello" => self.prefs.hello = !self.prefs.hello,
                    "drawing" => self.prefs.drawing = !self.prefs.drawing,
                    _ => {}
                }
                self.prefs.save();
            }
            "split" => self.split_pane(val == "down"),
            "search" => self.open_find(tx),
            "tab" => { let f = self.here().map_or_else(|| self.home.clone(), |p| p.folder.clone()); self.open_tab(&f, None); }
            "window" => self.another_window(),
            "close" => { let pk = self.pane; self.shut_pane(pk, tx); }
            "folder" => if let Some(p) = self.here() { self.follow_link(false, &p.folder.clone()); },
            "copy" => self.copy_selected(tx),
            "paste" => {
                let pk = self.pane;
                tx.read_clipboard(move |s: &mut App, content, _| s.paste_into(pk, content.text()));
            }
            "all" => if let Some(p) = self.here_mut() { p.term.select(4, 0, 0, 0, 0); p.refresh(); },
            "clear" => if let Some(p) = self.here_mut() { p.term.clear(); p.send_bytes(b"\x0c"); p.refresh(); },
            _ => {}
        }
    }

    fn set_divider(&mut self, node_idx: usize, child_i: usize, ratio: f64) {
        if let Some(tab) = self.tabs.iter_mut().find(|t| t.key == self.tab) {
            let mut cur = 0;
            tab.tree.set_ratio(node_idx, child_i, ratio, &mut cur);
        }
    }
}

fn confirm_dialog(s: &App) -> Option<El> {
    let c = s.confirm.as_ref()?;
    let t = &s.theme;
    Some(dialog(
        s, "confirm-close", c.title.clone(), 420.0,
        |s: &mut App| s.confirm = None,
        col().w_full().gap(16.0)
            .child(col().w_full().gap(4.0)
                .child(text(c.title.clone()).role("heading").font(title_font(s, 18.0)).color(t.text))
                .child(text(c.body.clone()).font(font(13.0, 500.0)).color(t.muted).wrap()))
            .child(row().w_full().gap(8.0).justify_end()
                .child(Button::word(say("Cancel")).plain().size(36.0).go(s, "confirm-no", |s, _| s.confirm = None))
                .child(Button::word(say("Close anyway")).filled().danger().size(36.0).go(s, "confirm-yes", |s, tx| {
                    if let Some(c) = s.confirm.take() {
                        if c.quit_after {
                            s.done = true;
                            tx.quit();
                        } else {
                            for k in c.keys { s.drop_pane(k, tx); }
                        }
                    }
                }))),
    ))
}

fn tab_strip(s: &App, max_w: f32) -> El {
    let t = &s.theme;
    let n = s.tabs.len();
    let add_w = 34.0;
    let each_w = ((max_w - add_w - 6.0 - (n as f32 * 2.0)) / n.max(1) as f32).clamp(64.0, 190.0);
    let mut r = row().key("tabs").role("tablist").h(44.0).px(4.0).gap(2.0).center_y().radius(22.0)
        .fill(t.glass()).border(1.0, t.ink(0.07));
    for (i, tab) in s.tabs.iter().enumerate() {
        let on = tab.key == s.tab;
        let mut keys = Vec::new();
        tab.tree.keys(&mut keys);
        let active_k = s.last.get(&tab.key).copied().filter(|k| keys.contains(k)).or_else(|| keys.first().copied()).unwrap_or(0);
        let p = s.panes.iter().find(|p| p.key == active_k);
        let busy = keys.iter().any(|k| s.panes.iter().any(|p| p.key == *k && p.running));
        let news = keys.iter().filter_map(|k| s.panes.iter().find(|p| p.key == *k && !p.news.is_empty()).map(|p| p.news)).next().unwrap_or("");
        let label = p.map_or_else(|| say("Terminal"), Pane::label);
        let sign = if busy { "play" } else { "terminal" };
        let tk = tab.key;
        let mut item = row().key(format!("tab-{tk}")).role("tab").label(label.clone()).a11y_selected(on).focusable(false)
            .w(each_w).h(36.0).pl(10.0).pr(4.0).gap(6.0).center_y().radius(18.0)
            .fill(if on { if t.dark { t.ink(0.18) } else { t.panel } } else { t.ink(0.0) })
            .hover(t.ink(0.07)).cursor(Cursor::Pointer)
            .on_press(move |s: &mut App| s.go(tk, None))
            .on_middle_press(move |s: &mut App, tx: &mut Tx| s.shut_tab(i, tx))
            .child(icon(sign, 14.0, if on { t.accent_text } else { t.muted }));
        if !news.is_empty() {
            item = item.child(el().size(6.0, 6.0).radius(3.0).fill(if news == "bad" { t.danger } else { t.teal }).shrink_by(0.0));
        }
        item = item.child(text(label).font(font(12.5, if on { 640.0 } else { 520.0 })).color(if on { t.text } else { t.muted }).truncate().grow(1.0).min_w(0.0).a11y_hidden())
            .child(Button::sign("close", say("Close")).size(24.0).faint().go(s, format!("tab-close-{tk}"), move |s, tx| s.shut_tab(i, tx)).focusable(false));
        r = r.child(item);
    }
    r.child(Button::sign("plus", say("New tab")).size(32.0).go(s, "tab-add", |s, _| {
        let f = s.here().map_or_else(|| s.home.clone(), |p| p.folder.clone());
        s.open_tab(&f, None);
    }).focusable(false))
}

fn view(s: &App, cx: &mut Cx<App>) -> El {
    let (w, h) = cx.window_size();
    // Clicking buttons/tabs never steals keyboard focus away from the terminal shell
    cx.keyboard_focus_only();
    let focused = cx.window_focused();
    let rim = if w < 620.0 { 10.0 } else { RIM };
    let under = 44.0 + 2.0 * rim;
    let room = (w - 2.0 * rim).max(80.0);
    let tall = (h - under - rim).max(60.0);
    let paper = s.current_paper();

    // Update live search immediately when user types into the find box
    let current_q = s.typed("find");
    if s.find_open && current_q != s.last_find_query {
        let q = current_q.to_owned();
        if let Some(hand) = s.handle.clone() {
            hand.update(move |s: &mut App, _| s.run_find(&q, 0));
        }
    }
    // Keep window focus state synced for notifications and cursor rendering
    if focused != s.win_focused && let Some(hand) = s.handle.clone() {
        hand.update(move |s: &mut App, _| {
            s.win_focused = focused;
            if focused && let Some(p) = s.here_mut() { p.news = ""; }
        });
    }

    // ---- Top bar (single margin `rim`, fixed button columns) ----
    let t = &s.theme;
    let max_tabs_w = (room - if w >= 760.0 { 300.0 } else if w >= 480.0 { 220.0 } else { 150.0 }).max(120.0);
    let mut top = row().key("top").absolute(rim, 0.0).w(room).h(under).gap(6.0).center_y().window_drag();
    if w >= 480.0 || s.tabs.len() < 2 {
        top = top.child(
            row().h(36.0).gap(8.0).pr(6.0).center_y().shrink_by(0.0)
                .child(icon("terminal", 21.0, t.accent_text))
                .children((w >= 760.0).then(|| text(say("Terminal")).key("title").role("heading").font(title_font(s, 18.0)).color(t.text))),
        );
    }
    if s.tabs.len() > 1 {
        top = top.child(tab_strip(s, max_tabs_w)).child(el().grow(1.0));
    } else {
        let place = s.here().map(Pane::place).unwrap_or_default();
        top = top.child(text(place).font(font(13.0, 560.0)).color(t.muted).elide_head().truncate().min_w(0.0).grow(1.0));
    }
    let mut tools = row().gap(2.0).center_y().shrink_by(0.0);
    if s.tabs.len() < 2 {
        tools = tools.child(Button::sign("plus", say("New tab")).go(s, "btn-new-tab", |s, _| {
            let f = s.here().map_or_else(|| s.home.clone(), |p| p.folder.clone());
            s.open_tab(&f, None);
        }).focusable(false));
    }
    if w >= 480.0 {
        tools = tools.child(Button::sign("search", say("Search")).on(s.find_open).go(s, "btn-search", |s, tx| {
            if s.find_open { s.close_find(tx); } else { s.open_find(tx); }
        }).focusable(false));
    }
    tools = tools.child(Button::sign("more", say("Options")).on(s.menu.is_some()).go(s, "btn-more", |s, _| {
        if s.menu.is_some() {
            s.menu = None;
        } else {
            let items = menus::options_items(s);
            let active = menus::first_enabled(&items);
            s.menu = Some(menus::OpenMenu { kind: menus::MenuKind::Options, items, active });
        }
    }).focusable(false));
    let win_btns = row().key("window-buttons").h(44.0).px(4.0).center_y().radius(22.0).fill(t.glass()).shadow(3.0, 14.0, rune::Color::BLACK.alpha(0.08))
        .child(Button::sign("min", say("Minimize")).go(s, "min", |_, tx| tx.minimize()).focusable(false))
        .children((w >= 340.0).then(|| Button::sign(if cx.is_maximized() { "unmax" } else { "max" }, say("Maximize")).go(s, "max", |_, tx| tx.toggle_maximized()).focusable(false)))
        .child(Button::sign("close", say("Close")).go(s, "close", |s, tx| { if s.request_quit(tx) { tx.quit(); } }).focusable(false));
    top = top.child(tools).child(win_btns);

    // ---- Paper canvas & panes ----
    let border_col = if paper.dark { rune::Color::WHITE.alpha(0.07) } else { paper.text.alpha(0.10) };
    let mut paper_el = el().key("paper").absolute(rim, under).size(room, tall)
        .radius(20.0).clip_rounded(20.0).fill(paper.background).border(1.0, border_col)
        .shadow(6.0, 24.0, rune::Color::BLACK.alpha(if t.dark { 0.45 } else { 0.16 }))
        .on_layout(|s: &mut App, r| { s.paper_w = r[2]; s.paper_h = r[3]; });

    if !paper.image.is_empty() {
        if let Some(px) = s.pictures.file(&paper.image, room, tall) {
            paper_el = paper_el.child(el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).opacity(paper.image_strength).pixels_fit(&px, SurfaceFit::Fill));
        }
    } else if s.prefs.drawing {
        let svg = paper::rings_svg(paper.dark);
        if let Some(px) = s.pictures.svg(&svg, 640.0) {
            let rw = room.min(900.0);
            let rh = tall.min(640.0);
            paper_el = paper_el.child(el().pin(None, None, Some(0.0), Some(0.0)).size(rw, rh).pixels_fit(&px, SurfaceFit::Fill));
        }
    }

    // Hidden monospace width probe (10 M's, ligatures disabled)
    let probe_size = s.prefs.size as f32;
    paper_el = paper_el.child(
        el().absolute(-9999.0, -9999.0).a11y_hidden().opacity(0.0)
            .child(text("MMMMMMMMMM").font(pane::mono_style(probe_size, 400.0, s.cell_h, false))) // untranslated
            .on_layout(|s: &mut App, r| {
                let cw = (r[2] / 10.0).max(4.0);
                if (cw - s.cell_w).abs() > 0.05 {
                    s.cell_w = cw;
                    s.refit_panes();
                }
            }),
    );

    if let Some(tab) = s.tabs.iter().find(|t| t.key == s.tab) {
        let (mut nodes, mut children, mut weights, mut keys) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        let root = tab.tree.flatten(&mut nodes, &mut children, &mut weights, &mut keys);
        let (rects, divs) = blood::pane_layout(&nodes, &children, &weights, root, keys.len());
        let many = keys.len() > 1;
        for (i, pk) in keys.iter().enumerate() {
            if let Some(p) = s.panes.iter().find(|p| p.key == *pk) {
                let [rx, ry, rw, rh] = rects[i];
                let x = (rx * room as f64).round() as f32;
                let y = (ry * tall as f64).round() as f32;
                let pw = ((rx + rw) * room as f64).round() as f32 - x;
                let ph = ((ry + rh) * tall as f64).round() as f32 - y;
                paper_el = paper_el.child(pane::view(s, p, &paper, *pk == s.pane, focused, many, [x, y, pw, ph]));
            }
        }
        // Draggable dividers between panes
        for (di, d) in divs.iter().enumerate() {
            let (node_idx, child_i, up, from, to) = (d.node, d.child_i, d.up, d.from, d.to);
            let dx = (d.x * room as f64).round() as f32 + if up { 16.0 } else { -6.0 };
            let dy = (d.y * tall as f64).round() as f32 + if up { -6.0 } else { 16.0 };
            let dw = if up { (d.long * room as f64).round() as f32 - 32.0 } else { 12.0 };
            let dh = if up { 12.0 } else { (d.long * tall as f64).round() as f32 - 32.0 };
            paper_el = paper_el.child(
                el().key(format!("div-{di}")).absolute(dx, dy).size(dw.max(12.0), dh.max(12.0))
                    .fill(paper.text.alpha(0.0))
                    .cursor(if up { Cursor::ResizeNs } else { Cursor::ResizeEw })
                    .on_double_press(move |s: &mut App| s.set_divider(node_idx, child_i, 0.5))
                    .on_drag(move |s: &mut App, dr, _| {
                        if dr.phase == Phase::Move || (dr.phase == Phase::Up && !dr.escaped) {
                            let [wx, wy] = dr.window;
                            let pos = if up { ((wy - under) / s.paper_h.max(1.0)) as f64 } else { ((wx - rim) / s.paper_w.max(1.0)) as f64 };
                            let ratio = blood::pane_clamp(pos, from, to);
                            s.set_divider(node_idx, child_i, ratio);
                        }
                    })
                    .child(el().absolute(if up { 0.0 } else { 5.0 }, if up { 5.0 } else { 0.0 }).size(if up { dw.max(12.0) } else { 2.0 }, if up { 2.0 } else { dh.max(12.0) }).radius(1.0).fill(paper.text.alpha(0.16)).hover(paper.text.alpha(0.45))),
            );
        }
    }

    window::edges(
        window::ground(s)
            .child(paper_el)
            .child(top)
            .children(find::view(s, w, rim))
            .children(menus::view(s, w, h))
            .children(confirm_dialog(s))
            .children(window::toast(s, rim)),
    )
}

fn keys(s: &mut App, e: &KeyEvent, tx: &mut Tx) -> bool {
    // 1. Confirm-close dialog takes Enter/Escape
    if s.confirm.is_some() {
        return match &e.key {
            Key::Escape => { s.confirm = None; true }
            Key::Enter => {
                if let Some(c) = s.confirm.take() {
                    if c.quit_after { s.done = true; tx.quit(); } else { for k in c.keys { s.drop_pane(k, tx); } }
                }
                true
            }
            _ => true,
        };
    }
    // 2. Open menu takes arrows/Enter/Escape
    if s.menu.is_some() {
        return match &e.key {
            Key::Escape => { s.menu = None; true }
            Key::Up => { if let Some(m) = &mut s.menu { menus::step(m, -1); } true }
            Key::Down => { if let Some(m) = &mut s.menu { menus::step(m, 1); } true }
            Key::Enter => {
                let act = s.menu.as_ref().and_then(|m| m.items.get(m.active)).filter(|i| !i.sep && i.enabled).map(|i| i.act.clone());
                if let Some(act) = act { s.run_menu_action(&act, tx); }
                true
            }
            _ => true,
        };
    }
    // 3. When typing into the search overlay, let its text field handle input
    if tx.text_focused() && s.find_open {
        return false;
    }

    let ctrl = e.mods.ctrl || e.mods.cmd;
    let shift = e.mods.shift;
    let alt = e.mods.alt;

    // 4. App shortcuts (matching apps/terminal/shell.qml)
    match &e.key {
        Key::Function(11) => { tx.toggle_full_screen(); return true; }
        Key::Command('t') if shift => { let f = s.here().map_or_else(|| s.home.clone(), |p| p.folder.clone()); s.open_tab(&f, None); return true; }
        Key::Command('n') if shift => { s.another_window(); return true; }
        Key::Command('w') if shift => { let pk = s.pane; s.shut_pane(pk, tx); return true; }
        Key::Command('q') if shift => { if s.request_quit(tx) { tx.quit(); } return true; }
        Key::Command('d') if shift => { s.split_pane(false); return true; }
        Key::Command('e') if shift => { s.split_pane(true); return true; }
        Key::Command('f') if shift => { s.open_find(tx); return true; }
        Key::Command('a') if shift => { if let Some(p) = s.here_mut() { p.term.select(4, 0, 0, 0, 0); p.refresh(); } return true; }
        Key::Command('k') if shift => { if let Some(p) = s.here_mut() { p.term.clear(); p.send_bytes(b"\x0c"); p.refresh(); } return true; }
        Key::Command('c') if shift => { s.copy_selected(tx); return true; }
        Key::Command('c') if !shift && s.here().is_some_and(Pane::marked) => { s.copy_selected(tx); return true; }
        Key::Command('v') if shift => { let pk = s.pane; tx.read_clipboard(move |s: &mut App, c, _| s.paste_into(pk, c.text())); return true; }
        Key::Insert if shift => { let pk = s.pane; tx.read_clipboard(move |s: &mut App, c, _| s.paste_into(pk, c.text())); return true; }
        Key::Command('v') if !shift && !s.here().is_some_and(|p| p.running) => { let pk = s.pane; tx.read_clipboard(move |s: &mut App, c, _| s.paste_into(pk, c.text())); return true; }
        Key::Command('+' | '=') => { s.zoom(1); return true; }
        Key::Command('-') => { s.zoom(-1); return true; }
        Key::Command('0') => { s.zoom(0); return true; }
        Key::Tab | Key::PageDown if ctrl && !shift && s.tabs.len() > 1 => { s.step_tab(1); return true; }
        Key::Tab | Key::PageUp if ctrl && s.tabs.len() > 1 => { s.step_tab(-1); return true; }
        Key::Right | Key::Down if ctrl && shift && s.seen_keys().len() > 1 => { s.beside(1); return true; }
        Key::Left | Key::Up if ctrl && shift && s.seen_keys().len() > 1 => { s.beside(-1); return true; }
        Key::Text(t) if alt && !ctrl && s.tabs.len() > 1 && t.len() == 1 && matches!(t.as_bytes()[0], b'1'..=b'9') => {
            let idx = (t.as_bytes()[0] - b'1') as usize;
            if idx < s.tabs.len() { s.go_tab(idx); return true; }
        }
        _ => {}
    }

    // 5. Forward everything else into the active pane's PTY via Blood `vt.encode_key`
    let mods = u8::from(shift) | (u8::from(alt) << 1) | (u8::from(ctrl) << 2) | (u8::from(e.mods.logo) << 3);
    let encoded: Option<Vec<u8>> = if let Some(p) = s.here() {
        let enc = |kind: u8, code: u32, m: u8| p.term.encode_key(kind, code, m);
        match &e.key {
            Key::Enter => Some(enc(1, 0, mods)),
            Key::Tab => Some(enc(2, 0, mods)),
            Key::Backspace => Some(enc(3, 0, mods)),
            Key::Escape => Some(enc(4, 0, mods)),
            Key::Insert => Some(enc(5, 0, mods)),
            Key::Delete => Some(enc(6, 0, mods)),
            Key::Left => Some(enc(7, 0, mods)),
            Key::Right => Some(enc(8, 0, mods)),
            Key::Up => Some(enc(9, 0, mods)),
            Key::Down => Some(enc(10, 0, mods)),
            Key::Home => Some(enc(11, 0, mods)),
            Key::End => Some(enc(12, 0, mods)),
            Key::PageUp => Some(enc(13, 0, mods)),
            Key::PageDown => Some(enc(14, 0, mods)),
            Key::Function(n) => Some(enc(15, *n as u32, mods)),
            Key::Command(ch) => Some(enc(0, *ch as u32, mods | 4)),
            Key::Text(txt) => {
                if ctrl || alt {
                    txt.chars().next().map(|ch| enc(0, ch as u32, mods))
                } else {
                    Some(txt.as_bytes().to_vec())
                }
            }
            _ => None,
        }
    } else {
        None
    };

    if let Some(bytes) = encoded && !bytes.is_empty() {
        if let Some(p) = s.here_mut() {
            if p.snap.viewport_offset > 0 {
                p.term.scroll(2, 0);
                p.refresh();
            }
            p.send_bytes(&bytes);
        }
        return true;
    }
    false
}

pub fn main() {
    let first = theme::Theme::read();
    let mono_bytes = pane::load_mono_fonts();
    let mut fonts: Vec<&'static [u8]> = first.fonts().to_vec();
    fonts.extend(mono_bytes);
    let fonts_static: &'static [&'static [u8]] = Box::leak(fonts.into_boxed_slice());

    let spec = AppSpec::<App> {
        fonts: fonts_static,
        // untranslated
        families: (first.family(), "JetBrains Mono, Symbols Nerd Font Mono, DejaVu Sans Mono, monospace"),
        min_size: Some((300.0, 200.0)),
        on_key: Some(keys),
        ..AppSpec::new(say("Terminal"), (1000.0, 660.0), App::new, view)
    };
    rune::set_app_id("org.nakar.terminal"); // untranslated
    let app = rune::App::new(spec)
        .window_options(rune::WindowOptions::default().borderless(true))
        .on_close_request(|s, tx| if s.request_quit(tx) { CloseResponse::Close } else { CloseResponse::Defer });
    let handle = app.handle();
    app.init(move || {
        let mut s = App::new();
        s.handle = Some(handle.clone());
        let wake = handle.clone();
        s.pictures = nakar_kit::pictures::Pictures::new(move || wake.update(|_, _| {}));
        window::watch(handle.clone(), theme::state(), &["theme", "mode-now"], |s: &mut App, tx| {
            s.dress(tx);
            tx.set_font_families(s.theme.family(), "JetBrains Mono, Symbols Nerd Font Mono, DejaVu Sans Mono, monospace"); // untranslated
            s.sync_palettes();
        });
        let folder = std::env::args().nth(1).or_else(|| std::env::var("NAKAR_FILE").ok()).unwrap_or_default();
        let order = std::env::var("NAKAR_ORDER").ok();
        s.open_tab(&folder, order.as_deref());
        s
    }).run();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_tree_and_remove() {
        let mut root = SplitNode::Leaf(1);
        assert!(root.split(1, 2, false));
        assert!(root.split(2, 3, true));
        let mut ks = Vec::new();
        root.keys(&mut ks);
        assert_eq!(ks, vec![1, 2, 3]);
        let (mut nodes, mut children, mut weights, mut leaf_keys) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        let rid = root.flatten(&mut nodes, &mut children, &mut weights, &mut leaf_keys);
        let (rects, divs) = blood::pane_layout(&nodes, &children, &weights, rid, leaf_keys.len());
        assert_eq!(divs.len(), 2);
        assert!((rects[0][2] - 0.5).abs() < 1e-6);
        assert!((rects[2][1] - 0.5).abs() < 1e-6);
        let left = root.remove(2).expect("remains");
        let mut ks2 = Vec::new();
        left.keys(&mut ks2);
        assert_eq!(ks2, vec![1, 3]);
    }
}

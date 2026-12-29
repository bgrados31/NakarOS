//! Data model for Themes: unified Piece list, Circle state, search via Blood, and formatting helpers.
use chrono::{DateTime, Local, Locale};
use nakar_kit::{blood, words::say};
use rune::{Color, hex};
use serde_json::{Value, json};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Discover,
    Theme,
    Wallpaper,
    Lock,
    Social,
}

impl Page {
    pub const ALL: [Page; 5] = [Page::Discover, Page::Theme, Page::Wallpaper, Page::Lock, Page::Social];

    pub fn id(self) -> &'static str {
        match self {
            Page::Discover => "discover",
            Page::Theme => "theme",
            Page::Wallpaper => "wallpaper",
            Page::Lock => "lock",
            Page::Social => "social",
        }
    }

    pub fn from_id(s: &str) -> Option<Page> {
        match s {
            "discover" => Some(Page::Discover),
            "theme" => Some(Page::Theme),
            "wallpaper" => Some(Page::Wallpaper),
            "lock" => Some(Page::Lock),
            "social" => Some(Page::Social),
            _ => None,
        }
    }

    pub fn step(self, by: usize) -> Page {
        let idx = Self::ALL.iter().position(|p| *p == self).unwrap_or(0);
        Self::ALL[(idx + by) % Self::ALL.len()]
    }

    pub fn tab_meta(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Page::Discover => ("discover", "star", "Discover"),
            Page::Theme => ("theme", "palette", "Themes"),
            Page::Wallpaper => ("wallpaper", "image", "Wallpapers"),
            Page::Lock => ("lock", "lock", "Lock screen"),
            Page::Social => ("social", "people", "Social"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PieceKey {
    pub kind: String,
    pub id: String,
    pub own: bool,
}

#[derive(Clone, Debug)]
pub struct VersionInfo {
    pub version: u64,
    pub notes: String,
    pub time: Value,
    pub code: bool,
}

#[derive(Clone, Debug)]
pub struct Piece {
    pub kind: String,
    pub id: String,
    pub own: bool,
    pub mine: bool,
    pub friend: String,
    pub friend_name: String,
    pub name: String,
    pub author: String,
    pub about: String,
    pub on: bool,
    pub shared: bool,
    pub meta: Value,
    pub path: String,
    pub gallery: String,
    pub day: String,
    pub night: String,
    pub put: String,
    pub style: Value,
    pub code: bool,
    pub size: f64,
    pub here: String,
    pub newer: bool,
    pub have: u64,
    pub have_code: bool,
    pub versions: Vec<VersionInfo>,
}

impl Piece {
    pub fn key(&self) -> PieceKey {
        PieceKey { kind: self.kind.clone(), id: self.id.clone(), own: self.own }
    }

    pub fn busy_tag(&self) -> String {
        format!("{}:{}", self.kind, self.id)
    }
}

pub fn list(v: &Value) -> &[Value] {
    v.as_array().map_or(&[], Vec::as_slice)
}

pub fn s_of(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}

pub fn b_of(v: &Value) -> bool {
    v.as_bool().unwrap_or(false)
}

pub fn f_of(v: &Value) -> f64 {
    v.as_f64().unwrap_or(0.0)
}

pub fn build_all(themes: &[Value], active_theme: &str, local: &Value, published: &[Value], circle: &Value) -> Vec<Piece> {
    let mut out = Vec::new();
    let using = themes.iter().find(|t| s_of(&t["path"]) == active_theme);
    let bg = s_of(&local["background"]);
    let lock_now = s_of(&local["lock"]);

    let shared_keys: Vec<String> = list(&circle["shares"])
        .iter()
        .map(|x| format!("{}:{}", s_of(&x["kind"]), s_of(&x["id"])))
        .collect();

    for t in themes {
        let own_flag = b_of(&t["own"]);
        let id = s_of(&t["id"]).to_owned();
        let shared = own_flag && shared_keys.contains(&format!("theme:{id}"));
        let author = s_of(&t["author"]);
        out.push(Piece {
            kind: "theme".into(),
            id,
            own: true,
            mine: own_flag,
            friend: String::new(),
            friend_name: String::new(),
            name: s_of(&t["name"]).to_owned(),
            author: if !author.is_empty() { author.to_owned() } else if own_flag { String::new() } else { "NakarOS".into() }, // untranslated
            about: s_of(&t["about"]).to_owned(),
            on: s_of(&t["path"]) == active_theme,
            shared,
            meta: t.clone(),
            path: s_of(&t["path"]).to_owned(),
            gallery: s_of(&t["gallery"]).to_owned(),
            day: String::new(),
            night: String::new(),
            put: String::new(),
            style: Value::Null,
            code: false,
            size: 0.0,
            here: String::new(),
            newer: false,
            have: 0,
            have_code: false,
            versions: Vec::new(),
        });
    }

    for w in list(&local["wallpapers"]) {
        let id = s_of(&w["id"]).to_owned();
        let put = format!("set:{id}");
        let shared = shared_keys.contains(&format!("wallpaper:{id}"));
        out.push(Piece {
            kind: "wallpaper".into(),
            id,
            own: true,
            mine: true,
            friend: String::new(),
            friend_name: String::new(),
            name: s_of(&w["name"]).to_owned(),
            author: s_of(&w["author"]).to_owned(),
            about: s_of(&w["about"]).to_owned(),
            on: bg == put,
            shared,
            meta: Value::Null,
            path: String::new(),
            gallery: s_of(&w["gallery"]).to_owned(),
            day: s_of(&w["day"]).to_owned(),
            night: s_of(&w["night"]).to_owned(),
            put,
            style: Value::Null,
            code: false,
            size: 0.0,
            here: String::new(),
            newer: false,
            have: 0,
            have_code: false,
            versions: Vec::new(),
        });
    }

    if let Some(u) = using {
        let uname = s_of(&u["name"]);
        for (i, w) in list(&u["wallpapers"]).iter().enumerate() {
            let wid = format!("theme:{}", s_of(&w["id"]));
            let day = s_of(&w["day"]).to_owned();
            let raw_night = s_of(&w["night"]);
            let night = if raw_night != day { raw_night.to_owned() } else { String::new() };
            out.push(Piece {
                kind: "wallpaper".into(),
                id: wid.clone(),
                own: true,
                mine: false,
                friend: String::new(),
                friend_name: String::new(),
                name: s_of(&w["name"]).to_owned(),
                author: uname.to_owned(),
                about: String::new(),
                on: bg == wid || (bg.is_empty() && i == 0),
                shared: false,
                meta: Value::Null,
                path: String::new(),
                gallery: String::new(),
                day,
                night,
                put: wid,
                style: Value::Null,
                code: false,
                size: 0.0,
                here: String::new(),
                newer: false,
                have: 0,
                have_code: false,
                versions: Vec::new(),
            });
        }
    }

    for k in list(&local["locks"]) {
        let id = s_of(&k["id"]).to_owned();
        let own_flag = b_of(&k["own"]);
        let shared = own_flag && shared_keys.contains(&format!("lock:{id}"));
        let author = s_of(&k["author"]);
        out.push(Piece {
            kind: "lock".into(),
            id: id.clone(),
            own: true,
            mine: own_flag,
            friend: String::new(),
            friend_name: String::new(),
            name: s_of(&k["name"]).to_owned(),
            author: if !author.is_empty() { author.to_owned() } else if own_flag { String::new() } else { "NakarOS".into() }, // untranslated
            about: s_of(&k["about"]).to_owned(),
            on: lock_now == id,
            shared,
            meta: Value::Null,
            path: String::new(),
            gallery: s_of(&k["gallery"]).to_owned(),
            day: s_of(&k["day"]).to_owned(),
            night: s_of(&k["night"]).to_owned(),
            put: String::new(),
            style: k["style"].clone(),
            code: false,
            size: 0.0,
            here: String::new(),
            newer: false,
            have: 0,
            have_code: false,
            versions: Vec::new(),
        });
    }

    let push_remote = |out: &mut Vec<Piece>, x: &Value, forced_friend: Option<&str>| {
        let fr = forced_friend.unwrap_or_else(|| s_of(&x["friend"])).to_owned();
        let fr_name = s_of(&x["friendName"]).to_owned();
        let raw_id = s_of(&x["id"]);
        let id = if fr.is_empty() { raw_id.to_owned() } else { format!("{fr}/{raw_id}") };
        let author = s_of(&x["author"]);
        let versions = list(&x["versions"])
            .iter()
            .map(|v| VersionInfo {
                version: v["version"].as_u64().unwrap_or(0),
                notes: s_of(&v["notes"]).to_owned(),
                time: v["time"].clone(),
                code: b_of(&v["code"]),
            })
            .collect();
        out.push(Piece {
            kind: s_of(&x["kind"]).to_owned(),
            id,
            own: false,
            mine: false,
            friend: fr,
            friend_name: fr_name.clone(),
            name: s_of(&x["name"]).to_owned(),
            author: if !author.is_empty() { author.to_owned() } else { fr_name },
            about: s_of(&x["about"]).to_owned(),
            on: false,
            shared: false,
            meta: x.clone(),
            path: String::new(),
            gallery: String::new(),
            day: s_of(&x["preview"]).to_owned(),
            night: s_of(&x["previewNight"]).to_owned(),
            put: String::new(),
            style: x["style"].clone(),
            code: b_of(&x["code"]),
            size: f_of(&x["size"]),
            here: s_of(&x["mine"]).to_owned(),
            newer: b_of(&x["newer"]),
            have: x["have"].as_u64().unwrap_or(0),
            have_code: b_of(&x["haveCode"]),
            versions,
        });
    };

    for x in published {
        push_remote(&mut out, x, None);
    }
    for x in list(&circle["items"]) {
        push_remote(&mut out, x, None);
    }
    for x in list(&circle["lost"]) {
        push_remote(&mut out, x, Some("own"));
    }
    out
}

pub fn of<'a>(all: &'a [Piece], kind: &str, own: bool) -> Vec<&'a Piece> {
    all.iter().filter(|p| p.kind == kind && p.own == own && p.friend.is_empty()).collect()
}

pub fn fresh<'a>(all: &'a [Piece]) -> Vec<&'a Piece> {
    all.iter().filter(|p| !p.own && p.friend.is_empty() && (p.here.is_empty() || p.newer)).collect()
}

pub fn given<'a>(all: &'a [Piece]) -> Vec<&'a Piece> {
    all.iter().filter(|p| !p.friend.is_empty() && p.friend != "own" && (p.here.is_empty() || p.newer)).collect()
}

pub fn mine_of<'a>(all: &'a [Piece], p: &'a Piece) -> Option<&'a Piece> {
    if p.own {
        return Some(p);
    }
    all.iter().find(|x| x.own && x.kind == p.kind && x.id == p.here)
}

pub fn search<'a>(all: &'a [Piece], query: &str) -> Vec<&'a Piece> {
    let q = query.trim();
    if q.is_empty() {
        return Vec::new();
    }
    let mut lines = String::new();
    for p in all {
        let skip = if !p.own && !p.here.is_empty() { "1" } else { "0" };
        let clean = |s: &str| s.replace(['\t', '\n'], " ");
        lines.push_str(&format!("{}\t{}\t{}\t{skip}\n", clean(&p.name), clean(&p.author), clean(&p.about)));
    }
    blood::themes_search(q, &lines, all.len())
        .into_iter()
        .filter_map(|i| all.get(i))
        .collect()
}

pub fn active_palette(using: Option<&Value>, dark: bool) -> Value {
    let Some(u) = using else { return json!({}) };
    if dark && b_of(&u["hasDark"]) {
        u["darkColors"].clone()
    } else {
        u["lightColors"].clone()
    }
}

pub fn active_wallpaper(using: Option<&Value>, local: &Value, dark: bool) -> String {
    let bg = s_of(&local["background"]);
    if let Some(id) = bg.strip_prefix("set:")
        && let Some(w) = list(&local["wallpapers"]).iter().find(|w| s_of(&w["id"]) == id)
    {
        let n = s_of(&w["night"]);
        if dark && !n.is_empty() {
            return n.to_owned();
        }
        return s_of(&w["day"]).to_owned();
    }
    if bg.starts_with('/') {
        return bg.to_owned();
    }
    if let Some(u) = using {
        if let Some(id) = bg.strip_prefix("theme:")
            && let Some(w) = list(&u["wallpapers"]).iter().find(|w| s_of(&w["id"]) == id)
        {
            let n = s_of(&w["night"]);
            if dark && !n.is_empty() {
                return n.to_owned();
            }
            return s_of(&w["day"]).to_owned();
        }
        let n = s_of(&u["wallpaperNight"]);
        if dark && !n.is_empty() {
            return n.to_owned();
        }
        return s_of(&u["wallpaper"]).to_owned();
    }
    String::new()
}

pub fn pal_color(pal: &Value, key: &str, fallback: Color) -> Color {
    s_of(&pal[key])
        .split_whitespace()
        .next()
        .filter(|s| !s.is_empty())
        .and_then(hex)
        .unwrap_or(fallback)
}

pub fn pretty_path(path: &str, home: &str) -> String {
    if !home.is_empty() && let Some(rest) = path.strip_prefix(home) {
        return format!("~{rest}");
    }
    path.to_owned()
}

pub fn format_date(v: &Value) -> String {
    let dt = if let Some(ms) = v.as_i64() {
        DateTime::from_timestamp_millis(ms).map(|d| d.with_timezone(&Local))
    } else if let Some(s) = v.as_str() {
        DateTime::parse_from_rfc3339(s).ok().map(|d| d.with_timezone(&Local))
    } else {
        None
    };
    let Some(d) = dt else { return String::new() };
    let code = std::env::var("LC_TIME").or_else(|_| std::env::var("LANG")).unwrap_or_default();
    let short = code.split(['.', '@']).next().unwrap_or("en_US");
    let loc = Locale::try_from(short).unwrap_or(Locale::en_US);
    d.date_naive().format_localized("%x", loc).to_string()
}

pub fn kind_label(kind: &str) -> String {
    match kind {
        "theme" => say("Theme"),
        "wallpaper" => say("Wallpaper"),
        "lock" => nakar_kit::words::said("Lock screen", "noun"),
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_unified_list_and_suppresses_installed() {
        let themes = vec![json!({
            "id": "tide", "name": "Tide", "own": false, "path": "/t/tide",
            "wallpapers": [{"id": "d1", "name": "Dawn", "day": "/d.jpg", "night": "/n.jpg"}]
        })];
        let local = json!({
            "background": "",
            "lock": "own:l1",
            "wallpapers": [{"id": "w1", "name": "Mine", "day": "/m.jpg", "night": ""}],
            "locks": [{"id": "own:l1", "name": "My Lock", "own": true, "style": {}}],
        });
        let published = vec![
            json!({"kind": "wallpaper", "id": "w1", "name": "Mine Remote", "mine": "w1", "newer": false}),
            json!({"kind": "wallpaper", "id": "sunset", "name": "Sunset", "author": "Ana"}),
        ];
        let circle = json!({
            "shares": [{"kind": "wallpaper", "id": "w1"}],
            "items": [{"kind": "wallpaper", "id": "gift", "friend": "f1", "friendName": "Luis", "name": "Gift"}],
            "lost": [{"kind": "lock", "id": "old", "name": "Lost Lock"}],
        });
        let all = build_all(&themes, "/t/tide", &local, &published, &circle);
        assert_eq!(of(&all, "theme", true).len(), 1);
        assert_eq!(of(&all, "wallpaper", true).len(), 2);
        assert_eq!(fresh(&all).len(), 1);
        assert_eq!(fresh(&all)[0].id, "sunset");
        assert_eq!(given(&all).len(), 1);
        assert!(all.iter().any(|p| p.id == "w1" && p.shared));
        assert!(all.iter().any(|p| p.friend == "own" && p.name == "Lost Lock"));
        assert!(mine_of(&all, all.iter().find(|p| p.id == "w1" && !p.own).unwrap()).is_some_and(|m| m.own));
        assert_eq!(search(&all, "sunset").len(), 1);
        assert!(search(&all, "mine remote").is_empty());
    }
}

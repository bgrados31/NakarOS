use super::*;
use roxmltree::{Document, Node};
use std::ops::Range;
const START: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<xbel version="1.0" xmlns:bookmark="http://www.freedesktop.org/standards/desktop-bookmarks" xmlns:mime="http://www.freedesktop.org/standards/shared-mime-info">
</xbel>"#;
fn store_path() -> PathBuf {
    env::var_os("RECENT_XBEL")
        .map(PathBuf::from)
        .unwrap_or_else(|| glib::user_data_dir().join("recently-used.xbel"))
}
fn read(p: &Path) -> Result<String> {
    match fs::read_to_string(p) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(START.into()),
        v => Ok(v?),
    }
}
fn file(n: Node) -> Option<PathBuf> {
    let u = n.attribute("href")?;
    let (p, host) = glib::filename_from_uri(u).ok()?;
    if host.is_some_and(|s| s != "localhost") {
        return None;
    }
    Some(p)
}
fn time(n: Node) -> i64 {
    ["modified", "visited", "added"]
        .iter()
        .filter_map(|k| {
            glib::DateTime::from_iso8601(n.attribute(*k)?, None)
                .ok()
                .map(|t| t.to_unix() * 1000000 + i64::from(t.microsecond()))
        })
        .max()
        .unwrap_or(0)
}
fn list(lim: usize, stat: bool) -> Result<Vec<V>> {
    let txt = read(&store_path())?;
    let doc = Document::parse(&txt)?;
    let mut items = vec![];
    for n in doc
        .root_element()
        .children()
        .filter(|n| n.has_tag_name("bookmark"))
    {
        let Some(p) = file(n) else { continue };
        let Ok(m) = p.metadata() else { continue };
        if !m.is_file() {
            continue;
        }
        let t = time(n);
        let mime = n
            .descendants()
            .find(|x| x.tag_name().name() == "mime-type")
            .and_then(|x| x.attribute("type"))
            .unwrap_or("");
        let v = if stat {
            let mut v = search::item(&p, &m);
            v["used"] = json!(t / 1000);
            v
        } else {
            json!({"path":path(&p),"name":name(&p),"dir":path(parent(&p)),"mime":mime,"when":t/1000000})
        };
        items.push((t, v))
    }
    items.sort_by_key(|x| std::cmp::Reverse(x.0));
    Ok(items.into_iter().take(lim).map(|x| x.1).collect())
}
pub fn files(a: &[String]) -> V {
    ok(
        json!({"items":list(a.first().and_then(|x|x.parse().ok()).unwrap_or(300),true).unwrap_or_default()}),
    )
}
type Changes = Vec<(Range<usize>, String)>;
fn escape(s: &str) -> String {
    glib::markup_escape_text(s).to_string()
}
fn attribute(n: Node, k: &str, v: &str, c: &mut Changes) {
    if let Some(a) = n.attribute_node(k) {
        c.push((a.range_value(), escape(v)))
    } else {
        let i = n.range().start
            + 1
            + n.tag_name().name().len()
            + n.lookup_prefix(n.tag_name().namespace().unwrap_or(""))
                .map_or(0, |x| x.len() + 1);
        c.push((i..i, format!(" {k}=\"{}\"", escape(v))))
    }
}
fn insert(txt: &str, n: Node, v: String, c: &mut Changes) -> Result<()> {
    let r = n.range();
    let txt_tag = &txt[r.clone()];
    if txt_tag.ends_with("/>") {
        let tag = txt_tag[1..].split([' ', '/', '\n', '\t']).next().unwrap();
        c.push((r.end - 2..r.end, format!(">{v}</{tag}>")))
    } else {
        let i = r.start + txt_tag.rfind("</").context(t("Invalid XBEL"))?;
        c.push((i..i, v))
    }
    Ok(())
}
fn disabled_recent() -> bool {
    let cfg = env::var_os("XDG_CONFIG_HOME")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(glib::user_config_dir);
    for rel in ["gtk-3.0/settings.ini", "gtk-4.0/settings.ini"] {
        if let Ok(txt) = fs::read_to_string(cfg.join(rel)) {
            for line in txt.lines() {
                if let Some((k, v)) = line.split_once('=')
                    && k.trim() == "gtk-recent-files-enabled"
                {
                    let low = v.trim().to_ascii_lowercase();
                    return matches!(low.as_str(), "0" | "false" | "no");
                }
            }
        }
    }
    false
}
pub fn add(p: &Path, app: &str) -> Result<()> {
    if disabled_recent() {
        return Ok(());
    }
    edit("add", &[p.canonicalize()?], app)
}
fn edit(op: &str, paths: &[PathBuf], app: &str) -> Result<()> {
    let f = store_path();
    fs::create_dir_all(parent(&f))?;
    let lock = File::open(parent(&f))?;
    lock.lock()?;
    let mut txt = read(&f)?;
    let doc = Document::parse(&txt)?;
    let root = doc.root_element();
    ensure!(root.has_tag_name("xbel"), "{}", t("Invalid XBEL"));
    let mut c = vec![];
    let mut current = None;
    for n in root.children().filter(|n| n.has_tag_name("bookmark")) {
        if op == "clear" || file(n).is_some_and(|p| paths.contains(&p)) {
            if op == "add" {
                current = Some(n);
                break;
            }
            c.push((n.range(), String::new()))
        }
    }
    if op == "add" {
        let p = &paths[0];
        ensure!(p.is_file(), "{}", t("file doesn't exist"));
        let now = glib::DateTime::now_utc()?.format("%Y-%m-%dT%H:%M:%S.%fZ")?;
        let u = escape(&glib::filename_to_uri(p, None)?);
        let mime = escape(&programs::kind(p));
        let a = escape(app);
        let application = format!(
            r#"<bookmark:application name="{a}" exec="&apos;{a} %u&apos;" modified="{now}" count="1"/>"#
        );
        let apps = format!(
            r#"<bookmark:applications xmlns:bookmark="http://www.freedesktop.org/standards/desktop-bookmarks">{application}</bookmark:applications>"#
        );
        let kind = format!(
            r#"<mime:mime-type xmlns:mime="http://www.freedesktop.org/standards/shared-mime-info" type="{mime}"/>"#
        );
        let info = format!(
            r#"<info><metadata owner="http://freedesktop.org">{kind}{apps}</metadata></info>"#
        );
        if let Some(n) = current {
            attribute(n, "modified", &now, &mut c);
            attribute(n, "visited", &now, &mut c);
            let search = |k: &str| n.descendants().find(|x| x.tag_name().name() == k);
            if let Some(meta) = n.descendants().find(|x| {
                x.has_tag_name("metadata") && x.attribute("owner") == Some("http://freedesktop.org")
            }) {
                if let Some(m) = search("mime-type") {
                    attribute(m, "type", &mime, &mut c)
                } else {
                    insert(&txt, meta, kind, &mut c)?
                }
                if let Some(x) = n.descendants().find(|x| {
                    x.tag_name().name() == "application" && x.attribute("name") == Some(app)
                }) {
                    let count = x
                        .attribute("count")
                        .and_then(|s| s.parse::<u64>().ok())
                        .unwrap_or(0)
                        .saturating_add(1);
                    attribute(x, "count", &count.to_string(), &mut c);
                    attribute(x, "modified", &now, &mut c)
                } else if let Some(x) = search("applications") {
                    insert(&txt, x, application, &mut c)?
                } else {
                    insert(&txt, meta, apps, &mut c)?
                }
            } else {
                insert(&txt, n, info, &mut c)?
            }
        } else {
            insert(
                &txt,
                root,
                format!(
                    "<bookmark href=\"{u}\" added=\"{now}\" modified=\"{now}\" visited=\"{now}\">{info}</bookmark>\n"
                ),
                &mut c,
            )?
        }
    }
    // Extensions and comments from other applications are preserved verbatim.
    c.sort_by_key(|x| x.0.start);
    for (r, v) in c.into_iter().rev() {
        txt.replace_range(r, &v)
    }
    Document::parse(&txt)?;
    save(&f, txt.as_bytes())
}
pub fn order(op: &str, a: &[OsString]) -> Result<()> {
    match op {
        "list" => println!(
            "{}",
            json!(list(
                a.first()
                    .and_then(|x| x.to_str()?.parse().ok())
                    .unwrap_or(6),
                false
            )?)
        ),
        "add" if !a.is_empty() => add(
            Path::new(&a[0]),
            a.get(1).and_then(|x| x.to_str()).unwrap_or("nakar-files"),
        )?,
        "remove" if !a.is_empty() => edit(
            op,
            &a.iter()
                .map(|x| fs::canonicalize(x).or_else(|_| std::path::absolute(x)))
                .collect::<io::Result<Vec<_>>>()?,
            "",
        )?,
        "clear" => edit(op, &[], "")?,
        _ => bail!("usage: nakar recent add FILE [APP] | list [N] | remove FILE… | clear"),
    }
    Ok(())
}

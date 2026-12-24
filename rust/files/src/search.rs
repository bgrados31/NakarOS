use super::*;
use std::collections::VecDeque;
pub fn info(p: &Path, lim: usize) -> (u64, usize) {
    let (mut total, mut count) = (0, 0);
    let mut dirs = vec![p.to_owned()];
    while let Some(d) = dirs.pop() {
        for f in children(&d) {
            count += 1;
            if let Ok(m) = f.symlink_metadata() {
                if m.is_dir() {
                    dirs.push(f)
                } else if !m.is_symlink() || !f.is_dir() {
                    total += m.len()
                }
            }
        }
        if count > lim {
            break;
        }
    }
    (total, count)
}
pub fn item(p: &Path, m: &Metadata) -> V {
    json!({"path":path(p),"dir":p.is_dir(),"size":if m.is_dir(){0}else{m.len()},"mtime":date(m)})
}
fn fold(q: &str) -> String {
    glib::casefold(glib::normalize(q, glib::NormalizeMode::Default))
        .chars()
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
        .collect()
}
fn natural(p: &Path) -> String {
    let mut out = String::new();
    let t = fold(&name(p));
    let mut it = t.chars().peekable();
    while let Some(c) = it.next() {
        if c.is_ascii_digit() {
            let mut n = c.to_string();
            while let Some(d) = it.next_if(char::is_ascii_digit) {
                n.push(d)
            }
            let n = n.trim_start_matches('0');
            out += &format!("\x01{:05}{n}", n.len())
        } else {
            out.push(c)
        }
    }
    out
}
fn visible(p: &Path) -> bool {
    !name(p).starts_with('.')
}
fn search(p: &Path, q: &str, hidden: bool, content: bool) -> Result<V> {
    let start = Instant::now();
    let q = fold(q.trim());
    let mut queue = VecDeque::from([p.to_owned()]);
    let mut items = vec![];
    let mut more = false;
    let words: Vec<_> = q
        .split(|c: char| !c.is_alphanumeric() && c != '_')
        .filter(|s| !s.is_empty())
        .collect();
    if content && words.is_empty() {
        return Ok(ok(json!({"items":[],"index":true})));
    }
    if content && let Some(items) = index(p, &words) {
        return Ok(ok(json!({"items":items,"index":true})));
    }
    'dirs: while let Some(dir) = queue.pop_front() {
        if q.is_empty() {
            break;
        }
        if matches!(dir.to_str(), Some("/proc" | "/sys" | "/dev" | "/run")) {
            continue;
        }
        let mut inputs = vec![];
        for f in children(&dir) {
            if start.elapsed().as_secs() >= 4 {
                more = true;
                break 'dirs;
            }
            if hidden || visible(&f) {
                inputs.push(f)
            }
        }
        inputs.sort();
        for f in inputs {
            if start.elapsed().as_secs() >= 4 {
                more = true;
                break 'dirs;
            }
            let Ok(m) = f.symlink_metadata() else {
                continue;
            };
            let n = name(&f);
            if m.is_dir() && !matches!(n.as_str(), ".git" | "node_modules" | "__pycache__") {
                queue.push_back(f.clone())
            }
            if content {
                if !m.is_file()
                    || m.len() > 2 * 1024 * 1024
                    || !matches!(
                        ext(&f).as_str(),
                        "txt"
                            | "md"
                            | "log"
                            | "csv"
                            | "tsv"
                            | "json"
                            | "xml"
                            | "html"
                            | "htm"
                            | "css"
                            | "scss"
                            | "js"
                            | "ts"
                            | "jsx"
                            | "tsx"
                            | "py"
                            | "rs"
                            | "c"
                            | "h"
                            | "cpp"
                            | "hpp"
                            | "sh"
                            | "bash"
                            | "go"
                            | "java"
                            | "rb"
                            | "php"
                            | "toml"
                            | "yaml"
                            | "yml"
                            | "ini"
                            | "conf"
                            | "qml"
                            | "nix"
                            | "sql"
                            | "tex"
                            | "lua"
                            | "rst"
                            | "desktop"
                            | "svg"
                            | "kt"
                            | "swift"
                            | "vue"
                            | "svelte"
                    )
                {
                    continue;
                }
                let Ok(t) = fs::read_to_string(&f) else {
                    continue;
                };
                if t.contains('\0') {
                    continue;
                }
                let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
                let simple = fold(&t);
                if !words.iter().all(|w| simple.contains(w)) {
                    continue;
                }
                let i = simple.find(words[0]).unwrap();
                let pos = simple[..i].chars().count();
                let mut chars = t.chars().skip(pos.saturating_sub(55));
                let before: String = chars.by_ref().take(pos.min(55)).collect();
                let center: String = chars.by_ref().take(words[0].chars().count()).collect();
                let end: String = chars.take(70).collect();
                let mut v = item(&f, &m);
                // untranslated
                v["snip"] = json!(format!("…{before}«{center}»{end}…"));
                items.push(v);
            } else if dir != p && fold(&n).contains(&q) {
                items.push(item(&f, &m))
            }
            if items.len() >= if content { 120 } else { 300 } {
                more = true;
                break 'dirs;
            }
        }
    }
    Ok(ok(if content {
        json!({"items":items,"index":false,"slow":start.elapsed().as_secs()>=4})
    } else {
        json!({"items":items,"more":more})
    }))
}
fn count(f: &str, id: u32) -> String {
    fs::read_to_string(f)
        .unwrap_or_default()
        .lines()
        .find_map(|l| {
            let mut it = l.split(':');
            let n = it.next()?;
            (it.nth(1)?.parse::<u32>().ok() == Some(id)).then(|| n.to_owned())
        })
        .unwrap_or_else(|| id.to_string())
}
fn props(p: &Path) -> Result<V> {
    let l = p.symlink_metadata()?;
    let link = l.is_symlink();
    let m = p.metadata();
    let broken = link && m.is_err();
    let m = m.as_ref().unwrap_or(&l);
    let birth = l
        .created()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |t| t.as_secs() * 1000);
    Ok(ok(
        json!({"name":name(p),"dir":m.is_dir(),"link":link,"target":path(&fs::read_link(p).unwrap_or_default()),"broken":broken,"ctype":programs::kind(p),"size":if m.is_dir(){0}else{m.len()},"mtime":date(m),"atime":m.atime()*1000+m.atime_nsec()/1000000,"birth":birth,"owner":count("/etc/passwd",m.uid()),"group":count("/etc/group",m.gid()),"mode":m.mode()&0o7777,"canChmod":!link&&[0,m.uid()].contains(&rustix::process::geteuid().as_raw())}),
    ))
}
fn templates() -> V {
    let home = glib::home_dir();
    let d = glib::user_special_dir(glib::UserDirectory::Templates)
        .filter(|d| *d != home)
        .unwrap_or_else(|| home.join("Templates"));
    let list = |p: &Path| {
        let mut v: Vec<_> = children(p).filter(|f| visible(f)).collect();
        v.sort_by_cached_key(|p| name(p).to_lowercase());
        v
    };
    let mut items = vec![];
    for e in list(&d) {
        for f in if e.is_dir() {
            list(&e)
        } else {
            vec![e.clone()]
        } {
            if f.is_file() {
                let n = f.file_stem().unwrap().to_string_lossy();
                let label = if e == f {
                    n.into_owned()
                } else {
                    format!("{} / {n}", name(&e))
                };
                items.push(json!({"name":name(&f),"path":path(&f),"label":label}))
            }
        }
    }
    ok(json!({"dir":d,"items":items}))
}
pub fn order(op: &str, a: &[String], p: &Path) -> Result<V> {
    let flag = |i: usize| a.get(i).is_some_and(|x| x == "1");
    match op {
        "templates" => Ok(templates()),
        "info" => {
            let (size, count) = info(p, 200000);
            Ok(ok(json!({"size":size,"count":count})))
        }
        "props" => {
            ensure!(!a.is_empty(), "{}", t("missing file"));
            props(p)
        }
        "find" | "content" => {
            ensure!(
                a.len() > 1,
                "{}",
                if op == "find" {
                    "usage: find <folder> <text> [hidden]"
                } else {
                    "usage: content <folder> <text>"
                }
            );
            search(p, &a[1], op == "find" && flag(2), op == "content")
        }
        "stat" => Ok(ok(
            json!({"items":a.iter().filter_map(|p|fs::metadata(p).ok().map(|m|item(Path::new(p),&m))).collect::<Vec<_>>()}),
        )),
        "broken" => {
            let mut v = vec![];
            for f in children(p) {
                if f.is_symlink()
                    && !f.exists()
                    && let (Ok(t), Ok(m)) = (fs::read_link(&f), f.symlink_metadata())
                {
                    v.push(
                        json!({"path":path(&f),"name":name(&f),"target":path(&t),"mtime":date(&m)}),
                    )
                }
            }
            Ok(ok(json!({"items":v})))
        }
        "subdirs" => {
            if let Err(e) = fs::read_dir(p) {
                return Ok(resp(false, error(&e.into()), json!({"dirs":[]})));
            }
            let dirs = |p: &Path| children(p).filter(|p| (flag(1) || visible(p)) && p.is_dir());
            let mut v: Vec<_> = dirs(p).collect();
            v.sort_by_cached_key(|p| natural(p));
            let v: Vec<_> = v
                .into_iter()
                .take(800)
                .map(|d| json!({"name":name(&d),"path":path(&d),"kids":dirs(&d).next().is_some()}))
                .collect();
            Ok(ok(json!({"dirs":v})))
        }
        "access" => {
            if p.is_dir() {
                return Ok(ok(
                    json!({"exists":true,"readable":rustix::fs::access(p,rustix::fs::Access::READ_OK|rustix::fs::Access::EXEC_OK).is_ok(),"writable":rustix::fs::access(p,rustix::fs::Access::WRITE_OK).is_ok()}),
                ));
            }
            let parent = p
                .ancestors()
                .skip(1)
                .find(|p| p.is_dir())
                .unwrap_or(Path::new("/"));
            Ok(ok(json!({"exists":false,"readable":false,"parent":parent})))
        }
        "isdir" => {
            let d = if let Ok(t) = p.strip_prefix("~") {
                glib::home_dir().join(t)
            } else if p.is_relative() && !p.as_os_str().is_empty() {
                a.get(1)
                    .map(PathBuf::from)
                    .unwrap_or_else(glib::home_dir)
                    .join(p)
            } else {
                p.into()
            };
            let d = normalize(&d);
            if d.is_dir() {
                Ok(ok(json!({"path":d})))
            } else {
                Ok(resp(
                    false,
                    if d.is_file() {
                        String::new()
                    } else {
                        tr!("{path} does not exist", path = d.display())
                    },
                    json!({"path":d,"file":d.is_file()}),
                ))
            }
        }
        _ => bail!("{}", tr!("unknown operation: {op}", op = op)),
    }
}

// LocalSearch publishes its index over D-Bus. The query only contains alphanumeric
// words and the encoded URI. The separator does not appear in a URI.
fn index(p: &Path, words: &[&str]) -> Option<Vec<V>> {
    let root = uri(&std::path::absolute(p).ok()?, false);
    // untranslated: from here
    let query = format!(
        r#"SELECT DISTINCT (CONCAT(?url, "|", fts:snippet(?ie, "«", "»", "…", 10)) AS ?linea)
 WHERE {{ ?ie fts:match "{}*" ; nie:isStoredAs ?f . ?f nie:url ?url . FILTER(STRSTARTS(?url, "{}/")) }} LIMIT 120"#,
        words.join(" "),
        root.trim_end_matches('/')
    );
    // untranslated: to here
    let out = Command::new("tinysparql")
        .args(["query", "-b", "org.freedesktop.LocalSearch3", "-q", &query])
        .env("LC_ALL", "C.UTF-8")
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let mut v = vec![];
    for line in String::from_utf8(out.stdout).ok()?.lines() {
        let Some((u, snip)) = line.trim().split_once('|') else {
            continue;
        };
        let Ok((f, _)) = glib::filename_from_uri(u) else {
            continue;
        };
        if let Ok(m) = f.metadata() {
            let mut x = item(&f, &m);
            x["snip"] = json!(snip.split_whitespace().collect::<Vec<_>>().join(" "));
            v.push(x)
        }
    }
    Some(v)
}

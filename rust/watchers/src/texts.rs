//! `texts` (replaces `app-texts.py`): app descriptions and actions in Spanish.
//!
//! First uses whatever Spanish text the app already ships. The rest is translated once with Google's free
//! service, which only sees those public texts, and cached. Names are not translated.
//! Prints one JSON line with what is available and, if translation was needed, another when done.
//! Exits with 3 if something stayed in English due to lack of network, so the launcher retries.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, SystemTime};

use serde_json::{Map, Value, json};

const LANGUAGES: [&str; 4] = ["es_419", "es_MX", "es", "es_ES"];
/// Manual overrides, before the translator: where it gets a brand or word wrong.
// untranslated: from here
const OWN: [(&str, &str); 4] = [
    ("Settings", "Ajustes"),
    ("Big Picture", "Big Picture"),
    ("Quit Telegram", "Salir de Telegram"),
    (
        "Discover and install Ryoku lockscreens, rices, bar styles, plugins and bundles",
        "Descubre e instala pantallas de bloqueo, temas, estilos de barra, complementos y paquetes de Ryoku",
    ),
];
// untranslated: to here
const SERVICE: &str =
    "https://translate.googleapis.com/translate_a/t?client=gtx&sl=en&tl=es&format=text";
const AGAIN: i32 = 3;
/// After a failure, ten minutes in English.
const RETRY: Duration = Duration::from_secs(600);
const TEXTS_BATCH: usize = 100;
const CHARS_BATCH: usize = 8000;

#[derive(Default)]
struct App {
    description: String,
    english: String,
    /// Action name and its Spanish text, or empty if it still needs translation.
    actions: BTreeMap<String, String>,
}

pub fn main(args: &[String]) -> i32 {
    // Apps whose name starts like this are already in Spanish even if they do not declare it.
    let already_in_spanish = args.first().map_or("", String::as_str);
    let apps: BTreeMap<String, App> = files()
        .into_iter()
        .map(|(id, path)| {
            let is_own = !already_in_spanish.is_empty() && id.starts_with(already_in_spanish);
            (id, read(&path, is_own))
        })
        .collect();
    let mut lacking = BTreeSet::new();
    for a in apps.values() {
        if !a.english.is_empty() {
            lacking.insert(a.english.as_str());
        }
        lacking.extend(
            a.actions
                .iter()
                .filter(|(_, es)| es.is_empty())
                .map(|(n, _)| n.as_str()),
        );
    }
    let lacking: Vec<&str> = lacking.into_iter().collect();
    let store = Store::new();
    let saved = store.read();
    let es: HashMap<&str, String> = lacking
        .iter()
        .filter_map(|t| Some((*t, saved.get(&key(t))?.as_str()?.to_owned())))
        .collect();
    if show(&apps, &es).is_err() || es.len() == lacking.len() || store.url == "off" {
        return 0;
    }
    let fresh: HashMap<&str, String> = store
        .translate(&lacking, &saved)
        .into_iter()
        .filter(|(t, v)| t != v)
        .collect();
    if fresh != es && show(&apps, &fresh).is_err() {
        return 0;
    }
    let saved = store.read();
    if lacking.iter().any(|t| !saved.contains_key(&key(t))) {
        AGAIN
    } else {
        0
    }
}

fn show(apps: &BTreeMap<String, App>, es: &HashMap<&str, String>) -> io::Result<()> {
    let mut all = Map::new();
    for (id, a) in apps {
        let description = if a.description.is_empty() {
            es.get(a.english.as_str()).cloned().unwrap_or_default()
        } else {
            a.description.clone()
        };
        let actions: Map<String, Value> = a
            .actions
            .iter()
            .filter_map(|(n, v)| {
                let v = if v.is_empty() { es.get(n.as_str())? } else { v };
                (!v.is_empty()).then(|| (n.clone(), v.clone().into()))
            })
            .collect();
        all.insert(
            id.clone(),
            json!({"comment": description, "actions": actions}),
        );
    }
    let mut output = io::stdout().lock();
    writeln!(output, "{}", Value::Object(all))?;
    output.flush()
}

fn folder_personal() -> PathBuf {
    PathBuf::from(env::var_os("HOME").unwrap_or_default())
}

fn variable(name: &str) -> Option<String> {
    env::var(name).ok().filter(|v| !v.is_empty())
}

/// Each id and its .desktop file. The first folder containing it wins, like on the desktop.
fn files() -> HashMap<String, PathBuf> {
    let data = variable("XDG_DATA_HOME")
        .map_or_else(|| folder_personal().join(".local/share"), PathBuf::from);
    let rest = variable("XDG_DATA_DIRS").unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    let mut found = HashMap::new();
    for base in std::iter::once(data).chain(rest.split(':').map(PathBuf::from)) {
        let root = base.join("applications");
        let mut previews = HashSet::new();
        traverse(&root, &root, &mut previews, &mut found);
    }
    found
}

fn traverse(
    root: &Path,
    folder: &Path,
    previews: &mut HashSet<PathBuf>,
    found: &mut HashMap<String, PathBuf>,
) {
    // Symlinks are followed, but each real folder only once.
    if !fs::canonicalize(folder).is_ok_and(|r| previews.insert(r)) {
        return;
    }
    let Ok(inputs) = fs::read_dir(folder) else {
        return;
    };
    let mut paths: Vec<PathBuf> = inputs.flatten().map(|e| e.path()).collect();
    paths.sort();
    let (folders, loose): (Vec<_>, Vec<_>) = paths.into_iter().partition(|r| r.is_dir());
    for path in loose {
        let Some(id) = path
            .strip_prefix(root)
            .ok()
            .and_then(|r| r.to_str()?.strip_suffix(".desktop"))
        else {
            continue;
        };
        found.entry(id.replace('/', "-")).or_insert(path);
    }
    for c in folders {
        traverse(root, &c, previews, found);
    }
}

fn sections(path: &Path) -> Vec<(String, HashMap<String, String>)> {
    let mut output: Vec<(String, HashMap<String, String>)> = Vec::new();
    let mut current = None;
    let content = fs::read(path).unwrap_or_default();
    for line in String::from_utf8_lossy(&content).split(['\n', '\r']) {
        let line = line.trim();
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            let i = output.iter().position(|(n, _)| n == name);
            current = Some(i.unwrap_or_else(|| {
                output.push((name.to_owned(), HashMap::new()));
                output.len() - 1
            }));
        } else if let (Some(i), false, Some((k, v))) =
            (current, line.starts_with('#'), line.split_once('='))
        {
            output[i].1.insert(k.trim().to_owned(), v.trim().to_owned());
        }
    }
    output
}

fn in_spanish(section: &HashMap<String, String>, datum: &str) -> Option<String> {
    LANGUAGES
        .iter()
        .find_map(|i| {
            section
                .get(&format!("{datum}[{i}]"))
                .filter(|v| !v.is_empty())
        })
        .cloned()
}

fn own(text: &str) -> Option<String> {
    OWN.iter()
        .find(|(en, _)| *en == text)
        .map(|(_, es)| (*es).to_owned())
}

fn read(path: &Path, is_own: bool) -> App {
    let mut app = App::default();
    for (name, s) in sections(path) {
        let datum = |k: &str| s.get(k).filter(|v| !v.is_empty()).cloned();
        let (entry, extra) = ("Desktop Entry", "Desktop Action "); // untranslated
        if name == entry {
            let original = datum("Comment")
                .or_else(|| datum("GenericName"))
                .unwrap_or_default();
            app.description = in_spanish(&s, "Comment")
                .or_else(|| in_spanish(&s, "GenericName"))
                .or_else(|| own(&original))
                .unwrap_or_default();
            if app.description.is_empty() && !is_own {
                app.english = original;
            }
        } else if let (true, Some(action)) = (name.starts_with(extra), datum("Name")) {
            let es = in_spanish(&s, "Name").or_else(|| own(&action));
            // A single word is usually a name ("Writer", "Calc") and stays as is.
            if es.is_some() || (action.contains(' ') && !is_own) {
                app.actions.insert(action, es.unwrap_or_default());
            }
        }
    }
    app
}

fn key(text: &str) -> String {
    format!("{:x}", md5::compute(text))
}

/// Saved translations, shared with the theme Store.
struct Store {
    file: PathBuf,
    fallen: PathBuf,
    url: String,
}

impl Store {
    fn new() -> Self {
        let base = variable("XDG_CACHE_HOME")
            .map_or_else(|| folder_personal().join(".cache"), PathBuf::from)
            .join("valorant-ui/store");
        Self {
            file: base.join("translations.json"),
            fallen: base.join("translate-down"),
            url: env::var("VALORANT_STORE_TRANSLATE").unwrap_or_else(|_| SERVICE.into()),
        }
    }

    fn read(&self) -> Map<String, Value> {
        fs::read(&self.file)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }

    fn save(&self, fresh: &HashMap<String, String>) -> io::Result<()> {
        if fresh.is_empty() {
            return Ok(());
        }
        // Another reader may have written in the meantime: merge with whatever is there now.
        let mut all = self.read();
        all.extend(fresh.iter().map(|(k, v)| (k.clone(), v.clone().into())));
        if let Some(c) = self.file.parent() {
            fs::create_dir_all(c)?;
        }
        let temporal = self
            .file
            .with_extension(format!("json.{}", std::process::id()));
        fs::write(&temporal, Value::Object(all).to_string())?;
        fs::rename(temporal, &self.file)
    }

    /// Each text in Spanish. Anything that cannot be translated comes out unchanged.
    fn translate<'a>(
        &self,
        texts: &[&'a str],
        saved: &Map<String, Value>,
    ) -> HashMap<&'a str, String> {
        let pendings: Vec<&str> = texts
            .iter()
            .copied()
            .filter(|t| !saved.contains_key(&key(t)))
            .collect();
        let fallen = fs::metadata(&self.fallen)
            .and_then(|m| m.modified())
            .is_ok_and(|t| SystemTime::now().duration_since(t).is_ok_and(|d| d < RETRY));
        let mut fresh = HashMap::new();
        if self.url != "off" && !fallen {
            for batch in batches(&pendings) {
                let Some(response) = self.request(batch) else {
                    let _ = self.fallen.parent().map(fs::create_dir_all);
                    let _ = fs::write(&self.fallen, "");
                    break;
                };
                fresh.extend(batch.iter().map(|t| key(t)).zip(response));
            }
            let _ = self.save(&fresh);
        }
        texts
            .iter()
            .map(|t| {
                let k = key(t);
                let es = fresh
                    .remove(&k)
                    .or_else(|| saved.get(&k)?.as_str().map(str::to_owned));
                (*t, es.unwrap_or_else(|| (*t).to_owned()))
            })
            .collect()
    }

    fn request(&self, batch: &[&str]) -> Option<Vec<String>> {
        // Texts go on stdin to avoid hitting the argument limit.
        let mut child = Command::new("curl")
            .args(["-fsS", "--max-time", "8", "-A"])
            .args(["Mozilla/5.0 (valorant-store)", "--data-binary", "@-"])
            .arg(&self.url)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        let body: Vec<String> = batch.iter().map(|t| format!("q={}", encode(t))).collect();
        child
            .stdin
            .take()?
            .write_all(body.join("&").as_bytes())
            .ok()?;
        let output = child.wait_with_output().ok()?;
        if !output.status.success() {
            return None;
        }
        // A single text comes back as a bare string.
        let list = match serde_json::from_slice(&output.stdout).ok()? {
            Value::String(s) => vec![s],
            v => serde_json::from_value(v).ok()?,
        };
        (list.len() == batch.len()).then_some(list)
    }
}

fn batches<'a, 'b>(texts: &'b [&'a str]) -> Vec<&'b [&'a str]> {
    let (mut output, mut start, mut chars) = (Vec::new(), 0, 0);
    for (i, t) in texts.iter().enumerate() {
        let n = t.chars().count();
        if i > start && (i - start >= TEXTS_BATCH || chars + n > CHARS_BATCH) {
            output.push(&texts[start..i]);
            (start, chars) = (i, 0);
        }
        chars += n;
    }
    if start < texts.len() {
        output.push(&texts[start..]);
    }
    output
}

fn encode(text: &str) -> String {
    use std::fmt::Write;
    let mut s = String::with_capacity(text.len() * 2);
    for b in text.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                s.push(b as char)
            }
            b' ' => s.push('+'),
            _ => {
                let _ = write!(s, "%{b:02X}");
            }
        }
    }
    s
}

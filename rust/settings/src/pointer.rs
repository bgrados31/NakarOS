//! The pointer a theme brings (`cursor` in its `theme.json`). It is linked among the person's cursors with a name of its own, worn when that theme is
//! chosen, and taken off with it: then the one from before comes back. Whoever had picked another keeps it, and picking one later is respected too.
use super::*;
use std::os::unix::fs::symlink;

const PREFIX: &str = "nakar-theme-";
const USUAL: &str = "breeze_cursors";

fn name(folder: &Path) -> Option<String> {
    let theme = folder.parent()?.file_name()?.to_str()?;
    let slug: String = theme
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    Some(format!("{PREFIX}{slug}"))
}

/// Which pointer to write (`Some(None)`: the usual one, no key) and what to remember. `worn` is the one in use and `kept` the folder of the last time and what was worn before it.
fn decide(now: Option<(&str, &str)>, worn: Option<&str>, kept: &V) -> (Option<Option<String>>, V) {
    let ours = worn.is_some_and(|w| w.starts_with(PREFIX));
    let before = kept["before"].as_str().map(String::from);
    match now {
        // The same theme as the last time: whatever is worn is what the person wants, unless it is one of ours with another name
        Some((folder, id)) if kept["folder"] == folder => (
            (ours && worn != Some(id)).then(|| Some(id.into())),
            kept.clone(),
        ),
        Some((folder, id)) => {
            let before = if ours { before } else { worn.map(String::from) };
            let free = ours || worn.is_none_or(|w| w == USUAL);
            (
                (free && worn != Some(id)).then(|| Some(id.into())),
                json!({"folder": folder, "before": before}),
            )
        }
        None => (ours.then_some(before), json!({})),
    }
}

/// `folder` has a cursor theme inside: `index.theme` and `cursors/`.
pub fn put(m: &V, session: Option<&Connection>) -> Result<V> {
    let folder = m["folder"]
        .as_str()
        .map(PathBuf::from)
        .filter(|f| f.is_absolute() && f.join("cursors").is_dir());
    let id = folder.as_deref().and_then(name);
    let icons = config::data_dir().join("icons");
    // Only links are ours: a folder with that name would be the person's
    for e in fs::read_dir(&icons).into_iter().flatten().flatten() {
        let there = e.file_name();
        let there = there.to_string_lossy();
        if there.starts_with(PREFIX)
            && e.file_type().is_ok_and(|t| t.is_symlink())
            && (Some(&*there) != id.as_deref() || fs::read_link(e.path()).ok() != folder)
        {
            fs::remove_file(e.path())?;
        }
    }
    if let (Some(folder), Some(id)) = (&folder, &id) {
        fs::create_dir_all(&icons)?;
        let link = icons.join(id);
        if link.symlink_metadata().is_err() {
            symlink(folder, link)?;
        }
    }
    let rc = config::config_dir().join("kcminputrc");
    let note = config::state_dir().join("nakar/theme-cursor");
    let kept: V = fs::read_to_string(&note)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_else(|| json!({}));
    let worn = config::ini_get(&rc, "Mouse", "cursorTheme").filter(|w| !w.is_empty());
    let path = folder.as_deref().map(|f| f.to_string_lossy().into_owned());
    let (write, keep) = decide(path.as_deref().zip(id.as_deref()), worn.as_deref(), &kept);
    if keep != kept {
        config::write_atomic(&note, keep.to_string().as_bytes())?;
    }
    let changed = write.is_some();
    if let Some(to) = write {
        config::ini_tell(session, &rc, &[("Mouse", "cursorTheme", to)])?;
        config::pointer_changed(session);
    }
    Ok(json!({"ok": true, "changed": changed}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_named_after_its_theme() {
        assert_eq!(
            name(Path::new("/a/My theme/cursor")).as_deref(),
            Some("nakar-theme-my-theme")
        );
    }

    #[test]
    fn wears_it_and_gives_back_the_one_before() {
        let (a, b) = (
            ("/a/cursor", "nakar-theme-a"),
            ("/b/cursor", "nakar-theme-b"),
        );
        let (write, kept) = decide(Some(a), None, &json!({}));
        assert_eq!(write, Some(Some("nakar-theme-a".into())));
        // Another theme with its own: what was before both is not forgotten
        let (write, kept) = decide(Some(b), Some("nakar-theme-a"), &kept);
        assert_eq!(write, Some(Some("nakar-theme-b".into())));
        let (write, _) = decide(None, Some("nakar-theme-b"), &kept);
        assert_eq!(write, Some(None));
        let (_, kept) = decide(Some(a), Some(USUAL), &json!({}));
        assert_eq!(
            decide(None, Some("nakar-theme-a"), &kept).0,
            Some(Some(USUAL.into()))
        );
    }

    #[test]
    fn respects_the_one_the_person_picked() {
        let a = ("/a/cursor", "nakar-theme-a");
        assert_eq!(decide(Some(a), Some("Mine"), &json!({})).0, None);
        // Picked while the theme was on: it stays when the desktop starts again, and when the theme goes
        let (_, kept) = decide(Some(a), None, &json!({}));
        assert_eq!(decide(Some(a), Some(USUAL), &kept).0, None);
        assert_eq!(decide(None, Some("Mine"), &kept).0, None);
    }
}

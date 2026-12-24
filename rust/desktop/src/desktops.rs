//! KWin virtual desktops (`org.kde.KWin.VirtualDesktopManager`).
use anyhow::{Context, Result, bail, ensure};
use serde::Serialize;
use serde_json::json;
use zbus::{
    blocking::{Connection, Proxy},
    zvariant::Value,
};

const KWIN: &str = "org.kde.KWin";
const PATH: &str = "/VirtualDesktopManager";
const IFACE: &str = "org.kde.KWin.VirtualDesktopManager";

#[derive(Debug, Serialize)]
pub struct Desktop {
    pub position: u32,
    pub id: String,
    pub name: String,
    pub current: bool,
}

fn proxy(bus: &Connection) -> Result<Proxy<'_>> {
    Proxy::new(bus, KWIN, PATH, IFACE)
        .context(nakar_language::t("KWin doesn't support virtual desktops"))
}

type DesktopRow = (u32, String, String);

fn read(p: &Proxy<'_>) -> Result<(String, Vec<DesktopRow>)> {
    let current_id: String = p
        .get_property("current")
        .context(nakar_language::t("Couldn't read current desktop"))?;
    let list: Vec<DesktopRow> = p
        .get_property("desktops")
        .context(nakar_language::t("Couldn't read desktop list"))?;
    Ok((current_id, list))
}

pub fn list() -> Result<Vec<Desktop>> {
    let bus =
        Connection::session().context(nakar_language::t("Couldn't connect to the session"))?;
    let p = proxy(&bus)?;
    let (current_id, list) = read(&p)?;
    Ok(list
        .into_iter()
        .map(|(position, id, name)| Desktop {
            position,
            current: id == current_id,
            id,
            name,
        })
        .collect())
}

pub fn change(id: &str) -> Result<()> {
    ensure!(
        !id.is_empty(),
        nakar_language::t("Missing desktop identifier")
    );
    let bus =
        Connection::session().context(nakar_language::t("Couldn't connect to the session"))?;
    let p = proxy(&bus)?;
    p.set_property("current", Value::from(id))
        .context(nakar_language::t("Couldn't switch desktop"))?;
    Ok(())
}

pub fn create(caption: Option<&str>, pos: Option<u32>) -> Result<Desktop> {
    let bus =
        Connection::session().context(nakar_language::t("Couldn't connect to the session"))?;
    let p = proxy(&bus)?;
    let (_, before) = read(&p)?;
    let index = pos.unwrap_or(before.len() as u32);
    let label = caption
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(String::from)
        .unwrap_or_else(|| nakar_language::tr!("Desktop {n}", n = before.len() + 1));
    p.call::<_, _, ()>("createDesktop", &(index, label.as_str()))
        .context(nakar_language::t("Couldn't create desktop"))?;
    let (current_id, after) = read(&p)?;
    let fresh = after
        .into_iter()
        .find(|(_, id, _)| !before.iter().any(|(_, old, _)| old == id))
        .map(|(position, id, name)| Desktop {
            position,
            current: id == current_id,
            id,
            name,
        })
        .unwrap_or(Desktop {
            position: index,
            id: String::new(),
            name: label,
            current: false,
        });
    Ok(fresh)
}

pub fn remove(id: &str) -> Result<()> {
    ensure!(
        !id.is_empty(),
        nakar_language::t("Missing desktop identifier")
    );
    let bus =
        Connection::session().context(nakar_language::t("Couldn't connect to the session"))?;
    let p = proxy(&bus)?;
    let (_, list) = read(&p)?;
    ensure!(
        list.len() > 1,
        nakar_language::t("At least one desktop must remain")
    );
    ensure!(
        list.iter().any(|(_, d, _)| d == id),
        nakar_language::t("That desktop doesn't exist")
    );
    p.call::<_, _, ()>("removeDesktop", &(id,))
        .context(nakar_language::t("Couldn't remove desktop"))?;
    Ok(())
}

pub fn rename(id: &str, caption: &str) -> Result<()> {
    let clean = caption.trim();
    ensure!(
        !id.is_empty(),
        nakar_language::t("Missing desktop identifier")
    );
    ensure!(!clean.is_empty(), nakar_language::t("Name cannot be empty"));
    let bus =
        Connection::session().context(nakar_language::t("Couldn't connect to the session"))?;
    let p = proxy(&bus)?;
    p.call::<_, _, ()>("setDesktopName", &(id, clean))
        .context(nakar_language::t("Couldn't rename desktop"))?;
    Ok(())
}

pub fn order(args: &[String]) -> Result<()> {
    let Some((op, rest)) = args.split_first() else {
        println!("{}", json!({"ok": true, "desktops": list()?}));
        return Ok(());
    };
    match (op.as_str(), rest) {
        ("list", []) => println!("{}", json!({"ok": true, "desktops": list()?})),
        ("change", [id]) => {
            change(id)?;
            println!("{}", json!({"ok": true, "id": id}));
        }
        ("create", []) => {
            let d = create(None, None)?;
            println!("{}", json!({"ok": true, "desktop": d}));
        }
        ("create", [caption]) => {
            let d = create(Some(caption), None)?;
            println!("{}", json!({"ok": true, "desktop": d}));
        }
        ("create", [caption, pos]) => {
            let p: u32 = pos.parse().context(nakar_language::t("Invalid position"))?;
            let d = create(Some(caption), Some(p))?;
            println!("{}", json!({"ok": true, "desktop": d}));
        }
        ("remove", [id]) => {
            remove(id)?;
            println!("{}", json!({"ok": true, "id": id}));
        }
        ("rename", [id, caption]) => {
            rename(id, caption)?;
            println!("{}", json!({"ok": true, "id": id, "name": caption.trim()}));
        }
        _ => bail!(
            "Usage: nakar desktop desktops [list | change ID | create [NAME] [POSITION] | remove ID | rename ID NAME]"
        ),
    }
    Ok(())
}

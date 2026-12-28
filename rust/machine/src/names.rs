//! What people call their computer and its parts.
use std::{fs, path::Path};

/// "HP Victus 16", as its maker wrote it. Many leave the blanks unfilled.
pub fn model(root: &Path) -> String {
    let reads = |n: &str| {
        fs::read_to_string(root.join("sys/class/dmi/id").join(n))
            .map(|t| t.trim().to_owned())
            .unwrap_or_default()
    };
    // untranslated: from here, what makers write
    let blank = |t: &str| {
        let t = t.to_lowercase();
        t.is_empty()
            || t.contains("o.e.m")
            || t.contains("default string")
            || t.starts_with("system ")
            || t.contains("not applicable")
            || t.contains("standard pc")
    };
    let maker = reads("sys_vendor");
    let maker = maker
        .split([',', ' '])
        .next()
        .unwrap_or_default()
        .to_owned();
    // Lenovo keeps the name people know in another place
    let name = if maker.eq_ignore_ascii_case("lenovo") {
        reads("product_version")
    } else {
        reads("product_name")
    };
    match (blank(&maker), blank(&name)) {
        (_, true) => String::new(),
        (true, false) => name,
        (false, false) if name.to_lowercase().starts_with(&maker.to_lowercase()) => name,
        (false, false) => format!("{maker} {name}"),
    }
}

/// "Intel Core i5-13420H", without its decorations.
pub fn processor(root: &Path) -> String {
    let text = fs::read_to_string(root.join("proc/cpuinfo")).unwrap_or_default();
    let name = text
        .lines()
        .find(|l| l.starts_with("model name"))
        .and_then(|l| l.split_once(':'))
        .map_or("", |r| r.1);
    let name = name.split(" @ ").next().unwrap_or_default();
    let name = name.split(" with ").next().unwrap_or_default();
    let name = name.replace("(R)", "").replace("(TM)", "");
    name.split_whitespace()
        .filter(|w| {
            !matches!(*w, "CPU" | "Processor" | "Gen")
                && !w.ends_with("-Core")
                && !w.ends_with("th")
        })
        .collect::<Vec<_>>()
        .join(" ")
}

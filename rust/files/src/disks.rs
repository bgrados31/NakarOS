use super::*;
fn unescape(t: &str) -> String {
    let mut b = t.as_bytes();
    let mut out = vec![];
    while let Some((&c, rest)) = b.split_first() {
        if c == b'\\'
            && rest.len() >= 3
            && let Ok(n) = u8::from_str_radix(std::str::from_utf8(&rest[..3]).unwrap_or(""), 8)
        {
            out.push(n);
            b = &rest[3..]
        } else {
            out.push(c);
            b = rest
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}
pub fn mounts() -> Vec<(String, String)> {
    fs::read_to_string("/proc/mounts")
        .unwrap_or_default()
        .lines()
        .filter_map(|l| {
            let mut it = l.split_whitespace();
            Some((unescape(it.next()?), unescape(it.next()?)))
        })
        .collect()
}
pub fn size(n: u64) -> String {
    let mut x = n as f64;
    for u in ["B", "KB", "MB", "GB", "TB"] {
        if x < 1000. || u == "TB" {
            return if x >= 10. || matches!(u, "B" | "KB") {
                format!("{x:.0} {u}")
            } else {
                nakar_language::decimal(format!("{x:.1} {u}"))
            };
        }
        x /= 1000.
    }
    unreachable!()
}
fn text(v: &V) -> &str {
    v.as_str().unwrap_or("")
}
fn devices() -> Vec<V> {
    fn traverse(list: &V, disk: Option<&V>, v: &mut Vec<V>) {
        for d in list.as_array().into_iter().flatten() {
            let parent = disk.unwrap_or(d);
            let mut x = d.clone();
            x["disk"] = parent["path"].clone();
            x["loop"] = json!(parent["type"] == "loop");
            let external = [d, parent]
                .iter()
                .any(|d| ["hotplug", "rm"].iter().any(|k| d[k] == true || d[k] == 1));
            let loop_own = x["loop"] == true
                && fs::read_to_string(format!(
                    "/sys/block/{}/loop/backing_file",
                    name(Path::new(text(&parent["path"])))
                ))
                .is_ok_and(|p| {
                    fs::metadata(p.trim().trim_end_matches(" (deleted)"))
                        .is_ok_and(|m| m.uid() == rustix::process::getuid().as_raw())
                });
            x["external"] = json!(external || loop_own);
            v.push(x);
            traverse(&d["children"], Some(parent), v)
        }
    }
    let mut v = vec![];
    if let Ok(r) = Command::new("lsblk")
        .args([
            "-J",
            "-b",
            "-o",
            "PATH,PKNAME,TYPE,FSTYPE,LABEL,SIZE,MOUNTPOINTS,HOTPLUG,RM",
        ])
        .output()
        && let Ok(t) = serde_json::from_slice::<V>(&r.stdout)
    {
        traverse(&t["blockdevices"], None, &mut v)
    }
    v
}
fn dot(d: &V) -> Option<&str> {
    d["mountpoints"]
        .as_array()?
        .iter()
        .filter_map(V::as_str)
        .find(|m| !m.is_empty())
}
fn udisks(op: &str, dev: &str) -> Result<String> {
    let r = Command::new("udisksctl")
        .args([op, "-b", dev, "--no-user-interaction"])
        .output()?;
    let txt = format!(
        "{}{}",
        String::from_utf8_lossy(&r.stdout),
        String::from_utf8_lossy(&r.stderr)
    );
    if r.status.success() {
        return Ok(txt.trim().into());
    }
    let text = txt.to_lowercase();
    let has = |a: &[&str]| a.iter().any(|w| text.contains(w));
    // untranslated: from here
    let in_use = has(&["busy", "en uso"]);
    let forbidden = has(&["notauthorized", "not authorized"]);
    let bad_format = has(&["wrong fs type", "unknown filesystem", "bad superblock"]);
    let missing = has(&["no such", "doesn't exist", "not found"]);
    // untranslated: to here
    bail!(
        "{}",
        if in_use {
            t("is in use: close any open files or apps using it")
        } else if forbidden {
            t("no permission")
        } else if bad_format {
            t("unrecognized filesystem format")
        } else if missing {
            t("no longer connected")
        } else {
            txt.lines().last().unwrap_or(t("udisks failed"))
        }
    )
}
pub fn order(op: &str, a: &[String]) -> Result<V> {
    let devs = devices();
    if op == "drives" {
        let mut v = vec![
            json!({"path":glib::home_dir(),"label":t("Home"),"glyph":"home"}),
            json!({"path":"/","label":t("System"),"glyph":"drive"}),
        ];
        for (dev, mnt) in mounts() {
            if ["/run/media/", "/media/", "/mnt/"]
                .iter()
                .any(|p| mnt.starts_with(p))
                && !v.iter().any(|x| x["path"] == mnt)
            {
                let d = devs.iter().find(|d| d["path"] == dev);
                v.push(json!({"path":mnt,"label":name(Path::new(&mnt)),"glyph":"usb","dev":if d.is_some(){&dev}else{""},"eject":d.is_some_and(|d|d["external"]==true)}))
            }
        }
        v.retain_mut(|x| {
            if let Some((f, t)) = space(Path::new(text(&x["path"]))) {
                x["free"] = json!(f);
                x["total"] = json!(t);
                x["mounted"] = json!(true);
                true
            } else {
                false
            }
        });
        for d in devs {
            if d["external"] == true
                && dot(&d).is_none()
                && !matches!(
                    text(&d["fstype"]),
                    "" | "swap" | "crypto_LUKS" | "LVM2_member" | "linux_raid_member" | "squashfs"
                )
            {
                let n = d["size"].as_u64().unwrap_or(0);
                let mut label = text(&d["label"]).to_owned();
                if label.is_empty() {
                    label = tr!("{size} USB drive", size = size(n))
                }
                v.push(json!({"path":"","dev":d["path"],"glyph":"usb","mounted":false,"eject":true,"label":label,"free":0,"total":n}))
            }
        }
        return Ok(ok(json!({"drives":v})));
    }
    let dev = a.first().context(t("missing drive"))?;
    let Some(d) = devs.iter().find(|d| d["path"] == *dev) else {
        return Ok(resp(
            op == "eject",
            if op == "eject" {
                t("Already removed")
            } else {
                t("no longer connected")
            },
            json!({}),
        ));
    };
    ensure!(d["external"] == true, "{}", t("not an external drive"));
    if op == "mount" {
        if let Some(p) = dot(d) {
            return Ok(ok(json!({"path":p})));
        }
        let output = udisks("mount", dev)
            .map_err(|e| anyhow::anyhow!("{}", tr!("could not open: {e}", e = e)))?;
        let (_, p) = output
            .split_once(" at ")
            .context(t("could not open: udisks failed"))?;
        return Ok(ok(json!({"path":p.trim_end_matches('.')})));
    }
    let mut n = text(&d["label"]).to_owned();
    if n.is_empty() {
        n = name(Path::new(dev))
    }
    if dot(d).is_some()
        && let Err(e) = udisks("unmount", dev)
    {
        if e.to_string() == t("is in use: close any open files or apps using it") {
            bail!(
                "{}",
                tr!(
                    "\"{n}\" is in use: close anything open on it and try ejecting again",
                    n = n
                )
            )
        }
        bail!("{}", tr!("Could not eject \"{n}\": {e}", n = n, e = e))
    }
    for x in devices() {
        if x["disk"] == d["disk"]
            && x["path"] != *dev
            && dot(&x).is_some()
            && udisks("unmount", text(&x["path"])).is_err()
        {
            return Ok(resp(
                true,
                tr!(
                    "\"{n}\" was unmounted, but another partition on the drive is still in use",
                    n = n
                ),
                json!({}),
            ));
        }
    }
    let _ = udisks(
        if d["loop"] == true {
            "loop-delete"
        } else {
            "power-off"
        },
        text(&d["disk"]),
    );
    Ok(resp(
        true,
        tr!("You can safely remove \"{n}\"", n = n),
        json!({}),
    ))
}
#[test]
fn mount() {
    assert_eq!(
        unescape(r"/run/media/t/M\303\272sica\040USB"),
        "/run/media/t/Música USB"
    )
}

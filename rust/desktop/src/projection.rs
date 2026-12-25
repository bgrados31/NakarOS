//! `nakar desktop projection [MODE]`: how the computer shares the picture with a projector or a second screen.
//!
//! `pc`, only the computer's screen; `mirror`, the same on all; `extend`, one beside the other; `second`, only the other ones. KWin keeps what was
//! chosen for each set of screens, brings it back when they are connected again, and never leaves all of them off: nothing has to watch here.
use anyhow::{Context, Result, bail, ensure};
use nakar_language::t;
use serde_json::{Value as V, json};
use std::{env, fs, path::Path, process::Command};

const MODES: [&str; 4] = ["pc", "mirror", "extend", "second"];

#[derive(Clone, Debug, Default, PartialEq)]
struct Screen {
    id: u64,
    name: String,
    label: String,
    on: bool,
    /// The one it repeats, or 0
    repeats: u64,
    /// 1 is the main one
    priority: u64,
    x: i64,
    y: i64,
    width: i64,
    height: i64,
}
impl Screen {
    fn own(&self) -> bool {
        ["eDP", "LVDS", "DSI"]
            .iter()
            .any(|k| self.name.starts_with(k))
    }
    fn covers(&self, o: &Screen) -> bool {
        self.x < o.x + o.width
            && o.x < self.x + self.width
            && self.y < o.y + o.height
            && o.y < self.y + self.height
    }
}

fn doctor() -> String {
    env::var("NAKAR_KSCREEN_DOCTOR")
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "kscreen-doctor".into())
}

fn read() -> Result<Vec<Screen>> {
    let out = Command::new(doctor())
        .arg("-j")
        .output()
        .context(t("Couldn't read the screens"))?;
    ensure!(out.status.success(), t("Couldn't read the screens"));
    let text = String::from_utf8_lossy(&out.stdout);
    let clean = &text[text.find('{').context(t("Couldn't read the screens"))?..];
    let all: V = serde_json::from_str(clean.trim_end_matches(|c| c != '}'))
        .context(t("Couldn't read the screens"))?;
    Ok(all["outputs"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|o| o["connected"] != false)
        .map(screen)
        .collect())
}

fn screen(o: &V) -> Screen {
    let name = o["name"].as_str().unwrap_or_default().to_owned();
    let mode = o["modes"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|m| m["id"] == o["currentModeId"]);
    let side = |k: &str| mode.and_then(|m| m["size"][k].as_i64()).unwrap_or(1920) as f64;
    let scale = o["scale"].as_f64().filter(|s| *s > 0.0).unwrap_or(1.0);
    let (mut w, mut h) = (side("width") / scale, side("height") / scale);
    // 2 and 8: on its side
    if matches!(o["rotation"].as_u64(), Some(2 | 8)) {
        (w, h) = (h, w);
    }
    let maker = o["manufacturer"].as_str().unwrap_or_default();
    let label = format!("{maker} {}", o["model"].as_str().unwrap_or_default());
    let label = Some(label.trim().to_owned()).filter(|l| !l.is_empty());
    Screen {
        id: o["id"].as_u64().unwrap_or(0),
        label: label
            .or_else(|| called(&name))
            .unwrap_or_else(|| name.clone()),
        on: o["enabled"] == true,
        repeats: o["replicationSource"].as_u64().unwrap_or(0),
        priority: o["priority"].as_u64().unwrap_or(0),
        x: o["pos"]["x"].as_i64().unwrap_or(0),
        y: o["pos"]["y"].as_i64().unwrap_or(0),
        width: w.round() as i64,
        height: h.round() as i64,
        name,
    }
}

/// What the screen says it is called.
fn called(name: &str) -> Option<String> {
    let end = format!("-{name}");
    let card = fs::read_dir("/sys/class/drm")
        .ok()?
        .flatten()
        .find(|e| e.file_name().to_string_lossy().ends_with(&end))?;
    let edid = fs::read(card.path().join("edid")).ok()?;
    edid.get(54..126)?
        .as_chunks::<18>()
        .0
        .iter()
        .find(|d| d[..4] == [0, 0, 0, 0xFC])
        .map(|d| {
            String::from_utf8_lossy(&d[5..])
                .trim_matches(['\0', ' ', '\n'])
                .to_owned()
        })
        .filter(|s| !s.is_empty())
}

/// The computer's own: the laptop's or, in one without it, the one that was the main one before any was turned off.
fn main_one(all: &[Screen], before: &str) -> Option<usize> {
    all.iter()
        .position(Screen::own)
        .or_else(|| {
            all.iter()
                .position(|s| s.name == before && all.iter().any(|o| !o.on))
        })
        .or_else(|| {
            (0..all.len())
                .filter(|&i| all[i].on)
                .min_by_key(|&i| (all[i].priority, all[i].x))
        })
        .or((!all.is_empty()).then_some(0))
}

fn mode_of(all: &[Screen], main: usize) -> &'static str {
    let mut others = all
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != main)
        .map(|(_, s)| s)
        .peekable();
    if others.peek().is_none() {
        return "pc";
    }
    if !all[main].on {
        return "second";
    }
    let lit: Vec<_> = others.filter(|s| s.on).collect();
    if lit.is_empty() {
        "pc"
    } else if lit.iter().any(|s| s.repeats != 0) {
        "mirror"
    } else {
        "extend"
    }
}

/// What to ask `kscreen-doctor` for, all of it at once: KWin accepts it whole or leaves everything as it was.
fn plan(all: &[Screen], main: usize, mode: &str) -> Vec<String> {
    let (lit_main, lit_others) = (mode != "second", mode != "pc");
    let mut args = Vec::new();
    let mut say = |s: &Screen, what: String| args.push(format!("output.{}.{what}", s.name));
    // The one that stays goes first
    let mut order: Vec<usize> = (0..all.len()).filter(|i| *i != main).collect();
    order.insert(if lit_main { 0 } else { order.len() }, main);
    let mut placed: Vec<Screen> = Vec::new();
    let mut rank = 0;
    for i in order {
        let s = &all[i];
        let on = if i == main { lit_main } else { lit_others };
        if !on {
            if s.repeats != 0 {
                say(s, "mirror.none".into());
            }
            say(s, "disable".into());
            continue;
        }
        say(s, "enable".into());
        rank += 1;
        say(s, format!("priority.{rank}"));
        if mode == "mirror" && i != main {
            say(s, format!("mirror.{}", all[main].name));
            continue;
        }
        if s.repeats != 0 {
            say(s, "mirror.none".into());
        }
        // Where it was, unless it would be over another one: then, to the right of all
        let mut here = s.clone();
        if placed.iter().any(|p| p.covers(&here)) {
            here.x = placed.iter().map(|p| p.x + p.width).max().unwrap_or(0);
            here.y = placed[0].y;
            say(s, format!("position.{},{}", here.x, here.y));
        }
        placed.push(here);
    }
    args
}

fn state(all: &[Screen], before: &str) -> V {
    let Some(main) = main_one(all, before) else {
        return json!({"mode": "pc", "main": null, "others": []});
    };
    let tell = |s: &Screen| json!({"name": s.name, "label": s.label, "on": s.on, "own": s.own()});
    let others: Vec<V> = (0..all.len())
        .filter(|i| *i != main)
        .map(|i| tell(&all[i]))
        .collect();
    json!({"mode": mode_of(all, main), "main": tell(&all[main]), "others": others})
}

pub fn order(args: &[String]) -> Result<()> {
    let file = super::state()?.join("projection");
    let before = remembered(&file);
    let mut all = read()?;
    if let [mode] = args {
        ensure!(MODES.contains(&mode.as_str()), "{USAGE}");
        let main = main_one(&all, &before).context(t("Couldn't read the screens"))?;
        ensure!(all.len() > 1 || mode == "pc", t("There is only one screen"));
        remember(&file, &all[main].name)?;
        let out = Command::new(doctor())
            .args(plan(&all, main, mode))
            .output()?;
        all = read()?;
        let done = main_one(&all, &remembered(&file)).is_some_and(|m| mode_of(&all, m) == mode);
        ensure!(
            out.status.success() && done,
            t("The screens did not accept the change")
        );
    } else if !args.is_empty() {
        bail!("{USAGE}");
    }
    println!("{}", state(&all, &remembered(&file)));
    Ok(())
}
const USAGE: &str = "Usage: nakar desktop projection [pc | mirror | extend | second]";

fn remembered(file: &Path) -> String {
    fs::read_to_string(file).unwrap_or_default()
}
fn remember(file: &Path, name: &str) -> Result<()> {
    fs::create_dir_all(file.parent().context("")?)?;
    Ok(fs::write(file, name)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn pair() -> Vec<Screen> {
        let one = |id, name: &str, x, priority| Screen {
            id,
            name: name.into(),
            on: true,
            x,
            priority,
            width: 1536,
            height: 864,
            ..Default::default()
        };
        vec![one(2, "HDMI-A-1", 1536, 2), one(1, "eDP-1", 0, 1)]
    }

    #[test]
    fn says_how_the_screens_are() {
        let mut all = pair();
        assert_eq!(main_one(&all, ""), Some(1));
        assert_eq!(mode_of(&all, 1), "extend");
        all[0].repeats = 1;
        assert_eq!(mode_of(&all, 1), "mirror");
        all[0].on = false;
        assert_eq!(mode_of(&all, 1), "pc");
        (all[0].on, all[1].on) = (true, false);
        assert_eq!(mode_of(&all, 1), "second");
        assert_eq!(mode_of(&all[1..], 0), "pc");
    }

    #[test]
    fn without_a_laptop_screen_the_main_one_is_kept() {
        let mut all = pair();
        all[1].name = "DP-1".into();
        assert_eq!(
            main_one(&all, "HDMI-A-1"),
            Some(1),
            "all on: the one KWin has first"
        );
        all[1].on = false;
        assert_eq!(
            main_one(&all, "DP-1"),
            Some(1),
            "off, but it was the main one"
        );
    }

    #[test]
    fn asks_for_it_in_one_go() {
        let mut all = pair();
        let ask = |all: &[Screen], mode| plan(all, 1, mode).join(" ").replace("output.", "");
        assert_eq!(
            ask(&all, "pc"),
            "eDP-1.enable eDP-1.priority.1 HDMI-A-1.disable"
        );
        assert_eq!(
            ask(&all, "second"),
            "HDMI-A-1.enable HDMI-A-1.priority.1 eDP-1.disable"
        );
        assert_eq!(
            ask(&all, "mirror"),
            "eDP-1.enable eDP-1.priority.1 HDMI-A-1.enable HDMI-A-1.priority.2 HDMI-A-1.mirror.eDP-1"
        );
        (all[0].repeats, all[0].x) = (1, 0);
        assert_eq!(
            ask(&all, "extend"),
            "eDP-1.enable eDP-1.priority.1 HDMI-A-1.enable HDMI-A-1.priority.2 HDMI-A-1.mirror.none HDMI-A-1.position.1536,0"
        );
    }
}

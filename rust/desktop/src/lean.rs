//! Quickshell with half the memory, and without waking a second graphics card. These variables are only for our own windows:
//! the programs opened from them get a clean environment (`clean`), so games can still use the powerful card.
use std::{env, path::Path, process::Command};

/// Names of the variables set here, for `clean`.
const MARK: &str = "NAKAR_LEAN";
/// Quickshell's allocator keeps many half-empty pools; two are plenty for a window, and what is freed goes back after a second.
const POOLS: &str = "narenas:2,dirty_decay_ms:1000,muzzy_decay_ms:0";
const MESA: &str = "/run/opengl-driver/share/glvnd/egl_vendor.d/50_mesa.json";

pub fn lean(order: &mut Command) {
    let mut set = vec![("MALLOC_CONF", POOLS)];
    // Loading NVIDIA's driver only costs memory and battery when the screen is drawn by the other card
    if Path::new(MESA).is_file() && super::card::spare_nvidia() {
        set.push(("__EGL_VENDOR_LIBRARY_FILENAMES", MESA));
    }
    // What the user has set by hand stays
    set.retain(|(name, _)| env::var_os(name).is_none());
    let names: Vec<_> = set.iter().map(|v| v.0).collect();
    order.env(MARK, names.join(",")).envs(set);
}

/// Removes from this process what `lean` set in the window that called it.
pub fn clean() {
    let Ok(names) = env::var(MARK) else { return };
    for name in names.split(',').filter(|n| !n.is_empty()).chain([MARK]) {
        // SAFETY: called first thing in `main`, before there are other threads.
        unsafe { env::remove_var(name) };
    }
}

/// What a program needs to draw with the powerful card, when there are two.
fn powerful() -> Vec<(&'static str, String)> {
    let report = nakar_machine::detect(Path::new("/"));
    let strong = nakar_machine::graphics::strong(&report);
    strong.map_or_else(Vec::new, |(s, _)| nakar_machine::graphics::asking(s))
}

/// `nakar run PROGRAM…`: a program from outside, with a clean environment.
pub fn run(args: &[String]) -> i32 {
    use std::os::unix::process::CommandExt;
    let strong = args.first().is_some_and(|a| a == "--strong");
    let Some((program, rest)) = args[usize::from(strong)..].split_first() else {
        eprintln!("Usage: nakar run [--strong] PROGRAM [ARGUMENT…]");
        return 2;
    };
    let mut order = Command::new(program);
    if strong {
        order.envs(powerful());
    }
    eprintln!("{program}: {}", order.args(rest).exec());
    127
}

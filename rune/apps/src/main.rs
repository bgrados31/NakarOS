//! Single multi-call binary for all 16 NakarOS desktop windows drawn with Rune.
//! Dispatches by symlink name (`nakar-<app>-window`) or first argument (`nakar-apps <app> [arg]`).
use std::{env, os::unix::process::CommandExt, path::Path, process::{self, Command}};

const APPS: &[(&str, fn())] = &[
    ("activity", nakar_activity_window::main),
    ("calculator", nakar_calculator_window::main),
    ("capture", nakar_capture_window::main),
    ("clock", nakar_clock_window::main),
    ("documents", nakar_documents_window::main),
    ("files", nakar_files_window::main),
    ("gallery", nakar_gallery_window::main),
    ("installer", nakar_installer_window::main),
    ("music", nakar_music_window::main),
    ("packages", nakar_packages_window::main),
    ("player", nakar_player_window::main),
    ("settings", nakar_settings_window::main),
    ("store", nakar_store_window::main),
    ("terminal", nakar_terminal_window::main),
    ("themes", nakar_themes_window::main),
    ("welcome", nakar_welcome_window::main),
];

fn from_argv0(argv0: &str) -> Option<&str> {
    let base = Path::new(argv0).file_name()?.to_str()?;
    base.strip_prefix("nakar-")
        .and_then(|s| s.strip_suffix("-window"))
        .filter(|s| !s.is_empty())
}

fn dispatch(name: &str) -> Option<fn()> {
    APPS.iter().find(|(n, _)| *n == name).map(|(_, f)| *f)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if let Some(name) = args.first().and_then(|a| from_argv0(a))
        && let Some(run) = dispatch(name)
    {
        run();
        return;
    }
    if let Some(name) = args.get(1)
        && let Some(run) = dispatch(name)
    {
        // Re-exec through the sibling symlink when present so argv[0] and argv[1..] match direct calls.
        if let Ok(exe) = env::current_exe()
            && let Some(dir) = exe.parent()
        {
            let link = dir.join(format!("nakar-{name}-window"));
            if link.is_file() {
                let err = Command::new(&link).args(&args[2..]).exec();
                eprintln!("nakar-apps: {err}");
                process::exit(127);
            }
        }
        if let Some(arg) = args.get(2)
            && env::var_os("NAKAR_FILE").is_none_or(|v| v.is_empty())
        {
            // SAFETY: called before any threads are spawned.
            unsafe { env::set_var("NAKAR_FILE", arg) };
        }
        run();
        return;
    }
    let names: Vec<&str> = APPS.iter().map(|(n, _)| *n).collect();
    eprintln!("Usage: nakar-apps <{}> [arg]", names.join("|"));
    process::exit(2);
}

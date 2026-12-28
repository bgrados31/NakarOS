//! Single program for all of NakarOS: `nakar service | machine | watcher | image | record | paste ...`.
use std::{env, process::exit};

fn main() {
    nakar_desktop::lean::clean();
    if env::args_os()
        .nth(1)
        .is_some_and(|s| s == "files" || s == "recent")
    {
        exit(nakar_files::main(env::args_os().skip(1).collect()))
    }
    let args: Vec<String> = env::args().skip(1).collect();
    let rest = args.get(1..).unwrap_or_default();
    exit(match args.first().map(String::as_str) {
        Some("service") => nakar_service::main(rest),
        Some("machine") => nakar_machine::main(rest),
        Some("watcher") => nakar_watchers::main(rest),
        Some("image") => nakar_images::main(rest),
        Some("record") => nakar_recorder::main(rest),
        Some("paste") => nakar_paste::main(rest),
        Some("mode") => nakar_desktop::mode(rest),
        Some("library") => nakar_library::main(rest),
        Some("search") => nakar_finder::main(rest),
        Some("calculate") => nakar_finder::calculator::main(rest),
        Some("packages") => nakar_packages::main(rest),
        Some("settings") => nakar_settings::main(rest),
        Some("activity") => nakar_activity::main(rest),
        Some("understand") => nakar_orders::main(rest),
        Some("voice") => nakar_voice::main(rest),
        Some("sky") => nakar_sky::main(rest),
        Some("errand") => nakar_helpers::errand(rest),
        Some("downloads") => nakar_helpers::downloads(rest),
        Some("memories") => nakar_helpers::memories(rest),
        Some("bottle") => nakar_helpers::bottle(rest),
        Some("agent") => nakar_agent::main(rest),
        Some("documents") => nakar_documents::main(rest),
        Some("music") => nakar_music::main(rest),
        Some("store") => nakar_store::main(rest),
        Some("session") => nakar_session::main(rest),
        Some("installer") => nakar_installer::main(rest),
        Some("update") => nakar_update::main(rest),
        Some("photo") => nakar_media::photo(rest),
        Some("audio") => nakar_media::audio(rest),
        Some("trash") => nakar_media::trash(rest),
        Some("desktop") => nakar_desktop::desktop(rest),
        Some("nako") => nakar_desktop::desktop(&args),
        Some("app") => nakar_desktop::app(rest),
        Some("background") => nakar_desktop::background(rest),
        Some("show") => nakar_desktop::show_file(rest),
        Some(n @ ("theme" | "agents")) => utility(n, rest),
        Some("run") => nakar_desktop::lean::run(rest),
        Some("terminal") => nakar_desktop::terminal_in(rest),
        Some("hello") => nakar_desktop::hello(),
        _ => {
            eprintln!(
                "Usage: nakar nako [SENTENCE] | app NAME [FILE] | show FILE | terminal [FOLDER] | hello | paste [TEXT]\n       nakar mode light|dark|auto | background FILE|theme | theme | agents [help]\n       nakar voice | sky | errand | downloads | memories | bottle | agent | desktop | update\n\nWhat the apps and the desktop use: nakar service | machine | watcher | image | record | library | search | calculate | packages |\n       settings | activity | understand | documents | music | store | session | photo | audio | trash | run | installer"
            );
            2
        }
    });
}

/// `nakar theme` and `nakar agents` are scripts: shipped with data or, during development, on PATH.
fn utility(name: &str, args: &[String]) -> i32 {
    use std::os::unix::process::CommandExt;
    let name = format!("nakar-{name}");
    let its = env::var_os("NAKAR_DATA")
        .map(|d| std::path::Path::new(&d).join("utilities").join(&name))
        .filter(|r| r.is_file());
    let error = std::process::Command::new(its.unwrap_or_else(|| name.clone().into()))
        .args(args)
        .exec();
    eprintln!("{name}: {error}");
    1
}

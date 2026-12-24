//! Photos, thumbnails, music, and playlists library (`nakar library …`).

mod common;
mod lists;
mod music;
mod photos;
mod thumbnails;

pub use lists::{PublicListInfo, load_local_lists};
pub use music::{ItemMusic, music_folder, parse_file, read_fast_cache, scan_music};

/// Entry point for `nakar library SUBCOMMAND [args...]`.
pub fn main(args: &[String]) -> i32 {
    common::ignore_sigpipe();
    let rest = args.get(1..).unwrap_or_default();
    match args.first().map(String::as_str) {
        Some("photos") => photos::main(rest),
        Some("thumbnails") => thumbnails::main(rest),
        Some("music") => music::main(rest),
        Some("lists") => lists::list(),
        Some("list") => lists::read(rest),
        Some("list-save") => lists::save(rest),
        Some("list-delete") => lists::delete(rest),
        Some("list-name") => lists::rename(rest),
        _ => {
            eprintln!(
                "Usage: nakar library photos | thumbnails | music | lists | list | list-save | list-delete | list-name"
            );
            2
        }
    }
}

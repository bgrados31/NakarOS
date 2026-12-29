//! The parts written in Blood (blood/nakar), as a static library. `NAKAR_BLOOD_LIB` gives its folder when it is already built.
use std::{env, fs, path::Path, process::Command};

fn main() {
    let from = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../blood/nakar");
    println!("cargo:rerun-if-env-changed=NAKAR_BLOOD_LIB");
    println!("cargo:rerun-if-changed={}", from.display());
    if let Ok(entries) = fs::read_dir(&from) {
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name.ends_with(".blood") || name == "package.lock" {
                println!("cargo:rerun-if-changed={}", path.display());
            }
        }
    }
    let at = env::var("NAKAR_BLOOD_LIB").unwrap_or_else(|_| {
        let out = env::var("OUT_DIR").unwrap();
        let done = Command::new("blood").args(["build", "--emit", "staticlib", "-o"]).arg(format!("{out}/libnakar.a")).current_dir(&from).status();
        assert!(done.is_ok_and(|s| s.success()), "blood could not build blood/nakar");
        out
    });
    println!("cargo:rustc-link-search=native={at}");
    println!("cargo:rustc-link-lib=static=nakar");
    for l in ["m", "dl", "pthread"] { println!("cargo:rustc-link-lib={l}"); }
}

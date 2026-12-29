//! The parts written in Blood (blood/nakar), as a static library. `NAKAR_BLOOD_LIB` gives its folder when it is already built.
use std::{env, path::Path, process::Command};

fn main() {
    let from = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../blood/nakar");
    println!("cargo:rerun-if-env-changed=NAKAR_BLOOD_LIB");
    println!("cargo:rerun-if-changed={}", from.display());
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

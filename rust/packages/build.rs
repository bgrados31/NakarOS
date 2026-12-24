fn main() {
    pkg_config::Config::new()
        .probe("libarchive")
        .expect("Packages needs libarchive");
}

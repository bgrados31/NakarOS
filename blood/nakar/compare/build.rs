fn main() {
    let at = std::env::var("NAKAR_BLOOD_LIB").expect("NAKAR_BLOOD_LIB: the folder of libnakar.a");
    println!("cargo:rustc-link-search=native={at}");
    println!("cargo:rustc-link-lib=static=nakar");
    for l in ["m", "dl", "pthread"] { println!("cargo:rustc-link-lib={l}"); }
}

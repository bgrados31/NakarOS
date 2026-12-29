fn main() {
    let at = std::env::var("NAKAR_INI_LIB").expect("NAKAR_INI_LIB: the folder of libnakar_ini.a");
    println!("cargo:rustc-link-search=native={at}");
    println!("cargo:rustc-link-lib=static=nakar_ini");
    for l in ["m", "dl", "pthread"] { println!("cargo:rustc-link-lib={l}"); }
}

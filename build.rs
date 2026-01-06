use std::env;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=cpp/wrapper.h");
    println!("cargo:rerun-if-changed=cpp/lib.cpp");

    cc::Build::new()
        .cpp(true)
        .file("cpp/lib.cpp")
        .flag_if_supported("/std:c++17")
        .compile("stringutils");

    let bindings = bindgen::Builder::default()
        .header("cpp/wrapper.h")
        .allowlist_function("string_.*")
        .allowlist_function("string_free")
        .clang_arg("-xc++")
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .generate()
        .expect("bindgen failed – install LLVM if you haven't");

    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    bindings.write_to_file(out.join("bindings.rs")).unwrap();
}
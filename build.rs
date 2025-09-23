extern crate bindgen;

use std::env;
use std::path::PathBuf;

fn main() {
    cc::Build::new()
        .file("src/wrappers/crypt_wrapper.c")
        .compile("crypt_wrapper");
    println!("cargo:rustc-link-lib=crypt");

    let bindings = bindgen::Builder::default()
        .header("src/wrappers/crypt_wrapper.h") // Header for your C wrapper
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .generate()
        .expect("Unable to generate bindings");

    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
    bindings
        .write_to_file(out_path.join("bindings.rs"))
        .expect("Couldn't write bindings!");
}

//! Gives the dynamic library a name that does not depend on where it was built.
//!
//! Without this the macOS library records the full path of the build directory as its own
//! name, and a program linked against a released copy would look for it at that path. With it
//! the library is looked for wherever the program's run path says, the same as on Linux.

fn main() {
    let os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    match os.as_str() {
        "macos" => {
            println!("cargo:rustc-cdylib-link-arg=-Wl,-install_name,@rpath/libkpm_lib.dylib")
        }
        "linux" => println!("cargo:rustc-cdylib-link-arg=-Wl,-soname,libkpm_lib.so"),
        _ => {}
    }
}

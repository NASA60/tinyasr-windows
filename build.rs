//! Puts the icon, the version and the manifest into the .exe, and adds what Microsoft's WebView2 loader needs.

use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/app.rc");
    println!("cargo:rerun-if-changed=assets/app.manifest");
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=assets/msvc_shims.c");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let out = std::env::var("OUT_DIR").unwrap();
    let run = |c: &mut Command| assert!(c.status().expect("llvm-mingw is not on PATH").success());
    run(Command::new("x86_64-w64-mingw32-windres").args(["-I", "assets", "assets/app.rc", "-O", "coff", "-o"]).arg(format!("{out}/app.o")));
    println!("cargo:rustc-link-arg={out}/app.o");
    run(Command::new("x86_64-w64-mingw32-clang").args(["-O2", "-c", "assets/msvc_shims.c", "-o"]).arg(format!("{out}/shims.o")));
    println!("cargo:rustc-link-arg={out}/shims.o");
}

// Changed for TinyASR Desktop: Microsoft's loader is linked in, instead of needing WebView2Loader.dll.
fn main() {
    println!("cargo:rustc-link-search=native={}/x64", std::env::var("CARGO_MANIFEST_DIR").unwrap());
    println!("cargo:rustc-link-lib=advapi32");
}

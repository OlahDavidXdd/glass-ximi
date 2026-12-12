fn main() {
    // 16 KB page-size devices (Android 15+) need this; NDK r27 does not default to it.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android") {
        println!("cargo:rustc-link-arg=-Wl,-z,max-page-size=16384");
    }
}

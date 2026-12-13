fn main() {
    // Google Play rejects native libraries whose ELF LOAD segments are not 16 KB aligned
    // (Android 15+ devices with 16 KB memory pages). NDK r28+ does it by default for the
    // 64-bit ABIs only, and an older NDK not at all: force it for every Android ABI.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android") {
        println!("cargo:rustc-link-arg=-Wl,-z,max-page-size=16384");
    }
    tauri_build::build()
}

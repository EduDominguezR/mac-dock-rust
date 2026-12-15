fn main() {
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os == "windows" {
        for lib in [
            "user32", "kernel32", "gdi32", "shell32", "ole32", "cfgmgr32", "shcore",
        ] {
            println!("cargo:rustc-link-lib={lib}");
        }
    }
}

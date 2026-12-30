fn main() {
    let target_env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os == "windows" {
        // El exe final es de subsistema windows (sin consola); las salidas
        // de sonda usan AttachConsole (macdock-native::console_println).
        if target_env == "msvc" {
            println!("cargo:rustc-link-arg=/SUBSYSTEM:WINDOWS");
        } else {
            println!("cargo:rustc-link-arg=-Wl,--subsystem,windows");
        }
    }
}

fn main() {
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os == "windows" {
        // dwmapi/shlwapi/winhttp/gdiplus/powrprof/dxva2/wlanapi/msimg32/uxtheme
        // completan las familias de la Ola 1; cfgmgr32 ya estaba.
        for lib in [
            "user32", "kernel32", "gdi32", "gdiplus", "shell32", "ole32", "cfgmgr32", "shcore",
            "dwmapi", "shlwapi", "winhttp", "powrprof", "dxva2", "wlanapi", "msimg32", "uxtheme",
            "bthprops", "advapi32", "ntdll", "psapi",
        ] {
            println!("cargo:rustc-link-lib={lib}");
        }
    }
}

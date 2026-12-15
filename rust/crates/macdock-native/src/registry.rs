//! Lectura mínima del registro (solo HKCU, solo lectura): el tema claro
//! del sistema que usa el Dock (`ReadTheme`, Dock.cs:2954) y valores de
//! respaldo en seco. Nunca escribe.

use crate::wide;

const HKEY_CURRENT_USER: isize = 0x8000_0001u32 as isize;
const KEY_READ: u32 = 0x20019;
const REG_DWORD: u32 = 4;
const ERROR_SUCCESS: i32 = 0;

extern "system" {
    fn RegOpenKeyExW(
        key: isize,
        subkey: *const u16,
        options: u32,
        access: u32,
        result: *mut isize,
    ) -> i32;
    fn RegQueryValueExW(
        key: isize,
        name: *const u16,
        reserved: *mut std::ffi::c_void,
        kind: *mut u32,
        data: *mut u8,
        size: *mut u32,
    ) -> i32;
    fn RegCloseKey(key: isize) -> i32;
}

/// DWORD de HKCU\<subkey>\<name>, o None si no existe/no es DWORD.
pub fn read_hkcu_dword(subkey: &str, name: &str) -> Option<i32> {
    unsafe {
        let sub = wide(subkey);
        let mut handle: isize = 0;
        if RegOpenKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, KEY_READ, &mut handle) != ERROR_SUCCESS
        {
            return None;
        }
        let value_name = wide(name);
        let mut kind: u32 = 0;
        let mut data = [0u8; 4];
        let mut size = 4u32;
        let rc = RegQueryValueExW(
            handle,
            value_name.as_ptr(),
            std::ptr::null_mut(),
            &mut kind,
            data.as_mut_ptr(),
            &mut size,
        );
        RegCloseKey(handle);
        if rc != ERROR_SUCCESS || kind != REG_DWORD || size < 4 {
            return None;
        }
        Some(i32::from_le_bytes(data))
    }
}

/// `ReadTheme` del Dock: SystemUsesLightTheme == 1.
pub fn system_uses_light_theme() -> bool {
    read_hkcu_dword(
        r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
        "SystemUsesLightTheme",
    ) == Some(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_is_bool() {
        let _ = system_uses_light_theme();
        assert_eq!(
            read_hkcu_dword(
                r"Software\Microsoft\Windows\CurrentVersion",
                "NoExisteMacDock"
            ),
            None
        );
    }
}

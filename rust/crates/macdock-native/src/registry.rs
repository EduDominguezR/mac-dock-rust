//! Registro HKCU mínimo: tema claro del sistema (`ReadTheme`,
//! Dock.cs:2954) y su escritura para `ToggleTheme` (Dock.cs:1778).

use crate::wide;

const HKEY_CURRENT_USER: isize = 0x8000_0001u32 as isize;
const HKEY_LOCAL_MACHINE: isize = 0x8000_0002u32 as isize;
const KEY_READ: u32 = 0x20019;
const KEY_WOW64_64KEY: u32 = 0x0100;
const REG_DWORD: u32 = 4;
const REG_SZ: u32 = 1;
const REG_EXPAND_SZ: u32 = 2;
const ERROR_SUCCESS: i32 = 0;
const ERROR_MORE_DATA: i32 = 234;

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
    fn RegSetValueExW(
        key: isize,
        name: *const u16,
        reserved: u32,
        kind: u32,
        data: *const u8,
        size: u32,
    ) -> i32;
    fn RegCreateKeyExW(
        key: isize,
        subkey: *const u16,
        reserved: u32,
        class: *const u16,
        options: u32,
        access: u32,
        security: *const std::ffi::c_void,
        result: *mut isize,
        disposition: *mut u32,
    ) -> i32;
    fn RegDeleteValueW(key: isize, name: *const u16) -> i32;
    fn RegDeleteKeyW(key: isize, subkey: *const u16) -> i32;
    fn RegQueryInfoKeyW(
        key: isize,
        class: *mut u16,
        class_len: *mut u32,
        reserved: *mut u32,
        subkeys: *mut u32,
        longest_subkey: *mut u32,
        longest_class: *mut u32,
        values: *mut u32,
        longest_value: *mut u32,
        longest_data: *mut u32,
        security: *mut u32,
        last_write: *mut u64,
    ) -> i32;
}

pub fn hkcu_key_counts(subkey: &str) -> std::io::Result<Option<(u32, u32)>> {
    use std::ptr::null_mut;
    let subkey = wide(subkey);
    let mut handle = 0;
    // SAFETY: la clave se abre solo para consulta y se cierra tras leer los contadores.
    unsafe {
        match RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_READ, &mut handle) {
            2 => return Ok(None),
            ERROR_SUCCESS => {}
            code => return Err(std::io::Error::from_raw_os_error(code)),
        }
        let mut keys = 0;
        let mut values = 0;
        let result = RegQueryInfoKeyW(
            handle,
            null_mut(),
            null_mut(),
            null_mut(),
            &mut keys,
            null_mut(),
            null_mut(),
            &mut values,
            null_mut(),
            null_mut(),
            null_mut(),
            null_mut(),
        );
        RegCloseKey(handle);
        match result {
            ERROR_SUCCESS => Ok(Some((keys, values))),
            code => Err(std::io::Error::from_raw_os_error(code)),
        }
    }
}

pub fn delete_hkcu_empty_key(subkey: &str) -> std::io::Result<()> {
    match hkcu_key_counts(subkey)? {
        None => return Ok(()),
        Some((0, 0)) => {}
        Some(_) => return Ok(()),
    }
    // SAFETY: la cadena termina en NUL y la clave se comprobó vacía.
    match unsafe { RegDeleteKeyW(HKEY_CURRENT_USER, wide(subkey).as_ptr()) } {
        ERROR_SUCCESS | 2 => Ok(()),
        code => Err(std::io::Error::from_raw_os_error(code)),
    }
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

/// Cadena REG_SZ de HKCU\<subkey>\<name>, o None.
pub fn read_hkcu_string(subkey: &str, name: &str) -> Option<String> {
    unsafe {
        let sub = wide(subkey);
        let mut handle: isize = 0;
        if RegOpenKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, KEY_READ, &mut handle) != ERROR_SUCCESS
        {
            return None;
        }
        let value_name = wide(name);
        let mut kind: u32 = 0;
        let mut size: u32 = 0;
        let rc = RegQueryValueExW(
            handle,
            value_name.as_ptr(),
            std::ptr::null_mut(),
            &mut kind,
            std::ptr::null_mut(),
            &mut size,
        );
        if rc != ERROR_SUCCESS || kind != REG_SZ || size < 2 {
            RegCloseKey(handle);
            return None;
        }
        let mut buf = vec![0u8; size as usize];
        let rc = RegQueryValueExW(
            handle,
            value_name.as_ptr(),
            std::ptr::null_mut(),
            &mut kind,
            buf.as_mut_ptr(),
            &mut size,
        );
        RegCloseKey(handle);
        if rc != ERROR_SUCCESS {
            return None;
        }
        let words: Vec<u16> = buf
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .take_while(|w| *w != 0)
            .collect();
        Some(String::from_utf16_lossy(&words))
    }
}

/// DWORD de HKCU para `HideFileExt`: distingue ausencia de tipo incorrecto.
pub fn read_hkcu_dword_checked(subkey: &str, name: &str) -> Result<Option<u32>, String> {
    const ERROR_FILE_NOT_FOUND: i32 = 2;
    const ERROR_MORE_DATA: i32 = 234;
    unsafe {
        // SAFETY: cadenas anchas vivas; handle cerrado en todos los caminos.
        let sub = wide(subkey);
        let mut handle: isize = 0;
        if RegOpenKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, KEY_READ, &mut handle) != ERROR_SUCCESS
        {
            return Ok(None);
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
        if rc == ERROR_FILE_NOT_FOUND {
            return Ok(None);
        }
        if rc != ERROR_SUCCESS && rc != ERROR_MORE_DATA {
            return Err(format!(
                "No se pudo leer el valor de extensiones de Windows (error {rc})."
            ));
        }
        if rc != ERROR_SUCCESS || kind != REG_DWORD || size != 4 {
            return Err("El valor de extensiones no es un DWORD de Windows.".to_string());
        }
        Ok(Some(u32::from_le_bytes(data)))
    }
}

/// Crea la clave si falta y escribe un DWORD (HideFileExt).
pub fn write_hkcu_dword_create(subkey: &str, name: &str, value: i32) -> bool {
    write_hkcu_value_create(subkey, name, REG_DWORD, &value.to_le_bytes())
}

pub fn write_hkcu_text_create(subkey: &str, name: &str, value: &str) -> bool {
    let value = wide(value);
    // SAFETY: la cadena ancha permanece viva hasta terminar RegSetValueExW.
    let bytes = unsafe { std::slice::from_raw_parts(value.as_ptr().cast(), value.len() * 2) };
    write_hkcu_value_create(subkey, name, REG_SZ, bytes)
}

fn write_hkcu_value_create(subkey: &str, name: &str, kind: u32, data: &[u8]) -> bool {
    const KEY_SET_VALUE: u32 = 0x0002;
    unsafe {
        // SAFETY: cadenas anchas vivas; handle cerrado antes de salir.
        let sub = wide(subkey);
        let mut handle: isize = 0;
        if RegCreateKeyExW(
            HKEY_CURRENT_USER,
            sub.as_ptr(),
            0,
            std::ptr::null(),
            0,
            KEY_SET_VALUE,
            std::ptr::null(),
            &mut handle,
            std::ptr::null_mut(),
        ) != ERROR_SUCCESS
        {
            return false;
        }
        let value_name = wide(name);
        let rc = RegSetValueExW(
            handle,
            value_name.as_ptr(),
            0,
            kind,
            data.as_ptr(),
            data.len() as u32,
        );
        RegCloseKey(handle);
        rc == ERROR_SUCCESS
    }
}

/// Borra un valor de HKCU si existe (`DeleteValue(name, false)`).
pub fn delete_hkcu_value(subkey: &str, name: &str) -> bool {
    const ERROR_FILE_NOT_FOUND: i32 = 2;
    const KEY_SET_VALUE: u32 = 0x0002;
    unsafe {
        // SAFETY: cadenas anchas vivas; handle cerrado antes de salir.
        let sub = wide(subkey);
        let mut handle: isize = 0;
        let open_rc = RegOpenKeyExW(
            HKEY_CURRENT_USER,
            sub.as_ptr(),
            0,
            KEY_SET_VALUE,
            &mut handle,
        );
        if open_rc == ERROR_FILE_NOT_FOUND {
            return true;
        }
        if open_rc != ERROR_SUCCESS {
            return false;
        }
        let value_name = wide(name);
        let rc = RegDeleteValueW(handle, value_name.as_ptr());
        RegCloseKey(handle);
        rc == ERROR_SUCCESS || rc == ERROR_FILE_NOT_FOUND
    }
}

/// Escribe un DWORD en HKCU\<subkey> (ToggleTheme del Dock).
pub fn write_hkcu_dword(subkey: &str, name: &str, value: i32) -> bool {
    const KEY_SET_VALUE: u32 = 0x0002;
    unsafe {
        let sub = wide(subkey);
        let mut handle: isize = 0;
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            sub.as_ptr(),
            0,
            KEY_SET_VALUE,
            &mut handle,
        ) != ERROR_SUCCESS
        {
            return false;
        }
        let value_name = wide(name);
        let data = value.to_le_bytes();
        let rc = RegSetValueExW(handle, value_name.as_ptr(), 0, REG_DWORD, data.as_ptr(), 4);
        RegCloseKey(handle);
        rc == ERROR_SUCCESS
    }
}

/// Valor crudo de HKLM (vista 64): `(tipo, bytes)` sin expandir,
/// como `LegacySettings.ReadValue` con DoNotExpandEnvironmentNames.
pub fn read_hklm_value_raw(subkey: &str, name: &str) -> Option<(u32, Vec<u8>)> {
    unsafe {
        // SAFETY: cadenas anchas vivas; handle cerrado en todos los caminos.
        let sub = wide(subkey);
        let mut handle: isize = 0;
        if RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            sub.as_ptr(),
            0,
            KEY_READ | KEY_WOW64_64KEY,
            &mut handle,
        ) != ERROR_SUCCESS
        {
            return None;
        }
        let value_name = wide(name);
        let mut kind: u32 = 0;
        let mut size: u32 = 0;
        let rc = RegQueryValueExW(
            handle,
            value_name.as_ptr(),
            std::ptr::null_mut(),
            &mut kind,
            std::ptr::null_mut(),
            &mut size,
        );
        if rc != ERROR_SUCCESS && rc != ERROR_MORE_DATA {
            RegCloseKey(handle);
            return None;
        }
        let mut buf = vec![0u8; size as usize];
        let rc = RegQueryValueExW(
            handle,
            value_name.as_ptr(),
            std::ptr::null_mut(),
            &mut kind,
            buf.as_mut_ptr(),
            &mut size,
        );
        RegCloseKey(handle);
        if rc != ERROR_SUCCESS {
            return None;
        }
        buf.truncate(size as usize);
        Some((kind, buf))
    }
}

/// Escribe un texto en HKLM (crea la clave si falta): REG_SZ o
/// REG_EXPAND_SZ según `expand` (vista 64).
pub fn write_hklm_text(subkey: &str, name: &str, text: &str, expand: bool) -> bool {
    const KEY_SET_VALUE: u32 = 0x0002;
    unsafe {
        // SAFETY: cadenas anchas vivas; handle cerrado antes de salir.
        let sub = wide(subkey);
        let mut handle: isize = 0;
        if RegCreateKeyExW(
            HKEY_LOCAL_MACHINE,
            sub.as_ptr(),
            0,
            std::ptr::null(),
            0,
            KEY_SET_VALUE | KEY_WOW64_64KEY,
            std::ptr::null(),
            &mut handle,
            std::ptr::null_mut(),
        ) != ERROR_SUCCESS
        {
            return false;
        }
        let value_name = wide(name);
        let data = wide(text);
        let kind = if expand { REG_EXPAND_SZ } else { REG_SZ };
        let rc = RegSetValueExW(
            handle,
            value_name.as_ptr(),
            0,
            kind,
            data.as_ptr() as *const u8,
            (data.len() * 2) as u32,
        );
        RegCloseKey(handle);
        rc == ERROR_SUCCESS
    }
}

/// Borra un valor de HKLM si existe (`DeleteValue(name, false)`).
pub fn delete_hklm_value(subkey: &str, name: &str) -> bool {
    const ERROR_FILE_NOT_FOUND: i32 = 2;
    const KEY_SET_VALUE: u32 = 0x0002;
    unsafe {
        // SAFETY: cadenas anchas vivas; handle cerrado antes de salir.
        let sub = wide(subkey);
        let mut handle: isize = 0;
        let open_rc = RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            sub.as_ptr(),
            0,
            KEY_SET_VALUE | KEY_WOW64_64KEY,
            &mut handle,
        );
        if open_rc == ERROR_FILE_NOT_FOUND {
            return true;
        }
        if open_rc != ERROR_SUCCESS {
            return false;
        }
        let value_name = wide(name);
        let rc = RegDeleteValueW(handle, value_name.as_ptr());
        RegCloseKey(handle);
        rc == ERROR_SUCCESS || rc == ERROR_FILE_NOT_FOUND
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

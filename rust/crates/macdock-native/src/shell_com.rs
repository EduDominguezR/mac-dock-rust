//! COM de Shell vía el crate `windows` (feature `Win32_UI_Shell`):
//! iconos (`IShellItemImageFactory`), accesos directos (`IShellLinkW` +
//! `IPersistFile`) y AUMID (`IPropertyStore`), equivalentes a la clase
//! `Shell` y a `N.WindowAumid/PathAumid` de `Native.cs`.

use crate::capture::bitmap_to_argb;
use crate::Hwnd;
use std::path::Path;
use windows::core::{Interface, HSTRING, PCWSTR};
use windows::Win32::Foundation::{HWND, PROPERTYKEY};
use windows::Win32::System::Com::IPersistFile;
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, IBindCtx, CLSCTX_INPROC_SERVER,
    COINIT_APARTMENTTHREADED, STGM_READ,
};
use windows::Win32::System::SystemServices::{
    SFGAO_FLAGS, SFGAO_HIDDEN, SFGAO_NONENUMERATED, SFGAO_SYSTEM,
};
use windows::Win32::System::Variant::VT_LPWSTR;
use windows::Win32::UI::Shell::PropertiesSystem::{
    IPropertyStore, SHGetPropertyStoreForWindow, SHGetPropertyStoreFromParsingName, GPS_DEFAULT,
};
use windows::Win32::UI::Shell::{
    BHID_EnumItems, IEnumShellItems, IShellItem, IShellItemImageFactory, IShellLinkW,
    SHCreateItemFromParsingName, ShellLink, SIGDN_NORMALDISPLAY, SIGDN_PARENTRELATIVEPARSING,
    SIIGBF,
};

/// Prefijo de rutas empaquetadas (`LauncherPackaged.Prefix`).
pub const PACKAGED_PREFIX: &str = "shell:AppsFolder\\";

pub fn user_ui_language() -> u16 {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetUserDefaultUILanguage() -> u16;
    }
    unsafe { GetUserDefaultUILanguage() }
}

/// Nombre localizado de una distribuci��n de teclado por su identificador
/// (`Layout Id`, los 16 bits bajos del HKL) le��do de HKLM.
pub fn keyboard_layout_name(hkl: isize) -> Option<String> {
    let layout_id = (hkl as usize & 0xFFFF) as u32;
    let subkey = format!("SYSTEM\\CurrentControlSet\\Control\\Keyboard Layouts\\{layout_id:08X}");
    let text_of = |name: &str| -> Option<String> {
        let (kind, bytes) = crate::registry::read_hklm_value_raw(&subkey, name)?;
        let raw = if kind == 1 || kind == 2 {
            let units: Vec<u16> = bytes
                .as_chunks::<2>()
                .0
                .iter()
                .map(|c| u16::from_le_bytes(*c))
                .collect();
            let end = units.iter().position(|&u| u == 0).unwrap_or(units.len());
            String::from_utf16_lossy(&units[..end]).trim().to_string()
        } else {
            String::new()
        };
        if raw.is_empty() {
            return None;
        }
        if raw.starts_with('@') {
            indirect_display_name(&raw)
        } else {
            Some(raw)
        }
    };
    text_of("Layout Display Name").or_else(|| text_of("Layout Text"))
}

fn indirect_display_name(resource: &str) -> Option<String> {
    use windows::Win32::UI::Shell::SHLoadIndirectString;

    let mut buffer = [0u16; 512];
    unsafe { SHLoadIndirectString(&HSTRING::from(resource), &mut buffer, None).ok()? };
    let end = buffer.iter().position(|&unit| unit == 0)?;
    let value = String::from_utf16(&buffer[..end]).ok()?;
    let value = value.trim();
    (!value.is_empty()).then(|| value.to_owned())
}

pub fn shortcut_display_name(path: &str) -> Option<String> {
    use windows::Win32::UI::Shell::SHGetLocalizedName;

    if !ensure_com() {
        return None;
    }
    let path = HSTRING::from(path);
    let mut module = [0u16; 1024];
    let mut resource = 0i32;
    unsafe {
        if SHGetLocalizedName(&path, &mut module, &mut resource).is_ok() {
            let end = module.iter().position(|&unit| unit == 0)?;
            let module = String::from_utf16(&module[..end]).ok()?;
            if let Some(name) =
                indirect_display_name(&format!("@{module},-{}", resource.unsigned_abs()))
            {
                return Some(name);
            }
        }
        let item: IShellItem = SHCreateItemFromParsingName(&path, None::<&IBindCtx>).ok()?;
        let name = item.GetDisplayName(SIGDN_NORMALDISPLAY).ok()?;
        let result = name.to_string().ok();
        CoTaskMemFree(Some(name.0.cast()));
        result.filter(|value| !value.trim().is_empty())
    }
}

pub fn explorer_selected_path(hwnd: Hwnd) -> Option<String> {
    use windows::Win32::System::Com::CLSCTX_ALL;
    use windows::Win32::System::Variant::{VARIANT, VT_I4};
    use windows::Win32::UI::Shell::{
        IShellFolderViewDual, IShellWindows, IWebBrowserApp, ShellWindows,
    };

    fn variant(index: i32) -> VARIANT {
        let mut value = VARIANT::default();
        unsafe {
            let inner = &mut *value.Anonymous.Anonymous;
            inner.vt = VT_I4;
            inner.Anonymous.lVal = index;
        }
        value
    }
    if !ensure_com() {
        return None;
    }
    unsafe {
        let shell: IShellWindows = CoCreateInstance(&ShellWindows, None, CLSCTX_ALL).ok()?;
        for index in 0..shell.Count().ok()? {
            let Ok(browser) = shell
                .Item(&variant(index))
                .and_then(|item| item.cast::<IWebBrowserApp>())
            else {
                continue;
            };
            if browser.HWND().ok().map(|handle| handle.0) != Some(hwnd) {
                continue;
            }
            let view: IShellFolderViewDual = browser.Document().ok()?.cast().ok()?;
            let items = view.SelectedItems().ok()?;
            let path = items.Item(&variant(0)).ok()?.Path().ok()?.to_string();
            if Path::new(&path).is_absolute() {
                return Some(path);
            }
        }
    }
    None
}

/// `LauncherPackaged.Id`: `app!id` con caracteres ASCII seguros y
/// longitud ≤ 240 (`ValidPath` del juez).
pub fn packaged_id_valid(id: &str) -> bool {
    if id.is_empty() || id.len() > 240 {
        return false;
    }
    let mut parts = id.split('!');
    let (Some(a), Some(b), None) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    let ok = |s: &str| {
        !s.is_empty()
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
    };
    ok(a) && ok(b)
}

/// ¿Ruta empaquetada válida `shell:AppsFolder\<app>!<id>`?
pub fn packaged_path_valid(path: &str) -> bool {
    path.len() > PACKAGED_PREFIX.len()
        && path[..PACKAGED_PREFIX.len()].eq_ignore_ascii_case(PACKAGED_PREFIX)
        && packaged_id_valid(&path[PACKAGED_PREFIX.len()..])
}

/// `LauncherPackaged.Scan`: apps empaquetadas de `shell:AppsFolder`
/// como (nombre, ruta `shell:AppsFolder\<id>`). None si el shell falla.
/// Excluye NONENUMERATED | HIDDEN | SYSTEM y deduplica por nombre y
/// ruta al fusionar (`merge_packaged` del Lanzador).
pub fn packaged_apps() -> Option<Vec<(String, String)>> {
    if !ensure_com() {
        return None;
    }
    unsafe {
        let root: Vec<u16> = "shell:AppsFolder"
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let folder: IShellItem =
            SHCreateItemFromParsingName::<PCWSTR, Option<&IBindCtx>, IShellItem>(
                PCWSTR(root.as_ptr()),
                None,
            )
            .ok()?;
        let apps: IEnumShellItems = folder.BindToHandler(None, &BHID_EnumItems).ok()?;
        let mask = SFGAO_NONENUMERATED | SFGAO_HIDDEN | SFGAO_SYSTEM;
        let mut out: Vec<(String, String)> = Vec::new();
        loop {
            let mut item: [Option<IShellItem>; 1] = [None];
            let mut fetched = 0u32;
            let status = apps.Next(&mut item, Some(&mut fetched as *mut u32));
            let Some(item) = item[0].take() else {
                if status.is_err() {
                    return None;
                }
                break;
            };
            if status.is_err() || fetched != 1 {
                return None;
            }
            let Ok(attrs) = item.GetAttributes(mask) else {
                continue;
            };
            if (attrs & mask) != SFGAO_FLAGS(0) {
                continue;
            }
            let Ok(id_pw) = item.GetDisplayName(SIGDN_PARENTRELATIVEPARSING) else {
                continue;
            };
            let id = id_pw.to_string().unwrap_or_default();
            CoTaskMemFree(Some(id_pw.0 as *const std::ffi::c_void));
            if !packaged_id_valid(&id) {
                continue;
            }
            let Ok(name_pw) = item.GetDisplayName(SIGDN_NORMALDISPLAY) else {
                continue;
            };
            let name = name_pw.to_string().unwrap_or_default();
            CoTaskMemFree(Some(name_pw.0 as *const std::ffi::c_void));
            let name = name.trim();
            if !name.is_empty() {
                let name = if name.starts_with('@') {
                    indirect_display_name(name).unwrap_or_else(|| id.clone())
                } else {
                    name.to_owned()
                };
                out.push((name, format!("{PACKAGED_PREFIX}{id}")));
            }
        }
        Some(out)
    }
}

/// PKEY_AppUserModel_ID (9F4C2855-9F79-4B39-A8D0-E1D42DE1D5F3, pid 5),
/// el mismo GUID que lee/storea `Native.StoreAumid` en el original.
fn pkey_appusermodel_id() -> PROPERTYKEY {
    PROPERTYKEY {
        fmtid: windows::core::GUID::from_u128(0x9f4c2855_9f79_4b39_a8d0_e1d42de1d5f3),
        pid: 5,
    }
}

extern "system" {
    fn PropVariantClear(pvar: *mut std::ffi::c_void) -> i32;
}

fn to_hwnd(v: Hwnd) -> HWND {
    HWND(v as *mut std::ffi::c_void)
}

/// Inicializa COM STA en este hilo si hace falta (idempotente a efectos
/// prácticos: RPC_E_CHANGED_MODE se ignora como haría el original con su
/// hilo STA). Devuelve true si COM quedó disponible.
pub fn ensure_com() -> bool {
    let result = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    let fresh = result.is_ok();
    // RPC_E_CHANGED_MODE: el hilo ya inicializó COM en MTA; el shell puede
    // usarse igual y los objetos no deben cruzar apartamentos.
    let ok = fresh || result == windows::Win32::Foundation::RPC_E_CHANGED_MODE;
    if fresh {
        // Tras el primer CoInitializeEx: seguridad del proceso para
        // WMI (una sola vez; si se llamara antes, falla y se consume).
        crate::sys::init_com_security();
    }
    ok
}

/// Expansión de `%VAR%` equivalente a `ExpandEnvironmentVariables`.
pub fn expand_env(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    loop {
        let Some(start) = rest.find('%') else {
            out.push_str(rest);
            break;
        };
        let after = &rest[start + 1..];
        let Some(end) = after.find('%') else {
            out.push_str(rest);
            break;
        };
        out.push_str(&rest[..start]);
        let name = &after[..end];
        match std::env::var_os(name) {
            Some(value) => out.push_str(&value.to_string_lossy()),
            None => {
                out.push('%');
                out.push_str(name);
                out.push('%');
            }
        }
        rest = &after[end + 1..];
    }
    out
}

extern "system" {
    fn AssocQueryStringW(
        flags: u32,
        assoc: u32,
        assoc_str: *const u16,
        extra: *const u16,
        out_buf: *mut u16,
        len: *mut u32,
    ) -> i32;
}

/// Nombre amigable de la app asociada a una cadena de asociación
/// (extensión ".txt" o protocolo "https", como en el juez).
/// None si no hay asociación.
pub fn assoc_friendly_app_name_for(assoc: &str, flags: u32) -> Option<String> {
    if assoc.is_empty() || !ensure_com() {
        return None;
    }
    let assoc_w = assoc
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect::<Vec<_>>();
    let mut buf = vec![0u16; 512];
    let mut len = buf.len() as u32;
    let hr = unsafe {
        AssocQueryStringW(
            flags,
            4,
            assoc_w.as_ptr(),
            std::ptr::null(),
            buf.as_mut_ptr(),
            &mut len,
        )
    };
    if hr != 0 {
        return None;
    }
    buf.truncate(len as usize);
    let text = String::from_utf16_lossy(&buf);
    let text = text.trim_end_matches('\0');
    if text.is_empty() {
        None
    } else {
        Some(text.to_string())
    }
}

/// Nombre amigable de la app asociada a la extensión de la ruta
/// (`QuickLook.AppName` del juez).
pub fn assoc_friendly_app_name(path: &str) -> Option<String> {
    let ext = Path::new(path).extension()?.to_string_lossy();
    if ext.is_empty() {
        return None;
    }
    assoc_friendly_app_name_for(&format!(".{ext}"), 0x40)
}

/// Icono de asociación sin pasar al Shell la ruta del archivo.
pub fn shell_type_icon(extension: &str, directory: bool) -> Option<(i32, i32, Vec<u32>)> {
    use windows::Win32::Storage::FileSystem::{FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_NORMAL};
    use windows::Win32::UI::Shell::{
        SHGetFileInfoW, SHFILEINFOW, SHGFI_ICON, SHGFI_USEFILEATTRIBUTES,
    };

    if !ensure_com() {
        return None;
    }
    let extension = if extension.contains(['\\', '/', ':', '\0']) {
        ""
    } else {
        extension
    };
    let name = HSTRING::from(format!("Elemento{extension}"));
    let attrs = if directory {
        FILE_ATTRIBUTE_DIRECTORY
    } else {
        FILE_ATTRIBUTE_NORMAL
    };
    let mut info = SHFILEINFOW::default();
    unsafe {
        let _ = SHGetFileInfoW(
            PCWSTR(name.as_ptr()),
            attrs,
            Some(&mut info),
            std::mem::size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_USEFILEATTRIBUTES,
        );
        type_icon_pixels(info.hIcon, directory)
    }
}

unsafe fn type_icon_pixels(
    association: windows::Win32::UI::WindowsAndMessaging::HICON,
    directory: bool,
) -> Option<(i32, i32, Vec<u32>)> {
    use windows::Win32::UI::Shell::{
        SHGetStockIconInfo, SHGSI_ICON, SHSTOCKICONINFO, SIID_DOCNOASSOC, SIID_FOLDER,
    };
    use windows::Win32::UI::WindowsAndMessaging::DestroyIcon;
    let icon = if association.is_invalid() {
        // SHGetFileInfoW can report success with a null association icon.
        let mut stock = SHSTOCKICONINFO {
            cbSize: std::mem::size_of::<SHSTOCKICONINFO>() as u32,
            ..Default::default()
        };
        SHGetStockIconInfo(
            if directory {
                SIID_FOLDER
            } else {
                SIID_DOCNOASSOC
            },
            SHGSI_ICON,
            &mut stock,
        )
        .ok()?;
        stock.hIcon
    } else {
        association
    };
    if icon.is_invalid() {
        return None;
    }
    let bitmap = crate::gdiplus::BitmapImage::from_hicon(icon.0 as isize);
    let _ = DestroyIcon(icon);
    let bitmap = bitmap?;
    Some((bitmap.width, bitmap.height, bitmap.read_argb_pixels()?))
}

/// `Shell.GetIcon`: píxeles ARGB del icono del elemento (32bpp).
pub fn window_icon_pixels(hwnd: Hwnd) -> Option<(i32, i32, Vec<u32>)> {
    let bitmap = crate::gdiplus::BitmapImage::from_hicon(crate::win32::window_icon(hwnd)?)?;
    Some((bitmap.width, bitmap.height, bitmap.read_argb_pixels()?))
}

pub fn shell_icon(path: &str, px: i32, flags: u32) -> Option<(i32, i32, Vec<u32>)> {
    if !ensure_com() {
        return None;
    }
    unsafe {
        let path_w: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
        let factory: IShellItemImageFactory = SHCreateItemFromParsingName::<
            PCWSTR,
            Option<&IBindCtx>,
            IShellItemImageFactory,
        >(PCWSTR(path_w.as_ptr()), None)
        .ok()?;
        let size = windows::Win32::Foundation::SIZE { cx: px, cy: px };
        let hbitmap = factory.GetImage(size, SIIGBF(flags as i32)).ok()?;
        let result = bitmap_to_argb(hbitmap.0 as isize);
        let _ = crate::delete_object(hbitmap.0 as isize);
        result
    }
}

/// `Shell.TryReadLnk`: (destino, argumentos, directorio de trabajo).
pub fn read_lnk(lnk: &Path) -> Option<(String, String, String)> {
    if !ensure_com() {
        return None;
    }
    unsafe {
        let link: IShellLinkW = CoCreateInstance::<Option<&windows::core::IUnknown>, IShellLinkW>(
            &ShellLink,
            None,
            CLSCTX_INPROC_SERVER,
        )
        .ok()?;
        let persist: IPersistFile = link.cast().ok()?;
        let path_w: Vec<u16> = lnk
            .to_string_lossy()
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        persist.Load(PCWSTR(path_w.as_ptr()), STGM_READ).ok()?;
        let mut target_buf = vec![0u16; 1024];
        link.GetPath(&mut target_buf, std::ptr::null_mut(), 0)
            .ok()?;
        let target_text = String::from_utf16_lossy(&target_buf)
            .trim_end_matches('\0')
            .to_string();
        let target = expand_env(&target_text);
        let mut args_buf = vec![0u16; 1024];
        link.GetArguments(&mut args_buf).ok()?;
        let args = String::from_utf16_lossy(&args_buf)
            .trim_end_matches('\0')
            .to_string();
        let mut work_buf = vec![0u16; 1024];
        link.GetWorkingDirectory(&mut work_buf).ok()?;
        let work_text = String::from_utf16_lossy(&work_buf)
            .trim_end_matches('\0')
            .to_string();
        let working = expand_env(&work_text);
        Some((target, args, working))
    }
}

/// `Shell.CreateLnk` / `CreateLnkArgs`.
pub fn create_lnk(lnk: &Path, target: &Path, args: Option<&str>) -> bool {
    if !ensure_com() {
        return false;
    }
    unsafe {
        let Ok(link) = CoCreateInstance::<Option<&windows::core::IUnknown>, IShellLinkW>(
            &ShellLink,
            None,
            CLSCTX_INPROC_SERVER,
        ) else {
            return false;
        };
        let target_s = target.to_string_lossy();
        if link
            .SetPath(PCWSTR(
                windows::core::HSTRING::from(target_s.as_ref()).as_ptr(),
            ))
            .is_err()
        {
            return false;
        }
        if let Some(args) = args {
            let _ = link.SetArguments(PCWSTR(HSTRING::from(args).as_ptr()));
            let _ = link.SetIconLocation(PCWSTR(HSTRING::from(target_s.as_ref()).as_ptr()), 0);
        }
        if let Some(dir) = target.parent() {
            let _ = link.SetWorkingDirectory(PCWSTR(
                HSTRING::from(dir.to_string_lossy().as_ref()).as_ptr(),
            ));
        }
        let Ok(persist) = link.cast::<IPersistFile>() else {
            return false;
        };
        let path_h = HSTRING::from(lnk.to_string_lossy().as_ref());
        persist.Save(PCWSTR(path_h.as_ptr()), true).is_ok()
    }
}

fn store_aumid(store: &IPropertyStore) -> Option<String> {
    unsafe {
        let mut value = store.GetValue(&pkey_appusermodel_id()).ok()?;
        let ptr = &mut value as *mut _ as *mut std::ffi::c_void;
        if value.Anonymous.Anonymous.vt != VT_LPWSTR {
            let _ = PropVariantClear(ptr);
            return None;
        }
        let pwsz = value.Anonymous.Anonymous.Anonymous.pwszVal;
        let text = if pwsz.0.is_null() {
            None
        } else {
            pwsz.to_string().ok().filter(|s| !s.is_empty())
        };
        let _ = PropVariantClear(ptr);
        text
    }
}

/// `N.WindowAumid`.
pub fn window_aumid(hwnd: Hwnd) -> Option<String> {
    if hwnd == 0 || !ensure_com() {
        return None;
    }
    unsafe {
        let store: IPropertyStore = SHGetPropertyStoreForWindow(to_hwnd(hwnd)).ok()?;
        store_aumid(&store)
    }
}

/// `N.PathAumid`.
pub fn path_aumid(path: &Path) -> Option<String> {
    if !path.exists() || !ensure_com() {
        return None;
    }
    unsafe {
        let path_h = HSTRING::from(path.to_string_lossy().as_ref());
        let store: IPropertyStore = SHGetPropertyStoreFromParsingName::<
            PCWSTR,
            Option<&IBindCtx>,
            IPropertyStore,
        >(PCWSTR(path_h.as_ptr()), None, GPS_DEFAULT)
        .ok()?;
        store_aumid(&store)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn null_association_icon_uses_windows_stock_pixels() {
        let _gdiplus = crate::gdiplus::Token::start().unwrap();
        for directory in [false, true] {
            let (width, height, pixels) =
                unsafe { super::type_icon_pixels(Default::default(), directory) }.unwrap();
            assert_eq!(pixels.len(), (width * height) as usize);
            assert!(pixels.iter().any(|pixel| pixel >> 24 != 0));
        }
    }
    use super::*;

    #[test]
    fn expand_env_rules() {
        std::env::set_var("MACDOCK_TEST_VAR_X", "valor");
        assert_eq!(expand_env(r"%MACDOCK_TEST_VAR_X%\fin"), r"valor\fin");
        assert_eq!(
            expand_env(r"%NO_EXISTE_MACDOCK%\fin"),
            r"%NO_EXISTE_MACDOCK%\fin"
        );
        assert_eq!(expand_env("sin variables"), "sin variables");
    }

    #[test]
    fn packaged_ids_follow_judge_regex() {
        assert!(packaged_id_valid(
            "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App"
        ));
        assert!(packaged_id_valid("A_b-c.d!x"));
        assert!(!packaged_id_valid("sin-exclamacion"));
        assert!(!packaged_id_valid("a!b!c"));
        assert!(!packaged_id_valid("!id"));
        assert!(!packaged_id_valid("app!"));
        assert!(!packaged_id_valid("app!id con espacio"));
        assert!(!packaged_id_valid(&format!("a!{}", "x".repeat(239))));
        assert!(packaged_path_valid(
            "shell:AppsFolder\\Microsoft.WindowsCalculator_8wekyb3d8bbwe!App"
        ));
        assert!(packaged_path_valid("SHELL:APPSFOLDER\\a!b"));
        assert!(!packaged_path_valid("shell:AppsFolder\\mal id"));
        assert!(!packaged_path_valid("C:\\app.exe"));
        assert!(!packaged_path_valid("shell:AppsFolder\\"));
    }

    #[test]
    fn packaged_scan_contract_read_only() {
        if let Some(apps) = packaged_apps() {
            for (name, path) in apps {
                assert!(!name.trim().is_empty());
                assert!(packaged_path_valid(&path));
            }
        }
    }

    #[test]
    fn assoc_query_read_only() {
        // Solo lectura: nunca debe fallar ni entrar en bucle.
        let _ = assoc_friendly_app_name("C:\\tmp\\notas.txt");
        let _ = assoc_friendly_app_name("C:\\tmp\\sin-extension");
        if let Some(name) = assoc_friendly_app_name("C:\\tmp\\foto.png") {
            assert!(!name.is_empty());
        }
    }
}

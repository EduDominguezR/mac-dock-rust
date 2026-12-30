//! Menú contextual real de Windows para el escritorio (`ShellMenu.cs`):
//! se lee con `IShellFolder.CreateViewObject(IContextMenu2)`, se copia a
//! una estructura propia (con limpieza de texto y colapso de separadores
//! idénticos al original) y cada comando se invoca con `InvokeCommand`.

use crate::shell_com::ensure_com;
use crate::Hwnd;
use windows::core::PWSTR;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::Shell::{
    IContextMenu2, IShellFolder, SHGetDesktopFolder, CMINVOKECOMMANDINFO,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreatePopupMenu, DestroyMenu, GetMenuItemCount, GetMenuItemInfoW, HMENU, MENUITEMINFOW,
    MENU_ITEM_MASK, MENU_ITEM_STATE, MENU_ITEM_TYPE,
};

const FIRST: u32 = 1;
const LAST: u32 = 0x7FFF;
const MIIM_STATE: u32 = 0x0000_0001;
const MIIM_ID: u32 = 0x0000_0002;
const MIIM_SUBMENU: u32 = 0x0000_0004;
const MIIM_FTYPE: u32 = 0x0000_0100;
const MIIM_STRING: u32 = 0x0000_0040;
const MFT_SEPARATOR: u32 = 0x0000_0800;
const WM_INITMENUPOPUP: u32 = 0x0117;

#[derive(Clone, Debug, PartialEq)]
pub struct ShellMenuEntry {
    pub text: String,
    pub enabled: bool,
    pub checked: bool,
    /// ID de comando (wID) si es hoja; None si tiene submenú.
    pub id: Option<u32>,
    pub children: Vec<ShellMenuItem>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ShellMenuItem {
    Separator,
    Entry(ShellMenuEntry),
}

/// Limpieza de texto del menú: fuera '&' y solo el texto antes del tabulador.
/// Vacío en el original (el llamador lo omite) → None aquí.
pub fn clean_menu_text(raw: &str) -> Option<String> {
    if raw.is_empty() {
        return None;
    }
    Some(
        raw.replace('&', "")
            .split('\t')
            .next()
            .unwrap_or("")
            .to_string(),
    )
}

fn menu_text(menu: HMENU, pos: u32, cch: u32) -> Option<String> {
    if cch == 0 {
        return None;
    }
    let mut buf = vec![0u16; (cch + 1) as usize];
    let mut info = MENUITEMINFOW {
        cbSize: std::mem::size_of::<MENUITEMINFOW>() as u32,
        fMask: MENU_ITEM_MASK(MIIM_STRING),
        fType: MENU_ITEM_TYPE::default(),
        fState: MENU_ITEM_STATE::default(),
        wID: 0,
        hSubMenu: HMENU::default(),
        hbmpChecked: Default::default(),
        hbmpUnchecked: Default::default(),
        dwItemData: 0,
        dwTypeData: PWSTR(buf.as_mut_ptr()),
        cch: cch + 1,
        hbmpItem: Default::default(),
    };
    let ok = unsafe { GetMenuItemInfoW(menu, pos, true, &mut info) };
    if ok.is_ok() {
        Some(
            String::from_utf16_lossy(&buf)
                .trim_end_matches('\0')
                .to_string(),
        )
    } else {
        None
    }
}

fn copy_menu(cm: &IContextMenu2, menu: HMENU, out: &mut Vec<ShellMenuItem>) {
    let n = unsafe { GetMenuItemCount(Some(menu)) };
    if n < 0 {
        return;
    }
    let mut last_sep = out.is_empty() || matches!(out.last(), Some(ShellMenuItem::Separator));
    for i in 0..n as u32 {
        let mut info = MENUITEMINFOW {
            cbSize: std::mem::size_of::<MENUITEMINFOW>() as u32,
            fMask: MENU_ITEM_MASK(MIIM_STATE | MIIM_ID | MIIM_SUBMENU | MIIM_FTYPE | MIIM_STRING),
            fType: MENU_ITEM_TYPE::default(),
            fState: MENU_ITEM_STATE::default(),
            wID: 0,
            hSubMenu: HMENU::default(),
            hbmpChecked: Default::default(),
            hbmpUnchecked: Default::default(),
            dwItemData: 0,
            dwTypeData: PWSTR::null(),
            cch: 0,
            hbmpItem: Default::default(),
        };
        let ok = unsafe { GetMenuItemInfoW(menu, i, true, &mut info) };
        if ok.is_err() {
            continue;
        }
        if info.fType.0 & MFT_SEPARATOR != 0 {
            if !last_sep {
                out.push(ShellMenuItem::Separator);
                last_sep = true;
            }
            continue;
        }
        let Some(text) = menu_text(menu, i, info.cch).and_then(|t| clean_menu_text(&t)) else {
            continue;
        };
        let enabled = info.fState.0 & 0x3 == 0;
        let checked = info.fState.0 & 0x8 != 0;
        if !info.hSubMenu.is_invalid() {
            unsafe {
                let _ = cm.HandleMenuMsg(
                    WM_INITMENUPOPUP,
                    WPARAM(info.hSubMenu.0 as usize),
                    LPARAM(i as isize),
                );
            }
            let mut children = Vec::new();
            copy_menu(cm, info.hSubMenu, &mut children);
            if children.is_empty() {
                continue;
            }
            out.push(ShellMenuItem::Entry(ShellMenuEntry {
                text,
                enabled,
                checked,
                id: None,
                children,
            }));
        } else {
            out.push(ShellMenuItem::Entry(ShellMenuEntry {
                text,
                enabled,
                checked,
                id: Some(info.wID),
                children: Vec::new(),
            }));
        }
        last_sep = false;
    }
    while matches!(out.last(), Some(ShellMenuItem::Separator)) {
        out.pop();
    }
}

/// Menú contextual del escritorio listo para copiar e invocar.
pub struct DesktopShellMenu {
    #[allow(dead_code)]
    folder: IShellFolder,
    cm: IContextMenu2,
    menu: HMENU,
    owner: Hwnd,
}

impl DesktopShellMenu {
    /// `ShellMenu.AppendTo` (sin la colección de ToolStrip: devuelve la copia).
    pub fn read(owner: Hwnd) -> Option<(DesktopShellMenu, Vec<ShellMenuItem>)> {
        if !ensure_com() {
            return None;
        }
        unsafe {
            let folder: IShellFolder = SHGetDesktopFolder().ok()?;
            let cm: IContextMenu2 = folder
                .CreateViewObject(HWND(owner as *mut std::ffi::c_void))
                .ok()?;
            let menu = CreatePopupMenu().ok()?;
            if cm.QueryContextMenu(menu, 0, FIRST, LAST, 0).is_err() {
                return None;
            }
            let mut items = Vec::new();
            copy_menu(&cm, menu, &mut items);
            let native = DesktopShellMenu {
                folder,
                cm,
                menu,
                owner,
            };
            Some((native, items))
        }
    }

    /// `ShellMenu.Invoke`: ejecuta el comando Windows por su ID.
    pub fn invoke(&self, id: u32) {
        let info = CMINVOKECOMMANDINFO {
            cbSize: std::mem::size_of::<CMINVOKECOMMANDINFO>() as u32,
            fMask: 0,
            hwnd: HWND(self.owner as *mut std::ffi::c_void),
            lpVerb: windows::core::PCSTR((id - FIRST) as *const u8),
            lpParameters: windows::core::PCSTR::null(),
            lpDirectory: windows::core::PCSTR::null(),
            nShow: 1,
            dwHotKey: 0,
            hIcon: Default::default(),
        };
        unsafe {
            let _ = self.cm.InvokeCommand(&info);
        }
    }
}

impl Drop for DesktopShellMenu {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyMenu(self.menu);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_cleanup() {
        assert_eq!(clean_menu_text(""), None);
        assert_eq!(clean_menu_text("Nuevo").as_deref(), Some("Nuevo"));
        assert_eq!(clean_menu_text("&Abrir\tIntro").as_deref(), Some("Abrir"));
        assert_eq!(clean_menu_text("A&B").as_deref(), Some("AB"));
    }
}

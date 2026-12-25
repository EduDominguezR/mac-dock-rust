//! Invocación perezosa del botón «Mostrar iconos ocultos» de la barra de
//! tareas de Windows mediante UI Automation (`IUIAutomation` +
//! `IUIAutomationInvokePattern`). No inyecta teclas ni ratón, no crea
//! hilos ni ganchos, y no retiene ningún objeto COM en reposo.

use windows::core::{Interface, BSTR};
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER,
    COINIT_APARTMENTTHREADED,
};
use windows::Win32::UI::Accessibility::{
    CUIAutomation, IUIAutomation, IUIAutomationElement, IUIAutomationInvokePattern,
    TreeScope_Descendants, UIA_InvokePatternId,
};

/// Nombres localizados conocidos del botón «Mostrar iconos ocultos» en Windows 10/11.
pub const CHEVRON_NAMES: &[&str] = &[
    "Mostrar iconos ocultos",
    "Show hidden icons",
    "Notificación de Chevron",
    "Notification Chevron",
    "Chevron",
];

/// Identificadores `AutomationId` conocidos (Win 11 XAML Island y Win 10 clásico).
pub const CHEVRON_AUTOMATION_IDS: &[&str] = &["1502", "SystemTrayIcon"];

/// Decide si un elemento UIA corresponde al botón chevron de la bandeja.
/// En Windows 11 todos los iconos del sistema comparten `AutomationId = "SystemTrayIcon"`,
/// por lo que se comprueba además el nombre localizado. En Windows 10 el `AutomationId`
/// `"1502"` es invariante.
pub fn is_chevron_element(automation_id: &str, name: &str) -> bool {
    let id_trim = automation_id.trim();
    let name_low = name.trim().to_lowercase();
    if id_trim == "1502" {
        return true;
    }
    let name_match = CHEVRON_NAMES.iter().any(|cand| {
        let c = cand.to_lowercase();
        name_low == c || name_low.contains(&c)
    });
    if id_trim.eq_ignore_ascii_case("SystemTrayIcon") {
        return name_match;
    }
    name_match
}

/// Busca el botón «Mostrar iconos ocultos» bajo `Shell_TrayWnd` (o
/// `Shell_SecondaryTrayWnd`), recorriendo también los hijos
/// `Windows.UI.Composition.DesktopWindowContentBridge` usados por Windows 11,
/// y ejecuta `InvokePattern::Invoke`.
pub fn invoke_tray_chevron(tray_hwnd: isize) -> Result<(), String> {
    if tray_hwnd == 0 {
        return Err("hwnd de barra de tareas vacío".into());
    }
    // Enumerar los HWND candidatos: primero los puentes XAML Island (Win 11), luego la propia barra.
    let mut roots = Vec::new();
    crate::win32::enum_child_windows_of(tray_hwnd, |child| {
        if crate::win32::class_name(child) == "Windows.UI.Composition.DesktopWindowContentBridge" {
            roots.push(child);
        }
        true
    });
    roots.push(tray_hwnd);

    unsafe {
        let hr = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let did_init = hr.is_ok();
        let res = invoke_in_roots(&roots);
        if did_init {
            CoUninitialize();
        }
        res
    }
}

unsafe fn bstr_to_string(b: &BSTR) -> String {
    b.to_string()
}

unsafe fn find_chevron_in_root(uia: &IUIAutomation, hwnd: isize) -> Option<IUIAutomationElement> {
    let root = uia.ElementFromHandle(HWND(hwnd as *mut _)).ok()?;
    let cond = uia.CreateTrueCondition().ok()?;
    let array = root.FindAll(TreeScope_Descendants, &cond).ok()?;
    let len = array.Length().ok()?;
    let mut name_fallback: Option<IUIAutomationElement> = None;
    for i in 0..len {
        let Ok(el) = array.GetElement(i) else {
            continue;
        };
        let aid = el
            .CurrentAutomationId()
            .map(|b| bstr_to_string(&b))
            .unwrap_or_default();
        let name = el
            .CurrentName()
            .map(|b| bstr_to_string(&b))
            .unwrap_or_default();
        if !is_chevron_element(&aid, &name) {
            continue;
        }
        if aid.trim() == "1502" || aid.trim().eq_ignore_ascii_case("SystemTrayIcon") {
            return Some(el);
        }
        if name_fallback.is_none() {
            name_fallback = Some(el);
        }
    }
    name_fallback
}

unsafe fn invoke_in_roots(roots: &[isize]) -> Result<(), String> {
    let uia: IUIAutomation = CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)
        .map_err(|e| format!("CoCreateInstance(CUIAutomation) falló: {e}"))?;
    let mut found: Option<IUIAutomationElement> = None;
    for &hwnd in roots {
        if let Some(el) = find_chevron_in_root(&uia, hwnd) {
            found = Some(el);
            break;
        }
    }
    let Some(el) = found else {
        return Err("no se encontró el botón chevron en la barra de tareas".into());
    };
    let pat_obj = el
        .GetCurrentPattern(UIA_InvokePatternId)
        .map_err(|e| format!("InvokePattern no disponible: {e}"))?;
    let invoke: IUIAutomationInvokePattern = pat_obj
        .cast()
        .map_err(|e| format!("conversión a IUIAutomationInvokePattern falló: {e}"))?;
    invoke
        .Invoke()
        .map_err(|e| format!("InvokePattern::Invoke falló: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_win11_chevron_and_rejects_other_tray_buttons() {
        assert!(is_chevron_element(
            "SystemTrayIcon",
            "Mostrar iconos ocultos"
        ));
        assert!(is_chevron_element("SystemTrayIcon", "Show hidden icons"));
        assert!(!is_chevron_element(
            "SystemTrayIcon",
            "Red Totalplay\nAcceso a Internet"
        ));
        assert!(!is_chevron_element("SystemTrayIcon", "Volumen 100%"));
        assert!(!is_chevron_element("SystemTrayIcon", "Mostrar escritorio"));
        assert!(is_chevron_element("1502", ""));
        assert!(is_chevron_element("", "Notification Chevron"));
    }
}

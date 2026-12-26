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
    TreeScope_Descendants, UIA_ButtonControlTypeId, UIA_InvokePatternId,
};

/// Nombres localizados del chevron, incluidas las etiquetas del estado abierto.
pub const CHEVRON_NAMES: &[&str] = &[
    // Español
    "Mostrar iconos ocultos",
    "Mostrar los iconos ocultos",
    "Ocultar iconos ocultos",
    "Ocultar los iconos ocultos",
    "Notificación de Chevron",
    // Inglés
    "Show hidden icons",
    "Hide hidden icons",
    "Notification Chevron",
    "Chevron",
    // Portugués
    "Mostrar ícones ocultos",
    "Ocultar ícones ocultos",
    "Mostrar ícones escondidos",
    // Francés
    "Afficher les icônes cachées",
    "Masquer les icônes cachées",
    "Chevron de notification",
    // Alemán
    "Ausgeblendete Symbole einblenden",
    "Ausgeblendete Symbole ausblenden",
    "Benachrichtigungschevron",
    // Italiano
    "Mostra icone nascoste",
    "Nascondi icone nascoste",
    // Japonés
    "隠れているインジケーターを表示します",
    "隠れているインジケーターを非表示にします",
    // Chino (simplificado y tradicional)
    "显示隐藏的图标",
    "隐藏这些图标",
    "顯示隱藏的圖示",
    "隱藏這些圖示",
];

/// Candidato leído de UI Automation (para selección pura y pruebas con dobles).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChevronCandidate {
    pub automation_id: String,
    pub name: String,
    pub class_name: String,
    pub is_button: bool,
    pub has_invoke: bool,
    pub left: i32,
}

/// Decide si un elemento UIA corresponde al botón chevron por ID o nombre localizado.
pub fn is_chevron_element(automation_id: &str, name: &str) -> bool {
    let id_trim = automation_id.trim();
    if id_trim == "1502" {
        return true;
    }
    let name_low = name.trim().to_lowercase();
    CHEVRON_NAMES
        .iter()
        .any(|cand| name_low == cand.to_lowercase())
}

/// Selecciona el mejor candidato chevron en orden de prioridad:
/// 1. `AutomationId == "1502"` (Win 10 invariante) -> `"id"`
/// 2. Coincidencia por nombre localizado (es/en/pt/fr/de/it/ja/zh) -> `"name"`
/// 3. Respaldo estructural (Win 11): botón `SystemTrayIcon` con `InvokePattern`
///    situado más a la izquierda en el área de notificación (excluye `ShowDesktopButton`)
///    -> `"structure"`.
pub fn select_chevron_candidate(candidates: &[ChevronCandidate]) -> Option<(usize, &'static str)> {
    // 1. Invariant ID (Win 10).
    if let Some((i, _)) = candidates
        .iter()
        .enumerate()
        .find(|(_, c)| c.is_button && c.has_invoke && c.automation_id.trim() == "1502")
    {
        return Some((i, "id"));
    }
    // 2. Localized name match (prefer SystemTrayIcon if multiple).
    let mut name_fallback = None;
    for (i, c) in candidates.iter().enumerate() {
        if !c.is_button || !c.has_invoke {
            continue;
        }
        if is_chevron_element(&c.automation_id, &c.name) {
            if c.automation_id
                .trim()
                .eq_ignore_ascii_case("SystemTrayIcon")
            {
                return Some((i, "name"));
            }
            if name_fallback.is_none() {
                name_fallback = Some((i, "name"));
            }
        }
    }
    if name_fallback.is_some() {
        return name_fallback;
    }
    // 3. Structural fallback (language-independent Win 11): leftmost SystemTrayIcon
    // button with InvokePattern that is not the ShowDesktopButton.
    let mut buttons = candidates.iter().enumerate().filter(|(_, c)| {
        c.is_button
            && c.has_invoke
            && c.left != i32::MAX
            && c.automation_id
                .trim()
                .eq_ignore_ascii_case("SystemTrayIcon")
            && !c
                .class_name
                .eq_ignore_ascii_case("SystemTray.ShowDesktopButton")
    });
    let first = buttons.next()?;
    let second = buttons.next()?;
    let leading = buttons.chain([second]).fold(first, |best, next| {
        if next.1.left < best.1.left {
            next
        } else {
            best
        }
    });
    if candidates.iter().enumerate().any(|(i, c)| {
        i != leading.0
            && c.left == leading.1.left
            && c.automation_id.eq_ignore_ascii_case("SystemTrayIcon")
    }) {
        return None;
    }
    Some((leading.0, "structure"))
}

/// Busca el botón «Mostrar iconos ocultos» bajo `Shell_TrayWnd` (o
/// `Shell_SecondaryTrayWnd`), recorriendo también los hijos
/// `Windows.UI.Composition.DesktopWindowContentBridge` usados por Windows 11,
/// y ejecuta `InvokePattern::Invoke`. Devuelve la estrategia usada (`"id"`,
/// `"name"` o `"structure"`).
pub fn invoke_tray_chevron(tray_hwnd: isize) -> Result<&'static str, String> {
    if tray_hwnd == 0 {
        return Err("hwnd de barra de tareas vacío".into());
    }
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

unsafe fn find_chevron_in_root(
    uia: &IUIAutomation,
    hwnd: isize,
) -> Option<(IUIAutomationElement, &'static str)> {
    let root = uia.ElementFromHandle(HWND(hwnd as *mut _)).ok()?;
    let cond = uia.CreateTrueCondition().ok()?;
    let array = root.FindAll(TreeScope_Descendants, &cond).ok()?;
    let len = array.Length().ok()?;
    let mut elements = Vec::with_capacity(len.max(0) as usize);
    let mut candidates = Vec::with_capacity(len.max(0) as usize);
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
        if !is_chevron_element(&aid, &name) && !aid.trim().eq_ignore_ascii_case("SystemTrayIcon") {
            continue;
        }
        let class_name = el
            .CurrentClassName()
            .map(|b| bstr_to_string(&b))
            .unwrap_or_default();
        let is_button = el
            .CurrentControlType()
            .map(|ct| ct == UIA_ButtonControlTypeId)
            .unwrap_or(false);
        let has_invoke = el.GetCurrentPattern(UIA_InvokePatternId).is_ok();
        let left = el
            .CurrentBoundingRectangle()
            .map(|r| {
                if r.right > r.left && r.bottom > r.top {
                    r.left
                } else {
                    i32::MAX
                }
            })
            .unwrap_or(i32::MAX);
        elements.push(el);
        candidates.push(ChevronCandidate {
            automation_id: aid,
            name,
            class_name,
            is_button,
            has_invoke,
            left,
        });
    }
    let (idx, kind) = select_chevron_candidate(&candidates)?;
    Some((elements.swap_remove(idx), kind))
}

unsafe fn invoke_in_roots(roots: &[isize]) -> Result<&'static str, String> {
    let uia: IUIAutomation = CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)
        .map_err(|e| format!("CoCreateInstance(CUIAutomation) falló: {e}"))?;
    let mut found: Option<(IUIAutomationElement, &'static str)> = None;
    for &hwnd in roots {
        if let Some(pair) = find_chevron_in_root(&uia, hwnd) {
            match pair.1 {
                "id" => {
                    found = Some(pair);
                    break;
                }
                "name" if found.as_ref().is_none_or(|(_, kind)| *kind == "structure") => {
                    found = Some(pair);
                }
                _ if found.is_none() => found = Some(pair),
                _ => {}
            }
        }
    }
    let Some((el, kind)) = found else {
        return Err("no se encontró el botón chevron en la barra de tareas".into());
    };
    #[cfg(feature = "test-harness")]
    if kind == "structure" && std::env::var_os("MACDOCK_TEST_TRAY_DESKTOP").is_some() {
        return Err(
            "la prueba de escritorio requiere identificar el chevron por nombre o ID".into(),
        );
    }
    let pat_obj = el
        .GetCurrentPattern(UIA_InvokePatternId)
        .map_err(|e| format!("InvokePattern no disponible: {e}"))?;
    let invoke: IUIAutomationInvokePattern = pat_obj
        .cast()
        .map_err(|e| format!("conversión a IUIAutomationInvokePattern falló: {e}"))?;
    invoke
        .Invoke()
        .map_err(|e| format!("InvokePattern::Invoke falló: {e}"))?;
    Ok(kind)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cand(
        id: &str,
        name: &str,
        cls: &str,
        is_button: bool,
        has_invoke: bool,
        left: i32,
    ) -> ChevronCandidate {
        ChevronCandidate {
            automation_id: id.into(),
            name: name.into(),
            class_name: cls.into(),
            is_button,
            has_invoke,
            left,
        }
    }

    #[test]
    fn matches_win11_chevron_and_all_supported_languages() {
        for name in [
            "Mostrar iconos ocultos",
            "Show hidden icons",
            "Mostrar ícones ocultos",
            "Afficher les icônes cachées",
            "Ausgeblendete Symbole einblenden",
            "Mostra icone nascoste",
            "隠れているインジケーターを表示します",
            "显示隐藏的图标",
            "顯示隱藏的圖示",
        ] {
            assert!(
                is_chevron_element("SystemTrayIcon", name),
                "failed for {name}"
            );
        }
        assert!(!is_chevron_element(
            "SystemTrayIcon",
            "Red Totalplay\nAcceso a Internet"
        ));
        assert!(!is_chevron_element("SystemTrayIcon", "Volumen 100%"));
        assert!(!is_chevron_element("SystemTrayIcon", "Mostrar escritorio"));
        assert!(is_chevron_element("1502", ""));
    }

    #[test]
    fn selects_by_id_then_localized_name_then_structure() {
        let by_id = vec![
            cand(
                "SystemTrayIcon",
                "Show hidden icons",
                "SystemTray.AccentButton",
                true,
                true,
                1698,
            ),
            cand("1502", "", "Button", true, true, 1600),
        ];
        assert_eq!(select_chevron_candidate(&by_id), Some((1, "id")));

        let by_name = vec![
            cand(
                "SystemTrayIcon",
                "Volumen 100%",
                "SystemTray.AccentButton",
                true,
                true,
                1758,
            ),
            cand(
                "SystemTrayIcon",
                "Mostra icone nascoste",
                "SystemTray.AccentButton",
                true,
                true,
                1698,
            ),
        ];
        assert_eq!(select_chevron_candidate(&by_name), Some((1, "name")));

        let mut expanded = by_name;
        expanded[1].name = "Ocultar iconos ocultos".into();
        assert_eq!(select_chevron_candidate(&expanded), Some((1, "name")));

        // Unknown language -> falls back to leftmost SystemTrayIcon button with InvokePattern
        let by_struct = vec![
            cand(
                "SystemTrayIcon",
                "Net",
                "SystemTray.AccentButton",
                true,
                true,
                1728,
            ),
            cand(
                "SystemTrayIcon",
                "Desktop",
                "SystemTray.ShowDesktopButton",
                true,
                true,
                100,
            ),
            cand(
                "SystemTrayIcon",
                "NoInvoke",
                "SystemTray.AccentButton",
                true,
                false,
                1500,
            ),
            cand(
                "SystemTrayIcon",
                "UnknownChevron",
                "SystemTray.AccentButton",
                true,
                true,
                1698,
            ),
        ];
        assert_eq!(select_chevron_candidate(&by_struct), Some((3, "structure")));

        let none = vec![
            cand("StartButton", "Inicio", "ToggleButton", true, true, 800),
            cand(
                "SystemTrayIcon",
                "Desktop",
                "SystemTray.ShowDesktopButton",
                true,
                true,
                1905,
            ),
        ];
        assert_eq!(select_chevron_candidate(&none), None);

        let mut ambiguous = vec![by_struct[0].clone(), by_struct[3].clone()];
        ambiguous[0].left = ambiguous[1].left;
        assert_eq!(select_chevron_candidate(&ambiguous), None);
        ambiguous[0].left = i32::MAX;
        assert_eq!(select_chevron_candidate(&ambiguous), None);
    }
}

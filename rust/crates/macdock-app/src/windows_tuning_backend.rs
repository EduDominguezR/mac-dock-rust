//! `WindowsTuning.NativeBackend` y `OpenWindowsPreference` del juez:
//! powrprof para energía y HKCU\...\Explorer\Advanced\HideFileExt para
//! extensiones. Sin `unsafe`: todo pasa por `macdock-native`.

use macdock_installer::windows_tuning::{TuningBackend, EXTENSIONS, LID, OPTIONS, SAVER, SLEEP};
use macdock_native::registry;
use macdock_native::sys;

const EXPLORER_ADVANCED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
const HIDE_FILE_EXT: &str = "HideFileExt";

/// Enlaces de Preferencias de Windows: (etiqueta, uri) verbatim.
pub const PREFERENCE_LINKS: [(&str, &str); 12] = [
    ("Aplicaciones de inicio", "ms-settings:startupapps"),
    (
        "Preferencias gráficas",
        "ms-settings:display-advancedgraphics",
    ),
    ("Sonido", "ms-settings:sound"),
    ("Privacidad", "ms-settings:privacy"),
    ("Notificaciones", "ms-settings:notifications"),
    ("Personalización", "ms-settings:personalization"),
    ("Colores", "ms-settings:colors"),
    ("Portapapeles", "ms-settings:clipboard"),
    ("Xbox Game Bar", "ms-settings:gaming-gamebar"),
    ("Pantalla de bloqueo", "ms-settings:lockscreen"),
    ("Puntero del ratón", "ms-settings:easeofaccess-mousepointer"),
    (
        "Personalización de Inicio",
        "ms-settings:personalization-start",
    ),
];

pub const PREFERENCE_GROUPS: [(&str, &[usize]); 3] = [
    ("Sistema y aplicaciones", &[0, 1, 2, 4, 7, 8]),
    ("Personalización y accesibilidad", &[5, 6, 9, 10, 11]),
    ("Privacidad", &[3]),
];

pub struct NativeTuningBackend;

impl TuningBackend for NativeTuningBackend {
    fn active_plan(&self) -> String {
        sys::power_active_scheme().unwrap_or_default()
    }

    fn unavailable(&self, id: usize, battery: bool) -> Option<String> {
        if id == EXTENSIONS {
            return None;
        }
        if id == SAVER && !battery {
            return Some("El umbral automático solo se aplica con batería.".to_string());
        }
        let Some(caps) = sys::power_capabilities() else {
            return Some("Windows no informó de las capacidades de energía.".to_string());
        };
        if battery && !caps.system_batteries_present {
            return Some("No se detecta una batería del sistema.".to_string());
        }
        if id == LID && !caps.lid_present {
            return Some("No se detecta una tapa.".to_string());
        }
        if id == macdock_installer::windows_tuning::DIM && !caps.video_dim_present {
            return Some("Windows no admite la atenuación en este equipo.".to_string());
        }
        if id == SLEEP && !caps.aoac && !sys::power_suspend_allowed() {
            return Some("La suspensión no está disponible.".to_string());
        }
        None
    }

    fn lid_actions(&self, _plan: &str) -> i32 {
        let option = &OPTIONS[LID];
        let (Some(group), Some(setting)) = (option.group, option.setting) else {
            return 0;
        };
        let mut mask = sys::power_possible_value_mask(group, setting);
        if !sys::power_suspend_allowed()
            && !sys::power_capabilities().map(|c| c.aoac).unwrap_or(false)
        {
            mask &= !2;
        }
        if !sys::power_hibernate_allowed() {
            mask &= !4;
        }
        mask
    }

    fn read(&self, plan: &str, id: usize, battery: bool) -> Result<Option<u32>, String> {
        if id == EXTENSIONS {
            return registry::read_hkcu_dword_checked(EXPLORER_ADVANCED, HIDE_FILE_EXT);
        }
        let option = &OPTIONS[id];
        match (option.group, option.setting) {
            (Some(group), Some(setting)) => {
                Ok(sys::power_read_index(plan, group, setting, battery))
            }
            _ => Ok(None),
        }
    }

    fn write(
        &self,
        plan: &str,
        id: usize,
        battery: bool,
        value: Option<u32>,
    ) -> Result<(), String> {
        if id == EXTENSIONS {
            let ok = match value {
                Some(v) => {
                    registry::write_hkcu_dword_create(EXPLORER_ADVANCED, HIDE_FILE_EXT, v as i32)
                }
                None => registry::delete_hkcu_value(EXPLORER_ADVANCED, HIDE_FILE_EXT),
            };
            if !ok {
                return Err("No se pudo escribir el valor de extensiones de Windows.".to_string());
            }
            sys::sh_change_notify_associations();
            return Ok(());
        }
        let option = &OPTIONS[id];
        let (Some(group), Some(setting)) = (option.group, option.setting) else {
            return Err("Windows no ofrece este ajuste.".to_string());
        };
        if sys::power_write_index(plan, group, setting, battery, value.unwrap_or(0)) {
            Ok(())
        } else {
            Err("Windows no pudo escribir el ajuste de energía.".to_string())
        }
    }

    fn activate(&self, plan: &str) -> Result<(), String> {
        if sys::power_set_active_scheme(plan) {
            Ok(())
        } else {
            Err("Windows no pudo activar el plan de energía.".to_string())
        }
    }
}

/// `ActivePlanLabel` del juez (backend nativo, sin override).
pub fn active_plan_label(plan: &str) -> String {
    if plan.is_empty() || plan == "00000000-0000-0000-0000-000000000000" {
        return "Windows no informó de un plan activo.".to_string();
    }
    if let Some(name) = sys::power_friendly_name(plan) {
        return format!("Plan activo: {name}");
    }
    format!("Plan activo: {plan}")
}

/// `OpenWindowsPreference`: solo URIs de la lista blanca; si falla abre
/// la página general de Configuración y devuelve false.
pub fn open_windows_preference(uri: &str, launch: &mut dyn FnMut(&str) -> bool) -> bool {
    if PREFERENCE_LINKS.iter().any(|(_, u)| *u == uri) && launch(uri) {
        return true;
    }
    launch("ms-settings:");
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preference_whitelist_and_fallback() {
        let mut opened: Vec<String> = Vec::new();
        let mut launch = |u: &str| {
            opened.push(u.to_string());
            true
        };
        assert!(open_windows_preference("ms-settings:sound", &mut launch));
        assert_eq!(opened, vec!["ms-settings:sound"]);

        let mut opened: Vec<String> = Vec::new();
        let mut launch = |u: &str| {
            opened.push(u.to_string());
            true
        };
        assert!(!open_windows_preference("ms-settings:unknown", &mut launch));
        assert_eq!(opened, vec!["ms-settings:"]);

        // Si el lanzamiento de la URI válida falla, cae a la página general.
        let mut opened: Vec<String> = Vec::new();
        let mut launch = |u: &str| {
            opened.push(u.to_string());
            opened.len() > 1
        };
        assert!(!open_windows_preference("ms-settings:colors", &mut launch));
        assert_eq!(opened, vec!["ms-settings:colors", "ms-settings:"]);
        assert_eq!(PREFERENCE_LINKS.len(), 12);
        assert_eq!(
            PREFERENCE_GROUPS.iter().map(|g| g.1.len()).sum::<usize>(),
            12
        );
        assert_eq!(
            active_plan_label(""),
            "Windows no informó de un plan activo."
        );
    }
}

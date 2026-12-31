//! `AdminRestart.cs` (E2): reinicio con o sin privilegios solo para
//! esta sesión. Sin guardar nada en `config.ini`, sin tocar el
//! autoarranque y sin manifiesto: la nueva instancia espera a la
//! actual (`--admin <pid>`, `WaitForParent`) y toma el puesto único.
//! Aquí solo la lógica pura (rutas, argumentos, textos); el
//! lanzamiento vive en `macdock-native` y nunca se prueba en vivo.

/// Bandera de la instancia nueva (`AdminRestart.Argument`).
pub const ARGUMENT: &str = "--admin";

pub const ERR_INVALID_PATH: &str = "No se pudo validar la ruta del ejecutable de EDRIONYX.";
pub const ERR_CANCELLED: &str =
    "Cancelaste el permiso de administrador. EDRIONYX sigue abierto como estaba.";
pub const ERR_CHILD_EXITED: &str =
    "La nueva instancia se cerró al arrancar. EDRIONYX sigue abierto como estaba.";
pub const ERR_SHELL_NO_START: &str =
    "El shell no inició la copia estándar. EDRIONYX sigue abierto como estaba.";
const LAUNCH_ERROR_PREFIX: &str = "Windows no pudo reiniciar EDRIONYX: ";

/// `ValidPath`: absoluta, `.exe` (sin distinción) y existente.
pub fn valid_path(path: &str, exists: impl Fn(&str) -> bool) -> bool {
    !path.is_empty()
        && std::path::Path::new(path).is_absolute()
        && path.to_ascii_lowercase().ends_with(".exe")
        && exists(path)
}

fn trim_end_backslash(s: &str) -> &str {
    s.trim_end_matches('\\')
}

/// `Arguments`: `--admin <pid>` y `--datos "<dir>"` solo si el
/// directorio de datos no es el real (comparación sin el `\` final
/// y sin distinción de mayúsculas, como el original).
pub fn arguments(pid: u32, data_dir: &str, real_dir: &str) -> String {
    let mut text = format!("{ARGUMENT} {pid}");
    if !trim_end_backslash(data_dir).eq_ignore_ascii_case(trim_end_backslash(real_dir)) {
        text.push_str(&format!(" --datos \"{data_dir}\""));
    }
    text
}

/// El valor tras `--admin`: PID válido (> 0, como `int.TryParse`).
pub fn parse_wait_parent(value: Option<&str>) -> Option<u32> {
    let pid: i32 = value?.trim().parse().ok()?;
    (pid > 0).then_some(pid as u32)
}

/// Error de lanzamiento del juez: 1223 (UAC cancelado) tiene texto
/// propio; el resto lleva el mensaje del sistema tras el prefijo.
pub fn launch_error(native_error: Option<i32>, message: &str) -> String {
    if native_error == Some(1223) {
        ERR_CANCELLED.to_string()
    } else {
        format!("{LAUNCH_ERROR_PREFIX}{message}")
    }
}

/// Texto de confirmación para reiniciar como administrador.
pub fn confirm_text(to_admin: bool) -> &'static str {
    if to_admin {
        "Windows pedirá permiso de administrador (UAC).\n\nEDRIONYX se cerrará y volverá a abrir con permisos de administrador hasta que lo cierres. No se guarda en la configuración y el autoarranque sigue siendo estándar. Un fallo con permisos de administrador afectaría a todo el equipo.\n\n¿Reiniciar ahora?"
    } else {
        "EDRIONYX se cerrará y volverá a abrir con permisos estándar. No se guarda en la configuración.\n\n¿Reiniciar ahora?"
    }
}

/// Título de la fila de estado en Ajustes.
pub fn status_title(admin: bool) -> &'static str {
    if admin {
        "Estado: administrador (solo esta sesión)"
    } else {
        "Estado: estándar"
    }
}

/// Nota de la fila de estado.
pub fn status_note(admin: bool) -> &'static str {
    if admin {
        "Los permisos se pierden al cerrar EDRIONYX; el autoarranque sigue siendo estándar."
    } else {
        "EDRIONYX abrió con los permisos normales de tu cuenta."
    }
}

/// Etiqueta del botón de reinicio según el estado actual.
pub fn restart_title(admin: bool) -> &'static str {
    if admin {
        "Reiniciar sin privilegios"
    } else {
        "Reiniciar como administrador (solo esta sesión)"
    }
}

/// Nota del botón de reinicio (con el motivo si está deshabilitado).
pub fn restart_note(admin: bool, same_user: bool) -> &'static str {
    if !same_user {
        "La cuenta elevada no coincide con tu perfil; reiniciar cambiaría la configuración guardada. Se desactiva."
    } else if admin {
        "Pide confirmación; no se guarda y EDRIONYX vuelve a estándar al cerrarse."
    } else {
        "Pide confirmación de Windows (UAC); no se guarda y EDRIONYX vuelve a estándar al cerrarse. Un fallo tendría permisos de administrador."
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_path_rules() {
        assert!(valid_path(r"C:\MacDock\MacDock.exe", |_| true));
        assert!(valid_path(r"C:\MacDock\MacDock.EXE", |_| true));
        assert!(!valid_path("", |_| true));
        assert!(!valid_path(r"MacDock.exe", |_| true));
        assert!(!valid_path(r"C:\MacDock\MacDock.dll", |_| true));
        assert!(!valid_path(r"C:\MacDock\MacDock.exe", |_| false));
    }

    #[test]
    fn arguments_and_wait_parent() {
        assert_eq!(arguments(42, r"C:\Datos", r"C:\Datos"), "--admin 42");
        assert_eq!(
            arguments(7, r"C:\Temp\datos\", r"c:\temp\DATOS"),
            "--admin 7"
        );
        assert_eq!(
            arguments(7, r"C:\Temp\datos", r"C:\Users\x\AppData\Local\MacDock"),
            "--admin 7 --datos \"C:\\Temp\\datos\""
        );
        assert_eq!(parse_wait_parent(Some("123")), Some(123));
        assert_eq!(parse_wait_parent(Some("0")), None);
        assert_eq!(parse_wait_parent(Some("-5")), None);
        assert_eq!(parse_wait_parent(Some("abc")), None);
        assert_eq!(parse_wait_parent(Some("9999999999")), None);
        assert_eq!(parse_wait_parent(None), None);
    }

    #[test]
    fn texts_and_launch_errors() {
        assert!(confirm_text(true).contains("UAC"));
        assert!(confirm_text(true).ends_with("¿Reiniciar ahora?"));
        assert!(!confirm_text(false).contains("UAC"));
        assert_eq!(
            status_title(true),
            "Estado: administrador (solo esta sesión)"
        );
        assert_eq!(
            restart_title(false),
            "Reiniciar como administrador (solo esta sesión)"
        );
        assert!(restart_note(true, false).contains("Se desactiva"));
        assert_eq!(launch_error(Some(1223), "lo que sea"), ERR_CANCELLED);
        assert_eq!(
            launch_error(Some(5), "Acceso denegado"),
            "Windows no pudo reiniciar EDRIONYX: Acceso denegado"
        );
        assert_eq!(
            launch_error(None, "otro"),
            "Windows no pudo reiniciar EDRIONYX: otro"
        );
    }
}
